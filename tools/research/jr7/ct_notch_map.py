"""Joint round 7: the ulnar trochlear notch's map about the fitted trochlear axis.

A copy of jr6/measure_notch.py (same axis fit, same rays) that also saves,
for every 1 mm section, the nearest-ulna radius in 1 degree bins (r_min), the
section's notch run and the frame (axis, centre, f1, f2, lateral sign), so
that notch_shape.py can measure the notch's width, its profile across the
joint and its area, and mri_cartilage.py can carry the axis into the MRI.

Usage:
  python3 -I ct_notch_map.py <labels.npz> <hum_id> <ulna_id> <partner_ids,> <px_mm> <pz_mm> \
      <overview.npy> <slab_z0> <ant_y_sign> <donor> <out_csv> <out_map.npz>

Original description (jr6):
  python3 -I measure_notch.py <labels.npz> <hum_id> <ulna_id> <partner_ids,> <px_mm> <pz_mm> \
      <overview.npy> <slab_z0> <ant_y_sign> <donor> <out_csv> [png_prefix]

Inputs (all derived from the MULTIS in vitro CT, treated as untrusted data):
  labels.npz   from segment_elbow.py (bone labels of the cropped elbow slab)
  overview.npy every-Nth axial slice of the whole arm (fetch_slices.py), used to
               find the ulnar shaft axis distal to the slab
  ant_y_sign   +1 if anterior is +y in the image, -1 if anterior is -y
                (checked by eye on the axial slices)

Method (computed here):
  1. Flexion (trochlear) axis: humeral boundary voxels within 4 mm (L1, 0.5 mm
     grid) of the partner bones (ulna, and radius for the capitellum) stand for
     the distal humeral articular surface; the outermost point per (1 mm,
     4 degree) bin is kept. A surface of revolution is fitted: the axis
     minimising the rms deviation of radius from its mean in 1 mm slices along
     the axis (Nelder-Mead, 9 starts, 3 passes each).
  2. Ulnar shaft axis: centroids of the ulna in the overview slices 30 to 160 mm
     distal to the slab start, tracked from slice to slice; line fit.
  3. In each section perpendicular to the trochlear axis (1 mm apart; ulna
     points within +/-0.4 mm), rays are cast from the section's centre on the
     axis in 1 degree bins; r_min(theta) = nearest ulnar bone along the ray.
     theta = 0 is the distal ulnar shaft direction projected into the section,
     positive towards anterior (the coronoid). The notch is the run of bins,
     contiguous with the deepest notch point (r0, the ulnar bone nearest the
     axis), in which the ray meets ulna at r_min < r0 + 6 mm, bridging holes of
     up to 25 degrees. Its ends are the olecranon and coronoid tips (bone, not
     cartilage). The "close" arc is the run with r_min < r0 + 1.5 mm.
  Outputs per section: tip angles, arc, bisector angle, the tips' angles past
  the equator (half-arc - 90), tip-to-tip chord, depth from the chord, notch
  circle radius (Kasa fit to the notch contour), humeral bone radius.
"""
import csv
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "jr6"))
import ctutil  # noqa: E402

a = sys.argv
lab = np.load(a[1])
labels, off = lab["labels"], lab["offset"]
hid, uid = int(a[2]), int(a[3])
partners = [int(v) for v in a[4].split(",")]
px, pz = float(a[5]), float(a[6])
ov = np.load(a[7])
ovz = np.load(a[7] + ".z.npy")
slab_z0 = int(a[8])
ant_sign = float(a[9])
donor = a[10]
out_csv = a[11]
out_map = a[12]
png = None
slab = None
maps = []  # (s, r_min[360], humeral bone r_max[360], run ends) per section

scale = np.array([pz, px, px])
TIP_REACH = float(os.environ.get('JR6_TIP_REACH', '6.0'))  # mm beyond the deepest notch point still counted as notch
CLOSE = 1.5  # mm: 'concentric' part of the notch
GAP = 25  # degrees of segmentation hole (thin bare-area bone below threshold) bridged inside the notch
VOX = float(np.sqrt(px * px + pz * pz))  # footprint used in ray casting


def pts(mask):
    idx = np.argwhere(mask)
    return (idx + off) * scale  # (z, y, x) in mm, global voxel origin


hum = labels == hid
uln = labels == uid
U = pts(uln)
partner = np.isin(labels, partners)
hb = hum & ~ctutil.erode(hum, 1)

# --- humeral articular surface proxy: humeral boundary voxels within REACH mm
# (L1 on a 0.5 mm grid) of the ulna or radius
REACH = 4.0
g = 0.5
Pp = pts(partner)
H = pts(hb)
lo = np.minimum(H.min(0), Pp.min(0)) - REACH - 1


