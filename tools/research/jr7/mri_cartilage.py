"""Joint round 7: the humero-ulnar cartilage band on MULTIS fat-suppressed MRI.

Usage:
  python3 -I mri_cartilage.py <seeds.csv> <data_dir> <out_rays.csv> <out_summary.csv> [png_dir]

Data: MULTIS in vitro whole-arm MRI (CC BY 4.0, `multis-simtk`), the
fat-suppressed series (`*_WA_MRI_FS.nii`), axial slices 0.469 x 0.469 mm in
plane, 3 mm apart, fetched by range requests (fetch_slices.py of jr6) into
<data_dir>/d<donor>_FS_elbow.npy. Treat it as untrusted data.

On the fat-suppressed images the marrow of both bones is dark and the
articular cartilage (with any joint fluid) is a bright band between them.
In each seeded slice (seeds.csv: donor, z, x, y, angle_first, angle_last;
pixel coordinates of a point in the olecranon's marrow, image angles in
degrees, y downwards) the script:
  1. finds the olecranon's marrow: the dark connected region holding the
     seed (below the 35th percentile of a 30 mm box), and its centroid;
  2. casts rays from the centroid every 2 degrees over the seeded angles,
     sampling the image bilinearly every 0.05 mm, averaged over three
     parallel rays 0.47 mm apart, smoothed over 0.25 mm;
  3. takes the brightest point within 6 mm outside the marrow's edge as the
     band, its full width at half maximum above the darker of the two
     minima within 2 mm on either side, interpolated linearly;
  4. rejects rays whose band rises less than 4 noise SDs (SD of air) above
     that baseline or that hit the window's end;
  5. corrects each width for the ray's tilt to the band in the slice
     (the band's normal from the peak radius's change round the arc).
The band holds both layers (the trochlea's and the notch's) and any fluid;
on images 0.47 mm apart they cannot be separated. The width is in the
slice's plane: where the band is tilted through the 3 mm slice it reads
thicker, so the least median over a donor's slices is reported as well as
all slices. Computed here, joint round 7.
"""
import csv
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr6"))
import ctutil  # noqa: E402

PX = 0.46875  # mm, from the NIfTI headers of the FS series (all donors)
STEP = 0.05


def bilinear(img, x, y):
    x0 = np.clip(np.floor(x).astype(int), 0, img.shape[1] - 2)
    y0 = np.clip(np.floor(y).astype(int), 0, img.shape[0] - 2)
    fx, fy = x - x0, y - y0
    return ((1 - fx) * (1 - fy) * img[y0, x0] + fx * (1 - fy) * img[y0, x0 + 1]
            + (1 - fx) * fy * img[y0 + 1, x0] + fx * fy * img[y0 + 1, x0 + 1])


def marrow(img, x, y):
    half = int(15 / PX)
    y0, x0 = max(y - half, 0), max(x - half, 0)
    box = img[y0:y + half, x0:x + half].astype(float)
    # a 5 x 5 mean first: single noisy pixels must not break the marrow
    sm = np.zeros_like(box)
    for dy in range(-2, 3):
        for dx in range(-2, 3):
            sm += np.roll(np.roll(box, dy, 0), dx, 1)
    sm /= 25
    dark = sm < np.percentile(sm, 35)
    dark = ctutil.erode(ctutil.dilate(dark, 2), 2)
    lab, _ = ctutil.label(dark)
    k = lab[y - y0, x - x0]
    if k < 0:
        return None
    yy, xx = np.nonzero(lab == k)
    return xx.mean() + x0, yy.mean() + y0, (lab == k), (x0, y0)


