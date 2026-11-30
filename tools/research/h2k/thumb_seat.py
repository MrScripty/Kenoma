#!/usr/bin/env python3
"""Hand round H2k: the thumb ray (the first metacarpal and its two phalanges) seated on the trapezium by the Brown
carpal database's measured relations, and carried by the trapezium.

    .tools/seg-env/bin/python3 -I tools/research/h2k/thumb_seat.py [--write | --check]

Inputs (all committed): `models/atlas/bodyparts3d/carpus_seating_cr7.json` (carpus round 7's seat: every carpal at
its adopted pose; the arm builder moves the rest of the hand with the capitate), the atlas surfaces
(BodyParts3D 4.0), the radial styloid's tip (`landmarks.json`) and carpus round 7's fit of the thumb ray
(`tools/research/cr7/out_carpal_relations.json`, `thumb_ray_fit`; derived by `carpal_relations.py` from the neutral
CT surfaces of 60 wrists of the Brown carpal database, `akhbari2019`, `moore2007`, 15 women and 15 men, the sexes
weighted equally). That fit is a translation of the ray in the radius coordinate system (RCS), the first
metacarpal's attitude (the thumb's posture) kept, that brings its base's relation to the trapezium and the
trapeziometacarpal space nearest the Brown means, each in its SD (carpus-round7.md section 4).

What it writes (derived): `models/atlas/bodyparts3d/carpus_seating_h2k.json`, carpus round 7's seat with one block
added, `adopted.thumb_ray`:
- `files`: the thumb ray's atlas surfaces (FJ3350 first metacarpal, FJ3327 proximal and FJ3198 distal phalanx);
- `carried_by`: the trapezium, and the ray's placement relative to it (`relative_rotation`,
  `relative_translation`: x -> R_tz (R_rel x + t_rel) + t_tz), so that the ray follows any re-seat of the
  trapezium (the first metacarpal articulates with the trapezium alone: the trapeziometacarpal joint);
- `rotation`, `translation`: the placement that composes to, today the capitate's translation plus the fit;
- `soft_band`: where the surfaces of the muscles that end on the ray take up its move beyond the hand's (judged):
  a share rising linearly along the first metacarpal's long axis (as drawn) from none at the level of the radial
  styloid's tip (the first dorsal compartment holds abductor pollicis longus and extensor pollicis brevis to the
  radius there) to all at the metacarpal's base;
- the relations after the move, measured here on the atlas surfaces, against the Brown means.
`--check` recomputes and compares.
"""
import copy
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "cr7"))
import meshes as M  # noqa: E402

ATLAS = os.path.join(ROOT, "models", "atlas", "bodyparts3d")
OBJ = os.path.join(ATLAS, "original", "release4.0_isa_obj99")
SEAT_IN = os.path.join(ATLAS, "carpus_seating_cr7.json")
SEAT_OUT = os.path.join(ATLAS, "carpus_seating_h2k.json")
RELATIONS = os.path.join(ROOT, "tools", "research", "cr7", "out_carpal_relations.json")
LANDMARKS = os.path.join(ATLAS, "landmarks.json")
RAY = {"FJ3350": "first metacarpal", "FJ3327": "thumb proximal phalanx", "FJ3198": "thumb distal phalanx"}
FIRST, TRAPEZIUM = "FJ3350", "FJ3388"
RETINACULUM, FPL = "FJ1471", "FJ1498"  # the flexor retinaculum; flexor pollicis longus's surface
BASE_MM = 3.0  # the base: within this of the metacarpal's proximal end (carpal_relations.py)


def base_of(V, towards):
    """carpal_relations.base_of: the base's centroid and the long axis pointing away from `towards`."""
    c = V.mean(axis=0)
    _, _, vt = np.linalg.svd(V - c, full_matrices=False)
    axis = vt[0]
    if (towards - c) @ axis > 0:
        axis = -axis
    s = V @ axis
    return V[s <= s.min() + BASE_MM].mean(axis=0), axis


def r(x, n=9):
    return np.round(np.asarray(x, dtype=float), n).tolist()


