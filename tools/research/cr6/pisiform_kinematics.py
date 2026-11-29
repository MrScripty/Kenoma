#!/usr/bin/env python3
"""Carpus round 6: the pisiform's measured motion with the wrist, from the Brown carpal database.

    .tools/seg-env/bin/python3 -I tools/research/cr6/pisiform_kinematics.py [--check]

Data (measured; `akhbari2019`, `moore2007`): the Brown carpal database, MIT licence ("Copyright (c) 2019, Brown
University."), fetched by `fetch_brown.sh` into `local/research-data/brown-carpal-db/` (not committed). In vivo
static CT of healthy volunteers' wrists in many positions; each bone's rigid motion from its neutral scan, x' = R x
+ T in CT millimetres, with each wrist's radius coordinate system (RCS) and bone surfaces. The pisiform is
segmented and tracked (ReadMe: bone order rad, uln, sca, lun, trq, pis, tpd, tpm, cap, ham, mc1-mc5). Read here:
the two wrist-motion task sets, `Orthog_Tasks` (flexion, extension, radial and ulnar deviation) and
`CombinedMotion_Tasks` (combined motions); `Functional_Tasks` and `CMC_Tasks` (thumb tasks) are left out.

What it derives (each printed and written to `out_pisiform_kinematics.json`):
1. The wrist's angles: the capitate's turn against the radius, as attitude-vector components (Moojen 2001's
   convention) about the anatomical flexion axis (distal x palmar; positive flexion) and deviation axis (distal x
   ulnar; positive ulnar), from the RCS: distal along the radius shaft, palmar from the triquetrum towards the
   pisiform, ulnar against the RCS's radial axis. The same frame serves left and right wrists (mirror-invariant).
2. The pisiform's two turns against the radius, the same way, fitted as linear functions of the wrist's two
   angles through zero (the model's form: `biomech_arm::carpus::RowCoupling`, about the reference pose), over
   positions with |flexion| <= 70 and |deviation| <= 40 degrees. The triquetrum and the mean of scaphoid and
   lunate are fitted alike, to set beside the model's row (andreassen2026data, 0.61 / -0.70 / 0 / 0.32).
3. The centre the pisiform turns about: for each wrist, with the pooled coupling, the point c minimising the
   pisiform's surface vertices' distance from c + R(x - c) over that wrist's positions (linear least squares);
   reported from the capitate's centroid in (distal, ulnar, palmar) millimetres, and per millimetre of the
   capitate's size (cube root of its volume), so that the builder can place it on the atlas carpus.
4. How well that represents the measured motion (vertex RMS), against the pisiform carried rigidly by the
   triquetrum (the committed model's rule) and by the hamate (the hand).
5. The distance from the pisiform's distal pole to the hook of the hamate (its most palmar point in neutral) by
   wrist angle: the span FCU's continuation (the pisohamate ligament) crosses.
"""
import glob
import json
import math
import os
import re
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
from local_root import research_data  # noqa: E402

OUT = os.path.join(HERE, "out_pisiform_kinematics.json")
BONES = ["rad", "uln", "sca", "lun", "trq", "pis", "tpd", "tpm", "cap", "ham",
         "mc1", "mc2", "mc3", "mc4", "mc5"]
I = {b: i for i, b in enumerate(BONES)}
TASKS = ["Orthog_Tasks", "CombinedMotion_Tasks"]
LIMIT_FE, LIMIT_UD = 70.0, 40.0
VERTEX_STRIDE = 7  # every 7th pisiform vertex in the centre fit (about 200 a bone)


def database():
    root = research_data("brown-carpal-db")
    found = glob.glob(os.path.join(root, "extracted", "*", "_Database"))
    if not found:
        sys.exit(f"no Brown carpal database under {root}: run tools/research/cr6/fetch_brown.sh")
    return found[0]


def homogeneous(r, t):
    m = np.eye(4)
    m[:3, :3] = r
    m[:3, 3] = t
    return m


def motions(path):
    """Fifteen 4x4 motions, x' = R x + T (column convention; it keeps the capitate-hamate centroid distance)."""
    a = np.loadtxt(path)
    return [homogeneous(a[4 * i:4 * i + 3], a[4 * i + 3]) for i in range(15)]


def centroids(path):
    a = np.loadtxt(path)
    return [a[5 * i] for i in range(15)]


