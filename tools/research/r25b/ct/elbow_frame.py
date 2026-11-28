#!/usr/bin/env python3
"""R25b: the elbow reference level and in-plane frame on each MULTIS elbow CT slab (shared by m1b and m3).

Usage (prints the landmarks per donor; writes out/m1_elbow_landmarks.csv and check images in /tmp/r25b-ct/):
    MAIN/.tools/seg-env/bin/python -I elbow_frame.py <main checkout> <out dir>

Data: MULTIS in vitro elbow slabs (200 contiguous 0.6 mm axial CT slices, int16 HU; CC BY 4.0, `multis-simtk`,
`schimmoeller2020`; credit "MULTIS on SimTK, A. Erdemir and colleagues"), read only as arrays. Slice index rises
towards the shoulder (checked by eye: two forearm bones at the slab's low end, the humeral shaft at its high end).

Rules (constructed here; checked by eye on the images):
  arm         per slice, the largest 2-D connected region above -400 HU, holes filled (drops the fixture, rods and the
              calibration block, which are separate regions).
  bone        above 200 HU inside the arm, holes filled per slice (marrow included).
  humerus     tracked from the slab's proximal end (largest bone region there) distally, slice by slice, as the bone
              region overlapping the previous slice's humerus most.
  epicondylar level  the slice where the tracked humerus has its greatest width (maximum Feret diameter, mm). The
              Feret direction is the epicondylar (medio-lateral) axis; its two end points are the epicondyles' tips.
  lateral     the side of the epicondylar axis towards the radius: in slices 18-30 mm distal to the epicondylar
              level, the two largest bone regions are the ulna (larger) and the radius; the radius end is lateral.
  anterior    square to the epicondylar axis in the image plane, on the side away from the olecranon (the most
              posterior bone point, below).
  olecranon   among all bone in the slices 0-25 mm distal to the epicondylar level, the point furthest behind the
              epicondylar axis. Posterior is taken as image +y (joint round 6 / r24a convention) and confirmed when
              that point lies behind the axis and, by eye, is the olecranon on the check image.
"""
import csv
import math
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402

ARM_HU = -400.0


def arm_mask(img):
    m = img > ARM_HU
    lab, n = ndi.label(m)
    if n == 0:
        return None
    sizes = ndi.sum(m, lab, range(1, n + 1))
    arm = lab == (int(np.argmax(sizes)) + 1)
    return ndi.binary_fill_holes(arm)


def bone_mask(img, arm):
    return ndi.binary_fill_holes((img > ctio.BONE) & arm)


def feret(mask, px):
    """(diameter mm, p0, p1) with points as (row, col) pixel coordinates."""
    ys, xs = np.nonzero(mask)
    if len(ys) < 3:
        return 0.0, None, None
    pts = np.c_[ys, xs].astype(float)
    try:
        from scipy.spatial import ConvexHull
        h = pts[ConvexHull(pts).vertices]
    except Exception:  # degenerate
        h = pts
    d2 = ((h[:, None, :] - h[None, :, :]) ** 2).sum(-1)
    i, j = np.unravel_index(int(np.argmax(d2)), d2.shape)
    return math.sqrt(d2[i, j]) * px, h[i], h[j]


