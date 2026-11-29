"""R36a: the "computed here" arithmetic of reports/r36a-elbow-ligaments.md.

Inputs are printed numbers typed in beside their registry ids and read depths; model numbers are
read from models/arm/ligament-build-report.md and the specs (named beside each). Pooling is the
subject-weighted mean with the pooled SD that keeps the spread between groups:
SD^2 = [sum (n_i - 1) s_i^2 + sum n_i (m_i - M)^2] / (N - 1).
Run: python3 -I tools/research/r36a/r36a_arithmetic.py
"""
import math
import os
import statistics as st
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
from arith import check, note, summary  # noqa: E402


def pool(groups):
    """groups: list of (n, mean, sd). Returns (N, mean, pooled sd including between-group spread)."""
    n_tot = sum(n for n, _, _ in groups)
    m = sum(n * mu for n, mu, _ in groups) / n_tot
    ss = sum((n - 1) * s * s + n * (mu - m) ** 2 for n, mu, s in groups)
    return n_tot, m, math.sqrt(ss / (n_tot - 1))


# 1. reynolds2024 (full, PMC11333415), Table 1: mechanical stiffness of the native anterior bundle
# (stress over marker strain, distraction to 100 N), Pa, 11 fresh-frozen male arms, 46 +/- 11 y.
mech = {30: [8.21e7, 8.12e7, 1.02e8, 9.85e7, 1.91e8, 5.46e7, 2.86e8, 2.86e7, 1.40e8, 3.53e7, 8.55e7],
        60: [1.00e8, 7.92e7, 1.21e8, 1.06e8, 1.10e8, 5.97e7, 2.20e8, 4.31e7, 9.96e7, 6.28e7, 5.41e7],
        90: [9.69e7, 6.77e7, 1.29e8, 9.24e7, 1.35e8, 7.59e7, 2.29e8, 6.32e7, 5.94e7, 3.17e7, 4.24e7]}
mpa = {a: [x / 1e6 for x in v] for a, v in mech.items()}
check("reynolds2024 30 deg mean (MPa)", st.mean(mpa[30]), "107.7")
check("reynolds2024 30 deg SD (MPa)", st.stdev(mpa[30]), "74.9")
check("reynolds2024 60 deg mean (MPa)", st.mean(mpa[60]), "96.0")
check("reynolds2024 60 deg SD (MPa)", st.stdev(mpa[60]), "48.6")
check("reynolds2024 90 deg mean (MPa)", st.mean(mpa[90]), "93.0")
check("reynolds2024 90 deg SD (MPa)", st.stdev(mpa[90]), "55.5")
check("reynolds2024 90 deg median (MPa)", st.median(mpa[90]), "75.9")
per = [st.mean([mpa[a][i] for a in mpa]) for i in range(11)]
E_r, sd_r = st.mean(per), st.stdev(per)
check("reynolds2024 per-specimen mean over 30/60/90 (MPa)", E_r, "98.9")
check("reynolds2024 per-specimen SD (MPa)", sd_r, "57.6")

# 2. Derived structural stiffness: reynolds2024's modulus over the model body's section and length.
# ligament-spec.toml mcl_anterior_bundle: thickness 1.9 mm, middle width 4.8 mm (ikezu2020);
# length 21.1 mm (labott2018, the length behind 72.3 N/mm in elbow-spec.toml).
A_ab, L_ab = 1.9 * 4.8, 21.1
check("model anterior bundle middle section (mm2)", A_ab, "9.12")
k_r = E_r * A_ab / L_ab
k_r_sd = sd_r * A_ab / L_ab
check("derived AB stiffness from reynolds2024 modulus (N/mm)", k_r, "42.7")
check("its SD (N/mm)", k_r_sd, "24.9")
check("model target 72.3 N/mm above it (SD)", (72.3 - k_r) / k_r_sd, "1.2")
# smith2019 linear modulus (mean 23.2 +/- 23.2 MPa via huang2023 Table 1, full) on the same section:
check("derived AB stiffness from smith2019 mean modulus (N/mm)", 23.2 * A_ab / L_ab, "10.0")

# 3. Model fibre slope against tissue moduli (not like for like: see report section 1.3).
# ligament-build-report.md: law fibres' mean slope 412 MPa between strains 0.07 and 0.10; AB factor 2.2424.
E_model = 412 * 2.2424
check("model AB fibre tangent modulus, 7-10 % (MPa)", E_model, "924")
check("model AB fibre modulus over reynolds2024 mean (ratio)", E_model / E_r, "9.3")

