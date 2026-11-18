# P18: why the elbow moment halves on the volume's surfaces

Round P18, written on 2026-11-17, on branch `worktree-agent-a2a2f8bc9d46b1bcb` (from `feature/accurate-arm-baseline` at `190c19fe`). Round P13 (`p13-arm-volume-pipeline.md`, section 7) found that with `TISSUE_PATH=surfaces=volume` the elbow moment after the curl's first 12 steps is 2.0–2.1 N·m against 3.9 N·m on the atlas surfaces, and did not find the cause. This round takes the moment apart body by body, finds the cause, fixes it on the volume path, and separates what is left into its sources.

**Labels.** "Measured" is a number this round's runs printed (files in section 8); **(judgement)** is a reading no measurement decides. Wall times were taken at a machine load of 3–20 and are for the record only.

## Summary

1. **The cause is a build error, and it is fixed.** On the volume's surfaces the long head of biceps touches the humerus not only in the groove but with its internal tendon and, 1–2 cm above the elbow, with its distal tendon. The `held_on = ["humerus"]` rule of `tissue-spec.toml` (meant for the tendon of origin in the groove while the shoulder is held) bound every tendon cube it touched, so 16 nodes of the distal tendon and 14 at the top of the belly were fixed to the humerus. After 12 steps the long head's belly carried 190 N, and **117 N of it went into the humerus through the 16 distal nodes**; 29 N reached the radius (atlas: 115 N in the belly, 101 N at the radius). The volume's definition now binds only the tendon of origin (`held_tendon_of_origin_only`, written by `arm_builder --volume`; absent from `tissue.json`).
2. **With the fix the moment after 12 steps is 3.50 N·m (19.274°), against 3.905 N·m (19.372°) on the atlas** and 2.115 N·m (18.867°) before. The fix recovers 1.38 of the 1.79 N·m.
3. **The remaining 0.41 N·m (−10 %) is real model difference** and is accounted for body by body (section 4): the biceps long head delivers 0.61 N·m less (it presses 31 N into the brachialis it now lies on, against 5 N, and its pull reaches the radius at 19.3 mm instead of 21.6 mm), the triceps' passive pull 0.17 N·m more (smaller insertions, longer lateral belly), the pronator teres 0.15 N·m less (it presses on the radius it now touches), and the larger brachioradialis 0.44 N·m more.
4. **Other differences checked and found not to matter for the moment:** fill fractions of the cubes (0.34–0.48 mean on both), muscle volumes on the lattice (within 1–10 %, the forearm muscles up to 28 % larger), fibre angles, internal tendon placement (more cubes, same place), the fat, fascia and filler labels (not bodies in the solver: no resistance on either path).
5. **Bindings:** the binding rule (every corner of every cube that holds a footprint vertex) binds 30–70 % more nodes on the even 2 mm triangles than on the atlas's sparse ones (brachialis 208 against 141, triceps lateral 233 against 170, medial 180 against 108; the biceps insertion 33 against 12). This is a dependence on the triangle density, not on the footprint (section 3.2); it moves the moment by a few per cent at most.
6. **With `interfaces=shared` on the fixed bodies** (section 5) the moment after 12 steps is 2.91 N·m (P13: 1.96), the 12 steps take 196 iterations (P13 219), the turning 1,120.
7. **The whole 2 kg curl on the volume's surfaces does not complete** (section 6): with contact it **failed** after 3 h 47 min (a tissue solve not converged, 5.17 N left, just above the elbow in front); with `interfaces=shared` it was **stopped** after 9 h 31 min with no result. The 12-step iteration counts (shared 196 against contact 238 and the atlas's 296) do not predict the moving curl.
8. **Recommendation** (section 7): build the next tissue round on the volume's surfaces, but keep the atlas as the default until a curl completes on them; they are not yet a drop-in replacement.

## 1. What was measured, and how

