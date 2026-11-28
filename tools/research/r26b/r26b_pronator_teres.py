"""R26b: pronator teres's optimal fibre length pooled from the sarcomere-normalised cadaver series,
by R26a's rule (reports/r26b-pronator-fibre-range.md section 1).

Standard library only. Run from the repository root:

    python3 -I tools/research/r26b/r26b_pronator_teres.py      # checks the report's values; exit 1 on a mismatch

The rule (R26a's, confirmed by the lead for R26b; judged): a muscle's optimal fibre length is the
specimen-weighted mean of every registered cadaver series whose fibre lengths are normalised by a
measured sarcomere length, each rescaled to the model's 2.7 um (L at 2.7 = L at s x 2.7 / s), and it is
applied only where a second series of five or more specimens joins Lieber's. A muscle measured by heads
is reduced to one length that keeps its total volume and cross-section, L = sum(V_i) / sum(V_i / L_i),
the PCSA-weighted mean of the heads' lengths; the model's two heads both take it, as R26a gave ECU's
two heads and FDS's two parts one value.

Inputs (all committed under reference/measurements/):
- b_lieber1992_table1_pt_pl_fibre_length.csv: Lieber et al. 1992's PT (n 8, 2.2 um), read in full
  (holzbaur2005 does not carry Lieber's PT: it takes PT from one murray2000 specimen), checked against
  b_murray2000_table3_published_architecture.csv, where Murray et al. rescale it to 2.8 um;
- a_murray2000_table2_elbow_muscle_summary.csv: murray2000's own series (n 9 for architecture; 2.8 um);
- b_abrams2005_table2_pt_ecrb_epl_architecture.csv (10 specimens; 2.7 um; the whole-muscle row);
- b_liu2014_table1_forearm_compartment_architecture.csv (10 limbs; 2.7 um; humeral and ulnar heads);
- b_mirakhorlo2016_table2_forearm_muscle_architecture.csv, b_ruggiero2016_table2_upper_limb_architecture.csv
  (one donor each; 2.7 um);
- models/arm/spec.toml (the model's PT fibre lengths) and models/arm/arm.json (peak forces).
"""
import csv
import json
import os
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
from arith import check, note, summary  # noqa: E402

MEAS = os.path.join(ROOT, "reference", "measurements")
S_MODEL = 2.7  # um
BEFORE_CM = 4.9  # holzbaur2005 Table 1, PT: one murray2000 specimen
LINES = ["pronator_teres", "pronator_teres_ulnar"]
INDEPENDENT = ("murray2000", "abrams2005", "liu2014")  # multi-specimen series beside Lieber's


def rows(name):
    with open(os.path.join(MEAS, name), newline="") as f:
        return list(csv.DictReader(f))


def weighted(parts):
    total = sum(p for _, p in parts)
    return sum(l * p for l, p in parts) / total


series = []
# Lieber et al. 1992, read in full (Table I and the text): 36.4 mm at 2.2 um, n 8.
for r in rows("b_lieber1992_table1_pt_pl_fibre_length.csv"):
    if r["muscle"] == "pronator teres":
        series.append((float(r["fibre_length_mm"]) / 10 * S_MODEL / float(r["normalised_to_um"]), int(r["n"]),
                       "lieber1992"))
# Cross-check: murray2000 Table 3 quotes the same series rescaled by 2.8/2.2 (4.6 cm at 2.8 um).
for r in rows("b_murray2000_table3_published_architecture.csv"):
    if r["muscle"] == "pronator teres" and r["study_as_printed"].startswith("Lieber and Shoemaker"):
        check("Lieber 1992 PT as murray2000 Table 3 prints it, cm at 2.8 um",
              float(series[0][0]) * 2.8 / S_MODEL, r["optimal_fascicle_length_orig"])
for r in rows("a_murray2000_table2_elbow_muscle_summary.csv"):
    if r["muscle"] == "pronator teres" and r["row_kind"] == "muscle":
        series.append((float(r["optimal_fascicle_length_mean_orig"]) * S_MODEL / 2.8, int(r["n_architecture"]),
                       "murray2000"))
for r in rows("b_abrams2005_table2_pt_ecrb_epl_architecture.csv"):
    if r["muscle"] == "PT":
        series.append((float(r["fibre_length_normalised_cm"]), int(r["n"]), "abrams2005"))
liu = [(float(r["fibre_length_normalised_cm"]), float(r["pcsa_cm2"]))
       for r in rows("b_liu2014_table1_forearm_compartment_architecture.csv") if r["muscle"] == "PT"]
