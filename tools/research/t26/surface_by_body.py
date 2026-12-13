#!/usr/bin/env python3
"""Tissue round T26: the largest distance between the same surface vertex of
two curl recordings, body by body, with the frame where it occurs and the
median over that frame's vertices of the body.

Usage: surface_by_body.py BEFORE.kenrun AFTER.kenrun
"""
import math
import os
import statistics
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "p20"))
import curl_band  # noqa: E402


def positions(frame, start, count):
    p, o, s = frame["points"], frame["origin"], frame["step"]
    return [[o[k] + s * p[3 * (start + v) + k] for k in range(3)] for v in range(count)]


def main(before, after):
    hb, fb = curl_band.read(before)
    _, fa = curl_band.read(after)
    print("| body | vertices | largest distance | at t | median in that frame |")
    print("|---|---|---|---|---|")
    start = 0
    for body in hb["bodies"]:
        count = body["vertices"]
        best = (0.0, 0.0, 0.0)
        for b, a in zip(fb, fa):
            pb, pa = positions(b, start, count), positions(a, start, count)
            d = [math.dist(x, y) for x, y in zip(pb, pa)]
            top = max(d)
            if top > best[0]:
                best = (top, b["t"], statistics.median(d))
        print(f"| {body['name']} | {count} | {best[0] * 1e3:.1f} mm | {best[1]:.2f} s | {best[2] * 1e3:.1f} mm |")
        start += count


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
