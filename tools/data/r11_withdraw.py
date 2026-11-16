#!/usr/bin/env python3
"""Apply the reviewed change list of report R11 (licence impact of the share-alike and
non-commercial rows) to the measurement and joint tables.

    python3 tools/data/r11_withdraw.py            show what would be done
    python3 tools/data/r11_withdraw.py --apply    do it

The change list is docs/plans/accurate-arm-baseline/reports/r11-proposed-changes.csv: one
line per table row, with the R11 item it belongs to, the table, the row's line number in
the table as R11 read it ("..., line N" in `row identifier`) and the proposed action. The
owner's decision (2026-11-16) accepted the recommendation: rows to keep, and rows to keep
as a cited fact, stay committed; rows to move local are withdrawn to the git-ignored
reference/sources/extra-citations; the pooled replacements (C21-C23) are not made, so no
value changes. A source whose licence, settled from the publisher's statement, allows
commercial use stays as it is, with nothing moved.

For each row of the list, in this order:

- The row is checked against the table: the line must still name the source and the
  quantity R11 recorded, or nothing is changed.
- If the source's registered `licence` (reference/sources/*.toml) is a licence that
  allows commercial use (CC BY, CC0, public domain), the row is left as it is.
- A row to move local is cut from the table and added, with its original line in `row`,
  to one local entry per source, `<source>-tables`, in reference/sources/extra-citations
  (format in reference/sources/README.md, "Sources kept only locally"). A kept row whose
  field read "as above" and whose row above is cut gets the text written out.
- A row to keep that is not already marked derived or summarised (the pattern of
  tools/book/sources.py) is marked a cited fact: its `note` (or `notes`) column is
  prefixed "cited fact: ", which `sources.py check` counts.
- The outcome is written to the change list's `outcome` column. A list whose outcome
  column is filled has been applied, and is not applied again.

Each table keeps one physical line per row and its column count; only the edited field of
a row is rewritten. Afterwards the script prints the (table, source) pairs left with no
row, whose subject records (reference/measurements/subjects/) must stop naming the table.
"""
import collections
import csv
import importlib.util
import io
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CHANGES = ROOT / "docs" / "plans" / "accurate-arm-baseline" / "reports" / "r11-proposed-changes.csv"
DATE = "2026-11-16"
REPORT = "docs/plans/accurate-arm-baseline/reports/r11-licence-impact.md"
MARKER = "cited fact"  # what sources_py.CITED_FACT recognises at the start of a note
# A licence that allows commercial use and asks for no share-alike: such a source's rows
# are not restricted, whatever the change list proposed.
COMPATIBLE = re.compile(r"^(?:CC BY \d|CC0|public domain)", re.I)
LINE = re.compile(r", line (\d+)$")
# "as above", alone or followed by more after a semicolon or comma.
AS_ABOVE = re.compile(r"^\s*as above\.?\s*(?P<rest>[;,].*)?$", re.I | re.S)

spec = importlib.util.spec_from_file_location("sources", ROOT / "tools" / "book" / "sources.py")
sources_py = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sources_py)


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


def field(text):
    """A value as a CSV field: quoted only when it has to be."""
    if any(c in text for c in ',"\n\r') or text != text.strip():
        return '"' + text.replace('"', '""') + '"'
    return text


def replace_field(line, index, text):
    start, end = spans(line)[index]
    return line[:start] + field(text) + line[end:]


def parse(header, line):
    return next(csv.DictReader(io.StringIO(header + "\n" + line + "\n")))


def toml_string(text):
    return json.dumps(text, ensure_ascii=False)


