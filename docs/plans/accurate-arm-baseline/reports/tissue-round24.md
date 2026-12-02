# Tissue round 24: ECRB in the default tissue arm, the fibres reckoned at the target's speed by default, the curl re-recorded

Lane T, 2026-12-01, a defaults slice. Base `feature/accurate-arm-baseline` at `b2de9049` (tissue round 22 merged),
merged at the end with `da69f46c` (own-mesh stage 5, the T2 rest probes, R54a, ST7) and then `c8d67ea4` (GPU3,
own-mesh stages 6 and 7). The lead's decisions, under the
standing rule that every real part ends up on by default and a toggle only stages it until it is validated:

1. make extensor carpi radialis brevis (ECRB) part of the default tissue arm, with every reader of the default tissue;
2. make `Tracking::fibres_at_the_target_speed` (hand round H2t) the controller's default, re-pin model-own quotes only
   and re-run every measured test it touches;
3. re-record the default curl once, with both changes, and meet all its checks;
4. run the full workspace and name every verdict change, the failure list printed by name before and after.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/t24/`, not committed).
*Derived* says how it was got. **(judgement)** marks a choice no measurement decides. Registry ids are in
`reference/sources/`.

**Terms.** *ECRB*, *ECRL*: extensor carpi radialis brevis and longus. *BL*, *BS*, *BA*, *BR*: the long and short
heads of biceps, brachialis, brachioradialis. *Kept pair*: two bodies the curl keeps apart by contact. *Model-own*: a
pinned value the model produced, with no measurement behind it.

**Power and load.** 45 W throughout, on a shared machine (another repository's builds and two other lanes' runs
beside this one; load 8–12 on 24 threads, the curl's process at about 4 of its 8 threads). cargo `-j 2`, `nice -n 10`,
one build, test or long run at a time, measure profile only. Costs are compared by counts; wall times are for the
record.

## Summary

| Step | Outcome |
|---|---|
| Base failure list, by name | **1,571 passed, 56 failed, 150 ignored** on `b2de9049`, the 56 named in section 6. |
| 1. ECRB on by default | **Done.** `tissue-forearm-spec.toml` marks it `on_by_default`; the builder writes `on_by_default` into `tissue-forearm.json` (the body itself byte for byte T22's); `TissueDefinition::atlas()` is `tissue.json`'s nine bodies with the forearm bodies on by default and their pair law. Every reader of the default tissue reads `atlas()`, so all take it; their model-own pins re-pinned (section 4). |
| 2. Fibres at the target's speed by default | **Done.** `Tracking::critically_damped` sets it; `with_fibres_at_the_joint_speed()` restores the earlier reckoning. **No measured test regressed**: no measured verdict changed, and the failing measured tests that use the controller print the same values or values that moved by less than their quoted digits (section 3). |
| 3. Default curl re-recorded | **MET, every check**, on the CPU: 0.09° off at the end (peak 110.1°), stray 1.20° from the move's start (1.38° in the lead-in); contact 0.40 mm into bone, 0.68 mm between kept pairs, 0.70 mm surfaces' overlap (ECRL in ECRB at 1.25 s), all under 1 mm; work balanced to +0.0001 J; **the energy ledger closes**: residual −0.317 J, the unbalanced forces' work (+0.317 J) to the printed digits (confirming run with `ledger`, the recording bit for bit the same). 18,166 iterations (T22's D: 19,602). **BA/BL 1.31, BR/BL 0.76** (T22: 1.31, 0.76). Relaxed triceps: lateral **46.3 N** (its line 9.5 N; T22 42.5 N), long 9.8 N (5.7), medial 7.3 N (6.1). |
| 4. Workspace, verdicts by name | **The same 56 failures by name before and after** (base 1,571 / 56 / 150; final 1,573 / 56 / 151; after the second merge 1,582 / 60 / 151, the four new failures the merged lanes' own new tests). Seven tests passed, failed with the changes and passed again after model-own re-pins; one renamed; the merge brought two new passes and one new ignored (section 6). |
| Checks | `arm_builder --check` and `--volume --check` pass; `sources.py check` 2,651 ok; clippy (`biomech`, `biomech_arm`, `arm_builder`, `biomech_labs`, `kenoma_desktop`, all targets, `-D warnings`) clean; rustfmt clean on every file this round changed (four files of the base are not, untouched); book built; labcheck 113 laboratories, 0 failed; all re-run after the second merge with the same results. Proofs not touched. |

## 1. ECRB in the default tissue arm (decision 1)

**How (judgement: the cheaper of T22's two routes).** T22 named two ways: commit ECRB into `tissue.json` (the
builder's relaxation would then take it in and rebuild every committed shape) or add it where the default is read.
This round takes the second, so that the default arm is exactly the model T22's two ECRB curls (E and F) validated:
the nine bodies as committed, and ECRB's body as built in tissue round 21 (pushed out of the nine, which keep their
shapes). The regenerated `tissue-forearm.json` differs from T22's only by the new `on_by_default` list.

- `models/arm/tissue-forearm-spec.toml`: ECRB `on_by_default = true`, with a note of why (T22's two curls, Ettema's
  three arms, the volumes kept).
- `arm_builder` (`tissue_forearm.rs`): writes the spec's flag into `tissue-forearm.json` as `on_by_default`, and the
  report says "On by default" (`tissue-forearm-report.md`). `arm_builder --check` passes.
- `biomech_arm::tissue_definition`: `StagedBodies::on_by_default`; `ATLAS_FOREARM_JSON` (compiled in, as
  `tissue.json` is); `TissueDefinition::atlas()` is `tissue.json` with the forearm bodies on by default and their
  pairs' interface laws (ECRB under ECRL, the loose-tissue sliding law of `tissue-interfaces.toml`'s rule 5).
- `TissueDefinition::with_staged` now **replaces** a body or a pair's law already present (it would have failed
  as a duplicate), so `TISSUE_FOREARM=extensor_carpi_radialis_brevis` (or `all`) changes nothing, and
  `TISSUE_FOREARM_JSON` still measures another file's body. Tested in
  `the_tissue_definition_belongs_to_the_arm` (asking again for a default body leaves the definition equal).
- **The readers.** Every reader of the default tissue goes through `atlas()`: the curl and its line model, the
  recording and the desktop replay, the curl export, the nerves' embedding, the bone surfaces, the stress files, the
  bone strain, the veins' default path, the probe and passive-range tests, and the five laboratories
  (`beside-the-bodies`, `elbow-set-sizes`, the remesh, the sliding strips and muscle anatomy). Each takes ECRB with no
  change of its own; what changed is their model-own pins and wording (section 4) and the chapters (section 7).
  The remesh, sliding-strips and anatomy laboratories read one body or the constants, so their numbers did not move.
- **Not changed (reported):** the labelled volume's bodies (`tissue-volume.json`, `TISSUE_PATH=surfaces=volume`)
  keep nine: ECRB's body is pushed out of the atlas bodies, not the volume's, whose ECRL is another surface. The
  builder's variants (`--variants`) write their own nine-body `tissue.json` and stay without it (owner question 1).

**Measured as built** (the curl's opening print): ten bodies on 8 mm cubes (ECRB on its own 3 mm), 8,472 nodes, 4,699
cubes, 10,289 surface vertices; 45 pairs kept apart; one group; as built 0.23 mm into bone and 1.14 mm between kept
pairs outside the attachment zones (brachialis in pronator teres, T22's coarse-triangle reading, gone after the first
balance).

**Volumes.** The default tissue now stands for 713.3 cm³ of muscle (694.3 + ECRB's whole-muscle 18.96 cm³; its belly
surface, cut short of its tendon, encloses 18.35). ECRL keeps its committed 32.9 cm³.

## 2. The fibres at the target's speed by default (decision 2)

- `biomech::task::Tracking::critically_damped` sets `fibres_at_the_target_speed: true`;
  `Tracking::with_fibres_at_the_joint_speed()` gives the earlier reckoning back. The field's and the module's notes
  give the reason (H2t: reckoned at the joint's predicted speed the controller cancels the fibres' force-velocity
  damping of the error one horizon late, an unseen inertia `b T`, about four times wrist deviation's own).
- Along the target and in a held pose the reckoning is unchanged; only motion off the target differs.
- Every controller built from `critically_damped` takes it: the tissue curl's (`tissue_elbow`), the line curls of
  `atlas_lift`, `real_elbow`, `grasp`, `hand_h2_curl`, `tendon_friction_motion`, `flexor_sharing`, and the
  laboratories `weight-curl`, `reach-task` and `real-elbow`. `atlas_shoulder`'s whole-arm runs already asked for it.
- The focused test `fibres_reckoned_at_the_target_speed_leave_their_damping_of_the_error` (`biomech/tests/task.rs`)
  now also checks that the default is on and that the two builders undo each other; passes.

## 3. The measured tests the controller touches (decision 2's re-run)

Every measured test whose controller moves off its target was run in the workspace before and after (logs
`ws-base.log`, `ws-1.log`); the failing ones' printed values were compared line by line (*measured*):

| Test | Before | After | Verdict |
|---|---|---|---|
| `atlas_shoulder`'s three held-kilogram runs (rigid, stretchy, moving girdle) | pass | pass (they used the option since H2t) | unchanged |
| `atlas_lift`, `grasp` (the 2 kg curls held by friction), `tendon_friction_motion` | pass | pass | unchanged |
| `flexor_sharing`'s four (`naito1998`, `grinspan2023`) | fail | fail, every printed value the same (a held posture: the reckoning is the same there) | unchanged |
| `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` | fails on the cartilage's overlap, 25.962 % past the contact law's 25 % (J21, a model limit) | after the re-pin below, fails on the same, 25.963 % | unchanged |
| `real_elbow`'s ligament surveys, `joints::the_real_elbow_agrees…`, `joints::valgus_stiffness…` | fail | fail, same values (held poses) | unchanged |
| `hand_h2_grip`'s nine, `hand_h2`, `grasp`'s two failing | fail | fail, same values (static LPs); `the_grip_on_a_two_bar_dynamometer…`'s count of LP answers checked differs (5,165 → 5,122), its measured values not | unchanged |
| The 2 kg tissue curl | met (T22's D) | met (section 5) | unchanged |

Model-own values that moved, re-pinned with comments (none is compared with a measurement):
- `real_elbow` curl: the largest departure from the wanted bend 0.023° → **0.022°** (hinged arm) and 0.020° → **0.019°**
  (real elbow); time steps 881 → **886** and 1,980 → **1,965**; every other quote unchanged to its digits.
- `weight-curl` laboratory, the fast lift: damping loss 1.43 → **1.42 J**, largest distance 0.50° → **0.48°**.
- `reach-task` laboratory, the fast lift: largest distance 0.34° → **0.33°**.

**Not re-run:** `hand_h2_curl::the_arm_curls_eight_and_a_half_kilograms_on_either_hand` (ignored, about 17 hours;
H2w found it stopping at its start, which a change of the fibres' speed off the target cannot move before the first
step; **judgement**); the veins' and soft tissue's ignored tissue-elbow measurements (not tests of the controller,
and hours each).

## 4. The readers' model-own pins (decision 1)

| Test | Pin | Before → after |
|---|---|---|
| `tissue_muscles::the_tissue_definition_belongs_to_the_arm` | bodies; total volume; a cut body's enclosed volume (its stored volume is the whole muscle's, which sets its peak force; the belly short of its junction encloses less) | 9 → **10**; 694.3 → **713.3 cm³**; new: ECRB is tenth, one interface law, `on_by_default`, `with_staged` idempotent |
| `tissue_muscles::the_bodies_build_the_same_way_every_time` | bodies; a body held by a tendon of origin has no bound origin nodes, and one cut at its junction no bound insertion nodes | 9 → **10** (8,472 nodes, 45 pairs) |
| `tissue_lift::the_line_muscles_beside_the_bodies_are_the_forearms_muscles_without_bodies` | ECRB among the lines; count | removed; **21** (pinned) |
| `arm_catchup::beside_the_bodies_reproduces_the_worked_example` | the bodies' and lines' bending moments at 110° and 20° | 57.2 / 7.3 → **58.1 / 6.4 N·m**; 25.6 / 2.6 → **25.9 / 2.3 N·m** (ECRB's moment moves from the lines to the bodies; the sum is unchanged) |
| `arm_catchup::the_two_groups_share_no_muscle_and_the_lines_are_the_forearms` | the summary's counts | 9 and 22 → **10 and 21** |
| `replay::the_committed_curl_opens_with_its_ten_bodies_and_the_forearm_following_the_elbow` (renamed from `…its_nine_muscles…`) | bodies in the committed recording | 9 → **10** |

## 5. The default curl re-recorded (decision 3)

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near`, `TISSUE_VERBOSE=1`,
`RAYON_NUM_THREADS=8`, on the CPU, commit `49c1a084` (both changes, on `b2de9049`). It wrote
`models/arm/recordings/elbow-curl.kenrun` (35 frames, 10,289 vertices, 2,174,358 bytes). The GPU was not used.
ST7 (merged after) changed the interface code only behind an opt-in that is off by default (`SharedInterface::folds`;
the default block is computed in the same order), so the recording stands on the merged base.

