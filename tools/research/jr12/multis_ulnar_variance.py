"""Joint round 12: ulnar variance on the MULTIS in vitro CT donors.

Usage:
  python3 -I multis_ulnar_variance.py <wrist.npy> <px_mm> <donor> [<forearm6.npy>]

Input (untrusted data; MULTIS in vitro CT, CC BY 4.0, `multis-simtk`):
`<wrist.npy>` holds every slice (0.6 mm apart) of the whole-arm scan over the
distal 45-65 mm of the forearm and the proximal carpus, fetched with
`../jr6/fetch_slices.py ... <z0> <z1> 1` (z ranges in this folder's README).
Lower z is distal (the hand), as in joint round 11.

What it measures (computed here), with joint round 11's constructed
definition (`../jr11/druj_relation.py`), so that the donors, the
Andreassen 2026 wrists and the atlas are read alike:

1. Each slice is thresholded at 300 HU and split into 8-connected blobs; the
   scanner's two fixture rods (the same area at the same place in the first
   and last slice) and blobs under 2 mm^2 are dropped.
2. In the most proximal slice the two remaining bones are the radius and the
   ulna; the ulna is the one with the smaller area at the slab's distal end
   (at the wrist the radius is two to five times the ulna's section). Each
   bone is followed distally slice by slice: its blobs in the next slice are
   those that overlap its pixels in this one. A carpal bone, across a joint
   space of at least 2 mm, never overlaps the slice before it.
3. The forearm's axis is the least-squares line through the ulna's centroids
   over its shaft: 120 mm proximal of the slab in joint round 11's
   every-6th-slice volume (`local/research-data/multis-ct-jr11/`), followed
   from the slab's top slice by nearest centroid.
4. The ulnar variance: the ulnar dome's most distal point (the styloid
   excluded: points more than 6 mm ulnar of the head's centroid, square to
   the axis) against the radius's most distal point within 8 mm of the ulna
   (the sigmoid notch's distal rim), along the axis; + is the ulna distal.
   The precision is about one slice, 0.6 mm.

Prints one line per donor.
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr11"))

HU = int(os.environ.get("UV_HU", "300"))
PZ = 0.6
MIN_AREA_MM2 = 2.0


def label8(mask):
    """8-connected labels of a 2-D mask (min-label propagation)."""
    big = np.iinfo(np.int64).max
    lab = np.where(mask, np.arange(mask.size, dtype=np.int64).reshape(mask.shape), big)
    while True:
        new = lab.copy()
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                moved = np.full_like(lab, big)
                ys = slice(max(dy, 0), lab.shape[0] + min(dy, 0))
                yd = slice(max(-dy, 0), lab.shape[0] + min(-dy, 0))
                xs = slice(max(dx, 0), lab.shape[1] + min(dx, 0))
                xd = slice(max(-dx, 0), lab.shape[1] + min(-dx, 0))
                moved[yd, xd] = lab[ys, xs]
                new = np.minimum(new, np.where(mask, moved, big))
        if np.array_equal(new, lab):
            break
        lab = new
    roots = np.unique(lab[mask])
    return [lab == r for r in roots]


def blobs(slice_, px):
    mask = slice_ > HU
    if not mask.any():
        return []
    return [m for m in label8(mask) if m.sum() * px * px >= MIN_AREA_MM2]


def boundary(m):
    inner = m.copy()
    inner[1:, :] &= m[:-1, :]
    inner[:-1, :] &= m[1:, :]
    inner[:, 1:] &= m[:, :-1]
    inner[:, :-1] &= m[:, 1:]
    return m & ~inner


def least(a, b):
    best = np.inf
    for i in range(0, len(a), 1500):
        d = ((a[i:i + 1500, None, :] - b[None, :, :]) ** 2).sum(-1)
        best = min(best, float(np.sqrt(d.min())))
    return best


def relation(radius, ulna, distal):
    """As `../jr11/druj_relation.py`. Points in mm; `distal` a unit vector."""
    su, sr = ulna @ distal, radius @ distal
    head = ulna[su > su.max() - 15.0]
    centre = head.mean(0)
    off = head - centre
    off = off - np.outer(off @ distal, distal)
    dome = head[np.linalg.norm(off, axis=1) < 6.0]
    dome_tip = float((dome @ distal).max())
    cand = radius[sr > dome_tip - 15.0]
    ulna_end = ulna[su > dome_tip - 25.0]
    keep = np.zeros(len(cand), bool)
    for i in range(0, len(cand), 1500):
        d = ((cand[i:i + 1500, None, :] - ulna_end[None, :, :]) ** 2).sum(-1)
        keep[i:i + 1500] = np.sqrt(d.min(1)) < 8.0
    near = cand[keep]
    rim = float((near @ distal).max())
    joint = least(radius[sr > dome_tip - 25.0], ulna[su > dome_tip - 25.0])
    styloid = float((ulna @ distal).max()) - dome_tip
    return dome_tip - rim, joint, styloid


def main():
    path, px, donor = sys.argv[1], float(sys.argv[2]), sys.argv[3]
    vol = np.load(path)
    zs = np.load(path + ".z.npy")
    # Slices from proximal (high z) to distal.
    order = np.argsort(-zs)
    vol, zs = vol[order], zs[order]
    first, last = blobs(vol[0], px), blobs(vol[-1], px)

    def same(a, b):
        return abs(int(a.sum()) - int(b.sum())) < 0.05 * a.sum() and (a & b).sum() > 0.8 * a.sum()

    fixtures = [a for a in first if any(same(a, b) for b in last)]
    bones = [a for a in first if not any(a is f for f in fixtures)]
    bones = sorted(bones, key=lambda m: -m.sum())[:2]
    if len(bones) != 2:
        raise SystemExit(f"donor {donor}: {len(bones)} bones in the proximal slice")
    # Work in a box 25 mm round the two bones (speed only).
    yx = np.argwhere(bones[0] | bones[1])
    margin = int(25.0 / px)
    y0, x0 = np.maximum(yx.min(0) - margin, 0)
    y1, x1 = yx.max(0) + margin + 1
    vol = vol[:, y0:y1, x0:x1]
    bones = [b[y0:y1, x0:x1] for b in bones]
    fixtures = [f[y0:y1, x0:x1] for f in fixtures if f[y0:y1, x0:x1].any()]
    tracks = [[(0, bones[0])], [(0, bones[1])]]
    current = list(bones)
    for i in range(1, len(vol)):
        found = [b for b in blobs(vol[i], px)
                 if not any((b & f).sum() > 0.5 * b.sum() for f in fixtures)]
        new = [np.zeros_like(found[0]) if found else None for _ in range(2)]
        for b in found:
            touches = [current[k] is not None and bool((b & current[k]).any()) for k in range(2)]
            if touches[0] and touches[1]:
                # The two bones touch in this slice (the DRUJ's partial
                # volume): each pixel goes to the bone whose pixels in the
                # slice before lie nearer.
                yx = np.argwhere(b)
                d = []
                for k in range(2):
                    edge = np.argwhere(boundary(current[k]))[::3]
                    dk = np.full(len(yx), np.inf)
                    for j in range(0, len(yx), 2000):
                        dd = ((yx[j:j + 2000, None, :] - edge[None, :, :]) ** 2).sum(-1)
                        dk[j:j + 2000] = dd.min(1)
                    d.append(dk)
                mine = d[0] <= d[1]
                for k, sel in ((0, mine), (1, ~mine)):
                    new[k][yx[sel, 0], yx[sel, 1]] = True
            else:
                for k in range(2):
                    if touches[k]:
                        new[k] |= b
        for k in range(2):
            if current[k] is None:
                continue
            if new[k] is None or not new[k].any():
                current[k] = None
                continue
            tracks[k].append((i, new[k]))
            current[k] = new[k]
    # The ulna: the smaller section at the last slice where both are present.
    common = min(tracks[0][-1][0], tracks[1][-1][0])
    area = [dict(t)[common].sum() for t in tracks]
    ulna_k = int(np.argmin(area))

    def points(track, edge=True):
        out = []
        for i, m in track:
            yx = np.argwhere(boundary(m) if edge else m) * px
            z = np.full((len(yx), 1), zs[i] * PZ)
            out.append(np.hstack([yx[:, 1:2], yx[:, 0:1], z]))
        return np.concatenate(out)

    ulna_track, radius_track = tracks[ulna_k], tracks[1 - ulna_k]
    if os.environ.get("UV_DEBUG"):
        for name, track in (("ulna", ulna_track), ("radius", radius_track)):
            for i, m in track[-40:]:
                c = np.argwhere(m).mean(0) * px
                print(f"  {name} z {zs[i]} area {m.sum() * px * px:6.1f} mm2 centroid ({c[1]:.1f}, {c[0]:.1f}) blobs {len(label8(m))}")
    # The forearm's axis: the ulna's shaft over the 120 mm proximal of the
    # slab, from joint round 11's every-6th-slice volume when given (the
    # slab alone is too short to fix the axis), else the slab's proximal half.
    start = np.argwhere(ulna_track[0][1]).mean(0) + [y0, x0]
    cents = []
    shaft = sys.argv[4] if len(sys.argv) > 4 else None
    if shaft:
        sv, sz = np.load(shaft), np.load(shaft + ".z.npy")
        prev = start
        for j in np.argsort(sz):
            if sz[j] < zs[0] or sz[j] > zs[0] + 200:
                continue
            found = blobs(sv[j], px)
            if not found:
                continue
            c = [np.argwhere(b).mean(0) for b in found]
            k = int(np.argmin([np.linalg.norm(ci - prev) for ci in c]))
            if np.linalg.norm(c[k] - prev) * px > 6.0:
                continue
            prev = c[k]
            cents.append([c[k][1] * px, c[k][0] * px, sz[j] * PZ])
    if len(cents) < 5:
        half = ulna_track[: max(3, len(ulna_track) // 2)]
        cents = [[*((np.argwhere(m).mean(0) + [y0, x0])[::-1] * px), zs[i] * PZ] for i, m in half]
    cents = np.array(cents)
    c0 = cents.mean(0)
    _, _, vt = np.linalg.svd(cents - c0)
    axis = vt[0] / np.linalg.norm(vt[0])
    distal = -axis if axis[2] > 0 else axis
    tilt = np.degrees(np.arccos(abs(distal[2])))
    var, joint, styloid = relation(points(radius_track), points(ulna_track), distal)
    print(
        f"donor {donor}: ulnar variance {var:+.2f} mm (+ ulna distal; slice 0.6 mm), "
        f"DRUJ least bone gap {joint:.2f} mm, styloid {styloid:.1f} mm beyond the dome; "
        f"axis tilted {tilt:.1f} deg from z; tracked {len(ulna_track)} ulna / {len(radius_track)} radius slices; "
        f"fixtures {len(fixtures)}"
    )


if __name__ == "__main__":
    main()
