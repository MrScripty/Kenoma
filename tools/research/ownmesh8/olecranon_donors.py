#!/usr/bin/env python3
"""Own-mesh stage 8, blocker 3: elbow round E4's olecranon reach read on each of the nine MULTIS donors' own ulna and
humerus, against Murray's ten arms, with the committed model's as the check of this reimplementation.

    .tools/seg-env/bin/python -I tools/research/ownmesh8/olecranon_donors.py <worktree root>

Report: docs/plans/accurate-arm-baseline/reports/ownmesh-stage8.md, section 5.2.

E4's quantity (crates/arm_builder/src/olecranon.rs, `fit`, steps 1-3), reimplemented:
  1. the ulna's surface within half the tendon's width (keener2010, 23.7 mm) of the triceps insertion's level along
     the flexion axis, seen along the axis, and its convex outline;
  2. the outline's stretch from the point nearest the olecranon's tip, the short way round, to the insertion;
  3. its reach behind the axis, square to the humerus (axis x along, `along` up the humerus), as the ulna turns
     through flexion, or the back of the trochlea with its cartilage (0.79 mm, miyamura2019) where that lies further;
     plus half the tendon's thickness (keener2010, 6.8 mm).
Step 4 (the circle fitted to it) is not needed: OM6 found the quantity itself above Murray's arms.

Inputs, all committed:
  * the model: models/arm/bones/ulna.obj (the ulna as built, atlas pose, atlas axes mm) and the humerus (the atlas's
    FJ3368, as drawn), the elbow's axis and centre, the reference flexion and the triceps long head's insertion from
    models/arm/arm.json, the olecranon's tip from the sites landmarks (atlas_map.json, column `atlas`);
  * each donor (multis-simtk, CC BY 4.0; own-mesh stage 1): its ulna and humerus in the CT frame
    (models/imaging/multis-invitro/bones/), J26's flexion axis (tools/research/j26/out_capitellum_flexion.json, the
    model's construction), stage 1's landmarks (GH, EL, EM, the olecranon's tip; tools/research/ownmesh1/out/), sex
    and age. No scan is read.

Constructed here (labelled in the report):
  * the donor's flexion in its scanned pose: the angle about the flexion axis from the humerus's long axis (GH to the
    epicondyles' midpoint, pointing distally) to the ulna's diaphysis (J27's line through 2 mm sections over 25-75 %
    of its length), both projected square to the axis; the same reading on the committed model is printed beside its
    reference flexion as the check of the convention;
  * the donor's insertion: R44a's rule (the ulna's surface 19.9 mm from the tip, the pooled footprint's centre) with
    the point taken at the tip's level along the axis and furthest from the axis (the atlas contact centre that the
    builder takes the nearest point to does not exist on a donor).
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import ConvexHull

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r52a"))
sys.path.insert(0, str(HERE.parent / "j27"))
import axis_shaft as j27  # noqa: E402
import capitellum_axis as r52a  # noqa: E402

WIDTH, THICKNESS, CARTILAGE = 23.7, 6.8, 0.79  # mm: keener2010, keener2010, miyamura2019 (as spec.toml)
INSERTION_FROM_TIP, SHELL = 19.9, 0.5  # mm: R44a's pooled footprint centre; the builder's shell
ANGLES = [0, 30, 60, 90, 120]
# murray2002 Fig. 5, the ten arms' ranges of the triceps's lever (mm), as OM6 read them (reports/ownmesh-stage6.md
# section 3): 5 M, 5 F.
MURRAY = {30: (17.1, 28.0), 60: (18.0, 25.6), 90: (15.0, 20.5), 120: (10.7, 19.0)}

unit = r52a.unit


def rotate(points, centre, axis, angle):
    """Points turned by `angle` (rad) about the line through `centre` along unit `axis` (right hand)."""
    r = points - centre
    c, s = np.cos(angle), np.sin(angle)
    return centre + r * c + np.cross(axis, r) * s + np.outer(r @ axis, axis) * (1 - c)


def trochlea_reach(humerus, centre, axis, along, behind):
    """The builder's `bone_reach`: the median over 1 mm stations of the middle half of the condyle's width of the
    furthest point within 2 mm of the joint line's plane and within 20 degrees of `behind`'s bearing."""
    r = humerus - centre
    slab = r[np.abs(r @ along) <= 2.0]
    s = slab @ axis
    low, high = s.min(), s.max()
    q = 0.25 * (high - low)
    out = slab - np.outer(s, axis)
    norm = np.linalg.norm(out, axis=1)
    keep = (norm > 0) & ((out / norm[:, None]) @ behind >= np.cos(np.radians(20)))
    reach = []
    for station in np.arange(low + q, high - q + 1e-9, 1.0):
        m = keep & (np.abs(s - station) <= 0.5)
        if m.any():
            reach.append(norm[m].max())
    return float(np.median(reach))


def reach(ulna, humerus, elbow, axis, along, tip, insertion, flexion_in_pose):
    """E4's reach plus half the tendon at each of ANGLES (mm), and the trochlea's floor."""
    flat = lambda v: v - axis * (v @ axis)  # noqa: E731
    u = unit(flat(tip - elbow))
    v = np.cross(axis, u)
    level = (insertion - elbow) @ axis
    near = ulna[np.abs((ulna - elbow) @ axis - level) <= 0.5 * WIDTH]
    plane = np.c_[(near - elbow) @ u, (near - elbow) @ v]
    hull = plane[ConvexHull(plane).vertices]  # anticlockwise
    n = len(hull)

    def nearest(p):
        best = (np.inf, 0, 0.0)
        for i in range(n):
            a, b = hull[i], hull[(i + 1) % n]
            t = np.clip((p - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
            d = np.linalg.norm(a + (b - a) * t - p)
            if d < best[0]:
                best = (d, i, t)
        return best

    tip2 = np.array([(tip - elbow) @ u, (tip - elbow) @ v])
    ins2 = np.array([(insertion - elbow) @ u, (insertion - elbow) @ v])
    _, te, tt = nearest(tip2)
    _, ee, _ = nearest(ins2)
    start = hull[te] + (hull[(te + 1) % n] - hull[te]) * tt
    forward = [hull[(te + k) % n] for k in range(1, (ee - te) % n + 1)]
    backward = [hull[(te - k) % n] for k in range(0, (te - ee) % n)]

    def length(pts):
        allp = [start] + pts + [ins2]
        return sum(np.linalg.norm(b - a) for a, b in zip(allp, allp[1:]))

    stretch = np.array([start] + (forward if length(forward) <= length(backward) else backward) + [ins2])
    posterior = np.cross(axis, along)
    behind = unit(np.array([posterior @ u, posterior @ v]))
    floor = trochlea_reach(humerus, elbow, axis, along, unit(posterior)) + CARTILAGE
    rows = {}
    for deg in ANGLES:
        turn = np.radians(deg) - flexion_in_pose
        c, s = np.cos(-turn), np.sin(-turn)
        d = np.array([c * behind[0] - s * behind[1], s * behind[0] + c * behind[1]])
        rows[deg] = max(float((stretch @ d).max()), floor) + 0.5 * THICKNESS
    return rows, floor


def flexion_reading(humerus_distal, ulna_distal, axis, anterior):
    """The angle (rad) about `axis` from the humerus's distal direction to the ulna's, both projected square to it,
    positive when the ulna's distal end lies towards `anterior` (flexion)."""
    flat = lambda w: unit(w - axis * (w @ axis))  # noqa: E731
    h, w = flat(humerus_distal), flat(ulna_distal)
    angle = np.arccos(np.clip(h @ w, -1, 1))
    return angle if w @ flat(anterior) >= 0 else -angle


