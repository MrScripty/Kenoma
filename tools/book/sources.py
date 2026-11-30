#!/usr/bin/env python3
"""Source registry tools.

    sources.py render     write from the registry book/src/appendix/sources.md, the credits page
                          book/src/appendix/credits.md and the laboratories' credit lines
                          book/src/labs/credits.js
    sources.py check      fail if any chapter or data file names a source id that is not registered,
                          if a measurement or joint table lacks subject and method records, if a
                          model parameter is missing from the parameter register, or if a committed
                          file names an OpenStax web address or an id kept only in the local
                          extra-citations file (issue I15); report (without failing) the model
                          inputs taken from an abstract or second-hand (issue I41) and the
                          measurement rows whose source is under share-alike or non-commercial
                          terms, counted as derived or summarised, cited facts or unclassified,
                          and list the unclassified ones so that each can be checked; count the
                          same for sources with no open licence (closed or unknown)
    sources.py licences   list, by source and table, the unclassified rows of sources with no open
                          licence (licence_class closed or unknown; report R14n)
    sources.py ids        print every registered id, one per line
    sources.py subjects   print how many subject and method fields are filled, field by field
    sources.py register   print the parameter register's size by file and derivation, and list the
                          model inputs taken from an abstract or second-hand

The registry (reference/sources/*.toml) is the only place a citation is written out.
Local citations: reference/sources/extra-citations, git-ignored and optional, holds sources the
book may compare but does not cite (issue I15), and verbatim material (transcribed tables) from
share-alike or non-commercial sources, which Kenoma (Apache-2.0) cannot carry; `check` validates
it when it is present. The policy is in reference/sources/README.md, "Sources kept only locally".
Subject and method records: reference/measurements/subjects/ (schema in its README.md); they
cover the tables of reference/measurements/ and reference/joints/ (named joints/<stem>).
Parameter register: models/arm/register/ (schema in its README.md); it covers every numeric
value of models/arm/*spec.toml and models/anthropometry/segments.toml.
"""
import csv
import json
import pathlib
import re
import subprocess
import sys
import tomllib
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "reference" / "sources"
PAGE = ROOT / "book" / "src" / "appendix" / "sources.md"
# The registry file each id is registered in, filled by load(); the credits page uses it to
# sort a source by subject when its title does not decide.
REGISTRY_FILE = {}
REQUIRED = ("read", "verified", "notes")
STRUCTURED = ("authors", "title", "year", "venue")
READ_LEVELS = ("full", "abstract", "registry", "not read")
LINK = re.compile(r"appendix/sources\.(?:md|html)#([A-Za-z0-9_.-]+)")
DATA_ID = re.compile(r"^\s*source(?:_id)?\s*=\s*\"([^\"]+)\"", re.M)

# ---------------------------------------------------------------- local citations (issue I15)
# OpenStax asks that its books not be used to train large language models or be ingested into
# generative AI offerings. The repository owner decided (2026-11-16) that OpenStax may be read and
# compared, but that its citations live only in this git-ignored file, in TOML with the registry's
# fields plus [[<id>.supports]] tables, while the book and the registry cite other open texts. The
# file has no .toml suffix so that nothing reading reference/sources/*.toml takes it for registry.
EXTRA = REGISTRY / "extra-citations"
SUPPORT_FIELDS = ("statement", "cited_in", "replacement", "where", "comparison")
WITHHELD_URL = re.compile(r"openstax\.org", re.I)
# Share-alike and non-commercial material (owner, 2026-11-16: "its ok if a share alike source is
# cited but not copied. Share alike data can be used as contributing data for our model/simulation,
# but the original data must remain gitignored"; of non-commercial sources, "We can cite it, but we
# cant distribute its data directly"). Such a source may be cited, and values derived from it or
# summarised in our own words may be committed; verbatim copies (data files, transcribed tables,
# meshes, text) stay local. `check` reports the measurement rows that cite such a source (by the
# registry's `licence` field), sorted by what their text says they are: derived or summarised
# (DERIVED_OR_SUMMARISED), or a printed value cited with its source and locator (CITED_FACT, a
# note that begins "cited fact"; report R11, 2026-11-16, kept such rows as cited facts and moved
# the transcribed tables that nothing used to the local file). It lists the rows that are
# neither, so that a person can classify each, and does not fail on them.
RESTRICTED = re.compile(r"\bBY-(?:NC-)?SA\b|\bBY-NC\b|share-?alike|non-?commercial", re.I)
# Each registry entry's `licence_class` (report R14n, item N605; owner, 2026-11-18) sorts its
# free-text `licence` so the check need not read prose: open, share-alike, non-commercial, closed
# (copyright, no open licence) or unknown (none stated, so closed by default). An optional
# `data_licence_class` gives the class of the source's data, code or model files where it differs
# from the article's. tools/data/licence_class.py fills the field for new entries by R14n's rule.
LICENCE_CLASSES = ("open", "share-alike", "non-commercial", "closed", "unknown")
RESTRICTED_CLASSES = ("share-alike", "non-commercial")
NOT_OPEN_CLASSES = ("closed", "unknown")
DERIVED_OR_SUMMARISED = re.compile(
    r"computed by us|computed here|our arithmetic|our conversion|counted by us|summari[sz]ed", re.I)
CITED_FACT = re.compile(r"^\s*cited fact\b", re.I)
# The columns whose text says what a row is; tables name the note column `note` or `notes`.
CLASS_FIELDS = ("quantity", "locator", "note", "notes")
NOTE_FIELDS = ("note", "notes")
# Plans and issue registers report on the decision and may name a withheld id while doing so; they
# are not published and cite nothing. They are still searched for withheld addresses.
WITHHELD_ID_EXEMPT = ("docs/plans/",)

# ---------------------------------------------------------------- subject and method records
MEASUREMENTS = ROOT / "reference" / "measurements"
JOINTS = ROOT / "reference" / "joints"
SUBJECTS = MEASUREMENTS / "subjects"
# What a field holds when it holds no value.
#   not reported    the source was read where it would say, and it does not say
#   not read        the part of the source that would say has not been read
#   not recorded    the part was read in an earlier round, but what it says on this
#                   field was not written down then and has not been re-read since
#   not applicable  the field does not apply (a model's parameters, a textbook)
CODES = ("not reported", "not read", "not recorded", "not applicable")
SUBJECT_TYPES = (
    "living",
    "cadaveric fresh-frozen",
    "cadaveric fresh",
    "cadaveric embalmed",
    "cadaveric, preservation not reported",
    "cadaveric, preservation not read",
    "cadaveric, preservation not recorded",
    "skeletal (dry bone)",
    "animal",
    "model",
    "compilation",
)
METHOD_CLASSES = (
    "tensile test, tissue strips",
    "tensile test, bone-ligament-bone",
    "tensile test, tendon or muscle-tendon unit",
    "joint-level cadaver test",
    "cadaver dissection measurement",
    "cadaver imaging",
    "cadaver tendon excursion",
    "cadaver muscle architecture",
    "histology",
    "intraoperative measurement",
    "in vivo imaging",
    "in vivo elastography",
    "in vivo electromyography",
    "in vivo dynamometry",
    "in vivo kinematics",
    "goniometry",
    "anthropometry",
    "isolated muscle or fibre experiment",
    "model fit",
    "model parameters as published",
    "finite-element model",
    "literature compilation",
    "review",
    "textbook description",
    "standard or definition",
    "software source code",
    "other",
)
QUANTITIES = ("age_y", "height_m", "body_mass_kg", "bmi", "body_fat_percent")
QUANTITY_KEYS = ("mean", "sd", "min", "max")
TEXTS = ("side", "dominance", "condition", "preparation")
COHORT_FIELDS = (
    "source", "tables", "provenance", "read", "n_subjects", "n_specimens", "subject_type",
    *QUANTITIES, "sex", *TEXTS, "method_class", "method_detail", "basis",
)

