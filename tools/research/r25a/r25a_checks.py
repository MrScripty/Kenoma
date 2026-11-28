"""R25a: every number the soft-tissue design report computes, against its printed value.

Usage (standard library only):
    python3 -I tools/research/r25a/r25a_checks.py [repository root]

Reads the committed tables reference/measurements/g_multi_arm_fat_thickness_open_data_r9b.csv
(MULTIS in vivo, `neumann2018`) and tools/research/r25a/out/r25a_mri_summary.csv (written by
mri_soft_tissue.py from MULTIS in vitro MRI). Prints computed against printed for each value and
exits 1 if any differs by more than its tolerance.

Sections (as in docs/plans/accurate-arm-baseline/reports/r25a-soft-tissue-design.md):
A. upstream values the design takes over from R14e, R14f, R14h and R14i, recomputed;
B. the composite young man's fat and skin (MULTIS subgroups);
C. the MRI donors against the MULTIS in vivo regression;
D. the design's own derived numbers (fat shear, interface share);
E. the solver-cost estimates for the 2 kg curl.
"""
import csv
import math
import os
import statistics
import sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")
FAILS = []


def check(label, computed, printed, tol):
    """tol: absolute if > 0, relative (fraction) if < 0."""
    err = abs(computed - printed)
    lim = tol if tol > 0 else abs(printed) * -tol
    ok = err <= lim
    print(f"{'ok  ' if ok else 'FAIL'} {label}: computed {computed:.6g}, printed {printed:g}")
    if not ok:
        FAILS.append(label)


# --- A. upstream values -------------------------------------------------------------------
# R14e 4.1: squeeze film F = 3 pi eta R^4 hdot / (2 h^3); R 10 mm, h 10 um, eta 0.01 Pa s, 1 mm/s
F = 3 * math.pi * 0.01 * 0.010 ** 4 * 1e-3 / (2 * (10e-6) ** 3)
check("R14e squeeze-film force, h 10 um (N)", F, 471, 0.5)
# R14e printed 18 N; the formula gives 17.45 (the report rounded up): corrected in R14e by R25b
check("R14e squeeze-film force, h 30 um (N)", F / 27, 17.45, 0.005)
check("R14e ambient pressure x area, R 10 mm (N)", 101325 * math.pi * 0.010 ** 2, 31, 1.0)
# R14f 3.3: the filler's moment bound
W = 0.5 * 1000 * 0.5 ** 2 * 1.5e-4
check("R14f filler stored energy (J)", W, 0.019, 0.0005)
check("R14f filler mean moment (mN m)", W / 1.57 * 1000, 12, 0.5)
# R14f 1.3: the mid-arm rings (hull 48.3 cm2, fascia 0.70, fat 5.5, skin 1.3 mm)
r0 = math.sqrt(48.3 / math.pi)
r1, r2, r3 = r0 + 0.07, r0 + 0.07 + 0.55, r0 + 0.07 + 0.55 + 0.13
check("R14f fat ring at mid-arm (cm2)", math.pi * (r2 ** 2 - r1 ** 2), 14.7, 0.05)
check("R14f skin ring at mid-arm (cm2)", math.pi * (r3 ** 2 - r2 ** 2), 3.8, 0.05)
# R14i 5.1-5.2: saturation slip and the interface force at tau_max over 40 cm2
check("R14i saturation slip tau_max/k_t (mm)", 300 / 2e6 * 1000, 0.15, 1e-9)
check("R14i biceps-brachialis force at tau_max 300 Pa (N)", 300 * 40e-4, 1.2, 1e-9)
check("R14i share of biceps 260 N (%)", 300 * 40e-4 / 260 * 100, 0.46, 0.005)
# R14h: skin
check("R14h fibre k1 = (E1 - E2)/4 (MPa)", (0.657 - 0.130) / 4, 0.13, 0.002)


def fibre_tangent(lam, k1, k2):
    """d sigma / d lambda of sigma = 2 lam^2 k1 E exp(k2 E^2), E = lam^2 - 1 (uniaxial, fibre)."""
    def sig(l):
        e = l * l - 1
        return 2 * l * l * k1 * e * math.exp(k2 * e * e)
    h = 1e-6
    return (sig(lam + h) - sig(lam - h)) / (2 * h)


