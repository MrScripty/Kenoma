"""Joint round 13: the atlas forearm bones' osteometric lengths and where
the atlas's +4.3 mm ulnar variance lies along the forearm.

Measured on the BodyParts3D surfaces (FJ3349 radius, FJ3391 ulna, FJ3393
humerus is not needed), sampled 0.5 mm apart over their triangles:

- **maximum length** (Martin M1, the osteometric board): the bone's extent
  along its own long axis (principal axis of the surface points), and the
  largest distance between a point of its proximal and of its distal tenth;
- **physiological length** (Martin M2, constructed on a mesh): radius, from
  the deepest point of the head's fovea to the most distal point of the
  joint surface's ulnar corner (the sigmoid notch's distal rim, as joint
  round 11's variance rule); ulna, from the deepest point of the trochlear
  notch to the most distal point of the head's dome (the styloid cut 6 mm
  from the head's centroid, as joint round 11's rule);
- in the seated pose (`models/arm/elbow-seated.json`), the levels along the
  forearm axis of the olecranon tip, the coronoid tip, the radial head's top
  and its fovea, the ulnar dome and the radius's distal rim, so that the
  variance can be split into its proximal (the head against the coronoid)
  and its length parts.

Also the Andreassen 2026 CT wrists' distal ends (CC BY 4.0), in their radius
frames (+z distal): the radius's distal-end shape (styloid above the rim,
the notch's height) and the ulnar head (dome above the head's sphere
centre), so that the atlas's distal ends can be compared with theirs shape
for shape, apart from the bones' lengths.

Run: python3 -I forearm_lengths.py <worktree root>   (numpy needed)
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr11"))
import druj_relation as jr11  # noqa: E402
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ownmesh4"))
import variant_bones as VB  # noqa: E402

RADIUS, ULNA = "FJ3349", "FJ3391"


def principal(points):
    c = points.mean(0)
    _, _, vt = np.linalg.svd(points - c, full_matrices=False)
    return c, vt[0]


def max_length(points):
    c, axis = principal(points)
    s = (points - c) @ axis
    extent = s.max() - s.min()
    lo = points[s < s.min() + 0.1 * extent]
    hi = points[s > s.max() - 0.1 * extent]
    best = 0.0
    for i in range(0, len(lo), 800):
        d = ((lo[i:i + 800, None, :] - hi[None, :, :]) ** 2).sum(-1)
        best = max(best, float(np.sqrt(d.max())))
    return extent, best, axis


def dome_and_rim(radius, ulna, distal, cut=6.0, reach=8.0):
    """Joint round 11's rule: the ulnar dome's most distal point and the
    radius's most distal point within `reach` of the ulna (mm levels along
    `distal`), and the head's centroid."""
    su, sr = ulna @ distal, radius @ distal
    head = ulna[su > su.max() - 15.0]
    centre = head.mean(0)
    off = head - centre
    off = off - np.outer(off @ distal, distal)
    dome = head[np.linalg.norm(off, axis=1) < cut]
    tip = float((dome @ distal).max())
    cand = radius[sr > tip - 15.0]
    end = ulna[su > tip - 25.0]
    keep = np.zeros(len(cand), bool)
    for i in range(0, len(cand), 1500):
        d = ((cand[i:i + 1500, None, :] - end[None, :, :]) ** 2).sum(-1)
        keep[i:i + 1500] = np.sqrt(d.min(1)) < reach
    rim = float((cand[keep] @ distal).max())
    styloid = float(sr.max())
    return tip, rim, styloid, centre, float(su.max())


def sphere_fit(points):
    a = np.c_[2 * points, np.ones(len(points))]
    b = (points ** 2).sum(1)
    x, *_ = np.linalg.lstsq(a, b, rcond=None)
    centre = x[:3]
    return centre, float(np.sqrt(x[3] + centre @ centre))


def head_sphere(ulna, distal, tip):
    """The ulnar head's seat for the sigmoid notch: the head's surface 3-12 mm
    proximal of the dome, fitted with a sphere (centre level along `distal`)."""
    s = ulna @ distal
    band = ulna[(s > tip - 12.0) & (s < tip - 3.0)]
    centre, r = sphere_fit(band)
    return float(centre @ distal), r