*Measured*, against T22's recording D (same base but for this round's two changes) and T22's ECRB run E (ECRB staged,
the earlier controller):

| | T22 D (recorded, nine bodies) | T22 E (ECRB, joint-speed fibres) | **T24 (recorded)** |
|---|---|---|---|
| claim | MET, 0.08° off, peak 110.3° | MET, 0.12° off, peak 110.3° | **MET, 0.09° off, peak 110.1°** |
| stray: lead-in; from the move's start | 1.38°; 1.48° | 1.42°; 1.23° | **1.38°; 1.20°** |
| into bone; between kept pairs; surfaces' overlap (limit 1 mm) | 0.39; 0.40; 0.39 mm | 0.40; 0.69; 0.72 mm (ECRL in ECRB) | **0.40; 0.68; 0.70 mm** (brachialis in the humerus at 0.28 s; ECRL in ECRB at 1.25 s) |
| iterations; searches | 19,602; 1,055 | 18,905; 1,116 | **18,166; 1,027** |
| assemblies; factorisations | 20,657; 42,782 | 20,021; 42,033 | 19,193; 40,081 |
| line-search trials (as printed) | 63,251 | 61,461 | 64,570 |
| steps' wall time (45 W, contended) | 7,666 s | 12,466 s | 11,149 s (32.8 s a step); whole run 11,798 s |
| model-error estimate at 1.70 s | −15.3 N·m | −15.4 N·m | **−14.7 N·m** |
| end activation: BL, BS, BA, BR, PT, ECRL | 0.373, 0.231, 0.489, 0.284, 0.082, 0.139 | – | **0.363, 0.224, 0.475, 0.277, 0.080, 0.135** |
| end ratios BA/BL; BR/BL (*derived*) | 1.31; 0.76 | – | **1.31; 0.76** |
| end pull: brachialis; BL | 152.7; 72.8 N | – | 159.1; 66.9 N |
| ECRB at the end: activation, body pull (its line in the same state) | – (line 0.016) | 0.035, 6.0 N (5.9) | **0.034, 6.0 N (5.7)** |
| relaxed triceps at the end: lateral; long; medial (lines) | 42.5 (9.5); 9.8 (5.7); 7.6 (6.1) N | lateral 41.2 (9.5) N | **46.3 (9.5); 9.8 (5.7); 7.3 (6.1) N** |
| work: tissue on the skeleton; line muscles; damping; skeleton gained (unaccounted) | 10.385; 0.732; –; 10.416 J (+0.0001) | 10.428; 0.673; –; 10.402 J (+0.0000) | **10.449; 0.648; 0.699; 10.398 J (+0.0001)** |
| energy ledger (`TISSUE_PATH=near,ledger`): muscles in; bones (bound); elastic; numerical loss; **residual** | not run | not run | +13.453; −10.994; +1.495; +0.882 J; **−0.317 J** (unbalanced forces +0.317 J) |

