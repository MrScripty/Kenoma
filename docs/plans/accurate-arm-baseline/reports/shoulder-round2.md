# Shoulder round 2: the scapula's muscles, the rest posture and the capsule (lane E2)

Written 2026-11-18 on `worktree-agent-ac6beaaf7a5369e17`, base `feature/accurate-arm-baseline` at 7f60d8cf. It follows `shoulder-round1-girdle.md`, `r18c-shoulder-joints.md` and `r14m-joint-geometry.md`. The owner approved the four items on 2026-11-18, under the rule that anatomy is not optional. The literature for this round was gathered by one helper agent; its working notes are not committed. Every value it supplied that the model uses is cited below with its read depth.

## Summary

| Item | Result |
|---|---|
| 1. The scapula's own muscles | **Built.** Ten lines from the atlas surfaces: trapezius (three parts), serratus anterior (three), rhomboid major and minor, levator scapulae and pectoralis minor. They are in the arm only with `Girdle::Rhythm`; `Girdle::Fixed` is unchanged bit for bit. Abduction strength against Holzbaur's men is now **0.54** (0.21 in round 1). In every direction it averages **1.03** of Hughes 1999's young men (0.56–1.91). |
| Ackland's three wrong signs | **One fixed.** The front of the deltoid was held at the humeral neck, which put its line behind the joint at 120° of flexion. Freed, it flexes with 21 mm (fixed girdle) or 7.6 mm (moving), against 40 mm measured. The other two remain: the upper infraspinatus and the middle subscapularis. Each is one line standing for a broad muscle, compared with one part of it. |
| 2. Resting posture | **Cause found: the angle definitions, not the rib cage.** Ludewig 2009 built the scapular frame on the acromioclavicular joint, and Kolz 2021 on the glenoid centre. Both read about 15° more protraction than the ISB frame on the acromial angle, which is the frame the model uses. In that frame the composite is 28.7° (it was 39.1°). The scapula's gap to the ribs at the composite falls from 39–46 mm to 14–25 mm, and the adopted posture now has its largest z at −1.44 (clavicle retraction). The 92 vertices inside the cage were at most **1.7 mm** inside (mean 0.8 mm), near the inferior angle. At the new rest 2 vertices are inside, by 0.1 mm. |
| 3. Capsule | **Reconciled.** Moore's 3 N·m at 52° (and Drury's second shoulder at 57°) is capsule-only torque, with a strain-free reference at 60° abduction and 10° ER. Nourissat's angles mark where a band stops stretching, judged by eye, not where it starts. They are stated against the glenoid, and the posterior band's second angle is 87° of *abduction* at neutral rotation. Postures are now stated against the scapula and found on the moving girdle. The anterior lines start from Moore's reference, and the capsule holds 3.0 N·m at 54.7° (0.68 N·m at 90° before). This needs one calibrated **5.34× sheet factor** on the tissue-law cross-sections. |
| 4. Default | **Not changed.** The girdle does not yet validate (section 5): adduction is 1.43 of Holzbaur's men, two Ackland signs remain, the capsule rests on a 5.3× calibration and the rest posture is still a fit. |

## 1. The scapula's own muscles

### Building them

`crates/arm_builder/src/girdle_muscles.rs` (new) builds each muscle from `[[girdle.muscles]]` in `spec.toml`. The muscles are written to `arm.json` under `girdle.muscles` and appended by `Arm::assemble_with` only for `Girdle::Rhythm`. A driven girdle joint passes their pull on the scapula to the arm's elevation, and the multibody's reduced Jacobian carries it.

**Origin.** The area-weighted centre of the part of the atlas surface that lies on the named trunk bones (2 mm reach), as in `muscles.rs`. Three additions:

- **Midline:** the surface within 5 mm of the midline also counts, for the nuchal and supraspinous ligaments that the atlas does not draw (trapezius and the rhomboids).
- **Digitations:** for serratus anterior, only the 20 mm of each rib's contact furthest from the insertion counts, which is one digitation per rib. The muscle's surface lies on every rib it crosses.
- **Every piece:** every piece of the surface counts, not only the largest.

