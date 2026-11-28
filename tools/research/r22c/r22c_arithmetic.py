"""R22c: the report's arithmetic on published values (standard library only; < 1 s).

    python3 -I tools/research/r22c/r22c_arithmetic.py [--emit]

Prints every "computed here" or "derived" number of reports/r22c-hand-h2.md that is not a CT measurement
(those are r22c_ct_hand.py's), compares it with the frozen value in r22c_expected_arith.py, and exits 1 on any
mismatch. --emit rewrites that file. Inputs are typed in below with their source ids and tables.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT, ORDER = {}, []


def rec(name, value, fmt="{:.2f}"):
    OUT[name] = fmt.format(value)
    ORDER.append(name)
    return value


# ------------------------------------------------------------------ 1. why H1 gives FDP:FDS 0.98
# arm.json peak forces (N) and the grasp's knuckle pulley radii (m) (line-model-round-wrist-hand.md section 3).
F_FDS, F_FDSR, F_FDP = 370.5996489246, 130.3529672792, 403.0498986277
R_FDS, R_FDP = 0.0124, 0.0115
# Least squared activation with one joint: a_i proportional to r_i F_i, force a_i F_i proportional to r_i F_i^2.
rec("h1.fdp_to_fds_least_squares", (R_FDP * F_FDP ** 2) / (R_FDS * (F_FDS ** 2 + F_FDSR ** 2)), "{:.3f}")
rec("h1.capacity_fdp_to_fds", F_FDP / (F_FDS + F_FDSR), "{:.2f}")
# holzbaur2005 Table 1 compartments (N): FDS I, M, R, L and FDP I, M, R, L
FDS_H = [61.2, 91.0, 57.9, 16.5]
FDP_H = [68.3, 81.7, 64.1, 79.7]
rec("holzbaur.fds_sum", sum(FDS_H), "{:.1f}")
rec("holzbaur.fdp_sum", sum(FDP_H), "{:.1f}")
rec("holzbaur.capacity_fdp_to_fds", sum(FDP_H) / sum(FDS_H), "{:.2f}")
for i, f in enumerate("IMRL"):
    rec(f"holzbaur.fdp_to_fds.{f}", FDP_H[i] / FDS_H[i], "{:.2f}")
# the model's own FDS and FDP split per finger in Holzbaur's proportions (derived)
for i, f in enumerate("IMRL"):
    rec(f"model.fds_slip.{f}", (F_FDS + F_FDSR) * FDS_H[i] / sum(FDS_H), "{:.1f}")
    rec(f"model.fdp_slip.{f}", F_FDP * FDP_H[i] / sum(FDP_H), "{:.1f}")

# ------------------------------------------------------------------ 2. Kursa's fingertip press by statics
# kursa2005 Table 1, medium rate: MCP 34, PIP 54, DIP 20 deg; force at 61 deg to the distal phalanx; measured
# FDP 2.4 (0.7), FDS 1.5 (1.0) N per N. Index link lengths from the CT (r22c_ct_hand.py, means of 3 hands):
# MCP->PIP 42.87, PIP->DIP 23.27, DIP->tip 19.30 mm. Contact at 0.7 of DIP->tip (judgement: the pulp's centre).
LPP, LMP, LDP = 42.87, 23.27, 19.30
CONTACT = 0.7
SETS = {
    # (FDP at PIP, FDS at PIP, FDP at DIP) mm
    "an1983_via_valerocuevas1998": (6.50, 0.9 * 6.50, 3.64),
    "franko2011_linear": (10.71, 9.07, 7.71),
}


def franko_index(joint, x):
    """franko2011 Table 2 index-finger quadratics (mm; x in rad)."""
    c = {"pip_fdp": (15.3, -18.0, 14.5), "pip_fds": (17.9, -21.6, 13.9), "dip_fdp": (41.2, -34.2, 13.3)}[joint]
    return c[0] * x * x + c[1] * x + c[2]


SETS["franko2011_at_kursa_posture"] = (franko_index("pip_fdp", math.radians(54)),
                                       franko_index("pip_fds", math.radians(54)),
                                       franko_index("dip_fdp", math.radians(20)))


def press(mcp, pip, dip, force_angle, r):
    """Planar statics, flexor-only (extensors and intrinsics silent, no passive moment): tendon force per newton
    at the fingertip. Angles in degrees; the force on the finger pushes it dorsal at force_angle to the distal
    phalanx's axis (towards the proximal)."""
    a1 = math.radians(mcp)
    a2 = a1 + math.radians(pip)
    a3 = a2 + math.radians(dip)
    u = lambda a: (math.cos(a), -math.sin(a))  # flexion turns the segment volar (-y)
    pip_p = (LPP * u(a1)[0], LPP * u(a1)[1])
    dip_p = (pip_p[0] + LMP * u(a2)[0], pip_p[1] + LMP * u(a2)[1])
    c = (dip_p[0] + CONTACT * LDP * u(a3)[0], dip_p[1] + CONTACT * LDP * u(a3)[1])
    # the force: at force_angle from the distal phalanx's proximal direction, towards dorsal (+ normal)
    d = u(a3)
    nrm = (-d[1], d[0])  # dorsal normal of the distal phalanx
    fa = math.radians(force_angle)
    F = (-d[0] * math.cos(fa) + nrm[0] * math.sin(fa), -d[1] * math.cos(fa) + nrm[1] * math.sin(fa))

    def moment_about(p):  # extension-positive moment of F about p (z out of plane); flexion is clockwise here
        rx, ry = c[0] - p[0], c[1] - p[1]
        return rx * F[1] - ry * F[0]

    m_dip, m_pip = moment_about(dip_p), moment_about(pip_p)
    fdp = m_dip / r[2]
    fds = (m_pip - fdp * r[0]) / r[1]
    return fdp, fds, m_dip, m_pip


