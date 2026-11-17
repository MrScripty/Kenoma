"""R14j sections 1, 2.3 and 2.4: the Newmark family on one damped mode, against the exact oscillator.

Cleaned and merged from the round's scratch `r14j/spec.py`, `damped.py` and `rates.py`, ported
from numpy to the standard library (3 x 3 solve by elimination, eigenvalues as the roots of the
characteristic cubic by Durand-Kerner); the printed values are the same to the digits shown.

Model. One mode x'' + 2 zeta w x' + w^2 x = 0 stepped with the Newmark family in the variables
(x, h v, h^2 a), Omega = w h. Members: Bossak (alpha_m = (rho - 1)/(rho + 1)), Chung-Hulbert
generalised-alpha (alpha_m = (2 rho - 1)/(rho + 1), alpha_f = rho/(rho + 1)), HHT, trapezoidal;
gamma = 1/2 - alpha_m + alpha_f, beta = (1 - alpha_m + alpha_f)^2 / 4. The viscous force is taken
at the Newmark velocity ("n") or as a backward difference of displacement ("b", P9's
voigt-rate=backward). The amplification matrix A = L^-1 R; its principal (complex) root e gives
the amplitude kept per numerical period |e|^(2 pi / arg e), the numerical damped period
h 2 pi / arg e and the decay rate -ln|e| / h. Voigt damping of P9: zeta = w tau / 2 with
tau = eta / mu = 25 Pa s / 5230 Pa.

Command:  python3 -I tools/research/r14/r14j_integrator_spectrum.py
Expected (report r14j-integrator-contact-numerics.md):
- tau 4.78 ms; zeta = 1 at 66.6 Hz;
- 13 Hz (zeta 0.195), 5 ms: kept 0.302 / 0.299 / 0.298 (Bossak 0.5 / 0.8 / 0.9, n), exact 0.286;
  Bossak 0.5 n at 2.5 / 5 / 10 ms 0.292 / 0.302 / 0.315, b 0.289 / 0.307 / 0.350;
- undamped 10.4 Hz at 5 ms: 0.985 (Bossak 0.5), 0.997 (0.8);
- the period / decay-rate error tables of section 2.3 (13, 20 and 30 Hz);
- spectral radius at Omega 3 / 10 / 30 / 100 of section 2.4, and the steps to remove 99 % of an
  unresolved mode's energy, ln 0.01 / (2 ln rho): 3.3, 10.3, 21.9, 44.9;
- the derived wave speeds and frequencies of the 2.4 table and the contact closing of section 4;
then the checks against the printed numbers.
"""
import cmath
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arith import check, summary  # noqa: E402

ETA, MU = 25.0, 5230.0
TAU = ETA / MU


def params(scheme, rho):
    am = af = 0.0
    if scheme == "bossak":
        am = (rho - 1) / (rho + 1)
    elif scheme == "ga":
        am, af = (2 * rho - 1) / (rho + 1), rho / (rho + 1)
    elif scheme == "hht":
        af = (1 - rho) / (1 + rho)
    g = 0.5 - am + af
    b = 0.25 * (1 - am + af) ** 2
    return am, af, g, b


def solve3(L, R):
    """L^-1 R for 3 x 3 lists, Gaussian elimination with partial pivoting."""
    M = [L[i][:] + R[i][:] for i in range(3)]
    for c in range(3):
        p = max(range(c, 3), key=lambda r: abs(M[r][c]))
        M[c], M[p] = M[p], M[c]
        for r in range(3):
            if r != c:
                f = M[r][c] / M[c][c]
                M[r] = [a - f * b for a, b in zip(M[r], M[c])]
    return [[M[i][3 + j] / M[i][i] for j in range(3)] for i in range(3)]


