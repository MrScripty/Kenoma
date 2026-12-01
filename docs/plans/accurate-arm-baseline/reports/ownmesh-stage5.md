# Own-mesh stage 5: the mean-bones set evaluated as the candidate default

Written on 2026-12-01 by the own-mesh lane, on branch `worktree-agent-a7a80d4ebe2fc209f`, fast-forwarded to `feature/accurate-arm-baseline` at `bbf0dd3d` (J28 merged).

**Build and timing.**
- Own `target/`, `measure` profile only.
- `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads.
- One build, test or run at a time, under the shared-machine rules of 2026-12-01.
- Power 45 W, under contention, so no wall times are compared.
- No helper was used.

**This round evaluates only. No default changed.**
- `arm.json`, `elbow.json` and `tissue.json` are unchanged by this round. Tissue round 22 was recording on them. It merged into `feature/accurate-arm-baseline` at `d4559876` during this round, and was merged here before the final checks (section 6).
- The only code changes are:
  - a test harness's continuation (section 3.3);
  - a new diagnostic test;
  - two probe examples;
  - J28's run script, which now takes the variant's name.

**Labels.**
- **Measured**: a published measurement, with its registry id, or a reading on the MULTIS CT bones.
- **Derived**: arithmetic here.
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter, lab or regression window pins. It is not compared with any measurement.
- Unlabelled numbers are the model's output, from the logs named.

**Words.**
- **The set**: the variant `mean-bones`, the MULTIS mean humerus, ulna and radius together (own-mesh stages 3–4b).
- **J28's variant**: `measured-ulna`, the atlas ulna's shaft turned 10.1°.
- **Fault pass**: a measured check that passes only because of a modelling fault. It does not count (owner, 2026-11-29).
- **Wrap**: a surface a muscle's path winds round, such as a cylinder standing for a bone's shaft.

## Summary

1. **The full measured suite, run on the set and on the default (section 1).**
   - **Workspace:** default **1,567 passed, 55 failed, 150 ignored**; the set **1,497 / 125 / 150**.
     - After merging `d4559876` (tissue round 22, H2w): **1,569 / 56 / 151** and **1,501 / 124 / 151**.
   - **Changed verdicts:** 75 tests newly fail and 5 newly pass (73 and 5 after the merge; section 6).
   - **The ignored rigs and the carrying angle:** 3 more newly pass (two of them not counted, below) and 2 newly fail.
   - **Measured improvements, kept:**
     - Bottlang's humeral axis, 86.9°;
     - the signed forearm axis, 93.62°;
     - the ulnar diaphysis, 95.49°;
     - the carrying angle, 11.9° seated and 13.2° on the atlas elbow;
     - Pinter's torque–angle shape;
     - Loren's ECU lever.
   - **Measured passes that do not yet count:** Smithson's hand-loaded share (56.1 %, with T6h 12 of 12 and T2h) and `kim2011`'s head travel (1.04 mm). Both are read on an elbow whose radial head stands 1.00 mm off the capitellum at rest (Lee's limit is 0.55 mm), on stage 4a's fitted play rather than J24's measured one. Judged: possible fault passes until J23–J25's seat rules are re-applied on the set.
   - **Measured regressions:** 18 workspace checks and 2 rig criteria. They fall in five groups:
     - the elbow's seat;
     - the triceps on the mean olecranon;
     - the biceps on the mean radius;
     - the shoulder's carried insertions;
     - the nerve and the wrist's carried paths.
   - **The rest are not measured comparisons:**
     - 33 lab and chapter quotes (2 of them layouts);
     - 5 model-own windows (the too-fast curl is one of the quotes);
     - 7 internal checks written for the atlas;
     - 7 tests not valid on a variant (atlas OBJ files, the atlas tissue);
     - 3 consistency failures (two traced in section 3.2, one not traced).
2. **The three behaviours traced on both variants (section 3).** None was a measured disagreement.
   - **The lab's weight curl does not stop where it should not.** Every run in the chapter completes on both variants. The only stop is step 7's last move, 8.5 kg in 0.5 s, which the chapter makes too fast on purpose and which stops on the default too. It stops 8.1 N·m short on the default, 8.3 on J28's variant and 9.3 on the set.
     - The growth comes from the arm's inertia about the elbow with the weight: 0.787, 0.800 and 0.829 kg·m², because the grip lies further out.
     - The flexors' levers at 20° do not fall: biceps 18.1, 18.7 and 18.8 mm.
     - A new probe, `curl_start`, splits the demand: the look-ahead shortfall grows by 0.01 and 1.03 N·m, against the lab's 0.2 and 1.2.
     - Model-own; re-pin on adoption.
   - **The held arm's stray is the deliberately wrong reckoning's.** The test shows what happens when the controller counts a stretched tendon as fibre. Its window is model-own.
     - Wrist deviation strays 5.32° on the default, 5.75° on J28's variant and 4.45° on the set.
     - Wrist flexion ends 0.96°, 1.23° and 1.84° off.
     - With the tendons reckoned correctly, the same run on J28's variant strays 0.22° at most and ends within 0.02°, so the controller is sound.
     - The turned or longer forearm changes the wrist muscles' loads, and the reckoning's error scales with them.
   - **The lost rest pose was the search's, not the joint's (fixed).** On J28's variant, the first step of T2's rest at 30°, +45° (straight to 15°) ran out of its 400 iterations 3.8 × 10⁻⁹ J out of balance, against a tolerance of 10⁻⁹ J.
     - The same rest is found in 5° or 1° steps, turned from neutral, or with 4,000 iterations.
     - The same stall, 1.0–3.8 × 10⁻⁹ J at 400 iterations, happens on the default atlas elbow on other paths: in 1° steps, at 11°, for five plays.
     - **Fix:** T2's `rest` helper now splits a step whose search runs out into thirds, down to 1°. The default's T2 is unchanged (its steps never split), and J28's variant now passes T2 at every play.
   - **New: a model fault in both the default and the set.** Both biceps heads' path lengths **jump** where the radius's shaft wrap ends (stage 4b's rule: a path that would touch a finite cylinder beyond its end is "left straight").
     - **On the set:** up to 16.8 mm at 55° of flexion in full pronation, and 3.2 mm (long head) and 2.0 mm (short head) in the whole-arm run. That run's energy account then fails to close by 6 mJ (two held-kilogram tests; judged, the third's 0.16° end error too).
     - **On the default:** 6.1 mm at +70° and 7.4 mm at +80° of pronation, near 25–27° of flexion. No test crosses it. The default is not changed in this round (evaluation only); it is blocker 2, the first that touches the default.
3. **What still blocks the set (section 4):** ten items, sized and ordered. The largest are the shoulder's measured insertions (a research lane, then a build) and the tissue on the mean bones. A trial build shows the tissue builds in under 3 minutes; its own fits and the long curl are the cost.
4. **Recommendation (section 5): adopt the set as the default, not now.**
   - **When:** after blockers 1–7 (the elbow's seat rules re-applied, the biceps's shaft end, the triceps on the mean olecranon, the wrist and nerve paths, the MCL and the fossa) and the shoulder's measured insertions (8).
   - **How:** in one switch-over round that rebuilds the tissue, re-records the curl on the set and re-pins the quotes (9, 10).
   - **One owner question** (section 5).

## 1. The suite, default against the set

**Runs.** The script `tools/research/j28/runs.sh off|on <logs>` now takes `VARIANT=` (`measured-ulna` by default). In order it runs:
- the workspace;
- the joint suites' ignored rigs, with the default forearm (`FOREARM_VARIANT=9`): `real_elbow_round3/4/5/8/9/14/17/18/19` and `atlas_forearm`;
- the seating and axis checks, with the carrying angle;
- Murray's levers.

The variant's files are copied over the committed ones and restored from git afterwards. The tissue stays the committed (atlas) one, so the tissue tests are not valid on the set. Logs are in `local/om5/` (not committed); compare them with `tools/research/ownmesh3/compare_tests.py`.

| Run | Default (passed / failed / ignored) | Set |
|---|---|---|
| Workspace | 1,567 / 55 / 150 | 1,497 / 125 / 150 |
| Rigs (ignored, run) | 46 / 23 | 36 / 33 |
| Seating and axes | 4 / 5 | 6 / 3 |
| Murray and triceps levers | 1 / 1 | 0 / 2 |

J28 had 1,566 / 55 / 149 on the same model. The extra ignored test is this round's diagnostic; the one extra pass was not traced by name.

### 1.1 Measured improvements

| Check (band) | Default | Set |
|---|---|---|
| `flexion_axis_against_the_humeral_shaft_bottlang` (86.1 ± 2.5°, `bottlang2000`) | 92.0° FAIL | **86.9°** pass |
| `forearm_axis_against_the_flexion_axis_multis_j26`, signed (93.65 ± 4.73°, `multis-simtk`) | 82.75° FAIL | **93.62°**, −0.12 mm, pass |
| `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27` (87.0–102.2°) | 84.00° FAIL | **95.49°**; carrying angle between the diaphyses +10.66° |
| `carrying_angle_against_van_roy` (ignored; 6.4–21.9°, `vanroy2005`, sexes equal) | −1.9° seated, −2.6° atlas | **11.9°** seated, **13.2°** atlas |
| `elbow_flexion_torque_angle_shape_compared_with_pinter_2010` (`pinter2010`) | FAIL | pass |
| `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` (`loren1996`) | FAIL | pass (as in stage 3) |
| `flexion_axis_against_the_humeral_diaphysis_bottlang_j27` | 86.72° | 84.83° (pass both) |

**Passes that do not count yet (judged).**

| Check | Default | Set | Why not counted |
|---|---|---|---|
| `t4h_hand_loaded_share_with_t2_and_t6_rejudged` (`smithson2021` 44.8–70.8 %) | 76.6 %, T6h 8 of 12, T2h FAIL | **56.1 %**, 12 of 12, T2h pass | The set's radial head stands 1.00 mm off the capitellum at rest (`lee2016mra` ≤ 0.55 mm; the default 0.47). In the seating rig the radial share is 0 % at 0° and 30° under 100 N. A head that bears late lowers the radial share, so the pass may be the gap's. J25's seat rule (the capitellum's centre against the forearm axis, R52a) is not applied on the set: it reads −0.33 mm lateral, −1.3 SD, and fails. |
| `t5_head_travel_with_the_muscles_acting` (`kim2011` 1.17 ± 0.56 mm) | 0.41 / 0.60 mm FAIL | **1.04 / 1.02 mm** pass | The set's play is stage 4a's fit (0.60 mm, −45°), not J24's measured `oki2019` 0.4 mm. J24 showed that a fitted orbit passed Kim for the wrong reason (`the_seated_definition_carries_the_default_play…` fails on the set for the same reason). |

### 1.2 Measured regressions (the default passes, the set fails)

| # | Check | Set (band) | Group |
|---|---|---|---|
| 1 | `real_elbow_seating::radiocapitellar_gap_at_rest_against_lee` | 1.00 mm (≤ 0.55, `lee2016mra`) | A: the seat |
| 2 | `real_elbow_seating::capitellum_centre_against_the_forearm_axis_r52a` | −0.33 mm lateral, −1.3 SD (R52a +0.68 ± 0.77) | A |
| 3 | `real_elbow_round3::t1_dish_bearing_at_the_seat` (ignored rig) | 23.3° from the dish's middle at 7.8°, unloaded, with the play (≤ 20°) | A |
| 4 | `real_elbow_round3::t2_rotation_sweep_of_the_dish` (ignored rig) | 21.6° at 30°, +45°, with J24's play; the rest is found | A |
| 5 | `real_elbow::the_joint_stays_congruent_and_turns_about_one_axis_through_flexion` | the axis wanders more than measured | A |
| 6 | `real_elbow_round17::the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight` | meets at 0.0° (beyond −0.8°; `cdc-normal-rom`) | D: fossa (stage 4a, c) |
| 7 | `real_elbow::valgus_and_varus_laxity_compared_with_cadaver_measurements` | at 120° (`callaway1997`) | E: MCL (stage 4a, c) |
| 8 | `atlas_arm::the_triceps_lines_turn_the_elbow_as_murrays_ten_arms_do` | long 29.7, lateral 30.2 mm peak, above the arms' 28.0; medial 10.7–19.5 mm, below (`murray2002` Fig. 5) | C: triceps |
| 9 | `real_elbow_round19::the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest` | 2.009 N·m/rad, +2.79 SD (1.06 ± 0.34; `wiegner1986`, `howell1993`) | C (judged: the triceps's larger lever) |
| 10 | `atlas_forearm::the_biceps_supinates_as_schmidt_2019_measured` | +2.46 to +2.83 SD (`schmidt2019`) | B: biceps |
| 11 | `atlas_forearm::forearm_rotation_moment_arms_compared_with_measurements` | biceps long at 30° −12.8 mm (−6.6 to −8.7) | B |
| 12 | `atlas_forearm::wrist_moment_arms_compared_with_measurements` | ECU flexion −2.28 SD; APL flexion −2.09, deviation +2.77 | H: wrist paths |
| 13 | `atlas_forearm::fibre_lengths_compared_with_measurements` | −2.0 SD at 0° | H (judged: the carried slack lengths) |
| 14 | `nerves::ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` | 4.94 % (`mihata2025`) | G: nerve |
| 15 | `nerves::the_corrected_landmarks_lie_where_the_measurements_put_them` | the FDS arcade not 75 mm from the medial epicondyle | G |
| 16 | `atlas_shoulder::shoulder_moment_arms_compared_with_ackland_2008` | 9 flexion entries (`ackland2008`) | F: shoulder |
| 17 | `atlas_shoulder::shoulder_strength_compared_with_each_man_of_holzbaur_2007` | adduction 1.11 (`holzbaur2007mom`) | F |
| 18 | `atlas_shoulder::subacromial_space_with_the_moving_girdle` | 7.9 mm at 120° (`graichen1999`) | F |
| 19 | `atlas_shoulder::shoulder_fibre_lengths_with_the_moving_girdle` | supraspinatus | F |
| 20 | `atlas_shoulder::the_capsule_restrains_only_the_ends_of_the_range` | the posterior IGHL pulls 10.49 at mid-range | F |

- **Readings that move but keep their verdict.**
  - On both, these fail:
    - the relaxed rest: 51.3° on the default, 51.5° on the set (`wiegner1986` 73 ± 10°);
    - Murray's biceps peak: 105° and 109°;
    - Kahmann's T4k: 65.3 % (invalid) on the default, 22–31 % on the set from 100 to 600 N (39.0–75.4 %);
    - Markolf held / free: 67.7 / 80.6 % and 70.2 / 80.3 %;
    - Geyer: 4.63 and 5.62 mm (rigid);
    - the curl's overlap.
  - Roth's released secant (slides free) passes on the set (0.46), but its contacts are past their law's bound, so the rig stays invalid.
  - Shepard's gap closes at 82 N on the set (92 N on the default; 89 measured).
  - These pass on both:
    - `biewener2019`, within 0.1 mm;
    - Eckstein's T3o bracket, 6.7–11.5 % against 6.5–18.2 %;
    - Ettema's BR and ECRB lines.

### 1.3 The 75 newly failing workspace tests, by kind

| Kind | Count | Tests |
|---|---|---|
| Measured (section 1.2) | 18 | rows 1, 2, 5–20 |
| Lab and chapter quotes (model-own) | 31 | `biomech_labs` `arm.rs` (the elbow and wrist strength steps, the worked example, the weight curl's numbers), `arm_catchup` ×7, `arm_nerves` ×2, `arm_part` ×7, `arm_vessels` ×1, `joints.rs` ×9 (the labs' worked examples, bundle strains, the pinned openings, the five freedoms), `joints_ct_fit` |
| Lab layouts | 2 | `arm.rs::weight_curl_stays_in_view_…`, `arm_part::joint_levers_lays_its_chart_out_for_a_phone` |
| Model-own windows | 5 | `atlas_forearm::three_forearm_extensors_elbow_levers_are_the_models_own`, `atlas_shoulder::tendons_reckoned_at_slack_length_…` (section 3.1), `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_the_moving_girdle` (shoulder flexion ends 0.16° off, bound 0.1°; judged: the same biceps jump), `nerves::a_frictionless_bed_is_round_1`, `nerves::the_bed_reproduces_r23a_s_…` |
| Consistency failures | 3 | a, b: `the_whole_arm_moves_a_held_kilogram_to_a_target_pose` and `…_with_stretching_tendons`: the energy account misses by 6 mJ (the biceps's path jump, section 3.2); c: `tendon_friction_motion::friction_in_wrist_motions_with_a_held_weight` ("friction gave energy"; not traced) |
| Internal checks written for the atlas | 7 | `real_elbow::the_joint_surfaces_fit_the_atlas_humerus_…`, `real_elbow::flexion_moment_arms_match_the_hinged_arm`, `real_elbow_round4::the_seated_definition_carries_the_default_play…`, `real_elbow_round8` ×2 (windows set on the atlas, stage 4a), `real_elbow_seating::the_seated_elbow_moves_the_forearm…`, `carpus::the_joint_centres_…` |
| Carried constructions | 2 | `ligament_solids::every_contact_point_…` (the MCL's anterior bundle never meets the mean humerus; stage 4a, c), `carpus_round2::the_forms_of_the_wrist_side_by_side` (ECU's path `PointInside`) |
| Not valid on a variant | 7 | `bone_surfaces::the_drawn_ulna_…`, `labs::skeleton::bones…` (atlas OBJs), `bone_strain` ×3 (atlas OBJ sections, R18f's windows), `tissue_muscles::a_muscle_held_at_both_ends…`, `nerves::the_bed_moves_with_the_tissue_on_the_recorded_curl` (the atlas tissue on the mean bones) |

The two held-kilogram runs of rows a and b also miss their pinned activations and fibre work; they are counted once, under consistency failures. 18 + 31 + 2 + 5 + 3 + 7 + 2 + 7 = 75.

### 1.4 J28's variant, for comparison

J28 ran its own suite (`joints-j28.md` section 4). This round re-ran its three untraced behaviours and T2 only:
- the curl;
- the held arm;
- T2, which now **passes** at every play after the continuation fix (section 3.3);
- the held-kilogram runs: they fail only on their pinned values (ECRL 0.23 against 0.22; fibre work 12.50 against 11.92 J). Their energy account closes, and the turned ulna has no path jump in the motion.

## 2. Where the set stands, by part

| Part | Measured agreement on the set | State |
|---|---|---|
| Bones and axes | Bottlang's two axes, the signed forearm axis and the carrying angle all pass | Better than the atlas |
| Elbow seat and radial head | The gap, R52a, T1 and T2 bearing fail; Smithson and Kim pass for a possibly wrong reason | Stage 4a's seat, before J23–J25 |
| Olecranon and MCL | The olecranon stop at 0°; laxity at 120°; the anterior bundle never meets the humerus | Stage 4a (c), unchanged |
| Elbow muscles | Pinter passes; Murray's triceps and the stiffness fail; the biceps's peak 109° | E4's olecranon surface and stage 4b's shaft on the mean bones |
| Forearm rotation | Schmidt and the biceps's rotation lever fail | The mean radius's shaft cylinder (10.1 mm, from the carried contact area on a tuberosity that now faces its measured way) |
| Wrist | Loren's ECU passes; ECU and APL levers fail; ECU `PointInside` | Carried wrist paths |
| Nerve | The ulnar strain and the FDS arcade fail | Carried stations |
| Shoulder | 5 measured checks fail | Carried insertions and capsule ends |
| Tissue | Not built for the set (trial: section 4, item 9) | — |

## 3. The traces

### 3.1 The held arm (`atlas_shoulder::tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target`)

- **What the test is.** It shows the controller's error when it counts a stretched tendon's stretch as fibre length. Its window is the model's own (R26a onwards; re-pinned eight times).
- **Readings:**

| | Default | J28's variant | Set |
|---|---|---|---|
| Wrist deviation's largest stray (window 4.60–5.60°) | 5.32° | 5.75° | 4.45° |
| Wrist flexion at the end (window 0.46–1.46°) | 0.96° | 1.23° | 1.84° |
| The same run reckoned correctly: largest stray, end | 0.03° | 0.22°, 0.02° | energy account fails (section 3.2) |

- **Reading (judged).** The over-reckoning scales with the tension in the stretched wrist tendons. The turned forearm (the hand 44 mm lateral) and the set's longer forearm change the 1 kg's moments about the wrist, so the error changes size. It is not a fault; re-pin on adoption.

### 3.2 The weight curl (`biomech_labs` `arm.rs::weight_curl_gives_the_numbers_its_chapter_quotes`)

- **What stops.** Every step of the chapter completes on both variants. The stop J28 reported is step 7's last move (8.5 kg from 20° to 110° in 0.5 s), which the test asserts *does* stop, by design ("8.5 kg in 0.5 s … stopped at" < 0.1 s).
  - The default stops 8.1 N·m short.
  - J28's variant stops 8.3 N·m short.
  - The set stops 9.3 N·m short.
  - The assertion pins the default's 8.1, so the test fails on the quote only.
- **The other quotes move by model-own amounts.**
  - The weight is raised 0.386 m on the default, 0.389 on J28's variant and 0.388 on the set.
  - The fibre work is 10.90, 11.02 and 11.07 J.
- **The split** (new probe `crates/biomech_arm/examples/curl_start.rs`). The lab's start pose, its minimum-jerk move and the weight at `grip`; at 0.02 s and at the controller's look-ahead, 0.04 s:

| | Default | J28's variant | Set |
|---|---|---|---|
| Inertia about the elbow, with the weight (kg·m²) | 0.7874 | 0.7997 | 0.8293 |
| Gravity's moment at 20° (N·m) | 11.73 | 11.80 | 11.99 |
| Flexors' isometric strength, fully active (N·m) | 27.76 | 28.13 | 28.03 |
| Biceps long lever at 20°, palm up (mm; `elbow_levers`) | 18.13 | 18.65 | 18.79 |
| Brachialis / brachioradialis at 20° (mm) | 15.48 / 14.04 | 15.52 / 14.01 | 15.47 / 15.08 |
| At 0.04 s: asked (inertia and gravity) less 0.96 of the strength (N·m) | 3.33 | 3.34 | 4.36 |
| The lab's shortfall (N·m) | 8.1 | 8.3 | 9.3 |

- **Reading (derived).** On the set, the asked-for moment rises by 1.0 N·m, mostly from the inertia (+5.3 %: the grip lies further from the elbow on the longer mean forearm). The flexors' strength and their levers near the start do not fall. On J28's variant the probe's difference is 0.01 N·m against the lab's 0.2. The rest is the controller's tracking correction and force–velocity, which the probe leaves out. It is model-own; re-pin on adoption.
- **The path jump** (new probe `crates/biomech_arm/examples/path_jumps.rs`). The set's three held-kilogram runs fail their energy account by 6 mJ (11.507 J gained against 12.369 − 0.868 J). The forearm's pronation error kicks from 0.16° to 0.58° at 0.70 s.
  - The probe reads every muscle's path length along the run's planned motion at 1 ms steps. On the set, biceps long's length jumps **+3.16 mm** at 0.739 s and biceps short's **+1.97 mm** at 0.671 s (elbow about 37–40°, pronation 13–15°).
  - The default and J28's variant have no jump along this motion.
  - Removing the radius shaft cylinder's ends, or the cylinder, removes the jump. A cylinder sized from the bone (8.4 mm in place of 10.1) only halves it. So the cause is the finite cylinder's rule (`biomech::wrap::around_cylinder`): a path that would touch the surface beyond an end is "left straight", which is discontinuous where the contact crosses the end.
  - The grid sweep (`path_jumps <arm.json> grid`: elbow 0–140° in 0.1° steps, pronation −80° to +80° in 10° steps) finds the **default** jumping too: biceps long +6.1 mm at 25.1° (pronation +70°) and +7.4 mm at 27.1° (+80°). On the set both heads jump at every pronation from −30° to +80°, up to 16.8 mm (+80°, 54.8°).
  - No default test crosses the jump. It is a model fault in the default, not fixed here (no default change this round). It is blocker 2, which touches the default.

### 3.3 The lost rest pose (`real_elbow_round3::t2_rotation_sweep_of_the_dish`)

New ignored diagnostic `real_elbow_round3::t2_rest_pose_traced_om5`. For each play and each rest that T2 asks for, it reaches the rest five ways:
- T2's flexion steps of at most 15°;
- 5° steps;
- 1° steps;
- turned from neutral;
- 15° steps with 4,000 iterations.

| | J28's variant, J24's play, 30° / 90°, +45° | Default, all plays |
|---|---|---|
| 15° steps (T2's own) | **lost at 15°**: 3.78 × 10⁻⁹ J after 400 iterations (tolerance 10⁻⁹) | found everywhere |
| 5°, 1°, from neutral, 4,000 iterations | found, the same rest (radiocapitellar gap +0.09 / +0.27 mm) | 1° steps lost at 11° for five plays (1.0–3.8 × 10⁻⁹ J); the rest found by every other path |

- **Reading.** The joint has a rest there; the search stalls just above its tolerance. The stall shows on the atlas elbow too, so it is the search's, not the turned ulna's.
- **Fix (constructed, test harness only).** `rest` now splits a step whose search runs out into thirds, recursively, down to steps under 1° (`rest_step`). No tolerance or band changed. A step that settles is not split, so every rest T2 found before is the same, and the default's T2 output is unchanged.
- **Confirming run.** With the fix, J28's variant passes T2 at every play (J24's play: bearing at 100 N 8.7° at 30°, +45°; pronated area 23 against supinated 2 mm²).
- **The set** finds every rest too. It fails T2 on the bearing at 30°, +45° (21.6° unloaded against ≤ 20°), a measured-criterion regression of group A.
- **Not changed:** the static solver (`biomech::joint::statics`), whose 400-iteration stall at 1–4 × 10⁻⁹ J is a finding for the joints lane. Six other rigs' `rest` helpers have the same 15° continuation; none failed in these runs.

## 4. What still blocks the set

Sizes: **S** is under a round; **M** is one round; **L** is more than one round or needs research first. Ordered so that each item's re-measurement is not undone by a later one.

| # | Blocker | Fails it clears | Size | Notes |
|---|---|---|---|---|
| 1 | **The elbow's seat rules on the set:** J23's dish from measured depth and diameter, J24's `oki2019` head offset (0.4 mm) in place of stage 4a's fitted 0.60 mm / −45°, J25's seat at R52a, then the rig fits again | rows 1–5; decides whether Smithson's and Kim's passes are real; T4k and Markolf re-read | M | The builder rules exist; the variant's `elbow-spec.toml` override and its contact fits (`ownmesh4/`) need re-running in order |
| 2 | **The biceps's radius shaft:** a wrap end that hands the path on smoothly (or overlapping wraps in turn, E4's open item), then the set's shaft size against Schmidt | the path jump in the default and the set; rows 10, 11; the energy account (a, b) | M | Shared wrap code: it changes the default's biceps in strong pronation, so it needs a default confirming run (tissue round 22 has now recorded the curl, `d4559876`) |
| 3 | **The triceps on the mean olecranon:** E4's ulna-fixed surface re-read on the mean ulna (the mean olecranon is not the atlas's −3.9 SD one) against Murray's ten arms; then the stiffness | rows 8, 9 | S–M | E4's rule and digitised curves exist |
| 4 | **The wrist paths of APL and ECU** on the mean radius and ulna | rows 12, 13; the forms test's `PointInside`; possibly the friction test (c) | S–M | Stage 4a's b-out items |
| 5 | **The ulnar nerve's stations** by a measured rule from the mean bones' landmarks | rows 14, 15 | S | The default's corrected-landmark rule exists |
| 6 | **The MCL's anterior bundle** on the mean humerus | row 7; the contact-point check | M | Stage 4a (c); the ligament lane |
| 7 | **The olecranon fossa** of the mean humerus | row 6; T4k | M | Needs a fossa depth measurement (stage 4a; data request) |
| 8 | **The shoulder's insertions and capsule**: the cuff, pectoralis major and latissimus insertions and the capsule's humeral ends, placed by measured sites as `sites.rs` does for the elbow | rows 16–20 | L | Needs an R44a-like research lane for the shoulder's footprints, by sex, then the build |
| 9 | **The tissue on the mean bones**: `tissue.json`, `tissue-forearm.json` and the volume surfaces; tissue lane S1's fits (binding reach, origin patches, bone contact); brachialis bound over its measured footprint | the 2 tissue tests; the nerve bed | L | Trial here: with `own_tissue = true` the set's `tissue.json` builds in 2 min 47 s (325 MB). Its overlap step moves brachioradialis 9.5 mm on average (3.6 on the atlas) and leaves pronator teres 5.68 mm into a neighbour (1.29). Not committed; the scratch variant was removed |
| 10 | **The switch-over:** the curl re-recorded on the set (tissue round 22 recorded it on the atlas); about 40 quotes and windows re-pinned; the 7 atlas-only checks and 7 OBJ- or tissue-reading tests made variant-aware | the rest of section 1.3 | M | A book pass |

## 5. Recommendation

- **Adopt the set as the default: yes, but not now (judged).**
  - **What it gains, by measurement:** it removes three counted failures (Bottlang's humeral axis, the signed forearm axis, the ulnar diaphysis) and the carrying angle's failure, and adds Pinter's shape and Loren's ECU.
  - **What it costs today:** 18 measured checks and 2 rig criteria the default passes. None of them is a default fault pass made honest. They are carried atlas geometry (groups B, C, F, G, H) or rules the elbow rounds built after stage 4a and never re-applied on the set (group A).
  - **Fault passes don't count.** Smithson's and Kim's passes on the set are not counted until blocker 1.
- **When.**
  1. Blockers 1, 3, 4 and 5. They touch only the variant.
  2. Blocker 2, a shared wrap change, with a default confirming run (tissue round 22 has recorded, so it no longer waits).
  3. Blockers 6 and 7.
  4. Blocker 8, the largest.
  5. Then one switch-over round (9 and 10) that makes the set the default, rebuilds the tissue and re-records the curl. That round should start with a full suite like this one, with fewer measured failures on the set than on the default and none that the default passes for a measured reason.
- **J28's variant:** keep it staged as the carrying angle's reference; retire it with the switch.
- **Owner question (genuine trade-off).** Once blockers 1–7 are done, should the set become the default while the shoulder still carries the atlas's insertions? It would accept five measured shoulder failures for a few rounds in exchange for the measured bones, axes and carrying angle. Or should the switch wait for the shoulder's measured insertions (blocker 8, a research lane first)? Recommended: wait. The shoulder failures are not fault passes on the default, and "research beats the atlas" is better served by measuring the footprints than by carrying them.

## 6. Checks

Sections 1–3 were measured at `bbf0dd3d` (J28). `feature/accurate-arm-baseline` then moved to `d4559876` (tissue round 22, hand round H2w). It was merged (conflicts in the ledger and data requests only, both sides kept), and every check below was run again on the merge. The variant was rebuilt first.

| Check | Before the merge | After the merge |
|---|---|---|
| Workspace, default (`runs.sh off`) | 1,567 passed, 55 failed, 150 ignored | **1,569 passed, 56 failed, 151 ignored** |
| Workspace, the set (`VARIANT=mean-bones runs.sh on`) | 1,497 / 125 / 150 | **1,501 / 124 / 151** |
| Verdicts, default → set | 75 pass → fail, 5 fail → pass | **73 pass → fail, 5 fail → pass** |
| Rigs / seating / levers, default | 46 / 23; 4 / 5; 1 / 1 | the same |
| Rigs / seating / levers, the set | 36 / 33; 6 / 3; 0 / 2 | the same verdicts |
| `arm_builder --check`, `--volume --check` | pass | pass |
| `KENOMA_VARIANTS=mean-bones arm_builder --variants`; `collect_fits.py --check` | pass | pass |
| clippy (`--workspace --all-targets -D warnings`) | clean (`biomech_arm`, all targets) | clean |
| `sources.py check` | 2,642 ok | 2,642 ok |
| `./book/build.sh` | built | built |
| `node tools/labcheck/labcheck.mjs` | 113, 0 failed | 113, 0 failed |

- **What the merge changed.**
  - The default's new failure, `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`, comes from tissue round 22. That round's report expects 56 failures.
  - The new tests are tissue round 22's and H2w's.
  - Against the default, two of section 1.3's "not valid on a variant" tests leave the list:
    - `bone_strain::the_joined_frame_bends_the_forearm_bones` now passes on the set;
    - the tissue test now fails on both.
  - The 18 measured regressions and the 5 gains are unchanged.
- **The default's 56 failures** are the base's: J28's 55 and tissue round 22's one. This round adds none (its harness change leaves the default's T2 unchanged).
- **Proofs** were not touched.

## 7. Data requests (`data-requests.md` 1.OM5; listed, never sent)

- The rotator cuff's, pectoralis major's and latissimus dorsi's humeral footprints, measured from bony landmarks, by sex (literature search). Blocker 8.
- The olecranon fossa's depth on CT, by sex (stage 4a's request, kept). Blocker 7.
- The biceps tendon's course round the radius in pronation (MRI or cadaver), to judge where a shaft wrap should hand the path on. Blocker 2.

## Sources

No new registry entries. Used, as registered:
- `multis-simtk`, `bottlang2000`, `vanroy2005`;
- `pinter2010`, `loren1996`, `smithson2021`, `kim2011`, `oki2019`, `lee2016mra`, `cdc-normal-rom`, `callaway1997`;
- `murray2002`, `wiegner1986`, `howell1993`, `schmidt2019`, `mihata2025`;
- `ackland2008`, `holzbaur2007mom`, `graichen1999`, `kahmann2023`, `markolf1998`, `shepard2001jor`, `roth2021`, `geyer2025`, `biewener2019`, `eckstein1993`.
