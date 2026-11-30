#!/usr/bin/env python3
"""Carpus round 7: the pisiform's seat on the triquetrum and the first metacarpal's on the trapezium, measured in
the Brown carpal database and read on the seated atlas.

    .tools/seg-env/bin/python3 -I tools/research/cr7/carpal_relations.py [--write | --check]

Data (measured; `akhbari2019`, `moore2007`; MIT licence, "Copyright (c) 2019, Brown University."): the neutral
static CT surfaces of every wrist of `Orthog_Tasks` and `CombinedMotion_Tasks` (30 volunteers, 15 women and 15 men,
60 wrists), fetched by `tools/research/cr6/fetch_brown.sh` into the git-ignored `local/research-data/brown-carpal-db/`.
Only numbers are parsed from it (run with `python3 -I`). Each wrist's sex is kept in the output.

What it derives, each wrist in its own radius coordinate system (RCS, as `tools/research/cr6/pisiform_kinematics.py`
builds it: distal along the radius shaft, ulnar against its radial axis, palmar from the triquetrum towards the
pisiform):
1. The pisiform's seat: its centroid from the triquetrum's (distal, ulnar, palmar mm); the pisotriquetral space
   and the pisiform–hamate space (carpus round 1's signed closest-surface gap, `meshes.gap`); the pisiform's
   distal pole (its most distal vertex) to the hook of the hamate (its most palmar vertex), as carpus round 6.
   Lengths are scaled to the atlas by the cube root of the triquetrum's volume (atlas / wrist), the spaces not
   (cartilage is not proportional to size; carpus round 1's rule).
2. The first metacarpal's seat: the trapeziometacarpal space (the same gap) and MC1's base (its 3 mm most proximal
   along its long axis) from the trapezium's centroid. (Neutral scans only: the ReadMe warns that the
   metacarpals' motions are unreliable, not their neutral surfaces.)
The means weight the sexes equally (owner, 2026-11-29): the mean of the women's and the men's means, with the
spread of that equal mixture.

On the atlas (BodyParts3D 4.0, committed), each carpal at its pose in `carpus_seating_jr15.json` and the first
metacarpal moved with the capitate (the hand), as the arm builder seats them, the same relations are read in the
seat file's RCS axes (`rcs_axes_in_atlas`).

The fit (`pisiform_fit`; derived): the pisiform's translation in the RCS, its attitude kept (judged), that brings
its centroid relation to the triquetrum and its two spaces nearest the Brown means, each residual in that
relation's standard deviation (equal-sex). `--write` writes `out_carpal_relations.json` and the seating file
`models/atlas/bodyparts3d/carpus_seating_cr7.json` (jr15 with the pisiform moved); `--check` recomputes and
compares both.
"""
import copy
import glob
import json
import math
import os
import sys

import numpy as np
from scipy.optimize import least_squares

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
from local_root import research_data  # noqa: E402
import meshes as M  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ATLAS = os.path.join(ROOT, "models", "atlas", "bodyparts3d")
SEAT_IN = os.path.join(ATLAS, "carpus_seating_jr15.json")
SEAT_OUT = os.path.join(ATLAS, "carpus_seating_cr7.json")
OUT = os.path.join(HERE, "out_carpal_relations.json")
# Own-mesh stage 4a: `--seat-in FILE --seat-out FILE --out FILE` run the same fit on another seat (the variant
# mean-bones' carpus, tools/research/ownmesh4/README.md).
for _flag, _name in (("--seat-in", "SEAT_IN"), ("--seat-out", "SEAT_OUT"), ("--out", "OUT")):
    if _flag in sys.argv:
        globals()[_name] = os.path.abspath(sys.argv[sys.argv.index(_flag) + 1])
TASKS = ["Orthog_Tasks", "CombinedMotion_Tasks"]
BONES = ["rad", "uln", "sca", "lun", "trq", "pis", "tpd", "tpm", "cap", "ham",
         "mc1", "mc2", "mc3", "mc4", "mc5"]
