#!/usr/bin/env python3
"""Joint round J26: where the capitellum's centre lies against the elbow's flexion axis, on the nine MULTIS donors'
CT bones (own-mesh stage 1, as R52a used them), the atlas as the model seats it, and the model's own construction.

    .tools/seg-env/bin/python -I tools/research/j26/capitellum_flexion.py <worktree root> [--write]

Report: docs/plans/accurate-arm-baseline/reports/joints-j26.md, section 1.

Inputs (committed): models/imaging/multis-invitro/bones/d<donor>_{humerus,ulna,radius}.ply (our segmentations of
MULTIS in vitro CT, CC BY 4.0, `multis-simtk`, `schimmoeller2020`), tools/research/ownmesh1/out/d<donor>_measure.json
(sex, age, the humerus's ISB frame), and for the atlas the BodyParts3D bones seated by models/arm/elbow-seated.json.
No scan is read.

The capitellum's centre C: R52a's two sphere fits (`../r52a/capitellum_axis.py`): `window` (primary) and `patch`.

The flexion axis, four constructions (every rule is constructed here or named; no paper defines this measurement):
    troch   (primary) the trochlea alone as a solid of revolution whose radius is a degree-6 polynomial of position
            along the axis (the builder's own trochlea, `crates/arm_builder/src/elbow.rs` `trial`), fitted to the
            outermost humerus points (R24a's `outer`, 1 mm x 4 degree cells) within 4 mm of the ulna, trimmed twice
            at 1 mm. The ulna turns on the trochlea, so this is the axis the notch's mate turns about.
    band    the same points, R24a's banded surface of revolution (each 1 mm band its own radius): a second reading
            of the trochlea's axis.
    both    R24a's banded surface of revolution fitted to the humerus within 4 mm of the ulna and the radius (the
            axis R52a reported C against: trochlea and capitellum together).
    model   the builder's construction: the trochlea's polynomial and a ball for the capitellum centred on the axis,
            fitted together (the window's capitellum points), trimmed twice at 1 mm. C lies on it by construction;
            the free C's distance from it, and the misfit the constraint costs, are reported.
The offset: C less its foot on the axis, in the plane square to the axis: + anterior along the humerus's ISB X made
square to the axis, + distal along the axis crossed with that, pointing away from the shoulder. Its angle is
measured from anterior towards distal. The along-axis position is not part of the offset.

Repeatability: window and patch are two fits of C; troch and band two fits of the trochlea's axis. For each pair the
mean difference, the within-donor SD (sqrt(mean d^2 / 2)) and the repeatability coefficient (2.77 times it).
Averages weight the sexes equally (owner, 2026-11-29): the mean of the women's and the men's means; the SD is that of
the equal mixture.

--write writes tools/research/j26/out_capitellum_flexion.json and out_tables.txt.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import minimize
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r52a"))
sys.path.insert(0, str(HERE.parent / "r24a"))
import capitellum_axis as r52a  # noqa: E402
import elbow_end_ct as r24a  # noqa: E402

DEGREE = 6
TRIM_MM = 1.0
AXES = ("troch", "band", "both", "model")
FITS = ("window", "patch")
unit = r52a.unit


def poly_residuals(s, r, degree=DEGREE):
    mid, half = 0.5 * (s.max() + s.min()), 0.5 * (s.max() - s.min())
    u = (s - mid) / half
    coef = np.polyfit(u, r, degree)
    return r - np.polyval(coef, u)


def ball_on_axis(s, rho):
    """The builder's ball centred on the axis: s^2 + rho^2 = 2 c s + (R^2 - c^2), a straight line in s."""
    y = s * s + rho * rho
    slope, icept = np.polyfit(s, y, 1)
    c = 0.5 * slope
    R = np.sqrt(max(icept + c * c, 1e-9))
    return c, R, np.hypot(s - c, rho) - R


def along_radius(P, d, p):
    f1, f2 = r24a.frame(d)
    Q = P - p
    return Q @ d, np.hypot(Q @ f1, Q @ f2)


def adjusted(x, d0, p0):
    e1, e2 = r24a.frame(d0)
    return unit(d0 + x[0] * e1 + x[1] * e2), p0 + x[2] * e1 + x[3] * e2