def eig3(A):
    """Eigenvalues of a real 3 x 3 matrix: roots of l^3 - t l^2 + m l - d (Durand-Kerner)."""
    t = A[0][0] + A[1][1] + A[2][2]
    m = (A[0][0] * A[1][1] - A[0][1] * A[1][0] + A[0][0] * A[2][2] - A[0][2] * A[2][0]
         + A[1][1] * A[2][2] - A[1][2] * A[2][1])
    d = (A[0][0] * (A[1][1] * A[2][2] - A[1][2] * A[2][1]) - A[0][1] * (A[1][0] * A[2][2] - A[1][2] * A[2][0])
         + A[0][2] * (A[1][0] * A[2][1] - A[1][1] * A[2][0]))
    poly = lambda z: ((z - t) * z + m) * z - d  # noqa: E731
    z = [complex(0.4, 0.9) ** k for k in range(3)]
    for _ in range(500):
        z = [z[i] - poly(z[i]) / ((z[i] - z[(i + 1) % 3]) * (z[i] - z[(i + 2) % 3])) for i in range(3)]
    return z


def amp(scheme, rho, Om, zeta, rate="newmark"):
    am, af, g, b = params(scheme, rho)
    w2, c = Om ** 2, 2 * zeta * Om
    L = [[1, 0, -b], [0, 1, -g], None]
    R = [[1, 1, 0.5 - b], [0, 1, 1 - g], None]
    if rate == "newmark":
        L[2] = [(1 - af) * w2, (1 - af) * c, 1 - am]
        R[2] = [-af * w2, -af * c, -am]
    else:  # backward-difference rate c (x1 - x0) / h, as the round's script wrote it
        L[2] = [(1 - af) * w2 + (1 - af) * c, 0, 1 - am]
        R[2] = [-af * w2 + (1 - af) * c, -af * c, -am]
    return eig3(solve3(L, R))


def principal(ev):
    cpx = [e for e in ev if abs(e.imag) > 1e-12]
    return max(cpx, key=abs) if cpx else None


def kept(scheme, rho, Om, zeta, rate="newmark"):
    e = principal(amp(scheme, rho, Om, zeta, rate))
    th = abs(cmath.phase(e))
    return abs(e) ** (2 * math.pi / th)


def errors(scheme, rho, f, h, rate):
    """Period and decay-rate errors (%) of the numerical damped mode."""
    w = 2 * math.pi * f
    z = w * TAU / 2
    wd, sig = w * math.sqrt(1 - z * z), z * w
    e = principal(amp(scheme, rho, w * h, z, rate))
    th, s = abs(cmath.phase(e)) / h, -math.log(abs(e)) / h
    return 100 * (wd / th - 1), 100 * (s / sig - 1)


def exact_kept(f):
    w = 2 * math.pi * f
    z = w * TAU / 2
    return math.exp(-2 * math.pi * z / math.sqrt(1 - z * z))


COLS = [("bossak", 0.5, "newmark"), ("bossak", 0.8, "newmark"), ("bossak", 0.9, "newmark"),
        ("ga", 0.8, "newmark"), ("bossak", 0.5, "backward"), ("bossak", 0.8, "backward"), ("trap", 1, "newmark")]


