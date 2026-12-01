#!/usr/bin/env python3
"""Joint round J28: the atlas ulna's shaft turned to the donors' mean diaphysis angle, keeping its proximal end, and
the radius and hand turned with it. Derives `[ulna_shape]` of `models/arm/spec.toml` and predicts its readings.

    .tools/seg-env/bin/python -I tools/research/j28/reshape.py <worktree root> [--write]

Report: docs/plans/accurate-arm-baseline/reports/joints-j28.md, section 2.

The rule (constructed; every number measured or derived as labelled):
    - The turn: about the axis square to the ulna's diaphysis and the flexion axis (k = u x L, the diaphysis's
      direction u and the flexion axis L, pointing laterally, both of the default seat), through the capitellum's
      centre C (`humeroradial.centre`). A turn about C keeps every relation the radius's head has with the
      capitellum (the dish against the ball, J23) and the capitellum's centre against the forearm axis (R52a's
      measurement, which J25's seat holds), because both move rigidly about C.
    - Its size: the donors' mean b2' (J27, `tools/research/j27/out_axis_shaft.json`, nine MULTIS donors, sexes
      equal, 95.47 deg) less the atlas's by the same rule (83.09 deg): derived, 12.38 deg, the first step. Built,
      it read 97.75 (this rule on the variant's own seat, `ulna_profile.py --variant`) and 97.8 (the builder): the
      ulna as built is extended at the olecranon and shortened at the head (joint rounds 13 and 16), and J25's
      seat, solved again on the reshaped bones, turns the ulna 1.1 deg further. One secant step gives the committed
      turn, 12.38 - 2.28 = 10.10 deg (`spec.toml` `[ulna_shape] turn_deg`), which reads 95.18 and 95.3. The
      predictions printed below are the first step's.
    - The ulna: each point turned by w(f) times the turn, f its level as a fraction of the ulna's length below its
      proximal end along its principal axis (J27's and `ulna_profile.py`'s sections), w the quintic smoothstep
      (0 above, 1 below, C2) over the band 12.5-25 % (judged: the proximal shaft between the notch's lowest point and
      J27's diaphysis window; the donors' ulna differs most from the atlas's there, `ulna_profile.py` segment
      10-25: -3.8 SD). Above 12.5 % the ulna is untouched: the trochlear notch, the coronoid and the olecranon,
      so the seat and the cartilage map stay. Below 25 % it turns rigidly with the radius, so the distal
      radio-ulnar joint and the membrane's attachments keep their relations.
    - The radius and the hand: turned rigidly by the full turn.
The default seat is pulled back so that the builder can apply the rule to the bones as drawn (it reshapes them
before it seats the elbow): `pivot`, `axis`, `along` and `band` are written in the builder's world frame of the
ulna as drawn (the seat's inverse applied), metres.
"""
import json
import sys
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r52a"))
sys.path.insert(0, str(HERE.parent / "j27"))
sys.path.insert(0, str(HERE))
import axis_shaft as j27  # noqa: E402
import capitellum_axis as r52a  # noqa: E402
import ulna_profile as prof  # noqa: E402

unit = r52a.unit
BAND = (0.125, 0.25)


def rotation(k, t):
    K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
    return np.eye(3) + np.sin(t) * K + (1 - np.cos(t)) * K @ K


def smooth(x):
    x = np.clip(x, 0.0, 1.0)
    return x ** 3 * (x * (6 * x - 15) + 10)


def ulna_levels(U, distal):
    _, a = r52a.principal(U)
    a = a if a @ distal > 0 else -a
    s = U @ a
    return a, s.min(), s.max() - s.min()


def reshape_ulna(U, a, top, length, C, k, turn):
    f = (U @ a - top) / length
    w = smooth((f - BAND[0]) / (BAND[1] - BAND[0]))
    out = np.empty_like(U)
    for i, (x, wi) in enumerate(zip(U, w)):
        out[i] = C + rotation(k, wi * turn) @ (x - C)
    return out, w


