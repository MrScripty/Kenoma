# Tissue round 17: the brachialis's lever, the triceps body, the filler round the bundles, and the volume curl

Lane T, 2026-11-19. Base `feature/accurate-arm-baseline` after the cleanup merge (`58c8da5b`). The owner approved these steps on 2026-11-19, in order, each followed by one 2 kg curl:

1. the brachialis's 3-D lever (16–20 mm from the elbow's axis at 90° against the line model's 26.8 mm);
2. the triceps long head's body-to-line ratio, 0.8497 against the 0.85 of `a_muscle_held_at_both_ends…`;
3. the rest of tissue round V1: the sliding fascia sleeve, the deep fascia and septa as membranes, the forearm fascia with the lacertus fibrosus, the articularis cubiti's capsule ties, the filler's minimum round the neurovascular bundles;
4. a curl on the volume's surfaces.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/runs/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Runs were made at machine loads of 20–30 (other lanes' runs), so wall times are for the record only.

## Summary

| Step | Outcome |
|---|---|
| 1. The brachialis's lever | **Found and fixed; the default.** The cause is the binding, not the aponeurosis, the fibre field or the capsule: the whole 8 mm cubes that hold the ulnar footprint bound the tendon over the coronoid and the capsule's insertion, beyond the footprint's proximal edge, and at 90° the pull left the ulna there. Held at its **enthesis** (the cube corners within half a cube edge of the footprint) the body alone pulls 25–26 mm from the axis on 8, 6 and 5 mm cubes (`murray2002`: 26 ± 3 mm at the peak, 88°) and its moment at 90° rises from 9.8 to 12.0 N·m. **2 kg curl MET: ends 0.09° off** (the cleanup's default 1.06°), stray 0.90° from the move's start (1.71°), **model-error estimate −12.05 N·m** (−16.10). Re-recorded on the merged base: MET, 0.07° off, stray 1.01°, −12.84 N·m, 8,043 iterations. |
| 2. The triceps long head | **Not resolved; the test still fails at 0.8497.** The shortfall is the 8 mm lattice's (the same rule gives 0.873 on 5 mm cubes). Binding by area passes the test (0.861, 0.949), but its **2 kg curl, though met by its claim, is worse in every other measure** (stray 2.82°, model-error estimate −29.4 N·m, brachialis driven to full activation, the relaxed lateral head of triceps resisting with 1.7 times its line muscle): not adopted. The measured footprint (`wegmann2022`) cannot be applied on the atlas's contact as it stands (section 2.2). |
| 3. V1 | **Built: the filler's minimum round the neurovascular bundles** (`arm_volume`, in the committed volume rules): the repaired vessel centrelines and R18a's four nerve trunks, each with a 0.5 mm sheath, kept as filler no muscle grows into, inside the measured filler budget. It reserves 5.9 cm³ of the volume (of about 58 cm³ of channels): the rest lies inside the atlas's bodies, outside the fascia or in the elbow's fat. Its curl is the volume curl (step 4), which failed. **Not built**, each for a stated reason: the sliding sleeve, the membranes, the forearm fascia and lacertus, the articularis ties (section 4). |
| 4. The volume curl | **FAILED: it did not complete.** It fell 4° behind by 60–70° and began to diverge, and was stopped at 79.8° (tissue round 16's best: 96.7° with the 110 mm sheet option). The tissue's moment stays at 5–8 N·m where the line muscles in the same state give 30–36. The atlas surfaces stay the default. |

Curls run: five 2 kg curls, full or partial, all reported (section 6); one more was stopped unread when the base moved under it.

## 1. Step 1: the brachialis's lever at 90°

### 1.1 Where the moment is lost

`tissue_muscles.rs`, `measure_how_a_body_turns_the_elbow` (`TISSUE_MUSCLES=brachialis TISSUE_ANGLES=90 TISSUE_ACTIVATIONS=1.0`): the brachialis alone on the committed (measured-size) tissue, fully active at 90°. It splits the body's elbow moment into what its bound nodes pull the ulna with (pull, direction, lever) and what contact with each bone carries, and cuts the body station by station to give the line on which the force each cut carries acts.

| Case (8 mm cubes unless stated) | Ulna pull | Its direction against the forearm, the humerus (s, n) | Bound nodes' centre from the axis along the forearm | **Lever of the pull** | Elbow moment |
|---|---|---|---|---|---|
| committed binding (whole cubes) | 588.3 N | −0.26, +0.96 | 31.1 mm | **16.7 mm** | 9.81 N·m |
| the same, bones out of the contact (`TISSUE_BONES=0`) | 606.6 N | −0.31, +0.95 | 31.1 mm | 16.7 mm | 10.11 N·m |
| whole cubes, 6 mm | 491.7 N | −0.33, +0.94 | 32.0 mm | 21.2 mm | 10.42 N·m |
| whole cubes, 5 mm | 536.0 N | −0.35, +0.93 | 33.4 mm | 21.5 mm | 11.52 N·m |
| line muscle | 825.2 N | (insertion 29 mm along the forearm) | — | 26.8 mm | 22.15 N·m |

What these say (measured, then **(judgement)**):

- **The pull's direction is the line muscle's** (−0.26 against −0.36 along the forearm), and its bound nodes lie where the line muscle inserts (31 against 29 mm along the forearm). A pull spread over the footprint along that direction would act about 30 mm from the axis. It acts 16.7 mm from it: the force the bound nodes carry is concentrated at the footprint's proximal end (a pull at the proximal edge, about 15 mm along the forearm and 10 mm in front of the axis, gives 15 × 0.96 + 10 × 0.26 = 17 mm, *our arithmetic*).
- **Contact with the bones is not the cause**: with the bones out of the contact the lever is the same. Contact with the humerus does take moment, though: by the body's balance the forearm's moment equals the moment of everything the humerus does to the body, and the humerus pushes the lower belly forward 50 mm above the axis, 4.07 N·m against flexion (80.7 N). Tissue round 16's reading that contact with the humerus "adds nothing" was wrong on this point; it is not, however, what moves the lever.
- **The lever depends on the cube size** under the committed binding: 16.7, 21.2, 21.5 mm on 8, 6, 5 mm cubes. A property of the anatomy would not.
- **The cause is the binding rule.** The rule binds the eight corners of every cube that holds a footprint vertex. On 8 mm cubes that binds tissue up to a cube beyond the footprint's proximal edge, over the coronoid process and the anterior capsule's insertion, which `cage1995` puts 6.4 mm from the coronoid tip, against the footprint's 11 mm (`tissue-spec.toml` already notes that binding nearer the tip "would bind the brachialis where the joint capsule, not bone, lies"). It also binds the cube corners on the side of the tendon away from the bone. At 90° the muscle pulls across the ulna, nearly square to it, and the tendon tissue bound up to the proximal corners hands the pull to the bone there, as a strip peels at its edge. The real tendon is attached at its enthesis, the footprint, and nowhere above or beside it.

The internal aponeurosis and the fibre field were not changed: tissue round 16 measured four sheets, a core tendon and none (none raised the lever), and the reach of the aponeurosis is not measured (R14g 1.4).

### 1.2 The fix: the tendon held at its enthesis

- **New:** `tissue_binding::nodes_near_footprint` keeps, of the nodes the binding rule chooses, those within a reach of the footprint's surface (its triangles and vertices). `BodySettings::bind_reach` (in cube edges) applies it to an insertion that the tissue definition marks `enthesis`; `ENTHESIS_REACH` = 0.5, so the bound set is the layer of corners next to the footprint and closes on the footprint as the cubes shrink (a numerical choice; a unit test checks the rule on a box).
- **The definition:** the footprint's `enthesis = true` in `tissue-spec.toml` (brachialis's ulnar footprint, with the reason), written to `tissue.json` as the insertion's `enthesis` by the builder (one field; the shapes are unchanged: `arm_builder --check` passes).
- `TISSUE_BIND_REACH` (read in `tests/common/mod.rs`): a reach in cube edges, `all:N` for every insertion on bone, `cube` for the rule before.

