# Research round R20a: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r20a-flexor-moment-arms-extension.md`
marks "computed here" comes from one of the scripts below. Each prints its computed values beside
the values the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs. They use `arith.py` and `atlas_obj.py` from `tools/research/r14/`, shared
rather than copied. Conventions as in `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r20a/r20a_moment_arms.py   # under 1 minute
    python3 -I tools/research/r20a/r20a_atlas_slices.py  # a few seconds

**Inputs.**

- Committed model file `models/arm/arm.json`, sha256
  `a6ab6d25c5f2a30884188a43c3bd10a9b454176515fd7051fcf4681f321d95cd` (checked by `r20a_lib.py`;
  the scripts stop if it differs). `models/arm/build-report.md` (sha256 `649163690ef7c403…`) is
  read only by eye: its printed moment-arm and strength values are typed into section 1 of
  `r20a_moment_arms.py` as the reproduction check.
- Committed BodyParts3D release 4.0 surfaces (CC BY 4.0) FJ1486, FJ1478, FJ1487, FJ1474, FJ3368,
  read through `tools/research/r14/atlas_obj.py`, which checks each file's sha256 against
  `models/atlas/bodyparts3d/manifest.json`.
- Printed numbers from papers, typed into the script beside their source ids and read depths:
  `murray1995` Fig. 4 (read off the authors' hosted copy rendered at 300 dpi, axes located from
  the tick marks; ±1 mm), `murray2000` Table 2 (registered CSV), `snoeck2021` (registered CSV),
  `freylaw2012` Table 4 (registered CSV). Only numbers are taken from these closed texts. Nothing
  is downloaded by the scripts.

**Expected output.**

- `r20a_moment_arms.py`: `292 of 292 values match the report`.
- `r20a_atlas_slices.py`: `17 of 17 values match the report`.

**What the scripts are.**

- `r20a_lib.py` re-implements, with the standard library, what a line muscle is in the model:
  the kinematic chain of `crates/biomech_arm/src/lib.rs` (each body turned about its joint axes
  by the coordinate less its reference angle); the obstacles of `crates/biomech/src/wrap.rs`
  (sphere; cylinder and spool with `sense`, `least_turn`, `ends`, `held`; several obstacles on
  one span by the alternating sweeps of `wrap_sequence`); the moment arm as minus the derivative
  of the path length; the scaling of `crates/biomech_arm/src/scaling.rs`; and the muscle's
  isometric balance of `MuscleUnit::equilibrium` (De Groote 2016 curves of
  `crates/biomech/src/muscle/curves.rs`, tendon stretching). It reproduces the builder's
  elbow moment-arm tables and the Frey-Law strength row (29.6, 46.8, 66.3, 68.2, 59.1 N·m) to the
  printed digit, so a via point or a wrap radius can be moved and its effect read without a
  cargo build.
- `r20a_moment_arms.py`: the five elbow flexors' moment arms against elbow angle (forearm
  neutral, and in `freylaw2012`'s posture), with and without their elbow cylinders; against
  `murray1995`'s two arms and `murray2000`'s ten; the flexion moment muscle by muscle at 15° and
  40°; the strength each proposed path change gives.
- `r20a_atlas_slices.py`: where the atlas surfaces put each flexor, and the humerus, across the
  elbow axis's level, to show what the elbow cylinders' radii follow.
