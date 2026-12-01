"""Resolve append-only merge conflicts by keeping both sides, ours first,
separated by a blank line (hand round H2w; the ledger and book-pass files).

    python3 tools/research/h2w/keep_both.py FILE...
"""

import re
import sys

CONFLICT = re.compile(r"^<<<<<<< [^\n]*\n(.*?)^=======\n(.*?)^>>>>>>> [^\n]*\n", re.S | re.M)

for path in sys.argv[1:]:
    with open(path) as handle:
        text = handle.read()
    resolved, count = CONFLICT.subn(
        lambda m: m.group(1).rstrip("\n") + "\n\n" + m.group(2), text
    )
    with open(path, "w") as handle:
        handle.write(resolved)
    print(f"{path}: {count} conflict(s) kept both sides")
