"""Hand H2o: every jacobson1992-based intrinsic muscle on the model's 2.7 um basis (derived).

Why. jacobson1992 (Table I, p. 806; 9 formalin-fixed cadaver limbs, sex and age not reported)
normalised its fibre lengths to 2.2 um (derived by R37a: holzbaur2005's APL and EPB equal Table
I's values times 2.7 / 2.2), and its PCSAs are mass / (density x those fibre lengths). The model
is on 2.7 um: the forearm's peak forces are living volumes over holzbaur2005's 2.7 um optimal
fibre lengths, and the specific tension (58.7 N/cm2) was fitted on them. Hand H2n moved the
thenar muscles' fibre lengths onto 2.7 um and pooled them with mirakhorlo2016 (one donor, F 87 y,
laser diffraction, normalised to 2.7 um); the interossei, the lumbricals and the hypothenar
muscles, and every Jacobson-based PCSA, were still on 2.2 um. This script applies the same rule
to all of them.

The rule (derived):

1. Fibre length. jacobson1992's value x 2.7 / 2.2, pooled with mirakhorlo2016's by subjects
   (9 and 1). Where the donor had two heads and the model one line (the first dorsal
   interosseous), the donor's whole muscle is the mass-weighted mean of its heads. The thenar
   lines are tools/research/h2n/thenar_fibres.py's (the same rule; checked there).
2. PCSA. A PCSA is a volume over a fibre length, so on the model's basis jacobson1992's PCSA
   is x 2.2 / 2.7. mirakhorlo2016's PCSAs are mass / (1.0567 g/cm3 x its 2.7 um optimal fibre
   length), already on that basis. The two are pooled by subjects (9 and 1) and scaled by the
   in-vivo-to-cadaver factor 1.573, which R41a established as a volume ratio (hsu2009thesis's
   living intrinsic volume over Jacobson's, 1.56; mirakhorlo2016's, 1.58; naarding2021's
   thenar, 1.58), so it does not depend on the normalisation. Hand H2f had derived it as
   nishikawa2024's living ACSA of the first dorsal interosseous over Jacobson's PCSA; R41a
   showed that ACSA / PCSA is not like for like. The first dorsal interosseous keeps its living
   ACSA (nishikawa2024, 2.36 cm2) and the adductor its valerocuevas2003 4.00 cm2 (series
   unidentified, R41a): neither is Jacobson-based.
   Mirakhorlo's PCSA has no pennation cosine; Jacobson's method (Sacks and Roy) has one. Both
   are taken as printed, as hand H2h did (judged; the intrinsics carry no pennation).
3. Heads keep the donor's shares (FPB 21.0 : 16.5 mm2), as hand H2h set them.
4. The sexes cannot be weighted equally: jacobson1992 does not report its donors' sex and
   mirakhorlo2016's donor is a woman.

Run:

    python3 -I tools/research/h2o/intrinsic_architecture.py
    python3 -I tools/research/h2o/intrinsic_architecture.py --check models/arm/spec.toml

The check exits 1 if the spec's optimal_fibre_mm differ from this script's by more than 0.05 mm
or its pcsa_cm2 by more than 0.005 cm2 (0.0005 below 0.2 cm2), on the lines this script owns.
"""

import sys
import tomllib

TO_2P7 = 2.7 / 2.2
FACTOR = 1.573
N_JAC, N_MIR = 9, 1

# jacobson1992 Table I (p. 806; re-read from the page image by H2o): fibre length mm (SD),
# PCSA cm2 (SD); n 9; at 2.2 um (derived).
JACOBSON = {
    "AbDM": ((46.2, 7.2), (0.89, 0.49)),
    "AbPB": ((41.6, 5.6), (0.68, 0.28)),
    "FPB": ((41.5, 5.2), (0.66, 0.20)),
    "OpP": ((35.5, 5.1), (1.02, 0.35)),
    "FDM": ((40.6, 13.7), (0.54, 0.36)),
    "DI1": ((31.7, 2.8), (1.50, 0.40)),
    "DI2": ((25.1, 6.3), (1.34, 0.77)),
    "DI3": ((25.8, 3.4), (0.95, 0.45)),
    "DI4": ((25.8, 3.4), (0.91, 0.38)),
    "PI2": ((25.0, 5.0), (0.75, 0.25)),
    "PI3": ((26.0, 4.3), (0.65, 0.26)),
    "PI4": ((23.6, 2.6), (0.61, 0.23)),
    "Lum1": ((55.4, 10.2), (0.11, 0.03)),
    "Lum2": ((55.5, 17.7), (0.08, 0.04)),
    "Lum3": ((56.2, 10.7), (0.08, 0.04)),
    "Lum4": ((50.1, 8.4), (0.06, 0.03)),
}

# mirakhorlo2016 Table 2 (p. 46; PDF text re-read by H2o): heads as (optimal fibre length mm at
# 2.7 um, mass g, PCSA mm2); n 1, F 87 y. Its index-finger rows name the first dorsal
# interosseous's two heads (from MC1 and MC2), its little-finger row "Lumbricales V" is the
# fourth lumbrical and "Palmar Interosseus V" Jacobson's PI4.
MIRAKHORLO = {
    "AbDM": [(37.7, 3.6, 90.4)],
    "AbPB": [(49.7, 2.3, 43.8)],
    "FPB": [(49.6, 1.1, 21.0), (23.0, 0.4, 16.5)],
    "OpP": [(29.9, 3.7, 117.1)],
    "FDM": [(33.6, 0.4, 11.3)],
    "DI1": [(39.6, 2.6, 62.1), (19.6, 2.3, 110.9)],
    "DI2": [(19.9, 2.6, 123.5)],
    "DI3": [(16.9, 2.0, 112.2)],
    "DI4": [(18.2, 2.2, 114.2)],
    "PI2": [(25.6, 1.4, 51.7)],
    "PI3": [(20.9, 1.3, 58.9)],
    "PI4": [(17.6, 1.2, 64.6)],
    "Lum1": [(78.4, 0.6, 7.2)],
    "Lum2": [(73.7, 1.0, 12.8)],
    "Lum3": [(68.8, 0.8, 11.0)],
    "Lum4": [(61.1, 0.5, 7.7)],
}

