"""Hand round H2w: compare two test logs' printed lines number by number.

Lines are paired in order after dropping the H2w flag texts (which only the
new log prints) and wall times; every pair whose numbers differ is printed
with the numbers that moved.

    python3 tools/research/h2w/diff_numbers.py BEFORE.log AFTER.log
"""

import re
import sys

DROP = re.compile(r"H2WCAP|H2WPOSE|Compiling|Finished|Running|finished in|panicked at|^warning|^\s*-->|^\s*\|")
FLAGS = [
    re.compile(r"; (the posture|deflected): (every reading within the measured ranges|OUTSIDE THE MEASURED RANGES: .*?)(?=; (deflected|at li2003)|$)"),
    re.compile(r"; (every reading within the measured ranges|OUTSIDE THE MEASURED RANGES: [^)]*)\)"),
    re.compile(r"; (every direction read within the measured ranges|\d+ of 72 directions OUTSIDE THE MEASURED RANGES: .*)$"),
    re.compile(r"; after the block .*$"),
    re.compile(r" \((\d+ rounds); (every reading within the measured ranges|OUTSIDE THE MEASURED RANGES: [^)]*)\)"),
]
NUMBER = re.compile(r"[-+]?\d+(?:\.\d+)?(?:e[-+]?\d+)?")
WALL = re.compile(r"; [0-9.]+ s$")


def lines(path):
    out = []
    with open(path, errors="replace") as log:
        for line in log:
            line = line.rstrip("\n")
            if DROP.search(line):
                continue
            line = WALL.sub("", line)
            line = FLAGS[4].sub(r" (\1)", line)
            for flag in FLAGS[:4]:
                line = flag.sub(lambda m: ")" if m.group(0).endswith(")") else "", line)
            out.append(line)
    return out


def main():
    before, after = lines(sys.argv[1]), lines(sys.argv[2])
    if len(before) != len(after):
        print(f"line counts differ: {len(before)} against {len(after)}")
    for old, new in zip(before, after):
        a, b = NUMBER.findall(old), NUMBER.findall(new)
        if a != b:
            moved = [f"{x} -> {y}" for x, y in zip(a, b) if x != y]
            print(f"{old[:100]!r}\n    moved: {', '.join(moved[:12])}{' (counts differ)' if len(a) != len(b) else ''}")


if __name__ == "__main__":
    main()
