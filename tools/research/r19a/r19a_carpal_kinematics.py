#!/usr/bin/env python3
"""R19a: carpal kinematics from the Andreassen 2026 4DCT data (CC BY 4.0).

Report: docs/plans/accurate-arm-baseline/reports/r19a-carpal-kinematics.md, sections 2-4.

    python3 -I tools/research/r19a/r19a_carpal_kinematics.py local/research-data/andreassen2026 [--table]

DATA_DIR is the directory r19a_fetch.py filled; every file read is sha256-checked (r19a_inputs.py).
Prints each computed value beside the report's printed one (`ok` / `MISMATCH`, via tools/research/r14/arith.py)
and exits 1 on any mismatch. --table also prints the frame-by-frame angles (excluded frames starred).
The printed values are kept in r19a_expected_kinematics.py (the report's numbers).

Conventions (r19a_lib.py): the wrist angle is the capitate's attitude from the static CT pose, split into
FE (flexion +) and RUD (ulnar deviation +) on the radius coordinate system's x and y axes.

 A. frame axes from the static geometry (which RCS axis is ulnar, volar, distal);
 B. data quality: frames where two bones carry identical matrices, and distal-row frames more than 10 deg from
    the trial's median capitate-relative pose (the distal row is rigid within about 3 deg, akhbari2019);
 C. wrist range in each trial;
 D. pooled coupling fits: each bone's FE and RUD on wrist FE and RUD, one intercept per trial;
 E. per-participant fits and the radiocarpal / midcarpal split; flexion and extension sides; helical ratios;
 F. how far bones within a row move as one;
 G. finite helical axes between the trial's extreme wrist poses, and their distance from the capitate head;
 H. how fixed the wrist (capitate) axis is: incremental helical axes in the FE trials;
 I. centroid travel;
 J. radiocarpal proximity patches (radius vertices within 2.5 mm of the bone);
 K. the grip trials (participant 2) predicted from the pooled coupling of D.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402
import r19a_lib as L  # noqa: E402

try:
    from r19a_expected_kinematics import EXPECTED  # noqa: E402
except ImportError:
    EXPECTED = {}

TRIALS = [("1", "Unresisted"), ("1", "Resisted"), ("2", "Unresisted"), ("2", "Resisted"),
          ("3", "Unresisted"), ("3", "Resisted")]
MOTION_TRIALS = [t for t in TRIALS if t[0] != "2"]
TRACKED = ["Capitate", "Trapezoid", "Trapezium", "Scaphoid", "Lunate"]
EMIT = "--emit" in sys.argv
_emitted = []


def chk(label, value, nd):
    """Compare with the frozen value; with --emit, collect the value printed to nd decimals instead."""
    s = f"{value:.{nd}f}"
    if s in ("-0", "-0.0", "-0.00", "-0.000"):
        s = s[1:]
    if EMIT:
        _emitted.append((label, s))
        print(f"         {label}: {s}")
        return
    if label not in EXPECTED:
        arith.note(f"NO FROZEN VALUE for {label}: {s}")
        arith._failed.append(label)
        arith._count[0] += 1
        return
    arith.check(label, value, EXPECTED[label])


note = arith.note


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not args:
        print("no data directory given: reading the committed copy, models/ct/andreassen2026/")
    data = L.data_dir_from(args)
    table = "--table" in sys.argv

    # ---------------------------------------------------------------- A. axes
    note("A. radius coordinate system, read from the static geometry (centroids, mm, RCS)")
    geo = {}
    for p in "123":
        geo[p] = {b: L.load_stl(data, p, b) for b in L.CARPALS + ["Radius", "Ulna"]}
        geo[p]["_cen"] = {b: L.centroid_volume(*geo[p][b])[1] for b in L.CARPALS + ["Radius", "Ulna"]}
        cen = geo[p]["_cen"]
        chk(f"P{p} ulna centroid x (ulnar = +x)", cen["Ulna"][0], 1)
        chk(f"P{p} pisiform centroid y (volar = +y)", cen["Pisiform"][1], 1)
        chk(f"P{p} capitate centroid z (distal = +z)", cen["Capitate"][2], 1)

    # ---------------------------------------------------------------- B. load, clean
    trials, excluded = {}, {}
    for p, m in TRIALS:
        T = L.load_trial(data, p, m)
        for b in T:
            T[b] = [(t, L.orthonormalise(R), x) for t, R, x in T[b]]
        n = len(T["Capitate"])
        bad = {b: set() for b in T}
        names = [b for b in T if b != "Radius"]
        for k in range(n):
            for i, a in enumerate(names):
                for b in names[i + 1:]:
                    if all(abs(T[a][k][1][r][c] - T[b][k][1][r][c]) < 1e-9 for r in range(3) for c in range(3)):
                        bad[a].add(k)
                        bad[b].add(k)
        for b in ("Trapezoid", "Trapezium"):
            rel = [L.rotvec(L.matmul(L.transpose(T["Capitate"][k][1]), T[b][k][1])) for k in range(n)]
            ok = [k for k in range(n) if k not in bad[b]]
            med = [sorted(rel[k][i] for k in ok)[len(ok) // 2] for i in range(3)]
            for k in ok:
                if L.norm(L.sub(rel[k], med)) > 10.0:
                    bad[b].add(k)
        trials[(p, m)] = T
        excluded[(p, m)] = bad
        for b in TRACKED:
            if bad.get(b):
                note(f"B. P{p} {m}: {b} frames excluded {sorted(k + 1 for k in bad[b])}")
    chk("B. bone-frames excluded", sum(len(excluded[t][b]) for t in excluded for b in excluded[t]), 0)

    def wrist(p, m, k):
        return L.angles(trials[(p, m)]["Capitate"][k][1])

    def ang(p, m, b, k):
        if b == "Row":
            a1, a2 = L.angles(trials[(p, m)]["Lunate"][k][1]), L.angles(trials[(p, m)]["Scaphoid"][k][1])
            return tuple(0.5 * (x + y) for x, y in zip(a1, a2))
        return L.angles(trials[(p, m)][b][k][1])

    def good(p, m, b):
        bs = ("Lunate", "Scaphoid") if b == "Row" else (b,)
        return [k for k in range(15) if all(k not in excluded[(p, m)].get(x, ()) for x in bs)]

    # ---------------------------------------------------------------- C. ranges
    note("C. wrist (capitate) angles from the static pose, per trial: FE (flexion +), RUD (ulnar +), degrees")
    for p, m in TRIALS:
        W = [wrist(p, m, k) for k in range(15)]
        for lab, v in (("FE min", min(w[0] for w in W)), ("FE max", max(w[0] for w in W)),
                       ("RUD min", min(w[1] for w in W)), ("RUD max", max(w[1] for w in W))):
            chk(f"C. P{p} {m} wrist {lab}", v, 1)
        if table:
            for k in range(15):
                row = " ".join(f"{b[:5]:5s} {ang(p, m, b, k)[0]:6.1f} {ang(p, m, b, k)[1]:6.1f}"
                               + ("*" if k in excluded[(p, m)].get(b, ()) else " ") for b in TRACKED)
                print(f"   P{p} {m[:5]} {k + 1:2d} {row}")

    # ---------------------------------------------------------------- D. pooled coupling fits
    note("D. pooled fits over the four motion trials, one intercept per trial:")
    note("   bone angle = c_trial + a * wrist FE + b * wrist RUD; a, b in degrees per degree (SE)")
    coup = {}
    for bone in ("Lunate", "Scaphoid", "Row", "Trapezoid", "Trapezium"):
        for comp, cname in ((0, "FE"), (1, "RUD")):
            rows, y = [], []
            for j, (p, m) in enumerate(MOTION_TRIALS):
                for k in good(p, m, bone):
                    w = wrist(p, m, k)
                    rows.append([1.0 if i == j else 0.0 for i in range(4)] + [w[0], w[1]])
                    y.append(ang(p, m, bone, k)[comp])
            c, rms, se = L.fit(rows, y)
            coup[(bone, comp)] = c
            note(f"   {bone:9s} {cname:3s}: a {c[4]:+.3f} ({se[4]:.3f})  b {c[5]:+.3f} ({se[5]:.3f})  "
                 f"intercepts {', '.join(f'{x:+.1f}' for x in c[:4])}  RMS {rms:.2f}  n {len(y)}")
            chk(f"D. {bone} {cname} per wrist FE", c[4], 2)
            chk(f"D. {bone} {cname} per wrist RUD", c[5], 2)
            chk(f"D. {bone} {cname} residual RMS (deg)", rms, 1)
            if bone in ("Lunate", "Scaphoid", "Row"):
                chk(f"D. {bone} {cname} SE of the main coefficient", se[4] if comp == 0 else se[5], 3)
                chk(f"D. {bone} {cname} largest |intercept| (deg)", max(abs(x) for x in c[:4]), 1)

    # ---------------------------------------------------------------- E. per participant, split
    note("E. per-participant fits (its two trials, one intercept each): bone angle on wrist FE and RUD")
    per = {}
    for p in ("1", "3"):
        for bone in ("Lunate", "Scaphoid", "Row"):
            for comp, cname in ((0, "FE"), (1, "RUD")):
                rows, y = [], []
                for j, m in enumerate(("Unresisted", "Resisted")):
                    for k in good(p, m, bone):
                        w = wrist(p, m, k)
                        rows.append([1.0 if j == 0 else 0.0, 1.0 if j == 1 else 0.0, w[0], w[1]])
                        y.append(ang(p, m, bone, k)[comp])
                c, rms, se = L.fit(rows, y)
                per[(p, bone, comp)] = c
                chk(f"E. P{p} {bone} {cname} per wrist FE", c[2], 2)
                chk(f"E. P{p} {bone} {cname} per wrist RUD", c[3], 2)
                chk(f"E. P{p} {bone} {cname} SE of the two coefficients (larger)", max(se[2], se[3]), 2)
        for m in ("Unresisted", "Resisted"):
            W = [wrist(p, m, k) for k in range(15)]
            fe, ru = [w[0] for w in W], [w[1] for w in W]
            mf, mr = L.mean(fe), L.mean(ru)
            r = sum((a - mf) * (b - mr) for a, b in zip(fe, ru)) / math.sqrt(
                sum((a - mf) ** 2 for a in fe) * sum((b - mr) ** 2 for b in ru))
            chk(f"E. P{p} {m} correlation of wrist FE with RUD along the path", r, 2)
    note("   midcarpal share = 1 - (proximal-row bone's rotation per unit wrist rotation about the same axis)")
    for bone in ("Lunate", "Scaphoid", "Row"):
        chk(f"E. midcarpal share of FE, pooled, {bone} (%)", 100 * (1 - coup[(bone, 0)][4]), 0)
        chk(f"E. midcarpal share of RUD, pooled, {bone} (%)", 100 * (1 - coup[(bone, 1)][5]), 0)
        chk(f"E. midcarpal share of FE, P3 alone, {bone} (%)", 100 * (1 - per[("3", bone, 0)][2]), 0)
        chk(f"E. midcarpal share of RUD, P1 alone, {bone} (%)", 100 * (1 - per[("1", bone, 1)][3]), 0)
    note("   P3: flexion side and extension side (hinge at the static pose), after removing the pooled RUD effect")
    note("   (P3's wrist FE and RUD are collinear along its path, so RUD cannot be a second predictor here)")
    for bone in ("Lunate", "Scaphoid", "Row"):
        rows, y = [], []
        for j, m in enumerate(("Unresisted", "Resisted")):
            for k in good("3", m, bone):
                fe, ru = wrist("3", m, k)[:2]
                rows.append([1.0 if j == 0 else 0.0, 1.0 if j == 1 else 0.0, min(fe, 0.0), max(fe, 0.0)])
                y.append(ang("3", m, bone, k)[0] - coup[(bone, 0)][5] * ru)
        c, rms, se = L.fit(rows, y)
        chk(f"E. P3 {bone} FE per wrist FE, extension side", c[2], 2)
        chk(f"E. P3 {bone} FE per wrist FE, flexion side", c[3], 2)
        chk(f"E. P3 {bone} FE per wrist FE, flexion side SE", se[3], 2)
    note("   helical-angle ratios between the extreme wrist poses of each trial (rainbow2012 style)")
    for p, m in MOTION_TRIALS:
        comp = 0 if p == "3" else 1
        W = [wrist(p, m, k)[comp] for k in range(15)]
        k1, k2 = W.index(min(W)), W.index(max(W))
        Tc = trials[(p, m)]["Capitate"]
        cap = L.angle_of(L.matmul(Tc[k2][1], L.transpose(Tc[k1][1])))
        for b in ("Scaphoid", "Lunate"):
            Tb = trials[(p, m)][b]
            chk(f"E. P{p} {m} {b} helical angle / capitate's, extreme to extreme (%)",
                100 * L.angle_of(L.matmul(Tb[k2][1], L.transpose(Tb[k1][1]))) / cap, 0)

    # ---------------------------------------------------------------- F. rows as one
    note("F. within-row motion: change of relative orientation between two bones over each trial (deg)")
    for a, b in (("Trapezoid", "Capitate"), ("Trapezium", "Capitate"), ("Scaphoid", "Lunate")):
        dev = []
        worst = 0.0
        for p, m in TRIALS:
            ks = [k for k in good(p, m, a) if k in good(p, m, b)]
            rel = [L.matmul(L.transpose(trials[(p, m)][b][k][1]), trials[(p, m)][a][k][1]) for k in ks]
            med = min(rel, key=lambda r: sum(L.angle_of(L.matmul(r, L.transpose(s))) for s in rel))
            d = [L.angle_of(L.matmul(r, L.transpose(med))) for r in rel]
            dev += d
            if p != "2":
                worst = max(worst, max(d))
        dev.sort()
        chk(f"F. {a} relative to {b}: RMS from the trial medoid, all trials (deg)",
            math.sqrt(L.mean([x * x for x in dev])), 1)
        chk(f"F. {a} relative to {b}: 90th percentile (deg)", dev[int(0.9 * (len(dev) - 1))], 1)
        chk(f"F. {a} relative to {b}: largest in a motion trial (deg)", worst, 1)

    # ---------------------------------------------------------------- G. helical axes between extremes
    note("G. finite helical axes between each motion trial's extreme wrist poses (on its main angle):")
    note("   angle (deg), axis (RCS unit vector), translation along axis (mm), distance from the capitate's proximal pole (mm)")
    for p, m in MOTION_TRIALS:
        comp = 0 if p == "3" else 1
        W = [wrist(p, m, k)[comp] for k in range(15)]
        k1, k2 = W.index(min(W)), W.index(max(W))
        V, F = geo[p]["Capitate"]
        pole = min(V, key=lambda v: v[2])
        Tc = trials[(p, m)]["Capitate"][k1]
        q = L.apply(Tc[1], Tc[2], pole)
        for b in ("Capitate", "Scaphoid", "Lunate"):
            T = trials[(p, m)][b]
            th, n, s, pt = L.helical(T[k1][1], T[k1][2], T[k2][1], T[k2][2])
            dvec = L.sub(q, pt)
            dist = L.norm(L.sub(dvec, L.scale(n, L.dot(dvec, n))))
            note(f"   P{p} {m[:5]} {b:9s} {th:5.1f}  [{n[0]:+.2f} {n[1]:+.2f} {n[2]:+.2f}]  {s:+5.2f} mm  {dist:5.1f} mm")
            chk(f"G. P{p} {m} {b} helical angle (deg)", th, 1)
            chk(f"G. P{p} {m} {b} axis distance from capitate pole (mm)", dist, 1)
            chk(f"G. P{p} {m} {b} translation along axis (mm)", s, 1)
            ref = [1, 0, 0] if p == "3" else [0, 1, 0]
            chk(f"G. P{p} {m} {b} axis angle from the RCS {'x' if p == '3' else 'y'} axis (deg)",
                math.degrees(math.acos(min(1.0, abs(L.dot(n, ref))))), 0)

    note("G2. midcarpal motion: capitate relative to the lunate, between the same poses")
    for p, m in MOTION_TRIALS:
        comp = 0 if p == "3" else 1
        W = [wrist(p, m, k)[comp] for k in range(15)]
        k1, k2 = W.index(min(W)), W.index(max(W))
        V = geo[p]["Capitate"][0]
        pole = min(V, key=lambda v: v[2])
        Tl, Tc = trials[(p, m)]["Lunate"], trials[(p, m)]["Capitate"]
        rel = []
        for k in (k1, k2):
            Rl, tl = Tl[k][1], Tl[k][2]
            RlT = L.transpose(Rl)
            rel.append((L.matmul(RlT, Tc[k][1]), L.matvec(RlT, L.sub(Tc[k][2], tl))))
        th, n, s, pt = L.helical(rel[0][0], rel[0][1], rel[1][0], rel[1][1])
        # express in RCS at pose k1 (lunate frame -> RCS)
        n_r = L.matvec(Tl[k1][1], n)
        pt_r = L.apply(Tl[k1][1], Tl[k1][2], pt)
        q = L.apply(Tc[k1][1], Tc[k1][2], pole)
        dvec = L.sub(q, pt_r)
        dist = L.norm(L.sub(dvec, L.scale(n_r, L.dot(dvec, n_r))))
        note(f"   P{p} {m[:5]} capitate/lunate {th:5.1f} deg  [{n_r[0]:+.2f} {n_r[1]:+.2f} {n_r[2]:+.2f}]  "
             f"{s:+5.2f} mm  {dist:5.1f} mm from the capitate pole")
        chk(f"G2. P{p} {m} capitate relative to lunate: helical angle (deg)", th, 1)
        chk(f"G2. P{p} {m} capitate relative to lunate: axis distance from capitate pole (mm)", dist, 1)
        chk(f"G2. P{p} {m} capitate relative to lunate: axis angle from the RCS x axis (deg)",
            math.degrees(math.acos(min(1.0, abs(n_r[0])))), 0)

    # ---------------------------------------------------------------- H. how fixed is the wrist axis
    note("H. capitate incremental helical axes in the FE trials (successive steps of at least 8 deg):")
    note("   crossing of each axis with the plane x = capitate centroid x, (y, z) in mm")
    for m in ("Unresisted", "Resisted"):
        T = trials[("3", m)]["Capitate"]
        xc = geo["3"]["_cen"]["Capitate"][0]
        pts, k0 = [], 0
        for k in range(1, 15):
            th, n, s, pt = L.helical(T[k0][1], T[k0][2], T[k][1], T[k][2])
            if th >= 8.0:
                lam = (xc - pt[0]) / n[0]
                pts.append((pt[1] + lam * n[1], pt[2] + lam * n[2]))
                k0 = k
        cy, cz = L.mean([a for a, b in pts]), L.mean([b for a, b in pts])
        r = sorted(math.dist((cy, cz), q) for q in pts)
        note(f"   P3 {m}: " + ", ".join(f"({a:.1f}, {b:.1f})" for a, b in pts))
        chk(f"H. P3 {m} number of incremental axes", len(pts), 0)
        chk(f"H. P3 {m} mean crossing y (mm)", cy, 1)
        chk(f"H. P3 {m} mean crossing z (mm)", cz, 1)
        chk(f"H. P3 {m} median distance of crossings from their mean (mm)", r[len(r) // 2], 1)
        chk(f"H. P3 {m} largest distance of a crossing from their mean (mm)", r[-1], 1)
        V = geo["3"]["Capitate"][0]
        chk(f"H. P3 capitate proximal pole z, static (mm)", min(v[2] for v in V), 1)

    # ---------------------------------------------------------------- I. translations
    note("I. centroid travel over each motion trial (largest distance between two frames, mm)")
    for p, m in MOTION_TRIALS:
        for b in ("Capitate", "Scaphoid", "Lunate"):
            c0 = geo[p]["_cen"][b]
            P = [L.apply(R, t, c0) for k, (tm, R, t) in enumerate(trials[(p, m)][b]) if k in good(p, m, b)]
            chk(f"I. P{p} {m} {b} centroid travel (mm)", max(math.dist(a, c) for a in P for c in P), 1)

    # ---------------------------------------------------------------- J. proximity patches
    note("J. radius proximity patches (radius vertices within 2.5 mm of the bone; bone to bone, no cartilage)")
    for p, m in MOTION_TRIALS:
        Vr, Fr = geo[p]["Radius"]
        war = L.vertex_areas(Vr, Fr)
        idx = [i for i, v in enumerate(Vr) if v[2] > -8.0]
        comp = 0 if p == "3" else 1
        W = [wrist(p, m, k)[comp] for k in range(15)]
        k1, k2 = W.index(min(W)), W.index(max(W))
        ends = ("extension", "flexion") if p == "3" else ("radial", "ulnar")
        for b in ("Scaphoid", "Lunate"):
            Vb = geo[p][b][0]
            area, cent, gaps = {}, {}, []
            for k in good(p, m, b):
                tm, R, t = trials[(p, m)][b][k]
                g = L.Grid([L.apply(R, t, v) for v in Vb], 2.5)
                a, cs, gmin = 0.0, [0.0, 0.0, 0.0], 99.0
                for i in idx:
                    d, _ = g.nearest(Vr[i], 2.5)
                    if d is not None:
                        a += war[i]
                        cs = L.add(cs, L.scale(list(Vr[i]), war[i]))
                        gmin = min(gmin, d)
                area[k] = a
                cent[k] = L.scale(cs, 1.0 / a)
                gaps.append(gmin)
            C = list(cent.values())
            mv = L.sub(cent[k2], cent[k1])
            chk(f"J. P{p} {m} radius-{b} patch area at the {ends[0]} extreme (mm^2)", area[k1], 0)
            chk(f"J. P{p} {m} radius-{b} patch area at the {ends[1]} extreme (mm^2)", area[k2], 0)
            chk(f"J. P{p} {m} radius-{b} patch-centre travel, any two frames (mm)",
                max(math.dist(a, c) for a in C for c in C), 1)
            for ax, nm in ((0, "x ulnar"), (1, "y volar"), (2, "z distal")):
                chk(f"J. P{p} {m} radius-{b} patch centre shift {ends[0]} to {ends[1]}, {nm} (mm)", mv[ax], 1)
            chk(f"J. P{p} {m} radius-{b} smallest gap (mm)", min(gaps), 2)

    # ---------------------------------------------------------------- K. grip trials predicted
    note("K. participant 2 (grip, wrist nearly still) predicted by the pooled coupling of D: with zero offset, and with the mean of D's four trial intercepts")
    for m in ("Unresisted", "Resisted"):
        k = 7
        w = wrist("2", m, k)
        chk(f"K. P2 {m} wrist FE (deg)", w[0], 1)
        chk(f"K. P2 {m} wrist RUD (deg)", w[1], 1)
        for bone in ("Lunate", "Scaphoid"):
            for comp, cname in ((0, "FE"), (1, "RUD")):
                c = coup[(bone, comp)]
                pred = c[4] * w[0] + c[5] * w[1]
                chk(f"K. P2 {m} {bone} {cname} measured (deg)", ang("2", m, bone, k)[comp], 1)
                chk(f"K. P2 {m} {bone} {cname} predicted, zero offset (deg)", pred, 1)
                chk(f"K. P2 {m} {bone} {cname} predicted, mean fitted offset (deg)", pred + L.mean(c[:4]), 1)

    if EMIT:
        with open(os.path.join(HERE, "r19a_expected_kinematics.py"), "w") as fh:
            fh.write('"""Values printed in reports/r19a-carpal-kinematics.md, frozen from r19a_carpal_kinematics.py --emit.\n\n'
                     'Each value is written to the precision the report uses; a rerun must agree to half a unit of the\n'
                     'last digit."""\nEXPECTED = {\n')
            for lab, s in _emitted:
                fh.write(f"    {lab!r}: {s!r},\n")
            fh.write("}\n")
        print(f"wrote {len(_emitted)} values")
        return
    arith.summary()


if __name__ == "__main__":
    main()
