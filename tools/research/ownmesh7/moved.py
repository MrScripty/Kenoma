#!/usr/bin/env python3
"""Own-mesh stage 7: how far each staged shoulder site moved from the atlas attachment, read from a build report.

    python3 tools/research/ownmesh7/moved.py models/arm/variants/shoulder-sites/build-report.md

Prints, for each muscle end placed at a measured site of own-mesh stage 7 (the head frame, the shaft's share of the
humerus, the ISB scapula frame), the distance from the atlas contact area's centre and the distance from the frame's
place to the bone, as the builder wrote them."""
import re
import sys
from pathlib import Path

STAGE7 = ("of the humerus's", "beyond the articular margin", "of |AA - TS|")
text = Path(sys.argv[1]).read_text()
for line in text.splitlines():
    m = re.match(r"^- \*\*([a-z_]+)\*\* — (.*)$", line)
    if not m:
        continue
    name, body = m.groups()
    for end in ("origin", "insertion"):
        for hit in re.finditer(end + r" at the measured site \((.*?)\): (.*?); ([0-9.]+) mm from the atlas contact area's centre", body):
            note = hit.group(2)
            if not any(s in note for s in STAGE7):
                continue
            onto = re.search(r"\(([0-9.]+) mm from that place\)", note)
            head = re.search(r"([0-9.]+)° from the articular axis.*?\(([-+0-9.]+) mm off the head's sphere\)", note)
            extra = (f"{onto.group(1)} mm onto the bone" if onto else
                     f"{head.group(1)}° from the axis, {head.group(2)} mm off the sphere" if head else "")
            print(f"{name:32s} {end:9s} moved {hit.group(3):>5s} mm  {extra}")