def main():
    root = Path(sys.argv[1]).resolve()
    seat = json.loads((root / "models/arm/elbow-seated.json").read_text())
    s = seat["seating"]
    rot, tr = np.array(s["ulna"]["rotation"]), 1e3 * np.array(s["ulna"]["translation"])
    slide = 1e3 * np.array(s["radius_slide"])
    C = 1e3 * np.array(seat["humeroradial"]["centre"])
    L = unit(np.array(seat["humeroulnar"]["axis"]))
    L = L if L[2] > 0 else -L
    j27out = json.loads((root / "tools/research/j27/out_axis_shaft.json").read_text())
    donors_b2 = j27out["summary"]["b2': the axis's medial end to the ulna's diaphysis (bottlang 94.6 +/- 3.8)"]
    target = donors_b2["donors"][0]
    atlas_b2 = donors_b2["atlas"]
    turn_deg = target - atlas_b2
    A = root / r52a.ATLAS
    H = r52a.sample(*r52a.read_obj(A / "FJ3368.obj"))
    U = r52a.sample(*r52a.read_obj(A / "FJ3391.obj")) @ rot.T + tr
    R = r52a.sample(*r52a.read_obj(A / "FJ3349.obj")) @ rot.T + tr + slide
    am = json.loads((root / "tools/research/ownmesh1/out/atlas_measure.json").read_text())
    Y = np.array(am["isb_frames"]["humerus"])[:3, 1]
    distal = -unit(Y)
    u, _, _, _, _ = j27.shaft_line(U, *j27.ULNA_WINDOW, distal)
    k = unit(np.cross(u, L))
    turn = np.radians(turn_deg)
    a, top, length = ulna_levels(U, distal)
    U2, w = reshape_ulna(U, a, top, length, C, k, turn)
    Rr = rotation(k, turn)
    R2 = (R - C) @ Rr.T + C
    # The notch (the ulna within 4 mm of the humerus) must lie above the band.
    near = cKDTree(H).query(U)[0] < 4.0
    f = (U @ a - top) / length
    lines = [f"J28 reshape: turn {turn_deg:.2f} deg (donors' b2' {target:.2f}, sexes equal, less the atlas's {atlas_b2:.2f}"
             f" by the same rule); band {BAND[0]:.2f}-{BAND[1]:.2f} of the ulna's {length:.1f} mm",
             f"the ulna's points within 4 mm of the humerus reach f = {f[near].max():.3f} (the band starts at "
             f"{BAND[0]:.2f}); weight there {w[near].max():.4f}"]
    # Predicted readings, seated (the default's seat kept: the turn is about C, so J25's goal is met as before).
    hu = seat["humeroulnar"]
    p = 1e3 * np.array(hu["axis_point"])
    Th = np.array(am["isb_frames"]["humerus"])
    before = prof.arm("atlas (seated)", "-", None, H, U, R, L, p, Th[:3, 0], Th[:3, 1])
    after = prof.arm("reshaped (predicted)", "-", None, H, U2, R2, L, p, Th[:3, 0], Th[:3, 1])
    for key in ("segments_deg",):
        for seg in before[key]:
            lines.append(f"segment {seg}: {before[key][seg]:.2f} -> {after[key][seg]:.2f}")
    for key in ("notch_head_deg", "forearm_deg", "radial_head_lateral_mm", "ulnar_head_lateral_mm",
                "diaphysis_at_head_lateral_of_head_mm"):
        lines.append(f"{key}: {before[key]:.2f} -> {after[key]:.2f}")
    b2 = j27.frontal_angle(-L, j27.shaft_line(U2, *j27.ULNA_WINDOW, distal)[0])
    lines.append(f"b2' by J27's rule: {atlas_b2:.2f} -> {b2:.2f} (target {target:.2f})")
    # The proximal radio-ulnar joint: the least distance from the radius's proximal 25 mm to the ulna.
    ap = r52a.proximal_axis(R, distal)
    sr = R @ ap
    head = sr > sr.max() - 25
    g0 = cKDTree(R[head]).query(U)[0].min()
    g1 = cKDTree(R2[head]).query(U2)[0].min()
    lines.append(f"proximal radio-ulnar least distance: {g0:.2f} -> {g1:.2f} mm (donors 0.60 +/- 0.43, scratch reading)")
    # The capitellum's centre against the radial head's wall centre, side to side (donors -0.12 +/- 1.12).
    wall0, _, _ = r52a.sliced_centre(R, ap, sr.max(), 2.5, 7.5)
    ap2 = Rr @ ap
    wall1, _, _ = r52a.sliced_centre(R2, ap2, (R2 @ ap2).max(), 2.5, 7.5)
    lines.append(f"C lateral of the radial head's wall centre: {(C - wall0) @ L:+.2f} -> {(C - wall1) @ L:+.2f} mm")
    # The distal radio-ulnar joint: unchanged by construction (both turned rigidly below the band).
    dist = (U @ a - top) / length > 0.9
    d0 = cKDTree(R).query(U[dist])[0].min()
    d1 = cKDTree(R2).query(U2[dist])[0].min()
    lines.append(f"distal radio-ulnar least distance: {d0:.3f} -> {d1:.3f} mm")
    # The wrist: the radius's distal end moves.
    lines.append(f"radius's distal end moves {np.linalg.norm((R2 - R)[np.argmax(R @ distal)]):.1f} mm")
    # In the builder's frame of the ulna as drawn: x_seated = rot x + tr.
    back = rot.T
    spec = {
        "turn_deg": round(turn_deg, 2),
        "pivot_m": [round(v, 7) for v in (back @ (C - tr) * 1e-3)],
        "axis": [round(v, 7) for v in (back @ k)],
        "along": [round(v, 7) for v in (back @ a)],
        "band_m": [round(v, 7) for v in ((top + BAND[0] * length - C @ a) * 1e-3,
                                         (top + BAND[1] * length - C @ a) * 1e-3)],
    }
    lines.append("spec (builder's world frame of the ulna as drawn; band measured along `along` from the pivot): "
                 + json.dumps(spec))
    text = "\n".join(lines) + "\n"
    print(text)
    if "--write" in sys.argv:
        (HERE / "out_reshape.txt").write_text(text)


if __name__ == "__main__":
    main()