def cells(P):
    return np.floor((P - lo) / g).astype(int)


shape = tuple(cells(np.maximum(H.max(0), Pp.max(0)) + REACH + 1) + 1)
near = np.zeros(shape, bool)
cp = cells(Pp)
near[cp[:, 0], cp[:, 1], cp[:, 2]] = True
near = ctutil.dilate(near, int(REACH / g))
ch = cells(H)
Hc = H[near[ch[:, 0], ch[:, 1], ch[:, 2]]]
print(donor, "humeral surface points near ulna/radius", len(Hc))


def circle(P2):
    x, y = P2[:, 0], P2[:, 1]
    A = np.c_[2 * x, 2 * y, np.ones(len(x))]
    b = x * x + y * y
    c, *_ = np.linalg.lstsq(A, b, rcond=None)
    r = np.sqrt(max(c[2] + c[0] ** 2 + c[1] ** 2, 0.0))
    return c[:2], r


def frame(axis):
    t = np.array([1.0, 0, 0]) if abs(axis[0]) < 0.9 else np.array([0, 1.0, 0])
    e1 = np.cross(axis, t)
    e1 /= np.linalg.norm(e1)
    e2 = np.cross(axis, e1)
    return e1, e2


def outer(P, axis, p, ds=1.0, dth=4.0):
    """Keep the outermost point per (s, theta) bin: the outer bone surface."""
    e1, e2 = frame(axis)
    Q = P - p
    s = Q @ axis
    r = np.hypot(Q @ e1, Q @ e2)
    th = np.degrees(np.arctan2(Q @ e2, Q @ e1))
    key = np.floor(s / ds).astype(np.int64) * 1000 + np.floor((th + 180) / dth).astype(np.int64)
    order = np.lexsort((-r, key))
    first = np.r_[True, key[order][1:] != key[order][:-1]]
    return P[order[first]]


def sor_cost(params, P, x0, e1, e2, pc):
    d = x0 + params[0] * e1 + params[1] * e2
    d /= np.linalg.norm(d)
    p = pc + params[2] * e1 + params[3] * e2
    f1, f2 = frame(d)
    Q = P - p
    s = Q @ d
    r = np.hypot(Q @ f1, Q @ f2)
    k = np.floor(s / 1.0).astype(np.int64)
    k -= k.min()
    n = np.bincount(k)
    m = np.bincount(k, r) / np.maximum(n, 1)
    res = r - m[k]
    return float(np.sqrt((res ** 2).mean()))


def nelder_mead(f, x0, step, iters=600):
    n = len(x0)
    simplex = [np.array(x0, float)]
    for i in range(n):
        v = np.array(x0, float)
        v[i] += step[i]
        simplex.append(v)
    vals = [f(v) for v in simplex]
    for _ in range(iters):
        order = np.argsort(vals)
        simplex = [simplex[i] for i in order]
        vals = [vals[i] for i in order]
        c = np.mean(simplex[:-1], axis=0)
        xr = c + (c - simplex[-1])
        fr = f(xr)
        if fr < vals[0]:
            xe = c + 2 * (c - simplex[-1])
            fe = f(xe)
            simplex[-1], vals[-1] = (xe, fe) if fe < fr else (xr, fr)
        elif fr < vals[-2]:
            simplex[-1], vals[-1] = xr, fr
        else:
            xc = c + 0.5 * (simplex[-1] - c)
            fc = f(xc)
            if fc < vals[-1]:
                simplex[-1], vals[-1] = xc, fc
            else:
                simplex = [simplex[0] + 0.5 * (v - simplex[0]) for v in simplex]
                vals = [f(v) for v in simplex]
    i = int(np.argmin(vals))
    return simplex[i], vals[i]


# start: image x axis through the centroid; several restarts from tilted starts
pc = Hc.mean(0)
x0 = np.array([0, 0, 1.0])
e1, e2 = frame(x0)
best = None
for t1 in (-0.3, 0.0, 0.3):
    for t2 in (-0.3, 0.0, 0.3):
        axis = x0 + t1 * e1 + t2 * e2
        axis /= np.linalg.norm(axis)
        p = pc.copy()
        for it in range(3):
            Ho = outer(Hc, axis, p)
            ea, eb = frame(axis)
            prm, cost = nelder_mead(lambda v: sor_cost(v, Ho, axis, ea, eb, p), [0, 0, 0, 0], [0.1, 0.1, 3, 3])
            nd = axis + prm[0] * ea + prm[1] * eb
            p = p + prm[2] * ea + prm[3] * eb
            axis = nd / np.linalg.norm(nd)
        if axis[2] < 0:
            axis = -axis
        if best is None or cost < best[0]:
            best = (cost, axis, p)
        print(donor, "start", t1, t2, "cost", round(cost, 3), "axis", np.round(axis, 3))