def main():
    print(f"tau {TAU * 1e3:.2f} ms; zeta = 1 at {2 / TAU / (2 * math.pi):.1f} Hz")
    for f in (13, 20, 30):
        z = 2 * math.pi * f * TAU / 2
        print(f"f {f} Hz, zeta {z:.3f}, exact kept per period {exact_kept(f):.3f}")
        for h in (0.0025, 0.005, 0.01):
            row = []
            for sc, rho, rate in COLS:
                k = kept(sc, rho, 2 * math.pi * f * h, z, rate)
                T, s = errors(sc, rho, f, h, rate)
                row.append(f"{sc[0]}{rho:.1f}{rate[0]} kept {k:.3f} T{T:+.1f}% sig{s:+.1f}%")
            print(f"  {h * 1e3:4.1f} ms  " + " | ".join(row))
    print("undamped 10.4 Hz at 5 ms, kept per period: Bossak 0.5 "
          f"{kept('bossak', 0.5, 2 * math.pi * 10.4 * 0.005, 0):.3f}, 0.8 {kept('bossak', 0.8, 2 * math.pi * 10.4 * 0.005, 0):.3f}")
    print("spectral radius per step at Omega 3 / 10 / 30 / 100 / 1e4 (undamped)")
    for sc, rho in (("bossak", 0.5), ("bossak", 0.8), ("bossak", 0.9), ("ga", 0.8), ("trap", 1)):
        print(f"  {sc} {rho}: " + " ".join(f"{max(abs(e) for e in amp(sc, rho, Om, 0)):.4f}" for Om in (3, 10, 30, 100, 1e4)))
    print("steps for 99 % of a kick's energy: " + ", ".join(
        f"rho {r}: {math.log(0.01) / (2 * math.log(r)):.1f}" for r in (0.5, 0.8, 0.9, 0.95)))

    print("-- checks against the report")
    w13, h5 = 2 * math.pi * 13, 0.005
    z13 = w13 * TAU / 2
    check("zeta = 1 frequency, Hz", 2 / TAU / (2 * math.pi), "66.6")
    check("zeta at 13 Hz", z13, "0.195")
    check("zeta at 20 Hz", 2 * math.pi * 20 * TAU / 2, "0.30")
    check("zeta at 30 Hz", 2 * math.pi * 30 * TAU / 2, "0.45")
    check("exact kept per period, 13 Hz", exact_kept(13), "0.286")
    for rho, p in ((0.5, "0.302"), (0.8, "0.299"), (0.9, "0.298")):
        check(f"Bossak {rho} n kept, 13 Hz 5 ms", kept("bossak", rho, w13 * h5, z13), p)
    for h, p in ((0.0025, "0.292"), (0.01, "0.315")):
        check(f"Bossak 0.5 n kept, 13 Hz {h * 1e3} ms", kept("bossak", 0.5, w13 * h, z13), p)
    for h, p in ((0.0025, "0.289"), (0.005, "0.307"), (0.01, "0.350")):
        check(f"Bossak 0.5 b kept, 13 Hz {h * 1e3} ms", kept("bossak", 0.5, w13 * h, z13, "backward"), p)
    check("undamped 10.4 Hz 5 ms, Bossak 0.5", kept("bossak", 0.5, 2 * math.pi * 10.4 * h5, 0), "0.985")
    check("undamped 10.4 Hz 5 ms, Bossak 0.8", kept("bossak", 0.8, 2 * math.pi * 10.4 * h5, 0), "0.997")
    table = {  # (f, h, column index): (period %, decay %) as printed in section 2.3
        (13, 0.0025): ["+0.7/-2.1", "+0.4/-1.4", "+0.3/-1.2", "+0.3/-1.0", "-1.4/+0.7", "-1.6/+1.6", "+0.3/-1.0"],
        (13, 0.005): ["+2.7/-6.9", "+1.6/-5.0", "+1.4/-4.4", "+1.2/-4.0", "-1.3/-4.3", "-2.5/-1.9", "+1.2/-3.8"],
        (13, 0.01): ["+10.3/-16.2", "+6.4/-15.7", "+5.5/-14.8", "+4.9/-14.4", "+3.5/-18.9", "-1.0/-20.3", "+4.6/-13.8"],
        (20, 0.0025): ["+1.2/-4.7", "+0.7/-3.0", None, None, "-3.7/+1.9", "-4.3/+4.4", None],
        (20, 0.005): ["+5.5/-14.6", "+3.1/-10.7", None, None, "-4.0/-10.9", "-7.3/-5.7", None],
        (30, 0.0025): ["+1.1/-9.2", "+0.5/-5.6", None, None, "-11.3/+5.3", "-12.3/+12.8", None],
        (30, 0.005): ["+8.6/-26.7", "+3.6/-19.8", None, None, "-10.9/-26.9", "-19.2/-24.7", None],
    }
    for (f, h), cells in table.items():
        for (sc, rho, rate), cell in zip(COLS, cells):
            if cell is None:
                continue
            pT, ps = cell.split("/")
            T, s = errors(sc, rho, f, h, rate)
            check(f"{f} Hz {h * 1e3} ms {sc} {rho} {rate[0]} period error, %", T, pT)
            check(f"{f} Hz {h * 1e3} ms {sc} {rho} {rate[0]} decay error, %", s, ps)
    radius = {("bossak", 0.5): ["0.77", "0.56", "0.51", "0.50"], ("bossak", 0.8): ["0.91", "0.82", "0.80", "0.80"],
              ("bossak", 0.9): ["0.95", "0.91", "0.90", "0.90"], ("ga", 0.8): ["0.99", "0.93", "0.87", "0.83"],
              ("trap", 1): ["1", "1", "1", "1"]}
    for (sc, rho), vals in radius.items():
        for Om, p in zip((3, 10, 30, 100), vals):
            check(f"spectral radius {sc} {rho} at Omega {Om}", max(abs(e) for e in amp(sc, rho, Om, 0)), p,
                  tol=0.0051 if "." in p else 1e-9)
    for r, p in ((0.5, "3.3"), (0.8, "10.3"), (0.9, "21.9"), (0.95, "44.9")):
        n = math.log(0.01) / (2 * math.log(r))
        check(f"steps for 99 % energy, rho {r}", n, p)
    for r, p in ((0.5, "17"), (0.8, "52"), (0.9, "110"), (0.95, "225")):
        check(f"time for 99 % energy at 5 ms, rho {r}, ms", 5 * math.log(0.01) / (2 * math.log(r)), p, tol=1.0)
    print("-- section 2.4 table and section 4 (derived)")
    rho_t, kappa = 1060.0, 1000 * MU
    cp = math.sqrt((kappa + 4 * MU / 3) / rho_t)
    check("dilatational wave speed, m/s", cp, "70", tol=0.5)
    fb = cp / (4 * 0.040)
    check("bulk mode, 40 mm block, Hz", fb, "440", tol=5)
    check("its Omega at 5 ms", 2 * math.pi * fb * h5, "13.8")
    fc = cp / (2 * 0.008)
    check("bulk mode, 8 mm cell, kHz", fc / 1000, "4.4")
    check("its Omega at 5 ms", 2 * math.pi * fc * h5, "138", tol=1)
    zb = lambda f: ETA * 2 * math.pi * f * (4 / 3) / (2 * (kappa + 4 * MU / 3))  # noqa: E731
    check("bulk zeta from the shear viscosity, block", zb(fb), "0.009", tol=0.0006)
    check("bulk zeta, cell", zb(fc), "0.09")
    note_zb = "reconstruction (ours): zeta = (4/3) eta w / (2 (kappa + 4 mu / 3)), the deviatoric part of a compression"
    print("         " + note_zb)
    ct = math.sqrt(1.2e9 / 1120)
    check("tendon wave speed, m/s", ct, "1035", tol=1)
    check("tendon mode, 8 mm cell, kHz", ct / 0.016 / 1000, "65", tol=0.5)
    check("its Omega at 5 ms", 2 * math.pi * ct / 0.016 * h5, "2000", tol=50)
    check("shear wobble at 67 Hz, Omega at 5 ms", 2 * math.pi * 66.6 * h5, "2.1")
    check("contact closing at 0.1 m/s in 5 ms, mm", 0.1 * 0.005 * 1000, "0.5")
    check("contact closing at 0.1 m/s in 2.5 ms, mm", 0.1 * 0.0025 * 1000, "0.25")
    summary()


if __name__ == "__main__":
    main()