New in `crates/biomech_arm/tests/volume_moment.rs` (tests only; nothing on the default path):

- `the_bodies_as_built_side_by_side` (ignored): for both definitions on 8 mm cubes, each body's cubes, muscle and internal-tendon cubes, fill, lattice and muscle volume, bound nodes by link and by part (origin tendon / belly / insertion side, from the stations), tied nodes, surface points and those active in contact, footprint vertices and areas, lengths, fibre angles and optimal lengths, and the line muscle the controller reasons with.
- `measure_the_moment_body_by_body` (ignored): the curl's setup and first steps as `solver_cost.rs`, printing after the first balance, the turn and every step: each body's activation; its attachment force and elbow moment link by link (the moment from the force and moment about each link's origin through `Multibody::generalized_force`, so the bodies' shares add up to the tissue's joint force exactly, checked at every phase); its contact force and elbow moment bone by bone; its tie force; what it presses on each neighbour with; its fibres' mean stretch and active stress; the tension it carries along itself station by station (`TissueArm::slab_account`) and the binding force station by station; its line muscle's tension, moment arm and moment.
- `the_volume_binds_the_long_head_to_the_humerus_only_by_its_tendon_of_origin` (run with the workspace): the regression test of the fix.

`cargo measure -p biomech_arm --test volume_moment -- --ignored --nocapture --test-threads 1`, `TISSUE_PATH` as everywhere.

## 2. The cause: the long head's distal tendon bound to the humerus

The long head's surface touches the humerus over these patches (vertical coordinate `y` of the world frame, mm; the humeral head is at about 1,340 and the joint line at 1,035):

| Surfaces | Held vertices | Patches (vertices, `y` range) |
|---|---|---|
| atlas (`tissue.json`) | 101, 18.2 cm² | one: 101, 1,215–1,336 (the groove) |
| volume (`tissue-volume.json`) | 784, 24.4 cm² | 303, 1,274–1,338; 425, 1,158–1,272; 46, 1,138–1,165; 8, **1,048–1,051**; 2, 1,190–1,192 |

The solver binds a held vertex's cube when the cube is not muscle (`tissue_arm.rs`: "muscle binds to bone at its attachments and nowhere else"). On the atlas that leaves only the tendon of origin, with 6 nodes at the first station of the belly. On the volume the touching area runs down the whole shaft and reaches the distal tendon above the elbow, and the internal tendon (11 cubes against 3) lies within reach too. Bound nodes of the long head, 8 mm cubes:

| | thorax | humerus: origin tendon / belly / insertion side | radius |
|---|---|---|---|
| atlas | 8 | 90 / 6 / 0 | 12 |
| volume as P13 built it | 12 | 117 / 14 / **16** | 33 |
| volume, fixed | 12 | 117 / 4 / 0 | 33 |

(The 4 "belly" nodes of the fixed build are corners an origin-tendon cube shares with the first belly cube.)

**Where the force went** (after the curl's 12th step; binding and tension along the body from `slab_account`, N toward the origin):

| | Activation | Largest tension in the belly | Taken off by humerus nodes on the insertion side | Carried into the last station (radius) | Elbow moment of the body |
|---|---|---|---|---|---|
| atlas | 0.293 | 114.6 | — | 100.6 | +2.503 N·m |
| volume as P13 built it | 0.473 | 189.8 | −117.0 (stations 51, 52, 54) | 29.1 | +0.389 N·m |
| volume, fixed | 0.312 | 133.5 | — | 89.5 | +1.889 N·m |

Before the fix the long head's pull on the radius stayed at its resting value (32 N at the first balance, 30 N after 12 steps) whatever its activation: the distal binding took every newton the fibres added. The controller, which does not know this, raised the activation to 0.47 and the model-error estimate to −2.72 N·m (atlas −1.21), and the elbow fell 0.5° further. This is the whole of P13's "half the moment": at the first balance, before any activation, the volume's moment was already 1.56 against 1.57 N·m.

**Fix (volume path only).** `TissueMuscleDefinition::held_tendon_of_origin_only` (`#[serde(default)]`, written only when true): a held vertex is bound only if its cube is tendon on the origin's side of the belly (its station before the first station holding a muscle cube). `arm_builder --volume` sets it for every muscle with a held area (the long head); `tissue.json` does not carry it, so the atlas bodies are built exactly as before. The rule is what `tissue-spec.toml` says the binding is for ("the long tendon of origin is bound to the humerus where it lies in the groove and over the head of the humerus"); on the atlas it would also drop the 6 belly-start nodes, which is why it is not applied there **(judgement: the owner may want it on the atlas too; it would change the default path)**.

**Bit-exactness off.** With the default `TISSUE_PATH` the setup and 12 steps of `solver_cost.rs` give 126 / 322 / 296 iterations, 19.372093° and 3.905026 N·m, as in P13; the code path with the flag absent is the same expression (`belly_start` is `None`), and `arm_builder --check` passes (`tissue.json` and every report unchanged).

## 3. The bodies as built, side by side (8 mm cubes)

### 3.1 Lattices, volumes, fibres

| Body | Muscle cubes (atlas / volume) | Internal-tendon cubes | Mean fill (cubes under 0.25) | Muscle volume cm³ | Fibre angle | Optimal lengths 10/50/90 % mm | Line F₀ N |
|---|---|---|---|---|---|---|---|
| biceps long | 356 / 373 | 3 / 11 | 0.41 (235) / 0.38 (267) | 86.8 / 86.7 | 5.2° / 3.8° | 117/121/131 / 106/116/138 | 418.0 / 432.6 |
| biceps short | 277 / 306 | 9 / 15 | 0.40 / 0.38 | 63.1 / 64.2 | 1.7° / 3.3° | 90/109/143 / 88/115/137 | 284.8 / 296.7 |
| brachialis | 365 / 377 | 13 / 14 | 0.36 / 0.34 | 71.6 / 72.1 | 39.0° / 39.6° | 64/86/100 / 53/70/85 | 453.1 / 461.3 |
| brachioradialis | 361 / 389 | 2 / 2 | 0.37 / 0.37 | 73.2 / 79.1 | 4.6° / 4.5° | 125/143/182 / 120/138/168 | 232.3 / 254.8 |
| pronator teres | 120 / 147 | 0 / 0 | 0.19 / 0.20 | 12.1 / 15.5 | 12.3° / 10.9° | 49 | 125.9 / 161.1 |
| ECRL | 155 / 178 | 5 / 8 | 0.23 / 0.24 | 21.4 / 23.6 | 12.8° / 14.0° | 57/81/95 / 52/81/91 | 158.6 / 187.3 |
| triceps long | 498 / 532 | 0 | 0.48 / 0.47 | 127.6 / 132.8 | 3.5° / 3.5° | 134 | 505.1 / 520.4 |
| triceps lateral | 493 / 521 | 0 | 0.48 / 0.48 | 126.1 / 129.4 | 50.4° / 56.1° | 90 | 733.2 / 742.6 |
| triceps medial | 315 / 310 | 0 | 0.40 / 0.40 | 64.7 / 63.8 | 25.1° / 32.8° | 114 | 285.8 / 288.9 |

- **Fill fractions** do not differ: the even 2 mm triangles enclose the same tissue per cube as the atlas's (the lattice holds 1.005–1.027 of each surface's volume on both). Not a source.
- **Volumes**: the arm muscles within 1–4 %; the forearm muscles larger (pronator teres +28 %, ECRL +10 %, brachioradialis +8 %), because they grew into the forearm's gap (P13 section 3.1). Real: the volume's rule for the gap. The line muscles' peak forces follow the volumes (`line_peak_force`), so the controller's picture changes with them.
- **Fibre fields and internal tendons:** the fibre angles to the line agree within 1.5° except the triceps medial and lateral heads (+6–8°, real: their volume shapes). The internal tendons lie where the spec puts them (core band, face away from the humerus) and take more cubes (biceps long 11 against 3) because the volume's biceps has more cubes across its core; the fitted conduction ratios differ (biceps long 4.9 against 59.9 on the 5 mm report) but the median fibre path still meets the measured fibre length by construction. The brachialis's fibre paths are shorter (median optimal length 70 against 86 mm), which the path-gain rule turns into a slightly different force–length operating point (its fibres' mean stretch 0.94 against 0.90 after 12 steps). These are real consequences of the shapes **(judgement)**.

### 3.2 Footprints and bound nodes

| Body | Origin vertices, cm² (atlas / volume) | Insertion vertices, cm² | Bound nodes by link (atlas / volume) |
|---|---|---|---|
| biceps long | 9, 1.16 / 12, 0.33 (scapula) | 12, 1.40 / 79, 2.30 | thorax 8 / 12, humerus 96 / 121 (fixed), radius 12 / 33 |
| biceps short | 26, 0.45 / 18, 0.53 | 113, 3.94 / 83, 2.50 (tie to long head) | thorax 12 / 16 |
| brachialis | 92, 35.96 / 1,154, 37.67 | 37, 4.20 / 159, 4.90 | humerus 141 / 208, ulna 36 / 44 |
| brachioradialis | 73, 4.11 / 145, 4.26 | 118, 1.76 / 61, 2.04 | humerus 38 / 38, radius 22 / 22 |
| pronator teres | 86, 5.03 / 166, 5.04 | 73, 1.01 / 43, 1.35 | humerus 39 / 45, radius 16 / 18 |
| ECRL | 134, 4.61 / 173, 5.17 | 60, 0.70 / 34, 1.02 | humerus 48 / 58, hand 16 / 12 |
| triceps long | 62, 5.62 / 118, 3.41 | 69, 2.53 / 69, 2.26 | thorax 47 / 44, ulna 26 / 22 |
| triceps lateral | 134, 32.17 / 1,112, 33.73 | 93, 1.64 / 30, **0.86** | humerus 170 / 233, ulna 16 / 12 |
| triceps medial | 58, 23.55 / 718, 22.09 | 66, 6.78 / 16, **0.47** | humerus 108 / 180, ulna 39 / 12 |

- **Footprint areas** agree within 5 % for the broad origins (brachialis, triceps lateral and medial, the epicondylar origins); they differ where P13 said: the triceps' common tendon (medial 0.47 against 6.78 cm², lateral 0.86 against 1.64; real consequence of the volume's "deeper voxel wins" between tendons, a build choice to change next round) and the long head's scapular origin (0.33 against 1.16 cm²).
- **Bound nodes** follow the vertex density as much as the area. A node is bound when any vertex of the footprint lies in one of its cubes; the atlas's 4–8 mm triangles leave cubes of a broad footprint with no vertex, the volume's 2 mm triangles leave none. So the same 36–38 cm² brachialis origin binds 141 nodes on the atlas and 208 on the volume, the biceps insertion 12 against 33. This is a **discretisation artefact of the binding rule** on the atlas side as much as on the volume side **(judgement)**: the volume's count is the one that represents the footprint. Its effect on the moment is small (the brachialis delivers 1.10 against 0.97 N·m at 0.18 against 0.17 activation); a binding by footprint area per cube would remove the dependence.

## 4. The moment after 12 steps, body by body

Elbow moment of each body (attachments plus its contact with bone), N·m, after the curl's 12th step (2 kg, 5 ms steps, 20° held):

| Body | atlas | volume as P13 built it | volume fixed | fixed − atlas | Source of the difference |
|---|---|---|---|---|---|
| biceps long | +2.503 | +0.389 | +1.889 | −0.614 | presses 30.9 N into the brachialis (atlas 4.6) and 17.5 N into the short head; its pull reaches the radius at 19.3 mm (atlas 21.6) |
| biceps short | 0 (through the long head's tie: 31.6 N) | 0 (24.6 N) | 0 (21.0 N) | — | presses 9.2 N into the brachialis (atlas none) |
| brachialis | +0.974 | +1.156 | +1.098 | +0.124 | more nodes bound; insertion force at 11.7 mm (atlas 10.0) |
| brachioradialis | +0.857 | +1.333 | +1.294 | +0.437 | 8 % larger and its insertion force acts at 21.3 mm (atlas 16.6); real (grown into the forearm gap) |
| pronator teres | +0.177 | +0.050 | +0.023 | −0.154 | presses 4.6 N on the radius (−0.27 N·m; atlas 1.1 N, −0.03): on the volume it lies on the radius, on the atlas it is held off it |
| ECRL | −0.106 | −0.149 | −0.142 | −0.036 | larger; its contact with the radius +0.20 N·m |
| triceps long | −0.159 | −0.272 | −0.257 | −0.099 | passive (activation 0.011 on both) |
| triceps lateral | −0.273 | −0.334 | −0.348 | −0.075 | passive; longer belly (214 against 147 mm on 5 mm cubes), shorter insertion tendon |
| triceps medial | −0.068 | −0.058 | −0.060 | +0.008 | passive; insertion 0.47 cm² |
| **sum** | **+3.905** | **+2.115** | **+3.498** | **−0.407** | |
| of it by contact with bone | −0.017 | −0.098 | −0.070 | −0.053 | |
| elbow angle | 19.372° | 18.867° | 19.274° | −0.098° | |
| controller's model error | −1.213 | −2.721 | −1.560 | | |

**Real or built?**
- The biceps' loss to the brachialis is the shared surfaces doing what they should: the biceps lies on the brachialis with no gap, and at 20° its distal part wraps over it **(judgement: real)**. On the atlas the two surfaces lie apart in many places (P10 found nine of the twenty pairs more than 2 mm apart everywhere at rest), and the long head pressed only 4.6 N into the brachialis; the atlas's larger moment is partly that gap.
- The pronator teres on the radius, ECRL on the radius: real contact on surfaces that touch.
- The triceps' larger passive moment: a mix of real shape (the volume's lateral head) and the build choice of the triceps' insertions; section 7.2 lists the change.
- The brachioradialis: real for the volume's rule (muscles grown into the forearm's gap); whether the forearm should grow is P13's filler choice.