- **Every check is met.** The motion (0.09° off, stray 1.20°), the contacts (all under 1 mm), the work balance
  (+0.0001 J of 10.4 J) and the energy ledger. The ledger is kept only when `TISSUE_PATH` names `ledger`, so the curl
  was run a second time with `TISSUE_PATH=near,ledger` to a scratch file (`TISSUE_RECORDING_OUT`; 11,847 s): the
  recording it wrote is **byte for byte the committed one** and every count is the same, so keeping the books does
  not move the path and the second run confirms the first (it is deterministic, as T22 found). Over 390 steps: in,
  muscles +13.453 J, bones through the bound nodes −10.994 J, bones by contact +0.199 J, contact updates +0.391 J;
  changes, kinetic +0.003, elastic +1.495, contact −0.028, gravitational +0.129 J; lost, viscous 0.051 J, numerical
  +0.882 J (inertia +0.135, elastic −0.050, contact +0.797). The residual, −0.317 J, is the work of the force each
  search leaves unbalanced (+0.317 J), as the ledger defines it: the books close. It is larger than GPU2's CPU runs'
  (−0.128 and −0.139 J, on an earlier base, nine bodies); the new body's 3 mm cubes are where a search's stopping
  tolerance leaves more force per joule (**judgement**, not traced). The deepest overlap is again ECRL in ECRB, as in T22's E and F, 0.70 against their 0.72 mm.
