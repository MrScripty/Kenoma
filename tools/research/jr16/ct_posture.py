#!/usr/bin/env python3
"""Joint round 16: in which forearm rotation do the three CT wrists' ulnar heads sit on the radius?

    python3 -I tools/research/jr16/ct_posture.py

Joint round 15 compared each CT wrist's ulnar head on the radius (`../jr15/ct_relations.json`, the head's centroid
within 12 mm of its distal end, carried onto the atlas radius by carpus round 1's registration) with the atlas's
in the atlas's own pose, 78.36 degrees of supination. The static CT's forearm rotation is not stated in the record
(`models/ct/andreassen2026/sources/README.txt`). On the model's forearm axis (`druj_rotation.py`'s frames), the
ulna's head relative to the radius orbits the axis as the forearm turns, so the comparison depends on the pose.
This prints, for the ulna as drawn, shortened (3.86 mm) and as built (shortened and seated), the head's place in
the radius frame (RCS: x ulnar, y volar, z distal) through the joint's range, its distance from the CT mean and from
each wrist, and the rotation that fits best. Standard library only; seconds.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
import druj_rotation as D  # noqa: E402

C, L, JR = D.C, D.L, D.JR


def main():
    with open(os.path.join(ROOT, "tools", "research", "jr15", "ct_relations.json")) as fh:
        ct = json.load(fh)
    with open(os.path.join(ROOT, "tools", "research", "jr15", "out_joint_fit.json")) as fh:
        fit = json.load(fh)
    with open(os.path.join(ROOT, "models", "arm", "elbow-seated.json")) as fh:
        seating = json.load(fh)["seating"]
    with open(os.path.join(ROOT, "models", "arm", "arm.json")) as fh:
        arm = json.load(fh)
    joint = next(j for b in arm["bodies"] if b["name"] == "radius" for j in b["joints"])
    reference = math.degrees(joint["reference_angle"])
    lo, hi = (math.degrees(x) for x in joint["range"])
    ax = ct["rcs_axes_in_atlas"]
    RR = [ax["ulnar"], ax["volar"], ax["distal"]]  # rows: RCS axes in atlas
    R = seating["ulna"]["rotation"]
    t = seating["ulna"]["translation"]
    RT = L.transpose(R)
    point = L.matvec(D.WT, L.scale(L.matvec(RT, L.sub(seating["forearm_point"], t)), 1e3))
    axis = L.unit(L.matvec(D.WT, L.matvec(RT, seating["forearm_axis"])))
    slide = L.scale(L.matvec(D.WT, L.matvec(RT, seating["radius_slide"])), 1e3)
    heads = {p: L.matvec(RR, ct["participants"][p]["ulnar_head"]) for p in "123"}
    mean = [L.mean([heads[p][k] for p in "123"]) for k in range(3)]
    print("CT ulnar heads on the atlas radius (RCS, mm): "
          + "; ".join(f"P{p} {C.fmt(heads[p], 2)}" for p in "123") + f"; mean {C.fmt(mean, 2)}")
    ulna_v, _ = C.atlas_obj.load(C.ATLAS["Ulna"])
    for which in ("atlas", "short", "fit"):
        V = D.corrected_ulna([tuple(v) for v in ulna_v], fit, ax, which)
        # the radius is slid by the seating relative to the ulna: in the radius's frame the ulna moves by -slide
        head, _ = head_centre(V, ax["distal"])
        head = L.sub(head, slide)
        rows = []
        for angle in [round(lo, 2)] + list(range(-80, 80, 5)) + [round(hi, 2)]:
            if not lo <= angle <= hi:
                continue
            # the radius turned by (angle - reference) about the axis = the ulna turned the other way in its frame
            Rz = D.rodrigues(axis, math.radians(reference - angle))
            h = L.add(L.matvec(Rz, L.sub(head, point)), point)
            rcs = L.matvec(RR, h)
            rows.append((angle, rcs, math.dist(rcs, mean), [math.dist(rcs, heads[p]) for p in "123"]))
        at_ref = min(rows, key=lambda r: abs(r[0] - reference))
        best = min(rows, key=lambda r: r[2])
        print(f"\nulna {which}: rotation | head (RCS) | from CT mean | from P1, P2, P3 (mm)")
        for angle, rcs, d, each in rows:
            mark = " <- reference" if (angle, rcs) == (at_ref[0], at_ref[1]) else (" <- best" if angle == best[0]
                                                                                  else "")
            print(f"  {angle:+7.2f} | {C.fmt(rcs, 2)} | {d:.2f} | {', '.join(f'{x:.2f}' for x in each)}{mark}")
        print(f"  best fit to the CT mean at {best[0]:+.0f} deg ({best[2]:.2f} mm); at the reference pose "
              f"{at_ref[2]:.2f} mm")


def head_centre(V, distal):
    tip = max(L.dot(v, distal) for v in V)
    pts = [v for v in V if L.dot(v, distal) > tip - 12.0]
    return [L.mean([p[i] for p in pts]) for i in range(3)], tip


if __name__ == "__main__":
    main()
