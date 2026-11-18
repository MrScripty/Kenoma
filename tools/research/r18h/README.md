# Research round R18h: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r18h-elbow-followups.md` marks
"computed here" comes from one of the scripts below. Each prints its computed values beside the
values the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs. They use `arith.py` (and `r14m_lib.py`, `atlas_obj.py`) from
`tools/research/r14/`, shared rather than copied, and `r18h_lib.py` here (vectors, the model's
profile evaluation). Conventions as in `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r18h/r18h_passive_triceps.py   # under 1 s
    python3 -I tools/research/r18h/r18h_trochlea_profile.py  # about 1 s (reads the atlas humerus)
    python3 -I tools/research/r18h/r18h_pb_lever.py          # under 1 s
    python3 -I tools/research/r18h/r18h_arithmetic.py        # under 1 s

**Inputs.**

- Committed model files: `models/arm/arm.json` (muscles, landmarks, elbow hinge) and
  `models/arm/elbow-seated.json` (trochlea profile, notch, capitellum, ligaments, seating).
- Committed BodyParts3D release 4.0 humerus `FJ3368.obj` (CC BY 4.0), read through
  `r14m_lib.atlas_obj` in the builder's world frame.
- Printed numbers from papers, typed into the scripts beside their source ids and read depths.
  Only numbers are taken from closed and NC-ND texts (`solitro2021`, `yang2024`, `eckstein1993`,
  `verbruggen2007`, abstracts). Nothing is downloaded.

**Expected output.**

- `r18h_passive_triceps.py`: `19 of 19 values match the report`.
- `r18h_trochlea_profile.py`: `34 of 34 values match the report`.
- `r18h_pb_lever.py`: `37 of 37 values match the report`.
- `r18h_arithmetic.py`: `9 of 9 values match the report`.

**What the scripts are.**

- `r18h_passive_triceps.py` re-implements the line-muscle path (cylinder and sphere wraps of
  `crates/biomech/src/wrap.rs`), rigid tendons, constant-thickness pennation and the passive
  curve of `crates/biomech/src/muscle/curves.rs` for the triceps heads and anconeus on the arm
  definition's elbow hinge. It is not the real-elbow lab (five loose freedoms, its own fitted
  axis): it gives 30.6 N for the medial head at 139° where P20's lab gives 33.5 N.
- `r18h_trochlea_profile.py` evaluates the fitted trochlea profile at its ends, bins the atlas
  humerus beyond them, and computes a curvature-continuous continuation.
- `r18h_pb_lever.py` turns the seated ulna to 90° about the fitted flexion axis and computes each
  medial band's lever about a valgus axis parallel to the humerus, the notch's yaw clearance and
  the Solitro rig's derived series compliance and flexion restraint.
