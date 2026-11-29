"""R22a prototype: the distal humerus's transepicondylar width on MULTIS CT, beside the atlas.

A test of the own-mesh pipeline's first stage with nothing installed: checksummed inputs, a
threshold segmentation, a long axis fitted to the segmented shaft, and one measure taken the
same way on the CT bone and on the BodyParts3D humerus.

    python3 -I tools/research/r22a/tew_prototype.py <repo root> <ct dir> [donor ...]

<ct dir> holds jr6's elbow slabs and labels (`d<donor>_elbow.npy`, `d<donor>_labels.npz`; see
tools/research/jr6/run_multis.sh, which fetches them by HTTP range requests from MULTIS in vitro,
CC BY 4.0, `multis-simtk`). They are untrusted data: run with `-I`; only numpy arrays are read
(`allow_pickle=False`). numpy is needed (the round used `.tools/opensim-env/bin/python3`).

Method
1. Each input's sha256 is printed, so a rerun can be checked against the same bytes.
2. Bone: jr6's labels (threshold 400-450 HU, joints cut by erosion, label 0 = humerus). A second,
   lower threshold (250 HU) grows the humerus by up to 3 voxels inside that mask but never into
   another bone: the epicondyles' cortex is thin and partial volume makes 400 HU read narrow.
3. Long axis: the centroids of the humerus's slices in the proximal part of the slab, where the
   ulna is absent (shaft and supracondylar ridge), fitted by a line (SVD).
4. Transepicondylar width (TEW): the humerus's boundary voxels projected onto the plane normal
   to that axis, and the largest distance between two of them (the 2-D diameter of the
   projection, by convex hull), plus one pixel for the voxels' extent. The widest pair is the
   two epicondyles; its direction is printed so that this can be checked.
5. The atlas humerus (BodyParts3D 4.0, FJ3368, right humerus) the same way: its axis from the
   centroids of its outlines cut every 2 mm 50-110 mm above the epicondyles' mid-level (the part of
   the shaft a 120 mm CT slab holds), and the 2-D diameter of its vertices within 60 mm of that
   level projected on the plane normal to it. Also the landmark-to-landmark width.
6. Measured comparison: murray2000 Table 1 (7 cadaver arms, calipers).
"""
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

# donor: (pixel size mm, demographics as read by tools/research/bone2 from Configuration/*.xml)
DONORS = {
    "005": (0.333984375, "M 65 y, 162.6 cm, 63.5 kg"),
    "006": (0.478515625, "M 55 y, 177.8 cm, 77.1 kg"),
    "007": (0.322265625, "F 55 y, 157.5 cm, 61.7 kg"),
}
PZ = 0.600006103515625  # slice pitch, mm (NIfTI header)
LOW_HU = 250.0
GROW = 3


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def hull(points):
    """Convex hull of 2-D points (monotone chain)."""
    pts = sorted(set(map(tuple, points)))
    if len(pts) < 3:
        return pts

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lower, upper = [], []
    for p in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 0:
            lower.pop()
        lower.append(p)
    for p in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 0:
            upper.pop()
        upper.append(p)
    return lower[:-1] + upper[:-1]


def diameter(points2d):
    h = np.array(hull(np.round(points2d, 4)))
    d = np.linalg.norm(h[:, None, :] - h[None, :, :], axis=2)
    i, j = np.unravel_index(np.argmax(d), d.shape)
    return d[i, j], h[i], h[j]


def plane_basis(u):
    a = np.array([1.0, 0.0, 0.0]) if abs(u[0]) < 0.9 else np.array([0.0, 1.0, 0.0])
    e1 = np.cross(u, a)
    e1 /= np.linalg.norm(e1)
    return e1, np.cross(u, e1)


def fit_axis(centroids):
    c = np.asarray(centroids)
    m = c.mean(axis=0)
    _, _, vt = np.linalg.svd(c - m)
    return m, vt[0] / np.linalg.norm(vt[0])


def shift(a, ax, s):
    out = np.zeros_like(a)
    src = [slice(None)] * 3
    dst = [slice(None)] * 3
    src[ax], dst[ax] = (slice(0, -s), slice(s, None)) if s > 0 else (slice(-s, None), slice(0, s))
    out[tuple(dst)] = a[tuple(src)]
    return out


def dilate1(m):
    r = m.copy()
    for ax in range(3):
        for s in (1, -1):
            r |= shift(m, ax, s)
    return r


