#!/usr/bin/env python3
"""Source registry tools.

    sources.py render   write book/src/appendix/sources.md from the registry
    sources.py check    fail if any chapter or data file names a source id that is not registered
    sources.py ids      print every registered id, one per line

The registry (reference/sources/*.toml) is the only place a citation is written out.
"""
import csv
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "reference" / "sources"
PAGE = ROOT / "book" / "src" / "appendix" / "sources.md"
REQUIRED = ("read", "verified", "notes")
STRUCTURED = ("authors", "title", "year", "venue")
READ_LEVELS = ("full", "abstract", "registry", "not read")
LINK = re.compile(r"appendix/sources\.(?:md|html)#([A-Za-z0-9_.-]+)")
DATA_ID = re.compile(r"^\s*source(?:_id)?\s*=\s*\"([^\"]+)\"", re.M)


def load():
    sources, problems = {}, []
    for path in sorted(REGISTRY.glob("*.toml")):
        for key, entry in tomllib.loads(path.read_text(encoding="utf-8")).items():
            if key in sources:
                problems.append(f"{path.name}: source id {key} is registered twice")
            sources[key] = entry
    by_doi = {}
    for key, entry in sources.items():
        doi = (entry.get("doi") or "").strip().lower()
        if not doi:
            continue
        first = by_doi.setdefault(doi, key)
        if first != key and entry.get("same_doi_as") != first and sources[first].get("same_doi_as") != key:
            problems.append(f"{key}: the same DOI is already registered as {first}")
    for key, entry in sources.items():
        missing = [field for field in REQUIRED if not entry.get(field)]
        if missing:
            problems.append(f"{key}: missing {', '.join(missing)}")
        if not entry.get("citation") and not all(entry.get(field) for field in STRUCTURED):
            problems.append(f"{key}: needs a citation, or authors, title, year and venue")
        if entry.get("read") not in READ_LEVELS:
            problems.append(f"{key}: read must be one of {', '.join(READ_LEVELS)}")
        if not entry.get("url") and not entry.get("doi"):
            problems.append(f"{key}: needs a url or a doi")
    return sources, problems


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
    return problems


def main():
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    sources, problems = load()
    if problems:
        sys.exit("\n".join(problems))
    if command == "render":
        render(sources)
    elif command == "check":
        problems += check(sources)
    elif command == "ids":
        print("\n".join(sorted(sources)))
        return
    else:
        sys.exit(__doc__)
    if problems:
        sys.exit("\n".join(problems))
    print(f"{command}: {len(sources)} sources ok")


if __name__ == "__main__":
    main()
