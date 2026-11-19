# Research round R19d: reproducible "computed here" results (curl capacity, evoked twitch)

Every number that `docs/plans/accurate-arm-baseline/reports/r19d-curl-capacity-twitch.md` marks
"computed here" or **derived** comes from one of two scripts. Each prints its computed values beside
the report's (`ok` or `MISMATCH`), ends with a count and exits with status 1 if anything differs.
Both use `arith.py` from `tools/research/r14/`, shared rather than copied, and follow the conventions
of `tools/research/r14/README.md`.

**How to run.** From the repository root, with the system Python and the standard library only:

    python3 -I tools/research/r19d/r19d_curl.py     # about 4 s (bisections over the move)
    python3 -I tools/research/r19d/r19d_twitch.py   # well under 1 s

## `r19d_curl.py`: what the weight-curl lab's default move needs

**Inputs.**

- `models/arm/arm.json`, committed builder output, read directly (sha256 at the time of writing
  `a6ab6d25c5f2a30884188a43c3bd10a9b454176515fd7051fcf4681f321d95cd`; the script warns, and its
  numbers may move, if the arm has been rebuilt). Used: the elbow joint's centre, axis and reference
  angle; the masses, centres of mass and inertias of the ulna, radius and hand bodies; the `grip`
  landmark, where the lab hangs the weight; gravity.
- The lab's move, from `crates/biomech_labs/src/labs/arm/weight_curl.rs`: minimum jerk from 20 to
  110 degrees in 1.0 s, elbow damping 0.2 N·m·s/rad, every other joint held at the atlas pose.
- `freylaw2012` Table 4 (men's elbow flexion peak torque by angle and velocity; read in full from
  the PMC author manuscript, numbers only), typed into the script.
- The model's isometric elbow flexion scaled to `freylaw2012`'s men, from
  `models/arm/build-report.md`, and the model's own size rule (torque × 81.5/65 × 1.801/1.72 =
  1.313, `book/src/muscle/whole-arm-1d.md`).

**What it does.** The torque the elbow muscles must supply along the target path is the moment of
inertia about the elbow axis times the angular acceleration, plus gravity's moment, plus the joint
damping. The distal bodies and the weight turn about the elbow axis through the elbow centre from
the atlas pose. Passive muscle forces are left out: they are inside the model's own capacity, and
in the measured men's. Measured capacity in a state (angle, speed) is a bilinear interpolation of
`freylaw2012`'s men's table, divided by 1.313 for the atlas man's size **(judgement: the model's own
size rule, applied to the men)**.

**Expected output.** `63 of 63 values match the report`.

**Key lines.**

- Distal mass 1.449 kg; inertia about the elbow axis 0.0565 kg·m² (0.821 with 9 kg at the grip,
  0.291 m from the axis).
- 9 kg: 21.9 N·m needed at 0.20 s (25.2°, 69°/s), where the lab stops 0.2 N·m short, so the model
  holds about 21.7 N·m there. `freylaw2012`'s men, at the atlas man's size, hold 31.6 N·m in that
  state: the model is at 0.69 of them. The largest need, 26.9 N·m, comes at 0.45 s (56°, 165°/s),
  where the men hold 26.4 N·m at the atlas man's size.
- The heaviest weight `freylaw2012`'s mean man, scaled to the atlas man, could move in the default
  move: 8.8 kg (6.3 kg for a man 1 SD weaker in every cell, 11.2 kg 1 SD stronger; 11.8 kg for the
  men at their own size). It binds at 61°, 168°/s, not near the start.

## `r19d_twitch.py`: the evoked twitch

**Inputs.** Numbers printed in `arney2025` (full, CC BY), `kohn2018` (full, CC BY), `zoughaib2026`
(full, CC BY), `murray2000` (registered) and the model's peak forces after tissue round 14
(`execution-ledger.md`). `todd2003` is cited for its method only.

**Expected output.** `20 of 20 values match the report`.

**Key lines.**

- The test's 0.228 is the young men's doublet (15.1 N·m) over the MVIC of all 31 men, young and old
  (66.1 N·m). The young men's own MVIC is not printed. Assuming the older/young ratio is the same for
  both sexes, it is 75.3 N·m **(derived)**, and the share is 0.201. With older men at 0.7 of young
  men the share is 0.191; at 1.0 it is 0.228.
- `kohn2018` (same electrode placement over the biceps belly, supinated, 11 men): single twitch
  0.103 of MVC at rest and 0.163 potentiated (× 1.58).
