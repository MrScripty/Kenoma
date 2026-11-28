#!/usr/bin/env python3
"""Joint round 19: the CT surfaces' joint-space bias, per joint and per space type, for the joint fit (the lead's
decision 2 of 2026-11-28).

    python3 -I tools/research/jr19/ct_bias.py        (standard library; writes out_ct_bias.json, prints the derivation)

Joint round 18 (reports/joint-round18.md section 1.2) measured that CT bone surfaces read a joint's space short of the
cartilage that holds the bones apart. The joint fit (`../jr15/joint_fit.py`) weighs 17 carpal spaces and the distal
radio-ulnar space read on those surfaces (andreassen2026data's three wrists, least distance between the surfaces,
`../jr15/ct_relations.json`) against the atlas bones, whose surfaces stand for bone. This script derives, for each of
those 18 pairs, the shift to add to the CT mean and the shift's uncertainty (added to the CT SD in quadrature by the
fit). All shifts are derived.

The bias is measured like for like where it can be: on the fit's own CT spaces, against the cartilage measured on
both facing surfaces. A joint's bias is its cartilage sum less the three wrists' mean space. Then, by space type:

1. **Joints with cartilage measured on both sides** (the radiocarpal pair, the distal radio-ulnar joint with the ulnar
   head's layer judged, and the intercarpal joints between the scaphoid, lunate, triquetrum, hamate, trapezium and
   trapezoid): their own bias. Each bone's layer is its whole-bone mean (no per-facet value was found: judgement).
2. **Articular joints with one side unmeasured** (the capitate's four joints, the pisiform's one): the mean bias of
   the intercarpal joints in 1 (the same CT rule closing the same kind of narrow cartilage joint), its uncertainty
   their spread about that mean.
3. **The wide, non-articular spaces** (lunate-ulna over the TFCC, lunate-hamate, triquetrum-capitate,
   pisiform-hamate; 2.3-4.8 mm): only the CT edge's displacement of each surface, with no narrow-gap closure:
   twice the per-surface bias of the resolved radiocarpal joints (CT spaces 0.8-1.2 mm, above the 0.7-0.9 mm that
   prevrhal1999 finds CT cannot resolve), half of each joint's bias.

Uncertainty of a measured joint's bias: the standard errors of the two layers' means (a layer's between-person SD over
the root of its number of specimens; a judged layer takes its whole SD) and of the three wrists' mean.

The model's own surfaces cannot be read with the CT's edge rule: they are atlas polygon surfaces with no intensities,
and the CT wrists' segmentation (semi-automatic, Analyze Pro; threshold not stated, trentadue2024) cannot be replayed
on them. So the CT readings are corrected instead.
"""
import json
import math
import os
import statistics

HERE = os.path.dirname(os.path.abspath(__file__))
CT = os.path.join(HERE, "..", "jr15", "ct_relations.json")
OUT = os.path.join(HERE, "out_ct_bias.json")

# Articular cartilage thickness, mm: (mean, SD, specimens or None when judged, source, how).
LAYERS = {
    "Radius-Scaphoid": (0.70, 0.18, 17, "miyamura2020", "the radius's scaphoid fossa, 17 cadaver wrists, CT"),
    "Radius-Lunate": (0.75, 0.17, 17, "miyamura2020", "the radius's lunate fossa"),
    "Radius-Ulna": (0.64, 0.13, 17, "miyamura2020", "the sigmoid notch"),
    "Ulna": (0.64, 0.13, None, "judged", "the ulnar head's seat, taken as the notch's (buck2010druj closed)"),
    "Scaphoid": (0.847, 0.174, 2, "moore2011carpal", "whole bone, micro-CT, 133 points, 2 cadaver wrists (F 58, 69 y)"),
    "Lunate": (0.855, 0.136, 2, "moore2011carpal", "whole bone, 160 points"),
    "Trapezoid": (0.658, 0.163, 2, "moore2011carpal", "whole bone, 103 points (marai2006: 0.66 +/- 0.14, 1 wrist)"),
    "Triquetrum": (0.717, 0.119, 2, "moore2011carpal", "whole bone, 189 points (the second section, 0.712, has a "
                                                       "misprinted SD)"),
    "Hamate": (0.73, 0.08, 6, "podolsky2019", "the distal (carpometacarpal) surface, 6 cadavers, 79 y, laser scan "
                                              "before and after the cartilage was dissolved"),
    "Trapezium": (0.8, 0.2, 104, "koff2003", "the metacarpal facet, 104 cadaver joints, stereophotogrammetry "
                                             "(abstract)"),
}
WIDE = ("Lunate-Ulna", "Lunate-Hamate", "Triquetrum-Capitate", "Pisiform-Hamate")
RADIOCARPAL = ("Scaphoid-Radius", "Lunate-Radius")


