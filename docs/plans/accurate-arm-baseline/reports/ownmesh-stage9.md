# Own-mesh stage 9: the shoulder's measured sites on by default; the olecranon's reach as a measured check; the headless window test traced

Written on 2026-12-02 by the own-mesh lane, on branch `worktree-agent-a9aa5791b0c4c539d`, fast-forwarded to `feature/accurate-arm-baseline` at `0be1d280` (own-mesh stage 8 merged, PR #41). Sections 1–4 were measured on that base. Before the final checks `10cb1bcd` was merged (capsule round C2, lane GPU4); section 6 gives the checks on the merge.

**Build and timing.**
- Own `target/`, `measure` profile only; `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads; the workspace without `biomech/parallel`, as own-mesh stage 8 ran it, so the counts compare with its.
- One build, test or run at a time (shared-machine rules of 2026-12-01). Power 45 W under contention, so no wall times are compared.
- No helper, no sub-agent, no nested worktree.

**The lead's rule (clarified 2026-12-02).** Measured inputs that replace atlas guesses go into the default even when a downstream check moves (own-mesh stage 4b's precedent); the failures they bring are honest and are traced, not undone. Model behaviour switches (laws, the controller) still flip only with no measured regression. The shoulder's sites are measured inputs.

**Labels.**
- **Measured**: a published measurement, with its registry id, or a reading on the MULTIS CT bones.
- **Derived**: arithmetic here on measured values.
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter, lab or window pins; not compared with any measurement.

**Words.**
- **The deposit**: the Delft shoulder deposit `veeger2024-4tu` (CC0; Klein Breteler's shoulder through it as `kleinbreteler1996`).
- **Stage**: one of `[shoulder_sites]`'s parts (`shaft`, `head`, `capsule`, `origins`, `arm_origins`; own-mesh stages 7 and 8).
- **Fixed / moving girdle**: Ackland's comparison with the shoulder blade held, and with it turning as the model's rhythm turns it (the like-for-like one; Ackland's specimens' blades turned).
- **Fault pass**: a measured check that passes only because of a modelling fault; it does not count (owner, 2026-11-29).
- **Reach**: elbow round E4's quantity, how far the olecranon's back reaches behind the elbow's flexion axis, square to the humerus, plus half the triceps tendon's thickness.

## Summary

1. **`shaft`, `head` and `origins` are on by default** (`spec.toml` `[shoulder_sites] on = ["shaft", "head", "capsule", "origins"]`, dated comment). The whole workspace was run on the variant `shoulder-only-sites` first (section 1): 8 verdicts change to failing and 2 to passing, all the ones own-mesh stage 8 predicted, no others. `arm.json` and `build-report.md` rebuilt; `tissue.json`, `tissue-forearm.json`, `tissue-volume.json` and the elbow's files byte for byte unchanged.
2. **Every verdict change, named** (section 1.2):
   - **pass**: the deposit's shaft insertions; Moatshe's distances (both measured).
   - **honest failures**: Ackland fixed and moving girdle (teres minor and subscapularis superior take the other sign, both default passes having been fault passes; pectoralis major's abduction crosses the 20 mm line); the moving girdle's fibre band (subscapularis superior 0.39 at one corner; a validity band, not a measurement).
   - **model-own, re-pinned with comments**: the joint-levers lab's step 4 and 5, fit-to-person's shoulder columns (table, step 2), the two held-kilogram runs' quotes.
3. **Traces** (section 2): teres minor's measured insertion lies behind the head's centre (OM8: every free line then flexes the arm); the upper subscapularis's measured origin lies 21.5 mm lower than the atlas's in the humerus's frame, its line then passes below the centre, and Ackland's 35.3 mm exceeds the head's radius anyway; pectoralis major's measured insertion lies 21.0 mm further from the joint's centre (sternocostal), so its straight line from one trunk point gains 11.6 mm of lever (−42.4 → −54.0 mm at 41°, fixed; measured −32.9). The insertion passes its own measured check; what remains is the single-point origin of a fan (judged).
4. **The olecranon's reach is now a measured check** (`atlas_arm::the_olecranons_reach_against_the_nine_multis_donors`, section 3): model 26.3 mm at 30° against the nine donors' 33.4 mm (sexes equal; men 34.2, women 32.6), SD 2.7 between donors; **z −2.66, fails**, honestly. Murray's triceps line pass is marked as a fault pass in its test and in the register (finding `triceps-murray-pass-rests-on-the-atlas-olecranon`).
5. **`headless::every_lab_renders_as_a_whole_window` was a fault, fixed** (section 4): the vein tube-law lab's resting pressure (9.27 mmHg) lies between its slider's 0.1 mmHg steps; egui's slider snaps it as it is drawn and reports a change, and the workbench took that for the user's edit and restarted the lab, so its window shot stood at t = 0. A snap is no longer a change; a unit test reproduces the fault (it fails without the fix).
6. **`arm_origins` is staged, not flipped:** tissue round T23 had not merged when this round finished (section 5). OM8's re-pins for it stand listed (book pass "OM8").
7. **Workspace** (section 6): before 1,586 / 62 / 156; `shoulder-only-sites` 1,580 / 68 / 156; after (the flip, the re-pins, the new test, the desktop fix, and C2 and GPU4 merged) **1,588 / 65 / 158**, every difference named.
8. **Owner question:** none that is a genuine trade-off. One point for the lead: Ackland's two tests now fail for a mix of honest losses and gains (section 1.2); if the lead wants them to keep catching later regressions, a like-for-like replacement would test each comparison against Ackland's spread instead of pinning lists (not done: it would be a new measured test's design, not a re-pin).

## 1. The flip

### 1.1 The whole workspace on `shoulder-only-sites` first

`tools/research/ownmesh8/runs.sh local/om9/runs default shoulder-only-sites` (the variant's files over the committed ones, restored from git afterwards), on `0be1d280`. Parsed by binary and test name with `tools/research/ownmesh8/counts.py`.

| State | Passed / failed / ignored |
|---|---|
| Default (`0be1d280`) | 1,586 / 62 / 156 |
| `shoulder-only-sites` | 1,580 / 68 / 156 |

The 62 of the default are own-mesh stage 8's post-merge 62 by name (including `headless::every_lab_renders_as_a_whole_window`, section 4); the list is in the ledger entry's source log (`local/om9/fail-default.txt`, not committed).

### 1.2 Every verdict change

| Test | Default → `shoulder-only-sites` | Kind | Disposition |
|---|---|---|---|
| `shoulder_sites::shoulder_shaft_insertions_against_the_delft_deposit_r54a` | FAIL → pass | measured | the gain |
| `shoulder_sites::shoulder_insertion_distances_against_moatshe_2018` | FAIL → pass | measured | the gain |
| `atlas_shoulder::shoulder_moment_arms_compared_with_ackland_2008` (fixed girdle) | pass → FAIL | measured | honest failure, traced (section 2) |
| `atlas_shoulder::girdle_moment_arms_compared_with_ackland_2008` (moving girdle) | pass → FAIL | measured | honest failure, traced (section 2) |
| `atlas_shoulder::shoulder_fibre_lengths_with_the_moving_girdle` | pass → FAIL | validity band (the force–length law's working range, not cited at the test) | left failing (section 2.4) |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_to_a_target_pose` | pass → FAIL | model-own quotes | re-pinned |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_stretching_tendons` | pass → FAIL | model-own quotes | re-pinned |
| `arm_part::joint_levers_steps_read_as_the_chapter_says` | pass → FAIL | model-own quotes and signs | re-pinned |
| `arm_part::fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` | pass → FAIL | model-own (the chapter's table) | chapter table updated |
| `arm_part::fit_to_person_steps_read_as_the_chapter_says` | pass → FAIL | model-own quotes | re-pinned |

**Ackland's lists are not re-pinned.** Own-mesh stage 8 proposed that the pinned lists take the new entries. The lists pin the model's disagreements with a measurement, and adding entries would let the measured test pass with more disagreements; by the lead's rule these are honest failures, so both tests are left failing with the lists of the old default. Both tests also fail for gains: the moving girdle's 20 mm list loses deltoid middle abduction and teres major flexion. The full lists on the new default:

| Comparison | Wrong sign (measured 10 mm or more) | More than 20 mm off |
|---|---|---|
| Fixed girdle, default before | subscapularis middle, inferior (flexion) | 10: supraspinatus ×2, subscapularis ×3 (flexion), pectoralis major superior (abduction, flexion), pectoralis major inferior, latissimus middle, inferior (flexion) |
| Fixed girdle, now | **+ subscapularis superior, + teres minor** (flexion) | 12: the 10 **+ teres minor flexion, + pectoralis major middle abduction** |
| Moving girdle, default before | infraspinatus inferior (abduction); subscapularis middle, inferior (flexion) | 13 |
| Moving girdle, now | **+ subscapularis superior, + teres minor** (flexion) | 13: **− deltoid middle abduction, − teres major flexion, + teres minor flexion, + pectoralis major inferior abduction** |

**Re-pinned (model-own, each with a comment naming this round):**
- `arm_part.rs` step 4 (shoulder at the side, raising sideways): deltoid acromial 24.13 → **25.51** mm; supraspinatus 19.54 → **20.68**; subscapularis 3.109 / −2.978 / −8.580 → **−1.400 / −2.187 / −10.80**; latissimus dorsi superior 7.724 → **−17.12**; deltoid clavicular −30.44 → **−30.49**; deltoid spinal −15.26 → **−13.78**. Signs: every muscle the textbook lists as bringing the arm down (Gray 1918, p. 319) is now on the negative side, so the exceptions (subscapularis superior, the outer latissimus bundles) are gone from the test.
- Step 4, raising forward: latissimus dorsi inferior now draws the arm back (−8.06 mm), with the rest of the muscle.
- Step 5 (rotation): latissimus dorsi inferior now turns the arm inward (+2.05 mm; outward before); deltoid spinal −42.79 → **−41.11** mm, 1.87 times the next path (subscapularis superior, 22.03 mm; twice or more before).
- `fit_to_person`: raising sideways 0.55–0.90 → **0.60–0.97**, pulling down 1.10–1.27 → **1.17–1.35**; the chapter's table (`arm/scaling.md`) takes the new shoulder columns (mean 0.73 and 1.25; 0.68 and 1.18 before).
- `atlas_shoulder.rs`, the held kilogram, rigid: fibre work 11.41 → **11.40** J, gained 10.54 → **10.53** J, the upper infraspinatus 0.46 → **0.57**, the middle deltoid 0.38 → **0.40**; stretching tendons: stray 0.20 → **0.23**°, work 11.92 → **11.94** J, gained 11.05 → **11.07** J, tendons 0.43 → **0.46** J, the upper infraspinatus 0.44 → **0.55**, the middle deltoid 0.38 → **0.40**.

**Chapter numbers that no test pins, brought up to date:** `muscle/whole-arm-1d.md` (Ackland's counts and values in *Leverage at the shoulder*; *Try it* step 9's four readings, 8.792 / 21.20 / 9.361 / −3.361 → 6.525 / 22.08 / 6.614 / −1.937 mm; the held kilogram's paragraph), `arm/anatomy.md` (*Try it* steps 4 and 5; the measured-sites paragraph; *Check against measurement*), `arm/scaling.md` (step 2; *What the table shows*). The shoulder strength ratios quoted in `arm/shoulder-girdle.md`, `arm/limits.md` and `muscle/whole-arm-1d.md`'s summary were already off the default's printed values before this round (for example 0.62 / 1.04 quoted against 0.65 / 1.02 printed); they were re-read from the `shoulder-only-sites` run's printed output (its muscles are the new default's; the workspace run does not print passing tests' output): fixed 0.70 / 1.10, pooled 0.93 / 1.15; moving 0.73 / 1.13 about the coordinate, 0.57 / 1.13 glenohumeral, pooled 0.75 / 1.20; Hughes 1.11 (0.62 to 1.57). Ward's sarcomere ranges were re-read the same way.

### 1.3 What else moves

- **`arm.json`**: 18 shoulder muscles' points, wraps and slack lengths; the girdle's derived capsule factor is unchanged (the capsule stage was already on). Nothing else.
- **Variants** (`variants.toml`, comment): `shoulder-only-sites` now builds the committed muscles (the variant build also writes the staged capsule membrane's block, off). Each single-stage variant names its list in full, so `shoulder-capsule` is now the model before this round and `shoulder-head`, `shoulder-origins` and `shoulder-shaft` are each that stage alone. **`mean-bones` inherits the four stages from `spec.toml`**: it is now `mean-bones-shoulder` without `arm_origins` and the re-fitted head. OM8 found the set's shoulder not ready to flip (pooled adduction 1.30, the anterior inferior band −2.2 SD); that is unchanged and belongs to the set's switch-over.
- **The default curl** is not re-recorded: no tissue file changed, and the curl reads none of the shoulder's paths.

## 2. The honest failures, traced

The probe is own-mesh stage 8's `examples/cuff_probe.rs` (a muscle's path points in the humerus's rest frame, mm from the joint's centre; x forward, y up, z lateral; and its three shoulder levers), run on the committed `arm.json` before the flip (`local/om9/arm-default.json`, from git) and after.

### 2.1 Teres minor (head stage)

| | Insertion (mm from the joint's centre) | Path | Flexion lever at 2.5° (fixed / moving) |
|---|---|---|---|
| Before | (−2.6, −1.8, +23.7), 23.9 mm out | wraps the head's sphere (22.93 mm) | −3.8 / −3.1 (Ackland −18.7) |
| Now | (−16.5, −4.2, +6.3), 18.1 mm out | straight; the shrunk sphere (17.78 mm) untouched | **+7.8 / +5.6** |

- The committed insertion sat where infraspinatus inserts (14 mm too far forward against the deposit, OM8); from there the line wrapped the side of the head and extended the arm, 15 mm short. That pass was a fault pass.
- The measured insertion lies behind the head's centre and every free line from there to the measured origin raises the arm (OM8 section 1.1: wrapping the whole head gives +10.5 mm and a slack tendon). Extension needs a tendon held below the centre, which nothing measured describes (data request 1.OM8).

### 2.2 Subscapularis superior (origins and head stages)

| | Origin (mm) | Insertion (mm) | Flexion lever at 2.5° (fixed / moving) |
|---|---|---|---|
| Before | (−30.0, +1.7, −74.5) | (+20.9, +2.0, −6.0) | +2.1 / +4.9 (Ackland +35.3) |
| Now | (−54.4, −19.8, −82.7) | (+23.6, −1.1, +4.1) | **−5.6 / −1.9** |

- The measured origin (the deposit's part site, OM8 section 2: the upper third of the muscle's elements, 32.6 mm above the whole muscle's centroid) lies 21.5 mm lower and 24.4 mm further back than the atlas's in the humerus's frame; the atlas's lay at the level of the joint's centre. The path wraps the head and neck (radius 22.93 mm) and reaches the insertion from below the centre, so its line extends the arm.
- The committed origin lay 3.8 SD from the deposit (the lead's figure from R54a's comparison) and gave the right sign with 2.1 mm: a fault pass. It was already more than 20 mm off and stays so.
- Ackland's 35.3 mm is larger than the head's radius; no line lying on the head has that lever from any origin. In the specimens the upper tendon must run in front of and above the centre (judged; the coracohumeral ligament and the biceps pulley hold the upper subscapularis there in the anatomy literature, which is not registered). Data request 1.OM9.
- At one corner of the moving girdle's grid (flexion 122°, abduction 144°, rotation −92°) the measured origin leaves its fibres at 0.39 of optimal (band 0.4–1.7, the force–length law's working range, not a measurement; `shoulder_fibre_lengths_with_the_moving_girdle` fails on it). Left failing: the band is not loosened.

### 2.3 Pectoralis major's abduction (shaft stage)

| Part, comparison | Insertion before → now (mm from the joint's centre) | Lever before → now | Measured (Ackland) |
|---|---|---|---|
| sternocostal (Ackland's "middle"), fixed girdle, 41° | (9.4, −60.0, 18.7), 63.6 → (9.8, −80.6, 24.1), **84.6** | −42.4 → **−54.0** mm | −32.9 |
| sternocostal, moving girdle, 41° | | −40.9 → −50.5 (17.6 off, within 20) | −32.9 |
| abdominal ("inferior"), fixed girdle, 64° | (8.6, −45.6, 11.3), 47.7 → (11.3, −49.9, 20.0), **55.0** | −40.1 → −44.0 | −33.6 |
| abdominal, moving girdle, 64° | | −51.0 → **−54.4** (20.8 off) | −33.6 |

- At these angles each path is one straight line from one point on the thorax (the atlas's) to the humerus (the probe draws two points; neither the shoulder ball nor the shaft wrap is touched). Its lever about the joint grows with its end's distance from the centre: the measured sternocostal insertion lies 20.6 mm further down the shaft and 5.4 mm more lateral, and the lever grows by 11.6 mm.
- The measured insertions pass their own check: the deposit's shaft test (pectoralis major's mean of its parts at z −0.0, −0.0, +0.0 against the deposit; z +0.9, −0.3, −0.4 on the atlas's sites) and Moatshe's distances. The default was already 9–17 mm too large with the atlas's insertions.
- So what crosses the line is the line model, not the site: a fan-shaped muscle drawn as one line from one trunk point (judged; the comparison at 41° is closest to like for like with the girdle moving, where the sternocostal part stays inside 20 mm and the abdominal crosses by 0.8 mm). Proportionally, −33.6 mm at 64° would need the abdominal line to end about 42 mm from the centre (derived), nearer than either the atlas's or the deposit's insertion. Nothing was tuned. Data requests 1.OM9 (Ackland's per-specimen sites; the origins as areas).

## 3. The olecranon's reach, a measured check (task 3)

**Test** (`crates/biomech_arm/tests/atlas_arm.rs`, `the_olecranons_reach_against_the_nine_multis_donors`, new):
- **Model**: E4's steps 1–3 (`crates/arm_builder/src/olecranon.rs`) at 30°, on the model's own ulna (`models/arm/bones/ulna.obj`, sampled as the builder samples a bone: 16 points per facet), the flexion axis and reference flexion of `arm.json`, the humerus's direction from the shoulder and elbow landmarks, the olecranon's tip landmark and the triceps long head's insertion. It reads **26.3 mm**, the builder's printed value. The back of the trochlea is not read: it matters only in deep flexion (12.1 mm from the axis on the model and 12–14 mm on the donors, against 26–36 mm of olecranon at 30°). Reimplemented in the test rather than shared with the builder (a binary crate), as own-mesh stage 8's Python reimplementation was; the two agree on the model to 0.1 mm.
- **Measured** (derived from `multis-simtk`, CT, 9 donors: 5 M, 4 F, 39–65 y; own-mesh stage 8's `out_olecranon_donors.json`, which the test reads, each donor's sex and age kept): **33.4 mm** with the sexes weighted equally (men 34.2, SD 2.0, n 5; women 32.6, SD 3.4, n 4); range 28.0–36.4; with the donors' flexion convention calibrated, 32.8 (printed, not tested).
- **Band basis**: R54a's for the deposit's sites, the same kind of check (a site on the bone against donors' own sites): the sexes-equal mean, within two between-donor SD (sample SD over all nine, **2.7 mm**). Constructed; recorded in the test's doc comment.
- **Result: z −2.66, FAILS** honestly (the atlas olecranon is 3.9 SD short, own-mesh stage 3). OM6's mean olecranon reads 33.7 mm and would pass.

**Murray's triceps line pass** (`the_triceps_lines_turn_the_elbow_as_murrays_ten_arms_do`, still passing) is marked in its doc comment, and in the register as finding `triceps-murray-pass-rests-on-the-atlas-olecranon` (`models/arm/register/arm.toml`; kind conflict; proposal open 2026-12-02), as resting on the atlas's short olecranon: a fault pass that does not count.

## 4. `headless::every_lab_renders_as_a_whole_window` (task 4)

- **Traced.** The test's `assert!(shot.time > 0.0)` named no lab; with the lab named (`crates/kenoma_desktop/tests/headless.rs`) it failed on **`vein-tube-law` (light)** after 350 s. The viewport-only shot of the same lab passes, so the stepping works; the window shot draws the inspector too.
- **Cause.** The lab's one slider, the transmural pressure, has a 0.1 mmHg step and starts at the resting pressure across the wall, 9.27 mmHg (`shoemaker1999`'s 11.3 mmHg lying down less `ryder1944`'s 2.03 mmHg of tissue pressure, the law's reference; a measured-derived value between steps), and restarts the run when changed. egui's `Slider` with `SliderClamping::Always` and a step moves its value onto the grid as it is drawn and marks the response changed (`egui-0.35.0/src/widgets/slider.rs`, `add_contents`). `control_widget` took that for the user's edit, so on the first frame the lab was set to 9.3 and restarted, its time 0. A fault of the desktop, not of the lab, and one a user saw too (the first frame of that lab restarted it).
- **Fixed** (`crates/kenoma_desktop/src/workbench.rs`): a change counts only when it differs from the value as the slider shows it (`on_the_grid`, egui's own clamp, snap and rounding). Unit test `a_value_between_steps_drawn_with_no_input_is_not_a_change` (three frames of an off-grid value with no input; it fails without the fix, `Some(9.3)` at frame 0). The lab's value is not rounded: 9.27 mmHg stays the model's.
- It failed on D1's base too: the vein lab and its slider date from 2026-11-28 (`6ce39e56d`), before D1. No model file is involved.

## 5. `arm_origins` (task 2)

Tissue round T23 had not merged into `feature/accurate-arm-baseline` when this round finished (last checked at 05:22 MST on 2026-12-02: the branch tip was `f2e99f75`, PR #42, with C2 and GPU4 but not T23). `arm_origins` stays staged; nothing of it was flipped and the curl was not re-recorded. OM8's list of re-pins for it (book pass "OM8") stands, and the weight curl's worked example still needs a lighter weight or new quotes at that flip (OM8 section 3).

## 6. Checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast -- --test-threads=4`, `-j 2`; logs in `local/om9/runs/`, not committed; parsed by binary and test name with `tools/research/ownmesh8/counts.py`).

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| Before (`0be1d280`) | 1,586 | 62 | 156 |
| `shoulder-only-sites` on `0be1d280` | 1,580 | 68 | 156 |
| After (`9f630820`: the flip, re-pins, new test, desktop fix; C2 and GPU4 merged at `0142d720`) | **1,588** | **65** | **158** |