# The model's lines: (series key, owns fibre length, owns PCSA, head share of the PCSA).
LINES = {
    "first_dorsal_interosseous": ("DI1", True, False, 1.0),
    "first_palmar_interosseous": ("PI2", True, True, 1.0),
    "second_dorsal_interosseous": ("DI2", True, True, 1.0),
    "third_dorsal_interosseous": ("DI3", True, True, 1.0),
    "second_palmar_interosseous": ("PI3", True, True, 1.0),
    "fourth_dorsal_interosseous": ("DI4", True, True, 1.0),
    "third_palmar_interosseous": ("PI4", True, True, 1.0),
    "lumbrical_1": ("Lum1", True, True, 1.0),
    "lumbrical_2": ("Lum2", True, True, 1.0),
    "lumbrical_3": ("Lum3", True, True, 1.0),
    "lumbrical_4": ("Lum4", True, True, 1.0),
    "abductor_digiti_minimi": ("AbDM", True, True, 1.0),
    # FDM keeps the donor's fibre (33.6 mm): its path is the same donor's measured line
    # (mirakhorlo2016data), and the pooled 48.2 mm is longer than that path over the whole of
    # its sweep (with_hand refuses it). The PCSA is pooled.
    "flexor_digiti_minimi": ("FDM", False, True, 1.0),
    # Thenar: fibre lengths are thenar_fibres.py's; the PCSAs are owned here.
    "abductor_pollicis_brevis": ("AbPB", False, True, 1.0),
    "opponens_pollicis": ("OpP", False, True, 1.0),
    "flexor_pollicis_brevis_superficial": ("FPB", False, True, 21.0 / 37.5),
    "flexor_pollicis_brevis_deep": ("FPB", False, True, 16.5 / 37.5),
}


def whole(key):
    """The donor's whole muscle: fibre length (mass-weighted over heads), mass, PCSA cm2."""
    heads = MIRAKHORLO[key]
    mass = sum(m for _, m, _ in heads)
    fibre = sum(length * m for length, m, _ in heads) / mass
    pcsa = sum(p for _, _, p in heads) / 100.0
    return fibre, mass, pcsa


def derived():
    out = {}
    for line, (key, owns_fibre, owns_pcsa, share) in LINES.items():
        (j_fibre, j_fibre_sd), (j_pcsa, _) = JACOBSON[key]
        m_fibre, _, m_pcsa = whole(key)
        fibre = (N_JAC * j_fibre * TO_2P7 + N_MIR * m_fibre) / (N_JAC + N_MIR)
        cadaver = (N_JAC * j_pcsa / TO_2P7 + N_MIR * m_pcsa) / (N_JAC + N_MIR)
        out[line] = {
            "key": key,
            "fibre": fibre if owns_fibre else None,
            "fibre_jac_2p7": j_fibre * TO_2P7,
            "fibre_jac_sd_2p7": j_fibre_sd * TO_2P7,
            "fibre_mir": m_fibre,
            "pcsa": cadaver * FACTOR * share if owns_pcsa else None,
            "pcsa_jac_2p7": j_pcsa / TO_2P7,
            "pcsa_mir": m_pcsa,
            "pcsa_cadaver": cadaver,
        }
    return out


def main(argv):
    values = derived()
    print(f"{'line':36s} {'J fibre 2.7':>11s} {'M':>6s} {'fibre':>6s} | {'J PCSA 2.7':>10s} {'M':>6s} {'pooled':>7s} {'model':>6s}")
    for line, v in values.items():
        fibre = f"{v['fibre']:6.1f}" if v["fibre"] is not None else "     -"
        pcsa = f"{v['pcsa']:6.3f}" if v["pcsa"] is not None else "     -"
        print(
            f"{line:36s} {v['fibre_jac_2p7']:5.1f}({v['fibre_jac_sd_2p7']:4.1f}) {v['fibre_mir']:6.1f} {fibre} |"
            f" {v['pcsa_jac_2p7']:10.3f} {v['pcsa_mir']:6.3f} {v['pcsa_cadaver']:7.3f} {pcsa}"
        )
    if len(argv) > 2 and argv[1] == "--check":
        with open(argv[2], "rb") as handle:
            spec = tomllib.load(handle)
        bad = 0
        seen = set()
        for intrinsic in spec["hand"]["intrinsics"]:
            v = values.get(intrinsic["name"])
            if v is None:
                continue
            seen.add(intrinsic["name"])
            if v["fibre"] is not None:
                want = round(v["fibre"], 1)
                if abs(intrinsic["optimal_fibre_mm"] - want) > 0.05:
                    print(f"  {intrinsic['name']}: fibre spec {intrinsic['optimal_fibre_mm']} mm, derived {want} mm")
                    bad += 1
            if v["pcsa"] is not None:
                small = v["pcsa"] < 0.2
                want = round(v["pcsa"], 3 if small else 2)
                if abs(intrinsic["pcsa_cm2"] - want) > (0.0005 if small else 0.005):
                    print(f"  {intrinsic['name']}: PCSA spec {intrinsic['pcsa_cm2']} cm2, derived {want} cm2")
                    bad += 1
        for missing in sorted(set(values) - seen):
            print(f"  {missing}: not in the spec")
            bad += 1
        print(f"spec check: {bad} differences")
        return 1 if bad else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
