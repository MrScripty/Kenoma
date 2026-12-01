#!/usr/bin/env python3
"""Own-mesh stage 7: what the Ackland comparisons' pinned lists gain and lose in a log of atlas_shoulder.

    python3 tools/research/ownmesh7/ackland_lists.py <shoulder log> [...]

`shoulder_moment_arms_compared_with_ackland_2008` and its moving-girdle twin assert that the model's list of
comparisons with the wrong sign (and of those more than 20 mm off) equals a pinned list. Each failing assertion prints
the model's list (left) and the pinned one (right); this prints which entries a state adds (new disagreements) and
which it drops (now agreeing)."""
import ast
import re
import sys

for path in sys.argv[1:]:
    print(f"== {path}")
    text = open(path, errors="replace").read()
    for m in re.finditer(r"thread '([a-z_0-9]+)' \(\d+\) panicked at [^\n]*\nassertion `left == right` failed[^\n]*\n\s+left: (\[.*?\])\n\s+right: (\[.*?\])", text):
        test, left, right = m.group(1), ast.literal_eval(m.group(2)), ast.literal_eval(m.group(3))
        added = [x for x in left if x not in right]
        dropped = [x for x in right if x not in left]
        print(f"  {test}: adds {added}; drops {dropped}")
