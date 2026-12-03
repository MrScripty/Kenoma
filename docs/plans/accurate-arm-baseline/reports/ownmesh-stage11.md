# Own-mesh stage 11: the biceps's and the long triceps's measured scapular origins by default; the moving-girdle Ackland comparison made a diagnostic

Written on 2026-12-02 and 2026-12-03 by the own-mesh lane, on branch `worktree-agent-a5d6f81bb98a728bd`, fast-forwarded to `feature/accurate-arm-baseline` at `5a612ca8` (tissue round T23 merged). Merged with `75b7220c` (T23's PR #46, R55a, SOLVE1, `predict-carry` a default solver item) before the curl, and with `a630a095` (PR #47, no content change) on 2026-12-03.

**Build and timing.**
- Own `target/`, `measure` profile; `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads. The workspace without `biomech/parallel`, as own-mesh stages 8 to 10 ran it, so the counts compare with theirs; the curl with `biomech/parallel` and `RAYON_NUM_THREADS=8`, as tissue round T23 ran it.
- One build, test or run at a time (shared-machine rules of 2026-12-01). The curl ran under its own binary name (`target/measure/om11_elbow_record`) and was waited on by its recorded PID. Power 45 W under contention (load 9 to 20 on 24 threads), so no wall times are compared.
- No helper, no sub-agent, no nested worktree.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here on measured values.
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter, lab or window pins; not compared with any measurement.

**Words.**
- **`arm_origins`**: the stage of `[shoulder_sites]` that puts the scapular origins of the biceps's two heads and the triceps's long head at the Delft deposit's centroids (`veeger2024-4tu`), in the ISB scapula frame (own-mesh stages 7 and 8).
- **Fixed / moving girdle**: the model with the shoulder blade and collar bone fixed to the trunk, and moved by the model's rhythm.
- **Fault pass**: a measured check that passes only because of a modelling fault; it does not count (owner, 2026-11-29).

## Summary

1. **`arm_origins` is on by default** (`spec.toml`): the biceps's two heads and the long head of triceps arise at the Delft deposit's centroids on the scapula (`veeger2024-4tu`; biceps 3 men and no women, triceps long 5 men and 2 women). `arm.json`, `tissue.json`, `tissue-volume.json` and their reports rebuilt by the builder; the tissue files change only in the three bodies' origin-trimming lengths, and the bodies' fitted fibre paths follow the new lines.
2. **No measured verdict changed** (whole workspace on the flip, by name). The biceps short head's origin stays outside its band (z +4.5, was +5.6). Measured readings moved inside their verdicts: Holzbaur's men's adduction 1.05 → 1.08 (fixed), 1.08 → 1.12 (glenohumeral); pooled 1.10 → 1.12; Frey-Law bending at 90° +0.82 → +0.54 SD.
3. **OM8's re-pins re-read and applied** (14 model-own tests, each with its earlier value in a comment), with the chapters' quotes. The main move: the long head of biceps's fibres at the side are shorter (0.912 of optimal at 90°, was 0.970) because its tendon is set at the measured operating length with the shoulder raised 85°; the elbow bends 5 % less hard (67.1 against 70.6 N·m at the men's size). **OM8 misread the weight curl**: the worked example runs to its end; the 0.02 s stop is the deliberately too-fast 8.5 kg move (now 7.1 N·m short, was 8.1). No new weight was needed.
4. **The moving-girdle Ackland aggregate is an ignored diagnostic** (it reads the lever about the humerus-to-trunk coordinate; Ackland's levers are glenohumeral with the lines fixed to the scapula). The reason is in its ignore message and in register finding `ackland-moving-girdle-comparison-not-like-for-like`. The fixed-girdle aggregate and the 34 per-comparison tests are unchanged.
5. **The default curl is not re-recorded.** The first CPU run seemed to stall at t = 0.705 s; the owner put the machine to sleep overnight, so it had only paused (no solver fault; the coordinator's message of 2026-12-03). The re-run passed that step and went on, reading the same values step for step as the first run, but was stopped by its PID at t = 0.805 s (162 steps) so that the round could be committed before the machine went offline. **`elbow-curl.kenrun` is still T23's recording, of the model before this flip and of the old solver default**; the re-record waits on a later run (section 1.4).
6. **Workspace:** before 1,608 / 83 / 158; on the flip before the re-pins 1,594 / 96 / 159; **after 1,608 / 82 / 159**, the one difference from before being the moving-girdle Ackland test, fail → ignored.
7. **Owner question:** none that is a genuine trade-off.

## 1. `arm_origins` into the default (task 1)

### 1.1 The flip

- `spec.toml` `[shoulder_sites] on = ["shaft", "head", "capsule", "origins", "arm_origins", "trunk_origins"]`, with a dated comment. A measured input replacing an atlas guess, so it goes in by the stage-4b rule (the lead's rule of 2026-12-02); the failures it brings are reported, not undone.
- The three origins (measured: `veeger2024-4tu`; the biceps heads 3 right shoulders, 3 M 0 F, so the female half of the sexes-equal mean is missing, recorded, not filled; the triceps long head 7 shoulders, 5 M 2 F, the sexes weighted equally). Read in the ISB scapula frame against the deposit (`shoulder_sites`'s print, forward / up mm and lateral share of |AA − TS|):

| Origin | Before (atlas contact centre) | After (the stage) | Deposit (SD) | z after |
|---|---|---|---|---|
| biceps long | +39.7, +5.2, −0.143 | +40.6, −1.7, −0.143 | +41.3 (10.1), −2.6 (4.2), −0.123 (0.017) | −0.1, +0.2, −1.2 |
| biceps short | +68.7, +1.2, −0.095 | +68.9, −0.9, −0.123 | +73.1 (12.0), −9.5 (1.9), −0.119 (0.047) | −0.3, **+4.5**, −0.1 |
| triceps long | +27.9, −35.5, −0.226 | +25.3, −40.6, −0.302 | +23.5 (5.3), −42.8 (5.2), −0.285 (0.054) | +0.3, +0.4, −0.3 |

  The biceps short head stays 4.5 SD high (5.6 before): on the atlas coracoid there is no bone where the three men's centroid lies, and a site is put on its bone's nearest point (own-mesh stage 7; data request 1.OM7). `shoulder_origins_against_the_delft_deposit_r54a` fails on it as before.
- **Rebuilt by the builder** (`cargo run -p arm_builder`, then `-- --volume`): `arm.json`, `build-report.md`, `tissue.json`, `tissue-report.md`, `tissue-volume.json`, `tissue-volume-report.md`. The elbow's files are unchanged. In `tissue.json` and `tissue-volume.json` only the scapular attachment rules of the three bodies change (they trim the origin patch by the line muscle's fibre length in the atlas pose: biceps long 153.4 → 147.7 mm, short 160.5 → 156.2, triceps long 106.2 → 107.5); the bound vertices are the same. The bodies' fibre fields are fitted when the arm is built from those line lengths, so the biceps long body's fibre paths change (median 153.3 → 147.7 mm; conduction along ÷ across 899.6 → 153.0; `tissue-report.md`).
- **The lines** (build report): biceps long's path in the atlas pose 363.5 → 357.5 mm, tendon slack 207.7 → 208.4 mm (the measured operating length `adkins2021pnas`, 1.307 of optimal, is set with the shoulder abducted 85°, where the origin's move changes the path less), so its fibres at the side are shorter (0.912 of optimal at 90° of elbow flexion, was 0.970); biceps short slack 176.2 → 178.1 mm; triceps long 150.3 → 143.4 mm. Shoulder levers at 0° (build report): biceps long flexion 4.2 → 1.0 mm, abduction −17.9 → −18.7; biceps short flexion 24.4 → 23.9, abduction −25.3 → −27.8; triceps long flexion −19.2 → −24.3, abduction −21.2 → −28.1 mm. Elbow levers within 0.1 mm of before.

### 1.2 OM8's re-pins, re-read

Own-mesh stage 8 listed what `arm_origins` moves (its section 3; book pass "OM8"); stage 10 said the strength-dependent ones sit on the fans now and must be re-read. All were re-read on this default (the fans, T23's remeshed shapes and free forearm, SOLVE1 merged) and every one is model-own. Each is re-pinned with its earlier value in a comment ("OM11 was" or "before own-mesh stage 11"):

| Test | Re-pinned (before → after) |
|---|---|
| `biomech_labs` `arm.rs` `whole_arm_worked_example_and_steps_read_as_the_chapter_says` | path 320.23 → 314.14 mm, slack 207.74 → 208.36, 0.9697 → 0.9120, 355.14 → 340.14 N, f_l 0.9901 → 0.9483, 16.58 → 15.88 N·m; at 30° 1.281 → 1.223, 228.0 → 269.2 N, 4.063 → 4.798 N·m; palm up 311.3 → 305.2 mm; shoulder 60° 311.0 → 309.3 mm, 0.891 → 0.870, 11.07 → 7.07 mm |
| `arm.rs` `elbow_strength_steps_read_as_the_chapter_says` | bending 70.60 → 67.11 N·m (+0.82 → +0.54 SD), straightening 42.69 → 42.87 (−0.69 → −0.68); own size 55.11 → 52.60, 0.781 → 0.784; 1.6 m 66.54 → 64.00; 15° 23.67 → 23.60 (−2.42 → −2.43 SD), relaxed 1.12 → 1.07, held back 5.13 → 5.18; shares biceps short at 15° 17 → 16 %, at 110° brachialis 41 → 43 %, brachioradialis 29 → 30 %, biceps long 11 → 8 % |
| `arm.rs` `weight_curl_gives_the_numbers_its_chapter_quotes` | fibre work 10.90 → 10.95 J, stretch −0.34 → −0.30, gained 10.19 → 10.24; activations: biceps long 0.08 → 0.09 at 20°, 0.26 → 0.28 in the lift, 0.11 → 0.10 at 110°, brachioradialis 0.11 → 0.12 at 110°; no weight 3.33 → 3.38 J, −0.34 → −0.30; fast 11.62 → 11.66 J, 0.48 → 0.47°; stretching 0.01 → 0.02°, 10.96 → 10.95 J, 10.26 → 10.25 J; 8.5 kg 35.49 → 35.54 J, biceps long at the ceiling 0.21 → 0.20 s, brachialis 0.417 → 0.408 s, brachialis at the end 0.51 → 0.53; the too-fast move 8.1 → 7.1 N·m short |
| `arm_catchup.rs` `beside_the_bodies_reproduces_the_worked_example` | bodies' bending moment at 110° 58.1 → 54.7 N·m; at 20° 25.9 → 26.4 N·m |
| `arm_part.rs` `fit_to_person_reproduces_the_worked_example` | bending at the model's size 69.80 → 67.00 N·m, at M1's 78.17 → 74.99, 1.000 → 0.959; straightening 35.10 → 35.21, 39.36 → 39.47, 0.632 → 0.634; by hand 78.23 → 75.14, 39.36 → 39.49 |
| `arm_part.rs` `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` | the chapter's table (`arm/scaling.md`): raising sideways M1–M5 0.62, 0.97, 0.75, 0.60, 0.72 → 0.59, 0.93, 0.72, 0.57, 0.69 (mean 0.73 → 0.70); pulling down 1.21, 1.26, 1.14, 1.13, 1.30 → 1.30, 1.36, 1.23, 1.22, 1.40 (1.21 → 1.30); elbow bending 1.00, 1.34, 1.11, 0.97, 1.25 → 0.96, 1.28, 1.07, 0.93, 1.19 (1.13 → 1.08); M5 straightening 0.82 → 0.83 (mean 0.76 → 0.77); women's bending 2.14, 1.46, 1.60, 1.68, 2.63 → 2.08, 1.42, 1.55, 1.62, 2.51, straightening F1 1.07 → 1.08, F4 1.15 → 1.16, F5 1.54 → 1.55 |
| `arm_part.rs` `fit_to_person_steps_read_as_the_chapter_says` | raising 0.60–0.97 → 0.57–0.93; pulling down 1.13–1.30 → 1.22–1.40; M1 78.17 → 74.99, M4 79.68 → 76.14 N·m, gain 1.019 → 1.015; F5 2.63 → 2.51; M2 1.336 → 1.279, cubed 1.096 → 1.049; means 1.135 → 1.084, 1.004 → 0.959 |
| `arm_part.rs` `joint_levers_reproduces_the_worked_example` | biceps long 355.1 → 340.1 N, 16.58 → 15.88 N·m; triceps long −19.70 → −19.80 mm, −11.27 → −11.32 N·m; positive side 80.63 → 79.50, negative −35.99 → −36.05 N·m |
| `arm_part.rs` `joint_levers_steps_read_as_the_chapter_says` | biceps short's supination lever −8.534 → −8.511 mm |
| `arm_part.rs` `joint_levers_lays_its_chart_out_for_a_phone`, and the label read in `joint_levers_compares_elbow_peaks_with_murray_2002` | "46.7 mm, 16.58 N·m" → "46.7 mm, 15.88 N·m" |
| `joints.rs` `flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives` | the other elbow-crossing origins' reach along the hinge axis: below 24 → 26 mm (biceps short now 25.2 mm; the five epicondylar origins stay at 28–34 mm). Its levers were within its windows unchanged |
| `biomech_arm` `atlas_shoulder.rs` `the_whole_arm_moves_a_held_kilogram_to_a_target_pose` | stray 0.23 → 0.24°, 11.40 → 11.53 J, 10.53 → 10.66 J; infraspinatus superior 0.57 → 0.59, deltoid middle 0.40 → 0.42, front 0.49 → 0.51 |
| `atlas_shoulder.rs` `the_whole_arm_moves_a_held_kilogram_with_stretching_tendons` | stray 0.24 → 0.23°, 11.94 → 12.05 J, 11.07 → 11.19 J, tendons 0.46 → 0.48 J; 0.55 → 0.57, 0.40 → 0.41, 0.49 → 0.51 |
| `atlas_shoulder.rs` `tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target` | wrist flexion ends 0.83 → 0.36° off, deviation strays 5.41 → 3.27°: windows 0.46–1.46° → 0.11–0.61° (narrowed so that its floor stays well above the stretched reckoning's 0.03°) and 4.60–5.60° → 2.77–3.77° (same width) |

- **OM8's reading of the weight curl was wrong.** OM8 wrote that on `arm_origins` "the lab's worked example cannot hold its weight at its start" and stops at 0.02 s, 7.1 N·m short, and asked for a lighter weight or new quotes. Traced here: the worked example (2 kg, 20° → 110° in 1 s) runs to its end on this default (`weight_curl_defaults_reproduce_the_worked_example` passes; strayed 0.020°); the stop at 0.02 s is step 7's deliberately too-fast move (8.5 kg in 0.5 s), which the chapter says stops, and which now falls 7.1 N·m short against 8.1. A probe of the elbow muscles at 20° palm up (scratch, removed) gave the flexors 27.48 N·m at 0.96 activation against 26.98 before: the start is not weaker. No new weight or posture was needed; the quotes were re-pinned.
- The re-pins move the chapters' quotes: `arm/scaling.md` (table and steps), `muscle/whole-arm-1d.md` (worked example, *Try it* steps, strength steps and Frey-Law tables, weight curl, held kilogram, shoulder strength), `arm/anatomy.md` (joint levers' worked example, step 1 and 6; a paragraph *What changed in own-mesh stage 11*), `arm/shoulder-girdle.md` (*Strength*, *Built, but not the default*), `arm/limits.md` (group 10), `solving/line-and-tissue.md` (beside the bodies).

### 1.3 Measured verdicts: none changed

The whole workspace on the flipped default, before any re-pin (`5ccc78d7` with the Ackland change `03567c9b`; `local/om11/runs/workspace-flip.log`, not committed), against the base (`workspace-before.log`), by test name (`tools/research/ownmesh8/counts.py`): **1,594 / 96 / 159** against 1,608 / 83 / 158.
- pass → FAIL, 14, all model-own: the 13 of section 1.2's table (the held kilogram's two runs, the slack reckoning, ten lab quote tests) and `joint_levers_lays_its_chart_out_for_a_phone` (its label). None compares with a measurement.
- FAIL → ignored, 1: `girdle_moment_arms_compared_with_ackland_2008` (task 2).
- No measured test changed verdict. `ackland_parts` (34) reads the same values (the biceps and triceps are not among Ackland's parts). Murray's elbow peaks still fail on their count (8 of 9 inside, pinned 9), now read after the re-pinned label.

**Measured readings that moved without changing a verdict** (printed by the shoulder and elbow tests, `shoulder-before.log` against `shoulder-after.log`, both on this base):

| Reading | Before | After | Test (verdict) |
|---|---|---|---|
| Holzbaur's five men, fixed girdle: abduction / adduction | 0.70 / 1.05 | 0.69 / 1.08 | `shoulder_strength_compared_with_holzbaur_2007` (pass) |
| moving girdle about the coordinate; glenohumeral | 0.73 / 1.06; 0.57 / 1.08 | 0.72 / 1.09; 0.55 / 1.12 | `girdle_shoulder_strength_compared_with_holzbaur_2007` (pass; window 0.9–1.15 on adduction) |
| pooled 30 men, fixed; moving glenohumeral | 0.93 / 1.10; 0.75 / 1.15 | 0.91 / 1.12; 0.72 / 1.18 | pooled tests (pass) |
| Hughes's young men, six directions (moving) | 1.10 (0.61–1.52) | 1.09 (0.61–1.54) | (printed) |
| Frey-Law elbow bending, like for like: 15°, 40°, 65°, 90°, 110° (SD) | −2.42, −1.46, −0.02, +0.82, +0.07 | −2.43, −1.51, −0.14, +0.54, −0.10 | `elbow_strength_compared_with_frey_law_2012` (fails at 15°, as before) |
| Frey-Law straightening (SD) | +0.42 … −1.04 | +0.46 … −1.04 | (pass at every angle) |
| Pinter's shape, bending: furthest | TH20 +2.13 at 81°; +4.02 at 20° straightening | +2.77 at 81°; +3.46 at 20° straightening | both shape tests fail, as before |
| Holzbaur's men, elbow, as driven: flexion / extension mean ratio | 0.95 / 0.70 | 0.90 / 0.70 | (pass) |
| Passive curve beyond its measured range at 60° of abduction | biceps long 1.36–1.40, biceps short 1.34–1.37 | biceps long 1.346 once | (flags) |

### 1.4 The default curl on the CPU

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`, `TISSUE_VERBOSE=1`, `RAYON_NUM_THREADS=8`, on the CPU, binary `target/measure/om11_elbow_record` on `b8d65231` (the flip, the re-pins, SOLVE1 merged). The default tissue items include `predict-carry` (SOLVE1's new default) and `matrix-anisotropic:forearm`; the forearm is free (T23). T23's committed recording was made on the old solver default (no `predict-carry`).

- **Run 1** (from 14:40 on 2026-12-02): every step to t = 0.705 s, then no step for about 19 h. The process was stopped by its PID. It was not a solver stall: the owner had put the machine to sleep overnight (the coordinator, 2026-12-03). Its 19.9 h of wall time held 2.2 h of CPU.
- **Run 2, traced** (`TISSUE_TRACE`, under a 30-minute step cap): stopped by its PID at t = 0.040 s when the coordinator withdrew the trace request.
- **Run 3** (from 11:18 on 2026-12-03, under a watchdog on the monotonic clock, which does not count sleep, and on the run's own step log): **passed t = 0.705 s without delay** and read the same printed values as run 1 at every step they share (for example t = 0.705 s: q 65.40° against a target of 65.84°, 46 iterations; both runs). It was stopped by its PID at **t = 0.805 s** (162 steps, 5,052 Newton iterations; the elbow at 81.18° against 82.20°), so that the round could be committed before the machine went offline (the coordinator, 2026-12-03). Up to there: the largest stray 1.63° (at 0.10 s, in the lead-in), the deepest point in bone 0.40 mm, in a kept muscle under 0.76 mm; the ledger of the steps so far: muscles +9.73 J, bones −7.74 J, residual −0.26 J.
- **Not recorded.** No run reached the end, so none of the curl's checks (the claim, the work balance, the closed ledger, BA/BL and BR/BL, the relaxed triceps' pulls) can be compared with T23's, and `models/arm/recordings/elbow-curl.kenrun` is **still T23's**, of the model before `arm_origins` and of the solver before `predict-carry`. The re-record waits on a later run of about 4 to 6 h on this machine (the command above; the watchdog `local/om11/scripts/curl_watch.sh` is not committed). Logs `local/om11/runs/curl.log`, `curl2.log` (not committed).

## 2. The moving-girdle Ackland aggregate made a diagnostic (task 2)

- `atlas_shoulder::girdle_moment_arms_compared_with_ackland_2008` is now `#[ignore]` with the reason in its message: it "reads the lever about the humerus-to-trunk coordinate with the girdle moving, where Ackland's levers are glenohumeral with the lines fixed to the scapula (fixed girdle); the like-for-like checks are ackland_parts.rs and the fixed-girdle aggregate". Run with `--ignored --nocapture` it prints the model's two lists beside the lists it pinned until now (`GIRDLE_WRONG_WAY`, `GIRDLE_FAR`, kept as the record, annotated) and asserts nothing.
- The reason is own-mesh stage 10's reading of `ackland2008` in full (its section 1.1): moment arms are "the gradient of the plot of tendon excursion vs. joint angle" against "glenohumeral joint angles", and the scapulohumeral parts' lines "remained fixed relative to the scapula during rotation". The model's shoulder coordinate with the girdle moving turns the humerus against the trunk.
- The register records it: finding `ackland-moving-girdle-comparison-not-like-for-like` in `models/arm/register/girdle.toml` (on `spec.toml:girdle.rhythm.*`; status "applied, 2026-12-02").
- Unchanged, as asked: the fixed-girdle aggregate `shoulder_moment_arms_compared_with_ackland_2008` (fails, as before) and the 34 tests of `ackland_parts.rs` (16 pass, 18 fail, as before); `ackland_parts.rs`'s header says the moving aggregate is now a diagnostic.
- Before it was ignored it failed (since own-mesh stage 9); ignoring it removes one failure from the count and adds one ignored test. It was not loosened: it stopped being a test because it compares unlike conditions (the owner's rule), and its replacements are the like-for-like fixed-girdle tests.

## 3. Checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast -- --test-threads=4`, `-j 2`, without `biomech/parallel`; logs in `local/om11/runs/`, not committed; compared by name with `tools/research/ownmesh8/counts.py`).

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| Before (`5a612ca8`, the base) | 1,608 | 83 | 158 |
| On the flip, before the re-pins (`5ccc78d7` + `03567c9b`) | 1,594 | 96 | 159 |
| **After** (`1d3cc1ff`: the flip, the re-pins, task 2, `a630a095` merged) | **1,608** | **82** | **159** |

- **Before against after, by name:** one difference, `girdle_moment_arms_compared_with_ackland_2008` FAIL → ignored (task 2). Every other test has the base's verdict; the 82 failures are the base's 83 less that one.

- **Every difference between before and the flip, by name** (section 1.3): 14 pass → FAIL, all model-own and re-pinned since (`arm.rs` ×3, `arm_catchup.rs` ×1, `arm_part.rs` ×6 with the phone layout's label, `joints.rs` ×1, `atlas_shoulder.rs` ×3); 1 FAIL → ignored (`girdle_moment_arms_compared_with_ackland_2008`). The re-pinned binaries were re-run after the re-pins: `biomech_labs` `arm`, `arm_catchup`, `arm_part`, `joints` (every re-pinned test passes; the failures left are the base's: `grip_strength_against_measurement_and_the_flexed_wrist`, `joint_levers_compares_elbow_peaks_with_murray_2002`, `valgus_stiffness_of_the_joint_lies_within_the_measured_spread`, `the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`), and `atlas_shoulder`'s held-kilogram and slack-reckoning tests (4 of 4 pass).
- **The 83 failures before** are the base's (T23's final list less the tests the `biomech/parallel` feature adds; `local/om11/runs/fail-before.txt`), among them both aggregate Ackland tests, the 18 failing `ackland_parts`, the deposit's origins, the olecranon's reach, Frey-Law at 15°, Pinter's two shapes, the capsule's five and the held long head.

| Check | Result |
|---|---|
| `arm_builder --check`, `--volume --check` (on `5a248fa9`) | pass; pass |
| Variants `shoulder-trunk-origins`, `shoulder-only-sites`, `shoulder-sites`, `shoulder-arm-origins`, `shoulder-capsule`, `mean-bones`, `mean-bones-shoulder`, `shaft-rims` build | pass (8 of 8, the set own-mesh stage 10 built; `mean-bones` now carries `arm_origins` too). `--variants` over every variant stops at `medial-114`-style triceps variants ("`triceps_medial`: the path is 87.3 mm long in the operating pose, shorter than its fibres"); `arm_origins` does not touch the medial head, so this is not this round's (judged; not checked on the base) |
| `python3 -I tools/research/ownmesh4/collect_fits.py --check` | pass |
| `cargo clippy --profile measure --workspace --all-targets -- -D warnings` | clean |
| rustfmt on the changed Rust files | clean |
| `python3 tools/book/sources.py check` | 2,677 sources ok (the register finding added) |
| `./book/build.sh` | built (its usual warnings: an HTML tag in the sources page, the search index's size) |
| `node tools/labcheck/labcheck.mjs` | 113 laboratories, 0 failed |
| Proofs | not touched |

## 4. Data requests (`data-requests.md` 1.OM11; listed, never sent)

- The biceps heads' origins digitised in women's shoulders (the default rests on three men).
- The long head of biceps's fibre length at several shoulder postures, the same subjects, by sex (whether its fibres at the side are as short as the rule at 85° leaves them).
- The long head of triceps's shoulder moment arms, with sex (none registered; the measured origin raises its adduction lever to 28 mm).
- Shoulder moment arms against the humerus-to-trunk angle in shoulders whose girdle moves (a like-for-like check of the moving girdle).

## Sources

No new registry entries. Used, as registered: `veeger2024-4tu`, `kleinbreteler1996` (through the deposit), `ackland2008`, `adkins2021pnas`, `holzbaur2007mom`, `hughes1999`, `freylaw2012`, `pinter2010`, `murray2002`.
