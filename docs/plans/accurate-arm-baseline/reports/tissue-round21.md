# Tissue round 21: the bodies on M1's passive curve, ECRB against ECRL as built, the whole triceps against Murray, the curls re-run

Lane T, 2026-11-29. Base `feature/accurate-arm-baseline` at `dc2af0ef` (equal to GitHub's main after the history rewrite of 2026-11-29). The lead's tasks, in order: give the tissue's fibres `persad2021`'s passive curve; measure ECRB's overlap with ECRL on the two muscles' shapes as built and find its cause; test the three triceps heads together against `murray2002` like for like; re-record the default curl and re-run ECRB's; if time allows, the `TissueElbow::follow` hook for the two-way vein load.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/r21/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`.

**Power and load.** Every run was at the 45 W limit, with the carpus and hand lanes' builds and runs beside it (load 8–20 on 24 threads) and at most two of this round's long runs at once (`nice -n 10`, 6–8 threads each). Wall times are for the record only; costs are compared by counts.

## Summary

| Task | Outcome |
|---|---|
| 1. Tissue fibres on `persad2021` | **Done.** `BellyArchitecture` carries a `PassiveForceLength`; every body takes its line muscle's (`[fibre_dynamics.passive]`). The relaxed lateral triceps' body at the curl's end: 177.5 → **47–53 N** against its line's 8.8 N. What is left is the body's spread of fibre stretch (a third of its volume beyond l 1.2, cubes to 1.8) on the curve's extrapolation beyond l 1.34 (R43a), not a second curve. |
| 2. ECRB against ECRL | **Cause: geometry, kept by the interface law, not motion.** As built ECRB lies 1.23 mm in ECRL (the staged body was never relaxed against the committed ones); the `SlidingLoose` interface keeps its rest gap, so 1.0–1.3 mm at rest and at 20° on either curve, 1.83 mm in round 20's curl. **Fixed:** the builder pushes staged bodies out of the committed ones (0.00 mm left; at most 1.29 mm moved; volume kept); 0.08–0.16 mm at rest; **0.76 mm** at worst in ECRB's curl. Ettema test unchanged (+4.2 / +4.9 / +4.7 mm). Limit unchanged. |
| 3. Whole triceps against `murray2002` | Murray measured the **whole muscle** (one wire at 7.5 N, the lateral head's origin, 30–120°, ten unembalmed arms, five per sex). New test, three bodies together: **peak 23.5 mm at 30°** against 23 ± 3 (18–28) at 31–62°, **passes**. The long head alone: 19.1 mm on 8 mm cubes (round 20's 16.5 was on 5 mm), 21.9 mm beside the other heads. |
| 4. Default curl | **MET with its checks, re-recorded on the merged base** (C: 0.05° off, stray 1.55°, contact 0.40 / 1.00 / 1.00 mm, the last two just under the limit, triceps long in lateral); 16,817 iterations, 1,223 searches. Two earlier runs (A, B) met with 0.68 mm. |
| 4. ECRB's curl | Motion met (0.26°, stray 2.05°); **contact fails** in the triceps, not at ECRB: long in lateral 1.92 mm, medial 1.13 mm into the humerus. **ECRB stays staged.** 28,774 iterations (×1.59). |
| 5. Two-way vein hook | `TissueElbow::follow`'s callback takes `&mut Self` (NV3's option 1); the refresh itself is the NV lane's. |
| Checks | Workspace 1,501 passed, 33 failed (the base's 33, none this round's), 127 ignored; clippy, rustfmt, both builder checks, sources, book, labcheck pass. |

## 1. The tissue's fibres on `persad2021`'s curve (task 1)

