# Shoulder round 1: the shoulder girdle (lane E)

Written 2026-11-18 on `worktree-agent-a58370d075ca30a3b`, base `feature/accurate-arm-baseline` at f7f60017, merged again at 56a697bf. Sources: `r18c-shoulder-joints.md` (this round's evidence), `r14m-joint-geometry.md` section 3 (the composite rhythm), `r6-shoulder-girdle.md` (the rhythm's form) and issue I21. The owner approved the five items on 2026-11-18, with the rule that the model must be accurate to real anatomy.

## Summary

- **Built.** The clavicle and scapula are now moving bones driven by a shoulder rhythm. The humeral head is carried by the scapula. The arch over the head is a surface on the scapula, and six capsule lines restrain the joint at the ends of its range. All of it is assembled with `Girdle::Rhythm`.
- **Default.** `Girdle::Fixed` stays the default, and it is unchanged bit for bit (section 6). Turning the girdle on by default is the owner's decision (section 7).
- **New in the solver.** The multibody code gains driven joint coordinates (`biomech::drive`). A driven joint is a smooth function of the free coordinates and acts as a workless constraint. It is checked against energy conservation, the mass matrix against kinetic energy, and virtual work (`crates/biomech/tests/drive.rs`). The whole-arm task with the girdle moving closes its energy account to 2.1e-6 J out of 9.9 J.
- **Resting posture.** The measured angles cannot all be met on this atlas: applied as measured, the scapula would stand 39–46 mm off the ribs. The adopted posture is the one nearest the composite that keeps the scapula on the ribs. Every angle is within 1.3 SD of the people measured (section 1).
- **Supraspinatus.** With the girdle moving it runs from 0.47 to 1.47 of optimal length, inside 0.4–1.7. Every shoulder muscle passes on the same grid. With the girdle fixed it still fails at 0.38; that test is unchanged and still fails (section 5).
- **Not fixed.** Ackland's three wrong-sign moment arms are still three, and abduction strength falls to 0.21 of Holzbaur's men (0.41 fixed), because no muscle turns the scapula. Section 5 gives the evidence.

## 1. The resting posture (item 1)

### Evidence

Angles are ISB Y–X′–Z″ angles against the atlas's own ISB thorax frame. This frame is built by the builder's rule (IJ, PX, C7, T8) and leans 7.3° back from the world vertical. Protraction is the same as internal rotation. Tilt is negative when anterior.

| Angle | Sources (registry id; subjects; method) | Measured | Atlas | Composite (SD) | Adopted (z) | Why |
|---|---|---|---|---|---|---|
| Scapular protraction | `ludewig2009` (n 12: 7 M 5 F, 22–41 y, 1.74 m, 77.5 kg; bone pins, standing, Table I) | 41.1 (SE 2) | 15.5 | 39.1 (9.9) | **26.2** (−1.30) | As far as the scapula can turn while AI and TS stay on the ribs |
| | `kolz2021data` (n 20: 10 under 35 y and 10 over 45 y, 5 M 5 F each; biplane fluoroscopy; static arm-at-side trial; lab frame as thorax; r14m section 3.2) | 37.9 (SD 11.3) | | | | |
| Scapular upward rotation | `ludewig2009` | 5.4 (SE 1) | 17.1 | −1.9 (7.9) | **0.4** (+0.29) | The two studies disagree by 11.7°; the adopted value lies between them |
| | `kolz2021data` | −6.3 (SD 9.5) | | | | |
| Scapular posterior tilt | `ludewig2009` | −13.5 (SE 2) | −14.4 | −11.6 (7.2) | **−13.2** (−0.22) | The atlas already agrees |
| | `kolz2021data` | −10.4 (SD 7.4) | | | | |
| Clavicle retraction | `ludewig2009` (n 11) | 19.2 (SE 2) | 21.2 | 19.2 (6.6) | **11.6** (−1.15) | A more protracted clavicle carries the acromion forward, so the scapula can protract on the ribs |
| Clavicle elevation | `ludewig2009` (n 11) | 5.9 (SE 1) | 16.6 | 5.9 (3.3) | **5.7** (−0.06) | Measured value, met |

