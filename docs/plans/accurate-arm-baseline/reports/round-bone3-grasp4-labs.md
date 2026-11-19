# Bone round 3, grasp round 4 and lab fixes (lane X)

Written on 2026-11-19 on branch `worktree-agent-a5386f10a579f383d`, base `feature/accurate-arm-baseline` after the cleanup merge (`58c8da5b`). It follows `bone-round2.md`, `grasp-round3-grip-control.md`, `r21c-grip-details.md` and `cleanup-2026-11-19.md`.

**Labels.** *Measured* numbers are printed by this round's runs (logs in the worktree's git-ignored `.tmp/`). *Computed here* is this round's arithmetic, in `tools/research/grasp4/` (standard library, `python3 -I`) or in the tests named. **(judgement)** marks a choice no source makes.

## Summary

| Item | Outcome |
|---|---|
| 1a. The joined forearm frame in the hand error, pronation held at the forearm's joint | **Built, the default** (`BoneAssumptions::forearm_torsion`, `ForearmTorsion::Frame`). The twist the hand follows comes from the frame; `BoneAssumptions::tubes(set)` gives bone round 2's parallel tubes. Strains are unchanged. Held at its joint (the radial head), the frame twists **1.61×** the tubes per N·m at the wrist (central). In the committed 2 kg tissue curl the hand error peaks at **6.35 / 4.12 / 2.77 mm** (soft / central / stiff); with the tubes it was 5.66 / 4.01 / 2.72 mm. |
| 1b. Humerus soft and stiff walls from the CT donors | **Done:** 2.46 and 5.07 mm (were Tingart's 3.4 and 5.4 mm). Tingart's ±1 SD is the cross-check below (section 2.2). |
| 2a. Slip reflex rise 150 ms (`cole1988`) | **Done** (`grip::REFLEX_RISE`). |
| 2b. The floor as a numerical guard | **Done:** `GripLaw::guard`, 0.1 of the need across the squeeze (3.0 N for 2 kg), below the least any still orientation asks (W/2 = 9.8 N); labelled a guard, not physiology. Grasp round 3's floor (14.9 N) sat above W/2 and would have bound with the weight along the squeeze. |
| 2c. Latency growing 80 → 174 ms with slower ramps | **Recorded, not built** (section 3.3): a fixed delay plus a detection threshold fits `johansson1992b`'s four points within 0.4 SD (L0 75 ms, threshold 0.23 N), but the model has no load-ramp trigger and the catch-up's size after a ramp is not measured. |
| 2d. V7 and the 2 kg curls | **V7 met: recovery 122 ms** (was 81 ms with the 50 ms rise), inside 70–200 ms; least margin after it 1.012. The 2 kg curls: see section 3.4. |
| 3a. `weight_curl_stays_in_view…` | **Fixed in the framing:** the view is fitted to the elbow arc as drawn, not to a 75 mm ball round the elbow. The bent arm now fills 66–67 % of the view (was 60 %); the test is unchanged and passes. |
| 3b. Labs at 0.96 voluntary activation | **Done:** the shared `labs::arm::strength` helper drives the prime movers at `strength::VOLUNTARY` (0.96, `arney2025`) for `grasp`, `fit-to-person` and `elbow-strength`, each now citing `arney2025`. |
| 3c. `muscle-cross-section` | **Reads the model's 58.7 N/cm²** (the tissue definition's constant, which the test checks against `spec.toml`'s line value). |
| 3d. `two-row-wrist` | The row is scaphoid, lunate and triquetrum; the pisiform is named and framed as its own body. |
| 3e. Chapter quotes | Updated with their tests (section 5); listed in `book-pass-numbers.md`, "From bone round 3, grasp round 4 and the lab fixes". |

## 1. What changed in the code

| File | Change |
|---|---|
| `crates/biomech/src/bone/frame.rs` | `ForearmFrame`: the frame assembled and LU-factorised once; `turns(moments)` gives each node's rotation about the axis for moments at the nodes. `PronationHold::Joint { position }`: the radius's node nearest the model's pronation joint tied in turn to the ulna's node nearest it. `forearm_twist` now uses `ForearmFrame` (same numbers). |
| `crates/biomech/src/bone/loads.rs` | `SegmentState::carried_torques`: at each station the torque about the axis split by what carries the loads beyond the cut (each member link, then the links beyond). They sum to the station's torque. `BoneSegment::redeflect`: the target's deflection again with a given twist field. The section loads are summed as before, so every strain is unchanged bit for bit. |
| `crates/biomech/src/bone/beam.rs` | `deflection_with_twist`: the deflection with the twist about the axis taken from a field at the stations (central differences, so the twist integrates to the field's last value less its first). `deflection` calls it with no field (unchanged). New unit test. |
| `crates/biomech_arm/src/bone_strain.rs` | `ForearmTorsion { Tubes, Frame { druj, membrane } }`, `FRAME_CENTRAL / SOFT / STIFF` (DRUJ 21 / 18 / 24 N/mm, `lamas2023`; membrane 39 / 34 / 44 N/mm, `carrillo2020`); `BoneAssumptions::forearm_torsion`, `tubes(set)`, `tingart(set, wall)`; humerus soft 2.46 and stiff 5.07 mm; `ArmBones::forearm_frame` and the frame twist in `analyse`; the report's and record's method text. |
| `crates/biomech_arm/src/grasp/grip.rs` | `GripLaw::guard` (was `floor`), `GUARD` 0.1, `REFLEX_RISE` 0.150 s; the module notes; tests for the guard and the 150 ms rise. |
| `crates/biomech_arm/tests/bone_strain.rs` | R18f's comparison like for like (tubes, Tingart's humerus ends); bone round 2's sets printed beside this round's; the humerus walls checked against the CT summary; new `the_hand_turns_with_the_radius_of_the_joined_forearm`. |
| `crates/biomech_arm/tests/grasp.rs` | V7's comment (150 ms). |
| `crates/biomech_arm/tests/common/mod.rs` | `strength_at(…, activation)`; `strength` calls it at 1.0 (unchanged). |
| `crates/biomech_labs/src/labs/arm/strength.rs` | `EFFORT` = `VOLUNTARY`, `cite_voluntary`. |
| `crates/biomech_labs/src/labs/arm/{grasp,fit_to_person,elbow_strength}.rs` | cite `arney2025`; the elbow lab's text says 0.96. |
| `crates/biomech_labs/src/labs/arm/support.rs`, `weight_curl.rs` | `elbow_arc_points`: the drawn arc sampled; the weight curl frames on it. |
| `crates/biomech_labs/src/labs/muscle/anatomy.rs` | the specific tension read from the model, its source id with it. |
| `crates/biomech_labs/src/labs/arm/two_row_wrist.rs` | the pisiform as its own body in the text, tags and view. |
| `crates/biomech_labs/src/labs/arm/bone_bending.rs` | the sets' labels; the frame in the summary; cites `lamas2023`, `carrillo2020`, `shiode2024`. |
| `crates/biomech_labs/tests/{arm,arm_catchup,arm_part,muscle_anatomy}.rs` | quotes moved with the labs (section 5); the anatomy test reads the model's tension; the elbow and fit-to-person checks drive at 0.96. |
| `tools/research/grasp4/ramp_latency.py` (new) | the ramp-latency fit of section 3.3. |

## 2. Bone round 3

### 2.1 The joined frame in the hand error (item 1a)

**What is computed.**

- **Torques by carrier.** At each station the section's torque about the forearm's axis is split by what carries it: loads on the ulna, on the radius, and on the links beyond (the hand). Each carrier's increment between two stations is applied as a moment about the axis to its bone's node at the station's distal side. The hand's torque goes to the radius, which carries the hand. Across every cut the frame then carries the same total torque as the post-processor's section.
- **The frame.** Bone round 2's anatomical frame (`biomech::bone::frame`): ulna clamped at the elbow, radial head held in place and free to turn, the DRUJ and the membrane's central band as springs.
- **Pronation held at the forearm's joint.** The model holds pronation with a locked joint between radius and ulna whose centre is at the radial head. So the hold is a tie in turn between the radius's node nearest that centre and the ulna's node at the same level (`PronationHold::Joint`). Bone round 2's §4.3 plan wanted to wait for the pronators as line muscles to be the hold. In the curls they are held, so the model's own hold is used **(judgement)**.
- **What the hand follows.** The twist is the ulna's up to the radius's first node and the radius's from there. It replaces `T / (G Σ J)` in the deflection integral; bending, stretch and shear are unchanged.
- **What it leaves alone.** The strains still share the torque between the bones as tubes. The frame's sideways forces at the pivots would also bend each bone; that is not added **(judgement: a strain change for the owner to approve)**.

**Per N·m at the wrist** (computed here, `the_hand_turns_with_the_radius_of_the_joined_forearm`; bone round 2's table for the other holds):

| Set | Parallel tubes (°/N·m) | Held at the joint (radial head) | Held proximally (bone round 2) | Held distally (bone round 2) |
|---|---|---|---|---|
| soft | 1.545 | 2.446 (1.58×) | 2.272 (1.47×) | 3.570 (2.31×) |
| central | 1.308 | **2.111 (1.61×)** | 2.014 (1.54×) | 3.046 (2.33×) |
| stiff | 0.428 | 0.673 (1.57×) | 0.648 (1.51×) | 1.096 (2.56×) |

Held at the joint, the frame is a little softer than held at the radius's proximal end to the ground: the ulna's short stretch above the radial head twists too.

**The 2 kg weight alone** (line model, every body nearly massless, held at the elbow angle; `the_hand_turns_with_the_radius_of_the_joined_forearm`):

| Set, elbow | Hand, tubes (mm) | Hand, frame (mm) | Forearm twist, tubes (°) | Forearm twist, frame (°) |
|---|---|---|---|---|
| soft, 30° / 90° / 130° | 14.783 / 20.010 / 11.861 | 14.826 / 20.069 / 11.930 | −0.358 / −0.550 / −0.508 | −0.522 / −0.792 / −0.742 |
| central, 30° / 90° / 130° | 8.561 / 11.591 / 6.828 | 8.613 / 11.670 / 6.911 | −0.305 / −0.471 / −0.433 | −0.465 / −0.712 / −0.661 |
| stiff, 30° / 90° / 130° | 5.640 / 7.515 / 4.425 | 5.655 / 7.535 / 4.447 | −0.100 / −0.155 / −0.142 | −0.151 / −0.232 / −0.214 |

The frame twists the forearm 1.5 times as much as the tubes in every pose, but the twist moves the hand little. The hand's weight lies close to the forearm's axis, so most of the hand's displacement comes from bending.

**The 2 kg curls** (`the_recorded_tissue_curl`, `the_line_model_curl`; the committed recording re-recorded in the cleanup pass):

| Run, soft / central / stiff | Humerus peak (µε) | Forearm peak (µε) | Hand error, peak (mm) | At the end (mm) | Forearm twist, peak (°) |
|---|---|---|---|---|---|
| Tissue curl, **round 3** | −896 / 558 / 424 | −1230 / −866 / −681 (ulna, 0.55 s) | **6.35 / 4.12 / 2.77** | 5.38 / 2.88 / 1.07 | −2.00 / −1.67 / −0.54 |
| Tissue curl, round 2's sets (tubes, Tingart's humerus ends) | −750 / 558 / 420 | −1230 / −866 / −681 | 5.66 / 4.01 / 2.72 | — | −1.12 / −0.96 / −0.32 |
| Line curl, **round 3** | 1012 / 640 / 485 | −1149 / −809 / −636 (ulna, 0.61 s) | **6.80 / 5.08 / 3.42** | 6.77 / 4.84 / 3.13 | −1.41 / −1.13 / −0.36 |
| Line curl, round 2's sets | 859 / 640 / 480 | −1149 / −809 / −636 | 5.85 / 4.86 / 3.34 | — | −0.83 / −0.67 / −0.22 |

- **The twist** is 1.6–1.7 times the tubes' in both curls. It adds 0.1–0.2 mm to the central hand error (4.01 → 4.12 mm; 4.86 → 5.08 mm).
- **The soft end moves most** (5.66 → 6.35 mm in the tissue curl). The thinner humerus adds 0.57 mm of it (6.23 mm with this round's walls and the tubes) and the frame 0.12 mm. Central: the frame alone, 4.01 → 4.12 mm; stiff 2.72 → 2.75 → 2.77 mm.

### 2.2 The humerus's soft and stiff walls (item 1b)

The CT donors' thinnest and thickest mean walls 60–200 mm above the distal end, **2.46 and 5.07 mm** (`multis_walls_summary.csv`, nine MULTIS donors, `multis-simtk`), replace `tingart2003`'s 4.4 ± 1.0 mm ends (3.4 and 5.4 mm), as the forearm walls do. The test `the_forearm_walls_are_the_measured_ones` now checks the humerus's three values against the summary too.

**Cross-check with Tingart's ±1 SD.**

- The CT range lies inside Tingart's at the stiff end (5.07 against 5.4 mm). It is wider at the thin end (2.46 against 3.4 mm).
- Tingart measured the proximal diaphysis on radiographs (abstract only). The CT is the region the model's shaft takes.
- On the weight alone at 90° (the bone lab) the soft humerus strains **1092 µε** with the CT's 2.46 mm, 930 µε with Tingart's 3.4 mm. The stiff humerus strains 530 µε with 5.07 mm, 526 µε with 5.4 mm.
- In the tissue curl the soft humerus peaks at −896 µε, against −750 µε with Tingart's soft wall. That is 45 % of the 2000 µε in vivo ceiling.

## 3. Grasp round 4 (R21c)

### 3.1 The reflex's rise: 150 ms

`cole1988` (abstract; precision grip, brief load pulses): triggered grip responses last 100–200 ms. The model's minimum-jerk raise now takes **150 ms**, the middle of that range **(judgement)**; it was a chosen 50 ms. The latency (70 ms, `johansson1987`) and the step (the ratio of load felt to load planned, kept) are unchanged. `cole1988` is not in the registry: see New sources.

### 3.2 The floor as a numerical guard

R21c found no measured grip floor tied to weight. The precision-grip data follow the margin law down to almost zero load (`hiramatsu2015`). The law's lower clamp is now `GripLaw::guard`, documented as a numerical guard. It keeps the squeeze positive, so that the contact and the grasp's target angle stay defined if a planned load across the squeeze vanishes. It is set at 0.1 of the need across the squeeze: **3.0 N for 2 kg** at μ 0.45 and w 1.22.

- **It never binds.** A still weight in any orientation asks at least W/2: 9.8 N for 2 kg, with the weight along the squeeze. The unit test `the_guard_never_sets_the_squeeze_of_a_held_weight` checks that the guarded and unguarded laws agree at every orientation.
- **The old floor could have bound.** Grasp round 3's chosen floor, half the need across (14.9 N), sat above W/2. It would have set the squeeze whenever the weight lay along the squeeze. It never did in a test run: the curl's least want is 17.2 N.

### 3.3 Latency after a load ramp: recorded, not built

`johansson1992b` (abstract): 80 ± 9, 108 ± 13, 138 ± 27 and 174 ± 39 ms at 32, 8, 4 and 2 N/s. A response that starts a fixed delay L0 after the load has risen by a threshold F has latency L0 + F / rate. The fit (computed here, `tools/research/grasp4/ramp_latency.py`):

| Fit | L0 | F | 32 N/s | 8 N/s | 4 N/s | 2 N/s |
|---|---|---|---|---|---|---|
| unweighted | 80.7 ms | 0.196 N | +0.75 SD | −0.22 SD | −0.31 SD | +0.12 SD |
| weighted by 1/SD² | **75.1 ms** | **0.227 N** | +0.24 SD | −0.35 SD | −0.23 SD | +0.37 SD |

The weighted delay, 75 ms, is `johansson1987`'s 74 ms slip latency. So one rule (a 0.2 N detection threshold, then about 75 ms) gives both the slip latency and the ramp latencies **(judgement; derived from four abstract means)**.

**Why it is not built.**

- The model's reflex fires on a slip (margin below 1), for which 70 ms is the measured latency. No test applies a load ramp.
- Building the ramp trigger needs the catch-up's size after a ramp. `johansson1992b` says it scales with the rate but gives no number in the abstract. The one-shot ratio step would then raise the squeeze almost nothing, because the ratio at the threshold is near 1.
- The two are best built together, with the full papers (R21c's "Access needed"). Recorded for the owner.

### 3.4 Re-runs

**V7** (`an_object_heavier_than_it_looks_slips_and_the_reflex_recovers_the_grip`; 2 kg held with a grip planned for 1 kg): the margin is 0.76 at the start. The reflex fires at once and raises the squeeze 2.00 times. The margin falls to 0.70 while the slower raise comes in and is back above 1 after **122 ms**; it stays at or above 1.012 after that. That is inside 70–200 ms. R21c's constant-load estimate was 130 ms.

**The 2 kg curls.**

- **The line-model curl** (`tests/grasp.rs`, 9/9 pass): least margin of the weaker contact 1.587, 1.72–1.73 in the hold, 882 steps. Neither change acts here, because the guard does not bind and the reflex does not fire. The curl is therefore unchanged by construction. The constant squeeze and the welded hand: 704 and 688 steps.
- **The other weight-holding runs:** `atlas_lift.rs` (1/1) and `real_elbow.rs` (7/7, one ignored as before) pass with their quotes unchanged.
- **The tissue curl** (`measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `--profile measure --features biomech/parallel`, 8 threads, `nice -n 10`, load 18–30): **MET**, peak 111.1°, within 1.1° of 110° at the end, as the cleanup pass's recording (the tissue arm's grasp holds the static squeeze, which neither change touches). 340 steps, 343 solves, 7,252 iterations (13.6 a solve), contact 0.40 / 0.40 mm, whole run 1,932 s, 427 MB. Its printed budget is section 2.1's first row. The recording written (header with the new budget) was not kept: its frames are the committed one's motion.

## 4. Lab fixes

### 4.1 `weight_curl_stays_in_view_with_its_labels_apart_through_the_run`

**The cause.** The view was fitted to the bones, the active muscles, the weight and a 75 mm ball round the elbow centre (`elbow_arc_bounds`). The elbow arc is drawn only between the line of the upper arm continued and the forearm. Bent to 130°, that is in front of the elbow. The ball's back half lay behind the elbow, where nothing is drawn, and widened the view. With the label strip, the bent arm spanned 262 px of a 438 px view (0.60; the test asks 0.60 or more).

**The fix.** `elbow_arc_points` samples the arc as drawn (25 points and its centre), and the weight curl frames on them. The bent arm now spans 0.66–0.67 of the view through the hold, 0.84–0.89 while extended. The test is unchanged and passes, as do the lab's other six tests. The whole-arm lab keeps the ball.

### 4.2 Voluntary activation in the strength labs

The three labs that report strength share `labs::arm::strength::strength`, which drove the prime movers at 1.0. It now drives them at `EFFORT = strength::VOLUNTARY`, 0.96 (`arney2025`, young men, elbow flexors; the judgement that every prime mover reaches it is `strength.rs`'s). The antagonists stay at rest (0.01), with no co-contraction. Each lab cites `arney2025`. The weight-curl lab's controller was capped in the cleanup pass.

| Lab, quantity | Fully active | At 0.96 |
|---|---|---|
| `grasp`, strongest squeeze with the wrist straight | 340 N | **327 N** |
| `grasp`, strongest over the range (wrist back 80°); at 40° of flexion | 394; 296 N | **379; 285 N** (−0.18 SD of 402.1) |
| `elbow-strength`, 90°, the measured men's size: bending; straightening | 77.64; 49.20 N·m | **74.80; 47.20 N·m** (+1.15, −0.30 SD) |
| `fit-to-person`, M1: bending; straightening; ratios | 72.37; 41.04 N·m; 0.925, 0.659 | **69.70; 39.37 N·m; 0.891, 0.632** |
| `fit-to-person`, five men's means (six motions) | 0.56, 1.07, 1.04, 0.80, 1.10, 0.78 | **0.53, 1.03, 1.01, 0.76, 1.05, 0.74** |

The grip curve is now the "driven as a person drives it" one that `arm/grasp.md` already quoted (379 N). The tendons stretch, so the 4 % drop in drive gives 3.6–4.5 % less torque, not exactly 4 %.

**One finding changes in `fit-to-person`.** At 1.0 the model pulled the arm down at least as hard as all five men. At 0.96 two of them, M3 and M4, are stronger (0.97, 0.96). Straightening the elbow is now too weak for all five (M3 was 1.02, now 0.98). Three columns still err the same way for every man, but straightening has replaced pulling down among them.

### 4.3 `muscle-cross-section`

The lab hard-coded 50.8 N/cm² (Saul et al. 2015). It now reads the arm's specific tension from the tissue definition, **58.7 N/cm²**, with its source id. Since the cleanup pass that constant is the line model's own, and the test checks the two are equal. The test's worked example is now 8.23 cm² × 58.7 = **483 N** (was 418 N). The published 50.8 is still read from its table for the chapter's comparison. Every force the lab shows rises by 58.7/50.8 = 1.156.

### 4.4 `two-row-wrist`

Since carpus round 2 the pisiform has been its own body (`carpus::PISIFORM`), riding on the triquetrum with the row's coupling. The lab still listed it in the row. The proximal row's tag now reads "scaphoid, lunate, triquetrum". The pisiform has its own tag ("pisiform, in the tendon of flexor carpi ulnaris") and is framed with the row and hand. The summary says what it is. `carpus.md` already says so; its worked-example test passes unchanged.

## 5. Chapter quotes changed

Applied with their tests and listed in `book-pass-numbers.md` ("From bone round 3, grasp round 4 and the lab fixes"):

- `muscle/anatomy.md`: the lab's specific tension (58.7) and every force it reads out (483.0, 966.1, 721.0, 337.8, 523.6, 268.4 N); the worked example and its summary; the brachialis example at 58.7 (524 and 981 N).
- `arm/grasp.md`: the strongest squeeze 327 N (7 % used), 285 and 379 N; the grip check's last sentence; the reflex's 150 ms rise and V7's 122 ms; the "leaves out" bullet. `cole1988` is named in words, not linked, until it is registered.
- `arm/scaling.md`: the worked example's table; steps 1–4 and 6; the five men's and five women's tables; "What the table shows" (section 4.2's finding); the lab's rule paragraph; the summary bullet.
- `muscle/whole-arm-1d.md`: the laboratories' rule paragraph; the elbow lab's steps 1–3 (74.80, 47.20, 58.69, 71.63 N·m; +1.15 and −0.30 SD); the strength table's column note. The "fully active" column itself is unchanged: it is a fully active model value, now said not to be the lab's.
- `arm/bone-bending.md`: the humerus's soft and stiff walls; the forearm's turn 1.41°; the soft and stiff sets (1092 / 1077 µε, 14.6 mm; 530 / 609 µε, 5.5 mm); the tissue curl's 4.1 mm (2.8–6.4) and the line curl's 5.1 mm; the frame bullet (now in the numbers).

## 6. For the owner

1. **The frame's bending.** The pivots' sideways forces would also bend each bone and change the forearm's strains. Only the hand's twist uses the frame now. Adding the frame's moments to each bone's strain is the next step of bone round 2's §4.3 plan.
2. **The hold** is at the model's locked pronation joint (radial head). When pronation is free and its muscles are line muscles, their pulls would be the hold (bone round 2 §4.3 item 1).
3. **The ramp latency** (section 3.3): build the threshold-and-delay trigger together with a measured catch-up size, or keep the slip trigger alone.
4. **The guard's size** (0.1 of the need across) is a numerical choice. A measured absolute margin for a whole hand would replace it (R21c: `kinoshita1996b`, closed).
5. **`fit-to-person`'s finding** in section 4.2 (pulling down no longer errs the same way for all five men) is now in the chapter.
6. **Register `cole1988`** (and R21c's other new ids) so that the chapter can link it.

## 7. Checks

See the execution-ledger entry of 2026-11-19 (bone round 3, grasp round 4 and the lab fixes).

## New sources

None registered (the registry was not edited). Used and not yet registered:

| Proposed id | Citation | DOI | Licence | Read | Used for |
|---|---|---|---|---|---|
| `cole1988` | Cole KJ, Abbs JH (1988). Grip force adjustments evoked by load force perturbations of a grasped object. J Neurophysiol 60:1513–1522 | 10.1152/jn.1988.60.4.1513 | publisher | abstract (R21c) | the reflex's 150 ms rise |
| `johansson1992b` | Johansson RS, Häger C, Riso R (1992). Somatosensory control of precision grip during unpredictable pulling loads. II. Changes in load force rate. Exp Brain Res 89:192–203 | 10.1007/BF00229016 | closed | abstract (R21c) | the ramp-latency fit (recorded) |
| `johansson1992a` | Johansson RS, Riso R, Häger C, Bäckström L (1992). … I. Changes in load force amplitude. Exp Brain Res 89:181–191 | 10.1007/BF00229015 | closed | abstract (R21c) | the step's rule (catch-up matches the load) |

Registered ids used: `multis-simtk`, `tingart2003`, `lamas2023`, `carrillo2020`, `shiode2024`, `arney2025`, `kohn2018`, `saul2015`, `hiramatsu2015`, `johansson1987`, `willemet2025`, `gordon1991`.
