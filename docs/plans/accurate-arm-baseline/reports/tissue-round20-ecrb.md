# Tissue round 20: ECRB's cost, ECRB's elbow moment, the share rule's curl, and the triceps after joint round 16

Lane T, 2026-11-28. Base `feature/accurate-arm-baseline` at `af85a62f` (tissue round 19 merged), merged forward to `61fa1595` (joint round 16, hand H2c) and then to the base with R26b (pronator teres's fibres). The lead's decisions on round 19's questions: diagnose a staged ECRB body's cost before running its curl; settle the sign of its elbow moment against a measured moment arm; find why the default curl got worse with the forearm share rule; then run ECRB's curl once. Added by the lead during the round: the long triceps' body test that fails after merging joint round 16.

**Labels.** *Measured* is a number this round's runs printed (logs were in the worktree's `target/runs/`, not committed, deleted at the wind-down). **(judgement)** marks a reading no measurement decides. *(our arithmetic)* marks a number computed here. Registry ids are in `reference/sources/`. The machine ran two other lanes' curls beside this round's (load 16–29): wall times are for the record; the comparisons rest on counts.

## Summary

**Resumed the same evening (section 9; 45 W throughout).** What the resumed half found:

| Item | Outcome |
|---|---|
| Builder after the base merge | reproduced every committed output; both `--check`s pass |
| The long triceps over its measured footprint (lead's decision) | **Built:** `wegmann2022`'s superficial insertion, 14.7–26.7 mm from the tip as built (derived; `keener2010` 14.8 mm). Atlas: **140 mm²** (the atlas's long head ends 18–20 mm from the tip; Wegmann 218 ± 41); volume: **221 mm²**. Body test **passes** (0.860, 0.963). Cost: the alone-body's lever at 60° falls to 16.5 mm (was 21.1; `murray2002` 18–28 mm), the tendon now lying on the olecranon |
| T-B1 (ST1) | **Still fails:** 4.47 mm at the landmark, 5.29 mm about the tip as built (bound 0.2 mm); the atlas draws the tendon 3–9 mm above the tip's first 5 mm; waits for ST2/ST3 |
| Why the default got 2.1× dearer (12 steps, counts) | **The 459 mm² triceps binding** of this round's first half: first balance ×4.5 iterations and ×18 trials, turning ×1.6–1.8. R26b's pronator teres, the filler, joint rounds 16–17 and R26a: within the noise (a 10⁻⁵ perturbation moves the 12 steps 12–27 %) |
| Default curl, pre-M1 | **MET**, 0.04° off, stray 1.24°, contact under 0.71 mm; **12,340 iterations** (round 19 12,763); to 0.66 s 2,606 (the doubled run 4,393) |
| ECRB's curl to the end | motion met (0.12°, stray 1.21°); **contact not** (1.06 mm between kept pairs; ECRL in ECRB 1.83 mm); 16,000 iterations (×1.30). **ECRB stays staged** |
| Default re-recorded on M1's base | **MET with its checks** (0.10°, stray 2.14°, contact 0.92 / 0.80 / 0.75 mm); **18,346 iterations** (×1.49 pre-M1); the relaxed lateral triceps' body pulls 177.5 N against its line's 8.8 N (M1's curve mismatch, the next tissue round's). `elbow-curl.kenrun` committed |
| `ecrl-atlas-size` (question 3) | stray 1.70° against 2.14°, 15,203 iterations, activations ×0.82; **not attributed** to ECRL: the lateral triceps' passive pull also differs (73.9 against 177.5 N) |

**First half: wound down early at the lead's request** (the owner needed the machine): two curls were stopped part-way and the final checks were not run. Sections 1–8 are what was done and measured then.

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

**After the resumed half (section 9):**

5. **The long triceps' footprint on the atlas** binds 140 mm² because the atlas's tendon ends 6–8 mm short of Wegmann's measured insertion; the volume path's surfaces reach 221 mm². Should the atlas tendon be extended to the measured insertion, or is the volume path the place where size and place are both met?
6. **The long head's lever, alone at 60°,** fell from 21.1 to 16.5 mm (Murray's 18–28 mm) once freed over the deep insertion. Is a three-heads-together lever test, against `murray2002`, the like-for-like check to add before judging it?
7. **ECRB's contact with ECRL** (1.06 mm, 1.83 mm of overlap) is now what keeps ECRB staged. Measure the pair's shapes as built against the 30 % larger ECRL next, before the tissue takes M1's curve?

## 8. How to resume

*(The first half's list; items 1–4 and 6 are done in section 9, item 5 is still P20's.)* The scratch scripts and logs were in the worktree's `target/runs/`, deleted at the wind-down. The curl is `tissue_lift.rs`'s measurement with `TISSUE_PATH=near`, `NEAR_BALANCE_CSV` and `TISSUE_RECORDING_OUT`; the cost check is `solver_cost.rs`'s.
1. The setup and 12 steps on the merged base, then with the triceps footprints measured from the drawn tip, to separate section 5.2's cost (counts, not wall times).
2. The default 2 kg curl on the merged base to the end; if met, re-record `models/arm/recordings/elbow-curl.kenrun` (the triceps footprints and R26b changed its inputs).
3. ECRB's curl to the end (`TISSUE_FOREARM=extensor_carpi_radialis_brevis`); if met with its checks, make it the default (its measured test already passes).
4. Question 3: the `ecrl-atlas-size` variant's curl against step 2's.
5. For P20: the three remedies of section 1.2, measured on the 12 steps with ECRB staged.
6. The checks of section 6.

## 9. Resumed (2026-11-28, evening, 45 W)

The round resumed on a free machine (load 10–30 from other lanes' builds; every timing below at 45 W). Setup: `feature/accurate-arm-baseline` fast-forwarded, the wound-down branch (`worktree-agent-aa5504e69adbc1923`, 12 commits) merged (one conflict, `solver_cost.rs`: P20's `force-tolerance` and this round's `SOLVER_ITERATIONS` both kept), and the base merged again before the curls (hand H2h, the carpus CT-bias variant, research rounds R36a–R41a; no model change but `arm.json`'s thumb). Scratch files in the worktree's `target/r20/`, not committed.

### 9.1 The builder after the base merge

`cargo run -p arm_builder` and `-- --volume` on the merged base reproduced every committed output byte for byte (the merge's `spec.toml` and `arm.json` changes do not reach the tissue). `--check` and `--volume --check` pass.

### 9.2 The long triceps over its measured footprint (the lead's decision)

**The measurement.** `wegmann2022` (read in full; 82 paired formalin-embalmed elbows of 41 donors, 20 M, 21 F, 84 ± 9 y; calibrated photographs, Table 1): the posterior capsule inserts over 7.4 ± 1.5 mm from the tip, then the medial head's deep muscular insertion (5.5 ± 1.3 mm), then the superficial tendinous insertion of the long and lateral heads, 12.0 ± 1.5 mm high and 218.2 ± 41.2 mm² in area, ending at the olecranon's height, 26.7 ± 2.3 mm from the tip. So the long head's insertion begins 26.7 − 12.0 = **14.7 mm** from the tip *(our arithmetic)*; `keener2010` (abstract, 36 elbows) measures 14.8 mm from the tip to the tendon's footprint. The footprint is now `start` 14.7 mm (derived), `length` 12.0 mm (measured), from the tip as built (`tissue-spec.toml`, registered in `register/tissue.toml`).

**What it binds** (measured, builder):

| Surfaces | Before (from the capsule's end) | Now (the measured footprint) | Wegmann |
|---|---|---|---|
| atlas (`tissue.json`, the default) | 459 mm², 81 vertices, 7.7–18.3 mm | **140 mm²**, 39 vertices, 14.7–18.3 mm | 218 ± 41 mm², 14.7–26.7 mm |
| the labelled volume (`tissue-volume.json`) | 420 mm², 7.5–24.2 mm | **221 mm²**, 74 vertices, 14.7–24.2 mm | |

On the atlas the place is the measured one but the area is 1.9 SD below Wegmann's mean: **the atlas's long head ends 18–20 mm from the tip** (a probe of the surfaces, `target/r20/scripts/tri_probe.py`: no vertex of the body lies beyond 20 mm), where the measured insertion runs to 26.7 mm. On the volume's surfaces, which reach 24.2 mm, size and place both match. Extending the atlas tendon is not done here **(judgement: a geometry change for the volume path or a later round)**.

**The triceps body test** (`a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`, 5 mm cubes, half active): **passes**, body over line **0.860** at 11.9° and **0.963** at 60° (0.878 and 0.945 with the 459 mm² binding, re-measured on this base). Nothing was loosened.

**A consequence to weigh (measured, `measure_how_a_body_turns_the_elbow`, long head alone, 5 mm, 60°, half active):**

| | 459 mm² from the capsule's end | 140 mm² measured footprint | Line muscle |
|---|---|---|---|
| moment on the forearm | −5.13 N·m | **−3.86 N·m** | −5.59 N·m |
| insertion pull, its lever | 242.7 N, −21.1 mm | 247.3 N, **−16.5 mm** | 257.0 N, −21.8 mm |
| contact on the ulna | 0 N | 30.8 N (centre of pressure 12.4 mm along) | — |

Freed between the capsule's end and the superficial insertion, the tendon lies on the olecranon over 7.7–14.7 mm, and the line of the whole body moves 4–5 mm toward the axis at every station from the belly's last third on. `murray2002` (10 arms) measures triceps's peak extension moment arm 23 ± 3 mm (18–28 mm) at 44° (31–62°): **the alone-body's 16.5 mm lies below that range; with the 459 mm² binding it lay within it.** In the curl the triceps are relaxed (activation 0.01), so the curl hardly sees it; a triceps-driven test would. In vivo the tendon there lies on the medial head's deep insertion and the deep bundle (`yamamoto2026`), which the single-body test leaves out **(judgement: the like-for-like check is the three heads together, not the long head alone)**.

**T-B1** (ST1's bursa check, read from the new recording, section 9.4): see the table there.

### 9.3 What made the default curl dear: the setup and 12 steps (counts)

`solver_cost.rs` `measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`, 8 threads, 45 W, on this branch's code with the tissue swapped (`KENOMA_VARIANT`, directories under `models/arm/variants/`, not committed): the default with the measured footprint; the tissue as committed before it (459 mm², from the tip as built); the tissue built with this round's two triceps changes undone (from the drawn tip, 250 mm², round 19's rule); that with pronator teres as before R26b (its two lines' fibre and tendon lengths and peak forces from `eca6931c^`'s `arm.json`, its origin from that `tissue.json`); and that with the filler off (`TISSUE_FILLER`, now read by the cost check too). Two runs repeat with the Levenberg–Marquardt shift perturbed by 10⁻⁵ (`lm=100.001`) to show the noise.

| Tissue | First balance: iterations, trials | Turning to 20°: iterations, factorisations, trials | 12 steps: iterations, factorisations, trials |
|---|---|---|---|
| round 19 (`af85a62f`, 30 W, section 1.1) | 299, 505 | 852, 2,148, 2,264 | 218, 367, 376 |
| **measured footprint (default now)** | 408, 735 | 1,337, 3,486, 3,503 | **220**, 409, 392 |
| — the same, `lm=100.001` | 390, 667 | 1,180, 3,062, 3,118 | 193, 322, 317 |
| **459 mm² from the built tip** (committed before) | **1,072**, 6,713 | **1,651**, 3,951, 10,348 | **395**, 748, 2,284 |
| from the drawn tip (round 19's rule) | 239, 362 | 937, 2,186, 2,586 | 360, 730, 1,072 |
| — the same, `lm=100.001` | 235, 396 | 1,074, 2,457, 3,250 | 264, 481, 617 |
| — with pronator teres before R26b | 274, 462 | 793, 1,813, 2,349 | 272, 481, 741 |
| — and the filler off | 292, 491 | 814, 1,858, 2,689 | 260, 477, 710 |

- **The noise:** a 10⁻⁵ change of one constant moves the 12 steps by 12–27 % and the turning by 12–15 %, so differences smaller than about a fifth are not resolved by single runs.
- **The 459 mm² binding is what made the default dear.** Against round 19's rule it took 4.5 times the first balance's iterations and 18 times its line-search trials, 1.6–1.8 times the turning's and 1.1–1.5 times the steps' iterations (2–4 times their trials). The stopped default of section 5.2 (first balance 483 s, 4,393 iterations to 0.66 s) ran on it.
- **R26b's pronator teres and the filler:** within the noise (turning 793–814 against 937–1,074; steps 260–272 against 264–360).
- **Joint rounds 16 and 17, R26a and the rest of the base:** the drawn-tip tissue with pronator teres restored costs what round 19's did (274 / 793 / 272 against 299 / 852 / 218), so together they are within the noise. Not separated further.
- **The measured footprint** costs less than the 459 mm² binding everywhere, but its first balance (390–408) and turning (1,180–1,337) remain 1.2–1.7 times the drawn-tip tissue's: the tendon freed over the olecranon settles onto it. Its steps are the cheapest measured.

### 9.4 The default 2 kg curl on the merged base

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near`, `TISSUE_VERBOSE=1`, 8 threads, 45 W, load 10–20, the measured footprint, base `8b48da7b` + `2f041e18`.

- **MET:** the elbow ends **0.04°** from 110°, strays at most 1.24° from the move's start on (1.33° in the lead-in); a contact point 0.61 mm into bone (`triceps_lateral` in the humerus at 0.88 s), the pairs kept apart within 0.71 mm, the deepest overlap of surfaces 0.40 mm; all within the 1 mm the curl asserts. Energy accounted to 0.0000 J.
- **Cost (counts):** **12,340 iterations** (round 19's default 12,763; P20's new default 10,267–12,439), 13,275 assemblies, 27,023 factorisations, 26,078 line-search trials, 935 searches; 340 steps in 4,035 s (11.9 s a step, 45 W). Per step's own counts (the measure section 5.2 used): to 0.3 s **820** (round 19 953; the stopped run 1,516), to 0.66 s **2,606** (2,106; 4,393), the whole curl 6,203. **The doubling is gone**; to 0.66 s it is 1.24 times round 19's, inside P20's band of about a fifth.
- **The controller** (wanted / model-error estimate / tissue moment / line muscles in the tissue's state): at 0.80 s +8.57 / −7.85 / +7.02 / +15.42 N·m (round 19: +10.88 / −8.12 / 6.43 / 16.95); at 1.20 s +8.02 / **−15.19** / +5.44 / 21.56 (round 19: −19.77 and 27.15; P19's base −12.46 and 19.02).
- **At the end** (activation; body pull): biceps long 0.270, 34.8 N; short 0.233, 17.8 N; **brachialis 0.582, 186.4 N**; brachioradialis 0.401, 66.6 N; ECRL 0.186, 36.5 N (round 19: 0.312, 0.268, 0.670 and 141.9 N, 0.460, 0.220). The activations are 1.15 times P19's base's, not round 19's 1.33, and brachialis pulls more than in round 18 (171.0 N) **(judgement: question 3's "worse with the share rule" was, at least in part, the run-to-run branch P20 found, the long head of biceps against brachialis; see 9.6)**.
- **Not recorded by this run:** the recording's relative path failed to open after the curl (the test runs in the crate's directory), so the run's numbers above stand but `elbow-curl.kenrun` is written by the re-run of section 9.7, made last so that a merged M1 is recorded once.

### 9.5 ECRB's staged curl, to the end

Same settings with `TISSUE_FOREARM=extensor_carpi_radialis_brevis`, the same base as 9.4 (before M1), 19:43–22:11 at 45 W, load 8–12 (the `ecrl-atlas-size` curl ran beside it from 21:47, on the owner's word).

- **The first balance: 161 s** (with the 459 mm² triceps binding it had taken 1,261 + 73 iterations and 1,278 s); turning 627 s.
- **Motion met:** ends 0.12° from 110°, strays 1.21° from the move's start (1.25° in the lead-in).
- **Contact not met:** a contact point 0.79 mm into bone (`triceps_lateral` in the humerus at 1.18 s); **the pairs kept apart reach 1.06 mm** (the curl asserts under 1 mm; the default 0.71 mm); the deepest overlap of surfaces **1.83 mm, ECRL in ECRB at 1.00 s** (the default 0.40 mm). The run then stopped in the bone-strain budget (`NoMuscle("extensor_carpi_radialis_brevis")`: the line model the budget uses had only the nine elbow muscles; fixed in `tissue_lift.rs`, `d3688a42`, compiled but not run with a staged body), so no recording was written; the contact assertion that follows would have failed at 1.06 mm.
- **Cost (counts), against the default (9.4):** 16,000 iterations (12,340; ×1.30), 1,214 searches (935), 17,214 assemblies (13,275), 33,042 factorisations (27,023), 31,689 trials (26,078). Per step: to 0.66 s 3,041 (2,606), to the end 9,705 (6,203); **the hold's last 0.3 s 2,263 against 688 (×3.3)**, where round 19 also found ECRB dearest. Steps' wall time 8,086 s (23.8 s a step; the default 11.9 s, a different load).
- **ECRB itself:** at the end activation 0.097, body pull 19.3 N (its line in the same state 23.1 N). The others hardly move: brachialis 0.590 and 186.8 N (default 0.582, 186.4 N); the model-error estimate at 1.20 s −15.75 N·m (−15.19).
- **Not made default** (the owner's rule: the curl must meet its checks): the contact between ECRB and ECRL exceeds the 1 mm limit. ECRB's measured elbow test (section 2.3) still passes. **(judgement)** The pair presses where the share rule grew ECRL by 30 % (section 3.2); whether the two bodies' shapes as built leave room for that is the first thing to measure (`measure_where_the_recorded_bodies_overlap` on a recorded ECRB curl, now that it can be recorded).

### 9.6 The default re-recorded on M1's base, and the `ecrl-atlas-size` curl beside it

M1 (the passive round) merged while ECRB's curl ran; it and neurovascular round 3 were merged (`a50f97b2`, `4f2c6b0f`), `tissue.json` rebuilt over both sides, and the volume's tissue regenerated in the same merge (M1's `000ca2ea` had changed fibre lengths without it; `--volume --check` passes after). **The tissue keeps the old passive curve** (the lead: the next tissue round's). The default curl was re-recorded once on that base (`models/arm/recordings/elbow-curl.kenrun`), and the `ecrl-atlas-size` variant, rebuilt on the same base (`KENOMA_VARIANTS=ecrl-atlas-size`), ran beside it on the owner's word (both 45 W; load 3–10).

| | Default, pre-M1 (9.4) | **Default on M1 (recorded)** | `ecrl-atlas-size` on M1 | M1's own run (its report) |
|---|---|---|---|---|
| ends off 110°; stray from the move's start | 0.04°; 1.24° | **0.10°; 2.14°** | 0.16°; 1.70° | 0.0°; 2.98° |
| into bone; between kept pairs; surfaces' overlap | 0.61; 0.71; 0.40 mm | **0.92; 0.80; 0.75 mm** | 0.55; 0.42; 0.39 mm | 1.57 mm into a muscle (fails) |
| iterations; searches | 12,340; 935 | **18,346; 1,344** | 15,203; 1,043 | 19,793 |
| factorisations; line-search trials | 27,023; 26,078 | 38,048; 36,004 | 33,302; 34,048 | |
| per step: to 0.66 s; 0.9–1.1 s; whole | 2,606; 1,015; 6,203 | 3,259; **3,421**; 11,028 | 2,425; 1,195; 8,044 | |
| model-error estimate at 1.70 s | −16.2 N·m | **−23.1 N·m** | −17.2 N·m | −28.6 N·m |
| end activation: BL, BS, BA, BR, ECRL | 0.270, 0.233, 0.582, 0.401, 0.186 | 0.416, 0.254, 0.672, 0.471, 0.203 | 0.340, 0.208, 0.548, 0.385, 0.153 | BA 0.80 |
| end pull: brachialis; triceps lateral (relaxed) | 186.4; 90.5 N | 191.1; **177.5 N** (its line 8.8 N) | 169.4; 73.9 N | |
| steps' wall time | 4,035 s | 4,881 s | 4,175 s | |

- **The recorded default meets the claim and its contact checks** (MET, 0.10°; under the 1 mm limits), where M1's single run failed contact at 1.57 mm; it strays 2.14°, nearly twice the pre-M1 1.24°, and costs **1.49 times** the pre-M1 default's iterations (most of it at 0.9–1.1 s, ×3.4).
- **The mismatch M1 reported shows in the relaxed triceps:** the lateral head's body pulls 177.5 N at the end against its line's 8.8 N (M1 shortened the triceps' operating length on the lines; the bodies keep the old curve), and the controller's model-error estimate grows to −23.1 N·m. **(judgement)** This is the tissue curve's mismatch the next tissue round owns, not this round's footprint.
- **Question 3 (the share rule's stray), not settled:** with ECRL at its atlas size the curl strays less (1.70° against 2.14°), costs 0.83 times, and ends with activations 0.82 times the default's; but the relaxed lateral triceps also pulls 73.9 N rather than 177.5 N, though its tissue is the same to 0.1 % of the insertion's area (the variant's other bodies differ only by the overlap pass, by under 0.3 % of any attachment). Single runs, P20's branch spread (up to 0.054 in an activation, 21 N in a pull) is smaller than these differences, but the lateral triceps' passive pull, which ECRL does not touch, differs most **(judgement: the difference is the relaxed triceps' branch under the mismatched curve more than ECRL's size; repeat both after the tissue takes M1's curve)**.
- **T-B1** on the recording (`measure_the_triceps_tendon_on_the_olecranon_in_the_recorded_curl`; the smallest gap among each body's vertices within 10 mm of the tip, outside its insertion):

| Tip | Long head: first frame, closest (at), last | Lateral | Medial | Largest of the three |
|---|---|---|---|---|
| the landmark (ST1's reading) | 4.47, 0.00 (0.85 s), 0.02 mm | 4.11, 0.33 (1.10 s), 1.25 mm | 0.82, 0.12 (1.20 s), 0.19 mm | **4.47 mm** |
| as built (`TISSUE_TIP=built`, new) | 4.47, 0.00 (0.85 s), 0.02 mm | 3.51, 0.33 (1.10 s), 1.25 mm | 5.29, 0.12 (1.20 s), 0.19 mm | **5.29 mm** |

  **T-B1 still fails in near extension** (R14e's bound 0.2 mm): the long head now lies on the bone from 0.85 s (85°) and the lateral and medial heads from about 1.1 s, but at 20° all three bodies are 3.5–5.3 mm off the tip. The measured insertion changes where the long head is held (14.7 mm on), not where the atlas draws its tendon near the tip, 3–9 mm above the bone over the first 5 mm (the probe of 9.2); what fills that space in vivo (the posterior fat pad, the bursa, the deep bundle, `yamamoto2026`) is ST2's and ST3's. Nothing was loosened.

### 9.7 Checks (resumed)

- `arm_builder --check` and `--volume --check`: pass (after every merge and rebuild).
- `python3 tools/book/sources.py check`: 2,437 sources ok.
- `cargo clippy --profile measure -p biomech_arm -p arm_builder --tests`: clean. `rustfmt --check` on the two test files changed: clean (the crates' other files carry the base's unformatted lines, not touched).
- Tests run and passing: the triceps body test (0.860, 0.963); `measure_how_a_body_turns_the_elbow` (long head, both bindings); T-B1's measurement (reads, the target fails as above); the three curls of 9.4–9.6.
- **Workspace tests** (`cargo test --profile measure --workspace --no-fail-fast`, on `4f2c6b0f` with the new recording): **1,468 passed, 32 failed**. The failures: `atlas_arm` (Frey-Law strength, M1 recorded it), `atlas_forearm` (4: wrist strength, fibre reach), `atlas_shoulder` (fibre lengths), `carpus_round4` (ECU's lever across rotation), `grasp` (2), `hand_h2` (1), `hand_h2_grip` (5), `joint_round20` (2, failing by design on the committed seat), `nerves` (2 Mihata strains, neurovascular round 3's), `biomech_labs` `arm` (1), `arm_catchup` (2), `arm_part` (7), `interfaces_remesh` (triangle count 2,360 against 2,320), `joints` (holding at 110°, 169.8 N: the line model on M1's curve), `headless` (every lab renders). **None reads the triceps footprint or the curl recording** (the tests that do, `tissue_muscles`, `tissue_lift`'s plain tests, `bone_strain`, `kenoma_desktop` `replay` and `nerves`' recording test, pass; `curl_export` is ignored), so none is attributed to this round **(by inspection; the base's own list was not re-run beside it)**; the lead's count before was about 35.
- `./book/build.sh`: builds. `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed. Proofs not touched.
- Scratch: the variant directories `r20-built-tip`, `r20-drawn-tip`, `r20-drawn-tip-old-pt`, `r20-old-pt` (git-ignored) and `target/r20/` were deleted after the round; `ecrl-atlas-size` stays built.

## Sources

Registry ids used: `ettema1998`, `bernholt2020` (its note gains Table 2's ECRB and EDC points), `cohen2008`, `bunata2007`, `an1981`, `amis1979`, `lieber1997acta`, `ramsay2009`, `holzbaur2005`, `holzbaur2007vol`, `wegmann2022`, `blaker2026`, `murray2002`; resumed half: `keener2010`, `madsen2006`, `barco2017`, `yamamoto2026` (all registered). New sources: none (the helper's search found no new primary measurement; the MoBL-ARMS model file it read, the ESM of doi:10.1186/s12938-016-0291-x, was used for one model number quoted above and is not registered).
