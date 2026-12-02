#!/usr/bin/env python3
"""Joint round 17, decision 2: the olecranon's contact in its fossa, the elbow's bony extension stop (numpy).

    .tools/opensim-env/bin/python3 -I tools/research/jr17/olecranon_contact.py [--write]

1. Turns the seated ulna (`olecranon_frame.Olecranon`) about the trochlea's axis from +4 deg to -12 deg and prints
   the least bone-to-bone space between the olecranon's tip region (8 mm) and the humerus's distal 60 mm (dense
   samples; negative: overlap), and where on the humerus it lies.
2. **The tip** (constructed): a sphere fitted to the tip region's samples within `APEX_MM` of the point that meets
   the humerus first, in the reference pose; its radius is moved out by the tip's layer.
3. **The fossa** (constructed): the humerus's samples that come within `FOSSA_REACH_MM` of the tip's sphere, facing
   it, at some flexion from the first meeting down to -25 deg; its dimensions are printed against `haque2024`'s
   olecranon fossa (100 dry humeri: width 24.24 +/- 2.52, height 16.86 +/- 2.62 mm, right).
4. **The layer**: the olecranon part of the notch's cartilage, 0.78 mm (`miyamura2019`, 20 elbows, laser scan), on
   the tip (judgement: the cartilage of the olecranon's articular part reaches its beak; the fossa's floor is lined
   by synovium and the fat pad, whose thickness under the tip was not found measured, so no layer is given it). The
   elbow's cartilage material and law.

`--write` writes `models/arm/elbow-olecranon.json` (read by `crates/biomech_arm/src/olecranon_stop.rs`).
Own-mesh stage 6: `--scan-from DEG` starts the turn at DEG in place of +4 deg (the variant mean-bones on J25's seat,
where the tip's layer already meets the humerus at +4 deg).
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import druj_frame as DF  # noqa: E402
import geometry as G  # noqa: E402
import olecranon_frame as OF  # noqa: E402

APEX_MM = 4.0
FOSSA_REACH_MM = 4.0
TIP_LAYER_MM = 0.78   # miyamura2019: olecranon part 0.78 +/- 0.30 mm
OUT = G.VB.arm_path("elbow-olecranon.json")


def main():
    o = OF.Olecranon(levels=3)
    print(f"reference flexion {o.reference:.2f} deg, range from {o.range[0]:.1f} deg; tip samples {len(o.TP)}")
    print("flexion (deg) | least bone space, tip from humerus (mm) | humerus normal there")
    rows = []
    start = float(sys.argv[sys.argv.index("--scan-from") + 1]) if "--scan-from" in sys.argv else 4.0
    for f in np.arange(start, -12.01, -0.5):
        Rz, sh = o.turn(f)
        P = (Rz @ o.TP.T).T + sh
        g, j = G.signed_gap(P, o.HP, o.HN)
        k = g.argmin()
        rows.append((f, g[k], k))
        print(f"  {f:+6.1f} | {1e3 * g[k]:+.2f} | {np.round(o.HN[j[k]], 2)}")
    # The first meeting, by linear interpolation of the least space.
    meet = None
    for (f1, g1, _), (f2, g2, k2) in zip(rows, rows[1:]):
        if g1 > 0 >= g2:
            meet = f1 + (f2 - f1) * g1 / (g1 - g2)
            first = k2
            break
    layer_meet = None
    for (f1, g1, _), (f2, g2, _) in zip(rows, rows[1:]):
        if g1 > TIP_LAYER_MM * 1e-3 >= g2:
            layer_meet = f1 + (f2 - f1) * (g1 - TIP_LAYER_MM * 1e-3) / (g1 - g2)
            break
    print(f"bone meets bone at {meet:+.2f} deg; the tip's layer ({TIP_LAYER_MM} mm) meets the humerus at "
          f"{layer_meet:+.2f} deg (the model's extension limit {o.range[0]:.1f} deg)")
    apex = o.TP[first]
    pick = np.linalg.norm(o.TP - apex, axis=1) < APEX_MM * 1e-3
    centre, radius, rms = DF.fit_sphere(o.TP[pick])
    print(f"tip sphere: {pick.sum()} samples within {APEX_MM} mm of the first point, radius {1e3 * radius:.2f} mm, "
          f"rms {1e3 * rms:.2f} mm")
    # The fossa: humerus samples that come within the reach of the tip's sphere (its bone surface), facing it, at
    # some flexion from 3 deg before the meeting down to -12 deg.
    near = np.full(len(o.HP), np.inf)
    for f in np.arange(meet + 3.0, -25.01, -0.5):
        Rz, sh = o.turn(f)
        c = Rz @ centre + sh
        q = o.HP - c
        dist = np.linalg.norm(q, axis=1)
        facing = -np.einsum("ij,ij->i", q, o.HN) > 0.5 * dist
        gap = np.where(facing, dist - radius, np.inf)
        near = np.minimum(near, gap)
    fossa = near < FOSSA_REACH_MM * 1e-3
    F = o.HP[fossa]
    width = 1e3 * np.ptp(F @ o.axis)
    print(f"fossa patch: {fossa.sum()} samples, area {1e6 * o.HA[fossa].sum():.1f} mm^2, width along the "
          f"elbow's axis {width:.1f} mm, extent up the humerus {1e3 * np.ptp(F[:, 1]):.1f} mm "
          f"(haque2024: fossa width 24.24 +/- 2.52, height 16.86 +/- 2.62 mm; the patch is the part the tip reaches)")
    if "--write" in sys.argv:
        out = {
            "schema": 1,
            "note": ("Written by tools/research/jr17/olecranon_contact.py (joint round 17); do not edit. The "
                     "olecranon's tip in its fossa, in the seated elbow's reference pose (metres, the seated world): "
                     "a sphere on the ulna fitted to the tip's apex (its bone, moved out by the tip's layer) and the "
                     "fossa's bone surface as points with areas on the humerus."),
            "tip": {"centre": [round(float(x), 10) for x in centre],
                    "radius": round(float(radius + TIP_LAYER_MM * 1e-3), 10)},
            "fossa": [[round(float(x), 10) for x in p] + [float("%.6e" % a)] for p, a in zip(F, o.HA[fossa])],
            "layers_mm": {"tip": TIP_LAYER_MM, "fossa": 0.0},
            "cartilage": {"youngs_modulus": 6.0e6, "poisson_ratio": 0.4, "thickness": TIP_LAYER_MM * 1e-3,
                          "large_strain": True, "damping": 8.0e7, "damping_depth": 1.0e-4},
            "fit": {"bone_meets_deg": round(float(meet), 3), "layer_meets_deg": round(float(layer_meet), 3),
                    "tip_radius_mm": round(float(radius) * 1e3, 3), "tip_rms_mm": round(float(rms) * 1e3, 4),
                    "fossa_area_mm2": round(float(1e6 * o.HA[fossa].sum()), 2)},
        }
        with open(OUT, "w") as fh:
            json.dump(out, fh, indent=1)
            fh.write("\n")
        print(f"wrote {os.path.relpath(OUT, G.ROOT)}: {len(out['fossa'])} fossa points")


if __name__ == "__main__":
    main()
