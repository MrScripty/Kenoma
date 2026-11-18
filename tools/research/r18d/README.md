# Research round R18d: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r18d-wrist-druj.md` marks "computed here"
comes from one of the two scripts below. Each prints its computed values beside the values the report
printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything differs. Both use
`arith.py` from `tools/research/r14/`. The conventions are those of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r18d/r18d_arithmetic.py        # well under 1 s
    python3 -I tools/research/r18d/r18d_wrist_moment_arms.py # well under 1 s

**Inputs.**

- `r18d_arithmetic.py`: no data files. Every input is a number printed in a paper, written in the
  script next to its source id and read depth. Only numbers are taken from closed, NC and NC-ND texts.
- `r18d_wrist_moment_arms.py`:
  - `models/arm/arm.json` (committed), sha256
    `ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5`. If the model changes, the script
    stops and says so; rerun and update the printed values.
  - `reference/_staging/opensim/wrist-gonzalez1997/a_geometry_wrist_flexion_sweep.csv` (git-ignored
    output of the R2 oracle pipeline, `tools/oracles/README.md`; the OpenSim wrist model's licence is
    unclear, so it is not committed and only numbers are reported), sha256
    `f94b4e169a68f66faf97724902f91138eb0471598adcbbcec6b0171b2ca4fe4d`.
  - The wrap rule is a re-implementation of `around_circle` in `crates/biomech/src/wrap.rs` (fixed
    sense, `least_turn`), with the geodesic length on the unrolled cylinder.

**Expected output.**

- `r18d_arithmetic.py`: `49 of 49 values match the report`.
- `r18d_wrist_moment_arms.py`: `22 of 22 values match the report`.

**Limits.** The moment-arm script covers only muscles whose last point before the hand is on the
radius; ECU and FCU cross from the ulna and depend on the forearm pose, which it does not rebuild. It
does not reproduce the strength test: the 11.5 N·m peak it scales is taken from the test's comment in
`crates/biomech_arm/tests/atlas_forearm.rs`, and the derived 7.3–7.9 N·m assumes unchanged forces.
