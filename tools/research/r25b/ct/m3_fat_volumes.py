#!/usr/bin/env python3
"""R25b M3: the elbow's fat pads and the cubital fossa fat, contoured on nine MULTIS elbow CT slabs.

Usage:
    MAIN/.tools/seg-env/bin/python -I m3_fat_volumes.py <main checkout> <out dir> [dmax_mm] [donor ...]

Data: MULTIS in vitro elbow slabs (200 contiguous 0.6 mm axial CT slices, int16 HU) and the whole-arm every-8th
slices for the humerus length (CC BY 4.0, `multis-simtk`, `schimmoeller2020`; credit "MULTIS on SimTK,
A. Erdemir and colleagues"), read only as arrays. Right arms, fresh-frozen cadavers, straight (elbow extended), lying
on the back.

Method (constructed here; semi-automatic with landmark-derived seeds, judged on the check images):
  frame        `elbow_frame.py`: epicondylar level ie, the epicondyle tips, lateral and posterior directions. In-plane
               coordinates per slice: u (mm, + lateral) and w (mm, + posterior) about that slice's bone centroid.
  masks        fat F = -190..-30 HU; bone B = `fascia.bone_solid` per slice (above 200 HU, each region closed
               with a 2.5 mm disk, holes filled: marrow inside, Optotrak screw tracks sealed; the cortex parts the
               pads from marrow); subfascial S per slice (`fascia.py`: the muscle compartment's
               envelope; its edge stands for the deep fascia). D = 3-D distance to B (mm, anisotropic voxels).
  pads         region R = F & S & (D <= DMAX, 10 mm default: the fossa-to-capsule depth is 8.9-9.6 mm at 90 deg,
               `yamamoto2026`) over slices ie-10 mm .. ie+45 mm. Seeds = R voxels within 3 mm of bone, at
               ie+3 .. ie+25 mm, within 0.25 epicondylar widths of the bone centroid medio-laterally (the fossae lie
               between the pillars); anterior seeds w < 0, posterior seeds w > 0. Pads = the 6-connected components of
               R holding seeds; voxels are assigned anterior or posterior by the sign of w. The anterior pad is split
               into coronoid (medial) and radial (lateral) at u = +0.1 width (judged: the trochlea-capitellum
               groove lies a little lateral of the epicondylar midpoint).
  cubital fossa  F & S & anterior of the epicondylar axis line, minus the anterior pads, at levels 0.92-1.12 of the
               donor's humerus (head centre 0, epicondyles 1; `wholearm.track_humerus`), i.e. from 0.08 L above
               to 0.12 L below the epicondylar level, as the model volume's `elbow_fat` label. Also given over the
               same levels: subcutaneous fat behind the epicondylar axis (round the olecranon, outside the fascia)
               and the subfascial fat behind it outside the posterior pad.
Volumes in cm3 (voxel = px^2 x 0.6 mm^3). Partial volume: a one-voxel shell of a small pad is a large fraction of it
(given as `*_shell_cm3`, the pad's boundary voxels, an uncertainty scale).

Writes <out>/m3_fat_volumes.csv (one row per donor; with `_dmax<d>` suffix when dmax is not 10). Check images
/tmp/r25b-ct/m3_<donor>_ax<level>.png (axial: anterior pads cyan, coronoid/radial split shown by shade, posterior
pad magenta, cubital fossa fat yellow (pale yellow: added by the 12 mm envelope), posterior subcutaneous fat orange) and m3_<donor>_sag.png (two sagittal planes
through the fossae, anterior left, proximal up).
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
import elbow_frame  # noqa: E402
import fascia  # noqa: E402
import wholearm  # noqa: E402

PAD_LO, PAD_HI = -10.0, 45.0
SEED_LO, SEED_HI, SEED_D, SEED_U = 3.0, 25.0, 3.0, 0.25
SPLIT_U = 0.10
WIDE_CLOSE = 12.0  # mm: the envelope's closing radius for the upper bound of the cubital fossa fat


def main():
    main_dir, out_dir = sys.argv[1:3]
    dmax = float(sys.argv[3]) if len(sys.argv) > 3 else 10.0
    donors = sys.argv[4:] or ctio.DONORS
    tag = "" if dmax == 10.0 else f"_dmax{dmax:g}"
    os.makedirs(out_dir, exist_ok=True)
    rows = []
    for d in donors:
        demo = ctio.demographics(main_dir, d)
        m, a, z = ctio.whole_arm(main_dir, d)
        px = m["header"]["dx"]
        vol, zs = ctio.elbow(main_dir, d)
        f = elbow_frame.frame(vol, px)
        ie, width = f["ie"], f["width"]
        lat, post = f["lateral"], f["posterior"]
        z_epi = int(zs[ie])
        top, radius, _ = wholearm.track_humerus(a, z, z_epi, px)
        span = (top - radius / ctio.DZ - z_epi) * ctio.DZ
        cf_lo = ie - int(round(0.12 * span / ctio.DZ))
        cf_hi = ie + int(round(0.08 * span / ctio.DZ))
        lo = max(0, min(cf_lo, ie + int(PAD_LO / ctio.DZ)))
        hi = min(vol.shape[0] - 1, max(cf_hi, ie + int(PAD_HI / ctio.DZ)))
        n = hi - lo + 1
        V = np.asarray(vol[lo:hi + 1], dtype=np.float32)
        ARM = np.zeros(V.shape, bool)
        S = np.zeros(V.shape, bool)
        SW = np.zeros(V.shape, bool)
        B = np.zeros(V.shape, bool)
        U = np.zeros(V.shape, np.float32)
        W = np.zeros(V.shape, np.float32)
        Wax = np.zeros(V.shape, np.float32)  # w about the epicondylar axis line (fixed, from ie)
        mid = (f["med_pt"] + f["lat_pt"]) / 2
        rr, cc = np.mgrid[0:V.shape[1], 0:V.shape[2]]
        for k in range(n):
            img = V[k]
            arm = elbow_frame.arm_mask(img)
            if arm is None:
                continue
            _, s_mask = fascia.subfascial(img, px, arm)
            _, SW[k] = fascia.subfascial(img, px, arm, r_close=WIDE_CLOSE)
            ARM[k], S[k] = arm, s_mask
            B[k] = fascia.bone_solid(img, px, arm)
            cy, cx = ndi.center_of_mass(B[k]) if B[k].any() else (mid[0], mid[1])
            U[k] = ((rr - cy) * lat[0] + (cc - cx) * lat[1]) * px
            W[k] = ((rr - cy) * post[0] + (cc - cx) * post[1]) * px
            Wax[k] = ((rr - mid[0]) * post[0] + (cc - mid[1]) * post[1]) * px
        F = (V >= ctio.FAT[0]) & (V <= ctio.FAT[1])
        D = ndi.distance_transform_edt(~B, sampling=(ctio.DZ, px, px))
        lev = (np.arange(n) + lo - ie) * ctio.DZ  # mm, + proximal
        L3 = lev[:, None, None]
        padz = (L3 >= PAD_LO) & (L3 <= PAD_HI)
        R = F & S & (D <= dmax) & padz
        seedz = (L3 >= SEED_LO) & (L3 <= SEED_HI)
        seed = R & seedz & (D <= SEED_D) & (np.abs(U) < SEED_U * width)
        lab, nl = ndi.label(R)
        a_ids = np.unique(lab[seed & (W < 0)])
        p_ids = np.unique(lab[seed & (W > 0)])
        a_ids, p_ids = a_ids[a_ids > 0], p_ids[p_ids > 0]
        pads = np.isin(lab, np.union1d(a_ids, p_ids))
        ant = pads & (W < 0)
        pos = pads & (W >= 0)
        cor = ant & (U < SPLIT_U * width)
        rad = ant & (U >= SPLIT_U * width)
        cfz = (L3 >= (cf_lo - ie) * ctio.DZ) & (L3 <= (cf_hi - ie) * ctio.DZ)
        cub = F & S & (Wax < 0) & cfz & ~ant
        cub_wide = F & SW & (Wax < 0) & cfz & ~ant
        sub_post = F & ARM & ~S & (Wax >= 0) & cfz
        deep_post = F & S & (Wax >= 0) & cfz & ~pos
        vv = px * px * ctio.DZ / 1000.0

        def shell(mask):
            return (mask & ~ndi.binary_erosion(mask)).sum() * vv
        row = dict(donor=d, sex=demo["sex"], age=demo["age"], bmi=demo["bmi"], px_mm=px, dmax_mm=dmax,
                   humerus_span_mm=span, cubital_levels_mm=f"{(cf_lo - ie) * ctio.DZ:+.1f}..{(cf_hi - ie) * ctio.DZ:+.1f}",
                   seeds_anterior=int((seed & (W < 0)).sum()), seeds_posterior=int((seed & (W > 0)).sum()),
                   pad_anterior_cm3=ant.sum() * vv, pad_coronoid_cm3=cor.sum() * vv, pad_radial_cm3=rad.sum() * vv,
                   pad_posterior_cm3=pos.sum() * vv, pads_total_cm3=(ant.sum() + pos.sum()) * vv,
                   pad_anterior_shell_cm3=shell(ant), pad_posterior_shell_cm3=shell(pos),
                   cubital_fossa_cm3=cub.sum() * vv, cubital_fossa_wide_cm3=cub_wide.sum() * vv, posterior_subcut_cm3=sub_post.sum() * vv,
                   posterior_subfascial_nonpad_cm3=deep_post.sum() * vv,
                   cubital_plus_posterior_subcut_cm3=(cub.sum() + sub_post.sum()) * vv)
        rows.append(row)
        print({k: (round(float(v), 3) if isinstance(v, (float, np.floating)) else v) for k, v in row.items()})
        if tag:
            continue
        # check images
        for L in (-20, -6, 6, 15, 25, 35):
            k = int(round(L / ctio.DZ)) + ie - lo
            if not 0 <= k < n:
                continue
            g = ctio.grey(V[k], -200, 150)
            pic = np.stack([g] * 3, -1)
            pic[sub_post[k]] = (255, 140, 0)
            pic[cub_wide[k] & ~cub[k]] = (255, 255, 160)
            pic[cub[k]] = (255, 230, 0)
            pic[cor[k]] = (0, 255, 255)
            pic[rad[k]] = (0, 150, 255)
            pic[pos[k]] = (255, 0, 255)
            edge = S[k] & ~ndi.binary_erosion(S[k])
            pic[edge] = (0, 200, 0)
            ys, xs = np.nonzero(ARM[k])
            y0, y1, x0, x1 = max(ys.min() - 6, 0), ys.max() + 6, max(xs.min() - 6, 0), xs.max() + 6
            kk = 3 if px > 0.45 else 2
            both = np.concatenate([np.stack([g[y0:y1, x0:x1]] * 3, -1), pic[y0:y1, x0:x1]], 1)
            ctio.write_png(f"/tmp/r25b-ct/m3_{d}_ax{L:+d}.png", np.repeat(np.repeat(both, kk, 0), kk, 1))
        sags = []
        k_ie = ie - lo
        cy, cx = ndi.center_of_mass(B[min(n - 1, k_ie + int(15 / ctio.DZ))])
        for off in (-0.12, 0.12):
            p0 = np.array([cy, cx]) + lat * off * width / px
            t = np.arange(-35 / px, 35 / px, 1.0)
            r_ = p0[0] + t * post[0]
            c_ = p0[1] + t * post[1]
            Z, T = np.meshgrid(np.arange(n), np.arange(len(t)), indexing="ij")
            coords = [Z, r_[T], c_[T]]
            sl = ndi.map_coordinates(V, coords, order=1)
            lab_sl = np.zeros(sl.shape, np.uint8)
            for code, mask in ((1, sub_post), (2, cub), (3, cor), (4, rad), (5, pos)):
                lab_sl[ndi.map_coordinates(mask.astype(np.float32), coords, order=0) > 0.5] = code
            zoom = ctio.DZ / px
            sl = ndi.zoom(sl, (zoom, 1), order=1)[::-1]
            lab_sl = ndi.zoom(lab_sl, (zoom, 1), order=0)[::-1]
            g = ctio.grey(sl, -200, 150)
            pic = np.stack([g] * 3, -1)
            for code, col in ((1, (255, 140, 0)), (2, (255, 230, 0)), (3, (0, 255, 255)), (4, (0, 150, 255)),
                              (5, (255, 0, 255))):
                pic[lab_sl == code] = col
            sags.append(np.concatenate([np.stack([g] * 3, -1), pic], 1))
        H = max(s_.shape[0] for s_ in sags)
        img = np.concatenate([np.pad(s_, ((0, H - s_.shape[0]), (0, 6), (0, 0))) for s_ in sags], 1)
        ctio.write_png(f"/tmp/r25b-ct/m3_{d}_sag.png", np.repeat(np.repeat(img, 2, 0), 2, 1))

    def fmt(v):
        if isinstance(v, (float, np.floating)):
            return "" if math.isnan(v) else round(float(v), 4)
        return v
    with open(os.path.join(out_dir, f"m3_fat_volumes{tag}.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
        w.writeheader()
        for r in rows:
            w.writerow({k: fmt(v) for k, v in r.items()})


if __name__ == "__main__":
    main()