def model(root):
    arm = json.loads((root / "models/arm/arm.json").read_text())
    bodies = {b["name"]: b for b in arm["bodies"]}
    joint = bodies["ulna"]["joints"][0]
    elbow = 1e3 * np.array(bodies["ulna"]["joint_centre"])
    axis = unit(np.array(joint["axis"]))
    marks = {m["name"]: 1e3 * np.array(m["at"]) for m in arm["landmarks"]}
    along = unit(marks["shoulder_centre"] - marks["elbow_centre"])
    triceps = next(m for m in arm["muscles"] if m["name"] == "triceps_long")
    insertion = 1e3 * np.array(triceps["points"][-1]["at"])
    ulna = r52a.sample(*r52a.read_obj(root / "models/arm/bones/ulna.obj"))
    humerus = r52a.sample(*r52a.read_obj(root / r52a.ATLAS / "FJ3368.obj"))
    amap = json.loads((root / "models/imaging/multis-invitro/shape/stage3/atlas_map.json").read_text())
    tip = np.array(amap["bones"]["ulna"]["landmarks_world_mm"]["olecranon_tip"]["atlas"])
    flexion = joint["reference_angle"]
    rows, floor = reach(ulna, humerus, elbow, axis, along, tip, insertion, flexion)
    # The convention check: the same projected reading as on a donor.
    line = j27.ulna_reading(ulna, axis, axis, -along)["ulna_line"]["axis"]
    anterior = np.cross(along, axis)  # x forward = y up x z lateral
    read = flexion_reading(-along, line, axis, anterior)
    return rows, floor, np.degrees(flexion), np.degrees(read), float(np.linalg.norm(ulna - insertion, axis=1).min())


