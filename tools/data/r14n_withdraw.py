#!/usr/bin/env python3
"""Apply report R14n's "move local" items (N5-N52): the 882 transcribed rows of closed or
unknown-licence sources that nothing in the model, its tests or the register uses.

    python3 tools/data/r14n_withdraw.py            check and show what would be done
    python3 tools/data/r14n_withdraw.py --apply    do it

Approved by the owner on 2026-11-18. The change list is the CSV block at the end of
docs/plans/accurate-arm-baseline/reports/r14n-closed-licence-sources.md: each "move local"
item names a source, a table and the table's line numbers (header = line 1) as R14n read them
at 5f0b1479. None of those 40 tables changed between 5f0b1479 and the commit this was applied
to, so the line numbers still hold; the script checks that instead of assuming it.

Checks, before anything is written (any failure stops the script):

- every listed line still names the source in its `source_id`;
- R14n's own classification, rerun on the committed tree at HEAD
  (tools/research/r14/r14n_closed_sources.py), still gives every listed row the treatment
  "move local": no test reader with a matching filter, and no number of the row printed within
  six lines of the source id in the register, a spec, a crate, a report or the book. This is the
  repeatable part of the hand check R14n asked for. On 2026-11-18 it flagged 14 rows, because of
  text written after R14n; each was read (KEEP and COINCIDENCE below): 3 vidt2012 volume rows
  printed in the book stay committed, marked "cited fact", and the other 11 move. So 879 of the
  882 rows move. The rest of the hand check (a look at the readers of the tables) is recorded in
  docs/plans/accurate-arm-baseline/reports/records-round-r18.md.

What is written:

- the rows are cut from the committed tables (a table may be left with its header only; its
  file stays, because subject records name it);
- each source gets one local entry, `<source>-tables`, in the git-ignored
  reference/sources/extra-citations, with each withdrawn row's original line in `row` (the
  format of tools/data/r11_withdraw.py and reference/sources/README.md, "Sources kept only
  locally");
- a byte copy of each table as it was before the cut goes to
  `$KENOMA_LOCAL/r14n-withdrawn-2026-11-18/` (default: the repository's git-ignored local/).
"""
import collections
import importlib.util
import io
import csv
import json
import os
import pathlib
import re
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
REPORT = "docs/plans/accurate-arm-baseline/reports/r14n-closed-licence-sources.md"
DATE = "2026-11-18"
LOCAL = pathlib.Path(os.environ.get("KENOMA_LOCAL", ROOT / "local")) / f"r14n-withdrawn-{DATE}"


# The hand check (2026-11-18). Rerun on HEAD, R14n's rule finds a number of 14 listed rows within
# six lines of the source id in text written after 5f0b1479. Each was read:
KEEP = {  # genuine: the book prints the row's values (book/src/arm/shape-variation.md, volume table)
    ("reference/measurements/g_vidt2012_table3_older_adult_muscle_volumes.csv", n, "vidt2012"): "book"
    for n in (11, 12, 13)  # biceps, brachialis, brachioradialis: all, men, women
}
COINCIDENCE = {  # one shared number, a different quantity in the text it was found in
    ("reference/measurements/a_murray2000_table1_specimens.csv", 2, "murray2000"): "34.0 in book/src/arm/scaling.md is not M10's forearm",
    ("reference/measurements/a_murray2000_table1_specimens.csv", 3, "murray2000"): "6.6 in spec.toml:24 is a model moment arm",
    ("reference/measurements/a_murray2002_table1_bone_dimensions.csv", 7, "murray2002"): "25.0 in book/src/arm/anatomy.md is not M1's dimension",
    ("reference/measurements/b_murray2000_table3_published_architecture.csv", 42, "murray2000"): "3.9 in spec.toml:23 is a model moment arm",
    ("reference/measurements/g_holzbaur2007vol_table1_subjects.csv", 12, "holzbaur2007vol"): "25.1 in the book is Vidt's brachialis SD",
    ("reference/measurements/g_vidt2012_table1_older_adult_subjects.csv", 3, "vidt2012"): "20.0 in the book is a volume SD",
    ("reference/measurements/g_vidt2012_table1_older_adult_subjects.csv", 11, "vidt2012"): "0.61 in swept-sections.md is not an arm length",
    ("reference/measurements/g_vidt2012_table1_older_adult_subjects.csv", 17, "vidt2012"): "0.61 in swept-sections.md is not an arm length",
    ("reference/measurements/g_vidt2012_table3_older_adult_muscle_volumes.csv", 16, "vidt2012"): "19.0 in the book is the brachialis women's SD",
    ("reference/measurements/g_vidt2012_table4_volume_fraction_and_joint_moment.csv", 6, "vidt2012"): "10 in the book is the number of men",
    ("reference/measurements/g_vidt2012_table4_volume_fraction_and_joint_moment.csv", 7, "vidt2012"): "6.8 in the book is a volume SD",
}