How the composite is formed:

- The mean is the two bone-level studies weighted by number of subjects.
- The SD is pooled within study (Ludewig's SE × √n).
- `kolz2021`'s own thorax-referenced Table 1 starts lower still (upward rotation −14° at 6°) and is not in the composite.

The rows are in `reference/measurements/i_shoulder_girdle_round1.csv`, which adds the Kolz static rows. Ludewig's rows were already in `h_shoulder_rhythm_measured.csv`.

### Why the angles alone are not enough

The atlas posture was computed by the builder's girdle module (`crates/arm_builder/src/girdle.rs`), which reproduces R18c section 1.2. In it, AI and TS lie 8.8 and 12.7 mm from ribs 1–9; AI is the inferior angle of the scapula and TS the root of its spine.

Rotating the scapula about the acromioclavicular centre to the composite's 39° of protraction moves its medial border backward. AI would then sit 38.7 mm and TS 46.3 mm off the ribs: a winged scapula. Re-posing the clavicle's elevation alone drives TS 10 mm into the rib cage.

Real shoulders meet the measured angles with the scapula lying on the chest wall. This atlas cannot, with its own clavicle and ribs. The likeliest cause is R18c's judgement that the atlas was imaged lying down, with the back flattened; DBCLS documentation is on the access list.

The adopted posture is therefore a fit:

- **Objective.** The sum of squared z-scores against the composite, plus 4 per mm² for any change in AI's and TS's distances from the ribs (chosen).
- **Method.** Nelder–Mead from the atlas posture, rounded to 0.1°.
- **Checks.** 92 of the 13,088 scapula vertices (0.7 %) lie inside the cage at rest, against none in the atlas pose. The fit holds only AI and TS to the ribs, so part of the scapula's front surface dips past a rib. How deep was not measured; it is the next check for a scapulothoracic surface (R18c stage 1, an ellipsoid). The least distance at the AC joint is 1.0 mm, against 1.1 mm in the atlas and 1.6 ± 0.9 mm measured (`yoshida2023`, abstract).
- **Consequence.** The head of the humerus moves 25.1 mm forward, 29.9 mm down and 3.2 mm laterally (39.2 mm in all). The arm hangs lower and further forward than the atlas draws it.

### Joint centres

- **Sternoclavicular** (136.5, 1314.7, 16.6) mm and **acromioclavicular** (64.9, 1346.1, 141.9) mm, world frame. Each is the centroid of the clavicle vertices within 4 mm of the manubrium, or of the scapula (R6's patch rule).
- The atlas SC joint interpenetrates (R6). Its measured 2.2 mm space is not made.

## 2. The rhythm (item 2, I21)

r14m section 3.3's composite gives degrees per degree of humerothoracic elevation:

| Coefficient | Composite | Range |
|---|---|---|
| Scapular upward rotation | 0.32 | 0.28–0.40 |
| Protraction | 0.02 | |
| Posterior tilt | 0.10 | |
| Clavicle retraction | 0.15 | |
| Clavicle elevation | 0.07 | |
| Clavicle posterior axial rotation | 0.25 | |

Each runs from the adopted rest at the atlas humerus's elevation, e₀ = 11.1°.

**How elevation enters.**

- Elevation is e = acos(cos f · cos a), from the flexion and abduction coordinates (R6). It is checked exact for these axes to 0.001°.
- Below 10° the rhythm follows e²/20°, so that it is smooth where the arm hangs (chosen). A rhythm linear in e has a kink at e = 0.
- Flexion below zero counts as f·exp(f/10°), so the girdle stays near rest in extension. This is R6's rule, made smooth.
- Elevation is measured from the world vertical, which is 7.3° from the atlas thorax's up axis.

**The skeleton.** The girdle is massless and every girdle joint is driven:

- the clavicle by three turns about the thorax's axes at the SC centre;
- the scapula by three slides that carry the AC centre with the clavicle, then three turns about it;
- the humerus by three slides that carry the head centre with the scapula.

The humerus keeps its orientation against the thorax, so the three shoulder coordinates still mean what they meant.

**Origins carried.** These origins move onto the girdle bones, by distance under 10 mm:

- biceps (both heads), the three deltoid parts, the four cuff muscles, teres major, coracobrachialis and the long head of triceps ride on the scapula or clavicle;
- the clavicular deltoid and clavicular pectoralis major ride on the clavicle.

**Tendon slack lengths.** Eighteen were set again with the girdle moving, so that each keeps its calibration: the length in its stated pose, or the middle of its range. The changes run from −17.4 mm (lower pectoralis) to +8.4 mm (long head of triceps). Supraspinatus is −7.4 mm. The cuff's sarcomere lengths with the arm at the side remain Ward's.

| Abduction | 0° | 30° | 60° | 90° | 120° | 150° |
|---|---|---|---|---|---|---|
| Scapular upward rotation | −1.5 | 6.5 | 16.1 | 25.7 | 35.3 | 44.9 |
| Protraction | 26.1 | 26.6 | 27.2 | 27.8 | 28.4 | 29.0 |
| Posterior tilt | −13.8 | −11.3 | −8.3 | −5.3 | −2.3 | 0.7 |
| Clavicle retraction | 10.7 | 14.4 | 18.9 | 23.4 | 27.9 | 32.4 |
| Clavicle elevation | 5.3 | 7.0 | 9.1 | 11.2 | 13.3 | 15.4 |

**Validation.**

- Glenohumeral elevation at 157° is 103.8°, against 102° (SD 8) measured (`kolz2021`).
- The head centre travels 23.5 mm at 90° of abduction and 45.0 mm at 150°. Kolz's lab-frame path is 48 ± 10 mm at 90°, but it includes trunk motion; Holzbaur's rhythm gives 39 mm. The composite halves Holzbaur's clavicle slopes, which is why the travel is lower here.

**Not covered** (R6 and R18c):

- one rhythm for every plane of elevation;
- no load dependence;
- individual error of 6–21° RMS (`xu2016`);
- the girdle's own muscles (trapezius, serratus anterior and the rest).

## 3. The subacromial arch (item 3)

### The acromion: no correction, on evidence

R18c's 6.0 mm acromiohumeral distance (AHD) was measured in the fixed atlas posture, whose scapula is upwardly rotated 17°. The distances below are the least bone-to-bone distance from the humerus to R18c's acromion underside, at abduction in the plane of the body.

| Abduction | Fixed girdle | Moving girdle | Measured |
|---|---|---|---|
| 0° | 5.6 | 6.4 | 9–10 mm (radiographs, arm at side; `petersson1984`, abstract, 175 shoulders) |
| 30° | 6.9 | **7.4** | 7.0 ± 1.6 mm (3-D MRI; `graichen1999`, abstract, 12 volunteers) |
| 60° | 6.2 | 6.6 | — |
| 90° | 3.8 | 5.1 | 2.6 ± 0.8 at 83° scaption (`giphart2012`, abstract, 8 men) |
| 120° | 5.3 | **6.1** | 3.9 ± 1.8 mm (`graichen1999`) |

**Decision: the acromion is not corrected.**

- At rest and in motion the 3-D distance agrees with the 3-D measurement: +0.25 SD at 30° and +1.2 SD at 120°.
- The radiographic 9–10 mm is a projected distance on an AP film. It is a different quantity from a 3-D minimum (R18c section 1.3).
- The model's space is, if anything, too large high up. That is because the model's humeral head does not rise in the socket: it is a ball joint, while in vivo the head rides 1–3 mm superiorly. It is not because the acromion is too short.
- The acromion index (0.56) and critical shoulder angle (28.3°) are shape measures independent of posture. They remain at the osteoarthritis end of the range. They are recorded, not corrected: no study ties an index to the 1-D model's paths.

Test: `subacromial_space_with_the_moving_girdle`.

### The arch surface

**The surface.**

- It is a finite cylinder fixed to the scapula, running from the back of the acromion's underside to the tip of the coracoid: 73.6 mm long, radius 4.5 mm (half the acromion's 9 mm thickness, `vonschroeder2001`, abstract).
- Its lower surface passes through the underside's point nearest the head, 4.2 mm from the head sphere.
- It is given to supraspinatus and infraspinatus as a wrap before their head sphere.

**What it does.**

- In single-plane flexion or abduction up to 150°, no point of supraspinatus, infraspinatus or the long head of biceps enters the acromion, coracoid or arch. That is asserted, sampling every 2 mm (`muscle_lines_under_the_coracoacromial_arch`).
- The surface engages in none of the tested postures. The re-posed and moving girdle keeps the lines clear, so the arch is a guard, not an active wrap.
- The depths seen before the region was narrowed (2–6 mm) lie at the glenoid neck and the root of the spine, 29 mm medial of the head centre. That is issue I22, not the arch.
- The middle deltoid's origin sits 2.3 mm inside the acromion: I22's attachments inside their bone.

## 4. Capsule lines and the girdle ligaments (item 4)

### The six lines

Six lines run from the glenoid's rim (the atlas glenoid is 32.7 × 26.0 mm, matching R18c) to the humerus over the 22.9 mm head sphere. Clock positions are from `dekker2020` (abstract) and `nourissat2024` (full). Every value is in `spec.toml` `[[girdle.capsule]]`.

| Line | Law | Constants | Placed by | Zero-load |
|---|---|---|---|---|
| SGHL | linear past a 3 % toe | 17.4 N/mm (`boardman1996`) | R18c's derived 31.6 mm at 40° ER adducted | 31.6 mm |
| CHL (from the coracoid base) | linear | 36.7 N/mm (`boardman1996`) | 29.9 mm at 40° ER adducted (`izumi2011`) | 29.9 mm |
| MGHL | Veronda–Westmann | AB-IGHL's 0.36 MPa, 4.6 (`rainis2012`); 16.4 × 1.8 mm | 75° arc (chosen); taut at 45° abduction, 60° ER (chosen) | 47.2 mm |
| AB-IGHL | Veronda–Westmann | 0.36 MPa, 4.6 (`rainis2012`, averaged curve); 14 × 1.8 mm (`nourissat2024`) | 47 mm at 81° ER, 90° abduction (`nourissat2024`; the arc search stopped at its 40° bound with 47.2 mm) | 39.7 mm (at 97° ER adducted) |
| PB-IGHL | Veronda–Westmann | pouch 0.16 MPa, 9.3 (`voycheck2010`); 16 × 1.0 mm (`nourissat2024`) | 54 mm at 64° IR, 90° abduction (`nourissat2024`) | 54.0 mm |
| Posterior capsule | Veronda–Westmann | 0.34 MPa, 8.5 (`voycheck2010`); 2.22 mm (`ciccone2000`) × 20 mm (chosen) | 75° arc; 90° flexion, 45° IR (chosen) | 37.1 mm |

**The law.**

- The Veronda–Westmann law is the uniaxial incompressible form of R18c's W, with tension = area × dW/dλ.
- Beyond 15 % strain, the range of the fits, it continues at its slope there instead of extrapolating the exponential. Without this cap an early version gave 10⁶ N·m.
- The capsule is a sheet, not bands (`moore2010`). These lines are R18c's 1-D stand-in for end-range restraint.

**Checks** (`the_capsule_restrains_only_the_ends_of_the_range`):

- **Silent at rest.** No line pulls, as in situ force is 0 in mid-range (`debski1999`, `sekiya2012`).
- **External rotation at 60° abduction.** The lines engage from 55–65° of ER and hold 0.68 N·m at 90°. That is **short of `moore2010`'s 3 N·m at 52° (one cadaver)**. Too lax.
  - The zero-load lengths come from taut angles (81° for AB) that lie beyond Moore's 52°. The two sources disagree about where the restraint starts.
  - The MGHL and posterior-capsule geometry is chosen.
- **Internal rotation at 90° abduction.** 0.09 N·m at 60°. The PB-IGHL becomes taut at 64° by construction, beyond the model's 58° IR range limit.

### AC, CC and SC ligaments

These use `koh2005`, the interim, abstract-level source the owner approved: elderly sample, 47–95 y.

| Ligament | E at 0.1 %/s | Failure load | Failure strain | Note |
|---|---|---|---|---|
| AC | 6.3 MPa | 464 N | 80 % | |
| CC | 3.4 MPa | 155 N | 79 % | |
| SC | 6.2 MPa | 334 N | 39 % | mostly bone failure |

Derived conoid and trapezoid stiffnesses (E·A/L with `costic2003`'s areas and lengths) are 21 and 36 N/mm. Costic measured 70 and 83 N/mm directly, so Koh's modulus is low.

They are recorded in `i_shoulder_girdle_round1.csv` and not wired into the model. With a kinematic rhythm the AC and SC joints are driven, so a ligament there would carry no load. They become inputs when the girdle is freed (R18c stage 2).

## 5. Tests

Over the shoulder's full ranges (`shoulder_fibre_lengths_with_the_moving_girdle`), the same 6 × 6 × 6 grid and bounds as the fixed-girdle test give:

| Muscle | Moving girdle | Fixed girdle |
|---|---|---|
| supraspinatus | **0.47–1.47** | 0.38–1.38 |
| subscapularis | 0.51–1.28 | |
| deltoid_spinal | 0.50–1.53 | |

Every other muscle is 0.58–1.53.

**Why supraspinatus failed, and why the fixed test still fails.**

- With a fixed blade, 144° of humeral abduction is 144° of glenohumeral abduction. That brings the greater tuberosity to the supraspinous fossa, and the fibres shorten to 0.38.
- With the rhythm, about a third of the elevation is the scapula's. The tuberosity stays further from the origin, and the 7.4 mm shorter tendon keeps the operating length at the side.
- `shoulder_fibre_lengths_over_the_ranges_of_motion` (fixed girdle) is unchanged and still fails at 0.38, with the cause recorded under I47.

**Other shoulder tests.**

| Test | Fixed | Moving | Measured |
|---|---|---|---|
| Ackland 2008, other sign | 3 (deltoid anterior flexion, upper infraspinatus abduction, subscapularis flexion) | 3 (subscapularis's moves from flexion to abduction at 94°) | — |
| Ackland 2008, > 20 mm off | 9 | 9 (subscapularis flexion out, teres major flexion in) | — |
| Holzbaur 2007, abduction / adduction strength at 60° | 0.41 / 1.29 | **0.21** / 1.22 | 1 / 1 |
| Whole arm, kilogram to a target pose (rigid) | 0.30°, 9.88 J | 0.31°, 9.90 J; 11.42 J lifted (arm and head raised by the girdle); account 2.1e-6 J | — |

**Why the girdle does not fix these.**

- The Ackland failures come from one line per broad muscle passing on the wrong side of the head centre. A rhythm does not move a line across the head.
- Abduction halves because the deltoid and supraspinatus now turn the humerus against the trunk only through the glenohumeral share (about two thirds). They also lift the girdle and the arm on it. Trapezius and serratus, which do that work in life, are absent. Holzbaur's measured moment includes them.

**New tests** in `crates/biomech_arm/tests/atlas_shoulder.rs`:

- `the_girdle_rests_on_the_ribs_near_the_measured_posture`
- `the_girdle_follows_the_composite_rhythm`
- `subacromial_space_with_the_moving_girdle`
- `muscle_lines_under_the_coracoacromial_arch`
- `the_capsule_restrains_only_the_ends_of_the_range`
- `shoulder_fibre_lengths_with_the_moving_girdle`
- `girdle_moment_arms_compared_with_ackland_2008`
- `girdle_shoulder_strength_compared_with_holzbaur_2007`
- `the_whole_arm_moves_a_held_kilogram_with_the_moving_girdle`

`crates/biomech/tests/drive.rs` adds four tests. No existing test was loosened. The Ackland and Holzbaur tests were refactored into shared functions with the same assertions.

## 6. Toggle, time and bit-exactness

**Toggle.** `Girdle::{Fixed, Rhythm}` is passed to `Arm::assemble_with` and `Arm::atlas_with`. `Arm::assemble` and `Arm::atlas` are `Fixed`.

**Bit-exactness with the girdle fixed.**

- `Fixed` ignores the definition's `girdle` entry.
- Every public method of `Multibody` calls its unchanged whole-coordinate form directly when there are no drives. No arithmetic changed.
- The fixed whole-arm runs reproduce their quoted numbers.
- `arm_builder --check` passes, and `elbow.json` and `tissue.json` are unchanged by the build.

**Time.** The rigid whole-arm task takes 22.0 s with the girdle against about the same for the fixed run in the same test binary. Each driven joint evaluates the rhythm's elevation once per call; no profiling was done.

**Scaling.** `ArmDefinition::scaled` scales the girdle's centres, arch, capsule lines and slack lengths.

## 7. For the owner

1. **Make `Girdle::Rhythm` the default?** It is the more accurate anatomy: supraspinatus passes, the girdle rests within 1.3 SD of measured, and the AHD agrees.
   - It halves abduction strength against Holzbaur's men until the scapular muscles exist.
   - It changes every shoulder number the chapters quote, and the tissue arm (whose scapula origins stay on the thorax).
   - **Recommendation:** on by default in the line-muscle arm once the book pass is scheduled. The tissue arm follows when its scapula is a body.
2. **The resting posture is a compromise** (protraction −1.3 SD, clavicle retraction −1.2 SD) forced by the atlas's flattened back. The alternative, the angles exactly as measured, leaves a winged scapula.
3. **The capsule is too lax in external rotation against Moore's one cadaver.** Should the zero-load lengths come from Moore's 3 N·m point rather than Nourissat's taut angles? The two sources disagree.
4. **PB-IGHL's second taut angle (87° abduction)** is not used, because the geometry cannot meet both. R18c's reading should be checked against the full text.

## Sources

Every value cites registry ids present in `reference/sources/`:

`ludewig2009`, `kolz2021`, `kolz2021data`, `xu2016`, `holzbaur2005`, `stanford-va-upper-limb-model`, `saul2015`, `wu-isb-upper-limb-2005`, `bodyparts3d-2009`, `boardman1996`, `menze2025`, `rainis2012`, `voycheck2010`, `nourissat2024`, `dekker2020`, `izumi2011`, `massimini2012`, `ciccone2000`, `moore2010`, `mccully2005`, `debski1999`, `sekiya2012`, `koh2005`, `costic2003`, `harris2000`, `graichen1999`, `petersson1984`, `giphart2012`, `vonschroeder2001`, `nyffeler2006`, `moor2013`, `yoshida2023`, `amadi2008`, `mcmahon1999`, `ward2006cuff`, `ackland2008`, `holzbaur2007mom`.

`robertlachaine2013` is cited through r14m's composite. It is a proposed id, not yet in the registry.

No new sources were added.