# ---------------------------------------------------------------- parameter register
MODELS = ROOT / "models" / "arm"
REGISTER = MODELS / "register"
# Parameter files outside models/arm/ whose numeric values the register covers, keyed
# by their path below models/ (e.g. "anthropometry/segments.toml:de-leva-1996.male.hand.mass_percent_of_body_mass").
OTHER_PARAMETERS = (ROOT / "models" / "anthropometry" / "segments.toml",)
# A register candidate marked `used` is a model input. It is weak (issue I41) when its
# source is registered as read less than in full, or when its own text says the value
# is second-hand.
SECOND_HAND = re.compile(r"second-hand|secondary", re.I)
# The labs' constants that cite a source (by registry id or by author and year) must be
# registered too, keyed code:<path>::<NAME>, or code:<path>::<module>.<NAME> for a constant
# of an inline module. A constant cites a source when its own doc comment, the doc comment
# of the run of constants it belongs to (no blank line between them), or the doc comment of
# the inline module that holds it names a registered id or a year (1900-2099). Constants of
# type &str (registry ids and file names) hold no value and are not required.
LABS = ROOT / "crates" / "biomech_labs" / "src"
LAB_CONST = re.compile(r"^(\s*)(?:pub(?:\([^)]*\))?\s+)?(?:const|static)\s+([A-Z][A-Z0-9_]*)\s*:\s*([^=]+)=")
LAB_MOD = re.compile(r"^(\s*)(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-z_][a-z0-9_]*)\s*\{")
YEAR = re.compile(r"\b(?:19|20)\d\d\b")
TOKEN = re.compile(r"[A-Za-z][A-Za-z0-9_.-]*")
DERIVATIONS = ("direct", "pooled", "analogue", "calibrated", "constructed", "chosen", "numerical")
EVIDENCE = ("several sources", "one source", "analogue only", "constructed only", "not applicable")
PARAMETER_FIELDS = ("key", "value", "quantity", "derivation", "how", "why", "evidence")
CANDIDATE_FIELDS = ("source", "value", "subjects", "method")
# Every finding carries a derivation proposal (data round 3): advice, not a model value.
PROPOSAL_FIELDS = ("status", "value", "basis", "population", "changes")
PROPOSAL_STATUS = "proposal for the owner and a later modelling round; no model value is changed by it"
# Once a modelling round has acted on a proposal its status says what was
# done and when: "applied, 2026-11-16: ...", "kept, 2026-11-16: ...",
# "not applied, 2026-11-16: ..." or "kept by owner decision I9, 2026-11-16".
DECIDED_STATUS = re.compile(
    r"^(applied|kept|not applied|kept by owner decision I\d+), \d{4}-\d{2}-\d{2}(: .+)?$"
)


def entry_problems(key, entry):
    """Why a registry entry (or a local one, with the same fields) is incomplete."""
    problems = []
    missing = [field for field in REQUIRED if not entry.get(field)]
    if missing:
        problems.append(f"{key}: missing {', '.join(missing)}")
    if not entry.get("citation") and not all(entry.get(field) for field in STRUCTURED):
        problems.append(f"{key}: needs a citation, or authors, title, year and venue")
    if entry.get("read") not in READ_LEVELS:
        problems.append(f"{key}: read must be one of {', '.join(READ_LEVELS)}")
    if not entry.get("url") and not entry.get("doi"):
        problems.append(f"{key}: needs a url or a doi")
    return problems


# A modelling round that acts on a proposal records what it did: "applied",
# "kept", "superseded" or "open", with the date, then what was done.
PROPOSAL_OUTCOME = re.compile(r"^(applied|kept|superseded|open) (?:by [^,]+, )?\d{4}-\d\d-\d\d\b")


def load():
    sources, problems = {}, []
    for path in sorted(REGISTRY.glob("*.toml")):
        if path.stem == EXTRA.name:
            problems.append(f"{path.relative_to(ROOT)}: local citations belong in "
                            f"{EXTRA.relative_to(ROOT)}, without the .toml suffix, or they join the registry")
            continue
        for key, entry in tomllib.loads(path.read_text(encoding="utf-8")).items():
            if key in sources:
                problems.append(f"{path.name}: source id {key} is registered twice")
            sources[key] = entry
            REGISTRY_FILE[key] = path.stem
    by_doi = {}
    for key, entry in sources.items():
        doi = (entry.get("doi") or "").strip().lower()
        if not doi:
            continue
        first = by_doi.setdefault(doi, key)
        if first != key and entry.get("same_doi_as") != first and sources[first].get("same_doi_as") != key:
            problems.append(f"{key}: the same DOI is already registered as {first}")
    for key, entry in sources.items():
        problems += entry_problems(key, entry)
        problems += credit_problems(key, entry, sources)
        for field in ("licence_class", "data_licence_class"):
            if field in entry and entry[field] not in LICENCE_CLASSES:
                problems.append(f"{key}: {field} must be one of {', '.join(LICENCE_CLASSES)}")
        if entry.get("licence_class") == "open" and RESTRICTED.search(entry.get("licence", "")) \
                and "data_licence_class" not in entry:
            problems.append(f"{key}: licence_class is open but its licence reads share-alike or non-commercial")
    return sources, problems


def licence_class(entry):
    """An entry's licence class: its `licence_class`, or, where that is not yet set, share-alike or
    non-commercial when its licence text says so and 'unknown' otherwise (closed by default)."""
    if entry.get("licence_class"):
        return entry["licence_class"]
    licence = entry.get("licence", "")
    if RESTRICTED.search(licence):
        return "non-commercial" if re.search(r"\bBY-NC\b|non-?commercial", licence, re.I) else "share-alike"
    return "unknown"