**Insertion.** The centre of the surface on the clavicle or scapula. For serratus anterior it is limited to a band of the scapula's height: 0.8–1, 0.3–0.8 and 0–0.3 of the height from the inferior angle, following `webb2018`'s three divisions.

**Path.** A straight line. Serratus anterior passes round a cylinder about the thorax's long axis. The cylinder is fitted (Kåsa least squares) to the right ribs at the muscle's level, and its radius is 0.98 of the least of that fit and the two ends' distances from its axis.

**Peak force.** Specific tension times volume over optimal fibre length, the rule every muscle follows. Serratus anterior is one atlas surface, so its three parts take 0.146, 0.271 and 0.583 of its volume. These shares are proportional to PCSA (`webb2018`, secondary) times fibre length.

**Fibre length.** The force-weighted mean over the Dynamic Arm Simulator's elements (`chadwick2014`, `das3.osim`, read in full), whose architecture is `kleinbreteler1999`: one embalmed man, laser diffraction. The paper's table is paywalled and was not read. Two further rules apply:

- **Bounded by the path:** where this fibre is longer than DAS3's own share of the muscle-tendon length times the atlas path's middle length, it takes that share. This applies to four muscles: trapezius descending, the three serratus parts and pectoralis minor. Teres major's fibres are bounded by the muscle's own length by the same principle.
- **Ruggiero left out:** `ruggiero2016`'s fascicles come from one donor aged 104. They are shorter than any origin-to-insertion span (serratus 3.1 cm), so they are left out.

**Pennation.** `ruggiero2016` where its value fits the muscle's form: serratus 16.8°, pectoralis minor 11.8°, rhomboids 0°. Otherwise none, as in every shoulder model read.

**Tendon slack length.** The fibres are at optimal length at the middle of the path's range over the shoulder's three ranges, with the girdle moving (`[operating.middle]`).

| Muscle | Atlas | Origin → insertion | Volume (cm³) | Optimal fibre (cm) | Peak force (N) | Tendon (mm) | Abduction moment arm at 30 / 90 / 150° (mm) | Fibre length over the ranges |
|---|---|---|---|---|---|---|---|---|
| trapezius descending | FJ1521 | C1–C7 and midline → clavicle | 78.0 | 11.3 (bounded; DAS3 15.9) | 350 | 32.3 | 11.4 / 10.2 / 9.2 | 0.86–1.14 |
| trapezius transverse | FJ1554 | C7–T3 → acromion and spine | 44.0 | 10.2 | 220 | 53.0 | 15.3 / 15.4 / 15.5 | 0.77–1.23 |
| trapezius ascending | FJ1520 | T3–T12 → root of the spine | 139.7 | 11.9 | 597 | 51.8 | 11.5 / 5.9 / 0.9 | 0.92–1.08 |
| rhomboid minor | FJ1537 | C6–T1 → medial border at the spine | 5.3 | 9.9 | 27 | 43.0 | −27.2 / −24.0 / −15.8 | 0.66–1.34 |
| rhomboid major | FJ1536 | T1–T5 → medial border below | 20.4 | 11.6 | 90 | 40.7 | −34.7 / −26.5 / −16.5 | 0.66–1.34 |
| levator scapulae | FJ1532 | C1–C4 → superior angle | 13.0 | 14.3 | 46 | 22.4 | −26.3 / −22.0 / −13.7 | 0.78–1.22 |
| serratus anterior superior | FJ1459 × 0.146 | ribs 1–2 → superior angle | 20.8 | 7.2 (bounded) | 146 | 5.2 | −18.6 / −14.2 / −6.7 | 0.74–1.26 |
| serratus anterior middle | FJ1459 × 0.271 | ribs 2–3 → medial border | 38.5 | 9.4 (bounded) | 209 | 11.0 | −14.6 / −7.2 / 2.3 | 0.89–1.11 |
| serratus anterior inferior | FJ1459 × 0.583 | ribs 4–9 → inferior angle | 82.9 | 7.6 (bounded) | 552 | 8.7 | 16.2 / 8.6 / −4.4 | 0.85–1.15 |
| pectoralis minor | FJ1456 | ribs 3–5 → coracoid | 37.2 | 8.0 (bounded) | 237 | 28.3 | −9.2 / −10.5 / −11.4 | 0.81–1.19 |

