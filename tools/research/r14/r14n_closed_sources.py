"""R14n sections 1, 2 and 4: registry sources with no open licence, their committed rows, and treatments.

Cleaned and merged from the round's five scratch scripts (`closed.py`, `summ.py`, `rows.py`,
`plan.py`, `final.py`); the rules are unchanged. R14n was written at commit 5f0b1479 and the
repository has changed since (R11's withdrawals, new tables), so by default the script reads that
commit's tree straight from git objects (`git ls-tree`, `git cat-file`): no checkout, nothing
written. Inputs: reference/sources/*.toml (licences), every tracked CSV under reference/measurements
and reference/joints (rows), and the tracked models/, crates/, book/src/, reference/joints/
attachments.md and reference/muscle-models/ texts (dependents), all at that commit.

Method (report section 1):
- licence class from each registry entry's `licence` text: empty -> unknown; R11's RESTRICTED
  pattern -> restricted; "not stated", "none printed", "closed", "not open", "no licence" -> closed
  if it mentions copyright/publisher/closed, else unknown; CC BY without NC, CC0, Apache, MIT, BSD,
  MPL, GPL, public domain -> open; copyright, all rights reserved, publisher, proprietary -> closed;
  else unknown. Thirteen entries set by hand to mixed.
- rows: every CSV row whose source_id (split on ';' and '|') names the source; derived / cited
  fact / unclassified by the check's patterns; "transcribed" when four or more rows of one source in
  one file share a table or figure number in `locator`.
- dependents: "read by test" through the table readers listed in READ (row filters for ettema1998,
  freylaw2012 and murray2000 table 3); else register/spec/test/lab/crate/report/book when one of the
  row's value-type numbers (two or more significant digits) appears within +-6 lines of the source
  id; else unused.
- treatment: licence found open (3 sources) -> no change; derived -> keep; cited fact -> keep;
  not transcribed -> keep and mark cited fact; transcribed and unused -> move local; else keep as
  cited fact.

Command (from the repository root; about a minute):

    python3 -I tools/research/r14/r14n_closed_sources.py              # tree of 5f0b1479
    python3 -I tools/research/r14/r14n_closed_sources.py --commit HEAD

Expected at 5f0b1479: the class counts (open 255, restricted 148, closed 314, unknown 616, mixed 13),
section 2's table (943 entries, 527 with rows, 3,251 rows, 89 named with no rows, 327 not named),
section 4's treatment table, and the summary's side counts; each compared with the report.
"""
import collections
import csv
import io
import os
import re
import subprocess
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))


