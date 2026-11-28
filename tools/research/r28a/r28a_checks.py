"""R28a: every number reports/r28a-hand-gaps.md computes, against its printed value. Exit 1 on a mismatch.

Run (standard library only), from the repository root:
    python3 -I tools/research/r28a/r28a_checks.py

Reads the committed tables in tools/research/r28a/out/ (mirakhorlo_tables.py and
r28a_thumb_levers.py write them from mirakhorlo2016's CC BY 4.0 supplement). The other inputs are
printed values typed in below with their source.
"""
import csv
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "out")
FAIL = []


def check(label, computed, printed, tol):
    ok = abs(computed - printed) <= tol
    print(f"{'ok ' if ok else 'BAD'} {label}: computed {computed:.4g}, printed {printed:.4g} (tol {tol})")
    if not ok:
        FAIL.append(label)


def read(name):
    with open(os.path.join(OUT, name), newline="", encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def levers():
    return {(r["muscle"], r["axis"]): float(r["centroid_mm"]) for r in read("r28a_levers.csv")}


def section_a():
    print("\n== A. Thumb levers from mirakhorlo2016's coordinates (report section 1.2)")
    lv = levers()
    printed = {
        ("OPP", "cmc_rotation"): 5.58, ("AbPB", "cmc_rotation"): 6.59, ("FPBs", "cmc_rotation"): 11.10,
        ("FPBd", "cmc_rotation"): 7.98, ("AdPo", "cmc_rotation"): 3.41, ("AdPt", "cmc_rotation"): 5.52,
        ("FPL", "cmc_rotation"): 3.01, ("AbPL", "cmc_rotation"): -0.62,
        ("OPP", "cmc_flexion"): 3.32, ("AbPB", "cmc_flexion"): 7.76, ("FPBs", "cmc_flexion"): 14.63,
        ("FPBd", "cmc_flexion"): 7.77, ("AdPo", "cmc_flexion"): 7.94, ("AdPt", "cmc_flexion"): 16.03,
        ("FPL", "cmc_flexion"): 2.12, ("AbPL", "cmc_flexion"): -17.16,
        ("OPP", "cmc_abduction"): 6.54, ("AbPB", "cmc_abduction"): 5.05, ("FPBs", "cmc_abduction"): 2.35,
        ("FPBd", "cmc_abduction"): -0.12, ("AdPo", "cmc_abduction"): -4.71, ("AdPt", "cmc_abduction"): -9.45,
        ("FPL", "cmc_abduction"): 4.95, ("AbPL", "cmc_abduction"): 5.67,
        ("AbPB", "mcp1_flexion"): 0.62, ("FPBs", "mcp1_flexion"): 6.60, ("FPBd", "mcp1_flexion"): 9.18,
        ("AdPo", "mcp1_flexion"): 7.36,
        ("ADM", "mcp5_flexion"): 5.70, ("ADM", "mcp5_abduction"): -7.46,
        ("FDM", "mcp5_flexion"): 7.52, ("FDM", "mcp5_abduction"): -3.61,
        ("DI1", "mcp2_abduction"): 9.78, ("DI1", "mcp2_flexion"): 4.71,
        ("PI2", "mcp2_abduction"): -7.99, ("PI2", "mcp2_flexion"): 3.01,
        ("LU1", "mcp2_abduction"): 7.28, ("LU1", "mcp2_flexion"): 4.90,
    }
    for key, value in printed.items():
        check(f"A1 {key[0]} {key[1]} (mm)", lv[key], value, 0.005)

    # Signs against smutz1998 (via valerocuevas2003 Table 1, as models/arm/spec.toml carries them).
    smutz = {"OPP": (12.9, 4.8), "AbPB": (3.93, 16.5), "FPBs": (13.5, 10.5), "AdPo": (32.0, -18.8),
             "AdPt": (32.0, -18.8), "FPL": (14.3, 0.2), "AbPL": (-7.17, 10.5)}
    agree = sum((lv[(m, "cmc_flexion")] > 0) == (s[0] > 0) for m, s in smutz.items()) + \
        sum((lv[(m, "cmc_abduction")] > 0) == (s[1] > 0) for m, s in smutz.items())
    check("A2 signs agreeing with smutz1998, of 14", agree, 14, 0)
    check("A2 FPBd abduction is the one disagreement (|arm| under 0.2 mm)", abs(lv[("FPBd", "cmc_abduction")]) < 0.2, 1, 0)

    # The model's levers from its path geometry at the CMC zero (hand-h2f.md section 3.2).
    model = {"OPP": -7.21, "AbPB": -5.91, "FPBs": -7.24, "AdPo": 0.81, "FPL": -7.00, "AbPL": -12.24}
    opposite = [m for m in model if (model[m] > 0) != (lv[(m, "cmc_rotation")] > 0)]
    check("A3 muscles whose axial lever has the opposite sign in the model", len(opposite), 4, 0)
    check("A3 pronators among the six thenar heads and FPL (measured geometry)",
          sum(lv[(m, "cmc_rotation")] > 0 for m in ("OPP", "AbPB", "FPBs", "FPBd", "AdPo", "AdPt", "FPL")), 7, 0)

    # Attachments in the MC1 frame.
    at = {(r["muscle"], r["end"]): r for r in read("r28a_thenar_attachments_mc1_frame.csv")}
    check("A4 OPP origin, ulnar of the MC1 base (mm)", -float(at[("OPP", "origin")]["x_radial_mm"]), 25.5, 0.05)
    check("A4 AdPt origin, ulnar of the MC1 base (mm)", -float(at[("AdPt", "origin")]["x_radial_mm"]), 44.1, 0.05)
    check("A4 OPP insertion, fraction of MC1 from its base", -float(at[("OPP", "insertion")]["y_over_mc1_length"]), 0.500, 0.0005)


def section_b():
    print("\n== B. Index abduction (report section 2)")
    lv = levers()
    model_n, model_arm = 21.6, 6.77  # hand-h2f.md 1.3; an1983 via valerocuevas1998
    scaled = model_n * lv[("DI1", "mcp2_abduction")] / model_arm
    check("B1 abduction with the FDI's derived lever, if the FDI alone limits (N)", scaled, 31.2, 0.05)
    check("B1 against sars2018 37.5 (10.7) (SD)", (scaled - 37.5) / 10.7, -0.59, 0.005)
    check("B1 against tracy2015 41.0 (12.7) (SD)", (scaled - 41.0) / 12.7, -0.77, 0.005)
    check("B2 with infantolino2010's 2.1 mm instead (N)", model_n * 2.1 / model_arm, 6.7, 0.05)
    # cho2026himdna Table 2 (HIMDNA): 21 men 23.4 (6.4), 27 women 15.3 (3.8).
    n1, m1, s1, n2, m2, s2 = 21, 23.4, 6.4, 27, 15.3, 3.8
    n = n1 + n2
    m = (n1 * m1 + n2 * m2) / n
    ss = (n1 - 1) * s1 ** 2 + (n2 - 1) * s2 ** 2 + n1 * (m1 - m) ** 2 + n2 * (m2 - m) ** 2
    s = math.sqrt(ss / (n - 1))
    check("B3 cho2026himdna pooled mean (N)", m, 18.84, 0.005)
    check("B3 cho2026himdna pooled SD (N)", s, 6.47, 0.005)
    check("B3 model's 21.6 N against cho2026himdna (SD)", (model_n - m) / s, 0.43, 0.005)
    check("B3 31.2 N against cho2026himdna (SD)", (scaled - m) / s, 1.91, 0.005)
    # sars2018 pooled (25 F, 26 M, right hand): 43.0 (11.2) M, 32.0 (6.6) F, as in the test.
    check("B4 sars2018 men over cho2026himdna men", 43.0 / 23.4, 1.84, 0.005)
    # pataky2007radioulnar Table 5, male index radial moment 2.53 N m at an MCP-to-pad length of 75.5 mm.
    check("B5 pataky2007radioulnar male index radial tip force from its moment (N)", 2.53 / 0.0755, 33.5, 0.05)


def section_c():
    print("\n== C. The little finger's MCP in the curl (report section 3)")
    lv = levers()
    f_adm = 0.904 * 58.7  # mirakhorlo2016 PCSA (cm2) x the model's specific tension (N/cm2)
    check("C1 ADM peak force (N)", f_adm, 53.1, 0.05)
    gain = f_adm * (lv[("ADM", "mcp5_flexion")] - 2.0) * 1e-3
    check("C1 ADM's added little-MCP flexion capacity, derived lever over the judged 2.0 mm (N m)", gain, 0.196, 0.0005)
    check("C1 against the curl's little-MCP shortfall 0.097 N m (ratio)", gain / 0.097, 2.02, 0.005)
    f_fdm = 0.113 * 58.7
    check("C2 FDM peak force (N)", f_fdm, 6.63, 0.005)
    check("C2 FDM PCSA in mirakhorlo2016 over ADM's", 0.113 / 0.904, 0.125, 0.0005)


def section_d():
    print("\n== D. Pinch and thumb strength (report section 4)")
    # hand-h2f.md 3.5: tip pinch with the rotation held 17.1 N; norm 5.80 (2.16) kg.
    g = 9.80665
    check("D1 tip norm (N)", 5.80 * g, 56.9, 0.05)
    check("D1 the rotation held, tip (SD)", (17.1 / g - 5.80) / 2.16, -1.88, 0.005)
    check("D1 the rotation and IP held, tip (SD)", (36.5 / g - 5.80) / 2.16, -0.96, 0.005)
    # li2003thumbmotor (abstract): flexion at the IP 104.8 (14.2) N; extension 24.8 %, abduction 57.2 %, adduction 46.2 %.
    for name, pct, printed in (("extension", 24.8, 26.0), ("abduction", 57.2, 59.9), ("adduction", 46.2, 48.4)):
        check(f"D2 li2003thumbmotor {name} (N)", 104.8 * pct / 100, printed, 0.05)


def section_e():
    print("\n== E. Extensor network (report section 5)")
    # valerocuevas2007tendonnetwork Fig. 3 (helper's reading): central : terminal 2.05, 1.85, 2.25.
    for ratio, printed in ((2.05, 67.2), (1.85, 64.9), (2.25, 69.2)):
        check(f"E1 central slip share at central:terminal {ratio}", 100 * ratio / (1 + ratio), printed, 0.05)
    # The model's floating-net split of a hood input (spec): central 0.7779, terminal 0.2701.
    check("E2 model's central share of a hood input (%)", 100 * 0.7779 / (0.7779 + 0.2701), 74.2, 0.05)


def main():
    section_a()
    section_b()
    section_c()
    section_d()
    section_e()
    print(f"\n{len(FAIL)} mismatches")
    if FAIL:
        sys.exit(1)


if __name__ == "__main__":
    main()
