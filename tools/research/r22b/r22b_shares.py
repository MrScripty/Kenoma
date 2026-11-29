"""R22b section 5: the forearm muscles' volumes at their measured shares (P22's rule), against the
atlas, the line model and the labelled volume (reports/r22b-forearm-muscles-3d.md).

Standard library only. Run from the repository root:

    python3 -I tools/research/r22b/r22b_shares.py            # checks the report's values; exit 1 on a mismatch
    python3 -I tools/research/r22b/r22b_shares.py --table    # prints the table in full

The rule (P22 section 3.5; tissue round 14 for the elbow set; shoulder round 3 for the shoulder set):
each muscle of a set takes its measured share of the set, and the set keeps the atlas man's total, so
no body-size scaling enters. Here the set is the forearm's: the 18 rows of holzbaur2007vol Table 2
that are neither in the elbow set (biceps, brachialis, brachioradialis, pronator teres, triceps) nor
in the shoulder set, the same 18 as the labelled volume's `[[share]] forearm` group
(models/arm/volume/volume-rules.toml). Shares are the ratio of the mean volumes, as the volume's rule
takes them (the printed fractions are rounded to 0.1 %, 25-50 % of the smallest muscles'); the z of
the atlas's share uses the printed fraction's SD over the set's summed fractions, as P22 and shoulder
round 3 did (judgement; EPL's printed SD is 0.0, so it has no z).

Inputs (all committed):
- reference/measurements/b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv (10 young adults, 5 F and
  5 M, 28.6 y, MRI; full);
- the atlas surfaces' own volumes, from the BodyParts3D release 4.0 OBJ files (r22b_geometry.py's
  reader; sha256-checked);
- models/arm/arm.json: each line muscle's peak force and optimal fibre length, so the volume the line
  model uses is F L0 / 58.7 N/cm2 (the model's specific tension);
- models/arm/volume/volume-report.md, "growth by measured share": the labelled volume's final
  volumes (P13's surfaces, which no default run reads).
"""
import csv
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import atlas_obj  # noqa: E402
from arith import check, note, summary  # noqa: E402
from r22b_geometry import volume_area, weld  # noqa: E402

SIGMA = 58.7  # N/cm2, the model's specific tension (muscle refit round)
K_MASS = 65.0 / 69.2  # the atlas man over holzbaur2007vol's mean mass (P22 section 3.1)

# Holzbaur row -> (atlas files, line muscles in arm.json, volume labels, group of roadmap step 5)
ROWS = [
    ("FCR", ["FJ1496"], ["flexor_carpi_radialis"], ["flexor_carpi_radialis"], "superficial flexors"),
    ("PL", ["FJ1502"], ["palmaris_longus"], ["palmaris_longus"], "superficial flexors"),
    ("FDS", ["FJ1475", "FJ1499"], ["flexor_digitorum_superficialis", "flexor_digitorum_superficialis_radial"],
     ["flexor_digitorum_superficialis_humeroulnar + flexor_digitorum_superficialis_radial"], "superficial flexors"),
    ("FCU", ["FJ1473", "FJ1518"], ["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"],
     ["flexor_carpi_ulnaris_humeral + flexor_carpi_ulnaris_ulnar"], "superficial flexors"),
    ("FDP", ["FJ1497"], ["flexor_digitorum_profundus"], ["flexor_digitorum_profundus"], "deep flexors"),
    ("FPL", ["FJ1498"], ["flexor_pollicis_longus"], ["flexor_pollicis_longus"], "deep flexors"),
    ("ECRL", ["FJ1490"], ["extensor_carpi_radialis_longus"], ["extensor_carpi_radialis_longus"], "extensors (a body already)"),
    ("ECRB", ["FJ1489"], ["extensor_carpi_radialis_brevis"], ["extensor_carpi_radialis_brevis"], "extensors"),
    ("EDC", ["FJ1492"], ["extensor_digitorum"], ["extensor_digitorum"], "extensors"),
    ("EDM", ["FJ1491"], ["extensor_digiti_minimi"], ["extensor_digiti_minimi"], "extensors"),
    ("ECU", ["FJ1472", "FJ1517"], ["extensor_carpi_ulnaris", "extensor_carpi_ulnaris_ulnar"],
     ["extensor_carpi_ulnaris_humeral + extensor_carpi_ulnaris_ulnar"], "extensors"),
    ("ANC", ["FJ1485"], ["anconeus"], ["anconeus"], "extensors"),
    ("APL", ["FJ1484"], ["abductor_pollicis_longus"], ["abductor_pollicis_longus"], "extensors"),
    ("EPB", ["FJ1494"], ["extensor_pollicis_brevis"], ["extensor_pollicis_brevis"], "extensors"),
    ("EPL", ["FJ1495"], ["extensor_pollicis_longus"], ["extensor_pollicis_longus"], "extensors"),
    ("EIP", ["FJ1493"], ["extensor_indicis"], ["extensor_indicis"], "extensors"),
    ("SUP", ["FJ1505"], ["supinator"], ["supinator"], "supinator and PQ"),
    ("PQ", ["FJ1503"], ["pronator_quadratus"], ["pronator_quadratus"], "supinator and PQ"),
]
ELBOW = {"BIC": ["FJ1478", "FJ1512"], "BRA": ["FJ1486"], "BRD": ["FJ1487"], "PT": ["FJ1474", "FJ1516"],
         "TRI": ["FJ1479", "FJ1477", "FJ1480"]}


