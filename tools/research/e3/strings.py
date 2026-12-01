"""Elbow round E3: Ettema's strings beside the line model, muscle by muscle.

Reads only committed files: the model (`models/arm/arm.json`), the
landmarks the builder's measured sites use (`atlas_map.json`) and
`ettema1998`'s Table 2 rows in `reference/measurements`.

For each forearm muscle that `ettema1998` measured and that crosses the
elbow in the model:

1. the model's humeral origin, in R44a's humeral frame from the lateral
   (EL) or medial (EM) epicondyle, and from the model's flexion axis;
2. its elbow lever as a string from that origin to the path's first
   forearm point, by the slope of the string's length (axis-free, as
   Ettema measured), with the forearm mid-prone;
3. R50a's "string from a point" reading: a string from a point h mm
   proximal and a mm anterior of the axis, running along the forearm, has
   the lever `h sin(theta) + a cos(theta)`. Fitted (least squares) to each
   of Ettema's arms and to the model's line, it says where each screw
   effectively sat.

Run: .tools/seg-env/bin/python -I tools/research/e3/strings.py <worktree root> [arm.json]
"""

import csv
import json
import math
import sys
from pathlib import Path

import numpy as np

ROOT = Path(sys.argv[1])
ARM = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "models/arm/arm.json"

MUSCLES = [
    # (model line, Ettema's abbreviations, epicondyle the origin is read from)
    ("brachioradialis", ["BR-p", "BR-d"], "EL"),
    ("pronator_teres", ["PT"], "EM"),
    ("flexor_carpi_radialis", ["FCR"], "EM"),
    ("flexor_carpi_ulnaris", ["FCU"], "EM"),
    ("extensor_carpi_radialis_longus", ["ECRL"], "EL"),
    ("extensor_carpi_radialis_brevis", ["ECRB"], "EL"),
    ("extensor_carpi_ulnaris", ["ECU"], "EL"),
]
FLEXIONS = [60.0, 85.0, 110.0]

# Measured humeral sites (R44a's frame: proximal, anterior, lateral, mm from
# the epicondyle named), to try as each line's origin with its own first
# forearm point. Each is a measured point; using it as the line's origin
# would be judged.
CANDIDATES = {
    "extensor_carpi_ulnaris": [
        ("bernholt2020 ECU proximal point", "EL", (-8.5, 1.2, -2.3)),
        ("bernholt2020 ECU midpoint (the model's)", "EL", (-11.15, 2.65, -2.75)),
        ("bernholt2020 ECU distal point", "EL", (-13.8, 4.1, -3.2)),
        ("bernholt2020 EDC+EDM proximal point", "EL", (4.4, -1.4, -4.8)),
        ("bernholt2020 ECRB proximal point", "EL", (0.1, 5.5, -3.7)),
        ("the lateral epicondyle (EL) itself", "EL", (0.0, 0.0, 0.0)),
    ],
    "flexor_carpi_radialis": [
        ("frangiamore2018 common flexor centre", "EM", (-1.5, 4.4, 2.6)),
        ("the medial epicondyle (EM) itself", "EM", (0.0, 0.0, 0.0)),
    ],
    "flexor_carpi_ulnaris": [
        ("frangiamore2018 common flexor centre", "EM", (-1.5, 4.4, 2.6)),
        ("the medial epicondyle (EM) itself", "EM", (0.0, 0.0, 0.0)),
    ],
    "pronator_teres": [
        ("frangiamore2018 PT humeral centre (the model's)", "EM", (9.4, 2.4, 7.4)),
    ],
}


def ettema():
    """Ettema's elbow levers (mm), {abbreviation: {arm: [at 60, 85, 110]}}."""
    rows = csv.DictReader(
        open(ROOT / "reference/measurements/a_ettema1998_table2_elbow_forearm_moment_arms.csv")
    )
    table = {}
    for row in rows:
        if row["motion"] != "elbow flexion-extension":
            continue
        flexion = 180.0 - float(row["joint_angle_orig"])
        table.setdefault(row["abbreviation"], {}).setdefault(row["specimen"], {})[flexion] = (
            float(row["moment_arm_m"]) * 1e3
        )
    return {
        name: {arm: [values.get(f) for f in FLEXIONS] for arm, values in arms.items()}
        for name, arms in table.items()
    }


def fit(levers):
    """Least-squares h, a (mm) of h sin + a cos through `levers` at FLEXIONS."""
    pairs = [(f, v) for f, v in zip(FLEXIONS, levers) if v is not None]
    if len(pairs) < 2:
        return None
    design = np.array([[math.sin(math.radians(f)), math.cos(math.radians(f))] for f, _ in pairs])
    values = np.array([v for _, v in pairs])
    (h, a), *_ = np.linalg.lstsq(design, values, rcond=None)
    residual = np.max(np.abs(design @ np.array([h, a]) - values))
    return h, a, residual


def rotation(axis, angle):
    axis = axis / np.linalg.norm(axis)
    k = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]])
    return np.eye(3) + math.sin(angle) * k + (1 - math.cos(angle)) * k @ k


