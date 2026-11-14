#!/usr/bin/env python3
"""Source registry tools.

    sources.py render   write book/src/appendix/sources.md from the registry
    sources.py check    fail if any chapter or data file names a source id that is not registered
    sources.py ids      print every registered id, one per line

The registry (reference/sources/*.toml) is the only place a citation is written out.
"""
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "reference" / "sources"
PAGE = ROOT / "book" / "src" / "appendix" / "sources.md"
REQUIRED = ("authors", "title", "year", "venue", "access", "verified", "notes")
LINK = re.compile(r"appendix/sources\.(?:md|html)#([A-Za-z0-9_.-]+)")
DATA_ID = re.compile(r"^\s*source(?:_id)?\s*=\s*\"([^\"]+)\"", re.M)


def load():
    sources, problems = {}, []
    for path in sorted(REGISTRY.glob("*.toml")):
        for key, entry in tomllib.loads(path.read_text(encoding="utf-8")).items():
            if key in sources:
                problems.append(f"{path.name}: source id {key} is registered twice")
            sources[key] = entry
    for key, entry in sources.items():
        missing = [field for field in REQUIRED if not entry.get(field)]
        if missing:
            problems.append(f"{key}: missing {', '.join(missing)}")
        if not entry.get("url") and not entry.get("doi"):
            problems.append(f"{key}: needs a url or a doi")
    return sources, problems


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
        lines += [
            f'<p id="{key}"><strong>{key}</strong></p>',
            "",
            f"{s['authors']} ({s['year']}). *{s['title']}*. {s['venue']}. <{link}>",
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
    return problems


def main():
    command = sys.argv[1] if len(sys.argv) > 1 else ""
    sources, problems = load()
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
