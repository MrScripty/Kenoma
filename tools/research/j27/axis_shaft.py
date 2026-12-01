#!/usr/bin/env python3
"""Joint round J27: why the atlas's flexion axis lies 90.4 degrees from the humeral shaft, and the reading taken as
bottlang2000 took it, on the nine MULTIS donors and the atlas.

    .tools/seg-env/bin/python -I tools/research/j27/axis_shaft.py <worktree root> [--write]

Report: docs/plans/accurate-arm-baseline/reports/joints-j27.md, section 1.

Inputs (committed): J26's per-donor flexion axes (`../j26/out_capitellum_flexion.json`, the model's construction:
the trochlea's degree-6 profile and a ball for the capitellum centred on the axis, fitted together), the own-mesh
stage 1 bone surfaces and landmarks (`models/imaging/multis-invitro/bones/`, `../ownmesh1/out/d*_measure.json`;
multis-simtk, CC BY 4.0), and for the atlas BodyParts3D's humerus with `models/arm/elbow-seated.json` and
`models/arm/arm.json`. No scan is read.

bottlang2000 (read in full, p. 197-199): seven fresh-frozen arms "amputated at the mid-humeral shaft"; "Anterior-
posterior radiographs were used to obtain the longitudinal axis of the humerus and ulna by fitting a line to the
geometric center of the diaphyseal shaft"; "for the fully extended elbow viewed in the frontal plane, the average
screw displacement axis formed an angle of 86.1 (SD 2.5) with the longitudinal axis of the humerus and an angle of
85.4 (SD 3.8) with the longitudinal axis of the ulna"; Fig. 4: "The carrying angle is b1 + b2". Sex and age: not
reported.

The humeral long axes compared (every one pointing distally):
    isb      GH (the head's sphere) to the midpoint of the epicondyles (EL, EM): J26's rule (wu-isb-upper-limb-2005).
    centres  GH to the midpoint of the capitellum's ball centre and the trochlear groove's centre on the axis: the
             model's own construction (`arm_builder` `skeleton.rs`: shoulder_centre to elbow_centre), which
             `real_elbow_seating.rs` `axes` reads.
    diaphysis  bottlang2000's: a line through the centres of the diaphysis's sections from the top of the
             supracondylar flare to the mid-shaft (where Bottlang's arms were cut). Constructed here: 2 mm sections
             square to the bone's principal axis, from 30 % to 50 % of the humerus's length above its distal end
             (judged: in every bone here the sections' side-to-side width comes within about 10 % of the mid-shaft's
             by 28-32 % of the length, so 30 % lies above the flare; sensitivity 25-50 % and 20-45 %), a line
             fitted to their centroids. The centroid of the outer surface's points in a section stands for
             the shaft's geometric centre on an AP radiograph.
    tew      R22a's distal shaft (centroids of sections 50-110 mm above the distal end), for comparison.
The angle: the flexion axis's medial direction against the shaft's distal direction, in the frontal plane (the plane
holding the shaft and the axis), as `real_elbow_seating.rs` `axis_to_humerus` reads it (medial side).

The decomposition (judged rule): axis-to-shaft = (axis to the transepicondylar line, both in the shaft's frontal
plane) + (the epicondylar line to the shaft). The first is the distal humerus's own shape; the second is where the
shaft meets the distal end.

The ulna (bottlang2000's b2 and the carrying angle b1 + b2): the ulna's diaphysis, a line through the centroids of
its sections from 25 % to 75 % of its length (judged; the shaft between the coronoid's flare and the head's). Read
the same way (the axis's medial direction against the ulna's distal direction) it is the supplement of Bottlang's b2,
which Fig. 4 draws on the other side of the axis: 180 - 85.4 = 94.6 (SD 3.8). The angle between a line and the
flexion axis does not change as the elbow bends, so the donors' flexion in the CT does not enter. The carrying angle
between the two diaphyses is then b2' - b1 (positive valgus; Bottlang's mean 180 - 86.1 - 85.4 = 8.5, derived). b2'
is also read against the trochlea's own axis (J26's `troch`), about which the notch turns.

Averages weight the sexes equally (owner, 2026-11-29).
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r52a"))
import capitellum_axis as r52a  # noqa: E402

unit = r52a.unit
WINDOWS = {"diaphysis": (0.30, 0.50), "diaphysis_25_50": (0.25, 0.50), "diaphysis_20_45": (0.20, 0.45)}
ULNA_WINDOW = (0.25, 0.75)


def shaft_line(P, lo, hi, distal_hint, step=2.0):
    """A line through the centroids of 2 mm sections square to the bone's principal axis, between fractions lo and hi
    of its length above its distal end (measured along that axis); refitted once square to the fitted line."""
    _, a = r52a.principal(P)
    a = a if a @ distal_hint > 0 else -a
    for _ in range(2):
        s = P @ a
        end, length = s.max(), s.max() - s.min()
        cents = []
        for lev in np.arange(end - hi * length, end - lo * length, step):
            m = np.abs(s - lev - 0.5 * step) <= 0.5 * step
            if m.sum() > 30:
                cents.append(P[m].mean(0))
        cents = np.array(cents)
        c, a2 = r52a.principal(cents)
        a = a2 if a2 @ distal_hint > 0 else -a2
    rms = np.sqrt((np.linalg.norm(np.cross(cents - c, a), axis=1) ** 2).mean())
    return a, c, float(rms), len(cents), float(length)


def tew_line(H, distal):
    s = H @ distal
    end = s.max()
    cents = [H[np.abs(s - lev - 1.0) <= 1.0].mean(0) for lev in np.arange(end - 110.0, end - 50.0, 2.0)
             if (np.abs(s - lev - 1.0) <= 1.0).sum() > 20]
    _, u = r52a.principal(np.array(cents))
    return u if u @ distal > 0 else -u


def frontal_angle(medial, shaft_distal):
    """Angle (deg) between the axis's medial direction and the shaft's distal direction, in the plane they span."""
    front = unit(np.cross(shaft_distal, medial))
    f = lambda v: unit(v - front * (v @ front))  # noqa: E731
    return float(np.degrees(np.arccos(np.clip(f(medial) @ f(shaft_distal), -1, 1))))


def in_plane(v, shaft_distal, lateral):
    """v's angle (deg) in the frontal plane of the shaft and `lateral`, from `lateral` towards distal."""
    front = unit(np.cross(shaft_distal, lateral))
    lat = unit(lateral - front * (lateral @ front))
    dis = unit(np.cross(front, lat))
    dis = dis if dis @ shaft_distal > 0 else -dis
    return float(np.degrees(np.arctan2(v @ dis, v @ lat)))


