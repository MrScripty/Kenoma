"""R14k section 1: shape census of the BodyParts3D 4.0 muscle surfaces, and the report's sums from it.

Cleaned from the round's scratch `r14k/atlas_shape.py`; the census algorithm is unchanged and its
output is byte-identical to the archived census.csv and census_current.csv.

Needs numpy: run it with the repository's pinned environment (numpy 2.4.6; recipe and package list
in tools/oracles/README.md), not the system python:

    .tools/opensim-env/bin/python -I tools/research/r14/r14k_atlas_census.py            # about 15 s
    .tools/opensim-env/bin/python -I tools/research/r14/r14k_atlas_census.py --csv FJ1504 ...

Per surface (committed OBJ, sha256-checked against the manifest): vertices welded at 1e-4 mm;
voxelised at 1 mm by ray parity along z; volume (signed tetrahedra) and voxel volume; 8 mm cells
touched (cubes aligned at the atlas origin); principal length; 2 mm slices square to the principal
axis, thickness = 4 sqrt(lambda_min) of each slice's in-plane covariance, over the "belly" (slices of
at least a quarter of the largest section): median, 10th percentile, share under 8 and 16 mm;
2V/A; mesh quality (share of triangles with smallest angle under 10 deg, 99th percentile and
longest edge).

Without arguments it prints the census table of section 1 for the 35 atlas surfaces plus the nine
existing bodies, then checks the report's derived numbers (summary items 2-4, section 1 readings,
section 6's cells per build round, section 2's manifest statement) against it, with the measured
volumes of holzbaur2007vol Table 2 as printed in the report. Expected: every check "ok".
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import atlas_obj  # noqa: E402
from arith import check, note, summary  # noqa: E402

H = 1.0  # voxel size, mm


def load(path):
    v, f = [], []
    with open(path) as fh:
        for line in fh:
            if line.startswith('v '):
                v.append([float(x) for x in line.split()[1:4]])
            elif line.startswith('f '):
                f.append([int(t.split('/')[0]) - 1 for t in line.split()[1:4]])
    v = np.array(v); f = np.array(f)
    # weld
    key = np.round(v / 1e-4).astype(np.int64)
    _, inv = np.unique(key, axis=0, return_inverse=True)
    inv = inv.ravel()
    vw = np.zeros((inv.max() + 1, 3)); vw[inv] = v
    return vw, inv[f]


def quality(v, f):
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    e = np.stack([np.linalg.norm(b - c, axis=1), np.linalg.norm(c - a, axis=1), np.linalg.norm(a - b, axis=1)], 1)
    s = e.sum(1) / 2
    area = np.sqrt(np.clip(s * (s - e[:, 0]) * (s - e[:, 1]) * (s - e[:, 2]), 0, None))
    # smallest angle opposite shortest edge
    emin = e.min(1); emax = e.max(1)
    others = e.sum(1) - emin - emax
    cosA = np.clip((emax**2 + others**2 - emin**2) / (2 * emax * others + 1e-30), -1, 1)
    ang = np.degrees(np.arccos(cosA))
    vol = np.einsum('ij,ij->i', a, np.cross(b, c)).sum() / 6.0
    return area.sum(), abs(vol), (ang < 10).mean(), np.percentile(e, 99), e.max()


def voxelise(v, f):
    lo = np.floor(v.min(0) / H) * H - H; hi = np.ceil(v.max(0) / H) * H + H
    nx, ny = int(round((hi[0] - lo[0]) / H)), int(round((hi[1] - lo[1]) / H))
    hits = {}
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    for i in range(len(f)):
        P = np.array([a[i], b[i], c[i]])
        x0, y0 = P[:, 0].min(), P[:, 1].min(); x1, y1 = P[:, 0].max(), P[:, 1].max()
        ix = np.arange(int(np.ceil((x0 - lo[0]) / H - 0.5)), int(np.floor((x1 - lo[0]) / H - 0.5)) + 1)
        iy = np.arange(int(np.ceil((y0 - lo[1]) / H - 0.5)), int(np.floor((y1 - lo[1]) / H - 0.5)) + 1)
        if len(ix) == 0 or len(iy) == 0:
            continue
        X, Y = np.meshgrid(lo[0] + (ix + 0.5) * H, lo[1] + (iy + 0.5) * H, indexing='ij')
        d = (P[1, 1] - P[2, 1]) * (P[0, 0] - P[2, 0]) + (P[2, 0] - P[1, 0]) * (P[0, 1] - P[2, 1])
        if abs(d) < 1e-12:
            continue
        l1 = ((P[1, 1] - P[2, 1]) * (X - P[2, 0]) + (P[2, 0] - P[1, 0]) * (Y - P[2, 1])) / d
        l2 = ((P[2, 1] - P[0, 1]) * (X - P[2, 0]) + (P[0, 0] - P[2, 0]) * (Y - P[2, 1])) / d
        l3 = 1 - l1 - l2
        m = (l1 >= 0) & (l2 >= 0) & (l3 >= 0)
        if not m.any():
            continue
        Z = l1 * P[0, 2] + l2 * P[1, 2] + l3 * P[2, 2]
        II, JJ = np.meshgrid(ix, iy, indexing='ij')
        for p, q, z in zip(II[m], JJ[m], Z[m]):
            hits.setdefault((p, q), []).append(z)
    pts = []
    for (p, q), zs in hits.items():
        zs = np.sort(np.array(zs))
        # drop near-duplicate hits on shared edges
        keep = np.concatenate([[True], np.diff(zs) > 1e-6]); zs = zs[keep]
        if len(zs) % 2:
            zs = zs[:-1]
        for z0, z1 in zip(zs[0::2], zs[1::2]):
            k0 = int(np.ceil((z0 - lo[2]) / H - 0.5)); k1 = int(np.floor((z1 - lo[2]) / H - 0.5))
            if k1 >= k0:
                ks = np.arange(k0, k1 + 1)
                pts.append(np.stack([np.full(len(ks), p), np.full(len(ks), q), ks], 1))
    ijk = np.concatenate(pts) if pts else np.zeros((0, 3), int)
    return lo + (ijk + 0.5) * H


def census(path):
    v, f = load(path)
    area, vol, sliver, e99, emax = quality(v, f)
    X = voxelise(v, f)
    vvox = len(X) * H**3
    cells8 = len(np.unique(np.floor(X / 8.0).astype(int), axis=0))
    c = X.mean(0); Y = X - c
    w, U = np.linalg.eigh(np.cov(Y.T))
    ax = U[:, 2]
    s = Y @ ax
    L = s.max() - s.min()
    edges = np.arange(s.min(), s.max() + 2.0, 2.0)
    idx = np.digitize(s, edges)
    areas, thick, width = [], [], []
    for k in np.unique(idx):
        Q = Y[idx == k]
        if len(Q) < 6:
            continue
        a = len(Q) * H**3 / 2.0
        Q2 = Q - np.outer(Q @ ax, ax); Q2 -= Q2.mean(0)
        ww = np.linalg.eigvalsh(np.cov(Q2.T))
        ww = np.sort(ww)[-2:]
        areas.append(a); thick.append(4 * np.sqrt(max(ww[0], 0))); width.append(4 * np.sqrt(ww[1]))
    areas = np.array(areas); thick = np.array(thick); width = np.array(width)
    belly = areas >= 0.25 * areas.max()
    tb = thick[belly]
    return dict(volume_cm3=vol / 1000, voxel_volume_cm3=vvox / 1000, area_cm2=area / 100, cells8=cells8,
                length_mm=L, max_section_mm2=areas.max(), belly_len_mm=2.0 * belly.sum(),
                thick_med_mm=np.median(tb), thick_p10_mm=np.percentile(tb, 10),
                width_med_mm=np.median(width[belly]),
                frac_belly_lt8=(tb < 8).mean(), frac_belly_lt16=(tb < 16).mean(),
                tri=len(f), sliver10=sliver, edge99_mm=e99, edge_max_mm=emax)



# The 35 atlas surfaces of the 36 muscles (latissimus has none), report order.
NEW = {"FJ1468": "deltoid clavicular", "FJ1467": "deltoid acromial", "FJ1513": "deltoid spinal",
       "FJ1506": "supraspinatus", "FJ1500": "infraspinatus", "FJ1508": "teres minor",
       "FJ1504": "subscapularis", "FJ1507": "teres major", "FJ1447": "pectoralis clavicular",
       "FJ1464": "pectoralis sternocostal", "FJ1446": "pectoralis abdominal", "FJ1488": "coracobrachialis",
       "FJ1516": "pronator teres ulnar", "FJ1503": "pronator quadratus", "FJ1505": "supinator",
       "FJ1485": "anconeus", "FJ1489": "ECRB", "FJ1472": "ECU", "FJ1517": "ECU ulnar", "FJ1496": "FCR",
       "FJ1473": "FCU humeral", "FJ1518": "FCU ulnar", "FJ1502": "palmaris longus", "FJ1475": "FDS",
       "FJ1499": "FDS radial", "FJ1497": "FDP", "FJ1498": "FPL", "FJ1492": "ED", "FJ1491": "EDM",
       "FJ1493": "EI", "FJ1495": "EPL", "FJ1494": "EPB", "FJ1484": "APL"}
# The nine bodies already built: biceps both heads, brachialis, triceps three heads, pronator teres
# (humeral), ECRL, brachioradialis.
NINE = ["FJ1478", "FJ1512", "FJ1486", "FJ1479", "FJ1477", "FJ1480", "FJ1474", "FJ1490", "FJ1487"]
ROUNDS = {"B1": ["FJ1489", "FJ1505", "FJ1485", "FJ1516"],
          "B2": ["FJ1496", "FJ1502", "FJ1473", "FJ1518", "FJ1475", "FJ1499", "FJ1488"],
          "B3": ["FJ1506", "FJ1500", "FJ1508", "FJ1504", "FJ1507"],
          "B4": ["FJ1468", "FJ1467", "FJ1513", "FJ1447", "FJ1464", "FJ1446"],
          "B6": ["FJ1497", "FJ1498", "FJ1503", "FJ1492", "FJ1491", "FJ1493", "FJ1495", "FJ1494",
                 "FJ1484", "FJ1472", "FJ1517"]}
PRINTED_ROUNDS = {"B1": ("382", "12"), "B2": ("1382", "44"), "B3": ("1305", "42"), "B4": ("3194", "102"),
                  "B6": ("1533", "49")}


def table(fids):
    rows = {}
    first = True
    for fid in fids:
        r = census(atlas_obj.path(fid))
        rows[fid] = r
        if first:
            print("file," + ",".join(r))
            first = False
        print(fid + "," + ",".join(f"{x:.3f}" if isinstance(x, float) else str(x) for x in r.values()), flush=True)
    return rows


def checks(R):
    print("-- summary 2: atlas volumes against holzbaur2007vol (mean, SD as printed)")
    v = {f: float(R[f]["volume_cm3"]) for f in R}
    check("subscapularis / 164.5", v["FJ1504"] / 164.5, "0.28")
    check("FPL / 17.1", v["FJ1498"] / 17.1, "0.32")
    pt = v["FJ1516"] + v["FJ1474"]
    check("pronator teres both heads, cm3", pt, "17.1", tol=0.051)
    check("pronator teres in SD from 38.4 (17.2)", (pt - 38.4) / 17.2, "-1.24")
    check("FDP in SD from 91.6 (39.3)", (v["FJ1497"] - 91.6) / 39.3, "-0.96")
    pec = v["FJ1447"] + v["FJ1464"] + v["FJ1446"]
    check("pectoralis major three parts, cm3", pec, "469")
    check("pectoralis / 290", pec / 290, "1.6")
    check("FCU both heads, cm3", v["FJ1473"] + v["FJ1518"], "46.4")
    print("-- summary 3: thin bodies (35 atlas surfaces)")
    n16 = [NEW[f] for f in NEW if R[f]["frac_belly_lt16"] == 1.0]
    n8 = [NEW[f] for f in NEW if R[f]["frac_belly_lt8"] > 0.5]
    check("surfaces thinner than 16 mm over the whole belly", len(n16), "23")
    note(", ".join(n16))
    check("surfaces thinner than 8 mm over more than half the belly", len(n8), "15")
    note(", ".join(n8))
    tv = {f: 20 * R[f]["volume_cm3"] / R[f]["area_cm2"] for f in ("FJ1504", "FJ1503", "FJ1505", "FJ1446")}
    check("2V/A of the thin sheets, min, mm", min(tv.values()), "3.3")
    check("2V/A of the thin sheets, max, mm", max(tv.values()), "4.9")
    print("-- summary 4 and section 6: 8 mm cells")
    nine = sum(R[f]["cells8"] for f in NINE)
    new = sum(R[f]["cells8"] for f in NEW)
    check("nine existing bodies, cells", nine, "3119")
    check("35 atlas surfaces, cells", new, "7796")
    for k, fids in ROUNDS.items():
        c = sum(R[f]["cells8"] for f in fids)
        check(f"round {k}, cells", c, PRINTED_ROUNDS[k][0])
        check(f"round {k}, % of today's", 100 * c / nine, PRINTED_ROUNDS[k][1])
    check("full arm / today, latissimus 700", (nine + new + 700) / nine, "3.7")
    check("full arm / today, latissimus 1500", (nine + new + 1500) / nine, "4.0")
    check("full arm cells, latissimus 1000", nine + new + 1000, "11900", tol=50)
    check("full arm / today, latissimus 1000", (nine + new + 1000) / nine, "3.8")
    th = [R[f]["thick_med_mm"] for f in NINE[:6]]
    check("existing six upper-arm bodies' belly thickness, min, mm", min(th), "15.6")
    check("existing six upper-arm bodies' belly thickness, max, mm", max(th), "27.1")
    check("existing pronator teres FJ1474 belly thickness, mm", R["FJ1474"]["thick_med_mm"], "7.5")
    check("existing ECRL FJ1490 belly thickness, mm", R["FJ1490"]["thick_med_mm"], "11.1")
    sl = [R[f]["sliver10"] for f in NEW]
    check("slivers among the 35, min", min(sl), "0.25")
    note("the table prints the supinator's 0.2447 as 0.25")
    check("slivers among the 35, max", max(sl), "0.57")
    check("longest edge among the 35, mm", max(R[f]["edge_max_mm"] for f in NEW), "70", tol=0.5)


def manifest_bones():
    print("-- section 2: which trunk bones the local release 4.0 copy holds (manifest)")
    names = sorted(e["concept_name"] for e in atlas_obj.manifest().values()
                   if any(k in e["concept_name"].lower()
                          for k in ("vertebra", "rib", "sacrum", "pelvi", "hip bone", "ilium")))
    print("   " + "; ".join(names))
    lumbar = [n for n in names if "lumbar" in n.lower() or "sacrum" in n.lower() or "hip" in n.lower()]
    check("lumbar vertebrae, sacrum or pelvis in the local copy", len(lumbar), "0")
    check("vertebrae (C3-C7 and T1-T12)", sum("vertebra" in n.lower() for n in names), "17")
    check("right ribs", sum("rib" in n.lower() for n in names), "12")


def main():
    if len(sys.argv) > 2 and sys.argv[1] == "--csv":
        table(sys.argv[2:])
        return
    R = table(list(NEW) + NINE)
    checks(R)
    manifest_bones()
    print("-- section 4: latissimus and FCU arithmetic")
    check("latissimus 262 cm3 / 26.6 cm, cm2", 262.3 / 26.6, "9.9")
    check("gerling2013 170 g at 1.112 g/cm3, cm3", 170 / 1.112, "153")
    check("over holzbaur's 262.3 cm3", 170 / 1.112 / 262.3, "0.58")
    check("gerling2013 PCSA 5.6 cm2 x 50.8 N/cm2, N", 5.6 * 50.8, "284")
    check("FCU force cut by Ruggiero's 7.0 cm fibre, %", 100 * (1 - 5.1 / 7.0), "27")
    check("atlas FCU over Holzbaur's force", 461.9 / 128.9, "3.6")
    check("atlas ECU over Holzbaur's force", 205.9 / 93.2, "2.2")
    summary()


if __name__ == "__main__":
    main()