## 5. `interfaces=shared` on the fixed bodies

`solver_cost.rs`, setup and 12 steps, 8 threads, measure profile:

| Way | First balance | Turning (9 solves) | 12 steps | Elbow after 12 steps | Moment | Wall (load) |
|---|---|---|---|---|---|---|
| atlas, today's contact (default) | 126 | 322 | 296 | 19.3721° | 3.905 N·m | 135 s (load 15) |
| volume, contact, P13's bodies | 115 | 1,096 | 308 | 18.8668° | 2.115 N·m | (P13) |
| volume, contact, fixed | 122 | 1,240 | 238 | 19.2740° | 3.498 N·m | 432 s (load 15) |
| volume, `interfaces=shared`, P13's bodies | 56 | 784 | 219 | 18.7321° | 1.961 N·m | (P13) |
| volume, `interfaces=shared`, fixed | 49 | 1,120 | 196 | 18.9713° | 2.907 N·m | 918 s (load 13) |

- **The fix lifts both forms** by the same mechanism (shared: 1.96 → 2.91 N·m; contact: 2.12 → 3.50).
- **Iterations:** on the fixed bodies, contact takes 238 iterations in the 12 steps (P13's bodies 308; the atlas 296) and shared interfaces 196 (0.66 of the atlas's). The turning is 3.5–3.9 times the atlas's either way (1,120–1,240 against 322), as in P13: the volume's bodies start exactly touching. R13c's pass mark (under half today's iterations) is still not met.
- **Shared interfaces lose another 0.59 N·m against contact on the same bodies, and the body-by-body run says where** (`volume_moment.rs` with `surfaces=volume,interfaces=shared`, after 12 steps): the long head presses **85.5 N** into the brachialis through the tied-normal interface (contact: 30.9 N) and its pull at the radius is 60.7 N (contact 97.7 N); the short head passes 5.2 N to its tie (contact 19.7 N) and presses 30.3 N into the brachialis; the brachialis, carrying what they press into it, delivers 1.53 N·m (contact 1.10); the pronator teres presses 11.9 N on the radius (−0.61 N·m). The interfaces carry 0.2–1.8 MPa with |g − g₀| up to 1.46 mm (biceps short / brachialis), as P13 found: two 8 mm lattices cannot move one 2 mm surface identically, and the tied normal's 1.25e9 Pa/m penalty turns the mismatch into force that pulls tension out of the biceps into its neighbour. This is the method's known error at this lattice (P13 section 7), not a build error of the surfaces **(judgement)**; a loose-tissue normal law or finer lattices are what would reduce it.

