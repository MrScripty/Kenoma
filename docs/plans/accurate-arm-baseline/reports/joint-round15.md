# Joint round 15: the carpus and the ulna re-seated together

Written on 2026-11-27 by one delegated implementation task (lane J), on branch `worktree-agent-a0697ca625ffd7311`. The base was `feature/accurate-arm-baseline` at `300a4d70` (joint round 14 merged). `00f64c0f` (R22a, documents only) was merged before the final checks. Source: `joint-round14.md` section 6 item 1, with `joint-round13.md`, `carpus-round1.md`, `carpus-round2.md` and `r19a-carpal-kinematics.md`. Tissue round 18 ran at the same time in the tissue files. No helper agent was used.

**Labels.**
- **Measured** numbers come from this round's runs (logs not kept; the numbers are quoted here).
- **Computed here** marks `tools/research/jr15/` (outputs committed as `out_*.txt`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

Every elbow run used `RADIAL_PLAY=r17`, the seated default. "Base" means this branch's parent, run in this worktree with the base's `models/arm/`.

## Summary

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

## Sources

| Id | Citation | Read |
|---|---|---|
| Registered | `andreassen2026data`, `andreassen2026`, `bodyparts3d-2009`, `garland2018`, `delp1996`, `holzbaur2007vol`, `lamas2023`, `weber2023`, `orbay2021` (proposed by joint round 14), `kahmann2023`, `smithson2021`, `markolf1998`, `solitro2021`, `roth2021`, `biewener2019` | as registry |

No new source was read this round.
