"""R14g and R14g2 (r14g-membranes.md, r14g2-fascia-fibres-prestress.md): the hand arithmetic, recomputed.

Inputs are the printed measurements the reports quote, named by source id. The fibre-layout strains
and cot^4 table are r14g_prestrain.py; the septum widths are r14g_septum_width.py (their humerus
length, 309.35 mm, is used here for the lateral septum's span).

Command:  python3 -I tools/research/r14/r14g_arithmetic.py
Expected: every line "ok"; exit status 0. A "MISMATCH" line gives the recomputed value.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402

MMHG = 133.322e-6  # N/mm2

print("== R14g summary 2 and section 2.2: fascia stiffness per width")
check("composite 80 MPa x 0.6 mm, N/mm", 80 * 0.6, "48")
check("composite 80 MPa x 0.8 mm, N/mm", 80 * 0.8, "64")
check("across 8 MPa x 0.6 mm, N/mm", 8 * 0.6, "5", tol=0.5)
check("across 8 MPa x 0.8 mm, N/mm", 8 * 0.8, "6", tol=0.5)
check("szotek2024 S = k L0/w0 low, N/mm (9 x 15 / 5)", 9 * 15 / 5, "27")
check("szotek2024 S high, N/mm (12 x 15 / 5)", 12 * 15 / 5, "36")
check("szotek2024 across low, N/mm", 1 * 15 / 5, "3")
check("szotek2024 across high, N/mm", 2.5 * 15 / 5, "7.5")
check("szotek2024 S / 0.58 mm low, MPa", 27 / 0.58, "47")
check("szotek2024 S / 0.58 mm high, MPa", 36 / 0.58, "62")
check("bonaldi2023 E t, N/mm (102 x 0.68)", 102 * 0.68, "69")
check("bonaldi2023 E t low (55.7 x 0.68)", 55.7 * 0.68, "38")
check("bonaldi2023 E t high (191.9 x 0.68)", 191.9 * 0.68, "131")
check("arm anterior 80 x 0.60, N/mm", 80 * 0.60, "48")
check("arm posterior 80 x 0.80, N/mm", 80 * 0.80, "64")
check("forearm 80 x 0.71, N/mm", 80 * 0.71, "57")

print("== R14g summary 3 and section 2.1: the interosseous membrane")
E_eff = 43.5 * 42 / 136.2
check("carrillo2020 E_eff = k L / A, MPa", E_eff, "13.4")
check("secant at failure (187.9/136.2)/0.044, MPa", 187.9 / 136.2 / 0.044, "31")
check("fibre bundle over whole band (pfaeffle1996 608)", 608 / E_eff, "45", tol=1)
note(f"stabile2004 515 / 13.4 = {515 / E_eff:.1f}; the 'about 45' is pfaeffle1996's ratio")
check("model spread 950 / 13.4", 950 / 13.4, "70", tol=1)

print("== R14g section 1.1: strain rate")
check("szotek2024 5 mm/min on 15 mm, %/s", 5 / 60 / 15 * 100, "0.56")

print("== R14g section 2.3: lacertus force share bound and failure")
kT = 1200 * 23 / 66
check("distal biceps tendon k_T, N/mm", kT, "418")
kL_lo, kL_hi, kL_c = 44 * 9 / 62, 323 * 15 / 45, 100 * 12 / 53
check("lacertus k_L low, N/mm (44 MPa, 9 mm2, 62 mm)", kL_lo, "6.4")
check("lacertus k_L high, N/mm (323 MPa, 15 mm2, 45 mm)", kL_hi, "108")
check("lacertus k_L central, N/mm", kL_c, "23")
check("share low, %", 100 * kL_lo / (kL_lo + kT), "1.5")
check("share high, %", 100 * kL_hi / (kL_hi + kT), "20", tol=0.6)
check("share central, %", 100 * kL_c / (kL_c + kT), "5")
check("failure low, N (2 MPa x 9 mm2)", 2 * 9, "18")
check("failure high, N (12 MPa x 15 mm2)", 12 * 15, "180")
check("landa2009 repair gain, N", 250 - 158, "92")

print("== R14g section 2.4: prestrain from Laplace's law")
check("T at 10 mmHg, r 40 mm, N/mm", 10 * MMHG * 40, "0.053")
check("T at 13 mmHg, N/mm", 13 * MMHG * 40, "0.069")
check("hoop stress at 10 mmHg, t 0.7 mm, MPa", 10 * MMHG * 40 / 0.7, "0.08")
check("hoop stress at 13 mmHg, MPa", 13 * MMHG * 40 / 0.7, "0.10")
check("strain at 80 MPa, % (13 mmHg)", 100 * 13 * MMHG * 40 / 0.7 / 80, "0.1")
check("strain at 8 MPa, % (13 mmHg)", 100 * 13 * MMHG * 40 / 0.7 / 8, "1.2")

print("== R14g section 2.5: bending stiffness bounds")
check("matrix D = 6 C1 t^3 / 12, N mm", 1.8 * 0.7 ** 3 / 12, "0.05")
check("fibre D = 80 t^3 / 12, N mm", 80 * 0.7 ** 3 / 12, "2.3")
check("R12b's 102 MPa, N mm", 102 * 0.7 ** 3 / 12, "2.9")

print("== R14g2 table 2.2: biceps pressure per % MVC")
check("29.5 mmHg at 10 % MVC, mmHg per %", 29.5 / 10, "3", tol=0.5)
check("49 mmHg at 10 % MVC, mmHg per %", 49 / 10, "5", tol=0.5)
note(f"42 mmHg at 20 % MVC is {42 / 20:.1f} mmHg per %, below the printed 3-5")

print("== R14g2 section 4.2: lateral septum span")
check("0.40 to 0.95 of 309.35 mm, mm", 0.55 * 309.35, "170")

print("== R14g2 section 5.2: lacertus path from landa2009")
k = 16.36 - 13.8
check("paired stiffness difference, N/mm", k, "2.6")
check("secant 92 N / 15 mm, N/mm", 92 / 15, "6.1")
check("share 2.6 / 420.6, %", 100 * 2.6 / 420.6, "0.6")
check("share 6.1 / 424, %", 100 * 6.1 / 424, "1.4")
check("share in landa's own construct 2.6 / 16.36, %", 100 * k / 16.36, "16")
p = 669 * MMHG
check("669 mmHg in N/mm2", p, "0.089")
check("T = p R at 2 mm, N/mm", p * 2, "0.18")
check("T = p R at 6 mm, N/mm", p * 6, "0.54")
check("over 18 mm, low, N", p * 2 * 18, "3")
check("over 18 mm, high, N", p * 6 * 18, "10")

summary()