I = {b: i for i, b in enumerate(BONES)}
ATLAS_FILES = {"trq": "FJ3390", "pis": "FJ3382", "ham": "FJ3367", "tpm": "FJ3388", "cap": "FJ3361",
               "mc1": "FJ3350", "mc5": "FJ3358"}
SEAT_NAMES = {"trq": "Triquetrum", "pis": "Pisiform", "ham": "Hamate", "tpm": "Trapezium", "cap": "Capitate"}
POLE_MM = 2.0   # vertices within this of the extreme make the pole or the hook (as pisiform.rs)
BASE_MM = 3.0   # MC1's base: within this of its proximal end


def database():
    root = research_data("brown-carpal-db")
    found = glob.glob(os.path.join(root, "extracted", "*", "_Database"))
    if not found:
        sys.exit(f"no Brown carpal database under {root}: run tools/research/cr6/fetch_brown.sh")
    return found[0]


def extreme(V, direction, within=POLE_MM):
    s = V @ direction
    return V[s >= s.max() - within].mean(axis=0)


def long_axis(V):
    """MC1's long axis: the principal axis of its vertices, pointing from the base (the end nearer `towards`)."""
    c = V.mean(axis=0)
    _, _, vt = np.linalg.svd(V - c, full_matrices=False)
    return vt[0]


def base_of(V, towards):
    """The centroid of MC1's base: vertices within BASE_MM of its end nearer `towards` (the trapezium)."""
    axis = long_axis(V)
    if (towards - V.mean(axis=0)) @ axis > 0:
        axis = -axis
    s = V @ axis
    return V[s <= s.min() + BASE_MM].mean(axis=0), axis


def relations(meshes, axes):
    """The relations of one wrist (or the atlas), mm, in its (distal, ulnar, palmar) axes."""
    distal, ulnar, palmar = axes
    frame = np.array([distal, ulnar, palmar])
    c = {b: m.centroid() for b, m in meshes.items()}
    pis, trq, ham = meshes["pis"], meshes["trq"], meshes["ham"]
    hook = extreme(ham.V, palmar)
    pole = extreme(pis.V, distal)
    base, mc1_axis = base_of(meshes["mc1"].V, c["tpm"])
    return {
        "pisiform_from_triquetrum": (frame @ (c["pis"] - c["trq"])).tolist(),
        "pisotriquetral_space": M.gap(trq, pis),
        "pisiform_hamate_space": M.gap(pis, ham),
        "pole_to_hook": float(np.linalg.norm(pole - hook)),
        "trapeziometacarpal_space": M.gap(meshes["tpm"], meshes["mc1"]),
        "mc1_base_from_trapezium": (frame @ (base - c["tpm"])).tolist(),
        "mc1_axis": (frame @ mc1_axis).tolist(),
        "triquetrum_volume": trq.volume(),
        "trapezium_volume": meshes["tpm"].volume(),
    }


def brown():
    db = database()
    out = []
    for task in TASKS:
        for subject in sorted(glob.glob(os.path.join(db, task, "*", "*", "*"))):
            sid = os.path.basename(subject)
            demo = open(glob.glob(os.path.join(subject, "*_demographic.txt"))[0]).read().split()
            for side, word in (("R", "Right"), ("L", "Left")):
                info = os.path.join(subject, word + "Info")
                if not os.path.isdir(info):
                    continue
                cents = np.loadtxt(glob.glob(os.path.join(info, "*_inertia_*.dat"))[0])
                c = [cents[5 * i] for i in range(15)]
                rcs = np.loadtxt(glob.glob(os.path.join(info, "*_RCS_*.dat"))[0])[:3]
                x, y, z = rcs[:, 0], rcs[:, 1], rcs[:, 2]
                distal = np.sign((c[I["cap"]] - c[I["rad"]]) @ x) * x
                palmar = np.sign((c[I["pis"]] - c[I["trq"]]) @ z) * z
                ulnar = -y
                if (c[I["uln"]] - c[I["rad"]]) @ ulnar <= 0:
                    sys.exit(f"{sid}{side}: the ulna is not ulnar of the radius in its RCS")
                iv = os.path.join(subject, word + "IV")
                meshes = {b: M.read_iv(glob.glob(os.path.join(iv, f"*_{b}_{side}.iv"))[0])
                          for b in ("trq", "pis", "ham", "tpm", "mc1")}
                r = relations(meshes, (distal, ulnar, palmar))
                r.update({"task": task, "subject": sid, "side": side, "sex": demo[0],
                          "age": float(demo[1]) if len(demo) > 1 else None})
                out.append(r)
                print(f"  {sid}{side} {demo[0]}: pisiform {np.round(r['pisiform_from_triquetrum'], 1)}, "
                      f"PT {r['pisotriquetral_space']:.2f}, PH {r['pisiform_hamate_space']:.2f}, "
                      f"TM {r['trapeziometacarpal_space']:.2f}", flush=True)
    return out


