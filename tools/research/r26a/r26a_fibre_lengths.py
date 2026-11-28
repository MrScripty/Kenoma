"""R26a: the forearm muscles' optimal fibre lengths pooled from the sarcomere-normalised cadaver
series (reports/r26a-forearm-fibre-lengths.md).

Standard library only. Run from the repository root:

    python3 -I tools/research/r26a/r26a_fibre_lengths.py           # checks the report's values; exit 1 on a mismatch
    python3 -I tools/research/r26a/r26a_fibre_lengths.py --spec    # also prints the values to write in spec.toml

The rule (the lead's decision for R26a, after the owner's rules): each forearm muscle's optimal fibre
length is the subject-weighted mean of every registered cadaver series whose fibre lengths are
normalised by a measured sarcomere length, each series first rescaled to the 2.7 um the model uses
(L at 2.7 = L at s x 2.7 / s). In vivo ultrasound fascicle lengths (benoit2025, stevens2014,
adkins2017) and cadaver fibre lengths without sarcomere normalisation (Brand 1981, An 1981,
campisi2023) are not like for like and are left out. A muscle measured as compartments (FDS, FDP,
ED, the FCR, FCU, ECRB and ECU compartments of liu2014) is first reduced to one fibre length that
keeps the compartments' total volume and cross-section: L = sum(V_i) / sum(V_i / L_i) = the mean of
L_i weighted by PCSA_i, as the model's spec already does for holzbaur2005's compartments.

Inputs (all committed under reference/measurements/):
- b_holzbaur2005_table1_muscle_parameters.csv: Lieber 1990 / Lieber 1992 means renormalised by
  holzbaur2005 to 2.7 um (Holzbaur p. 831; Lieber's own 2.2 um per murray2000 Table 3's footnote);
- d_ward2006_table1_digital_flexor_tendons.csv (5 specimens; 2.5 um);
- a_murray2000_table2_elbow_muscle_summary.csv (10 specimens; 2.8 um) and
  b_murray2000_table3_published_architecture.csv (Lieber 1990's ECRL, n 5, as Murray rescaled it to 2.8 um);
- b_liu2014_table1_forearm_compartment_architecture.csv (10 limbs; 2.7 um);
- b_abrams2005_table2_pt_ecrb_epl_architecture.csv (10 specimens; 2.7 um);
- b_mirakhorlo2016_table2_forearm_muscle_architecture.csv and b_ruggiero2016_table2_upper_limb_architecture.csv
  (one donor each; 2.7 um);
- b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv (the in vivo PCSAs compared in section 1);
- models/arm/spec.toml (the model's current fibre lengths and volume factors), models/arm/arm.json
  (atlas volumes recovered as F L0 / sigma).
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
S_MODEL = 2.7  # um, the sarcomere length the model's fibre lengths are normalised to
SIGMA = 58.7  # N/cm2, the model's specific tension

# Lieber 1992: "twenty-one different forearm muscles (n = 154 total muscles)" (abstract): 7.33 per
# muscle on average; murray2000 Table 3 gives N = 8 for its brachioradialis and pronator teres rows.
# The per-muscle n is not read; the average is used (derived) and 8 is printed as a sensitivity.
N_LIEBER1992 = 154 / 21
# Lieber 1990: 25 muscles of five kinds (abstract): 5 each.
N_LIEBER1990 = 5


def rows(name):
    with open(os.path.join(MEAS, name), newline="") as f:
        return list(csv.DictReader(f))


def weighted(parts):
    """parts: [(length, pcsa)] -> the length that keeps volume and cross-section."""
    total = sum(p for _, p in parts)
    return sum(l * p for l, p in parts) / total


# ---------------------------------------------------------------------------
# The series, each reduced to one length per muscle (cm, at 2.7 um) with its n.

H05 = {r["abbreviation"]: r for r in rows("b_holzbaur2005_table1_muscle_parameters.csv")}


def holz(*abbr):
    """holzbaur2005's renormalised Lieber value, compartments weighted by Table 1's peak force (its
    PCSA times one specific tension, printed to more figures than the PCSA), as the spec weights them."""
    return weighted([(float(H05[a]["optimal_fiber_length_orig"]), float(H05[a]["peak_force_orig"])) for a in abbr])


lieber = {
    "FCR": (holz("FCR"), N_LIEBER1990, "lieber1990"),
    "FCU": (holz("FCU"), N_LIEBER1990, "lieber1990"),
    "ECRB": (holz("ECRB"), N_LIEBER1990, "lieber1990"),
    "ECU": (holz("ECU"), N_LIEBER1990, "lieber1990"),
    "PL": (holz("PL"), N_LIEBER1992, "lieber1992"),
    "PQ": (holz("PQ"), N_LIEBER1992, "lieber1992"),
    "FDS": (holz("FDSL", "FDSR", "FDSM", "FDSI"), N_LIEBER1992, "lieber1992"),
    "FDP": (holz("FDPL", "FDPR", "FDPM", "FDPI"), N_LIEBER1992, "lieber1992"),
    "EDC": (holz("EDCL", "EDCR", "EDCM", "EDCI"), N_LIEBER1992, "lieber1992"),
    "EDM": (holz("EDM"), N_LIEBER1992, "lieber1992"),
    "EIP": (holz("EIP"), N_LIEBER1992, "lieber1992"),
    "EPL": (holz("EPL"), N_LIEBER1992, "lieber1992"),
    "FPL": (holz("FPL"), N_LIEBER1992, "lieber1992"),
}
# Lieber 1990's ECRL is not in holzbaur2005 (which takes ECRL from one murray2000 specimen):
# murray2000 Table 3 quotes it at 2.8 um (9.7 cm, n 5, scaled by Murray from 2.2 um).
for r in rows("b_murray2000_table3_published_architecture.csv"):
    if r["muscle"] == "extensor carpi radialis longus" and r["study_as_printed"].startswith("Lieber et al. (1990)"):
        lieber["ECRL"] = (float(r["optimal_fascicle_length_orig"]) * S_MODEL / 2.8, int(r["n"]), "lieber1990")

ward = {}
w = rows("d_ward2006_table1_digital_flexor_tendons.csv")
for m in ("FDS", "FDP"):
    parts = [(float(r["fibre_length_normalized_orig"]) / 10 * S_MODEL / 2.5, float(r["muscle_mass_orig"])
              / (float(r["fibre_length_normalized_orig"]) / 10)) for r in w if r["muscle"] == m]
    ward[m] = (weighted(parts), 5, "ward2006")

murray = {}
for r in rows("a_murray2000_table2_elbow_muscle_summary.csv"):
    if r["muscle"] == "extensor carpi radialis longus":
        # columns: optimal fascicle length (cm), n of the architecture measurements
        murray["ECRL"] = (float(r["optimal_fascicle_length_mean_orig"]) * S_MODEL / 2.8,
                          int(r["n_architecture"]), "murray2000")

liu = {}
lrows = rows("b_liu2014_table1_forearm_compartment_architecture.csv")
for m in ("FCR", "FCU", "ECRB", "ECU"):
    liu[m] = (weighted([(float(r["fibre_length_normalised_cm"]), float(r["pcsa_cm2"])) for r in lrows
                        if r["muscle"] == m]), 10, "liu2014")

abrams = {r["muscle"]: (float(r["fibre_length_normalised_cm"]), int(r["n"]), "abrams2005")
          for r in rows("b_abrams2005_table2_pt_ecrb_epl_architecture.csv") if r["muscle"] in ("ECRB", "EPL")}

MIRA = {r["muscle_as_printed"]: r for r in rows("b_mirakhorlo2016_table2_forearm_muscle_architecture.csv")}


def mira(*names, lengths=None):
    parts = []
    for i, n in enumerate(names):
        r = MIRA[n]
        l = float(r["optimum_fibre_length_mm"]) / 10 if lengths is None else lengths[i]
        parts.append((l, float(r["pcsa_mm2"])))
    return (weighted(parts), 1, "mirakhorlo2016")


mirakhorlo = {
    "FCR": mira("Flexor Carpi Radialis"),
    "FCU": mira("Flexor Capri Ulnaris"),
    "PL": mira("Palmaris Longus"),
    "PQ": mira("Pronator Quadratus"),
    # FDS II: two bellies in series (52.1 + 34.9 mm), summed as the authors' model does; PCSA of the whole.
    "FDS": mira("FDSIIprox", "Flexor Digitorum Superficialis III", "Flexor Digitorum Superficialis IV(+V)",
                lengths=[(52.1 + 34.9) / 10, 6.50, 5.00]),
    "FDP": mira("Flexor Digitorum Profundus II", "Flexor Digitorum Profundus III", "Flexor Digitorum Profundus IV(+V)"),
    "FPL": mira("Flexor Pollicis Longus"),
    "ECRL": mira("Extensor Carpi Radialis Longus"),
    "ECRB": mira("Extensor Carpi Radialis Brevis"),
    "ECU": mira("Extensor Carpi Ulnaris"),
    # ED II and ED III+IV (the rows with a PCSA); "Extensor Digitorum -IV" prints no PCSA.
    "EDC": mira("Extensor Digitorum II", "Extensor Digitorum III+IV"),
    "EDM": mira("Extensor Digiti Minimi"),
    "EIP": mira("Extensor Indicis"),
    "EPL": mira("Extensor Pollicis Longus"),
}

RUG = {r["muscle_as_printed"]: r for r in rows("b_ruggiero2016_table2_upper_limb_architecture.csv")}


def rug(*names):
    return (weighted([(float(RUG[n]["optimal_fascicle_length_cm"]), float(RUG[n]["pcsa_cm2"])) for n in names]),
            1, "ruggiero2016")


ruggiero = {
    "FCR": rug("Flexor Carpi Radialis"),
    "FCU": rug("Flexor Carpi Ulnaris"),
    "PQ": rug("Pronator Quadratus"),
    "FDS": rug(*[f"Flexor Digitorum Superficialis {d}" for d in (2, 3, 4, 5)]),
    "FDP": rug(*[f"Flexor Digitorum Profundus {d}" for d in (2, 3, 4, 5)]),
    "FPL": rug("Flexor Pollicis Longus"),
    "ECRL": rug("Extensor Carpi Radialis Longus"),
    "ECRB": rug("Extensor Carpi Radialis Brevis"),
    "ECU": rug("Extensor Carpi Ulnaris"),
    "EDC": rug(*[f"Extensor Digitorum {d}" for d in (2, 3, 4, 5)]),
    "EDM": rug("Extensor Digiti Minimi"),
    "EIP": rug("Extensor Indicis"),
    "EPL": rug("Extensor Pollicis Longus"),
}

SERIES = [lieber, murray, liu, abrams, ward, mirakhorlo, ruggiero]
# A muscle's model value is changed only where a second multi-specimen series (n 5 or more) joins
# Lieber's; where only the two single elderly donors (mirakhorlo2016, 87 y; ruggiero2016, 104 y, whose
# measured sarcomere lengths run 1.6-3.4 um) join it, the pooled mean is printed but the evidence is
# judged too thin to move the value (report section 3; judgement).
INDEPENDENT = ("murray2000", "liu2014", "abrams2005", "ward2006")

# Model lines per row (the spec's muscles that take the row's fibre length).
LINES = {
    "FCR": ["flexor_carpi_radialis"],
    "PL": ["palmaris_longus"],
    "FDS": ["flexor_digitorum_superficialis", "flexor_digitorum_superficialis_radial"],
    "FCU": ["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"],
    "FDP": ["flexor_digitorum_profundus"],
    "FPL": ["flexor_pollicis_longus"],
    "ECRL": ["extensor_carpi_radialis_longus"],
    "ECRB": ["extensor_carpi_radialis_brevis"],
    "EDC": ["extensor_digitorum"],
    "EDM": ["extensor_digiti_minimi"],
    "ECU": ["extensor_carpi_ulnaris", "extensor_carpi_ulnaris_ulnar"],
    "EIP": ["extensor_indicis"],
    "EPL": ["extensor_pollicis_longus"],
    "PQ": ["pronator_quadratus"],
}


def pooled(row, n1992=N_LIEBER1992):
    items = [s[row] for s in SERIES if row in s]
    items = [(l, n1992 if src == "lieber1992" else n, src) for l, n, src in items]
    return sum(l * n for l, n, _ in items) / sum(n for _, n, _ in items), items


spec = tomllib.load(open(os.path.join(ROOT, "models", "arm", "spec.toml"), "rb"))
by_name = {m["name"]: m for m in spec["muscles"]}
BEFORE = {  # the model's fibre lengths before this round (cm), pinned so the check survives the change
    "FCR": 6.3, "PL": 6.4, "FDS": 7.55, "FCU": 5.1, "FDP": 7.86, "FPL": 5.5, "ECRL": 8.1, "ECRB": 5.9,
    "EDC": 6.77, "EDM": 6.8, "ECU": 4.1, "EIP": 5.9, "EPL": 5.4, "PQ": 2.8,
}


def applied_rule(row):
    """The rule above, and only where the pooled mean differs from the model at the table's
    precision (1 mm): FCU's 5.13 cm stays 5.1."""
    value, items = pooled(row)
    return any(src in INDEPENDENT for _, _, src in items) and round(value, 1) != round(BEFORE[row], 1)


