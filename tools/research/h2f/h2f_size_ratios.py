"""Hand H2f: how much larger muscles are in living young adults than in the
cadaver series the model's sizes come from (reports/hand-h2f.md section 1).

The forearm set: holzbaur2007vol's MRI volumes (10 young adults) against the
cadaver volumes behind holzbaur2005 Table 1 (Lieber 1990 and 1992; there
PCSA = volume / normalised fibre length, so volume = PCSA x fibre length).
Run from the repository root with `python3 -I`.
"""

import csv
import statistics as st

H05 = "reference/measurements/b_holzbaur2005_table1_muscle_parameters.csv"
H07 = "reference/measurements/b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv"

# Compartments summed into the whole muscle holzbaur2007vol measured.
WHOLE = {
    "FDSL": "FDS", "FDSR": "FDS", "FDSM": "FDS", "FDSI": "FDS",
    "FDPL": "FDP", "FDPR": "FDP", "FDPM": "FDP", "FDPI": "FDP",
    "EDCL": "EDC", "EDCR": "EDC", "EDCM": "EDC", "EDCI": "EDC",
}

# Lieber's forearm and hand muscles (holzbaur2005's 45 N/cm2 group, whose
# PCSAs are the cadaver series' own, not redistributed to match moments).
FOREARM = ["ECRL", "ECRB", "ECU", "FCR", "FCU", "PL", "PQ", "FDS", "FDP",
           "EDC", "EDM", "EIP", "EPL", "EPB", "FPL", "APL"]
# holzbaur2005 printed the extensor indicis as EIP in both tables.


def main():
    with open(H05, newline="") as f:
        table1 = list(csv.DictReader(f))
    with open(H07, newline="") as f:
        table2 = list(csv.DictReader(f))
    invivo = {r["abbreviation"]: float(r["volume_mean_orig"]) for r in table2}
    spread = {r["abbreviation"]: float(r["volume_sd_orig"]) for r in table2}
    cadaver = {}
    for r in table1:
        key = WHOLE.get(r["abbreviation"], r["abbreviation"])
        volume = float(r["pcsa_orig"]) * float(r["optimal_fiber_length_orig"])
        cadaver[key] = cadaver.get(key, 0.0) + volume
    ratios = []
    print("muscle  in vivo cm3 (SD)  cadaver cm3  ratio")
    for k in FOREARM:
        r = invivo[k] / cadaver[k]
        ratios.append(r)
        print(f"{k:5s}  {invivo[k]:6.1f} ({spread[k]:4.1f})   {cadaver[k]:6.2f}   {r:5.2f}")
    total_in = sum(invivo[k] for k in FOREARM)
    total_cad = sum(cadaver[k] for k in FOREARM)
    print(f"n {len(ratios)}: mean {st.mean(ratios):.2f}, SD {st.stdev(ratios):.2f}, "
          f"median {st.median(ratios):.2f}, geometric mean {st.geometric_mean(ratios):.2f}, "
          f"range {min(ratios):.2f}-{max(ratios):.2f}")
    print(f"summed volumes: {total_in:.1f} / {total_cad:.1f} = {total_in / total_cad:.2f}")


if __name__ == "__main__":
    main()