**The decision (the lead's, after M1).** `persad2021`'s passive curve (shape 9.86, strain 0.50 at the peak force; derived in R29a from one gracilis, n 11) is passive stress against sarcomere length, so it is the continuum's fibre quantity as well as the line muscle's. M1 had kept the bodies on the published curve (shape 4, strain 0.6), and the relaxed lateral triceps' body then pulled 177.5 N at the end of the re-recorded curl against its line's 8.8 N (tissue round 20, 9.6).

**Built.**
- `biomech::tissue::belly::BellyArchitecture` (the fibres of every arm body) carries a `PassiveForceLength` in place of a single strain, and `BellyFibre`'s stress, stiffness and energy use that curve's `value` and `energy`. The curve is checked positive with the other constants (`BellyError::NotPositive`).
- `biomech_arm::tissue_arm` gives each body its line muscle's curve, `parameters.passive_force_length`: `spec.toml`'s `[fibre_dynamics.passive]` through `arm.json`. The bodies and the controller's line model now use one passive curve.
- `MuscleFibre` (the generic lab and solver tests' law, not used by the arm) keeps its published strain.
- Tests: the belly's two unit tests now run on both curves: the station's force equals the one-dimensional muscle's to 1e-12 of the peak force, and the energy's derivative equals the stress (to 1e-7 of the peak stress) and the stress's the stiffness (1e-6), held still and over steps from 1 ms to effectively infinite, for fibres from 0.25 to 1.6 of optimal length. `tissue_belly`'s four tests pass.

What it changes in the curl is in section 4.

## 2. ECRB against ECRL as built (task 2)

### 2.1 Measured on the shapes as built and at rest

`measure_overlap_in_the_atlas_pose` (`tissue_muscles.rs`) now builds the staged bodies `TISSUE_FOREARM` names, as the curl builds them. Run with `TISSUE_FOREARM=extensor_carpi_radialis_brevis TISSUE_SETTLE=1 TISSUE_TURN=20` (every body, 8 mm cubes, ECRB on its own 3 mm cubes): the shapes as built, then the six settling balances at rest, then the relaxed elbow turned to the curl's 20°. The depth is the independent measure of `TissueArm::overlap` (the deepest sample of one surface inside the other, outside the attachment zones).

| ECRL / ECRB, deepest (ECRL in ECRB; ECRB in ECRL) | As built (atlas pose) | Settled at rest | Turned to 20° at rest |
|---|---|---|---|
| tissue on the published curve (before task 1) | 0.99; **1.23 mm** | 1.18; 1.03 mm | **1.28**; 1.09 mm |
| tissue on `persad2021`'s curve (task 1) | 0.99; **1.23 mm** | 1.03; 1.10 mm | 1.04; 1.15 mm |
| task 1 and ECRB pushed out (2.3) | 0.00; **0.16 mm** | 0.00; 0.08 mm | 0.00; 0.16 mm |

Every other pair settles to 0.09 mm or less, but for the triceps heads (long in lateral 0.30–0.82 mm, varying from run to run; 2.89 mm as built, the committed tissue's, which every curl starts from).

### 2.2 The cause: geometry, kept by the interface law

- **The shapes overlap as built.** The atlas draws ECRB 1.23 mm inside ECRL, 20–25 mm below the lateral epicondyle (at (58.6, 1034.0, 243.3) mm). The committed bodies are made free of overlap by the builder's relaxation (I46; 0.17 mm left), but the staged bodies were not: "the relaxation would move" the committed ones (`tissue_forearm.rs`), and since the share rule grew ECRL by 30 % (round 19) nothing had measured the staged ECRB against it.
- **The interface law keeps it.** ECRB and ECRL are joined by the interface table's `SlidingLoose` law (R22b): a tied normal with the loose tissue's saturating shear (`biomech::tissue::interface`). Its normal term holds each point at its **rest gap** `g₀`, "so the rest shape stores no energy; the gap is then kept, not closed" (the module's own note). With the atlas's overlap as the rest gap, the law holds the two surfaces 1.0–1.3 mm inside each other at rest, at 20°, and through the curl; the contacts' own reading of the paired bodies (0.35–0.43 mm after settling) does not see it, because the pair is not in contact but in its interface.
- **Motion adds about half a millimetre.** Tissue round 20's ECRB curl reached 1.83 mm (ECRL in ECRB at 1.00 s) from these 1.0–1.3 mm at rest.
- **Task 1 hardly changes it** (1.28 / 1.09 against 1.04 / 1.15 mm at 20°): the passive curve moves the relaxed bodies little at the curl's start.

### 2.3 The fix: the staged body pushed out of the committed bodies

`arm_builder::tissue_overlap::push_out` (new), applied by `tissue_forearm::build` to every staged body: each free sample of the staged surface (vertex or triangle centre; the origin cap and the cut cap are its ends and stay) that lies inside a committed body or within a clearance of it is moved along the line to that surface's nearest point, to 0.05 mm outside it (**chosen**: small beside the 0.17 mm the I46 relaxation leaves and the 1 mm the curl allows); the moved vertices are held and the body is given back its volume over its other free vertices (the relaxation's own `with_volume`); repeated until nothing is inside. The committed bodies do not move, so `tissue.json` and every default run are unchanged. **(judgement)** The staged body takes ECRL's shape where they met, as contact would give it; a relaxation of ECRB as a solid against the committed bodies as fixed obstacles would spread the move more evenly, at the price of a second relaxation path in the builder.

Measured (builder report): ECRB's deepest free point inside a committed body **1.23 mm before, 0.00 mm after**, in 3 rounds; 626 vertices moved by over a micrometre, at most 1.29 mm, 0.14 mm on average by area; the volume kept (18.35 cm³); nothing inside a bone before or after. On the measurement of 2.1 the pair is then 0.16 mm as built (at ECRB's origin cap, which does not move), 0.08 mm settled and 0.16 mm at 20°. The limit of 1 mm is unchanged.

ECRB's elbow test on the pushed shape (`the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do`): **+4.2, +4.9, +4.7 mm** at 60, 85 and 110° (72.0, 69.7, 67.1 N), as before the push; passes.

## 3. The whole triceps against `murray2002` (task 3)

### 3.1 What Murray measured (methods read in full, with `murray2000`'s)

- **Specimens:** 10 unembalmed upper extremities from 9 cadavers, frozen, thawed 36–48 h (`murray2000`); five arms male (four men, two arms from one), five female (five women); 5 ft 0 in to 6 ft 4 in; ages not printed in `murray2002`. Table 3's mean is over the ten arms, five of each sex, so it weights the sexes equally by arm (the owner's rule of 2026-11-29); by donor it is four men to five women, which the per-arm table cannot re-weight. The test holds the range of the ten arms, which no weighting changes.
- **Method:** tendon displacement against elbow angle (`an1984-moment-arms`), each muscle connected by a wire to a position transducer under a constant 7.5 N; the elbow angle by an electrogoniometer on the transepicondylar line; forearm in mid-rotation; five trials per muscle, each derivative filtered (Butterworth, 1 rad⁻¹), averaged; the peak reported.
- **Triceps:** measured **as one muscle**, its effective origin the origin of its lateral head, its path held close to the humeral shaft; the elbow passively flexed (the extensors), reported over 30–120° of flexion. `murray2000` (the same arms) reports triceps' moment arm as one row (peak 2.3, mean 2.0 cm) beside the long and lateral heads' architecture separately.
- **Table 3:** peak extension moment arm **23 ± 3 mm (18 to 28 mm)** at **44° (31° to 62°)**, n 10.

So the like-for-like quantity is the whole triceps' moment arm, its heads pulling one tendon; the long head alone (tissue round 20: 16.5 mm at 60°) is not what Murray measured. The registry note of `murray2002` now records the triceps' method.

### 3.2 The test

`the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do` (`tissue_muscles.rs`, ignored, about half an hour): the three heads' bodies together on 8 mm cubes, kept out of the bones and of each other, the forearm in the atlas pose (as `atlas_arm.rs`'s comparison of the line muscles with the same table holds it), turned at rest from the atlas pose and raised together to half activation at 30°, 44°, 60°, 75°, 90° and 120°, settled, measured and relaxed. The lever is the heads' summed elbow moment (bindings and bone contact, through the skeleton's Jacobian) over their summed pull on the ulna. **Half active is a judgement:** a body needs tension to take a definite path, as the specimens' muscles had the wire's 7.5 N. The test asserts the lever extends at every angle, its peak lies within the ten arms' 18–28 mm, and the peak's angle within 10° of their 31–62° (the rule `atlas_arm.rs` holds the flexors' peaks to).

### 3.3 Measured (new curve, 8 mm cubes, half active; 1,502 s at 45 W beside two curls)

| Elbow | Whole triceps: body lever | Line muscles' lever | Long head | Lateral head | Medial head (body levers) | Summed pull |
|---|---|---|---|---|---|---|
| 30° | **−23.5 mm** | −20.7 mm | −25.0 | −25.3 | −19.0 | 668 N |
| 44° | −22.6 mm | −20.7 mm | −24.0 | −24.8 | −17.7 | 754 N |
| 60° | −20.8 mm | −20.7 mm | −21.9 | −23.9 | −14.2 | 819 N |
| 75° | −18.6 mm | −20.7 mm | −19.7 | −22.2 | −10.7 | 854 N |
| 90° | −16.5 mm | −20.7 mm | −18.1 | −19.9 | −9.1 | 879 N |
| 120° | −12.3 mm | −20.8 mm | −15.3 | −16.4 | −5.2 | 1,003 N |

- **The test passes:** peak 23.5 mm at 30°, against the ten arms' 23 ± 3 mm (18–28) at 31–62° (within 10° of that range). Nothing was loosened. The peak lies at the first angle measured, as Murray's could only lie at or after 30°; the body's lever falls with flexion, to 12.3 mm at 120°, where the line muscles' stays 20.7–20.8 mm (their paths lie on a cylinder, `atlas_arm.rs`). Murray's mean peak at 44° says the specimens' curves mostly rose from 30° first; the curves themselves (Fig. 5) are not tabulated (`murray2002`'s registry note) and were not read, so the shape is not tested. **(judgement)** A body whose lever is largest at 30° and falls by half to 120° peaks earlier than most of the ten arms.
- **Contact:** into bone 0.04–0.26 mm, between the heads 0.21–0.63 mm; solver cost 2,277–6,480 iterations an angle (22,437 in all).
- **The long head alone** (`measure_how_a_body_turns_the_elbow`, `TISSUE_MUSCLES=triceps_long`, 60°, half active): **−19.1 mm on 8 mm cubes** (insertion pull 239.7 N; no contact with the ulna), against tissue round 20's −16.5 mm on 5 mm cubes (with 30.8 N of contact on the olecranon, published curve) and −21.9 mm beside its two neighbours here. So round 20's 16.5 mm was the single head on finer cubes: alone on the curl's cubes it is 19.1 mm, within Murray's range, and with the other heads pressing on it 21.9 mm. **(judgement)** The cube size changes how the freed tendon wraps the olecranon (the 5 mm lattice resolves the tendon lying on the bone; the 8 mm one did not touch it at 60°); the whole muscle is the like-for-like comparison and passes on the curl's cubes. Whether it passes on 5 mm cubes is not measured (an hour or more at this load).

## 4. The curls (task 4)

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near`, `TISSUE_VERBOSE=1`, 8 threads, 45 W. The default curl ran three times, as the base moved under it (the lead asked for the committed recording to match the merged model): **A** on `dc2af0ef` with this round's commits (side by side with ECRB's curl), **B** after merging carpus round 7 (FCU's seat and slack length), **C** after merging H2k (the thumb ray on the trapezium, the long thumb tendons' paths) at `572a4663`. **C is the committed recording**; A was committed first (`68af8a8d`) and is superseded. ECRB's curl (4.2) ran on A's base. Wall times differ with the load (13–20) and are not comparable with round 20's.

### 4.1 The default curl, re-recorded

| | Round 20 on M1 (published curve) | A (this round's base) | B (+ carpus round 7) | **C (merged; recorded)** |
|---|---|---|---|---|
| claim | MET, 0.10° off 110° | MET, 0.14° | MET, 0.09° | **MET, 0.05° off** (peak 110.0°) |
| stray: lead-in; from the move's start | –; 2.14° | 1.52°; 1.67° | 1.52°; 1.49° | **1.52°; 1.55°** |
| into bone; between kept pairs; surfaces' overlap (limit 1 mm each) | 0.92; 0.80; 0.75 mm | 0.39; 0.68; 0.47 mm | 0.39; 0.68; 0.68 mm | **0.40; 1.00; 1.00 mm** (printed to 0.01 mm; under 1 mm, the assertion holds): triceps long in lateral at 0.75 s |
| iterations; searches | 18,346; 1,344 | 18,118; 1,350 | 17,543; 1,309 | **16,817; 1,223** |
| assemblies; factorisations; line-search trials | –; 38,048; 36,004 | 19,468; 42,825; 44,593 | 18,852; –; 44,331 | 18,040; 38,712; 39,646 |
| per step: to 0.66 s; 0.9–1.1 s; last 0.3 s; whole | 3,259; 3,421; –; 11,028 | 4,003; 1,234; 1,240; 9,398 | –; –; –; 9,283 | 3,921; 1,356; 1,831; 10,112 |
| model-error estimate at 1.70 s | −23.1 N·m | −19.3 N·m | −18.1 N·m | −20.3 N·m |
| end activation: BL, BS, BA, BR, ECRL | 0.416, 0.254, 0.672, 0.471, 0.203 | 0.363, 0.222, 0.585, 0.410, 0.183 | –, –, 0.559, –, – | 0.377, 0.231, 0.608, 0.424, 0.192 |
| end pull: brachialis; **relaxed lateral triceps (its line)** | 191.1; **177.5 N (8.8 N)** | 183.4; 52.4 N (8.8) | 189.2; 47.0 N (8.8) | 207.1; **53.2 N (8.8 N)** |
| relaxed long; medial triceps at the end (lines) | – | 9.9 (5.7); 12.5 (4.4) N | – | 11.1 (5.7); 9.8 (4.4) N |
| work: tissue on the skeleton; line muscles beside; skeleton gained | – | 10.283; 0.841; 10.424 J | – | 10.256; 0.855; 10.413 J (unaccounted +0.0001 J) |
| steps' wall time (45 W) | 4,881 s | 7,642 s (beside ECRB's curl) | 5,843 s | 5,293 s (15.6 s a step) |

- **The claim holds with its checks in all three runs**, and `models/arm/recordings/elbow-curl.kenrun` is C (35 frames). The stray and the controller's error estimate fall back toward the pre-M1 curl (1.24°, −16.2 N·m); the activations are about 0.9 of round 20's on M1. **The contact margin is thin in C:** the long head of triceps reaches 1.00 mm in the lateral head at 0.75 s, just under the limit, where A and B kept it at 0.47–0.68 mm. The same pair, which the committed tissue builds 2.89 mm into each other (section 2.1), is what failed ECRB's curl (4.2); the merges changed only line muscles beside the bodies, so the difference is the run-to-run branch P20 measured **(judgement)**.
- **The mismatch is a third of what it was, not gone.** The relaxed lateral head pulls 47–53 N at 110° against its line's 8.8 N (×6; was ×20). Measured alone, relaxed, at 110° (`measure_how_a_body_turns_the_elbow`, 8 mm): 37.8 N, its fibres cube by cube at 0.74 / 1.13 / 1.29 / 1.42 (10th / 50th / 90th / 99th percentile by volume), 35 % of the volume beyond 1.2 and the longest cube at 1.80; at 20° none beyond 1.2. On `persad2021`'s steep curve (f = 0.003 at 1.2, 0.08 at 1.34, 1 at 1.5) the few long cubes carry most of the pull, where the line muscle has one length for all its fibres. **(judgement)** The remainder is the body's spread of fibre stretch on a curve steep beyond l 1.34, which R43a found is extrapolated there (no human whole-muscle passive force measured beyond l 1.344; fascicles at l 1.48 carry a third of the curve's force); it is not a second curve mismatch.
- **Cost:** the iterations are those of round 20's re-record or fewer (16,817–18,118 against 18,346, inside P20's spread of about a fifth); the hard stretch moved from 0.9–1.1 s (1,234–1,356 against 3,421 per-step iterations) to the move's first half (3,921–4,003 against 3,259 to 0.66 s).
- **T-B1** (`measure_the_triceps_tendon_on_the_olecranon_in_the_recorded_curl`, read from recordings A and C, the same at the first frame): at 20° the long head lies 4.12 mm off the tip's landmark (round 20: 4.47), and the medial head 5.39 mm about the tip as built (5.29); all three heads close to 0.01–0.77 mm later in the curl. **Still fails** R14e's 0.2 mm in near extension; it waits for ST2/ST3, as the lead ruled.

### 4.2 ECRB's staged curl (the pushed shape, the new curve)

Same settings with `TISSUE_FOREARM=extensor_carpi_radialis_brevis`, recorded to a scratch file; same base as 4.1 (before carpus round 7).

| | Round 20 (published curve, ECRB as the atlas drew it) | **This round** | Default A (4.1, same base) |
|---|---|---|---|
| claim; stray from the move's start | 0.12°; 1.21° | **MET, 0.26° off**; 2.05° (lead-in 1.58°) | 0.14°; 1.67° |
| **ECRL in ECRB** (deepest over the curl, `measure_where_the_recorded_bodies_overlap`) | **1.83 mm** at 1.00 s | **0.76 mm** at 1.10 s | – |
| between kept pairs (limit 1 mm) | 1.06 mm | **1.92 mm: triceps long in lateral, 0.85 s** | 0.68 mm |
| into bone (limit 1 mm) | 0.79 mm | **1.13 mm: triceps medial in the humerus, 1.22 s** | 0.39 mm |
| iterations; searches | 16,000; 1,214 | 28,774; 1,688 | 18,118; 1,350 |
| assemblies; factorisations; line-search trials | 17,214; 33,042; 31,689 | 30,462; 61,423; 62,415 | 19,468; 42,825; 44,593 |
| per step: to 0.66 s; 0.9–1.1 s; last 0.3 s; whole | 3,041; –; 2,263; 9,705 | 4,205; 3,985; 3,003; 18,723 | 4,003; 1,234; 1,240; 9,398 |
| model-error estimate at 1.70 s | – | −22.0 N·m | −19.3 N·m |
| ECRB at the end: activation, body pull (its line) | 0.097, 19.3 N (23.1) | 0.101, 16.8 N (17.9) | – |
| relaxed lateral triceps at the end (its line) | – | 79.5 N (8.8) | 52.4 N (8.8) |
| steps' wall time (45 W, beside the default curl) | 8,086 s | 16,062 s (47.2 s a step) | 7,642 s |

- **ECRB's own contact is fixed:** ECRL lies at most 0.76 mm in ECRB over the whole curl (round 20: 1.83 mm), within the limit; ECRB in pronator teres 0.04 mm.
- **The curl fails its contact check elsewhere**, in the triceps: the long head 1.92 mm in the lateral head at 0.85 s and the medial head's contact point 1.13 mm into the humerus at 1.22 s. Those two pairs start from the committed tissue's own overlap (long in lateral 2.89 mm as built, outside the attachment zones; 0.30–0.82 mm after settling from run to run, section 2.1), which ECRB does not touch; the default curl kept them at 0.47 and 0.39 mm. **(judgement)** This is the run-to-run branch P20 measured (a 10⁻⁵ change of a solver constant moved the 12 steps by 12–27 %), taken by a run 1.6 times as long in iterations, not ECRB's doing; the deciding measurement is the same curl again or the triceps' as-built overlap removed (next).
- **Not made default** (the owner's rule: a variant becomes default only if it passes its measured checks): the contact check fails at 1.92 and 1.13 mm. ECRB's measured elbow test passes. **ECRB stays staged.**
- **Cost:** 1.59 times the default's iterations (round 20: 1.30), most of it in 0.9–1.1 s (3.2 times) and the hold (2.4 times); the extra failed shifts (32,134 against 24,201) and factorisations (1.43 times) are the thin body's (round 20, section 1).

## 5. The two-way vein load: the hook (task 5)

`TissueElbow::follow` now hands its per-step callback the elbow mutably (`FnMut(&ElbowSample, &mut Self)`), option 1 of neurovascular round 3's section 4: a callback may set what the next step's tissue solve reads, as `bodies.tissue.set_channels` for the vein channels. The three callers compile unchanged; a callback that only reads leaves a run as it was (the default curl of section 4 ran with it). **Not done:** the curl's `veins=two-way` refresh itself (reading the wall stations each step from the stresses, `WallReader::read`, and setting the channels), and NV3's in-place venous-pressure update (`WallChannel::set_venous`) that would avoid a fresh symbolic analysis each step; both are the neurovascular lane's now that the hook exists.

## 6. Checks

Final, on the branch merged with `feature/accurate-arm-baseline` at `4098c58d` (carpus rounds 6–7, H2i–H2k, LS1, M2, L1, R43a; the ledger's appended entries the only conflicts, both sides kept), 45 W.

- **Workspace tests** (`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast`): **1,501 passed, 33 failed, 127 ignored.** The 33 are exactly the base's, as H2k lists them (its section on checks): `atlas_arm` ×3 (Frey-Law; Pinter ×2), `atlas_forearm` ×7, `atlas_shoulder` ×1, `carpus_round4` ×1, `carpus_round5` ×1, `carpus_round6` ×2, `flexor_sharing` ×4 (LS1), `grasp` ×1, `hand_h2` ×1, `hand_h2_grip` ×5, `hand_h2k` ×1 (FPL's MCP break), `joint_round20` ×2, `nerves` ×2, `biomech_labs` `arm_catchup` ×1, `kenoma_desktop` `headless` ×1 (environmental). **None is this round's**: none reads the tissue's fibres, the staged bodies or the recording; the tests that do (`tissue_muscles`' plain tests, `tissue_lift`'s, `bone_strain`, `kenoma_desktop` `replay`, `nerves`' recording test, `biomech`'s belly tests and `tissue_belly`) pass. An earlier run on the merge with `aace7ce5` gave 1,487 / 27 / 125, likewise the base's 27.
- **Ignored measurements run and passing:** the triceps-together test (section 3), `the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do` on the pushed ECRB (+4.2 / +4.9 / +4.7 mm), the default curl (section 4.1). ECRB's curl fails its contact assertion (section 4.2).
- `cargo clippy --profile measure --features biomech/parallel -p biomech -p biomech_arm -p arm_builder --tests`: clean (one `cloned_ref_to_slice_refs` in this round's builder line fixed). `rustfmt --check` on every file this round changed: clean.
- `arm_builder --check` and `--volume --check` (measure-profile binary): pass, before and after each merge.
- `python3 tools/book/sources.py check`: 2,486 sources ok (the `murray2002` note extended).
- `./book/build.sh`: builds. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. Proofs not touched.
- **Last merge** (`b64fa833`: H2l's thumb CMC lever transform, W8's book pass): `arm_builder --check` passes; `tissue_lift`, `tissue_muscles` and `bone_strain`'s plain tests pass. **The committed recording (C) predates H2l**, whose `arm.json` moves the thumb's line muscles beside the bodies again; not re-recorded (a fourth run of 1.5 h) — the lead's call.
- **Disk:** the measure profile only (15 GB under `target/`); the shared disk stayed between 42 and 81 GB free.

## 7. For the owner

1. **The triceps' as-built overlap.** The committed tissue starts with the long head 2.89 mm inside the lateral head outside their attachment zones (the builder's relaxation leaves 0.17 mm elsewhere), and ECRB's curl failed contact there (1.92 mm), not at ECRB. Should the next tissue round find why the relaxation leaves this pair (the long head's footprint changed twice in round 20 after the relaxation was tuned in P17) before ECRB's curl is run again?
2. **The relaxed triceps' remaining pull** (47–53 N against 8.8 N): it comes from a third of the body's volume stretched beyond l 1.2 and a few cubes to 1.8, on the curve's extrapolation beyond l 1.34. Flag the cubes beyond the measured range (as R43a proposes for the lines) rather than change the curve?
3. **The whole triceps on 5 mm cubes.** The like-for-like test passes on the curl's 8 mm cubes; the long head alone moved from 19.1 mm (8 mm) to 16.5 mm (5 mm). Run the three heads on 5 mm cubes (an hour or more) before the lever is quoted as converged?
4. **Pushing staged bodies out** is the builder's rule for every staged body from now on (ED, ECU, EDM when built). It takes the committed body's shape where the two met; a relaxation of the staged body as a solid would spread the move. Keep the push?

## 8. How to resume

- ECRB's curl again on the merged base after item 1 (`TISSUE_FOREARM=extensor_carpi_radialis_brevis`, `TISSUE_RECORDING_OUT` to scratch); if it meets its checks, make ECRB default.
- `ecrl-atlas-size` (round 20's question 3) after the curve change, if still wanted.
- The two-way vein refresh in the curl, through the new `follow` hook (NV lane).
- The forearm's rotation held by the muscles in the curl (LS1's finding, `naito1998`), queued by the lead for the next tissue round.

## Sources

Registry ids used: `persad2021`, `murray2002` (its note extended with the triceps' method), `murray2000`, `an1984-moment-arms`, `ettema1998`, `bernholt2020`, `wegmann2022`. New sources: none.
