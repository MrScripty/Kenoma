"""R30a: flexor carpi ulnaris's measured architecture and wrist levers, pooled like for like, and the
arithmetic behind reports/r30a-wrist-ulnar.md.

Standard library only. Run from the repository root:

    python3 -I tools/research/r30a/r30a_wrist_ulnar.py      # prints every derived value; exit 1 on a mismatch

Pooling rule (R26a's, judged): each cadaver series whose fibre lengths are normalised by a measured
sarcomere length is rescaled to the model's 2.7 um (L x 2.7 / s) and the series are weighted by specimens.
A series printed as mean +/- SEM is turned into an SD by SD = SEM x sqrt(n). Two spreads are given:
the within-series pooled SD, sqrt(sum((n_i - 1) s_i^2) / sum(n_i - 1)), and the total SD over every
specimen, which adds the spread of the series' means, sqrt((sum((n_i - 1) s_i^2) + sum(n_i (m_i - M)^2)) / (N - 1)).
A muscle measured by heads is reduced to one length keeping volume and cross-section,
L = sum(V_i) / sum(V_i / L_i) (masses stand for volumes), as R26a did.

Values are typed in from the sources (locators in the report, section 1); liu2014's are the committed
b_liu2014_table1_forearm_compartment_architecture.csv rows.
"""
import math
import sys

FAILS = []


def check(label, value, expected, tol):
    ok = abs(value - expected) <= tol
    print(f"{'ok ' if ok else 'BAD'} {label}: {value:.3f} (report {expected})")
    if not ok:
        FAILS.append(label)


def sd_from_sem(sem, n):
    return sem * math.sqrt(n)


def pool(rows):
    """rows: (name, mean, sd or None, n). Returns N, mean, within SD, total SD."""
    n_all = sum(r[3] for r in rows)
    mean = sum(r[3] * r[1] for r in rows) / n_all
    within = sum((r[3] - 1) * r[2] ** 2 for r in rows if r[2] is not None and r[3] > 1)
    dof = sum(r[3] - 1 for r in rows if r[2] is not None and r[3] > 1)
    between = sum(r[3] * (r[1] - mean) ** 2 for r in rows)
    return n_all, mean, math.sqrt(within / dof), math.sqrt((within + between) / (n_all - 1))


K22, K25 = 2.7 / 2.2, 2.7 / 2.5

# --- 1. FCU optimal fibre length, mm at 2.7 um -------------------------------------------------
# liu2014 Table 1 (n 10, 2.7 um): humeral head 10.82 g, 5.39 (0.44) cm; ulnar head 20.68 g, 4.47 (0.26) cm.
w_h, w_u = 10.82 / 5.39, 20.68 / 4.47
LIU_FCU = (10.82 + 20.68) / (w_h + w_u) * 10
LIU_FCU_SD = (w_h * 0.44 + w_u * 0.26) / (w_h + w_u) * 10  # judged: PCSA-weighted mean of the heads' SDs
FCU = [
    ("lieber1990 Table I (n 5, 2.2 um, SEM)", 41.5 * K22, sd_from_sem(2.3, 5) * K22, 5),
    ("loren1996 Table 2 (n 5, 2.5 um, SEM)", 41.9 * K25, sd_from_sem(1.6, 5) * K25, 5),
    ("friden2004 text and abstract (n 10, 2.7 um, SEM)", 63.1, sd_from_sem(4.0, 10), 10),
    ("liu2014 Table 1, two heads (n 10, 2.7 um, SD)", LIU_FCU, LIU_FCU_SD, 10),
    ("mirakhorlo2016 Table 2 (n 1, 2.7 um)", 72.8, None, 1),
    ("ruggiero2016 Table 2 (n 1, 2.7 um)", 70.0, None, 1),
]
print("FCU optimal fibre length at 2.7 um, mm:")
for name, m, s, n in FCU:
    print(f"  {name}: {m:.2f}" + (f" (SD {s:.2f})" if s else ""))
check("lieber1990 FCU at 2.7 um", FCU[0][1], 50.93, 0.01)
check("loren1996 FCU at 2.7 um", FCU[1][1], 45.25, 0.01)
check("liu2014 FCU two heads", LIU_FCU, 47.49, 0.01)

variants = {
    "every series (32 specimens)": FCU,
    "R26a's set + friden2004 (27; loren1996 left out as possibly the same laboratory's arms)": [FCU[i] for i in (0, 2, 3, 4, 5)],
    "multi-specimen series only (30)": FCU[:4],
    "R26a's set as applied (17)": [FCU[i] for i in (0, 3, 4, 5)],
}
expected = {
    "every series (32 specimens)": 54.05,
    "R26a's set + friden2004 (27; loren1996 left out as possibly the same laboratory's arms)": 55.68,
    "multi-specimen series only (30)": 52.89,
    "R26a's set as applied (17)": 51.31,
}
for label, rows in variants.items():
    n, m, sw, st = pool(rows)
    print(f"  pooled, {label}: N {n}, mean {m:.2f}, within SD {sw:.2f}, total SD {st:.2f}")
    check(f"FCU pooled, {label}", m, expected[label], 0.01)

