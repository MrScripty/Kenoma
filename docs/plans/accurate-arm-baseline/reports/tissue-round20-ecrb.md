# Tissue round 20: ECRB's cost, ECRB's elbow moment, the share rule's curl, and the triceps after joint round 16

Lane T, 2026-11-28. Base `feature/accurate-arm-baseline` at `af85a62f` (tissue round 19 merged), merged forward to `61fa1595` (joint round 16, hand H2c) and then to the base with R26b (pronator teres's fibres). The lead's decisions on round 19's questions: diagnose a staged ECRB body's cost before running its curl; settle the sign of its elbow moment against a measured moment arm; find why the default curl got worse with the forearm share rule; then run ECRB's curl once. Added by the lead during the round: the long triceps' body test that fails after merging joint round 16.

**Labels.** *Measured* is a number this round's runs printed (logs were in the worktree's `target/runs/`, not committed, deleted at the wind-down). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. The machine ran two other lanes' curls beside this round's (load 16–29): wall times are for the record; the comparisons rest on counts.

## Summary

**Wound down early at the lead's request** (the owner needs the machine): two curls were stopped part-way and the final checks were not run. What follows is what was done and measured; section 8 says how to resume.

**Power setting.** The owner raised the CPU limit from 30 W to 45 W at about 09:25 MST on 2026-11-28. The setup-and-12-steps runs (section 1) ran at 30 W (05:30–06:20 MST); every curl of this round ran at 45 W. Wall times are compared only within one setting; costs are compared by counts.

| Item | Outcome |
|---|---|
| 1. Why a staged ECRB costs more | **Diagnosed, by counts** (section 1): in the 12 steps 338 iterations against 218; the first search of 10 of 12 steps fails at its start (the extrapolated start inverts a brick); assemblies 1.2–1.5 times dearer; 2.08 factorisations an iteration against 1.68; one nearly empty corner node of ECRB holds the largest residual in 117 of 338 iterations. Three solver remedies described for P20 (not edited); the lattice's empty corners are this lane's (not changed). |
| 2. ECRB's elbow moment | **Fixed against a measurement.** `ettema1998`'s three arms: ECRB flexes, 0.7–13.9 / 1.3–17.0 / 3.4–19.7 mm at 60 / 85 / 110°. The body extended because its origin was bound over the atlas's contact behind and above the lateral epicondyle (ECRL's measured footprint, `bernholt2020`), and the bound area worked as a clamp. Now cut through Bernholt's measured footprint and held by a **tendon of origin**: **+4.2, +4.9, +4.7 mm**; the new test passes. ECRL: this fix does not apply (its long origin is measured). |
| 3. Why the default curl got worse | **Partly answered** (section 3): the iterations did not grow with the share rule (12,763 against round 18's 12,524; the "7,400" is P19's base before round 18's membranes and pairs). The stray and the model-error estimate did: the curls are the same to 0.7 s and part at 0.75–0.8 s, when the biceps' long head presses 1.00 mm into brachialis (round 18: 0.40 mm); from there every activation rises, to ×1.3 at the end, while the bodies' moment stays as it was and brachialis's pull falls (171 → 142 N). Cause not separated: the variant `ecrl-atlas-size` is built, its curl not run. |
| 4. ECRB's curl to the end | **Not completed.** On the base before R26b, with the tendon of origin: the first balance needed 1,261 iterations (cap raised to 2,000; the default's takes 197); the curl followed the default (57.76° against 57.85° at 0.66 s) and was **stopped at 0.66 s** when R26b changed the base: 3,960 iterations to there against round 19's 2,515 (ECRB) and 2,106 (default). **ECRB stays staged.** |
| Lead's addition: the long triceps | **Fixed** (section 4): footprints were measured from the olecranon's drawn tip, which joint round 16 moved 3.56 mm; the extended beak pressed the unbound tendon (11–15 N) and the bound pull rose to 1.008. Measured from the tip as built: **0.878 and 0.945**; the test passes. |
| The default curl on the new base (R26b) | **Not completed**: stopped at 0.66 s by the wind-down (57.82°, tracking as before) after 4,393 iterations, **2.1 times round 19's default** to the same time; not separated between R26b's pronator teres, joint round 16 and this round's triceps footprints (section 5). |