cost, axis, p0 = best
# move p0 to the centre of the ulnar-contact part of the humerus along the axis
print(donor, "trochlear axis", np.round(axis, 4), "SOR rms mm", round(cost, 3))
# --- ulnar shaft axis from the overview slices
cz = (U[:, 0] / pz).min()
uc = U[(U[:, 0] / pz) < cz + 10].mean(0)  # distal end of the slab ulna (mm)
prev = uc[1:] / px
cents = []
for i in np.argsort(-ovz):
    z = ovz[i]
    dz_mm = (slab_z0 - z) * pz
    if dz_mm < 30 or dz_mm > 160:
        continue
    m2 = ov[i] > 400
    lab2, cnt = ctutil.label(m2)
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
mm = cents.mean(0)
_, _, vt = np.linalg.svd(cents - mm)
shaft = vt[0] if vt[0][0] < 0 else -vt[0]  # pointing distal (towards smaller z = hand)
print(donor, "ulnar shaft centroids", len(cents), "dir", np.round(shaft, 3))

# section frame: f1 = distal shaft direction projected; f2 = anterior
f1 = shaft - (shaft @ axis) * axis
f1 /= np.linalg.norm(f1)
f2 = np.cross(axis, f1)
if f2[1] * ant_sign < 0:  # index 1 is image y
    f2 = -f2
shaft_tilt = np.degrees(np.arccos(abs(shaft @ axis)))
print(donor, "angle shaft to trochlear axis", round(float(shaft_tilt), 1))

