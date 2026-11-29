# Carpus round 6: FCU's lever through the pisiform, the pisiform's measured motion, and both seats judged again

Written on 2026-11-29 by the carpus lane on `worktree-agent-a7a93f51e4c24d2b3`, from `feature/accurate-arm-baseline` at `c5c2c41d` (carpus round 5 merged). The base was merged again at the end (`62d190de`, hand round H2i). One research helper read the literature and fetched the Brown carpal database; its readings are marked "(helper)".

Sources: the lead's brief; `carpus-round5.md`, `carpus-round4.md`, `joint-round20.md`, `r30a-wrist-ulnar.md`.

**Labels.**
- **Measured**: a source's number.
- **Derived**: computed from measured numbers by a stated rule (`tools/research/cr6/pisiform_kinematics.py`).
- **Judged**: a reading no source states.
- **Model**: this round's runs (measure profile).

**Timing.** The CPU limit was 45 W throughout. No solver cost is compared.

**The four configurations.**

| Name | Carpal seat | Pisiform |
|---|---|---|
| **jr15** (committed) | `carpus_seating_jr15.json` | rides on the proximal row |
| **jr20** (`carpus-ct-bias`) | `carpus_seating_jr20.json` | rides on the proximal row |
| **jr15 + P** (`pisiform-measured`, new) | jr15 | its own measured turns |
| **jr20 + P** (`carpus-ct-bias-pisiform`, new) | jr20 | its own measured turns |

## Summary

1. **The committed seat's FCU crossover is an artefact of the path, not anatomy.**
   - FCU's last span runs from the pisiform's distal pole to the midpoint of the hamate's hook and the fifth metacarpal's base. Because the pisiform rides on the row, that span is 10.0 mm long at the neutral wrist but only 1.0 mm at 28° of ulnar deviation (model).
   - The hand's end passes the pisiform's pole there. The span's direction swings, and its share of FCU's lever goes from +15 to −12 mm over 5°. That is the "crossing" at 27°.
   - The Brown carpal database (60 living wrists) measures the pole-to-hook distance within 2 mm of its neutral 13.8 mm over the whole range.
