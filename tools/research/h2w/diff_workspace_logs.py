"""Compare two `cargo test --workspace` logs test by test (hand round H2w).

Each test is keyed by the binary's source (the `Running …` line) and its
name, so tests of the same name in different binaries stay apart. Prints
every test whose verdict differs (`-` where a log does not have it) and
each log's totals.

    python3 tools/research/h2w/diff_workspace_logs.py OLD.log NEW.log
"""

import re
import sys
from collections import Counter


def parse(path):
    """{(binary, test): "ok" | "FAILED" | "ignored"} for one log."""
    out = {}
    binary = None
    with open(path, errors="replace") as log:
        for line in log:
            running = re.match(r"\s*Running (?:unittests )?(\S+)", line)
            if running:
                binary = running.group(1)
                continue
            doc = re.match(r"\s*Doc-tests (\S+)", line)
            if doc:
                binary = "doc:" + doc.group(1)
                continue
            test = re.match(r"^test (.+?) \.\.\. (ok|FAILED|ignored.*)$", line.rstrip())
            if test and binary:
                verdict = test.group(2)
                out[(binary, test.group(1))] = "ignored" if verdict.startswith("ignored") else verdict
    return out


def main():
    old, new = parse(sys.argv[1]), parse(sys.argv[2])
    for name, log in (("old", old), ("new", new)):
        counts = Counter(log.values())
        print(f"{name}: {counts['ok']} passed, {counts['FAILED']} failed, {counts['ignored']} ignored")
    for key in sorted(set(old) | set(new)):
        before, after = old.get(key, "-"), new.get(key, "-")
        if before != after:
            print(f"{before:8} -> {after:8} {key[0]} :: {key[1]}")


if __name__ == "__main__":
    main()
