"""Joint round 10: the radial head's seat on MULTIS CT (donors 005-007).

Usage:
  python3 -I ct_seat.py <labels.npz> <px_mm> <pz_mm> <overview.npy> <slab_z0> <donor> <out_csv>

Inputs are jr6's segmented elbow slabs (labels: 0 humerus, 1 ulna, 2 and 3
the radius's pieces; treated as untrusted data) and the overview slices of
the whole-arm CT, for the ulnar shaft's direction.

What it measures (computed here; each donor is an unloaded cadaver arm lying
on the scanner table, in whatever flexion and rotation it was scanned):

1. Bone-to-bone gaps. For each surface voxel of one bone, the distance to the
   nearest surface voxel of the other: radius against humerus (the
   radiocapitellar joint) and ulna against humerus (the ulnotrochlear joint).
   Printed: the least gap, and the mean of the nearest 25 mm^2 of each
   joint's surface (surface voxels counted at their mean area). The two
   joints are measured with the same threshold, so the segmentation's bias
   is the same in both and drops out of their difference.
2. The radial head's height on the ulna along the ulnar shaft's direction:
   the most proximal radius point against the most proximal point of the
   ulna's radial (lesser sigmoid) notch, taken as the ulnar surface within
   3 mm of the radius (the proximal radio-ulnar joint).

The gaps include both joints' cartilage, which the CT does not show; the
report compares their difference with the model's (bone gap = contact gap
plus the pair's combined cartilage).
"""
import csv
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr6"))
import ctutil  # noqa: E402

PATCH_MM2 = 25.0
PRUJ_REACH = 3.0


def surface(mask):
    return mask & ~ctutil.erode(mask, 1)


def nearest(a, b, chunk=2000):
    """For each point of a, the distance to the nearest point of b (mm)."""
    out = np.empty(len(a))
    for i in range(0, len(a), chunk):
        d = ((a[i:i + chunk, None, :] - b[None, :, :]) ** 2).sum(-1)
        out[i:i + chunk] = np.sqrt(d.min(1))
    return out


def near_box(p, q, reach):
    lo, hi = q.min(0) - reach, q.max(0) + reach
    return p[np.all((p >= lo) & (p <= hi), axis=1)]


def main():
    a = sys.argv
    lab = np.load(a[1])
    labels, off = lab["labels"], lab["offset"]
    px, pz = float(a[2]), float(a[3])
    ov = np.load(a[4])
    ovz = np.load(a[4] + ".z.npy")
    slab_z0 = int(a[5])
    donor = a[6]
    out_csv = a[7]
    scale = np.array([pz, px, px])

    def pts(mask):
        return (np.argwhere(mask) + off) * scale

    hum = labels == 0
    uln = labels == 1
    rad = np.isin(labels, [2, 3])
    H, U, R = pts(surface(hum)), pts(surface(uln)), pts(surface(rad))
    voxel_area = (px * px * pz) ** (2.0 / 3.0)
    rows = []
    gaps = {}
    for name, P in (("radiocapitellar", R), ("ulnotrochlear", U)):
        Pn = near_box(P, H, 8.0)
        Hn = near_box(H, Pn, 8.0)
        d = nearest(Pn, Hn)
        d = np.sort(d[d < 8.0])
        n = max(1, int(round(PATCH_MM2 / voxel_area)))
        gaps[name] = (d[0], d[:n].mean())
        print(f"{donor} {name}: least bone gap {d[0]:.2f} mm, nearest {PATCH_MM2:.0f} mm^2 mean {d[:n].mean():.2f} mm "
              f"({n} surface voxels)")
        rows.append([donor, f"{name} least bone gap", f"{d[0]:.3f}", "mm"])
        rows.append([donor, f"{name} mean bone gap, nearest {PATCH_MM2:.0f} mm2", f"{d[:n].mean():.3f}", "mm"])
    diff = gaps["radiocapitellar"][1] - gaps["ulnotrochlear"][1]
    print(f"{donor} radiocapitellar minus ulnotrochlear (nearest-patch means): {diff:+.2f} mm")
    rows.append([donor, "radiocapitellar minus ulnotrochlear bone gap (patch means)", f"{diff:.3f}", "mm"])

    # Ulnar shaft direction (towards the elbow) from the overview slices, as jr7.
    Uall = pts(uln)
    cz = (Uall[:, 0] / pz).min()
    prev = Uall[(Uall[:, 0] / pz) < cz + 10].mean(0)[1:] / px
    cents = []
    for i in np.argsort(-ovz):
        z = ovz[i]
        dz_mm = (slab_z0 - z) * pz
        if dz_mm < 30 or dz_mm > 160:
            continue
        lab2, cnt = ctutil.label(ov[i] > 400)
        best, bd = None, 1e9
        for k in np.nonzero(cnt > 60)[0]:
            yy, xx = np.nonzero(lab2 == k)
            c = np.array([yy.mean(), xx.mean()])
            dd = np.linalg.norm(c - prev)
            if dd < bd:
                best, bd = c, dd
        if best is None or bd > 40:
            continue
        prev = best
        cents.append([z * pz, best[0] * px, best[1] * px])
    cents = np.array(cents)
    _, _, vt = np.linalg.svd(cents - cents.mean(0))
    up = vt[0] if vt[0][0] > 0 else -vt[0]  # towards the elbow (larger z)
    print(f"{donor} ulnar shaft: {len(cents)} centroids, direction {np.round(up, 3)}")

    # The radial head's height on the ulna.
    Rn = near_box(R, U, PRUJ_REACH + 4)
    Un = near_box(U, Rn, PRUJ_REACH + 4)
    du = nearest(Un, Rn)
    # The joint's surface: within PRUJ_REACH of the radius, or of the least
    # gap where the segmented bones stand further apart.
    reach = max(PRUJ_REACH, du.min() + 1.0)
    notch = Un[du < reach]
    head_top = (R @ up).max()
    notch_top = (notch @ up).max()
    height = head_top - notch_top
    print(f"{donor} radial head's top {height:+.2f} mm above the radial notch's proximal edge along the ulnar shaft "
          f"({len(notch)} notch voxels within {reach:.1f} mm)")
    rows.append([donor, "radial head top above radial notch proximal edge, along the ulnar shaft", f"{height:.3f}", "mm"])
    new = not os.path.exists(out_csv)
    with open(out_csv, "a", newline="") as f:
        w = csv.writer(f)
        if new:
            w.writerow(["donor", "quantity", "value", "unit"])
        w.writerows(rows)


if __name__ == "__main__":
    main()