## 1. What a staged ECRB costs (question 1)

### 1.1 The setup and 12 steps

`solver_cost.rs`, `measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`, 8 threads, **30 W**, base `af85a62f`, the default against round 19's staged ECRB (`TISSUE_FOREARM_JSON`, its file as committed). Problem: 9 bodies, 6,428 nodes against 10 bodies, 8,610 nodes (ECRB 2,182 on 3 mm cubes); cubes 3,428 against 4,779.

| Phase | Iterations | Assemblies (s; s each) | Factorisations (s); per iteration | Line-search trials | Wall |
|---|---|---|---|---|---|
| first balance | 299 / 295 | 302 / 298 (46.5 / 68.8 s; 0.154 / 0.231) | 596 / 587 (40.0 / 54.5 s) | 505 / 480 | 136 / 190 s |
| turning to 20° (8 solves) | 852 / 1,112 | 895 / 1,169 (139.0 / 273.1 s; 0.155 / 0.234) | 2,148 / 2,838 (138.6 / 198.6 s); 2.52 / 2.55 | 2,264 / 3,022 | 458 / 787 s |
| 12 steps | 218 / 338 | 238 / 366 (38.2 / 70.6 s; 0.160 / 0.193) | 367 / 702 (27.6 / 53.7 s); **1.68 / 2.08** | 376 / 609 | 130 / 214 s (10.8 / 17.8 s a step) |

Where the extra cost comes from (measured, `near` records):
- **Each assembly costs 1.2–1.5 times the default's** (0.19–0.23 s against 0.15–0.16 s): ECRB adds 34 % of the nodes and 39 % of the cubes. Each factorisation costs the same (0.075 s against 0.076 s in the steps).
- **More of each iteration's Levenberg–Marquardt shifts fail**: 2.08 factorisations an iteration in the steps against 1.68.
- **The steps' first searches fail at their start**: in 10 of the 12 steps (the default: 1). The whole move tried again from the step's start then balances (10 searches, 181 iterations, 18 an iteration against the start searches' 11). P19's mechanism: the extrapolated start turns a brick inside out (P19 found it for the bound moves; here the moves are small and the extrapolation does it, as in P19's 25 small moves). On 3 mm cubes the same displacement is three times as large a share of a cube.
- **The turning halves more**: 7 of 8 solves to quarters against 5 of 8 (28 against 20 quarter searches; 1,098 against 795 iterations).
- **One node of ECRB holds the largest residual** in 117 of the 12 steps' 338 iterations (ECRB's nodes hold it in 134; the brachial fascia's in 54): ECRB's node 1,895 (the group's 8,323), at 113.6 mm along the forearm, 20 mm behind the axis, the corner of a single cube that is **0.00 full** (a cut cube's empty corner, with no material force: measured with `TISSUE_NODE`). The search must balance it to the absolute 10 mN tolerance although it carries almost no tissue.

The curl itself (round 19's log, steps by phase, iterations ECRB / default): 0–0.3 s 963 / 927; 0.3–0.6 s 1,148 / 913; 0.6–0.9 s 2,152 / 1,676; 0.9–1.1 s 1,705 / 1,094; 1.1–1.2 s 369 / 328; **1.2–1.235 s 526 / 105** (66 against 13 a solve). Its last steps took 3.5 min each.

### 1.2 What belongs where

- **Solver-owned (P20; described, not edited):**
  1. *A step's first search from an extrapolated shape that inverts a brick* fails before an iteration and is tried again from the start shape; on the thin body it happens in most steps. P19's `predict-start` (the tangent prediction for every first search) or a start that halves the extrapolation instead of dropping it would keep the predictor's gain.
  2. *The force tolerance at a nearly empty corner node*: P17's `volume-tolerance` (each node's share of the tolerance by its tissue, floored at a tenth) would stop the search waiting on node 1,895; its effect on the curl was never measured with a thin body.
  3. *The shift ladder* fails more often on the finer body (2.08 against 1.68 factorisations an iteration); P19's `hold-shift` cut the failed tries by a third on the setup.
- **Tissue-owned (this lane):** the 3 mm cubes are a numerical choice (two across the belly); a cube kept with no tissue in it is the lattice's (a floor on a cut cube's fill, or cubes of the body's own aligned with it, would remove such corners). Not changed this round: every converged number of round 19 rests on the lattice as it is **(judgement)**. The clamped origin (section 2) also bent the body sharply at the elbow in the hold, where the curl slowed most; the new origin is measured in section 5.

## 2. ECRB's elbow moment (question 2)

### 2.1 The measurement

`ettema1998` (Table 2, read in full; three embalmed arms, sex and age not given; each muscle replaced by a string from origin to insertion, the moment arm the slope of its length against the elbow angle; flexion positive) gives ECRB a **flexion** moment arm in all three arms at all three angles. Methods 2.1 defines the angle as the included angle (full extension about 180°), so the printed 70, 95 and 120° are 110, 85 and 60° of flexion **(judgement: Methods 2.2 calls the range "70–120° elbow flexion"; read that way the arms still flex)**:

| Flexion | Arm 1 | Arm 2 | Arm 3 | Mean | Line model |
|---|---|---|---|---|---|
| 60° | 0.7 | 13.9 | 2.4 | 5.7 mm | +6.4 mm |
| 85° | 1.3 | 17.0 | 11.3 | 9.9 mm | +13.1 mm |
| 110° | 3.4 | 15.8 | 19.7 | 13.0 mm | +17.7 mm |

The line model agrees; round 19's body (−0.99 N·m at 92.8 N, −10.7 mm at 60°) did not. Other sources (the helper's search): `an1981` (closed; quoted by a thesis as a 12–15 mm flexion arm at full extension, unverified), `amis1979` (abstract only, no number; cited by `lieber1997acta` as "a small flexor moment arm"), `ramsay2009` (a compilation, about 11 mm at 90°, unverified); `lieber1997acta` (13 patients in surgery) found ECRB's sarcomere length almost unchanged from 0 to 90° and put its origin "almost exactly on the elbow joint axis"; the MoBL-ARMS model derived from `holzbaur2005` gives +0.9 mm at 60° and −2.3 mm at 90° (the helper's computation from the model file, never checked against measurement by its authors). No in vivo MRI measurement was found. **The test is Ettema's three arms** (`the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do`, `tissue_muscles.rs`): the body's lever within the three arms' range at each angle. The five ECRB elbow rows R14n had withdrawn to `local/` (unused then) are restored to `a_ettema1998_table2_elbow_forearm_moment_arms.csv`, since the test uses them.

