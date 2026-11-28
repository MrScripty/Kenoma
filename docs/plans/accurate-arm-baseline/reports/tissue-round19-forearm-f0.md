# Tissue round 19: forearm stage F0 (thin bodies, tendon lines, per-pair laws, the forearm share rule) and a first forearm body

Lane T, 2026-11-27. Base `feature/accurate-arm-baseline` at `4324a7fa` (tissue round 18 merged). Brief: R22b's stage F0 before any forearm body: (1) a way to resolve muscles thinner than one cube, tested against a closed form and shown to converge; (2) a body whose tendon runs on as a line through the retinacula, its force balanced exactly; (3) each pair of neighbouring bodies with its own interface law from R22b's 85-pair table, the nine bodies unchanged; (4) the forearm share rule in the line model (helper); (5) then one superficial flexor or ECRB as a body, with a 2 kg curl, off by default unless met.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/runs/`, not committed). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. Machine load 15–28 (other lanes' runs); wall times are for the record only.

## Summary

| Item | Outcome |
|---|---|
| 1. Thin muscles | **Built: cubes of a body's own** (`TissueMuscleDefinition::cube_edge`, `BodySettings::spacing_for`): each body already has its own lattice and bodies meet at their surfaces, so refining one body needs no hanging-node ties. Chosen over sheet bodies (a new element and contact on two faces, for muscles 4–6 mm thick, not thin shells) and octree refinement within a body (the largest new code; R22b 7.1). **Closed form:** a 3 mm strip of the muscles' ground substance, clamped and guided, against Timoshenko beam theory (`biomech/tests/tissue_thin_bodies.rs`): one cube across or fewer errs by −28 to +152 %, 1.5 across +75 %; from two across +4.8, +3.4, +2.7, +2.1 % (2, 3, 4, 6 across), Richardson-extrapolated to +1.1 % (order 1.2), within t/L. **Converged case in the arm:** ECRB alone, half active, pulls 0.736 / 0.710 / 0.881 / **0.955** / 0.993 of its line muscle at 11.9° on 8 / 6 / 4 / **3** / 2 mm cubes (60°: 0.874 / 0.801 / 0.964 / **0.995** / 0.997). 3 mm is the staged body's cube. |
| 2. Body-to-tendon-line coupling | **Built:** `biomech::tissue::tendon_line` (`CoupledTissue::add_tendon_line`): the body cut at its junction pulls through a tendon line (the line model's tendon curve) straight to the line muscle's next path point and on along the line's own path (wraps included) to the insertion. **Exact balance:** body and skeleton forces add to 3e-11 N, 4e-12 N·m; the origin carries the tension to 1e-3; joint force equals minus the energy's slope to 1e-5 (`biomech/tests/tissue_tendon_line.rs`). In the arm (ECRB alone, no bones): origin and tendon agree to 1e-7 of the tension in balance, 0.024 N at the solver's tolerance. |
| 3. Per-pair interface laws | **Built:** `CoupledTissue::set_pair_law` (zones: bonded near an origin, a law beyond); `models/arm/tissue-interfaces.toml` holds R22b's 85 pairs, each with its law; pairs without one keep contact, bit for bit (`tissue.json` and the nine's pairs unchanged). Tests: each law equals round P10's option to 1e-9; bonded shear within the simple-shear estimate; a zoned pair (`biomech/tests/tissue_pair_laws.rs`). |
| 4. Forearm share rule (helper) | **Built and the default:** the 18 forearm rows at their measured shares of Holzbaur's mean volumes, the set scaled ×1.0905 to its measured proportion of the elbow set (390.8 cm³). **FCU 32.56 cm³, not 29.9** (29.9 is R22b's unscaled value). ECRL's body grows 25.28 → 32.91 cm³. Wrist strength still fails (as before, differently), two grasp tests newly fail (section 4). |
| 5. A first body | **ECRB staged** (`models/arm/tissue-forearm.json`, `TISSUE_FOREARM`): cut 114.4 mm short of its insertion (`blaker2026`), on 3 mm cubes, its pair with ECRL sliding with loose tissue's shear. 2 kg curl: see section 5. |

Curls run: two 2 kg curls, both reported (section 5): **with ECRB staged, stopped in the hold** at 1.235 s, 108.5° (1.5° short), after 3 h 35 min and 6,863 iterations; **the default on the share rule, MET** (0.10° off, stray 1.75°), 7,290 s, 12,763 iterations. ECRB stays off by default (its curl did not complete).

## 1. Thin muscles: cubes of a body's own

### 1.1 Choice

R22b section 7.1: all 21 forearm surfaces are thinner than one 8 mm cube (2V/A 2.1–5.8 mm). Three ways were open:

| Way | Accuracy | Cost | Chosen |
|---|---|---|---|
| Sheet bodies (R18's membranes as thick shells) | a shell with through-thickness incompressibility and active fibres is a new element; at 4–6 mm a forearm belly is not a thin shell (its thickness is a third to a half of its width, R14k) **(judgement)** | new element, contact on both faces | no (kept for supinator and PQ, F4) |
| Local refinement inside a body (octree, hanging nodes) | general | the largest new code (R12a option C) | no |
| **Each body on cubes of its own** | the same trilinear brick, converging as the cubes shrink (section 1.2) | only the thin body's cubes multiply; bodies meet at surfaces, so no ties between lattices | **yes** |

The third is local refinement by body: R22b's own recommendation (option 1). Built: `TissueMuscleDefinition::cube_edge` (written by the builder from `cube_edge_mm`), `BodySettings::spacing_for` (the body's own edge where finer than the arm's; `own_cube_edges` turns it off; `TISSUE_OWN_CUBES=no` in the measurements), each body's distance grid at half its own edge. No committed body has one, so every default run is unchanged.

### 1.2 Against beam theory

`crates/biomech/tests/tissue_thin_bodies.rs`. A strip 3 mm square, 96 mm long, of the muscles' ground substance (μ 5,230 Pa, `eby2015`; K 1e8 Pa), clamped at one end, the other moved 0.1 mm across without turning; built as the arm's bodies are (lattice from the surface, energy over the tissue each cube holds, outer nodes tied). Timoshenko: `k = 1 / (L³/(12EI) + L/(κGA))`, κ = 5/6.

| Cube (mm) | Cubes across | Nodes | Stiffness / beam theory |
|---|---|---|---|
| 8 | 0.38 | 60 | 2.516 |
| 6 | 0.50 | 76 | 1.553 |
| 4 | 0.75 | 108 | 1.220 |
| 3 | 1.00 | 140 | 0.721 |
| 2 | 1.50 | 459 | 1.749 |
| 1.5 | 2 | 603 | 1.048 |
| 1 | 3 | 1,584 | 1.034 |
| 0.75 | 4 | 3,275 | 1.027 |
| 0.5 | 6 | 9,555 | 1.021 |

- Up to one cube across, the strip cannot bend within its cube and errs by 22–152 %, more than any resolved lattice (asserted). A half-filled outer layer (1.5 across) is worse than none.
- From two cubes across the error falls with every refinement and stays under 5 % (asserted); Richardson extrapolation over the last three gives order 1.2 and a converged stiffness 1.011 of beam theory, within t/L = 3.1 % (the size of the 3-D end effects beam theory leaves out, **judgement**).

### 1.3 The converged case in the arm: ECRB alone

`measure_single_muscles_beside_their_line_muscles`, `TISSUE_FOREARM=extensor_carpi_radialis_brevis TISSUE_OWN_CUBES=no TISSUE_SPACINGS=0.008,0.006,0.004,0.003,0.002 TISSUE_ANGLES=11.9,60 TISSUE_ACTIVATIONS=0.02,0.5`, with the bones (measured; 6 min in all; base before the share rule, ECRB at its atlas size):

| Cubes | Nodes | 11.9°, half active: body ÷ line | 60°, half active | 60°: elbow moment, body / line | Volume change (worst) | Deepest in bone |
|---|---|---|---|---|---|---|
| 8 mm | 336 | 0.736 | 0.874 | −1.17 / +0.60 N·m | +0.23 % | 0.15 mm |
| 6 mm | 535 | 0.710 | 0.801 | −0.70 / +0.60 | +0.21 % | 0.14 mm |
| 4 mm | 1,195 | 0.881 | 0.964 | −0.86 / +0.60 | +0.26 % | 0.06 mm |
| **3 mm** | 2,182 | **0.955** | **0.995** | −0.99 / +0.60 | +0.27 % | 0.07 mm |
| 2 mm | 5,439 | 0.993 | 0.997 | −0.81 / +0.60 | +0.27 % | 0.02 mm |

- The pull converges from 3 mm down (within 0.04 of 2 mm). On the arm's 8 mm cubes it is 0.74, below the 0.85 the nine bodies are held to; on 3 mm it passes (0.955, 0.995). **3 mm is the staged body's cube** (registered: `tissue-forearm-spec.toml:…cube_edge_mm`, numerical).
- **Finding: the body turns the elbow the wrong way.** At 60° the line muscle flexes (+0.60 N·m, a 6.4 mm moment arm) and the body extends (−0.7 to −1.2 N·m) at every cube size, so it is not the lattice. The tendon line's piece from the junction to the radius runs along the forearm, about 10 mm behind the axis (−0.99 N·m at 92.8 N, *our arithmetic*), where the line muscle's straight line to the epicondyle passes in front. Tissue round 17 found the same of ECRL's body (−0.83 against +4.94 N·m at 90°). R14k's I29c (the extensors bending the elbow) is the open question; the sign of a moment of a few millimetres' arm is decided by where the atlas draws the belly **(judgement)**.

## 2. The tendon line

### 2.1 What was built (`crates/biomech`)

- **`tissue::tendon_line`** (new): `TendonLaw` (the line model's tendon curve scaled to one tendon: peak force, slack length, strain at peak; zero below slack), `TendonLine` (the body, the points of its cut end with their area shares, the path beyond as a `MusclePath`), `TendonTerm` (an `EnergyTerm`: `W(L)`, `L = |x_e − a| + L_d(q)`, gradient `s_n T u`, exact PSD stiffness), `TendonTerm::link_forces` (the path's unit-tension forces times `T`, and `T u` at its first point). Two unit tests (the law against its integral; gradient and stiffness against finite differences).
- **`CoupledTissue::add_tendon_line`** (`coupled/tendon_lines.rs`), `tendon_states`; `BodyLoad::tendons` (each line's end, length, tension, direction). `GroupTerms::tendons`; `load` adds the tendon's link forces. `MusclePath::length_in`, `unit_tension_forces_in` and `Kinematics::link_count` (small additions). With no tendon line nothing runs.

### 2.2 Tests (`crates/biomech/tests/tissue_tendon_line.rs`)

A 12 mm block bound only at its top to a fixed upper bone, its tendon line from its cut lower end to a point on the forearm 40 mm below the hinge and on to an insertion (measured, searches to 1e-6 N):

| Angle, activation | Tension | Origin's pull | Net force, net moment on the skeleton | Joint force; minus the energy's slope |
|---|---|---|---|---|
| 0, 0.3 | 12.834 N | 12.834 N | 3.1e-11 N, 4.0e-12 N·m | 0.385033; 0.385033 N·m |
| 0.5 rad, 0.8 | 25.592 N | 25.592 N | 1.1e-10 N, 2.5e-11 N·m | 1.124512; 1.124512 N·m |

The tension is the tendon curve at the line's length to 1e-9; the length is the straight piece plus the path beyond to 1e-12; the joint force is the moment of `T u` at the path's first point to 1e-9.

### 2.3 In the arm (`crates/biomech_arm`, `crates/arm_builder`)

- **Definition:** `AttachedTo::TendonLine { bone, body }` (a cut end, bound by nothing), `TissueMuscleDefinition::tendon_line` (`TendonLineDefinition`: the first path point, the cut's distance from the insertion, source).
- **Build** (`MuscleBody::tendon_line`): the end's points are the cap's vertices by area; the path is the line muscle's from `first_point` on, with its wraps; the law has the line muscle's peak force and tendon strain, and its slack length is its atlas-pose length over the line's normalised tendon length (the line's strain in its atlas balance). **The body's own tendons take the rest:** step 6's `L_s` becomes the line muscle's slack length less the tendon line's, so body and line together are as compliant as the line muscle's tendon (`TendonLineTooLong` if nothing is left).
- **Builder** (`arm_builder/src/tissue_forearm.rs`): the place on the line's path in the atlas pose the free tendon short of the insertion; the surface cut square to the path there and capped (a fan from each loop's centre, the plane moved off any vertex within 0.2 mm; unit test on a cube). ECRB: one loop, cap 79.3 mm² over 51 vertices, body 18.83 of the surface's 19.77 cm³; origin the atlas contact with the humerus (3.03 cm², against `bernholt2020`'s 237 mm² tendinous footprint, not applied). Its peak force still comes from the line muscle's volume (the whole surface at its size factor, 18.96 cm³ after item 4).
- **Measured** (`measure_a_body_whose_tendon_runs_on_as_a_line`, ECRB on 3 mm cubes, no bones): origin against tendon −1.55e-3 (0.024 N) in the relaxed start, then +2.9e-8, −1.9e-6, −1.0e-7 of the tension (90–93 N half active). Tendon line 114.7–117.0 mm long. The mark is 50 mN, five times the searches' 10 mN tolerance on a free node.
- `balance_cap.rs` and the measurements read a tendon line's tension as the body's pull.

## 3. Per-pair interface laws

- **`CoupledTissue::set_pair_law(a, b, zones)`** (`coupled/pair_laws.rs`): a pair kept apart against each other's triangles is held instead, from the first balance, by one permanent interface (round P10's `SharedInterface`) per zone; `PairZone { law, reach, points }`, `ZonePoints::{All, Within, Beyond}` (by where the first body's points lie at the first balance). Sliding and touching zones are paired again at the start of each solve, the energy change booked in `augmentation_energy`, as P10's renewals are; `pair_law_tractions`. A pair without a law keeps its contact: with no law set nothing here runs.
- **The table** `models/arm/tissue-interfaces.toml` (generated from R22b's `r22b_geometry.py --table` rows and section 4.2's laws): 50 muscle pairs (heads of one muscle bonded; FCU and ECU at the ulnar border bonded, `drees2025`; superficial flexors from the common origin bonded within 30 mm of the origin, sliding below, `hoshika2019`; the common extensor tendon's members likewise, by analogy, `krogh2017` **(judgement)**; FDS over FDP, FPL beside FDP (`diong2019`), ECRB under ECRL and over supinator and every other neighbour sliding with loose tissue's saturating shear) and 35 against bone or the membrane (their attachments and contact, as now; the membrane origins wait for a two-link tie). The nine bodies' 36 pairs keep contact and are not listed.
- **In the arm:** `TissueDefinition::interfaces` (`PairLawDefinition`, `PairLaw`), read by `TissueArm::build` for every pair whose two bodies are built (paired whether or not within a cube), reach the definition's 2 mm contact reach. Empty in `tissue.json`; the staged file carries its own.
- **Tests** (`biomech/tests/tissue_pair_laws.rs`, two blocks sheared along a shared face by a slider): the slider is held back by 4.08e-2 N bonded, 2.96e-2 N with loose tissue's shear (limit 0.06 N), 3e-12 N frictionless, touching or in contact; each law gives P10's option's value to 1e-9; bonded within the simple-shear estimate (0.05 N); bonded on the lower half only, 0.87 of the whole.

## 4. The forearm share rule in the line model (the helper's)

Built by the lane's helper (branch `worktree-agent-a34569495236531ba`, merged): `size_shares::FOREARM_SET`, `forearm()` and its test; `spec.toml` factors for all 18 rows (registered in `register/arm.toml`); `arm.json`, `tissue.json` and their reports rebuilt with the builder.

- **The rule:** each row its share of `holzbaur2007vol`'s **mean volumes** (not the printed fractions: R22b's ratio, its script and the volume's forearm group use the means; the fractions, rounded to 0.1 %, would give ×1.122 instead of ×1.090). The set's total is the atlas elbow set's (669.6 cm³, equal to that set at its measured shares, asserted) times the measured forearm/elbow ratio, 445.3/763.0 = 0.5836: **390.8 cm³**, 1.0905 × the atlas forearm's 358.4.
- **Factors** (atlas → target cm³): FCR 21.96 → 30.54 (1.391), PL 15.74 → 8.78 (0.557), FDS 64.43 → 65.12 (1.011), **FCU 46.37 → 32.56 (0.7021; was the pooled 34.61, 0.7463)**, FDP 53.97 → 80.39 (1.490), FPL 5.45 → 15.01 (2.754), ECRL 25.28 → 32.91 (1.302), ECRB 19.77 → 18.96 (0.959), EDC 29.12 → 25.10 (0.862), EDM 0.915, ECU 0.898, ANC 1.270, APL 0.655, EPB 1.052, EPL 1.160, EIP 1.221, SUP 1.531, PQ 1.500.
- **FCU is 32.56 cm³, not the brief's 29.9:** 29.9 is R22b's value at the unscaled atlas total; 29.9 × 1.0905 = 32.6. Both heads keep one factor (the atlas split).
- **Peak forces** (N): FCU 223.8 + 174.6 → 210.5 + 164.2; FPL 58.2 → 160.2; PL 144.4 → 80.5; ECRB 196.7 → 188.6; FCR 204.6 → 284.6.
- **ECRL's body** grows 25.28 → 32.91 cm³ (largest section 2.24 → 3.02 cm²); the builder's overlap pass moves the other eight by about 0.1 cm² of area.

Re-checks (the helper's measurements; nothing loosened):

| Test | Before | After |
|---|---|---|
| `wrist_strength_compared_with_measurements` | fails (radial −1.81 SD) | **fails:** radial −0.84 passes; flexion at 40° +1.24 SD, ulnar −1.38 (was −0.94), flexion peak +2.16 (was +1.71) |
| `…each_man_of_holzbaur_2007` | fails (flexion ratio 0.79, extension 0.49) | **fails:** 0.87 (window 0.9–1.1), 0.46 (0.45–0.7) |
| `…every_isometric_study_of_men` | fails | **fails:** extension −1.64 → −1.80, flexion +0.81 → +1.37, ulnar +0.16 → −0.54, radial −1.49 → −0.50 |
| Garland's moment arms (`carpus_round2`) | passes | passes; FCU's unchanged (14.1, 14.9 / 11.0, 14.6 mm) |
| Grip | 379 N | 446 N against 402 (SD 131), +0.33 SD; at 40° of extension 337 N; the model-value quotes re-pinned |
| `grasp.rs` `a_held_weight…` | passes | **fails:** 3.98 N per newton held against R18e's derived 1.5–3.9 band (not loosened); the model's own FDP:FDS window re-pinned to 2.0–2.25 (2.12, was 0.98) |
| `grasp.rs` `the_arm_curls_two_kilograms…` | passes | **fails:** the welded hand's flexors carry 39.4 N, above the grip law's least, 35.0 N (left failing, commented) |
| Elbow strength (`atlas_arm`, `strength_refit`), the line-model curl | pass | pass (Frey-Law at 15° −1.80 → −1.79; fibre work 8.611 → 8.550 J) |

The default tissue curl on the new sizes: section 5.

## 5. The first body: ECRB, and the 2 kg curls

### 5.1 The body

`models/arm/tissue-forearm.json` (staged; `TISSUE_FOREARM=extensor_carpi_radialis_brevis`): ECRB's atlas surface (FJ1489) cut 114.4 mm along its line short of the insertion (`blaker2026`'s free tendon), 18.83 cm³ of body; the tendon line from the cap to the line muscle's radius point and on round its held wrap at the wrist to the base of the third metacarpal; 3 mm cubes (2,182 nodes, 1,351 cubes); origin on the humerus by the atlas contact; its pair with ECRL (18.2 cm²) sliding with loose tissue's shear (S T1), its other pairs contact. After item 4 its line volume is 18.96 cm³ (factor 0.9587). Of R22b's two candidates ECRB was chosen over FCR: it is the thickest extensor and the bed of the bodies already built, so its pair law meets an existing body (FCR's neighbours, FDS and PL, have no bodies).

### 5.2 The curls

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, measure profile, `--features biomech/parallel`, 8 threads, `nice -n 10`, `TISSUE_VERBOSE=1`, recordings to `target/runs/`. Machine load 10–37 (another lane's curl ran beside both); wall times are for the record.

| | Tissue round 18's default (its base) | **A. ECRB staged** (base `1235521c`, share rule merged) | **B. Default on the share rule** (the same base) |
|---|---|---|---|
| Bodies; nodes; pairs | 9; 6,428; 36 | 10; 8,610; 45 | 9; 6,428; 36 |
| First balance; turn to 20° | — | 100 s; 9 solves, 839 s | 240 s |
| Claim | MET, 110.2°, 0.13° off | **stopped at t 1.235 s** (in the hold), 108.47°, 1.53° short | **MET**, peak 110.4°, 0.10° off (0.085 rad/s) |
| Largest stray: lead-in; from the move's start | 1.28°; 1.05° | —; 1.73° (to t 1.235 s) | 1.22°; **1.75°** |
| At t 1.20 s: elbow; tissue moment; line muscles in the same state | — | 108.34°; 6.05; 28.99 N·m | 108.59°; 5.71; 27.15 N·m |
| At the end: wanted; model-error estimate; tissue; line muscles in the same state | 6.80; −13.54; 5.79; 19.19 N·m | — | 6.20; **−20.25**; 5.50; 25.25 N·m |
| Brachialis at the end: activation | 0.520 | — | **0.670** |
| Into bone; paired muscles (1 mm limits); deepest overlap of any two | 0.68; 0.40; 0.39 mm | — (not reached) | 0.72; **1.00**; 0.62 mm (biceps long in brachialis, 0.75 s) |
| Work: tissue, line muscles on the skeleton; skeleton gained; unaccounted | 10.18, 0.97; —; −0.0000 J | — | 9.95, 1.19; 10.447; −0.0000 J |
| Contact updates and re-pairings, in place | +34.9 J | — | +11.36 J |
| Newton iterations | 12,524 (20.0 a solve) | 6,863 to t 1.235 s (the default: 5,043 there) | 12,763 (18.2 a solve), 343 solves |
| Steps; whole run | 3,926 s; 5,264 s | 12,900 s to t 1.235 s, stopped | 5,729 s (16.9 s a step); 7,290 s; 586 MB |

**Readings.**
- **B, the default on the share rule, is met and its checks pass** (the test passes; the skeleton's energy closes to 0.0000 J). It is worse than tissue round 18's in the stray (1.75 against 1.05°), the controller's model-error estimate (−20.3 against −13.5 N·m), the brachialis's drive (0.67 against 0.52) and the paired contact (1.00 mm, at the check's limit) **(judgement: the line muscles in the controller's picture now pull more, 25.3 against 19.2 N·m at the end, with ECRL's body grown 30 % and the forearm flexors' line forces changed, while the bodies deliver what they did, 5.5 against 5.8 N·m)**. It is the default by the share rule (item 4, the owner's decision) and is the recording (`models/arm/recordings/elbow-curl.kenrun`, re-recorded from this run; base before the last merge of `feature/accurate-arm-baseline`, which changed no tissue input but the joint round's ulna and carpus, rebuilt after).
- **A, with ECRB, was stopped in the hold**, 1.53° short at t 1.235 s, when its steps had slowed to 3.5 min each (about 5 more hours to the end). Up to there it followed as the default did at the same times (108.34° against 108.59° at 1.20 s; strays 1.73 and 1.75°), and the default closed its 1.4° in the hold. **Not met, because not completed; ECRB stays staged** (the owner's rule). A run to the end is the next step.
- **What it cost:** 1.36 times the default's iterations to the same time, and about 2.5 times its wall time per step at similar load (the ECRB body is 2,182 of the 8,610 nodes, and its surface on 3 mm cubes is finer than the others'). The two were not separated further (the sliding interface's re-pairing, the finer surface's contact, the tendon line's dense block); R22b's estimate for all 21 at 5 mm, 1.5–2.7 h, would be several times longer on this evidence **(judgement)**.
- The body's elbow moment is of the wrong sign at 60° alone (section 1.3); in the curl the tissue's total moment is what the controller drives, and its estimate of the model's error is the measure of the shortfall.

## 6. Checks and toggles

- **Workspace tests** (measure profile, `--no-fail-fast`, merged `edc8285d`): **1,385 passed, 36 failed**; after re-pinning the nine bodies' total volume (`the_tissue_definition_belongs_to_the_arm`, 686.7 → 694.3 cm³, a model value moved by ECRL's share, commented), 35. Vessels round 3 reported 33 on its merge (arm_part 9, joints 6, arm_catchup 5, atlas_forearm 4, hand_h2 3, nerves 3, arm, atlas_shoulder, interfaces_remesh 1 each); `nerves` now passes. **New against that list, by cause:**
  - **the forearm share rule (item 4), measured comparisons, not loosened:** `grasp.rs` `a_held_weight_needs_a_squeeze…` (3.98 N per newton held against R18e's derived 1.5–3.9) and `the_arm_curls_two_kilograms_held_by_friction` (the welded hand's flexors carry 39.4 N, above the grip law's least, 35.0 N);
  - **chapter numbers that moved, most likely by the share rule (not separated from the merge's joint round 15):** `atlas_shoulder` `the_whole_arm_moves_a_held_kilogram_to_a_target_pose` and `…with_stretching_tendons` (energy gained 8.00 / 8.45 J against the quoted 8.06 / 8.51), `real_elbow` `the_real_elbow_curls_the_weight…` (cartilage 26.5 against 28.0 mJ, ligaments 2.64 against 2.5 mJ). `arm_catchup`'s five are the base's count, but two now fail on quotes the share rule moved (`grasp_reproduces…`: FDP's 38.7 N; `grip_strength…`: 446 N, re-pinned by the helper before the merge). The chapters are listed as book-pass items, not edited.
  - none in a file this round's solver or builder work changed.
- **Unit and integration tests added, passing:** `tissue::tendon_line` (2), `tissue_tendon_line.rs` (2), `tissue_pair_laws.rs` (2), `tissue_thin_bodies.rs` (1), `tissue_forearm::tests` (1), the helper's `size_shares` forearm test.
- `cargo clippy -p biomech -p biomech_arm -p arm_builder --all-targets`: clean. rustfmt on every changed file.
- `arm_builder --check`, `arm_builder --volume --check`, `arm_volume --check`: pass, after rebuilding on the merged base. **The volume is rebuilt on vessels round 3's centrelines** (the lead's request): displaced muscle 12.30 → 11.35 cm³, kept empty space 6.40 → 6.27 cm³; the medial brachial vein takes 0.52 cm³ of the short head of biceps (was 1.20) and 0.04 of brachialis (0.17); its lateral partner 0.50 and 0.39 (0.55, 0.43). Biceps short's volume-body 61.00 → 60.26 cm³ (final 63.53 → 62.72), brachialis 126.74 → 127.11. `tissue-volume.json` rebuilt from it. Nothing here closes the way to vessels round 3's `vein_channel` label: the pair laws and the staged file are independent of the volume's labels.
- `python3 tools/book/sources.py check`: 2,126 sources ok (the two staged parameters registered in `register/tissue.toml`; the table cites only registered ids). `./book/build.sh`: built. labcheck: 109 laboratories, 0 failed.

| Toggle | Default | Off |
|---|---|---|
| `TISSUE_FOREARM` (staged bodies from `tissue-forearm.json`; `all`, names, `none`) | none | — |
| `BodySettings::own_cube_edges` (`TISSUE_OWN_CUBES=no`) | on (no committed body has a cube of its own) | the arm's cubes for every body |
| per-pair laws (`TissueDefinition::interfaces`) | none in `tissue.json`; the staged file's pairs when staged | — |
| the forearm share rule (`spec.toml` factors) | **on** | — |

## 7. For the owner

1. **ECRB's curl did not complete.** It was stopped in the hold at 1.235 s, 1.5° short, after 3 h 35 min, following the default as closely as the default ran at the same times. It stays staged. A run to the end (about 5 more hours at the rate it had reached) would decide it by your rule; should it be run, or should the cost of a staged body per iteration be found first?
2. **The body turns the elbow the wrong way at 60°** (−0.99 against its line's +0.60 N·m on 3 mm cubes, alone), as ECRL's does at 90°. The atlas draws both bellies where the tendon's line of action from the junction passes behind the axis. I29c is the open question; a measurement of ECRB's elbow moment arm (or its MRI path, MULTIS) would decide whether the line or the body is right.
3. **The share rule is the default and its curl is met, but worse** (stray 1.75 against 1.05°, model-error estimate −20.3 against −13.5 N·m, the brachialis at 0.67), and two grasp tests now fail against measured bands. FCU is 32.56 cm³ (the brief's 29.9 is the unscaled figure). Shares are of Holzbaur's mean volumes, as R22b's ratio is; the fractions would give ×1.122.
4. **The pair laws for the forearm** follow R22b section 4.2, with two judgements: 30 mm for the flexors' bonded origin zone (2–4 cm measured), and the same rule applied to the common extensor tendon's members by analogy.
5. **Cost.** On this evidence the 21 forearm bodies at their own cubes would take several times R22b's 1.5–2.7 h estimate a curl.

## Sources

Registry ids: `holzbaur2007vol`, `blaker2026`, `sarosi2026`, `bernholt2020`, `eby2015`, `hoshika2019`, `krogh2017`, `drees2025`, `diong2019`, `gray1918`, `smeulders2010`, `greybe2013`, `liu2014`, `garland2018`. Proposed by R22b and cited in notes only: Korstanje 2012 (`korstanje2012`). No new sources were read this round.
