#!/usr/bin/env python3
"""Tissue round T27: the tendon tissue's toe-linear law
(`biomech::tissue::fibre::ToeLinearTendon`) fitted to Loren & Lieber 1995's
five human wrist tendons (`loren1995`, read in full; rows in
reference/measurements/d_t27_tendon_stress_strain.csv).

For each tendon: E is its linear-region tangent modulus; the toe's end
strain t and shape k are the two numbers that put the law through its
measured stress at P0 at its measured strain at P0 with its measured
tangent modulus there (all of P0 lies in the toe, as the source says).
The strains the law then gives at 25 % and 50 % of P0 are compared with
those read from the source's Fig. 1. The defaults are the means of the
five tendons' E, t and k (donors' sex not reported, so no sex weighting is
possible). Usage: fit_toe.py [CSV]
"""
import csv
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CSV = os.path.join(HERE, "..", "..", "..", "reference", "measurements",
                   "d_t27_tendon_stress_strain.csv")
TENDONS = ["extensor carpi radialis brevis", "extensor carpi radialis longus",
           "extensor carpi ulnaris", "flexor carpi radialis", "flexor carpi ulnaris"]


def stress(e, t, k, strain):
    """The law's stress (MPa) at `strain`, as `ToeLinearTendon::stress_at_strain`."""
    if strain <= 0:
        return 0.0
    a = e * t * math.exp(-k) / k
    if strain <= t:
        return a * math.expm1(k / t * strain)
    return a * math.expm1(k) + e * (strain - t)


def strain_at(e, t, k, s):
    """The strain at which the law carries stress `s` (MPa)."""
    a = e * t * math.exp(-k) / k
    at_toe = a * math.expm1(k)
    if s <= at_toe:
        return t / k * math.log1p(s / a)
    return t + (s - at_toe) / e


def fit(e, stress_p0, strain_p0, tangent_p0):
    """Toe end t and shape k through (strain_p0, stress_p0) with slope
    tangent_p0 there: with u = k / t, stress_p0 u = tangent_p0 − E e^(−k)
    and k = u strain_p0 − ln(tangent_p0 / E); solved by fixed point."""
    log_ratio = math.log(tangent_p0 / e)
    u = tangent_p0 / stress_p0
    for _ in range(500):
        k = u * strain_p0 - log_ratio
        u = (tangent_p0 - e * math.exp(-k)) / stress_p0
    k = u * strain_p0 - log_ratio
    return k / u, k


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else CSV
    rows = [r for r in csv.DictReader(open(path)) if r["source_id"] == "loren1995"]
    value = {}
    for r in rows:
        for name in TENDONS:
            if r["tissue"].startswith(name + " tendon"):
                value[(name, r["quantity"])] = float(r["value"])
    fits = []
    print("| tendon | E (MPa) | P0: stress (MPa), strain (%), tangent (MPa) | toe end t (%) | "
          "shape k | stress at t (MPa) | strain at 25 % P0: law, Fig. 1 (%) | at 50 % P0 |")
    print("|---|---|---|---|---|---|---|---|")
    for name in TENDONS:
        e = value[(name, "linear-region tangent modulus")]
        s0 = value[(name, "stress at P0")]
        e0 = value[(name, "strain at P0")] / 100
        k0 = value[(name, "tangent modulus at P0")]
        t, k = fit(e, s0, e0, k0)
        assert abs(stress(e, t, k, e0) / s0 - 1) < 1e-9
        fits.append((e, t, k))
        quarter = (strain_at(e, t, k, 0.25 * s0) * 100, value[(name, "strain at 25 % P0")])
        half = (strain_at(e, t, k, 0.5 * s0) * 100, value[(name, "strain at 50 % P0")])
        print(f"| {name} | {e:.0f} | {s0:.2f}, {e0 * 100:.2f}, {k0:.0f} | {t * 100:.2f} | "
              f"{k:.2f} | {stress(e, t, k, t):.2f} | {quarter[0]:.2f}, {quarter[1]:.2f} | "
              f"{half[0]:.2f}, {half[1]:.2f} |")
    mean = [sum(f[i] for f in fits) / len(fits) for i in range(3)]
    sd = [math.sqrt(sum((f[i] - mean[i]) ** 2 for f in fits) / (len(fits) - 1)) for i in range(3)]
    e, t, k = mean
    print(f"\nmean of the five: E {e:.1f} MPa (SD {sd[0]:.1f}), toe end {t * 100:.3f} % "
          f"(SD {sd[1] * 100:.3f}), shape {k:.3f} (SD {sd[2]:.3f})")
    print(f"the mean law: stress at the toe's end {stress(e, t, k, t):.2f} MPa; slope at slack "
          f"{e * math.exp(-k):.1f} MPa")
    for s in [1, 2, 3.26, 5, 10, 20, 40, 60]:
        print(f"  {s:5.2f} MPa at strain {strain_at(e, t, k, s) * 100:.2f} %")


if __name__ == "__main__":
    main()