### 2.2 Why the body extended

`measure_how_a_body_turns_the_elbow`, extended this round to read a tendon line (its pull on the forearm at its first point and that pull's lever), the origin's binding on the humerus, a tendon of origin and, with `TISSUE_NODE`, one node. ECRB alone, half active, 60° (measured):

| | Moment on the forearm | Lever |
|---|---|---|
| tendon line (first point on the radius, toward the cut end) | −1.195 N·m at 89.1 N | −13.4 mm |
| contact with the radius | +0.240 N·m | |
| **whole body** | **−0.956 N·m** | **−10.7 mm** (line +6.4) |
| origin's binding on the humerus (by the body's balance, minus the forearm's) | +0.954 N·m at 88.8 N | the force passes 10.7 mm behind the axis |

- The tension the belly carries passes 10–12 mm behind the axis at every station from the third (station 0: +2.4 mm): the body runs along the forearm and its origin holds it there. **Bound over 31 mm of the humerus (114 nodes, 451 N of pull among them for an 89 N resultant), the origin works as a clamp**: it carries a couple, so the line of the force need not pass through the origin, as a tendon's must.
- **Where the atlas binds it is not where ECRB arises.** On the atlas (measured here, `target/runs/scripts/bernholt_points.py`), ECRB's contact with the humerus runs from 7.2 mm below to 24.9 mm above the lateral epicondyle along the humerus's axis, and its surface near the epicondyle lies 4–11 mm *behind* it. `bernholt2020` (10 male arms, Table 2, read again this round) puts ECRB's footprint from the epicondyle (its proximal point 0.1 mm proximal, **5.5 mm anterior**, 3.7 mm medial) down to 20.7 mm distal and **18.2 mm anterior**, across the radiocapitellar joint onto the capsule; the region above the epicondyle is ECRL's (4.2 mm below to 45.2 mm above). Bernholt's proximal point lies 9.8 mm from the atlas's ECRB surface, the distal one 17.6 mm.
- Probes (measured; 60° and 90° half active): the origin kept within 5 mm of the line muscle's origin point (9 vertices, a near pin 10 mm above and 6 mm behind the epicondyle): **+3.6 and +10.6 mm**; within 8.7 mm (36 vertices): −1.1 and +5.5 mm; the atlas contact within Bernholt's proximodistal band (5 vertices, all behind the epicondyle): −10.5 mm at 60°. **It is where the origin's pull acts, not the cubes, the contact or the tendon line, that sets the sign** (round 19 showed the same at every cube size).
- *Our arithmetic*, a pin at a point (h above the axis, a in front) pulled along the forearm: lever `h sin θ + a cos θ`. Ettema's means fit `h` = 11.0, `a` = −7.7 mm, a point 6 mm above and 2 mm behind the lateral epicondyle: his strings ran from the epicondyle, where the common extensor origin begins.

### 2.3 The fix: a tendon of origin from the measured footprint

ECRB arises by a tendon (`bernholt2020`; R22b). Built (`arm_builder/src/tissue_forearm.rs`, `biomech_arm` `OriginTendonDefinition`, `MuscleBody::origin_tendon`):
- `tissue-forearm-spec.toml`'s `origin_tendon`: Bernholt's proximal point, laid on the atlas from its lateral epicondyle in the humerus's anatomical axes (registered: three parameters, `register/tissue.toml`). **Judged:** the tendon is attached where the footprint begins; the footprint's capsular part is not modelled (the capsule is not a body).
- The builder cuts the atlas surface through that point, square to the line muscle's first span, keeps the part beyond it (0.49 cm³ above it is dropped: the body is 18.35 cm³, the line muscle's 18.96 cm³ still sets its force) and makes the cap its origin (34 vertices, 0.97 cm²); nothing binds it.
- A tendon line (`biomech::tissue::tendon_line`, unchanged) pulls the cap from the point, its path a 1 mm stub on the humerus (`ORIGIN_TENDON_STUB`: the stub's pulls cancel on the bone). It has the line muscle's tendon curve and atlas-pose strain, as the insertion's tendon has; its slack length comes off the body's remaining tendon too. A body's first tendon state stays its insertion's (`balance_cap::body_pulls` reads only that one).

Measured (alone, half active; the test, on the merged base):

| Flexion | Moment | Tendon tension | **Lever** | Ettema's three arms | Line model |
|---|---|---|---|---|---|
| 60° | +0.312 N·m | 74.5 N | **+4.2 mm** | 0.7–13.9 | +6.4 |
| 85° | +0.348 N·m | 71.4 N | **+4.9 mm** | 1.3–17.0 | +13.1 |
| 110° | +0.319 N·m | 67.7 N | **+4.7 mm** | 3.4–19.7 | +17.7 |

- **The test passes**: the body flexes, inside all three ranges, below their means (5.7, 9.9, 13.0 mm). The tendon of origin is 12.6–12.9 mm long; contact with the radius takes −0.14 to −0.15 N·m.
- It now pulls 0.80 (60°) and 0.82 (12°) of its line muscle half active, against 0.995 and 0.955 bound (round 19, 3 mm): its fibres work shorter. That ratio is a comparison with the model's own line, not a measurement.
- Without the cut (the tendon from Bernholt's point to the atlas's whole contact, 21.5 mm away), the freed body slid 15–20 mm distally and both tendons went slack (1 N half active): the atlas draws the body reaching past its measured origin. With the cut the first balance needs no more than the default 400 iterations.

### 2.4 ECRL

ECRL's body also extends the elbow (round 17: −9.2 mm at 90° against its line's 27.9; Ettema's ECRL 14.1–51.1 mm, flexion), but **this fix does not apply**: its atlas contact with the humerus (4.3 mm below to 48.7 mm above the epicondyle, 461 mm²) is Bernholt's measured fleshy origin (4.2 below to 45.2 above, 451 mm²), so a long bound origin is right for it. Round 18 traced its moment to its bindings at the hand and its contact with the forearm bones; it reaches its insertion as a body and has no tendon line. Its fix is the forearm stage's: its junction cut and its tendon carried as a line, as ECRB's is (for the F-stage that builds ECRL's tendon).

## 3. Why the default curl got worse with the share rule (question 3)

### 3.1 What the logs show (round 19's default curl against round 18's and P19's base)

- **Iterations:** round 19's default took 12,763 against round 18's 12,524 (+2 %, inside P19's measured reproducibility of about a fifth). The "about 7,400" is P19's base, before round 18's sleeve, septa and every pair kept apart. **The share rule did not make the curl dearer.**
- **The controller's table** (round 19 against P19's base; wanted, model-error estimate, tissue moment, line muscles in the same state): within 0.3 N·m to 0.7 s; at 0.80 s +10.88 against +9.12, −8.12 against −6.06, 6.43 against 6.60, 16.95 against 13.94 N·m; at 1.20 s −19.77 against −12.46 (model error), tissue 5.71 against 5.78, lines 27.15 against 19.02. **The tissue delivers the same moment; the controller asks for it with more activation** from 0.75–0.8 s (65–80°) on.
- **Activations at the end** (round 19 / P19's base): biceps long 0.312 / 0.235, short 0.268 / 0.202, brachialis 0.670 / 0.501, brachioradialis 0.460 / 0.346, ECRL 0.220 / 0.151: all about ×1.33. Halfway through the move they differ by under 10 %.
- **The bodies' pulls at the end:** brachialis 141.9 N at 0.670 (round 18: 171.0 N at 0.520): **more activation, less pull**; ECRL 25.3 N at 0.220 (25.2 at 0.151: its fibres are short at 110°, R14k); biceps long 46.2 against 31.5 N; brachioradialis 76.3 against 56.8 N.
- **The paired contact** reaches the check's 1.00 mm at 0.75 s, biceps long in brachialis (round 18: 0.40 mm), where the curls part. Round 18's volume diagnosis found the same pair costing the brachialis its pull (biceps pressing 90.5 N into it).
- The forearm's line muscles beside the bodies help more, not less (their elbow moment up to +1.58 against +1.22 N·m), so they are not the cause.

### 3.2 Reading and what is left

**(judgement)** The share rule changed the elbow's tissue in two ways: ECRL's body grew 30 % (25.28 → 32.91 cm³) at the front of the lateral elbow, and the builder's overlap pass moved the other bodies' surfaces (about 0.1 cm² of area). The curls part where the front-of-elbow pair reaches its contact limit, and from there brachialis loses pull as the controller raises every activation: a feedback the larger ECRL or the moved shapes may start. ECRL's own wrong-signed moment is too small to explain it (round 18: −0.3 to −0.4 N·m fully active at 80–90°). **The deciding run is not made:** the variant `ecrl-atlas-size` (`models/arm/variants.toml`; ECRL's line and body at the atlas size, everything else committed) is built for it. A static comparison of the nine bodies at 110° (`measure_the_flexors_together…`) was started and stopped: at this machine's load it turned the elbow only 10° in 8–16 min. No modelling error was found, so nothing was changed for question 3.

## 4. The long triceps after joint round 16 (the lead's addition)

After merging joint round 16, `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` failed: the long head on 5 mm cubes, half active at 60°, pulled **259.0 N against its line muscle's 257.0 N (1.008)**, against the band 0.85–1 (round 18: 0.944).

Separated by swapping the merged tissue's parts (`KENOMA_VARIANT`, the test now reads a variant's tissue; measured, 60° half active, body pull and ratio; the line muscle 257.0 N in every case):

| Muscle shapes | Bones | Body | Ratio | Contact with the ulna |
|---|---|---|---|---|
| round 19's | round 19's | 242.4 N | 0.943 | 0 N |
| merged | round 19's | 245.0 N | 0.953 | — |
| round 19's | merged (beak extended) | 252.9 N | 0.984 | 10.9 N |
| merged | merged | 259.0 N | **1.008** | 14.5 N |

- **The extended olecranon is the cause**, with the overlap pass's new shapes adding a little. The beak, 3.56 mm longer, now presses the long head's tendon next to its insertion with 11–15 N (centre of pressure 11 mm along the forearm, 12 mm behind the axis); the bound nodes take that push as well as the tension, so the binding's force exceeds the tension. The elbow moment hardly moves (−5.08 against −4.91 N·m).
- **Why the tendon was free there:** the triceps heads are bound only beyond the posterior capsule's insertion, 7.4 mm from the olecranon's tip (`wegmann2022`), and the tissue builder measured that from the atlas's landmark, the tip as drawn. Joint round 16 moved the tip 3.56 mm; the bound region began 11 mm from the new tip, leaving the extended beak under unbound tendon.
- **Fix:** the builder measures footprints from the tip as built (`Atlas::on_built_ulna`, the ulna's own correction applied to the landmark; only the tissue footprints use it). Wegmann's distance is unchanged. The long head's insertion is now bound over 459 mm² (81 vertices, 7.7–18.3 mm from the tip; was 250 mm², 7.4–14.7 mm from the drawn tip), the lateral head 217 mm² (161), the medial 751 mm² (677).
- **The test passes**: 0.878 at 11.9° and **0.945** at 60° (0.873 and 0.943 before the merge). Nothing was loosened.
- The long head's bound area is now twice `wegmann2022`'s superficial footprint, 218 ± 41 mm² (round 17 noted 254 within it). The rule binds every part of the contact beyond the capsule; a measured far end (Wegmann: the superficial insertion ends 26.7 mm from the tip) would bound it, but the contact ends at 18.3 mm, so the area is the contact's width, not its length **(judgement; for the book pass and a later round)**.
- The default tissue changed with it (all three heads' insertions), so the default curl's inputs moved (section 5.2).

## 5. ECRB's staged curl, run to the end (question 4)

### 5.1 ECRB's curl (base `d8235990`: joint round 16 merged, the triceps fix; before R26b)

`tissue_lift.rs`, `TISSUE_FOREARM=extensor_carpi_radialis_brevis`, `TISSUE_PATH=near`, 8 threads, 45 W, load 16–33.

- **First balance:** failed at the cap of 400 iterations, 0.110 N left at (92.5, 940.0, 259.5) mm, mid-forearm beside pronator teres, brachioradialis, ECRL and ECRB (with ECRB's pair laws replaced by contact: 1.66 N). With 2,000 allowed (`SOLVER_ITERATIONS`, setup check): **balanced in 1,261 + 73 iterations**, 6.6 line-search trials an iteration, 86 % of steps cut: the body, held only by its two tendons, slides slowly to its place. **`SETTLING_ITERATIONS` raised 400 → 2,000** (`tissue_arm.rs`): a first balance that balances sooner is unchanged (the default's takes 197). Then 1,278 s; turning to 20° 2,936 s (45 W).
- **The curl**, stopped at 0.66 s when the base moved (iterations, solves; this run / round 19's ECRB / round 19's default): 0–0.3 s 1,421, 63 / 979, 65 / 953, 63; 0.3–0.6 s 1,761, 60 / 1,178, 60 / 935, 60; 0.6–0.66 s 778, 12 / 358, 12 / 218, 12. Elbow at 0.66 s 57.76° (round 19's ECRB 57.73°, default 57.85°).
- The new base's default is as dear (5.2), so this run's 1.5 times round 19's ECRB cannot yet be laid on the tendon of origin.

### 5.2 The default curl on the new base (`46974860`: R26b merged)

Same settings. First balance 483 s, turning 1,052 s (45 W); **stopped at 0.66 s** by the wind-down, 57.82° (round 19: 57.85°), **4,393 iterations against round 19's 2,106** to the same time (0–0.3 s 1,516 against 953; 0.3–0.5 s 1,122 against 504; 0.6–0.64 s 818 against 145). R26b's 12-step turning took 1,100 iterations against 814 (the lead's figure); joint round 16 and this round's triceps footprints (the long head now bound next to the beak) changed the tissue too. Which of the three doubles the curl's cost is not measured.

### 5.3 Not made default

ECRB's curl did not complete, so **ECRB stays staged** (the owner's rule). Its measured test (section 2.3) passes.

## 6. Checks

- **Not run (the lead's wind-down):** the workspace tests, clippy, `arm_builder --check`, `./book/build.sh`, labcheck. Proofs not touched. **The last merge of `feature/accurate-arm-baseline` (`314e9805`, which changed `spec.toml` and `arm.json`) was not followed by a builder run**: run `cargo run -p arm_builder` (and `-- --volume`) first when resuming, since this round's builder changes (the triceps footprints, ECRB's cut) must be regenerated over the other side's inputs.
- **Run:** `python3 tools/book/sources.py check`: 2,139 sources ok (the three origin-tendon parameters registered). `cargo run -p arm_builder` and `-- --volume` rebuilt every output on the merged base (committed). `cargo check -p arm_builder -p biomech_arm --tests` clean before the last merges; `cargo fmt` on the two crates (unrelated files it touched were restored).
- **Tests run, passing:** `the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do` (new; on `6227ab49` and `36392b7c`); `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` (0.878, 0.945 on `d8235990`; not re-run after R26b, which changed pronator teres only).
- **Base failures:** about 35 by the lead's count; not re-counted this round.
- **Toggles:**

| Toggle | Default | Effect |
|---|---|---|
| `TISSUE_FOREARM` (staged bodies) | none | ECRB, now held by its tendon of origin |
| `TISSUE_FOREARM_JSON`, `TISSUE_FOREARM_CUBES=arm`, `TISSUE_FOREARM_LAWS=none`, `TISSUE_ORIGIN_PATCH` | — | diagnoses: another staged file; the arm's cubes; no pair laws; the origin kept near a point |
| `TISSUE_NODE` (turning report) | — | describes one node |
| `SOLVER_ITERATIONS` (cost check) | 400 | iterations a search may take |
| variant `ecrl-atlas-size` | — | ECRL at its pre-share size (question 3) |

## 7. For the owner

1. **ECRB's origin.** The atlas draws ECRB behind and above the lateral epicondyle, where `bernholt2020` measured ECRL's origin. Held by a tendon of origin from Bernholt's footprint (its proximal point, a judgement), the body flexes the elbow within Ettema's three arms. Should the other common-extensor bodies (ED, ECU, EDM) take the same rule when built?
2. **ECRB's curl** was stopped twice by base changes; with the tendon of origin it needs a long first balance (1,261 iterations). Run it to the end on the merged base as the next long run?
3. **The default curl's cost doubled on the merged base** (4,393 against 2,106 iterations to 0.66 s). Separating R26b, joint round 16 and the triceps footprints is the next measurement before anything is judged by cost.
4. **The triceps' bound insertion** is now twice `wegmann2022`'s superficial footprint (459 against 218 ± 41 mm²), because all the contact beyond the capsule is bound. Bound it by Wegmann's far end, or by area?

## 8. How to resume

The scratch scripts and logs were in the worktree's `target/runs/`, deleted at the wind-down. The curl is `tissue_lift.rs`'s measurement with `TISSUE_PATH=near`, `NEAR_BALANCE_CSV` and `TISSUE_RECORDING_OUT`; the cost check is `solver_cost.rs`'s.
1. The setup and 12 steps on the merged base, then with the triceps footprints measured from the drawn tip, to separate section 5.2's cost (counts, not wall times).
2. The default 2 kg curl on the merged base to the end; if met, re-record `models/arm/recordings/elbow-curl.kenrun` (the triceps footprints and R26b changed its inputs).
3. ECRB's curl to the end (`TISSUE_FOREARM=extensor_carpi_radialis_brevis`); if met with its checks, make it the default (its measured test already passes).
4. Question 3: the `ecrl-atlas-size` variant's curl against step 2's.
5. For P20: the three remedies of section 1.2, measured on the 12 steps with ECRB staged.
6. The checks of section 6.

## Sources

Registry ids used: `ettema1998`, `bernholt2020` (its note gains Table 2's ECRB and EDC points), `cohen2008`, `bunata2007`, `an1981`, `amis1979`, `lieber1997acta`, `ramsay2009`, `holzbaur2005`, `holzbaur2007vol`, `wegmann2022`, `blaker2026`, `murray2002`. New sources: none (the helper's search found no new primary measurement; the MoBL-ARMS model file it read, the ESM of doi:10.1186/s12938-016-0291-x, was used for one model number quoted above and is not registered).