def load_extra(sources):
    """The local citations, {id: entry}, and what is wrong with them; ({}, []) when there is no file."""
    if not EXTRA.is_file():
        return {}, []
    where = EXTRA.relative_to(ROOT)
    try:
        extra = tomllib.loads(EXTRA.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as error:
        return {}, [f"{where}: {error}"]
    problems = []
    for key, entry in extra.items():
        if not isinstance(entry, dict):
            problems.append(f"{where}: {key} is not a table")
            continue
        if key in sources:
            problems.append(f"{where}: {key} is also in the registry; a local id must be in neither the registry nor the book")
        problems += [f"{where}: {p}" for p in entry_problems(key, entry)]
        supports = entry.get("supports")
        if not isinstance(supports, list) or not supports:
            problems.append(f"{where}: {key} needs [[{key}.supports]] tables: what it supports, where, and its public replacement")
            continue
        for n, support in enumerate(supports, 1):
            gone = [field for field in SUPPORT_FIELDS if blank(support.get(field)) or support.get(field) == []]
            if gone:
                problems.append(f"{where}: {key} supports #{n} lacks {', '.join(gone)}")
                continue
            for field in ("cited_in", "replacement"):
                if not isinstance(support[field], list):
                    problems.append(f"{where}: {key} supports #{n}: {field} must be a list")
            for replacement in support["replacement"] if isinstance(support["replacement"], list) else []:
                if replacement not in sources:
                    problems.append(f"{where}: {key} supports #{n}: replacement {replacement} is not registered")
    return extra, problems


def committed_files():
    """Paths (relative to ROOT) of the files git tracks or would add (not ignored), or, without git,
    of every file outside build and tool folders."""
    try:
        listed = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                                cwd=ROOT, capture_output=True, check=True).stdout
        return [name for name in listed.decode("utf-8", "replace").split("\0") if name]
    except (OSError, subprocess.CalledProcessError):
        skip = {".git", "target", ".tools", ".claude", "_staging", "node_modules"}
        return [p.relative_to(ROOT).as_posix() for p in ROOT.rglob("*")
                if p.is_file() and not skip.intersection(p.relative_to(ROOT).parts)]


def check_withheld(extra, sources):
    """No committed file names an OpenStax web address or an id kept only in the local file (I15; share-alike
    material). The ids are read from the local file, so without it only the address is checked."""
    problems = []
    # The tracked text runs to hundreds of megabytes, so each file is first searched for plain
    # bytes, and the regular expressions run only on files that contain them.
    url = re.compile(WITHHELD_URL.pattern.encode(), re.I)
    host = WITHHELD_URL.pattern.replace("\\", "").encode()  # spelt out here, this file would name it
    withheld = sorted(key for key in extra if key not in sources)
    ids = {key: re.compile(rb"(?<![\w-])" + re.escape(key.encode()) + rb"(?![\w-])") for key in withheld}
    local = EXTRA.relative_to(ROOT).as_posix()
    newline = b"\n"
    for name in committed_files():
        path = ROOT / name
        if name == local or not path.is_file():
            continue
        data = path.read_bytes()
        if b"\0" in data[:8192]:
            continue  # binary
        hits = []
        if host in data.lower():
            hits += [(m.start(), "names an OpenStax web address; such sources are cited only in") for m in url.finditer(data)]
        if not name.startswith(WITHHELD_ID_EXEMPT):
            for key, pattern in ids.items():
                if key.encode() in data:
                    hits += [(m.start(), f"names {key}, which is kept only in") for m in pattern.finditer(data)]
        for start, what in sorted(hits):
            problems.append(f"{name}:{data.count(newline, 0, start) + 1}: {what} {local} "
                            "(reference/sources/README.md, Sources kept only locally)")
    return problems


ROW_CLASSES = ("derived or summarised", "cited fact", "unclassified")


def row_class(row):
    """What a table row says it is: 'derived or summarised' when its quantity, locator or note
    says so (DERIVED_OR_SUMMARISED), 'cited fact' when its note begins so (CITED_FACT), else
    'unclassified'."""
    if DERIVED_OR_SUMMARISED.search(" ".join(row.get(field) or "" for field in CLASS_FIELDS)):
        return "derived or summarised"
    if any(CITED_FACT.match(row.get(field) or "") for field in NOTE_FIELDS):
        return "cited fact"
    return "unclassified"


def restricted_rows(sources, classes=RESTRICTED_CLASSES):
    """{source id: {table name: {class: rows}}} for the measurement and joint table rows whose
    source's licence class (licence_class) is one of `classes`, by default share-alike or
    non-commercial, by row_class. A row citing several such sources counts once for each."""
    found = {}
    for stem, path in record_tables().items():
        with path.open(encoding="utf-8", newline="") as handle:
            reader = csv.DictReader(handle)
            if "source_id" not in (reader.fieldnames or []):
                continue
            for row in reader:
                kind = row_class(row)
                for key in filter(None, (p.strip() for p in re.split(r"[;|]", row["source_id"] or ""))):
                    if key in sources and licence_class(sources[key]) in classes:
                        counts = found.setdefault(key, {}).setdefault(stem, dict.fromkeys(ROW_CLASSES, 0))
                        counts[kind] += 1
    return found


def restricted_report(sources):
    """Lines reporting the measurement rows that cite share-alike or non-commercial sources:
    their number by class, and the unclassified ones by source and table."""
    found = restricted_rows(sources)
    total = dict.fromkeys(ROW_CLASSES, 0)
    for tables in found.values():
        for counts in tables.values():
            for kind, n in counts.items():
                total[kind] += n
    rows = sum(total.values())
    if not rows:
        return ["report: no measurement row cites a source under share-alike or non-commercial terms"]
    lines = [f"report: {rows} measurement rows cite {len(found)} sources under share-alike or "
             f"non-commercial terms: {total['derived or summarised']} marked as derived or summarised, "
             f"{total['cited fact']} as cited facts (a note beginning 'cited fact'), "
             f"{total['unclassified']} unclassified. Verbatim material (a transcribed table) belongs in "
             f"{EXTRA.relative_to(ROOT)} (reference/sources/README.md, Sources kept only locally)."]
    unclassified = {key: {stem: counts["unclassified"] for stem, counts in tables.items() if counts["unclassified"]}
                    for key, tables in found.items()}
    unclassified = {key: tables for key, tables in unclassified.items() if tables}
    if unclassified:
        lines.append("  Check that each unclassified row is derived, summarised or a single cited fact, and "
                     "mark it so. Unclassified rows by source and table:")
    for key in sorted(unclassified):
        tables = ", ".join(f"{stem} ({n})" for stem, n in sorted(unclassified[key].items()))
        licence = sources[key]["licence"]
        while re.search(r"\([^()]*\)", licence):  # without the brackets, which say where it was read
            licence = re.sub(r"\s*\([^()]*\)", "", licence)
        lines.append(f"  {key} [{licence}]: {tables}")
    return lines


def closed_report(sources, listing=False):
    """Lines reporting the measurement rows whose source has no open licence (licence_class closed
    or unknown; report R14n): their number by class, and, when `listing`, the unclassified ones by
    source and table. Such a source's single facts may be committed as cited facts; its whole
    tables stay local, as for share-alike and non-commercial sources."""
    found = restricted_rows(sources, NOT_OPEN_CLASSES)
    total = dict.fromkeys(ROW_CLASSES, 0)
    for tables in found.values():
        for counts in tables.values():
            for kind, n in counts.items():
                total[kind] += n
    by_class = {c: sum(1 for k in found if licence_class(sources[k]) == c) for c in NOT_OPEN_CLASSES}
    unset = sum(1 for entry in sources.values() if not entry.get("licence_class"))
    lines = [f"report: {sum(total.values())} measurement rows cite {len(found)} sources with no open licence "
             f"({by_class['closed']} closed, {by_class['unknown']} with none stated): "
             f"{total['derived or summarised']} marked as derived or summarised, {total['cited fact']} as cited "
             f"facts, {total['unclassified']} unclassified; `sources.py licences` lists them (report R14n). "
             f"{unset} registry entries have no licence_class (tools/data/licence_class.py fills it)."]
    if listing:
        for key in sorted(found):
            tables = {stem: c["unclassified"] for stem, c in found[key].items() if c["unclassified"]}
            if tables:
                lines.append(f"  {key} [{licence_class(sources[key])}]: "
                             + ", ".join(f"{stem} ({n})" for stem, n in sorted(tables.items())))
    return lines