def arm_reading(name, sex, H, U, d, p, C, gh, el, em, Y, centres_line=None):
    """Every reading for one arm. d points laterally; C is the capitellum's ball centre on the axis."""
    distal_y = -unit(Y)
    Hd = H[(H @ distal_y) > (H @ distal_y).max() - 70.0]
    g, _, _ = r52a.trochlear_groove_centre(Hd, U, d, p)
    E = 0.5 * (C + g)
    shafts = {"isb": unit((el + em) / 2 - gh), "centres": unit(E - gh)}
    if centres_line is not None:
        shafts["centres_model"] = centres_line
    fits = {}
    for k, (lo, hi) in WINDOWS.items():
        a, c, rms, n, length = shaft_line(H, lo, hi, distal_y)
        shafts[k] = a
        fits[k] = {"rms_mm": rms, "sections": n, "length_mm": length}
    shafts["tew"] = tew_line(H, distal_y)
    medial = -unit(d)
    tea = unit(el - em)  # lateral
    out = {"name": name, "sex": sex, "to_shaft_deg": {k: frontal_angle(medial, s) for k, s in shafts.items()},
           "shaft_fits": fits}
    # Decomposition about Bottlang's shaft: the axis against the epicondylar line, both in the shaft's frontal plane
    # (positive when the axis's lateral end lies distal of the epicondylar line's, i.e. the axis further into
    # varus), and the epicondylar line against the shaft (90 less the medial angle).
    s = shafts["diaphysis"]
    out["axis_vs_tea_deg"] = in_plane(unit(d), s, unit(d)) - in_plane(tea, s, unit(d))
    out["tea_to_shaft_deg"] = frontal_angle(-tea, s)
    out["shafts_between_deg"] = {k: float(np.degrees(np.arccos(np.clip(shafts[k] @ shafts["diaphysis"], -1, 1))))
                                 for k in shafts}
    # Where the shaft line passes the distal end: E's offset from the diaphysis line, in the frontal plane (+ lateral).
    _, c, _, _, _ = shaft_line(H, *WINDOWS["diaphysis"], distal_y)
    v = E - c
    v = v - s * (v @ s)
    front = unit(np.cross(s, unit(d)))
    lat = unit(np.cross(front, s))
    lat = lat if lat @ d > 0 else -lat
    out["elbow_centre_lateral_of_diaphysis_mm"] = float(v @ lat)
    out["head_lateral_of_diaphysis_mm"] = float(((gh - c) - s * ((gh - c) @ s)) @ lat)
    out["epicondyle_mid_lateral_of_diaphysis_mm"] = float((((el + em) / 2 - c) - s * (((el + em) / 2 - c) @ s)) @ lat)
    return out, s, lat


