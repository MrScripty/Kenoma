#!/usr/bin/env python3
"""Own-mesh stage 4a: commit the variant's re-fitted contact and membrane files beside the mean bones.

    python3 -I tools/research/ownmesh4/collect_fits.py [--check]          (from the worktree root)

The joint rounds' scripts, run with `KENOMA_BONES=models/arm/variants/mean-bones/fit-inputs/world`
(`variant_bones.py`), write their outputs into the variant's own build directory
(`models/arm/variants/mean-bones/`, not committed), which the next variant build overwrites. This copies them to
`models/imaging/multis-invitro/shape/stage3/fits/` (committed), each stamped with the variant's seat it was fitted on
(`variant_seat`: `elbow-seated.json`'s `seating.ulna` and `radius_slide`). The arm builder then writes the re-fitted
file into the variant in place of the one carried from the atlas, and stops if the seat has changed since
(`crates/arm_builder/src/mean_bones.rs`, `check_fitted_seat`). `--check` compares instead of writing.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
VARIANT = os.path.join(ROOT, "models", "arm", "variants", "mean-bones")
FITS = os.path.join(ROOT, "models", "imaging", "multis-invitro", "shape", "stage3", "fits")
FILES = {
    "elbow-druj.json": "tools/research/jr17/druj_contact.py --write",
    "elbow-olecranon.json": "tools/research/jr17/olecranon_contact.py --write",
    "elbow-forearm-paths.json": "tools/research/jr10/forearm_paths.py --write, then tools/research/jr11/"
                                "forearm_restraints.py --write",
}


def main():
    with open(os.path.join(VARIANT, "elbow-seated.json")) as fh:
        seat = json.load(fh)["seating"]
    stamp = {"ulna": {"rotation": seat["ulna"]["rotation"], "translation": seat["ulna"]["translation"]},
             "radius_slide": seat["radius_slide"],
             "note": "Own-mesh stage 4a: fitted on the variant mean-bones with this seat of the elbow "
                     "(models/arm/variants/mean-bones/elbow-seated.json); the arm builder uses this file only on it."}
    os.makedirs(FITS, exist_ok=True)
    differ = []
    for name, how in FILES.items():
        with open(os.path.join(VARIANT, name)) as fh:
            value = json.load(fh)
        if "Own-mesh stage 4a: re-fitted" not in value.get("note", ""):
            value["note"] = (value.get("note", "") + f" Own-mesh stage 4a: re-fitted on the variant mean-bones' bones "
                             f"and seat by the same rule ({how}, with KENOMA_BONES="
                             "models/arm/variants/mean-bones/fit-inputs/world; tools/research/ownmesh4/README.md).")
        value["variant_seat"] = stamp
        text = json.dumps(value, indent=1) + "\n"
        target = os.path.join(FITS, name)
        if "--check" in sys.argv:
            # by value: the builder writes the variant's copy with its keys sorted
            with open(target) as fh:
                if json.load(fh) != value:
                    differ.append(name)
            continue
        with open(target, "w") as fh:
            fh.write(text)
        print("wrote", os.path.relpath(target, ROOT))
    if differ:
        raise SystemExit("differ: " + ", ".join(differ))


if __name__ == "__main__":
    main()
