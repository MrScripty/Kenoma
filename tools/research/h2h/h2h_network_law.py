"""Hand H2h, decision 4: a load-dependent extensor network from valerocuevas2007's measured sharing (staged).

What was measured. valerocuevas2007 (two cadaver middle fingers in T-F2's posture, MCP 45, PIP 45,
DIP 10 deg, the fingertip fixed; Fig. 3 digitised by the H2h helper, one specimen shown) loaded the
extensor (EE) and the second and third dorsal interossei (DI2 = DI3) with 40 N in all, the
interossei-to-extensor ratio swept from 12:1 to about 0.3:1, and measured the central slip's and the
terminal tendon's tensions with buckle transducers. Only their ratio is published:

    DI : EE      12:1        9:1         6:1         2:1         1:1         ~0.3:1
    central :   1.86-2.02   1.75-1.99   1.72-1.82   1.79-2.05   1.90-2.00   2.09-2.29
    terminal

The model's network (models/arm/spec.toml) gives every input fixed shares (extensor 0.1456 central,
0.2416 terminal, lee2008-extensor; each dorsal interosseus 0.3889 and 0.1350, valerocuevas1998's
floating net). A node of fixed geometry shares its inputs linearly, so its central : terminal ratio
runs from the interossei's (2.88) to the extensor's (0.60) as the mix moves: 2.59 at 12:1, 0.60 at
0:1 (hand H2g, tools/research/h2g/h2g_network_sweep.py). The cadavers kept 1.7-2.3 throughout.

The law built here (derived). Each input keeps the total it sends to the two slips (the extensor
0.3872 of its tension, lee2008-extensor; each interosseus 0.5239, valerocuevas1998), but the network
divides the slips' tension between the central slip and the terminal tendon at the measured ratio
for the mix, the range's midpoint, interpolated between the measured mixes in the logarithm of the
mix and held at the ends beyond them (judgement: valerocuevas2007 measured only the two outputs, so
every input is divided alike). A first try, keeping the interossei's fixed division and varying only
the extensor's, cannot reach the measured ratio: at 12:1 the interossei alone give 2.88 where 1.94 was
measured, and the extensor's central fraction would have to be negative (printed below).

Why it stays staged. Built from valerocuevas2007, it reproduces valerocuevas2007 by construction, so
that comparison is not a test. lee2008-extensor's sharing is estimated by inverse statics (not
measured) and is printed as a comparison only. park2020pipextension gives PIP-angle slopes, not slip
tensions. No measurement of central and terminal tensions other than valerocuevas2007's was found in
the sources read (data requests: Sarrafian 1970's strains, Garcia-Elias 1991, and the
valerocuevas2007 data themselves for the second specimen). So the law is tabulated here and is not
wired into the model's LPs.

Run from the repository root: python3 -I tools/research/h2h/h2h_network_law.py
"""
import math

SWEEP = [  # (DI : EE, the measured ratio's range)
    (12.0, (1.86, 2.02)),
    (9.0, (1.75, 1.99)),
    (6.0, (1.72, 1.82)),
    (2.0, (1.79, 2.05)),
    (1.0, (1.90, 2.00)),
    (0.3, (2.09, 2.29)),
]
EXTENSOR = (0.1456, 0.2416)  # lee2008-extensor (central, terminal)
INTEROSSEUS = (0.3889, 0.1350)  # valerocuevas1998, each of DI2 and DI3
TOTAL = 40.0


def loads(mix):
    """The extensor's and each interosseus's tension at DI : EE = mix, 40 N in all, DI2 = DI3."""
    extensor = TOTAL / (1.0 + mix)
    return extensor, (TOTAL - extensor) / 2.0


def fixed_ratio(mix):
    e, i = loads(mix)
    central = EXTENSOR[0] * e + 2 * INTEROSSEUS[0] * i
    terminal = EXTENSOR[1] * e + 2 * INTEROSSEUS[1] * i
    return central / terminal


def extensor_central_fraction(mix, ratio):
    """The fraction of the extensor's slip total sent to the central slip for the measured ratio."""
    e, i = loads(mix)
    slips = EXTENSOR[0] + EXTENSOR[1]
    # ratio = (f s e + 2 c_i i) / ((1 - f) s e + 2 t_i i), solved for f.
    a, b = 2 * INTEROSSEUS[0] * i, 2 * INTEROSSEUS[1] * i
    return (ratio * (slips * e + b) - a) / (slips * e * (1.0 + ratio))


def law(mix):
    """The network's central : terminal division at any mix (log interpolation, held at the ends)."""
    points = sorted((math.log(m), sum(r) / 2) for m, r in SWEEP)
    x = math.log(max(mix, 1e-6))
    if x <= points[0][0]:
        return points[0][1]
    if x >= points[-1][0]:
        return points[-1][1]
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        if x0 <= x <= x1:
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0)
    raise ValueError(mix)


def law_ratio(mix):
    """The ratio the law's network gives: each input's slip total divided at law(mix)."""
    e, i = loads(mix)
    slips = (EXTENSOR[0] + EXTENSOR[1]) * e + 2 * (INTEROSSEUS[0] + INTEROSSEUS[1]) * i
    r = law(mix)
    return (slips * r / (1 + r)) / (slips / (1 + r))


def main():
    print("DI:EE  measured      fixed shares  law (construction check)  extensor-only refit's central fraction")
    for mix, (low, high) in SWEEP:
        print(f"{mix:5.1f}  {low:.2f}-{high:.2f}   {fixed_ratio(mix):5.2f}         {law_ratio(mix):5.2f}"
              f"                     {extensor_central_fraction(mix, (low + high) / 2):+.3f}")
    r0 = law(0.0)
    slips = sum(EXTENSOR)
    print(f"\nthe extensor alone (held at the 0.3:1 point): central : terminal {r0:.2f}, so of its tension "
          f"{slips * r0 / (1 + r0):.3f} central and {slips / (1 + r0):.3f} terminal, a terminal share of "
          f"the slips of {1 / (1 + r0):.2f}")
    print("lee2008-extensor (inverse statics, index, nine postures; a comparison only): terminal share "
          f"of the slips 0.63 (0.09); central : terminal {EXTENSOR[0] / EXTENSOR[1]:.2f}")
    print("so the two disagree for the extensor loaded alone; no independent measurement of the slips' "
          "tensions settles it, and the law stays staged.")


if __name__ == "__main__":
    main()
