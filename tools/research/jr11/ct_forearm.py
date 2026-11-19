"""Joint round 11: the interosseous space along the forearm on MULTIS CT.

Usage:
  python3 -I ct_forearm.py <forearm.npy> <overview.npy> <labels.npz> <px_mm> <pz_mm> <slab_z0> <donor> <out_csv>

Inputs (untrusted data, MULTIS in vitro CT, CC BY 4.0, `multis-simtk`):
- `<forearm.npy>`: axial slices of the whole-arm CT over the forearm, every
  6th slice (`fetch_slices.py` from `../jr6/`, z indices in `<forearm.npy>.z.npy`);
- `<overview.npy>`: every 24th slice of the whole arm (jr6), used only to find
  the scanner's fixtures (blobs that sit at the same place in nearly every
  slice, including the upper arm's);
- `<labels.npz>`: jr6's segmented elbow slab (0 humerus, 1 ulna, 2 and 3 the
  radius's pieces), which says which forearm blob is the ulna at the elbow.

What it measures (computed here; each donor is an unloaded cadaver arm lying
on the scanner table, in whatever flexion and rotation it was scanned):

1. Each slice is thresholded at 300 HU and split into 8-connected blobs; the
   fixtures and blobs under 15 mm^2 are dropped. Where exactly two bones
   remain they are the radius and the ulna, told apart by following the
   ulna's centroid from the elbow slab distally (nearest centroid).
2. The ulna's axis: the least-squares line through its centroids over the
   shaft (25-85 % of its z extent). Its length: the distance along that axis
   from its most distal slice to the olecranon's tip in the elbow slab (the
   most proximal ulna voxel). Levels are % of that length from the distal
   end, as `noda2009`'s footprints are.
3. At each level: the least distance between the two bones' outlines in the
   slice, with the in-slice gap vector's component along the ulna's axis
   removed (the scanner's slices are not square to the forearm); the
   distance between the two centroids, likewise; and the direction from the
   ulna's centroid to the radius's in the plane square to the axis.
4. The rotation proxy: the angle by which that direction turns between the
   levels near 20 % and near 70 % of the ulna. With the forearm supinated
   the two bones lie side by side the whole way; in pronation the radius
   crosses the ulna and the direction turns. `ct_atlas_compare.py` measures
   the same angle on the atlas forearm at each rotation, so that each donor
   can be compared with the atlas at the rotation that matches it.

Writes one row per level to `<out_csv>`; prints a summary.
"""
import csv
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr6"))
import ctutil  # noqa: E402

HU = 300
MIN_AREA_MM2 = 15.0


def blobs(slice_, px):
    """(mask, centroid (y, x) px, area mm^2) of each blob above the threshold."""
    mask = slice_ > HU
    if not mask.any():
        return []
    lab, counts = label8(mask)
    out = []
    for i, n in enumerate(counts):
        area = n * px * px
        if area < MIN_AREA_MM2:
            continue
        m = lab == i
        out.append((m, np.argwhere(m).mean(0), area))
    return out


def label8(mask):
    """8-connected labels of a 2-D mask (min-label propagation)."""
    big = np.iinfo(np.int64).max
    lab = np.where(mask, np.arange(mask.size, dtype=np.int64).reshape(mask.shape), big)
    shifts = [(dy, dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1) if (dy, dx) != (0, 0)]
    while True:
        new = lab.copy()
        for dy, dx in shifts:
            moved = np.full_like(lab, big)
            ys = slice(max(dy, 0), lab.shape[0] + min(dy, 0))
            yd = slice(max(-dy, 0), lab.shape[0] + min(-dy, 0))
            xs = slice(max(dx, 0), lab.shape[1] + min(dx, 0))
            xd = slice(max(-dx, 0), lab.shape[1] + min(-dx, 0))
            moved[yd, xd] = lab[ys, xs]
            np.minimum(new, moved, out=new)
        new[~mask] = big
        flat = new.ravel()
        idx = np.nonzero(mask.ravel())[0]
        for _ in range(3):
            v = flat[idx]
            flat[idx] = np.minimum(v, flat[v])
        new = flat.reshape(mask.shape)
        if np.array_equal(new, lab):
            break
        lab = new
    out = np.full(mask.shape, -1, dtype=np.int32)
    _, inv, counts = np.unique(lab[mask], return_inverse=True, return_counts=True)
    out[mask] = inv
    return out, counts


