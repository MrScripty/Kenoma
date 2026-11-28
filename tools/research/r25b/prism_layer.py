"""R25b: the prism fat layer's constants for target T-F3, from the fitted moduli (numpy, scipy).

Usage:
    <python> -I tools/research/r25b/prism_layer.py <trials.csv> <pooled_fit.csv> <out dir>

R25a's layer body is one layer of prisms through the fat's thickness, with mean dilatation. One
element through a nearly incompressible layer cannot carry the parabolic sideways flow of fat out
from under a wide probe, so it is stiffer under indentation than the fat it stands for. This script
measures by how much, on the 2-D analogue (Q4 mean-dilatation elements, one or two through the
fat), at each arm site's median geometry and probe with the default moduli (pooled_fit.py,
case sliding, skin E 0.13 MPa), for in-plane spacings from 0.25 mm to the probe's half-width, and
solves for the fat modulus the coarse layer needs to give the resolved layer's fat compliance.
It also gives the neo-Hookean secant factor at each site's median peak fat strain (plane-strain
incompressible compression, closed form). Writes <out>/r25b_prism_layer.csv and .txt (printed).
"""
import csv
import math
import os
import statistics as st
import sys

from scipy.optimize import brentq

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import layer_indent_fe as fe  # noqa: E402

ARM = ["UA_A", "UA_P", "LA_A", "LA_P"]
E_S = 0.13
lines = []


def say(s=""):
    print(s)
    lines.append(s)


def nh_secant_factor(eps):
    """Neo-Hookean over linear secant stiffness, plane-strain incompressible compression to strain eps:
    nominal stress mu (lam^-3 - lam) against the linear 4 mu eps, lam = 1 - eps."""
    lam = 1 - eps
    return (lam ** -3 - lam) / (4 * eps)


def main():
    trials, pooled, out = sys.argv[1:4]
    rows = [r for r in csv.DictReader(open(trials)) if r["cohort"] == "in vivo"]
    fit = [r for r in csv.DictReader(open(pooled)) if r["fit"] == "default"][0]
    mu_f = float(fit["mu_fat_kPa"]) / 1000
    table = []
    say(f"default moduli: mu_fat {mu_f * 1000:.3f} kPa; skin E {E_S} MPa; fat slides on muscle (case sliding)")
    for s in ARM:
        v = [r for r in rows if r["site"] == s]
        probe = st.mode([r["probe"] for r in v])
        a = {"9L4": 7.5, "14L5": 4.0}[probe]
        hs, hf, hm = (st.median([float(r[k]) for r in v]) for k in ("skin0_mm", "fat0_mm", "muscle0_mm"))
        mu_m = float(fit[f"mu_muscle_{s}_kPa"]) / 1000
        ref = fe.Model(hs, hf, hm, a, fat_muscle="frictionless", n_per_mm=4.0, dx=0.25).response(mu_f, mu_m, E_S)
        c_ref = ref["d_fat"] / ref["P"]
        eps = st.median([float(r["strain_fat_peak"]) for r in v])
        say(f"{s}: probe {probe} (half-width {a} mm), median skin {hs:.2f}, fat {hf:.2f}, muscle {hm:.2f} mm; mu_muscle {mu_m * 1000:.2f} kPa;"
            f" resolved fat compliance {c_ref:.2f} mm/MPa; median peak fat strain {eps:.3f}, neo-Hookean secant factor {nh_secant_factor(eps):.3f}")
        spacings = [0.25, 1.0, 2.0, 4.0] if a == 4.0 else [0.25, 0.75, 1.5, 2.5, 3.75, 7.5]
        for nl in (1, 2):
            for dx in spacings:
                m = fe.Model(hs, hf, hm, a, fat_muscle="frictionless", n_per_mm=4.0, dx=dx, fat_layers=nl)
                r = m.response(mu_f, mu_m, E_S)
                c = r["d_fat"] / r["P"]

                def g(lmu):
                    q = m.response(math.exp(lmu), mu_m, E_S)
                    return math.log((q["d_fat"] / q["P"]) / c_ref)
                try:
                    mu_eq = math.exp(brentq(g, math.log(mu_f) - 6, math.log(mu_f) + 3, xtol=1e-6))
                except ValueError:
                    mu_eq = float("nan")
                say(f"    {nl} element(s) through the fat, spacing {dx:5.2f} mm: fat compliance {c:7.2f} ({(c / c_ref - 1) * 100:+6.1f} %);"
                    f" mu_fat to match {mu_eq * 1000:7.3f} kPa (x{mu_eq / mu_f:.3f})")
                table.append({"site": s, "probe": probe, "skin_mm": round(hs, 3), "fat_mm": round(hf, 3), "muscle_mm": round(hm, 3),
                              "elements_through_fat": nl, "spacing_mm": dx, "fat_compliance_mm_per_MPa": round(c, 4),
                              "resolved_fat_compliance_mm_per_MPa": round(c_ref, 4), "mu_fat_equivalent_kPa": round(mu_eq * 1000, 4),
                              "ratio_to_resolved": round(mu_eq / mu_f, 4), "median_peak_fat_strain": round(eps, 4),
                              "neo_hookean_secant_factor": round(nh_secant_factor(eps), 4)})
    with open(os.path.join(out, "r25b_prism_layer.csv"), "w", newline="") as fh:
        w = csv.DictWriter(fh, fieldnames=list(table[0].keys()))
        w.writeheader()
        w.writerows(table)
    with open(os.path.join(out, "r25b_prism_layer.txt"), "w") as fh:
        fh.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