def iv_points(path):
    text = open(path, encoding="latin-1").read()
    block = re.search(r"point\s*\[(.*?)\]", text, re.S).group(1)
    values = [float(x) for x in re.split(r"[\s,]+", block.strip()) if x]
    return np.array(values).reshape(-1, 3)


def attitude(r):
    """Rotation vector of R, degrees."""
    angle = math.degrees(math.acos(max(-1.0, min(1.0, (np.trace(r) - 1.0) / 2.0))))
    w = np.array([r[2, 1] - r[1, 2], r[0, 2] - r[2, 0], r[1, 0] - r[0, 1]])
    n = np.linalg.norm(w)
    return w / n * angle if n > 1e-12 else np.zeros(3)


def rotation(axis, degrees):
    axis = axis / np.linalg.norm(axis)
    k = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]])
    a = math.radians(degrees)
    return np.eye(3) + math.sin(a) * k + (1 - math.cos(a)) * k @ k


def wrists(db):
    out = []
    for task in TASKS:
        for subject in sorted(glob.glob(os.path.join(db, task, "*", "*", "*"))):
            sid = os.path.basename(subject)
            demo = open(glob.glob(os.path.join(subject, "*_demographic.txt"))[0]).read().split()
            for side, word in (("R", "Right"), ("L", "Left")):
                info = os.path.join(subject, word + "Info")
                if not os.path.isdir(info):
                    continue
                c = centroids(glob.glob(os.path.join(info, "*_inertia_*.dat"))[0])
                rcs = np.loadtxt(glob.glob(os.path.join(info, "*_RCS_*.dat"))[0])[:3]
                volumes = np.loadtxt(glob.glob(os.path.join(info, "*_volume_*.dat"))[0])
                x, y, z = rcs[:, 0], rcs[:, 1], rcs[:, 2]
                distal = np.sign((c[I["cap"]] - c[I["rad"]]) @ x) * x
                palmar = np.sign((c[I["pis"]] - c[I["trq"]]) @ z) * z
                ulnar = -y
                if (c[I["uln"]] - c[I["rad"]]) @ ulnar <= 0:
                    sys.exit(f"{sid}{side}: the ulna is not ulnar of the radius in its RCS")
                iv = os.path.join(subject, word + "IV")
                points = {b: iv_points(glob.glob(os.path.join(iv, f"*_{b}_{side}.iv"))[0])
                          for b in ("pis", "ham", "cap")}
                positions = []
                for path in sorted(glob.glob(os.path.join(subject, "??" + side, "*.dat"))):
                    positions.append(motions(path))
                out.append({
                    "task": task, "subject": sid, "side": side, "sex": demo[0],
                    "age": float(demo[1]) if len(demo) > 1 else 99.0,
                    "c": c, "axes": (distal, ulnar, palmar), "points": points,
                    "capitate_volume": float(volumes[I["cap"]]) if volumes.size >= 15 else float("nan"),
                    "pisiform_volume": float(volumes[I["pis"]]) if volumes.size >= 15 else float("nan"),
                    "positions": positions,
                })
    return out


def turns(m_rel, axes):
    distal, ulnar, palmar = axes
    v = attitude(m_rel[:3, :3])
    return v @ np.cross(distal, palmar), v @ np.cross(distal, ulnar)


def relative(m, bone, ref="rad"):
    return np.linalg.inv(m[I[ref]]) @ m[I[bone]]


def mean_of(m, bones):
    """The mean turn of several bones (scaphoid and lunate), as the model's row coupling took it."""
    vs = [attitude(relative(m, b)[:3, :3]) for b in bones]
    return np.mean(vs, axis=0)


def fit(rows, x_keys, y_key):
    x = np.array([[r[k] for k in x_keys] for r in rows])
    y = np.array([r[y_key] for r in rows])
    beta, *_ = np.linalg.lstsq(x, y, rcond=None)
    res = y - x @ beta
    dof = len(y) - len(x_keys)
    s2 = res @ res / dof
    cov = s2 * np.linalg.inv(x.T @ x)
    # Wrists are clusters: a cluster-robust (sandwich) SE, since positions of one wrist are not independent.
    groups = {}
    for r, e, xi in zip(rows, res, x):
        groups.setdefault(r["wrist"], []).append((e, xi))
    meat = np.zeros((len(x_keys), len(x_keys)))
    for items in groups.values():
        g = sum(e * xi for e, xi in items)
        meat += np.outer(g, g)
    bread = np.linalg.inv(x.T @ x)
    robust = bread @ meat @ bread
    return {
        "coefficients": [round(float(b), 4) for b in beta],
        "se_ols": [round(float(math.sqrt(cov[i, i])), 4) for i in range(len(x_keys))],
        "se_by_wrist": [round(float(math.sqrt(robust[i, i])), 4) for i in range(len(x_keys))],
        "residual_sd_deg": round(float(res.std()), 2),
        "n_positions": len(y),
        "n_wrists": len(groups),
    }


