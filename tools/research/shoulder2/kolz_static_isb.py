#!/usr/bin/env python3
"""Shoulder round 2: Kolz 2021's static (arm-at-side) scapular angles in the ISB frame.

Report: docs/plans/accurate-arm-baseline/reports/shoulder-round2.md, section 2.

Kolz et al. 2021 build the scapula's frame with its lateral axis "from the trigonum spinae
scapulae to the glenoid center" (TS to GC; full text, read by the shoulder-round-2 research),
where the ISB frame (Wu 2005), which the model uses, runs from TS to the acromial angle (AA,
Kolz's landmark PLA). This script rebuilds both frames from each subject's landmark file (CT
coordinates), takes the rotation between them, and re-expresses the static trial's scapula in
the ISB frame. The thorax is the laboratory frame, as in r14m_kolz_rhythm.py (no torso markers).

Inputs: the Kolz data set (kolz2021data, CC BY 4.0), per-subject folders as read by r14m, given
as the first argument (e.g. local/research-data/kolz2021).

Frames (both): z from TS to the lateral landmark; x normal to the plane of AI (Kolz IA), TS and
the lateral landmark, pointing forward; y = z x x. Angles: Y-X'-Z'' against the lab thorax,
reported as protraction, upward rotation (= -X), posterior tilt.
"""
import glob
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
from r14m_kolz_rhythm import T, trial, yxz  # noqa: E402
from r14m_lib import matmul, mean, std, transpose  # noqa: E402


def landmarks(path):
    out = {}
    with open(path) as fh:
        next(fh)
        for line in fh:
            name, *xyz = line.strip().split(",")
            out[name] = [float(v) for v in xyz]
    return out


def unit(v):
    n = math.sqrt(sum(x * x for x in v))
    return [x / n for x in v]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def frame(ai, ts, lateral, forward_hint):
    """Columns x, y, z in CT coordinates."""
    z = unit(sub(lateral, ts))
    x = unit(cross(sub(ai, lateral), sub(ts, lateral)))
    if sum(p * q for p, q in zip(x, forward_hint)) < 0:
        x = [-c for c in x]
    y = cross(z, x)
    return [[x[i], y[i], z[i]] for i in range(3)]


def main():
    root = sys.argv[1]
    rows = []
    for sd in sorted(glob.glob(os.path.join(root, "*_R"))):
        name = os.path.basename(sd)
        lm = landmarks(glob.glob(os.path.join(sd, "*_scapula_landmarks.csv"))[0])
        ai, ts, gc, aa = lm["IA"], lm["TS"], lm["GC"], lm["PLA"]
        # Forward: from the scapula's body towards the glenoid's face is lateral-anterior; use the
        # normal that points the way GC lies from the TS-AA line (the glenoid is in front of AA).
        mid = [(t + a) / 2 for t, a in zip(ts, aa)]
        hint = sub(gc, mid)
        f_gc = frame(ai, ts, gc, hint)
        f_aa = frame(ai, ts, aa, hint)
        rel = matmul(transpose(f_gc), f_aa)
        static = trial(sd, "Static")
        Tt = transpose(T)
        g, s = [], []
        for _, _, (_, Q) in static:
            a, b, c = yxz(matmul(Tt, Q))
            g.append((a, -b, c))
            a, b, c = yxz(matmul(Tt, matmul(Q, rel)))
            s.append((a, -b, c))
        gm = [mean([r[k] for r in g]) for k in range(3)]
        sm = [mean([r[k] for r in s]) for k in range(3)]
        rows.append((name, gm, sm))
        print(f"{name}: Kolz frame (TS-GC) {gm[0]:6.1f} {gm[1]:6.1f} {gm[2]:6.1f} | "
              f"ISB frame (TS-AA) {sm[0]:6.1f} {sm[1]:6.1f} {sm[2]:6.1f}")
    for label, k in (("TS-GC", 1), ("TS-AA (ISB)", 2)):
        print(f"\n{label}, n {len(rows)}: " + ", ".join(
            f"{n} {mean([r[k][i] for r in rows]):.1f} (SD {std([r[k][i] for r in rows]):.1f})"
            for i, n in enumerate(("protraction", "upward rotation", "posterior tilt"))))
    men = [r for r in rows if "_M_" in r[0]]
    print(f"\nTS-AA (ISB), men only, n {len(men)}: " + ", ".join(
        f"{n} {mean([r[2][i] for r in men]):.1f} (SD {std([r[2][i] for r in men]):.1f})"
        for i, n in enumerate(("protraction", "upward rotation", "posterior tilt"))))


if __name__ == "__main__":
    main()
