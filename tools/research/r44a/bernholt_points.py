#!/usr/bin/env python3
"""R44a: bernholt2020's and frangiamore2018's footprint points placed on the mean humerus, and how far each lands
from the bone's surface (a check that their frame and this lane's agree).

    .tools/seg-env/bin/python -I tools/research/r44a/bernholt_points.py <worktree root>

bernholt2020 Table 2 (10 male arms, extension and supination, humeral frame from shaft rings and the
epicondyles): the most proximal and most distal point of each extensor footprint from the lateral epicondyle,
as (anterior, proximal, medial) mm, signs as printed (the distal point's 'distal' entered as negative
proximal). frangiamore2018 Table 3: footprint centres from the medial epicondyle as (anterior, proximal,
lateral). Placed in `attachments.humerus_frame` on the mean (a constructed equivalence: the head-centre axis for
the shaft-ring axis). Prints each point's distance to the nearest vertex of the mean humerus, and the midpoint
of each extensor's two points (a constructed stand-in for its centroid, which the paper does not give).
"""
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import attachments as A  # noqa: E402

LATERAL = {  # name: ((ant, prox, med) most proximal, (ant, prox, med) most distal)
    "ECRL": ((-12.9, 45.2, 19.9), (15.6, -4.2, 2.3)),
    "ECRB": ((5.5, 0.1, 3.7), (18.2, -20.7, 0.9)),
    "EDC+EDM": ((-1.4, 4.4, 4.8), (7.7, -16.4, 0.1)),
    "ECU": ((1.2, -8.5, 2.3), (4.1, -13.8, 3.2)),
    "anconeus": ((-10.7, -3.0, 22.4), (-2.9, -15.8, 14.5)),
}
MEDIAL = {  # name: (ant, prox, lat) of the centre
    "pronator teres (humeral)": (2.4, 9.4, 7.4),
    "common flexor": (4.4, -1.5, 2.6),
    "MCL anterior bundle (humeral)": (5.5, -8.5, 7.8),
}


def main():
    root = Path(sys.argv[1]).resolve()
    amap = json.loads((root / A.STAGE3 / "atlas_map.json").read_text())
    _, mean, _ = A.read_ply(root / A.STAGE3 / "humerus_atlas_map.ply")
    lm = {n: np.array(p["mean"]) for n, p in amap["bones"]["humerus"]["landmarks_world_mm"].items()}
    sup, ant, lat = A.humerus_frame(lm)
    out = {"lateral": {}, "medial": {}}

    def gap(p):
        return float(np.min(np.linalg.norm(mean - p, axis=1)))
    for name, pts in LATERAL.items():
        placed = [lm["EL"] + a * ant + p * sup - m * lat for a, p, m in pts]
        mid = 0.5 * (placed[0] + placed[1])
        r = mid - lm["EL"]
        out["lateral"][name] = {"gaps_mm": [gap(x) for x in placed],
                                "midpoint_from_EL": {"proximal": float(r @ sup), "anterior": float(r @ ant),
                                                     "lateral": float(r @ lat)}}
        print(f"{name:10s} extreme points {gap(placed[0]):5.1f} and {gap(placed[1]):5.1f} mm from the mean humerus;"
              f" midpoint prox {r @ sup:6.1f} ant {r @ ant:6.1f} lat {r @ lat:6.1f}")
    for name, (a, p, l) in MEDIAL.items():
        x = lm["EM"] + a * ant + p * sup + l * lat
        out["medial"][name] = {"gap_mm": gap(x)}
        print(f"{name:30s} centre {gap(x):5.1f} mm from the mean humerus")
    (root / "tools/research/r44a/out/bernholt_points.json").write_text(json.dumps(out, indent=1) + "\n")


if __name__ == "__main__":
    main()
