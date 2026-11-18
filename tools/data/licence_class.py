#!/usr/bin/env python3
"""Add the `licence_class` field to every registry entry that lacks it (report R14n, item N605;
approved by the owner on 2026-11-18).

    python3 tools/data/licence_class.py            show the counts that would be written
    python3 tools/data/licence_class.py --apply    write them

`licence_class` sorts an entry's free-text `licence` into one of tools/book/sources.py's
LICENCE_CLASSES, so that the check can tell open sources from the rest without reading prose:

- open: CC BY (without NC), CC0, public domain, or a permissive or copyleft software licence;
- share-alike: CC BY-SA and other share-alike terms (no non-commercial clause);
- non-commercial: any CC licence with NC, or other terms that forbid commercial use;
- closed: under copyright with no open licence (all rights reserved, publisher's terms);
- unknown: no licence stated. Copyright is the default, so the project treats it as closed.

The rule is R14n's (section 1), read from the `licence` text in this order: empty -> unknown;
share-alike or non-commercial terms -> share-alike or non-commercial (non-commercial when both);
"not stated", "none printed", "closed", "not open" or "no licence" -> closed if it mentions
copyright, a publisher or "closed", else unknown; CC BY without NC, CC0, Apache, MIT, BSD, MPL,
GPL or public domain -> open; copyright, all rights reserved, publisher or proprietary -> closed;
anything else -> unknown.

Two sets are set by hand (OVERRIDE): the four licences R14n settled from the publishers' own
licence deposits (section 7), and the thirteen entries whose article and data or code differ,
which also get `data_licence_class` for the data, code or model files.

The field goes on the line after the entry's `licence` (else `verified`, else its header). An
entry that already has `licence_class` is left alone, so the script can be rerun after new
entries are registered.
"""
import collections
import pathlib
import re
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "reference" / "sources"

SHARE_ALIKE = re.compile(r"\bBY-SA\b|share-?alike", re.I)
NON_COMMERCIAL = re.compile(r"\bBY-NC\b|non-?commercial", re.I)
NEG = re.compile(r"^\s*(not stated|none printed|not captured|closed|not open|no licence|not stated as open)", re.I)
OPEN = re.compile(r"\bCC[ -]?BY\b(?!-N)|\bCC0\b|Creative Commons Attribution(?! Non)(?!-Non)|\bApache\b|\bMIT\b|"
                  r"\bBSD\b|public domain|\bMPL\b|\bGPL\b|\bLGPL\b|\bZlib\b", re.I)
CLOSED = re.compile(r"copyright|all rights reserved|\(c\)|©|closed|publisher|proprietary|subscription", re.I)

# (licence_class, data_licence_class or None, why)
OVERRIDE = {
    # R14n section 7: licences read from Crossref licence deposits and Europe PMC, 2026-11-17.
    "seth2019": ("open", None, "CC BY 4.0, version of record (Crossref licence deposit; R14n section 7)"),
    "gill2020": ("open", None, "CC BY 4.0, version of record (Crossref licence deposit; R14n section 7)"),
    "moromizato2016": ("open", None, "CC BY (Europe PMC, PMC5045662; R14n section 7)"),
    "benoit2025": ("non-commercial", None, "CC BY-NC 4.0, version of record (Elsevier's Crossref deposit; R14n section 7)"),
    # Records round R18 (2026-11-18): the Brown carpal database's licence text read on SimTK; SimTK
    # "MIT Use Agreement" labels whose text was not read are not counted as open.
    "akhbari2019": ("unknown", "open", "author manuscript; the Brown carpal database is under the MIT licence"),
    "simtk-hand-muscle": ("unknown", None, "SimTK label 'MIT Use Agreement', text not read"),
    # R14n section 1: article and data, code or model files under different terms.
    "chen2024-abs-eigen": ("open", None, "arXiv copy CC BY 4.0; the ACM version is under publication rights"),
    "dsem-simtk": ("unknown", "open", "models under a custom use agreement (text not shown); the shoulder database MIT"),
    "fukuda2024": ("open", "closed", "article CC BY 4.0; data on request only"),
    "gibney2010": ("closed", "open", "article not open; supplement CC BY 4.0 on figshare"),
    "hu2018": ("closed", "open", "article publisher's; TetWild code MPL-2.0 with GPL-3.0 parts"),
    "hu2020": ("unknown", "open", "arXiv preprint, no licence stated; fTetWild code MPL-2.0"),
    "huang2018": ("closed", "open", "article publisher's; code BSD-3-Clause style"),
    "jakob2015": ("closed", "open", "article publisher's; Instant Meshes code BSD-3-Clause"),
    "lee2025cts": ("open", "closed", "article CC BY 4.0; data access restricted"),
    "lindemann2025": ("open", "unknown", "article CC BY 4.0; Figshare data licence not verified"),
    "modenese2020": ("open", "unknown", "article CC BY 4.0; code repository licence not stated"),
    "noetscher2021": ("open", "closed", "article CC0; models commercial (NEVA Electromagnetics)"),
    "tritet-3.4": ("open", "open", "MIT without TetGen; AGPL-3.0 with the with_tetgen feature (copyleft, open)"),
}


