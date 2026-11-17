#!/usr/bin/env python3
"""Scapular rhythm, glenohumeral ball-joint check and glenohumeral-centre path from the Kolz 2021 data.

Report R14m, section 3.2 (also summary item 5, the test row "Scapula at rest, ISB" of section 5 and the
CSV rows "scapular upward rotation per degree ..." and "glenohumeral joint as a ball joint" of section 6).
Cleaned from the scratch scripts kolz1lib.py, kolz2.py, kolz4.py, kolz6.py, kolz7.py and kolz8.py of
round R14 (local/scratch-archive-2026-11-17/r14-1329/tools/), ported from numpy to the standard library.
The per-subject summaries of the static trial and the age-group slopes were printed by inline commands
in the round; they are written out here.

Input: the directory written by r14m_kolz_fetch.py (Zenodo 4289456, CC BY 4.0), one folder per subject.

    python3 -I tools/research/r14/r14m_kolz_fetch.py local/research-data/kolz2021
    python3 -I tools/research/r14/r14m_kolz_rhythm.py local/research-data/kolz2021

Frames and angles (as in the round):
- Each `*_biplane.csv` row gives the pose (position, quaternion w x y z) of the bone's anatomical frame in
  the biplane laboratory frame. Rows with a missing value are skipped; humerus and scapula are paired by frame.
- Ball joint: one point fixed in the humerus and one in the scapula that coincide in every frame
  (R a + p = Q b + q), least squares over the scapular-plane abduction (SA) trial. Its RMS residual, and
  |a|, the distance of the fitted centre from the humeral frame's origin.
- Lab axes as identified from the data: +y up, +z forward, -x lateral. The thorax frame T has columns
  X = +z (lab), Y = +y, Z = -x; the lab frame stands in for the thorax (no torso markers in the data set).
- Humeral elevation: angle between the humeral Y axis and lab vertical. Glenohumeral elevation: angle
  between the humeral and scapular Y axes. Scapula: ISB Y-X'-Z'' angles of T^T Q: protraction = Y angle,
  upward rotation = -X angle, tilt = Z angle (negative anterior).
- SA trials are cut at the frame of greatest humeral elevation (raising phase only).
- Bins: each subject's angle interpolated at 10 deg steps of humeral elevation (frames sorted by elevation),
  mean and population SD (ddof 0, as np.std) across the subjects that reach the bin.
- Slopes: per-subject linear fit of upward rotation (and glenohumeral elevation) against humeral elevation
  over a window, mean and SD (ddof 1) across subjects.
- Pooled fits: upward rotation minus each subject's value at 20 deg, against elevation - 20, degree 1-3,
  over the subjects whose trial starts below 22 deg.
- Glenohumeral centre path: the humeral frame origin in T, change from the value at 20 deg.

Expected output (report values in brackets; two do not reproduce, marked MISMATCH):
    ball joint RMS 0.37 to 1.10 mm per subject (0.37-1.10); |a| 0.4 to 6.1 mm (0-6 mm)
    bins 20..160 by 20: n 14 20 20 20 20 20 20 9; upward -8.3 +/- 7.5 ... 45.5 +/- 5.5 (table of 3.2)
    slope 30-150: 0.378 SD 0.053 range 0.282-0.463; under 35 0.362 +/- 0.045; over 45 0.393 +/- 0.057
    GH slope 0.624 SD 0.057, ratio 1.65; 20-60: 0.383; pooled RMS 3.31 for degree 1, 2, 3
    upward + GH falls short of humeral elevation by 0.2 to 2.1 deg over 20-160 (largest at 80)
            (report: "within 1 deg in every bin": MISMATCH, within 2.1 deg)
    end to end, subject means: -8.1 -> 46.8 over 16.2 -> 160.6 deg = 0.380 deg/deg
            (report: "-8 -> 42 over 14 -> 160 (0.34)": MISMATCH, 0.38; the bins give (45.5 + 8.3)/140 = 0.384)
    static: elevation 14.2 +/- 6.5, GH 17.2 +/- 7.8, protraction 37.9 +/- 11.3, upward -6.3 +/- 9.5,
            tilt -10.4 +/- 7.4 (over 45 -13.3, under 35 -7.5)
    centre path from 20 deg, n 18: 7.8 +/- 2.9 at 30, 29.6 +/- 7.8 at 60, 47.3 +/- 10.5 at 90,
            63.4 +/- 14.0 at 120, 80.0 +/- 20.7 at 150 (n 16); at 90: up 38.5, Z -20.6 (medial), forward -11.9
            (report 8 +/- 3, 30 +/- 7, 48 +/- 10, 64 +/- 14, 80 +/- 21; 39 up, 21 medial, 12 back. The scratch
            kolz8.py interpolated in time order, which np.interp does not define for non-monotone input;
            here the frames are sorted by elevation, as for the bins. Differences at most 0.4 mm.)
"""
import csv
import glob
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from r14m_lib import (col, dot, interp, lstsq, matmul, matvec, mean, norm, polyfit, polyval,  # noqa: E402
                      quat_to_matrix, std, sub, transpose)

