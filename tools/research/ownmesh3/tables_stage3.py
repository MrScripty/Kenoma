#!/usr/bin/env python3
"""Own-mesh stage 3: the variant's bones against the donors and the atlas (standard library only).

    python3 -I tools/research/ownmesh3/tables_stage3.py [--write]

Reads stage 1's per-donor voxel readings and atlas row (`../ownmesh1/out/`), this folder's `out/placed_measure.json`
(`measure_stage3.py`) and `models/imaging/multis-invitro/shape/stage3/atlas_map.json`. For every quantity of stage
1's list it gives the donors' mean and SD with the sexes weighted equally (each sex one half; the weighted SD is
the square root of the weighted mean square deviation times n/(n-1)), the same by number, the atlas and the
variant's bones, each against the donors in SDs, and marks where the atlas or the variant lies more than one SD
from the donors. --write writes `out_tables.txt` and `ownmesh3_measures.csv`.
"""
import csv
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
import tables as T1  # noqa: E402

STAGE1 = os.path.join(HERE, "..", "ownmesh1", "out")
MAP = os.path.join(ROOT, "models", "imaging", "multis-invitro", "shape", "stage3", "atlas_map.json")
# Quantities whose rule reads the forearm's posture (stage 1 section 7.6).
POSTURE = {"coronoid_head_top", "coronoid_rim_plane", "olecranon_projection", "variance", "styloid_radius_shaft",
           "radial_styloid", "rotation_proxy_deg", "flexion_to_forearm_deg"}


def load(path):
    with open(path) as fh:
        return json.load(fh)


def weighted(xs, ws):
    pairs = [(x, w) for x, w in zip(xs, ws) if x is not None]
    if len(pairs) < 2:
        return None, None, len(pairs)
    total = sum(w for _, w in pairs)
    m = sum(x * w for x, w in pairs) / total
    n = len(pairs)
    var = sum(w * (x - m) ** 2 for x, w in pairs) / total * n / (n - 1)
    return m, math.sqrt(var), n


def fmt(x, k=2):
    return "" if x is None else f"{x:.{k}f}"


def main():
    donors = {d: load(os.path.join(STAGE1, f"d{d}_measure.json")) for d in T1.DONORS}
    weights_by = {w["donor"]: w["weight"] for w in load(MAP)["weights"]}
    ws = [weights_by[d] for d in T1.DONORS]
    atlas = load(os.path.join(STAGE1, "atlas_measure.json"))
    placed = load(os.path.join(HERE, "out", "placed_measure.json"))
    lines, rows = [], []

    def p(s=""):
        lines.append(s)
        print(s)

    sexes = [donors[d]["sex"] for d in T1.DONORS]
    p("Own-mesh stage 3: the variant mean-bones against the nine MULTIS donors (voxels, stage 1) and the atlas")
    p(f"donors: {', '.join(f'{d} {s}' for d, s in zip(T1.DONORS, sexes))}; weights {', '.join(f'{w:.3f}' for w in ws)}")
    p("\nquantity | donors, sexes equal: mean ± SD (n) | by number | F mean | M mean | atlas (SD) | variant (SD) | "
      "atlas > 1 SD | variant > 1 SD | posture-dependent")
    for key, label, getter, k in T1.Q:
        xs = [T1.value(donors[d], getter) for d in T1.DONORS]
        m, sd, n = weighted(xs, ws)
        mn, sdn, _ = T1.stats(xs)
        f = [x for x, s in zip(xs, sexes) if s == "F" and x is not None]
        mm = [x for x, s in zip(xs, sexes) if s == "M" and x is not None]
        a = T1.value(atlas, getter)
        v = T1.value(placed, getter)
        za = (a - m) / sd if None not in (a, m, sd) and sd > 0 else None
        zv = (v - m) / sd if None not in (v, m, sd) and sd > 0 else None
        flag_a = "yes" if za is not None and abs(za) > 1 else ""
        flag_v = "yes" if zv is not None and abs(zv) > 1 else ""
        post = "yes" if key in POSTURE else ""
        p(f"{label} | {fmt(m, k)} ± {fmt(sd, k)} ({n}) | {fmt(mn, k)} ± {fmt(sdn, k)} | "
          f"{fmt(sum(f) / len(f) if f else None, k)} | {fmt(sum(mm) / len(mm) if mm else None, k)} | "
          f"{fmt(a, k)} ({fmt(za)}) | {fmt(v, k)} ({fmt(zv)}) | {flag_a} | {flag_v} | {post}")
        rows.append({"quantity": key, "label": label, "donors_mean_sexes_equal": m, "donors_sd_sexes_equal": sd,
                     "n": n, "donors_mean_by_number": mn, "donors_sd_by_number": sdn,
                     "female_mean": sum(f) / len(f) if f else None, "male_mean": sum(mm) / len(mm) if mm else None,
                     "atlas": a, "atlas_sd_units": za, "variant": v, "variant_sd_units": zv,
                     "atlas_beyond_1sd": bool(flag_a), "variant_beyond_1sd": bool(flag_v),
                     "posture_dependent": bool(post)})
    if "--write" in sys.argv:
        with open(os.path.join(HERE, "out_tables.txt"), "w") as fh:
            fh.write("\n".join(lines) + "\n")
        with open(os.path.join(HERE, "ownmesh3_measures.csv"), "w", newline="") as fh:
            w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
            w.writeheader()
            for r in rows:
                w.writerow({k: (f"{x:.4f}" if isinstance(x, float) else x) for k, x in r.items()})


if __name__ == "__main__":
    main()
