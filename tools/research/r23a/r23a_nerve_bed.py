#!/usr/bin/env python3
"""R23a section 3: does a bed that resists the nerve's gliding bring nerves round 1's failing
targets into band without breaking the ones that pass?

Report: docs/plans/accurate-arm-baseline/reports/r23a-nerve-tethering.md (section 3).

Inputs: the committed models/arm/nerves/nerves.json (stations, wrap radii, areas) and
models/arm/arm.json (reference angles), sha256 checked; the law of R18a 3.4. The model is
nerve_bed.py (one dimension along the line; see its docstring). Three bed conditions:

  frictionless  f = 0: must reproduce nerves round 1 (its Rust results, reports/nerves-round1.md 3)
  living        f = F_LIVING, delta = DELTA (derived here from the living targets)
  cadaver       f = F_CADAVER, delta = DELTA (derived; compared with the measured gradients)

    python3 -I tools/research/r23a/r23a_nerve_bed.py

Prints each computed value beside the report's printed one and exits 1 on any mismatch. About a
minute with the standard library.
"""
import hashlib
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402
import nerve_bed as nb  # noqa: E402

check, note = arith.check, arith.note
SHA = {
    nb.NERVES: "dbff40a3a0938ff97f06104235ecc66b4682a13789d87ab2f42ed83d2326055a",
    nb.ARM: "87aacd6ebf97ca0d1549cc444f94b904e25c15db488f27665c3463f2faea84f3",
}
for path, digest in SHA.items():
    with open(path, "rb") as fh:
        if hashlib.sha256(fh.read()).hexdigest() != digest:
            raise SystemExit(f"{path}: sha256 differs from {digest}; rerun and update the report")

nerves, lines, build, ref = nb.load_files()
D2R = math.pi / 180.0
REF_ELBOW = ref["elbow_flexion"]
REF_WRIST = ref["wrist_flexion"]
GRAVITY_MOMENT = 2.30  # N m, forearm and hand, forearm horizontal (nerves round 1, section 4)

F_LIVING = 0.05   # N/m (derived, section 3.2)
F_CADAVER = 18.7  # N/m (mean of the two measured human gradients, r23a_arithmetic.py; section 3.3)
DELTA = 5.0       # mm (R18g 2.4's SSCT: tau_max / k_t = 3 kPa / 6e5 Pa/m; by analogy, judged)

M = lines["median"]
U = lines["ulnar"]
ma, ua = M["arcs"], U["arcs"]
r_median = M["wraps"][0]["radius"] * 1e3
r_ulnar = U["wraps"][0]["radius"] * 1e3
r_carpal = build["median: carpal tunnel moment arm (mm)"]
areas = {k: v * 1e6 for k, v in nerves["areas_m2"].items()}

# spans over which the bed lengthens: between the stations either side of the held cylinder
m_elbow = (ma["medial to biceps, above the elbow"], ma["between the heads of pronator teres"])
m_wrist = (ma["carpal tunnel, proximal"], ma["carpal tunnel, distal (division in the palm)"])
u_elbow = (ua["cubital tunnel (Osborne's band)"], ua["between the heads of flexor carpi ulnaris"])
S_PALM = ma["palmar cutaneous branch origin"]
S_ARM = ma["medial bicipital groove, with the brachial artery"]
S_FDS = ma["arch of flexor digitorum superficialis"]
S_STRUTHERS = ua["arcade of Struthers"]
S_TUNNEL = ua["cubital tunnel (Osborne's band)"]
S_M_ELBOW = ma["medial to biceps, above the elbow"]


def median(f, delta=DELTA):
    spans = [(m_elbow[0], m_elbow[1], lambda q: -r_median * (q[0] - REF_ELBOW)),
             (m_wrist[0], m_wrist[1], lambda q: -r_carpal * (q[1] - REF_WRIST))]
    return nb.Line(M["length"], areas["median"], spans, f, delta)


def ulnar(f, delta=DELTA):
    spans = [(u_elbow[0], u_elbow[1], lambda q: r_ulnar * (q[0] - REF_ELBOW))]
    return nb.Line(U["length"], areas["ulnar"], spans, f, delta)


def pose(elbow_deg, wrist_deg=None):
    return (elbow_deg * D2R, REF_WRIST if wrist_deg is None else wrist_deg * D2R)


REFPOSE = (REF_ELBOW, REF_WRIST)