def main():
    check = "--check" in sys.argv[1:]
    write = "--write" in sys.argv[1:]
    with open(SEAT_IN) as fh:
        seat = json.load(fh)
    with open(RELATIONS) as fh:
        relations = json.load(fh)
    bones = seat["adopted"]["bones"]
    axes = seat["rcs_axes_in_atlas"]
    frame = np.array([axes["distal"], axes["ulnar"], axes["volar"]])  # rows: distal, ulnar, palmar (atlas)
    cap = bones["Capitate"]
    if not np.allclose(cap["rotation"], np.eye(3)):
        sys.exit("the seated capitate is turned; the hand is moved by translation only")
    t_hand = np.array(cap["translation"])
    tz = bones["Trapezium"]
    r_tz, t_tz = np.array(tz["rotation"]), np.array(tz["translation"])

    fit = relations["thumb_ray_fit"]["translation_rcs_mm"]
    d = np.array([fit["distal"], fit["ulnar"], fit["palmar"]])
    shift = frame.T @ d
    # The placement of the ray: the hand's (the capitate's) translation plus the fit, its attitude kept.
    r_ray, t_ray = np.eye(3), t_hand + shift
    # Carried by the trapezium: x -> R_tz (R_rel x + t_rel) + t_tz = R_ray x + t_ray.
    r_rel = r_tz.T @ r_ray
    t_rel = r_tz.T @ (t_ray - t_tz)

    trapezium = M.read_obj(os.path.join(OBJ, TRAPEZIUM + ".obj")).moved(r_tz, t_tz)
    drawn = M.read_obj(os.path.join(OBJ, FIRST + ".obj"))
    measured = relations["measured_equal_sex"]

    def relation(mc1):
        base, axis = base_of(mc1.V, trapezium.centroid())
        rel = frame @ (base - trapezium.centroid())
        space = M.gap(trapezium, mc1)
        target, tm = measured["mc1_base_from_trapezium"], measured["trapeziometacarpal_space"]
        sd = [(x - m) / s for x, m, s in zip(rel, target["mean"], target["sd"])]
        sd.append((space - tm["mean"]) / tm["sd"])
        return {"trapeziometacarpal_space_mm": round(float(space), 3),
                "base_from_trapezium_rcs_mm": r(rel, 3),
                "from_brown_mean_sd": r(sd, 3)}

    before = relation(drawn.moved(np.eye(3), t_hand))
    after = relation(drawn.moved(r_ray, t_ray))
    carried = relation(drawn.moved(r_tz, t_tz))

    # The soft band, on the surfaces as drawn (the builder's shares are taken on the drawn vertex).
    base_drawn, along = base_of(drawn.V, trapezium.centroid() - t_hand)
    with open(LANDMARKS) as fh:
        marks = {e["landmark"]: e for e in json.load(fh)["landmarks"]}
    styloid = np.array(marks["radial_styloid_tip"]["release4_mesh_m"]) * 1e3
    start = float((styloid - base_drawn) @ along)
    # Flexor pollicis longus is held in the carpal tunnel to the flexor retinaculum's distal edge, which reaches
    # past the first metacarpal's base, and is not attached to the metacarpal: its share rises from that edge to
    # the metacarpal's head (the MCP, where its first pulley holds it to the ray; judged).
    retinaculum = M.read_obj(os.path.join(OBJ, RETINACULUM + ".obj")).V
    edge = float(((retinaculum - base_drawn) @ along).max())
    head = float(((drawn.V - base_drawn) @ along).max())

    block = {
        "files": RAY,
        "carried_by": "Trapezium",
        "relative_rotation": r(r_rel),
        "relative_translation": r(t_rel),
        "rotation": r(r_ray),
        "translation": r(t_ray),
        "moved_from_the_hand_rcs_mm": {"distal": fit["distal"], "ulnar": fit["ulnar"], "palmar": fit["palmar"]},
        "moved_from_the_hand_atlas_mm": r(shift, 4),
        "moved_mm": round(float(np.linalg.norm(shift)), 3),
        "soft_band": {
            "origin": r(base_drawn, 4),
            "along": r(along, 6),
            "band_mm": [round(start, 3), 0.0],
            "held": {FPL: {"band_mm": [round(edge, 3), round(head, 3)],
                           "meaning": "flexor pollicis longus: from the flexor retinaculum's distal edge (FJ1471) "
                                      "to the first metacarpal's head"}},
            "meaning": "judged: the share of the ray's move (beyond the hand's) that a point of a muscle surface "
                       "ending on the ray takes, by its drawn position along the first metacarpal's long axis "
                       "(`along`, distal) from `origin` (the drawn base's centroid): none up to the level of the "
                       "radial styloid's tip, where the first dorsal compartment holds the thumb's tendons to the "
                       "radius, all from the base on, linear between; for a surface in `held`, over its own band",
        },
        "brown_equal_sex": {
            "trapeziometacarpal_space_mm": measured["trapeziometacarpal_space"],
            "base_from_trapezium_rcs_mm": measured["mc1_base_from_trapezium"],
            "wrists": relations["wrists"], "by_sex": relations["by_sex"],
        },
        "with_the_hand": before,
        "carried_as_the_atlas_draws_it_on_the_trapezium": carried,
        "seated": after,
        "meaning": "Hand round H2k (derived): the thumb ray seated on the trapezium by carpus round 7's fit to the "
                   "Brown carpal database (tools/research/cr7/out_carpal_relations.json, thumb_ray_fit; akhbari2019, "
                   "60 wrists, the sexes weighted equally), its attitude kept (the thumb's posture; judged), and "
                   "carried by the trapezium (x -> R_tz (R_rel x + t_rel) + t_tz). Until hand H2k it moved with "
                   "the capitate, 2.54 mm into the trapezium.",
    }

    new = copy.deepcopy(seat)
    new["adopted"]["thumb_ray"] = block
    new["generated_by"] = ("tools/research/h2k/thumb_seat.py, from carpus_seating_cr7.json "
                           "(tools/research/cr7/carpal_relations.py)")
    new["report"] = "docs/plans/accurate-arm-baseline/reports/hand-h2k.md"
    new["meaning"] = (seat["meaning"] + " Hand round H2k: the thumb ray (first metacarpal and phalanges) seated on "
                      "the trapezium by the Brown database's relations and carried by it (`adopted.thumb_ray`); "
                      "every other bone of the hand moves with the capitate.")
    text = json.dumps(new, indent=1) + "\n"
    print(json.dumps({k: v for k, v in block.items() if k not in ("meaning",)}, indent=1))
    print(f"moved {np.linalg.norm(shift):.2f} mm; trapezium turned "
          f"{math.degrees(math.acos((np.trace(r_tz) - 1) / 2)):.1f} deg")
    if check:
        same = os.path.exists(SEAT_OUT) and open(SEAT_OUT).read() == text
        print("matches" if same else "DIFFERS")
        sys.exit(0 if same else 1)
    if write:
        with open(SEAT_OUT, "w") as fh:
            fh.write(text)
        print("wrote", SEAT_OUT)


if __name__ == "__main__":
    main()
