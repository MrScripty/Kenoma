"""Soft-tissue round ST1 (reports/soft-tissue-st1.md): the filler's constants re-derived, and the nine
elbow bodies' shared areas in the atlas pose.

Standard library only. Run from the repository root:

    python3 -I tools/research/st1/st1_checks.py           # checks; exit 1 on a mismatch
    python3 -I tools/research/st1/st1_checks.py --pairs   # also the nine bodies' shared areas (slow)

Section A re-derives the two constants of R14i section 5.1 that R25a section 3.1 takes over (k_t
2e6 Pa/m, tau_max 300 Pa) from the inputs R14i read, so that ST1 does not take them on trust:
- k_t: each estimate as a shear modulus over a layer thickness, or a lumped stiffness over an area,
  then their geometric mean;
- tau_max: each human or rat route as a force over an assumed area (an upper bound), the geometric
  centre of each route's range, then their geometric mean;
- the saturation slip and the force at saturation over an interface.
Section B gives R14e's bursa friction values against the synovial-wall measurements, and what they do
at the one measured elbow-tendon pressure. Section C (with --pairs) runs R22b's neighbour rule
(tools/research/r22b/r22b_geometry.py: 1 mm voxels, each empty voxel within 2 mm given to the nearest
label) on the nine bodies' atlas files and the three bones, for the area of each pair's shared face.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
sys.path.insert(0, os.path.join(HERE, "..", "r22b"))
from arith import check, note, summary  # noqa: E402

print("-- A. k_t (R14i 5.1)")
# iatridis2003 (abstract): rat subcutis E 2.75 kPa at equilibrium, G = E/3, over a 0.3 mm layer.
iatridis = 2.75e3 / 3 / 0.3e-3
check("iatridis2003: G = E/3 over 0.3 mm, Pa/m", iatridis, "3.1e6")
# osamura2007 (abstract): human SSCT G 2.7 kPa over the unverified 0.48 mm.
osamura = 2.7e3 / 0.48e-3
check("osamura2007: 2.7 kPa / 0.48 mm, Pa/m", osamura, "5.6e6")
# bernabei2016 (full): 239.8 mN/mm rat pathway, maximally active, over 50-150 mm2 (assumed).
bern_hi, bern_lo = 0.2398e3 / 50e-6, 0.2398e3 / 150e-6
check("bernabei2016 over 150 mm2, Pa/m", bern_lo, "1.6e6")
check("bernabei2016 over 50 mm2, Pa/m", bern_hi, "4.8e6")
# MRE slip (R14i 3.3): clear slip at 30-90 Hz fits k_t at most about 2-3e6; 2e6 taken.
mre = 2e6
gm = (iatridis * osamura * bern_lo * mre) ** 0.25
check("geometric mean of the four (low ends of the ranges), Pa/m", gm, "2.7e6")
note("R14i lowers 2.7e6 to 2e6 because osamura2007 (dense SSCT, elderly cadavers) and bernabei2016")
note("(active) are upper bounds for passive loose tissue; 2e6 lies inside 5e5-1e7. The code had R13c's 1e6.")
gm_mid = (iatridis * osamura * math.sqrt(bern_lo * bern_hi) * math.sqrt(2e6 * 3e6)) ** 0.25
check("the same with each range's geometric centre, Pa/m", gm_mid, "3.3e6")
upper_free = (iatridis * mre) ** 0.5
check("geometric mean of the two that are not upper bounds (iatridis, MRE), Pa/m", upper_free, "2.5e6")

print("-- A. tau_max (R14i 3.2, 5.1)")
tian = (5 / 150e-4, 5 / 50e-4)          # tian2012 (abstract): < 5 N over 50-150 cm2
diong = (0.14 / 30e-4, 0.14 / 10e-4)    # diong2019 (full): 0.034 N x 4 lever over 10-30 cm2
rat = (0.01 * 0.51 / 0.077 / 150e-6, 0.01 * 0.51 / 0.077 / 50e-6)  # bernabei2016 passive 1 %
for label, (lo, hi), plo, phi in (("tian2012", tian, "333", "1000"), ("diong2019 central", diong, "47", "140"),
                                  ("bernabei2016 passive", rat, "442", "1325")):
    check(f"{label}: low, Pa", lo, plo, tol=1)
    check(f"{label}: high, Pa", hi, phi, tol=1)
centres = [math.sqrt(lo * hi) for lo, hi in (tian, diong, rat)]
tau_gm = math.prod(centres) ** (1 / 3)
check("geometric mean of the three routes' centres, Pa", tau_gm, "329", tol=1)
note("each route is an upper bound (a force at most X spread over an assumed area); 300 Pa sits at")
note("their geometric centre, inside R14i's 30-1000 Pa. Kept.")
check("saturation slip tau_max / k_t, mm", 300 / 2e6 * 1e3, "0.15")
check("1 - tanh(3): traction within this of tau_max past 3 delta*, %", 100 * (1 - math.tanh(3)), "0.5")
check("force at 300 Pa over R14i's assumed 40 cm2, N", 300 * 40e-4, "1.2")

print("-- B. bursae (R14e 3, 6)")
# gangi2024 (partial): human knee synovium on glass 0.042 +/- 0.024 (5 men, 29 y);
# uchiyama2008 (partial): canine tendon in pulley 0.016 +/- 0.005; R14e's judged composite 0.03.
check("geometric mean of 0.016 and 0.042", math.sqrt(0.016 * 0.042), "0.026")
# rausch2020press (abstract): 23.3 kPa under the biceps tendon at 60 deg pronation, 90 deg flexion.
for mu, printed in ((0.016, "0.37"), (0.042, "0.98"), (0.1, "2.3")):
    check(f"shear at 23.3 kPa with mu {mu}, kPa", mu * 23.3, printed)
note("over about 1 cm2 (assumed) the friction force is under 0.1 N at mu <= 0.042: the default is")
note("frictionless (S T0, R14e section 6); mu 0.03 (0.01-0.1, judged) is the sensitivity.")

print("-- D. T-I1: the filler's share of the subfascial section over the shaft (levels 0.36-0.82)")
# R25b section 5.3 (M2, nine MULTIS cadaver arms, CT, best estimate): 0.048 over the shaft, SD about
# 0.02, per donor 0.024-0.091. The volume's filler share of its fascia envelope at R14f's levels
# (models/arm/volume/volume-report.md, the section table: z 1220, 1183, 1150, 1117, 1100 mm =
# 0.36, 0.50, 0.63, 0.75, 0.82 of the humerus), bundles left out as the CT's muscle window leaves
# them; and the atlas's void in the convex hull of its sections (R14f section 1.2, same levels).
measured, sd = 0.048, 0.02
volume = [4.05 / 82.7, 2.08 / 61.5, 2.96 / 47.8, 2.04 / 37.2, 1.90 / 30.6]
atlas = [7.4 / 41.4, 7.2 / 48.3, 5.7 / 47.3, 3.7 / 37.6, 3.9 / 32.2]
v, a = sum(volume) / len(volume), sum(atlas) / len(atlas)
check("the volume's filler share, mean of the five levels", v, "0.052")
check("its distance from the nine donors' 0.048, SD", (v - measured) / sd, "0.2")
check("the atlas's void share in the hull, mean of the five levels", a, "0.13")
check("its distance from 0.048, SD", (a - measured) / sd, "4.3")
note("the hull bridges concavities, so the atlas's share is an upper bound of its void")

if "--pairs" in sys.argv[1:]:
    import atlas_obj  # noqa: E402
    import r22b_geometry as g  # noqa: E402

    print("-- C. the nine bodies' shared areas in the atlas pose (R22b's rule)")
    nine = {"FJ1478": "biceps long", "FJ1512": "biceps short", "FJ1486": "brachialis",
            "FJ1487": "brachioradialis", "FJ1474": "pronator teres", "FJ1490": "ECRL",
            "FJ1479": "triceps long", "FJ1477": "triceps lateral", "FJ1480": "triceps medial"}
    labelled = []
    for fid, nm in g.BONES.items():
        V, F = atlas_obj.load(fid)
        V, F = g.weld(V, F)
        labelled.append((nm, g.voxelise(V, F)))
    mus = []
    for fid, nm in nine.items():
        r = g.surface(fid)
        mus.append((r["volume"], nm, r["vox"]))
    for _, nm, vox in sorted(mus, key=lambda t: t[0]):
        labelled.append((nm, vox))
    pair, _ = g.neighbours(labelled)
    names = set(nine.values())
    rows = sorted(((a, b, v / 100.0) for (a, b), v in pair.items() if v >= 50 and (a in names or b in names)),
                  key=lambda t: -t[2])
    print("pair | shared area cm2")
    for a, b, v in rows:
        print(f"{a} | {b} | {v:.1f}")
summary()