class Tree:
    """Read-only view of one commit's tracked files."""

    def __init__(self, commit):
        self.commit = commit
        out = subprocess.run(["git", "ls-tree", "-r", "-z", "--name-only", commit], cwd=ROOT,
                             capture_output=True, check=True).stdout.decode()
        self.files = [t for t in out.split("\0") if t]
        self.proc = subprocess.Popen(["git", "cat-file", "--batch"], cwd=ROOT,
                                     stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.cache = {}

    def read(self, path):
        if path not in self.cache:
            self.proc.stdin.write(f"{self.commit}:{path}\n".encode())
            self.proc.stdin.flush()
            head = self.proc.stdout.readline().split()
            if len(head) < 3 or head[1] != b"blob":
                raise FileNotFoundError(path)
            size = int(head[2])
            data = self.proc.stdout.read(size)
            self.proc.stdout.read(1)
            self.cache[path] = data.decode("utf-8", errors="replace")
        return self.cache[path]

    def csv_rows(self, path):
        return list(csv.DictReader(io.StringIO(self.read(path), newline="")))


RESTRICTED = re.compile(r"\bBY-(?:NC-)?SA\b|\bBY-NC\b|share-?alike|non-?commercial", re.I)
DERIVED = re.compile(r"computed by us|computed here|our arithmetic|our conversion|counted by us|summari[sz]ed", re.I)
CITED = re.compile(r"^\s*cited fact\b", re.I)
NEG = re.compile(r"^\s*(not stated|none printed|not captured|closed|not open|no licence|not stated as open)", re.I)
OPEN = re.compile(r"\bCC[ -]?BY\b(?!-N)|\bCC0\b|Creative Commons Attribution(?! Non)(?!-Non)|\bApache\b|\bMIT\b|"
                  r"\bBSD\b|public domain|\bMPL\b|\bGPL\b|\bLGPL\b|\bZlib\b", re.I)
CLOSED = re.compile(r"copyright|all rights reserved|\(c\)|©|closed|publisher|proprietary|subscription", re.I)
MIXED = {"dsem-simtk", "gibney2010", "hu2018", "hu2020", "huang2018", "jakob2015", "chen2024-abs-eigen", "lee2025cts",
         "tritet-3.4", "fukuda2024", "modenese2020", "lindemann2025", "noetscher2021"}
OPEN_NOW = {"seth2019", "gill2020", "moromizato2016"}  # licence found open (section 7)

READ = {  # table stem -> the test reader (as read in the round)
    "a_ackland2008_table1_shoulder_moment_arm_extrema": "atlas_shoulder.rs:179",
    "a_ettema1998_table2_elbow_forearm_moment_arms": "atlas_forearm.rs:401",
    "a_garland2018_table1_wrist_moment_arms": "atlas_forearm.rs:295",
    "a_gonzalez1997_fig3_experimental_wrist_moment_arms": "atlas_forearm.rs:355",
    "a_haugstvedt2001_fig3_forearm_rotation_moment_arms": "atlas_forearm.rs:514",
    "a_murray2000_table2_elbow_muscle_summary": "muscle_stages.rs:294; muscle.rs:618",
    "a_murray2000_text_values": "atlas_arm.rs:248; muscle_stages.rs:299",
    "a_murray2002_table3_peak_moment_arms": "atlas_arm.rs:122; arm_part.rs:394; arm.rs:780",
    "b_gonzalez1997_table1_model_wrist_moment_arms": "atlas_forearm.rs:556",
    "b_holzbaur2005_table1_muscle_parameters": "atlas_forearm.rs:555,1236; muscle_stages.rs; muscle_anatomy.rs:129; report.rs:268",
    "b_holzbaur2007vol_table2_muscle_volumes_pcsa": "atlas_forearm.rs:1390; muscle_anatomy.rs:468; report.rs:267",
    "b_murray2000_table3_published_architecture": "muscle_anatomy.rs:148",
    "b_specific_tension_used_by_models": "muscle_anatomy.rs:136",
    "c_buchanan1995_text_values": "muscle_stages.rs:344",
    "c_decostre2015_table1_wrist_torque_by_age_sex": "atlas_forearm.rs:902",
    "c_delp1996_wrist_isometric_moments": "atlas_forearm.rs:651",
    "c_freylaw2012_table1_subjects": "atlas_arm.rs:319; muscle_dynamics.rs:501; arm.rs:900",
    "c_freylaw2012_table4_5_elbow_torque_angle_velocity": "atlas_arm.rs:326; muscle_dynamics.rs:510; arm.rs:910",
    "c_holzbaur2007mom_table1_max_isometric_moments": "atlas_arm.rs:373; atlas_shoulder.rs:383; atlas_forearm.rs:791; muscle_stages.rs:367; arm_part.rs:862",
    "c_ikeda2025_text_wrist_maximum_torque": "atlas_forearm.rs:863",
    "c_napper2023_tables3_6_ladelfa_plewa_wrist_strength": "atlas_forearm.rs:864",
    "c_seo2008_wrist_strength_by_sex_and_grip": "atlas_forearm.rs:862",
    "c_yoshii2015_text_wrist_torque_by_forearm_rotation": "atlas_forearm.rs:861",
    "d_multi_tendon_properties": "muscle_stages.rs:919; muscle.rs:706",
    "d_smart2021_text_elongation_force": "muscle_stages.rs:957",
    "d_ward2006_table1_digital_flexor_tendons": "muscle.rs:697",
    "e_multi_muscle_dynamics_human_round3": "muscle_dynamics.rs:244",
    "f_hallock2018_biceps_csa_deformation": "tissue_lift.rs:1481 (ignored)",
    "f_nelson2016_fascicle_length_vs_elbow": "tissue_lift.rs:1483 (ignored); muscle_stages.rs:1009",
    "f_pappas2002_biceps_shortening": "tissue_lift.rs:1482 (ignored); muscle_stages.rs:1049",
    "f_rudroff2008_elbow_flexor_thickness_fatigue": "tissue_lift.rs:1479 (ignored)",
    "f_stevens2014_table1_anconeus_architecture": "atlas_forearm.rs:1196",
    "h_joint_axes_and_frames": "real_elbow.rs:280",
    "h_latissimus_dorsi_seth2019": "atlas_forearm.rs:1361",
    "h_multi_sarcomere_and_latissimus_round3": "atlas_forearm.rs:1101 (by quantity)",
    "h_sarcomere_lengths_in_situ": "atlas_shoulder.rs:318; atlas_forearm.rs:1073",
    "i_elbow_ligament_validation": "validation_row never called (ligament_solids.rs:490)",
    "j_real_elbow": "real_elbow.rs:89 published(key)",
    "ligaments": "muscle_leverage.rs:1264 (by quantity)",
}


def lic_class(text):
    if not text.strip():
        return "unknown"
    if RESTRICTED.search(text):
        return "restricted"
    if NEG.search(text):
        return "closed" if CLOSED.search(text) else "unknown"
    if OPEN.search(text):
        return "open"
    if CLOSED.search(text):
        return "closed"
    return "unknown"


def figtab(loc):
    m = re.search(r"\b(fig(?:ure)?\.?|table|tab\.)\s*([0-9IVXLivxl]+)", loc, re.I)
    if not m:
        return None
    kind = "fig" if m.group(1).lower().startswith("fig") else "table"
    roman = dict(I=1, II=2, III=3, IV=4, V=5, VI=6, VII=7, VIII=8, IX=9, X=10)
    num = m.group(2).upper()
    return f"{kind} {roman.get(num, num)}"


def stem(t):
    return t.rsplit("/", 1)[1][:-4]


def registry(T):
    src = {}
    for f in sorted(t for t in T.files if re.match(r"reference/sources/[^/]+\.toml$", t)):
        for k, v in tomllib.loads(T.read(f)).items():
            if isinstance(v, dict):
                src[k] = dict(licence=v.get("licence", ""))
    for k, v in src.items():
        v["class"] = "mixed" if k in MIXED else lic_class(v["licence"])
    return src


def table_rows(T):
    tables = [t for t in T.files if re.match(r"reference/(measurements|joints)/[^/]+\.csv$", t)]
    rows = collections.defaultdict(list)
    for t in tables:
        for i, r in enumerate(T.csv_rows(t), start=2):
            text = " ".join(r.get(x) or "" for x in ("quantity", "locator", "note", "notes"))
            kind = ("derived" if DERIVED.search(text) else
                    "cited fact" if any(CITED.match(r.get(x) or "") for x in ("note", "notes")) else "unclassified")
            for key in filter(None, (p.strip() for p in re.split(r"[;|]", r.get("source_id") or ""))):
                rows[key].append(dict(table=t, line=i, kind=kind, locator=(r.get("locator") or "").strip()))
    return tables, rows


AREAS = {"models": "models/", "book": "book/src/", "crates": "crates/", "joints-md": "reference/joints/attachments.md",
         "muscle-models": "reference/muscle-models/", "opensim": "reference/opensim/", "staging": None,
         "education": "education/", "subjects": "reference/measurements/subjects/"}


def area(t):
    if "/_staging/" in t:
        return "staging"
    for a, p in AREAS.items():
        if p and t.startswith(p):
            return a
    return "other"


def mentions(T, cand):
    """Where each candidate id is named outside the registry and the data tables (closed.py)."""
    texts = {}
    for t in T.files:
        if t.startswith("reference/sources/") or t.startswith("docs/"):
            continue
        if not re.search(r"\.(rs|md|toml|csv|py|js|json|lean|txt|html|sh|yaml|yml)$", t):
            continue
        if re.match(r"reference/(measurements|joints)/", t) and t.endswith(".csv"):
            continue
        texts[t] = T.read(t)
    out = {}
    for k in cand:
        pat = re.compile(r"(?<![\w-])" + re.escape(k) + r"(?![\w-])")
        ment = collections.defaultdict(list)
        for t, s in texts.items():
            if k in s and pat.search(s):
                ment[area(t)].append(t)
        out[k] = ment
    return out


def deps_of_source(ment, rs):
    """summ.py's dependents of a whole source."""
    m = ment
    models = m.get("models", [])
    deps = []
    if any("register/" in x for x in models):
        deps.append("register")
    if any("spec.toml" in x or (x.startswith("models/arm/") and x.endswith(".json")) for x in models):
        deps.append("spec")
    if any(stem(r["table"]) in READ for r in rs):
        deps.append("reader")
    if any("/tests/" in x for x in m.get("crates", [])):
        deps.append("test")
    if any("/src/" in x for x in m.get("crates", [])):
        deps.append("crate-src")
    if any("report.md" in x for x in models):
        deps.append("report")
    for a in ("book", "joints-md", "muscle-models"):
        if m.get(a):
            deps.append(a)
    return deps


NUM = re.compile(r"(?<![\w.])-?\d+(?:\.\d+)?(?![\w])")
VALCOL = re.compile(r"value|mean|_orig$|moment_arm|torque|length|pcsa|volume|thickness|mass|ratio", re.I)


def sig(tok):
    return len(tok.lstrip("-").replace(".", "").lstrip("0")) >= 2


def where(t):
    if "/register/" in t:
        return "register"
    if t.endswith("spec.toml"):
        return "spec"
    if t.endswith("report.md"):
        return "report"
    if t.startswith("crates/") and "/tests/" in t:
        return "test"
    if t.startswith("crates/biomech_labs/src"):
        return "lab"
    if t.startswith("crates/"):
        return "crate"
    if t.startswith("book/"):
        return "book"
    return "other"


def row_dependents(T, cand, rows):
    """rows.py: which places print a row's number near the source id."""
    search = [t for t in T.files if re.match(r"(models/arm/(register/.*\.toml|.*-spec\.toml|spec\.toml|.*report\.md)|"
                                               r"crates/.*\.rs|book/src/.*\.md|reference/joints/attachments\.md|"
                                               r"reference/muscle-models/.*)$", t)]
    texts = {t: T.read(t) for t in search}
    lines = {t: s.split("\n") for t, s in texts.items()}
    out = []
    for k in cand:
        pat = re.compile(r"(?<![\w-])" + re.escape(k) + r"(?![\w-])")
        win = collections.defaultdict(set)
        for t, s in texts.items():
            if k not in s:
                continue
            L = lines[t]
            for i, ln in enumerate(L):
                if k in ln and pat.search(ln):
                    for j in range(max(0, i - 6), min(len(L), i + 7)):
                        for tok in NUM.findall(L[j]):
                            win[tok].add(t)
        for r in rows.get(k, []):
            row = T.csv_rows(r["table"])[r["line"] - 2]
            toks = set()
            for c, val in row.items():
                if c and VALCOL.search(c) and not re.search(r"unit|angle|velocity|flexion|^n$|sd|spread", c) and val:
                    toks |= {x for x in NUM.findall(val) if sig(x)}
            hits = {h for x in toks for h in win.get(x, ())}
            out.append(dict(r, source_id=k, dependents={where(h) for h in hits}, reader=READ.get(stem(r["table"]), ""),
                            row=row))
    return out


def used_by_filter(r):
    t = r["table"].rsplit("/", 1)[1]
    x = r["row"]
    if t.startswith("a_ettema1998"):
        return (x["motion"] == "forearm pronation-supination" and x["joint_angle_orig"] in ("-30", "0", "30") and
                x["muscle"] in {"biceps brachii long head", "biceps brachii short head", "pronator teres",
                                "pronator quadratus", "supinator", "brachioradialis"})
    if t.startswith("c_freylaw2012_table4_5"):
        return x["contraction"] == "isometric" and x["sex"] == "male"
    if t.startswith("b_murray2000_table3"):
        return x["muscle"] == "biceps brachii long head" and x["study_as_printed"].startswith("this study")
    return None


def dependency(r):
    rd = r["reader"]
    if rd and not re.search(r"never called|by quantity|published\(key\)", rd):
        f = used_by_filter(r)
        if f is None or f:
            return "read by test"
    for c in ["register", "spec", "test", "lab", "crate", "report", "book"]:
        if c in r["dependents"]:
            return c
    return "unused"


def treatment(r, dp):
    if r["source_id"] in OPEN_NOW:
        return "no change (licence found open)"
    if r["kind"] == "derived":
        return "keep (already derived or summarised)"
    if r["kind"] == "cited fact":
        return "keep (already marked cited fact)"
    if not r["transcribed"]:
        return "keep, mark cited fact"
    if dp == "unused":
        return "move local"
    return "keep as cited fact (transcribed, depended on)"


PRINTED_TREATMENT = {  # rows, sources, read by test, register/spec/book (any other dependency), unused
    "keep, mark cited fact": ("1329", "498", "210", "246", "873"),
    "keep as cited fact (transcribed, depended on)": ("742", "39", "426", "316", "0"),
    "move local": ("882", "40", "0", "0", "882"),
    "keep (already derived or summarised)": ("122", "33", "3", "31", "88"),
    "keep (already marked cited fact)": ("29", "2", "23", "3", "3"),
    "no change (licence found open)": ("147", "3", "38", "28", "81"),
}


def main():
    commit = "5f0b1479"
    if len(sys.argv) > 2 and sys.argv[1] == "--commit":
        commit = sys.argv[2]
    T = Tree(commit)
    print(f"tree {commit}: {len(T.files)} tracked files")
    src = registry(T)
    tables, rows = table_rows(T)
    cls = collections.Counter(v["class"] for v in src.values())
    print("-- section 2 / the answer: registry by licence class")
    check("registry entries", len(src), "1346")
    for c, p in [("open", "255"), ("restricted", "148"), ("closed", "314"), ("unknown", "616"), ("mixed", "13")]:
        check(f"class {c}", cls[c], p)
    cand = [k for k, v in src.items() if v["class"] in ("closed", "unknown", "mixed")]
    check("closed + unknown + mixed", len(cand), "943")
    for k in cand:  # transcribed: four or more rows of one source in one file share a table or figure
        rs = rows.get(k, [])
        groups = collections.Counter((r["table"], figtab(r["locator"])) for r in rs if figtab(r["locator"]))
        for r in rs:
            g = figtab(r["locator"])
            r["transcribed"] = bool(g and groups[(r["table"], g)] >= 4)
    ment = mentions(T, cand)
    with_rows = {c: sum(1 for k in cand if src[k]["class"] == c and rows.get(k)) for c in ("closed", "unknown", "mixed")}
    for c, p in [("closed", "155"), ("unknown", "370"), ("mixed", "2")]:
        check(f"{c} sources with rows", with_rows[c], p)
    check("sources with rows", sum(with_rows.values()), "527")
    nrows = sum(len(rows.get(k, [])) for k in cand)
    check("their committed rows", nrows, "3251")
    norows = [k for k in cand if not rows.get(k)]
    named = [k for k in norows if deps_of_source(ment[k], [])]
    check("named in models, crates or book, no rows", len(named), "89")
    check("not named at all", len(norows) - len(named), "327")
    check("named in the committed staging trees", sum(1 for k in cand if ment[k].get("staging")), "243")
    note(f"R11's 847 rows x 4 = {4 * 847}; 3,251 / 847 = {3251 / 847:.2f} ('about four times')")

    print("-- section 4: counts by treatment")
    R = row_dependents(T, cand, rows)
    counts = collections.defaultdict(collections.Counter)
    srcs = collections.defaultdict(set)
    for r in R:
        dp = dependency(r)
        tr = treatment(r, dp)
        r["treatment"] = tr
        counts[tr][dp] += 1
        srcs[tr].add(r["source_id"])
    for tr, (p_rows, p_src, p_read, p_dep, p_unused) in PRINTED_TREATMENT.items():
        c = counts[tr]
        total = sum(c.values())
        check(f"{tr}: rows", total, p_rows)
        check(f"{tr}: sources", len(srcs[tr]), p_src)
        check(f"{tr}: read by a test", c["read by test"], p_read)
        check(f"{tr}: register/spec/book match", total - c["read by test"] - c["unused"], p_dep)
        check(f"{tr}: unused", c["unused"], p_unused)
    check("all treatments: rows", len(R), "3251")
    print("-- the answer and section 4: side counts")
    by_src = collections.defaultdict(set)
    for r in R:
        by_src[r["source_id"]].add(r["treatment"])
    gone = sorted(k for k, t in by_src.items() if t == {"move local"})
    check("sources left with no committed row", len(gone), "5")
    note(", ".join(gone))
    cited = collections.Counter(r["source_id"] for r in R if r["kind"] == "cited fact")
    check("haugstvedt2001 rows already cited fact", cited["haugstvedt2001"], "23")
    check("lieber1997acta rows already cited fact", cited["lieber1997acta"], "6")
    moved = collections.Counter(r["table"] for r in R if r["treatment"] == "move local")
    header_only = sorted(t for t, n in moved.items() if n == len(T.csv_rows(t)))
    check("table files left with a header only", len(header_only), "4")
    note(", ".join(os.path.basename(t) for t in header_only))
    et = [r for r in R if r["source_id"] == "ettema1998"]
    check("ettema1998 rows", len(et), "414")
    check("ettema1998 rows read by the test", sum(dependency(r) == "read by test" for r in et), "90")
    check("ettema1998 rows moved local", sum(r["treatment"] == "move local" for r in et), "297")
    fl = [r for r in R if r["source_id"] == "freylaw2012" and "table4_5" in r["table"]]
    check("freylaw2012 table 4-5 rows", len(fl), "120")
    check("freylaw2012 rows read by the test", sum(dependency(r) == "read by test" for r in fl), "10")
    mu = [r for r in R if r["source_id"] == "murray2000" and "table3" in r["table"]]
    check("murray2000 table 3 rows", len(mu), "46")
    check("murray2000 table 3 rows read by the test", sum(dependency(r) == "read by test" for r in mu), "1")
    staging = [t for t in T.files if t.startswith("reference/_staging/") or t.startswith("models/_staging/")]
    check("committed files in the staging trees", len(staging), "401")
    T.proc.stdin.close()
    summary()


if __name__ == "__main__":
    main()
