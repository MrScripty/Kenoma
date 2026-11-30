#!/usr/bin/env python3
"""Own-mesh stage 3: stage 1's measurement rules on the variant's bones, as stage 1 measured the atlas.

    .tools/seg-env/bin/python -I tools/research/ownmesh3/measure_stage3.py <worktree root>

The three mean bones (sexes weighted equally) as the variant `mean-bones` has them: each placed in the builder's
world frame by `models/imaging/multis-invitro/shape/stage3/atlas_map.json`, the ulna and radius then seated by the
variant's own `models/arm/variants/mean-bones/elbow-seated.json` (build it first:
`KENOMA_VARIANTS=mean-bones cargo run -p arm_builder -- --variants`), and measured by stage 1's `atlas` rule
unchanged (`../ownmesh1/measure.py`): surfaces sampled 0.5 mm apart, R24a's `measure`, R24b's `extras` and
`distal`, the humerus measures, and the frames, with the distal start along the seated forearm axis. So the row is
like for like with stage 1's atlas row (the atlas seated by the committed `elbow-seated.json`).

Writes `out/placed_measure.json`.
"""
import json
import os
import sys
from pathlib import Path

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh1"))
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh2"))
import measure as M  # noqa: E402
import measure_shapes as S  # noqa: E402

r24a, r24b, FL = M.r24a, M.r24b, M.FL
STAGE3 = "models/imaging/multis-invitro/shape/stage3"
SEATED = "models/arm/variants/mean-bones/elbow-seated.json"


def main():
    root = Path(sys.argv[1]).resolve()
    place = json.loads((root / STAGE3 / "atlas_map.json").read_text())["bones"]
    seat = json.loads((root / SEATED).read_text())["seating"]
    rot = np.array(seat["ulna"]["rotation"])
    tr = 1e3 * np.array(seat["ulna"]["translation"])
    slide = 1e3 * np.array(seat["radius_slide"])
    pts = {}
    for b in ("humerus", "ulna", "radius"):
        cols, F = S.read_ply(root / STAGE3 / f"{b}_mean.ply")
        V = S.apply(np.array(place[b]["placement_world_mm"]), np.c_[cols["x"], cols["y"], cols["z"]])
        if b == "ulna":
            V = V @ rot.T + tr
        elif b == "radius":
            V = V @ rot.T + tr + slide
        pts[b] = S.sample(V, F)
    hum, U, R = pts["humerus"], pts["ulna"], pts["radius"]
    distal_dir = -r24a.unit(np.array(seat["forearm_axis"]))
    # As r24a.atlas: anterior +x and lateral +z of the world frame.
    res = r24a.measure("mean bones (variant, seated)", R, U, hum, R, U, distal_dir, np.array([1.0, 0, 0]),
                       np.array([0, 0, 1.0]))
    res.update(r24b.extras(R, U, hum, R, U, distal_dir, np.array([0, 0, 1.0])))
    _, _, a_u = r24a.max_lengths(U, U, distal_dir)
    res["distal"] = r24b.distal(R, U, a_u, a=FL.shaft_axis(R, distal_dir))
    res["distal_forearm_axis"] = r24b.distal(R, U, a=distal_dir)
    hm, gh, el, em, _ = M.humerus_measures(hum, R, U, np.array([0.0, -1.0, 0.0]), 0.0)
    res.update(hm)
    T, lm, checks = M.frames(hum, R, U, U, gh, el, em, res, distal_dir)
    res.update({"isb_frames": {b: t.tolist() for b, t in T.items()}, "frame": "model world (variant mean-bones, seated), mm",
                "landmarks_world": {k: [float(x) for x in v] for k, v in lm.items()}, "frame_checks": checks})
    out = Path(HERE) / "out" / "placed_measure.json"
    out.write_text(json.dumps(S.jsonable(res), indent=1, sort_keys=True) + "\n")
    print("wrote", out)


if __name__ == "__main__":
    main()