## 6. The whole 2 kg curl

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight` (20° to 110° in 1 s with 2 kg, held 0.5 s), recordings to the scratch directory (`TISSUE_RECORDING_OUT`), `nice -n 10`, one at a time. The test prints only the turn to 20° and, at the end, the whole curl; it has no progress line in between.

| Way | Turn to 20° | Outcome | Wall |
|---|---|---|---|
| atlas, today's contact (default) | — | not rerun: the committed recording `elbow-curl.kenrun` is this path's, reproduced byte for byte by P16; the workspace test of it fails only its known 0.20° stray | about 16 min (brief) |
| volume fixed, today's contact | 9 solves, 339 s | **FAILED**: a tissue solve did not converge after three halvings (400 iterations, 5.17 N unbalanced, at (61, 1058, 212) mm: in front of the arm about 6 mm above the epicondyles' level, where the biceps tendon and the brachialis cross the elbow) | 3 h 47 min |
| volume fixed, `interfaces=shared` | 9 solves, 689 s | **stopped by the lead after 9 h 31 min**, no result; the lead reports it never got past 20°, which the test's output can neither confirm nor rule out | 9 h 31 min |

**So no whole curl on the volume's surfaces exists yet**, and the elbow-moment comparison rests on the setup and first 12 steps (sections 2, 4, 5), where the discrepancy is explained: 1.38 of P13's 1.79 N·m by the binding error, the remaining 0.41 N·m by the real differences of section 4.

**Why the curls fail or crawl (what is known):**
- With contact, the volume's bodies start exactly touching (zero gap on 49–86 % of each interface, P13), the worst case for unilateral contact: in the 12 steps contact still converged (238 iterations), but the turning already took 3.9 times the atlas's iterations, and the run took 3 h 47 min to reach a solve it could not finish. The place of the failure is where the biceps and its tendon wrap over the brachialis at the elbow, where after 12 steps the long head already presses 31 N into it. P15's lagged contact and P11's `ncg,lm=100` were not tried on the volume **(judgement: the first things to try)**.
- With shared interfaces the 12 steps were cheaper than contact (196 against 238 iterations), but the 12 steps are 60 ms with the elbow held at 20°: nothing slides. P10 found on the atlas that once the curl moves, re-pairing never settles (63–127 points change triangle per renewal) and the pressures from two 8 mm lattices carrying one 2 mm surface grow with slip; on the volume's surfaces after only 12 steps the interfaces already carry 0.2–1.8 MPa with |g − g₀| up to 1.46 mm (section 5), on 7–9 times as many points as the atlas's. The static 296 → 196 count therefore says nothing about the moving curl **(judgement; the run gave no per-step output to confirm where it slowed)**.

## 7. For the owner

### 7.1 Can the volume's surfaces become the model's basis?

**Not yet as a drop-in replacement; yes as the basis of the next tissue round** **(judgement)**.

- For: the moment discrepancy that held adoption back is explained. Most of it was a build error in one rule (fixed, volume path only); what remains (−10 % after 12 steps) comes from differences that are real or are known build choices, each named in section 4. Fill, volumes, fibre fields and internal tendons are equivalent or better.
- Against, today: the whole 2 kg curl does not run on them. With contact it fails after 3 h 47 min at the elbow; with shared interfaces it did not finish in 9.5 h. Peak memory is 1.0–1.4 GB against 0.37 GB, and the setup alone costs 3–4 times the atlas's iterations. Until a curl completes, the volume path cannot be validated against the atlas's recording.
- So: keep `surfaces=atlas` as the default; build the next tissue round (7.2) on the volume's surfaces; and before that round's results are judged, make one curl complete on them (lagged contact, `ncg,lm=100`, or a coarser surface cell as P13 offered).

### 7.2 What the next tissue round on them needs

Each item names what this round measured that asks for it. None of them was built here.

1. **The long head's binding, on both paths.** `held_tendon_of_origin_only` is right for the anatomy on the atlas too (it would drop the 6 belly-start nodes there and change the default path's numbers); better still, the held area should be chosen from the anatomy (the groove from the humeral head to the pectoralis major's insertion) rather than from "every vertex within 2 mm of the humerus", which on shared surfaces is most of the shaft. Before the shoulder moves, it should slide (R13c's interface table) instead of being bound.
2. **Triceps: one common tendon, and shared tendon sheets.** On the volume the medial and lateral heads reach the ulna over 0.47 and 0.86 cm² (12 nodes each; atlas 39 and 16) because between overlapping tendons the deeper voxel wins. The common tendon should be one label (the three heads' share of it tied to each head, as the short head of biceps is tied to the long), and the heads tied through their shared sheets of tendon (`triceps_sheets` of tissue round 12, rebuilt on the volume's surfaces, where the sheets are the shared interface faces themselves). The triceps' passive moment is 0.17 N·m larger on the volume after 12 steps; part of that is these insertions.
3. **Articularis cubiti ties to the capsule.** The articularis option (round 12) carves the muscle from the medial head; on the volume it should be its own label with its deep fibres tied to the capsule's surface (the capsule is already a label of the volume).
4. **Brachialis: a thin aponeurosis.** Its internal tendon is "the outer layer away from the humerus", 14 cubes on 8 mm cubes, and its fibre paths come out shorter on the volume (median 70 against 86 mm). A thin aponeurosis (a membrane on the shared biceps–brachialis face, R14g) would hold the face without taking whole cubes from the belly, and it is where the long head presses 31–86 N.
5. **Filler as a minimum around the neurovascular bundles.** P13 measured that the filler left at mid-arm (1.9 cm²) is under the real filler (2.1–3.9 cm², with 0.9 cm² of bundles). The next volume should keep the measured filler as a floor where the bundles run (BodyParts3D vessel meshes FJ2268–FJ2373), pushing muscle back. On the solver side the filler is not a body yet (no resistance on either path); a filler body, or the interfaces' loose-tissue law across it, is what makes it count.
6. **Fascia and skin as membranes.** At 2 mm cells the deep fascia (0.6–0.8 mm) and the skin cannot be voxels (P13: fascia keeps 58 of 150 cm³, skin grows to 350 from 252 cm³). They should be built as membranes on the envelope and outer surfaces (R14g, R14h).
7. **Binding by area, not by vertex.** Bound nodes depend on vertex density (section 3.2): the same brachialis origin binds 141 or 208 nodes. A binding weighted by the footprint's area in each cube would make the atlas and volume paths agree on what is bound.
8. **The interfaces' normal law.** With `interfaces=shared` the tied normal's penalty carries 0.2–1.8 MPa and takes 0.6 N·m off the elbow against contact (section 5). A normal stiffness from loose tissue (R13c section 4.4), or finer lattices, before shared interfaces are judged on the curl.

## 8. Runs and checks

**Toggles.** One new field, no new `TISSUE_PATH` key: the fix belongs to the volume's definition, which is itself the `surfaces=volume` toggle of P13.

| What | Where | Default | Off |
|---|---|---|---|
| `held_tendon_of_origin_only` | `TissueMuscleDefinition` (`biomech_arm::tissue_definition`), read in `MuscleBody::build` (`tissue_arm.rs`), written by `arm_builder --volume` (`crates/arm_builder/src/tissue.rs`) | false, absent from `tissue.json` | the same expression as before (`belly_start` is `None`): with no `TISSUE_PATH` the setup and 12 steps give 126 / 322 / 296 iterations, 19.372093° and 3.905026 N·m, P13's numbers; `arm_builder --check` passes |

`models/arm/tissue-volume.json` was rebuilt (`arm_builder --volume`; one line per affected muscle, the long head's) and `arm_builder --volume --check` reproduces it, before and after merging `feature/accurate-arm-baseline` at `e95ee8ce`. Merging `c016903c` changed the builder (new matrix constants, a larger triceps medial origin: 29.2 against 22.1 cm²), so `tissue-volume.json` was rebuilt again (`0bc3e72b`); every run in this report was made on the definition before that merge, and the 12-step numbers on the merged definition were not re-measured. After the merge: `arm_builder --check` and `--volume --check` pass, clippy is clean and the regression test passes.

**Runs** (all `nice -n 10`, 8 threads, measure profile, one at a time; outputs kept in the session's scratch directory, not committed):

| Run | Test | `TISSUE_PATH` | Wall | Peak memory |
|---|---|---|---|---|
| bodies side by side | `volume_moment::the_bodies_as_built_side_by_side` | — | about 1 min | — |
| atlas, 12 steps, body by body | `volume_moment::measure_the_moment_body_by_body` | — | 1:43 | 0.37 GB |
| volume as P13 built it, 12 steps | same | `surfaces=volume` | 6:15 | 0.98 GB |
| volume fixed, 12 steps | same | `surfaces=volume` | 8:01 | 1.44 GB |
| volume fixed, shared, 12 steps | same | `surfaces=volume,interfaces=shared` | about 15 min | — |
| cost, atlas | `solver_cost::measure_the_curl_setup_and_its_first_steps` | — | 2:15 | 0.36 GB |
| cost, volume fixed | same | `surfaces=volume` | 7:12 | 1.07 GB |
| cost, volume fixed, shared | same | `surfaces=volume,interfaces=shared` | 15:18 | 0.99 GB |
| whole curl, volume fixed | `tissue_lift::measure_the_tissue_elbow_curling_a_two_kilogram_weight` | `surfaces=volume` | 3:46:58, **failed** | 1.38 GB |
| whole curl, volume fixed, shared | same | `surfaces=volume,interfaces=shared` | stopped at 9:31:00, no result | |

**Checks.**
- `cargo test --workspace --no-fail-fast`: 1,137 passed, 4 failed, of the known seven (wrist strength, the atlas 2 kg curl, the shoulder fibre lengths (supraspinatus), `a_muscle_held_at_both_ends_pulls…`), with the new regression test passing.
- `cargo clippy -p biomech_arm -p arm_builder --all-targets`: clean. rustfmt on the changed files.
- `./book/build.sh` (with the wasm32 build of `biomech`): built.
- `node tools/labcheck/labcheck.mjs`: 100 laboratories, 0 failed.

## Sources

No new sources. The anatomy of the long head's course (the groove, the tendon of origin) is `gray1918` p. 443 as `book/src/arm/anatomy.md` cites it; the bindings' rule is `models/arm/tissue-spec.toml`'s.