def atlas_volume(fid):
    V, F = atlas_obj.load(fid)
    V, F = weld(V, F)
    v, a = volume_area(V, F)
    return v / 1000.0, 2 * v / a


def holzbaur():
    p = os.path.join(ROOT, "reference", "measurements", "b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv")
    out = {}
    with open(p, newline="") as fh:
        for r in csv.DictReader(fh):
            out[r["abbreviation"]] = dict(v=float(r["volume_mean_orig"]), sd=float(r["volume_sd_orig"]),
                                          frac=float(r["volume_fraction_mean_orig"] or "nan"),
                                          frac_sd=float(r["volume_fraction_sd_orig"] or "nan"))
    return out


def line_volumes():
    with open(os.path.join(ROOT, "models", "arm", "arm.json")) as fh:
        a = json.load(fh)
    return {m["name"]: m["peak_force"] * m["optimal_fibre_length"] * 100.0 / SIGMA for m in a["muscles"]}


def volume_finals():
    out = {}
    with open(os.path.join(ROOT, "models", "arm", "volume", "volume-report.md")) as fh:
        for line in fh:
            c = [x.strip() for x in line.split("|")]
            if len(c) > 8 and c[1] == "forearm":
                out[c[2]] = float(c[7])
    return out


def main(full):
    H = holzbaur()
    L = line_volumes()
    VF = volume_finals()
    rows = []
    for abbr, files, lines, labels, group in ROWS:
        va, tv = 0.0, []
        for f in files:
            v, t = atlas_volume(f)
            va += v
            tv.append((v, t))
        rows.append(dict(abbr=abbr, group=group, atlas=va, parts=tv, line=sum(L[m] for m in lines),
                         vol=VF[labels[0]], **H[abbr]))
    sa = sum(r["atlas"] for r in rows)
    sm = sum(r["v"] for r in rows)
    sf = sum(r["frac"] for r in rows)
    print("-- section 5.1: the forearm set at holzbaur2007vol's shares, keeping the atlas total")
    print("row | group | atlas cm3 | atlas share % | measured share % | z (atlas share) | target cm3 | factor | "
          "line model cm3 | volume final cm3 | z absolute (atlas, k 0.939) | 2V/A at target mm")
    for r in rows:
        r["share_a"] = r["atlas"] / sa
        r["share_m"] = r["v"] / sm
        sd_share = r["frac_sd"] / sf
        r["z"] = (r["share_a"] - r["share_m"]) / sd_share if sd_share > 0 else float("nan")
        r["target"] = r["share_m"] * sa
        r["factor"] = r["target"] / r["atlas"]
        r["z_abs"] = (r["atlas"] - K_MASS * r["v"]) / (K_MASS * r["sd"])
        # thickness scales as the square root of the factor when every section scales about its centre
        r["t_target"] = [t * math.sqrt(r["factor"]) for _, t in r["parts"]]
        z = "—" if math.isnan(r["z"]) else f"{r['z']:+.1f}"
        print(f"{r['abbr']} | {r['group']} | {r['atlas']:.1f} | {100 * r['share_a']:.1f} | {100 * r['share_m']:.1f} | "
              f"{z} | {r['target']:.1f} | {r['factor']:.2f} | {r['line']:.1f} | {r['vol']:.1f} | {r['z_abs']:+.2f} | "
              + " / ".join(f"{t:.1f}" for t in r["t_target"]))
    R = {r["abbr"]: r for r in rows}
    check("atlas forearm set, cm3", sa, "358.4")
    check("holzbaur2007vol forearm set, mean volumes, cm3", sm, "445.3")
    check("the set's summed fractions, %", sf, "17.9")
    expect = {  # abbr: (factor, z of the atlas share, target cm3)
        "FCR": ("1.28", "-1.5", "28.0"), "PL": ("0.51", "+3.8", "8.0"), "FDS": ("0.93", "+0.5", "59.7"),
        "FCU": ("0.64", "+2.8", "29.9"), "FDP": ("1.37", "-2.5", "73.7"), "FPL": ("2.53", "-2.1", "13.8"),
        "ECRL": ("1.19", "-1.2", "30.2"), "ECRB": ("0.88", "+0.6", "17.4"), "EDC": ("0.79", "+3.0", "23.0"),
        "EDM": ("0.84", "+0.5", "5.6"), "ECU": ("0.82", "+1.5", "13.7"), "ANC": ("1.16", "-0.6", "8.7"),
        "APL": ("0.60", "+3.2", "9.6"), "EPB": ("0.96", "+0.1", "3.5"), "EPL": ("1.06", None, "5.3"),
        "EIP": ("1.12", "-0.2", "3.4"), "SUP": ("1.40", "-1.1", "15.9"), "PQ": ("1.38", "-1.2", "9.0")}
    for a, (f, z, t) in expect.items():
        check(f"{a} factor", R[a]["factor"], f)
        check(f"{a} target, cm3", R[a]["target"], t)
        if z is not None:
            check(f"{a} z of the atlas share", R[a]["z"], z)
    big = [r["abbr"] for r in rows if not math.isnan(r["z"]) and abs(r["z"]) > 2]
    check("rows whose atlas share is more than 2 SD off", len(big), "6", tol=0.5)
    note(", ".join(big))
    print("-- section 5.2: the set's total against the elbow set (size free)")
    ea = sum(atlas_volume(f)[0] for fs in ELBOW.values() for f in fs)
    em = sum(H[a]["v"] for a in ELBOW)
    check("atlas elbow set, cm3", ea, "669.6")
    check("holzbaur2007vol elbow set, cm3", em, "763.0")
    check("forearm over elbow set, atlas", sa / ea, "0.535")
    check("forearm over elbow set, measured", sm / em, "0.584")
    check("atlas ratio over measured", (sa / ea) / (sm / em), "0.92")
    check("atlas forearm set over k times the measured set", sa / (K_MASS * sm), "0.86")
    print("-- section 5.3: the line model and the volume against the targets")
    for a in ("FCU", "FPL", "PL", "APL", "EDC", "FDP"):
        r = R[a]
        print(f"{a}: atlas {r['atlas']:.1f}; line model {r['line']:.1f}; volume final {r['vol']:.1f}; target {r['target']:.1f} cm3")
    check("FCU in the line model (pooled in-vivo 34.61), cm3", R["FCU"]["line"], "34.6")
    check("line model's forearm set, cm3", sum(r["line"] for r in rows), "346.6")
    sv = sum(r["vol"] for r in rows)
    check("volume's forearm set, cm3 (grow-only into the gap)", sv, "421.1")
    over = [r["abbr"] for r in rows if r["vol"] / sv > 1.15 * r["share_m"]]
    under = [r["abbr"] for r in rows if r["vol"] / sv < r["share_m"] / 1.15]
    check("rows whose share in the volume is more than 1.15 times the measured share", len(over), "4", tol=0.5)
    note(", ".join(over))
    check("rows whose share in the volume is under the measured share / 1.15", len(under), "3", tol=0.5)
    note(", ".join(under))
    for a, printed in (("PL", "1.65"), ("APL", "1.40"), ("FCU", "1.29"), ("FPL", "0.57"), ("FDP", "0.75")):
        check(f"{a}: share in the volume over the measured share", (R[a]["vol"] / sv) / R[a]["share_m"], printed)
    print("-- section 5.4: heads drawn by the atlas (volume share of the first head)")
    for a in ("FDS", "FCU", "ECU"):
        p = R[a]["parts"]
        print(f"{a}: first head {p[0][0]:.2f} of {R[a]['atlas']:.2f} cm3 = {p[0][0] / R[a]['atlas']:.2f}")
    check("FCU humeral head's share in the atlas", R["FCU"]["parts"][0][0] / R["FCU"]["atlas"], "0.56")
    check("FCU humeral head's share, liu2014 (10.82 of 31.50 g)", 10.82 / (10.82 + 20.68), "0.34")
    check("FDS humeroulnar part's share in the atlas", R["FDS"]["parts"][0][0] / R["FDS"]["atlas"], "0.74")
    print("-- section 6.2: thickness (2V/A) at the target size, mm")
    for r in rows:
        if full:
            print(f"{r['abbr']}: " + " / ".join(f"{t:.2f}" for t in r["t_target"]))
    check("FPL 2V/A at its target size, mm", R["FPL"]["t_target"][0], "3.43")
    check("PQ 2V/A at its target size, mm", R["PQ"]["t_target"][0], "3.83")
    check("supinator 2V/A at its target size, mm", R["SUP"]["t_target"][0], "3.99")
    check("FDP 2V/A at its target size, mm", R["FDP"]["t_target"][0], "6.79")
    check("PL 2V/A at its target size, mm", R["PL"]["t_target"][0], "1.95")
    summary()


if __name__ == "__main__":
    main("--table" in sys.argv[1:])