def equal_sex(values, sexes):
    """The mean weighting the sexes equally, and the SD of that equal mixture (and each sex's mean, SD, n)."""
    values = np.asarray(values, dtype=float)
    sexes = np.asarray(sexes)
    groups = {}
    for s in ("F", "M"):
        v = values[sexes == s]
        groups[s] = {"mean": v.mean(axis=0), "sd": v.std(axis=0, ddof=1), "n": int(len(v))}
    mean = 0.5 * (groups["F"]["mean"] + groups["M"]["mean"])
    var = 0.5 * (groups["F"]["sd"] ** 2 + groups["M"]["sd"] ** 2) \
        + 0.25 * (groups["F"]["mean"] - groups["M"]["mean"]) ** 2
    rnd = (lambda x: np.round(x, 3).tolist())
    return {"mean": rnd(mean), "sd": rnd(np.sqrt(var)),
            "by_sex": {s: {"mean": rnd(g["mean"]), "sd": rnd(g["sd"]), "n": g["n"]} for s, g in groups.items()}}


def atlas(seat):
    a = seat["adopted"]
    ax = seat["rcs_axes_in_atlas"]
    axes = (np.array(ax["distal"]), np.array(ax["ulnar"]), np.array(ax["volar"]))
    cap = a["bones"]["Capitate"]
    meshes = {}
    for b, fid in ATLAS_FILES.items():
        m = M.read_obj(os.path.join(ATLAS, "original", "release4.0_isa_obj99", fid + ".obj"))
        if b in SEAT_NAMES:
            bone = a["bones"][SEAT_NAMES[b]]
        else:
            bone = cap  # the metacarpals move with the capitate (the hand)
        meshes[b] = m.moved(bone["rotation"], bone["translation"])
    return meshes, axes