def classify(text):
    if not text.strip():
        return "unknown"
    if NON_COMMERCIAL.search(text):
        return "non-commercial"
    if SHARE_ALIKE.search(text):
        return "share-alike"
    if NEG.search(text):
        return "closed" if CLOSED.search(text) else "unknown"
    if OPEN.search(text):
        return "open"
    if CLOSED.search(text):
        return "closed"
    return "unknown"


def single_line(line, name):
    """A complete one-line `name = "..."` assignment."""
    return line.startswith(f"{name} = \"") and not line.startswith(f"{name} = \"\"\"") and line.rstrip().endswith('"')


def main():
    apply = "--apply" in sys.argv[1:]
    counts, data_counts, written = collections.Counter(), collections.Counter(), 0
    seen = set()
    for path in sorted(REGISTRY.glob("*.toml")):
        text = path.read_text(encoding="utf-8")
        entries = tomllib.loads(text)
        lines = text.split("\n")
        headers = {m: i for i, line in enumerate(lines) for m in [re.fullmatch(r"\[([^\[\]]+)\]\s*", line)] if m}
        starts = sorted(headers.values())
        inserts = []  # (index after which to insert, text)
        for match, i in headers.items():
            key = match.group(1).strip().strip('"')
            entry = entries.get(key)
            if not isinstance(entry, dict):
                continue
            seen.add(key)
            if "licence_class" in entry:
                counts[entry["licence_class"]] += 1
                continue
            end = next((s for s in starts if s > i), len(lines))
            klass, data, _ = OVERRIDE.get(key, (classify(entry.get("licence", "")), None, ""))
            counts[klass] += 1
            new = [f"licence_class = \"{klass}\""]
            if data:
                data_counts[data] += 1
                new.append(f"data_licence_class = \"{data}\"")
            at = next((j for j in range(i + 1, end) if single_line(lines[j], "licence")), None)
            if at is None:
                at = next((j for j in range(i + 1, end) if single_line(lines[j], "verified")), i)
            inserts.append((at, new))
        for at, new in sorted(inserts, reverse=True):
            lines[at + 1:at + 1] = new
        written += len(inserts)
        if apply and inserts:
            out = "\n".join(lines)
            check = tomllib.loads(out)
            for key, entry in entries.items():
                if isinstance(entry, dict) and "licence_class" not in check[key]:
                    sys.exit(f"{path.name}: {key} not given a class")
            path.write_text(out, encoding="utf-8")
    missing = sorted(set(OVERRIDE) - seen)
    if missing:
        sys.exit("override for unregistered ids: " + ", ".join(missing))
    print(f"{sum(counts.values())} entries: " + ", ".join(f"{k} {n}" for k, n in sorted(counts.items())))
    print("data_licence_class: " + ", ".join(f"{k} {n}" for k, n in sorted(data_counts.items())))
    print(f"{written} entries {'given' if apply else 'to be given'} a class" + ("" if apply else "; --apply to write"))


if __name__ == "__main__":
    main()