def donor(root, d, j26, offset=0.0):
    m = json.loads((root / "tools/research/ownmesh1/out" / f"d{d}_measure.json").read_text())
    ulna = r52a.sample(*r52a.read_ply(root / "models/imaging/multis-invitro/bones" / f"d{d}_ulna.ply"))
    humerus = r52a.sample(*r52a.read_ply(root / "models/imaging/multis-invitro/bones" / f"d{d}_humerus.ply"))
    row = next(r for r in j26["donors"] if r["donor"] == d)
    lm = {k: np.array(v) for k, v in m["landmarks_world"].items()}
    axis = unit(np.array(row["model_fit"]["axis"]))
    axis = axis if axis @ (lm["EL"] - lm["EM"]) > 0 else -axis  # lateral, as the model's
    elbow = np.array(row["model_fit"]["point"])
    distal = unit((lm["EL"] + lm["EM"]) / 2 - lm["GH"])
    along = -distal
    anterior = np.array(m["isb_frames"]["humerus"])[:3, 0]
    line = j27.ulna_reading(ulna, axis, axis, distal)["ulna_line"]["axis"]
    flexion = flexion_reading(distal, line, axis, anterior)
    tip = lm["olecranon_tip"]
    shell = ulna[np.abs(np.linalg.norm(ulna - tip, axis=1) - INSERTION_FROM_TIP) <= SHELL]
    level = np.abs((shell - tip) @ axis)
    candidates = shell[level <= max(3.0, np.sort(level)[min(5, len(level) - 1)])]
    radial = candidates - elbow
    radial = radial - np.outer(radial @ axis, axis)
    insertion = candidates[np.argmax(np.linalg.norm(radial, axis=1))]
    rows, floor = reach(ulna, humerus, elbow, axis, along, tip, insertion, flexion)
    calibrated, _ = reach(ulna, humerus, elbow, axis, along, tip, insertion, flexion - offset)
    return {"donor": d, "reach_calibrated_mm": calibrated, "sex": m["sex"], "age": m["age"], "flexion_in_scan_deg": float(np.degrees(flexion)),
            "olecranon_beyond_head_top_mm": m["olecranon_beyond_head_top_on_ulna_axis"], "trochlea_floor_mm": floor,
            "reach_mm": rows}


def main():
    root = Path(sys.argv[1]).resolve()
    j26 = json.loads((root / "tools/research/j26/out_capitellum_flexion.json").read_text())
    rows, floor, flexion, read, off = model(root)
    print("The committed model (the check; the builder prints 28.8 / 26.3 / 23.2 / 18.6 / 16.7 mm):")
    print("  " + "  ".join(f"{a} deg {rows[a]:.1f}" for a in ANGLES) + f"  (trochlea floor {floor:.1f} mm)")
    print(f"  reference flexion {flexion:.1f} deg; the donors' projected reading on it {read:.1f} deg; "
          f"insertion {off:.2f} mm from the ulna's samples")
    # Sensitivity: each donor's flexion less the convention's offset on the model (the projected reading less the
    # model's reference flexion).
    offset = np.radians(read - flexion)
    donors = [donor(root, f"{k:03d}", j26, offset) for k in range(4, 13)]
    print(f"Calibrated (each donor's flexion less {read - flexion:.1f} deg), sexes weighted equally (mm):")
    for a in ANGLES:
        men = [r["reach_calibrated_mm"][a] for r in donors if r["sex"] == "M"]
        women = [r["reach_calibrated_mm"][a] for r in donors if r["sex"] == "F"]
        band = MURRAY.get(a)
        print(f"  {a:3d} deg: equal weights {0.5 * (np.mean(men) + np.mean(women)):.1f}; range "
              f"{min(men + women):.1f}-{max(men + women):.1f}"
              + (f"; above Murray's top {sum(x > band[1] for x in men + women)} of 9" if band else ""))
    print("\nDonor, sex, age, flexion in the scan, olecranon beyond the head's top (stage 1), reach + half the tendon:")
    for r in donors:
        print(f"  {r['donor']} {r['sex']} {r['age']:.0f} y  {r['flexion_in_scan_deg']:6.1f} deg  "
              f"{r['olecranon_beyond_head_top_mm']:.1f} mm  "
              + "  ".join(f"{a}: {r['reach_mm'][a]:.1f}" for a in ANGLES))
    print("\nBy sex and with the sexes weighted equally (mean (SD), mm), against Murray's ten arms:")
    for a in ANGLES:
        men = [r["reach_mm"][a] for r in donors if r["sex"] == "M"]
        women = [r["reach_mm"][a] for r in donors if r["sex"] == "F"]
        allr = men + women
        equal = 0.5 * (np.mean(men) + np.mean(women))
        band = MURRAY.get(a)
        above = sum(x > band[1] for x in allr) if band else None
        print(f"  {a:3d} deg: men {np.mean(men):.1f} ({np.std(men, ddof=1):.1f}, n {len(men)}), women "
              f"{np.mean(women):.1f} ({np.std(women, ddof=1):.1f}, n {len(women)}); equal weights {equal:.1f}; "
              f"range {min(allr):.1f}-{max(allr):.1f}"
              + (f"; Murray {band[0]}-{band[1]}, donors above its top: {above} of {len(allr)}" if band else ""))
    out = {"model": {"reach_mm": rows, "trochlea_floor_mm": floor, "reference_flexion_deg": flexion,
                     "projected_reading_deg": read}, "donors": donors,
           "note": "Own-mesh stage 8 (reports/ownmesh-stage8.md section 5.2); written by olecranon_donors.py"}
    (HERE / "out_olecranon_donors.json").write_text(json.dumps(out, indent=1, default=float) + "\n")


if __name__ == "__main__":
    main()
