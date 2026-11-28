#!/usr/bin/env python3
"""Joint round 20: the CT joint-space windows corrected for the CT surfaces' bias, with the bias's uncertainty
propagated, and (optionally) the spaces of joint fits against them.

    python3 -I tools/research/jr20/windows.py [FIT.json ...]     (standard library; minutes with fits)

The windows (derived; reports/joint-round20.md section 1):
- the raw window is the three CT wrists' range of the least closest-surface space (`../jr15/ct_relations.json`,
  `andreassen2026data`), as carpus round 1 and joint round 19 read it;
- the bias b (and its standard uncertainty u) is joint round 19's (`../jr19/out_ct_bias.json`): the cartilage
  measured on both facing bones less the three wrists' mean space, or the intercarpal mean, or twice the
  radiocarpal per-surface bias;
- the corrected window is the raw window moved by b, with its half-width h widened in quadrature by u,
  h' = sqrt(h^2 + u^2), about the moved midpoint (constructed: the same quadrature rule `joint_fit.py --ct-bias`
  applies to each target's SD). Nothing else widens it.

Writes `out_windows.json` (read by the model's test `crates/biomech_arm/tests/joint_round20.rs`, which recomputes
the same windows from the same two files) and prints the table. With FIT files (`joint_fit.py --write` outputs),
each fit's spaces are measured as `../jr19/spaces_in_windows.py` measures them and counted against both windows.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(HERE, "out_windows.json")


def windows():
    with open(os.path.join(ROOT, "tools", "research", "jr15", "ct_relations.json")) as fh:
        parts = json.load(fh)["participants"]
    with open(os.path.join(ROOT, "tools", "research", "jr19", "out_ct_bias.json")) as fh:
        bias = json.load(fh)["pairs"]
    out = {}
    for pair in parts["1"]["spaces"]:
        vals = [parts[p]["spaces"][pair] for p in "123"]
        lo, hi = min(vals), max(vals)
        b, u = bias[pair]["shift_mm"], bias[pair]["sd_mm"]
        mid, half = 0.5 * (lo + hi) + b, 0.5 * (hi - lo)
        half_c = math.sqrt(half * half + u * u)
        out[pair] = {"ct_mm": vals, "raw_window_mm": [round(lo, 4), round(hi, 4)], "bias_mm": b, "bias_sd_mm": u,
                     "how": bias[pair]["how"],
                     "corrected_window_mm": [round(mid - half_c, 4), round(mid + half_c, 4)],
                     "widened_by_mm": round(half_c - half, 4)}
    return out


def main():
    w = windows()
    print("pair | three CT wrists | raw window | bias (u) | corrected window | widened each side by | rule")
    for k, v in w.items():
        lo, hi = v["raw_window_mm"]
        clo, chi = v["corrected_window_mm"]
        print(f"{k} | {', '.join(f'{x:.2f}' for x in v['ct_mm'])} | {lo:.2f}-{hi:.2f} | {v['bias_mm']:+.2f} "
              f"({v['bias_sd_mm']:.2f}) | {clo:.2f}-{chi:.2f} | {v['widened_by_mm']:.2f} | {v['how']}")
    doc = {"generated_by": "tools/research/jr20/windows.py", "report": "docs/plans/accurate-arm-baseline/reports/"
           "joint-round20.md", "label": "derived", "sources": ["andreassen2026data", "trentadue2024",
           "miyamura2020", "moore2011carpal", "podolsky2019", "koff2003"],
           "rule": "raw window (three CT wrists' range) moved by the CT bias; half-width widened in quadrature by "
                   "the bias's standard uncertainty", "pairs": w}
    text = json.dumps(doc, indent=1) + "\n"
    if "--check" in sys.argv:
        with open(OUT) as fh:
            if fh.read() != text:
                raise SystemExit(f"{OUT} differs from what this script computes")
        print(f"{OUT} matches")
    else:
        with open(OUT, "w") as fh:
            fh.write(text)
    fits = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not fits:
        return
    sys.path.insert(0, os.path.join(HERE, "..", "jr19"))
    sys.path.insert(0, os.path.join(HERE, "..", "carpus1"))
    import carpus_reseat as C  # noqa: E402
    import spaces_in_windows as S  # noqa: E402
    with open(C.OUT) as fh:
        seating = json.load(fh)
    atlas = {b: C.atlas_obj.load(f) for b, f in C.ATLAS.items()}
    atlas = {b: ([tuple(v) for v in V], F) for b, (V, F) in atlas.items()}
    found = []
    for path in fits:
        with open(path) as fh:
            found.append(S.spaces(json.load(fh), atlas, seating))
    print()
    print("pair | raw window | corrected window | " + " | ".join(os.path.relpath(p, ROOT) for p in fits))
    raw_in, corr_in = [0] * len(fits), [0] * len(fits)
    for k in found[0]:
        v = w[k]
        lo, hi = v["raw_window_mm"]
        clo, chi = v["corrected_window_mm"]
        cells = []
        for i, f in enumerate(found):
            g = f[k]
            r, c = lo - 0.005 <= g <= hi + 0.005, clo - 0.005 <= g <= chi + 0.005
            raw_in[i] += r
            corr_in[i] += c
            cells.append(f"{g:.2f} ({'in' if r else 'out'} / {'in' if c else 'out'})")
        print(f"{k} | {lo:.2f}-{hi:.2f} | {clo:.2f}-{chi:.2f} | " + " | ".join(cells))
    n = len(found[0])
    print("inside, raw / corrected windows: " + " | ".join(f"{a} / {b} of {n}" for a, b in zip(raw_in, corr_in)))


if __name__ == "__main__":
    main()