def shown(link):
    """A web address as a link; anything else that starts like one as plain text."""
    if not link.startswith("http"):
        return ""
    if " " in link or "<" in link:
        return f" `{link}`"
    return f" <{link}>"


def render(sources):
    lines = [
        "# Sources",
        "",
        "Every published source the book, the models and the reference data rely on. "
        "Chapters and laboratories link here by source id.",
        "",
    ]
    for key in sorted(sources):
        s = sources[key]
        link = f"https://doi.org/{s['doi']}" if s.get("doi") else s["url"]
        citation = s.get("citation") or f"{s['authors']} ({s['year']}). *{s['title']}*. {s['venue']}."
        depth = {"full": "", "abstract": " Only the abstract was read.", "registry": " Only the bibliographic record was checked.", "not read": " Not read; listed as a lead."}[s["read"]]
        lines += [
            f'<p id="{key}"><strong>{key}</strong></p>',
            "",
            f"{citation}{shown(link)}{depth}",
            "",
            f"Used for: {s['notes']}",
            "",
        ]
    PAGE.write_text("\n".join(lines), encoding="utf-8")
    render_credits(sources)
    render_lab_credits(sources)


# ---------------------------------------------------------------- credits
# The owner (2026-11-16): credit is not shown everywhere. One page, "Credits and acknowledgements",
# thanks the organisations whose data, models or tools are used and, by subject, the researchers
# whose work the model is built on; in chapters a citation is the credit; a laboratory that shows
# material whose terms ask for a credit line shows it in a small "Credits" block. All of it is
# generated from the registry: an organisation, project or data set is credited by the optional
# fields below on its registry entry, and researchers' names are read from the citations.
CREDITS_PAGE = ROOT / "book" / "src" / "appendix" / "credits.md"
LAB_CREDITS = ROOT / "book" / "src" / "labs" / "credits.js"
#   credit_to    who is thanked: an organisation, project or data set (entries with the same
#                credit_to are listed together)
#   credit_for   what of theirs the book, the model or the labs use, as one sentence
#   credit       the credit line the source asks for, in its own words (optional)
#   credit_with  ids of other entries; a laboratory citing one of them, or this entry, shows the
#                credit line (optional, needs `credit`)
#   subject      the subject a source's authors are thanked under, when the rule in subject_of
#                would put them elsewhere (optional; one of CREDIT_SUBJECTS)
CREDIT_SUBJECTS = {
    "bones": "Bones and anatomy",
    "muscle": "Muscle",
    "tendon": "Tendon",
    "ligament": "Ligament and cartilage",
    "fat": "Fat and soft tissue",
    "maths": "Mathematics and numerical methods",
}
# Words in a source's title that place it under a subject, tried in this order: a source on a
# tendon, a ligament or fat is placed there before the more general muscle and bone words apply.
SUBJECT_WORDS = (
    ("tendon", r"\btendin|\btendon|\baponeuros|\bachilles|\bplantaris|\bmyotendinous"),
    ("ligament", r"\bligament|\bcartilag|\bcollateral|\bcapsul|\binterosseous|\bmenisc|\barticular|\bchondr"
                 r"|\bucl\b|\bsynovi|\bosteoarthritis"),
    ("fat", r"\bfat\b|\bfatty|\badipos|\bsubcutaneous|\bskin\b|\bfascia|\bconnective tissue|\bcompartment"
            r"|\bsoft tissue|\bsoft-tissue|\bhypoderm|\bbreast|\bextracellular matrix|\bobes|\bbody composition"
            r"|\bwobbl"),
    ("muscle", r"\bmuscl|\bmuscul|\bfib(?:re|er)|\bsarcomer|\bmyo|\bactivation|\belectromyo|\bemg\b|\bpennat"
               r"|\bstrength|\btorque|\bcontracti|\bexcitation|\bbiceps|\btriceps|\bbrachialis|\bdeltoid"
               r"|\bsupraspinatus|\brotator cuff|\bfascicle|\bspecific tension|\bactin\b|\bmyosin|\bcross-bridge"
               r"|\bisometric|\bmoment arm"),
    ("bones", r"\bbone|\bskelet|\bhumer|\bradius\b|\bulna|\bscapul|\bclavic|\bkinemat|\brange of motion"
              r"|\banthropometr|\bjoint|\bwrist|\belbow|\bshoulder|\banatom|\batlas|\binertia|\bsegment"
              r"|\bforearm|\bupper (?:limb|extremity)|\barm\b|\bstature|\bposture|\bcadaver"),
    ("maths", r"\bfinite.element|\bnumeric|\bsolver|\balgorithm|\bmatri|\bequation|\bintegrat|\bcontact\b"
              r"|\bcontinuum|\bnonlinear|\bmechanics|\bdynamics|\bsimulat|\boptimi|\bnewton|\bsparse|\bgpu"
              r"|\bgraphic|\belastic|\bcalculus|\balgebra|\bgeometr|\bcomputation|\bverification|\bstiff"
              r"|\bimplicit|\bprecondition|\bmultigrid|\bmesh|\btetrahed|\bgravity|\bnumbers?\b"),
)
# Registry files of mathematics and numerical methods: their sources are placed there whatever
# their titles say (a paper on solving muscle on a graphics card is a paper on solving).
MATHS_FILES = {"mathematics", "rigid-mechanics", "control", "solving", "solver-performance",
               "tissue-machinery-chapters", "book-accuracy"}
MATHS_FILES |= {"book-solving-fast"}  # the multigrid and fast-methods chapters (book round B2b)
# Where a source goes when no word of its title decides, by registry file.
FILE_SUBJECT = {
    "arm-connective-tissue": "fat", "fat": "fat", "tissue-chapters": "maths", "simulation-methods": "maths", "book-interfaces": "maths",
    "arm-muscle-geometry": "muscle", "elbow-attachments": "muscle", "measurements": "muscle",
    "muscle-anatomy": "muscle", "muscle-leverage": "muscle", "muscle-models": "muscle",
    "muscle-stages": "muscle", "physiology": "muscle", "tissue": "muscle",
    "elbow-ligaments-3d": "ligament", "real-joints": "ligament",
    "book-solving-dynamics": "maths",
}
FILE_SUBJECT["book-arm-scaling"] = "muscle"  # the scaling chapter's sources (scaling-rule change)
FILE_SUBJECT["book-pass-p17"] = "muscle"  # the book pass after the new tissue defaults (P17)
FILE_SUBJECT["book-arm-catchup"] = "bones"  # the grasp and shoulder-girdle chapters (catch-up pass)
PARTICLES = {"van", "von", "der", "den", "de", "del", "della", "da", "dos", "du", "di", "la", "le", "ten",
             "ter", "'t"}
NAME_WORD = r"(?:'t|[^\W\d_]+(?:['’\-][^\W\d_]+)*)"
INITIAL = r"(?:Mc[A-Z]|[^\W\d_a-z])"
VANCOUVER = re.compile(rf"^(?P<surname>{NAME_WORD}(?:\s+{NAME_WORD})*?)\s+(?P<initials>{INITIAL}(?:-?{INITIAL}){{0,3}})$")
DOTTED = re.compile(rf"^(?P<surname>{NAME_WORD}(?:\s+{NAME_WORD})*?)\s+(?P<initials>(?:{INITIAL}\.(?:-{INITIAL}\.)?\s*)+)$")
SUFFIX = re.compile(r"\s+(?:Jr|Sr|2nd|3rd|4th|II|III|IV)\.?$")
YEAR_AFTER_AUTHORS = re.compile(r"^(.*?)\s*\((\d{4})[a-z]?\)\.?\s*")