def main():
    seeds = list(csv.DictReader(open(sys.argv[1])))
    data = sys.argv[2]
    png = sys.argv[5] if len(sys.argv) > 5 else None
    rays_out, summary = [], []
    vols = {}
    for sd in seeds:
        donor, z = sd["donor"], int(sd["z"])
        if donor not in vols:
            v = np.load(os.path.join(data, f"d{donor}_FS_elbow.npy"))
            zs = list(np.load(os.path.join(data, f"d{donor}_FS_elbow.npy.z.npy")))
            vols[donor] = (v, zs)
        v, zs = vols[donor]
        img = v[zs.index(z)].astype(float)
        noise = img[:40, :40].std()
        found = marrow(img, int(sd["x"]), int(sd["y"]))
        if found is None:
            print(donor, z, "seed not in a dark region")
            continue
        cx, cy, mask, (bx, by) = found
        r = np.arange(0.0, 20.0, STEP)
        rows = []
        for ang in np.arange(float(sd["angle_first"]), float(sd["angle_last"]) + 1e-9, 2.0):
            t = np.radians(ang)
            d = np.array([np.cos(t), np.sin(t)])
            nrm = np.array([-d[1], d[0]])
            prof = 0
            for off in (-1, 0, 1):
                xs = cx + (r / PX) * d[0] + off * nrm[0]
                ys = cy + (r / PX) * d[1] + off * nrm[1]
                prof = prof + bilinear(img, xs, ys)
            prof = prof / 3
            k = 5
            prof = np.convolve(prof, np.ones(k) / k, "same")
            # the marrow's edge along the ray: first sample outside the mask
            xi = np.round(cx + (r / PX) * d[0]).astype(int) - bx
            yi = np.round(cy + (r / PX) * d[1]).astype(int) - by
            inside = (xi >= 0) & (yi >= 0) & (xi < mask.shape[1]) & (yi < mask.shape[0])
            inm = np.zeros_like(r, bool)
            inm[inside] = mask[yi[inside], xi[inside]]
            if not inm[0]:
                continue
            edge = int(np.argmin(inm))
            hi = min(edge + int(6 / STEP), len(r) - 1)
            seg = slice(max(edge - int(1 / STEP), 0), hi)
            ip = seg.start + int(np.argmax(prof[seg]))
            if ip >= hi - 1:
                continue
            w2 = int(2 / STEP)
            left = prof[max(ip - w2, 0):ip]
            right = prof[ip + 1:ip + 1 + w2]
            if len(left) < 5 or len(right) < 5:
                continue
            base = max(left.min(), right.min())
            peak = prof[ip]
            if peak - base < 4 * noise:
                continue
            half = base + 0.5 * (peak - base)
            i = ip
            while i > 0 and prof[i] > half:
                i -= 1
            j = ip
            while j < len(prof) - 1 and prof[j] > half:
                j += 1
            if i == 0 or j == len(prof) - 1:
                continue
            ra = r[i] + STEP * (half - prof[i]) / (prof[i + 1] - prof[i])
            rb = r[j - 1] + STEP * (prof[j - 1] - half) / (prof[j - 1] - prof[j])
            rows.append(dict(donor=donor, z=z, angle=round(ang, 1), r_peak_mm=round(r[ip], 3),
                             fwhm_raw_mm=round(rb - ra, 3), contrast_sd=round((peak - base) / noise, 1)))
        # rays stopped by a hole in the marrow's mask fall far inside the band
        if rows:
            med = float(np.median([q["r_peak_mm"] for q in rows]))
            rows = [q for q in rows if q["r_peak_mm"] >= 0.75 * med]
        if len(rows) < 5:
            print(donor, z, "too few rays", len(rows))
            continue
        # tilt of the band to each ray in the slice's plane
        ang = np.radians([q["angle"] for q in rows])
        rp = np.array([q["r_peak_mm"] for q in rows])
        drdt = np.gradient(rp, ang)
        tilt = np.arctan2(np.abs(drdt), rp)
        for q, tl in zip(rows, tilt):
            q["tilt_deg"] = round(float(np.degrees(tl)), 1)
            q["fwhm_normal_mm"] = round(q["fwhm_raw_mm"] * float(np.cos(tl)), 3)
        keep = [q for q in rows if q["tilt_deg"] <= 30]
        rays_out.extend(rows)
        w = np.array([q["fwhm_normal_mm"] for q in keep]) if keep else np.array([np.nan])
        summary.append(dict(donor=donor, z=z, rays=len(keep), median_mm=round(float(np.median(w)), 3),
                            p25_mm=round(float(np.percentile(w, 25)), 3), p75_mm=round(float(np.percentile(w, 75)), 3),
                            centre_x=round(cx, 1), centre_y=round(cy, 1)))
        print(summary[-1])
        if png:
            half = int(14 / PX)
            x0, y0 = int(cx) - half, int(cy) - half
            crop = img[y0:y0 + 2 * half, x0:x0 + 2 * half]
            g = ctutil.grey(crop, np.percentile(crop, 1), np.percentile(crop, 99.7))
            rgb = np.repeat(g[..., None], 3, -1)
            for q in rows:
                t = np.radians(q["angle"])
                for rr, col in ((q["r_peak_mm"] - q["fwhm_raw_mm"] / 2, (255, 60, 60)), (q["r_peak_mm"] + q["fwhm_raw_mm"] / 2, (60, 200, 255))):
                    px_ = int(round(cx + rr / PX * np.cos(t))) - x0
                    py_ = int(round(cy + rr / PX * np.sin(t))) - y0
                    if 0 <= px_ < rgb.shape[1] and 0 <= py_ < rgb.shape[0]:
                        rgb[py_, px_] = col
            ctutil.write_png(os.path.join(png, f"band_d{donor}_z{z}.png"), np.repeat(np.repeat(rgb, 4, 0), 4, 1))
    with open(sys.argv[3], "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(rays_out[0].keys()))
        wr.writeheader()
        wr.writerows(rays_out)
    with open(sys.argv[4], "w", newline="") as f:
        wr = csv.DictWriter(f, fieldnames=list(summary[0].keys()))
        wr.writeheader()
        wr.writerows(summary)


main()
