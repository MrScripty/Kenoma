"""Own-mesh stage 8: a workspace log's totals (the sum of cargo's `test result:` lines) and, against a base log, the
tests whose outcome differs (tools/research/ownmesh3/compare_tests.py's reading).

    python3 -I tools/research/ownmesh8/counts.py <log> [<base log>]
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ownmesh3"))
from compare_tests import outcomes  # noqa: E402


def totals(path):
    passed = failed = ignored = 0
    for line in open(path, errors="replace"):
        m = re.search(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", line)
        if m:
            passed, failed, ignored = passed + int(m[1]), failed + int(m[2]), ignored + int(m[3])
    return passed, failed, ignored


log = sys.argv[1]
print(f"{log}: %d passed, %d failed, %d ignored" % totals(log))
if len(sys.argv) > 2:
    a, b = outcomes(sys.argv[2]), outcomes(log)
    for name in sorted(set(a) | set(b)):
        if a.get(name) != b.get(name):
            print(f"  {a.get(name, '-'):7s} -> {b.get(name, '-'):7s} {name}")