- **The ratios.** BA/BL 1.31 and BR/BL 0.76, as in T22's D: neither ECRB's body nor the fibres' speed moves the
  flexors' shares at the end of the hold, where the arm is still and the two reckonings agree. They are the line
  controller's (T22 section 4.1), not a measured test; LS1's tests are unchanged (section 3).
- **The triceps.** The relaxed lateral head pulls 46.3 N at the end, against its line's 9.5 N; 42.5 N in D, 41.2 N in
  E. Split by T22's count (*derived*): active fibres 6.3 N (activation 0.010), passive fibres 7.3 N (4.1 N on the
  extrapolated curve, 3.3 % of its volume beyond l 1.344, longest l 1.785); the rest, about 33 N, is its ground
  substance, tendon cubes and the contacts and interfaces around it. Over the six runs of nearly one model (T22's
  A–E and this) the end pull is 20.6–46.9 N: the path's sensitivity T22 named, not a change this round made
  (**judgement**).
- **The contacts against T22's recording.** Into bone unchanged (0.39 → 0.40 mm). Between kept pairs and the surfaces'
  overlap rise from 0.40 / 0.39 to 0.68 / 0.70 mm: the new pair, ECRL in ECRB, where the sliding interface holds the
  two extensors; every other pair stays at T22's level (brachialis in the humerus is the deepest bone reading).
