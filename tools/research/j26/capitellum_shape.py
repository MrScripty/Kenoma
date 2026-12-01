#!/usr/bin/env python3
"""Joint round J26: is the capitellum a ball off the trochlea's axis, or a solid of revolution about it?

    .tools/seg-env/bin/python -I tools/research/j26/capitellum_shape.py <worktree root>

On each MULTIS donor (own-mesh stage 1 bones) and the seated atlas, the capitellum's window points
(`capitellum_flexion.py`, R52a's window) are described three ways about the trochlea's own axis (`troch`):
    ball      R52a's free sphere (centre anywhere);
    sor       a solid of revolution about the trochlea's axis: the distance from the axis a quadratic of position
              along it (a torus-like surface whose sagittal sections are circles centred on the axis);
    sagittal  in 2 mm bands along the axis, a circle fitted in the plane square to the axis; its centre's
              distance from the axis.
If the capitellum's sagittal sections are centred on the trochlea's axis (sor fits as well as the ball and the
sagittal centres lie on the axis), the ball's centre lies off the axis only because the surface is curved more
tightly side to side than front to back: the flexion axis then carries the capitellum round without the radial head
being pushed off it.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "r52a"))
sys.path.insert(0, str(HERE.parent / "r24a"))
import capitellum_flexion as j26  # noqa: E402
import capitellum_axis as r52a  # noqa: E402
import elbow_end_ct as r24a  # noqa: E402

unit = r52a.unit


def shape(H, U, R, Th):
    X, Y, Z = Th[:3, 0], Th[:3, 1], Th[:3, 2]
    distal = -Y
    ap = r52a.proximal_axis(R, distal)
    wc, wr, _ = r52a.sliced_centre(R, ap, (R @ ap).max(), 2.5, 7.5)
    Hd = H[(H @ distal) > (H @ distal).max() - 70.0]
    near_ulna = cKDTree(U).query(Hd, distance_upper_bound=4.0)[0] < 4.0
    _, ta, tp = r24a.flexion_axis(Hd[near_ulna][::2], Z)
    ta = ta if ta @ Z > 0 else -ta
    seed = r52a.head_line_seed(Hd, wc, ap)
    lat0 = unit(Z - (Z @ Y) * Y)
    ant0 = unit(np.cross(Y, lat0))
    ant0 = ant0 if ant0 @ X > 0 else -ant0
    C, rw, rms, _ = r52a.capitellum_window(Hd, seed, Y, lat0, ant0, wc, wr)
    q = Hd - C
    th = np.degrees(np.arctan2(q @ ant0, -(q @ Y)))
    z = (Hd - wc) @ lat0
    win = Hd[(th > -20) & (th < 110) & (np.abs(z) < 0.75 * wr) & (np.abs(np.linalg.norm(q, axis=1) - rw) < 1.0)]
    troch = j26.fit_axis(r24a.outer(Hd[near_ulna], ta, tp), None, ta, tp, False)
    a, p = troch["axis"], troch["point"]
    s, rho = j26.along_radius(win, a, p)
    co = np.polyfit(s, rho, 2)
    e = rho - np.polyval(co, s)
    e1, e2 = r24a.frame(a)
    bands = []
    for b in np.arange(np.floor(s.min()), s.max(), 2.0):
        sel = (s >= b) & (s < b + 2.0)
        if sel.sum() < 40:
            continue
        Q = win[sel] - p
        c2, rr = r52a.circle_fit(np.c_[Q @ e1, Q @ e2])
        bands.append({"along": float(b + 1.0), "centre_from_axis": float(np.hypot(*c2)), "radius": rr,
                      "points": int(sel.sum())})
    return {"ball_rms": rms, "ball_radius": rw, "sor_rms": float(np.sqrt((e ** 2).mean())),
            "sor_curvature": float(co[0]), "rho_range": [float(rho.min()), float(rho.max())], "bands": bands,
            "points": int(len(win))}


def main():
    root = Path(sys.argv[1]).resolve()
    for d in r52a.DONORS:
        m = json.loads((root / "tools/research/ownmesh1/out" / f"d{d}_measure.json").read_text())
        pts = {b: r52a.sample(*r52a.read_ply(root / "models/imaging/multis-invitro/bones" / f"d{d}_{b}.ply"))
               for b in ("humerus", "ulna", "radius")}
        r = shape(pts["humerus"], pts["ulna"], pts["radius"], np.array(m["isb_frames"]["humerus"]))
        cent = [round(b["centre_from_axis"], 2) for b in r["bands"]]
        print(f"{d} {m['sex']}: ball rms {r['ball_rms']:.2f} (r {r['ball_radius']:.1f}); sor about the trochlea's "
              f"axis rms {r['sor_rms']:.2f}; sagittal circle centres from the axis by 2 mm band {cent}; "
              f"distance from axis {r['rho_range'][0]:.1f}-{r['rho_range'][1]:.1f}", flush=True)


if __name__ == "__main__":
    main()
