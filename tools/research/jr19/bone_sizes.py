#!/usr/bin/env python3
"""Joint round 19: the atlas carpal bones' sizes against the CT wrists' (andreassen2026data), a check on whether the
atlas surfaces stand for bone or for CT-like surfaces (report section 1.4).

    python3 -I tools/research/jr19/bone_sizes.py        (standard library; prints out_bone_sizes.txt's table)

Each bone's volume (closed mesh) and its equivalent-sphere radius; the CT bones scaled by their radius registration's
scale (`../jr15/ct_relations.json`, carpus round 1), so that they are compared at the atlas radius's size. A CT
surface moved outward by e reads a volume larger by about area x e; the per-surface bias of the CT joint spaces
(`out_ct_bias.json`) gives the expected excess, beside the measured ratio.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
for sub in ("carpus1", "r19a", "r14"):
    sys.path.insert(0, os.path.join(HERE, "..", sub))
import atlas_obj  # noqa: E402
import r19a_lib as R19  # noqa: E402

ATLAS = {"Scaphoid": "FJ3383", "Lunate": "FJ3374", "Triquetrum": "FJ3390", "Pisiform": "FJ3382",
         "Trapezium": "FJ3388", "Trapezoid": "FJ3389", "Capitate": "FJ3361", "Hamate": "FJ3367"}


def area(V, F):
    total = 0.0
    for a, b, c in F:
        u = [V[b][k] - V[a][k] for k in range(3)]
        w = [V[c][k] - V[a][k] for k in range(3)]
        n = (u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0])
        total += 0.5 * (n[0] ** 2 + n[1] ** 2 + n[2] ** 2) ** 0.5
    return total


def main():
    with open(os.path.join(HERE, "..", "jr15", "ct_relations.json")) as fh:
        parts = json.load(fh)["participants"]
    with open(os.path.join(HERE, "out_ct_bias.json")) as fh:
        e = json.load(fh)["per_surface_bias_mm"]["mean"]
    print(f"bone | atlas volume (mm^3), area (mm^2) | CT volumes scaled to the atlas radius | atlas / CT mean | "
          f"excess a CT surface {e:.2f} mm outward would read")
    ratios = []
    for bone, fj in ATLAS.items():
        V, F = atlas_obj.load(fj)
        V = [tuple(v) for v in V]
        va = abs(R19.centroid_volume(V, F)[0])
        aa = area(V, F)
        ct = []
        for p in "123":
            cv, cf = R19.load_stl(R19.COMMITTED, p, bone)
            scale = parts[p]["registration_scale"]
            ct.append(abs(R19.centroid_volume([tuple(v) for v in cv], cf)[0]) * scale ** 3)
        mean = sum(ct) / 3
        ratios.append(va / mean)
        print(f"{bone} | {va:.0f}, {aa:.0f} | {', '.join(f'{v:.0f}' for v in ct)} | {va / mean:.3f} | "
              f"+{aa * e / va:.3f}")
    print(f"mean atlas / CT volume over the eight bones {sum(ratios) / len(ratios):.3f}")


if __name__ == "__main__":
    main()