- **Cost by counts.** Against D: iterations −7 %, searches −3 %, assemblies −7 %, factorisations −6 %, line-search
  trials +2 %, though the new body brings 2,049 of the 8,472 nodes (a quarter more unknowns). Against E (the same ten
  bodies, the earlier controller): iterations −4 %, factorisations −5 %. The wall time per iteration is the
  machine's contention and the larger system, not compared (45 W, other builds beside it).
- **Bodies beyond the passive curve's measured range at the end** (*measured*, T22's flags): every body has some;
  pronator teres 20.7 % of its volume (T22 22.4 %), ECRL 12.0 %, brachioradialis 11.5 %, ECRB 0.6 % (longest l 1.69;
  0.1 N of its passive force extrapolated).
- **The forearm and wrist.** The 21 line muscles' elbow moment from the move's start: −0.12 to +0.70 N·m, their moment
  about the held forearm rotation −0.17 to +0.48 N·m (supinator up to −0.40 N·m). The held wrist carries at most
  0.74 N·m of flexion and 0.35 N·m of deviation from the move's start.

## 6. The workspace, by name (decision 4)

`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast -- --test-threads=4`, `-j 2`,
each run's results parsed by name (binary and test) into a list (`target/t24/*-results.tsv`).

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| Base `b2de9049` (before any change) | 1,571 | 56 | 150 |
| After the two changes, before the re-record (`49c1a084`, `ws-1`) | 1,564 | 63 | 150 |
| **Final** (re-pins, the new recording, merged with `da69f46c`) | **1,573** | **56** | **151** |
| After merging `c8d67ea4` (GPU3, own-mesh stages 6–7) | 1,582 | 60 | 151 |

