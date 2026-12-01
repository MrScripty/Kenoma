"""Elbow round E1: where the biceps insertion and its radius-shaft cylinder
lie about the forearm, in the atlas (reference) pose of an arm.json.

python3 -I bearings.py <worktree root> [arm.json relative path] [landmark column]

Prints the insertion's bearing about the forearm's rotation axis (the
shaft cylinder's axis) and about the radius's own axis (R44a's frame: the
radial head's top centre to the distal centre), from the radial styloid
(RS) and from the front of the forearm (the direction flexion moves the
forearm, perpendicular to the elbow's flexion axis). Angles in degrees,
positive about the axis pointing proximally.
"""
import json
import sys

import numpy as np

root = sys.argv[1]
arm_path = sys.argv[2] if len(sys.argv) > 2 else "models/arm/arm.json"
column = sys.argv[3] if len(sys.argv) > 3 else "atlas"
arm = json.load(open(f"{root}/{arm_path}"))
marks = json.load(open(f"{root}/models/imaging/multis-invitro/shape/stage3/atlas_map.json"))
lm = {k: np.array(v[column]) / 1000 for k, v in marks["bones"]["radius"]["landmarks_world_mm"].items()}
biceps = next(m for m in arm["muscles"] if m["name"] == "biceps_long")
shaft = next(w for w in biceps["wraps"] if w["body"] == "radius")["surface"]["cylinder"]
P = np.array(shaft["point"])
A = np.array(shaft["axis"]) / np.linalg.norm(shaft["axis"])
insertion = np.array(biceps["points"][-1]["at"])
ulna = next(b for b in arm["bodies"] if b["name"] == "ulna")
f = np.array(ulna["joints"][0]["axis"])
f /= np.linalg.norm(f)
pron = next(b for b in arm["bodies"] if b["name"] == "radius")["joints"][0]
print(f"reference forearm_pronation {np.degrees(pron['reference_angle']):.1f}")


def flat(v, ax):
    return v - ax * v.dot(ax)


def bearing(v, ref, ax):
    v, ref = flat(v, ax), flat(ref, ax)
    return float(np.degrees(np.arctan2(np.cross(ref, v).dot(ax), ref.dot(v))))


front = np.cross(A, f)
rs = lm["RS"] - lm["radius_distal_centre"]
top = lm["radius_head_top_centre"]
R = lm["radius_distal_centre"] - top
R /= np.linalg.norm(R)
if R.dot(A) < 0:
    R = -R
R_up = R  # proximal, as A (flipped above)
print(f"angle between the rotation axis and the radius's axis {np.degrees(np.arccos(abs(R.dot(A)))):.1f}")
for name, ax, centre in [("rotation axis (cylinder)", A, P), ("radius axis (R44a)", R_up, top)]:
    print(f"about the {name}:")
    print(f"  insertion from RS {bearing(insertion - centre, rs, ax):7.1f}")
    print(f"  front from RS     {bearing(front, rs, ax):7.1f}")
    print(f"  insertion from front {bearing(insertion - centre, front, ax):7.1f}")
print(f"cylinder point from the radius axis {np.linalg.norm(flat(P - top, R)) * 1e3:.1f} mm; "
      f"insertion height below the head top {(insertion - top).dot(R) * 1e3:.1f} mm")