# FCU optimal fibre length, change against the model's 51.0 mm (holzbaur2005 = lieber1990).
n, m, sw, st = pool(variants["R26a's set + friden2004 (27; loren1996 left out as possibly the same laboratory's arms)"])
check("FCU: change on the model's 51.0 mm, per cent", 100 * (m / 51.0 - 1), 9.2, 0.05)
check("FCU: peak force factor at fixed volume (51.0 / pooled)", 51.0 / m, 0.916, 0.001)

# --- 2. FCR optimal fibre length (friden2004 and loren1996 join R26a's pool) ----------------------
LIU_FCR = (14.26 + 8.79) / (14.26 / 5.30 + 8.79 / 4.98) * 10
FCR = [
    ("lieber1990 (n 5, 2.2 um)", 51.2 * K22, sd_from_sem(1.9, 5) * K22, 5),
    ("loren1996 (n 5, 2.5 um)", 59.8 * K25, sd_from_sem(1.5, 5) * K25, 5),
    ("friden2004 (n 10, 2.7 um)", 62.6, sd_from_sem(2.1, 10), 10),
    ("liu2014 two heads (n 10, 2.7 um)", LIU_FCR, None, 10),
    ("mirakhorlo2016 (n 1)", 76.4, None, 1),
    ("ruggiero2016 (n 1)", 68.0, None, 1),
]
print("FCR optimal fibre length at 2.7 um, mm:")
for name, m, s, n in FCR:
    print(f"  {name}: {m:.2f}")
r26a = [FCR[i] for i in (0, 3, 4, 5)]
plus = [FCR[i] for i in (0, 2, 3, 4, 5)]
m26 = sum(r[3] * r[1] for r in r26a) / sum(r[3] for r in r26a)
mplus = sum(r[3] * r[1] for r in plus) / sum(r[3] for r in plus)
check("FCR R26a's pool reproduced", m26, 57.4, 0.1)
check("FCR with friden2004", mplus, 59.3, 0.1)
# The fibre-range check's least length scales as 1 - half-travel / L0 (R26b: half-width 0.62 at 57.4 mm).
half_travel = (1 - 0.381) * 57.4
check("FCR least length at friden-pooled L0 (same centring rule)", 1 - half_travel / mplus, 0.401, 0.002)
mall = sum(r[3] * r[1] for r in FCR) / sum(r[3] for r in FCR)
check("FCR, every series (32 specimens)", mall, 60.15, 0.01)
check("FCR least length at the 32-specimen L0 (same centring rule)", 1 - half_travel / mall, 0.409, 0.001)
check("FCR peak force factor at fixed volume, 57.4 / 60.15", 57.4 / mall, 0.954, 0.001)
# FCU, every series: change and force factor on the model's 51.0 mm.
n_all, m_all, sw_all, st_all = pool(FCU)
check("FCU every series: change on 51.0 mm, per cent", 100 * (m_all / 51.0 - 1), 6.0, 0.05)
check("FCU every series: force factor 51.0 / pooled", 51.0 / m_all, 0.944, 0.001)
# lieber2002: FCU sarcomere length with the wrist fully flexed, 12 radial-nerve-palsy patients,
# 2.41 +/- 0.31 um (mean +/- SEM): of the model's 2.7 um optimum, and the SD.
check("lieber2002 FCU at full wrist flexion, of optimal", 2.41 / 2.7, 0.893, 0.001)
check("lieber2002 SD from SEM (um)", sd_from_sem(0.31, 12), 1.07, 0.01)
# lieber1997fcu (abstract): 2.84 flexed, 4.16 extended (5 patients) of 2.7 um.
check("lieber1997fcu flexed, of optimal", 2.84 / 2.7, 1.052, 0.001)
check("lieber1997fcu extended, of optimal", 4.16 / 2.7, 1.541, 0.001)

# --- 3. FCU wrist levers (mm; flexion and ulnar deviation positive) ------------------------------
# Like for like: tendon excursion, forearm neutral, mean over the wrist's range.
LEV = [("garland2018 Table 1 (n 10, forearm mid-prone, mean over range)", 11.3, 2.1, 10),
       ("friden2004 Table 1 (n 10, 1-2 rad arc, forearm not stated, SEM 0.6)", 10.6, sd_from_sem(0.6, 10), 10)]
