"""Subcutaneous ('unclassified tissue of the arm') thickness of the Visible Human Male arms from the SIO labels.

For each arm: build the 3D masks (1 mm voxels), a truncated Euclidean distance transform to the arm-muscle
label, and for every outer arm-skin voxel (26-adjacent to air) the distance to the nearest muscle voxel.
Thickness of the skin-to-muscle layer at that voxel = distance - 1 mm (voxel centres), minus the local skin
thickness is NOT removed: the value is skin-inner-surface... see note in output. Sites are binned by level
along a muscle-centroid centreline and by body-frame sector (anterior, medial, posterior, lateral).

usage: sio_thickness.py LABEL_DIR OUT_CSV
"""
import sys, csv, pathlib
import numpy as np
sys.path.insert(0, str(pathlib.Path(__file__).parent))
import tiff16

D = pathlib.Path(sys.argv[1])
OUT = sys.argv[2]
Z0, Z1 = 1280, 1900
ARMS = {
    "right": dict(skin=7009, tissue=7008, muscle=7010, hum=6546, rad=6566, ul=6567, hand=6570,
                  xs=slice(0, 300), medial=+1),
    "left": dict(skin=7006, tissue=7005, muscle=7007, hum=6547, rad=6568, ul=6569, hand=6571,
                 xs=slice(273, 573), medial=-1),
}
W = 40  # truncation of the distance transform, mm


def edt_trunc(mask):
    """Squared EDT to the True voxels, exact up to W voxels, separable min-plus (Saito-Toriwaki)."""
    big = np.float32(1e9)
    g = np.where(mask, np.float32(0), big)
    for ax in range(3):
        out = g.copy()
        n = g.shape[ax]
        for k in range(1, W + 1):
            if k >= n:
                break
            sl_a = [slice(None)] * 3
            sl_b = [slice(None)] * 3
            sl_a[ax] = slice(k, None)
            sl_b[ax] = slice(0, n - k)
            # neighbour at -k
            np.minimum(out[tuple(sl_a)], g[tuple(sl_b)] + k * k, out=out[tuple(sl_a)])
            np.minimum(out[tuple(sl_b)], g[tuple(sl_a)] + k * k, out=out[tuple(sl_b)])
        g = out
    return g


rows = []
for arm, p in ARMS.items():
    vol = np.stack([tiff16.read(D / f"labels{z}.tif")[:, p["xs"]] for z in range(Z0, Z1)])  # (z, y, x)
    skin = vol == p["skin"]
    tis = vol == p["tissue"]
    mus = vol == p["muscle"]
    air = vol == 0
    # landmarks (first/last slice holding each bone label)
    def zr(lab):
        zz = np.nonzero((vol == lab).any(axis=(1, 2)))[0]
        return (int(zz[0]) + Z0, int(zz[-1]) + Z0) if len(zz) else (None, None)
    hum, rad, ul, hand = zr(p["hum"]), zr(p["rad"]), zr(p["ul"]), zr(p["hand"])
    z_sh, z_el, z_wr = hum[0], rad[0], rad[1]
    # centreline: centroid of the arm (skin|tissue|muscle) per slice
    arm_m = skin | tis | mus
    cents = {}
    for i in range(vol.shape[0]):
        ys, xs = np.nonzero(arm_m[i])
        if len(xs) > 50:
            cents[i + Z0] = np.array([i + Z0, ys.mean(), xs.mean()], float)
    zs = sorted(cents)
    # arc length along the centreline
    pts = np.array([cents[z] for z in zs])
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
    s_of = dict(zip(zs, seg))
    # distances
    d2 = edt_trunc(mus)
    # outer skin voxels: skin with an air 6-neighbour
    nb_air = np.zeros_like(air)
    for ax in range(3):
        for sh in (1, -1):
            nb_air |= np.roll(air, sh, axis=ax)
    outer = skin & nb_air
    # exclude voxels touching non-arm labels (trunk contact) within 2 voxels
    other = ~(arm_m | air)
    near_other = other.copy()
    for _ in range(2):
        grow = near_other.copy()
        for ax in range(3):
            for sh in (1, -1):
                grow |= np.roll(near_other, sh, axis=ax)
        near_other = grow
    sel = outer & ~near_other
    zi, yi, xi = np.nonzero(sel)
    d2s = edt_trunc(tis | mus)
    dist = np.sqrt(d2[zi, yi, xi])          # outer skin face to muscle face (mm)
    dskin = np.sqrt(d2s[zi, yi, xi])        # outer skin face to inner skin face (mm)
    ok = (dist < W) & (dskin < 6)
    zi, yi, xi, dist, dskin = zi[ok], yi[ok], xi[ok], dist[ok], dskin[ok]
    zabs = zi + Z0
    # level: arc length at the voxel's slice, relative to landmarks (per-slice centreline is adequate
    # for the near-vertical upper arm; the forearm is oblique, so its level uses arc length too)
    s = np.array([s_of.get(z, np.nan) for z in zabs])
    s_sh, s_el, s_wr = s_of.get(z_sh, s_of[zs[0]]), s_of[z_el], s_of[z_wr]
    # sector: direction from centreline to voxel in the slice plane, body frame (+y anterior)
    cy = np.array([cents[z][1] if z in cents else np.nan for z in zabs])
    cx = np.array([cents[z][2] if z in cents else np.nan for z in zabs])
    vy, vx = yi - cy, (xi - cx) * p["medial"]
    ang = np.degrees(np.arctan2(vx, vy))  # 0 = anterior, +90 = medial, 180 = posterior, -90 = lateral
    sector = np.select([np.abs(ang) <= 45, (ang > 45) & (ang < 135), np.abs(ang) >= 135],
                       ["anterior", "medial", "posterior"], "lateral")
    for segname, a, b in (("upper arm", s_sh, s_el), ("forearm", s_el, s_wr)):
        frac = (s - a) / (b - a)
        for lev, lo, hi in (("proximal third", 0.0, 1 / 3), ("middle third", 1 / 3, 2 / 3), ("distal third", 2 / 3, 1.0)):
            for sec in ("anterior", "medial", "posterior", "lateral", "all"):
                m = (frac >= lo) & (frac < hi) & np.isfinite(frac)
                if sec != "all":
                    m &= sector == sec
                for layer, v in (("skin+subcutaneous", dist[m]), ("skin", dskin[m]), ("subcutaneous", dist[m] - dskin[m])):
                    if len(v) < 20:
                        rows.append(dict(arm=arm, segment=segname, level=lev, sector=sec, layer=layer, n_vox=len(v),
                                         median="", p25="", p75="", mean=""))
                        continue
                    rows.append(dict(arm=arm, segment=segname, level=lev, sector=sec, layer=layer, n_vox=len(v),
                                     median=round(float(np.median(v)), 1),
                                     p25=round(float(np.percentile(v, 25)), 1),
                                     p75=round(float(np.percentile(v, 75)), 1),
                                     mean=round(float(v.mean()), 1)))
    print(arm, "humerus", hum, "radius", rad, "ulna", ul, "hand", hand,
          "arc shoulder-elbow %.0f mm, elbow-wrist %.0f mm" % (s_el - s_sh, s_wr - s_el), "outer skin voxels", len(dist))
with open(OUT, "w", newline="") as fh:
    w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
    w.writeheader()
    w.writerows(rows)
