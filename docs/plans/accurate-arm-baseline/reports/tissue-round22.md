# Tissue round 22: the volume rebuilt, the triceps' overlap traced and removed, body cubes flagged, 5 mm convergence, the forearm's rotation balanced by muscles

Lane T, 2026-11-30. Base `feature/accurate-arm-baseline` at `239910ca` (S1 merged), then merged with `8260f8f1` (H2q,
R44a), `7b39dec5` (R45a), `f0bd13df` (own-mesh stage 4b, H2r–H2t) and `942883ef` (ST4 staged, E1, the volume rebuilt on stage 4b). The lead's steps, in order: rebuild the labelled volume and what depends on it; find why
the builder's relaxation leaves the long head of triceps inside the lateral head and fix it; flag body cubes beyond
the passive curve's measured range; run the triceps heads, the spindles and the relaxed triceps on 5 mm cubes; let
the muscles hold the forearm's rotation in the curl's controller and re-run LS1's tests; re-record the default curl;
run ECRB's curl if the triceps' contact clears; look at the vein sweep's 90→120° failure if there is time.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/t22/`, not committed).
*Derived* says how it was got. **(judgement)** marks a reading no measurement decides. Registry ids are in
`reference/sources/`.

**Power and load.** Every run was at the 45 W limit, beside the H2q, R44a, stage 4a and ST2/ST3 lanes (load 11–15 on
24 threads), one long run of this round at a time (`nice -n 10`, 8 threads). Costs are compared by counts; wall times
are for the record only.

## Summary