def fit_axis(T, Cp, d0, p0, with_ball):
    """The trochlea's polynomial solid of revolution about an adjusted axis, with the ball on the axis if
    `with_ball`; trimmed twice at TRIM_MM. Returns the axis, the rms of each part and, with the ball, its centre."""
    T, Cp = T.copy(), (Cp.copy() if Cp is not None else None)
    d, p = unit(d0), p0.copy()
    for _ in range(3):
        def cost(x, d=d, p=p):
            dd, pp = adjusted(x, d, p)
            s, r = along_radius(T, dd, pp)
            e = poly_residuals(s, r)
            total = (e ** 2).sum()
            if with_ball:
                s2, r2 = along_radius(Cp, dd, pp)
                total += (ball_on_axis(s2, r2)[2] ** 2).sum()
            return total
        res = minimize(cost, np.zeros(4), method="Nelder-Mead",
                       options={"initial_simplex": np.vstack([np.zeros(4), np.diag([0.05, 0.05, 1.0, 1.0])]),
                                "xatol": 1e-7, "fatol": 1e-9, "maxiter": 4000, "maxfev": 8000})
        d, p = adjusted(res.x, d, p)
        s, r = along_radius(T, d, p)
        keep = np.abs(poly_residuals(s, r)) < TRIM_MM
        T = T[keep]
        if with_ball:
            s2, r2 = along_radius(Cp, d, p)
            keep = np.abs(ball_on_axis(s2, r2)[2]) < TRIM_MM
            Cp = Cp[keep]
    s, r = along_radius(T, d, p)
    out = {"axis": d, "point": p, "trochlea_rms": float(np.sqrt((poly_residuals(s, r) ** 2).mean())),
           "trochlea_points": int(len(T))}
    if with_ball:
        s2, r2 = along_radius(Cp, d, p)
        c, R, e = ball_on_axis(s2, r2)
        out.update({"ball_centre": p + c * d, "ball_radius": float(R), "ball_rms": float(np.sqrt((e ** 2).mean())),
                    "ball_points": int(len(Cp))})
    return out


def offset(C, d, p, X, Y):
    """C against the axis (d, p): anterior and distal in the plane square to the axis, mm; and the distance."""
    v = (C - p) - ((C - p) @ d) * d
    ant = unit(X - (X @ d) * d)
    dist = np.cross(d, ant)
    dist = dist if dist @ (-Y) > 0 else -dist
    a, b = float(v @ ant), float(v @ dist)
    return {"anterior": a, "distal": b, "distance": float(np.hypot(a, b)),
            "angle_deg": float(np.degrees(np.arctan2(b, a)))}