def shaft_axis(radius, distal, near=20.0, far=35.0, rounds=4):
    """The radius's distal-shaft axis: the line through the centroids of its
    1 mm slices `near`-`far` mm proximal of its most distal point (the CT
    slabs reach 38-46 mm, so only this much is common), unit, pointing
    distally. The slices are cut square to the axis found, starting from
    `distal`, a few rounds, so that a tilted start does not bias the
    centroids of the flaring metaphysis."""
    a = distal
    for _ in range(rounds):
        s = radius @ a
        end = s.max()
        cents = np.array([radius[np.abs(s - lev) < 0.5].mean(0) for lev in np.arange(end - far, end - near, 1.0)])
        _, new = principal(cents)
        a = new if new @ distal > 0 else -new
    return a


def central_dome(ulna, distal, within=3.0):
    """How far the ulnar head's central dome (points within `within` mm of the
    head's centroid line) lies from the ulna's most distal point (the styloid
    tip, or the dome where no styloid stands beyond it), mm (negative:
    proximal)."""
    s = ulna @ distal
    tip = s.max()
    head = ulna[s > tip - 15.0]
    off = head - head.mean(0)
    off = off - np.outer(off @ distal, distal)
    return float((head[np.linalg.norm(off, axis=1) < within] @ distal).max() - tip)