def outline(mask):
    return mask & ~ctutil.erode(mask, 1)


def fixtures(overview, zs, px):
    """The scanner's fixtures: rods of constant section. Blobs are chained from
    one overview slice to the next where the area stays within 2 % and the
    centroid within 15 px; a chain through at least 40 % of the slices is a
    rod. Each is returned as its area (mm^2) and its centroid as a straight
    line in z (px), fitted to the chain."""
    per = [[(b[1], b[2]) for b in blobs(s, px)] for s in overview]
    chains = []
    for i, found in enumerate(per):
        for c, area in found:
            for chain in chains:
                z_last, c_last, a_last = chain[-1]
                if z_last == i - 1 and abs(area - a_last) < 0.02 * a_last and np.linalg.norm(c - c_last) < 15:
                    chain.append((i, c, area))
                    break
            else:
                chains.append([(i, c, area)])
    rods = []
    for chain in chains:
        if len(chain) < 0.4 * len(zs):
            continue
        zz = np.array([zs[i] for i, _, _ in chain], float)
        cc = np.array([c for _, c, _ in chain])
        fit = np.polyfit(zz, cc, 1)
        rods.append((float(np.median([a for _, _, a in chain])), lambda z, fit=fit: fit[0] * z + fit[1]))
    return rods


def is_fixture(blob, z, rods):
    return any(abs(blob[2] - a) < 0.04 * a and np.linalg.norm(line(z) - blob[1]) < 20 for a, line in rods)


def least_perp(a, b, axis_yx, axis_z):
    """Least distance (mm) between two outlines (points in mm, (y, x) in the
    slice) with the gap's component along the bone axis removed."""
    best = (np.inf, None)
    axis = np.array([axis_z, axis_yx[0], axis_yx[1]])
    for i in range(0, len(a), 1000):
        d = a[i:i + 1000, None, :] - b[None, :, :]
        g = np.concatenate([np.zeros(d.shape[:2] + (1,)), d], axis=2)
        g = g - (g @ axis)[..., None] * axis
        n = np.sqrt((g ** 2).sum(-1))
        j = np.unravel_index(np.argmin(n), n.shape)
        if n[j] < best[0]:
            best = (float(n[j]), g[j])
    return best