def measure(name, H, U, R, Th, sex, model_axis=None):
    X, Y, Z = Th[:3, 0], Th[:3, 1], Th[:3, 2]
    distal = -Y
    ap = r52a.proximal_axis(R, distal)
    wall_c, wall_r, _ = r52a.sliced_centre(R, ap, (R @ ap).max(), 2.5, 7.5)
    Hd = H[(H @ distal) > (H @ distal).max() - 70.0]
    near_both = cKDTree(np.r_[U, R]).query(Hd, distance_upper_bound=4.0)[0] < 4.0
    near_ulna = cKDTree(U).query(Hd, distance_upper_bound=4.0)[0] < 4.0
    _, fa, fp = r24a.flexion_axis(Hd[near_both][::2], Z)
    fa = fa if fa @ Z > 0 else -fa
    _, ta, tp = r24a.flexion_axis(Hd[near_ulna][::2], Z)
    ta = ta if ta @ Z > 0 else -ta
    seed = r52a.head_line_seed(Hd, wall_c, ap)
    lat0 = unit(Z - (Z @ Y) * Y)
    ant0 = unit(np.cross(Y, lat0))
    ant0 = ant0 if ant0 @ X > 0 else -ant0
    caps = {"window": r52a.capitellum_window(Hd, seed, Y, lat0, ant0, wall_c, wall_r),
            "patch": r52a.capitellum_patch(Hd, seed, Y)}
    # The window's own points, for the model's ball (as R52a's window selects them).
    Cw, rw = caps["window"][0], caps["window"][1]
    q = Hd - Cw
    th = np.degrees(np.arctan2(q @ ant0, -(q @ Y)))
    z = (Hd - wall_c) @ lat0
    win = Hd[(th > -20) & (th < 110) & (np.abs(z) < 0.75 * wall_r) & (np.abs(np.linalg.norm(q, axis=1) - rw) < 1.0)]
    T = r24a.outer(Hd[near_ulna], ta, tp)
    troch = fit_axis(T, None, ta, tp, False)
    model = fit_axis(T, win, ta, tp, True)
    axes = {"troch": (troch["axis"], troch["point"]), "band": (ta, tp), "both": (fa, fp),
            "model": (model["axis"], model["point"])}
    if model_axis is not None:
        axes["model_own"] = model_axis
    out = {"name": name, "sex": sex, "capitellum": {}, "offsets": {},
           "troch_fit": {k: (v.tolist() if isinstance(v, np.ndarray) else v) for k, v in troch.items()},
           "model_fit": {k: (v.tolist() if isinstance(v, np.ndarray) else v) for k, v in model.items()},
           "axis_angles_deg": {k: float(np.degrees(np.arccos(min(1.0, abs(v[0] @ troch["axis"])))))
                               for k, v in axes.items()},
           "head_radius": wall_r}
    for cname, (C, r, rms, npts) in caps.items():
        out["capitellum"][cname] = {"radius": r, "rms": rms, "points": npts}
        for aname, (d, p) in axes.items():
            out["offsets"][f"{cname}/{aname}"] = offset(C, d, p, X, Y)
    out["model_ball_vs_free"] = {"distance_mm": float(np.linalg.norm(model["ball_centre"] - Cw)),
                                 "ball_radius": model["ball_radius"], "ball_rms": model["ball_rms"],
                                 "free_radius": rw, "free_rms": caps["window"][2]}
    # Each axis against the humeral long axis (bottlang2000's reading: the frontal plane, the medial side, from the
    # distal humeral axis; as `real_elbow_seating.rs` `axis_to_humerus`) and against the forearm's rotation axis
    # (R52a's primary: the radial head's wall centre to the ulnar head's centre; veeger1997's angle and least
    # distance, signed + where the forearm axis passes anterior of the flexion axis).
    au = r52a.principal(U)[1]
    au = au if au @ distal > 0 else -au
    uh_c, _, _ = r52a.sliced_centre(U, au, (U @ au).max(), 3.0, 9.0, least=30)
    fore = unit(wall_c - uh_c)
    out["relations"] = {}
    for aname, (d, p) in axes.items():
        front = unit(np.cross(Y, d))
        frontal = lambda v: v - front * (v @ front)  # noqa: E731
        to_hum = float(np.degrees(np.arccos(unit(frontal(-d)) @ unit(frontal(-Y)))))
        n = np.cross(d, fore)
        n = unit(n if n @ X > 0 else -n)
        ang = float(np.degrees(np.arccos(np.clip(d @ fore, -1, 1))))
        out["relations"][aname] = {"to_humerus_deg": to_hum, "to_forearm_deg": max(ang, 180 - ang),
                                   "forearm_distance_mm": float((wall_c - p) @ n)}
    return out


def donor(root, d):
    m = json.loads((root / "tools/research/ownmesh1/out" / f"d{d}_measure.json").read_text())
    pts = {b: r52a.sample(*r52a.read_ply(root / "models/imaging/multis-invitro/bones" / f"d{d}_{b}.ply"))
           for b in ("humerus", "ulna", "radius")}
    out = measure(f"MULTIS {d}", pts["humerus"], pts["ulna"], pts["radius"], np.array(m["isb_frames"]["humerus"]),
                  m["sex"])
    out.update({"donor": d, "age": m["age"], "rotation_proxy_deg": m["rotation_proxy_deg"]})
    return out


def atlas(root):
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())
    s = seat["seating"]
    rot = np.array(s["ulna"]["rotation"])
    tr = 1e3 * np.array(s["ulna"]["translation"])
    slide = 1e3 * np.array(s["radius_slide"])
    obj = root / r52a.ATLAS
    H = r52a.sample(*r52a.read_obj(obj / "FJ3368.obj"))
    U = r52a.sample(*r52a.read_obj(obj / "FJ3391.obj")) @ rot.T + tr
    R = r52a.sample(*r52a.read_obj(obj / "FJ3349.obj")) @ rot.T + tr + slide
    Th, _, _ = r52a.atlas_frame(root)
    hu = seat["humeroulnar"]
    own = (unit(np.array(hu["axis"])), 1e3 * np.array(hu["axis_point"]))
    out = measure("atlas (seated)", H, U, R, Th, "not applicable", model_axis=own)
    C = 1e3 * np.array(seat["humeroradial"]["centre"])
    out["model_own_C"] = offset(C, own[0], own[1], Th[:3, 0], Th[:3, 1])
    return out