# The report's printed values: pooled length (cm) and its sources' lengths.
PRINTED = {
    "FCR": ("5.74", {"lieber1990": "6.3", "liu2014": "5.17", "mirakhorlo2016": "7.64", "ruggiero2016": "6.8"}),
    "PL": ("6.70", {"lieber1992": "6.4", "mirakhorlo2016": "8.92"}),
    "FDS": ("8.45", {"lieber1992": "7.55", "ward2006": "9.79", "mirakhorlo2016": "7.05", "ruggiero2016": "9.71"}),
    "FCU": ("5.13", {"lieber1990": "5.1", "liu2014": "4.75", "mirakhorlo2016": "7.28", "ruggiero2016": "7.0"}),
    "FDP": ("8.44", {"lieber1992": "7.86", "ward2006": "9.87", "mirakhorlo2016": "6.50", "ruggiero2016": "7.44"}),
    "FPL": ("5.46", {"lieber1992": "5.5", "mirakhorlo2016": "5.90", "ruggiero2016": "4.7"}),
    "ECRL": ("8.93", {"lieber1990": "9.35", "murray2000": "8.87", "mirakhorlo2016": "7.27", "ruggiero2016": "9.0"}),
    "ECRB": ("6.05", {"lieber1990": "5.9", "liu2014": "6.24", "abrams2005": "6.17", "mirakhorlo2016": "3.51",
                      "ruggiero2016": "6.3"}),
    "EDC": ("6.19", {"lieber1992": "6.77", "mirakhorlo2016": "4.20", "ruggiero2016": "3.90"}),
    "EDM": ("6.14", {"lieber1992": "6.8", "mirakhorlo2016": "4.35", "ruggiero2016": "3.1"}),
    "ECU": ("4.57", {"lieber1990": "6.2", "liu2014": "3.98", "mirakhorlo2016": "4.56", "ruggiero2016": "2.3"}),
    "EIP": ("5.62", {"lieber1992": "5.9", "mirakhorlo2016": "4.50", "ruggiero2016": "4.7"}),
    "EPL": ("5.26", {"lieber1992": "5.4", "abrams2005": "5.44", "mirakhorlo2016": "4.40", "ruggiero2016": "3.2"}),
    "PQ": ("2.77", {"lieber1992": "2.8", "mirakhorlo2016": "2.99", "ruggiero2016": "2.3"}),
}
# Change from the model (per cent of its length), as printed.
CHANGE = {"FCR": "-8.8", "PL": "+4.7", "FDS": "+11.9", "FCU": "+0.7", "FDP": "+7.3", "FPL": "-0.8",
          "ECRL": "+10.2", "ECRB": "+2.6", "EDC": "-8.6", "EDM": "-9.7", "ECU": "+11.4", "EIP": "-4.7",
          "EPL": "-2.7", "PQ": "-1.2"}