T = [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]  # columns: +z, +y, -x of the lab
UP = [0.0, 1.0, 0.0]


def poses(path):
    out = {}
    with open(path, newline="") as fh:
        for r in csv.DictReader(fh):
            try:
                v = [float(r[k]) for k in ("pos_x", "pos_y", "pos_z", "quat_w", "quat_x", "quat_y", "quat_z")]
            except (ValueError, KeyError):
                continue
            if any(math.isnan(x) for x in v):
                continue
            out[int(r["frame"])] = (v[:3], quat_to_matrix(*v[3:]))
    return out


def trial(sd, act):
    fh = glob.glob(os.path.join(sd, f"*_{act}_*humerus_biplane.csv"))[0]
    fs = glob.glob(os.path.join(sd, f"*_{act}_*scapula_biplane.csv"))[0]
    ph, ps = poses(fh), poses(fs)
    return [(f, ph[f], ps[f]) for f in sorted(set(ph) & set(ps))]


def yxz(M):
    b = math.asin(max(-1.0, min(1.0, -M[1][2])))
    a = math.atan2(M[0][2], M[2][2])
    c = math.atan2(M[1][0], M[1][1])
    return math.degrees(a), math.degrees(b), math.degrees(c)


def angles(frames, cut):
    rec = []
    Tt = transpose(T)
    for f, (p, R), (q, Q) in frames:
        ht = math.degrees(math.acos(max(-1.0, min(1.0, dot(col(R, 1), UP)))))
        gh = math.degrees(math.acos(max(-1.0, min(1.0, dot(col(R, 1), col(Q, 1))))))
        a, b, c = yxz(matmul(Tt, Q))
        rec.append(dict(ht=ht, gh=gh, prot=a, up=-b, tilt=c, ghc=matvec(Tt, p)))
    if cut:
        i = max(range(len(rec)), key=lambda k: rec[k]["ht"])
        rec = rec[: i + 1]
    return rec


def ball_joint(frames):
    rows, rhs = [], []
    for f, (p, R), (q, Q) in frames:
        for i in range(3):
            rows.append(R[i] + [-x for x in Q[i]])
            rhs.append(q[i] - p[i])
    x = lstsq(rows, rhs)
    r = [dot(row, x) - y for row, y in zip(rows, rhs)]
    return math.sqrt(mean([e * e for e in r])), norm(x[:3])


def sorted_series(rec, key):
    o = sorted(range(len(rec)), key=lambda k: rec[k]["ht"])
    return [rec[k]["ht"] for k in o], [rec[k][key] for k in o]


