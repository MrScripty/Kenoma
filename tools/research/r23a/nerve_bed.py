"""R23a: a nerve line held by its bed, in one dimension along the line (shared by the R23a scripts).

The nerve is a bar along its reference arc s (metres in the files, millimetres here) from its root
tie (s = 0) to its finger tie (s = L), with nerves round 1's composite law (R18a 3.4: in situ strain
0.08 from slack, exponential toe to 0.18, then 15 MPa) and its area. Its bed is the chain of
stations of models/arm/nerves/nerves.json. Moving a joint lengthens the bed only where the line is
held on a cylinder (round 1: the bed changes by radius x turn); here that change is spread evenly
over the span between the stations either side of the joint (judged), and every station beyond
the span moves with the distal body.

Between nerve and bed acts a shear force per unit length g(slip), elastic with stiffness f/delta up
to the limit f (N/m), then sliding at f (an elastic-plastic bed, solved incrementally along the
path). f = 0 is round 1's frictionless line: then the tension is uniform and this module reproduces
round 1's excursions and strains (checked in r23a_nerve_bed.py).

Excursion at a station is round 1's: the material that lay at the station in the reference pose,
less where the station is now (distal positive).
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
NERVES = os.path.join(ROOT, "models", "arm", "nerves", "nerves.json")
ARM = os.path.join(ROOT, "models", "arm", "arm.json")

E0 = 0.08          # in situ strain in the reference pose (R18a 3.4)
TOE_END = 0.18
E_LIN = 15e6       # Pa
IN_SITU = (0.11, 5e4)


def _law():
    """A, B of sigma = A (exp(B e) - 1): sigma(0.11) = 50 kPa, slope at 0.18 = 15 MPa (R18a 3.1)."""
    lo, hi = 10.0, 60.0
    for _ in range(200):
        b = 0.5 * (lo + hi)
        a = E_LIN / (b * math.exp(TOE_END * b))
        if a * (math.exp(IN_SITU[0] * b) - 1.0) > IN_SITU[1]:
            lo = b
        else:
            hi = b
    return a, b


LAW_A, LAW_B = _law()
SIG_TOE = LAW_A * (math.exp(LAW_B * TOE_END) - 1.0)
TINY = 1e3  # Pa per unit strain when slack: keeps the system regular, under 1e-4 of the toe at 8 %


def stress(e):
    if e <= 0.0:
        return TINY * e
    if e <= TOE_END:
        return LAW_A * (math.exp(LAW_B * e) - 1.0)
    return SIG_TOE + E_LIN * (e - TOE_END)


def slope(e):
    if e <= 0.0:
        return TINY
    if e <= TOE_END:
        return LAW_A * LAW_B * math.exp(LAW_B * e)
    return E_LIN


def load_files():
    with open(NERVES, "rb") as fh:
        nerves = json.loads(fh.read())
    with open(ARM, "rb") as fh:
        arm = json.loads(fh.read())
    ref = {}
    for body in arm["bodies"]:
        for j in body.get("joints", []):
            ref[j["coordinate"]] = j["reference_angle"]
    lines = {}
    for line in nerves["lines"]:
        arcs, prev, total = {}, None, 0.0
        for st in line["stations"]:
            p = st["at"]
            if prev is not None:
                total += math.dist(p, prev)
            arcs[st["name"]] = 1e3 * total
            prev = p
        lines[line["name"]] = {"arcs": arcs, "length": 1e3 * total, "wraps": line.get("wraps", []),
                               "stations": [s["name"] for s in line["stations"]]}
    build = {b["quantity"]: b["value"] for b in nerves["build"]}
    return nerves, lines, build, ref


def thomas(a, b, c, d):
    n = len(d)
    cp, dp = [0.0] * n, [0.0] * n
    cp[0], dp[0] = c[0] / b[0], d[0] / b[0]
    for i in range(1, n):
        m = b[i] - a[i] * cp[i - 1]
        cp[i] = c[i] / m if i < n - 1 else 0.0
        dp[i] = (d[i] - a[i] * dp[i - 1]) / m
    x = [0.0] * n
    x[-1] = dp[-1]
    for i in range(n - 2, -1, -1):
        x[i] = dp[i] - cp[i] * x[i + 1]
    return x


class Line:
    """spans: [(a_mm, b_mm, change(q) -> bed lengthening in mm)]; resistance(s_mm) -> f in N/m;
    delta: slip (mm) at which the bed's shear reaches f."""

    def __init__(self, length, area_mm2, spans, resistance, delta, h=1.0):
        self.L = length
        self.N = max(2, int(round(length / h)))
        self.h = length / self.N
        self.area = area_mm2 * 1e-6
        self.X = [i * self.h for i in range(self.N + 1)]
        self.spans = spans
        self.f = [resistance(x) * 1e-3 for x in self.X]  # N/mm
        self.delta = delta
        self.u = [0.0] * (self.N + 1)
        self.p = [0.0] * (self.N + 1)
        self.T = [self.area * stress(E0)] * self.N

    def bed(self, x, q):
        u = 0.0
        for a, b, change in self.spans:
            d = change(q)
            if x >= b:
                u += d
            elif x > a:
                u += d * (x - a) / (b - a)
        return u

    def _shear(self, i, u, ub):
        f = self.f[i]
        if f <= 0.0:
            return 0.0, 0.0
        k = f / self.delta
        trial = k * (u - ub - self.p[i])
        if abs(trial) <= f:
            return trial, k
        return math.copysign(f, trial), 0.0

    def solve(self, q):
        h, n = self.h, self.N
        ub = [self.bed(x, q) for x in self.X]
        u = self.u[:]
        u[0], u[n] = 0.0, ub[n]
        for _ in range(80):
            T, C = [], []
            for i in range(n):
                e = (1.0 + E0) * (1.0 + (u[i + 1] - u[i]) / h) - 1.0
                T.append(self.area * stress(e))
                C.append(self.area * slope(e) * (1.0 + E0) / h)
            m = n - 1
            a, b, c, d = [0.0] * m, [0.0] * m, [0.0] * m, [0.0] * m
            for j in range(m):
                i = j + 1
                g, kt = self._shear(i, u[i], ub[i])
                a[j], c[j] = C[i - 1], C[i]
                b[j] = -C[i] - C[i - 1] - h * kt
                d[j] = -(T[i] - T[i - 1] - h * g)
            du = thomas(a, b, c, d)
            for j in range(m):
                u[j + 1] += du[j]
            if max(abs(x) for x in du) < 1e-10:
                break
        else:
            raise SystemExit("nerve_bed: Newton did not converge")
        self.u, self.T = u, T
        for i in range(1, n):
            g, _ = self._shear(i, u[i], ub[i])
            if self.f[i] > 0.0:
                k = self.f[i] / self.delta
                self.p[i] = u[i] - ub[i] - g / k

    def move(self, q0, q1, steps=40):
        for k in range(1, steps + 1):
            self.solve(tuple(a + (b - a) * k / steps for a, b in zip(q0, q1)))

    def displacement(self, x):
        i = min(int(x / self.h), self.N - 1)
        t = (x - self.X[i]) / self.h
        return self.u[i] * (1.0 - t) + self.u[i + 1] * t

    def excursion(self, x, q):
        return self.displacement(x) - self.bed(x, q)

    def strain(self, a, b):
        """Strain from slack of the material that lay between a and b in the reference pose."""
        return (1.0 + E0) * (b - a + self.displacement(b) - self.displacement(a)) / (b - a) - 1.0

    def tension(self, x):
        return self.T[min(int(x / self.h), self.N - 1)]
