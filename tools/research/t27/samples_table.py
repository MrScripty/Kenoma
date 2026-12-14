#!/usr/bin/env python3
"""Tissue round T27: the move samples' results (samples.sh), one row per
balance: the elbow, the bodies' moment, the brachialis's activation and
pull, and the run's work counters; and for each run with scaled
activations, the scale (and the brachialis's activation) at which the
bodies give a target moment, by linear interpolation between the two
balances that bracket it. The work counters are in each log's own lines.

Usage: samples_table.py TARGET_NM LABEL [LABEL ...]   (logs in target/t27)
"""
import os
import re
import sys

HERE = os.path.join(os.path.dirname(__file__), "..", "..", "..", "target", "t27")
BRACHIALIS = 2  # the bodies' order: biceps long, short, brachialis, ...
SAMPLE = re.compile(
    r"sample x([0-9.]+): elbow ([-0-9.]+)°, bodies' moment ([-0-9.]+) N·m, "
    r"activations\s+\[([^\]]*)\], pulls \[([^\]]*)\] N"
)


def numbers(text):
    return [float(x) for x in text.split(",") if x.strip()]


def read(label):
    rows = []
    with open(os.path.join(HERE, f"{label}.log"), encoding="utf-8") as log:
        text = log.read()
    for m in SAMPLE.finditer(text):
        scale, elbow, moment = float(m[1]), float(m[2]), float(m[3])
        acts, pulls = numbers(m[4]), numbers(m[5])
        rows.append((scale, elbow, moment, acts[BRACHIALIS], pulls[BRACHIALIS], sum(pulls)))
    tail = text.strip().splitlines()[-1] if text.strip() else ""
    return rows, tail


def main(target, labels):
    print("| run | scale | elbow | bodies' moment (N·m) | brachialis activation | brachialis pull (N) |")
    print("|---|---|---|---|---|---|")
    crossings = []
    for label in labels:
        rows, tail = read(label)
        if not rows:
            print(f"| {label} | no sample ({tail}) | | | | |")
            continue
        for scale, elbow, moment, act, pull, _ in rows:
            print(f"| {label} | {scale:g} | {elbow:.2f}° | {moment:.3f} | {act:.3f} | {pull:.1f} |")
        ordered = sorted(rows)
        for a, b in zip(ordered, ordered[1:]):
            if (a[2] - target) * (b[2] - target) <= 0 and a[2] != b[2]:
                f = (target - a[2]) / (b[2] - a[2])
                scale = a[0] + f * (b[0] - a[0])
                act = a[3] + f * (b[3] - a[3])
                crossings.append((label, scale, act))
                break
        else:
            crossings.append((label, None, None))
    print(f"\nTarget {target} N·m:")
    for label, scale, act in crossings:
        if scale is None:
            print(f"- {label}: not bracketed")
        else:
            print(f"- {label}: scale {scale:.3f}, brachialis activation {act:.3f}")


if __name__ == "__main__":
    main(float(sys.argv[1]), sys.argv[2:])
