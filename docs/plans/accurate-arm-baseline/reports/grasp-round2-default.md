# Grasp round 2: the lumped grasp as the default

Lane H, 2026-11-18. Base `feature/accurate-arm-baseline` at `24657581` (tissue round 14). The owner approved this on 2026-11-18: make the H1 grasp (`line-model-round-wrist-hand.md`, section 3; R18e stage H1) the default, so that a held weight is carried by the finger flexors and the handle's friction, not welded to the hand.

**Labels.** "Measured" numbers are printed by this round's runs (section 6). **Chosen** marks a value no source gives. Registry ids are in `reference/sources/`. No new sources.

## Summary

| Item | Outcome |
|---|---|
| 1. The controller counts the handle | **Done, bit-exact where there is no grasp.** `ForceElement::counted_by_controller` (default false). `Model::track` and `track_ahead` count the elements that say true; the handle says true. With no such element the inverse dynamics get the same empty force list as before. With `KENOMA_HAND=welded`, every run reproduces its base numbers to the last printed digit, step counts included (723, 746, 2,012). |
| 2. The grasp is the default | **Line model:** every test that holds a weight holds it in the handle. The grasp is a free coordinate, tracked by `track_ahead` (or by `track_coordinates_ahead` in the real elbow). **Tissue arm:** the grasp is held closed on the handle, the same way the wrist is held (`tissue_arm::held_line_definition`, `ElbowSettings::hold`). `KENOMA_HAND=welded` (`Hold::Welded`) restores the welded hand everywhere. |
| 3. Re-run | Every weight-holding test passes on the grasp. **The 2 kg tissue curl: see section 4.** Finger flexors, wrist and elbow loads and the strays are compared with the welded hand in section 3. |
| 4. Re-measured numbers | The tests' quoted numbers are updated (welded values kept for `KENOMA_HAND=welded`). The chapter numbers are listed in `book-pass-numbers.md`. |

