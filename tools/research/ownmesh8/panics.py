"""Own-mesh stage 8: each failing test of a `cargo test -- --nocapture` log with its panic message (the thread is named
after the test, so the message is the test's own even where the printed output of parallel tests interleaves).

    python3 -I tools/research/ownmesh8/panics.py <log> [<log> ...]
"""
import re
import sys

for path in sys.argv[1:]:
    print(f"== {path}")
    lines = open(path, errors="replace").read().splitlines()
    failed = [m.group(1) for line in lines if (m := re.match(r"^test (\S+) \.\.\. FAILED", line))]
    for i, line in enumerate(lines):
        m = re.match(r"^thread '([^']+)' (?:\(\d+\) )?panicked at ([^:]+:\d+)", line)
        if m:
            message = " ".join(lines[i + 1 : i + 4]).strip()
            print(f"  {m.group(1)}: {message[:600]}")
    print(f"  failed: {failed}")