def ulna_reading(U, d, troch, distal_hint):
    """b2': the flexion axis's medial direction against the ulna's diaphysis (distal); also against the trochlea's
    own axis."""
    a, c, rms, n, _ = shaft_line(U, *ULNA_WINDOW, distal_hint)
    troch = unit(troch) if troch @ d > 0 else -unit(troch)
    return {"b2_deg": frontal_angle(-unit(d), a), "b2_troch_deg": frontal_angle(-troch, a), "ulna_rms_mm": rms,
            "ulna_sections": n, "ulna_line": {"axis": a, "point": c}}


def donor(root, d, j26):
    m = json.loads((root / "tools/research/ownmesh1/out" / f"d{d}_measure.json").read_text())
    pts = {b: r52a.sample(*r52a.read_ply(root / "models/imaging/multis-invitro/bones" / f"d{d}_{b}.ply"))
           for b in ("humerus", "ulna")}
    row = next(r for r in j26["donors"] if r["donor"] == d)
    mf = row["model_fit"]
    ax, pt, C = unit(np.array(mf["axis"])), np.array(mf["point"]), np.array(mf["ball_centre"])
    lm = {k: np.array(v) for k, v in m["landmarks_world"].items()}
    Y = np.array(m["isb_frames"]["humerus"])[:3, 1]
    out, s, _ = arm_reading(f"MULTIS {d}", m["sex"], pts["humerus"], pts["ulna"], ax, pt, C, lm["GH"], lm["EL"],
                            lm["EM"], Y)
    out.update(ulna_reading(pts["ulna"], ax, np.array(row["troch_fit"]["axis"]), -Y))
    out.update({"donor": d, "age": m["age"], "j26_to_humerus_deg": row["relations"]["model"]["to_humerus_deg"]})
    return out


def atlas(root):
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())
    arm = json.loads((root / "models/arm/arm.json").read_text())
    s = seat["seating"]
    rot, tr = np.array(s["ulna"]["rotation"]), 1e3 * np.array(s["ulna"]["translation"])
    obj = root / r52a.ATLAS
    H = r52a.sample(*r52a.read_obj(obj / "FJ3368.obj"))
    U = r52a.sample(*r52a.read_obj(obj / "FJ3391.obj")) @ rot.T + tr
    am = json.loads((root / "tools/research/ownmesh1/out/atlas_measure.json").read_text())
    lm = {k: np.array(v) for k, v in am["landmarks_world"].items()}
    Y = np.array(am["isb_frames"]["humerus"])[:3, 1]
    hu = seat["humeroulnar"]
    ax, pt = unit(np.array(hu["axis"])), 1e3 * np.array(hu["axis_point"])
    C = 1e3 * np.array(seat["humeroradial"]["centre"])
    mk = {m["name"]: 1e3 * np.array(m["at"]) for m in arm["landmarks"]}
    model_line = unit(mk["elbow_centre"] - mk["shoulder_centre"])
    out, sh, _ = arm_reading("atlas (seated)", "not applicable", H, U, ax, pt, C, lm["GH"], lm["EL"], lm["EM"], Y,
                             centres_line=model_line)
    j26 = json.loads((root / "tools/research/j26/out_capitellum_flexion.json").read_text())
    out.update(ulna_reading(U, ax, np.array(j26["atlas"]["troch_fit"]["axis"]), -Y))
    _, c, _, _, _ = shaft_line(H, *WINDOWS["diaphysis"], -unit(Y))
    out["humerus_line"] = {"axis": sh, "point": c}
    return out


def stats(rows, f):
    return r52a.sexes_equal([f(r) for r in rows], [r["sex"] for r in rows])


def fmt(st):
    return f"{st[0]:.2f} +/- {st[1]:.2f} [{r52a.fmt_groups(st[2])}]"