def main():
    apply = "--apply" in sys.argv[1:]
    registry, problems = sources_py.load()
    if problems:
        sys.exit("\n".join(problems))
    with CHANGES.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        fields = list(reader.fieldnames)
        changes = list(reader)
    if "outcome" in fields and any(c.get("outcome") for c in changes):
        sys.exit(f"{CHANGES.relative_to(ROOT)} already records its outcome; nothing to do")
    if "outcome" not in fields:
        fields.append("outcome")

    tables = {}  # path -> list of lines (index 0 is the header)
    for change in changes:
        path = ROOT / change["table"]
        if path not in tables:
            tables[path] = path.read_text(encoding="utf-8").split("\n")
    errors, cut, marked, moved = [], collections.defaultdict(set), [], collections.defaultdict(list)

    for change in changes:
        path, source = ROOT / change["table"], change["source_id"]
        m = LINE.search(change["row identifier"])
        number = int(m.group(1))
        lines = tables[path]
        row = parse(lines[0], lines[number - 1])
        named = [p.strip() for p in re.split(r"[;|]", row.get("source_id") or "")]
        if source not in named or (row.get("quantity") and row["quantity"] not in change["row identifier"]):
            errors.append(f"{change['table']}:{number}: not the row R11 listed ({change['row identifier']})")
            continue
        licence = registry[source].get("licence", "")
        action = change["proposed action"]
        pooled = re.search(r"optional (C2[123])", change["replacement value and its sources"])
        tail = f"; pooled option {pooled.group(1)} not accepted (owner, {DATE}), no value changed" if pooled else ""
        if COMPATIBLE.match(licence) and not sources_py.RESTRICTED.search(licence):
            change["outcome"] = f"kept, {DATE}: licence found to be {licence.split(' (')[0]}; not restricted, left as it is{tail}"
            continue
        if action == "move local":
            if not sources_py.RESTRICTED.search(licence):
                errors.append(f"{change['table']}:{number}: {source}'s licence ({licence}) is neither restricted "
                              "nor one that allows commercial use; decide by hand")
                continue
            cut[path].add(number)
            moved[source].append((change, number, lines[number - 1]))
            change["outcome"] = (f"applied, {DATE}: moved to reference/sources/extra-citations "
                                 f"({source}-tables){tail}")
            continue
        names = lines[0].split(",")
        column = "note" if "note" in names else "notes"
        kind = sources_py.row_class(row)
        if kind != "unclassified":
            change["outcome"] = f"kept, {DATE}: already marked {kind}{tail}"
            continue
        note = row.get(column) or ""
        lines[number - 1] = replace_field(lines[number - 1], names.index(column),
                                          f"{MARKER}: {note}" if note else MARKER)
        marked.append((change["table"], number))
        change["outcome"] = f"applied, {DATE}: kept, note marked '{MARKER}'{tail}"

    if errors:
        sys.exit("\n".join(errors))

    # Kept rows that read "as above" where the row above is cut: write the text out.
    resolved, unclear, written_out = [], [], {}
    for path, numbers in cut.items():
        lines = tables[path]
        header = lines[0]
        names = header.split(",")
        values = {}  # (line number, column) -> text with "as above" resolved
        for k in range(2, len(lines) + 1):
            if not lines[k - 1]:
                continue
            row = parse(header, lines[k - 1])
            for c, name in enumerate(names):
                text = row.get(name) or ""
                same = AS_ABOVE.match(text)
                values[(k, c)] = (values.get((k - 1, c), "") + (same.group("rest") or "")) if same else text
        kept = [k for k in range(2, len(lines) + 1) if lines[k - 1] and k not in numbers]
        for before, k in zip([None] + kept, kept):
            if before == k - 1:
                continue  # the row above is kept, so "as above" still reads the same
            row = parse(header, lines[k - 1])
            for c, name in enumerate(names):
                text = row.get(name) or ""
                if not AS_ABOVE.match(text):
                    if re.search(r"\bas above\b", text, re.I):
                        unclear.append((path.relative_to(ROOT).as_posix(), k, name))
                    continue
                above = values.get((before, c)) if before else None
                if above != values[(k, c)]:
                    lines[k - 1] = replace_field(lines[k - 1], c, values[(k, c)])
                    resolved.append((path.relative_to(ROOT).as_posix(), k, name))
        for k in numbers:
            written_out[(path, k)] = {name: values[(k, c)] for c, name in enumerate(names)}

    # The local entries, one per source.
    extra = sources_py.EXTRA
    existing = extra.read_text(encoding="utf-8") if extra.is_file() else ""
    blocks = [f"\n# R11 ({DATE}): rows of tables transcribed from share-alike or non-commercial sources that\n"
              f"# nothing in the model, its tests or the register uses, withdrawn from the committed tables\n"
              f"# by tools/data/r11_withdraw.py ({REPORT}, section 7.4).\n"]
    for source in sorted(moved):
        key = f"{source}-tables"
        entry = registry[source]
        if re.search(rf"^\[{re.escape(key)}\]", existing, re.M):
            sys.exit(f"{extra.relative_to(ROOT)} already has [{key}]")
        items = sorted({c["item"] for c, _, _ in moved[source]}, key=lambda s: int(s[1:]))
        licence = entry.get("licence", "")
        tables_named = sorted({c["table"] for c, _, _ in moved[source]})
        lines = [f"[{key}]"]
        for name in ("citation", "authors", "title", "year", "venue", "doi", "url", "access", "read"):
            if name in entry:
                value = entry[name]
                lines.append(f"{name} = {value}" if isinstance(value, int) else f"{name} = {toml_string(str(value))}")
        lines.append(f"verified = {toml_string(DATE)}")
        lines.append(f"licence = {toml_string(licence)}")
        lines.append("notes = " + toml_string(
            f"Local entry for the {len(moved[source])} rows of {source}'s tables that R11 found transcribed "
            f"(four or more rows of one table) and used by nothing in the model, its tests or the parameter "
            f"register; withdrawn on {DATE} from {', '.join(tables_named)} under R11 item {', '.join(items)} "
            f"({REPORT}), because {source} is {licence} and verbatim tables stay local "
            "(reference/sources/README.md, Sources kept only locally). The source stays registered and cited, and "
            "its rows that are cited facts or derived values stay committed."))
        for change, number, original in moved[source]:
            values = written_out[(ROOT / change["table"], number)]
            statement = "; ".join(f"{name}: {text}" for name, text in values.items()
                                  if text and name != "source_id")
            lines += [
                "",
                f"[[{key}.supports]]",
                f"statement = {toml_string(statement)}",
                f"cited_in = [{toml_string(change['table'] + f' line {number} (row withdrawn {DATE}, R11 ' + change['item'] + ')')}]",
                f"replacement = [{toml_string(source)}]",
                f"where = {toml_string(values.get('locator') or 'not recorded')}",
                f"comparison = {toml_string(f'Withdrawn because transcribed from a table of a {licence} source and used by nothing; ' + source + ' stays cited, and the committed table keeps its rows that are cited facts or derived values.')}",
                f"row = {toml_string(original)}",
            ]
        blocks.append("\n" + "\n".join(lines) + "\n")

    # Tables after the cut, and the (table, source) pairs left with no row.
    emptied = []
    for path, numbers in cut.items():
        before = tables[path]
        after = [line for k, line in enumerate(before, 1) if k not in numbers]
        gone = {s for k in numbers for s in re.split(r"[;|]", parse(before[0], before[k - 1])["source_id"])}
        left = {s.strip() for line in after[1:] if line for s in re.split(r"[;|]", parse(before[0], line)["source_id"])}
        emptied += [(path.relative_to(ROOT).as_posix(), s.strip()) for s in sorted(gone - left)]
        tables[path] = after

    counts = collections.Counter(re.sub(r", \d{4}-\d\d-\d\d| \([^)]*\)$", "", c["outcome"].split(";")[0])
                                 for c in changes)
    print(f"{sum(len(n) for n in cut.values())} rows to move local from {len(cut)} tables, by source:")
    for source in sorted(moved):
        print(f"  {source}: {len(moved[source])}")
    print(f"{len(marked)} kept rows marked '{MARKER}'")
    print(f"{len(resolved)} 'as above' fields written out: " + ", ".join(f"{t}:{k} {n}" for t, k, n in resolved))
    print("outcomes: " + "; ".join(f"{k} ({n})" for k, n in sorted(counts.items())))
    print("kept fields that mention 'as above' with more text, below a cut row (check by hand): "
          + ", ".join(f"{t}:{k} {n}" for t, k, n in unclear))
    print("(table, source) left with no row: " + ", ".join(f"{t} {s}" for t, s in emptied))
    if not apply:
        print("dry run; --apply to write")
        return
    for path, lines in tables.items():
        path.write_text("\n".join(lines), encoding="utf-8")
    extra.write_text(existing.rstrip("\n") + "\n" + "".join(blocks), encoding="utf-8")
    buffer = io.StringIO()
    writer = csv.DictWriter(buffer, fieldnames=fields, lineterminator="\n")
    writer.writeheader()
    writer.writerows(changes)
    CHANGES.write_text(buffer.getvalue(), encoding="utf-8")


if __name__ == "__main__":
    main()