def main():
    root = Path(sys.argv[1])
    atlas_dir = root / jr11.jr9.ATLAS
    radius_w = 1e3 * jr11.jr9.load_obj(atlas_dir / f"{RADIUS}.obj", 0.5e-3)
    ulna_w = 1e3 * jr11.jr9.load_obj(atlas_dir / f"{ULNA}.obj", 0.5e-3)

    print("## Atlas bones, maximum length (Martin M1, mm)")
    for name, pts in (("radius", radius_w), ("ulna", ulna_w)):
        extent, chord, _ = max_length(pts)
        print(f"{name}: extent along own axis {extent:.1f}; largest end-to-end chord {chord:.1f}")
    r_ext = max_length(radius_w)[0]
    u_ext = max_length(ulna_w)[0]
    print(f"ratio radius/ulna (extent): {r_ext / u_ext:.3f}")

    seated = json.loads((Path(VB.arm_path("elbow-seated.json"))).read_text())
    seat = seated["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    axis = np.array(seat["forearm_axis"])
    distal = -axis / np.linalg.norm(axis)
    ulna = ulna_w @ rot.T + tr
    radius = radius_w @ rot.T + tr + slide

    tip, rim, styloid, _, ulna_end = dome_and_rim(radius, ulna, distal)
    su, sr = ulna @ distal, radius @ distal
    olecranon = float(su.min())
    head_top = float(sr.min())
    # The fovea's deepest point: on the head's proximal 8 mm, the point
    # nearest the axis's level among those within 6 mm of the head's axis
    # line (the dish's middle), i.e. the most distal of the proximal face.
    head = radius[sr < head_top + 8.0]
    hc = head.mean(0)
    off = head - hc
    off = off - np.outer(off @ distal, distal)
    face = head[np.linalg.norm(off, axis=1) < 6.0]
    # The proximal face: for each point in the dish, keep the most proximal
    # on its line; then the deepest (most distal) of those.
    keys = np.round((face - np.outer(face @ distal, distal)) / 0.75).astype(int)
    best = {}
    for k, p in zip(map(tuple, keys), face):
        v = p @ distal
        if k not in best or v < best[k]:
            best[k] = v
    fovea = max(best.values())
    # The coronoid tip: the most proximal-anterior point of the notch's
    # distal lip. Take the ulna's points within 25 mm below the olecranon
    # tip's level... coronoid: the most proximal ulna point in front of the
    # forearm axis line within 40 mm of the radial head's level.
    triad_ant = np.array([1.0, 0.0, 0.0])  # world x is forward
    ant = triad_ant - distal * (triad_ant @ distal)
    ant /= np.linalg.norm(ant)
    centre_line = radius[sr < head_top + 20.0].mean(0)
    front = ulna[((ulna - centre_line) @ ant > 0.0) & (su < head_top + 40.0) & (su > olecranon + 10.0)]
    coronoid = float((front @ distal).min())
    # The trochlear notch's deepest point: the ulna's most posterior-distal
    # dip between olecranon and coronoid is awkward on a mesh; record the
    # notch's mid-level (halfway, constructed).
    print("\n## Seated pose: levels along the forearm axis (mm, + distal, from the radial head's top)")
    levels = {
        "olecranon tip": olecranon,
        "radial head top (rim)": head_top,
        "radial head fovea (deepest)": fovea,
        "coronoid tip": coronoid,
        "ulnar dome (styloid cut 6 mm)": tip,
        "radius distal rim at the ulna (8 mm)": rim,
        "radial styloid tip": styloid,
        "ulnar styloid tip": ulna_end,
    }
    for k, v in levels.items():
        print(f"{k}: {v - head_top:+.2f}")
    print(f"ulnar variance (rule of joint round 11): {tip - rim:+.2f}")
    print(f"radius head-top to distal rim (along axis): {rim - head_top:.2f}")
    print(f"radius fovea to distal rim (physiological, constructed): {rim - fovea:.2f}")
    print(f"radius head top to styloid (M1 along the forearm axis): {styloid - head_top:.2f}")
    print(f"ulna olecranon to ulnar styloid (M1 along the forearm axis): {ulna_end - olecranon:.2f}")
    print(f"ulna coronoid tip to dome (along axis): {tip - coronoid:.2f}")
    print(f"coronoid tip relative to radial head top: {coronoid - head_top:+.2f} (+ = coronoid distal)")
    print(f"radial styloid beyond the ulnar dome (radial length-like): {styloid - tip:.2f}")
    print(f"radial styloid beyond the distal rim (radial height on the axis): {styloid - rim:.2f}")
    hc_level, hr = head_sphere(ulna, distal, tip)
    print(f"ulnar head sphere: radius {hr:.2f} mm, dome {tip - hc_level:.2f} mm beyond its centre")

    print("\n## The variance along the radius's own distal-shaft axis (as radiographs read it)")
    ad = shaft_axis(radius, distal)
    print(f"atlas distal-shaft axis is {np.degrees(np.arccos(ad @ distal)):.1f} deg from the seated forearm axis")
    t2, r2, s2, _, _ = dome_and_rim(radius, ulna, ad)
    print(f"atlas, along it: variance {t2 - r2:+.2f}; radial styloid beyond the rim {s2 - r2:.2f}")
    print(f"ulna's distal end: the head's central dome (within 3 mm of the head's axis) "
          f"{central_dome(ulna, distal):+.2f} mm from the ulna's most distal point")

    print("\n## Andreassen 2026 CT wrists (radius frame, +z distal), distal ends only")
    z = np.array([0.0, 0.0, 1.0])
    for p in (1, 2, 3):
        rv, rt = jr11.r19a.load_stl(root / "models/ct/andreassen2026", p, "Radius")
        uv, ut = jr11.r19a.load_stl(root / "models/ct/andreassen2026", p, "Ulna")
        r = jr11.densify(np.array(rv), np.array(rt), 1.0)
        u = jr11.densify(np.array(uv), np.array(ut), 1.0)
        tip, rim, styloid, _, uend = dome_and_rim(r, u, z)
        hc_level, hr = head_sphere(u, z, tip)
        print(
            f"participant {p}: captured radius {np.ptp(r @ z):.1f} mm, ulna {np.ptp(u @ z):.1f} mm; "
            f"variance {tip - rim:+.2f}; styloid beyond rim {styloid - rim:.2f}; styloid beyond dome "
            f"{styloid - tip:.2f}; ulnar styloid beyond dome {uend - tip:.2f}; head sphere r {hr:.2f}, "
            f"dome {tip - hc_level:.2f} beyond centre"
        )
        a = shaft_axis(r, z)
        t2, r2, s2, _, _ = dome_and_rim(r, u, a)
        print(
            f"    own distal-shaft axis {np.degrees(np.arccos(a @ z)):.1f} deg from z: variance "
            f"{t2 - r2:+.2f}; styloid beyond rim {s2 - r2:.2f}; central dome "
            f"{central_dome(u, z):+.2f} mm from the ulna's most distal point"
        )


if __name__ == "__main__":
    main()