def main():
    check = "--check" in sys.argv[1:]
    db = database()
    data = wrists(db)
    rows = []
    for k, w in enumerate(data):
        axes = w["axes"]
        for m in w["positions"]:
            fe, ud = turns(relative(m, "cap"), axes)
            r = {"wrist": k, "FE": fe, "UD": ud}
            for b in ("pis", "trq", "ham"):
                r[b + "_FE"], r[b + "_UD"] = turns(relative(m, b), axes)
            v = mean_of(m, ["sca", "lun"])
            distal, ulnar, palmar = axes
            r["row_FE"], r["row_UD"] = v @ np.cross(distal, palmar), v @ np.cross(distal, ulnar)
            rows.append(r)
    sel = [r for r in rows if abs(r["FE"]) <= LIMIT_FE and abs(r["UD"]) <= LIMIT_UD]

    sexes = {}
    for w in data:
        sexes.setdefault(w["sex"], set()).add((w["task"], w["subject"]))
    ages = [w["age"] for w in data if w["age"] != 99.0]
    subjects = {(w["task"], w["subject"]) for w in data}
    meta = {
        "wrists": len(data),
        "subjects": len(subjects),
        "by_sex": {s: len(v) for s, v in sorted(sexes.items())},
        "age_recorded_wrists": len(ages),
        "age_mean": round(float(np.mean(ages)), 1) if ages else None,
        "age_range": [min(ages), max(ages)] if ages else None,
        "positions": len(rows),
        "positions_fitted": len(sel),
        "tasks": TASKS,
        "method": "in vivo static CT, each bone registered to its neutral scan (akhbari2019, moore2007)",
        "each_wrist": [
            {"task": w["task"], "subject": w["subject"], "side": w["side"], "sex": w["sex"],
             "age": None if w["age"] == 99.0 else w["age"], "positions": len(w["positions"])}
            for w in data
        ],
    }

    # Each fit pooled over both sexes, and over each sex alone. The coupling the model takes is the mean of
    # the two sexes' fits, weighting the sexes equally (owner, 2026-11-29).
    coupling = {}
    for bone in ("pis", "trq", "row", "ham"):
        coupling[bone] = {
            "flexion": fit(sel, ["FE", "UD"], bone + "_FE"),
            "deviation": fit(sel, ["FE", "UD"], bone + "_UD"),
        }
        for sex in ("F", "M"):
            group = [r for r in sel if data[r["wrist"]]["sex"] == sex]
            coupling[bone]["flexion_" + sex] = fit(group, ["FE", "UD"], bone + "_FE")
            coupling[bone]["deviation_" + sex] = fit(group, ["FE", "UD"], bone + "_UD")
    pis = coupling["pis"]

    def equal(turn, index):
        return round(0.5 * (pis[turn + "_F"]["coefficients"][index] + pis[turn + "_M"]["coefficients"][index]), 4)

    c = {
        "fe_per_fe": equal("flexion", 0),
        "fe_per_rud": equal("flexion", 1),
        "rud_per_fe": equal("deviation", 0),
        "rud_per_rud": equal("deviation", 1),
        "rule": "the mean of the women's and the men's fits (sexes weighted equally)",
    }

    # Asymmetry in flexion and extension (reported only; the model's coupling is linear).
    flex = [r for r in sel if r["FE"] > 5 and abs(r["UD"]) < 10]
    ext = [r for r in sel if r["FE"] < -5 and abs(r["UD"]) < 10]
    for group in (flex, ext):
        for r in group:
            r["one"] = 1.0
    asym = {
        "flexion_side_slope": fit(flex, ["FE"], "pis_FE")["coefficients"][0] if flex else None,
        "extension_side_slope": fit(ext, ["FE"], "pis_FE")["coefficients"][0] if ext else None,
        "flexion_side_n": len(flex), "extension_side_n": len(ext),
    }

    # The centre, per wrist, and the vertex residuals of the three rules.
    # The centre: one offset from the capitate's centroid, in (distal, ulnar, palmar) units of each wrist's
    # capitate size (cube root of its volume), pooled over every wrist (linear least squares); and each wrist's
    # own centre, whose spread is reported.
    systems, offsets, sizes = [], [], []
    rms = {"fitted": [], "on_triquetrum": [], "on_hamate": [], "own_centre": []}
    pole_rows = []
    for k, w in enumerate(data):
        distal, ulnar, palmar = w["axes"]
        frame = np.stack([distal, ulnar, palmar])
        size = w["capitate_volume"] ** (1.0 / 3.0)
        x0 = w["points"]["pis"][::VERTEX_STRIDE]
        used = []
        for m in w["positions"]:
            fe, ud = turns(relative(m, "cap"), w["axes"])
            if abs(fe) > LIMIT_FE or abs(ud) > LIMIT_UD:
                continue
            f = c["fe_per_fe"] * fe + c["fe_per_rud"] * ud
            d = c["rud_per_fe"] * fe + c["rud_per_rud"] * ud
            r = rotation(np.cross(distal, palmar), f) @ rotation(np.cross(distal, ulnar), d)
            mp = relative(m, "pis")
            measured = (mp[:3, :3] @ x0.T).T + mp[:3, 3]
            used.append((m, r, measured))
        if used:
            systems.append((w, frame, size, x0, used))
            a = np.concatenate([np.tile(np.eye(3) - r, (len(x0), 1)) for _, r, _ in used])
            b = np.concatenate([(meas - (r @ x0.T).T).reshape(-1) for _, r, meas in used])
            own, *_ = np.linalg.lstsq(a, b, rcond=None)
            offsets.append(frame @ (own - w["c"][I["cap"]]))
            sizes.append(size)
            for _, r, meas in used:
                pred = (r @ (x0 - own).T).T + own
                rms["own_centre"].append(np.mean(np.sum((pred - meas) ** 2, axis=1)))
        # The pisiform's distal pole and the hamate's hook (its most palmar point), in neutral.
        pole = w["points"]["pis"][np.argmax(w["points"]["pis"] @ distal)]
        hook = w["points"]["ham"][np.argmax(w["points"]["ham"] @ palmar)]
        neutral = float(np.linalg.norm(pole - hook))
        for m in w["positions"]:
            fe, ud = turns(relative(m, "cap"), w["axes"])
            mp, mh = relative(m, "pis"), relative(m, "ham")
            pp = mp[:3, :3] @ pole + mp[:3, 3]
            hh = mh[:3, :3] @ hook + mh[:3, 3]
            pole_rows.append({"wrist": k, "FE": fe, "UD": ud,
                              "change": float(np.linalg.norm(pp - hh)) - neutral, "neutral": neutral})
    a_rows, b_rows = [], []
    for w, frame, size, x0, used in systems:
        cap = w["c"][I["cap"]]
        for _, r, meas in used:
            m3 = (np.eye(3) - r) @ frame.T * size
            a_rows.append(np.tile(m3, (len(x0), 1)))
            b_rows.append((meas - (r @ x0.T).T - (np.eye(3) - r) @ cap).reshape(-1))
    pooled, *_ = np.linalg.lstsq(np.concatenate(a_rows), np.concatenate(b_rows), rcond=None)
    rms["model_row_rule"], rms["fitted_coupling_radiocarpal_centre"] = [], []
    # The distance from the pisiform's distal pole to the measured hook of the hamate, by each rule.
    rule_rows = []
    for w, frame, size, x0, used in systems:
        centre = w["c"][I["cap"]] + frame.T @ (pooled * size)
        distal, ulnar, palmar = w["axes"]
        # The committed model's rule: the row's coupling (andreassen2026data) about the radiocarpal centre, 2 mm
        # distal of the capitate's proximal pole along the radius's axis (the spec's centres_note).
        cap_points = w["points"]["cap"]
        radiocarpal = cap_points[np.argmin(cap_points @ distal)] + 2.0 * distal
        pole = w["points"]["pis"][np.argmax(w["points"]["pis"] @ distal)]
        hook = w["points"]["ham"][np.argmax(w["points"]["ham"] @ palmar)]
        neutral = float(np.linalg.norm(pole - hook))
        for m, r, meas in used:
            fe, ud = turns(relative(m, "cap"), w["axes"])
            rr = rotation(np.cross(distal, palmar), 0.61 * fe - 0.70 * ud) @ rotation(
                np.cross(distal, ulnar), 0.32 * ud)
            mh = relative(m, "ham")
            hh = mh[:3, :3] @ hook + mh[:3, 3]
            mp = relative(m, "pis")
            change = {"measured": float(np.linalg.norm(mp[:3, :3] @ pole + mp[:3, 3] - hh)) - neutral}
            for rule, rot, about in (("fitted", r, centre), ("fitted_coupling_radiocarpal_centre", r, radiocarpal),
                                     ("model_row_rule", rr, radiocarpal)):
                pred = (rot @ (x0 - about).T).T + about
                rms[rule].append(np.mean(np.sum((pred - meas) ** 2, axis=1)))
                change[rule] = float(np.linalg.norm(rot @ (pole - about) + about - hh)) - neutral
            rule_rows.append({"wrist": (w["task"], w["subject"], w["side"]), "FE": fe, "UD": ud, **change})
            for rule, bone in (("on_triquetrum", "trq"), ("on_hamate", "ham")):
                mb = relative(m, bone)
                carried = (mb[:3, :3] @ x0.T).T + mb[:3, 3]
                rms[rule].append(np.mean(np.sum((carried - meas) ** 2, axis=1)))
    by_rule = {}
    for rule in ("measured", "fitted", "fitted_coupling_radiocarpal_centre", "model_row_rule"):
        entry = {"change_fit_mm_per_degree": fit(rule_rows, ["FE", "UD"], rule)["coefficients"]}
        for kind, lo, hi in [("ud", -25, -4), ("ud", 12, 28), ("ud", 28, 40), ("fe", -75, -25), ("fe", 25, 75)]:
            if kind == "ud":
                group = [r for r in rule_rows if abs(r["FE"]) < 15 and lo <= r["UD"] < hi]
            else:
                group = [r for r in rule_rows if abs(r["UD"]) < 10 and lo <= r["FE"] < hi]
            entry[f"{kind} {lo}..{hi} (n {len(group)})"] = round(float(np.median([r[rule] for r in group])), 2)
        by_rule[rule] = entry

    # The pisiform centroid's translation against the radius, which sets FCU's excursion more directly than
    # the vertices' fit (whose residual is mostly the rotations' scatter). The centre fitted to the centroid's
    # translation alone, as an offset from the pisiform's centroid in (distal, ulnar, palmar) millimetres,
    # pooled over every wrist; and the translation each rule predicts.
    a_rows, b_rows, moves = [], [], []
    for w, frame, size, x0, used in systems:
        xc = w["c"][I["pis"]]
        cap_points = w["points"]["cap"]
        distal = w["axes"][0]
        radiocarpal = cap_points[np.argmin(cap_points @ distal)] + 2.0 * distal
        for m, r, _ in used:
            mp = relative(m, "pis")
            t = mp[:3, :3] @ xc + mp[:3, 3] - xc
            # c = xc + Fᵀ o  =>  (R - I)(xc - c) = -(R - I) Fᵀ o
            a_rows.append(-(r - np.eye(3)) @ frame.T)
            b_rows.append(t)
            fe, ud = turns(relative(m, "cap"), w["axes"])
            moves.append((w, frame, r, xc, t, radiocarpal, fe, ud))
    own_offset, *_ = np.linalg.lstsq(np.concatenate(a_rows), np.concatenate(b_rows), rcond=None)
    translation_rows = []
    for w, frame, r, xc, t, radiocarpal, fe, ud in moves:
        row = {"wrist": (w["task"], w["subject"], w["side"]), "FE": fe, "UD": ud}
        centres = {
            "centroid_fitted_centre": xc + frame.T @ own_offset,
            "radiocarpal_centre": radiocarpal,
            "vertex_fitted_centre": w["c"][I["cap"]] + frame.T @ (pooled * w["capitate_volume"] ** (1 / 3)),
        }
        for k, v in zip("DUP", frame @ t):
            row["measured_" + k] = v
        for name, c0 in centres.items():
            pred = frame @ ((r - np.eye(3)) @ (xc - c0))
            for k, v in zip("DUP", pred):
                row[f"{name}_{k}"] = v
            row[name + "_error"] = float(np.linalg.norm(pred - frame @ t))
        translation_rows.append(row)
    translation = {
        "centroid_fitted_centre_from_pisiform_centroid_dup_mm": [round(float(v), 2) for v in own_offset],
        "pisiform_size_mm_mean": round(float(np.mean([w["pisiform_volume"] ** (1 / 3) for w, *_ in systems])), 2),
        "slopes_mm_per_degree_fe_ud": {},
        "rms_error_mm": {},
    }
    for name in ("measured", "centroid_fitted_centre", "radiocarpal_centre", "vertex_fitted_centre"):
        translation["slopes_mm_per_degree_fe_ud"][name] = {
            k: fit(translation_rows, ["FE", "UD"], f"{name}_{k}")["coefficients"] for k in "DUP"}
        if name != "measured":
            translation["rms_error_mm"][name] = round(
                float(math.sqrt(np.mean([r[name + "_error"] ** 2 for r in translation_rows]))), 2)
    offsets = np.array(offsets)
    centre_out = {
        "pooled_per_capitate_size_dup": [round(float(v), 4) for v in pooled],
        "pooled_at_mean_capitate_dup_mm": [round(float(v * np.mean(sizes)), 2) for v in pooled],
        "own_centres_dup_mm_median": [round(float(v), 2) for v in np.median(offsets, 0)],
        "own_centres_dup_mm_iqr": [[round(float(v), 2) for v in np.percentile(offsets, q, 0)] for q in (25, 75)],
        "capitate_size_mm_mean": round(float(np.mean(sizes)), 2),
        "n_wrists": len(offsets),
        "frame": "from the capitate's centroid; distal, ulnar, palmar unit vectors of each wrist's RCS",
    }
    rms_out = {k: round(float(math.sqrt(np.mean(v))), 2) for k, v in rms.items()}

    sel_pole = [r for r in pole_rows if abs(r["FE"]) <= LIMIT_FE and abs(r["UD"]) <= LIMIT_UD]
    pole_fit = fit(sel_pole, ["FE", "UD"], "change")
    bins = []
    for kind, lo, hi in [("ud", -25, -12), ("ud", -12, -4), ("ud", 4, 12), ("ud", 12, 20), ("ud", 20, 28),
                         ("ud", 28, 40), ("fe", -75, -45), ("fe", -45, -25), ("fe", -25, -10), ("fe", 10, 25),
                         ("fe", 25, 45), ("fe", 45, 75)]:
        if kind == "ud":
            group = [r for r in rows if abs(r["FE"]) < 15 and lo <= r["UD"] < hi]
        else:
            group = [r for r in rows if abs(r["UD"]) < 10 and lo <= r["FE"] < hi]
        groupp = [r for r in pole_rows if (abs(r["FE"]) < 15 and lo <= r["UD"] < hi) if kind == "ud"] or \
                 [r for r in pole_rows if (abs(r["UD"]) < 10 and lo <= r["FE"] < hi) if kind == "fe"]
        if not group:
            continue
        med = lambda key, g=group: round(float(np.median([r[key] for r in g])), 1)  # noqa: E731
        bins.append({
            "bin": f"{kind} {lo}..{hi}", "n": len(group),
            "wrist_FE": med("FE"), "wrist_UD": med("UD"),
            "pisiform_FE": med("pis_FE"), "pisiform_UD": med("pis_UD"),
            "triquetrum_FE": med("trq_FE"), "triquetrum_UD": med("trq_UD"),
            "row_FE": med("row_FE"), "row_UD": med("row_UD"),
            "pole_to_hook_change_mm": round(float(np.median([r["change"] for r in groupp])), 2)
            if groupp else None,
            "pole_to_hook_change_sd_mm": round(float(np.std([r["change"] for r in groupp], ddof=1)), 2)
            if len(groupp) > 1 else None,
        })

    out = {
        "source": "akhbari2019 (Brown carpal database, MIT licence); moore2007",
        "subjects": meta,
        "coupling": c,
        "fits": coupling,
        "pisiform_flexion_asymmetry": asym,
        "centre": centre_out,
        "vertex_rms_mm": rms_out,
        "pole_to_hook": {
            "neutral_mm_mean": round(float(np.mean([r["neutral"] for r in pole_rows if r["wrist"] >= 0])), 2),
            "change_fit_mm_per_degree": pole_fit,
        },
        "pole_to_measured_hook_change_by_rule_mm": by_rule,
        "pisiform_centroid_translation": translation,
        "bins": bins,
    }
    text = json.dumps(out, indent=1, sort_keys=False) + "\n"
    print(text)
    if check:
        with open(OUT) as fh:
            if fh.read() != text:
                sys.exit("out_pisiform_kinematics.json differs from this run")
        print("out_pisiform_kinematics.json matches")
    else:
        with open(OUT, "w") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
