"""R27a: every number the report computes, against its printed value. Exit 1 on a mismatch.

Run (standard library only): python3 -I tools/research/r27a/r27a_checks.py

Reads the committed tables in tools/research/r27a/out/:
- openarm2_circumferences.csv (openarm_circ.py, from OpenArm 2.0's demographics, CC BY 4.0);
- akagi2011_fig3.csv (akagi2011_fig3.py, digitised from akagi2011 Fig. 3).
The other inputs are printed values typed in below with their source and table.
"""
import csv
import math
import os
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")
FAIL = []


def check(label, computed, printed, tol):
    ok = abs(computed - printed) <= tol
    print(f"{'ok ' if ok else 'BAD'} {label}: computed {computed:.4g}, printed {printed:.4g} (tol {tol})")
    if not ok:
        FAIL.append(label)


def read(name):
    with open(os.path.join(OUT, name), newline="", encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def section_a_openarm():
    print("\n== A. OpenArm 2.0 tape circumferences, full extension -> 90 deg (openarm_simtk)")
    rows = read("openarm2_circumferences.csv")
    young = [r for r in rows if int(r["age_y"]) < 40]
    check("A1 subjects in the young group", len(young), 10, 0)
    check("A1 men in the young group", sum(r["sex"] == "M" for r in young), 6, 0)
    for label, ext, flx, grp, printed in (
        ("mid upper arm", "mid_upper_arm_circ_ext_cm", "mid_upper_arm_circ_90_cm", young,
         dict(mean=1.86, sd=0.95, lo=0.4, hi=3.2, pmean=6.6, psd=3.0, ext=27.33, extsd=3.18)),
        ("elbow", "elbow_circ_ext_cm", "elbow_circ_90_cm", young,
         dict(mean=2.80, sd=0.73, lo=1.8, hi=3.9, pmean=11.0, psd=3.2, ext=25.68, extsd=2.33)),
    ):
        d = [float(r[flx]) - float(r[ext]) for r in grp]
        p = [100 * (float(r[flx]) / float(r[ext]) - 1) for r in grp]
        e = [float(r[ext]) for r in grp]
        check(f"A2 {label}: extended circumference mean (cm)", st.mean(e), printed["ext"], 0.005)
        check(f"A2 {label}: extended circumference SD (cm)", st.stdev(e), printed["extsd"], 0.005)
        check(f"A2 {label}: change mean (cm)", st.mean(d), printed["mean"], 0.005)
        check(f"A2 {label}: change SD (cm)", st.stdev(d), printed["sd"], 0.005)
        check(f"A2 {label}: change min (cm)", min(d), printed["lo"], 0.005)
        check(f"A2 {label}: change max (cm)", max(d), printed["hi"], 0.005)
        check(f"A2 {label}: change mean (%)", st.mean(p), printed["pmean"], 0.05)
        check(f"A2 {label}: change SD (%)", st.stdev(p), printed["psd"], 0.05)
    # every young subject's mid-arm girth rises with flexion
    check("A3 young subjects whose mid-arm girth rises", sum(float(r["mid_upper_arm_circ_90_cm"]) > float(r["mid_upper_arm_circ_ext_cm"]) for r in young), 10, 0)
    # the change against MVC (does a stronger arm swell more?): Pearson r
    mvc = [float(r["mvc_n"]) for r in young]
    d = [float(r["mid_upper_arm_circ_90_cm"]) - float(r["mid_upper_arm_circ_ext_cm"]) for r in young]
    check("A4 r(mid-arm change, MVC)", pearson(mvc, d), 0.68, 0.005)
    # the 85-year-old woman, alone
    old = [r for r in rows if int(r["age_y"]) >= 40][0]
    check("A5 subject 11 mid-arm change (cm)", float(old["mid_upper_arm_circ_90_cm"]) - float(old["mid_upper_arm_circ_ext_cm"]), 1.7, 0.005)


def pearson(x, y):
    mx, my = st.mean(x), st.mean(y)
    sxy = sum((a - mx) * (b - my) for a, b in zip(x, y))
    return sxy / math.sqrt(sum((a - mx) ** 2 for a in x) * sum((b - my) ** 2 for b in y))


def section_b_akagi():
    print("\n== B. akagi2011 Fig. 3, elbow-flexor group, rest -> 30 % MVC (digitised)")
    rows = read("akagi2011_fig3.csv")
    by = {}
    for r in rows:
        by.setdefault(r["quantity"], []).append((int(r["site_cm_distal_of_60pct"]), float(r["rest"]), float(r["mvc30"])))
    t = by["thickness_cm"]
    w = by["width_cm"]
    a = by["csa_cm2"]
    dt = [m - r for _, r, m in t]
    pt = [100 * (m / r - 1) for _, r, m in t]
    dw = [m - r for _, r, m in w]
    pw = [100 * (m / r - 1) for _, r, m in w]
    pa = [100 * (m / r - 1) for _, r, m in a]
    check("B1 thickness change, smallest (cm)", min(dt), 1.02, 0.005)
    check("B1 thickness change, largest (cm)", max(dt), 1.36, 0.005)
    check("B1 thickness change, smallest (%)", min(pt), 33.6, 0.05)
    check("B1 thickness change, largest (%)", max(pt), 41.4, 0.05)
    check("B2 width change, smallest magnitude (cm)", max(dw), -0.60, 0.005)
    check("B2 width change, largest magnitude (cm)", min(dw), -1.37, 0.005)
    check("B2 width change, smallest magnitude (%)", max(pw), -8.6, 0.05)
    check("B2 width change, largest magnitude (%)", min(pw), -20.7, 0.05)
    check("B3 CSA change at 0-3 cm, smallest (%)", min(pa[:4]), 6.8, 0.05)
    check("B3 CSA change at 0-3 cm, largest (%)", max(pa[:4]), 9.5, 0.05)
    check("B3 CSA change at 5 cm (%)", pa[5], 0.8, 0.05)
    # agreement with R14b's by-eye reading of the same figure (r14b section 1 table)
    r14b_rest = (3.00, 3.00, 3.15, 3.28, 3.38, 3.45)
    r14b_mvc = (4.03, 4.22, 4.40, 4.63, 4.73, 4.77)
    dev = max(max(abs(r - e) for (_, r, _), e in zip(t, r14b_rest)), max(abs(m - e) for (_, _, m), e in zip(t, r14b_mvc)))
    check("B4 largest gap to R14b's by-eye thickness (cm)", dev, 0.044, 0.005)
    # rest thickness against width: the section's aspect ratio (thickness / width) at the reference site
    check("B5 aspect at 0 cm, rest", t[0][1] / w[0][1], 0.433, 0.0005)
    check("B5 aspect at 0 cm, 30 % MVC", t[0][2] / w[0][2], 0.634, 0.0005)
    # a half-ellipse perimeter of the group outline, rest -> MVC, as a
    # first estimate of the anterior surface arc change at the reference site (derived)
    arc_r = half_ellipse_arc(w[0][1] / 2, t[0][1])
    arc_m = half_ellipse_arc(w[0][2] / 2, t[0][2])
    check("B6 half-ellipse outline arc at 0 cm, rest (cm)", arc_r, 10.26, 0.005)
    check("B6 half-ellipse outline arc at 0 cm, 30 % MVC (cm)", arc_m, 11.41, 0.005)
    check("B6 arc change (cm)", arc_m - arc_r, 1.15, 0.005)


def half_ellipse_arc(a, b):
    """Half the perimeter of an ellipse with semi-axes a and b (Ramanujan's second form)."""
    h = ((a - b) / (a + b)) ** 2
    return 0.5 * math.pi * (a + b) * (1 + 3 * h / (10 + math.sqrt(4 - 3 * h)))


def section_c_wang():
    print("\n== C. wang2016sms Table 5: kappa = NT/LCS per trial; LCS at MVC ~ 1/kappa (derived)")
    # Table 5, rows by printed position label; two trials per subject 1-8.
    k = {
        "0": [(64.32, 14.30, 223.78, 35.10, 9.74, 18.70, 21.95, 33.96), (61.56, 24.91, 281.04, 14.84, 11.39, 7.18, 19.55, 17.33)],
        "30": [(27.55, 15.49, 31.10, 24.36, 16.53, 21.05, 15.62, 8.96), (34.95, 29.83, 31.03, 51.95, 18.12, 11.50, 16.76, 13.97)],
        "45": [(27.19, 29.98, 39.44, 15.42, 11.96, 7.29, 11.58, 11.94), (28.92, 33.84, 86.80, 21.50, 14.04, 7.47, 9.39, 14.21)],
        "60": [(24.17, 45.09, 67.00, 27.22, 9.05, 5.21, 9.65, 11.63), (21.77, 29.98, 13.07, 21.88, 10.18, 12.87, 8.32, 9.66)],
        "90": [(7.96, 28.52, 7.95, 27.26, 8.33, 7.18, 8.05, 9.69), (8.90, 16.83, 6.44, 25.50, 9.62, 9.93, 10.65, 12.78)],
    }
    printed = {  # median over subjects of the mean of the two trials' 100/kappa, and the range
        "0": (4.8, 0.4, 9.6), "30": (5.3, 3.0, 9.2), "45": (6.6, 1.8, 13.6),
        "60": (7.0, 2.8, 13.5), "90": (11.1, 3.8, 14.1),
    }
    for pos, (t1, t2) in k.items():
        lcs = [0.5 * (100 / a + 100 / b) for a, b in zip(t1, t2)]
        med, lo, hi = printed[pos]
        check(f"C1 position {pos}: median LCS at MVC (%)", st.median(lcs), med, 0.05)
        check(f"C1 position {pos}: min (%)", min(lcs), lo, 0.05)
        check(f"C1 position {pos}: max (%)", max(lcs), hi, 0.05)
    circ = (27.5, 28.0, 29.2, 33.0, 30.0, 28.0, 29.0, 29.5)  # Table 4, relaxed, extended
    check("C2 relaxed extended circumference, mean (cm)", st.mean(circ), 29.275, 0.0005)
    check("C2 at position 90, median 11.05 % of 29.275 cm (cm)", 0.1105 * st.mean(circ), 3.23, 0.005)


def section_d_klepser():
    print("\n== D. klepser2020 (printed only) and the R25a fat-shear argument")
    # Klepser & Morlock 2020: -1.3 to +2.8 cm, mean deviation 3.61 %. On a 30 cm arm:
    check("D1 3.61 % of a 30 cm upper-arm girth (cm)", 0.0361 * 30, 1.08, 0.005)


def section_e_volume():
    print("\n== E. Blood-volume scale against T-A4 (lead: schnizer1979, abstract)")
    # 3 ml per 100 ml forearm tissue after 30 s handgrip at 60 % MVC; T-A4 judged window 0.5 %
    check("E1 ratio of the measured forearm swelling to T-A4's window", 3.0 / 0.5, 6.0, 1e-9)


def section_f_obropta():
    print("\n== F. obropta2015 Table 4.1: biceps circumference relaxed and flexed, subjects A-F")
    relaxed = (31, 29, 22.5, 29, 28, 29)
    flexed = (34, 32, 24, 30.4, 28, 30)
    d = [f - r for f, r in zip(flexed, relaxed)]
    p = [100 * (f / r - 1) for f, r in zip(flexed, relaxed)]
    check("F1 flexed - relaxed, mean (cm)", st.mean(d), 1.65, 0.005)
    check("F1 flexed - relaxed, SD (cm)", st.stdev(d), 1.17, 0.005)
    check("F1 flexed - relaxed, min (cm)", min(d), 0.0, 0.005)
    check("F1 flexed - relaxed, max (cm)", max(d), 3.0, 0.005)
    check("F1 flexed / relaxed - 1, mean (%)", st.mean(p), 5.8, 0.05)
    print("\n== G. lakhani2021: direction of the largest modulus against the limb axis")
    check("G1 angle from the limb axis (deg), 180 - 110.3", 180 - 110.3, 69.7, 0.05)
    check("G1 khatyr2004 (abstract) vs lakhani2021 gap (deg)", (180 - 110.3) - 5.33, 64.4, 0.05)


def main():
    section_a_openarm()
    section_b_akagi()
    section_c_wang()
    section_d_klepser()
    section_e_volume()
    section_f_obropta()
    print()
    if FAIL:
        print(f"{len(FAIL)} mismatches: {FAIL}")
        sys.exit(1)
    print("all values agree")


if __name__ == "__main__":
    main()