for name, r in SETS.items():
    for tag, post in (("kursa_medium", (34, 54, 20, 61)), ("nioshflexed", (37, 54, 19, 62)),
                      ("nioshextended", (13, 33, 31, 75))):
        fdp, fds, md, mp = press(*post, r)
        rec(f"press.{name}.{tag}.fdp_per_N", fdp)
        rec(f"press.{name}.{tag}.fds_per_N", fds)
        rec(f"press.{name}.{tag}.fdp_to_fds", fdp / fds if fds > 0 else float("nan"))
rec("press.franko_kursa.r_pip_fdp", SETS["franko2011_at_kursa_posture"][0])
rec("press.franko_kursa.r_pip_fds", SETS["franko2011_at_kursa_posture"][1])
rec("press.franko_kursa.r_dip_fdp", SETS["franko2011_at_kursa_posture"][2])
# the measured ratio
rec("kursa.fdp_to_fds_of_means", 2.4 / 1.5)
rec("niosh.flexed.fdp_to_fds", 2.07 / 1.54)
rec("niosh.extended.fdp_to_fds", 2.33 / 1.40)

# Franko's quadratics: least moment arm and where (rad -> deg)
for j in ("pip_fdp", "pip_fds", "dip_fdp"):
    a, b, c0 = {"pip_fdp": (15.3, -18.0, 14.5), "pip_fds": (17.9, -21.6, 13.9),
                "dip_fdp": (41.2, -34.2, 13.3)}[j]
    x = -b / (2 * a)
    rec(f"franko.index.{j}.min_mm", a * x * x + b * x + c0)
    rec(f"franko.index.{j}.at_deg", math.degrees(x), "{:.0f}")

# ------------------------------------------------------------------ 3. tenodesis (su2005, abstract)
WR = 120.0  # about 60 deg flexion to 60 deg extension
for j, (a, b) in {"dip": (12, 31), "pip": (19, 70), "mcp": (27, 63)}.items():
    rec(f"su2005.{j}.slope", (b - a) / WR)
rec("su2005.total.slope", ((31 - 12) + (70 - 19) + (63 - 27)) / WR)

# ------------------------------------------------------------------ 4. passive MCP, shi2020 healthy fits
# tau = A (exp(-B (th - E)) - 1) - C (exp(D (th - F)) - 1), th in degrees (Table 2; units N m as printed)
SHI = {"H1": (0.001, 0.097, 0.100, 0.032, 19.23, 75.34), "H2": (0.006, 0.077, 0.016, 0.081, 17.33, 60.25),
       "H3": (0.005, 0.080, 0.038, 0.046, 17.57, 55.16), "H4": (0.003, 0.081, 0.055, 0.042, 20.81, 67.87)}
for th in (0, 20, 40, 60, 80, 90):
    vals = []
    for k, (A, B, C, D, E, F) in SHI.items():
        vals.append(A * (math.exp(-B * (th - E)) - 1) - C * (math.exp(D * (th - F)) - 1))
    rec(f"shi2020.mean_tau_at_{th}", sum(vals) / len(vals), "{:.3f}")
    rec(f"shi2020.min_tau_at_{th}", min(vals), "{:.3f}")
    rec(f"shi2020.max_tau_at_{th}", max(vals), "{:.3f}")
