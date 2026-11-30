"""LG1: the pooled ligament values the elbow model now uses (reports/ligaments-lg1.md).

Every input is a printed number from a registry source read as stated in R36a
(reports/r36a-elbow-ligaments.md) or the parameter register; this script only pools them.

Pooling, as R36a: each source is a group (n, mean, SD). The owner's rule (2026-11-29) is that an
average across subjects weights the sexes equally, not by n. A source that reports its subjects'
sex but not its values by sex is taken to give every subject the source's mean; each subject then
weighs 1 / (2 n_sex) of the part of the pool whose sex is known, so that men and women carry
half each, and a source whose subjects' sex is not reported keeps its own share n / N. When no
woman (or no man) of known sex is in the pool the sexes cannot be balanced and the plain
subject-weighted mean is used; the script says so. The pooled SD keeps the spread between
groups, with each subject's weight:

  SD^2 = N / (N - 1) * sum_i w_i [s_i^2 (n_i - 1) / n_i + (m_i - M)^2] / sum_i w_i,

which is R36a's formula when every w_i = n_i.

A 95 % CI of a mean of 10 is turned into an SD as half-width * sqrt(10) / 2.262 (R36a).
Run: python3 -I tools/research/lg1/lg1_pooling.py
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "r14"))
from arith import check, note, summary  # noqa: E402

T9 = 2.262


def sd_ci(lo, hi, n=10, t=T9):
    return (hi - lo) / 2 * math.sqrt(n) / t


def pool(groups, balance=True):
    """groups: list of dicts with n, m, s, and male, female (None when not reported).

    Returns (N, mean, sd, weights) with weights summing to N."""
    n_tot = sum(g["n"] for g in groups)
    known = [g for g in groups if g["male"] is not None]
    males = sum(g["male"] for g in known)
    females = sum(g["female"] for g in known)
    if balance and males > 0 and females > 0:
        n_known = sum(g["n"] for g in known)
        w = []
        for g in groups:
            if g["male"] is None:
                w.append(g["n"])
            else:
                w.append(n_known * (g["male"] / (2 * males) + g["female"] / (2 * females)))
    else:
        w = [g["n"] for g in groups]
    m = sum(wi * g["m"] for wi, g in zip(w, groups)) / sum(w)
    ss = sum(wi * (g["s"] ** 2 * (g["n"] - 1) / g["n"] + (g["m"] - m) ** 2) for wi, g in zip(w, groups))
    sd = math.sqrt(n_tot / (n_tot - 1) * ss / sum(w))
    return n_tot, m, sd, w


def group(n, m, s, male=None, female=None):
    return {"n": n, "m": m, "s": s, "male": male, "female": female}


# 1. Anterior bundle footprints (gap 19; task 1).
#   camp2018 (full): 10 fresh-frozen elbows, 58.5 y, FARO digitiser; sex not reported (Methods
#     re-read 2026-11-29 on Europe PMC PMC5888833: no sex or side). Humeral 32.3 +/- 6.8, ulnar
#     187.6 +/- 47.3 mm2 (Table 1).
#   ikezu2020 (full): 44 type-I anterior bundles of 56 embalmed sides (36 M, 20 F), 82 y, MicroScribe.
#     Table 2: every type-II form is male, and the AB's type II is 21.4 % of 56 = 12 sides, so the
#     44 measured are 24 male and 20 female sides (derived). Humeral 24.8 +/- 8.5, ulnar 79.9 +/- 21.2.
#   frangiamore2018 (full): 10 fresh-frozen male elbows, 54.1 y, Romer digitiser. Humeral 17.0
#     (14.9-19.1), ulnar 66.4 (54.0-78.7) mm2 (Table 2; mean, 95 % CI).
check("ikezu2020 type-II anterior bundles, sides (all male)", 0.214 * 56, "12.0", tol=0.05)
ikezu_ab_m, ikezu_ab_f = 36 - 12, 20
check("ikezu2020 type-I anterior bundles measured, male sides", ikezu_ab_m, "24")

hum = [group(10, 32.3, 6.8), group(44, 24.8, 8.5, ikezu_ab_m, ikezu_ab_f),
       group(10, 17.0, sd_ci(14.9, 19.1), 10, 0)]
uln = [group(10, 187.6, 47.3), group(44, 79.9, 21.2, ikezu_ab_m, ikezu_ab_f),
       group(10, 66.4, sd_ci(54.0, 78.7), 10, 0)]
N, m, s, w = pool(hum, balance=False)
check("AB humeral area, subject-weighted (R36a), mean", m, "24.8")
check("AB humeral area, subject-weighted (R36a), SD", s, "8.7")
N, m, s, w = pool(uln, balance=False)
check("AB ulnar area, subject-weighted (R36a), mean", m, "94.6")
check("AB ulnar area, subject-weighted (R36a), SD", s, "48.2")
N, m_h, s_h, w = pool(hum)
check("weight of camp2018 (sex not reported)", w[0], "10.00")
check("weight of ikezu2020 (24 M, 20 F sides), sexes balanced", w[1], "46.06")
check("weight of frangiamore2018 (10 M), sexes balanced", w[2], "7.94")
check("AB humeral area, sexes weighted equally, mean (mm2)", m_h, "25.0")
check("AB humeral area, sexes weighted equally, SD (mm2)", s_h, "8.7")
N, m_u, s_u, w = pool(uln)
check("AB ulnar area, sexes weighted equally, mean (mm2)", m_u, "95.1")
check("AB ulnar area, sexes weighted equally, SD (mm2)", s_u, "48.0")
check("old ulnar 187.6 against it (SD)", (187.6 - m_u) / s_u, "1.93")
check("old humeral 32.3 against it (SD)", (32.3 - m_h) / s_h, "0.84")
# The body lays each footprint as a patch as wide as the band's end (ligament-spec.toml widths
# 3.9 mm at the origin and 6.5 mm at the insertion) and as long as area over width:
check("ulnar patch length at 95.1 mm2 over 6.5 mm (mm)", 95.1 / 6.5, "14.6")
check("humeral patch length at 25.0 mm2 over 3.9 mm (mm)", 25.0 / 3.9, "6.4")
check("line model origin disc radius at 25.0 mm2 (mm)", math.sqrt(25.0 / math.pi), "2.82")
check("its band origins 4/(3 pi) r either side of centre (mm)", 4 / (3 * math.pi) * math.sqrt(25.0 / math.pi), "1.20")
check("the same at 32.3 mm2 before (mm)", 4 / (3 * math.pi) * math.sqrt(32.3 / math.pi), "1.36")

# 2. Posterior bundle ulnar footprint (gap 11). ikezu2020 measured 28 type-I posterior bundles;
#   type II (all male) is 23.2 % and type III (sex not stated) 26.8 % of 56, so the 28 cannot be
#   split by sex: the plain subject-weighted mean is used (as R36a).
#   camp2018 15.8 +/- 6.0 (sex not reported); frangiamore2018 18.5 (13.6-23.4), 10 M.
pb = [group(28, 10.8, 2.3), group(10, 15.8, 6.0), group(10, 18.5, sd_ci(13.6, 23.4), 10, 0)]
N, m_pb, s_pb, w = pool(pb)
note("posterior bundle: no woman of known sex in the pool; subject-weighted")
check("PB ulnar area, mean (mm2)", m_pb, "13.4")
check("PB ulnar area, SD (mm2)", s_pb, "5.45")
# Its humeral footprint: ikezu2020 18.7 +/- 3.5, camp2018 25.9 +/- 10.0, frangiamore2018 17.6 (14.7-20.6).
pbh = [group(28, 18.7, 3.5), group(10, 25.9, 10.0), group(10, 17.6, sd_ci(14.7, 20.6), 10, 0)]
N, m_pbh, s_pbh, w = pool(pbh)
check("PB humeral area, mean (mm2)", m_pbh, "20.0")
check("PB humeral area, SD (mm2)", s_pbh, "6.25")

# 3. Anterior bundle origin from the medial epicondyle (gap 19): camp2018 11.7 +/- 1.4 (sex not
#   reported), frangiamore2018 12.9 (11.4-14.5), 10 M. No woman of known sex: subject-weighted.
org = [group(10, 11.7, 1.4), group(10, 12.9, sd_ci(11.4, 14.5), 10, 0)]
N, m_o, s_o, w = pool(org)
check("AB origin to medial epicondyle, mean (mm)", m_o, "12.3")
check("AB origin to medial epicondyle, SD (mm)", s_o, "1.88")

# 4. LUCL ulnar insertion width (gap 4): noriego2023 54 fresh-frozen limbs, 74.6 y, sex not
#   recorded, 14.77 +/- 7.15 mm; tokunaga2017 33 embalmed limbs of 35 (18 M, 17 F; the two without
#   a LUCL not identified by sex), 9.0 +/- 2.8 mm. Only one source has sex, and it is balanced
#   (18:17), so the sexes cannot shift the pool: subject-weighted.
lucl = [group(54, 14.77, 7.15), group(33, 9.0, 2.8)]
N, m_l, s_l, w = pool(lucl, balance=False)
check("LUCL ulnar insertion width, mean (mm)", m_l, "12.58")
check("LUCL ulnar insertion width, SD (mm)", s_l, "6.51")

# 5. Anterior bundle failure strain (gap 1): paletta2006 (via looney2026) 0.087 +/- 0.042, n 10,
#   sex not reported; jordan2021thesis (abstract) 0.077 +/- 0.019, n 11, sex not in the abstract.
fs = [group(10, 0.087, 0.042), group(11, 0.077, 0.019)]
N, m_f, s_f, w = pool(fs)
check("AB failure strain, mean", m_f, "0.0818")
check("AB failure strain, SD", s_f, "0.0316")
# The seated posterior-bundle fan's failure strain is R14l's derived 1.08 times the AB's:
check("PB fan failure strain, 1.08 x pooled AB (derived)", 1.08 * 0.082, "0.089")
# The calibration window's top against the pooled failure strain:
check("old window top 10 % beyond pooled failure (SD)", (0.10 - m_f) / s_f, "0.58")
check("new window top 7 % below pooled failure (SD)", (0.07 - m_f) / s_f, "-0.37")

# 6. Anterior bundle stiffness (task 2): reynolds2024's per-specimen secant modulus (stress over
#   marker strain to 100 N), 98.9 +/- 57.6 MPa, 11 fresh-frozen arms of male donors, 46 +/- 11 y
#   (R36a), over the model body's middle section (1.9 x 4.8 mm, ikezu2020) and 21.1 mm (labott2018).
A, L = 1.9 * 4.8, 21.1
k = 98.9 * A / L
k_sd = 57.6 * A / L
check("derived AB stiffness (N/mm)", k, "42.7")
check("its SD (N/mm)", k_sd, "24.9")
check("each of the line model's two bands (N/mm)", 42.7 / 2, "21.35")
check("sensitivity: minus one SD (N/mm)", k - k_sd, "17.9")
check("sensitivity: plus one SD (N/mm)", k + k_sd, "67.6")
check("old 72.3 N/mm against it (SD)", (72.3 - k) / k_sd, "1.2")
# What the same modulus implies at 100 N on the model's section (not like for like: reynolds2024's
# own section is not printed):
check("strain at 100 N on the model's section (%)", 100 * (100 / A) / 98.9, "11.1")
# The pooled failure load and strain give a secant to failure far above 42.7 N/mm:
check("secant to failure, pooled load 454.5 N over 8.18 % of 21.1 mm (N/mm)", 454.5 / (0.0818 * L), "263")
check("the same with regan1991's 260.9 N and 8.7 % (N/mm)", 260.9 / (0.087 * L), "142")
check("section reynolds2024 would need for 100 N at 5 % strain (mm2)", 100 / (98.9 * 0.05), "20.2")
# potau2026's calliper thickness of the excised fresh bundle (3.3 mm) on the same 4.8 mm width:
check("excised-thickness section (mm2)", 3.3 * 4.8, "15.8", tol=0.05)
check("strain at 100 N on it (%)", 100 * (100 / (3.3 * 4.8)) / 98.9, "6.4")

summary()
