# Tissue round 15: the forearm's muscles without bodies, as line muscles beside the tissue

Lane T2, 2026-11-18. Base `feature/accurate-arm-baseline` at `6c0d1dd7` (grasp round 2, tissue round 14 merged). The owner approved this on 2026-11-18: the tissue arm left out the pull of every forearm muscle without a 3-D body. Grasp round 2 (`grasp-round2-default.md`, decision 3) put the finger muscles' difference alone at up to 0.04 N·m. This round adds those muscles to the tissue arm as line muscles. Each keeps its full line-model path, activation and force, and acts on the bones beside the nine bodies.

**Labels.** "Measured" means a number this round's runs printed (section 6). **(judgement)** marks a reading that no measurement decides. Registry ids are in `reference/sources/`. No new sources.

## Summary

| Item | Outcome |
|---|---|
| Line muscles beside the bodies | **Built, the default.** There are 22: every muscle with a path point on the ulna or on a body beyond it, minus the nine with bodies (`tissue_arm::forearm_line_muscles`). Their joint force on the elbow enters the leapfrog step at each evaluation of the acceleration (`Drive::step_applying`). Their work is kept in the account. |
| No double counting | The nine bodies stay bodies only. The selection skips any muscle with a tissue body, and a fast test checks this. |
| The controller | Its line model has the nine bodies' line muscles and the 22. With the grasp, the grasp is free there and held on the handle by the finger muscles, as in the line model's own curl (`atlas_lift.rs`). The skeleton the tissue moves still holds the grasp. |
| Toggle | `ElbowSettings::line_muscles` (default `true`). `TISSUE_PATH=line-muscles=omit` leaves them out. **Omitted, the run is bit-exact with grasp round 2:** the recording is byte for byte the committed one (2,015,408 bytes, `cmp` equal), and every printed number matches. |
| 2 kg tissue curl | **MET**: peak 110.2°, ends 0.12° off, stray 1.48° (lead-in 0.98°) on the base. After merging the newest base (`71b294d3`, wrist round 2's forearm mass split), it ends 0.15° off with the same stray. That run is the recording. |
| Moments of the added muscles | Elbow −0.27 to +1.19 N·m together over the move. Forearm rotation +0.32 to +0.40 N·m (pronating), which the held forearm joint carries. Per muscle in section 3. |
| Remaining limit | The line muscles have no volume. They press on no body and no bone, and nothing presses on them, until roadmap step 5 gives them bodies. |

## 1. What was built

- **`tissue_arm.rs`** (lane T2's file):
  - `line_definition_keeping` is `line_definition` that also keeps named body-less muscles at their `arm.json` values. With nothing kept it is `line_definition`.
  - `grasped_line_definition` is `held_line_definition` keeping those muscles, with the grasp left free. `held_line_definition` is now that function with `GRASP` held. Its output is the same, and a test compares the JSON.
  - `forearm_line_muscles(arm, tissue)` returns the muscles without a body that have a path point on a body the elbow's joint moves (the ulna) or on a body beyond it.
  - `ELBOW` is the coordinate's name.
- **`tissue_elbow/line_muscles.rs`** (new): `LineMuscles`. It holds:
  - the 22 muscles on the tissue's one-coordinate skeleton (`on_skeleton`, for their joint force);
  - the controller's model of 9 + 22 muscles (two coordinates with the grasp: elbow and grasp);
  - the index maps and the line muscles' activations.
- **`tissue_elbow.rs`**:
  - `ElbowSettings::line_muscles`.
  - `follow` asks the controller's model when line muscles are present. The other coordinates are held at the reference, and the model-error correction acts on the elbow's target as before.
  - Activations of bodies and line muscles follow the excitations by the same Runge–Kutta step, factored into `follow_excitation` with the same arithmetic.
  - `advance` and `part` carry the line muscles' activations: blended in parts, and halved with the step.
  - `ElbowSample` gains `line_muscle_moment`, `line_muscle_activations` and `line_muscle_pulls`. `WorkAccount` gains `line_muscles`.
- **`biomech::tissue::motion`**: `Drive::resume_applying` and `Drive::step_applying` take the joint forces of other actuators as a function of pose and speed (`Applied`). They are evaluated wherever the scheme evaluates the acceleration: at the step's end with the predicted speed, then with the speed found. So the line muscles' force–velocity term is treated as the joint damping is. `step` and `resume` are unchanged.
- **The model-error estimate** still compares the bodies with their own line muscles (tissue moment against the nine line muscles in the same state). The 22 are exact in the controller's picture, so they do not enter it.

**Why the grasp is free in the controller.** With the grasp held in the controller's model, nothing asks the finger flexors to carry the squeeze. They would sit at the activation floor (27.6 N at 20°, as in the welded hand), and the grasp's load on them, the point of grasp round 2, would be lost. With the grasp free and held on the handle they carry 118.5 N at 20°, the line model's 119 N (`grasp-round2-default.md`, section 3.1). The fast test asserts this.

**Why the wrist muscles are used as elbow flexors.** Like the line model's curl (`atlas_lift.rs`), the tissue elbow holds the wrist. So the controller may recruit FCR, palmaris longus and ECRB for their elbow moment, and the held wrist carries their wrist moment. This is the same sharing as the validated line-model curl. A controller with the wrist free would balance it (`grasp-round2-default.md`, section 3.2) **(judgement: for the elbow alone the held wrist is the same simplification the line model makes)**.

## 2. The 2 kg tissue curl

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, on the defaults: 8 mm cubes, 8 threads, `nice -n 10`, with the machine shared (load 5–9). The two runs differ only in `TISSUE_PATH=line-muscles=omit`.

| | **Line muscles (default, recorded)** | Omitted (= grasp round 2, bit for bit) |
|---|---|---|
| Claim | **MET**, peak 110.2°, 0.12° off (turning at −0.023 rad/s) | MET, 110.3°, 0.19° off (−0.034 rad/s) |
| Largest stray (lead-in) | **1.48° (0.98°)** | 1.49° (0.89°) |
| Moment at the end: tissue; nine line muscles in the same state; the 22 line muscles | **5.81; 13.61; +1.15 N·m** (together 6.96) | 6.86; 15.74; — |
| Controller's estimate of the model's error at the end | −7.75 N·m | −8.80 N·m |
| Into bone; between paired muscles (1 mm limits) | 0.40; 0.40 mm | 0.39; 0.40 mm |
| Deepest overlap of any two surfaces | 2.04 mm (biceps long in brachioradialis, 0.60 s) | 2.05 mm (the same pair) |
| Newton iterations (searches; per tissue solve) | **5,573** (561; 8.3 over 389 solves) | 6,356 (583; 9.4 over 383 solves) |
| Steps; whole run | 855 s; 1,086 s | 918 s; 1,199 s |
| Fibre work; tissue on the skeleton; line muscles on the skeleton; damping | **11.66; 10.33; 0.744; 0.719 J** | 12.64; 11.08; —; 0.716 J |
| Skeleton gained; unaccounted | 10.356 J; +0.0001 J | 10.365 J; +0.0001 J |
| Fibres − (on skeleton + stored); with the contact updates off | +0.577; +0.769 J | +0.591; +0.781 J |
| Peak memory of the test process | 388 MB | 440 MB |

**Activations of the bodies at the end** (with line muscles against omitted): biceps long 0.323 against 0.369, biceps short 0.278 against 0.317, brachialis 0.324 against 0.371, brachioradialis 0.362 against 0.415, ECRL 0.138 against 0.157. Halfway through the move they are 9–14 % lower. The forearm muscles take about 1.15 N·m of the holding moment at 110° (section 3), so the bodies are asked for less. The elbow holds the same path: the stray is 0.01° smaller and the lead-in stray 0.09° larger. The skeleton's account closes to 0.0001 J in both runs, with the line muscles' work in it.

### 2.1 After merging the newest base (recorded)

The base moved to `71b294d3` during the round. Wrist round 2 split the forearm's soft tissue by bone, which changes the ulna's and radius's mass properties; volume round 2 does not touch the curl's inputs. The default curl was run once more on the merged tree. Same command; 16:51 wall.

| | Merged tree (recorded) | Base `6c0d1dd7` (above) |
|---|---|---|
| Claim | **MET**, peak 110.2°, 0.15° off (−0.023 rad/s) | MET, 110.2°, 0.12° off |
| Largest stray (lead-in) | 1.48° (0.98°) | 1.48° (0.98°) |
| Moment at the end: tissue; nine line muscles; the 22 | 5.78; 13.59; +1.15 N·m | 5.81; 13.61; +1.15 N·m |
| Into bone; between paired muscles; deepest overlap | 0.40; 0.39; 2.02 mm | 0.40; 0.40; 2.04 mm |
| Newton iterations (searches; per solve) | 5,275 (536; 8.2) | 5,573 (561; 8.3) |
| Fibre work; tissue and line muscles on the skeleton | 11.658; 10.333 and 0.745 J | 11.659; 10.331 and 0.744 J |
| The 22's elbow moment; forearm moment | −0.268 to +1.190; +0.315 to +0.400 N·m | −0.268 to +1.186; +0.315 to +0.400 N·m |
| Steps; whole run; peak memory | 782 s; 1,011 s; 367 MB | 855 s; 1,086 s; 388 MB |

Section 3's per-muscle values move by at most 0.002 N·m (ECRB's largest 0.3787 → 0.3803 N·m). The omitted run was made on `6c0d1dd7` only.

The recording is rewritten from the merged run (`models/arm/recordings/elbow-curl.kenrun`, 2,015,407 bytes). The format records the bodies' surfaces, not the line muscles. No stress file was asked for.

## 3. Each added muscle's moments over the curl (measured)

These come from the default run. Each muscle's moment is its moment arm times its tension (rigid tendon), on a skeleton with the elbow and the forearm's rotation free and the grasp held. The two skeletons agree on the elbow moment to 4e-14 N·m. The forearm is held in the tissue elbow, so its moment is what the held joint carries. A positive elbow moment flexes; a positive forearm moment pronates. Ranges run from the move's start (0.2 s) to the end.

| Line muscle | Elbow (N·m) | Forearm rotation (N·m) | Halfway: activation, tension | End: activation, tension |
|---|---|---|---|---|
| pronator teres, ulnar head | 0 | +0.0067 | 0.010, 4.8 N | 0.010, 4.8 N |
| pronator quadratus | 0 | +0.0104 | 0.010, 3.9 N | 0.010, 3.9 N |
| supinator | 0 | −0.0132 | 0.010, 1.6 N | 0.010, 1.6 N |
| anconeus | −0.036 to −0.011 | 0 | 0.010, 1.8 N | 0.010, 3.5 N |
| extensor carpi radialis brevis | −0.122 to **+0.379** | −0.013 to +0.055 | 0.026, 20.6 N | 0.093, 20.7 N |
| extensor carpi ulnaris | −0.095 to +0.112 | +0.011 to +0.027 | 0.010, 15.2 N | 0.035, 12.8 N |
| extensor carpi ulnaris, ulnar head | 0 | +0.0052 | 0.010, 3.5 N | 0.010, 3.5 N |
| flexor carpi radialis | +0.106 to +0.235 | +0.051 to +0.118 | 0.046, 11.9 N | 0.065, 13.6 N |
| flexor carpi ulnaris | −0.053 to +0.178 | +0.018 to +0.054 | 0.019, 10.0 N | 0.070, 20.3 N |
| flexor carpi ulnaris, ulnar head | 0 | +0.0110 | 0.010, 4.4 N | 0.010, 4.4 N |
| palmaris longus | +0.040 to +0.109 | +0.025 to +0.059 | 0.034, 6.9 N | 0.049, 7.4 N |
| flexor digitorum superficialis | +0.003 to +0.136 | +0.073 to **+0.178** | 0.154, 48.0 N | 0.075, 24.9 N |
| flexor digitorum superficialis, radial head | 0 | 0 | 0.055, 6.9 N | 0.021, 3.3 N |
| flexor digitorum profundus | 0 | +0.016 to +0.058 | 0.142, 50.5 N | 0.043, 17.9 N |
| flexor pollicis longus | 0 | 0 | 0.010, 1.5 N | 0.010, 1.5 N |
| extensor digitorum | −0.113 to +0.201 | −0.005 to +0.014 | 0.010, 15.3 N | 0.053, 20.0 N |
| extensor digiti minimi | −0.024 to +0.008 | −0.0003 to −0.0001 | 0.010, 3.3 N | 0.010, 3.7 N |
| extensor indicis | 0 | −0.0026 | 0.010, 1.0 N | 0.010, 1.0 N |
| extensor pollicis longus | 0 | −0.0030 | 0.010, 0.9 N | 0.010, 0.9 N |
| extensor pollicis brevis | 0 | 0 | 0.010, 2.0 N | 0.010, 2.0 N |
| abductor pollicis longus | 0 | 0 | 0.010, 5.2 N | 0.010, 5.2 N |
| interossei (the grasp's) | 0 | 0 | 0.085, 31.5 N | 0.029, 13.2 N |
| **All 22** | **−0.268 to +1.186** | **+0.315 to +0.400** | | |

"0" means below 5e-5 N·m: the muscle's path does not cross that joint.

**Reading.** The finger flexors carry the squeeze: FDS + FDP reach 98.5 N halfway. Their elbow moment is small (FDS at most 0.14 N·m; FDP crosses no elbow), as grasp round 2 found. Most of the 1.19 N·m comes from the muscles of the epicondyles: ECRB, FCR, FCU, palmaris longus, ECU and extensor digitorum. The controller recruits them for their flexing moment, most late in the curl; ECRB, ECU, FCU and extensor digitorum change sign across the range, so their elbow moment arms turn flexor as the elbow bends **(judgement from the signs; the moment arms were not printed against angle)**. Grasp round 2's 0.04 N·m was a difference between the welded and grasped hands. The whole contribution is larger: up to 1.2 N·m, about a sixth of the 6.96 N·m that holds 110° at the end. At times the group extends slightly, down to −0.27 N·m (ED, ECRB, ECU and anconeus have negative ranges). The forearm muscles pronate the forearm by 0.32–0.40 N·m. FDS gives most of it (0.07–0.18), then FCR and palmaris longus.

## 4. The remaining limit

**The line muscles exert no tissue contact.** They have no volume. They do not press on the bodies, the bones or each other, and the bodies do not press on them or wrap round them. Their paths are the line model's: fixed points and wraps on the bones. This holds until roadmap step 5 builds the forearm muscles as bodies, from the volume labels in groups (superficial flexors, deep flexors, extensors, then supinator and pronator quadratus). As each group gets bodies, `forearm_line_muscles` drops it from the line set by itself, because the selection leaves out any muscle with a tissue body. Also:

- The 22 have rigid tendons, as the controller's line model has.
- Their peak forces are `arm.json`'s (measured shares where set), not the bodies' volume rule.
- The recording does not draw them.
- Only the elbow moves. Their forearm-rotation, wrist and grasp moments are carried by held joints.

## 5. Tests changed

- **New (fast):** `tissue_lift.rs::the_line_muscles_beside_the_bodies_are_the_forearms_muscles_without_bodies`. It checks five things:
  - the selection: no body is a line muscle, the 14 named forearm muscles are present, and no shoulder muscle is;
  - `held_line_definition` is unchanged (JSON-equal to grasp round 2's construction);
  - the controller holds the grasp with the finger flexors: 118.5 N in the grasp against 27.6 N welded, at 20° with 2 kg;
  - the controller has two coordinates with the grasp and one welded;
  - the joint force on the skeleton equals the sum of moment arm × tension in the controller's model (to 1e-9).
- **`tissue_lift.rs`, the curl:**
  - the skeleton's account includes `account.line_muscles` (printed and asserted);
  - a new table prints each line muscle's elbow and forearm moments (section 3);
  - `TISSUE_PATH=line-muscles=omit` is read through `common::solver::line_muscles`.
- **`solver_cost.rs`:** reads the same toggle.
- **`common/solver.rs`:** `tissue_path` accepts the key, and `line_muscles()` parses it. It is the model's anatomy, not the solver's path, so `legacy` does not turn it off.

## 6. Runs and checks

| Run | Command (`cargo test --profile measure --features biomech/parallel -p biomech_arm --test tissue_lift -- --ignored --nocapture measure_the_tissue_elbow_curling`, 8 threads, `nice -n 10`) | Wall |
|---|---|---|
| Smoke: 0.05 s lead-in, 0.1 s move (to scratch) | `TISSUE_LEAD_IN=0.05 TISSUE_MOVE=0.1 TISSUE_HOLD=0`; the move is too fast to follow (NOT MET, as expected), and the account closes to +0.0010 J | 9 min |
| **The curl, line muscles (recorded)** | as above | 18:23 |
| The curl, omitted (to scratch) | `TISSUE_PATH=line-muscles=omit TISSUE_RECORDING_OUT=…` | 19:59 |
| **The curl after merging `71b294d3` (recorded)** | as the first | 16:51 |

**Checks** (base `6c0d1dd7`):

- **Workspace tests** (measure profile): **1,213 passed, 8 failed**, 99 ignored. The 8 are the base's known failures, every one: wrist strength (ulnar deviation), the supraspinatus fibre range, the biceps twitch, the weight-curl lab's 9 kg run ×2, the chapter force table, the joint-levers step and the fit-to-person table. The extra pass is this round's new test.
- **Bit for bit with the toggle off:** the omitted curl's recording is byte-identical to grasp round 2's committed one. `held_line_definition` is JSON-equal to its earlier construction (fast test).
- **Clippy** (`biomech`, `biomech_arm`, all targets): clean. rustfmt: clean on the changed files.
- `./book/build.sh` (WASM and mdBook): built. **labcheck:** 100 laboratories, 0 failed.
- **After merging `71b294d3`:** workspace tests: **1,221 passed, 10 failed**. The two new failures come from the merged rounds, not this one: bone round 1's `the_section_loads_balance_the_skeletons_inverse_dynamics`, which wrist round 2's ledger reports, and the real elbow's quoted step counts (hinged 741 against the quoted 739, real 2,117 against 2,121; `real_elbow.rs`, a line-model test this round does not touch). Clippy is clean. The book and labcheck were not rerun after the merge.

## Sources

`holzbaur2005`, `holzbaur2007vol`, `saul2015` (through `arm.json`'s line muscles, unchanged). No new sources.