print("1. Each series, renormalised to 2.7 um, and the pooled mean (cm)")
result = {}
for row, (printed, parts) in PRINTED.items():
    value, items = pooled(row)
    result[row] = value
    for l, n, src in items:
        check(f"{row} {src} (n {n:.3g})", l, parts[src])
    if set(parts) != {src for _, _, src in items}:
        print(f"MISMATCH {row}: sources {sorted(src for _, _, src in items)} against the report's {sorted(parts)}")
        sys.exit(1)
    check(f"{row} pooled", value, printed)
    applied = applied_rule(row)
    result[row] = (value, applied)
    target = round(value, 2) if applied else BEFORE[row]
    for line in LINES[row]:
        model = by_name[line]["fibres"]["optimal_fibre_length_m"] * 100
        if abs(model - target) > 0.005:
            print(f"MISMATCH {line}: spec has {model:.4g} cm, the rule gives {target}")
            sys.exit(1)
    note(f"{row}: {'applied' if applied else 'kept at ' + str(BEFORE[row]) + ' cm'}")
    check(f"{row} change from the model's {BEFORE[row]} cm, per cent", 100 * (value / BEFORE[row] - 1), CHANGE[row])

print("\n2. Sensitivity: Lieber 1992 at n 8 (murray2000's N) instead of 154/21")
for row, printed in {"FDS": "8.41", "FDP": "8.41", "EDC": "6.22", "EPL": "5.26"}.items():
    check(f"{row} pooled at n 8", pooled(row, 8)[0], printed)