# R14h 10.2 printed 78 and 1,560 MPa; this form gives 76 and 1,532 with k1 0.13 (corrected in R14h by R25b)
check("R14h fibre tangent at stretch 1.3 (MPa)", fibre_tangent(1.3, 0.13, 5.0), 76, 0.5)
check("R14h fibre tangent at stretch 1.4 (MPa)", fibre_tangent(1.4, 0.13, 5.0), 1532, 1.0)
check("R14h wrinkle wavelength, low (mm)", 2 * math.pi * 1.0 * (130 / (3 * 15)) ** (1 / 3), 9, 0.5)
check("R14h wrinkle wavelength, high (mm)", 2 * math.pi * 1.5 * (660 / (3 * 1.5)) ** (1 / 3), 50, 0.5)
check("R14h taut-skin moment bound (N m)", 0.66e6 * 1.2e-3 * 0.4 * 0.13 * 0.025, 1.0, 0.05)
check("R14h pre-strain along the axis (%)", 13.5 / 657 * 100, 2.05, 0.01)
check("R14h pre-strain across the axis (%)", 13.5 / 130 * 100, 10.4, 0.05)

# --- B. the composite young man ---------------------------------------------------------
rows = list(csv.DictReader(open(os.path.join(ROOT, "reference/measurements/g_multi_arm_fat_thickness_open_data_r9b.csv"))))


def site_mean(segment, quantity, group):
    v = [float(r["value"]) for r in rows if r["quantity"].startswith(quantity)
         and r["group"].startswith(segment + ",") and r["group"].endswith("; " + group)]
    assert len(v) == 12, (segment, quantity, group, len(v))
    return statistics.mean(v)


FAT = "subcutaneous fat thickness (uncompressed"
SKIN = "skin thickness (ultrasound"
YOUNG = "MULTIS in vivo men aged 18-35 with BMI 18.5-25"
MEN = "MULTIS in vivo men"
check("upper arm fat, young lean men, 12 sites (mm)", site_mean("upper arm", FAT, YOUNG), 5.46, 0.005)
check("forearm fat, young lean men, 12 sites (mm)", site_mean("forearm", FAT, YOUNG), 2.59, 0.005)
check("upper arm skin, men, 12 sites (mm)", site_mean("upper arm", SKIN, MEN), 1.41, 0.005)
check("forearm skin, men, 12 sites (mm)", site_mean("forearm", SKIN, MEN), 1.30, 0.005)

# --- C. the MRI donors against the MULTIS regression ------------------------------------
reg = {}
for r in rows:
    if r["quantity"].startswith("regression coefficient of segment-mean subcutaneous fat"):
        seg = "upper arm" if r["group"].startswith("upper arm") else "forearm"
        term = r["quantity"].split(": ")[1]
        reg[(seg, term)] = float(r["value"])


def predict(seg, age, female, bmi):
    return (reg[(seg, "intercept")] + reg[(seg, "per year of age")] * age
            + reg[(seg, "female (vs male)")] * female + reg[(seg, "per kg/m2 of BMI")] * bmi)


# the MULTIS in vitro cohort: 51.6 y mean, BMI 23 mean (schimmoeller2020); per-donor sex not on disk
check("regression, upper arm, man 51.6 y BMI 23 (mm)", predict("upper arm", 51.6, 0, 23), 4.45, 0.01)
check("regression, upper arm, woman 51.6 y BMI 23 (mm)", predict("upper arm", 51.6, 1, 23), 9.84, 0.01)
check("regression, forearm, man 51.6 y BMI 23 (mm)", predict("forearm", 51.6, 0, 23), 2.55, 0.01)
check("regression, forearm, woman 51.6 y BMI 23 (mm)", predict("forearm", 51.6, 1, 23), 4.27, 0.01)
check("regression, upper arm, the model's man 22 y BMI 21.7 (mm)", predict("upper arm", 22, 0, 21.7), 3.97, 0.01)
mri = {r["donor"]: r for r in csv.DictReader(open(os.path.join(ROOT, "tools/research/r25a/out/r25a_mri_summary.csv")))}
printed_mri = {"d005": (12.92, 0.494, 4.85, 0.257), "d006": (7.66, 0.233, 2.55, 0.105), "d007": (6.37, 0.267, 4.18, 0.277)}
for d, (ua, uas, fa, fas) in printed_mri.items():
    check(f"MRI {d} upper arm fat (mm)", float(mri[d]["upper_arm_fat_mean_mm"]), ua, 0.005)
    check(f"MRI {d} upper arm fat share", float(mri[d]["upper_arm_fat_share"]), uas, 0.0005)
    check(f"MRI {d} forearm fat (mm)", float(mri[d]["forearm_fat_mean_mm"]), fa, 0.005)
    check(f"MRI {d} forearm fat share", float(mri[d]["forearm_fat_share"]), fas, 0.0005)

