"""Own-mesh stage 8: where the shaft muscles' humeral attachments lie along the humerus, in an arm.json.

    python3 -I tools/research/ownmesh8/levels.py <arm.json> [<arm.json> ...]

For each humeral point of the deltoid, pectoralis major, latissimus dorsi and teres major parts: its distance along
the humerus from the shoulder's joint centre towards the elbow's (mm, positive distal), and its offsets forward and
lateral in the world frame (x forward, y up, z to the right). The model's points are the paths' attachment points,
as written by the builder; nothing is computed beyond the projection.
"""
import json
import sys

PREFIXES = ("pectoralis_major", "latissimus", "teres_major", "deltoid")


def levels(path):
    arm = json.load(open(path))
    bodies = {b["name"]: b for b in arm["bodies"]}
    gh = bodies["humerus"]["joint_centre"]
    elbow = bodies["ulna"]["joint_centre"]
    axis = [e - g for e, g in zip(elbow, gh)]
    norm = sum(x * x for x in axis) ** 0.5
    axis = [x / norm for x in axis]
    rows = []
    for muscle in arm["muscles"]:
        if not muscle["name"].startswith(PREFIXES):
            continue
        for point in muscle["points"]:
            if point["body"] != "humerus":
                continue
            r = [a - g for a, g in zip(point["at"], gh)]
            rows.append((muscle["name"], sum(a * b for a, b in zip(r, axis)) * 1e3, r[0] * 1e3, r[2] * 1e3))
    return rows


for path in sys.argv[1:]:
    print(path)
    for name, along, forward, lateral in levels(path):
        print(f"  {name:32s} distal {along:6.1f}  forward {forward:6.1f}  lateral {lateral:6.1f}")
