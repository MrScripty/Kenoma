#!/usr/bin/env python3
"""Own-mesh stage 7: Ackland's lists (wrong way; more than 20 mm off) per state against the default's.

    python3 tools/research/ownmesh7/ackland_diff.py <log directory> <state> [<state> ...]

Reads the logs ackland.sh writes (one test per log) and prints, for the fixed and the moving girdle, the entries each
state adds to and drops from the default's lists."""
import ast
import re
import sys
from pathlib import Path

LOGS = Path(sys.argv[1])
TESTS = {"fixed": "shoulder_moment_arms_compared_with_ackland_2008",
         "moving": "girdle_moment_arms_compared_with_ackland_2008"}


def lists(state, test):
    text = (LOGS / f"ackland-{test}-{state}.log").read_text(errors="replace")
    wrong = re.search(r"acting the other way where the measured arm is largest: (\[.*?\])\n", text)
    far = re.search(r"more than 20 mm from the measured largest: (\[.*?\])\n", text)
    verdict = "ok" if re.search(r"^test \S+ \.\.\. ok", text, re.M) else "FAILED"
    return ast.literal_eval(wrong.group(1)), ast.literal_eval(far.group(1)), verdict


for girdle, test in TESTS.items():
    base_wrong, base_far, base_verdict = lists("default", test)
    print(f"{girdle} girdle, default ({base_verdict}): wrong way {base_wrong}; far {len(base_far)}")
    for state in sys.argv[2:]:
        wrong, far, verdict = lists(state, test)
        plus = lambda a, b: [x for x in a if x not in b]
        print(f"  {state} ({verdict}): wrong way +{plus(wrong, base_wrong)} -{plus(base_wrong, wrong)}; "
              f"far +{plus(far, base_far)} -{plus(base_far, far)}")