The brachialis alone, fully active, under the enthesis rule:

| Cubes | Bound insertion nodes | At 12°: pull; moment; lever (line 15.5 mm) | **At 90°: pull; moment; lever** |
|---|---|---|---|
| 8 mm, whole cubes (before) | 37 | 866.4 N; 9.35 N·m; 10.8 mm | 613.4 N; 9.99 N·m; 16.3 mm |
| **8 mm, enthesis** | 7 | 767.7 N; 8.83 N·m; 11.5 mm | **457.9 N; 12.05 N·m; 26.3 mm** |
| 6 mm, enthesis | 12 | 779.7 N; 9.38 N·m; 12.0 mm | 469.5 N; 12.04 N·m; 25.6 mm |
| 5 mm, enthesis | 18 | 773.6 N; 10.60 N·m (contact −1.00); 13.7 mm | 505.4 N; 12.42 N·m; 24.6 mm |
| reach 2, 3 (failed: test panicked), 4.5 mm on 8 mm cubes (absolute; before the rule was set in cube edges) | 3; —; 9 | 758.6 N; 8.06; 10.6 mm (2 mm) | 446.8 N; 11.29; 25.3 mm (2 mm); 477.9 N; 12.55; 26.3 mm (4.5 mm) |

(The whole-cube row on 8 mm differs from section 1.1's by the case before it: here the body had first been measured at 12°.)

- **Under the enthesis rule the 90° moment and lever are the same on 8, 6 and 5 mm cubes** (12.0–12.4 N·m; 24.6–26.3 mm), and the whole-cube rule approaches them from below as its cubes shrink (9.8, 10.4, 11.5 N·m). So on 8 mm cubes the enthesis rule gives what the finer lattices give **(judgement: the lattice-converged value is the anatomical one)**.
- **The lever is now the measured one**: 26.3 mm at 90° on 8 mm cubes, against `murray2002`'s 26 ± 3 mm (range 21–30, 9 specimens, the peak at 88°) and the line model's 26.8 mm.
- The body now delivers 0.55 of its line muscle's moment at 90° (12.05 against 22.15 N·m), against 0.44 before. What remains is the body's force, not its lever (457.9 against 825.2 N): its fibres at 90° are short (median normalised length 0.80–0.86; section 1.4).

**Applied to the other insertions it is worse** (`TISSUE_BIND_REACH=all:0.5`): the triceps long head held at both ends, half active, pulls 0.749 of its line muscle in the atlas pose and 0.846 at 60° (moment 0.533 of the line's), against 0.850 and 0.924 (0.791) with whole cubes, and on 5 mm cubes 0.814 and 0.893 against 0.873 and 0.944: for the triceps the whole-cube rule is the nearer to its finer lattices. So the enthesis rule is the brachialis's alone, where the evidence for it is: its tendon pulls square across a broad footprint that ends 4.6 mm from the capsule's insertion. Whether other tendons need it is not tested here.

### 1.3 The 2 kg curl with the enthesis: MET (the default)

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, 8 threads, `nice -n 10`, `TISSUE_BIND_REACH=0.5` (the default since), recording `target/runs/curl1-enthesis.kenrun`.

| | Cleanup default (measured sizes, whole cubes) | **Enthesis (default)** |
|---|---|---|
| Claim | MET, peak 111.1°, **1.06°** off | **MET, peak 110.1°, 0.09° off** (turning at 0.011 rad/s) |
| Largest stray: lead-in; from the move's start | 1.13°; **1.71°** | 1.24°; **0.90°** |
| At the end: wanted; **model-error estimate**; tissue; nine line muscles in the same state | 5.80; **−16.10**; 4.62; 20.40 N·m | 6.84; **−12.05**; 5.57; 17.56 N·m |
| Brachialis at the end: activation; pull, its line muscle's | 0.632; 292.2, 465.2 N | **0.545; 172.3, 399.9 N** |
| Into bone; between paired muscles; deepest overlap of any two | 0.40; 0.40; 0.38 mm | 0.40; 0.40; 0.76 mm (brachioradialis in biceps long at 0.65 s; unpaired) |
| Overlap at the start: bone; paired muscles | 0.28; 0.31 mm | 0.28; 1.04 mm |
| Work: tissue and line muscles on the skeleton; damping; skeleton gained; unaccounted | 10.011, 1.249; 0.691; 10.569; −0.0000 J | 9.992, 1.157; 0.699; 10.450; −0.0001 J |
| Fibres; stored | 12.471; 1.498 J | 12.004; 1.130 J |
| Newton iterations (a solve) | 7,252 (13.6) | **11,161 (13.8)**, 352 solves |
| Steps; whole run; peak memory | 1,137 s; 1,332 s; 472 MB | 1,975 s; 2,133 s; 397 MB (load 21–30) |
| A held wrist would carry at the end | — | +0.04 N·m |
| Bone (central): humerus, forearm | 558, 866 µε | 600, −882 µε |

Activations halfway through the move and at the end: biceps long 0.304 / 0.254, brachialis 0.419 / 0.545, brachioradialis 0.126 / 0.272; the line model 0.203 / 0.116, 0.280 / 0.242, 0.088 / 0.124.

**Reading.** The curl now ends as closely as the atlas sizes did before the cleanup (0.13°), the stray from the move's start halves, and the controller's estimate of the model's error falls by a quarter (−16.1 to −12.1 N·m). That estimate had doubled with the measured sizes because the brachialis, now the strongest flexor, delivered the least of its line muscle at the end of the curl; with its lever right it delivers more per newton, so the controller drives it less (0.545 against 0.632). It does not vanish: the bodies still give 5.6 N·m where the line muscles in the same state would give 17.6 N·m, the brachialis's force at 90° being the larger part **(judgement)**. The curl took 1.54 times the Newton iterations (11,161 against 7,252) at the same iterations per solve: it needed more solves of the bound nodes' moves (352 against 343) and line searches, which the run does not separate further.

**On the merged base, re-recorded** (`496428d4` and joint round 11 after it: carpus round 3 moved brachioradialis's and pronator teres's line attachments and re-fitted the deactivation time to 0.068 s; grasp round 4's 150 ms slip reflex; bone round 3; `tissue.json` rebuilt by the builder, unchanged but for the enthesis flag; `models/arm/recordings/elbow-curl.kenrun`, 2,024,611 bytes):

| | Cleanup default (its base) | Enthesis, this round's base | **Enthesis, merged base (the recording)** |
|---|---|---|---|
| Claim | MET, 111.1°, 1.06° off | MET, 110.1°, 0.09° off | **MET, 110.2°, 0.07° off** (0.042 rad/s) |
| Stray: lead-in; from the move's start | 1.13°; 1.71° | 1.24°; 0.90° | **1.28°; 1.01°** |
| At the end: wanted; model-error estimate; tissue; line muscles in the same state | 5.80; −16.10; 4.62; 20.40 N·m | 6.84; −12.05; 5.57; 17.56 N·m | **6.61; −12.84; 5.78; 18.41 N·m** |
| Brachialis at the end: activation; pull, line's | 0.632; 292.2, 465.2 N | 0.545; 172.3, 399.9 N | 0.502; 157.9, 367.3 N |
| Into bone; paired; deepest overlap of any two | 0.40; 0.40; 0.38 mm | 0.40; 0.40; 0.76 mm | 0.40; 0.40; 0.68 mm (brachioradialis in biceps long, unpaired) |
| Work: tissue, line muscles on the skeleton; damping; gained; unaccounted | 10.011, 1.249; 0.691; 10.569; −0.0000 J | 9.992, 1.157; 0.699; 10.450; −0.0001 J | 10.215, 0.933; 0.700; 10.448; −0.0001 J |
| Fibres; stored | 12.471; 1.498 J | 12.004; 1.130 J | 12.116; 1.019 J |
| Newton iterations (a solve) | 7,252 (13.6) | 11,161 (13.8) | **8,043 (15.3)**, 686 searches |
| The 22 line muscles: elbow; forearm rotation | — | −0.57 to +1.52; +0.33 to +0.62 N·m | −0.51 to +1.26; +0.30 to +0.49 N·m |
| A held wrist carries at the end (largest from the start) | — | +0.04 (−0.64) N·m | +0.06 (−0.63) N·m |
| Bone (central): humerus, forearm | 558, 866 µε | 600, −882 µε | 576, −855 µε |
| Steps; whole run; memory | 1,137 s; 1,332 s; 472 MB | 1,975 s; 2,133 s; 397 MB | 1,376 s; 1,518 s; 402 MB |

On the merged base the enthesis curl is as close as on this round's base (0.07° against 0.09°), and its iterations come down to 1.11 times the cleanup's (8,043 against 7,252; on this round's base 1.54 times): the extra iterations of the first run were not the enthesis's alone **(judgement; the bases differ in the grip's reflex, the twitch time and brachioradialis's attachments)**.

**Adopted as the default** (the owner's rule: met, and the checks pass): `BodySettings::with_spacing` sets `bind_reach` to `ENTHESIS_REACH`. `TISSUE_BIND_REACH=cube` restores the whole-cube rule bit for bit.

### 1.4 What is left at 90°

The bodies alone, fully active, with the new default (`measure_where_each_body_loses_force_and_moment`, `TISSUE_ANGLES=11.9,90`; moment arm of the attachments against the line's):

| Body | 12°: pull ratio; lever (line) | 90°: pull ratio; lever (line); moment, body / line |
|---|---|---|
| biceps long | 0.850; 18.1 (18.2) mm | 0.900; 36.7 (48.1) mm; 6.61 / 9.63 N·m |
| **brachialis** | 1.052; 11.5 (15.5) mm | **0.555; 26.3 (26.8) mm; 12.05 / 22.15 N·m** |
| brachioradialis | 1.528; 9.7 (14.0) mm | 0.845; 50.1 (50.9) mm; 7.74 / 9.30 N·m |
| pronator teres | 0.847; 20.0 (10.1) mm | 0.567; 8.5 (9.1) mm; 1.40 / 2.63 N·m |
| ECRL | 0.509; −13.4 (4.0) mm | 0.510; −9.2 (27.9) mm; −0.83 / +4.94 N·m |

The biceps long head's lever at 90° is also short (36.7 against 48.1 mm), and ECRL's body turns the elbow the wrong way at both angles. Those are for later rounds; they were not part of this step.

## 2. Step 2: the triceps long head's body-to-line ratio

### 2.1 What the ratio is

`a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` holds the triceps long head alone at both ends on 8 mm cubes and asks that, half active, it pull between 0.85 and 1.0 of its line muscle in the atlas pose and at 60°. It compares the body with its own line muscle, not with a measurement. On the cleanup's default it gives 0.8497 and 0.924. The enthesis rule of step 1 does not touch it (the triceps's insertion is not marked; measured: 0.8497 unchanged).

### 2.2 The candidates, measured (`measure_single_muscles_beside_their_line_muscles`, `TISSUE_MUSCLES=triceps_long`, 0.02 and 0.5 active)

| Binding | 8 mm: 11.9°, 60° half active (pull ratio; moment ratio at 60°) | 5 mm: the same |
|---|---|---|
| vertex rule (the default) | **0.850**, 0.924; 0.791 | 0.873, 0.944; 0.881 |
| **by area** (`TISSUE_BIND=area`, a tenth of a face) | **0.861, 0.949; 1.070** | 0.922, **1.008**; 1.182 |
| area, a twentieth (`area:0.05`) / a quarter (`area:0.25`) of a face | 0.900, 0.979 / 0.852, 0.923 | — |
| the enthesis rule on the triceps (`all:0.5`) | 0.749, 0.846; 0.533 | 0.814, 0.893; 0.637 |
| area with the enthesis rule on the triceps (reach 0.5 / 0.75 / 1.0) | 0.756 / 0.846 / 0.843 at 11.9° | — |

- **The shortfall is the 8 mm lattice's, mostly.** With the same rule the ratio rises from 0.850 to 0.873 on 5 mm cubes **(judgement: the body converges toward its line muscle as the cubes shrink, as tissue round 8 found)**.
- **Binding by area passes the test on 8 mm cubes** (0.861 and 0.949), and it is the rule that does not depend on the triangulation (tissue round 13, section 4). On 5 mm cubes, though, it overshoots at 60° (1.008), and its moment ratio is 1.07–1.18: a tenth of a face binds more of the olecranon at finer cubes.
- **The measured footprint is not usable as it stands.** `wegmann2022` (82 elbows, read in full) puts the superficial tendinous insertion, of the long and lateral heads, 12.0 ± 1.5 mm high ending at the olecranon's 26.7 ± 2.3 mm, so about 14.7–26.7 mm from the tip (*our arithmetic*; `keener2010`, abstract: 14.8 mm from the tip, 13.4 mm long). Those heights run across the olecranon's top surface toward its dorsal point, where the builder measures along the ulna's axis, and the atlas's contact of the long head reaches only 7.5–14.8 mm along that axis. A footprint from 14.7 mm would keep nothing of it. The bound area, 254 mm², is already within the measured 218 ± 41 mm² (the lateral head adds 161 mm²).

All bodies alone, fully active, by area against the vertex rule (with the enthesis default): the triceps heads gain at 90° (long 0.880 → 0.912, lateral 0.763 → 0.810, medial 0.811 → 0.903), but the biceps long head loses at 12° (0.850 → 0.786) and brachialis at 90° (0.555 → 0.515, moment 12.05 → 10.80 N·m); ECRL is unchanged (0.51; tissue round 14's 0.15 no longer holds).

### 2.3 The 2 kg curl binding by area: met by its claim, but worse; not adopted

`TISSUE_BIND=area`, with the enthesis default, the shapes as committed (relaxed with the vertex rule).

| | **Enthesis default (vertex rule)** | **By area** |
|---|---|---|
| Claim | MET, 110.1°, 0.09° off | MET, 110.2°, 0.22° off (turning at 0.080 rad/s) |
| Largest stray: lead-in; from the move's start | 1.24°; 0.90° | 1.25°; **2.82°** |
| At the end: wanted; model-error estimate; tissue; line muscles in the same state | 6.84; −12.05; 5.57; 17.56 N·m | 6.00; **−29.35**; 4.63; 33.54 N·m |
| Brachialis at the end: activation; pull, line's | 0.545; 172.3, 399.9 N | **1.000**; 307.2, 722.7 N |
| Relaxed triceps at the end, body against line: long, lateral, medial | 23.6 / 20.7, 49.5 / 50.8, 21.8 / 21.5 N | 28.6 / 20.8, **88.4 / 51.0**, 39.6 / 21.5 N |
| Into bone; between paired muscles (1 mm limits) | 0.40; 0.40 mm | 0.53; 0.77 mm |
| Fibres; passive structures and contacts stored | 12.00; 1.13 J | 14.88; **4.51 J** |
| Newton iterations (a solve) | 11,161 (13.8) | 7,398 (16.4) |
| A held wrist carries at the end | +0.04 N·m | +0.16 N·m |

By area the relaxed triceps resists flexion with up to 1.7 times its line muscle's pull, the brachialis is driven to full activation to overcome it, and the controller's estimate of the model's error is two and a half times the default's. **Not adopted** (the owner's rule asks for the curl to be met and the checks to pass; it is met, but every other measure is worse) **(judgement)**. `TISSUE_BIND=area` stays a toggle.

### 2.4 Outcome: not resolved

`a_muscle_held_at_both_ends_pulls…` **still fails at 0.8497**; the test is unchanged. On the merits the remaining 0.0003 is the 8 mm lattice's error in a test of the body against its own line muscle (5 mm: 0.873). Two ways remain, both the owner's to choose: run the test on 5 mm cubes (a like-for-like test of the body's convergence, not a looser one; about four times the cost), or bind by area once the relaxed triceps's passive excess at the end of the curl is understood.

## 3. Step 3: the filler's minimum round the neurovascular bundles (built, in the volume's rules)

### 3.1 What was built

- **`arm_volume::bundles`** and a gap rule `placement = "around-bundles"` (`[[gap]] neurovascular_bundles` in `volume-rules.toml`, before the intermuscular filler, in the same levels: 0.20–0.92 and 1.12–2.5). Of the space inside the deep fascia that no body claims, every voxel within a bundle's radius plus a sheath of its centreline is labelled filler; no muscle grows into it.
- **The budget holds.** Those voxels count toward the intermuscular filler's measured share of each section (6.2 %, `gallagher2014`, R14f 1.3, which already includes the bundles' 0.9 cm² at mid-arm): the muscles take the rest of the gap until that share is left (`grow::Space::reserved`; and in P13's distance growth). Filler in all: 96.85 cm³ before, 90.97 + 5.94 = 96.91 cm³ now (measured).
- **Vessels:** the repaired BodyParts3D centrelines (`vessels_interim/centrelines.json`), each point's radius half the equivalent diameter of the nearest 5 mm section of the vessel's own surface: brachial, deep brachial, radial, ulnar, common and anterior interosseous arteries; medial brachial (a vena comitans), basilic, radial and ulnar veins. The superficial veins (cephalic, median cubital, median antebrachial) lie outside the deep fascia and are left out; the basilic vein acts only where the atlas draws it inside the fascia.
- **Nerves:** R18a's AnatomicMaps annotations (Apache-2.0, commit `4e64bd1b`) of the median, ulnar, radial (to its division) and musculocutaneous trunks, ordered by height, as R18a section 2.3 orders them, written to the committed `models/arm/volume/nerve-paths.json` by `tools/meshes/nerve_paths_from_annotations.py` (`--check` reproduces it). Each is a round nerve of its measured area: median 8.3 / 6.4 mm² (upper arm / forearm, `fisse2021`), ulnar 5.9 / 5.2 mm² (the elbow's, since `fisse2021`'s upper-arm interval is misprinted), radial 5.08 / 5.14 mm² (`chen2014radial`), musculocutaneous 3.78 mm² (`bae2021`, at the axilla).
- **Sheath:** 0.5 mm, R14f 4.1 step 6's assumed value (no sheath or paraneurium thickness is measured, R18a section 6).
- A unit test checks the tube on a straight bundle.

### 3.2 What it does to the volume (measured, `volume-report.md`)

- `neurovascular_bundles`: **5.94 cm³** of voxels, 3.51 cm³ on the surface cells. The muscles' final volumes move by under 1 % (biceps long 68.33 → 68.24, brachialis 128.22 → 128.24, brachioradialis 60.08 → 59.07, pronator teres 25.31 → 25.80, ECRL 30.99 → 31.32 cm³), and the bodies the solver reads change little (`tissue-volume-report.md`).
- **It reserves little of the channels.** The listed bundles' tubes (radius and sheath) hold about 58 cm³ (*our arithmetic*, from the centrelines: brachial artery 8.8, medial brachial vein 7.0, basilic 10.4, median nerve 7.8, ulnar nerve 5.7 cm³ and the rest). Only 5.9 cm³ of it is empty space in the rule's levels: the rest lies inside the atlas's bodies (the atlas draws muscles over its own vessels in places), outside the deep fascia (most of the basilic vein), or in the elbow's levels, which are fat already.
- **Limits (judgement):** the nerve paths are coarse (the ulnar nerve one straight segment from the medial cord to the epicondyle; the musculocutaneous one segment); R18a's corrections, snapping to the artery and smoothing (its section 2.4) are not applied. Where a coarse path crosses a muscle the rule leaves the muscle there, so it does no harm, but it reserves space only where the path happens to cross the gap.

**Next (for the owner):** let the vessels, whose geometry is the atlas's own, displace the muscles the atlas draws over them (with the share growth giving the muscles their volume back elsewhere), and build R18a's corrected nerve paths before the nerves do the same.

The filler minimum is in the volume's committed build (`arm_volume`, `arm-surfaces.json`; `tissue-volume.json` rebuilt with `arm_builder --volume`). Its curl is the volume curl (section 5), which failed; section 5 says why it is kept there.

## 4. Step 3: the parts of V1 not built

| Part | Why not (this round) | What it needs |
|---|---|---|
| The sliding fascia sleeve (not bonded) | The research gives everything the sleeve needs (R14g, R14g2, R13c: t 0.60 / 0.80 mm, along 80 MPa and across 8 MPa, fibres ±38° at mid-arm, prestress from 8 mmHg, frictionless or saturating T1 sliding with τ_max 300 Pa, bonded at the epicondyles, olecranon and ulnar border). The solver has no body for it: the only membranes are sheets embedded in one muscle's cubes (`embedded_sheet`, tissue round 11's bonded fascia), and P10's sliding interfaces work between two bodies that share a surface. A sleeve over nine bodies that slides on each is a new body type with a new coupling. Not built in this round, for lack of time after steps 1 and 2 **(judgement)**. | a membrane body (`membrane::SheetLaw` gives the law) carried on its own nodes, with P10's interface to each muscle under it and a tie to the bones at the epicondyles |
| The deep fascia and the septa as membranes | the same membrane body, fixed to the bone along the septa's ridges (R14g 3.1 septa row: t 1.0 mm, C₅ 80 MPa) | as above |
| The forearm fascia with the lacertus fibrosus | The forearm's muscles are line muscles beside the bodies except pronator teres, so there is no fascia to bond the lacertus into. A tie of a biceps point to the ulna would need a new coupling (an embedded point tied to a link; the solver ties embedded points only to another body, at a shared reference place). R14g2 recommends validating it by the levers (`snoeck2021`), which would also need it. | roadmap step 5's forearm bodies, or an embedded-point-to-link tension-only tie; then the band (R14g 3.2: t 0.85 mm, C₅ 100 MPa, main family 21° to the tendon, slack λ₀ 1.00) |
| The articularis cubiti's capsule ties | The solver has no capsule body; `tubbs2006subanc` found that pulling the layer compresses the capsule rather than retracting it, and `benes2024` that it runs beside the capsule without direct contact, joined by loose bands, easily separated. A slack-capable tie would carry nothing in these motions (r13a rank 2: "a soft, slack-capable tie to the posterior capsule, or none"). | a capsule surface in the tissue solver (the seated elbow's capsule shell) |

These are reported as not built: the owner's list asked for them, and they remain open.

## 5. Step 4: the curl on the volume's surfaces

`TISSUE_PATH=surfaces=volume TISSUE_VERBOSE=1`, the rebuilt volume (the filler's minimum round the bundles) and `tissue-volume.json` (whose brachialis insertion is held at its enthesis too), this round's defaults, base before the merge of joint round 10 and shoulder round 4. **FAILED: it did not complete.** It slowed and began to diverge from about 72°, and I stopped it at 79.8° (t 0.815 s), 4.0° behind its path, after 55 min.

| | Tissue round 16: 110 mm sheet (option) | **This round: the default volume (75 mm sheet), enthesis, bundles** |
|---|---|---|
| First balance; turn to 20° | 73 s; 160 s | 70 s; 172 s (overlap at the start: 0.49 mm with bone, 0.00 mm between paired muscles) |
| At 45–48° | 1.9° behind; tissue 8.8 N·m (line 18.6) | 1.1° behind at 47.5° (t 0.60 s); 6.3 (19.2) N·m |
| At 60° | 1.6° behind; 6.6 (18.5) N·m | 3.9° behind at 61.1° (t 0.70 s); 7.7 (29.8) N·m |
| At 70° | 1.3° behind; 5.8 (19.8) N·m | 4.2° behind at 69.2° (t 0.75 s); 6.6 (32.6) N·m |
| End | stopped at 96.7° (t 0.96 s), 4.9° behind | **stopped at 79.8° (t 0.815 s), 4.0° behind**, tissue 4.9 N·m against a line estimate of 35.7 N·m; 100–510 iterations a step and the tissue's kinetic energy up to 0.10 J at the end; 11,793 iterations in 165 steps |

- It fails as the volume's curls have before: the tissue's moment stays at 5–8 N·m while the line muscles in the controller's picture would give four to seven times that, so the controller drives the flexors harder, and the search slows and shakes from about 72°.
- It falls behind sooner than tissue round 16's run with the 110 mm sheet, which is not this run's setting (the volume's committed sheet is 75 mm); the two runs differ in the sheet, the enthesis, the bundles and the bases between them, and were not separated by further runs **(judgement)**.
- The enthesis does for the volume's brachialis what it does on the atlas only where its footprint binds whole cubes; the volume's brachialis delivered 0.28 of its line muscle at 90° in tissue round 16 for reasons beyond the lever (its fibres too long for its 139 mm length). The front of the elbow (brachialis, pronator teres at twice the atlas's size, biceps over them) is still where the volume's curls stall **(judgement, from tissue round 16; this run's pairs were not traced)**.

**The volume's surfaces cannot become the default** (no curl on them completes). The filler's minimum is in the committed volume rules, so it is part of the volume's build; the simulation's default (the atlas surfaces) does not read the volume, so it changes no default run. By the owner's rule it should be the default only once its curl is met, and its curl is the volume's, which has never been met: **for the owner** whether it stays in the committed rules (my reading: yes, as the volume's anatomy, which no default run uses) or comes out until a volume curl completes. It changed the bodies by under 1 %; whether it moved this curl was not separated.

## 6. Runs and checks

Every curl: `tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight` (measure profile, `--features biomech/parallel`), 8 threads, `nice -n 10`, recording to `target/runs/`.

| Run | Base | Settings | Outcome | Wall |
|---|---|---|---|---|
| 1. enthesis | `58c8da5b` (cleanup) | `TISSUE_BIND_REACH=0.5` (now the default) | **MET**, 0.09° off, stray 0.90° | 35:33 |
| 2. by area | `58c8da5b` | `TISSUE_BIND=area`, enthesis default | MET by its claim, 0.22° off, but stray 2.82°, model-error −29.4 N·m: **not adopted** | 20:45 |
| 3. volume | `58c8da5b` | `TISSUE_PATH=surfaces=volume TISSUE_VERBOSE=1`, bundles and enthesis | **FAILED**, stopped at 79.8° | 55 (stopped) |
| 4. default | after merging shoulder round 4 and joint round 10 | defaults | stopped unread at about 25 min when the base moved again | — |
| 5. default, recorded | `496428d4` merged (and joint round 11) | defaults | **MET**, 0.07° off, stray 1.01°; `models/arm/recordings/elbow-curl.kenrun` | 25:18 |

Other measurements: the brachialis alone (`measure_how_a_body_turns_the_elbow`, `TISSUE_MUSCLES=brachialis TISSUE_ANGLES=11.9,90 TISSUE_ACTIVATIONS=1.0`) on 8, 6 and 5 mm cubes with whole cubes, reaches of 2, 3 and 4.5 mm, half a cube, half a cube with area binding, and without bones; the triceps long head held at both ends (the fast test) with every binding of section 2.2; `measure_single_muscles_beside_their_line_muscles` for the triceps long head on 8 and 5 mm cubes under three bindings (it now reads `TISSUE_SPACINGS`, `TISSUE_ANGLES`, `TISSUE_ACTIVATIONS`); `measure_where_each_body_loses_force_and_moment` with the vertex and the area rule; builds: `arm_builder` and `--volume` (four times, the last on the merged base), `arm_volume` (once to scratch with `--quick`, once committed).

| Toggle | Default | Off |
|---|---|---|
| `TISSUE_BIND_REACH` (`BodySettings::bind_reach`, `bind_reach_everywhere`) | **0.5** (`ENTHESIS_REACH`), on the insertions marked `enthesis` (brachialis's) | `cube`: the whole-cube rule, bit for bit (the builder's relaxation never used it: the provisional definitions it relaxes carry no `enthesis`) |
| `TISSUE_BIND=area` (round 13) | off | — |
| the volume's `around-bundles` rule | in the committed rules | remove the `[[gap]] neurovascular_bundles` entry |

**Checks** (on the merged base `496428d4` unless said):
- Workspace tests (measure profile, `--no-fail-fast`): **1,293 passed, 18 failed**, none of them this round's. The tissue's own failure is the triceps body (section 2). The others are the base's: the three wrist strength tests, palmaris longus's fibre range, supraspinatus with the fixed girdle, the two Holzbaur shoulder tests, and carpus round 3's ten (the chapter-number and lab tests of `joint_levers` (4), `fit_to_person` (3), `beside_the_bodies`, `no_stature_puts_brachioradialis…` and `the_real_elbow_agrees…`), listed in that round's report. Before the last merges: 1,295 passed, 12 failed (the base's then).
- New tests: `tissue_binding::tests::an_enthesis_binds_only_the_corners_next_to_its_footprint`; `bundles::tests::a_bundle_keeps_the_voxels_within_its_radius_and_sheath`.
- `cargo clippy -p biomech_arm -p arm_builder -p arm_volume --all-targets`: clean; rustfmt on the changed files (one file it touched that this round does not own was restored).
- `arm_builder` rebuilt `tissue.json` and `tissue-volume.json` (and their reports) on the merged base; `arm_volume --check` passes.
- `tools/meshes/nerve_paths_from_annotations.py --check`: ok.
- `./book/build.sh`: built (with `sources.py check`). `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed (before the last merge).

## 7. For the owner

1. **The brachialis held at its enthesis is the default** (approved step 1; the curl is met: 0.07–0.09° off, against 1.06°). The rule is the brachialis's alone: on the triceps it is worse than whole cubes on both 8 and 5 mm lattices. Whether other tendons (biceps, brachioradialis) should be held at their entheses was not tested.
2. **The triceps test** (`a_muscle_held_at_both_ends…`, 0.8497) is still failing: the shortfall is the 8 mm lattice's. Choose: run that test on 5 mm cubes (0.873 there; like for like, not looser, about four times the cost), or bind by area once the relaxed triceps's excess in the curl is understood. Binding by area is not adopted (its curl is worse in every measure but the claim).
3. **The filler's minimum round the bundles** is in the committed volume rules, though its curl (the volume's) failed. Keep it there (it is the volume's anatomy; no default run reads the volume), or take it out until a volume curl completes? Its reach is small (5.9 of about 58 cm³): letting the vessels displace the muscles the atlas draws over them is the next step, and the nerves need R18a's corrected paths first.
4. **V1's other parts are not built:** the sliding sleeve and the membranes (a membrane body with its own nodes and P10's sliding interface to each muscle), the forearm fascia and lacertus (forearm bodies, or an embedded-point-to-bone tension-only tie), the articularis ties (a capsule surface; the anatomy says the tie carries little). Each needs a solver feature this round did not have time to add.
5. **The volume's surfaces stay off** (this round's curl stopped at 79.8°). What the volume needs first is unchanged from tissue round 16: the brachialis in two heads with its fibres the measured length, and a look at pronator teres at twice the atlas's size.
6. `bae2021` (the musculocutaneous nerve's area, R14f) is cited by the volume rules but is not in the registry (a proposed id in R14f); it should be registered.

## Sources

Registry ids: `murray2002`, `cage1995`, `kamineni2015-brachialis`, `cucchi2022`, `herbert1995`, `wegmann2022`, `keener2010`, `fisse2021`, `chen2014radial`, `vandepol2016`, `gallagher2014`, `gray1918`, `tubbs2006subanc`, `benes2024`, `snoeck2021`. Not in the registry: `bae2021` (proposed in R14f: Bae DW, An JY 2021, Medicine 100:e25812, doi 10.1097/md.0000000000025812). Data set: AnatomicMaps `human-nerves` (Apache-2.0, commit `4e64bd1baeec806f9a3bd532c88dabacfab27f5a`; R18a's README gives its checksums). No new sources.