def credit_problems(key, entry, sources):
    """Why an entry's credit fields are incomplete."""
    present = [field for field in ("credit_to", "credit_for", "credit", "credit_with") if field in entry]
    problems = []
    if present and not (entry.get("credit_to") and entry.get("credit_for")):
        problems.append(f"{key}: a credited entry needs credit_to and credit_for")
    if "credit_with" in entry:
        if not entry.get("credit"):
            problems.append(f"{key}: credit_with needs a credit line")
        if not isinstance(entry["credit_with"], list):
            problems.append(f"{key}: credit_with must be a list of source ids")
        else:
            problems += [f"{key}: credit_with names unregistered {other}"
                         for other in entry["credit_with"] if other not in sources]
    if "subject" in entry and entry["subject"] not in CREDIT_SUBJECTS:
        problems.append(f"{key}: subject must be one of {', '.join(CREDIT_SUBJECTS)}")
    return problems


def person(token):
    """(surname, initials) for an author as a citation prints one ('Holzbaur KRS', 'Seth A.',
    'van den Bogert AJ', 'Zhang H.-R.'), or None for anything else."""
    token = SUFFIX.sub("", re.sub(r"\s+", " ", token).strip().rstrip(","))
    for pattern in (VANCOUVER, DOTTED):
        m = pattern.match(token)
        if not m:
            continue
        surname = m.group("surname")
        words = surname.split(" ")
        core = [w for w in words if w.lower() not in PARTICLES] or words[-1:]
        if not all(w[0].isupper() for w in core):
            return None
        return surname, tuple(re.findall(INITIAL, m.group("initials")))
    return None


def author_list(authors):
    """(people, number of parts that are not a person's name) for an author list as printed."""
    authors = re.sub(r"\([^)]*\)", "", authors)
    people, others = [], 0
    for token in re.split(r",|;|\band\b|&", authors):
        token = re.sub(r"\bet al\b\.?", "", token).strip(" .")
        if not token:
            continue
        found = person(token) or person(token + ".")
        if found:
            people.append(found)
        elif not people:
            return [], 1  # the list does not start with a person: an organisation or a project
        else:
            others += 1  # a group author, or a part that is not a name; left out
    return people, others


def citation_people(entry):
    """The people named as a source's authors, as (surname, initials) pairs, and its title.
    An author list that does not start with a person's name (an organisation, a project) gives
    no people; a group author within a list of people is left out."""
    if entry.get("authors"):
        people, _ = author_list(entry["authors"])
        return people, entry.get("title", "")
    text = entry.get("citation", "")
    # The authors end before the year in brackets, or, in citations that put the year later,
    # at the first full stop; whichever reads as names throughout is taken.
    readings = []
    m = YEAR_AFTER_AUTHORS.match(text)
    if m:
        readings.append((m.group(1), text[m.end():]))
    authors, _, rest = text.partition(". ")
    readings.append((authors, rest))
    best = None
    for authors, rest in readings:
        people, others = author_list(authors)
        if people and (best is None or others < best[1]):
            best = (people, others, rest.split(". ")[0])
    return (best[0], best[2]) if best else ([], readings[0][1].split(". ")[0])


def subject_of(key, entry, title):
    """The subject a source's authors are thanked under (a key of CREDIT_SUBJECTS)."""
    if entry.get("subject") in CREDIT_SUBJECTS:
        return entry["subject"]
    stem = REGISTRY_FILE.get(key, "")
    if stem in MATHS_FILES:
        return "maths"
    lowered = title.lower()
    for subject, words in SUBJECT_WORDS:
        if re.search(words, lowered):
            return subject
    return FILE_SUBJECT.get(stem, "bones")


def plain(text):
    """Text folded for sorting: accents dropped, case ignored."""
    return unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode().casefold()


def name_key(surname, initials):
    core = " ".join(w for w in surname.split(" ") if w.lower() not in PARTICLES) or surname
    return plain(core), plain(surname), initials


def shown_name(surname, initials):
    return " ".join(f"{initial}." for initial in initials) + " " + surname


def credited_people(sources):
    """{subject: set of (surname, initials)} over every source read at least to its record. A
    name printed with fewer initials in one citation than in another is taken as the same person
    when only one fuller form of it is found."""
    by_subject = {subject: set() for subject in CREDIT_SUBJECTS}
    for key, entry in sources.items():
        if entry.get("read") == "not read" or WITHHELD_URL.search(entry.get("url", "")):
            continue
        people, title = citation_people(entry)
        by_subject[subject_of(key, entry, title)].update(people)
    everyone = set().union(*by_subject.values())
    # One spelling per name: 'Van der Helm' and 'van der Helm' are one person.
    spellings = {}
    for surname, initials in everyone:
        spellings.setdefault((plain(surname), initials), []).append(surname)
    same = {(surname, initials): (min(spellings[(plain(surname), initials)],
                                      key=lambda s: (s[0].isupper(), s)), initials)
            for surname, initials in everyone}
    everyone = set(same.values())
    fuller = {}
    for surname, initials in everyone:
        longer = [other for other in everyone if plain(other[0]) == plain(surname)
                  and len(other[1]) > len(initials) and other[1][:len(initials)] == initials]
        if not longer:
            continue
        fullest = max(longer, key=lambda other: len(other[1]))
        # One person only if every fuller form is a shortening of the fullest.
        if all(fullest[1][:len(other[1])] == other[1] for other in longer):
            fuller[(surname, initials)] = fullest
    return {subject: {fuller.get(same[p], same[p]) for p in people} for subject, people in by_subject.items()}


def credited_organisations(sources):
    """[(credit_to, [(id, entry), ...])], sorted by credit_to, for every entry with credit fields."""
    groups = {}
    for key in sorted(sources):
        entry = sources[key]
        if entry.get("credit_to"):
            groups.setdefault(entry["credit_to"], []).append((key, entry))
    return sorted(groups.items(), key=lambda item: plain(item[0]))