print("\n3. holzbaur2007vol's PCSA is not a like-for-like target")
hv = {r["abbreviation"]: r for r in rows("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv")}
for m, printed_l0, printed_ratio in [("FDS", "12.37", "1.98"), ("FDP", "10.90", "2.15"), ("FCU", "5.62", "4.43"),
                                     ("FCR", "8.92", "2.53"), ("ECRB", "8.64", "2.04")]:
    v, p, lm = (float(hv[m][k]) for k in ("volume_mean_orig", "pcsa_mean_orig", "muscle_length_mean_orig"))
    check(f"{m}: mean volume over mean PCSA, cm", v / p, printed_l0)
    check(f"{m}: MRI muscle length over that, the implied Lm/L0", lm / (v / p), printed_ratio)
note("holzbaur2007vol eq. 2: PCSA = V / (L_meas / (Lm/L0 of the cadaver literature)); 'we used an estimate")
note("of fiber length rather than optimal fiber length' (p. 746); FDS and FDP take the compartments'")
note("average ratio (p. 744), applied to a whole-muscle MRI length. No measured series is as long.")

print("\n4. FDS and FDP cross-sections against holzbaur2007vol's (cm2)")
arm = json.load(open(os.path.join(ROOT, "models", "arm", "arm.json")))
amus = {m["name"]: m for m in arm["muscles"]}
for row, names, printed_now, printed_new, printed_z in [
        ("FDS", LINES["FDS"], "8.63", "7.71", "+0.90"), ("FDP", LINES["FDP"], "10.23", "9.53", "+0.35")]:
    volume = sum(amus[n]["peak_force"] * amus[n]["optimal_fibre_length"] for n in names) / (SIGMA * 1e4) * 1e6
    now = volume / BEFORE[row]
    new = volume / round(result[row][0], 2)
    check(f"{row} model PCSA at {BEFORE[row]} cm", now, printed_now, tol=0.02)
    check(f"{row} model PCSA at the pooled length", new, printed_new, tol=0.02)
    check(f"{row} z against holzbaur2007vol (unlike), pooled length", (new - float(hv[row]["pcsa_mean_orig"]))
          / float(hv[row]["pcsa_sd_orig"]), printed_z, tol=0.02)

if "--spec" in sys.argv:
    print("\nspec values (m):")
    for row, (value, applied) in result.items():
        for line in LINES[row]:
            if applied:
                print(f"  {line}: {round(value, 2) / 100:.4f}")
summary()
