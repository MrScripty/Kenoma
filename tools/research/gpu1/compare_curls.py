#!/usr/bin/env python3
"""Lane GPU1: frame-by-frame differences of curl recordings from a reference.

    compare_curls.py REF.kenrun RUN.kenrun ...

For each run, the difference from the reference at selected frames (elbow
angle, the tissue's joint moment, the largest pull and activation
difference), the largest differences over the whole curl, and the end of
the hold (mean of the frames at or after 1.5 s, as P20's criterion (c)).
Standard library only; reads `.kenrun` through P20's `curl_band.py`.
Report: docs/plans/accurate-arm-baseline/reports/gpu1-cuda-solver.md.
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "p20"))
import curl_band  # noqa: E402

TIMES = (0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.7)


def end_mean(frames, key):
    rows = [f for f in frames if f["t"] >= curl_band.END_FROM - 1e-9]
    return sum(f[key][0] for f in rows) / len(rows)


def main(paths):
    header, ref = curl_band.read(paths[0])
    bodies = [b["name"] for b in header["bodies"]]
    for path in paths[1:]:
        _, run = curl_band.read(path)
        print(f"{path} against {paths[0]}")
        print("| t (s) | angle (deg) | joint moment (N m) | largest pull diff (N), body | largest activation diff |")
        print("|---|---|---|---|---|")
        for t in TIMES:
            a = min(ref, key=lambda f: abs(f["t"] - t))
            b = min(run, key=lambda f: abs(f["t"] - t))
            pulls = [abs(p - q) for p, q in zip(a["pull"], b["pull"])]
            k = max(range(len(pulls)), key=pulls.__getitem__)
            act = max(abs(p - q) for p, q in zip(a["act"], b["act"]))
            print(f"| {a['t']:.2f} | {math.degrees(b['q'][0] - a['q'][0]):+.3f} | "
                  f"{b['force'][0] - a['force'][0]:+.3f} | {pulls[k]:.1f}, {bodies[k] if k < len(bodies) else k} | "
                  f"{act:.3f} |")
        angle = math.degrees(end_mean(run, "q") - end_mean(ref, "q"))
        moment = end_mean(run, "force") - end_mean(ref, "force")
        print(f"end of the hold (mean from {curl_band.END_FROM} s): angle {angle:+.4f} deg, "
              f"moment {moment:+.4f} N m")
        curl_band.diff([paths[0], path])


if __name__ == "__main__":
    main(sys.argv[1:])