# rest angle (tau = 0) of each fit, by bisection over 0-90
for k, (A, B, C, D, E, F) in SHI.items():
    f = lambda t: A * (math.exp(-B * (t - E)) - 1) - C * (math.exp(D * (t - F)) - 1)
    lo, hi = 0.0, 90.0
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if (f(lo) > 0) == (f(mid) > 0):
            lo = mid
        else:
            hi = mid
    rec(f"shi2020.{k}.rest_deg", 0.5 * (lo + hi), "{:.1f}")
# dionysian2005 PIP stiffness 0.05 N cm/deg in N m/rad
rec("dionysian2005.pip_stiffness_Nm_per_rad", 0.05e-2 * 180 / math.pi, "{:.4f}")

# ------------------------------------------------------------------ 5. intrinsic peak forces at 50.8 N/cm2
SIGMA = 50.8
PCSA = {  # cm2; R18e composite (jacobson1992 via wang2014-lumbrical; valerocuevas2003; mirakhorlo2016)
    "DI1": 1.50, "DI2": 1.34, "DI3": 0.95, "DI4": 0.91, "PI_index": 0.75, "PI_ring": 0.65, "PI_little": 0.61,
    "L1": 0.11, "L2": 0.08, "L3": 0.08, "L4": 0.06, "ADD": 4.00, "OPP": 1.02, "APB": 0.68, "FPB": 0.66,
    "ADM": 0.904, "ODM": 1.302, "FDM": 0.113,
}
for k, v in PCSA.items():
    rec(f"intrinsic.{k}.peak_N", v * SIGMA, "{:.0f}")
rec("intrinsic.all_interossei_N", sum(PCSA[k] for k in PCSA if k.startswith(("DI", "PI"))) * SIGMA, "{:.0f}")
rec("intrinsic.thenar_N", (PCSA["ADD"] + PCSA["OPP"] + PCSA["APB"] + PCSA["FPB"]) * SIGMA, "{:.0f}")

# ------------------------------------------------------------------ 6. friction over the finger's pulleys
# A full fist: flexor turn over MCP 90 + PIP 100 + DIP 80 deg (b-k-2024 means rounded, judgement)
for mu in (0.015, 0.03, 0.06):
    th = math.radians(90 + 100 + 80)
    rec(f"capstan.fist.mu{mu}", math.exp(mu * th) - 1, "{:.3f}")
    rec(f"capstan.pip90.mu{mu}", math.exp(mu * math.radians(90)) - 1, "{:.3f}")

# ------------------------------------------------------------------ 7. validation targets in newtons
G = 9.80665
GRIP = 402.1  # odriscoll1992 via mcfarland2023
for src, shares in {"talsania1998": (25, 35, 26, 15), "amis1987": (30, 30, 22, 18)}.items():
    for f, s in zip("IMRL", shares):
        rec(f"grip_by_finger.{src}.{f}_N", GRIP * s / sum(shares), "{:.0f}")
for k, kg in {"mw2023.men.tip": 6.8, "mw2023.men.palmar": 8.5, "mw2023.men.key": 9.8,
              "mw2023.women.tip": 4.8, "mw2023.women.palmar": 6.5, "mw2023.women.key": 7.1,
              "sala2026.men.lateral": 10.75, "sala2026.women.lateral": 7.5}.items():
    rec(f"pinch.{k}_N", kg * G, "{:.0f}")

# ------------------------------------------------------------------ 8. thumb CMC axes: CT against crisco2015
rec("crisco2015.axis_line_angle", min(124, 180 - 124), "{:.0f}")

# ------------------------------------------------------------------ emit / compare
exp_path = os.path.join(HERE, "r22c_expected_arith.py")
if "--emit" in sys.argv:
    with open(exp_path, "w") as fh:
        fh.write('"""Frozen values of r22c_arithmetic.py (written with --emit)."""\nEXPECTED = {\n')
        for n in ORDER:
            fh.write(f"    {n!r}: {OUT[n]!r},\n")
        fh.write("}\n")
    for n in ORDER:
        print(f"{n} = {OUT[n]}")
    print(f"emitted {len(ORDER)}")
    sys.exit(0)
sys.path.insert(0, HERE)
from r22c_expected_arith import EXPECTED  # noqa: E402
bad = 0
for n in ORDER:
    st = "ok" if EXPECTED.get(n) == OUT[n] else "MISMATCH"
    bad += st != "ok"
    print(f"{n} = {OUT[n]}  (report {EXPECTED.get(n)})  {st}")
print(f"{len(ORDER) - bad} of {len(ORDER)} values match")
sys.exit(1 if bad or set(EXPECTED) - set(OUT) else 0)