def stats(rows, key, q):
    v = [r["offsets"][key][q] for r in rows]
    return r52a.sexes_equal(v, [r["sex"] for r in rows])


def tables(rows, arm):
    L = ["J26: the capitellum's centre against the flexion axis (mm; + anterior, + distal, in the plane square to the "
         "axis)", "",
         "donor | sex | age | rotation proxy | C window r (rms) | troch: anterior / distal / distance / angle | "
         "band | both (R52a's) | free C from the model's ball (mm) | trochlea rms troch / model | ball rms on axis / "
         "free"]
    for r in rows:
        o = r["offsets"]
        w = r["capitellum"]["window"]
        mb = r["model_ball_vs_free"]
        L.append(f"{r['donor']} | {r['sex']} | {r['age']:.0f} | {r['rotation_proxy_deg']:.0f} | {w['radius']:.2f} "
                 f"({w['rms']:.2f}) | {o['window/troch']['anterior']:+.2f} / {o['window/troch']['distal']:+.2f} / "
                 f"{o['window/troch']['distance']:.2f} / {o['window/troch']['angle_deg']:+.0f} | "
                 f"{o['window/band']['anterior']:+.2f} / {o['window/band']['distal']:+.2f} | "
                 f"{o['window/both']['anterior']:+.2f} / {o['window/both']['distal']:+.2f} / "
                 f"{o['window/both']['distance']:.2f} | {mb['distance_mm']:.2f} | {r['troch_fit']['trochlea_rms']:.2f}"
                 f" / {r['model_fit']['trochlea_rms']:.2f} | {mb['ball_rms']:.2f} / {mb['free_rms']:.2f}")
    L.append("")
    L.append("reading (C fit / axis) | anterior: sexes equal mean +/- SD [F; M] | distal | distance")
    pooled = {}
    for c in FITS:
        for a in AXES:
            key = f"{c}/{a}"
            res = {q: stats(rows, key, q) for q in ("anterior", "distal", "distance")}
            pooled[key] = res
            L.append(f"{key} | " + " | ".join(f"{res[q][0]:+.2f} +/- {res[q][1]:.2f} [{r52a.fmt_groups(res[q][2])}]"
                                              for q in ("anterior", "distal", "distance")))
    L.append("")
    L.append("repeatability | quantity | mean difference | SD of differences | within-donor SD | repeatability "
             "coefficient | largest |difference|")
    rep = {}
    for label, k1, k2 in [("C fit: window - patch (troch axis)", "window/troch", "patch/troch"),
                          ("C fit: window - patch (model axis)", "window/model", "patch/model"),
                          ("trochlea's axis: troch - band (window C)", "window/troch", "window/band"),
                          ("not a repeat: troch - both (window C)", "window/troch", "window/both")]:
        for q in ("anterior", "distal"):
            st = r52a.repeat([r["offsets"][k1][q] for r in rows], [r["offsets"][k2][q] for r in rows])
            rep[f"{label} ({q})"] = st
            L.append(f"{label} | {q} | {st['mean_difference']:+.2f} | {st['sd_difference']:.2f} | "
                     f"{st['within_sd']:.2f} | {st['repeatability_coefficient']:.2f} | "
                     f"{st['largest_abs_difference']:.2f}")
    L.append("")
    ang = {k: [r["axis_angles_deg"][k] for r in rows] for k in ("band", "both", "model")}
    L.append("axis angle from troch (deg, mean / max): " + "; ".join(
        f"{k} {np.mean(v):.1f} / {np.max(v):.1f}" for k, v in ang.items()))
    an = np.array([r["offsets"]["window/troch"]["anterior"] for r in rows])
    di = np.array([r["offsets"]["window/troch"]["distal"] for r in rows])
    sz = np.array([r["head_radius"] for r in rows])
    rot = np.array([r["rotation_proxy_deg"] for r in rows])
    L.append(f"window/troch against the radial head's radius: r = {np.corrcoef(sz, an)[0, 1]:+.2f} (anterior), "
             f"{np.corrcoef(sz, di)[0, 1]:+.2f} (distal); against the rotation proxy: "
             f"{np.corrcoef(rot, an)[0, 1]:+.2f}, {np.corrcoef(rot, di)[0, 1]:+.2f}")
    L.append("")
    L.append("axis | to the humeral long axis, medial (deg; bottlang2000 86.1 +/- 2.5) | to the forearm axis (deg; "
             "veeger1997 94, nikooyan2011 96.3) | forearm axis's least distance, signed + anterior (mm; veeger1997 "
             "about 4) | |least distance|: sexes equal mean +/- SD")
    rel = {}
    for a in AXES:
        res = {q: r52a.sexes_equal([r["relations"][a][q] for r in rows], [r["sex"] for r in rows])
               for q in ("to_humerus_deg", "to_forearm_deg", "forearm_distance_mm")}
        ab = r52a.sexes_equal([abs(r["relations"][a]["forearm_distance_mm"]) for r in rows],
                              [r["sex"] for r in rows])
        rel[a] = {**res, "abs_forearm_distance_mm": ab}
        L.append(f"{a} | " + " | ".join(f"{res[q][0]:.2f} +/- {res[q][1]:.2f} [{r52a.fmt_groups(res[q][2])}]"
                                         for q in ("to_humerus_deg", "to_forearm_deg", "forearm_distance_mm"))
                 + f" | {ab[0]:.2f} +/- {ab[1]:.2f}")
    L.append("per donor, troch / model: to humerus; least distance: " + "; ".join(
        f"{r['donor']} {r['relations']['troch']['to_humerus_deg']:.1f}/{r['relations']['model']['to_humerus_deg']:.1f}"
        f" {r['relations']['troch']['forearm_distance_mm']:+.2f}/{r['relations']['model']['forearm_distance_mm']:+.2f}"
        for r in rows))
    ar = arm["relations"]
    L.append("atlas (seated): " + "; ".join(
        f"{k} to humerus {v['to_humerus_deg']:.1f}, to forearm {v['to_forearm_deg']:.1f}, least distance "
        f"{v['forearm_distance_mm']:+.2f}" for k, v in ar.items()))
    L.append("")
    o = arm["offsets"]
    L.append(f"{arm['name']}: window C against troch {o['window/troch']['anterior']:+.2f} / "
             f"{o['window/troch']['distal']:+.2f} ({o['window/troch']['distance']:.2f}); band "
             f"{o['window/band']['anterior']:+.2f} / {o['window/band']['distal']:+.2f}; both "
             f"{o['window/both']['anterior']:+.2f} / {o['window/both']['distal']:+.2f}; patch C against troch "
             f"{o['patch/troch']['anterior']:+.2f} / {o['patch/troch']['distal']:+.2f}")
    L.append(f"    against the model's own axis (elbow-seated.json humeroulnar): window C "
             f"{o['window/model_own']['anterior']:+.2f} / {o['window/model_own']['distal']:+.2f} "
             f"({o['window/model_own']['distance']:.2f}); patch C {o['patch/model_own']['anterior']:+.2f} / "
             f"{o['patch/model_own']['distal']:+.2f}; the model's own C {arm['model_own_C']['anterior']:+.2f} / "
             f"{arm['model_own_C']['distal']:+.2f}; this script's model construction on the atlas: ball "
             f"{arm['model_ball_vs_free']['distance_mm']:.2f} mm from the window C; troch axis "
             f"{arm['axis_angles_deg']['model_own']:.1f} deg from the model's own")
    return "\n".join(L) + "\n", {"pooled": pooled, "repeatability": rep, "relations": rel}


def main():
    root = Path(sys.argv[1]).resolve()
    rows = []
    for d in r52a.DONORS:
        rows.append(donor(root, d))
        o = rows[-1]["offsets"]["window/troch"]
        print(d, rows[-1]["sex"], f"anterior {o['anterior']:+.2f} distal {o['distal']:+.2f}", flush=True)
    arm = atlas(root)
    text, summary = tables(rows, arm)
    print(text)
    if "--write" in sys.argv:
        (HERE / "out_tables.txt").write_text(text)
        (HERE / "out_capitellum_flexion.json").write_text(
            json.dumps({"donors": rows, "atlas": arm, "summary": summary}, indent=1, sort_keys=True,
                       default=lambda x: x.tolist() if isinstance(x, np.ndarray) else float(x)) + "\n")


if __name__ == "__main__":
    main()