series.append((weighted(liu), 10, "liu2014"))
for r in rows("b_mirakhorlo2016_table2_forearm_muscle_architecture.csv"):
    if r["muscle_as_printed"] == "Pronator Teres":
        series.append((float(r["optimum_fibre_length_mm"]) / 10, 1, "mirakhorlo2016"))
for r in rows("b_ruggiero2016_table2_upper_limb_architecture.csv"):
    if r["muscle_as_printed"] == "Pronator Teres":
        series.append((float(r["optimal_fascicle_length_cm"]), 1, "ruggiero2016"))

PRINTED = {"lieber1992": ("4.47", 8), "murray2000": ("5.30", 9), "abrams2005": ("7.02", 10),
           "liu2014": ("7.33", 10), "mirakhorlo2016": ("3.81", 1), "ruggiero2016": ("3.4", 1)}

print("1. Each series at 2.7 um (cm) and its specimens")
if sorted(src for _, _, src in series) != sorted(PRINTED):
    print(f"MISMATCH: series {sorted(src for _, _, src in series)} against the report's {sorted(PRINTED)}")
    sys.exit(1)
for length, n, src in series:
    check(f"PT {src} (n {n})", length, PRINTED[src][0])
    if n != PRINTED[src][1]:
        print(f"MISMATCH {src}: n {n} against {PRINTED[src][1]}")
        sys.exit(1)

total_n = sum(n for _, n, _ in series)
pooled = sum(l * n for l, n, _ in series) / total_n
check("specimens pooled", total_n, "39")
check("PT pooled, cm", pooled, "6.00")
check("change from the model's 4.9 cm, per cent", 100 * (pooled / BEFORE_CM - 1), "+22.5")
applies = any(src in INDEPENDENT and n >= 5 for _, n, src in series)
note(f"rule: a second series of five or more joins Lieber's: {applies}")
if not applies:
    sys.exit(1)

print("\n2. Sensitivities")
# Without the two single elderly donors.
multi = [(l, n) for l, n, src in series if n >= 5]
check("pooled without the two single donors, cm", sum(l * n for l, n in multi) / sum(n for _, n in multi), "6.13")
# By head, where the series measure heads (abrams2005: the ulnar head in 6 of 10; liu2014: 10).
abr = {r["muscle"]: r for r in rows("b_abrams2005_table2_pt_ecrb_epl_architecture.csv")}
liu_heads = {r["compartment"]: float(r["fibre_length_normalised_cm"])
             for r in rows("b_liu2014_table1_forearm_compartment_architecture.csv") if r["muscle"] == "PT"}
humeral = (float(abr["PT humeral head"]["fibre_length_normalised_cm"]) * 10 + liu_heads["humeral head"] * 10) / 20
ulnar = (float(abr["PT ulnar head"]["fibre_length_normalised_cm"]) * 6 + liu_heads["ulnar head"] * 10) / 16
check("humeral head alone, abrams2005 and liu2014 (n 20), cm", humeral, "7.42")
check("ulnar head alone, abrams2005 (n 6) and liu2014 (n 10), cm", ulnar, "5.09")
note("By head only the two series that dissected heads count; Lieber's and Murray's whole-muscle series")
note("would be left out, so the whole-muscle pool is used for both heads (as for ECU and FDS in R26a).")

print("\n3. The model")
spec = tomllib.load(open(os.path.join(ROOT, "models", "arm", "spec.toml"), "rb"))
by_name = {m["name"]: m for m in spec["muscles"]}
arm = json.load(open(os.path.join(ROOT, "models", "arm", "arm.json")))
amus = {m["name"]: m for m in arm["muscles"]}
for line in LINES:
    model = by_name[line]["fibres"]["optimal_fibre_length_m"] * 100
    if abs(model - round(pooled, 2)) > 0.005:
        print(f"MISMATCH {line}: spec has {model:.4g} cm, the rule gives {round(pooled, 2)}")
        sys.exit(1)
    check(f"{line} optimal fibre length in arm.json, cm", amus[line]["optimal_fibre_length"] * 100, "6.00")
check("peak force ratio after/before (volume fixed: F = sigma V / L0)", BEFORE_CM / round(pooled, 2), "0.817")
for line, printed in (("pronator_teres", "234.5"), ("pronator_teres_ulnar", "95.3")):
    check(f"{line} peak force in arm.json, N", amus[line]["peak_force"], printed, tol=0.06)
summary()