def main():
    check = "--check" in sys.argv[1:]
    write = "--write" in sys.argv[1:]
    print("Brown carpal database, neutral scans:")
    rows = brown()
    sexes = [r["sex"] for r in rows]
    with open(SEAT_IN) as fh:
        seat = json.load(fh)
    meshes, axes = atlas(seat)
    model = relations(meshes, axes)
    # Lengths scaled to the atlas by the triquetrum's (pisiform) or the trapezium's (MC1) size.
    s_trq = [(model["triquetrum_volume"] / r["triquetrum_volume"]) ** (1 / 3) for r in rows]
    s_tpm = [(model["trapezium_volume"] / r["trapezium_volume"]) ** (1 / 3) for r in rows]
    measured = {
        "pisiform_from_triquetrum": equal_sex(
            [np.array(r["pisiform_from_triquetrum"]) * s for r, s in zip(rows, s_trq)], sexes),
        "pisiform_from_triquetrum_unscaled": equal_sex([r["pisiform_from_triquetrum"] for r in rows], sexes),
        "pisotriquetral_space": equal_sex([r["pisotriquetral_space"] for r in rows], sexes),
        "pisiform_hamate_space": equal_sex([r["pisiform_hamate_space"] for r in rows], sexes),
        "pole_to_hook": equal_sex([r["pole_to_hook"] * s for r, s in zip(rows, s_trq)], sexes),
        "trapeziometacarpal_space": equal_sex([r["trapeziometacarpal_space"] for r in rows], sexes),
        "mc1_base_from_trapezium": equal_sex(
            [np.array(r["mc1_base_from_trapezium"]) * s for r, s in zip(rows, s_tpm)], sexes),
        "mc1_axis": equal_sex([r["mc1_axis"] for r in rows], sexes),
        "size_scale_triquetrum": equal_sex(s_trq, sexes),
        "size_scale_trapezium": equal_sex(s_tpm, sexes),
    }

    # The pisiform's fit: a translation d (RCS mm: distal, ulnar, palmar), its attitude kept (judged).
    target = measured["pisiform_from_triquetrum"]
    pt, ph = measured["pisotriquetral_space"], measured["pisiform_hamate_space"]
    frame = np.array(axes)  # rows: distal, ulnar, palmar (atlas)
    pis0 = meshes["pis"]

    def placed(d):
        return M.Mesh(pis0.V + frame.T @ d, pis0.F)

    def residual(d):
        p = placed(d)
        rel = frame @ (p.centroid() - meshes["trq"].centroid())
        return np.concatenate([
            (rel - np.array(target["mean"])) / np.array(target["sd"]),
            [(M.gap(meshes["trq"], p) - pt["mean"]) / pt["sd"],
             (M.gap(p, meshes["ham"]) - ph["mean"]) / ph["sd"]],
        ])

    fit = least_squares(residual, np.zeros(3), diff_step=0.02, xtol=1e-4)
    d = fit.x
    after = dict(meshes)
    after["pis"] = placed(d)
    moved = relations(after, axes)
    fitted = {
        "translation_rcs_mm": {"distal": round(float(d[0]), 3), "ulnar": round(float(d[1]), 3),
                               "palmar": round(float(d[2]), 3)},
        "residual_sd": np.round(residual(d), 3).tolist(),
        "residual_sd_before": np.round(residual(np.zeros(3)), 3).tolist(),
        "residual_order": ["centroid distal", "centroid ulnar", "centroid palmar", "pisotriquetral space",
                           "pisiform-hamate space"],
        "model_after": {k: (np.round(v, 3).tolist() if isinstance(v, list) else round(v, 3))
                        for k, v in moved.items()},
    }

    # The first metacarpal's seat (task 4; derived, not applied by the builder): the thumb ray's translation in
    # the RCS, MC1's attitude (the thumb's posture) kept, that brings MC1's base relation to the trapezium and
    # the trapeziometacarpal space nearest the Brown means, each in its SD. Its long axis against Brown's is
    # reported, to tell the seat from the posture.
    base_target = measured["mc1_base_from_trapezium"]
    tm = measured["trapeziometacarpal_space"]
    mc10 = meshes["mc1"]

    def thumb(d):
        return M.Mesh(mc10.V + frame.T @ d, mc10.F)

    def thumb_residual(d):
        m = thumb(d)
        base, _ = base_of(m.V, meshes["tpm"].centroid())
        rel = frame @ (base - meshes["tpm"].centroid())
        return np.concatenate([
            (rel - np.array(base_target["mean"])) / np.array(base_target["sd"]),
            [(M.gap(meshes["tpm"], m) - tm["mean"]) / tm["sd"]],
        ])

    thumb_fit = least_squares(thumb_residual, np.zeros(3), diff_step=0.02, xtol=1e-4)
    axis_model = np.array(model["mc1_axis"])
    axis_brown = np.array(measured["mc1_axis"]["mean"])
    axis_brown = axis_brown / np.linalg.norm(axis_brown)
    after_thumb = dict(meshes)
    after_thumb["mc1"] = thumb(thumb_fit.x)
    thumb_after = relations(after_thumb, axes)
    thumb_fitted = {
        "translation_rcs_mm": {k: round(float(v), 3) for k, v in zip(("distal", "ulnar", "palmar"),
                                                                    thumb_fit.x)},
        "residual_sd": np.round(thumb_residual(thumb_fit.x), 3).tolist(),
        "residual_sd_before": np.round(thumb_residual(np.zeros(3)), 3).tolist(),
        "residual_order": ["base distal", "base ulnar", "base palmar", "trapeziometacarpal space"],
        "trapeziometacarpal_space_after": round(thumb_after["trapeziometacarpal_space"], 3),
        "mc1_axis_from_brown_mean_deg": round(math.degrees(math.acos(
            max(-1.0, min(1.0, float(axis_model @ axis_brown))))), 1),
    }

    out = {
        "generated_by": "tools/research/cr7/carpal_relations.py",
        "report": "docs/plans/accurate-arm-baseline/reports/carpus-round7.md",
        "sources": ["akhbari2019", "moore2007"],
        "label": "measured (Brown database, computed); the fit derived; the pisiform's kept attitude judged",
        "wrists": len(rows),
        "subjects": len({(r["task"], r["subject"]) for r in rows}),
        "by_sex": {s: sexes.count(s) for s in ("F", "M")},
        "measured_equal_sex": measured,
        "model_jr15": {k: (np.round(v, 3).tolist() if isinstance(v, list) else round(v, 3))
                       for k, v in model.items()},
        "pisiform_fit": fitted,
        "thumb_ray_fit": thumb_fitted,
        "each_wrist": [{k: (np.round(v, 3).tolist() if isinstance(v, list) else
                            (round(v, 3) if isinstance(v, float) else v)) for k, v in r.items()} for r in rows],
    }

    # The seating file: jr15 with the pisiform translated by the fit.
    new = copy.deepcopy(seat)
    pis = new["adopted"]["bones"]["Pisiform"]
    shift = frame.T @ d
    pis["translation"] = [round(float(t + s), 9) for t, s in zip(pis["translation"], shift)]
    rcs = np.array([axes[1], axes[2], axes[0]])  # the file's centroid_moved_rcs_mm is (ulnar, volar, distal)
    pis["centroid_moved_rcs_mm"] = np.round(np.array(pis["centroid_moved_rcs_mm"]) + rcs @ shift, 2).tolist()
    pis["moved_by_carpus_round7_rcs_mm"] = np.round(rcs @ shift, 3).tolist()
    new["generated_by"] = ("tools/research/cr7/carpal_relations.py, from carpus_seating_jr15.json "
                           "(tools/research/jr15/write_seating.py)")
    new["report"] = "docs/plans/accurate-arm-baseline/reports/carpus-round7.md"
    new["meaning"] = (seat["meaning"] + " Carpus round 7: the pisiform alone translated (its attitude kept) to "
                      "the Brown carpal database's relations to the triquetrum and the hamate (akhbari2019, 60 "
                      "wrists, the sexes weighted equally; tools/research/cr7/out_carpal_relations.json); every "
                      "other bone as joint round 15 seated it.")
    gaps = new["adopted"]["gaps_mm"]
    gaps["Triquetrum-Pisiform"]["reseated"] = round(moved["pisotriquetral_space"], 2)
    gaps["Pisiform-Hamate"]["reseated"] = round(moved["pisiform_hamate_space"], 2)
    for key in ("Triquetrum-Pisiform", "Pisiform-Hamate"):
        lo, hi = gaps[key]["window"]
        gaps[key]["inside"] = bool(lo <= gaps[key]["reseated"] <= hi)

    text = json.dumps(out, indent=1) + "\n"
    seat_text = json.dumps(new, indent=1) + "\n"
    if check:
        same = open(OUT).read() == text and open(SEAT_OUT).read() == seat_text
        print("matches" if same else "DIFFERS")
        sys.exit(0 if same else 1)
    print(json.dumps({k: v for k, v in out.items() if k not in ("each_wrist",)}, indent=1))
    if write:
        open(OUT, "w").write(text)
        open(SEAT_OUT, "w").write(seat_text)
        print("wrote", OUT, "and", SEAT_OUT)


if __name__ == "__main__":
    main()
