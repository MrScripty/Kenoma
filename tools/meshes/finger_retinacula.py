#!/usr/bin/env python3
"""Lays the oblique and transverse retinacular ligaments on the four fingers, for the dissection view.

Reads models/arm/ligaments/retinacula-spec.toml (what was measured of each), the atlas's bones and the pulleys, sheaths,
flexors and hoods drawn on them, and writes models/arm/ligaments/finger-retinacula.json: the surface of each, in the
atlas's frame (mm).

    .tools/seg-env/bin/python3 -I tools/meshes/finger_retinacula.py models/arm/ligaments/finger-retinacula.json

`--check` compares with the committed file instead of writing it. Needs numpy, scipy and scikit-image.

Both lie on a string pulled tight round the finger (`extensor_hoods.Back`): the oblique one on bones, joint ligaments and
flexor sheath, the transverse one on all that and the lateral bands as well.
"""
import importlib.util
import json
import os
import sys
import tomllib

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "../..")
SPEC = "models/arm/ligaments/retinacula-spec.toml"


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


hoods = load("extensor_hoods")
hand, lay = hoods.hand, hoods.lay


def ridge(back, bone, s, side):
    """The turn of the edge between a bone's side and its palm side."""
    cut = back.digit.cut(bone, s, 0.8)
    y, z = cut[:, 0] * side, cut[:, 1]
    k = np.argmax(y + z)
    return np.arctan2(side * y[k], np.interp(s, back.s, back.z) - z[k])


def main():
    out, = [a for a in sys.argv[1:] if not a.startswith("--")]
    with open(os.path.join(ROOT, SPEC), "rb") as fh:
        spec = tomllib.load(fh)
    atlas = hand.Atlas()
    digits = hand.digits_of(atlas)
    read = lambda file: {b["id"]: np.array(b["points_mm"]) for b in lay.base.read_json(ROOT, f"models/arm/ligaments/{file}.json")["bodies"]}
    ligaments, hood = read("hand-ligaments"), read("extensor-hoods")
    bodies = []

    def add(key, name, solid, said):
        bodies.append({"id": key, "name": name, "kind": "ligament", "bones": ["hand", "hand"], "seated": False, "provenance": said, **lay.write(*solid), "along": []})

    def told(of_, kind, source, note):
        return {"of": of_, "kind": kind, "source": source, "note": note[0].upper() + note[1:] + ("" if note.endswith(".") else ".")}

    oblique, across = spec["oblique"], spec["transverse"]
    for i, name in enumerate(hoods.FINGERS):
        digit, called = digits[name], hand.called(name)
        under = [p for key, p in ligaments.items() if key.split("_")[-1] == name or key.split("_")[-2] == name]
        back = hoods.Back(digit, under)
        bands = digit.flat(hood[f"lateral_bands_{name}"])

        def edge(back, s, side):
            """The turn of a lateral band's edge towards the palm."""
            near = bands[(np.abs(bands[:, 0] - s) < 1.2) & (bands[:, 1] * side > 0)]
            turn = back.read(near)[0]
            return side * np.abs(turn).max()

        first = digit.span(1)
        start = first[0] + oblique["from"] * (first[1] - first[0])
        stop = back.middle + oblique["past_joint"]
        laid = []
        for side, whose in ((1.0, "thumb's side"), (-1.0, "little finger's side")):
            rows = np.linspace(start, stop, 40)
            ends = [ridge(back, digit.flat_bones[1], start, side), edge(back, stop, side)]
            round_ = [float(back.table(back.gone, s, back.column(turn))) for s, turn in zip((start, stop), ends)]
            t = (rows - start) / (stop - start)
            middle = (1 - t) * round_[0] + t * round_[1]
            # Square to its course a band is narrower than across the finger.
            slant = (round_[1] - round_[0]) / (stop - start)
            half = 0.5 * ((1 - t) * oblique["breadth"][i] + t * oblique["breadth_end"][i]) * np.hypot(1.0, slant)
            solid = hoods.sheet(back, rows, middle - half, middle + half, np.full(len(rows), oblique["thickness"]), 6)
            laid.append(solid[0])
            at = np.interp(back.middle, rows, middle)
            print(f"{name}, {whose}: from {start - back.middle:+.1f} to {stop - back.middle:+.1f} mm about the middle joint, {np.hypot(stop - start, round_[1] - round_[0]):.1f} long; "
                  f"from {np.degrees(ends[0]):+.0f} to {np.degrees(ends[1]):+.0f} degrees round from the back, at the joint {np.degrees(back.turn(back.middle, at)):+.0f}")
            add(f"oblique_retinacular_{'radial' if side > 0 else 'ulnar'}_{name}", f"{called}: oblique retinacular ligament, {whose}", solid,
                [told("place", "measured", oblique["source"], oblique["note"]), told("course and end", "measured", oblique["course_source"], oblique["course_note"]),
                 told("breadth", "measured", oblique["size_source"], oblique["size_note"]), told("shape", "judged", "", oblique["chosen"])])

        whole = hoods.Back(digit, under + laid + [hood[f"lateral_bands_{name}"]])
        rows = np.linspace(back.middle - 0.5 * across["breadth"][i], back.middle + 0.5 * across["breadth"][i], 12)
        ends = {side: np.array([edge(whole, s, side) for s in rows]).mean() for side in (1.0, -1.0)}
        # The string's turns run from the back; this goes round the palm from one side to the other.
        t = np.linspace(0.0, 1.0, 61)
        turn = ends[1.0] + t * (2 * np.pi + ends[-1.0] - ends[1.0])
        turn = np.where(turn > np.pi, turn - 2 * np.pi, turn)
        s, turn = np.broadcast_arrays(rows[:, None], turn[None])
        round_ = whole.table(whole.gone, s, whole.column(turn))
        step = np.abs(np.diff(round_[:, :5], axis=1)).mean()
        more = max(1, round(across["overlap"] / step))  # so many columns further on over each band
        first_, last_ = (np.stack([round_[:, k] + sign * step * m for m in order], axis=1) for k, sign, order in ((0, -1, range(more, 0, -1)), (-1, 1, range(1, more + 1))))
        round_ = np.concatenate([first_, round_, last_], axis=1)
        s = np.broadcast_to(rows[:, None], round_.shape)
        thick = np.full(round_.shape, across["thickness"])
        thick[:, [0, -1]] *= 0.5
        thick[[0, -1]] *= 0.5
        solid = lay.thicken(whole.place(s, round_, hoods.CLEAR + 0.5 * across["thickness"]), thick)
        print(f"{name}: the transverse one goes round the palm side from {np.degrees(ends[1.0]):+.0f} to {np.degrees(ends[-1.0]):+.0f} degrees")
        add(f"transverse_retinacular_{name}", f"{called}: transverse retinacular ligament", solid,
            [told("place and breadth", "measured", across["source"], across["note"]), told("shape", "judged", "", across["chosen"])])

    text = json.dumps({"generated_by": "tools/meshes/finger_retinacula.py", "spec": SPEC, "frame": "the atlas's, mm: x to the subject's left, y back, z up", "bodies": bodies},
                      ensure_ascii=False, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        with open(out, encoding="utf-8") as fh:
            if fh.read() != text:
                raise SystemExit(f"{out} differs from what the inputs give")
        print("finger retinacula: the committed file is what the inputs give")
    else:
        with open(out, "w", encoding="utf-8") as fh:
            fh.write(text)


if __name__ == "__main__":
    main()