def render_credits(sources):
    lines = [
        "# Credits and acknowledgements",
        "",
        "Kenoma is built on the work of the people and organisations named here. Each of them is "
        "cited where their work is used, and every citation is listed in [Sources](sources.md); "
        "this page thanks them together. It is generated from the source registry "
        "(`reference/sources/`) each time the book is built.",
        "",
        "## Organisations, projects and data",
        "",
        "The anatomy, data, models and software that the model and the laboratories use, with the "
        "credit line each asks for where it asks for one.",
        "",
    ]
    for credit_to, entries in credited_organisations(sources):
        if len(entries) == 1:
            key, entry = entries[0]
            lines.append(f"- **{credit_to}.** {entry['credit_for']} ([{key}](sources.md#{key}))")
            if entry.get("credit"):
                lines.append(f"  <br>*{entry['credit']}*")
            continue
        lines.append(f"- **{credit_to}.**")
        for key, entry in entries:
            lines.append(f"  - {entry['credit_for']} ([{key}](sources.md#{key}))")
            if entry.get("credit"):
                lines.append(f"    <br>*{entry['credit']}*")
    lines += [
        "",
        "The software shipped with the book, three.js, KaTeX and mdBook, is listed with its "
        "licences in [Data and model files](data.md#software-shipped-with-the-book).",
        "",
        "## Researchers",
        "",
        "The authors of the published work that the model and the book are built on, by subject. "
        "Names are given as the citations print them, which for most is with initials, and "
        "listed by surname. An author whose work bears on more than one subject is named under "
        "each. A source registered only as a lead, not yet read, is not counted, and a citation "
        "that shortens its author list (\"et al.\") names only the authors it prints.",
        "",
    ]
    for subject, people in credited_people(sources).items():
        names = sorted(people, key=lambda p: name_key(*p))
        lines += [f"### {CREDIT_SUBJECTS[subject]}", "",
                  ", ".join(shown_name(*p) for p in names) + ".", ""]
    CREDITS_PAGE.write_text("\n".join(lines), encoding="utf-8")


def render_lab_credits(sources):
    """book/src/labs/credits.js: for each source id a laboratory may cite, the credit lines it
    must then show ({id: [{to, line}]})."""
    found = {}
    for key, entry in sorted(sources.items()):
        if not entry.get("credit"):
            continue
        for cited in [key, *entry.get("credit_with", [])]:
            found.setdefault(cited, []).append({"to": entry["credit_to"], "line": entry["credit"], "source": key})
    LAB_CREDITS.write_text(
        "// Generated by tools/book/sources.py render from the registry's credit fields; do not edit.\n"
        "// For each source id a laboratory may cite, the credit lines the laboratory shows.\n"
        f"export default {json.dumps(found, ensure_ascii=False, indent=1, sort_keys=True)};\n",
        encoding="utf-8")


def check(sources):
    problems = []
    for chapter in sorted((ROOT / "book" / "src").rglob("*.md")):
        for key in LINK.findall(chapter.read_text(encoding="utf-8")):
            if key not in sources:
                problems.append(f"{chapter.relative_to(ROOT)}: unknown source id {key}")
    for folder in ("models", "reference"):
        for path in sorted((ROOT / folder).rglob("*.toml")):
            if REGISTRY in path.parents or "_staging" in path.parts:
                continue
            for key in DATA_ID.findall(path.read_text(encoding="utf-8")):
                if key not in sources:
                    problems.append(f"{path.relative_to(ROOT)}: unknown source id {key}")
    # Data tables name their source in a `source_id` column.
    for folder in ("models", "reference"):
        for path in sorted((ROOT / folder).rglob("*.csv")):
            if "_staging" in path.parts:
                continue
            with path.open(encoding="utf-8", newline="") as handle:
                reader = csv.DictReader(handle)
                if "source_id" not in (reader.fieldnames or []):
                    continue
                cells = {row["source_id"] or "" for row in reader}
            for cell in cells:
                for key in filter(None, (part.strip() for part in re.split(r"[;|]", cell))):
                    if key not in sources:
                        problems.append(f"{path.relative_to(ROOT)}: unknown source id {key}")
    problems += check_subjects(sources)
    problems += check_register(sources)
    return problems


def table_sources(path):
    """The source ids named in a table's `source_id` column."""
    with path.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        if "source_id" not in (reader.fieldnames or []):
            return None
        cells = {row["source_id"] or "" for row in reader}
    return {key for cell in cells for key in filter(None, (p.strip() for p in re.split(r"[;|]", cell)))}


def load_cohorts():
    cohorts, problems = {}, []
    for path in sorted(SUBJECTS.glob("*.toml")):
        for key, entry in tomllib.loads(path.read_text(encoding="utf-8")).items():
            if key in cohorts:
                problems.append(f"{path.relative_to(ROOT)}: cohort {key} is recorded twice")
            cohorts[key] = entry
    return cohorts, problems


def blank(value):
    return value is None or (isinstance(value, str) and not value.strip())


def value_problem(field, value):
    """Why `value` is not a valid entry for `field`, or None."""
    if field in ("subject_type", "method_class"):
        allowed = (SUBJECT_TYPES if field == "subject_type" else METHOD_CLASSES) + CODES
        if not isinstance(value, list) or not value:
            return "a non-empty list (a code goes in the list)"
        bad = [v for v in value if v not in allowed]
        return f"unknown {', '.join(map(str, bad))}" if bad else None
    if isinstance(value, str) and value in CODES:
        return None
    if field in ("n_subjects", "n_specimens"):
        if isinstance(value, bool) or not (isinstance(value, int) or (isinstance(value, str) and value.strip())):
            return "a whole number, a code or a short text"
        return None
    if field in QUANTITIES:
        if not isinstance(value, dict):
            return f"a code, or a table with {', '.join(QUANTITY_KEYS)}"
        missing = [k for k in QUANTITY_KEYS if k not in value]
        if missing:
            return f"missing {', '.join(missing)} (write a code where there is no value)"
        for k in QUANTITY_KEYS:
            v = value[k]
            if isinstance(v, bool) or not (isinstance(v, (int, float)) or v in CODES):
                return f"{k} must be a number or a code"
        return None
    if field == "sex":
        if not isinstance(value, dict) or "male" not in value or "female" not in value:
            return "a code, or a table with male and female"
        for k in ("male", "female"):
            v = value[k]
            if isinstance(v, bool) or not (isinstance(v, int) or v in CODES):
                return f"{k} must be a whole number or a code"
        return None
    if field in TEXTS:
        if isinstance(value, dict) and value:
            return None
        return None if isinstance(value, str) and value.strip() else "a code or a text"
    return None


def record_tables():
    """Every table that needs subject records, by the name records use for it."""
    tables = {path.stem: path for path in sorted(MEASUREMENTS.glob("*.csv"))}
    tables.update({f"joints/{path.stem}": path for path in sorted(JOINTS.glob("*.csv"))})
    return tables


def check_subjects(sources):
    """Every measurement and joint table has a subject and method record for each source it names."""
    cohorts, problems = load_cohorts()
    tables = record_tables()
    covered = set()
    for key, entry in cohorts.items():
        where = f"subjects {key}"
        missing = [field for field in COHORT_FIELDS if field not in entry or blank(entry[field])]
        if missing:
            problems.append(f"{where}: missing {', '.join(missing)}")
            continue
        if entry["source"] not in sources:
            problems.append(f"{where}: unknown source id {entry['source']}")
        if entry["read"] not in READ_LEVELS:
            problems.append(f"{where}: read must be one of {', '.join(READ_LEVELS)}")
        provenance = entry["provenance"]
        if not (provenance == "primary" or provenance.startswith("secondary")):
            problems.append(f"{where}: provenance must be 'primary' or begin 'secondary'")
        for field in COHORT_FIELDS:
            why = value_problem(field, entry[field])
            if why:
                problems.append(f"{where}: {field} must be {why}")
        for table in entry["tables"]:
            if table not in tables:
                problems.append(f"{where}: no measurement table {table}")
            covered.add((table, entry["source"]))
    for stem, path in tables.items():
        named = table_sources(path)
        if named is None:
            problems.append(f"{path.relative_to(ROOT)}: no source_id column")
            continue
        for key in sorted(named):
            if (stem, key) not in covered:
                problems.append(f"{path.relative_to(ROOT)}: no subject and method record for {key}")
    return problems


