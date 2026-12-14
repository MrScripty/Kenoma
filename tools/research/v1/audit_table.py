#!/usr/bin/env python3
"""Lane V1: summarise the `cuda audit:` lines of audit.sh's logs.

Usage: audit_table.py LOG...

For each log: the audits by end (balanced, energy stop), how many passed,
the largest CPU force at each end, the largest CPU-against-card difference,
the CPU's time in the audits, and the run's own times and work counts.
"""
import re
import sys

LINE = re.compile(
    r"cuda audit: (balanced|energy stop) (pass|FAIL) cpu (\S+) N \(tested (\S+)\), card (\S+) N, "
    r"difference (\S+) N, bound (\S+) N, cpu (\S+) ms"
)


def summarise(path):
    ends = {}
    worst_difference = 0.0
    milliseconds = 0.0
    errors = 0
    for line in open(path, encoding="utf-8"):
        if "cuda audit:" in line and "could not evaluate" in line:
            errors += 1
            continue
        match = LINE.search(line)
        if not match:
            continue
        end, verdict, cpu, _tested, card, difference, bound, ms = match.groups()
        entry = ends.setdefault(end, {"n": 0, "pass": 0, "worst": 0.0, "card": 0.0, "bound": float(bound)})
        entry["n"] += 1
        entry["pass"] += verdict == "pass"
        entry["worst"] = max(entry["worst"], float(cpu))
        entry["card"] = max(entry["card"], float(card))
        worst_difference = max(worst_difference, float(difference))
        milliseconds += float(ms)
    print(f"## {path}")
    for end, entry in ends.items():
        print(
            f"- {end}: {entry['n']} audited, {entry['pass']} passed; largest force on the CPU "
            f"{entry['worst']:.4e} N (card {entry['card']:.4e} N), bound {entry['bound']:.3e} N"
        )
    print(f"- CPU-against-card difference at most {worst_difference:.3e} N; CPU evaluations {milliseconds / 1000:.2f} s; errors {errors}")
    for line in open(path, encoding="utf-8"):
        if re.match(r"^(step 12:|\d+ steps in|first balance in|turned to|moved to|sample x1)", line):
            print("  " + line.strip()[:200])


for log in sys.argv[1:]:
    summarise(log)
