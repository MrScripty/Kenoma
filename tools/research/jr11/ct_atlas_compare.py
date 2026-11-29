"""Joint round 11: the atlas forearm measured as `ct_forearm.py` measures CT.

For the atlas radius (FJ3349) and ulna (FJ3391) in the seated pose of
models/arm/elbow-seated.json, turned about the seated forearm axis to each
rotation (the model's `forearm_pronation`, positive pronation; the atlas's
own pose is its reference angle, about 77 deg of supination), it measures,
like `ct_forearm.py` on MULTIS CT:

- the ulna's shaft axis (least-squares line through 1 mm section centroids
  over 25-85 % of its length) and its length along that axis;
- at each level (% of the ulna from distal), in a 1 mm section square to
  that axis: the least distance between the two bones' surfaces and the
  distance between their centroids;
- the rotation proxy: the turn of the ulna-to-radius direction from the
  level nearest 20 % to the level nearest 70 %.

Then, for each donor's CSV from `ct_forearm.py` given on the command line, it
picks the atlas rotation whose rotation proxy is nearest the donor's (by
magnitude: the donors' side and the scanner's handedness are not recorded,
so the sign is not used), and prints the atlas's gaps beside the donor's at
the central band's levels (`noda2009`: 29-64 % of the ulna). Also printed:
the ratio of each donor's gaps to the atlas's, and the same after scaling
by bone length (each donor's ulna length over the atlas's).

Run: python3 -I ct_atlas_compare.py <worktree root> <donor csv> ...
numpy needed. Reuses jr9's mesh sampling and jr10's turn.
"""
import csv
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr9"))
import forearm_paths as jr9  # noqa: E402  (jr9's, before jr10's of the same name)

sys.path.insert(0, os.path.join(HERE, "..", "jr10"))
from interosseous_space import least_gap, turn  # noqa: E402

ROTATIONS = [-77.39, -60.0, -45.0, -30.0, -15.0, 0.0, 15.0, 30.0, 45.0, 60.0]
LEVELS = list(range(5, 90, 5))
BAND = (29, 64)


def ulna_axis(ulna, axis):
    s = ulna @ axis
    lo, hi = s.min(), s.max()
    centre, d = jr9.shaft_line(ulna, axis, lo + 0.25 * (hi - lo), lo + 0.85 * (hi - lo))
    t = (ulna - centre) @ d
    return centre, d, t.min(), t.max()


def measure(ulna, radius, centre, d, t0, t1):
    length = t1 - t0
    tu, tr = (ulna - centre) @ d, (radius - centre) @ d
    rows = {}
    for pct in LEVELS:
        level = t0 + pct / 100 * length
        a, b = ulna[np.abs(tu - level) < 0.5e-3], radius[np.abs(tr - level) < 0.5e-3]
        if len(a) < 10 or len(b) < 10:
            continue
        # Both sections lie square to the axis, so the 3-D least distance is
        # the in-section one to within the section's 1 mm thickness.
        gap = least_gap(a, b)
        v = b.mean(0) - a.mean(0)
        v = v - (v @ d) * d
        rows[pct] = (1e3 * gap, 1e3 * np.linalg.norm(v), v)
    return rows, length


def proxy(rows, d):
    near = lambda p: rows[min(rows, key=lambda k: abs(k - p))][2]  # noqa: E731
    a, b = near(20), near(70)
    return float(np.degrees(np.arctan2(np.cross(b, a) @ d, b @ a)))


def main():
    root = Path(sys.argv[1])
    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    arm = json.loads((root / "models/arm/arm.json").read_text())
    reference = next(j["reference_angle"] for b in arm["bodies"] for j in b.get("joints", [])
                     if j["coordinate"] == "forearm_pronation")
    seat = seated["seating"]
    rot, tr = np.array(seat["ulna"]["rotation"]), np.array(seat["ulna"]["translation"])
    slide = np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    centre_axis = np.array(seat["forearm_point"])
    ulna = jr9.load_obj(root / jr9.ATLAS / "FJ3391.obj", 0.5e-3) @ rot.T + tr
    radius0 = jr9.load_obj(root / jr9.ATLAS / "FJ3349.obj", 0.5e-3) @ rot.T + tr + slide
    c, d, t0, t1 = ulna_axis(ulna, axis)
    # The shaft axis points towards the elbow, as the CT's +z does.
    if d @ axis < 0:
        d, (t0, t1) = -d, (-t1, -t0)
    print(f"atlas ulna: {1e3 * (t1 - t0):.1f} mm along its shaft axis, {np.degrees(np.arccos(d @ axis)):.1f} deg from the forearm's rotation axis")
    atlas = {}
    for r in ROTATIONS:
        radius = turn(radius0, centre_axis, axis, np.radians(r) - reference)
        rows, length = measure(ulna, radius, c, d, t0, t1)
        atlas[r] = (rows, proxy(rows, d))
        band = [rows[p][0] for p in rows if BAND[0] <= p <= BAND[1]]
        print(f"atlas rot {r:+6.1f}: proxy turn {atlas[r][1]:+6.1f} deg; least gap by level "
              + " ".join(f"{p}:{rows[p][0]:.1f}" for p in sorted(rows))
              + f"; band mean {np.mean(band):.1f} mm")
    atlas_length = 1e3 * (t1 - t0)
    for path in sys.argv[2:]:
        with open(path) as fh:
            donor = list(csv.DictReader(fh))
        name = donor[0]["donor"]
        lv = np.array([float(r["level_pct"]) for r in donor])
        gaps = np.array([float(r["least_gap_mm"]) for r in donor])
        cents = np.array([float(r["centroid_distance_mm"]) for r in donor])
        dirs = [np.array([float(r["dir_y"]), float(r["dir_x"])]) for r in donor]
        a20 = dirs[int(np.argmin(abs(lv - 20)))]
        a70 = dirs[int(np.argmin(abs(lv - 70)))]
        cross = a70[0] * a20[1] - a70[1] * a20[0]
        donor_turn = float(np.degrees(np.arctan2(cross, a70 @ a20)))
        best = min(ROTATIONS, key=lambda r: abs(abs(atlas[r][1]) - abs(donor_turn)))
        rows = atlas[best][0]
        print(f"\ndonor {name}: proxy turn {donor_turn:+.1f} deg; nearest atlas rotation {best:+.1f} deg (turn {atlas[best][1]:+.1f})")
        ratios = []
        for p in sorted(rows):
            g = float(np.interp(p, lv, gaps))
            cd = float(np.interp(p, lv, cents))
            mark = " (band)" if BAND[0] <= p <= BAND[1] else ""
            print(f"  {p:2d} %: least gap donor {g:5.1f} mm, atlas {rows[p][0]:5.1f} mm; "
                  f"centroids donor {cd:5.1f}, atlas {rows[p][1]:5.1f} mm{mark}")
            if BAND[0] <= p <= BAND[1]:
                ratios.append(g / rows[p][0])
        print(f"  band: donor / atlas gap ratio mean {np.mean(ratios):.2f} (range {min(ratios):.2f}-{max(ratios):.2f})")


if __name__ == "__main__":
    main()