# --- D. the design's own numbers --------------------------------------------------------
fat_ua = site_mean("upper arm", FAT, YOUNG)
check("fat shear strain if skin slid 79 mm on a bonded 5.46 mm fat layer", 79 / fat_ua, 14.5, 0.05)
check("fat shear stiffness per area mu/h, 0.42 kPa over 5.46 mm (Pa/m)", 420 / (fat_ua / 1000), 7.7e4, 0.05e4)
check("ratio of the loose-tissue k_t 2e6 Pa/m to the fat's mu/h", 2e6 / (420 / (fat_ua / 1000)), 26, 0.5)
check("skin membrane stiffness E1 h, 657 kPa x 1.41 mm (N/m)", 0.657e6 * 1.41e-3, 926, 1)
check("fat's equivalent membrane stiffness 3 mu h (N/m)", 3 * 420 * fat_ua / 1000, 6.9, 0.05)

# --- E. solver cost for the 2 kg curl ---------------------------------------------------
T0 = (15.0, 25.0)       # minutes, the default curl now (lead, 2026-11-28)
DOF0 = 9300             # free coordinates (r22b section 1)
BRICKS0 = 3399
SLEEVE, FOREARM_FASCIA = 736, 515   # membrane nodes (tissue round 18)
ITER_MEMBRANE = 11957 / 8043        # sleeve and septa against none (tissue round 18)
check("R18 iteration factor of the sleeve and septa", ITER_MEMBRANE, 1.49, 0.005)
# radii: mid-arm fascia r1 (A), forearm fascia about 3.3 cm (judged from the MRI sections of
# 33-46 cm2 at -40..-180 mm); layers outside: fat + skin
s_ua = (r1 + (fat_ua + site_mean("upper arm", SKIN, MEN)) / 10) / r1
r_fa = math.sqrt(36.0 / math.pi)
s_fa = (r_fa + (site_mean("forearm", FAT, YOUNG) + site_mean("forearm", SKIN, MEN)) / 10) / r_fa
skin_nodes = SLEEVE * s_ua + FOREARM_FASCIA * s_fa
check("skin membrane nodes over the solver's region", skin_nodes, 1440, 15)


def factor(dof_added, iters):
    n = (DOF0 + dof_added) / DOF0
    return n ** 1.0 * iters[0], n ** 1.5 * iters[1]


def minutes(f):
    return T0[0] * f[0], T0[1] * f[1]


cases = {
    # name: (added DOF, iteration factor range (judged), printed factors)
    "filler as per-pair S T1 interfaces": (0, (1.0, 1.5), (1.0, 1.5)),
    "cubital fossa fat and fat pads, 4 mm refined solids": (3000, (1.0, 1.5), (1.32, 2.28)),
    "skin membrane with fat as an elastic foundation": (3 * skin_nodes, (ITER_MEMBRANE, ITER_MEMBRANE), (2.18, 2.63)),
    "skin membrane on a prism fat layer (S1)": (6 * skin_nodes, (ITER_MEMBRANE, ITER_MEMBRANE), (2.87, 3.98)),
}
for name, (dof, iters, printed) in cases.items():
    f = factor(dof, iters)
    check(f"cost factor, {name}, low", f[0], printed[0], 0.01)
    check(f"cost factor, {name}, high", f[1], printed[1], 0.01)
    m = minutes(f)
    print(f"     {name}: {m[0]:.0f}-{m[1]:.0f} min")
# fat as lattice solid at 4 mm and 2 mm (F0 refinement), shell of area A, thickness t:
# bricks = A/h^2 (t/h + 1)
area = (444 * s_ua + 444 * FOREARM_FASCIA / SLEEVE * s_fa) * 1e-4   # m2, sleeve-scaled
check("fat shell area over the solver's region (cm2)", area * 1e4, 867, 1)
for h, printed in ((0.004, 12800), (0.002, 80900)):
    b = area / h ** 2 * (fat_ua / 1000 / h + 1)
    check(f"fat shell bricks at {h * 1000:.0f} mm", b, printed, -0.01)
    n = (BRICKS0 + b) / BRICKS0
    print(f"     bricks {n:.1f} x today's: step cost x{n:.1f}-{n ** 1.5:.0f}")

print()
if FAILS:
    print(f"{len(FAILS)} mismatches:", "; ".join(FAILS))
    sys.exit(1)
print("all values agree")
