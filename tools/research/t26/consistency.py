#!/usr/bin/env python3
"""Tissue round T26: a summary of a `KENOMA_CONSISTENCY` file (SOLVE3's
diagnostic, `crates/biomech/src/tissue/consistency.rs`), as SOLVE3's
section 3 read it.

- Checks: the iterations checked (one `system` line at a largest move of
  1 um each).
- Flagged: those whose curvature along the step 1 um away differs from the
  assembled stiffness's by more than 1 %; for each, the part (body or term)
  whose curvature differs most (absolute), counted by part.
- Rejected full steps: for each body holding a fifth or more of a step's
  rise above the quadratic model (`excess` lines), the brick that rose most,
  its share of the body's excess, its filled fraction; counted by body and
  by fill (below 0.02, the smallest weight; below 0.1).
- The bricks printed at the worst node of a body that missed its slope or
  curvature by more than 1 % (`brick` lines): their filled fractions.

Usage: consistency.py FILE
"""
import collections
import re
import statistics
import sys


def main(path):
    systems = {}
    parts = collections.defaultdict(list)
    excess = collections.defaultdict(list)
    bricks = []
    for line in open(path):
        fields = line.rstrip("\n").split(",")
        if len(fields) < 6:
            continue
        key = tuple(fields[:4])
        kind = fields[4]
        if kind == "1e-6" and len(fields) >= 10:
            name = fields[5]
            try:
                curvature, difference = float(fields[8]), float(fields[9])
            except ValueError:
                continue
            if name == "system":
                systems[key] = (curvature, difference)
            else:
                parts[key].append((name, curvature, difference))
        elif kind == "excess":
            excess[key].append(",".join(fields[5:]))
        elif kind == "brick":
            bricks.append(",".join(fields[5:]))
    flagged = [
        key for key, (c, d) in systems.items()
        if abs(c - d) > 1e-2 * max(abs(c), abs(d))
    ]
    print(f"checks {len(systems)}, flagged at 1 um {len(flagged)}")
    worst_part = collections.Counter()
    for key in flagged:
        rows = [(abs(c - d), name) for name, c, d in parts.get(key, []) if c == c]
        if rows:
            worst_part[max(rows)[1]] += 1
    print("part most off in flagged checks:", dict(worst_part.most_common()))
    # Rejected full steps' excess by body: the top brick of each.
    tops = []
    for key, lines in excess.items():
        body, total = None, None
        for text in lines:
            head = re.match(r"body (\d+) bricks' total excess (\S+)", text)
            if head:
                body, total = int(head.group(1)), float(head.group(2))
                first = True
                continue
            row = re.match(r"brick (\d+) excess (\S+) .* fill (\S+) weight (\S+)", text)
            if row and body is not None and first:
                first = False
                brick, amount, fill = int(row.group(1)), float(row.group(2)), float(row.group(3))
                share = amount / total if total and total > 0 else float("nan")
                tops.append((body, brick, share, fill))
    if tops:
        shares = [t[2] for t in tops if t[2] == t[2]]
        fills = [t[3] for t in tops]
        print(f"bodies holding a fifth or more of a rejected step's excess: {len(tops)}; "
              f"by body {dict(collections.Counter(t[0] for t in tops).most_common())}")
        print(f"  top brick's share of its body's excess: median {statistics.median(shares):.2f}, "
              f"quartiles {statistics.quantiles(shares, n=4)[0]:.2f}, {statistics.quantiles(shares, n=4)[2]:.2f}"
              if len(shares) >= 2 else "")
        print(f"  top bricks filled below 0.02: {sum(f < 0.02 for f in fills)}; below 0.1: "
              f"{sum(f < 0.1 for f in fills)}")
        print("  most frequent top bricks:",
              collections.Counter((t[0], t[1]) for t in tops).most_common(5))
    fills = []
    for text in bricks:
        match = re.search(r"fill (\S+)", text)
        if match:
            fills.append(float(match.group(1)))
    if fills:
        print(f"bricks at the worst nodes of bodies off by 1 %: {len(fills)}; filled below 0.02: "
              f"{sum(f < 0.02 for f in fills)}; below 0.1: {sum(f < 0.1 for f in fills)}")


if __name__ == "__main__":
    main(sys.argv[1])
