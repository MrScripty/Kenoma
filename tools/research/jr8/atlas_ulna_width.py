"""Joint round 8: how far laterally the atlas ulna's notch reaches.

The atlas ulna (BodyParts3D 4.0, FJ3391) in the seated pose of
models/arm/elbow-seated.json, its triangles sampled 0.3 mm apart, about the
fitted trochlear axis: per 1 mm section along the axis, the arc of the
surface that faces the axis (outward normal towards it, cosine above 0.3)
within 16 mm of it, and its least radius. The model's notch ran from the
medial crest to the lateral crest of the fitted trochlea; joint round 7's
MULTIS notches reach 1.03-1.35 groove radii lateral of the groove.

Run: python3 -I atlas_ulna_width.py <worktree root>
numpy needed.
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from humerus_profile import load_obj  # noqa: E402


def main():
    root = Path(sys.argv[1])
    seated = json.loads((root / "models/arm/elbow-seated.json").read_text())
    h = seated["humeroulnar"]
    axis = np.array(h["axis"]) / np.linalg.norm(h["axis"])
    point = np.array(h["axis_point"])
    zero = np.array(h["zero_direction"])
    side = np.cross(axis, zero)
    seat = seated["seating"]["ulna"]
    rot, tr = np.array(seat["rotation"]), np.array(seat["translation"])
    vs, fs = load_obj(root / "models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3391.obj", faces=True)
    vs = vs @ rot.T + tr
    pts, nrm = [], []
    for f in fs:
        a, b, c = vs[f]
        n = np.cross(b - a, c - a)
        if np.linalg.norm(n) == 0:
            continue
        n = n / np.linalg.norm(n)
        k = int(np.ceil(max(np.linalg.norm(b - a), np.linalg.norm(c - a), np.linalg.norm(c - b)) / 0.3e-3))
        for i in range(k + 1):
            for j in range(k + 1 - i):
                pts.append(a + (b - a) * i / k + (c - a) * j / k)
                nrm.append(n)
    pts, nrm = np.array(pts), np.array(nrm)
    rel = pts - point
    s = rel @ axis
    radial = rel - np.outer(s, axis)
    r = np.linalg.norm(radial, axis=1)
    out = radial / r[:, None]
    facing = -(out * nrm).sum(1)
    ang = np.degrees(np.arctan2(radial @ side, radial @ zero))
    groove = -6.0e-3
    first, last = h["notch_along"]
    fitted = h.get("notch_along_fitted", h["notch_along"])
    print(f"notch_along now {1e3 * first:+.2f}..{1e3 * last:+.2f} mm; fitted {1e3 * fitted[0]:+.2f}..{1e3 * fitted[1]:+.2f}; groove about {1e3 * groove:+.1f}")
    print("  s mm  from groove  facing arc (deg, 5-deg bins)  least r (mm)  angle span")
    for k in range(-16, 14):
        sc = groove + k * 1e-3
        m = (np.abs(s - sc) <= 0.5e-3) & (r < 0.016) & (facing > 0.3)
        if m.sum() < 5:
            print(f"  {1e3 * sc:+5.1f}  {k:+4d}   -")
            continue
        bins = np.unique(np.floor(ang[m] / 5).astype(int))
        print(f"  {1e3 * sc:+5.1f}  {k:+4d}   {5 * len(bins):4d}   {1e3 * r[m].min():6.2f}   {ang[m].min():+7.1f}..{ang[m].max():+7.1f}")


if __name__ == "__main__":
    main()