su = (U - p0) @ axis
# lateral sign: the radius lies lateral to the ulna
rad = pts(np.isin(labels, [p for p in partners if p != uid]))
lat = 1.0 if ((rad - p0) @ axis).mean() > 0 else -1.0
print(donor, 'radius centroid s', round(float(((rad - p0) @ axis).mean()), 1))
Hs = outer(Hc, axis, p0)
sh = (Hs - p0) @ axis
rows = []
lo_s, hi_s = np.floor(max(su.min(), sh.min())), np.ceil(min(su.max(), sh.max()))
for sc in np.arange(lo_s, hi_s + 1, 1.0):
    hs = np.abs(sh - sc) < 0.5
    us = np.abs(su - sc) < 0.4
    if us.sum() < 50:
        continue
    c3 = p0 + sc * axis
    Ph = Hs[hs] - c3
    Rh = circle(np.c_[Ph @ f1, Ph @ f2])[1] if hs.sum() >= 8 else float('nan')
    Pu = U[us] - c3
    u1, u2 = Pu @ f1, Pu @ f2
    th = np.degrees(np.arctan2(u2, u1))
    r = np.hypot(u1, u2)
    # each voxel shades the bins its ~0.5 mm footprint covers (ray casting with
    # finite voxels; 1 degree bins are finer than the voxel spacing at r ~ 12 mm)
    rmin = np.full(360, np.inf)
    half = np.degrees(0.5 * VOX / np.maximum(r, 1.0))
    for k in range(-4, 5):
        sel_ = np.abs(k) <= half + 0.5
        bins = np.floor(th[sel_] + k + 180).astype(int) % 360
        np.minimum.at(rmin, bins, r[sel_])
    # deepest notch point: the ulnar bone nearest the axis
    b0 = int(np.argmin(rmin)) - 180
    r0 = rmin[b0 + 180]
    if not np.isfinite(r0):
        continue
    def run(limit, gap=GAP):
        """Walk from the deepest bin while ulna lies within limit, bridging
        segmentation holes of up to `gap` degrees."""
        ends = []
        for step in (1, -1):
            k, last = 0, 0
            while k < 178:
                k += 1
                if rmin[(b0 + 180 + step * k) % 360] < limit:
                    last = k
                elif k - last > gap:
                    break
            ends.append(b0 + step * last)
        return ends  # [anterior end, posterior end] in degrees (bin index - 180)
    co, ol = run(r0 + TIP_REACH)
    cco, col = run(r0 + CLOSE, gap=3)
    hr = np.full(360, np.nan)
    if hs.sum() >= 8:
        hth = np.floor(np.degrees(np.arctan2(Ph @ f2, Ph @ f1)) + 180).astype(int) % 360
        hrr = np.hypot(Ph @ f1, Ph @ f2)
        tmp = np.full(360, -np.inf)
        np.maximum.at(tmp, hth, hrr)
        hr = np.where(np.isfinite(tmp), tmp, np.nan)
    maps.append((float(sc), rmin.copy(), hr, co, ol, float(r0)))
    arc = co - ol + 1
    bis = (co + ol) / 2
    # contour points of the notch
    bb = np.arange(ol, co + 1)
    rr_ = rmin[(bb + 180) % 360]
    okb = rr_ < r0 + TIP_REACH
    bb, rr_ = bb[okb], rr_[okb]
    ang = np.radians(bb + 0.5)
    C = np.c_[rr_ * np.cos(ang), rr_ * np.sin(ang)]
    cc, Rn = circle(C)
    tipA, tipB = C[-1], C[0]
    phi = np.unwrap(np.arctan2(C[:, 1] - cc[1], C[:, 0] - cc[0]))
    arc_nc = float(np.degrees(abs(phi[-1] - phi[0])))
    chord = np.linalg.norm(tipA - tipB)
    nvec = np.array([-(tipA - tipB)[1], (tipA - tipB)[0]]) / chord
    depth = np.abs((C - tipB) @ nvec).max()
    rows.append(dict(donor=donor, s_mm=round(float(sc), 1), s_lateral_mm=round(float(sc * lat), 1), R_hum_bone_mm=round(float(Rh), 2),
                     r_deepest_mm=round(float(r0), 2), theta_coronoid_tip_deg=co, theta_olecranon_tip_deg=ol,
                     arc_tip_to_tip_deg=arc, bisector_deg=round(float(bis), 1),
                     tip_past_equator_deg=round(arc / 2 - 90, 1),
                     close_arc_deg=cco - col + 1, close_ant_deg=cco, close_post_deg=col,
                     r_coronoid_tip_mm=round(float(rmin[(co + 180) % 360]), 2),
                     r_olecranon_tip_mm=round(float(rmin[(ol + 180) % 360]), 2),
                     chord_mm=round(float(chord), 2), depth_mm=round(float(depth), 2),
                     notch_radius_fit_mm=round(float(Rn), 2),
                     notch_centre_offset_mm=round(float(np.hypot(*cc)), 2),
                     arc_about_notch_circle_deg=round(arc_nc, 1), tip_reach_mm=TIP_REACH))
    if png and int(sc) % 4 == 0:
        # resample the label volume on the section plane (nearest voxel), 0.25 mm px
        n = 240
        g2 = (np.arange(n) - n / 2) * 0.25
        A_, B_ = np.meshgrid(g2, g2, indexing="xy")
        P3 = c3 + A_[..., None] * f1 + B_[..., None] * f2
        idx = np.round(P3 / scale - off).astype(int)
        ok = (idx >= 0).all(-1) & (idx < np.array(labels.shape)).all(-1)
        L = np.full((n, n), -1)
        L[ok] = labels[idx[ok][:, 0], idx[ok][:, 1], idx[ok][:, 2]]
        img = np.zeros((n, n, 3), np.uint8)
        if slab is not None:
            gi = np.full((n, n), -1000.0)
            ig = idx[ok] + off
            gi[ok] = slab[ig[:, 0], ig[:, 1], ig[:, 2]]
            gimg = np.repeat(ctutil.grey(gi, -300, 1300)[..., None], 3, -1)
            ctutil.write_png(f"{png}_ct{int(sc):+03d}.png", np.repeat(np.repeat(gimg, 2, 0), 2, 1))
        img[L == hid] = (80, 200, 80)
        img[L == uid] = (200, 200, 200)
        img[np.isin(L, partners) & (L != uid)] = (80, 80, 220)
        def put(P2, col_):
            q = np.round(P2 / 0.25 + n / 2).astype(int)
            ok2 = (q >= 0).all(1) & (q < n).all(1)
            img[q[ok2, 1], q[ok2, 0]] = col_
        put(C, (240, 60, 60))
        put(np.array([[t, 0] for t in np.arange(0, 6, 0.25)]), (60, 60, 255))  # distal (+f1)
        put(np.array([[0, t] for t in np.arange(0, 4, 0.25)]), (255, 200, 0))  # anterior (+f2)
        ctutil.write_png(f"{png}_sec{int(sc):+03d}.png", np.repeat(np.repeat(img, 2, 0), 2, 1))

np.savez(out_map, s=np.array([m[0] for m in maps]), rmin=np.array([m[1] for m in maps]),
         hum_r=np.array([m[2] for m in maps]), coronoid=np.array([m[3] for m in maps]),
         olecranon=np.array([m[4] for m in maps]), r0=np.array([m[5] for m in maps]),
         axis=axis, p0=p0, f1=f1, f2=f2, lateral=lat, px=px, pz=pz, offset=off,
         slab_z0=slab_z0, tip_reach=TIP_REACH)
with open(out_csv, "a", newline="") as f:
    w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
    if f.tell() == 0:
        w.writeheader()
    w.writerows(rows)
for r in rows:
    print(r)