2. **The pisiform's own motion is measured, and the model's rule contradicts it.**
   - In the Brown database (`akhbari2019`; 30 volunteers, 15 women and 15 men; derived here), the pisiform turns 0.73° per degree of wrist flexion and 0.29° per degree of ulnar deviation. It hardly extends in ulnar deviation (−0.04°/°).
   - The row extends 0.63°/° (0.70 in `andreassen2026data`). The committed model carries the pisiform with the row.
   - Against `moojen2001` (11 living wrists, read in full through the authors' thesis), the committed rule fails 6 of 32 comparisons (up to 4.9 SD). The measured coupling passes all 32.
3. **Built and staged:** `[carpus] pisiform_coupling` with `pisiform_measured`. The variants `pisiform-measured` and `carpus-ct-bias-pisiform` turn the pisiform by the measured coupling about the radiocarpal centre.
4. **Four new measured tests** (`carpus_round6.rs`):
   - **Moojen's pisiform turns:** fail on both row seats, pass with P.
   - **The pisohamate span against the Brown database:** fails on all four, least with P.
   - **FCU's flexion lever against `loren1996` and the pooled mean:** passes on all four.
   - **FCU's zero crossing against Loren's 21.4°** (window 18.7–23.2°, derived): fails on all four. The crossing is 27.3° on jr15 and 33.7° on jr20; with P there is none up to 40°.
5. **Decision: nothing is adopted.**
   - jr15 + P fails two claims jr15 passes: Table 1's ulnar and radial moments at full ulnar deviation (8.46 N·m against 2.3–7.3, and −1.86 against 1.4–12.4).
   - jr20 + P also fails FCU's lever at 20° ulnar (+2.14 SD).
   - jr20 stays staged, as in round 5.
   - jr15 passes those two claims only through the artefact in item 1. That is the owner question in section 5.
6. **Measured anatomy shows FCU's deviation lever does not cross zero by its path alone.** With the measured pisiform, the lever stays 15 mm or more to 30° ulnar. Loren's collapse and Delp's weak ulnar deviators at full ulnar deviation need a mechanism the line model lacks: the pisohamate and pisometacarpal ligaments going slack, so that FCU acts on the pisiform and triquetrum alone (section 5; judged).

## 1. What is measured

### 1.1 The pisiform's motion

**`moojen2001`** (read in full, chapter 6 of `moojen2003thesis`):
- **Subjects and method:** 11 right wrists of healthy volunteers (7 men, 4 women, mean 32 years). Spiral CT in neutral plus 15–20 low-dose postures set in 5° steps. Bones matched to the neutral scan (under 0.4° and 0.5 mm). Rotations are attitude-vector components against the capitate's angle φc.
- **Coverage:** deviation in 9–11 wrists; flexion and extension in 5.
- **Table VI-I** (the pisiform against the radius) is now `reference/measurements/i_pisiform_motion.csv`. At 20° ulnar deviation the pisiform deviates 5.6° (SD 4.9) and extends 3.4° (9.0); the triquetrum deviates 13.9° and extends 20.1°.
- **Abstract against tables:** the abstract's "in radial deviation the pisiform flexes" contradicts the tables and the results text, which have it extend. The tables are used.

**The Brown carpal database** (`akhbari2019`, `moore2007`; MIT licence):
- **Data:** in vivo static CT of both wrists in neutral and in many positions, each bone registered to its neutral scan. The pisiform is segmented and tracked.
- **Fetching:** the helper found the authors' openly indexed copy; `tools/research/cr6/fetch_brown.sh` and `MANIFEST.md` give the file and its sha256. The data stay in `local/research-data/brown-carpal-db/`.
- **Used:** `Orthog_Tasks` and `CombinedMotion_Tasks`. That is 30 subjects (15 F, 15 M; 21–28 years for the 20 whose age is recorded), 60 wrists (30 left, 30 right) and 460 positions. Each wrist's sex is kept in the derived table.

**Derived** (`pisiform_kinematics.py`):
- **Method:**
  - The pisiform's and the capitate's attitude vectors against the radius, about the anatomical flexion and deviation axes of each wrist's radius frame (mirror-invariant).
  - A fit through zero over |flexion| ≤ 70° and |deviation| ≤ 40° (438 positions).
  - The women's and men's fits averaged, so the sexes weigh equally (owner, 2026-11-29). SEs are clustered by wrist.

| Per degree of the wrist's | Pisiform: women / men / **model input** | Row (scaphoid + lunate) | Triquetrum | Hamate |
|---|---|---|---|---|
| flexion → flexion | 0.744 / 0.714 / **0.729** | 0.694 | 0.607 | 0.947 |
| ulnar deviation → flexion | −0.080 / −0.000 / **−0.040** | −0.625 | −0.387 | −0.144 |
| flexion → ulnar deviation | 0.026 / 0.109 / **0.067** | 0.025 | 0.041 | 0.003 |
| ulnar deviation → ulnar deviation | 0.211 / 0.366 / **0.289** | 0.309 | 0.428 | 0.973 |

**Checks on the method:**
- **The row** fitted the same way gives 0.69 / −0.63 / 0.03 / 0.31. That is beside the model's row from `andreassen2026data` (0.61 / −0.70 / 0 / 0.32), so the conventions agree.
- **Not linear in flexion:** the pisiform turns 0.65°/° on the flexion side and 0.89 on the extension side. One slope is kept (judged).

**The centre** (derived):
- **Vertices:** with the measured turns, the pisiform's vertices lie 3.9 mm RMS from the measured ones about the radiocarpal centre and 3.8 mm about the best single centre. Riding with the row (the committed rule) gives 4.5 mm; riding on the triquetrum or the hamate, 4.7 and 4.6 mm. The residual is mostly the rotations' scatter (residual SD about 8°, a small round bone).
- **Translation:** the centroid's translation separates the centres more.
  - Measured: 0.14 mm proximally and 0.16 mm ulnarly per degree of ulnar deviation.
  - About the radiocarpal centre: 0.09 and 0.05.
  - About the centre fitted to the translation: 0.14 and 0.06.
  - No single centre gives the ulnar slide on the triquetrum (Brown: 5.3 mm at 34° of ulnar deviation).
- **Tried and not kept:** the translation-fitted centre carried to the atlas pisiform (12.4 mm proximal, 25.3 radial and 5.7 dorsal of its centroid, scaled by size).
  - It spoiled FCU's flexion lever in extension (0.6 mm at 60°, Loren 12.3) and the pisohamate span in extension (+3.6 mm against −0.3).
  - The cause, judged: the atlas pisiform sits differently on its carpus (section 1.3), so an offset from the bone does not carry over.
  - **The radiocarpal centre is kept (judged).**

### 1.2 The pisohamate (PH) and pisometacarpal (PM) ligaments

| Source | Read | Subjects | Finding |
|---|---|---|---|
| `yamaguchi1998pt` | abstract | 80 embalmed wrists (55 M, 25 F, 36–93 y) | Type A, both ligaments from the palmar-distal pisiform, 52.5 %; type B, PH from its radial side, 41.3 %; type C, B with a PM slip to the hook, 6.2 %. No millimetres. |
| `rayan2005` | abstract | 12 cadaver arms | PH shorter, wider and thicker than PM. PM resists proximal force, PH ulnar force, the ulnar pisotriquetral ligament radial force. A search excerpt of the full text gives PH 5.9 × 6.1 × 4.8 mm; it is unverified (the publisher refused) and **not used**. |
| `jameson2002` (new) | abstract (helper) | 45 wrists, radiographs and fluoroscopy | The pisiform moves about 2.5 mm distally in extension and 2–3 mm proximally in flexion. The pisiform–hamate gap is 7.5 mm neutral, 8 in extension, 2 in active and 0 in passive flexion: a radiographic gap, not a 3-D distance. A lead. |
| Brown database | derived | 60 wrists | The distal pole (the most distal vertex) to the hook (the hamate's most palmar vertex) is 13.8 mm in neutral (SD 3.5, helper). By wrist angle, the bin medians change by −1.3 to +2.0 mm (SD ≤ 2.3; table in 2.2). |

**Not found:**
- how FCU's force divides between PH and PM;
- either ligament's stiffness;
- PM's footprint on the fifth (or fourth) metacarpal's base, in millimetres.

**The model:**
- its single distal pole matches type A, the majority;
- its end point midway between the hook and the fifth metacarpal's palmar base is an equal split, which stays judged;
- its pole-to-hook distance is 11.0–11.1 mm on jr15 and 13.4–13.6 mm on jr20, against 13.8 (3.5).

### 1.3 Where the atlas pisiform sits (derived; reported, not changed)

| Relation | Model (jr15) | Brown, 60 wrists: mean (SD) |
|---|---|---|
| Pisiform centroid from the triquetrum's, distal / ulnar / palmar (mm) | 2.8 / −0.7 / 12.1 | 7.4 (3.1) / 2.3 (1.6) / 9.0 (2.2) |

- **Frames:** the model's distal axis is perpendicular to its wrist axes, and Brown's runs along the radius shaft, so a few degrees of tilt are possible (judged).
- **Reading:** the atlas pisiform sits about 4.6 mm proximal and 3.0 mm radial on its triquetrum (−1.5 and −1.9 SD).
- **Against the three CT wrists:** joint rounds 15–20 placed the pisiform inside the three CT wrists' range, relative to the radius. The two datasets do not agree in this relation.
- **Next:** a joint round should add the Brown database's carpal relations to the seat fit. It was not done here, because a re-seat changes the CT joint spaces and every wrist path.

### 1.4 FCU's lever: measured sources besides `loren1996`

- **`garland2018`** (full): only means over the range (deviation 11.7, SD 4.2; flexion 11.3, SD 2.1).
- **`horii1993`** (abstract): the levers are "consistent" through the range.
- **`nichols2015`:** curves only in a figure and an appendix the helper could not reach.
- **`okeefe2013`:** only the abstract (excising the pisiform lets FCU retract and raises its force).

No measured source besides Loren shows FCU's deviation lever crossing zero (helper).

## 2. The tests (four configurations, measure profile)

### 2.1 The pisiform's turns against `moojen2001` (`pisiform_turns_compared_with_moojen_2001_in_living_wrists`)

**Method:**
- the pisiform's attitude vector against the radius, about the model's wrist axes, signed as the wrist's coordinates;
- the hand turns exactly by the coordinates (the series wrist), as φc is the capitate's;
- 16 positions, flexion and deviation each (32 comparisons);
- window: 2 SD (judged, as for the measured levers);
- Moojen's pronation–supination of the pisiform is not compared (the model's pisiform has no turn about the forearm's axis).

| | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|
| Comparisons beyond 2 SD | **6** (radial deviation 10–20°: +3.1 to +4.9 SD; extension 30–60°: +2.5 to +4.5) | 6 | **0** (largest +1.54) | 0 |

**Why the row rule fails:**
- in radial deviation the row flexes 0.70°/°, carrying the pisiform with it (15.8° at 20°), where Moojen's pisiform extends 5.6°;
- in extension the row turns 0.61°/°, where Moojen's pisiform turns 0.77°/° (46.0° at 60°, SD 2.5).

### 2.2 The pisohamate span against the Brown database (`the_pisohamate_span_keeps_its_length_as_in_the_brown_database`)

The change in the pole-to-hook distance from neutral, at each bin's median angle. The window is 2 SD of the bin's positions (judged).

| Bin (n) at wrist flexion, deviation | Brown median (SD) | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|---|
| radial 13.6° (6) | −1.24 (0.83) | +3.41 | +3.76 | +2.62 | +2.59 |
| radial 8.7° (33) | −0.73 (0.71) | +2.25 | +2.54 | +1.68 | +1.70 |
| ulnar 7.0° (16) | +0.21 (0.96) | −1.57 | −1.87 | −1.35 | −1.34 |
| ulnar 15.6° (28) | +0.20 (1.68) | −3.26 | −4.59 | −3.04 | −3.27 |
| ulnar 22.0° (19) | +1.95 (2.31) | −4.07 | −6.16 | −4.24 | −4.54 |
| ulnar 34.3° (12) | −1.27 (0.72) | −4.27 | −8.62 | −6.34 | −7.09 |
| extension 56.5° (12) | −0.31 (0.65) | +1.70 | +2.31 | **−0.34** | +0.34 |
| extension 28.8° (34) | −0.01 (0.91) | +0.65 | +1.08 | −0.32 | +0.11 |
| extension 17.5° (78) | −0.05 (0.95) | +1.27 | +1.65 | +0.45 | +0.72 |
| flexion 13.1° (20) | −0.05 (0.58) | −0.65 | −1.09 | −0.27 | −0.52 |
| flexion 36.0° (33) | −1.33 (1.19) | −0.28 | −1.39 | +0.36 | −0.39 |
| flexion 50.8° (16) | −1.50 (2.2) | −0.32 | −2.27 | +0.09 | −1.05 |
| **Bins beyond 2 SD** | | **6** | **7** | **4** | **5** |

- **Result:** with P, every flexion–extension bin passes. Deviation still fails: the span shortens by 3–7 mm in ulnar deviation where the measurement holds it.
- **Within the Brown wrists' own geometry,** the same coupling about the radiocarpal centre keeps the span within about 0 to −3.8 mm (derived; `out_pisiform_kinematics.json`, `pole_to_measured_hook_change_by_rule_mm`).
- **So the remaining miss lies in the atlas geometry** (where the pisiform sits, section 1.3) and in the slide no single centre gives (judged).

### 2.3 FCU's flexion lever (`fcu_flexion_lever_compared_with_loren_1996_and_the_pooled_measurements`)

- **Measured:** `loren1996`'s neutral-forearm fit, 14.0 − 0.028x (x = extension), with SD 3.1 (its peak SE 1.4 × √5, judged as R30a judged the deviation lever's).
- **Pooled:** R30a's tendon-excursion value, 11.56 (2.51) mm (`garland2018`, `friden2004`, `loren1996`).
- **Window:** 2 SD; elbow 90°, forearm neutral.

| | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|
| At 0° (Loren 14.0) | +0.01 SD | −0.06 | +0.03 | −0.02 |
| At 20° flexion (14.6) | −0.33 | −0.32 | −0.24 | −0.30 |
| Mean over ±60° (11.56) | +0.50 | +0.53 | +0.40 | +0.34 |

Passes on all four.

### 2.4 FCU's deviation lever (`carpus_round5.rs` and `fcu_deviation_lever_changes_sign_where_loren_1996_measured`)

**FCU's lever in the neutral forearm** (mm; the two heads weighted by peak force; elbow 90°):

| Ulnar deviation | jr15 | jr20 | jr15 + P | jr20 + P | `loren1996` neutral |
|---|---|---|---|---|---|
| −15° | 12.4 | 13.0 | 15.4 | 15.2 | 29.6 |
| 0° | 13.9 | 14.6 | 15.6 | 15.6 | 23.0 |
| 20° | 14.0 | 14.5 | 14.6 | 15.5 | 5.4 |
| 30° | −17.3 | 8.3 | 11.6 | 14.3 | −81 (fit extrapolated) |
| 40° | −25.4 | −17.3 | 3.4 | 11.3 | |

**The claims** (window 2 SD; 4.7 mm judged by R30a):

| Claim | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|
| Zero crossing (window 18.7–23.2°, derived: where the fit lies within 2 SD of zero) | 27.3° | 33.7° | none to 40° | none to 40° |
| At the neutral wrist | −1.94 SD | −1.79 | −1.57 | −1.56 |
| At 20° ulnar | +1.82 | +1.95 | +1.96 | **+2.14 (fails)** |
| Mean over the sweep (13.15, SD 4.70) | +0.03 | +0.23 | +0.43 | +0.50 |

**Where the committed lever comes from** (model; a scratch probe of each span's share of −∂L/∂q; not committed):

| Ulnar deviation | jr15: span to the pisiform + ligament span (its length) | jr15 + P |
|---|---|---|
| 0° | −5.9 + 19.8 (10.0 mm) | +3.7 + 11.9 (9.7 mm) |
| 20° | −5.5 + 19.4 (3.1 mm) | +3.8 + 10.8 (5.6 mm) |
| 28° | −5.4 + 0.3 (1.0 mm) | +3.8 + 8.7 (4.2 mm) |
| 30° | −5.3 − 12.0 (1.2 mm) | +3.8 + 7.7 (4.0 mm) |

- **On the row,** the span to the pisiform pulls radially (−5.9 mm): the row extends 0.70°/° and carries the pisiform distally.
- **The ligament span flips** as the hand's end passes the pisiform's pole.
- **With the measured pisiform,** both spans pull ulnarly and nothing crosses.

### 2.5 FCU's sarcomere length at full flexion (`lieber2002`; 1 SD)

| | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|
| µm (of optimal) | 1.70 (0.63) | 1.77 (0.66) | 1.94 (0.72) | 1.96 (0.73) |
| SD from 2.41 (1.07) | −0.66 | −0.60 | −0.44 | −0.42 |

Passes on all four, nearer with P.

### 2.6 Carpus round 5's Delp tests (`atlas_forearm.rs`)

**Posture:**
- flexion: thumb up;
- deviation: palm down, at the model's pronation limit, at 24° radial, neutral and 35° ulnar.

**Peaks and the neutral wrist:**

| Claim | Measured | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|---|
| Flexion at 40° | 11.1 (3.66) | 16.03, +1.35 F | 17.21, +1.67 F | 17.09, +1.64 F | 17.60, +1.78 F |
| Greatest ulnar of the three | 9.5 (2.2) | 5.48, −1.83 F | 6.31, −1.45 F | **8.46, −0.47 P** | **10.21, +0.32 P** |
| Ulnar at the neutral wrist | 9.1 (2.2, judged) | 5.48, −1.65 F | 6.01, −1.41 F | 6.28, −1.28 F | 6.38, −1.24 F |
| Greatest radial | 11 (2) | 10.57, −0.21 P | 10.85, −0.08 P | 10.55, −0.23 P | 10.83, −0.09 P |

**Table 1, each value against the ten men's range** (N·m; yes = inside):

| Position, group | Delp mean (range) | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|---|
| Full radial, ulnar deviators | 6.1 (2.0–11.9) | 2.32 yes | 2.46 yes | 3.65 yes | 3.35 yes |
| Full radial, radial deviators | 7.6 (4.4–10.4) | 10.57 no | 10.85 no | 10.55 no | 10.83 no |
| Neutral, ulnar deviators | 9.1 (5.9–11.9) | 5.48 no | 6.01 yes | 6.28 yes | 6.38 yes |
| Neutral, radial deviators | 11.0 (7.9–15.3) | 5.88 no | 5.88 no | 5.88 no | 5.88 no |
| **Full ulnar, ulnar deviators** | 2.8 (2.3–7.3) | 4.27 **yes** | 6.31 yes | 8.46 **no** | 10.21 no |
| **Full ulnar, radial deviators** | 6.9 (1.4–12.4) | 4.61 **yes** | −1.25 no | −1.86 **no** | −2.20 no |
| Inside | | 3 of 6 | 3 of 6 | 2 of 6 | 2 of 6 |

**Reading (judged).** With P, the greatest ulnar moment passes only because the model is strongest at full ulnar deviation (8.46 N·m), where Delp's men were weakest (2.8, "70 % less than at neutral"). The pass is the wrong shape. Table 1's full-ulnar rows show it.

### 2.7 The CT joint spaces and the other suites

**Joint spaces (`joint_round20`):** the pisiform's turns do not change any space in the neutral pose.

| | jr15 / jr15 + P | jr20 / jr20 + P |
|---|---|---|
| Carpal spaces inside the corrected windows | 3 of 17 | 14 of 17 |
| DRUJ | 0.02 mm (fails) | 0.02 mm (fails) |

**The suites** (the same tests pass and fail on each pair of seats):

| Suite | jr15 | jr20 | jr15 + P | jr20 + P |
|---|---|---|---|---|
| `carpus_round5` | 2 of 2 | 2 of 2 | 2 of 2 | 1 of 2 (FCU at 20°) |
| `carpus_round6` (new) | 1 of 4 | 1 of 4 | 2 of 4 | 2 of 4 |
| `atlas_forearm` | 8 of 15 | 8 of 15 | 8 of 15 | 8 of 15 |
| `carpus` | 5 of 5 | 4 of 5 (the 4.77 mm hand-move quote) | 5 of 5 | 4 of 5 |
| `carpus_round2`, `carpus_round3`, `real_elbow_round17`, `real_elbow_round18` | pass | pass | pass | pass |
| `carpus_round4` | 1 of 2 (ECU −2.9 mm) | 1 of 2 (−3.1) | 1 of 2 (−2.9) | 1 of 2 (−3.1) |
| `grasp` | 7 of 9 | 7 of 9 | 7 of 9 | 7 of 9 |
| `hand_h2_grip` | 6 of 11 | 6 of 11 | 6 of 11 | 6 of 11 |

These suites ran before the H2i merge. H2i changes only the thumb.

**Inside `atlas_forearm`:**
- Garland's 12 levers are within 2 SD on all four. FCU deviation is +0.4 / +0.6 / +0.8 / +0.9 SD; FCU flexion +0.9 / +0.9 / +0.8 / +0.7.
- Holzbaur's flexion ratio is 0.83 / 0.85 / 0.86 / 0.86.
- Across studies, extension is −1.62 / −1.60 / −1.63 / −1.59.
- The FCR/PL fibre ranges are unchanged.
- The passive flexion moment fails on all four, as since passive round M1.

## 3. The decision by the owner rules

| Claim (like for like) | jr15 | jr15 + P | jr20 | jr20 + P |
|---|---|---|---|---|
| Moojen's pisiform turns | fails | **passes** | fails | passes |
| Pisohamate span (Brown) | fails (6 bins) | fails (4) | fails (7) | fails (5) |
| FCU's flexion lever | passes | passes | passes | passes |
| FCU's zero crossing | fails | fails | fails | fails |
| FCU at 0°, 20°, sweep (round 5) | pass | pass | pass | **fails at 20°** |
| FCU sarcomere length | passes | passes | passes | passes |
| Flexion at 40° | fails | fails | fails | fails |
| Ulnar peak, palm down | fails | **passes** | fails | passes |
| Ulnar at neutral, radial peak | fail, pass | fail, pass | fail, pass | fail, pass |
| Table 1, neutral ulnar | fails | **passes** | passes | passes |
| **Table 1, full-ulnar ulnar deviators** | **passes** | **fails** | passes | fails |
| **Table 1, full-ulnar radial deviators** | **passes** | **fails** | fails | fails |
| CT carpal spaces | 3 of 17 | 3 of 17 | 14 of 17 | 14 of 17 |

**Verdicts:**
- **jr15 + P against jr15:** it fails two claims the committed model passes, so it stays staged. It passes three claims the committed model fails.
- **jr20 against jr15:** it stays staged, as in round 5.
- **jr20 + P against jr15 + P** (if P were adopted): it fails FCU at 20° ulnar, which jr15 + P passes, so it would stay staged too.
- **No model file changes behaviour.** `arm.json` changes only in the pisiform's note: its ligament length was printed "0.0 mm" (metres formatted as millimetres) and now reads 9.2 mm. `arm_builder --check` passes. The volume does not change (no tissue body moved), so `--volume --check` was not needed.
- **No long recording needs re-recording.** If jr15 + P were adopted later, `elbow-curl.kenrun` would not need it either (judged): it moves only the elbow with the wrist in the atlas pose, where the pisiform's turns are zero and FCU's path is unchanged.

## 4. What was built

- **`crates/arm_builder/src/carpus.rs`:**
  - `[carpus] pisiform_coupling` (`PisiformCouplingSpec`: four coefficients, source and note);
  - `pisiform_measured`, which turns the pisiform by them about the radiocarpal centre (`pisiform.rs`);
  - `pisiform_measured` and `pisiform_slides` together are refused.
- **`crates/arm_builder/src/variants.rs`:** the variant field `pisiform_measured`.
- **Variants (`models/arm/variants.toml`):** `pisiform-measured` and `carpus-ct-bias-pisiform`.
- **The derivation:**
  - `tools/research/cr6/pisiform_kinematics.py` (`--check` reproduces `out_pisiform_kinematics.json`);
  - `fetch_brown.sh` and `MANIFEST.md`;
  - run with `.tools/seg-env/bin/python3 -I`.
- **Records:**
  - `reference/measurements/i_pisiform_motion.csv`: Moojen's Table VI-I and the four Brown coefficients;
  - subject records `moojen2001` and `akhbari2019-pisiform`;
  - the four coefficients registered in `models/arm/register/arm.toml`.
- **Tests:** `crates/biomech_arm/tests/carpus_round6.rs`, four measured tests. None is loosened; three fail on the committed model.

## 5. For the owner

**1. Should a pass that rests on a path artefact block a measured anatomy change?**
- jr15 passes Table 1's two full-ulnar claims only because FCU's ligament span collapses to 1 mm and flips.
- Against it, the Brown database holds that span within 2 mm, and both Brown and Moojen say the pisiform does not extend with the row.
- The measured pisiform fixes Moojen (6 failures to 0), the ulnar peak and the neutral ulnar moment. It moves the full-ulnar moments out of Delp's range, in the direction the artefact had hidden.
- The literal rule keeps it staged. If the owner reads the rule as applying only to passes made for the right reason, jr15 + P is ready to adopt: `pisiform_measured = true`; no tissue, recording or other quote changes, judged from the reference-pose argument above; a workspace run would confirm.

**2. The missing mechanism, Delp's weak full-ulnar deviators and Loren's collapse** (judged; next work):
- When the hand comes near the pisiform in ulnar deviation, PH and PM slacken. FCU then pulls on the pisiform and, through it, on the triquetrum: the proximal row.
- On the measured pisiform, the span to it gives only +3.8 mm of ulnar lever. A slack-capable continuation (a ligament of fixed length that carries no tension once shorter than slack) would drop FCU's lever at full ulnar deviation without the artefact.
- It needs:
  - the ligaments' slack lengths (not measured; the Brown pole-to-hook distance, 13.8 mm, is an upper bound for PH);
  - a line-model path that can end on one of two bodies.

**3. The pisiform's seat:** the Brown database places it about 4.6 mm more distal and 3.0 mm more ulnar on its triquetrum than the atlas (section 1.3). A joint round should fit the seat to the Brown carpal relations alongside the three CT wrists.

**4. The pisiform's ulnar slide** (0.16 mm per degree, measured) needs a translation the two driven turns cannot give. A third driven link, a slide along the facet, would carry it.

## 6. For the lead: H2i's thumb base on both seats

No seat decision moves the trapezium (nothing was adopted). For the record: H2i's `h2i_cmc_axes.py --contact`, run with each seating file and that seat's arm (jr20 from the rebuilt `carpus-ct-bias` variant, after the H2i merge), gives MC1 base vertices inside the trapezium:

| Posture | jr15 (committed) | jr20 (staged) |
|---|---|---|
| Atlas posture | 20 of 93, 3.37 mm deep | 34 of 93, **3.92 mm** deep |
| CMC zero | 15, 3.02 | 18, 2.85 |
| Flexion ±30° | 19, 2.69 / 14, 3.63 | 20, 2.89 / 15, 3.37 |
| Abduction ±30° | 1, 1.19 / 17, 4.12 | 0 / 23, **4.79** |

The staged seat deepens the overlap by 0.5–0.7 mm at the drawn posture and in adduction. Seating MC1 with the trapezium (H2i's item) is needed on either seat.

## 7. Sources

**New** (`reference/sources/carpus-round6.toml`):

| Id | Used for | Read |
|---|---|---|
| `moojen2003thesis` | the full text of `moojen2001` (chapter 6) | full (UvA repository; personal use only, numbers cited) |
| `jameson2002` | the pisiform's radiographic travel; the pisiform–hamate gap | abstract (helper) |

**Upgraded:** `moojen2001`, abstract → full (through the thesis); Table VI-I is now a measurement table.

**The Brown database:** `akhbari2019` (data, MIT) is now fetched and read. A new subject record covers it (30 subjects, 15 F and 15 M, 60 wrists).

**Used as registered:** `moore2007`, `loren1996`, `garland2018`, `friden2004`, `lieber2002`, `delp1996`, `yamaguchi1998pt`, `rayan2005`, `pevny1995`, `okeefe2013`, `horii1993`, `nichols2015`, `andreassen2026data`.

## 8. Checks

Run after merging `62d190de`, measure profile, 45 W.

- `pisiform_kinematics.py --check`: matches.
- `arm_builder --check`: passes (before and after the merge). The three variants rebuild.
- Clippy (`--workspace --all-targets -D warnings`): clean. rustfmt was run on the changed files.
- `python3 tools/book/sources.py check`: 2,467 sources ok.
- `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- Proofs: not touched.
- Disk: one profile (measure). Scratch probes and logs under `target/cr6/` were not committed. The Brown database (3 GB extracted) sits in `local/research-data/brown-carpal-db/`.
- The workspace: section 8.1.

### 8.1 Workspace

`cargo test --profile measure --workspace --no-fail-fast`, after the merge: **1,485 passed, 27 failed, 124 ignored.**

**Three failures are this round's, and they are deliberate.** They are new measured tests that fail on the committed model (section 2):
- `carpus_round6::pisiform_turns_compared_with_moojen_2001_in_living_wrists` (6 of 32 beyond 2 SD);
- `carpus_round6::the_pisohamate_span_keeps_its_length_as_in_the_brown_database` (6 of 12 bins);
- `carpus_round6::fcu_deviation_lever_changes_sign_where_loren_1996_measured` (27.3° against 18.7–23.2°).

**The other 24 are the base's**, the same set carpus round 5 and H2i reported. No model behaviour changed (`arm_builder --check` passes; `arm.json` differs only in the pisiform's note). Each failure and its cause:
- **`atlas_arm` ×1:** Frey-Law at 15°, −2.03 SD (passive M1).
- **`atlas_forearm` ×7:**
  - round 5's three Delp tests (+1.35 SD; −1.83 SD; 3 of 6 outside);
  - the passive flexion moment;
  - Holzbaur's 0.83;
  - across studies, extension −1.62;
  - the FCR/PL fibre ranges.
- **`atlas_shoulder` ×1:** supraspinatus 0.38.
- **`carpus_round4` ×1:** ECU's rotation trend, −2.9 mm.
- **`grasp` ×2:** 3.94 N per newton; the fingers' close with the wrist extended.
- **`hand_h2` ×1** and **`hand_h2_grip` ×5:** H2i's six.
- **`joint_round20` ×2:** carpal spaces 3 of 17; DRUJ 0.02 mm.
- **`nerves` ×2:** the ulnar strain at Mihata's postures.
- **`biomech_labs::arm_catchup` ×1:** the flexed-wrist grip (Q1's).
- **`kenoma_desktop::headless` ×1:** `every_lab_renders_as_a_whole_window` (`shot.time > 0`). As in round 5, it is environmental (judged): no desktop file changed, and it ran under the other lanes' load.
