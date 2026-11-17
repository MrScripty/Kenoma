"""R14d (r14d-tendon-viscoelasticity.md): every "computed here" number, recomputed.

Cleaned from the round's scratch `calc2.py` (numpy; its NNLS by enumerating support sets) and
ported to the standard library, with the report's other hand arithmetic added (Kramers-Kronig
check, Thelen tendon energy, stiffening and relaxation of the recommended branches, Voigt
comparisons). Inputs are the printed values the report quotes, by source id.

- 3.1: hysteresis h -> loss tangent, tan delta = 2 h / pi (linear material cycled from zero);
  pollock1994 H = 8.89 M^-0.03 % at 70 kg.
- 3.3: Fung's box-spectrum QLV of huang2009 (Table 1: C, tau1, tau2 per temperature):
  G''/G_inf = C [atan(w tau2) - atan(w tau1)], G'/G_inf = 1 + C/2 ln[(1 + w^2 tau2^2)/(1 + w^2 tau1^2)],
  and the relaxation G(t) = (1 + C int exp(-t/tau) dln tau) / (1 + C ln(tau2/tau1)).
- 9.2: a Prony spectrum, tau one per decade 1 ms - 10 s, weights g_i (fraction of the
  instantaneous modulus) by non-negative least squares on E'' = 0.05 E' over 60 log-spaced
  frequencies 0.1-30 Hz; E' = 1 - sum g_i / (1 + w^2 tau_i^2), E'' = sum g_i w tau_i / (1 + w^2 tau_i^2).

Command:  python3 -I tools/research/r14/r14d_tendon_viscoelasticity.py      (about 5 s)
Expected: the calc2.py listing (hysteresis conversions, Huang table, Prony g 0.0733 0.0655
0.0605 0.0610 0.0275, its tan delta and E' table, Voigt equivalents, Brum, Cortes, Ristaniemi,
Grega), then the checks; every check "ok" except the MISMATCH lines in tools/research/r14/README.md.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, note, summary  # noqa: E402
from linalg import nnls  # noqa: E402

HUANG = {17: (0.089, 2.07e-3, 426), 22: (0.093, 1.75e-3, 330), 27: (0.107, 2.52e-3, 401),
         32: (0.112, 1.87e-3, 381), 37: (0.143, 2.3e-3, 325), 42: (0.165, 1.92e-3, 371)}
TAUS = [1e-3, 1e-2, 1e-1, 1.0, 10.0]


def qlv_tand(C, t1, t2, f):
    w = 2 * math.pi * f
    gpp = C * (math.atan(w * t2) - math.atan(w * t1))
    gp = 1 + C / 2 * math.log((1 + (w * t2) ** 2) / (1 + (w * t1) ** 2))
    return gpp / gp


def qlv_relax(C, a, b, t, n=20001):
    """Fraction of the instantaneous stress left at time t (trapezoid over ln tau)."""
    la, lb = math.log(a), math.log(b)
    hstep = (lb - la) / (n - 1)
    vals = [math.exp(-t / math.exp(la + i * hstep)) for i in range(n)]
    integral = hstep * (sum(vals) - 0.5 * (vals[0] + vals[-1]))
    return (1 + C * integral) / (1 + C * math.log(b / a))


def prony_fit(target=0.05):
    fs = [10 ** (-1 + (math.log10(30) + 1) * i / 59) for i in range(60)]
    A = [[(w * t) / (1 + (w * t) ** 2) + target / (1 + (w * t) ** 2) for t in TAUS]
         for w in (2 * math.pi * f for f in fs)]
    g, _ = nnls(A, [target] * len(fs))
    return g, fs


def prony_e(g, f):
    w = 2 * math.pi * f
    ep = 1 - sum(gi / (1 + (w * t) ** 2) for gi, t in zip(g, TAUS))
    epp = sum(gi * w * t / (1 + (w * t) ** 2) for gi, t in zip(g, TAUS))
    return ep, epp


def main():
    print("-- 3.1 hysteresis -> loss tangent (tan delta = 2 h / pi)")
    for h in [0.05, 0.07, 0.078, 0.10, 0.11, 0.19, 0.222, 0.26, 0.339, 0.54]:
        print(f"   h={h:.3f} tan_d={2 * h / math.pi:.4f}")
    conv = [("peltonen2013 5 %", 5, "0.032"), ("ker1981 7 %", 7, "0.045"), ("bennett1986 6 %", 6, "0.038"),
            ("bennett1986 11 %", 11, "0.070"), ("pollock1994 7.8 %", 7.8, "0.050"), ("maganaris2000 19 %", 19, "0.12"),
            ("maganaris2002 18 %", 18, "0.11"), ("lichtwark2005 17 %", 17, "0.11"), ("lichtwark2005 35 %", 35, "0.22"),
            ("kubo2002scand 22.2 %", 22.2, "0.14"), ("kubo2003 men 18.7 %", 18.7, "0.12"),
            ("kubo2003 women 11.1 %", 11.1, "0.071"), ("kubo2002jap 19.9 %", 19.9, "0.13"),
            ("kubo2002jap 12.5 %", 12.5, "0.080")]
    for label, h, p in conv:
        check(label, 2 * h / 100 / math.pi, p)
    check("tan delta = 0.637 h", 2 / math.pi, "0.637")
    check("pollock1994 H at 70 kg, %", 8.89 * 70 ** -0.03, "7.8")

    print("-- 3.3 QLV of huang2009 in the band")
    for T, (C, a, b) in HUANG.items():
        print(f"   Huang {T} C {C}: tan_d at 0.1, 1, 10, 30 Hz " +
              " ".join(f"{qlv_tand(C, a, b, f):.4f}" for f in (0.1, 1, 10, 30)) +
              f"; stress left at 100 s {qlv_relax(C, a, b, 100.0):.3f}, at 1800 s {qlv_relax(C, a, b, 1800.0):.3f}")
    for T, row, left in ((22, ("0.097", "0.085", "0.071", "0.058"), ("0.51", "0.47")),
                         (37, ("0.127", "0.107", "0.084", "0.065"), ("0.42", "0.37"))):
        C, a, b = HUANG[T]
        for f, p in zip((0.1, 1, 10, 30), row):
            check(f"huang2009 {T} C tan delta at {f} Hz", qlv_tand(C, a, b, f), p)
        check(f"huang2009 {T} C stress left at 100 s", qlv_relax(C, a, b, 100.0), left[0])
        check(f"huang2009 {T} C stress left at 1800 s", qlv_relax(C, a, b, 1800.0), left[1])
    check("C ratio 37/22 C", 0.143 / 0.093, "1.54")
    check("tan delta ratio 37/22 C at 10 Hz", qlv_tand(*HUANG[37], 10) / qlv_tand(*HUANG[22], 10), "1.19")
    lost22, lost37 = 1 - qlv_relax(*HUANG[22], 1800.0), 1 - qlv_relax(*HUANG[37], 1800.0)
    check("stress lost in 30 min, 22 C, % (9.1 table: 37-53 %)", 100 * lost22, "53")
    check("stress lost in 30 min, 37 C, % (9.1 table: 37-53 %)", 100 * lost37, "37")
    note(f"1 - G(1800 s) is {100 * lost22:.0f} % at 22 C and {100 * lost37:.0f} % at 37 C; the table's 37 % "
         "is the stress *left* at 37 C, so the lost range is 53-63 %")
    for T, (C, _, _) in HUANG.items():
        check(f"huang2009 printed fit C = 0.0021 exp(0.089 T) + 0.08 at {T} C", 0.0021 * math.exp(0.089 * T) + 0.08,
              f"{C:.3f}", tol=0.008)

    print("-- 3.2 consistency check (constant loss: E' ~ w^n, tan delta = tan(pi n / 2))")
    e01, e05, e1 = 115.77, 119.38, 120.45  # ristaniemi2018 Table 1, MPa
    check("ristaniemi2018 modulus factor per decade", e1 / e01, "1.040")
    n = math.log10(e1 / e01)
    check("n (0.1 -> 1 Hz)", n, "0.0172")
    check("implied tan delta (0.1 -> 1 Hz)", math.tan(math.pi * n / 2), "0.027")
    n5 = math.log(e05 / e01) / math.log(5)
    check("implied tan delta (0.1 -> 0.5 Hz)", math.tan(math.pi * n5 / 2), "0.030")
    for f, d, p in ((0.1, 3.8, "0.066"), (0.5, 4.4, "0.077"), (1, 5.2, "0.091")):
        check(f"ristaniemi2018 tan({d} deg) at {f} Hz", math.tan(math.radians(d)), p)
    check("4 ms delay, extra phase from 0.1 to 1 Hz, deg", 360 * 0.004 * (1 - 0.1), "1.4")
    note("4 ms gives 1.3 deg; the measured rise of 1.4 deg needs 4.3 ms")
    nk = 2 / math.pi * math.atan(0.045)
    check("ker1981 tan delta 0.045: modulus rise per decade, %", 100 * (10 ** nk - 1), "7")
    check("over 0.22-11 Hz, %", 100 * ((11 / 0.22) ** nk - 1), "12")

    print("-- 4 and table 4: matrix and in vivo shear")
    for eta, mu, p in ((1.7, 473e3, None), (4, 1537e3, "0.008"), (4, 473e3, "0.027")):
        v = eta * 2 * math.pi * 500 / mu
        if p:
            check(f"brum2014 tan delta at 500 Hz (eta {eta}, mu {mu / 1e3:.0f} kPa)", v, p)
        else:
            print(f"         brum2014 tan delta at 500 Hz (eta {eta}, mu {mu / 1e3:.0f} kPa): {v:.4f}")
    lo = 1.7 * 2 * math.pi * 500 / 1537e3
    check("brum2014 lowest combination (eta 1.7, mu 1537 kPa)", lo, "0.008")
    note(f"the printed 0.008-0.027 (summary: 0.01-0.03) leaves out eta 1.7 with mu 1537 kPa, {lo:.4f}")
    for f, p in ((200, "1.1"), (600, "3.4")):
        check(f"cortes2015 Voigt tan delta at {f} Hz", 64.6 * 2 * math.pi * f / 71.7e3, p)

    print("-- 2: the present model and what along-fibre damping would change")
    check("P9 tendon matrix eta, Pa s", 0.045 * 5e4 / (2 * math.pi * 13.4), "26.7")
    eps_toe, ftoe, ktoe = 0.0298, 0.33, 3.0  # Thelen toe: F = F_toe (exp(k e/e_toe) - 1)/(exp(k) - 1)
    w_toe = ftoe * eps_toe * (1 / ktoe - 1 / (math.exp(ktoe) - 1))
    check("Thelen toe energy per F0 Ls at a third of F0", w_toe, "0.00276")
    W = 624 * 0.215 * w_toe
    check("energy stored in BIClong's tendon, J", W, "0.37")
    check("loss per cycle at 7 %, J", 0.07 * W, "0.026")
    check("all flexors, 0.1 J against 0.43 J of matrix loss, %", 100 * 0.1 / 0.43, "20", tol=5)
    check("0.1 J against 13.4 J of fibre work, % (under 1)", 100 * 0.1 / 13.4, "0.75", tol=0.25)

    print("-- 3.4 grega2020 aponeurosis Prony as a complex modulus")
    gA, tA = [0.423, 0.130, 0.0978], [0.551, 8.86, 100]
    for f, p in ((0.01, "0.18"), (0.1, "0.25"), (1, "0.12"), (13.4, "0.009")):
        w = 2 * math.pi * f
        ep = 1 - sum(g / (1 + (w * t) ** 2) for g, t in zip(gA, tA))
        epp = sum(g * w * t / (1 + (w * t) ** 2) for g, t in zip(gA, tA))
        check(f"grega2020 tan delta at {f} Hz", epp / ep, p)

    print("-- 9.2 the recommended spectrum")
    g, fs = prony_fit()
    print("   Prony g: " + " ".join(f"{x:.4f}" for x in g) + f"  sum {sum(g):.4f}")
    for x, p in zip(g, ("0.0733", "0.0655", "0.0605", "0.0610", "0.0275")):
        check("Prony weight", x, p)
    for x, p in zip(g, ("0.073", "0.066", "0.061", "0.061", "0.028")):
        check("Prony weight as in the summary", x, p)
    tds = [prony_e(g, f)[1] / prony_e(g, f)[0] for f in fs]
    check("tan delta ripple 0.1-30 Hz, min", min(tds), "0.047")
    check("tan delta ripple 0.1-30 Hz, max", max(tds), "0.053")
    for f, pt, pe in ((0.1, "0.048", "0.757"), (1, "0.051", "0.817"), (3, "0.049", "0.850"), (13.4, "0.052", "0.888"),
                      (30, "0.048", "0.915"), (100, "0.047", "0.946"), (1000, "0.013", "0.998")):
        ep, epp = prony_e(g, f)
        check(f"tan delta at {f} Hz", epp / ep, pt)
        check(f"E'/E_inst at {f} Hz", ep, pe)
    check("relaxed fraction 1 - sum g", 1 - sum(g), "0.712")
    gs = [0.9 * x for x in g]  # scaled to tan delta 0.045
    rel = 1 - sum(gs)
    for f, p in ((0.1, "1.05"), (1, "1.13"), (13.4, "1.21")):
        check(f"E'/relaxed tangent at {f} Hz (tan delta 0.045)", prony_e(gs, f)[0] / rel, p)
    check("instantaneous / relaxed", 1 / rel, "1.35")
    check("softening if S_inf is the 1 Hz storage curve, %", 100 * (1 - 1 / 1.13), "11")
    check("T5: E'(13.4)/E'(1) at tan delta 0.045", prony_e(gs, 13.4)[0] / prony_e(gs, 1)[0], "1.077")
    check("T5: E'(13.4)/E'(1) at tan delta 0.05", prony_e(g, 13.4)[0] / prony_e(g, 1)[0], "1.087")

    # T4: ramp to 4 % in 0.4 s, hold; linear convolution with E(t) = E_inf + sum E0 g_i exp(-t/tau_i)
    tr = 0.4

    def stress(t):
        """Stress per (E0 x strain rate) during a ramp of duration tr followed by a hold."""
        s = (1 - sum(gs)) * min(t, tr)
        for gi, tau in zip(gs, TAUS):
            if t <= tr:
                s += gi * tau * (1 - math.exp(-t / tau))
            else:
                s += gi * tau * (math.exp(-(t - tr) / tau) - math.exp(-t / tau))
        return s

    peak = stress(tr)
    for t, p in ((1, "4.5"), (10, "9.1"), (100, "10.2")):
        check(f"T4: relaxed at {t} s, % of the stress at the end of the ramp", 100 * (1 - stress(t) / peak), p)
    note("reconstruction (ours): times counted from the start of the ramp; the report does not say")

    print("-- 9.2 fibre Kelvin-Voigt fallback")
    E = 1.2e9
    check("fibre eta for tan delta 0.05 at 13.4 Hz, MPa s", 0.05 * E / (2 * math.pi * 13.4) / 1e6, "0.71")
    check("its time constant, ms", 0.05 / (2 * math.pi * 13.4) * 1e3, "0.6")
    check("tuned at 13.4 Hz (0.045): loss at 1.3 Hz", 0.045 * 1.3 / 13.4, "0.0045", tol=0.00015)
    check("tuned at 13.4 Hz (0.045): loss at 1 kHz", 0.045 * 1000 / 13.4, "3.4")
    check("5 ms load rise (about 100 Hz): Voigt over Prony loss", (0.045 * 100 / 13.4) / (0.9 * prony_e(g, 100)[1] / prony_e(g, 100)[0]), "7", tol=1)
    note("reconstruction (ours): a 5 ms rise taken as about 100 Hz content")
    summary()


if __name__ == "__main__":
    main()
