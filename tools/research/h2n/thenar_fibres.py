"""Hand H2n: the thenar muscles' optimal fibre lengths from every measured series (derived).

Why. Until hand H2n the thenar muscles took their optimal fibre lengths from one donor
(mirakhorlo2016, Table 2: one fresh-frozen right arm, F 87 y, laser diffraction, normalised to
2.7 um), while the nine-limb series that already sets their PCSAs (jacobson1992, Table I, n 9,
sex and age not reported) was left out. The one donor's FPB deep head (23.0 mm), opponens
(29.9 mm) and adductor oblique head (30.7 mm) are 30-55 per cent shorter than the series' means
at the same sarcomere length, and with the CMC's measured levers they leave FPB's deep head at
0.22-0.33 of optimal in the pinch postures (hand H2m).

The rule (derived; the same pooling hand H2h applied to these muscles' PCSAs):

1. jacobson1992's fibre lengths are normalised to 2.2 um (derived by R37a: holzbaur2005's APL
   and EPB equal Table I's values times 2.7 / 2.2; the paper cites lieber1990 and lieber1992's
   method, which normalise to 2.2 um). They are renormalised to the model's 2.7 um.
2. Where the donor measured a muscle's heads apart (FPB superficial and deep; AdP oblique and
   transverse) and the series the whole muscle, the donor's whole-muscle fibre length is the
   mass-weighted mean of its heads (Table 2's masses).
3. The whole muscle's value is the subject-weighted mean of the two series (n 9 and n 1). The
   sexes cannot be weighted equally: jacobson1992 does not report its donors' sex.
4. Each head keeps the donor's ratio to its whole muscle (judged: the only head-by-head
   measurement), i.e. it is scaled by pooled / donor whole.

Run:

    python3 -I tools/research/h2n/thenar_fibres.py
    python3 -I tools/research/h2n/thenar_fibres.py --check models/arm/spec.toml

The check exits 1 if the spec's optimal_fibre_mm differ from this script's by more than 0.05 mm.
"""

import sys
import tomllib

RENORMALISE = 2.7 / 2.2

# jacobson1992 Table I (p. 806), mean (SD) mm, n 9, at 2.2 um (derived).
JACOBSON = {
    "abductor_pollicis_brevis": (41.6, 5.6),
    "flexor_pollicis_brevis": (41.5, 5.2),
    "opponens_pollicis": (35.5, 5.1),
    "adductor_pollicis": (34.0, 7.5),
}
JACOBSON_N = 9

# mirakhorlo2016 Table 2 (p. 46): optimum fibre length mm (2.7 um) and mass g; n 1, F 87 y.
MIRAKHORLO = {
    "abductor_pollicis_brevis": {"abductor_pollicis_brevis": (49.7, 2.3)},
    "flexor_pollicis_brevis": {
        "flexor_pollicis_brevis_superficial": (49.6, 1.1),
        "flexor_pollicis_brevis_deep": (23.0, 0.4),
    },
    "opponens_pollicis": {"opponens_pollicis": (29.9, 3.7)},
    "adductor_pollicis": {
        "adductor_pollicis_oblique": (30.7, 4.2),
        "adductor_pollicis_transverse": (40.8, 2.3),
    },
}
MIRAKHORLO_N = 1


def derived():
    """The model's optimal fibre length for each thenar line, mm, with the working."""
    out = {}
    for muscle, (series_mm, series_sd) in JACOBSON.items():
        series = series_mm * RENORMALISE
        heads = MIRAKHORLO[muscle]
        mass = sum(m for _, m in heads.values())
        donor = sum(length * m for length, m in heads.values()) / mass
        pooled = (JACOBSON_N * series + MIRAKHORLO_N * donor) / (JACOBSON_N + MIRAKHORLO_N)
        for head, (length, _) in heads.items():
            out[head] = {
                "value": length * pooled / donor,
                "donor": length,
                "series_2p7": series,
                "series_sd_2p7": series_sd * RENORMALISE,
                "donor_whole": donor,
                "pooled_whole": pooled,
            }
    return out


def main(argv):
    values = derived()
    print(f"{'line':36s} {'donor':>7s} {'J 2.7um':>8s} {'donor whole':>11s} {'pooled':>7s} {'model':>7s}")
    for head, v in values.items():
        print(
            f"{head:36s} {v['donor']:7.1f} {v['series_2p7']:5.1f}({v['series_sd_2p7']:.1f})"
            f" {v['donor_whole']:11.2f} {v['pooled_whole']:7.2f} {v['value']:7.2f}"
        )
    if len(argv) > 2 and argv[1] == "--check":
        with open(argv[2], "rb") as handle:
            spec = tomllib.load(handle)
        bad = 0
        for intrinsic in spec["hand"]["intrinsics"]:
            if intrinsic["name"] in values:
                want = round(values[intrinsic["name"]]["value"], 1)
                if abs(intrinsic["optimal_fibre_mm"] - want) > 0.05:
                    print(f"  {intrinsic['name']}: spec {intrinsic['optimal_fibre_mm']} mm, derived {want} mm")
                    bad += 1
        print(f"spec check: {bad} differences")
        return 1 if bad else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
