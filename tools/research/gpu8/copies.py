#!/usr/bin/env python3
"""Lane GPU8: totals of a run's host-device copies from its last "copies by
place:" line (KENOMA_CUDA_COPY_PROFILE=1), and the largest places.

Usage: copies.py LOG [LOG...]
"""
import re
import sys

PLACE = re.compile(r"(\S+:\d+) (up|back) (\d+) copies ([0-9.]+) MB")

for path in sys.argv[1:]:
    line = None
    for text in open(path, errors="replace"):
        if "copies by place:" in text:
            line = text
    if line is None:
        print(f"{path}: no copies line")
        continue
    places = PLACE.findall(line.split("copies by place:", 1)[1])
    totals = {"up": [0, 0.0], "back": [0, 0.0]}
    for _, way, count, mb in places:
        totals[way][0] += int(count)
        totals[way][1] += float(mb)
    print(
        f"{path}: up {totals['up'][0]} copies {totals['up'][1] / 1000:.1f} GB; "
        f"back {totals['back'][0]} copies {totals['back'][1] / 1000:.1f} GB"
    )
    for place, way, count, mb in sorted(places, key=lambda p: -float(p[3]))[:6]:
        print(f"    {place} {way} {count} copies {float(mb):.0f} MB")
