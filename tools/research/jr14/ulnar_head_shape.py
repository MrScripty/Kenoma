"""Joint round 14, item 2: the atlas ulnar head's shape against the three
Andreassen 2026 CT ulnar heads (CC BY 4.0), like for like.

Joint round 13 found the atlas's central dome level with its most distal
point (0.00 mm) where each CT ulna's styloid stands 1.3-2.9 mm beyond the
dome, and proposed lowering the dome. It read the atlas along the seated
forearm's rotation axis and the CT ulnae along their radius frame's z. This
reads all four in the same frame, along each radius's own distal-shaft axis
(`forearm_lengths.shaft_axis`), with two definitions of the dome:

1. joint round 13's `central_dome`: the most distal point within 3 mm of the
   centroid line of the head's distal 15 mm, against the ulna's most distal
   point (the styloid tip);
2. the apex on the axis of the sphere fitted to the head's seat (3-12 mm
   proximal of the tip), within 3 mm of it, against the same tip.

It also prints joint round 11's variance rule (the most distal ulna point
within 6 mm of the head's centroid line against the radius's rim) and how
far the ulna's tip stands beyond that rule's dome (0: the rule reads the
styloid), and where the lunate comes closest to the ulna (the head frame:
rho from the sphere's axis, theta from the styloid's side, h from the tip).

Run: python3 -I ulnar_head_shape.py <worktree root>   (numpy; a few minutes)
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr13"))
sys.path.insert(0, os.path.join(HERE, "..", "carpus2"))
import forearm_lengths as fl  # noqa: E402
import joint_spaces as J  # noqa: E402

W = np.array(J.W)


def closest(a, b):
    lo, hi = b.min(0) - 8, b.max(0) + 8
    a = a[np.all((a > lo) & (a < hi), axis=1)]
    best = (np.inf, None)
    for i in range(0, len(a), 1000):
        dd = ((a[i:i + 1000, None, :] - b[None, :, :]) ** 2).sum(-1)
        j = np.unravel_index(dd.argmin(), dd.shape)
        if dd[j] < best[0] ** 2:
            best = (float(np.sqrt(dd[j])), a[i + j[0]])
    return best


def sphere_frame(u, d):
    s = u @ d
    tip = s.max()
    c, r = fl.sphere_fit(u[(s > tip - 12) & (s < tip - 3)])
    c = c - d * (c @ d)
    sty = u[np.argmax(s)]
    e1 = sty - d * (sty @ d) - c
    e1 /= np.linalg.norm(e1)
    return c, e1, np.cross(d, e1), tip, r


def read(label, radius, ulna, d, lunate=None):
    tip_rule, rim, _, _, uend = fl.dome_and_rim(radius, ulna, d)
    c, e1, e2, tip, hr = sphere_frame(ulna, d)
    rel = ulna - c
    rho = np.hypot(rel @ e1, rel @ e2)
    apex = float((ulna @ d - tip)[rho < 3].max())
    sty = ulna[np.argmax(ulna @ d)] - c
    line = (f"{label}: variance (rule) {tip_rule - rim:+.2f}; tip beyond the rule's dome {uend - tip_rule:+.2f}; "
            f"central dome {fl.central_dome(ulna, d):+.2f}; sphere-axis apex {apex:+.2f}; head sphere r {hr:.2f}; "
            f"styloid {np.hypot(sty @ e1, sty @ e2):.1f} mm off the sphere's axis")
    if lunate is not None:
        g, q = closest(ulna, lunate)
        q = q - c
        line += (f"; lunate-ulna {g:.2f} mm at rho {np.hypot(q @ e1, q @ e2):.1f}, theta "
                 f"{abs(np.degrees(np.arctan2(q @ e2, q @ e1))):.0f}, h {(q + c) @ d - tip:+.2f}")
    print(line)
    return apex, fl.central_dome(ulna, d)


def main():
    root = Path(sys.argv[1])
    atlas = root / fl.jr11.jr9.ATLAS
    ulna_w = 1e3 * fl.jr11.jr9.load_obj(atlas / "FJ3391.obj", 0.5e-3)
    radius_w = 1e3 * fl.jr11.jr9.load_obj(atlas / "FJ3349.obj", 0.5e-3)
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    distal = -axis / np.linalg.norm(axis)
    radius = radius_w @ rot.T + tr + slide
    ulna = ulna_w @ rot.T + tr
    print("## The atlas, seated (as joint round 13 read it)")
    read("along the seated forearm axis (joint round 13's atlas frame)", radius, ulna, distal)
    read("along the radius's own distal-shaft axis", radius, ulna, fl.shaft_axis(radius, distal))

    print("\n## The atlas in the arm model's frame (unseated), with the model's lunate")
    arm = json.loads((root / "models/arm/arm.json").read_text())
    bone = next(b for b in arm["carpus"]["seated"] if b["mesh"] == "FJ3374")
    lv, lf = J.atlas_obj.load("FJ3374")
    lunate = (np.array(lv) @ W.T) @ np.array(bone["rotation"]).T + 1e3 * np.array(bone["translation"])
    lunate = fl.jr11.densify(lunate, np.array(lf), 0.4)
    read("along the radius's own distal-shaft axis", radius_w, ulna_w,
         fl.shaft_axis(radius_w, np.array([0.0, -1.0, 0.0])), lunate)

    print("\n## Andreassen 2026 CT wrists, along each radius's own distal-shaft axis")
    apexes, domes = [], []
    for p in (1, 2, 3):
        def load(name, spacing):
            v, t = fl.jr11.r19a.load_stl(root / "models/ct/andreassen2026", p, name)
            return fl.jr11.densify(np.array(v), np.array(t), spacing)
        r, u, lu = load("Radius", 0.6), load("Ulna", 0.4), load("Lunate", 0.4)
        a, cdome = read(f"participant {p}", r, u, fl.shaft_axis(r, np.array([0.0, 0.0, 1.0])), lu)
        apexes.append(a)
        domes.append(cdome)
    print(f"\nCT means: central dome {np.mean(domes):+.2f} (range {min(domes):+.2f} to {max(domes):+.2f}); "
          f"sphere-axis apex {np.mean(apexes):+.2f} (range {min(apexes):+.2f} to {max(apexes):+.2f})")


if __name__ == "__main__":
    main()