n, m, sw, st = pool(LEV)
check("FCU flexion lever pooled (garland2018 + friden2004)", m, 10.95, 0.01)
check("FCU flexion lever pooled total SD", st, 1.98, 0.01)
# loren1996 appendix, neutral forearm: flexion -14.0 + 0.028 x (x extension positive), deviation
# 23.0 - 0.24 x - 4.0e-6 x^5 (x ulnar positive); its means over garland-like spans:
flex = [14.0 - 0.028 * x for x in range(-40, 41)]
check("loren1996 FCU flexion lever, mean over -40..40", sum(flex) / len(flex), 14.0, 0.01)
SWEEP = [-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0]  # atlas_forearm.rs DEVIATION_SWEEP
fcu_dev = {
    "pronated": lambda x: 19.0 - 9.4e-4 * x ** 3,
    "neutral": lambda x: 23.0 - 0.24 * x - 4.0e-6 * x ** 5,
    "supinated": lambda x: 22.0 - 0.45 * x,
}
ecu_dev = {"pronated": lambda x: 28.0 + 0.082 * x, "neutral": lambda x: 28.0, "supinated": lambda x: 21.0}
exp_fcu = {"pronated": 16.53, "neutral": 16.04, "supinated": 19.75}
exp_fcu20 = {"pronated": 11.5, "neutral": 5.4, "supinated": 13.0}
for rot, f in fcu_dev.items():
    mean = sum(f(x) for x in SWEEP) / len(SWEEP)
    print(f"  loren1996 FCU deviation lever, {rot}: neutral wrist {f(0.0):.1f}, at 20 ulnar {f(20.0):.1f}, sweep mean {mean:.2f}")
    check(f"loren1996 FCU deviation sweep mean, {rot}", mean, exp_fcu[rot], 0.05)
    check(f"loren1996 FCU deviation at 20 ulnar, {rot}", f(20.0), exp_fcu20[rot], 0.05)
for rot, f in ecu_dev.items():
    mean = sum(f(x) for x in SWEEP) / len(SWEEP)
    print(f"  loren1996 ECU deviation lever, {rot}: sweep mean {mean:.2f}")
# Zero crossing of the neutral fit.
lo, hi = 0.0, 40.0
for _ in range(60):
    mid = (lo + hi) / 2
    if 23.0 - 0.24 * mid - 4.0e-6 * mid ** 5 > 0:
        lo = mid
    else:
        hi = mid
check("loren1996 FCU neutral deviation lever crosses zero at (deg ulnar)", lo, 21.4, 0.05)

# Like-for-like pools of FCU's levers (tendon excursion, forearm neutral). loren1996's SD is judged from
# its peak's SE (deviation 2.1, flexion 1.4) x sqrt(5).
dev_sweep = [("garland2018", 11.7, 4.2, 10), ("loren1996 sweep mean", 16.04, sd_from_sem(2.1, 5), 5)]
n, m, sw, st = pool(dev_sweep)
check("FCU deviation, sweep means pooled", m, 13.15, 0.01)
check("FCU deviation, sweep means pooled, total SD", st, 4.70, 0.01)
check("model FCU deviation sweep mean 11.0 (carpus round 2) in pooled SDs", (11.0 - m) / st, -0.46, 0.01)
neutral_wrist = [("loren1996 at 0 deg", 23.0, None, 5), ("brand1993 via gonzalez1997 Fig. 3", 16.5, None, 11)]
m0 = sum(r[1] * r[3] for r in neutral_wrist) / 16
check("FCU deviation at the neutral wrist, pooled (loren1996 + brand1993)", m0, 18.53, 0.01)
flex_sweep = [("garland2018", 11.3, 2.1, 10), ("friden2004", 10.6, sd_from_sem(0.6, 10), 10),
              ("loren1996 sweep mean", 14.0, sd_from_sem(1.4, 5), 5)]
n, m, sw, st = pool(flex_sweep)
check("FCU flexion, three series pooled", m, 11.56, 0.01)
check("FCU flexion, three series pooled, total SD", st, 2.51, 0.01)
check("model FCU flexion sweep mean 14.1 (carpus round 2) in pooled SDs", (14.1 - m) / st, 1.01, 0.01)

# --- 4. ECU and the DRUJ by rotation ----------------------------------------------------------
# lee2009 (40 wrists, ultrasound): tendon's volar edge against the groove's ulnar apex, mm, mean over
# four wrist positions: pronation -1.19, neutral -0.57, supination +1.46.
check("lee2009 ECU shift, pronation to supination (mm)", 1.46 - (-1.19), 2.65, 0.001)
# wijffels2016 (46 wrists, static CT): ulnar head centre from the notch's volar edge, of notch width,
# 0.58 pronated, 0.33 supinated; with yi2026's notch dorsal-volar length 17.47 mm (derived mm).
check("wijffels2016 head shift, notch widths", 0.58 - 0.33, 0.25, 0.001)
check("wijffels2016 head shift at 17.47 mm (derived)", (0.58 - 0.33) * 17.47, 4.37, 0.01)
# The measured ECU trend and the model's (carpus round 4): loren1996 +7.2 mm, model -2.9 mm.
check("ECU trend gap, measured minus model (mm)", 7.2 - (-2.9), 10.1, 0.001)

# --- 5. Ulnar deviation strength, delp1996 Table 1 ----------------------------------------------
# Only three wrist angles were measured (neutral, each subject's radial and ulnar limits, 29 and 35 deg
# on average); the forearm at Delp's own 0 deg, the palm parallel to the ground (pronated).
check("delp1996 full ulnar as a share of neutral (text: 70 per cent less)", 2.8 / 9.1, 0.31, 0.01)
check("model at the neutral wrist against delp1996 neutral, SDs of the peak's 2.2 (judged spread)", (5.25 - 9.1) / 2.2, -1.75, 0.01)

if FAILS:
    print(f"{len(FAILS)} mismatches: {FAILS}")
    sys.exit(1)
print("all values match")
