#!/usr/bin/env python3
"""Own-mesh stage 3: each failing test's panic message from a `cargo test` log (standard library only).

    python3 -I tools/research/ownmesh3/failure_messages.py <log> [name filter ...]
"""
import re
import sys


def main():
    text = open(sys.argv[1], errors="replace").read()
    filters = sys.argv[2:]
    for block in re.finditer(r"---- (\S+) stdout ----\n(.*?)(?=\n---- |\nfailures:\n)", text, re.S):
        name, body = block.group(1), block.group(2)
        if filters and not any(f in name for f in filters):
            continue
        panic = re.search(r"panicked at [^\n]*\n(.*?)(?:\nnote:|\Z)", body, re.S)
        message = panic.group(1).strip() if panic else body.strip()[-400:]
        print(f"== {name}\n{message[:700]}\n")


if __name__ == "__main__":
    main()