def flatten(data, prefix=""):
    """(key, value) for every leaf; an element of an array of tables is named by its `name` or `muscle`.

    Where two elements would share a name (a muscle with a footprint at each end), one that
    says which `end` it is gets that end after its name: `footprints[brachialis.origin]`."""
    for key, value in data.items():
        if isinstance(value, dict):
            yield from flatten(value, f"{prefix}{key}.")
        elif isinstance(value, list) and value and all(isinstance(v, dict) for v in value):
            labels = [element.get("name") or element.get("muscle") for element in value]
            for index, element in enumerate(value):
                label = labels[index] or str(index)
                if labels[index] and labels.count(labels[index]) > 1 and element.get("end"):
                    label = f"{label}.{element['end']}"
                yield from flatten(element, f"{prefix}{key}[{label}].")
        else:
            yield prefix + key, value


def numeric(value):
    if isinstance(value, bool):
        return False
    if isinstance(value, (int, float)):
        return True
    return isinstance(value, list) and bool(value) and all(numeric(v) for v in value)


def spec_parameters():
    """Every numeric value of models/arm/*spec.toml and of OTHER_PARAMETERS, as {'file:key': value}."""
    found = {}
    files = [(path, path.name) for path in sorted(MODELS.glob("*spec.toml"))]
    files += [(path, path.relative_to(ROOT / "models").as_posix()) for path in OTHER_PARAMETERS]
    for path, name in files:
        for key, value in flatten(tomllib.loads(path.read_text(encoding="utf-8"))):
            if numeric(value):
                found[f"{name}:{key}"] = value
    return found


def is_lab(key):
    return key.startswith(f"code:{LABS.relative_to(ROOT).as_posix()}/")


def weak_inputs(sources, labs=False):
    """(entry key, source id, why) for each model input read as an abstract or second-hand (I41);
    with labs=True, the same for the labs' constants instead (labs.toml), which are not model inputs."""
    entries, _, _, _ = load_register()
    weak = []
    for _, entry in entries:
        if is_lab(entry["key"]) != labs:
            continue
        for candidate in entry.get("candidates", []):
            if not candidate.get("used"):
                continue
            source = candidate.get("source", "")
            depth = sources.get(source, {}).get("read")
            text = " ".join(str(candidate.get(k, "")) for k in ("value", "subjects", "note"))
            if depth != "full":
                weak.append((entry["key"], source, f"read: {depth}"))
            elif SECOND_HAND.search(text):
                weak.append((entry["key"], source, "second-hand"))
    return weak


def weak_summary(weak, what="model inputs"):
    keys = {key for key, _, _ in weak}
    abstract = {key for key, _, why in weak if why != "second-hand"}
    return (f"{len(keys)} {what} rest on a source read less than in full ({len(abstract)}) "
            f"or second-hand ({len(keys - abstract)}); see `sources.py register` (issue I41)")


def load_register():
    entries, findings, gaps, problems = [], [], [], []
    for path in sorted(REGISTER.glob("*.toml")):
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        for entry in data.get("parameter", []):
            entries.append((path, entry))
        findings += [(path, f) for f in data.get("finding", [])]
        gaps += [(path, g) for g in data.get("gap", [])]
    return entries, findings, gaps, problems


def wildcard(key):
    """A register key with `*` standing for any run of characters; everything else literal."""
    return re.compile("^" + ".*".join(re.escape(part) for part in key.split("*")) + "$")


def same(a, b):
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(same(x, y) for x, y in zip(a, b))
    if numeric(a) and numeric(b) and not isinstance(a, list) and not isinstance(b, list):
        return abs(a - b) <= 1e-12 * max(1.0, abs(a), abs(b))
    return False


def doc_above(lines, index):
    """The doc comment (/// lines, attributes skipped) directly above line `index`."""
    block, j = [], index - 1
    while j >= 0 and (lines[j].strip().startswith("//") or lines[j].strip().startswith("#[")):
        if lines[j].strip().startswith("///"):
            block.insert(0, lines[j].strip()[3:].strip())
        j -= 1
    return " ".join(block), j


def cites(text, ids):
    return bool(YEAR.search(text)) or any(t.rstrip(".") in ids for t in TOKEN.findall(text))


