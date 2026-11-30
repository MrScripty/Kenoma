"""Hand H2p: H1's lumped interossei on H2's rule (derived).

Why. H1 (the lumped grasp, `[grasp].intrinsic` in models/arm/spec.toml) closed the fingers with
one muscle for the seven interossei, sized as jacobson1992's cadaver PCSAs summed (6.71 cm2, at
2.2 um, unscaled) with a fibre length of "about 25 mm" (Jacobson's interossei, also at 2.2 um).
Hand H2o moved every Jacobson-based hand muscle onto the model's 2.7 um basis
(tools/research/h2o/intrinsic_architecture.py): fibre lengths x 2.7/2.2 pooled with
mirakhorlo2016 (9 : 1), PCSAs x 2.2/2.7 pooled (9 : 1) and x 1.573 (the living-to-cadaver
volume ratio, R41a). The lead's decision (hand H2p, item 2): the same data follow the same rule,
so H1's lump is H2's seven interossei taken together.

The rule (derived):

1. PCSA: the sum of H2's seven interossei's PCSAs, as the spec holds them (the first dorsal
   interosseous at nishikawa2024's living 2.36 cm2, as in H2; the other six on H2o's rule).
2. Optimal fibre length: their PCSA-weighted mean, so that the lump keeps their summed volume
   (a PCSA is a volume over a fibre length; volume = sum of PCSA x fibre length).
3. Sex: jacobson1992 does not report its donors' sex and mirakhorlo2016's donor is a woman;
   nishikawa2024's sizes are its own (see that source). The sexes cannot be weighted equally.

Run:

    python3 -I tools/research/h2p/h1_interossei.py models/arm/spec.toml
    python3 -I tools/research/h2p/h1_interossei.py --check models/arm/spec.toml

The check exits 1 if `[grasp].intrinsic` differs from the rule by more than 0.005 cm2 in PCSA or
0.05 mm in optimal fibre length.
"""

import sys
import tomllib

INTEROSSEI = [
    "first_dorsal_interosseous",
    "first_palmar_interosseous",
    "second_dorsal_interosseous",
    "third_dorsal_interosseous",
    "second_palmar_interosseous",
    "fourth_dorsal_interosseous",
    "third_palmar_interosseous",
]


def lump(spec):
    """The seven interossei's summed PCSA (cm2) and PCSA-weighted fibre length (mm)."""
    lines = {m["name"]: m for m in spec["hand"]["intrinsics"]}
    missing = [n for n in INTEROSSEI if n not in lines]
    if missing:
        raise SystemExit(f"missing interossei in [[hand.intrinsics]]: {missing}")
    pcsa = sum(lines[n]["pcsa_cm2"] for n in INTEROSSEI)
    volume = sum(lines[n]["pcsa_cm2"] * lines[n]["optimal_fibre_mm"] for n in INTEROSSEI)
    for n in INTEROSSEI:
        print(f"  {n:30} {lines[n]['pcsa_cm2']:5.2f} cm2, {lines[n]['optimal_fibre_mm']:5.1f} mm")
    return pcsa, volume / pcsa


def main():
    args = sys.argv[1:]
    check = "--check" in args
    paths = [a for a in args if a != "--check"]
    if len(paths) != 1:
        raise SystemExit(__doc__)
    with open(paths[0], "rb") as f:
        spec = tomllib.load(f)
    pcsa, fibre = lump(spec)
    print(f"H1 lump on H2's rule: PCSA {pcsa:.2f} cm2, optimal fibre {fibre:.1f} mm")
    if check:
        held = spec["grasp"]["intrinsic"]
        got_pcsa = held["pcsa_m2"] * 1e4
        got_fibre = held["optimal_fibre_length_m"] * 1e3
        print(f"[grasp].intrinsic holds {got_pcsa:.3f} cm2, {got_fibre:.2f} mm")
        bad = abs(got_pcsa - pcsa) > 0.005 or abs(got_fibre - fibre) > 0.05
        print("differences: 1" if bad else "differences: 0")
        sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