def spans(line):
    """[(start, end)] of each field of one CSV line, quotes included."""
    out, i, n = [], 0, len(line)
    while True:
        start = i
        if i < n and line[i] == '"':
            i += 1
            while i < n:
                if line[i] == '"':
                    if i + 1 < n and line[i + 1] == '"':
                        i += 2
                        continue
                    i += 1
                    break
                i += 1
        while i < n and line[i] != ",":
            i += 1
        out.append((start, i))
        if i >= n:
            return out
        i += 1


def replace_field(line, index, text):
    start, end = spans(line)[index]
    if any(c in text for c in ',"\n\r') or text != text.strip():
        text = '"' + text.replace('"', '""') + '"'
    return line[:start] + text + line[end:]


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    sys.path.insert(0, str(path.parent))
    spec.loader.exec_module(mod)
    return mod


sources_py = module("sources", ROOT / "tools" / "book" / "sources.py")


def toml_string(text):
    return json.dumps(text, ensure_ascii=False)


def numbers(spec):
    out = []
    for part in spec.split(","):
        a, _, b = part.partition("-")
        out += list(range(int(a), int(b or a) + 1))
    return out


def change_list():
    text = (ROOT / REPORT).read_text(encoding="utf-8")
    block = text.split("```csv\n", 1)[1].split("```", 1)[0]
    items = [r for r in csv.DictReader(io.StringIO(block)) if r["action"] == "move local"]
    for r in items:
        r["path"] = "reference/" + r["table"]
        r["numbers"] = numbers(r["lines"])
        if len(r["numbers"]) != int(r["rows"]):
            sys.exit(f"{r['item']}: {len(r['numbers'])} lines listed but {r['rows']} rows")
    return items


def parse(header, line):
    return next(csv.DictReader(io.StringIO(header + "\n" + line + "\n")))


def rerun_classification():
    """{(table, line, source): (treatment, dependency)} by R14n's rules, applied to HEAD."""
    r14n = module("r14n_closed_sources", ROOT / "tools" / "research" / "r14" / "r14n_closed_sources.py")
    tree = r14n.Tree("HEAD")
    src = r14n.registry(tree)
    _, rows = r14n.table_rows(tree)
    cand = [k for k, v in src.items() if v["class"] in ("closed", "unknown", "mixed")]
    for k in cand:
        rs = rows.get(k, [])
        groups = collections.Counter((r["table"], r14n.figtab(r["locator"])) for r in rs if r14n.figtab(r["locator"]))
        for r in rs:
            g = r14n.figtab(r["locator"])
            r["transcribed"] = bool(g and groups[(r["table"], g)] >= 4)
    out = {}
    for r in r14n.row_dependents(tree, cand, rows):
        dependency = r14n.dependency(r)
        out[(r["table"], r["line"], r["source_id"])] = (r14n.treatment(r, dependency), dependency)
    tree.proc.stdin.close()
    return out