def donor_tew(ct_dir, donor, px):
    slab_p = ct_dir / f"d{donor}_elbow.npy"
    lab_p = ct_dir / f"d{donor}_labels.npz"
    print(f"  sha256 {slab_p.name} {sha256(slab_p)}")
    print(f"  sha256 {lab_p.name} {sha256(lab_p)}")
    with np.load(lab_p, allow_pickle=False) as z:
        labels, offset = z["labels"], z["offset"]
    slab = np.load(slab_p, mmap_mode="r", allow_pickle=False)
    nz, ny, nx = labels.shape
    crop = np.asarray(slab[:, offset[1]:offset[1] + ny, offset[2]:offset[2] + nx])
    out = {}
    hum0 = labels == 0
    other = (labels >= 1)
    low = crop > LOW_HU
    hum = hum0.copy()
    for _ in range(GROW):
        hum = dilate1(hum) & low & ~other
    # proximal end: the end of the slab where the ulna (label 1) is absent
    ulna_n = (labels == 1).sum(axis=(1, 2))
    hum_n = hum0.sum(axis=(1, 2))
    present = np.nonzero(ulna_n > 0)[0]
    if present.size == 0:
        raise SystemExit(f"donor {donor}: no ulna label")
    first, last = present.min(), present.max()
    shaft = [k for k in range(nz) if hum_n[k] > 0 and ulna_n[k] == 0]
    # keep the side with more ulna-free humerus slices
    lo_side = [k for k in shaft if k < first]
    hi_side = [k for k in shaft if k > last]
    side = lo_side if len(lo_side) >= len(hi_side) else hi_side
    if len(side) < 20:
        raise SystemExit(f"donor {donor}: only {len(side)} ulna-free humerus slices")
    for name, mask in (("400 HU (jr6)", hum0), (f"{LOW_HU:.0f} HU grown", hum)):
        cents = []
        for k in side:
            yy, xx = np.nonzero(mask[k])
            cents.append([xx.mean() * px, yy.mean() * px, k * PZ])
        m, u = fit_axis(cents)
        e1, e2 = plane_basis(u)
        # boundary voxels
        inner = mask.copy()
        for ax in range(3):
            for s in (1, -1):
                inner &= shift(mask, ax, s).astype(bool)
        kk, yy, xx = np.nonzero(mask & ~inner)
        p = np.stack([xx * px, yy * px, kk * PZ], axis=1)
        q = np.stack([p @ e1, p @ e2], axis=1)
        d, a, b = diameter(q)
        tilt = math.degrees(math.acos(min(1.0, abs(u[2]))))
        # check: how far above the humerus's distal end along the axis the two extreme points lie
        h = p @ u
        if np.mean(h[np.isin(kk, side)]) < np.mean(h):
            h = -h  # make the axis point proximally
        ia = np.argmin(np.linalg.norm(q - a, axis=1))
        ib = np.argmin(np.linalg.norm(q - b, axis=1))
        lev = (h[ia] - h.min(), h[ib] - h.min())
        out[name] = (d + px, tilt, len(side), lev)
    return out


def section_centroid(v, f3, z):
    """Centroid of the outline where the plane at height z cuts the mesh (segments weighted by length)."""
    tot, acc = 0.0, np.zeros(3)
    for tri in f3:
        p = v[tri]
        s = p[:, 2] - z
        pts = []
        for i in range(3):
            a, b = p[i], p[(i + 1) % 3]
            sa, sb = s[i], s[(i + 1) % 3]
            if (sa < 0) != (sb < 0):
                t = sa / (sa - sb)
                pts.append(a + t * (b - a))
        if len(pts) == 2:
            seg = np.linalg.norm(pts[1] - pts[0])
            tot += seg
            acc += seg * 0.5 * (pts[0] + pts[1])
    return acc / tot if tot > 0 else None


def atlas_tew(root):
    obj = root / "models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3368.obj"
    print(f"  sha256 {obj.name} {sha256(obj)}")
    v, f3 = [], []
    with open(obj, encoding="utf-8", errors="replace") as f:
        for line in f:
            if line.startswith("v "):
                v.append([float(t) for t in line.split()[1:4]])
            elif line.startswith("f "):
                f3.append([int(t.split("/")[0]) - 1 for t in line.split()[1:4]])
    v, f3 = np.array(v), np.array(f3)
    lm = json.loads((root / "models/atlas/bodyparts3d/landmarks.json").read_text())
    pts = {r["landmark"]: np.array(r["release4_mesh_m"]) * 1000 for r in lm["landmarks"] if r["bone"] == "humerus"}
    me, le = pts["medial_epicondyle"], pts["lateral_epicondyle"]
    z0 = 0.5 * (me[2] + le[2])
    cents = []
    for z in np.arange(z0 + 50, z0 + 110, 2.0):
        c = section_centroid(v, f3, z)
        if c is not None:
            cents.append(c)
    m, u = fit_axis(cents)
    if u[2] < 0:
        u = -u
    e1, e2 = plane_basis(u)
    sel = v[np.abs((v - np.array([0, 0, z0])) @ u) <= 60]
    q = np.stack([sel @ e1, sel @ e2], axis=1)
    d, _, _ = diameter(q)
    return d, float(np.linalg.norm(me - le)), math.degrees(math.acos(abs(u[2])))


def main():
    root = Path(sys.argv[1]).resolve()
    ct_dir = Path(sys.argv[2]).resolve()
    donors = sys.argv[3:] or list(DONORS)
    print("Transepicondylar width (TEW), mm")
    rows = []
    for d in donors:
        px, meta = DONORS[d]
        print(f"donor {d} ({meta}), pixel {px:.3f} mm, slice {PZ:.2f} mm")
        res = donor_tew(ct_dir, d, px)
        for name, (w, tilt, n, lev) in res.items():
            print(f"  {name:16s} TEW {w:6.1f}   axis tilt to slices {tilt:4.1f} deg from {n} shaft slices;"
                  f" ends {lev[0]:4.1f} and {lev[1]:4.1f} mm above the distal end")
        rows.append(res)
    print("atlas humerus (BodyParts3D 4.0 FJ3368)")
    ad, al, at = atlas_tew(root)
    print(f"  projected 2-D diameter {ad:6.1f}   landmark to landmark {al:6.1f}   axis tilt {at:4.1f} deg")
    murray = [68, 62, 67, 66, 60, 56, 55]  # murray2000 Table 1, mm (3 M, 4 F)
    mm, ms = np.mean(murray), np.std(murray, ddof=1)
    print(f"murray2000, 7 cadaver arms (3 M, 4 F): {mm:.1f} +/- {ms:.1f} mm (55-68)")
    for name in rows[0]:
        w = np.array([r[name][0] for r in rows])
        sd = w.std(ddof=1) if len(w) > 1 else float("nan")
        print(f"MULTIS {name:16s} mean {w.mean():5.1f} +/- {sd:4.1f} mm (n {len(w)}); atlas/mean {ad / w.mean():.3f}")


if __name__ == "__main__":
    main()