def median_elbow_extension(f, delta=DELTA):
    """Elbow 90 -> 0 (reached from the reference pose): excursions at the palmar branch and in the
    upper arm, the line's mean strain change, the largest tension."""
    m = median(f, delta)
    m.move(REFPOSE, pose(90))
    e0 = (m.excursion(S_PALM, pose(90)), m.excursion(S_ARM, pose(90)), m.strain(0, M["length"]))
    t_ax0, t_pp0, t_wr0 = (m.tension(x) for x in KLEIN)
    m.move(pose(90), pose(0))
    e1 = (m.excursion(S_PALM, pose(0)), m.excursion(S_ARM, pose(0)), m.strain(0, M["length"]))
    t_ax1, t_pp1, t_wr1 = (m.tension(x) for x in KLEIN)
    return {"palm": e1[0] - e0[0], "arm": e1[1] - e0[1], "whole": 100 * (e1[2] - e0[2]),
            "tmax": max(m.T), "klein": (t_ax1 - t_ax0, t_pp1 - t_pp0, t_wr1 - t_wr0)}


def median_wrist_extension(f, delta=DELTA):
    """Wrist 0 -> 40 deg extension at the reference elbow: forearm strain as dilley2003 and julius2004
    compute it, the difference in excursion between two forearm sites over their distance."""
    m = median(f, delta)
    q1 = (REF_ELBOW, -40 * D2R)
    a0, b0 = m.excursion(S_FDS, REFPOSE), m.excursion(S_PALM, REFPOSE)
    m.move(REFPOSE, q1)
    a1, b1 = m.excursion(S_FDS, q1), m.excursion(S_PALM, q1)
    return 100 * ((b1 - b0) - (a1 - a0)) / (S_PALM - S_FDS)


def ulnar_mihata(f, delta=DELTA):
    """Elbow 0 -> 90: strain change of the segment from the arcade of Struthers to the cubital tunnel."""
    u = ulnar(f, delta)
    u.move(REFPOSE, pose(0))
    s0 = u.strain(S_STRUTHERS, S_TUNNEL)
    u.move(pose(0), pose(90))
    return 100 * (u.strain(S_STRUTHERS, S_TUNNEL) - s0), max(u.T)


def ulnar_flexion(f, delta=DELTA, start=0.0, end=140.0, sites=(0.0, 30.0, 140.0)):
    """Excursions at the tunnel and at distances above it for elbow start -> end."""
    u = ulnar(f, delta)
    u.move(REFPOSE, pose(start))
    e0 = [u.excursion(S_TUNNEL - d, pose(start)) for d in sites]
    u.move(pose(start), pose(end))
    e1 = [u.excursion(S_TUNNEL - d, pose(end)) for d in sites]
    return [b - a for a, b in zip(e0, e1)], max(u.T), u


def ulnar_gauge(f, delta=DELTA):
    """nagashima2022: a 15 mm gauge centred 20 mm above the epicondyle, elbow 0 -> 125."""
    u = ulnar(f, delta)
    a, b = S_TUNNEL - 27.5, S_TUNNEL - 12.5
    u.move(REFPOSE, pose(0))
    s0 = u.strain(a, b)
    u.move(pose(0), pose(125))
    return 100 * (u.strain(a, b) - s0)


def median_elbow_station(f, delta=DELTA):
    m = median(f, delta)
    m.move(REFPOSE, pose(0))
    e0 = m.excursion(S_M_ELBOW, pose(0))
    m.move(pose(0), pose(140))
    return m.excursion(S_M_ELBOW, pose(140)) - e0


# kleinrensink1995's transducer sites on the median: 2 cm distal to the roots' merging (Ax),
# 2 cm proximal to the pronator heads (PP), 2 cm proximal to the radial styloid level (Wr; the
# palmar branch station lies 48.6 mm above the mid-styloid level, contimica2016)
KLEIN = (ma["roots merge"] + 20.0, ma["between the heads of pronator teres"] - 20.0, S_PALM + 48.6 - 20.0)


def bisect(fn, lo, hi, target, iters=12):
    """f in [lo, hi] (log scale) where fn(f) crosses target; fn monotone."""
    flo = fn(lo) - target
    for _ in range(iters):
        mid = math.sqrt(lo * hi)
        fm = fn(mid) - target
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return math.sqrt(lo * hi)


const = lambda v: (lambda x: v)  # noqa: E731