# 4. Failure strain of the native anterior bundle.
paletta = (10, 0.087, 0.042)   # looney2026 Table 3 (full, secondary) = paletta2006 abstract; at max moment
jordan = (11, 0.077, 0.019)    # jordan2021thesis (abstract): failure stretch 1.077 +/- 0.019, tensile
andrews = (5, 0.1196, 0.0651)  # andrews2001 (abstract), strain gauge, at failure
N2, m2, s2 = pool([paletta, jordan])
check("pooled AB failure strain, paletta + jordan, N", N2, "21")
check("pooled AB failure strain, paletta + jordan, mean", m2, "0.0818")
check("pooled AB failure strain, paletta + jordan, SD", s2, "0.0316")
N3, m3, s3 = pool([paletta, jordan, andrews])
check("pooled with andrews2001 (abstract), mean", m3, "0.0890")
check("pooled with andrews2001 (abstract), SD", s3, "0.0413")
check("model failure_strain.medial 0.087 against the pooled two (SD)", (0.087 - m2) / s2, "0.17")
note("ligament-spec.toml law: fibres straighten at lambda* 1.062 (toe 6.2 %), so the pooled failure strain")
check("leaves this much linear-region strain before failure (%)", 100 * (m2 - 0.062), "2.0")
check("calibration window top (10 %) beyond pooled failure (SD)", (0.10 - m2) / s2, "0.58")

# 5. Failure load of the native anterior bundle.
regan = (8, 260.9, 71.3)        # regan1991 as quoted (vantrigt2021, full, secondary)
jordan_f = (11, 595.3, 201.9)   # jordan2022 / jordan2021thesis (abstracts)
Nf, mf, sf = pool([regan, jordan_f])
check("pooled AB failure load (N)", mf, "454.5")
check("pooled AB failure load SD (N)", sf, "231.1")
check("jordan above regan, in regan SDs", (595.3 - 260.9) / 71.3, "4.7")
check("jordan above regan, in jordan SDs", (595.3 - 260.9) / 201.9, "1.66")

# 6. Toe modulus: model matrix 6 C1 = 2.7 MPa against smith2019 means (huang2023 Table 1).
check("model 6 C1 against smith2019 AB toe 3.6 +/- 3.0 MPa (SD)", (6 * 0.45 - 3.6) / 3.0, "-0.30")
check("model 6 C1 against smith2019 PB toe 1.5 +/- 2.9 MPa (SD)", (6 * 0.45 - 1.5) / 2.9, "0.41")

# 7. Footprints. frangiamore2018 (full; 10 fresh-frozen male elbows, 54.1 y; mean and 95 % CI):
# SD from a 95 % CI of a mean of n = 10: half-width * sqrt(10) / t(0.975, 9), t = 2.262.
T9 = 2.262


def sd_ci(lo, hi, n=10, t=T9):
    return (hi - lo) / 2 * math.sqrt(n) / t


