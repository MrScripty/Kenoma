#!/usr/bin/env python3
"""Own-mesh stage 3: the test outcomes of two `cargo test` logs side by side (standard library only).

    python3 -I tools/research/ownmesh3/compare_tests.py <committed log> <variant log> [--write <out.txt>]

Each log is the output of `cargo test --no-fail-fast` (the variant's from `variant_tests.sh`). Prints every test
whose outcome differs, and the totals.
"""
import re
import sys


def outcomes(path):
    current = "?"
    out = {}
    for line in open(path, errors="replace"):
        m = re.match(r"\s+Running (?:unittests )?(\S+)", line)
        if m:
            current = m.group(1)
            continue
        m = re.match(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", line)
        if m:
            out[f"{current}::{m.group(1)}"] = m.group(2)
    return out


def main():
    a, b = outcomes(sys.argv[1]), outcomes(sys.argv[2])
    lines = []
    for name in sorted(set(a) | set(b)):
        if a.get(name) != b.get(name):
            lines.append(f"{a.get(name, '-'):7} -> {b.get(name, '-'):7} {name}")
    count = lambda o, k: sum(1 for v in o.values() if v == k)
    lines.append(f"committed: {count(a, 'ok')} ok, {count(a, 'FAILED')} failed, {count(a, 'ignored')} ignored; "
                 f"variant: {count(b, 'ok')} ok, {count(b, 'FAILED')} failed, {count(b, 'ignored')} ignored")
    text = "\n".join(lines)
    print(text)
    if "--write" in sys.argv:
        with open(sys.argv[sys.argv.index("--write") + 1], "w") as fh:
            fh.write(text + "\n")


if __name__ == "__main__":
    main()
