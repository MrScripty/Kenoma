#!/usr/bin/env python3
"""Own-mesh stage 1b: the three Andreassen 2026 CT wrists' 18 joint spaces read by this stage's rule, beside the joint
fit's reading, so that the MULTIS spaces are compared like for like.

    .tools/seg-env/bin/python -I tools/research/ownmesh2b/andreassen_spaces.py

`../jr15/ct_relations.py` reads each space as the least vertex-to-vertex distance between the two meshes (the
authors' smoothed surfaces, edges about 0.75 mm). This stage reads the least vertex-to-surface distance both ways
(`spacelib.least_distance`), exactly. Writes out/andreassen_spaces.json: per pair and participant, both readings.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import handlib as H  # noqa: E402
import spacelib as SL  # noqa: E402


def main():
    with open(os.path.join(H.ROOT, "tools", "research", "jr15", "ct_relations.json")) as fh:
        parts = json.load(fh)["participants"]
    pairs = list(parts["1"]["spaces"])
    out = {"generated_by": "tools/research/ownmesh2b/andreassen_spaces.py", "source": "andreassen2026data",
           "pairs": {}}
    meshes = {p: H.load_andreassen(p, H.CARPALS + ["Radius", "Ulna"]) for p in "123"}
    for pr in pairs:
        a, b = pr.split("-")
        e = {}
        for p in "123":
            (Va, Fa), (Vb, Fb) = meshes[p][a], meshes[p][b]
            d, _, _ = SL.least_distance(Va, Fa, Vb, Fb)
            e[p] = {"surface_mm": round(d, 4), "vertex_mm": round(SL.vertex_least_distance(Va, Vb), 4),
                    "jr15_mm": parts[p]["spaces"][pr]}
        out["pairs"][pr] = e
        print(pr, {p: (v["surface_mm"], v["vertex_mm"], v["jr15_mm"]) for p, v in e.items()})
    os.makedirs(os.path.join(HERE, "out"), exist_ok=True)
    with open(os.path.join(HERE, "out", "andreassen_spaces.json"), "w") as fh:
        json.dump(out, fh, indent=1, sort_keys=True)
        fh.write("\n")


if __name__ == "__main__":
    main()