def main():
    apply = "--apply" in sys.argv[1:]
    registry, problems = sources_py.load()
    if problems:
        sys.exit("\n".join(problems))
    items = change_list()
    tables, crlf = {}, set()  # a table's line endings are kept: some are CRLF throughout
    for r in items:
        if r["path"] not in tables:
            text = (ROOT / r["path"]).read_bytes().decode("utf-8")
            if "\r\n" in text:
                if text.count("\r\n") != text.count("\n"):
                    sys.exit(f"{r['path']}: mixed line endings")
                crlf.add(r["path"])
                text = text.replace("\r\n", "\n")
            tables[r["path"]] = text.split("\n")
    listed = {(r["path"], n, r["source_id"]) for r in items for n in r["numbers"]}
    if len(listed) != 882:
        sys.exit(f"{len(listed)} rows listed, not R14n's 882")
    print("rerunning R14n's classification on HEAD (about a minute)...")
    classes = rerun_classification()
    now = {k for k, (treatment, _) in classes.items() if treatment == "move local"}
    stale = sorted(listed - now)
    unexplained = [k for k in stale if k not in KEEP and k not in COINCIDENCE]
    if unexplained:
        sys.exit("rows R14n listed that its rules no longer move local at HEAD, not yet checked by hand:\n" +
                 "\n".join(f"  {t}:{n} {s}: {classes.get((t, n, s))}" for t, n, s in unexplained))
    print(f"{len(listed) - len(stale)} listed rows still classed 'move local' at HEAD; {len(stale)} now match a "
          f"number near the source id, checked by hand: {len(COINCIDENCE)} coincidences (moved), {len(KEEP)} "
          "genuine (kept, marked cited fact)")
    extra_now = sorted(now - listed)
    if extra_now:
        print(f"{len(extra_now)} further rows the rules would now move (not in R14n's list, left alone):")
        for t, n, s in extra_now:
            print(f"  {t}:{n} {s}")

    errors, cut, moved, marked = [], collections.defaultdict(set), collections.defaultdict(list), []
    for r in items:
        lines = tables[r["path"]]
        names = lines[0].split(",")
        for n in r["numbers"]:
            row = parse(lines[0], lines[n - 1])
            named = [p.strip() for p in re.split(r"[;|]", row.get("source_id") or "")]
            if r["source_id"] not in named:
                errors.append(f"{r['item']}: {r['path']}:{n} does not name {r['source_id']}")
                continue
            if (r["path"], n, r["source_id"]) in KEEP:
                column = "note" if "note" in names else "notes"
                if sources_py.row_class(row) == "unclassified":
                    note = row.get(column) or ""
                    lines[n - 1] = replace_field(lines[n - 1], names.index(column),
                                                 f"cited fact: {note}" if note else "cited fact")
                    marked.append(f"{r['path']}:{n}")
                continue
            cut[r["path"]].add(n)
            moved[r["source_id"]].append((r, n, lines[n - 1], row))
    if errors:
        sys.exit("\n".join(errors))
    total = sum(len(v) for v in cut.values())

    extra = sources_py.EXTRA
    existing = extra.read_text(encoding="utf-8") if extra.is_file() else ""
    blocks = [f"\n# R14n ({DATE}, owner's approval): rows of tables transcribed from closed or unknown-licence\n"
              f"# sources that nothing in the model, its tests or the register uses, withdrawn from the\n"
              f"# committed tables by tools/data/r14n_withdraw.py ({REPORT}, items N5-N52).\n"]
    for source in sorted(moved):
        key = f"{source}-tables"
        if re.search(rf"^\[{re.escape(key)}\]", existing, re.M):
            sys.exit(f"{extra.relative_to(ROOT)} already has [{key}]")
        entry = registry[source]
        licence = entry.get("licence", "") or "no licence stated (copyright by default)"
        group = moved[source]
        item_ids = sorted({r["item"] for r, _, _, _ in group}, key=lambda s: int(s[1:]))
        tables_named = sorted({r["path"] for r, _, _, _ in group})
        out = [f"[{key}]"]
        for name in ("citation", "authors", "title", "year", "venue", "doi", "url", "access", "read"):
            if name in entry:
                value = entry[name]
                out.append(f"{name} = {value}" if isinstance(value, int) else f"{name} = {toml_string(str(value))}")
        out.append(f"verified = {toml_string(DATE)}")
        out.append(f"licence = {toml_string(licence)}")
        out.append("notes = " + toml_string(
            f"Local entry for the {len(group)} rows of {source}'s tables that R14n found transcribed (four or "
            f"more rows of one table) and used by nothing in the model, its tests or the parameter register; "
            f"withdrawn on {DATE} from {', '.join(tables_named)} under R14n item {', '.join(item_ids)} ({REPORT}), "
            f"because {source} has no open licence and whole tables stay with their publishers "
            "(reference/sources/README.md, Sources kept only locally). The source stays registered and cited, "
            "and its rows that are cited facts or depended on stay committed."))
        for r, n, original, row in group:
            statement = "; ".join(f"{k}: {v}" for k, v in row.items() if v and k != "source_id")
            out += [
                "",
                f"[[{key}.supports]]",
                f"statement = {toml_string(statement)}",
                f"cited_in = [{toml_string(r['path'] + f' line {n} (row withdrawn {DATE}, R14n ' + r['item'] + ')')}]",
                f"replacement = [{toml_string(source)}]",
                f"where = {toml_string(row.get('locator') or 'not recorded')}",
                f"comparison = {toml_string('Withdrawn because transcribed from a table of a source with no open licence and used by nothing; ' + source + ' stays cited.')}",
                f"row = {toml_string(original)}",
            ]
        blocks.append("\n" + "\n".join(out) + "\n")

    emptied = []
    for path, cut_lines in cut.items():
        before = tables[path]
        after = [line for k, line in enumerate(before, 1) if k not in cut_lines]
        left = [line for line in after[1:] if line]
        if not left:
            emptied.append(path)
        tables[path] = after
    print(f"{total} rows to move local from {len(cut)} tables, by source:")
    for source in sorted(moved):
        print(f"  {source}: {len(moved[source])}")
    print("tables left with a header only: " + ", ".join(emptied))
    print("kept and marked 'cited fact': " + ", ".join(marked))
    if not apply:
        print("dry run; --apply to write")
        return
    LOCAL.mkdir(parents=True, exist_ok=True)
    for path, lines in tables.items():
        copy = LOCAL / path
        copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / path, copy)
        (ROOT / path).write_bytes(("\r\n" if path in crlf else "\n").join(lines).encode("utf-8"))
    extra.write_text(existing.rstrip("\n") + "\n" + "".join(blocks), encoding="utf-8")
    print(f"written: the tables, {extra.relative_to(ROOT)}, and the original tables under {LOCAL}")


if __name__ == "__main__":
    main()