def main():
    D = sys.argv[1]
    subs = sorted(glob.glob(os.path.join(D, "*_R")))
    names = [os.path.basename(s) for s in subs]
    SA, ST = {}, {}
    print("Ball joint over the SA trial: subject, RMS residual (mm), |fitted centre - humeral origin| (mm)")
    rms_all, off_all = [], []
    for sd, s in zip(subs, names):
        fr = trial(sd, "SA")
        rms, off = ball_joint(fr)
        rms_all.append(rms)
        off_all.append(off)
        print(f"  {s} {rms:.2f} {off:.1f}")
        SA[s] = angles(fr, cut=True)
        ST[s] = angles(trial(sd, "Static"), cut=False)
    print(f"  range RMS {min(rms_all):.2f}-{max(rms_all):.2f} mm; |a| {min(off_all):.1f}-{max(off_all):.1f} mm")

    # Bins of humeral elevation
    print("\nHT  n  upward(mean SD)  protraction  tilt  GH  (upward+GH)")
    worst = 0.0
    for b in range(10, 171, 10):
        vals = {k: [] for k in ("up", "prot", "tilt", "gh")}
        for s in names:
            h, _ = sorted_series(SA[s], "up")
            if not h[0] <= b <= h[-1]:
                continue
            for k in vals:
                hh, v = sorted_series(SA[s], k)
                vals[k].append(interp(b, hh, v))
        n = len(vals["up"])
        tot = mean([u + g for u, g in zip(vals["up"], vals["gh"])])
        worst = max(worst, abs(tot - b))
        print(f"{b:3d} {n:2d}  " + "  ".join(f"{mean(vals[k]):6.1f} {std(vals[k]):4.1f}" for k in ("up", "prot", "tilt", "gh"))
              + f"  {tot:6.1f}")
    print(f"largest |upward + GH - HT| over the bins: {worst:.1f} deg")

    # Slopes per subject
    for lo, hi in ((30, 150), (60, 150), (20, 60)):
        sl = {}
        for s in names:
            r = [x for x in SA[s] if lo <= x["ht"] <= hi]
            if len(r) < 10:
                continue
            h = [x["ht"] for x in r]
            sl[s] = (polyfit(h, [x["up"] for x in r], 1)[0], polyfit(h, [x["gh"] for x in r], 1)[0])
        u = [v[0] for v in sl.values()]
        g = [v[1] for v in sl.values()]
        print(f"HT {lo}-{hi}: n {len(u)} upward slope {mean(u):.3f} SD {std(u, 1):.3f} (range {min(u):.3f}-{max(u):.3f}); "
              f"GH slope {mean(g):.3f} SD {std(g, 1):.3f}; GH/upward {mean(g) / mean(u):.2f}")
        if (lo, hi) == (30, 150):
            for grp, tag in (("under 35", "U35"), ("over 45", "O45")):
                v = [sl[s][0] for s in sl if s.startswith(tag)]
                print(f"   {grp}: {mean(v):.3f} +/- {std(v, 1):.3f} (n {len(v)})")

    # Pooled polynomial fits from each subject's value at 20 deg
    H, U = [], []
    for s in names:
        h, u = sorted_series(SA[s], "up")
        if h[0] > 22:
            continue
        u0 = interp(20, h, u)
        for hh, uu in zip(h, u):
            if hh >= 20:
                H.append(hh - 20)
                U.append(uu - u0)
    for deg in (1, 2, 3):
        c = polyfit(H, U, deg, x_scale=100.0)
        rms = math.sqrt(mean([(y - polyval(c, x)) ** 2 for x, y in zip(H, U)]))
        print(f"pooled degree {deg}: linear term {c[-2]:.4f}, RMS {rms:.2f} deg")

    # End to end: mean start and end of the raising phase
    st_h = mean([SA[s][0]["ht"] for s in names])
    en_h = mean([SA[s][-1]["ht"] for s in names])
    st_u = mean([SA[s][0]["up"] for s in names])
    en_u = mean([SA[s][-1]["up"] for s in names])
    print(f"end to end (subject means): upward {st_u:.1f} -> {en_u:.1f} over {st_h:.1f} -> {en_h:.1f} deg: "
          f"{(en_u - st_u) / (en_h - st_h):.3f} deg/deg")

    # Static trial: per-subject means over frames, then mean and SD (ddof 1) across subjects
    print("\nStatic (arm at the side, elbow 90 deg), n", len(names))
    for k, lab in (("ht", "humeral elevation"), ("gh", "glenohumeral"), ("prot", "protraction"),
                   ("up", "upward rotation"), ("tilt", "tilt")):
        v = [mean([x[k] for x in ST[s]]) for s in names]
        print(f"  {lab}: {mean(v):.1f} +/- {std(v, 1):.1f}")
    for tag in ("O45", "U35"):
        v = [mean([x["tilt"] for x in ST[s]]) for s in names if s.startswith(tag)]
        print(f"  tilt {tag}: {mean(v):.1f}")

    # Glenohumeral centre path (thorax-as-lab: X forward, Y up, Z = -x lab)
    print("\nGlenohumeral centre from 20 deg: HT, n, mean d forward, up, Z; mean |d| and SD (ddof 1)")
    for b in (30, 60, 90, 120, 150):
        ds = []
        for s in names:
            r = SA[s]
            o = sorted(range(len(r)), key=lambda k: r[k]["ht"])
            h = [r[k]["ht"] for k in o]
            c = [r[k]["ghc"] for k in o]
            if h[0] > 22 or h[-1] < b:
                continue
            c0 = [interp(20, h, [x[k] for x in c]) for k in range(3)]
            cb = [interp(b, h, [x[k] for x in c]) for k in range(3)]
            ds.append(sub(cb, c0))
        m = [mean([d[k] for d in ds]) for k in range(3)]
        L = [norm(d) for d in ds]
        print(f"  {b:3d} {len(ds):2d} {m[0]:6.1f} {m[1]:6.1f} {m[2]:6.1f}   {mean(L):5.1f} +/- {std(L, 1):4.1f}")


if __name__ == "__main__":
    main()