def tables(rows, arm):
    keys = ["isb", "centres", "diaphysis", "diaphysis_25_50", "diaphysis_20_45", "tew"]
    L = ["J27: the flexion axis (the model's construction) against the humeral shaft, medial side, frontal plane (deg;"
         " bottlang2000 86.1 +/- 2.5 against the diaphysis)", "",
         "donor | sex | age | " + " | ".join(keys) + " | axis vs TEA | TEA to diaphysis | b2' (ulna) | b2' troch | "
         "carrying b2' - b1 | E lateral of diaphysis (mm) | GH lateral | epicondyles' mid lateral"]
    for r in rows + [arm]:
        t = r["to_shaft_deg"]
        L.append(f"{r.get('donor', 'atlas')} | {r['sex']} | {r.get('age', '-')} | "
                 + " | ".join(f"{t[k]:.2f}" for k in keys)
                 + f" | {r['axis_vs_tea_deg']:+.2f} | {r['tea_to_shaft_deg']:.2f} | {r['b2_deg']:.2f} | "
                 f"{r['b2_troch_deg']:.2f} | {r['b2_deg'] - t['diaphysis']:+.2f} | {r['elbow_centre_lateral_of_diaphysis_mm']:+.2f} | "
                 f"{r['head_lateral_of_diaphysis_mm']:+.2f} | {r['epicondyle_mid_lateral_of_diaphysis_mm']:+.2f}")
    if "centres_model" in arm["to_shaft_deg"]:
        L.append(f"atlas, the model's own shoulder_centre to elbow_centre (arm.json): "
                 f"{arm['to_shaft_deg']['centres_model']:.2f}")
    L.append("")
    L.append("reading | donors, sexes equal: mean +/- SD [F; M] | atlas | atlas - donors (in donor SD)")
    summary = {}
    readings = [(f"to shaft: {k}", lambda r, k=k: r["to_shaft_deg"][k]) for k in keys] + [
        ("axis vs TEA (+ varus)", lambda r: r["axis_vs_tea_deg"]),
        ("TEA to diaphysis (medial)", lambda r: r["tea_to_shaft_deg"]),
        ("b2': the axis's medial end to the ulna's diaphysis (bottlang 94.6 +/- 3.8)", lambda r: r["b2_deg"]),
        ("b2' against the trochlea's own axis", lambda r: r["b2_troch_deg"]),
        ("carrying angle b2' - b1, diaphyses (bottlang 8.5, derived)",
         lambda r: r["b2_deg"] - r["to_shaft_deg"]["diaphysis"]),
        ("E lateral of the diaphysis line (mm)", lambda r: r["elbow_centre_lateral_of_diaphysis_mm"]),
        ("GH lateral of the diaphysis line (mm)", lambda r: r["head_lateral_of_diaphysis_mm"]),
        ("diaphysis vs isb line (deg)", lambda r: r["shafts_between_deg"]["isb"]),
        ("diaphysis vs centres line (deg)", lambda r: r["shafts_between_deg"]["centres"]),
        ("diaphysis line rms (mm)", lambda r: r["shaft_fits"]["diaphysis"]["rms_mm"])]
    for label, f in readings:
        st = stats(rows, f)
        a = f(arm)
        summary[label] = {"donors": st, "atlas": a}
        L.append(f"{label} | {fmt(st)} | {a:.2f} | {(a - st[0]) / st[1]:+.2f}")
    return "\n".join(L) + "\n", summary


def main():
    root = Path(sys.argv[1]).resolve()
    j26 = json.loads((root / "tools/research/j26/out_capitellum_flexion.json").read_text())
    rows = []
    for d in r52a.DONORS:
        rows.append(donor(root, d, j26))
        print(d, rows[-1]["sex"], {k: round(v, 2) for k, v in rows[-1]["to_shaft_deg"].items()}, flush=True)
    arm = atlas(root)
    text, summary = tables(rows, arm)
    print(text)
    if "--write" in sys.argv:
        (HERE / "out_axis_shaft.txt").write_text(text)
        (HERE / "out_axis_shaft.json").write_text(
            json.dumps({"donors": rows, "atlas": arm, "summary": summary}, indent=1, sort_keys=True,
                       default=lambda x: x.tolist() if isinstance(x, np.ndarray) else float(x)) + "\n")


if __name__ == "__main__":
    main()