def main():
    a = sys.argv
    vol = np.load(a[1])
    zs = np.load(a[1] + ".z.npy")
    overview = np.load(a[2])
    lab = np.load(a[3])
    px, pz, slab_z0, donor, out_csv = float(a[4]), float(a[5]), int(a[6]), a[7], a[8]
    fix = fixtures(overview, np.load(a[2] + ".z.npy"), px)
    labels, off = lab["labels"], lab["offset"]

    # The ulna in the elbow slab: its centroid in the slab's most distal
    # slice that the forearm volume also holds, and the olecranon's tip.
    uln = np.argwhere(labels == 1) + off
    tip_z = uln[:, 0].max() + slab_z0
    tip = uln[uln[:, 0] == uln[:, 0].max()].mean(0)
    seed_z = max(z for z in zs if z - slab_z0 >= uln[:, 0].min() + 5 and z - slab_z0 <= uln[:, 0].max())
    at = uln[uln[:, 0] == seed_z - slab_z0]
    ulna_yx = at[:, 1:].mean(0)

    rows = []
    for i in sorted(range(len(zs)), key=lambda i: -zs[i]):
        if zs[i] > seed_z:
            continue
        bones = [b for b in blobs(vol[i], px) if not is_fixture(b, zs[i], fix)]
        if not bones:
            continue
        # The ulna: the blob nearest the ulna's last centroid.
        j = int(np.argmin([np.linalg.norm(b[1] - ulna_yx) for b in bones]))
        if np.linalg.norm(bones[j][1] - ulna_yx) * px > 12.0:
            break
        ulna = bones[j]
        ulna_yx = ulna[1]
        # Only blobs within 50 mm of the ulna belong to the forearm (the
        # table's edge and the other limb lie further off).
        others = [b for k, b in enumerate(bones) if k != j and np.linalg.norm(b[1] - ulna_yx) * px < 50.0]
        radius = max(others, key=lambda b: b[2]) if others else None
        rows.append({"z": int(zs[i]), "ulna": ulna, "radius": radius, "count": 1 + len(others)})
    # The ulna's distal end: the last slice where it was followed.
    distal_z = rows[-1]["z"]
    zmm = lambda z: z * pz  # noqa: E731
    cz = np.array([zmm(r["z"]) for r in rows])
    cyx = np.array([r["ulna"][1] * px for r in rows])
    span = (cz - zmm(distal_z)) / (zmm(tip_z) - zmm(distal_z))
    keep = (span > 0.25) & (span < 0.85)
    pts = np.c_[cz[keep], cyx[keep]]
    centre = pts.mean(0)
    _, _, vt = np.linalg.svd(pts - centre)
    axis = vt[0] if vt[0][0] > 0 else -vt[0]
    tip_mm = np.array([zmm(tip_z), tip[1] * px, tip[2] * px])
    distal_mm = np.array([zmm(distal_z), cyx[-1][0], cyx[-1][1]])
    length = float((tip_mm - distal_mm) @ axis)
    tilt = float(np.degrees(np.arccos(abs(axis[0]))))

    out = []
    for r in rows:
        if r["radius"] is None or r["count"] != 2:
            continue
        p = np.array([zmm(r["z"]), *(r["ulna"][1] * px)])
        level = float((p - distal_mm) @ axis) / length
        u = np.argwhere(outline(r["ulna"][0])) * px
        v = np.argwhere(outline(r["radius"][0])) * px
        gap, _ = least_perp(u, v, axis[1:], axis[0])
        d = np.r_[0.0, (r["radius"][1] - r["ulna"][1]) * px]
        d = d - (d @ axis) * axis
        out.append({
            "donor": donor,
            "z": r["z"],
            "level_pct": round(100 * level, 1),
            "least_gap_mm": round(gap, 2),
            "centroid_distance_mm": round(float(np.linalg.norm(d)), 2),
            "dir_y": float(d[1]),
            "dir_x": float(d[2]),
            "ulna_area_mm2": round(r["ulna"][2], 1),
            "radius_area_mm2": round(r["radius"][2], 1),
        })
    # The rotation proxy: the turn of the ulna-to-radius direction (in the
    # plane square to the axis) from the level nearest 20 % to nearest 70 %.
    def direction(pct):
        row = min(out, key=lambda o: abs(o["level_pct"] - pct))
        return np.array([0.0, row["dir_y"], row["dir_x"]]), row["level_pct"]

    (d20, l20), (d70, l70) = direction(20), direction(70)
    turn = np.degrees(np.arctan2(np.cross(d70, d20) @ axis, d70 @ d20))
    with open(out_csv, "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(out[0].keys()))
        w.writeheader()
        for o in sorted(out, key=lambda o: o["level_pct"]):
            w.writerow({k: (round(v, 3) if isinstance(v, float) else v) for k, v in o.items()})
    print(f"donor {donor}: ulna length {length:.1f} mm along its shaft axis (tilted {tilt:.1f} deg from the scanner's z); "
          f"fixtures {len(fix)}; levels with two bones {len(out)}; direction turn {turn:+.1f} deg from {l20:.0f} % to {l70:.0f} % "
          "(radius about the ulna's axis, sign towards the scanner's +z)")
    for o in sorted(out, key=lambda o: o["level_pct"]):
        print(f"  {o['level_pct']:5.1f} %: least gap {o['least_gap_mm']:5.2f} mm, centroids {o['centroid_distance_mm']:5.2f} mm "
              f"(areas ulna {o['ulna_area_mm2']:.0f}, radius {o['radius_area_mm2']:.0f} mm^2)")


if __name__ == "__main__":
    main()
