# Tissue round 16: the wrist balanced, the brachialis at its measured size, the triceps sheets on the volume, and the first parts of round V1

Lane T, 2026-11-19. Base `feature/accurate-arm-baseline` at `9b941036`. The owner approved four steps on 2026-11-18/19, in order, each followed by one 2 kg curl:

0. free the wrist in the tissue curl's controller;
1. rebuild the brachialis's aponeurosis and fibre field to its measured-size shape, on both surface sets, and retry the curl at measured sizes;
2. the shared sheets between the triceps heads (`triceps_sheets`) on the volume's surfaces;
3. tissue round V1 (roadmap step 2): the sliding fascia sleeve, fascia and septa as membranes, the medial intermuscular septum, the biceps tendon sliding in its groove, the forearm fascia with the lacertus fibrosus, the articularis cubiti's capsule ties, and the filler minimum round the neurovascular bundles.

**Labels.** "Measured" is a number this round's runs printed (section 7; logs in the worktree's `target/runs/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Wall times were taken at machine loads of 15–20 (other agents' runs) and are for the record only.

## Summary

PLACEHOLDER_SUMMARY

## 1. Step 0: the wrist balanced in the controller

### 1.1 What was built

- **`tissue_elbow::Wrist`** (`Held`, `Balanced`) and `ElbowSettings::wrist`; `TISSUE_PATH=wrist=held|balanced` (read in `tests/common/solver.rs`, one place, as the other anatomy keys; `legacy` keeps it).
- **Balanced:** the controller's line model (`LineMuscles::new`) holds every joint of `HELD_JOINTS` but the wrist's flexion and deviation. The target holds the wrist still at the reference, so the controller must find activations whose wrist moments balance the hand and the load there, as a real arm does. The skeleton the tissue moves still holds the wrist: only the elbow moves. It needs the line muscles beside the bodies (tissue round 15); without them the controller has the elbow alone.
- **The model-error correction at the elbow alone** (`LineMuscles::corrected_target`). The correction was asked for through the elbow's target acceleration (the elbow was one coordinate). With the wrist free that also asks the wrist for the moment that would accelerate the hand and the load with the elbow: at the end of the first balanced curl the correction was −7.3 N·m, and the held wrist would have carried 1.03 N·m (section 1.2, run A). The balanced path now changes the target's accelerations by `δq̈ = −M⁻¹ e_elbow c`, so that the wanted joint forces change by the correction at the elbow and by nothing elsewhere (a fast test checks this to 1e-6 N·m; measured 2e-15). The held path keeps the earlier arithmetic, bit for bit.
- **The curl prints the wrist's balance** (`print_wrist_balance`, `tissue_lift.rs`): on a skeleton with the elbow and the wrist free, the muscles' wrist moments (the bodies' line muscles at the bodies' activations, in the controller's picture, and the 22 line muscles) against the moment that holds the hand and load still (inverse dynamics at rest). The difference is what a held wrist carries.
- **Fast test** `the_balanced_wrist_is_held_still_by_the_muscles_that_cross_it`: four coordinates in the controller (elbow, both wrist coordinates, grasp), no shortfall at the wrist at 20° and 110°, and the correction confined to the elbow.

At 20° holding 2 kg still, the balanced controller asks the wrist for +0.875 N·m of flexion and −0.179 N·m of deviation and recruits ECRL 0.071, ECRB 0.054, FCR and FCU at the floor, FDS 0.126 and FDP 0.158 (measured, fast test): the radial extensors and the finger flexors co-contract, as in grasp round 2's whole-arm run (section 3.2 there).

### 1.2 The curls (atlas surfaces, atlas sizes)

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, 8 mm cubes, 8 threads, `nice -n 10`, the committed tissue. "Held" is tissue round 15's controller; PLACEHOLDER_HELD_NOTE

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

**Reading.** The curl at the measured sizes completes, for the first time, and keeps the contact within its limits. Its margin is thin **(judgement, from the numbers)**:

- the brachialis, now the strongest flexor, ends at 0.93 activation and delivers 0.58 of its line muscle's pull;
- the controller's estimate of the model's error grows to −21.8 N·m (−8.2 at the atlas sizes): the line model believes the bodies give 26.2 N·m where they give 5.1, and the controller makes up the difference by driving them harder;
- the elbow is still turning at the end (0.127 rad/s) and lags 1.9° at 1.1 s.

What changed from tissue round 14's stall at 102.4° is not one thing. Between the two runs are the 22 line muscles (up to 1.75 N·m), the balanced wrist, and the rounds merged since (wrist round 2's forearm masses among them). They were not separated by further runs **(judgement: the line muscles' 1.75 N·m alone is about the shortfall round 14 stalled with)**.

### 2.4 The curl on the volume's surfaces with the 110 mm sheet

`KENOMA_VARIANT=volume+brachialis_aponeurosis_110` (`arm_builder -- --volume --options brachialis_aponeurosis_110`: the committed volume surfaces, the elbow set at Holzbaur's shares, with the 110 mm sheet), this round's defaults, `TISSUE_VERBOSE=1`, under `timeout`. **FAILED: it did not complete.** It diverged from about 92°, and I stopped it at 96.7° (t 0.96 s) after 1 h 13 min.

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

PLACEHOLDER_VOLUME2

## 4. Step 3: tissue round V1

Of the seven parts, two were built this round, as tissue options on the atlas path, each with a curl; the others are not built, for the reasons given.

### 4.1 Built: the medial intermuscular septum, and the medial head anchored below the groove (option `medial_septum`)

Tissue round 13 bound the medial head of triceps only below the radial nerve's strip (`gray1918`: it arises from the back of the shaft below the groove, and from the whole of the medial septum, `ferremartinez2023`). Alone it was right (1.2 times its line muscle relaxed), but in the curl its freed upper part lay 8.6–12.8 mm inside the short head of biceps: nothing separated the compartments.

- **The septum** (`[[septa]]`, round 9's construction, reused): a sheet up the medial supracondylar ridge from the medial epicondyle to 118 mm above it (the lower end of coracobrachialis on the atlas, `ferremartinez2023`), reaching out square to the humerus as far as brachialis and the medial head lie against it (2.0–25.5 mm, mean 9.1 mm; 16.9 cm²).
- **New in the builder:** `origins = false` (the muscles do not arise from it: round 10's septal origins down to the epicondyle failed) and `obstacle_thickness` (it is written to `tissue.json` as a rigid closed slab carried by the humerus, an obstacle every muscle is kept out of, as the bones are). The slab is 3 mm thick, along the sheet's normals: the measured lateral septum is 1.0 mm (`tubbs2009`, abstract; proposed id), but the bones' distance grids are 1.5 mm, and a thinner slab would not be resolved (a numerical choice). A unit test checks that the slab is closed, outward-facing and as thick as asked.
- **The medial head's band** below the groove with the fibre-span rule after it (round 13's band) is behind the same option.
- Alone and relaxed, the medial head pulls 22.9 / 27.6 N at 90 / 110° against its line muscle's 16.6 / 21.8 N (1.4 and 1.3 times; round 13 measured 1.2 without the septum, which the head alone does not touch). Fully active it pulls 0.90 of its line muscle.

PLACEHOLDER_SEPTUM_CURL

### 4.2 Built: the long tendon of biceps sliding in its groove (option `biceps_groove_slide`)

`[[slides]]` frees a muscle from a bone it is held to. The long head of biceps has been bound to the humerus in the bicipital groove since round 7 (`held_on`, "remove this before the shoulder is allowed to move"). R18g (section 7) maps a tendon in a synovial sheath onto a frictionless sliding interface held against its tunnel; its measured gliding resistance is small (`heers2003`, abstract: 0.28–0.41 N under 4.9 N). Built: the tendon lies on the humerus and slides, kept out of it by the frictionless contact with bones. Not built: anything that holds it in the groove other than its own tension (the solver has no tie that holds the normal direction alone on a bone).

PLACEHOLDER_SLIDE_CURL

### 4.3 Not built this round

| Part | Why not | What it needs |
|---|---|---|
| The sliding fascia sleeve (not bonded) | Tissue round 11's fascia is an embedded membrane bonded to each muscle. A sleeve that slides needs a membrane body of its own with a sliding interface to every muscle under it. P10's interfaces (`interfaces=shared*`) give tied-normal sliding between bodies that share a surface; on the atlas surfaces they failed (P10, gaps), and on the volume's they were not reached this round because no volume curl completed. | a membrane body (`biomech::tissue::embedded_sheet` gives the law) with P10's sliding interface to the muscles, on the volume's shared surfaces |
| Fascia and septa as membranes | The septum built here is a rigid slab, not a membrane: it carries no tension and does not move. | the same membrane body, fixed to the bone along its ridge |
| The forearm fascia with the lacertus fibrosus | The forearm's muscles have no bodies (they are line muscles beside the bodies, tissue round 15), so there is nothing for the fascia to cover or for the lacertus to blend into, except pronator teres. | roadmap step 5 (the forearm's bodies), then the fascia as a membrane |
| The articularis cubiti's ties to the capsule | The solver has no capsule body; `tubbs2006subanc` (abstract) found the layer compresses the capsule rather than retracting it, so a slack-capable tie would carry nothing in these motions (tissue round 12). | a capsule body (or the seated elbow's capsule shell) in the tissue solver |
| The filler minimum round the neurovascular bundles | The volume's filler (`intermuscular_filler`) does not yet separate the bundles (R14f; `volume-rules.toml`), and the vessels' interim geometry is not read by `arm_volume` (`reports/vessels-geometry-interim.md`, section 6). | a reader for the vessel centrelines and a claim rule in `arm_volume`, then the minimum as a build rule |

## 5. For the owner

PLACEHOLDER_OWNER

## 6. Toggles, defaults and what stays bit for bit

PLACEHOLDER_TOGGLES

## 7. Runs and checks

PLACEHOLDER_RUNS

## Sources

Registry ids: `holzbaur2007vol`, `holzbaur2005`, `herbert1995`, `gray1918`, `ferremartinez2023`, `heers2003`, `wahlers2026`, `barco2017`, `yamamoto2025`, `saul2015`. Through R13a and R14g, proposed ids not in the registry: `mistry2021`, `leonello2007`, `thom2017`, `tubbs2009`. No new sources.
