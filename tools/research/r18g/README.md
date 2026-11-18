# Research round R18g: reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r18g-tendon-sheaths.md` marks
"computed here" or *derived* comes from one of the two scripts below. Each prints its computed
values beside the values the report printed (`ok` or `MISMATCH`), ends with a count and exits with
status 1 if anything differs. Both use `arith.py` from `tools/research/r14/`, shared rather than
copied. The conventions are those of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r18g/r18g_arithmetic.py   # well under 1 s
    python3 -I tools/research/r18g/r18g_model_turns.py  # well under 1 s

**Inputs.**

- `r18g_arithmetic.py`: no data files. Every input is a number printed in a paper, written in the
  script next to its source id and read depth, or an assumption marked `ASSUMED` (the report states
  each one). Only numbers are taken from closed, NC and NC-ND texts (`moriya2010`, `lamplot2020`,
  `filius2017`, the abstracts).
- `r18g_model_turns.py`: the committed `models/arm/arm.json`, sha256
  `ed1c0f78b694fa52966937dc4eec25a4eb245e8ea39b0fe966991760e128fef5` (checked by the script; it stops
  with status 1 if the model has changed, since the turn angles then move with it).

**Expected output.**

- `r18g_arithmetic.py`: `48 of 48 values match the report`.
- `r18g_model_turns.py`: one line per muscle with a holding point, then `14 of 14 values match the report`.

**Key lines.**

- Friction coefficient from the Mayo rig: with a dead weight `F1` and arc `θ`, the mean gliding
  resistance is `F1 sinh(μθ)`, so `μ = asinh(MGR/F1)/θ` (our derivation from the capstan relation;
  not a quotation). With `F1 = 4.9 N` and `θ = 50°`, human FDP in A2 gives 0.044–0.061.
- SSCT as an interface: Filius 2017's intact force and stiffness over an assumed 199–393 mm² of
  tendon surface give 2.0–3.9 kPa mean shear and `k_t` 3.5 × 10⁵ – 1.1 × 10⁶ Pa/m.
- Tension change over a wrap: `e^(μθ) − 1`, 1.2–19.6 % for μ 0.016–0.12 over 42.9–85.6°.
- Turn angles at the model's holding points: the reference pose only, and without the wrapping
  surfaces' own turn, so they are lower bounds on a sheath's arc.