def lab_constants(sources):
    """{'code:<path>::<name>'} for every lab constant that cites a source (see LABS above)."""
    ids = set(sources)
    found = set()
    for path in sorted(LABS.rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        rel = path.relative_to(ROOT).as_posix()
        module = []  # (indent, name, doc) of the inline modules open at this line
        for i, line in enumerate(lines):
            while module and line.strip() == "}" and len(line) - len(line.lstrip()) == module[-1][0]:
                module.pop()
            m = LAB_MOD.match(line)
            if m and not line.rstrip().endswith("}"):
                module.append((len(m.group(1)), m.group(2), doc_above(lines, i)[0]))
                continue
            m = LAB_CONST.match(line)
            if not m or m.group(3).strip().startswith("&"):
                continue
            indent = len(m.group(1))
            inside = module[-1] if module and module[-1][0] < indent else None
            if indent and not (inside and indent == inside[0] + 4):
                continue  # a constant of a function or an impl block
            own, j = doc_above(lines, i)
            text = [own]
            while not own and j >= 0 and LAB_CONST.match(lines[j]):  # the head of its run
                own, j = doc_above(lines, j)
                text.append(own)
            k, definition = i, []
            while k < len(lines):
                definition.append(lines[k])
                if ";" in lines[k]:
                    break
                k += 1
            text.append(" ".join(definition))
            if inside:
                text.append(inside[2])
            if cites(" ".join(text), ids):
                name = f"{inside[1]}.{m.group(2)}" if inside else m.group(2)
                found.add(f"code:{rel}::{name}")
    return found


def check_register(sources):
    """Every numeric spec parameter is in the register with its current value and a stated derivation."""
    entries, findings, gaps, problems = load_register()
    parameters = spec_parameters()
    cohorts, _ = load_cohorts()
    keys = set()
    matched = set()
    for path, entry in entries:
        key = entry.get("key", "?")
        where = f"{path.relative_to(ROOT)}: {key}"
        if key in keys:
            problems.append(f"{where}: registered twice")
        keys.add(key)
        missing = [field for field in PARAMETER_FIELDS if field not in entry or blank(entry[field])]
        if missing:
            problems.append(f"{where}: missing {', '.join(missing)}")
            continue
        if entry["derivation"] not in DERIVATIONS:
            problems.append(f"{where}: derivation must be one of {', '.join(DERIVATIONS)}")
        if entry["evidence"] not in EVIDENCE:
            problems.append(f"{where}: evidence must be one of {', '.join(EVIDENCE)}")
        for candidate in entry.get("candidates", []):
            gone = [field for field in CANDIDATE_FIELDS if blank(candidate.get(field))]
            if gone:
                problems.append(f"{where}: a candidate lacks {', '.join(gone)}")
            elif candidate["source"] not in sources:
                problems.append(f"{where}: unknown source id {candidate['source']}")
            cohort = candidate.get("cohort")
            if cohort and cohort not in cohorts:
                problems.append(f"{where}: unknown cohort {cohort}")
        if key.startswith("code:"):
            file, _, name = key[5:].partition("::")
            target = ROOT / file
            if not target.is_file() or name.split(".")[0] not in target.read_text(encoding="utf-8"):
                problems.append(f"{where}: no {name} in {file}")
            continue
        hits = [k for k in parameters if wildcard(key).match(k)] if "*" in key else ([key] if key in parameters else [])
        if not hits:
            problems.append(f"{where}: not a numeric parameter of models/arm/*spec.toml or models/anthropometry/segments.toml")
        if "*" not in key and hits and not same(entry["value"], parameters[key]):
            problems.append(f"{where}: register holds {entry['value']!r}, the spec {parameters[key]!r}")
        matched.update(hits)
    for key in sorted(set(parameters) - matched):
        problems.append(f"{REGISTER.relative_to(ROOT)}: parameter {key} is not in the register")
    cited = lab_constants(sources)
    lab_prefix = f"code:{LABS.relative_to(ROOT).as_posix()}/"
    for key in sorted(cited - keys):
        problems.append(f"{REGISTER.relative_to(ROOT)}: lab constant {key} cites a source and is not in the register")
    for key in sorted(k for k in keys if k.startswith(lab_prefix) and k not in cited):
        problems.append(f"{REGISTER.relative_to(ROOT)}: {key} is not a lab constant that cites a source")
    for path, item in findings + gaps:
        for key in item.get("parameters", []):
            if key not in keys:
                problems.append(f"{path.relative_to(ROOT)}: names unregistered parameter {key}")
    for path, finding in findings:
        where = f"{path.relative_to(ROOT)}: finding {finding.get('id', '?')}"
        proposal = finding.get("proposal")
        if not isinstance(proposal, dict):
            problems.append(f"{where}: no derivation proposal")
            continue
        gone = [field for field in PROPOSAL_FIELDS if blank(proposal.get(field))]
        if gone:
            problems.append(f"{where}: proposal lacks {', '.join(gone)}")
        elif proposal["status"] != PROPOSAL_STATUS and not (
            DECIDED_STATUS.match(proposal["status"]) or PROPOSAL_OUTCOME.match(proposal["status"])
        ):
            problems.append(
                f"{where}: proposal status must be {PROPOSAL_STATUS!r} or say what a "
                "modelling round decided and when ('applied, YYYY-MM-DD: ...', "
                "'kept ...', 'superseded by <decision>, YYYY-MM-DD ...' or 'open YYYY-MM-DD ...')"
            )
    return problems


def status(field, value):
    """'value', or the code a field holds in place of one."""
    if isinstance(value, str) and value in CODES:
        return value
    if field in QUANTITIES and isinstance(value, dict):
        parts = [value.get(k) for k in QUANTITY_KEYS]
        if any(not (isinstance(v, str) and v in CODES) for v in parts):
            return "value"
        return value.get("mean") if value.get("mean") in CODES else parts[0]
    if field == "sex" and isinstance(value, dict):
        if any(not (isinstance(value.get(k), str) and value.get(k) in CODES) for k in ("male", "female")):
            return "value"
        return value.get("male")
    if field in ("subject_type", "method_class") and isinstance(value, list):
        return "value" if any(v not in CODES for v in value) else value[0]
    return "value"


def subjects_summary():
    cohorts, _ = load_cohorts()
    tables = sorted(record_tables())
    sources = {e["source"] for e in cohorts.values()}
    print(f"{len(cohorts)} records over {len(sources)} sources and {len(tables)} tables")
    fields = ("n_subjects", "n_specimens", "subject_type", *QUANTITIES, "sex", *TEXTS, "method_class")
    head = f"{'field':18} {'records: value':>15} " + " ".join(f"{c:>14}" for c in CODES)
    print(head + f" {'sources w/ value':>17} {'tables all/some/none':>21}")
    for field in fields:
        counts = {"value": 0, **{c: 0 for c in CODES}}
        valued_sources, by_table = set(), {t: [] for t in tables}
        for entry in cohorts.values():
            state = status(field, entry.get(field))
            counts[state] = counts.get(state, 0) + 1
            if state == "value":
                valued_sources.add(entry["source"])
            for table in entry.get("tables", []):
                if table in by_table:
                    by_table[table].append(state == "value")
        every = sum(1 for v in by_table.values() if v and all(v))
        some = sum(1 for v in by_table.values() if any(v) and not all(v))
        none = sum(1 for v in by_table.values() if not any(v))
        print(f"{field:18} {counts['value']:>15} " + " ".join(f"{counts[c]:>14}" for c in CODES)
              + f" {len(valued_sources):>17} {f'{every}/{some}/{none}':>21}")
    for field in ("subject_type", "method_class"):
        tally = {}
        for entry in cohorts.values():
            for v in entry.get(field, []):
                tally[v] = tally.get(v, 0) + 1
        print(f"{field}: " + "; ".join(f"{k} {n}" for k, n in sorted(tally.items(), key=lambda kv: -kv[1])))


def register_summary(sources):
    entries, findings, gaps, _ = load_register()
    tally, files, evidence = {}, {}, {}
    for path, entry in entries:
        tally[entry.get("derivation")] = tally.get(entry.get("derivation"), 0) + 1
        evidence[entry.get("evidence")] = evidence.get(entry.get("evidence"), 0) + 1
        file = entry["key"].split(":")[0] if not entry["key"].startswith("code:") else "code"
        files[file] = files.get(file, 0) + 1
    print(f"{len(entries)} entries covering {len(spec_parameters())} spec parameters; {len(findings)} findings; {len(gaps)} gaps")
    print("by file: " + "; ".join(f"{k} {v}" for k, v in sorted(files.items())))
    print("by derivation: " + "; ".join(f"{k} {v}" for k, v in sorted(tally.items(), key=lambda kv: -kv[1])))
    print("by evidence: " + "; ".join(f"{k} {v}" for k, v in sorted(evidence.items(), key=lambda kv: -kv[1])))
    weak = weak_inputs(sources)
    print(weak_summary(weak) + ":")
    for key, source, why in weak:
        print(f"  {key}  <-  {source} ({why})")
    weak = weak_inputs(sources, labs=True)
    print(weak_summary(weak, "lab constants") + ":")
    for key, source, why in weak:
        print(f"  {key}  <-  {source} ({why})")


def main():
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    sources, problems = load()
    if problems:
        sys.exit("\n".join(problems))
    if command == "render":
        render(sources)
    elif command == "check":
        problems += check(sources)
        extra, extra_problems = load_extra(sources)
        problems += extra_problems
        problems += check_withheld(extra, sources)
    elif command == "ids":
        print("\n".join(sorted(sources)))
        return
    elif command == "subjects":
        subjects_summary()
        return
    elif command == "register":
        register_summary(sources)
        return
    elif command == "licences":
        print("\n".join(closed_report(sources, listing=True)))
        return
    else:
        sys.exit(__doc__)
    if problems:
        sys.exit("\n".join(problems))
    if command == "check":
        print(f"report: {weak_summary(weak_inputs(sources))}")
        print("\n".join(restricted_report(sources)))
        print("\n".join(closed_report(sources)))
        local = EXTRA.relative_to(ROOT)
        print(f"local: {len(extra)} entries in {local} ok" if EXTRA.is_file() else f"local: no {local} (optional)")
    print(f"{command}: {len(sources)} sources ok")


if __name__ == "__main__":
    main()
