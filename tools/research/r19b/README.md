# Research round R19b: reproducible "computed here" results (grip force control)

Every number that `docs/plans/accurate-arm-baseline/reports/r19b-grip-force-control.md` marks
"computed here" or **derived** comes from `r19b_arithmetic.py`. It prints each computed value beside
the value the report printed (`ok` or `MISMATCH`), ends with a count and exits with status 1 if
anything differs. It uses `arith.py` from `tools/research/r14/`, shared rather than copied, and follows
the conventions of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r19b/r19b_arithmetic.py   # well under 1 s

**Inputs.** No data files and nothing downloaded. Every input is a number printed in a paper,
written in the script beside its source id and read depth, or a model value from
`crates/biomech_arm/src/grasp.rs` (friction 0.29, contact stiffness 200 N/mm),
`crates/biomech_arm/tests/atlas_lift.rs` (the curl: 20 to 110 degrees, minimum jerk, 1.0 s) and
`reports/grasp-round2-default.md` (planned squeeze 34.1 N). One input is an assumption, marked in the
script: the elbow-axis-to-grip distance of 0.33 m used only to size the curl's inertial load. From
closed texts and from author manuscripts without a reuse licence (`buchholz1988`, `seo2009b`,
`seo2008b`, `welcome2004`, `dong2013`, `bobjer1993`) only numbers are taken.

**Expected output.** `42 of 42 values match the report`.

**Key lines.**

- The model's squeeze for 2 kg at μ 0.29 is 33.8 N, a safety factor of 1.00. A relative safety
  margin of 20 to 50 % of the grip force (`hiramatsu2015`) is a safety factor of 1.25 to 2.0; the
  composite 0.40 gives 1.67, so 42.3 to 67.6 N (56.4 N central) at μ 0.29, or 27.2 to 43.6 N
  (36.3 N) at μ 0.45.
- Hiramatsu 2015's 200 g lifts: GF/LF 1.37 (rayon) and 0.70 (sandpaper), safety factors 1.94 and
  1.84, relative margins 0.48 and 0.46.
- The test curl's inertial loads at the hand reach about 0.3 g (tangential 0.31 g, centripetal
  0.29 g at an assumed 0.33 m).
- Hand-handle contact stiffness from Dong 2013, palm and fingers in series: 27.4 N/mm, a seventh of
  the model's 200 N/mm.