Known gaps, recorded and not fixed (they need stage H2, which comes after the carpus): **FDP:FDS is 0.98, not the measured 1.6** (`kursa2005`); **FPL is not in the grasp** (the thumb has no coordinate); **tenodesis is abrupt** (the finger joints' own passive moments, `kuo2012`, are not modelled).

## 1. The controller

- `biomech::joint::ForceElement::counted_by_controller(&self) -> bool`, default `false`. The forms of the controller that track every coordinate (`track`, `track_ahead` and their `PathMemo` forms) add the forces of the elements that answer true to the inverse dynamics of step 2 (`task.rs`, `Model::counted_element_forces`). `track_coordinates` already counted every element and is unchanged.
- **Why not "unify" by counting every element in `track_ahead`?** That would change every run that has passive elements and uses `track_ahead`: the moving girdle's capsule lines, and the tissue elbow, whose bodies the line model stands in for. The owner's rule wants that bit-exact. The flag counts only what has to be counted.
- `HandleContact` (the grasp's handle) answers true. Nothing else does.
- **Evidence.** A focused test, `biomech/tests/task.rs::the_controller_of_every_coordinate_counts_only_the_elements_that_ask`, checks three things. An element that does not ask leaves the wanted joint force the same to the bit. One that asks is counted exactly as `track_coordinates_ahead` counts it, to 1e-12. And the push lowers the force wanted. Every welded run reproduces its base numbers (section 6).
- With the handle counted, the grasp curl runs on `track_ahead`. Before, it needed `track_coordinates_ahead` with every coordinate named. Both give the same result: elbow stray 0.018° and FDS + FDP 58–119 N, as in H1.

## 2. The grasp as the default

### 2.1 Holding an object (`biomech_arm::grasp`)

- `GraspDefinition::held: Option<HeldObject { mass, squeeze }>` (serde default, not written when absent; `arm.json` is unchanged).
- `ArmDefinition::grasping_squeezing(mass, squeeze)` adds the grasp (`with_grasp`) and closes the fingers on the handle. The fingers stop at the angle where the handle pushes back with `squeeze`: closure + N/(k·lever) = 61° + 0.29° = **61.29°** for 2 kg. To close them, the fingers body is turned, together with its tendon ends, its landmarks and its reference angle. Every coordinate keeps its meaning and only the reference pose moves. So a held grasp (`holding`) is held closed on the handle. A test checks that every muscle path is unchanged at every grasp angle. The object is carried half at the palm's contact and half at the fingers'. Their mean lies **0.156 mm** from `grip`, the handle's centre, where the welded weight sat (test `an_object_held_in_the_handle_sits_at_the_grip_and_closes_the_fingers_on_it`). The atlas mesh files of the fingers are not turned. Only drawing would show that.
- `ArmDefinition::grasping(mass)` uses the squeeze that holds the whole weight across the handle still, W/(2μ) = 33.8 N for 2 kg. `grasping_through(mass, motion, times)` plans the squeeze for a motion (`planned_squeeze`). It takes the largest, over the motion, of the object's load across the squeeze (its weight less its mass times the handle's acceleration) over 2μ. For the 2 kg curl that is 34.1 N.
- `Arm::assemble` adds the `HandleContact` element by itself whenever an object is held and the grasp is a free coordinate. When the grasp is held, the handle lies within one rigid body and adds nothing.
- `grasp::Hold { Grasp (default), Welded }` names the choice. The tests read it from `KENOMA_HAND` (`tests/common/hand.rs`, which also gives `holding_weight`, `reference_with` and `every_10_ms`). `common::pose` puts the grasp at its reference angle.
- **The squeeze is constant**, at the motion's largest need, so the least friction margin is 1.00. People hold a margin above slip and change their grip force with the load. That is not modelled (**chosen**, as in H1). See the owner items.

### 2.2 The tissue arm's held-object coupling (`tissue_arm::held_line_definition`)

The tissue elbow and its nine-muscle line model hold every joint but the elbow. In the grasp, `held_line_definition` adds the grasp to the whole arm, closes it on the handle and carries the object at the contacts. Then it keeps the nine muscles that have bodies and holds the grasp with the other joints. The fingers ride with the hand, curled round the handle, and the weight reaches the hand through them. `TissueElbow::new` uses it through `ElbowSettings::hold` (default `Hold::Grasp`). So do the line model of the nine (`tissue_lift.rs`), the recording's arm (`curl_export.rs`) and bone strain's line model (`bone_strain.rs`).

**What this leaves out, on purpose.** The finger muscles have no tissue bodies. Like every other muscle without one (FCR, FCU, ECRB, ED and the rest), they are not in the tissue arm. So their pull across the elbow is not counted. In the line model's 2 kg curl it is between −0.13 and +0.23 N·m with the grasp, against −0.09 to +0.19 N·m welded (section 3.1). That is at most 0.04 N·m of difference, about 0.5 % of the elbow's 7–8 N·m. Counting it would need line muscles beside the bodies in the tissue arm, which none of the forearm muscles have yet. That is the tissue lanes' work.

## 3. Weights held by the grasp against the welded hand (measured)

### 3.1 The atlas arm's 2 kg curl (`atlas_lift.rs`, `grasp.rs`)

Every joint is held but the elbow (and, in the grasp, the grasp itself). Rigid tendons unless stated.

| | Welded | Grasp |
|---|---|---|
| Elbow stray (rigid; stretching) | 0.018°; 0.029° | 0.018°; 0.029° |
| Fibre work (rigid; stretching) | 8.953; 9.143 J | 8.966; 9.062 J |
| Steps (rigid; stretching) | 723; 746 | 739; 856 |
| FDS + FDP tension | 27.6–33.4 N | **58.1–119.0 N** |
| FDS; FDP | 16.2–21.9; 11.5 N | 31.4–62.1; 26.7–57.0 N |
| Interossei | — | 18.1–35.1 N |
| Long finger extensors (ED, EI, EDM) | 8.9–16.4 N | 13.5–19.7 N |
| Sum of tensions across the wrist (largest) | 148.4 N | **234.0 N** (+58 %) |
| Sum of tensions across the elbow (largest) | 558.4 N | **602.2 N** (+8 %) |
| Finger muscles' elbow moment | −0.088 to +0.193 N·m | −0.131 to +0.227 N·m |
| Least friction margin | — | 1.003 (no slip) |

The flexors are loaded most at the start, with the forearm low (119 N at 20°), where the object's weight pulls the fingers open across the handle. They are loaded least with the forearm raised (58 N at 110°). In the welded hand the controller already uses FDS a little as an elbow flexor, and FDP is held at the activation floor. With the wrist held, the flexors' pull at the wrist is taken by the held joint, not by the extensors (section 3.2 has the wrist free).

### 3.2 The whole arm with 1 kg, wrist free (`atlas_shoulder.rs`)

| | Welded, rigid | Grasp, rigid | Welded, stretching | Grasp, stretching |
|---|---|---|---|---|
| Largest stray | 0.35° | 0.37° | 0.32° | 0.25° |
| Largest error at the end | 0.01° | 0.00° | 0.02° | 0.02° |
| Fibre work; gained; tendons | 10.16; 9.29; 0 J | 10.10; 9.23; 0 J | 10.81; 9.94; 0.52 J | 10.72; 9.85; 0.49 J |
| ECRL; ECRB (largest activation) | 0.115; 0.112 | **0.155; 0.165** | 0.118; 0.122 | **0.158; 0.175** |
| FCR; FCU | 0.039; 0.027 | 0.010; 0.010 | 0.041; 0.024 | 0.010; 0.010 |
| FDS; FDS radial; FDP | 0.014; 0.013; 0.031 | **0.061; 0.030; 0.117** | 0.018; 0.013; 0.027 | **0.066; 0.031; 0.117** |
| ED | 0.237 | 0.207 | 0.247 | 0.216 |
| Interossei | — | 0.27 | — | 0.26 |

This is the co-contraction that R18e (section 7.2), `goislard2012` and ARMS predict for a power grip. The radial wrist extensors work about 40 % harder to balance the finger flexors' pull at the wrist, and the wrist flexors fall to the floor. The moving girdle's run passes on the grasp as well.

### 3.3 The real elbow's 2 kg curl (`real_elbow.rs`): the elbow's load

| | Welded | Grasp |
|---|---|---|
| Largest departure (hinged; real) | 0.018°; 0.023° | 0.018°; 0.021° |
| Peak joint force | 488 N at 31° | **529 N at 30°** (+8 %) |
| Ulna on humerus; radius on humerus at the peak | 411; 86 N | 471; 74 N |
| Holding at the end (110°) | 269 N | 272 N |
| Peak over the weight; holding over the weight | 24.9; 13.7 | 27.0; 13.9 |
| Deepest overlap, % of the cartilage | 16.7 | 20.5 |
| Largest slide; tip or twist | 1.15 mm; 2.5° | 1.14 mm; 2.4° |
| Stored in ligaments; cartilage | 2.5; 28.6 mJ | 2.3; 31.7 mJ (plus 3.1 mJ in the handle) |
| Fibre work (hinged; real); steps | 8.953; 9.053 J; 723, 2,012 | 8.966; 9.048 J; 739, 2,121 |

The rise is in the ulnohumeral contact. **(judgement)** The likely reason is that the humeral head of FDS, now loaded by the squeeze, pulls across the elbow. The finger muscles' elbow moment (section 3.1) is small, but their tension presses the joint together. No run separates that cause. The model's contact energy now includes the handle's elastic energy, so the cartilage's is reported with it taken out.

## 4. The 2 kg tissue curl

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, on the defaults: 8 mm cubes, 8 threads, `nice -n 10`, with the machine shared (load 6–12). The welded column is tissue round 14's recorded run on this same base. No second long run was made for it.

| | Welded (round 14) | **Grasp (this round)** |
|---|---|---|
| Claim | MET, 110.3°, 0.20° off | **MET, 110.3°, 0.19° off** (turning at −0.034 rad/s) |
| Largest stray (lead-in) | 1.51° (0.88°) | **1.49° (0.89°)** |
| Moment at the end: tissue; line muscles in the same state | 6.88; 16.22 N·m | 6.86; 15.74 N·m |
| Into bone; between paired muscles (1 mm limits) | 0.39; 0.40 mm | 0.39; 0.40 mm |
| Deepest overlap of any two surfaces | 2.01 mm (biceps long in brachioradialis) | 2.05 mm (the same pair, at 0.60 s) |
| Newton iterations (per tissue solve) | 6,550 (8.7) | 6,356 (9.4; 383 solves, 583 searches) |
| Steps; whole run | 1,048 s; 1,324 s | 1,055 s; 1,309 s |
| Fibre work; work on the skeleton; damping | 12.78; 11.10; — J | 12.64; 11.08; 0.72 J |
| Stored by the contact updates | +0.32 J | +0.31 J |
| Peak memory | 442 MB | 496 MB (1.09 GB resident by `time`) |
| The line model of the nine: stray; fibre work | — | 0.022°; 8.958 J |

**The claim is met.** In the tissue arm, the grasp changes only the hand's mass distribution: the fingers are curled round the handle and the object sits at the contacts. So the curl moves by a few hundredths. The recording is rewritten (`models/arm/recordings/elbow-curl.kenrun`, 2,015,408 bytes, as before). No stress file was asked for.

## 5. Tests changed

- `biomech/tests/task.rs`: the new counted-element test.
- `biomech_arm/tests/grasp.rs`: the curl now runs on `track_ahead`, with the handle added by `assemble`. It is measured against the welded hand (`curl(Hand)`), and it also asserts that the grasp loads the flexors beyond anything the welded hand does. The new test of the held object's place.
- `atlas_lift.rs`, `atlas_shoulder.rs` (the three whole-arm runs) and `real_elbow.rs` (the hinged and the real curl): they hold the weight as `KENOMA_HAND` says, with any number of coordinates. Their quoted numbers are given for the grasp, and the old ones are kept for the welded hand.
- `tissue_lift.rs`, `curl_export.rs`, `bone_strain.rs`: the nine-muscle line model through `held_line_definition`. `bone_strain.rs`'s "weight alone" arm (every body nearly massless) stays welded. With the hand's mass at 1e-9 kg the grasp's fingers would be heavier than the hand. Its tests check only that strain is linear in the weight.
- **Not changed: the laboratories** (`biomech_labs`: the weight curl and the real elbow's "hold a weight"). They still weld the weight. Their chapters describe a hand that is one body, and switching them changes what the reader sees and every number quoted there. This is the owner's decision (section 7).

## 6. Checks

- **Workspace tests** (measure profile, base `24657581` unchanged since): **1,212 passed, 8 failed**, 99 ignored. The 8 are tissue round 14's, every one: wrist strength (ulnar deviation), the supraspinatus fibre range, the biceps twitch, the weight-curl lab's 9 kg run ×2, the chapter force table, the joint-levers step and the fit-to-person table. None comes from this round.
- **Welded reproduces the base** (`KENOMA_HAND=welded`): `atlas_lift`, `atlas_shoulder` (three whole-arm runs) and `real_elbow` pass with their round-14 numbers. Every printed digit is the same, step counts included.
- **Clippy** (`biomech`, `biomech_arm`, `arm_builder`, all targets): clean. rustfmt on the files changed (`arm_builder/src/elbow/seating.rs`'s format diff is not this round's).
- `arm_builder --check` passes (`arm.json` unchanged: `held` is not written when absent). `python3 tools/book/sources.py check`: 1,893 sources ok.
- `./book/build.sh` (WASM and mdBook): built. **labcheck:** 100 laboratories, 0 failed.
- **Runs:** the tissue curl took 22:07 wall, 1.09 GB resident, `nice -n 10`, 8 threads. The weight-holding line-model tests take seconds each.

## 7. For the owner

1. **The laboratories** still weld the weight (section 5). Switch them to the grasp, with the chapters to follow, or keep the welded hand there as the simpler teaching picture.
2. **The squeeze is constant**, at the motion's largest need, with no safety margin (least margin 1.00). Measured grip forces stay above the slip limit and follow the load as the arm moves. Adopting that needs sources not yet in the registry (for example Westling & Johansson 1984 and Flanagan & Wing 1993, not read for this round).
3. **The tissue arm leaves out the finger muscles' pull across the elbow** (at most 0.04 N·m of difference from the welded hand in the line model), as it leaves out every forearm muscle without a body.
4. **The H2 gaps** (FDP:FDS 0.98 against 1.6, no FPL, abrupt tenodesis) stand until the finger joints and the thumb are built, after the carpus.
