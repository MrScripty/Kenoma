"""Elbow round E1: the straight-line geometry that sets an elbow flexor's
peak angle, read from an arm.json in the flexion plane.

python3 -I flexion_plane.py <worktree root> [arm.json relative path]

A straight line from a humeral point G to a forearm point I has its largest
moment arm about the flexion axis when it is square to the line from the
axis to I. With both points on their bones' lines through the axis, that is
at 90° + asin(|OI| / |OG|); a point lying in front of its bone's line
(towards the flexion side) brings the peak earlier by its angle. This
prints, for the biceps (its insertion and the radius-shaft cylinder's
centre at that level, forearm neutral and palm up) and brachialis, the
distances, the angles of OI from the forearm's line and of OG from the
upper arm's line (positive towards the front), and the peak of the
straight line found by turning the forearm about the flexion axis.
Angles in degrees, distances in mm.
"""
import json
import sys

import numpy as np

root = sys.argv[1]
arm = json.load(open(f"{root}/{sys.argv[2] if len(sys.argv) > 2 else 'models/arm/arm.json'}"))
marks = {m["name"]: np.array(m["at"]) for m in arm["landmarks"]}
bodies = {b["name"]: b for b in arm["bodies"]}
O = np.array(bodies["ulna"]["joint_centre"])
f = np.array(bodies["ulna"]["joints"][0]["axis"])
f /= np.linalg.norm(f)
e0 = np.degrees(bodies["ulna"]["joints"][0]["reference_angle"])
rot_axis = np.array(bodies["radius"]["joints"][0]["axis"])
rot_axis /= np.linalg.norm(rot_axis)
rot_centre = np.array(bodies["radius"]["joint_centre"])
p0 = np.degrees(bodies["radius"]["joints"][0]["reference_angle"])
S = marks["shoulder_centre"]
W = (marks["radial_styloid"] + marks["ulnar_styloid"]) / 2


def turn(p, centre, axis, degrees):
    """Rotate p about the line through centre along axis (right hand)."""
    t = np.radians(degrees)
    v = p - centre
    return centre + v * np.cos(t) + np.cross(axis, v) * np.sin(t) + axis * axis.dot(v) * (1 - np.cos(t))


def flat(v):
    return v - f * v.dot(f)


def signed(a, b):
    """Angle from a to b about f, degrees."""
    a, b = flat(a), flat(b)
    return float(np.degrees(np.arctan2(np.cross(a, b).dot(f), a.dot(b))))


upper = O - S  # the builder's upper_arm (elbow - shoulder)
forearm = W - O
print(f"reference flexion {e0:.1f} (builder's angle {signed(upper, forearm):.1f}); pronation {p0:.1f}")
# The front: the side flexion moves the forearm towards, at the reference pose.
front_forearm = np.cross(f, flat(forearm))


def analyse(name, G, I, on_radius, pronation):
    if on_radius:
        I = turn(I, rot_centre, rot_axis, pronation - p0)
    OI, OG = flat(I - O), flat(G - O)
    # front of the forearm's line: positive angle towards the flexion side
    a_I = signed(forearm, I - O)
    a_I = a_I if np.cross(flat(forearm), OI).dot(f) * 0 == 0 else a_I
    a_G = signed(-upper, G - O)
    best = (0.0, 0.0)
    for k in range(0, 1401):
        q = k / 10
        Iq = turn(I, O, f, q - e0)
        u = flat(G - Iq)
        u /= np.linalg.norm(u)
        m = np.cross(flat(Iq - O), u).dot(f)
        if abs(m) > abs(best[0]):
            best = (m, q)
    print(f"{name:34s} |OI| {np.linalg.norm(OI)*1e3:5.1f}  |OG| {np.linalg.norm(OG)*1e3:6.1f}  "
          f"OI from forearm line {a_I:6.1f}  OG from upper-arm line {a_G:6.1f}  "
          f"straight-line peak {abs(best[0])*1e3:5.1f} at {best[1]:5.1f}")


biceps = next(m for m in arm["muscles"] if m["name"] == "biceps_long")
G = np.array(biceps["points"][1]["at"])
I = np.array(biceps["points"][-1]["at"])
C = np.array(next(w for w in biceps["wraps"] if w["body"] == "radius")["surface"]["cylinder"]["point"])
for pron in (0.0, -78.2, -90.0):
    analyse(f"biceps insertion, pronation {pron:.0f}", G, I, True, pron)
    analyse(f"biceps shaft centre, pronation {pron:.0f}", G, C, True, pron)
brach = next(m for m in arm["muscles"] if m["name"] == "brachialis")
analyse("brachialis", np.array(brach["points"][0]["at"]), np.array(brach["points"][-1]["at"]), False, 0)
def curve(G, I, on_radius, pronation, angles):
    if on_radius:
        I = turn(I, rot_centre, rot_axis, pronation - p0)
    out = []
    for q in angles:
        Iq = turn(I, O, f, q - e0)
        u = (G - Iq) / np.linalg.norm(G - Iq)
        out.append(float(np.cross(Iq - O, u).dot(f)) * 1e3)
    return out


angles = list(range(60, 131, 10))
print("3-D straight-line levers at", angles)
print("  groove -> insertion, neutral", [round(v, 1) for v in curve(G, I, True, 0.0, angles)])
print("  groove -> shaft centre, neutral", [round(v, 1) for v in curve(G, C, True, 0.0, angles)])
shaft = next(w for w in biceps["wraps"] if w["body"] == "radius")["surface"]["cylinder"]
a = np.array(shaft["axis"]) / np.linalg.norm(shaft["axis"])
r = shaft["radius"]
e1 = (I - C) - a * (I - C).dot(a)
e1 /= np.linalg.norm(e1)
e2 = np.cross(a, e1)
print(f"flexion axis . cylinder axis {f.dot(a):.3f}")
for b in (-60, -87, -110, 87):
    T = C + r * (np.cos(np.radians(b)) * e1 + np.sin(np.radians(b)) * e2)
    print(f"  groove -> shaft point at {b}° from the insertion, neutral",
          [round(v, 1) for v in curve(G, T, True, 0.0, angles)])
for q in (60, 90):
    Gl = turn(turn(G, O, f, -(q - e0)), rot_centre, rot_axis, -(0.0 - p0))
    v = Gl - C
    fl = v - a * v.dot(a)
    print(f"  groove in the cylinder's frame at {q}°, neutral: height {v.dot(a)*1e3:.0f}, "
          f"distance {np.linalg.norm(fl)*1e3:.1f}, bearing "
          f"{np.degrees(np.arctan2(fl.dot(e2), fl.dot(e1))):.0f}")
print("signs: the angles are about the flexion axis; compare their signs with the forearm's own "
      f"turn in flexion: +1 flexes ({signed(forearm, turn(W, O, f, 10) - O):.1f} for a 10° flexion)")
