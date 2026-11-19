# Tissue round 16: the wrist balanced, the brachialis at its measured size, the triceps sheets on the volume, and the first parts of round V1

Lane T, 2026-11-19. Base `feature/accurate-arm-baseline` at `9b941036`. The owner approved four steps on 2026-11-18/19, in order, each followed by one 2 kg curl:

0. free the wrist in the tissue curl's controller;
1. rebuild the brachialis's aponeurosis and fibre field to its measured-size shape, on both surface sets, and retry the curl at measured sizes;
2. the shared sheets between the triceps heads (`triceps_sheets`) on the volume's surfaces;
3. tissue round V1 (roadmap step 2): the sliding fascia sleeve, fascia and septa as membranes, the medial intermuscular septum, the biceps tendon sliding in its groove, the forearm fascia with the lacertus fibrosus, the articularis cubiti's capsule ties, and the filler minimum round the neurovascular bundles.

**Labels.** "Measured" is a number this round's runs printed (section 7; logs in the worktree's `target/runs/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Wall times were taken at machine loads of 15–20 (other agents' runs) and are for the record only.

## Summary

| Step | Outcome |
|---|---|
| 0. The wrist balanced | **Built, the default.** The controller holds the wrist still with the muscles that cross it; its model-error correction acts at the elbow alone. 2 kg curl **MET** (stray 1.21°; held 1.48°); a held wrist would carry 0.02 N·m at the end. On the newest base, recorded: MET, stray 1.37°. |
| 1. The brachialis at measured size | Rebuilds of its sheet and origin measured body by body on both surface sets: none beats the committed sheet on the atlas; on the volume a 110 mm sheet lifts its pull at 90° from 0.28 to 0.40 of its line muscle (option, chosen). The shortfall common to all is the moment arm at 90° (16–20 mm against 26.8 mm). **The curl at measured sizes on the atlas surfaces: MET**, for the first time (newest base: stray 1.75°, brachialis at 0.80 activation). **The volume curl: FAILED** (stopped at 96.7°, diverging; round 2: 83.2°). |
| 2. Triceps sheets on the volume | Built (`--volume --options`). On the drawn elbow set **FAILED**: stalled at 99.4° at the front of the elbow (pronator teres in brachialis); the heads stayed apart but the hold was never reached. |
| 3. V1 | Built as options, each with a curl: the medial septum (rigid slab) with the medial head's band (**contact check FAILED**: the head still 13 mm in the short head of biceps); the biceps tendon sliding in its groove (MET, but stray 3.53° and 3.3 times the iterations). Not built, with reasons: the sliding sleeve and membranes, the forearm fascia and lacertus, the articularis ties, the filler minimum. |
| Proposals | Make the measured sizes the tissue default (curl met three times, on each base). Keep the atlas surfaces the default (no volume curl completes). |

Curls run: eleven full or partial 2 kg curls, all reported (section 7).

## 1. Step 0: the wrist balanced in the controller

### 1.1 What was built

- **`tissue_elbow::Wrist`** (`Held`, `Balanced`) and `ElbowSettings::wrist`; `TISSUE_PATH=wrist=held|balanced` (read in `tests/common/solver.rs`, one place, as the other anatomy keys; `legacy` keeps it).
- **Balanced:** the controller's line model (`LineMuscles::new`) holds every joint of `HELD_JOINTS` but the wrist's flexion and deviation. The target holds the wrist still at the reference, so the controller must find activations whose wrist moments balance the hand and the load there, as a real arm does. The skeleton the tissue moves still holds the wrist: only the elbow moves. It needs the line muscles beside the bodies (tissue round 15); without them the controller has the elbow alone.
- **The model-error correction at the elbow alone** (`LineMuscles::corrected_target`). The correction was asked for through the elbow's target acceleration (the elbow was one coordinate). With the wrist free that also asks the wrist for the moment that would accelerate the hand and the load with the elbow: at the end of the first balanced curl the correction was −7.3 N·m, and the held wrist would have carried 1.03 N·m (section 1.2, run A). The balanced path now changes the target's accelerations by `δq̈ = −M⁻¹ e_elbow c`, so that the wanted joint forces change by the correction at the elbow and by nothing elsewhere (a fast test checks this to 1e-6 N·m; measured 2e-15). The held path keeps the earlier arithmetic, bit for bit.
- **The curl prints the wrist's balance** (`print_wrist_balance`, `tissue_lift.rs`): on a skeleton with the elbow and the wrist free, the muscles' wrist moments (the bodies' line muscles at the bodies' activations, in the controller's picture, and the 22 line muscles) against the moment that holds the hand and load still (inverse dynamics at rest). The difference is what a held wrist carries.
- **Fast test** `the_balanced_wrist_is_held_still_by_the_muscles_that_cross_it`: four coordinates in the controller (elbow, both wrist coordinates, grasp), no shortfall at the wrist at 20° and 110°, and the correction confined to the elbow.

At 20° holding 2 kg still, the balanced controller asks the wrist for +0.875 N·m of flexion and −0.179 N·m of deviation and recruits ECRL 0.071, ECRB 0.054, FCR and FCU at the floor, FDS 0.126 and FDP 0.158 (measured, fast test): the radial extensors and the finger flexors co-contract, as in grasp round 2's whole-arm run (section 3.2 there).

### 1.2 The curls (atlas surfaces, atlas sizes)

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, 8 mm cubes, 8 threads, `nice -n 10`, the committed tissue. "Held" is tissue round 15's controller, with its numbers from its recorded run on `71b294d3`, which the book pass re-measured unchanged on `5a3e9497` (this round's base `9b941036` adds only the book pass after it); it was not re-run here. A and B ran on `9b941036`.

| | Held (round 15) | **A: balanced, correction through the elbow's acceleration** | **B: balanced, correction at the elbow alone (default)** |
|---|---|---|---|
| Claim | MET, 110.2°, 0.15° off | **MET**, 110.1°, 0.05° off (0.007 rad/s) | **MET**, 110.1°, 0.06° off (0.007 rad/s) |
| Largest stray (lead-in) | 1.48° (0.98°) | 1.19° (0.98°) | **1.21° (0.98°)** |
| Moment at the end: wanted; model-error estimate; tissue; nine line muscles in the same state | —; −7.75; 5.78; 13.59 N·m | 6.98; −7.34; 5.38; 12.66 N·m | 6.94; −8.15; 5.86; 13.95 N·m |
| The 22 line muscles: elbow moment over the move; forearm rotation | −0.27 to +1.19; +0.32 to +0.40 N·m | −0.54 to +1.72; +0.31 to +0.79 N·m | −0.64 to +1.21; +0.30 to +0.67 N·m |
| What a held wrist carries at the end: flexion, deviation | (all of it: the controller balances nothing there) | −1.03, +0.20 N·m | **+0.02, −0.00 N·m** |
| Largest of it from the move's start | — | −1.47 N·m | −1.00 N·m (during the move) |
| Into bone; between paired muscles; deepest overlap | 0.40; 0.39; 2.02 mm | 0.40; 0.40; 1.96 mm | 0.40; 0.40; 1.91 mm |
| Newton iterations (searches; per solve) | 5,275 (536; 8.2) | 5,693 (533; 8.2) | 5,089 (501; 8.4) |
| Fibre work; tissue and line muscles on the skeleton; damping | 11.66; 10.33 and 0.74; 0.72 J | 10.98; 9.76 and 1.30; 0.71 J | 11.52; 10.10 and 0.96; 0.71 J |
| Skeleton gained; unaccounted | 10.356; +0.0001 J | 10.347; −0.0000 J | 10.349; −0.0000 J |
| Steps; whole run; peak memory | 782 s; 1,011 s; 367 MB | 1,017 s; 1,260 s; 409 MB | 1,052 s; 1,347 s; 400 MB |

**C: the default after merging the newest base** (`a41a02f0` and after: carpus round 2 seated the hand and moved ECRL's insertion, `arm.json` and `tissue.json` changed; grasp round 3, bone round 2, shoulder round 3, joint round 8):

- **MET**: peak 110.1°, 0.08° off (0.005 rad/s); largest stray **1.49°** (lead-in 1.08°);
- at the end: wanted 6.93, model-error estimate −8.94, tissue 5.77, nine line muscles in the same state 14.66 N·m; the 22 line muscles −0.64 to +1.31 N·m at the elbow and +0.30 to +0.75 N·m pronating;
- a held wrist would carry +0.03 N·m at the end (largest −1.13 N·m during the move);
- into bone 0.40 mm, between paired muscles 0.40 mm; the deepest overlap of any two surfaces 3.49 mm (biceps long in brachioradialis at 0.60 s, a pair the contact does not keep apart; 1.91 mm before the merge);
- 8,556 Newton iterations (665 searches, 12.6 a solve; 5,089 before the merge); fibres 11.67 J; on the skeleton 10.13 J from the tissue and 1.03 J from the line muscles; damping 0.72 J; the skeleton gained 10.442 J (unaccounted +0.0000 J);
- steps 1,234 s, whole run 1,464 s, 403 MB.

The merge, not this round, moved the iterations and the unpaired overlap (C against B, same code of this round).

**D: the default after merging the muscle re-fit** (`a30523d0`: per-study activation rules, elbow levers at the joint line, specific tension 58.7 N/cm²; `tissue-volume.json` rebuilt, `tissue.json` unchanged by it). **This run is the recording** (`models/arm/recordings/elbow-curl.kenrun`, 2,024,576 bytes):

- **MET**: peak 110.2°, 0.13° off (0.004 rad/s); largest stray **1.37°** (lead-in 1.18°);
- at the end: wanted 6.84, model-error estimate −8.29, tissue 5.49, nine line muscles in the same state 13.71 N·m; the 22 line muscles −0.69 to +1.55 N·m at the elbow and +0.32 to +0.77 N·m pronating;
- a held wrist would carry +0.05 N·m at the end (largest −1.10 N·m during the move);
- into bone 0.39 mm, between paired muscles 0.39 mm; deepest overlap of any two surfaces 3.76 mm (biceps long in brachioradialis, unpaired);
- 8,272 Newton iterations (648 searches, 11.5 a solve); fibres 11.47 J; on the skeleton 10.02 J (tissue) and 1.14 J (line muscles); damping 0.72 J; skeleton gained 10.447 J (unaccounted −0.0001 J);
- steps 1,190 s, whole run 1,376 s, 399 MB.

Activations at the end (B against A): biceps long 0.330 / 0.304, brachialis 0.330 / 0.303, brachioradialis 0.369 / 0.339, ECRL 0.163 / 0.134. With the wrist balanced the controller can no longer take ECRB's, FCU's and ED's flexing moment for nothing: it pays for the wrist moments they make, and leans a little more on the bodies.

The largest moment a held wrist would carry during the move (−1.0 N·m in B) comes from the move itself: the measurement uses the moment that holds the hand still (inverse dynamics at rest), not the one that accelerates it with the forearm, and the activations lag the controller's excitations by their time constants **(judgement)**. In the hold it is 0.02 N·m.

**Adopted as the default** (`Wrist::default()` is `Balanced`): the curl is met, its stray is smaller, and at the end the held wrist carries 0.02 N·m instead of what the held controller leaves on it. `TISSUE_PATH=wrist=held` restores tissue round 15's controller.

## 2. Step 1: the brachialis at its measured size

### 2.1 The anatomy it should have

From R13a (sections 1.1, 2.3 and 3) and the sources it read:

- two heads: a superficial (lateral) head with longitudinal fibres ending in a round tendon on the ulnar tuberosity, and a deep (medial) head whose fibres fan into an aponeurosis on the coronoid (`mistry2021`, 82 limbs, and `leonello2007`, both proposed ids in R13a; `gray1918`);
- a fleshy origin over the front of the humerus down to about 2.5 cm above the articular margin (`gray1918`), firmly adherent in the deep head, loosely in the superficial;
- fibres that run between a deep and a superficial aponeurosis in living arms (`thom2017`, proposed id), at 9.0 ± 2.0° relaxed (`herbert1995`);
- fibres 86 mm long at optimum (`holzbaur2005`); no length of the aponeurosis is measured (R14g table 1.4).

The committed body has the superficial aponeurosis only (75 mm from the insertion, on the side away from the humerus, half the atlas body's length; `tissue-spec.toml`), and the fibre-span rule frees the origin's lowest part.

### 2.2 What each rebuild does to the body alone

`tissue_muscles.rs`, `measure_where_each_body_loses_force_and_moment`, brachialis alone on 8 mm cubes, fully active (the test now reads the variant's tissue or `TISSUE_PATH`'s surfaces; it read the committed atlas tissue only). Body pull over its line muscle's, and elbow moment of the body against its line muscle (N·m):

| Body | at 12° (19° volume): pull ratio; moment | at 90°: pull ratio; moment; moment arm (line 26.8 mm) |
|---|---|---|
| atlas size, committed | 1.363; 4.79 / 4.30 | 0.758; 6.51 / 11.75; 19.6 mm |
| **measured size (`sizes-tissue`), committed sheet (75 mm)** | 1.217; 8.44 / 7.18 | **0.710; 8.45 / 19.62; 16.3 mm** |
| measured size, sheet 110 mm | 1.126; 7.99 / 7.18 | 0.580; 6.99 / 19.62 |
| measured size, sheet 140 mm | 0.891; 6.20 / 7.18 | 0.455; 5.43 / 19.62 |
| measured size, a core tendon 12 mm wide (as the superficial head's round tendon) | 1.080; 7.41 / 7.18 | 0.657; 7.78 / 19.62 |
| measured size, no internal tendon | 1.041; 7.15 / 7.18 | 0.673; 8.23 / 19.62 |
| measured size, origin down to Gray's limit (`brachialis_origin`) | 0.871; 7.09 / 7.18 | 0.249; 3.25 / 19.62 |
| atlas size, origin down to Gray's limit | 0.907; 3.54 / 4.30 | 0.169; 1.26 / 11.75 |
| volume, committed (75 mm) | 0.731; 7.69 / 7.68 | 0.278; 3.79 / 20.36; 17.9 mm |
| **volume, sheet 110 mm (`brachialis_aponeurosis_110`)** | 0.794; 6.85 / 7.68 | **0.403; 5.26 / 20.36; 17.2 mm** |
| volume, sheet 140 mm | 0.630; 5.14 / 7.68 | 0.304; 3.98 / 20.36 |
| volume, core tendon 110 mm | did not balance (1.29 N left after 400 iterations) | — |

What these say (measured, then **(judgement)**):

- **On the atlas surfaces at the measured size, no rebuild of the sheet does better than the committed one.** A longer sheet, a core tendon or none at all each lose force at 90°. The atlas body at its measured size keeps 0.71 of its line muscle's pull at 90° (the atlas size 0.76): the scaling itself costs little.
- **Binding the origin down to Gray's limit fails on both sizes** (0.17–0.25 at 90°): the fibres it makes are short and steep (fibre angle 55–72° against 31–40°; median paths 70–86 mm), the failure of rounds 9 and 10. The distal fibres need an aponeurosis to run up to, or a loose bond, not a bond to the bone.
- **The volume's brachialis is the poor one.** Grown to its share into the biceps' deep half, it is 139 mm long along its stations (the atlas's 104 mm), its fibres onto a 75 mm sheet are longer than the measured ones at any conduction ratio (the fit stops at its least, 1.0; median 112 mm against 86 mm), and fully active at 19° one station carries 10.4 kN, the binding absorbing it. A 110 mm sheet lifts its pull at 90° from 0.28 to 0.40 of its line muscle and its moment from 3.79 to 5.26 N·m; 140 mm overshoots. The 110 mm reach is chosen, not measured (`tissue-spec.toml`, option `brachialis_aponeurosis_110`).
- **What no option reaches: the moment arm at 90°.** Every body pulls on the ulna along a line 16–20 mm from the elbow's axis where its line muscle's wrap gives 26.8 mm; the contact with the humerus adds nothing (it acts on the humerus, the parent). That holds at the atlas size too, and it is the larger part of every body's shortfall at 90° **(judgement)**. It is a property of how the bodies' insertion zone lies over the front of the joint, not of the aponeurosis.
- **Not built: the two heads.** R13a's rank 4 (the superficial head's round tendon on the tuberosity, the deep head's fan onto the coronoid, loosely joined proximally) needs the body split in two with a tie, and per-region fibre lengths (rank 3). It is the next step for this muscle.

### 2.3 The curl at measured sizes on the atlas surfaces: MET

`KENOMA_VARIANT=sizes-tissue` (tissue round 14's bodies scaled to `holzbaur2007vol`'s shares, the committed 75 mm sheet), on this round's defaults (balanced wrist, 22 line muscles).

| | Atlas sizes (B above, the default) | **Measured sizes (`sizes-tissue`)** | Measured sizes in tissue round 14 (B there: vertex rule, held wrist, no line muscles) |
|---|---|---|---|
| Claim | MET, 110.1°, 0.06° off | **MET: peak 110.2°, ends 0.21° off** (still turning at 0.127 rad/s) | NOT MET: peak 102.4°, 9.9° short |
| Largest stray (lead-in) | 1.21° (0.98°) | **1.99° (0.91°)** | 10.10° |
| Overlap at the start: bone; paired muscles | 0.58; 0.32 mm | 0.33; **2.74 mm** (the builder's relaxation of the scaled shapes leaves it) | 0.55; 1.71 mm |
| Into bone; between paired muscles (1 mm limits); deepest overlap | 0.40; 0.40; 1.91 mm | 0.41; 0.56; 0.38 mm | 0.40; 1.02 mm; — |
| Moment at the end: wanted; model-error estimate; tissue; nine line muscles in the same state | 6.94; −8.15; 5.86; 13.95 N·m | 5.63; **−21.76**; 5.12; **26.15** N·m | 7.62; —; 52.73 N·m |
| The 22 line muscles: elbow; forearm | −0.64 to +1.21; +0.30 to +0.67 N·m | −0.56 to +1.75; +0.31 to +0.59 N·m | — |
| Held wrist would carry at the end | +0.02 N·m | +0.20 N·m | — |
| Newton iterations (searches; per solve) | 5,089 (501; 8.4) | 9,464 (706; 14.5) | 8,880 (15.5) |
| Fibre work; on the skeleton (tissue, lines); stored | 11.52; 10.10, 0.96; 0.85 J | 12.99; 9.92, 1.15; 2.27 J | 16.32; 9.75 J |
| Steps; whole run; peak memory | 1,052 s; 1,347 s; 400 MB | 1,455 s; 1,710 s; 445 MB | 1,341 s; 1,597 s; 445 MB |

Bodies at the end (activation; pull of the body, of its line muscle in the same state):

| Body | Atlas sizes | Measured sizes |
|---|---|---|
| biceps long | 0.330; 82.7, 83.1 N | 0.416; 57.9, 75.6 N |
| biceps short | 0.283; 30.7, 62.3 N | 0.357; 24.4, 57.1 N |
| brachialis | 0.330; 82.8, 130.4 N | **0.925; 343.5, 591.3 N** |
| brachioradialis | 0.369; 78.9, 90.7 N | 0.446; 57.5, 76.0 N |
| pronator teres | 0.035; 9.2, 6.9 N | 0.095; 37.5, 28.1 N |
| ECRL | 0.163; 22.1, 24.5 N | 0.257; 34.9, 37.2 N |

**On the merged base** (carpus round 2 and after; `sizes-tissue` rebuilt from the merged `tissue-spec.toml` and `arm.json`), the same curl again: **MET**, peak 110.2°, ends 0.02° off (turning at 0.058 rad/s); largest stray **1.21°** (lead-in 0.90°); overlap at the start 0.28 mm with bone and **0.31 mm** between paired muscles (the rebuilt scaled shapes relax cleanly now); into bone 0.39 mm, between paired muscles 0.39 mm, deepest overlap of any two surfaces 0.37 mm (triceps lateral in long); at the end wanted 6.66, model-error estimate −15.86, tissue 5.70, nine line muscles in the same state 21.29 N·m; the 22 line muscles −0.50 to +1.51 N·m; a held wrist would carry +0.05 N·m at the end; 8,792 iterations (612 searches, 14.2 a solve); fibres 12.26 J, on the skeleton 10.00 J (tissue) and 1.14 J (lines), stored 1.50 J, unaccounted −0.0001 J; steps 1,203 s, whole run 1,329 s, 411 MB. Bodies at the end: biceps long 0.340 (48.5 against 63.2 N), biceps short 0.291 (20.7, 47.2 N), **brachialis 0.748 (320.5, 485.2 N)**, brachioradialis 0.362 (50.2, 62.9 N), pronator teres 0.078 (28.5, 24.1 N), ECRL 0.209 (28.8, 30.8 N).

**After the muscle re-fit merged** (`a30523d0`), once more: **MET**, peak 110.1°, 0.13° off (0.063 rad/s); stray **1.75°** (lead-in 1.14°); 0.40 / 0.40 mm, deepest overlap 0.39 mm; at the end wanted 6.33, model-error estimate −17.86, tissue 5.03, line muscles in the same state 22.53 N·m; brachialis 0.798 (287.7 against 501.6 N); 8,028 iterations (607 searches, 12.0 a solve; the default 8,272); fibres 12.25 J, on the skeleton 9.86 J and 1.29 J, stored 2.32 J; steps 1,151 s, whole run 1,266 s, 402 MB.

On the merged base the measured-size curl is as close to its path as the atlas-size default (1.21° against 1.49°), at 1.03 times its iterations, and the brachialis ends at 0.75 activation.

**Reading.** The curl at the measured sizes completes, for the first time, twice, and keeps the contact within its limits. Before the merge its margin was thin; after it, less so **(judgement, from the numbers)**. Before the merge:

- the brachialis, now the strongest flexor, ends at 0.93 activation and delivers 0.58 of its line muscle's pull;
- the controller's estimate of the model's error grows to −21.8 N·m (−8.2 at the atlas sizes): the line model believes the bodies give 26.2 N·m where they give 5.1, and the controller makes up the difference by driving them harder;
- the elbow is still turning at the end (0.127 rad/s) and lags 1.9° at 1.1 s.

What changed from tissue round 14's stall at 102.4° is not one thing. Between the two runs are the 22 line muscles (up to 1.75 N·m), the balanced wrist, and the rounds merged since (wrist round 2's forearm masses among them). They were not separated by further runs **(judgement: the line muscles' 1.75 N·m alone is about the shortfall round 14 stalled with)**.

### 2.4 The curl on the volume's surfaces with the 110 mm sheet

`KENOMA_VARIANT=volume+brachialis_aponeurosis_110` (`arm_builder -- --volume --options brachialis_aponeurosis_110`: the committed volume surfaces, the elbow set at Holzbaur's shares, with the 110 mm sheet), this round's defaults, `TISSUE_VERBOSE=1`, under `timeout`, on base `9b941036` (before the merge of carpus round 2 and the rounds after it). **FAILED: it did not complete.** It diverged from about 92°, and I stopped it at 96.7° (t 0.96 s) after 1 h 13 min.

| | Volume round 2, committed surfaces (75 mm sheet; held wrist, no line muscles) | **This round: 110 mm sheet** |
|---|---|---|
| First balance; turn to 20° | 65 s; 120 s | 73 s; 160 s |
| At 45° | 2.1° behind; tissue 8.7 N·m (line 19.0) | 1.9° behind; 8.8 (18.6) N·m; 2,945 iterations from the start |
| At 60° | 2.2° behind; 6.6 (23.2) N·m; 7,572 iterations | 1.6° behind; 6.6 (18.5) N·m; 5,199 iterations |
| At 70° | 3.7° behind; 5.9 (33.9) N·m; tissue kinetic energy 0.14 J | 1.3° behind; 5.8 (19.8) N·m; 0.010 J |
| At 80° | 7.7° behind; 5.2 (45.3) N·m | 1.8° behind; 5.0 (24.1) N·m; 7,159 iterations |
| At 90° | — | 3.5° behind; 4.7 (32.8) N·m; 8,838 iterations |
| End | stopped at 83.2° (t 0.885 s), 10.3° behind, kinetic energy up to 1.24 J | **stopped at 96.7° (t 0.96 s), 4.9° behind**, tissue moment 4.0 N·m against a line estimate of 40.8, kinetic energy 0.26–0.61 J, 200–540 iterations a step; 12,331 iterations in 193 steps |

The 110 mm sheet carries the volume's curl 13.5° further than round 2's, and the elbow stays within 2° of its path to 85° (round 2: 7.7° behind at 80°). It fails the same way, later: the tissue's moment falls as the elbow bends (8.8 N·m at 45°, 4.0 at 96°) while the line muscles in the same state would give ten times that, and the search slows and then shakes. The pairs in contact were not traced in this run (`TISSUE_TRACE` was off), so where the moment is lost is not measured here; the body-alone numbers (section 2.2) say that the brachialis still delivers 0.40 of its line muscle at 90° **(judgement: that, and the biceps lying on it, are the likeliest causes, as in round 2)**.

## 3. Step 2: the triceps sheets on the volume's surfaces

**Built:** `arm_builder -- --volume --options triceps_sheets` (new: `--options` builds the volume's bodies with tissue options, as a variant `volume+<options>` with the committed `arm.json`). Tissue round 12's sheets, found on the volume's shared surfaces: the medial head tied into the long head over 25.5 cm² (25–150 mm above the olecranon tip; the intramuscular tendon, `wahlers2026`, `barco2017`) and into the lateral head over 5.8 cm² (25–115 mm; the superficial aponeurosis, `yamamoto2025`).

**Which surfaces it was tried on.** Volume round 2's hold failure (the heads pressed 3.6–4.5 mm into each other at 110°) came from its diagnostic variant with the elbow set as drawn, the only volume curl that reached 110°. On the committed volume (measured shares) the curl fails in the move (section 2.4), before any hold. So the sheets were tried on the same diagnostic surfaces: `arm_volume` built with the elbow `[[share]]` group removed from the rules for that build (`--out` to scratch), the builder run on those surfaces with `--options triceps_sheets`, and the committed rules and surfaces restored (`git checkout`; `--volume --check` passes). This is the step's isolated test **(judgement: the sheets on the committed volume would have stalled where section 2.4's run did)**.

**The curl: FAILED; it did not complete.** `KENOMA_VARIANT=volume-drawn+triceps_sheets`, `TISSUE_VERBOSE=1 TISSUE_TRACE=1`, this round's defaults (balanced wrist, 22 line muscles), base `9b941036`. Stopped by me at 99.4° (t 0.99 s), stalling, after 46 min.

| | Volume round 2's variant, elbow set as drawn (held wrist, no line muscles) | **This round: the same surfaces with the triceps sheets** |
|---|---|---|
| First balance; turn to 20° | 28 s; 109 s | 33 s; 123 s |
| At 60° | 1.7° behind; 8.1 (19.1) N·m; 2,239 iterations | 2.1° behind; 7.0 (20.6) N·m; 2,059 iterations |
| At 70° / 80° / 90° | 1.3° / 0.7° / 0.8° behind | 1.9° / 2.5° / 3.3° behind; tissue 5.2 / 5.4 / 4.5 N·m against line estimates of 22.9 / 27.8 / 33.1 |
| End | reached 110° at 1.195 s; diverged in the hold, stopped at 1.50 s | **stalled: 99.4° at 0.99 s, 4.7° behind**, tissue moment 2.2 N·m against a line estimate of 44.8 N·m (every flexor driven to its limit); 9,806 iterations in 199 steps |
| Triceps heads on each other (deepest of any search) | medial in lateral 4.48 mm (110 searches over 1 mm, in the hold); lateral in long 3.80 mm | long in medial 0.46 mm (none over 1 mm); brachialis in the medial head 0.74 mm at the medial side of the elbow |
| Deepest pairs | pronator teres in brachialis 2.10 mm; in the ulna 2.74 mm | **pronator teres in brachialis 2.33 mm (46 searches over 1 mm), in the ulna 2.02 mm (9 over 1 mm)**; biceps long in brachialis 0.41 mm |

What it shows:

- **Up to 99° the heads of triceps stay apart** (under 0.5 mm, never over 1 mm). In round 2's variant they were also apart until the hold; so whether the sheets cure the hold failure is **not tested**: this run never reached the hold.
- **It stalls in the move**, where round 2's variant did not. The pronator teres presses into the brachialis and the ulna, and the tissue's moment falls while the line muscles in the same state would give 45 N·m. Between round 2's variant and this run the controller changed (balanced wrist, the 22 line muscles, tissue round 14's controller reckoning, whose stretching tendons the tissue elbow does not read) as well as the sheets; which of them moved the stall was not separated by further runs **(judgement: the sheets act behind the humerus, and nothing behind it was deep; the stall is at the front of the elbow, as in section 2.4)**.

## 4. Step 3: tissue round V1

Of the seven parts, two were built this round, as tissue options on the atlas path, each with a curl; the others are not built, for the reasons given.

### 4.1 Built: the medial intermuscular septum, and the medial head anchored below the groove (option `medial_septum`)

Tissue round 13 bound the medial head of triceps only below the radial nerve's strip (`gray1918`: it arises from the back of the shaft below the groove, and from the whole of the medial septum, `ferremartinez2023`). Alone it was right (1.2 times its line muscle relaxed), but in the curl its freed upper part lay 8.6–12.8 mm inside the short head of biceps: nothing separated the compartments.

- **The septum** (`[[septa]]`, round 9's construction, reused): a sheet up the medial supracondylar ridge from the medial epicondyle to 118 mm above it (the lower end of coracobrachialis on the atlas, `ferremartinez2023`), reaching out square to the humerus as far as brachialis and the medial head lie against it (2.0–25.5 mm, mean 9.1 mm; 16.9 cm²).
- **New in the builder:** `origins = false` (the muscles do not arise from it: round 10's septal origins down to the epicondyle failed) and `obstacle_thickness` (it is written to `tissue.json` as a rigid closed slab carried by the humerus, an obstacle every muscle is kept out of, as the bones are). The slab is 3 mm thick, along the sheet's normals: the measured lateral septum is 1.0 mm (`tubbs2009`, abstract; proposed id), but the bones' distance grids are 1.5 mm, and a thinner slab would not be resolved (a numerical choice). A unit test checks that the slab is closed, outward-facing and as thick as asked.
- **The medial head's band** below the groove with the fibre-span rule after it (round 13's band) is behind the same option.
- Alone and relaxed, the medial head pulls 22.9 / 27.6 N at 90 / 110° against its line muscle's 16.6 / 21.8 N (1.4 and 1.3 times; round 13 measured 1.2 without the septum, which the head alone does not touch). Fully active it pulls 0.90 of its line muscle.

**The curl (`KENOMA_VARIANT=septum`, merged base): FAILED its contact check**, though the motion is met. Peak 110.2°, 0.06° off, stray **1.06°**; but a contact point went 1.74 mm into a paired muscle (limit 1 mm; triceps long in lateral, 1.43 mm, at 0.75 s), and the medial head lay **up to 13.2 mm inside the short head of biceps** (`measure_where_the_recorded_bodies_overlap` on the run's recording): 10.4 mm already after the first balance, 13.2 mm at 0.45 s, falling to 1.1 mm by 0.95 s. 11,397 iterations (1,100 searches, 18.6 a solve; the default 8,556), stored 0.69 J, steps 1,620 s, whole run 1,869 s. At the start the paired muscles overlapped 2.83 mm (the default 0.40).

Where: at the medial head's origin end (station 0.01) against the short head's distal part (station 0.85–0.91), the place round 13 found. The septum does not reach it: it is a slab on the medial ridge reaching out 9 mm on average as far as brachialis and the medial head lie against it, and the overlap is there from the first balance, so no obstacle can undo it; and the pair is not among the 19 kept apart (their surfaces are more than a cube apart in the atlas pose) **(judgement, from the stations; the overlap's position in space was not printed)**. The septum as built is not the fix; what the band frees settles across the arm's medial side into the short head. Next **(judgement)**: keep that pair apart in the contact, and build the septum as a membrane wide enough to reach the fascia, between the compartments, not only where the two bodies touch it.

### 4.2 Built: the long tendon of biceps sliding in its groove (option `biceps_groove_slide`)

`[[slides]]` frees a muscle from a bone it is held to. The long head of biceps has been bound to the humerus in the bicipital groove since round 7 (`held_on`, "remove this before the shoulder is allowed to move"). R18g (section 7) maps a tendon in a synovial sheath onto a frictionless sliding interface held against its tunnel; its measured gliding resistance is small (`heers2003`, abstract: 0.28–0.41 N under 4.9 N). Built: the tendon lies on the humerus and slides, kept out of it by the frictionless contact with bones. Not built: anything that holds it in the groove other than its own tension (the solver has no tie that holds the normal direction alone on a bone).

**The curl (`KENOMA_VARIANT=biceps-slide`, merged base): MET, but much worse than the default; not adopted.** Peak 110.5°, ends 0.29° off; largest stray **3.53°** (lead-in **1.80°**; default 1.49° and 1.08°); contact 0.40 / 0.40 mm (21 pairs kept apart); at the start 1.09 mm into bone and 1.29 mm between paired muscles. **27,963 Newton iterations** (54.0 a solve, 3.3 times the default), the contact updates changing the stored energy by 4.18 J; steps 3,409 s, whole run 3,649 s.

Freed, the long head stops delivering its pull: halfway through the move it is driven to 0.94 activation and pulls 101.5 N where its line muscle in the same state pulls 253.0 N (default: 0.34, 122.5 against 81.1 N); at the end 0.40, 33.3 against 99.4 N. Its tendon, with nothing holding it in the groove but its own tension and frictionless contact, takes a shorter path over the humerus and the belly slides toward the shoulder **(judgement: the run printed no path; this reading is from the pulls)**. The anatomy needs the sheath's tie that holds the tendon in the groove and lets it slide along it (R18g's `shared-free` interface against the transverse humeral ligament), which the solver has only between bodies, not on a bone.

### 4.3 Not built this round

| Part | Why not | What it needs |
|---|---|---|
| The sliding fascia sleeve (not bonded) | Tissue round 11's fascia is an embedded membrane bonded to each muscle. A sleeve that slides needs a membrane body of its own with a sliding interface to every muscle under it. P10's interfaces (`interfaces=shared*`) give tied-normal sliding between bodies that share a surface; on the atlas surfaces they failed (P10, gaps), and on the volume's they were not reached this round because no volume curl completed. | a membrane body (`biomech::tissue::embedded_sheet` gives the law) with P10's sliding interface to the muscles, on the volume's shared surfaces |
| Fascia and septa as membranes | The septum built here is a rigid slab, not a membrane: it carries no tension and does not move. | the same membrane body, fixed to the bone along its ridge |
| The forearm fascia with the lacertus fibrosus | The forearm's muscles have no bodies (they are line muscles beside the bodies, tissue round 15), so there is nothing for the fascia to cover or for the lacertus to blend into, except pronator teres. | roadmap step 5 (the forearm's bodies), then the fascia as a membrane |
| The articularis cubiti's ties to the capsule | The solver has no capsule body; `tubbs2006subanc` (abstract) found the layer compresses the capsule rather than retracting it, so a slack-capable tie would carry nothing in these motions (tissue round 12). | a capsule body (or the seated elbow's capsule shell) in the tissue solver |
| The filler minimum round the neurovascular bundles | The volume's filler (`intermuscular_filler`) does not yet separate the bundles (R14f; `volume-rules.toml`), and the vessels' interim geometry is not read by `arm_volume` (`reports/vessels-geometry-interim.md`, section 6). | a reader for the vessel centrelines and a claim rule in `arm_volume`, then the minimum as a build rule |

## 5. For the owner

1. **Proposal: make the measured sizes the tissue's default** (`tissue_sizes` for the committed `tissue.json`, as `sizes-tissue` builds it), closing the mismatch between the line model (at `holzbaur2007vol`'s shares since tissue round 14) and the tissue (still at the atlas's sizes). For: the 2 kg curl at the measured sizes is met three times (before the merge: stray 1.99°, brachialis at 0.93; after carpus round 2: 1.21°, 0.75; after the muscle re-fit: 1.75°, 0.80, 8,028 iterations against the atlas sizes' 8,272), with the contact within its limits. Against: the controller's estimate of the model's error is twice the atlas sizes' (−17.9 against −8.3 N·m on the newest base), because the bodies, and the brachialis most, deliver much less than their line muscles at 90° and beyond (section 2.2). What would change with it: `tissue.json` and its report, the recording, the curl's quoted numbers (book items) and the tests that quote body volumes. **I did not switch it**: the brief asks for a proposal.
2. **Proposal: keep the atlas surfaces the default; the volume's surfaces cannot become it yet.** No curl on the volume's surfaces has completed: this round's two stopped at 96.7° (measured shares, 110 mm sheet) and 99.4° (shares as drawn, triceps sheets). Both stall at the front of the elbow, the tissue's moment falling to 2–4 N·m against line estimates of 40–45 N·m, with pronator teres pressing into the brachialis and the ulna. What the volume needs first **(judgement)**: the brachialis in two heads with their own tendons (R13a rank 4), and a look at pronator teres at its grown size (twice the atlas's), then the sliding interfaces of P10 on its gap-free surfaces.
3. **The wrist balanced is now the default** (approved step 0; met). `wrist=held` restores the old controller.
4. **The brachialis rebuild:** on the atlas surfaces no change of its sheet beats the committed one; on the volume the 110 mm sheet helps (0.28 → 0.40 of its line muscle at 90°; the curl 13.5° further) and stays an option, chosen, not measured. The common shortfall is the moment arm at 90° (16–20 mm against the line's 26.8 mm), which no sheet changes. Next for this muscle: the two heads.
5. **`a_muscle_held_at_both_ends_pulls…`** (0.825 against 0.85 after carpus round 2) is not cleared by this round; binding by area gives 0.841.
6. **V1:** two parts built as options (the medial septum with the medial head's band; the biceps tendon sliding in its groove), each with a curl (section 4); five not built, each for a stated reason. Neither is proposed as a default: the septum fails the contact check (the medial head still lies 13 mm in the short head of biceps), and the sliding tendon triples the iterations and loses most of the long head's pull. Both stay options as evidence.

## 6. Toggles, defaults and what stays bit for bit

| Toggle (`TISSUE_PATH` key or build option) | Default | Bit for bit when off? |
|---|---|---|
| `wrist=held\|balanced` (`ElbowSettings::wrist`) | **balanced** (approved step 0; the curl is met) | `wrist=held` runs tissue round 15's controller: the held path's arithmetic is unchanged (the correction's extra code runs only when balanced), and the fast tests' held controller is JSON- and number-equal. A held curl was not re-run on the merged base. |
| `brachialis_origin` (footprint behind an option) | off | yes: `arm_builder --check` passes |
| `brachialis_aponeurosis_110` (tendon reach) | off | yes |
| `biceps_groove_slide` (slide) | off | yes |
| `medial_septum` (septum obstacle and the medial head's band) | off | yes |
| `arm_builder --volume --options …` | — | `--volume --check` passes; without `--options` the committed file is written as before |

`tissue_muscles.rs`'s body-by-body measurement now reads the variant's tissue (`common::variant::tissue()`), so `KENOMA_VARIANT` and `surfaces=volume` reach it; with neither set it reads the committed atlas tissue as before.

**The coordinator's check after carpus round 2.** `a_muscle_held_at_both_ends_pulls…` (the triceps long head alone, held at both ends) fails on the merged base at 0.825 of its line muscle (limit 0.85). The test builds that body alone from the committed tissue (`TissueDefinition::atlas()`), and none of this round's options acts on it alone: the sheets tie the medial head to it (absent when it is alone), the septum lies on the medial side, the slide frees biceps. With `KENOMA_VARIANT` set to each the test prints the same 0.8251. Binding by area (`TISSUE_BIND=area`, which the test reads) gives 0.841, also short. **Not cleared by this round**; it stays a failure to report.

## 7. Runs and checks

Every curl: `cargo test --profile measure --features biomech/parallel -p biomech_arm --test tissue_lift -- --ignored --nocapture measure_the_tissue_elbow_curling`, 8 threads, `nice -n 10`, recording to `target/runs/` unless said.

| Run | Base | Settings | Outcome | Wall |
|---|---|---|---|---|
| A: balanced wrist, first form | `9b941036` | `TISSUE_PATH=wrist=balanced` | MET, stray 1.19° | 21:00 |
| B: balanced wrist | `9b941036` | as A, correction at the elbow alone | **MET**, stray 1.21° | 22:27 |
| measured sizes | `9b941036` | `KENOMA_VARIANT=sizes-tissue` | **MET**, stray 1.99° | 28:30 |
| volume, 110 mm sheet | `9b941036` | `KENOMA_VARIANT=volume+brachialis_aponeurosis_110`, `TISSUE_VERBOSE=1` | **FAILED**, stopped at 96.7° | 1:13 (stopped) |
| volume, drawn set, triceps sheets | `9b941036` | `KENOMA_VARIANT=volume-drawn+triceps_sheets`, `TISSUE_VERBOSE=1 TISSUE_TRACE=1` | **FAILED**, stopped at 99.4° | 0:46 (stopped) |
| C: the default | merged | defaults | **MET**, stray 1.49° | 24:24 |
| measured sizes | merged | `KENOMA_VARIANT=sizes-tissue` | **MET**, stray 1.21° | 22:09 |
| medial septum | merged | `KENOMA_VARIANT=septum` | motion met; **contact check FAILED** (1.74 mm) | 31:09 |
| biceps groove slide | merged | `KENOMA_VARIANT=biceps-slide` | MET, stray 3.53° | 1:00:49 |
| D: the default, recorded | newest (`a30523d0`) | defaults; `models/arm/recordings/elbow-curl.kenrun` | **MET**, stray 1.37° | 22:56 |
| measured sizes | newest | `KENOMA_VARIANT=sizes-tissue` | **MET**, stray 1.75° | 21:06 |

Other measurements: brachialis alone (`tissue_muscles.rs`, `measure_where_each_body_loses_force_and_moment`, `TISSUE_MUSCLES=brachialis`, `TISSUE_ANGLES=11.9,90` or `19.4,90`) on 13 tissues, about 1–3 min each; the medial head alone on `septum`; `measure_where_the_recorded_bodies_overlap` on the septum run's recording; builds: `arm_builder --variants` (sizes-tissue, sizes-origin, atlas-origin, septum, biceps-slide, sheets), `--volume --options` (three), `arm_volume --out` (the drawn set: the rules edited in place for the build and restored with `git checkout`).

**Checks:** Workspace tests (measure profile, merged base): 1,265 passed, 26 failed; one was this round's (the bone-strain header test read the re-recorded curl, which now carries the bone budget; the test now clears it for its "without" case, and passes), leaving 25, the merged base's own (carpus round 2's ledger lists 26 on its merge; this round adds four passing tests); `a_muscle_held_at_both_ends_pulls…` among them; clippy (`biomech_arm`, `arm_builder`, all targets) clean; rustfmt clean on the changed files; `arm_builder --check` passes on the merged base, `--volume --check` after the rebuild; `sources.py check` ok (four register entries added for the new options); `./book/build.sh` built; labcheck 109 laboratories, 0 failed.

## Sources

Registry ids: `holzbaur2007vol`, `holzbaur2005`, `herbert1995`, `gray1918`, `ferremartinez2023`, `heers2003`, `wahlers2026`, `barco2017`, `yamamoto2025`, `saul2015`. Through R13a and R14g, proposed ids not in the registry: `mistry2021`, `leonello2007`, `thom2017`, `tubbs2009`. No new sources.
