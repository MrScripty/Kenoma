#!/usr/bin/env python3
"""Tissue round T27: a workspace test log's totals and its failed tests by
name (written to LOG.failed), as T26 counted them.

Usage: ws_summary.py LOG
"""
import re
import sys


def main(path):
    passed = failed = ignored = 0
    names = []
    with open(path, encoding="utf-8", errors="replace") as log:
        for line in log:
            m = re.match(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", line)
            if m:
                passed += int(m[1])
                failed += int(m[2])
                ignored += int(m[3])
            m = re.match(r"test (\S+) \.\.\. FAILED", line)
            if m:
                names.append(m[1])
    with open(path + ".failed", "w", encoding="utf-8") as out:
        out.write("\n".join(sorted(names)) + "\n")
    print(f"{passed} passed, {failed} failed, {ignored} ignored; {len(names)} failed by name")


if __name__ == "__main__":
    main(sys.argv[1])
