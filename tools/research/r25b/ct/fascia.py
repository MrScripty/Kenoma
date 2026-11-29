#!/usr/bin/env python3
"""R25b: the subfascial section on one CT slice by morphology (the muscle compartment's envelope).

Imported by m1b, wholearm and m3. Run alone it writes trial check images:
    MAIN/.tools/seg-env/bin/python -I fascia.py <main checkout> <donor> <fraction> [...]

Data: MULTIS in vitro CT (CC BY 4.0, `multis-simtk`, `schimmoeller2020`; credit "MULTIS on SimTK, A. Erdemir and
colleagues"), read only as arrays.

Why: the first fat run along a ray (m1b's rule) stops at the first fibrous septum. In donor 007 (and in part 009)
the subcutaneous fat is lobulated by thick septa (check images), so the run ends a few mm under the skin. The deep
fascia lies on the muscles; the muscles are bulky, the septa and the skin are thin. Rule (constructed):
  1. tissue T = above -30 HU inside the arm (muscle, tendon, vessel, septa, skin, bone);
  2. opening of T with a disk of radius R_OPEN (2.0 mm; Euclidean, by distance transforms): removes the skin and septa thinner than about 4 mm;
  3. keep the opened regions over 2 cm2 (the muscle groups with the bone; superficial veins and septal nodes go);
  4. closing with a disk of radius R_CLOSE (4.0 mm), then holes filled: bridges intermuscular clefts under about
     8 mm wide, so intermuscular fat stays inside;
  5. S = that envelope inside the arm, less the outer SKIN_MM (1.3 mm, the MULTIS CT manual skin, M1a) of the arm.
S's boundary stands for the deep fascia. Thin muscle edges under 4 mm are lost to step 2 (judged small).
"""
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402
import elbow_frame  # noqa: E402

R_OPEN = 2.0
R_CLOSE = 4.0
MIN_AREA = 200.0  # mm2
SKIN_MM = 1.3
BONE_CLOSE = 2.5  # mm


def disk(r):
    k = int(np.ceil(r))
    y, x = np.mgrid[-k:k + 1, -k:k + 1]
    return x * x + y * y <= r * r


def dilate(m, r, px):
    """Dilation by a Euclidean disk of radius r mm (exact distance transform; fast for large r)."""
    return ndi.distance_transform_edt(~m, sampling=px) <= r


def erode(m, r, px):
    return ndi.distance_transform_edt(m, sampling=px) > r


def subfascial(img, px, arm=None, r_open=R_OPEN, r_close=R_CLOSE):
    """(arm, S) for one slice, or None if there is no arm."""
    if arm is None:
        arm = elbow_frame.arm_mask(img)
    if arm is None:
        return None
    T = (img > ctio.FAT[1]) & arm
    O = dilate(erode(T, r_open, px), r_open, px)
    lab, n = ndi.label(O)
    if n == 0:
        return arm, np.zeros_like(arm)
    sizes = ndi.sum(O, lab, range(1, n + 1)) * px * px
    keep = np.isin(lab, [k + 1 for k in range(n) if sizes[k] > MIN_AREA])
    pad = int(np.ceil(r_close / px)) + 2
    C = erode(dilate(np.pad(keep, pad), r_close, px), r_close, px)[pad:-pad, pad:-pad]
    inner = erode(arm, SKIN_MM, px)
    S = ndi.binary_fill_holes(C) & inner
    return arm, S


def bone_solid(img, px, arm=None, r_close=BONE_CLOSE):
    """Bone with its marrow: above 200 HU, each 2-D bone region closed on its own with a disk of r_close (2.5 mm)
    and its holes filled. Closing each region separately keeps the humerus-ulna joint space and the fossae open (the
    fossae are 10-20 mm wide) while sealing the Optotrak screw tracks and thin or broken cortex through which the
    marrow would otherwise leak out as 'fat'."""
    b = img > ctio.BONE
    if arm is not None:
        b &= arm
    lab, n = ndi.label(b)
    out = np.zeros_like(b)
    pad = int(np.ceil(r_close / px)) + 2
    objs = ndi.find_objects(lab)
    for k, sl in enumerate(objs):
        if sl is None:
            continue
        y0, y1 = max(sl[0].start - pad, 0), min(sl[0].stop + pad, b.shape[0])
        x0, x1 = max(sl[1].start - pad, 0), min(sl[1].stop + pad, b.shape[1])
        m = lab[y0:y1, x0:x1] == k + 1
        m = np.pad(m, pad)
        m = ndi.binary_fill_holes(erode(dilate(m, r_close, px), r_close, px))[pad:-pad, pad:-pad]
        out[y0:y1, x0:x1] |= m
    return out


def main():
    import csv
    main_dir = sys.argv[1]
    args = sys.argv[2:]
    for d, fr in zip(args[::2], args[1::2]):
        fr = float(fr)
        m, a, z = ctio.whole_arm(main_dir, d)
        px = m["header"]["dx"]
        h = {r["donor"]: r for r in csv.DictReader(open(os.path.join(HERE, "out", "m2_humerus_levels.csv")))}[d]
        zc, ze = float(h["z_head_centre"]), float(h["z_epicondylar"])
        i = int(np.argmin(np.abs((zc - z) / (zc - ze) - fr)))
        img = a[i].astype(np.float32)
        arm, S = subfascial(img, px)
        g = ctio.grey(img, -200, 150)
        pic = np.stack([g] * 3, -1)
        pic[S & ~ndi.binary_erosion(S)] = (0, 255, 0)
        ys, xs = np.nonzero(arm)
        crop = pic[ys.min() - 5:ys.max() + 5, xs.min() - 5:xs.max() + 5]
        ctio.write_png(f"/tmp/r25b-ct/fascia_{d}_{fr:.2f}.png", np.repeat(np.repeat(crop, 2, 0), 2, 1))
        print(d, fr, int(z[i]), f"arm {arm.sum() * px * px / 100:.1f} cm2, S {S.sum() * px * px / 100:.1f} cm2")


if __name__ == "__main__":
    main()
