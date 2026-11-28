# Joint round 15: the carpus and the ulna re-seated together

Written on 2026-11-27 by one delegated implementation task (lane J), on branch `worktree-agent-a0697ca625ffd7311`. The base was `feature/accurate-arm-baseline` at `300a4d70` (joint round 14 merged). `00f64c0f` (R22a, documents only) was merged before the final checks. Source: `joint-round14.md` section 6 item 1, with `joint-round13.md`, `carpus-round1.md`, `carpus-round2.md` and `r19a-carpal-kinematics.md`. Tissue round 18 ran at the same time in the tissue files. No helper agent was used.

**Labels.**
- **Measured** numbers come from this round's runs (logs not kept; the numbers are quoted here).
- **Computed here** marks `tools/research/jr15/` (outputs committed as `out_*.txt`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

Every elbow run used `RADIAL_PLAY=r17`, the seated default. "Base" means this branch's parent, run in this worktree with the base's `models/arm/`.

## Summary of part 2 (adopted; sections 7-9)

The lead found that the first solution (part 1) fixed the variance by trading two other measured relations: the bones' length difference and the lunate's place on the radius. Part 2 fits every measured relation at once, each weighted by its measured spread:

- the variance, the lengths and their difference, and the radial head against the coronoid;
- the ulnar head's and every carpal's place on the radius, and the lunate's on the ulnar head;
- the 17 joint spaces and the distal radio-ulnar space.

It tries the candidate corrections alone and together.

1. **Chosen by AIC:** shorten the ulna **3.86 mm**, **seat its head in the radius's sigmoid notch** (2.31 mm towards the radius, 0.91 mm volarly), and re-seat the carpus.
   - The misfit is **24.6 over 56 relations**, against 644 for part 1 and 447 for joint round 13.
   - Every relation is within 1.5 SD except the ulnar head's radial place (+2.9 SD).
   - The lunate is now 0.71 mm from its CT place on the radius (part 1: 4.32 mm).
   - Ulna − radius stays 13.7 mm (−1.4 SD): no candidate can fix it at the wrist.
2. **Built reproducibly:** `ct_relations.py` → `joint_fit.py` → `write_seating.py`, `ULNAR_HEAD_SEAT` and `UlnaLength::seated`. The builder holds the seat and the shortening to the seating file.
3. **Re-checked:**
   - Garland's 12 moment arms are within 2 SD.
   - Strength is as on the base, within 0.3 SD.
   - Pronator quadratus at 60° and FPL pass again.
   - The elbow suites fail in the same functions as before, but three verdicts are worse: T6h 8 of 12, Roth's released secant 0.67, and T5m 1.18 mm. T4k is better.
   - 13 of 17 carpal spaces are inside the three wrists' windows. The four outside are each within 1.5 SD of the wrists' mean.
4. **Pronator quadratus:** its attachments are as measured. Its single path gives only the deep head's leverage, so it needs two heads (section 8).

## Part 1 summary (the first solution; superseded by part 2)

1. **The ulnar variance is now the measured mean.**
   - The ulna is shortened **3.85 mm** (was 1.70). The variance reads **−0.77 mm** along the radius's shaft (was +1.08), the mean of the three CT wrists (−0.58, −0.86, −0.87).
   - The carpus is re-seated with it: **17 of 17 joint spaces** stay inside the CT windows. The lunate–ulna space is **4.68 mm** (window 2.04–4.71).
   - The lunate's place on the ulnar head moves from 3.70 to **1.91 mm** from the three wrists' mean relation.
   - It is built reproducibly. `tools/research/jr15/joint_reseat.py` writes `models/atlas/bodyparts3d/carpus_seating_jr15.json`, and `--check` reproduces it. The arm builder reads that file, and it refuses an ulna shortened by any other amount than the one the seat was solved against.
2. **What moves.**
   - The hand moves 4.09 mm from the atlas (was 5.25). The wrist centre moves 1.7 mm.
   - Garland's 12 wrist moment arms stay within 2 SD (largest: FCR deviation +1.7 SD, was +1.5).
   - Wrist strength: three of the four directions are nearer their measured means. Across studies, extension goes from −1.64 to −1.37 SD and flexion from +0.81 to +0.63 SD. Radial deviation goes from −1.49 to −1.81 SD, which is worse.
   - The two-row coupling is unchanged.
   - Elbow: the same failing test functions as joint round 14. T4h reads 70.9 % (still a FAIL); T6h is 9 of 12, one fewer than before.
3. **Two checks newly fail. They are reported, not loosened:**
   - pronator quadratus's pronation moment arm at 60° of pronation is **0.9 mm**, against the anatomy test's 1 mm (1.2 mm on the base);
   - FPL's wrist flexion moment arm is **0.48** of the published models' (band 0.5–2; 0.51 on the base).
4. **Found: the atlas's distal radio-ulnar joint is open.**
   - Its bone-to-bone space is 2.40 mm, against 0.12–0.28 mm in the same three wrists.
   - On the registered radius, the atlas's ulnar head sits 3.8 mm further ulnar than the CT heads.
   - Not changed here. It is for the owner's decision (section 6).
5. **Registry corrections applied** (`lamas2023`, `weber2023`; section 4).

## 1. The joint re-seat (task item 1)

### 1.1 Formulation (computed here; `tools/research/jr15/joint_reseat.py`)

Joint round 13's re-seat at 3.88 mm used carpus round 1's relaxation. That relaxation pushes each bone along each violated pair's closest-point direction by a fixed half step, and it did not converge (10 of 17 inside). This round solves the seat as one constrained problem:

- **Unknowns.** Each of the eight carpals' translation from its adopted pose in carpus round 1 (`carpus_seating.json`). Their attitudes are kept, so the scaphoid, pisiform, trapezium, trapezoid and hamate keep their measured re-posing, and the capitate keeps the hand's attitude.
- **The ulna is given.** It is shortened as the arm builder shortens it (`ulna_length.rs`; `carpus_reseat.shortened_ulna`).
- **Windows.** The 17 neighbouring joint spaces of carpus round 1: for each pair, the smallest to the largest gap in the three wrists' static CT. Each space is measured as the signed closest-surface distance (`carpus_reseat.gap`), and the solver aims 0.03 mm inside each edge, or a fifth of the window when it is narrow.
- **Objective.** The least movement from carpus round 1's seat (constructed).
- **Method.** Sequential linearisation. At each step, each gap and the direction that opens it are measured. The step is the smallest translation that meets every linearised window, found by Hildreth's dual coordinate ascent and limited to 0.4 mm per bone. This repeats until every space is inside, to 0.002 mm.
- **Converged in 13 steps**, at 3.88 mm and at 3.85 mm. Joint round 13's relaxation, from the same start, did not converge.
- **A second objective was tried and dropped.** It pulled the seat towards carpus round 1's per-bone CT targets once the seat was feasible. Every step from the window edges left one space outside: the closest-surface gaps are not smooth there.

### 1.2 How far (computed here; `../jr13/ulna_correction.py`)

| Shortening along the ulna's line | Variance along the radius's shaft | CT mean |
|---|---|---|
| 1.70 mm (joint round 13) | +1.08 mm | −0.77 |
| 3.84 mm | −0.76 mm | |
| **3.85 mm (adopted)** | **−0.77 mm** | |
| 3.88 mm (joint round 13's secant, two-decimal print) | −0.80 mm | |

- **Adopted:** `ULNAR_VARIANCE_CORRECTION` = 3.85 mm.
- The ulna's line runs 5° from the forearm's axis and further from the radius's shaft. So 3.85 mm along the line closes a 3.46 mm excess as read along the shaft.
- The ulna's maximum length becomes 251.2 mm and the radius-to-ulna ratio 0.945. The three populations' ratios are 0.926–0.936, so this ratio lies just above them. Ulna minus radius is 13.7 mm, against 16.5–18.0. Joint round 13 recorded the same pair of readings for this shortening. **(judgement)** It means that, by the CT relation, the atlas ulna's head lies too far distal in its whole length, not only in its distal end. It is a known disagreement with the length series, in exchange for agreement with the joint relation.

### 1.3 The seat (computed here; `out_joint_reseat.txt`, `out_joint_spaces_built.txt` on the built model)

| Pair | Carpus round 1 / joint round 13 | **This round** | CT window |
|---|---|---|---|
| Scaphoid–lunate | 2.09 | 2.08 | 0.61–2.11 |
| Scaphoid–trapezium | 0.41 | 0.62 | 0.41–0.75 |
| Scaphoid–trapezoid | 0.24 | 0.50 | 0.22–0.53 |
| Scaphoid–capitate | 0.38 | 0.39 | 0.36–0.55 |
| Scaphoid–radius | 0.64 | 0.77 | 0.62–0.91 |
| Lunate–triquetrum | 0.77 | 0.73 | 0.52–0.78 |
| Lunate–capitate | 0.73 | 0.73 | 0.52–0.77 |
| Lunate–hamate | 1.08 | 1.53 | 0.70–3.86 |
| Lunate–radius | 1.51 | **0.81** | 0.78–1.55 |
| **Lunate–ulna** | 3.14 (4.67 at 1.70 mm) | **4.68** | 2.04–4.71 |
| Triquetrum–pisiform | 0.62 | 0.63 | 0.60–0.86 |
| Triquetrum–capitate | 4.69 | 4.40 | 2.09–6.96 |
| Triquetrum–hamate | 0.40 | 0.41 | 0.40–0.44 |
| Pisiform–hamate | 5.41 | 5.17 | 3.83–6.12 |
| Trapezium–trapezoid | 0.20 | 0.18 | 0.12–0.20 |
| Trapezoid–capitate | 0.44 | 0.42 | 0.07–0.45 |
| Capitate–hamate | 0.08 | 0.10 | 0.07–0.29 |

- All 17 spaces are inside on the built model, and no bone overlaps another. Without the re-seat, 3.85 mm opens the lunate–ulna space to 6.69 mm.
- **How the seat reaches the ulna.** The lunate moves 2.2 mm ulnar, 3.0 mm dorsal and 1.7 mm proximal. It drops to the bottom of its radius window (0.81 mm) and rides down the radius's sloping surface towards the ulnar head. The rest of the carpus follows by 0.7–1.9 mm.
- **The capitate**, and with it the hand, moves 1.2 mm ulnar, 1.0 mm dorsal and 0.4 mm distal. The hand now sits 3.1 mm radial, 1.4 mm volar and 2.2 mm distal of the atlas's hand, 4.09 mm in all. Carpus round 1 had it 4.3, 2.4 and 1.8 mm, 5.25 mm in all.
- **Carpometacarpal joints** (no CT window; the metacarpals move with the capitate): trapezium–Mc1 −1.56 mm (was −2.06), hamate–Mc4 −0.02 (−0.19), hamate–Mc5 −0.53 (−0.96), capitate–Mc3 0.04, trapezoid–Mc2 4.30 (3.11). These overlaps are shallower than before.

**Against the CT, bone by bone** (centroid, in the radius frame):

| Bone | Off the three wrists' mean place on the radius: carpus round 1 → this round (mm) |
|---|---|
| Scaphoid | 1.13 → 2.01 |
| Lunate | 1.60 → 4.32 |
| Triquetrum | 2.85 → 3.28 |
| Pisiform | 4.24 → 4.31 |
| Trapezium | 2.82 → 3.27 |
| Trapezoid | 1.42 → 1.51 |
| Capitate | 1.00 → 1.68 |
| Hamate | 2.32 → 2.68 |

The lunate's relation to the ulnar head improves (`ulna_relation.py`; centroid against the head's distal 12 mm, radius frame, x ulnar, y volar, z distal; mm):

| | Lunate minus head | Off the CT mean |
|---|---|---|
| CT mean (P1–P3) | (−11.01, +3.25, +11.64) | – |
| Joint round 13 (1.70 mm, carpus round 1's seat) | (−13.94, +4.99, +10.21) | 3.70 |
| 3.85 mm, carpus round 1's seat | (−13.91, +4.77, +12.34) | 3.35 |
| **This round** (3.85 mm, re-seated) | (−11.71, +1.78, +10.65) | **1.91** |

**(judgement)** The lunate now sits nearer its CT place on the ulna, but further from its CT place on the radius. In the three wrists, the ulnar head sits 3.8 mm more radial and 1.1 mm more volar on the radius than the atlas's (section 1.4). No seat can meet both relations while the atlas ulna sits where it does. The joint spaces, which are the owner's acceptance rule, are met.

### 1.4 Found: the atlas's distal radio-ulnar joint is open (computed here)

| | DRUJ bone-to-bone space (mm) | Ulnar head against the atlas's, on the registered radius (mm, x ulnar, y volar, z distal) |
|---|---|---|
| P1 / P2 / P3 (static CT, closest vertex) | 0.28 / 0.12 / 0.25 | (−3.7, +1.5, −3.3) / (−3.5, +0.9, −1.2) / (−4.2, +1.5, −3.7), at 1.70 mm |
| Atlas, 1.70 mm | 1.96 | 0 |
| **Atlas, 3.85 mm** | **2.40** | CT mean − atlas (−3.75, +1.08, −0.57) |

- The shortening opens the joint a little, because the sigmoid notch is inclined.
- **A sensitivity, not adopted:** `--druj-seat 1.80` moves the ulnar head 1.8 mm towards the radius, square to its line, by the same ramp. The DRUJ space falls to 0.67 mm and the 17 spaces stay inside. The lunate barely gains (the lunate–ulna gap is mostly proximal–distal).
- **(judgement)** Closing the atlas's DRUJ to the CT would move the forearm's rotation axis, which runs through the ulnar head, by about 0.5°. It would then move every forearm and elbow suite. This is a design change, left for the owner (section 6).

## 2. What moves (task item 2)

### 2.1 Geometry (`models/arm/build-report.md`, measured)

| Quantity | Base | This round |
|---|---|---|
| Wrist centre (mm) | (123.2, 800.3, 260.0) | (122.3, 799.4, 258.9): 1.7 mm |
| Ulnar head (mm) | (115.5, 816.4, 239.5) | (115.0, 818.4, 239.2): 2.1 mm towards the elbow |
| Forearm axis | (−0.2028, 0.9784, −0.0411) | (−0.2026, 0.9784, −0.0403): 0.05° |
| Wrist flexion axis | (0.1074, 0.1533, 0.9823) | (0.1092, 0.1506, 0.9825): 0.19° |
| Reference pronation | −77.37° | −77.34° |
| Elbow to wrist | 254.3 mm | 254.8 mm |
| Levels below the wrist centre: ulnar head, ulnar styloid, pronator quadratus | −20.6, −12.6, −77.7 mm | −23.2, −15.1, −79.4 mm |
| Seated elbow's forearm axis | | 0.05°; the notch is untouched (w = 0) |

The tendons held "at the ulnar head's level" (ECRL, ECRB) are held 2.6 mm further from the wrist centre. The level moves with the bone.

### 2.2 Wrist moment arms against `garland2018` (measured, `wrist_moment_arms_compared_with_measurements`, passes)

| Muscle, direction | Base (SD) | This round (SD) | Measured (SD) |
|---|---|---|---|
| FCR flexion / deviation | 13.5 (+0.6) / −6.5 (+1.5) | 13.0 (+0.4) / −5.8 (**+1.7**) | 12.2 (2.1) / −10.2 (2.5) |
| FCU flexion / deviation | 14.1 (+1.3) / 11.0 (−0.2) | 14.0 (+1.3) / 11.7 (0.0) | 11.3 (2.1) / 11.7 (4.2) |
| ECRL flexion / deviation | −9.4 (−0.9) / −15.5 (+0.5) | −9.9 (−1.1) / −15.3 (+0.5) | −6.6 (3.0) / −17.2 (3.6) |
| ECRB flexion / deviation | −10.4 (+0.1) / −8.0 (+0.9) | −10.6 (+0.1) / −7.5 (+1.2) | −10.8 (2.8) / −10.0 (2.2) |
| ECU flexion / deviation | −4.0 (0.0) / 18.4 (−1.6) | −4.3 (−0.3) / 19.5 (−1.3) | −4.0 (0.9) / 23.7 (3.3) |
| APL flexion / deviation | 7.4 (+0.3) / −22.3 (+0.5) | 7.0 (+0.1) / −22.2 (+0.6) | 6.8 (1.9) / −23.6 (2.5) |

All 12 are within 2 SD. The hand's move back towards the atlas (1.6 mm, mostly ulnar) gives the ulnar deviators leverage and takes it from the radial ones, the reverse of carpus round 2's move.

### 2.3 Wrist strength (measured, `delp1996` and every registered isometric study of men)

| Direction | Base | This round | Measured (SD) |
|---|---|---|---|
| Flexion, peak | 18.5 N·m at −25° (+1.7 SD) | 17.7 at −20° (+1.5) | 12.2 (3.7) |
| Extension, peak | 6.5 at −5° (−0.3) | 7.0 at −10° (−0.1) | 7.1 (2.1) |
| Radial deviation | 7.4 at −20° (−1.8) | 7.1 at −20° (−1.9) | 11.0 (2.0) |
| Ulnar deviation | 7.4 at 10° (−0.9) | 8.4 at 10° (−0.5) | 9.5 (2.2) |
| All studies, n-weighted SD (ext / flex / UD / RD) | −1.64 / +0.81 / +0.16 / −1.49 | −1.37 / +0.63 / +0.69 / −1.81 | – |
| Holzbaur's five men, flexion / extension ratio | 0.79 / 0.49 | 0.76 / 0.52 | 0.9–1.1 test |

The three wrist-strength tests fail, as on the base (their failing assertions: radial deviation in `…_with_measurements`, extension −1.37 in `…every_isometric_study…`, flexion 0.76 in `…holzbaur_2007`).

### 2.4 The two-row wrist (`carpus.rs`, `carpus_round2.rs`, `carpus_round3.rs`)

- All pass. The coupling, shares, centres and series form are unchanged: they ride on the capitate as the hand carries it.
- One quote was updated: the hand's move, 5.25 → 4.09 mm, in `the_joint_centres_lie_where_the_axes_were_measured`.

### 2.5 The forearm's rotation muscles (measured, `forearm_rotation_moment_arms_compared_with_measurements`, passes)

Pronator quadratus's pronation moment arm, base → this round (published models' range):

| Rotation | Base | This round | Published |
|---|---|---|---|
| −30° | 5.4 mm | 5.2 | 4.1–7.7 |
| 0° | 5.7 | 5.4 | 6.2–9.7 |
| 30° | 4.4 | 4.0 | 4.6–9.5 |
| 60° | 1.23 | **0.90** | – |

- Its origin on the ulna's distal quarter moves 2.5–3.5 mm towards the elbow with the bone. Its insertion on the radius does not move. So its fibres tilt about 5° out of the transverse plane, and its moment arm falls 0.2–0.4 mm.
- **`forearm_and_wrist_muscles_act_as_anatomy_says` now fails** at 60° of pronation: 0.9 mm against its 1 mm. This is reported, not loosened. The muscle is already below the published range at 0° and 30° on the base.

### 2.6 FPL against the published models (`moment_arms_compared_with_the_published_models`)

- FPL's wrist flexion moment arm is 8.2 → **7.7 mm**, against the models' 16.0. The ratio is **0.48** (band 0.5–2; 0.51 on the base, a borderline pass in carpus round 2).
- The hand's move back towards the atlas costs it leverage. **Fails**; reported, not loosened.

### 2.7 DRUJ and TFCC geometry

- **The DRUJ spring** (joint round 14) is unchanged: `real_elbow_round14` passes at 4.38 / 5.68 / 5.62 / 17.7 N/mm. Its pivot is the forearm axis's point at the corrected ulnar head (`ulnar_head_corrected`), now 3.85 mm towards the elbow.
- **The forearm paths' ulnar ends now move with the bone** (`ForearmPathsDefinition::on_ulna_corrected`, constructed). Joint rounds 13 and 14 left the membrane's and the distal restraints' ulnar ends where the atlas draws them, up to 1.5 mm off the bone. The builder's ramp is read along the forearm axis from the ulnar head. The ends move by:
  - the membrane's central band, proximal 1.56 mm and distal 2.52 mm;
  - the dorsal oblique accessory cord, 0.35 mm;
  - the distal oblique bundle, 3.48 mm;
  - the oblique cord, 0 mm.

  Their rest lengths are still set in the reference pose.
- **TFCC.** The lunate–ulna space, over the disc, is 4.68 mm (window 2.04–4.71).
- Under Markolf's and Smithson's loads the TFCC carries 7.2–18.3 % and 1–9 % of the load (joint round 14: similar).
- The DRUJ's bone-to-bone space is 2.40 mm, against 0.12–0.28 in the CT (section 1.4).

### 2.8 Elbow and forearm suites (measured; `real_elbow`, rounds 3, 4, 5, 8, 9, 14 and seating; ignored rigs with `--ignored`)

| Test (band) | Joint round 14 | **This round** |
|---|---|---|
| T4k, Kahmann's potted rig, 60° pronation, 1,000 N (39.0–75.4) | 51.4 % | **51.3 % pass** |
| Biewener (1.5 / 0.7 / 1.6 ± 0.15) | 1.50 / 0.70 / 1.61 | 1.50 / 0.70 / 1.61 pass |
| T4h, hand-loaded, mean of 12 (44.8–70.8) | 70.83 % (T6h 10 of 12) | **70.9 % FAIL** (T6h **9 of 12**) |
| Markolf varus (7–27 %) | 23.6 % | 23.7 % pass |
| Markolf neutral (73–77) | 75.8 % | **75.1 % pass** |
| Markolf free (88–93) | 73.0 % | 74.1 % FAIL |
| Solitro intact / AOL cut (1.01–2.03 / 0.94–1.58) | 1.79 / 0.99 | 1.79 / 0.99 pass |
| Roth, slides free: secant (1.25–1.42); AB released (0.38–0.66) | 1.40; 0.64 | 1.40; 0.64 pass |
| T5m head travel, supination to pronation (R17 target 1.2–2.0) | 1.24 mm | 1.25 mm pass |

- The failing functions are the same as joint round 14's: round 3's six, round 4's one, round 5's one, round 9's T4h, and seating's two.
- **T6h lost one case** (10 → 9 of 12), a like-for-like check that got worse.
- **`real_elbow` (quotes re-pinned).** The curl's numbers are quotes of the model, not comparisons with measurements:
  - fibre work 8.611 → 8.603 J (hinged) and 8.697 → 8.691 J (real);
  - 1988 → 1970 steps; peak joint force 492 → 493 N; 61 → 62 N on the radius; holding 263 → 264 N;
  - 7.988 → 7.981 J; cartilage 28.2 → 28.6 mJ.
- **The moment-arm agreement** with the hinged arm is closer: brachialis and the medial head of triceps at 20° are now within 2 mm, so the list of muscles beyond 2 mm is shortened.

## 3. Reproducibility

- `python3 -I tools/research/jr15/joint_reseat.py --ulna-shortening 3.85 --check`: "matches" (about four minutes, standard library only).
- `cargo run -p arm_builder -- --check`: passes.
- **The builder holds the two together.** `carpus_seating_jr15.json` records `ulna.shortening_mm`. `HandSeat::ulna_shortening` reads it, and the builder stops with an error if the ulna is shortened by anything else (`main.rs`). `[carpus] seating` in `spec.toml` points at the new file. Carpus round 1's `carpus_seating.json`, its starting point, is unchanged, and `carpus_reseat.py` still reproduces it.
- `tools/research/carpus2/joint_spaces.py` measures the lunate–ulna space against the ulna as drawn, so it now reads that one pair at the unshortened ulna. The shortened check is `../jr13/joint_spaces_shortened.py 3.85` (`out_joint_spaces_built.txt`: 17 of 17).

## 4. Registry corrections (task item 3)

Applied from joint round 14's full reads (section 3.1 there):

- **`lamas2023`** (`reference/sources/joints.toml` notes; `reference/measurements/i_multi_wrist_druj_r18d.csv` rows 43–46; `r18d-wrist-druj.md` sections 1 and 1.4):
  - Table 1's control rows are the osteotomised forearm (a diaphyseal radius osteotomy at the distal third, every soft tissue intact), not an intact forearm.
  - The load is radioulnar, across the joint, not dorsal–palmar.
  - So its 17.7–24.0 N/mm is a lower bound for an intact joint.
- **`weber2023`** (`reference/sources/wrist-forearm-joints.toml`; `r18d-wrist-druj.md` section 1.4):
  - The study is 40 adults (19 M, 21 F, 34 ± 8 y). Its 4.1 ± 1.08 mm was measured in 30° of pronation with 5 kg on the hand, not in neutral.
  - The read depth is now "full".

## 5. Checks

**Wrist and carpus** (`atlas_forearm`, `carpus`, `carpus_round2`, `carpus_round3`, measure profile, base run in the same worktree):
- On the base, 4 fail: the three wrist-strength tests and the fibre range, where ECRL and palmaris longus are both outside.
- This round, 6 fail: those 4, plus pronator quadratus at 60° (section 2.5) and FPL against the published models (section 2.6).
- `carpus`: 5 of 5 after the quote update.

**Elbow suites:** the same failing functions as joint round 14 (section 2.8).

Workspace, clippy, the book build and labcheck: section 5.1.

### 5.1 Workspace and tools

**Workspace** (measure profile, after merging the base at `00f64c0f`; bone round 4 and the viewer, merged at `8bfdf276` afterwards, re-run in the bone and catch-up tests; 56 min under a machine load of 30–70): 1,300 passed and 29 failed.
- Two were quotes of this round's own change, the whole-arm runs in `atlas_shoulder.rs`. They were re-pinned and re-run (pass):
  - rigid: stray 0.36 → 0.35°, fibre work 8.87 → 8.88 J, gained 8.00 → 8.02 J, front deltoid 0.49 → 0.50;
  - stretching tendons: stray 0.33 → 0.32°, tendons 0.26 → 0.24 J.
- That leaves **27 failing**. The labs and the whole-arm tests were also run on the base in this worktree (`300a4d70`'s crates and models checked out, then restored).
  - **20 fail on the base too.** These are joint round 14's 22, less `grasp_reproduces_the_worked_example`, which now passes, and less bone bending, which bone round 4 (merged last) re-measured on the base:
    - the three wrist-strength tests;
    - palmaris longus's fibre range;
    - supraspinatus with the fixed girdle;
    - the triceps tissue body;
    - `arm_part`'s nine;
    - `arm_catchup`'s beside-the-bodies and held tendons;
    - `interfaces_remesh`;
    - `joints`' real-elbow moment arms and agreement.
  - **2 are model checks this round makes fail** (sections 2.5 and 2.6), reported, not loosened:
    - `forearm_and_wrist_muscles_act_as_anatomy_says` (pronator quadratus, 0.9 mm at 60°);
    - `moment_arms_compared_with_the_published_models` (FPL, 0.48).
  - **5 are chapter numbers this round moves**, listed for the book pass:
    - `weight_curl_gives_the_numbers_its_chapter_quotes`: the too-fast 8.5 kg curl falls 2.2 N·m short, where 2.3 is quoted;
    - `grip_strength_against_measurement_and_the_flexed_wrist`: 377 and 287 N, where 379 and 285 are quoted;
    - `the_tendons_and_forces_the_anatomy_chapter_singles_out`: the medial head of triceps' tendon is 25.05 mm, where 25.0 is quoted;
    - `six_freedoms_lab_reproduces_the_worked_example`: elbow to wrist is 0.2548 m, where 0.2543 is quoted;
    - `bone_bending_reproduces_the_worked_example`, after bone round 4 was merged (`biomech`, `bone_strain` and `arm_catchup` re-run; `bone_strain` 12 of 12 pass): the forearm's largest shaft strain is 780.4 µε, where 772 is quoted; the hand moves 8.62 mm (8.6) and the forearm turns 1.45° (1.42).
- **Desktop:** `kenoma_desktop`'s tests, headless included, pass.
- **Not run:** the tissue curl (`#[ignore]`d, about 16 minutes).

**Other checks:**
- `cargo clippy --workspace --all-targets -D warnings`: clean.
- `cargo fmt --check` is clean in this round's files. The base's `elbow/seating.rs`, `main.rs` (line 420) and `biomech_arm/src/lib.rs` differ, and were not reformatted.
- `./book/build.sh`: built (WASM).
- Labcheck: 109 laboratories, 0 failed.
- `arm_builder --check`: passes.
- `joint_reseat.py --check`: matches.

## 6. For the owner

1. **The atlas's DRUJ is open** by 2.1–2.3 mm against the same three wrists. On their radius, the atlas ulnar head sits 3.8 mm further ulnar.
   - Should the ulna's head be seated in the sigmoid notch? It would be a lateral ramp, like the shortening. Closing it would turn the forearm's rotation axis about 0.5°, and every forearm and elbow suite would have to be re-run.
   - It would also let the lunate meet both its CT relations, to the radius and to the ulna, instead of trading one for the other (section 1.3).
2. **The lunate's place.** It sits 4.3 mm from its CT place on the radius (was 1.6), in exchange for meeting the lunate–ulna window and coming nearer its CT relation to the ulna. Accept it, or weight the two relations explicitly? That would need a smooth gap measure: closest-surface gaps defeated a second objective here.
3. **Pronator quadratus at 60° of pronation** (0.9 mm against 1 mm) and **FPL against the published models** (0.48 against 0.5) now fail.
   - Pronator quadratus is already under the published range at 0° and 30°. The muscle's own geometry (its origin and wrap on the atlas ulna) is the likelier cause **(judgement)**.
   - FPL's leverage follows the hand's place.
   - The tests are not loosened. Is a pronator quadratus round wanted?
4. **The bones' proportions.** Ulna − radius is now 13.7 mm, against 16.5–18.0 in the length series. The CT joint relation was preferred over the length series, as the owner's request asked. Recorded as a known disagreement.

## 7. Part 2: one weighted fit of every measured relation (the lead's brief of 2026-11-27; adopted)

The first solution (sections 1–6) fixed the ulnar variance, but it moved two other measured relations away from their measurements:
- the ulna's length over the radius's;
- the lunate's place on the radius.

The lead asked for one fit of every measured relation, each weighted by its measured spread, with the candidate corrections tried alone and together.

### 7.1 The fit (computed here; `tools/research/jr15/`)

**Chain.** Each step is reproducible from committed inputs:
1. `ct_relations.py` (standard library). It carries each CT wrist's relations onto the atlas radius by carpus round 1's registrations, which are committed as `registrations.json`, and writes `ct_relations.json`.
2. `joint_fit.py --write` (numpy, about 90 minutes on 8 workers). It fits every candidate and writes `out_joint_fit.json` and `out_joint_fit.txt`.
3. `write_seating.py`. It writes `models/atlas/bodyparts3d/carpus_seating_jr15.json` and re-measures the joint spaces with carpus round 1's closest-surface gap.

**Relations.** There are 56 residuals, each (model − measured mean) / measured SD:

| Relation | Measured mean (SD) | Where the SD comes from |
|---|---|---|
| Each carpal's centroid on the radius (8 × 3) | the three wrists' mean | their sample SD, floor 0.5 mm |
| The ulnar head's centre on the radius (3) | as above | as above |
| The lunate on the ulnar head (3) | as above | as above |
| 17 carpal joint spaces; the distal radio-ulnar space | as above | their sample SD, floor 0.10 mm |
| Ulnar variance (joint round 11's rule, each radius's own shaft, 0.5 mm samples for atlas and CT alike) | −1.12 mm, the three wrists | 1.5 mm, the healthy 3-D distribution (121 wrists; `waris2023uv`, joint round 12). Three wrists cannot give a person's spread. |
| Ulna − radius, Martin M1 | 17.2 mm, the mean of four populations' means | 2.4 mm. Derived: the radius/ulna ratio's SD is at least 0.010 (`wu2022ru`), times 237.5 mm. No adult SD is reported. |
| Radius M1; ulna M1 | 240.2; 257.5 mm, from `hong2021`'s proportions of the atlas's stature | 13 mm, the regression's SE |
| The coronoid tip below the radial head's top | 0.57 mm, n-weighted `doornberg2006` and `vanriet2007` | 0.74 mm. Derived from van Riet's range over 8 arms. |

**Floors and frame** (judgement):
- The floors stand for the CT's segmentation, smoothing and registration.
- The fit uses the atlas frame, the line model's, in which the carpus is seated. Like for like, the atlas's variance there is **+2.00 mm** against the wrists' −0.65, −1.17 and −1.54 mm. Joint round 13's +2.69 mm against −0.77 mm read the seated elbow's frame, which slides the radius 0.6 mm proximally, and sampled the CT at 1 mm.

**Unknowns.** Each candidate is a subset of:
- **c**: the ulna shortened by the builder's ramp;
- **L**: the radius lengthened distally;
- **p**: the radius moved distally as a whole;
- **dr, dv**: the ulnar head moved towards the radius and volarly, square to the ulna's line, by the same ramp (the head seated in the sigmoid notch);
- the eight carpals' translations.

**Method** (constructed):
- **Joint spaces.** Each is the signed least distance between 0.4 mm surface samples; a point inside the other bone, by the generalised winding number, counts negative. Its gradient is the soft minimum's (τ 0.03 mm).
- **Optimiser.** Levenberg–Marquardt with analytic derivatives.
- **Choice.** By AIC (misfit + 2 × the number of unknowns), so that a correction must pay for itself.
- **What the first two runs got wrong.**
  - The first run used an unsigned distance. It let the ulnar head pass 1.7 mm into the radius (dr 3.7 mm).
  - A log-sum soft minimum read the joint spaces 0.1–0.2 mm low.
  - Both are fixed in the committed script.

### 7.2 The candidates (computed here)

| Candidate | Misfit (56 relations) | Unknowns | AIC |
|---|---|---|---|
| Joint round 13 (c 1.70, carpus round 1's seat) | 447.4 | – | – |
| This round's first solution (c 3.85, the windows-only seat) | 644.4 | – | – |
| None (carpus round 1's seat, the atlas ulna) | 299.6 | 0 | 299.6 |
| Re-place the carpus on the radius | 254.3 | 24 | 302.3 |
| Shorten the ulna + carpus | 208.4 (c −1.06) | 25 | 258.4 |
| Lengthen the radius + carpus | 198.2 (L −1.16) | 25 | 248.2 |
| Re-place the radius distally + carpus | 234.0 (p −0.92) | 25 | 284.0 |
| Seat the ulnar head + carpus | 78.0 (dr 1.50, dv 0.46) | 26 | 130.0 |
| **Shorten the ulna + seat the head + carpus** | **24.6** (c 3.86, dr 2.31, dv 0.91) | 27 | **78.6** |
| Lengthen the radius + seat the head + carpus | 25.7 (L 3.87, dr 2.37, dv 1.28) | 27 | 79.7 |
| Ulna, radius length, head seat + carpus | 25.9 (c 1.97, L 1.71) | 28 | 81.9 |
| Everything | 25.6 (c 2.02, L 1.60, p −0.19) | 29 | 83.6 |

- **Reading.**
  - The distal radio-ulnar space dominates every candidate without the seat: 2.4 mm against 0.22 ± 0.10 mm is +12 to +22 SD.
  - Without the seat, the fit even lengthens the ulna, because that closes the inclined joint.
  - With the seat, shortening the ulna and lengthening the radius are nearly interchangeable at the wrist (misfit 24.6 against 25.7). Neither helps the length relations, because both shorten ulna − radius by the same amount.
  - Moving the radius distally costs the elbow relation more than it gains.
  - The two runs that free both c and L stop above the c-only optimum (25.9 and 25.6 against 24.6), so they stopped short of their own best. **(judgement)** They do not change the choice.
- **Chosen:** the ulna shortened **3.86 mm** (the first solution's 3.85 mm, now chosen by the fit), its head seated **2.31 mm** towards the radius and **0.91 mm** volarly (2.48 mm in all), and the carpus re-seated (each bone 0.5–2.4 mm from carpus round 1's seat).

### 7.3 Residuals, in SDs (computed here; the full table is in `out_joint_fit.txt`)

| Relation | Measured mean (SD) | None | Joint round 13 | First solution | **Chosen** (value) |
|---|---|---|---|---|---|
| Distal radio-ulnar space | 0.22 (0.10) mm | +12.0 | +17.5 | +21.9 | **−1.2** (0.10) |
| Ulnar head on the radius, radial–ulnar | | +7.6 | +7.6 | +7.5 | **+2.9** (1.4 mm ulnar) |
| Ulnar head on the radius, volar; distal | | −2.9; +3.2 | −2.6; +2.0 | −2.2; +0.4 | −0.4; +0.5 |
| Lunate on the ulnar head (x, y, z) | | −3.3, +1.3, −2.2 | −3.3, +1.2, −1.0 | −0.7, −1.6, −0.7 | −1.1, +0.1, −0.2 |
| Lunate on the radius (x, y, z) | | +1.8, +0.1, +2.6 | the same | +6.0, −2.6, −0.8 | +1.0, −0.1, +0.9 |
| Largest other carpal-on-radius residual | | −3.7 (trapezium x) | −3.7 | +3.7 (scaphoid x) | ±0.9 or less |
| Lunate–ulna space | 3.50 (1.35) mm | −0.3 | +0.9 | +0.9 | **+1.5** (5.51) |
| Lunate–radius space | 1.15 (0.39) mm | +0.9 | +0.9 | −1.0 | **−1.4** (0.63) |
| The other 15 joint spaces | | −1.3 to +1.1 | the same | −1.0 to +1.1 | **−0.2 to +0.3** |
| Ulnar variance | −1.12 (1.5) mm | +2.1 | +1.0 | −0.4 | −0.3 (−1.63) |
| Ulna − radius (M1) | 17.2 (2.4) mm | +0.2 | −0.5 | −1.4 | **−1.4** (13.7) |
| Radius M1; ulna M1 | 240.2; 257.5 (13) mm | −0.2; −0.2 | −0.2; −0.3 | −0.2; −0.5 | −0.2; −0.5 |
| Coronoid below the radial head's top | 0.57 (0.74) mm | −0.8 | −0.8 | −0.8 | −0.8 (−0.03) |

- **Every relation is within 1.5 SD but one.** The ulnar head still sits 1.4 mm ulnar of the CT heads (+2.9 SD): seating it further would close the distal radio-ulnar joint.
- **The lengths' difference stays 13.7 mm** (−1.4 SD). No candidate can fix it without breaking the wrist or the elbow:
  - shortening the ulna and lengthening the radius both reduce it;
  - moving the radius distally keeps it, but drops the radial head below the coronoid.

  The fit weighs it at its measured spread and accepts it. **(judgement)** By the CT, the atlas ulna lies too far distal on the radius for its length. The atlas's olecranon, which sets M1's proximal end, may be the part that is long. No measurement here can say.
- **The lunate trades no longer** (radius +1.0 / −0.1 / +0.9 SD, ulnar head −1.1 / +0.1 / −0.2 SD). The lead's 4.32 mm is now 0.71 mm from its place on the radius (carpus round 1: 1.60).

**Against the CT windows** (closest-surface gap, `write_seating.py`, `out_write_seating.txt`): **13 of 17** spaces are inside.
- The fit trades two of them:
  - lunate–ulna 5.52 mm (window 2.04–4.71);
  - lunate–radius 0.63 mm (window 0.78–1.55).
- Two miss by 0.01–0.03 mm, because the surface gap reads 0.05–0.10 mm above the fit's sampled gap:
  - triquetrum–hamate 0.47 (0.40–0.44);
  - capitate–hamate 0.30 (0.07–0.29).
- The distal radio-ulnar space is 0.01 mm (the CT's 0.12–0.28).
- **(judgement)** The windows are the least and greatest of three wrists. The weighted fit reads them as means and spreads, as the lead asked, so a space at +1.5 SD lies outside a three-wrist window.

### 7.4 Built (reproducible)

- **The ulna.** `ULNAR_VARIANCE_CORRECTION` = 3.86 mm. `ULNAR_HEAD_SEAT` = (0.872, 0.475, 2.277) mm in the builder's world axes, applied by the shortening's ramp (`UlnaLength::seated`).
- **The seating file.** `carpus_seating_jr15.json` is now written by `write_seating.py`. It records `ulna.shortening_mm` and `ulna.seat_world_m`, and the builder refuses an ulna that differs from either (`HandSeat::ulna_seat`).
- **The forearm paths.** They carry the seat into the seated elbow's frame by the seating's rotation (`ulnar_head_seat_seated`): the pivot, the ulnar head and the membrane's and restraints' ulnar ends.
- `joint_reseat.py`, the first solution, now writes `tools/research/jr15/out_first_seat.json` and is kept as a record.

**Geometry** (`build-report.md`, against the base `300a4d70`):
- the hand is 4.98 mm from the atlas (was 5.25);
- the wrist centre is (123.1, 800.6, 259.8) mm, 0.4 mm from the base's;
- the ulnar head has moved to (115.9, 819.0, 241.5) mm;
- **the forearm's axis turns 0.7°** and the reference pronation goes from −77.37° to −78.36°;
- elbow to wrist is 253.9 mm (254.3 on the base).

### 7.5 What moved (measured; base `300a4d70` → this round's first solution → **the fit**)

**Wrist** (`atlas_forearm`, `carpus`):
- **Garland's 12 moment arms:** all within 2 SD in all three. ECU deviation −1.6 → −1.3 → −1.7 SD; FCR deviation +1.5 → +1.7 → +1.5; FCU deviation −0.2 → 0.0 → +0.4.
- **Strength, across studies** (extension / flexion / ulnar / radial deviation): −1.64 / +0.81 / +0.16 / −1.49 → −1.37 / +0.63 / +0.69 / −1.81 → **−1.65 / +0.70 / +0.01 / −1.42** SD.
- **Peak strength** (flexion, extension, radial and ulnar deviation): 18.4, 6.5, 7.5 and 8.1 N·m, against 18.5, 6.5, 7.4 and 7.4 on the base.
- **The two-row coupling:** unchanged. The hand's move quote is 4.98 mm.
- **Pronator quadratus** (section 8): 5.0 / 5.3 / 4.1 mm at −30° / 0° / 30°. **At 60° it is above 1 mm again**: the anatomy test passes.
- **FPL against the published models:** 8.3 mm, ratio 0.52. **Passes again.**
- **Elbow moment arms of two extensors at 90°** (quotes): ECU 4.0 → 3.9 mm, extensor digitorum 6.7 → 6.6 mm.
- **Failing tests:** the base's four (the three wrist-strength tests and palmaris longus's fibre range).

**Elbow and forearm suites** (`real_elbow` and rounds 3, 4, 5, 8, 9, 14 and seating, with `--include-ignored`; the end-of-flexion strain survey skipped):

| Test (band) | Joint round 14 | First solution | **The fit** |
|---|---|---|---|
| T4k, 60° pronation, 1,000 N (39.0–75.4) | 51.4 % | 51.3 % | **52.7 % pass** |
| Biewener (1.5 / 0.7 / 1.6 ± 0.15) | 1.50 / 0.70 / 1.61 | the same | 1.50 / 0.70 / 1.60 pass |
| T4h, mean of 12 (44.8–70.8) | 70.83 % (T6h 10 of 12) | 70.9 % (9) | **71.4 % FAIL (T6h 8 of 12)** |
| Markolf varus / neutral / free | 23.6 / 75.8 / 73.0 % | 23.7 / 75.1 / 74.1 | 23.7 pass / **74.9 pass** / 73.0 FAIL |
| Solitro intact / AOL cut | 1.79 / 0.99 | the same | 1.80 / 0.99 pass |
| Roth, slides free: secant (1.25–1.42) | 1.40 | 1.40 | 1.37 pass |
| Roth, AB released, slides free (0.38–0.66) | 0.64 | 0.64 | **0.67 FAIL** (by 0.01) |
| T5m head travel, 0 N (`kim2011` 1.17 ± 0.56, deciding; R17 target 1.2–2.0) | 1.24 mm | 1.25 | **1.18 mm**: `kim2011` pass, R17 target FAIL |

- The failing test functions are the same as joint round 14's: round 3's six, round 4's one, round 5's one, round 9's T4h, and seating's two.
- **Three verdicts got worse:** T6h lost two cases, Roth's released secant misses by 0.01, and T5m falls 0.02 mm under the R17 target, though it still passes `kim2011`, the deciding measurement.
- **One improved:** T4k moves to 52.7 %.
- **(judgement)** The seat turns the rotation axis 0.7° and moves the pivot 2.5 mm, so the elbow rigs feel it. Their bands were reached on the atlas's open joint, so a re-tune of the play would follow the anatomy now. It is listed for the owner.
- The real elbow's curl quotes are re-pinned: fibre work 8.637 and 8.723 J, 881 and 2018 steps. The four flexors' 2 mm list is unchanged.

## 8. Pronator quadratus (the lead's item 4; computed here, `pq_attachments.py`)

| Quantity | Model (atlas) | Measured |
|---|---|---|
| Attachment length along the radius | 51.8 mm (15–67 mm from the distal end) | 51.19 mm male median (n 28), 44.56 female (n 16); `zeybek2025`, full |
| Attachment length along the ulna | 47.9 mm (18–66 mm) | – |
| Pronation moment arm at 0° (base → the fit) | 5.7 → 5.3 mm | 6.2–8.1 mm (`ettema1998`, three arms, proximal and distal parts); superficial head 9.3, deep head 5.5 mm (`haugstvedt2001`) |
| At ±30° | 5.4 / 4.4 → 5.0 / 4.1 mm | 4.1–8.1 mm (`ettema1998`) |
| At 60° pronation | 1.2 mm → above 1 mm (the anatomy test passes) | about 2 mm at ±90° (`haugstvedt2001`, both heads) |

- **The attachments are as measured.** The radius attachment is 51.8 mm against the male median 51.19. They are not the cause.
- **The path is.**
  - The model has one line on a 6.2 mm cylinder round the ulna's shaft, which is the deep head's leverage (5.5 mm measured).
  - The superficial head, the larger part, lies a muscle's thickness further out and measures 9.3 mm.
- **(judgement)** Two heads, the superficial one wrapped on the muscle's own outer layer, would bring pronator quadratus into the measured range. That is a muscle change, for a pronator quadratus round (section 9).

## 9. For the owner (part 2)

1. **The fit's correction is the default.** It is the smallest weighted misfit by AIC, 24.6 over 56 relations, against 644 for the first solution and 447 for joint round 13. Every relation is within 1.5 SD but the ulnar head's radial place (+2.9).
2. **Four carpal spaces lie outside the three wrists' windows**, while each is within 1.5 SD of their mean: lunate–ulna, lunate–radius, and two by 0.01–0.03 mm. Should the windows be hard limits inside the fit?
3. **The lengths' difference (13.7 mm, −1.4 SD)** can only be fixed at the elbow end, for example the olecranon, and no measurement here bears on that.
4. **The elbow rigs feel the 0.7° turn of the forearm's axis**: T6h 8 of 12, Roth's released secant 0.67, T5m 1.18 mm. Is a re-tune of the radial play on the seated DRUJ wanted?
5. **Pronator quadratus needs two heads** (section 8).

### 7.6 Workspace and tools (part 2)

**Workspace** (measure profile, on the branch merged with `c12d90ae`, vessels round 2): 1,315 passed and 30 failed. Two were quotes of this change, the whole-arm runs in `atlas_shoulder.rs`, re-pinned and re-run (pass):
- rigid: stray 0.37°, fibre work 8.92 J, gained 8.06 J;
- stretching tendons: stray 0.30°, end error 0.02°, fibre work 9.38 J, gained 8.51 J, front deltoid 0.50.

That leaves **28 failing**:
- **20 fail on the base too** (section 5.1's list: the three wrist-strength tests, palmaris longus's fibre range, supraspinatus, the triceps tissue body, `arm_part`'s nine, beside-the-bodies, held tendons, `interfaces_remesh`, and the two real-elbow chapter tests).
- **No model check this change makes fail.** Pronator quadratus at 60° and FPL against the published models pass again.
- **8 are chapter numbers this change moves**, for the book pass:
  - the too-fast 8.5 kg curl falls 2.1 N·m short (quoted 2.3);
  - grip: 377 and 284 N (379 and 285);
  - grasp: FDS 27.19 N (27.1);
  - bone bending: humerus 693.2 µε (694), forearm 776.6 µε (772), hand 8.56 mm;
  - six freedoms: elbow to wrist 253.9 mm (254.3);
  - ligament bundles: a slack length of 20.400 mm (20.402);
  - joint balance: the cut joint at 30° opens 29.57° (29.47), and the intact joint at 90° under 2 N·m opens 2.273° (2.28).

  The joint-balance lab reads the seated elbow, whose forearm axis the seat turns.
- **Desktop:** `kenoma_desktop`'s tests, headless included, pass.

**Other checks:**
- `cargo clippy --workspace --all-targets -D warnings`: clean.
- `cargo fmt --check` is clean in this round's files. The base's `elbow/seating.rs`, `main.rs` (line 433) and `biomech_arm/src/lib.rs` differ, and were not reformatted.
- `./book/build.sh`: built (WASM).
- Labcheck: 109 laboratories, 0 failed.
- `arm_builder --check`: passes, also after merging `338f814d` (nerves round 1, proofs, P19, R23a).
- `write_seating.py --check`: matches.
- After that merge, `nerves` fails nerves round 1's own three of nine (median strain over the elbow, ulnar strain and excursion with flexion), as on the base, and the `biomech_arm` unit tests pass.

## Sources

| Id | Citation | Read |
|---|---|---|
| Registered | `andreassen2026data`, `andreassen2026`, `bodyparts3d-2009`, `garland2018`, `delp1996`, `holzbaur2007vol`, `lamas2023`, `weber2023`, `orbay2021` (proposed by joint round 14), `kahmann2023`, `smithson2021`, `markolf1998`, `solitro2021`, `roth2021`, `biewener2019` | as registry |

No new source was read this round.