**The 56 failures are the same 56 tests, by name, before and after.** Every verdict change, named:
- *This round, during the work (`ws-1`, all fixed by model-own re-pins, section 4; none measured):*
  `arm::weight_curl_gives_the_numbers_its_chapter_quotes`, `arm_catchup::beside_the_bodies_reproduces_the_worked_example`,
  `arm_catchup::the_two_groups_share_no_muscle_and_the_lines_are_the_forearms`,
  `muscle_leverage::reach_lab_gives_the_numbers_its_chapter_quotes`,
  `tissue_lift::the_line_muscles_beside_the_bodies_are_the_forearms_muscles_without_bodies`,
  `tissue_muscles::the_bodies_build_the_same_way_every_time`, `tissue_muscles::the_tissue_definition_belongs_to_the_arm`:
  each **pass → fail → pass**.
- *Renamed (this round):* `replay::the_committed_curl_opens_with_its_nine_muscles_and_the_forearm_following_the_elbow` →
  `replay::the_committed_curl_opens_with_its_ten_bodies_and_the_forearm_following_the_elbow`; passes before and after.
- *From the merge (`da69f46c`), not this round:* new and passing `soft_tissue_probe::multis_probe_faces_are_smooth_and_hold_the_measured_chord`
  and `tissue_interface::a_tied_point_over_a_fold_is_held_by_the_folds_stiffness` (ST7); new and ignored
  `real_elbow_round3::t2_rest_pose_traced_om5` (own-mesh stage 5's probe).
- *From the second merge (`c8d67ea4`), not this round:* new and failing
  `atlas_forearm::the_biceps_path_length_is_continuous_past_the_radius_shafts_end` (own-mesh stage 6; its rim rule is
  staged off), `shoulder_sites::shoulder_insertion_distances_against_moatshe_2018`,
  `shoulder_sites::shoulder_origins_against_the_delft_deposit_r54a`,
  `shoulder_sites::shoulder_shaft_insertions_against_the_delft_deposit_r54a` (own-mesh stage 7, staged sites); new
  and passing `shoulder_sites::inferior_glenohumeral_band_lengths_against_nourissat_2024`, GPU3's
  `cholesky::a_single_factor_refined_in_double_solves_as_the_double_one`, `direct::tests::an_analysis_matches_only_its_own_fixed_pattern`,
  `direct::condition::tests::the_estimate_finds_a_diagonal_matrix_s_condition`, three `wrap` rim tests and two
  `arm_builder::sites` tests. The 56 earlier failures print the same after it (line numbers aside). GPU3 and stage 6
  leave the CPU curl's path and the default arm as they were (their ledgers: 28 state files byte for byte; `rims`
  off), so the recording stands.