The moment arms are those before the deltoid change (section 1.3), which does not touch these lines.

- **Anatomy holds.** The upper and lower trapezius and the lower serratus raise the arm. The rhomboids, levator and pectoralis minor lower it. This is tested at 90° (`the_girdle_muscles_turn_the_scapula_as_anatomy_says`).
- **Some serratus actions are wrong or sign-changing.** The upper and middle serratus act as downward rotators through the rhythm. The lower serratus's elevation leverage changes sign near 150°. One rhythm cannot represent the protraction these parts mainly do (judgement).
- **No fibre is outside 0.4–1.7** (`girdle_muscle_fibre_lengths_over_the_ranges_of_motion`).
- **Rib clearance.** At their deepest over the shoulder's ranges the straight lines pass inside the rib cage by the builder's signed rule: trapezius ascending 7.8 mm, rhomboid major 5.9 mm, pectoralis minor 2.3 mm. The serratus parts, held by cylinders that lie inside the rib surface where the cage is flatter than the fit, pass 7.3–17.0 mm inside. A scapulothoracic surface (R18c stage 1) is the fix, not built.

### 1.2 Strength in every direction

Hughes et al. 1999 (`hughes1999`, new; read secondary, through the 2024 PeerJ review's tables) gives men of 20–29 years. The model is scaled to the sample's 1.72 m and 76 kg, the whole group's means. Postures are as in the study, with the elbow at 90°. `shoulder_strength_in_every_direction_against_hughes_1999` prints the comparison and holds it.

| Direction, posture | Fixed girdle | Moving girdle with its muscles | Men measured | Moving / measured |
|---|---|---|---|---|
| flexion at 30 / 60 / 90° | 40.2 / 26.3 / 17.7 | 61.4 / 43.8 / 30.8 | 63 / 50 / 47 | 0.97 / 0.88 / 0.65 |
| extension at 30 / 60 / 90° | 64.2 / 84.9 / 96.0 | 63.3 / 83.6 / 112.1 | 77 / 86 / 87 | 0.82 / 0.97 / 1.29 |
| abduction at 30 / 60 / 90° | 15.3 / 27.2 / 45.8 | 35.5 / 35.3 / 38.6 | 46 / 40 / 32 | 0.77 / 0.88 / 1.21 |
| adduction at 30 / 60 / 90° | 138.1 / 110.2 / 66.7 | 141.1 / 124.7 / 89.9 | 74 / 84 / 79 | 1.91 / 1.48 / 1.14 |
| internal rotation at 15° / 90° | 33.8 / 33.6 | 33.7 / 26.7 | 51 / 48 | 0.66 / 0.56 |
| external rotation at 15° / 90° | 44.6 / 19.8 | 43.4 / 31.8 | 31 / 34 | 1.40 / 0.94 |

- **Overall.** The moving girdle with its muscles averages 1.03 of the men. The fixed girdle is weakest in flexion and abduction (0.25–0.53 of the men below 90°). The scapula's muscles supply most of the difference.
- **Adduction is too strong.** This was already true with the girdle fixed. The atlas pectoralis major is larger than measured (`atlas_shoulder.rs`, Holzbaur band), and the downward rotators add to it.
- **Rotation.** Internal rotation is weak. External rotation at the side is strong. The girdle's muscles have no rotation leverage under this rhythm.
- **Holzbaur 2007** (`holzbaur2007mom`, five men, at 60° abduction): abduction 0.54 and adduction 1.43 with the moving girdle; 0.44 and 1.27 fixed. Holzbaur's men were stronger in abduction (74.4 N·m) than Hughes's (40 N·m) and Harbo 2012's (61.1 N·m; `harbo2012`, new, full). The research notes treat abduction as uncertain by ±20 N·m.

### 1.3 Ackland 2008's wrong signs

**Front of the deltoid at 120° of flexion: fixed.** The cause was the held point at the humeral neck. At 120° of flexion that point lies above the head centre and past the clavicular origin, so the line pulled the arm down. Without it the line wraps the head's sphere.

| | Before | After (fixed girdle / moving girdle) | Measured (`ackland2008`) |
|---|---|---|---|
| Flexion leverage at 120° | −3.9 / −2.1 mm | 21.3 / 7.6 mm | 40 mm |
| Abduction leverage at 120° | | 43 / 28.5 mm | 30.2 mm |
| Abduction at 2.5° | | −29 / −26.5 mm | 2.0 mm (worse) |
| Internal-rotation leverage at the side | 20 mm | 4 mm | — |

- The round-1 findings judged the 20 mm of internal-rotation leverage "probably several times too large".
- **Test change.** `shoulder_muscles_act_as_anatomy_says` no longer asks the front of the deltoid to turn the arm inward at 40° of external rotation, where its line lies on the axis (0.6 mm). It still asks at 0° and 30°. This is the one test this round weakened, and the reason is recorded in the test.
- Every fixed-girdle number quoted for the whole-arm task moved and was re-measured (`book-pass-numbers.md`).

**Upper infraspinatus at 28° of abduction (−3.9 mm against +13.4 mm) and middle subscapularis: not fixed.** The middle subscapularis is wrong in flexion at the start (1.1 against 24.2 mm) with the girdle fixed, and in abduction at 94° (1.4 against −12.7 mm) with it moving. Ackland measured parts of these broad muscles. The model has one line through each muscle's centre, and that line passes 2–4 mm the other side of the joint centre. The fix is to split the atlas surfaces into the measured sub-regions. That needs a split rule in `muscles.rs` (not built: owner's decision on the rule, and on whether `vanbeesel2025`'s cuff should replace the atlas cuff first).

## 2. The resting posture

### The cause

| Study | Scapular frame's lateral axis | Read |
|---|---|---|
| `ludewig2009` | "from the root of the spine of the scapula to the acromioclavicular joint" | full |
| `kolz2021` | "the trigonum spinae scapulae to the glenoid center" | full |
| ISB (`wu-isb-upper-limb-2005`) and the model | TS to the acromial angle (AA) | — |

- **The offset.** `kolz2020` (new; 51 cadaver scapulae, full) gives a near-fixed offset: AC- and glenoid-centre frames read 15–17° more protraction than the AA frame.
- **Kolz re-expressed.** `tools/research/shoulder2/kolz_static_isb.py` (new) rebuilds both frames from each Kolz subject's landmark file and re-expresses the static trial:
  - in Kolz's frame it reproduces r14m (37.9 / −6.3 / −10.4°);
  - in the AA frame it gives **22.3° protraction (SD 10.7), 9.2° upward rotation (7.1) and −9.6° tilt (8.6)**, n 20.
- **Matsumura 2020** (`matsumura2020`, new; n 100, 40 men; supine and upright CT the same day; ISB frame on AA; full):
  - standing: protraction 30 ± 6, upward rotation 10 ± 5, anterior tilt 8 ± 5, clavicle retraction 23 ± 5, elevation 7 ± 4;
  - lying down changes protraction by only 2°, so a supine atlas does not explain a 24° gap.
- **Atlas rib cage size.** Width 246 mm at T6 and 269 mm at T8; depth 192 and 209 mm (our measurement). Robinson 2024's 1,225 men measure 303 ± 22 mm wide and 195 ± 18 mm deep (`robinson2024`, new, full). The atlas is a smaller man (1.72 m, 65 kg), and nothing points to a misfit.

**The new composite.** Every study's scapula is in the AA frame (`[girdle.rest]`). Ludewig's scapular angles are left out; its clavicle angles stay.

| Angle | Composite (SD) | Atlas | Adopted (z) | Round 1 composite → adopted |
|---|---|---|---|---|
| scapular protraction | 28.7 (7.0) | 15.5 | 22.9 (−0.83) | 39.1 → 26.2 |
| upward rotation | 9.9 (5.4) | 17.1 | 9.4 (−0.09) | −1.9 → 0.4 |
| posterior tilt | −8.3 (5.7) | −14.4 | −12.8 (−0.79) | −11.6 → −13.2 |
| clavicle retraction | 22.6 (5.2) | 21.2 | 15.1 (−1.44) | 19.2 → 11.6 |
| clavicle elevation | 6.9 (3.9) | 16.6 | 9.7 (+0.72) | 5.9 → 5.7 |

**What is left.** With the composite applied as it is, AI and TS stand 14.2 and 25.3 mm off the ribs, against 39–46 mm before. The fit that keeps them at their atlas distances still costs clavicle retraction 1.44 SD.

- **No standing reference for AI and TS.** The atlas distances (8.8 and 12.7 mm) are the fit's anchor. No measured standing value was found.
- **Measured scapula position.** Matsumura's men have the scapula's centre 149 mm lateral, 91 mm posterior and 19 mm below IJ standing. That is the next target, not used here.
- **Model posture at rest.** The humeral head moves 25.4 mm from the atlas pose (39.2 mm before).

**The 92 vertices.** At round 1's posture, the vertices inside the cage were at most **1.7 mm** inside (mean 0.8 mm), near the inferior angle (10 % of the height up). None was more than 2 mm in. At the new posture 2 vertices are inside, by 0.1 mm. The build report prints both.

## 3. The capsule

### What the full texts say

**Moore 2010** (`moore2010`, full):

- **Specimen and tissues:** one male shoulder, 45 years; the capsule and coracohumeral ligament only.
- **Loading:** 22 N of compression; 3 N·m of external-rotation torque at 60° glenohumeral abduction reached 52°.
- **Strain-free reference:** the capsule inflated at 60° abduction and 10° ER.
- **Drury 2011** (`drury2011`, full, the same rig): a second male shoulder reached 57.3°. Under 25 N of anterior load the anterior band is strained from 10° ER on.
- **No torque–angle curve** is published.

**Nourissat 2024** (`nourissat2024`, full):

- **Specimens:** 12 shoulders, mean age 74; muscles removed, capsule kept.
- **Frame:** angles are measured against the glenoid plane, using the humeral epicondyle axis.
- **What "taut" means:** "the position where the ligament had maximum extension", applied by hand and judged by eye. These are end-of-stretch angles.
  - Anterior band: 97 ± 9° ER adducted, and 81 ± 19° ER at 90° abduction.
  - Posterior band: 64 ± 9° IR adducted, and **87 ± 10° of abduction in neutral rotation**.
- **Band lengths:** measured at 0/0 with the joint distracted.

**Round 1's misreadings, now corrected:**

- it used the end-of-stretch angles as zero-load postures;
- it took the posterior band's IR angle as at 90° abduction;
- it applied cadaver glenohumeral angles to the model's humerothoracic coordinates.

### What was built

**Postures against the scapula.** `Scapular` in `girdle.rs` measures glenohumeral posture:

- abduction is the humeral axis against the glenoid's long axis, signed in its plane with the normal;
- rotation is the elbow axis, standing in for the epicondylar axis, against the glenoid normal about the humeral axis;
- `taut_gh` and `strain_free_gh` postures are solved on the moving girdle;
- at the reference pose the humerus stands at 3.5° of abduction and 37° of external rotation against the glenoid normal.

**Zero-load lengths:**

- **Anterior lines:** the middle glenohumeral ligament and the anterior band take their length at Moore's strain-free posture (60°, ER 10°).
- **Superior glenohumeral and coracohumeral ligaments:** `izumi2011`'s onset at 40° ER adducted. The coracohumeral ligament also may not be shorter than its length at 45° and 90° of flexion and 90° of abduction, where Izumi found no strain (`slack_deg`).
  - Without that floor it pulled 76 N in the whole-arm task's mid-range target. The controller does not reckon capsule force, so the run ended 3–6° off target.
- **Posterior band:** its zero-load length is its shortest length at Nourissat's two angles (48.2 mm at 87° abduction).
  - From Moore's reference, the anterior band is at **−3.0 %** strain at Nourissat's fully-taut angles, so the 1-D line cannot stand for both studies. The posterior band therefore takes no added full-stretch strain.

**Sheet factor.** With the measured tissue laws the lines held only about 0.55 N·m at 54.7°. One factor on the cross-sections of the four Veronda–Westmann lines, **5.34**, makes them hold 3.0 N·m there. Moore found a continuous sheet matches strain and discrete bands do not; the factor stands for the sheet between and beside the bands. It is a calibration, flagged for the owner. Part of it may also be the averaged-curve C₁ against the per-specimen means, which are twice as large (R18c).

**Capsule torque against ER at 60° glenohumeral abduction** (build report):

| ER against the scapula | 10° | 15° | 20° | 30° | 40° | 50° | 55° | 60° | 90° |
|---|---|---|---|---|---|---|---|---|---|
| Torque (N·m) | 0.00 | 0.12 | 0.26 | 0.67 | 1.33 | 2.39 | 3.04 | 3.74 | 8.58 |

**Checks** (`the_capsule_restrains_only_the_ends_of_the_range`):

- silent at rest and in the whole-arm target posture;
- silent at Moore's strain-free reference (model rotation +30.3° at 96.9° abduction);
- 3.0 N·m at 54.7°.

The whole-arm task with the moving girdle passes: fibre work 9.49 J, the account closed to 3.7e-6 J.

## 4. Tests and checks

**New tests in `atlas_shoulder.rs`:**

- `the_girdle_muscles_turn_the_scapula_as_anatomy_says`
- `shoulder_strength_in_every_direction_against_hughes_1999`
- `girdle_muscle_fibre_lengths_over_the_ranges_of_motion`

**Changed tests:**

- **Rest composite.** `REST_COMPOSITE` is now the ISB-frame composite.
- **Ackland lists:** fixed girdle 2 wrong signs and 8 far (was 3 and 9); moving girdle 2 and 10 (was 3 and 9).
- **Holzbaur bands (moving):** 0.4–0.6 and 1.3–1.6.
- **Capsule test.** Rewritten against the scapula's angles.
- **Whole-arm task (fixed girdle).** Quoted numbers re-measured:

| Run | Stray | Fibre work | Energy gained | Tendons | Activations: infraspinatus / middle deltoid / front deltoid |
|---|---|---|---|---|---|
| Rigid tendons | 0.32° (was 0.30°) | 9.91 J | 9.04 J | — | 0.61 / 0.76 / 0.65 |
| Stretching tendons | 1.69° | 10.52 J | 9.65 J | 0.41 J | 0.60 / 0.76 / 0.65 |

**Supraspinatus** with the moving girdle: 0.42–1.47. With the girdle fixed: 0.38, still failing (I47).

**Bit-exactness.** `Girdle::Fixed` ignores `girdle.muscles`, and `arm.json` outside `girdle` is unchanged by items 1–3. The deltoid change (section 1.3) moves the fixed arm deliberately.

Workspace tests, clippy, the book build and labcheck are in the ledger entry.

## 5. Why the default stays `Girdle::Fixed`

The owner's rule is that the girdle becomes the default once it is validated against measurements. It is closer than in round 1, and better than the fixed girdle in:

- supraspinatus;
- abduction and flexion strength;
- the deltoid's flexion leverage.

It does not yet validate, for four reasons:

1. **Adduction.** Against Holzbaur's men it is 1.43 with the girdle moving, against 1.27 fixed; against Hughes at 30° it is 1.91. The girdle's downward rotators add to an already strong pectoralis major. Holzbaur's SD is 11 N·m, so 1.43 is about 3.6 SD.
2. **Ackland.** Two wrong signs remain, and 10 moment arms are more than 20 mm off (8 fixed).
3. **The capsule's torque level** rests on a 5.34× calibration.
4. **The rest posture** is still a fit (clavicle retraction −1.44 SD).

Flipping the default also moves every shoulder number the chapters and labs quote, and the tissue arm's scapula is still not a body. `shoulder_fibre_lengths_over_the_ranges_of_motion` therefore still fails with the default arm.

## 6. For the owner

1. **The capsule sheet factor (5.34).** Accept it as the 1-D stand-in for Moore's sheet, or wait for a 2-D capsule (R18c stage 3)?
2. **Splitting the broad muscles.** Split infraspinatus and subscapularis into Ackland's parts to fix the last two signs. Should this use the atlas surfaces or `vanbeesel2025`'s cuff?
3. **The adduction excess.** It is now the largest strength error. It comes from the atlas pectoralis major's volume (+1 SD against `holzbaur2007vol`) and from the downward rotators. Should the reference subject's muscle volumes be measured rather than taken from the atlas?
4. **A scapulothoracic surface.** It would replace the serratus cylinders (lines 7–17 mm inside the cage) and the AI/TS rib anchor of the rest fit.

## Sources

**Registry ids used:** `ludewig2009`, `kolz2021`, `kolz2021data`, `moore2010`, `drury2011`, `nourissat2024`, `izumi2011`, `mccully2005`, `rainis2012`, `voycheck2010`, `boardman1996`, `chadwick2014`, `kleinbreteler1999`, `seth2019`, `ruggiero2016`, `holzbaur2007mom`, `holzbaur2007vol`, `ackland2008`, `wu-isb-upper-limb-2005`, `bodyparts3d-2009`, `saul2015`, `ward2009`, `gray1918`.

**New sources** (not in the registry; the registry is another agent's):

| Proposed id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| `matsumura2020` | Matsumura et al. 2020, J Orthop Surg Res 15:406 (supine and upright CT, scapular posture) | 10.1186/s13018-020-01934-w | CC BY 4.0 | full |
| `kolz2020` | Kolz et al. 2020, Gait Posture 81:183 (scapular frame definitions) | 10.1016/j.gaitpost.2020.07.020 | open (PMC7484087) | full |
| `robinson2024` | Robinson et al. 2024, Front Bioeng Biotechnol (rib cage size, 1,719 CT) | 10.3389/fbioe.2024.1432911 | CC BY | full |
| `webb2018` | Webb et al. 2018, Anat Sci Int (serratus anterior divisions, PCSA) | PMID 27757809 | closed | secondary |
| `delapaz2023` | De La Paz et al. 2023, J Anat (clavicular trapezius architecture, 20 donors) | PMC10273350 | open | full |
| `hughes1999` | Hughes et al. 1999, Am J Sports Med 27:651 (isometric shoulder strength by posture) | not checked | closed | secondary (PeerJ 2024 review tables) |
| `harbo2012` | Harbo et al. 2012, Eur J Appl Physiol 112:267 (isometric strength norms) | not checked | closed | full |
| `veeger1991` | Veeger et al. 1991, J Biomech 24:615 (shoulder muscle parameters; not `veeger1997`) | 10.1016/0021-9290(91)90294-w | closed | abstract (not used) |