note("law: A, B and sigma(0.18) (R18a 3.1; nerves round 1)")
check("A (kPa)", nb.LAW_A / 1e3, "1.583")
check("B", nb.LAW_B, "31.67")
check("sigma(0.18) (MPa)", nb.SIG_TOE / 1e6, "0.47")
check("median tension in situ (N)", areas["median"] * 1e-6 * nb.stress(0.08), "0.15")
check("ulnar tension in situ (N)", areas["ulnar"] * 1e-6 * nb.stress(0.08), "0.11")
check("tangent modulus at 8 % (MPa)", nb.slope(0.08) / 1e6, "0.63")

note("geometry read from nerves.json")
check("median reference length (mm)", M["length"], "843.3")
check("ulnar reference length (mm)", U["length"], "798.3")
check("median elbow span (mm)", m_elbow[1] - m_elbow[0], "64.7")
check("ulnar elbow span (mm)", u_elbow[1] - u_elbow[0], "31.9")
check("Kleinrensink PP to Wr along the median (mm)", KLEIN[2] - KLEIN[1], "220.2")
check("Kleinrensink Ax to PP (mm)", KLEIN[1] - KLEIN[0], "245.5")

note("3.1 frictionless: reproduces nerves round 1 (Rust) within 0.15 mm and 0.05 %")
r = median_elbow_extension(const(0.0))
check("median distal forearm excursion 90->0 (round 1: 3.99)", -r["palm"], 3.99, 0.05)
check("median upper arm excursion 90->0 (round 1: 5.55)", r["arm"], 5.55, 0.05)
check("median strain change 90->0 (round 1: 2.21)", r["whole"], 2.21, 0.05)
d, _ = ulnar_mihata(const(0.0))
check("ulnar Struthers-tunnel strain change 0->90 (round 1: 2.05, shoulder 60)", d, 2.05, 0.05)
(e_t, e_3, e_14), _, _ = ulnar_flexion(const(0.0))
check("ulnar excursion at the tunnel 0->140 (round 1: 12.2)", e_t, 12.2, 0.15)
check("ulnar excursion 3 cm above 0->140 (round 1: 11.3)", e_3, 11.3, 0.15)
check("ulnar excursion 14 cm above 0->140 (round 1: 8.1)", e_14, 8.1, 0.15)
check("median forearm strain, wrist 0->40 ext, frictionless (%)", median_wrist_extension(const(0.0)), "1.02")

note("3.2 living bed, f = F_LIVING")
r = median_elbow_extension(const(F_LIVING))
check("median distal forearm excursion 90->0 (tomazin2026 3.8 +/- 1.2)", -r["palm"], "3.82")
check("median upper arm excursion 90->0 (dilley2003 <= 10.4)", r["arm"], "5.18")
check("median mean strain change 90->0 (%)", r["whole"], "2.21")
check("median largest tension (N)", r["tmax"], "0.17")
check("median forearm strain, wrist 0->40 ext (dilley2003 1.1 +/- 0.2 SEM)",
      median_wrist_extension(const(F_LIVING)), "1.09")
d, t = ulnar_mihata(const(F_LIVING))
check("ulnar Struthers-tunnel strain change 0->90, living (%)", d, "2.19")
(e_t, e_3, e_14), t140, _ = ulnar_flexion(const(F_LIVING))
check("ulnar excursion 3 cm above 0->140, living", e_3, "11.32")
check("ulnar excursion 14 cm above 0->140, living", e_14, "7.98")
lever = r_ulnar * 1e-3
check("largest living moment share (%)", 100 * max(r["tmax"] * r_median * 1e-3, t140 * lever) / GRAVITY_MOMENT, "0.13")
f_low = bisect(lambda f: -median_elbow_extension(const(f))["palm"], 0.01, 2.0, 2.6, iters=10)
check("living f where the palm excursion leaves 3.8 - 1.2 (N/m)", f_low, "0.43", 0.02)
f_fit = bisect(lambda f: -median_elbow_extension(const(f))["palm"], 0.005, 1.0, 3.8, iters=10)
check("living f that gives tomazin2026's mean 3.8 mm (N/m)", f_fit, "0.055", 0.003)
f_fit2 = bisect(lambda f: median_wrist_extension(const(f)), 0.005, 1.0, 1.1, iters=10)
check("living f that gives dilley2003's mean 1.1 % (N/m)", f_fit2, "0.057", 0.003)
f_dil = bisect(lambda f: median_wrist_extension(const(f)), 0.01, 2.0, 1.3, iters=10)
check("living f where the wrist forearm strain reaches 1.1 + 0.2 (N/m)", f_dil, "0.28", 0.02)

