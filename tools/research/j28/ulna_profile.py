#!/usr/bin/env python3
"""Joint round J28: where along the atlas ulna its diaphysis turns into varus, against the nine MULTIS donors.

    .tools/seg-env/bin/python -I tools/research/j28/ulna_profile.py <worktree root> [--write]

Report: docs/plans/accurate-arm-baseline/reports/joints-j28.md, section 1.

J27 found the atlas ulna's diaphysis 84.0 degrees from the flexion axis's medial end against the donors' 95.5 +/- 4.4
(b2', bottlang2000's reading). Before reshaping the shaft, this reads the whole ulna's centreline in the frontal plane
of the flexion axis, and the forearm's rotation axis, so that the reshape keeps what agrees with the donors and
changes what does not.

Frame (per arm): L, the flexion axis (the model's construction; J26's per-donor fit, the atlas's `humeroulnar.axis`
of `elbow-seated.json`), pointing laterally. The lateral coordinate of a point is its distance along L from the
trochlear groove's centre (R24a's groove, `r52a.trochlear_groove_centre`). It does not change as the elbow bends
(flexion turns about L), so the donors' differing flexion in the CT does not enter. The donors' forearm rotation
does not enter the ulna's readings; the radius's readings that depend on it are not used.

Readings (angles: the flexion axis's medial end against the line's distal direction, b2' as J27 reads it; 90 means
square to the axis, more than 90 valgus):
    centreline  the centroids of 2 mm sections of the ulna square to its principal axis, every 2 mm from 5 % to 95 %
                of its length below its proximal end (J27's `shaft_line` sections), as lateral coordinate against
                the distance along the ulna's principal axis below the groove's centre, both in mm and as a
                fraction of the ulna's length;
    segments    the angle of the centreline fitted over 10-25 % (the proximal shaft below the coronoid), 25-50 %,
                50-75 % and 75-90 % (the distal shaft above the head), and J27's 25-75 % diaphysis;
    notch_head  the groove's centre to the ulnar head's centre (`r52a.sliced_centre`, 3-9 mm above the dome);
    forearm     R52a's forearm axis, the radial head's wall centre to the ulnar head's centre (the J26 test's line;
                the J26 test reads it unsigned, max(a, 180 - a));
    radial head and ulnar head: their lateral coordinates;
    proximal    the capitellum's centre (J26's ball on the model's axis; the seat's `humeroradial.centre`) against the
                groove and the radial head's wall centre, and the proximal radio-ulnar joint's least bone distance (rough:
                the radius's proximal 25 mm against the ulna).

Averages weight the sexes equally (owner, 2026-11-29); each donor's sex and age are kept.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r52a"))
sys.path.insert(0, str(HERE.parent / "j27"))
import axis_shaft as j27  # noqa: E402
import capitellum_axis as r52a  # noqa: E402

unit = r52a.unit
SEGMENTS = {"10-25": (0.10, 0.25), "25-50": (0.25, 0.50), "50-75": (0.50, 0.75), "75-90": (0.75, 0.90),
            "25-75": (0.25, 0.75)}


def centreline(U, distal_hint, step=2.0):
    """Section centroids every `step` mm along the ulna's principal axis (pointing distally), 5-95 % of its length:
    (fraction below the proximal end, centroid)."""
    _, a = r52a.principal(U)
    a = a if a @ distal_hint > 0 else -a
    s = U @ a
    top, length = s.min(), s.max() - s.min()
    out = []
    for lev in np.arange(top + 0.05 * length, top + 0.95 * length, step):
        m = np.abs(s - lev) <= 0.5 * step
        if m.sum() > 30:
            out.append(((lev - top) / length, U[m].mean(0)))
    return a, length, out


def segment_angle(U, lo, hi, medial, distal_hint):
    """J27's diaphysis rule over the fractions lo-hi of the length above the distal end (J27's windows are measured
    from the distal end: 25-75 % above the distal end is 25-75 % below the proximal end)."""
    a, c, rms, n, _ = j27.shaft_line(U, 1.0 - hi, 1.0 - lo, distal_hint)
    return j27.frontal_angle(medial, a), a, c


def proximal(H, U, R, L, g, C, distal):
    """The radial head against the capitellum's centre C and the ulna (rough): C's lateral offset from the radial
    head's wall centre along L; the least distance from the radius's proximal 25 mm to the ulna (the proximal
    radio-ulnar joint's space, bone to bone); the lateral offset of the ulna's surface within 2.5 mm of it (the
    radial notch) from the head's centre."""
    ap = r52a.proximal_axis(R, distal)
    wall_c, _, _ = r52a.sliced_centre(R, ap, (R @ ap).max(), 2.5, 7.5)
    s = R @ ap
    d, _ = cKDTree(R[s > s.max() - 25.0]).query(U)
    notch = U[d < 2.5]
    return {"capitellum_lateral_of_groove_mm": float((C - g) @ L),
            "capitellum_lateral_of_radial_head_mm": float((C - wall_c) @ L),
            "proximal_radioulnar_least_mm": float(d.min()),
            "radial_notch_lateral_of_head_mm": float((notch.mean(0) - wall_c) @ L) if len(notch) else float("nan")}


def arm(name, sex, age, H, U, R, d, p, X, Y, C=None):
    distal = -unit(Y)
    L = unit(d)
    medial = -L
    Hd = H[(H @ distal) > (H @ distal).max() - 70.0]
    g, _, _ = r52a.trochlear_groove_centre(Hd, U, L, p)
    au, length, cl = centreline(U, distal)
    out = {"name": name, "sex": sex, "age": age, "ulna_length_mm": float(length)}
    # The frontal plane: L, and the ulna's principal axis made square to L.
    D = unit(au - L * (au @ L))
    out["profile"] = [{"fraction": float(f), "below_groove_mm": float((c - g) @ D), "lateral_mm": float((c - g) @ L)}
                      for f, c in cl]
    out["segments_deg"] = {k: segment_angle(U, lo, hi, medial, distal)[0] for k, (lo, hi) in SEGMENTS.items()}
    # The radial head's wall centre and the ulnar head's centre (R52a's primary).
    ap = r52a.proximal_axis(R, distal)
    wall_c, _, _ = r52a.sliced_centre(R, ap, (R @ ap).max(), 2.5, 7.5)
    uh_c, _, _ = r52a.sliced_centre(U, au, (U @ au).max(), 3.0, 9.0, least=30)
    fore = unit(uh_c - wall_c)
    out["forearm_deg"] = float(np.degrees(np.arccos(np.clip(medial @ fore, -1, 1))))
    out["notch_head_deg"] = float(np.degrees(np.arccos(np.clip(medial @ unit(uh_c - g), -1, 1))))
    out["radial_head_lateral_mm"] = float((wall_c - g) @ L)
    out["ulnar_head_lateral_mm"] = float((uh_c - g) @ L)
    out["ulnar_head_below_groove_mm"] = float((uh_c - g) @ D)
    if C is not None:
        out.update(proximal(H, U, R, L, g, C, distal))
    # Where the diaphysis's line, carried to the ulnar head's level, passes the head (+ lateral of the head).
    _, a, c = segment_angle(U, 0.25, 0.75, medial, distal)
    t = ((uh_c - c) @ D) / (a @ D)
    out["diaphysis_at_head_lateral_of_head_mm"] = float(((c + t * a) - uh_c) @ L)
    t0 = ((g - c) @ D) / (a @ D)
    out["diaphysis_at_groove_lateral_mm"] = float(((c + t0 * a) - g) @ L)
    return out


def donor(root, d, j26):
    m = json.loads((root / "tools/research/ownmesh1/out" / f"d{d}_measure.json").read_text())
    pts = {b: r52a.sample(*r52a.read_ply(root / "models/imaging/multis-invitro/bones" / f"d{d}_{b}.ply"))
           for b in ("humerus", "ulna", "radius")}
    row = next(r for r in j26["donors"] if r["donor"] == d)
    mf = row["model_fit"]
    ax, pt = unit(np.array(mf["axis"])), np.array(mf["point"])
    Th = np.array(m["isb_frames"]["humerus"])
    lat = Th[:3, 2]
    ax = ax if ax @ lat > 0 else -ax
    return arm(f"MULTIS {d}", m["sex"], m["age"], pts["humerus"], pts["ulna"], pts["radius"], ax, pt, Th[:3, 0],
               Th[:3, 1], C=np.array(mf["ball_centre"]))


def seated(root, name, obj_dir, seat_json, meshes=None):
    """The atlas (or another set of bones) seated by an `elbow-seated.json`."""
    seat = json.loads(Path(seat_json).read_text())
    s = seat["seating"]
    rot, tr = np.array(s["ulna"]["rotation"]), 1e3 * np.array(s["ulna"]["translation"])
    slide = 1e3 * np.array(s["radius_slide"])
    if meshes is None:
        H = r52a.sample(*r52a.read_obj(Path(obj_dir) / "FJ3368.obj"))
        U0 = r52a.sample(*r52a.read_obj(Path(obj_dir) / "FJ3391.obj"))
        R0 = r52a.sample(*r52a.read_obj(Path(obj_dir) / "FJ3349.obj"))
    else:
        H, U0, R0 = meshes
    U = U0 @ rot.T + tr
    R = R0 @ rot.T + tr + slide
    am = json.loads((root / "tools/research/ownmesh1/out/atlas_measure.json").read_text())
    Th = np.array(am["isb_frames"]["humerus"])
    hu = seat["humeroulnar"]
    ax, pt = unit(np.array(hu["axis"])), 1e3 * np.array(hu["axis_point"])
    ax = ax if ax[2] > 0 else -ax  # world z lateral (right arm)
    return arm(name, "not applicable", None, H, U, R, ax, pt, Th[:3, 0], Th[:3, 1],
               C=1e3 * np.array(seat["humeroradial"]["centre"]))


def stats(rows, f):
    return r52a.sexes_equal([f(r) for r in rows], [r["sex"] for r in rows])


def profile_at(row, fraction):
    pr = row["profile"]
    fr = np.array([p["fraction"] for p in pr])
    return float(np.interp(fraction, fr, [p["lateral_mm"] for p in pr]))


def tables(rows, arms):
    L = ["J28: the ulna's centreline and the forearm axis against the flexion axis (medial end; deg; > 90 valgus)",
         ""]
    keys = list(SEGMENTS)
    L.append("arm | sex | age | ulna (mm) | " + " | ".join(f"seg {k}" for k in keys)
             + " | notch-head | forearm | radial head lat | ulnar head lat | diaphysis at head, lat of head")
    for r in rows + arms:
        L.append(f"{r['name']} | {r['sex']} | {r['age']} | {r['ulna_length_mm']:.1f} | "
                 + " | ".join(f"{r['segments_deg'][k]:.2f}" for k in keys)
                 + f" | {r['notch_head_deg']:.2f} | {r['forearm_deg']:.2f} | {r['radial_head_lateral_mm']:+.2f} | "
                 f"{r['ulnar_head_lateral_mm']:+.2f} | {r['diaphysis_at_head_lateral_of_head_mm']:+.2f}")
    L += ["", "reading | donors, sexes equal: mean +/- SD [F; M] | " + " | ".join(a["name"] for a in arms)]
    readings = [(f"segment {k}", lambda r, k=k: r["segments_deg"][k]) for k in keys] + [
        ("notch to ulnar head", lambda r: r["notch_head_deg"]),
        ("forearm axis (signed)", lambda r: r["forearm_deg"]),
        ("diaphysis 25-75 less forearm axis", lambda r: r["segments_deg"]["25-75"] - r["forearm_deg"]),
        ("radial head lateral of groove (mm)", lambda r: r["radial_head_lateral_mm"]),
        ("ulnar head lateral of groove (mm)", lambda r: r["ulnar_head_lateral_mm"]),
        ("ulnar head lateral / below groove (deg from square)",
         lambda r: float(np.degrees(np.arctan2(r["ulnar_head_lateral_mm"], r["ulnar_head_below_groove_mm"])))),
        ("diaphysis at the head's level, lateral of the head (mm)", lambda r: r["diaphysis_at_head_lateral_of_head_mm"]),
        ("diaphysis at the groove's level, lateral of the groove (mm)", lambda r: r["diaphysis_at_groove_lateral_mm"]),
        ("capitellum's centre lateral of the groove (mm)", lambda r: r["capitellum_lateral_of_groove_mm"]),
        ("capitellum's centre lateral of the radial head's (mm)", lambda r: r["capitellum_lateral_of_radial_head_mm"]),
        ("proximal radio-ulnar least distance, bone (mm, rough)", lambda r: r["proximal_radioulnar_least_mm"]),
        ("radial notch lateral of the radial head's centre (mm, rough)",
         lambda r: r["radial_notch_lateral_of_head_mm"])]
    for frac in (0.10, 0.25, 0.50, 0.75, 0.90):
        readings.append((f"centreline lateral at {int(frac * 100)} % (mm)", lambda r, f=frac: profile_at(r, f)))
    summary = {}
    for label, f in readings:
        st = stats(rows, f)
        vals = [f(a) for a in arms]
        summary[label] = {"donors": st, **{a["name"]: v for a, v in zip(arms, vals)}}
        L.append(f"{label} | {st[0]:.2f} +/- {st[1]:.2f} [{r52a.fmt_groups(st[2])}] | "
                 + " | ".join(f"{v:.2f} ({(v - st[0]) / st[1]:+.1f} SD)" for v in vals))
    return "\n".join(L) + "\n", summary


def main():
    root = Path(sys.argv[1]).resolve()
    j26 = json.loads((root / "tools/research/j26/out_capitellum_flexion.json").read_text())
    rows = [donor(root, d, j26) for d in r52a.DONORS]
    arms = [seated(root, "atlas (seated)", root / r52a.ATLAS, root / "models/arm/elbow-seated.json")]
    for extra in sys.argv[2:]:
        if extra.startswith("--seat="):
            name, path = extra[len("--seat="):].split(":", 1)
            arms.append(seated(root, name, root / r52a.ATLAS, path))
        elif extra.startswith("--variant="):
            # A variant built by `arm_builder --variants` that writes its bones (`fit-inputs/world`, unseated,
            # atlas axes, mm) and its `elbow-seated.json`.
            name, path = extra[len("--variant="):].split(":", 1)
            vdir = root / path
            arms.append(seated(root, name, vdir / "fit-inputs/world", vdir / "elbow-seated.json"))
    text, summary = tables(rows, arms)
    print(text)
    if "--write" in sys.argv:
        (HERE / "out_ulna_profile.txt").write_text(text)
        (HERE / "out_ulna_profile.json").write_text(
            json.dumps({"donors": rows, "arms": arms, "summary": summary}, indent=1, sort_keys=True,
                       default=float) + "\n")


if __name__ == "__main__":
    main()