def main():
    arm = json.loads(ARM.read_text())
    marks = json.loads(
        (ROOT / "models/imaging/multis-invitro/shape/stage3/atlas_map.json").read_text()
    )["bones"]["humerus"]["landmarks_world_mm"]
    el, em, gh = (np.array(marks[k]["atlas"]) for k in ("EL", "EM", "GH"))
    superior = gh - (el + em) / 2
    superior /= np.linalg.norm(superior)
    across = el - em
    lateral = across - superior * across.dot(superior)
    lateral /= np.linalg.norm(lateral)
    anterior = np.cross(superior, lateral)

    ulna = next(b for b in arm["bodies"] if b["name"] == "ulna")
    centre = np.array(ulna["joint_centre"]) * 1e3
    joint = ulna["joints"][0]
    axis = np.array(joint["axis"])
    reference = joint["reference_angle"]
    forearm_bodies = {"ulna", "radius", "hand", "proximal_row", "pisiform"}

    def frame(p, origin):
        d = p - origin
        return d.dot(superior), d.dot(anterior), d.dot(lateral)

    # In-plane coordinates about the axis: proximal along the humerus's
    # superior direction and anterior, each made square to the axis.
    sup_p = superior - axis * superior.dot(axis)
    sup_p /= np.linalg.norm(sup_p)
    ant_p = np.cross(axis, sup_p)
    if ant_p.dot(anterior) < 0:
        ant_p = -ant_p
    def foot_of(point):
        return centre + axis * (point - centre).dot(axis)

    foot = foot_of(el)
    print(
        "Model axis from EL in R44a's frame (proximal, anterior, lateral; mm): "
        "%.1f, %.1f, %.1f (closest point of the axis to EL)" % frame(foot, el)
    )
    print()

    table = ettema()
    muscles = {m["name"]: m for m in arm["muscles"]}
    print("Ettema's strings fitted as h sin + a cos (mm; h proximal, a anterior of the axis):")
    for name, abbreviations, epicondyle in MUSCLES:
        for abbreviation in abbreviations:
            for specimen, levers in sorted(table.get(abbreviation, {}).items()):
                result = fit(levers)
                text = " ".join("%.1f" % v if v is not None else "-" for v in levers)
                if result:
                    print(
                        "  %-5s arm %s: %s  ->  h %+.1f, a %+.1f (worst residual %.1f)"
                        % (abbreviation, specimen, text, *result)
                    )
    print()
    print("The model's lines (forearm mid-prone in the atlas pose):")
    for name, abbreviations, epicondyle in MUSCLES:
        muscle = muscles[name]
        points = muscle["points"]
        origin = np.array(points[0]["at"]) * 1e3
        first = next(p for p in points[1:] if p["body"] in forearm_bodies)
        distal = np.array(first["at"]) * 1e3
        base = el if epicondyle == "EL" else em
        p, a, l = frame(origin, base)
        r = origin - centre
        h_axis, a_axis = r.dot(sup_p), r.dot(ant_p)

        def string_levers(start, pivot=None):
            pivot = centre if pivot is None else pivot

            def length(flexion):
                turn = rotation(axis, math.radians(flexion) - reference)
                return np.linalg.norm(start - (pivot + turn @ (distal - pivot)))

            step = 0.01
            return [
                -(length(f + step) - length(f - step)) / math.radians(2 * step) for f in FLEXIONS
            ]

        levers = string_levers(origin)
        result = fit(levers)
        print(
            "  %s: origin %s + %.1f proximal, %.1f anterior, %.1f lateral; from the axis "
            "h %+.1f, a %+.1f; first forearm point on the %s; string levers at 60/85/110: %s; "
            "fit h %+.1f, a %+.1f"
            % (
                name,
                epicondyle,
                p,
                a,
                l,
                h_axis,
                a_axis,
                first["body"],
                " ".join("%+.1f" % v for v in levers),
                result[0],
                result[1],
            )
        )
        for label, epicondyle_name, (prox, ant, lat) in CANDIDATES.get(name, []):
            base = el if epicondyle_name == "EL" else em
            start = base + superior * prox + anterior * ant + lateral * lat
            r = start - centre
            print(
                "      from %s: h %+.1f, a %+.1f; string levers %s"
                % (
                    label,
                    r.dot(sup_p),
                    r.dot(ant_p),
                    " ".join("%+.1f" % v for v in string_levers(start)),
                )
            )
        # Sensitivity to the axis (derived): the axis moved, square to
        # itself, so that it leaves the bone where gan2024 measured it
        # (15 fresh-frozen elbows, 8 M 7 F, CT): laterally EL + 9.2 distal,
        # 11.4 anterior; medially EM + 12.1 distal, 14.1 anterior.
        if epicondyle == "EL":
            base, distal_mm, anterior_mm = el, 9.2, 11.4
        else:
            base, distal_mm, anterior_mm = em, 12.1, 14.1
        r_base = base - foot_of(base)
        now_distal, now_anterior = r_base.dot(sup_p), -r_base.dot(ant_p)
        shift = -sup_p * (distal_mm - now_distal) + ant_p * (anterior_mm - now_anterior)
        starts = [("the model's origin", origin)] + [
            (label, (el if e == "EL" else em) + superior * p_ + anterior * a_ + lateral * l_)
            for label, e, (p_, a_, l_) in CANDIDATES.get(name, [])
        ]
        print(
            "      axis moved %.1f mm distal, %.1f anterior (to gan2024's exit from %s):"
            % (distal_mm - now_distal, anterior_mm - now_anterior, epicondyle)
        )
        for label, start in starts:
            print(
                "        from %s: %s"
                % (label, " ".join("%+.1f" % v for v in string_levers(start, centre + shift)))
            )
    print()
    print("Ettema's three arms' range at 60/85/110 (mm):")
    for name, abbreviations, _ in MUSCLES:
        ranges = []
        for k in range(3):
            values = [
                levers[k]
                for abbreviation in abbreviations
                for levers in table.get(abbreviation, {}).values()
                if levers[k] is not None
            ]
            ranges.append("%.1f to %.1f" % (min(values), max(values)))
        print("  %s (%s): %s" % (name, "+".join(abbreviations), "; ".join(ranges)))


if __name__ == "__main__":
    main()