**Every difference between before and after, by name:**
- FAIL → pass: `shoulder_sites::shoulder_shaft_insertions_against_the_delft_deposit_r54a`, `shoulder_sites::shoulder_insertion_distances_against_moatshe_2018` (the flip; measured); `headless::every_lab_renders_as_a_whole_window` (the desktop fix).
- pass → FAIL: `atlas_shoulder::shoulder_moment_arms_compared_with_ackland_2008`, `atlas_shoulder::girdle_moment_arms_compared_with_ackland_2008` (measured, honest, section 2); `atlas_shoulder::shoulder_fibre_lengths_with_the_moving_girdle` (validity band, section 2.2).
- New, FAIL: `atlas_arm::the_olecranons_reach_against_the_nine_multis_donors` (this round; measured, honest, section 3); `shoulder_capsule::the_capsule_fibre_membrane_is_silent_at_rest_and_in_mid_range`, `shoulder_capsule::the_capsule_fibre_membrane_rotation_range_against_southgate_2009` (capsule round C2's own, staged).
- New, pass: `workbench::tests::a_value_between_steps_drawn_with_no_input_is_not_a_change` (this round); `capsule_membrane::tests::a_reinforced_strip_carries_the_measured_law_along_its_fibres_and_a_share_across` (C2).
- New, ignored: `shoulder_capsule::the_capsule_fibre_membrane_by_part_of_its_law`, `shoulder_capsule::the_capsule_membrane_at_rest_by_continuation` (C2).
- The five model-own tests that failed on `shoulder-only-sites` pass after their re-pins. No other verdict changed: 62 − 3 + 3 + 1 + 2 = 65.

**The 65 failures after**, by name: own-mesh stage 8's 62 (its section 7) less the three above that now pass, plus Ackland ×2, the moving-girdle fibre band, the olecranon's reach and C2's two (list in `local/om9/fail-after.txt`, not committed; the 62 before in `local/om9/fail-default.txt`).

| Check | Result |
|---|---|
| `arm_builder --check` (after the merge), `--volume --check` | pass; pass |
| Variants `shoulder-only-sites`, `shoulder-sites`, `shoulder-arm-origins`, `shoulder-capsule`, `mean-bones`, `mean-bones-shoulder`, `shaft-rims` build | pass |
| `python3 -I tools/research/ownmesh4/collect_fits.py --check` | pass |
| `cargo clippy --profile measure --workspace --all-targets -- -D warnings` | clean |
| rustfmt on the changed Rust files | clean |
| `python3 tools/book/sources.py check` | 2,658 sources ok |
| `./book/build.sh` | built (its usual warnings: the `<run>` tag in the sources page, the search index's size) |
| `node tools/labcheck/labcheck.mjs` | 113 laboratories, 0 failed |
| Proofs | not touched |

**Not done:** the `arm_origins` flip (T23 not merged); the default curl (no tissue file changed); the set's shoulder (unchanged from OM8).

## 7. Data requests (`data-requests.md` 1.OM9; listed, never sent)

- The upper subscapularis tendon's course over the front of the head at the side, and whether the coracohumeral ligament or the biceps pulley holds it above the centre, with sex.
- `ackland2008`'s per-specimen attachment sites (pectoralis major's insertions) and sexes, from the authors.
- Pectoralis major's sternocostal and abdominal origins as areas, and part-by-part levers with the fibres spread, with sex.
- The triceps's elbow lever measured on the same arms as their olecranons' size (sharpens 1.OM8's last row).

## Sources

No new registry entries. Used, as registered: `veeger2024-4tu`, `kleinbreteler1996`, `ackland2008`, `moatshe2018`, `murray2002`, `keener2010` (abstract), `multis-simtk`, `shoemaker1999`, `ryder1944`, `gray1918`, `zhang2023-humerus`.