def layer(bone, other):
    """The layer of `bone` where it meets `other`."""
    if bone == "Radius":
        return LAYERS[f"Radius-{other}"]
    return LAYERS.get(bone)


def se(entry):
    mean, sd, n, *_ = entry
    return sd if n is None else sd / math.sqrt(n)


def main():
    with open(CT) as fh:
        parts = json.load(fh)["participants"]
    spaces = {k: [parts[p]["spaces"][k] for p in "123"] for k in parts["1"]["spaces"]}
    own = {}
    print("## 1. Joints with cartilage measured on both sides: the bias on the fit's own CT surfaces (mm)")
    print("pair | CT mean (SD, n 3) | layers | cartilage sum | bias | uncertainty")
    for key, vals in spaces.items():
        if key in WIDE:
            continue
        a, b = key.split("-")
        la, lb = layer(a, b), layer(b, a)
        if la is None or lb is None:
            continue
        m, s = statistics.mean(vals), statistics.stdev(vals)
        total = la[0] + lb[0]
        u = math.sqrt(se(la) ** 2 + se(lb) ** 2 + (s / math.sqrt(3)) ** 2)
        own[key] = (total - m, u)
        print(f"{key} | {m:.3f} ({s:.3f}) | {a} {la[0]:.2f} ({la[3]}), {b} {lb[0]:.2f} ({lb[3]}) | {total:.2f} | "
              f"{total - m:+.3f} | {u:.3f}")
    inter = [v[0] for k, v in own.items() if "Radius" not in k]
    b_inter = statistics.mean(inter)
    u_inter = statistics.stdev(inter)
    halves = [own[k][0] / 2 for k in RADIOCARPAL]
    e = statistics.mean(halves)
    u_e = math.hypot(statistics.stdev(halves), math.sqrt(sum((own[k][1] / 2) ** 2 for k in RADIOCARPAL)) / 2)
    print(f"\n2. intercarpal joints' mean bias {b_inter:.3f} mm (spread {u_inter:.3f}; {len(inter)} joints)")
    print(f"3. per-surface bias of the resolved radiocarpal joints {e:.3f} mm (half-biases "
          f"{', '.join(f'{h:.3f}' for h in halves)}; uncertainty {u_e:.3f})")
    pairs = {}
    print("\n## Every CT space of the joint fit: pair | CT mean | shift | uncertainty | corrected | how")
    for key, vals in spaces.items():
        if key in own:
            shift, u = own[key]
            how = "1: its own bias (cartilage measured on both sides)"
        elif key in WIDE:
            shift, u = 2 * e, 2 * u_e
            how = "3: wide space, twice the radiocarpal per-surface bias"
        else:
            shift, u = b_inter, u_inter
            how = "2: articular, one side unmeasured: the intercarpal joints' mean bias"
        pairs[key] = {"shift_mm": round(shift, 4), "sd_mm": round(u, 4), "how": how}
        print(f"{key} | {statistics.mean(vals):.3f} | {shift:+.3f} | {u:.3f} | {statistics.mean(vals) + shift:.3f} | "
              f"{how}")
    out = {"generated_by": "tools/research/jr19/ct_bias.py",
           "report": "docs/plans/accurate-arm-baseline/reports/joint-round19.md",
           "label": "derived",
           "layers_mm": {k: {"mean": v[0], "sd": v[1], "specimens": v[2], "source": v[3], "how": v[4]}
                         for k, v in LAYERS.items()},
           "intercarpal_bias_mm": {"mean": round(b_inter, 4), "sd": round(u_inter, 4)},
           "per_surface_bias_mm": {"mean": round(e, 4), "sd": round(u_e, 4)},
           "pairs": pairs}
    with open(OUT, "w") as fh:
        fh.write(json.dumps(out, indent=1) + "\n")
    print(f"\nwrote {OUT}")


if __name__ == "__main__":
    main()
