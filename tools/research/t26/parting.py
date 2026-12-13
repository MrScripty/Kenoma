#!/usr/bin/env python3
"""Tissue round T26: where two curl recordings part. For every recorded
frame, the elbow angle's and the tissue joint moment's difference, the
largest pull and activation difference over the bodies (with the body), and
the first frame at which each passes the CPU's own measured spread (GPU4 and
SOLVE1's perturbed run: 0.438°, 0.496 N·m, 30.3 N, 0.047).

Usage: parting.py A.kenrun B.kenrun
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "p20"))
import curl_band  # noqa: E402

SPREAD = {"angle": 0.438, "moment": 0.496, "pull": 30.3, "activation": 0.047}


def main(path_a, path_b):
    ha, fa = curl_band.read(path_a)
    _, fb = curl_band.read(path_b)
    names = [b["name"] for b in ha["bodies"]]
    first = {}
    print(f"{path_b} against {path_a}")
    print("| t (s) | angle (°) | moment (N·m) | largest pull diff (N), body | largest activation diff, body |")
    print("|---|---|---|---|---|")
    for a, b in zip(fa, fb):
        angle = math.degrees(b["q"][0] - a["q"][0])
        moment = b["force"][0] - a["force"][0]
        pulls = [abs(y - x) for x, y in zip(a["pull"], b["pull"])]
        acts = [abs(y - x) for x, y in zip(a["act"], b["act"])]
        ip, ia = max(range(len(pulls)), key=pulls.__getitem__), max(range(len(acts)), key=acts.__getitem__)
        values = {"angle": abs(angle), "moment": abs(moment), "pull": pulls[ip], "activation": acts[ia]}
        for key, value in values.items():
            if key not in first and value > SPREAD[key]:
                first[key] = a["t"]
        print(f"| {a['t']:.2f} | {angle:+.3f} | {moment:+.3f} | {pulls[ip]:.1f}, {names[ip]} | {acts[ia]:.3f}, {names[ia]} |")
    print("first frame beyond the CPU's spread: " + ", ".join(
        f"{key} {first[key]:.2f} s" if key in first else f"{key} never" for key in SPREAD))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