| Step | Outcome |
|---|---|
| 0. Volume rebuild | **Done by the builders** (`arm_volume`, `arm_builder --volume`); all three checks pass. 57 labels' volumes changed, most by under 1 %: abductor pollicis brevis −3.7 % (the median nerve's course), flexor retinaculum +25 % (the measured pisiform's seat), the MCL anterior bundle and the LUCL (LG1). **Found:** on the volume path the constructed coronoid tip jumped 6 mm and moved brachialis's footprint with it (484 → 325 mm²). |
| 1. The triceps' overlap | **A builder fault, fixed.** Over nine stages the relaxation's pressure updates drove the long head deeper into the lateral head (0.62 → 2.89 mm), the updates stopped as stalled and the shapes were written unchecked. `relax` now checks its tolerance and refines its stages (nine → twelve: 0.31 mm); long in lateral as built **2.89 → 0.04 mm**. Brachialis in pronator teres reads 1.14 mm as built by the exact measure (0.83 before; coarse atlas triangles at pronator teres's origin), under 0.03 mm after settling. |
| 2. Cubes beyond l 1.344 | **Flagged**, curve unchanged: `passive_range::body_beyond_measured` gives each body's volume beyond the measured range, its passive fibre force and the part on the extrapolated curve, with its active fibre force. At the curl's end every body has some; pronator teres a fifth of its volume. |
| 3. 5 mm convergence | Whole triceps against `murray2002`: **23.5 mm (8 mm) and 22.2 mm (5 mm)** at 30°, both pass; **not converged** (−0.7 to −1.8 mm at every angle). Spindles: on 7.5 mm the shortfall is mostly discretisation (free 0.79), the per-cube hold added 0.08; on 5 mm the two laws agree within 0.01 (0.93). Relaxed lateral triceps alone at 110°: 25.0 N on 8 and 5 mm; fibres 18 N of it (2.2 / 1.3 N extrapolated). |
| 4. Forearm held by muscles | **Built in the controller** (`Forearm::Balanced`, now the default); at 110° with 2 kg the controller's BA/BL 1.56 → 1.26, BR/BL 1.12 → 0.57. **Not done: the tissue skeleton still holds the rotation** (one-coordinate `TissueElbow`). LS1's four tests unchanged and failing (they do not use the curl's controller). Σa² stays. |
| 5. Default curl | **MET, re-recorded on the latest base** (stage 4b's attachments, E2's ECRB origin, E4's triceps paths): 0.08° off, stray 1.48°, contact 0.39 / 0.40 / 0.39 mm; **19,602 iterations** (S1: 18,302); BA/BL 1.31, BR/BL 0.76; relaxed lateral triceps 42.5 N against its line's 9.5 N (S1: 85.7 against 8.8; 20.6–46.9 N over four models: a path sensitive to small changes). Three earlier recordings (A–C) also met. |
| 6. ECRB's curl | **Meets every check** on E4's base, twice (identical, deterministic): 0.12°, stray 1.23°, contact 0.40 / 0.69 / 0.72 mm (ECRL in ECRB); 18,905 iterations, 0.96 of the default's. **Not made default**: 32 readers of the default tissue (curl, replay, nerves, laboratories) would change with it; a slice of its own. |
| 7. Vein sweep 90→120° | Read from NV4's log, not re-run: the turn failed at the 400-iteration cap with 6.0 N left at the front of the elbow; 89–91 % of exact Newton steps failed on the way (clipped steps converge slowly). |
| Checks | Workspace 1,570 passed, 57 failed, 150 ignored before the remesh laboratory's re-pin (then 56): this round's are two new passes, one new ignored measurement, the remesh laboratory (model-own, re-pinned) and the held long head's pull (0.848 against 0.85, a model check); the rest the base's kinds. Clippy, rustfmt, the three builder checks, sources (2,642), book, labcheck (113, 0 failed) pass. |

## 0. The volume rebuilt (step 0)

`arm_volume` (rewrites `models/arm/volume/arm-surfaces.json` and `volume-report.md`), then `arm_builder --volume`
(`models/arm/tissue-volume.json` and its report), run by the builders, nothing edited by hand (`f0a2e300`). Then
`arm_volume --check`, `arm_builder --check` and `--volume --check` pass.

**What moved.** The regenerated `nerves.json` (NV4) and the base's drift since the volume was last built: the wrist
(carpus rounds 6–7), the ligaments (LG1) and the cartilage. Every label whose volume changed, before → after, cm³
(*measured*, `volume-report.md`; "final" is the label's voxels at the end, "surface" what its shared surface encloses;
only the columns that changed):

| Label | Change |
|---|---|
| humerus, ulna, radius | surface 158.22 → 158.19, 39.56 → 39.55, 40.28 → 40.27 |
| scaphoid, lunate, triquetral, pisiform | surface 1.77 → 1.78, 1.50 → 1.52, 1.09 → 1.11, 0.51 → 0.55 |
| trapezium, trapezoid, capitate, hamate | surface 1.66 → 1.67, 0.84 → 0.83, 2.60 → 2.62, 2.13 → 2.11 |
| metacarpals 2–5 | surface 6.53 → 6.52, 6.25 → 6.24, 3.94 → 3.95, 4.00 → 4.01 |
| cartilage: capitellum, notch, dish | surface 1.28 → 1.27, 0.34 → 0.35, 0.34 → 0.33 |
| MCL anterior bundle | claimed 0.58 → 0.41; final 0.42 → 0.40; surface 0.45 → 0.43 (LG1's footprints) |
| LCL lateral ulnar | claimed 0.42 → 0.38; final 0.28 → 0.24; surface 0.26 → 0.20 |
| anterior capsule | claimed 1.83 → 1.92; final 1.41 → 1.50; surface 1.86 → 1.94 |
| interosseous membrane | final 3.94 → 3.95 |
| biceps long, short | final 65.31 → 65.34, 60.26 → 60.29; surface 67.47 → 67.49, 62.73 → 62.76 |
| brachialis | final 127.10 → 127.07; surface 131.67 → 131.84 |
| brachioradialis, pronator teres | final 57.84 → 57.87, 25.85 → 25.84; surface 60.38 → 60.41, 27.41 → 27.36 |
| anconeus, supinator | final 10.99 → 11.00; surface 21.10 → 21.15 |
| extensor digitorum, digiti minimi, carpi ulnaris (humeral, ulnar) | ED final 31.04 → 31.03, surface 32.41 → 32.42; EDM surface 8.44 → 8.46; ECU 11.74 → 11.75, 6.97 → 6.98 |
| extensor indicis | final 4.55 → 4.54; surface 4.61 → 4.53 |
| FCU humeral, ulnar | surface 29.40 → 29.43; final 19.48 → 19.47, surface 21.23 → 21.22 |
| FDS humero-ulnar, FDP, FPL, pronator quadratus | FDS final 57.66 → 57.65, surface 59.58 → 59.62; FDP surface 65.22 → 65.16; FPL final 9.71 → 9.70; PQ surface 9.82 → 9.80 |
| **abductor pollicis brevis** | **final 7.23 → 6.96 (−3.7 %); surface 4.39 → 4.14 (−5.7 %)** (the median nerve's course at the wrist) |
| opponens pollicis, adductor pollicis (oblique, transverse) | OP surface 2.94 → 2.95; AdP final 3.06 → 3.07, 9.19 → 9.21; surface 2.84 → 2.88, 9.54 → 9.56 |
| abductor and opponens digiti minimi | final 3.20 → 3.19, 3.96 → 3.95; ODM surface 3.97 → 3.92 |
| lumbricals, dorsal interossei | final 6.17 → 6.18, 3.73 → 3.72; surface 6.65 → 6.66, 4.00 → 3.99 |
| **flexor retinaculum** | **final 1.02 → 1.27 (+25 %); surface 1.45 → 1.63** (the wrist's drift: the pisiform's measured seat, carpus round 6) |
| elbow fat pads, elbow fat | final 3.52 → 3.46, 19.90 → 19.89; surface 2.38 → 2.27, 17.43 → 17.31 |
| neurovascular bundles, vein channels | final 12.72 → 12.73; surface 9.91 → 9.96, 4.33 → 4.34 |
| intermuscular filler, deep fascia, subcutaneous fat, skin | filler final 82.15 → 82.13, surface 63.73 → 63.70; fascia surface 81.89 → 81.88; fat 1400.74 → 1400.73, 1475.21 → 1475.24; skin surface 601.13 → 601.12 |

Unchanged: the scapula, clavicle, the other cartilage and ligaments, the triceps heads, ECRL, ECRB, FCR, PL, the thumb's
long muscles and the rest of the hand's. NV4 counted 19 labels from the nerve file alone; the others are the base's
drift since the volume was last built (LG1's ligaments, carpus round 6's pisiform).

**The volume's bodies** (`tissue-volume.json`, the `surfaces=volume` path the vein runs use): biceps short 10,652 →
10,700 triangles (62.73 → 62.76 cm³); brachialis 23,128 → 23,164 (131.77 → 131.94 cm³); pronator teres 27.41 → 27.36
cm³; triceps medial's insertion 546 → 543 mm².
- **Found:** brachialis's insertion footprint on this path fell from 484 to 325 mm² (158 → 111 of its contact area's
  vertices; 11.1–35.8 → 11.1–29.9 mm along the ulna from the coronoid tip). The cause is the constructed landmark:
  the coronoid tip is "the ulna vertex furthest forward within 40 mm of the olecranon tip", and on the rebuilt 2 mm
  surface it jumped from 27.3 to 33.2 mm down the ulna (18.5 → 19.7 mm forward), because the coronoid's front is
  nearly flat and the grown anterior capsule changed which cells the ulna's surface keeps. The footprint (`cage1995`
  start 11.0 mm, `kamineni2015-brachialis`/`cucchi2022` length 30.8 mm) is measured from that tip, so it moved 6 mm
  distally with it. The default bodies (`tissue.json`, the atlas surfaces: tip 28.0 mm) are not affected. **(judgement)**
  The landmark is fragile on the volume's surfaces; a tip found from the bone's shape (the coronoid's apex by
  curvature, or the atlas's tip carried onto the volume) would not jump. Not changed here: reported for the volume's
  owner.

## 1. The triceps' as-built overlap (step 1)

### 1.1 Where it is

New measurement `measure_where_one_body_lies_inside_another_as_built` (`tissue_muscles.rs`; `TISSUE_PAIR=a,b`): for
the deepest contact points of one body inside another as built, the kind of point, how many corners of each body's
cube there are bound, and the distance to each body's nearest end vertex (*measured*, committed `tissue.json` before
the fix, 8 mm cubes):

| Long head in lateral head: depth | at (mm) | point (longest edge of its triangle) | cube corners bound (long; lateral) | to the nearest end vertex (long; lateral) |
|---|---|---|---|---|
| 2.89 mm | (40.1, 1065.3, 213.0) | triangle centre (16.3 mm) | 0; 0 | 27.3; 20.6 mm |
| 2.33 mm | (41.6, 1064.7, 213.1) | triangle centre (10.5 mm) | 0; 0 | 26.3; 19.4 mm |
| 1.57 mm | (38.8, 1068.8, 212.0) | triangle centre (13.6 mm) | 0; 0 | 31.1; 24.2 mm |
| 1.17 mm | (38.6, 1070.1, 211.6) | vertex | 0; 0 | 32.4; 25.4 mm |

- Not at an attachment: nothing is bound there and both bodies' ends are 15–30 mm away.
- A plain face-to-face overlap: the long head's facet faces +z (outward normal (0.09, 0.33, 0.94)), the lateral head's
  faces −z ((0.23, 0.18, −0.96)); the slab between them is 3 mm thick. The lateral head's own vertex at (40.6, 1068.3,
  210.7) is 1.21 mm inside the long head.
- The deepest points are the centres of the long head's large atlas triangles: its surface has a median longest edge of
  9.6 mm, 10 % over 27.5 mm, up to 66 mm (the lateral head's: 7.0, 16.9, 59.1 mm) (*measured* on `tissue.json`).

### 1.2 Why the relaxation leaves it

The relaxation (`arm_builder::tissue_overlap::relax`, issue I46) removes the atlas's overlap over a number of
balances (stages), tolerating at each a falling share of the overlap at the start, with the contact pressures updated
after each balance until no contact point lies deeper than 0.40 mm (`RELAX_TOLERANCE`), at most ten updates, and
stopping early after two updates that bring the deepest point no nearer (`STALLED_UPDATES`). Traced
(`KENOMA_RELAX_TRACE=1`, *measured*):
- Over the committed nine stages the deepest point is the long head in the lateral head in most updates, and in the
  last stages it goes **deeper with each update**: 0.62 → 1.63 → 2.32 mm in one stage, then 2.62, 2.77 and 2.89 mm.
  The updates stop as stalled, and the stage ends there.
- **The builder wrote the shapes without checking them.** The report printed the contacts' 2.891 mm, and the module's
  description promised "until no contact point is deeper than 0.40 mm". Nothing failed.
- **Finer stages converge.** The same relaxation over 12 stages ends at 0.31 mm, over 18 at 0.31 mm (the deepest is
  then brachialis in pronator teres; the long head in the lateral head ends near nought). So it is the continuation's
  step: over nine stages each stage drops 0.32 mm of the pair's tolerated 2.9 mm, and the pressure updates cannot follow
  it where the two heads' faces meet; with a third more stages they can.
- **Why the depth grows with the pressure (not settled).** The geometry is an ordinary opposed-face overlap, nothing is
  bound, and the pushes point the right ways (1.1). What drives the long head deeper as the multipliers rise was not
  traced to a single cause; the long head's coarse facets (the contact samples a 16 mm triangle at its corners and its
  centre only) are the likeliest suspect **(judgement)**, and P17 had seen the same pair's pressures swing between 1.1
  and 2.9 mm. Round 20 changed the long head's footprint twice after P17 chose nine stages.

### 1.3 The fix

- **Checked.** `relax` now checks the balance's end against `RELAX_TOLERANCE` (both in bone and between bodies, as the
  contacts measure it). Where it is not met, the stages are made finer by a third (`refined_stages`: 9, 12, 16, 21, 28)
  and the relaxation is begun again from the atlas shapes; past 28 stages the build fails (`MOST_STAGES`). The tried
  attempts are written into `tissue-report.md`. The earlier model of the variant `medial-114` (`relax_6_stages`) is
  rebuilt as it was, without refining.
- **Built** (`12c1c6b1`): nine stages leave 0.22 mm in bone and 2.89 mm between bodies; twelve leave 0.21 and 0.31 mm.
  `tissue.json` and the staged forearm bodies (`tissue-forearm.json`, pushed out of the new committed shapes) are
  rebuilt by the builder; `arm_builder --check` passes. The long head moved 3.39 mm on average (8.13 mm at most), the
  lateral head 1.13 mm (3.21 mm at most; it moved 9.61 mm at most over nine stages), volumes kept to 1e-10.
- **Measured as built** (`measure_overlap_in_the_atlas_pose`, the curl's measure, 8 mm cubes; outside the attachment
  zones):

  | Pair | Before | After |
  |---|---|---|
  | triceps long in lateral; lateral in long | **2.89; 1.21 mm** | **0.04; 0.00 mm** |
  | brachialis in pronator teres | 0.83 mm | **1.14 mm** |
  | biceps long in brachialis | 0.14 mm | 0.25 mm |
  | every other pair | ≤ 0.08 mm | ≤ 0.06 mm |

  After the six settling balances at rest (`TISSUE_SETTLE=1`): every pair ≤ 0.27 mm (brachioradialis in ECRL), the
  triceps pair and brachialis in pronator teres under 0.03 mm (*measured*).
- **Brachialis in pronator teres, 1.14 mm as built, honestly reported.** The deepest points are again centres of long
  atlas triangles (19–21 mm) of brachialis, at pronator teres's origin (its cubes there 3–4 of 8 corners bound, 1.7–2.4
  mm from its end vertices). The relaxation's contacts read the same place 0.31 mm deep: a contact point at a triangle's
  centre is the material point carried by its cube, while the drawn triangle's centre is the mean of its corners, each
  carried by its own cube, and over a 20 mm triangle they part. The first balances of a run remove it (under 0.03 mm
  after settling). **(judgement)** It is the coarse atlas triangles' effect, not an interpenetration of the bodies as
  the solver holds them; a surface remeshed to the cube size would remove the difference between the two measures.
- **A geometric push tried and dropped.** Before the refinement, a separation on the surfaces themselves (each body's
  points inside another moved out half way, the volume given back) was tried: it removed the 2.89 mm, but moved 8
  vertices of the long head's coarse triangles 0.6–5.6 mm in scattered directions and turned 17 of its triangles over
  by 30–175°, folding the surface. Not committed.

## 2. Body cubes beyond the passive curve's measured range (step 2)

`biomech_arm::passive_range::body_beyond_measured` (with `BodyBeyondMeasured::flag`): for one body in its present shape,
every Gauss point of its muscle is given its normalised fibre length (`BellyFibre::norm_length` of the isochoric
stretch); the points beyond l 1.344 (`persad2021`'s last measured configuration, `measured_to`) are counted by tissue
volume, and the passive fibre force they carry is `Σ w′ V / L_b` (the nominal passive fibre stress times the reference
volume, over the belly's length: the pull of a uniformly stretched belly; *derived*). The curve is not changed. A plain
test checks the count's limits (everything beyond at l 0, nothing at ∞), that it covers the muscle's volume (within
5 %), and that unstretched every point is at the line muscle's reference length.

Printed by the curl at its end (one row per body and a `PASSIVE CURVE EXTRAPOLATED` line for each body with points
beyond) and by `measure_how_a_body_turns_the_elbow` for each case.

The count also gives the active fibre force at the body's activation, so that a body's pull can be split into its
fibres' active and passive parts and the rest (ground substance, tendon cubes, contacts). Results: the relaxed lateral
triceps alone (3.3) and every body at the curl's end (5).

## 3. The 5 mm convergence check (step 3)

### 3.1 The three heads of triceps against `murray2002`

`the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do` (half active, the forearm in the atlas pose, the heads
together; round 21's test) on this round's shapes, at the curl's 8 mm cubes and on 5 mm (`TISSUE_SPACING=0.005`),
one law per aggregate (*measured*):

| Elbow | 8 mm: whole triceps' lever | 5 mm | change | long, lateral, medial head (8 mm) | (5 mm) | iterations 8 mm; 5 mm |
|---|---|---|---|---|---|---|
| 30° | **−23.5 mm** | **−22.2 mm** | +1.3 | −25.6, −24.6, −19.2 | −23.2, −23.7, −18.3 | 1,794; 1,221 |
| 44° | −22.7 | −21.0 | +1.7 | −24.4, −24.2, −18.1 | −22.1, −22.5, −16.9 | 1,584; 1,284 |
| 60° | −20.7 | −18.9 | +1.8 | −22.4, −22.2, −15.8 | −20.6, −20.0, −14.6 | 1,383; 1,260 |
| 75° | −18.3 | −16.7 | +1.6 | −20.2, −20.1, −12.6 | −19.4, −17.2, −12.2 | 1,665; 1,578 |
| 90° | −15.5 | −14.5 | +1.0 | −18.2, −17.8, −8.3 | −18.3, −14.7, −9.9 | 1,458; 2,100 |
| 120° | −11.5 | −10.8 | +0.7 | −15.4, −14.0, −5.0 | −17.5, −11.2, −5.1 | 7,470; 3,318 |

- **The test passes on both:** peak 23.5 mm (8 mm) and **22.2 mm (5 mm)** at 30°, against the ten arms' 23 ± 3 mm (18–28)
  at 31–62°. On 8 mm the new shapes give round 21's numbers within 0.8 mm (23.5, 22.6, 20.8, 18.6, 16.5, 12.3 there).
- **Not converged at 5 mm.** The lever falls by 0.7–1.8 mm (3–9 %) from 8 to 5 mm at every angle. With two sizes the
  limit is not known; if the error went as the cube's edge it would be about 20.0 mm at 30°, as its square about 21.4
  mm (*derived*, an assumption either way), both inside 18–28 mm. **(judgement)** The pass does not rest on the cubes
  over this range, but the lever should not be quoted as converged; a third size (4 mm, about three hours at this load)
  would give the order.
- Contact: into bone 0.05–0.24 mm, between the heads 0.10–0.35 mm, on both. Wall time 960 s (8 mm) and 4,783 s (5 mm)
  at 45 W, load 12–19.

**On elbow round E4's model** (the triceps lines wrapping an olecranon cylinder on the ulna; the test now also held
to Fig. 5's ten curves at each angle), merged here with this round's shapes (`68df4279`), 8 mm cubes (*measured*,
838 s): **passes**, every angle reached: 23.5, 22.6, 20.6, 18.1, 15.5 and 11.2 mm at 30–120° (lines 24.6 → 16.2 mm),
inside Fig. 5's arms at every angle (15.0–20.5 mm at 90°, 10.7–19.0 at 120°); 1,494–1,725 iterations an angle, 8,811
at 120°. E4 had found the test stopping on its solver after 90° (relaxing the bodies left 2.89 N after 400
iterations) on the base's shapes, which still had the long head 2.89 mm inside the lateral head. **(judgement)** On
the shapes free of that overlap the relaxation settles; the two runs differ in nothing else that the bodies read but
two rule strings, and a single run cannot exclude P20's run-to-run branch.

### 3.2 The spindles: discretisation against the cut layer's hold

`tissue_belly.rs` `measure_the_spindle_with_its_outer_nodes_tied`, `SPINDLE_SPACINGS=7.5,5`, both laws, re-run on this
base (unchanged code since S1; *measured*, body ÷ its one-dimensional muscle, fully active at 0.85 of optimal length,
held at the corners of its end cubes, each cube's energy over its tissue):

| Cubes | Free outer nodes | Tied, one law per aggregate | Tied, one law per cube |
|---|---|---|---|
| 7.5 mm | 0.794 | 0.850 | 0.932 |
| 5 mm | 0.909 | 0.933 | 0.943 |
| (S1: 3.75, 3 mm) | 0.930, 0.931 | 0.957, 0.948 | 0.968, 0.956 |

Split *(derived from the table)*:
- **Discretisation** (the free nodes' shortfall beyond the finest cubes' ~0.93): 0.14 on 7.5 mm, 0.02 on 5 mm.
- **The ties' gain**, with one law per aggregate: +0.056 on 7.5 mm, +0.024 on 5 mm.
- **The per-cube law's extra hold of the cut layer** (S1's fault): +0.082 on 7.5 mm, **+0.010 on 5 mm**.
- So on 7.5–8 mm cubes most of the shortfall is discretisation, which the per-cube law's over-constraint had hidden; on
  5 mm cubes the two laws agree within 0.01 and the body pulls 0.93 of its line. **(judgement)** The loss on the arm's
  8 mm cubes is the cubes', and 5 mm recovers most of it: the case for finer cubes (or a stabilised cut layer, R34a
  ranks 4–5) is a cost question, as S1 put it, not a missing law.

### 3.3 The relaxed lateral head of triceps

`measure_how_a_body_turns_the_elbow`, `TISSUE_MUSCLES=triceps_lateral`, alone, at rest (activation 0.02) turned to
110° (the curl's end), on 8 and 5 mm cubes, both laws; the fibres' share of the pull from step 2's count (*measured*;
the split *derived*):

| Cubes, law | Insertion pull | Fibres: active (0.02) | Fibres: passive | of it on the extrapolated curve | Rest (ground substance, tendon cubes) | Volume beyond l 1.344; longest l |
|---|---|---|---|---|---|---|
| 8 mm, aggregate | 25.0 N | 12.9 N | 5.0 N | 2.2 N | 7.1 N | 2.3 %; 1.73 |
| 8 mm, cube | 30.0 N | 13.3 N | 7.5 N | 4.7 N | 9.2 N | 3.7 %; 1.82 |
| 5 mm, aggregate | 25.0 N | 13.0 N | 4.4 N | 1.3 N | 7.6 N | 1.5 %; 1.70 |
| 5 mm, cube | 26.1 N | 13.2 N | 5.0 N | 2.1 N | 7.9 N | 2.2 %; 1.76 |

- **Alone, the body converges:** 25.0 N on 8 and 5 mm per aggregate; the per-cube law's extra 5 N on 8 mm is gone on 5 mm
  (26.1 N). The extrapolated part falls with the cubes (2.2 → 1.3 N; 4.7 → 2.1 N per cube): the longest fibres are partly
  the coarse cubes'.
- **The fibres' passive force is small.** 4–8 N of the 25–30 N; the extrapolated curve carries 1–5 N. Round 21 judged
  the remainder of the curl's mismatch to be "the body's spread of fibre stretch on the extrapolated curve": alone, at
  the curl's end angle, that is not where most of the pull is. Half is the resting activation (0.02, the test's floor;
  the line has it too), and 7–9 N is the ground substance and the tendon cubes, which a line muscle does not have.
- The curl's relaxed lateral head pulled 85.7 N at the end in S1's recording (its line 8.8 N), three times this body
  alone at the same angle; section 5 splits it the same way in the curl.


## 4. The forearm's rotation held by the muscles (step 4)

### 4.1 What is built

- `biomech_arm::tissue_elbow::Forearm` (`Held`, `Balanced`) and `ElbowSettings::forearm`, beside round 16's `Wrist`.
  With `Balanced` the controller's line model frees `forearm_pronation` (`controller_held(wrist, forearm)`) and holds it
  still at the reference with the muscles, as it holds the balanced wrist: least Σa² must then balance the forearm's
  rotation as well as the elbow's moment. The model-error correction changes the wanted joint forces at the elbow alone
  (`LineMuscles::corrected_target`), as with the wrist. `TISSUE_PATH=forearm=held|balanced` in the curl tests.
- **Test** `the_balanced_forearm_is_held_still_by_the_muscles_that_turn_it` (`tissue_lift.rs`): the balanced
  controller has five coordinates, holds the forearm's rotation within its muscles' strength at 20° and 110° with 2 kg
  (shortfall under 1e-6 N·m), and prints the flexors' wanted activations (*measured*, the controller):

  | 2 kg held still | BL | BS | BA | BR | PT | supinator | BA/BL | BR/BL |
  |---|---|---|---|---|---|---|---|---|
  | 20°, forearm held | 0.084 | 0.087 | 0.190 | 0.027 | 0.040 | 0.010 | 2.26 | 0.32 |
  | 20°, balanced | 0.087 | 0.082 | 0.198 | 0.019 | 0.022 | 0.103 | 2.27 | 0.22 |
  | 110°, forearm held | 0.098 | 0.063 | 0.153 | 0.109 | 0.030 | 0.010 | **1.56** | **1.12** |
  | 110°, balanced | 0.128 | 0.077 | 0.161 | 0.073 | 0.019 | 0.044 | **1.26** | **0.57** |

  At 110° the held controller gives LS1's 1.56 and 1.12 exactly; balanced gives 1.26 and 0.57 (LS1's line controller
  at the curl's end posture: 1.29 and 0.62). Supinator takes up the forearm's balance (0.010 → 0.044–0.103).
- **Not done: the tissue skeleton still holds the forearm's rotation.** `TissueElbow` integrates one coordinate (its
  `q`, `qd`, the model-error estimate, the step control, the elbow sample and the recording's frames are the elbow's).
  Freeing `forearm_pronation` there makes it a two-coordinate skeleton, and the bodies' bindings on the radius would
  then turn with it (biceps' tendon on the tuberosity, pronator teres, brachioradialis). That is a larger change than
  this round could test, so the tissue skeleton holds the rotation as it holds the wrist ("the skeleton the tissue
  moves holds the wrist in both", round 16). **(judgement)** The controller-side change is what LS1 found decides the
  shares; whether the bodies' own forearm moments, which the held skeleton absorbs, match their lines' is unmeasured
  here. Proposed for a later round: the curl's tissue skeleton with the forearm free, or at least the held reaction
  about `forearm_pronation` printed through the curl (`Multibody::generalized_force` of the bodies' link forces in a
  two-coordinate arm).

### 4.2 LS1's four tests re-run

`flexor_sharing.rs` (*measured*): the same as LS1, **all four fail**, by construction: they run the line model's own
controller in `naito1998`'s and `grinspan2023`'s tasks with the forearm already balanced there (LS1 section 1.1); the
curl's controller does not enter them.

| Test | Model | Measured window | Verdict |
|---|---|---|---|
| T1 supine 7.2 N·m | BA/BL 1.34, BR/BL 0.48 | 0.30–1.20; 0.04–0.58 | **FAIL** (BA/BL) |
| T1 supine 4.8 N·m | BA/BL 1.29, BR/BL 0.42 | 0.36–1.80; 0–0.89 | inside |
| T1 prone (sign test) | BA/BL 19.8 and 30.6; BR/BL 1.00 and 1.00 | above 1 | **FAIL** (BR/BL) |
| T2 activations within mean ± SD | as LS1 | Fig. 4 | **FAIL** |
| T3 `grinspan2023` profile | linear (x/30) | elastography | **FAIL** |

Σa² stays the criterion. The change this round makes is the one LS1 found measured anatomy supports (nothing holds the
forearm in a hand-held curl); the curl's ratios with it are in section 5.


## 5. The default curl (step 5)

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near`, `TISSUE_VERBOSE=1`,
8 threads, 45 W, load 13–36. Two runs with the forearm balanced in the controller:

- **A** on the base merged with H2q, R44a and R45a (`729c3ac3`; `TISSUE_PATH=near,forearm=balanced`). Met; made
  `Forearm::Balanced` the default and was committed as the recording (`9b5bbf75`), then superseded.
- **B** after own-mesh stage 4b merged (`f0bd13df`: the committed model's elbow attachments on R44a's measured sites;
  `tissue.json` and `tissue-forearm.json` rebuilt by the builder). Met; committed (`9f42dcc9`), then superseded.
- **C** after elbow round E2 merged (`c855aafd`: ECRB's line origin on Bernholt's proximal point, `arm.json` and
  `tissue-forearm.json` changed; also J21, GPU1). Met; committed (`13c6e8d9`), then superseded.
- **D (recorded)** after elbow round E4 merged (`68df4279`: the triceps lines wrap an olecranon cylinder on the ulna;
  `arm.json` changed, `tissue.json` in two rule strings; also J22–J24), then `92157c78` (PR #26, documents only).

| | S1 (forearm held) | A (balanced, before stage 4b) | B (balanced, stage 4b) | C (balanced, E2) | **D (balanced, E4; recorded)** |
|---|---|---|---|---|---|
| claim | MET, 0.18° off, peak 110.2° | MET, 0.14°, peak 110.4° | MET, 0.12°, peak 110.3° | MET, 0.13°, peak 110.3° | **MET, 0.08° off**, peak 110.3° |
| stray: lead-in; from the move's start | 1.60°; 1.76° | 1.50°; 1.37° | 1.38°; 1.17° | 1.39°; 1.30° | 1.38°; **1.48°** |
| into bone; between kept pairs; surfaces' overlap (limit 1 mm) | 0.50; 0.95; 0.50 mm (triceps long in lateral) | 0.40; 0.71; 0.38 mm (triceps lateral in ECRL) | 0.40; 0.40; 0.38 mm (brachioradialis in brachialis) | 0.40; 0.76; 0.37 mm (triceps lateral in ECRL) | **0.39; 0.40; 0.39 mm** (brachialis in the humerus at 0.75 s; triceps lateral in ECRL at 0.65 s) |
| iterations; searches | 18,302; 1,254 | 18,218; 939 | 16,467; 956 | 18,686; 1,081 | **19,602; 1,055** |
| assemblies; factorisations | 19,556; 42,081 | 19,157; 39,756 | 17,423; 35,898 | 19,767; 39,646 | 20,657; 42,782 |
| line-search trials (as printed) | 43,470 | 70,618 | 55,010 | 63,043 | 63,251 |
| steps' wall time (45 W, other loads) | 6,722 s | 7,645 s | 8,053 s | 8,326 s | 7,666 s (22.5 s a step) |
| model-error estimate at 1.70 s | −18.7 N·m | −14.4 N·m | −13.8 N·m | −15.3 N·m | **−15.3 N·m** |
| end activation: BL, BS, BA, BR, ECRL, PT | 0.353, 0.216, 0.569, 0.399, 0.182, – | 0.373, 0.219, 0.501, 0.247, 0.116, 0.048 | 0.349, 0.216, 0.457, 0.267, 0.140, 0.078 | 0.373, 0.231, 0.488, 0.283, 0.139, 0.082 | 0.373, 0.231, 0.489, 0.284, 0.139, 0.082 |
| end ratios BA/BL; BR/BL (*derived*) | 1.61; 1.13 | 1.34; 0.66 | 1.31; 0.77 | 1.31; 0.76 | **1.31; 0.76** |
| end pull: brachialis; relaxed lateral triceps (its line) | 171.5; 85.7 N (8.8) | 174.7; 46.9 N (8.8) | 152.5; 20.6 N (10.0) | 164.8; 42.7 N (10.0) | 152.7; **42.5 N** (9.5) |
| relaxed long; medial triceps (lines) | 8.9 (5.7); 11.0 (4.4) N | 10.0 (5.7); 7.8 (4.4) N | 9.0 (5.6); 7.6 (4.4) N | 9.8 (5.7); 7.6 (4.4) N | 9.8 (5.7); 7.6 (6.1) N |
| work: tissue on the skeleton; line muscles; skeleton gained (unaccounted) | 10.238; 0.897; 10.428 J (+0.0001) | 10.355; 0.778; 10.424 J (+0.0001) | 10.485; 0.638; 10.421 J (+0.0001) | 10.399; 0.723; 10.423 J (+0.0001) | 10.385; 0.732; 10.416 J (+0.0001) |

- **The claim holds with every check in all four runs**, further inside the contact limit than S1's. The triceps pair
  that limited round 21's and S1's curls (long in lateral, 0.95–1.00 mm) is no longer near the limit.
  `models/arm/recordings/elbow-curl.kenrun` is D (35 frames).
- **The forearm balanced:** brachioradialis falls from 0.399 to 0.25–0.27 and the long head of biceps changes little;
  the supinator line muscle beside the bodies takes up the rotation (in A: activation 0.096, 20.4 N, −0.16 N·m about
  the forearm at the end). The ratios (1.31–1.34 and 0.66–0.77 over the four runs) are the line controller's (1.26 and 0.57 at 110° still,
  section 4.1; LS1's 1.29 and 0.62); the bodies carry the controller's ratios, as before. Neither is a measured test:
  the like-for-like tests are LS1's (section 4.2).
- **Cost by counts (D against S1):** iterations +7 %, factorisations +2 %, assemblies +6 %; over A–D 16,467–19,602
  iterations, inside P20's spread of about a fifth. The controller's estimate of the bodies' shortfall is smaller (−13.8
  to −15.3 against −18.7 N·m).
- **The relaxed lateral triceps** pulls 42.5 N at the end in D (its line 9.5 N on E4's path); 42.7 N in C, 20.6 N in B,
  46.9 N in A, 85.7 N in S1. Split by step 2's count in D (*derived*): active fibres 6.3 N (activation 0.010), passive
  fibres 7.0 N (3.8 N on the extrapolated curve, 3.3 % of its volume beyond l 1.344, longest 1.78); the rest, about
  29 N, is its ground substance, tendon cubes and the contacts and interfaces around it. Alone at the same angle it
  pulls 25.0 N on 8 and 5 mm cubes at activation 0.02 (3.3). **(judgement)** B's 20.6 N is not stage 4b's doing: C,
  which differs from B only in ECRB's line origin, is back at 42.7 N. A curl is deterministic on one model (section 6:
  two runs identical), so this is the path's sensitivity to a small change of the model (P20's branching), not noise. The mismatch with the line is 2–5 times over these runs, and it is mostly the body's
  non-fibre stiffness in the arm, which the line does not model.
- **Bodies beyond the passive curve's measured range at the end of D** (*measured*, step 2's flags; force *derived*):

  | Body | Activation | Pull | Fibres: active, passive, passive extrapolated | Volume beyond l 1.344 | Longest l |
  |---|---|---|---|---|---|
  | biceps long | 0.373 | 72.8 N | 69.8, 1.3, 1.0 N | 2.3 % | 1.75 |
  | biceps short | 0.231 | 16.2 N | 26.2, 0.2, 0.1 N | 0.1 % | 1.77 |
  | brachialis | 0.489 | 152.7 N | 258.1, 8.1, 7.7 N | 1.5 % | 1.84 |
  | brachioradialis | 0.284 | 43.7 N | 43.1, 8.7, 8.6 N | 11.6 % | 1.77 |
  | **pronator teres** | 0.082 | 19.0 N | 13.0, 22.5, **21.4 N** | **22.4 %** | 1.88 |
  | ECRL | 0.139 | 26.0 N | 18.6, 4.6, 4.3 N | 12.3 % | 1.69 |
  | triceps long | 0.010 | 9.8 N | 5.2, 1.1, 0.1 N | 0.1 % | 1.63 |
  | triceps lateral | 0.010 | 42.5 N | 6.3, 7.0, 3.8 N | 3.3 % | 1.78 |
  | triceps medial | 0.010 | 7.6 N | 3.1, 2.5, 1.1 N | 1.6 % | 1.65 |

  Every body has some volume beyond the measured range at the curl's end; in all but the long head of triceps most of
  its passive fibre force is on the extrapolated curve. Pronator teres (a quarter of its volume), brachioradialis and
  ECRL (a ninth each) stand out. The flagged forces are a belly mean, not the pull at one section (pronator teres's
  22.5 N exceeds its 19.0 N pull: fibres stretched at one end and slack at the other); they say where the extrapolation enters, not
  how much of a pull it makes **(judgement)**.
- **Not re-run:** T-B1 (waits for ST2/ST3); the nerves' and `mihata2025`'s ignored measurements (the workspace's
  recording tests read the new file, section 8). Stage 4b's item 3 (the binding reach and origin patches re-fitted
  where the line attachments moved: ECRB, ED, EDM, ECU and anconeus origins, pronator teres's origin, the triceps and
  biceps insertions) is not done here; the bodies' own attachments are still those of `tissue-spec.toml`.

## 6. ECRB's curl (step 6)

Step 1 cleared the triceps' contact (the default curls' kept pairs 0.40–0.76 mm), so ECRB's staged curl was run:
`TISSUE_FOREARM=extensor_carpi_radialis_brevis`, `TISSUE_PATH=near`, the default otherwise (the forearm balanced, one
law per aggregate, this round's shapes), recorded to scratch. Runs started on earlier bases were stopped when the base
moved under them (at 1.03 s on the stage-4b-less base, at 0.66 s on stage 4b's, at 0.73 s on E2's; diagnostics only).
**E** and its confirming run **F** are on E4's base, the same as recording D (`68df4279`/`92157c78`; E2's ECRB line
origin at `bernholt2020`'s proximal point, the body's caps 78.3 and 97.4 mm²). *Measured*, 45 W under heavy contention:

| | Round 21 (ECRB, published curve) | **E** | **F (confirming)** | D (default, same base) |
|---|---|---|---|---|
| claim | MET, 0.26°; contact FAILED | **MET, 0.12° off**, peak 110.3° | **MET, 0.12° off**, peak 110.3° | MET, 0.08° |
| stray: lead-in; from the move's start | 1.58°; 2.05° | 1.42°; 1.23° | 1.42°; 1.23° | 1.38°; 1.48° |
| into bone; between kept pairs; surfaces' overlap (limit 1 mm) | 1.13; 1.92; – mm | **0.40; 0.69; 0.72 mm** (brachialis in the humerus at 0.29 s; ECRL in ECRB at 1.20 s) | **0.40; 0.69; 0.72 mm** (the same points and times) | 0.39; 0.40; 0.39 mm |
| iterations; searches | 28,774; 1,688 | **18,905; 1,116** | **18,905; 1,116** | 19,602; 1,055 |
| assemblies; factorisations | 30,462; 61,423 | 20,021; 42,033 | 20,021; 42,033 | 20,657; 42,782 |
| line-search trials (as printed) | 62,415 | 61,461 | 61,461 | 63,251 |
| steps' wall time (contended) | 16,062 s | 12,466 s (36.7 s a step) | 10,790 s (31.7 s a step) | 7,666 s |
| model-error estimate at 1.70 s | −22.0 N·m | −15.4 N·m | −15.4 N·m | −15.3 N·m |
| ECRB at the end: activation, body pull (its line) | 0.101, 16.8 N (17.9) | 0.035, 6.0 N (5.9) | 0.035, 6.0 N (5.9) | – (line 0.016) |
| relaxed lateral triceps at the end (its line) | 79.5 N (8.8) | 41.2 N (9.5) | 41.2 N (9.5) | 42.5 N (9.5) |
| work: tissue; line muscles; skeleton gained (unaccounted) | – | 10.428; 0.673; 10.402 J (+0.0000) | 10.428; 0.673; 10.402 J (+0.0000) | 10.385; 0.732; 10.416 J |

- **E meets every check:** the motion, the stray, and contact within 1 mm everywhere. The deepest overlap is ECRL in ECRB,
  0.72 mm at 1.20 s (round 21: 0.76 mm with the triceps failing at 1.92 mm). The triceps pair that failed round 21's
  ECRB curl is no longer near the limit.
- **Cost:** 18,905 iterations, 0.96 times the default's on the same base (round 21: 1.59 times); factorisations 0.98
  times. The staged body no longer makes the curl dearer by counts.
- ECRB works lightly with the forearm balanced (0.035 at the end; its line 0.016) and pulls as its line does (6.0 against
  5.9 N).
- **Volumes, as the lead's rule for a staged body going default asks** (T21 decision 4): ECRB's body keeps its measured
  share by construction (18.35 cm³ of its surface's 19.77 cm³, the cut belly of the line muscle's 18.96 cm³ at the size
  factor 0.9587; the push out of ECRL keeps its volume); ECRL keeps its committed shape and volume (32.91 cm³ at its size
  factor, unchanged by the push). The shared surface is ECRL's where they met.
- **F repeats E exactly:** every count (iterations, searches, assemblies, factorisations, line-search trials), every
  check and every end value is the same; only the wall time differs (load). The curl is deterministic on one model and
  one binary, so a confirming run confirms the code path, not a second sample.
- **Not made the default.** ECRB meets every check in both runs, but the bodies a run builds come from
  `TissueDefinition::atlas()` (`tissue.json`); a staged body is added only by a run that names it (`TISSUE_FOREARM`,
  `with_staged`). Making ECRB default means either committing it into `tissue.json` (the builder's relaxation then
  includes it and every committed shape is rebuilt) or adding it in `atlas()`, and in either case 32 readers of the
  default tissue change with it: the curl and its recording, the desktop replay, the nerves' embedding, the bone
  surfaces, the tissue stress files, and five laboratories (`biomech_labs`, which the book quotes). That is a slice of
  its own with its own recording and laboratory pass; it was not started at the end of this round. **ECRB stays staged,
  ready**: its curl meets every check, its elbow test passed in round 21 (`ettema1998`), and its volume and ECRL's are
  kept.

## 7. The vein sweep's 90→120° failure (step 7)

Read from NV4's log (`/tmp/nv4/sweep.log`), not re-run (8.5 h; NV4 ran it on the model before S1 and before this
round's triceps shapes):
- **The turn fails at the newton cap.** The tissue stopped at 400 iterations with 6.0 N unbalanced at (105.9, 1054.8,
  206.3) mm: the front of the elbow at the joint's level, lateral of the biceps tendon, in the group of all ten bodies.
  The halvings `VEIN_HALVINGS=6` allows did not happen: the run prints none, and the error is the one search's
  `NotConverged`.
- **The exact steps fail almost always.** Up to 60°: 6,124 iterations, 5,421 exact Newton steps failed and replaced by
  positive (clipped-stiffness) steps (89 %); 60° → 90°: 10,824 iterations, 9,856 failed (91 %). The positive steps
  converge only about linearly, so a part that needs many of them meets the cap.
- **(judgement)** The tissue at the front of the flexing elbow is compressed and folded (brachialis, biceps' tendon,
  brachioradialis and ECRL pressed together against the bones), where the exact stiffness is indefinite and the solver
  falls back to its positive part. The failure is the solver's path at large flexion, as NV3's at 110° was, not the vein
  room (whose rooms stayed non-negative). Worth trying, in order of cost: the sweep on S1's per-aggregate law and this
  round's shapes as they now are (the settled overlap is smaller); why a part that fails at the cap was not halved
  (not traced here); a cap above 400 for the large-flexion parts. Not
  run here.

## 8. Checks

On the branch merged with `feature/accurate-arm-baseline` at `845536a7` (H2w, J26–J28, ST5, ST6, GPU2; the tissue
code changed only on the CUDA path, off by default; `arm.json` unchanged and `tissue.json` in notes only, so recording D
and ECRB's runs stand), measure profile, `-j 2`, 4 test threads:
- **Workspace** (`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast`): **1,570
  passed, 57 failed, 150 ignored**, then the remesh laboratory re-pinned (below): 1,571 / 56 / 150 expected (the
  laboratory's test re-run alone: passes). The base (J28, by its ledger): 1,566 / 55 / 149.
  - **This round's, named:** two new tests pass (`a_bodys_muscle_beyond_the_measured_passive_range_is_counted`,
    `the_balanced_forearm_is_held_still_by_the_muscles_that_turn_it`), one new measurement is ignored
    (`measure_where_one_body_lies_inside_another_as_built`). `biomech_labs` `interfaces_remesh`
    `the_laboratory_reproduces_the_chapter` failed: the laboratory rebuilds the long head of biceps as `tissue.json`
    has it, and the relaxation's twelve stages moved it (area 16,860 → 17,050 mm²); its model-own values are re-pinned
    with a comment, the worked example's "within 5 %" becomes 6 % (2,328 triangles against an ideal 2,461), and the
    chapter (`interfaces/remeshing.md`) quotes the new values.
  - `tissue_muscles` `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` failed on the base for
    S1's settling creep; it now fails first on the half-active long head's pull, 0.848 of its line against the bar
    0.85 (S1: 0.857): the long head's relaxed shape (this round) or its new line (E4) moved it; not separated. A model
    check, reported, not loosened.
  - The other failures are the base's kinds (strength, wrist, hand, carpus, real elbow and seating, nerves' wrist
    tests, LS1's four, S1's two spindles, ST4's fat pads, ST's probe, the headless render). The count differs from the
    base's by one failure and two passes not traced by name (the base's list is not printed by name).
- **Ignored measurements run:** the three heads on 8 mm (twice: before E4 and on E4's model) and 5 mm (pass); the
  spindles both ways; the relaxed lateral triceps on 8 and 5 mm both ways; the overlap measurements; four default curls
  (all met) and ECRB's (met, twice).
- **Clippy** (`biomech_arm`, `arm_builder`, `biomech_labs`, all targets, `-D warnings`): clean. **rustfmt** on every
  file this round changed: clean.
- **`arm_builder --check`, `--volume --check`, `arm_volume --check`:** pass, after every merge (the generated files of
  each conflict rebuilt by the builders, never edited).
- **`python3 tools/book/sources.py check`:** 2,642 sources ok. **`./book/build.sh`:** built. **labcheck:** 113 laboratories, 0 failed.
- Proofs not touched. **Disk:** this worktree's `target/` 4 GB (measure only); the shared disk went from 76 to 25 GB
  free and back to 200 GB with the other lanes.

## 9. For the lead

1. **The tissue skeleton with the forearm free.** The controller now balances the forearm's rotation, but the skeleton
   the tissue moves holds it, so whatever rotation moment the bodies put on the radius beyond their lines' is carried
   by a support. Freeing it means a two-coordinate `TissueElbow` (integrator, model-error estimate, step control,
   recording) and bodies that twist with the radius. Schedule it as its own round, or first print the held reaction
   about `forearm_pronation` through the curl (`Multibody::generalized_force` of the bodies' link forces) to see whether
   it matters?
2. **The whole triceps' lever is not converged at 5 mm** (23.5 → 22.2 mm at 30°; both pass `murray2002`). A third size
   (4 mm, about three hours) would give the order of convergence. Worth it before the lever is quoted?
3. **Coarse atlas triangles.** Both the triceps fault and the brachialis-in-pronator-teres reading (1.14 mm as built by
   the exact measure, 0.31 mm by the contacts) sit on atlas triangles 10–20 mm long, longer than the 8 mm cubes, which
   the contacts sample at their corners and centres only. Remeshing the default bodies' surfaces to about the cube
   size would remove the difference between the two measures and the likely cause of the stalled pressure updates. A
   builder change that rebuilds every body: should a tissue round take it?
4. **The volume path's coronoid tip** (section 0) jumped 6 mm with a rebuild and moved brachialis's footprint with it.
   The landmark should come from the bone's shape, not the furthest-forward vertex. For the volume's owner.
5. **The relaxed lateral triceps' end pull** varied 20.6–46.9 N over four curls whose models differ only in line muscles beside the bodies (the curl itself is deterministic: section 6). A path that sensitive makes single end values of relaxed bodies weak evidence; should the next tissue round print them over a few perturbed runs?
7. **ECRB as default** (section 6): it meets every check; making it default is a slice of its own (32 readers of the default tissue, the recording, five laboratories). Schedule it?
6. **Stage 4b's item 3** (the bodies' binding reach and origin patches re-fitted where the line attachments moved) was
   not done in this round; the recording is on stage 4b's line attachments with the bodies' own attachments as before.

## Sources

Registry ids used: `persad2021`, `murray2002`, `naito1998`, `grinspan2023`, `ettema1998`, `cage1995`,
`kamineni2015-brachialis`, `cucchi2022`, `salihov2022`. New sources: none.