- *Within the failing tests, printed values that moved:* `real_elbow::the_real_elbow_curls_the_weight…` (section 3:
  model-own quotes re-pinned; it still fails on the cartilage's overlap, 25.9620 → 25.9626 %, past the contact law's
  chosen 25 %); `soft_tissue_probe::the_probe_section_matches_each_sites_measured_compliance` (ST7's merged changes:
  now outside only on LA_A's uncounted floor; LA_P 398.3 → 351.0 mm/MPa, inside); `hand_h2_grip::the_grip_on_a_two_bar_dynamometer…`'s
  count of LP answers checked (5,165 → 5,104; its measured values the same). Every other failing test prints the same.
- T22's untraced failure: the base's list by name is the one below; T22's own "one failure and two passes not traced
  by name" lay before it and are not reconstructed here.

**The 56 failures, by name (base and final alike):**

- `arm_catchup`: `grip_strength_against_measurement_and_the_flexed_wrist`
- `arm_part`: `joint_levers_compares_elbow_peaks_with_murray_2002`
- `atlas_arm`: `elbow_extension_torque_angle_shape_compared_with_pinter_2010`, `elbow_flexion_torque_angle_shape_compared_with_pinter_2010`, `elbow_moment_arms_compared_with_murray_2002`, `elbow_strength_compared_with_frey_law_2012`
- `atlas_forearm`: `fibre_lengths_stay_within_reach_over_the_ranges_of_motion`, `the_ecu_line_turns_the_elbow_as_ettemas_three_arms_do`, `the_fcr_line_turns_the_elbow_as_ettemas_three_arms_do`, `the_fcu_line_turns_the_elbow_as_ettemas_three_arms_do`, `the_pronator_teres_line_turns_the_elbow_as_ettemas_three_arms_do`, `wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges`, `wrist_deviation_strength_compared_with_delp_1996_in_its_posture`, `wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean`, `wrist_strength_compared_with_every_isometric_study_of_men`, `wrist_strength_compared_with_measurements`
- `atlas_shoulder`: `shoulder_fibre_lengths_over_the_ranges_of_motion`
- `carpus_round4`: `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996`
- `carpus_round5`: `fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm`
- `carpus_round6`: `fcu_deviation_lever_changes_sign_where_loren_1996_measured`, `the_pisohamate_span_keeps_its_length_as_in_the_brown_database`
- `flexor_sharing`: `elbow_flexor_activation_ratios_in_pronation_compared_with_naito_1998`, `elbow_flexor_activation_ratios_in_supination_compared_with_naito_1998`, `elbow_flexor_activations_compared_with_naito_1998`, `elbow_flexor_force_profiles_compared_with_grinspan_2023`
- `grasp`: `grip_with_the_wrist_held_by_its_own_muscles_against_mogk2003`, `the_flexor_tendons_pulled_on_a_jamar_handle_against_kaufmann2007jamar`
- `hand_h2_grip`: `the_cmc_yields_under_valerio2024s_laxity_loads_as_measured`, `the_grip_on_a_two_bar_dynamometer_against_the_jamar_studies`, `the_grip_with_the_wrist_held_on_an_mie_handle_against_mogk2003`, `the_median_block_takes_its_measured_share_of_the_thumbs_force`, `the_phalanx_loads_of_the_least_activation_grip_against_neumann2019grip`, `the_posture_solved_under_load_against_the_measured_grip_posture`, `the_thumb_tips_force_in_five_directions_against_valerocuevas2003`, `the_thumbs_force_envelope_at_its_proximal_phalanx_against_li2004`, `the_thumbs_pinches_against_the_norms`
- `hand_h2`: `the_index_fingertips_largest_forces_lie_within_the_measured_spread`
- `headless`: `every_lab_renders_as_a_whole_window`
- `joint_round20`: `the_carpal_spaces_lie_in_their_bias_corrected_ct_windows`, `the_distal_radioulnar_space_lies_in_its_bias_corrected_ct_window`
- `joints`: `the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`, `valgus_stiffness_of_the_joint_lies_within_the_measured_spread`
- `biomech_arm` (library): `tissue_fat_pads::tests::the_built_pads_hold_the_nine_donors_volume_in_m3s_levels`
- `nerves`: `ulnar_gliding_by_segment_with_wrist_motion_in_mihata_s_specimens`, `ulnar_strain_with_wrist_extension_at_90_degrees_in_mihata_s_specimens`
- `real_elbow`: `ligament_strains_follow_the_published_pattern_and_stay_below_failure`, `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up`
- `real_elbow_round19`: `the_relaxed_elbow_rests_where_living_elbows_do`
- `real_elbow_round9`: `t4k_radial_share_in_kahmanns_potted_rig`
- `real_elbow_seating`: `flexion_axis_against_the_humeral_shaft_bottlang`, `forearm_axis_against_the_flexion_axis_multis_j26`, `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27`
- `soft_tissue_probe`: `the_probe_section_matches_each_sites_measured_compliance`
- `tissue_belly`: `a_spindle_bound_at_its_ends_with_its_outer_nodes_tied_pulls_alike_on_coarse_and_fine_cubes`, `a_spindle_with_belly_fibres_pulls_nearly_as_its_one_dimensional_muscle_and_one_with_the_specific_tension_does_not`
- `tissue_muscles`: `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`

## 7. Chapters and records

- **Chapters:** `arm/whole-arm-3d.md` (ten bodies, 21 lines, 713 cm³, the curl's paragraphs and the default table,
  the summary), `tissue/muscle-3d.md` (ten bodies, 45 pairs, the curl's checks and the re-recorded paragraph),
  `solving/line-and-tissue.md` (counts, the worked example's 58.1 / 6.4 N·m and 2.3 / 25.9 N·m, the run's readings
  from the new recording in place of the dated ones, the first forearm body now the default, the cap and belly
  volume corrected to 78.3 mm² and 18.35 cm³), `interfaces/interface-laws.md` (the first pair law in use by default),
  `muscle/moment-arms.md` (ECRB staged, then the default), `muscle/load-sharing.md` (the fibres' speed: a new
  paragraph in the controller's steps; the fast lift's 0.33°; the new recording's activations and ratios),
  `muscle/whole-arm-1d.md` (the fast lift's 1.42 J and 0.48°), `joints/real-elbow.md` (the curl table's 0.022° /
  0.019° and 886 / 1,965 steps), `accuracy/disagreements.md` and `arm/limits.md` (46.3 N, −14.7 N·m, ten bodies);
  `README.md`'s stage 5 row.
- **Ledger, book pass, roadmap, data requests (1.T24):** written.

## 8. For the lead and the owner

1. **The volume's bodies and the variants without ECRB (owner question).** The default arm has ten bodies, but the
   labelled volume's (`surfaces=volume`, the vein runs) and the builder's variants still have nine. Should the
   volume path get an ECRB of its own (cut and pushed out of the volume's bodies, then validated by its own curl),
   or stay the elbow's nine until the forearm's groups are built from the volume's labels (roadmap step 5)? The first
   keeps the vein runs on the default's anatomy; the second avoids building and validating a body twice.
2. **ECRB is not in the relaxation.** It is pushed out of the nine committed bodies, which keep their shapes
   (tissue round 21). If a later round rebuilds `tissue.json` (T22's question 3, remeshing the coarse atlas
   triangles), the forearm bodies are pushed out again by the same builder run; nothing needs to change by hand.
3. **The relaxed lateral triceps' end pull** (46.3 N) stays a printed mismatch, not a test; T22's question 5 (print
   it over a few perturbed runs) stands.

## 9. Data requests

Listed in `data-requests.md` 1.T24, not sent: ECRB's and ECRL's activity in a hand-held curl, by sex (the body's
end activation, 0.034, is the controller's, untested); the women's half of `bernholt2020`'s footprints (ECRB's
origin rests on ten male arms); a measurement of the two extensors' sliding over each other (the interface law is
loose tissue's, `tissue-interfaces.toml` rule 5, with no muscle-on-muscle measurement behind it).

## Sources

Registry ids used: `bernholt2020`, `ettema1998`, `blaker2026`, `persad2021`, `naito1998`, `grinspan2023`,
`murray2002`. New sources: none.