note("3.3 cadaver bed, f = F_CADAVER")
d, t90 = ulnar_mihata(const(F_CADAVER))
check("ulnar Struthers-tunnel strain change 0->90 (mihata2025 9.3 +/- 2.6)", d, "7.29")
(e_t, e_3, e_14), t140, _ = ulnar_flexion(const(F_CADAVER))
check("ulnar excursion at the tunnel 0->140", e_t, "10.05")
check("ulnar excursion 3 cm above 0->140 (novak2012 7 +/- 3)", e_3, "7.22")
check("ulnar excursion 14 cm above 0->140 (novak2012 2 +/- 2)", e_14, "1.19")
check("ulnar largest tension at 140 (N)", t140, "2.45")
check("cadaver ulnar moment share (%)", 100 * t140 * lever / GRAVITY_MOMENT, "1.04")
(n2,), _, _ = ulnar_flexion(const(F_CADAVER), start=0.0, end=120.0, sites=(20.0,))
check("ulnar excursion 2 cm above 0->120 (nagashima2021 10.5, abstract)", n2, "6.58")
(w,), _, _ = ulnar_flexion(const(F_CADAVER), start=10.0, end=90.0, sites=(0.0,))
check("ulnar excursion at the tunnel 10->90 (wright2001 5.1, abstract)", w, "5.58")
check("ulnar 15 mm gauge 2 cm above 0->125 (nagashima2022 13.2)", ulnar_gauge(const(F_CADAVER)), "9.24")
r = median_elbow_extension(const(F_CADAVER))
check("median distal forearm excursion 90->0, cadaver", -r["palm"], "0.02")
ax, pp, wr = r["klein"]
check("median tension change 90->0 at Ax (kleinrensink1995 8.73, embalmed)", ax, "0.00")
check("median tension change 90->0 at PP (8.44)", pp, "0.28")
check("median tension change 90->0 at Wr (4.81)", wr, "0.00")
check("median at the elbow 0->140, cadaver (wright1996 12.3)", median_elbow_station(const(F_CADAVER)), "-1.87")
f_c = bisect(lambda f: ulnar_mihata(const(f))[0], 2.0, 100.0, 9.3 - 2.6)
check("cadaver f where the mihata strain enters its band (N/m)", f_c, "11.2", 0.3)

note("3.4 sensitivity of the cadaver fit to delta (1 and 10 mm)")
for dl, mh, n3, n14 in ((1.0, "8.12", "6.81", "0.30"), (10.0, "6.48", "7.74", "2.02")):
    d, _ = ulnar_mihata(const(F_CADAVER), dl)
    (e_t, e_3, e_14), _, _ = ulnar_flexion(const(F_CADAVER), dl)
    check(f"delta {dl}: mihata", d, mh)
    check(f"delta {dl}: novak 3 cm", e_3, n3)
    check(f"delta {dl}: novak 14 cm", e_14, n14)

note("3.5 where the cadaver bed acts: a bed only distal of the arcade of Struthers fails")
d, _ = ulnar_mihata(lambda x: F_CADAVER if x >= S_STRUTHERS else 0.0)
check("f only distal of Struthers: mihata", d, "5.54")
(e_t, e_3, e_14), _, _ = ulnar_flexion(lambda x: F_CADAVER if x >= S_STRUTHERS else 0.0)
check("f only distal of Struthers: novak 14 cm", e_14, "8.20")

note("3.6 sensitivity to the ulnar nerve's distance from the axis: 13.3 mm (R18a 5, the annotation's")
note("    lever) instead of round 1's 9.74 mm posterior offset")
r_keep = r_ulnar
r_ulnar = 13.3
d, _ = ulnar_mihata(const(F_CADAVER))
check("r 13.3: mihata", d, "9.03")
(e_t, e_3, e_14), _, _ = ulnar_flexion(const(F_CADAVER))
check("r 13.3: novak 3 cm", e_3, "10.80")
check("r 13.3: novak 14 cm", e_14, "2.74")
(n2,), _, _ = ulnar_flexion(const(F_CADAVER), start=0.0, end=120.0, sites=(20.0,))
check("r 13.3: nagashima2021 2 cm", n2, "9.66")
r_ulnar = r_keep

arith.summary()