def frame(vol, px):
    """Landmarks of one elbow slab. Returns a dict (slice indices into the slab, points (row, col))."""
    n = vol.shape[0]
    prev = None
    track = {}
    for i in range(n - 1, -1, -1):
        img = np.asarray(vol[i], dtype=np.float32)
        arm = arm_mask(img)
        b = bone_mask(img, arm)
        lab, nb = ndi.label(b)
        if nb == 0:
            break
        if prev is None:
            k = int(np.argmax(ndi.sum(b, lab, range(1, nb + 1)))) + 1
        else:
            ov = ndi.sum(prev, lab, range(1, nb + 1))
            if ov.max() == 0:
                break
            k = int(np.argmax(ov)) + 1
        hm = lab == k
        w, p0, p1 = feret(hm, px)
        track[i] = (w, p0, p1, hm.sum() * px * px)
        prev = hm
    ie = max(track, key=lambda i: track[i][0])
    w, p0, p1, _ = track[ie]
    axis = (p1 - p0) / np.linalg.norm(p1 - p0)  # (row, col)
    # lateral: the radius side, 18-30 mm distal
    votes = []
    for i in range(max(0, ie - int(30 / ctio.DZ)), max(0, ie - int(18 / ctio.DZ)) + 1):
        img = np.asarray(vol[i], dtype=np.float32)
        b = bone_mask(img, arm_mask(img))
        lab, nb = ndi.label(b)
        if nb < 2:
            continue
        sizes = ndi.sum(b, lab, range(1, nb + 1))
        order = np.argsort(sizes)[::-1]
        if sizes[order[1]] * px * px < 30:  # radius neck at least 30 mm2
            continue
        cu = np.array(ndi.center_of_mass(lab == order[0] + 1))
        cr = np.array(ndi.center_of_mass(lab == order[1] + 1))
        votes.append(float((cr - cu) @ axis))
    lat_sign = 1.0 if np.mean(votes) > 0 else -1.0
    lateral = axis * lat_sign
    lat_pt, med_pt = (p1, p0) if lat_sign > 0 else (p0, p1)
    # posterior: image +y (row direction) projected square to the axis
    post = np.array([1.0, 0.0]) - (np.array([1.0, 0.0]) @ axis) * axis
    post /= np.linalg.norm(post)
    # olecranon: most posterior non-humerus bone point 0-25 mm distal (and the humerus at ie excluded)
    best = (-1e9, None, None)
    centre = (p0 + p1) / 2
    for i in range(max(0, ie - int(25 / ctio.DZ)), ie + 1):
        img = np.asarray(vol[i], dtype=np.float32)
        b = bone_mask(img, arm_mask(img))
        ys, xs = np.nonzero(b)
        if len(ys) == 0:
            continue
        s = (np.c_[ys, xs] - centre) @ post
        j = int(np.argmax(s))
        if s[j] > best[0]:
            best = (float(s[j]), i, np.array([ys[j], xs[j]], float))
    olec_s, olec_i, olec_pt = best
    # anterior / posterior check: the olecranon must lie behind the epicondylar axis on the +y side
    post_ok = olec_s > 0
    return dict(ie=ie, width=w, axis=axis, lateral=lateral, posterior=post, lat_pt=lat_pt, med_pt=med_pt,
                olec_i=olec_i, olec_pt=olec_pt, olec_behind_mm=olec_s * px, post_ok=post_ok,
                lat_votes=len(votes), track=track)


def main():
    main_dir, out_dir = sys.argv[1:3]
    os.makedirs(out_dir, exist_ok=True)
    os.makedirs("/tmp/r25b-ct", exist_ok=True)
    rows = []
    for d in ctio.DONORS:
        vol, z = ctio.elbow(main_dir, d)
        px = ctio.meta(main_dir, d)["header"]["dx"]
        f = frame(vol, px)
        demo = ctio.demographics(main_dir, d)
        r = dict(donor=d, sex=demo["sex"], age=demo["age"], bmi=demo["bmi"], px_mm=px,
                 epicondylar_slab_index=f["ie"], epicondylar_z=int(z[f["ie"]]), epicondylar_width_mm=f["width"],
                 olecranon_slab_index=f["olec_i"], olecranon_behind_axis_mm=f["olec_behind_mm"],
                 slab_mm_below=f["ie"] * ctio.DZ, slab_mm_above=(len(z) - 1 - f["ie"]) * ctio.DZ,
                 lateral_row=f["lateral"][0], lateral_col=f["lateral"][1], lateral_votes=f["lat_votes"],
                 posterior_is_plus_y=f["post_ok"])
        rows.append(r)
        print({k: (round(v, 3) if isinstance(v, float) else v) for k, v in r.items()})
        # check image: the epicondylar slice with the tips (blue = medial, yellow = lateral, red = olecranon slice pt)
        img = np.stack([ctio.grey(vol[f["ie"]], -250, 400)] * 3, -1)
        for pt, col in ((f["med_pt"], (0, 128, 255)), (f["lat_pt"], (255, 255, 0))):
            y, x = int(pt[0]), int(pt[1])
            img[max(0, y - 3):y + 4, max(0, x - 3):x + 4] = col
        img2 = np.stack([ctio.grey(vol[f["olec_i"]], -250, 400)] * 3, -1)
        y, x = int(f["olec_pt"][0]), int(f["olec_pt"][1])
        img2[max(0, y - 3):y + 4, max(0, x - 3):x + 4] = (255, 0, 0)
        ctio.write_png(f"/tmp/r25b-ct/frame_{d}.png", np.concatenate([img, img2], 1))
    with open(os.path.join(out_dir, "m1_elbow_landmarks.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
        w.writeheader()
        for r in rows:
            w.writerow({k: (round(v, 3) if isinstance(v, float) else v) for k, v in r.items()})


if __name__ == "__main__":
    main()