sd_ab_me = sd_ci(11.4, 14.5)
check("frangiamore2018 AB origin to medial epicondyle, SD (mm)", sd_ab_me, "2.17")
Na, ma, sa = pool([(10, 11.7, 1.4), (10, 12.9, sd_ab_me)])   # camp2018 (full), frangiamore2018
check("pooled AB origin to medial epicondyle, mean (mm)", ma, "12.3")
check("pooled AB origin to medial epicondyle, SD (mm)", sa, "1.88")
# Model (models/arm/elbow-report.md): AB origin 11.2 mm from the epicondyle landmark, 9.9 distal, 4.2 lateral.
check("model AB origin against frangiamore2018 total (SD)", (11.2 - 12.9) / sd_ab_me, "-0.78")
sd_ab_lat = sd_ci(6.6, 9.1)
check("model AB origin lateral offset 4.2 against frangiamore2018 7.8 mm (SD)", (4.2 - 7.8) / sd_ab_lat, "-2.06")
check("model AB origin distal offset 9.9 against frangiamore2018 8.5 mm (SD)", (9.9 - 8.5) / sd_ci(6.9, 10.0), "0.65")
# PB origin relative to AB origin from frangiamore2018's mean components (anterior, distal, lateral):
ab_c, pb_c = (5.5, 8.5, 7.8), (2.4, 7.2, 9.5)
d_pb_ab = math.dist(ab_c, pb_c)
check("derived PB-AB humeral centre spacing from mean components (mm)", d_pb_ab, "3.8")
check("model spacing 5.2 mm against camp2018 5.4 +/- 0.9 (SD)", (5.2 - 5.4) / 0.9, "-0.22")
# Model PB origin relative to AB origin along the humerus (elbow-report.md: proximal +1.5 and -1.1 mm):
check("model PB origin distal of AB origin (mm)", 1.5 - (-1.1), "2.6")
check("frangiamore2018 PB origin distal of AB origin (mm; negative = proximal)", 7.2 - 8.5, "-1.3")
# PB ulnar footprint (Table 5 totals; frame-independent distances):
sd_pb_ol = sd_ci(11.4, 18.9)
check("frangiamore2018 PB ulnar centre to olecranon tip, SD (mm)", sd_pb_ol, "5.24")
check("model PB insertion 11.8 mm from olecranon tip against 15.2 (SD)", (11.8 - 15.2) / sd_pb_ol, "-0.65")
pb_ins, sublime = (-13.6, 1.3, -15.8), (-1.6, -16.6, -22.9)   # elbow-report.md, elbow-centre frame
d_model = math.dist(pb_ins, sublime)
check("model PB insertion to sublime tubercle (mm)", d_model, "22.7")
sd_pb_st = sd_ci(22.8, 26.6)
check("against frangiamore2018 24.7 mm (SD)", (d_model - 24.7) / sd_pb_st, "-0.76")
sd_pb_area = sd_ci(13.6, 23.4)
check("frangiamore2018 PB ulnar area SD (mm2)", sd_pb_area, "6.85")
Np, mp, sp = pool([(28, 10.8, 2.3), (10, 15.8, 6.0), (10, 18.5, sd_pb_area)])  # ikezu2020, camp2018, frangiamore2018
check("pooled PB ulnar area, mean (mm2)", mp, "13.4")
check("pooled PB ulnar area, SD (mm2)", sp, "5.45")
check("model 10.8 mm2 (ikezu2020) against pooled (SD)", (10.8 - mp) / sp, "-0.49")
Nh, mh, sh = pool([(28, 18.7, 3.5), (10, 25.9, 10.0), (10, 17.6, sd_ci(14.7, 20.6))])
check("pooled PB humeral area, mean (mm2)", mh, "20.0")
check("pooled PB humeral area, SD (mm2)", sh, "6.25")
check("AB ulnar area: camp2018 against frangiamore2018 (difference, mm2)", 187.6 - 66.4, "121.2")
check("frangiamore2018 AB humeral area SD (mm2)", sd_ci(14.9, 19.1), "2.94")
check("model AB humeral area 32.3 (camp2018) against frangiamore2018 17.0 (SD)", (32.3 - 17.0) / sd_ci(14.9, 19.1), "5.2")
check("frangiamore2018 AB ulnar area SD (mm2)", sd_ci(54.0, 78.7), "17.3")
# Pooled with ikezu2020 (44 type-I bundles, embalmed; 24.8 +/- 8.5 and 79.9 +/- 21.2 mm2) and camp2018.
_, m_abh, s_abh = pool([(10, 32.3, 6.8), (44, 24.8, 8.5), (10, 17.0, sd_ci(14.9, 19.1))])
check("pooled AB humeral area, mean (mm2)", m_abh, "24.8")
check("pooled AB humeral area, SD (mm2)", s_abh, "8.7")
check("model 32.3 mm2 against pooled (SD)", (32.3 - m_abh) / s_abh, "0.87")
_, m_abu, s_abu = pool([(10, 187.6, 47.3), (44, 79.9, 21.2), (10, 66.4, sd_ci(54.0, 78.7))])
check("pooled AB ulnar area, mean (mm2)", m_abu, "94.6")
check("pooled AB ulnar area, SD (mm2)", s_abu, "48.2")
check("model 187.6 mm2 against pooled (SD)", (187.6 - m_abu) / s_abu, "1.93")
_, m_fs, s_fs = pool([(10, 187.6, 47.3), (10, 66.4, sd_ci(54.0, 78.7))])
check("fresh-frozen digitiser series only (camp2018 + frangiamore2018), AB ulnar mean (mm2)", m_fs, "127.0")

# tokunaga2017 (full; 35 formalin-fixed limbs, LUCL in 33): LUCL ulnar insertion width 9.0 +/- 2.8 mm.
Nl, ml, sl = pool([(54, 14.77, 7.15), (33, 9.0, 2.8)])   # noriego2023 (full), tokunaga2017
check("pooled LUCL ulnar insertion width, mean (mm)", ml, "12.58")
check("pooled LUCL ulnar insertion width, SD (mm)", sl, "6.51")
check("model 14.77 mm against pooled (SD)", (14.77 - ml) / sl, "0.34")
check("tokunaga2017 humeral centre offset from capitellum centre (mm)", math.hypot(0.37, 0.75), "0.84")

summary()
