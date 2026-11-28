"""R41a: candidate in-vivo sizes of the thenar and hypothenar muscles (arithmetic only).

Inputs (cm2 PCSA unless stated; see reports/r41a-hand-sizes.md section 1):
- jacobson1992 Table I (9 cadaver limbs; read in place, page image p. 806);
- mirakhorlo2016 Table 2 (1 donor, F 87 y; helper's transcription);
- stamenkovic2014 Table 1 (10 embalmed hands, 7 M 3 F, 74.5 y; helper);
- the in-vivo-to-cadaver factor 1.573 (nishikawa2024 / jacobson1992, H2f).
Volume checks: hsu2009thesis (9 young women, MRI, all intrinsics 57.9 cm3),
naarding2021 (13 controls, Dixon MRI, thenar 13.0 cm3), against the cadaver
sums (mass / 1.0567 g/cm3).

Run from the repository root: python3 -I tools/research/r41a/r41a_sizes.py
"""

DENSITY = 1.0567
FACTOR = 1.573

# Jacobson 1992 Table I: mass g, PCSA cm2 (n 9)
JAC = {
    "AbDM": (3.32, 0.89), "AbPB": (2.61, 0.68), "AddP": (6.78, 1.94), "DI1": (4.67, 1.50),
    "DI2": (2.65, 1.34), "DI3": (2.01, 0.95), "DI4": (1.90, 0.91), "FDM": (1.54, 0.54),
    "FPB": (2.58, 0.66), "Lum1": (0.57, 0.11), "Lum2": (0.39, 0.08), "Lum3": (0.37, 0.08),
    "Lum4": (0.23, 0.06), "ODM": (1.94, 1.10), "OpP": (3.51, 1.02), "PI2": (1.56, 0.75),
    "PI3": (1.28, 0.65), "PI4": (1.19, 0.61),
}
# Mirakhorlo 2016 Table 2 (n 1): PCSA cm2
MIR = {"AbDM": 0.904, "AbPB": 0.438, "AddP": 1.293 + 0.533, "FDM": 0.113, "FPB": 0.210 + 0.165,
       "OpP": 1.171, "ODM": 1.302}
# Stamenkovic 2014 (n 10): adductor only
STA = {"AddP": 3.19}
MODEL = {"AddP": 4.00, "FPB": 0.66, "AbPB": 0.68, "OpP": 1.02, "AbDM": 0.904, "FDM": 0.113}


def main():
    jac_sum = sum(m for m, _ in JAC.values()) / DENSITY
    thenar_jac = sum(JAC[k][0] for k in ("AbPB", "FPB", "OpP")) / DENSITY
    print(f"Jacobson summed intrinsic volume {jac_sum:.1f} cm3; hsu2009thesis young women 57.9 -> ratio {57.9 / jac_sum:.2f}")
    print(f"Jacobson thenar (APB+FPB+OP) volume {thenar_jac:.2f} cm3; naarding2021 13.0 (contractile 11.9) -> "
          f"{13.0 / thenar_jac:.2f} ({11.9 / thenar_jac:.2f})")
    print("Chao 1989 (through hsu2009thesis) intrinsic 76.2 cm3 -> Hsu / Chao", f"{57.9 / 76.2:.2f}")
    print("\nMuscle: model now | n-weighted cadaver mean (series) | x 1.573 | Jacobson alone x 1.573")
    for k in ("AddP", "AbPB", "FPB", "OpP", "AbDM", "FDM", "ODM"):
        series = [(9, JAC[k][1])]
        if k in MIR:
            series.append((1, MIR[k]))
        if k in STA:
            series.append((10, STA[k]))
        n = sum(s[0] for s in series)
        mean = sum(s[0] * s[1] for s in series) / n
        print(f"  {k}: {MODEL.get(k, '-')} | {mean:.3f} (n {n}) | {mean * FACTOR:.2f} | {JAC[k][1] * FACTOR:.2f}")
    # the adductor without stamenkovic2014 (embalmed; its volume exceeds its mass)
    m2 = (9 * JAC["AddP"][1] + MIR["AddP"]) / 10
    print(f"  AddP without stamenkovic2014: {m2:.3f} -> {m2 * FACTOR:.2f}")
    # FPB heads as mirakhorlo2016's donor shares them (21.0 : 16.5)
    fpb = (9 * JAC["FPB"][1] + MIR["FPB"]) / 10 * FACTOR
    print(f"  FPB heads at 0.56 / 0.44: {fpb * 0.56:.2f} / {fpb * 0.44:.2f}")
    print("\nPeak forces at 58.7 N/cm2 (N): " + ", ".join(
        f"{k} {v * 58.7:.0f}" for k, v in MODEL.items()))


if __name__ == "__main__":
    main()
