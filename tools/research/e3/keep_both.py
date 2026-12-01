"""Resolve append-only merge conflicts by keeping both sides: theirs, then ours.

Run: python3 -I tools/research/e3/keep_both.py <file> [<file> ...]
"""

import re
import sys

PATTERN = re.compile(r"<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n", re.S)

for path in sys.argv[1:]:
    with open(path, encoding="utf-8") as handle:
        text = handle.read()

    def both(match):
        ours, theirs = match.group(1), match.group(2)
        return theirs.rstrip("\n") + "\n\n" + ours

    text, count = PATTERN.subn(both, text)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)
    print(f"{path}: {count} conflict(s) resolved")
