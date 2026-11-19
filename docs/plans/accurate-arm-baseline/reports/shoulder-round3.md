# Shoulder round 3: cuff parts, measured shares, the gliding surface (lane E)

Written 2026-11-19 on `worktree-agent-a372600f9e41c2e0c`, base `feature/accurate-arm-baseline` at 9b941036. It follows `shoulder-round2.md`, `shoulder-round1-girdle.md` and `r18c-shoulder-joints.md`. The owner approved the six items on 2026-11-19. No helper agents were used.

## Summary

| Item | Result |
|---|---|
| 1. Capsule sheet factor | **Kept and labelled as calibrated**, in the lines' provenance and the build report. The builder still sets it to hold 3 N·m at 54.7°. The steeper scapular tilt of item 4 moved it from 5.34 to **5.02**. Its replacement by a capsule membrane is on the roadmap. |
| 2. Infraspinatus and subscapularis in parts | **Built.** Infraspinatus is two lines and subscapularis three, Ackland's parts, cut from the atlas surfaces (`muscle_parts.rs`). The upper infraspinatus's wrong sign is fixed with either girdle: it now abducts at 28° with 8.6 mm (fixed) or 8.0 mm (moving), against 13.4 mm measured. The middle subscapularis is still wrong in flexion (fixed girdle) and in abduction at 94° (moving). The extra comparisons (34 now, 30 before) add new wrong signs: 2 in all with the fixed girdle (was 2) and 4 with the moving girdle (was 2). |
| 3. Measured volumes | **Built.** The eight shoulder rows of `holzbaur2007vol` take their measured shares, by tissue round 14's rule: pectoralis major ×0.570 (+4.0 SD), subscapularis ×3.551 (−5.9 SD), deltoid ×1.194 (−2.5 SD), supraspinatus ×1.487 (−2.2 SD). Against Holzbaur's men, adduction falls from **1.43 to 1.03** with the girdle moving, and from 1.27 to 0.93 with it fixed. Abduction rises from 0.54 to 0.84 (fixed: 0.44 to 0.48). |
| 4. Gliding surface | **Built.** An ellipsoid fitted to the outer surface of the atlas ribs, behind and beside the cage (`scapulothoracic.rs`). Serratus anterior wraps the ellipse that is its section at the muscle's level, through a new elliptic-cylinder obstacle in `biomech::wrap`. Its lines now pass **3.1, 5.5 and 1.2 mm** inside the ribs (were 7.3, 10.0 and 17.0). To keep the scapula on the surface, posterior tilt is **0.20 °/°**, the top of the measured range, in place of 0.10. AI then stays 1.6–17.8 mm off the surface over 0–150° (it rose to 38.9 mm before). |
| 5. Front deltoid at 40° of external rotation | **Check restored.** `hik2019` (secondary, of `kuechle2000` and `schwartz2013`) reports that its internal-rotation moment arm grows with external rotation, to peaks of 16 and 28 mm. The front deltoid now winds round the humerus's shaft. It rotates inward everywhere from 60° out to 45° in: 3.0 mm (fixed) or 2.5 mm (moving) at 40° out, 4.8 mm at the side. The trend with rotation is still the wrong way, and the values are smaller than measured. |
| 6. Default | **Not changed.** Section 6 lists what still blocks `Girdle::Rhythm`. In short: 4 wrong-sign cuff comparisons with the girdle moving; the lower serratus's fibres at 1.59 of optimal at rest, which releases 10.7 J of passive energy in the whole-arm task; the middle subscapularis at 0.37 of optimal at one corner of the grid; and the rest fit. Supraspinatus passes with the girdle moving (0.42–1.47) and still fails with it fixed (0.38). |

## 1. The capsule's sheet factor

- **Labelled.** The factor's provenance on each Veronda–Westmann line now says it is a calibration, not a measurement. It also records that it is kept by the owner's decision of 2026-11-19 until a capsule membrane replaces it. The build report's line says the same.
- **Value.** The builder sets the factor by bisection on every build. This round's posterior tilt (section 4) changes the scapula's pose at 60° of glenohumeral abduction, so the value is now **5.02** (5.34 before).
  - The fitted posture is shoulder abduction 94.1°, rotation −14.5°. Moore's strain-free reference is 94.1°, +30.2° (round 2: 96.9°, −12.5° and +30.3°).
  - `the_capsule_restrains_only_the_ends_of_the_range` holds 3.0 N·m there, and the capsule is silent at the reference. The test's postures are updated.
- **Plan.** The roadmap's shoulder step now names a capsule membrane, per R18c stage 3: a Veronda–Westmann sheet from the labrum to the humeral margin, `voycheck2010` coefficients, 1.0–2.8 mm thick. It would replace the lines' sheet factor.

## 2. Infraspinatus and subscapularis in parts

### The rule (`crates/arm_builder/src/muscle_parts.rs`)

Each part has `part = { index, of, source, note }` in `spec.toml`.

- **Direction across the muscle.** It is perpendicular to the whole muscle's line of pull (origin centre to insertion centre), in the plane of the origin area, pointing up. The plane's normal is the origin area's least-spread direction.
- **Bands.** The origin area and the insertion area (the tendon's far end, as before) are each sorted along that direction and cut into bands of equal area, highest first. Part *k* runs from origin band *k* to insertion band *k*.
  - This assumes the cuff's fibres keep their order from fossa to footprint (judgement).
  - Ackland's own boundaries between parts are not reproduced: his paper's sub-region definitions were not read.
- **Volume.** Each part takes 1/n of the surface's volume, because the bands have equal origin area. Origin area predicts the volume of the three large cuff muscles (`vanbeesel2025`: r = 0.95 on logarithms, nine hominoids, read in full).
- **Unchanged from the whole muscle.**
  - The fibres (`zhang2024` pooled), pennation and operating rule. Each part's sarcomere length at the side is Ward's measured value.
  - The shoulder sphere, which is set by the whole muscle's centreline.
- **Not used.** `vanbeesel2025`'s cuff meshes (one man of 81 years, on Zenodo) were not used; the atlas surfaces were split instead (owner's 2026-11-19 choice).

### Moment arms against `ackland2008`

The figures are the model's moment arm at the angle where Ackland's is largest, in mm, followed by the measured value.

| Part, motion | Fixed girdle | Moving girdle | Measured |
|---|---|---|---|
| infraspinatus superior, abduction at 28° | **8.6** (was −3.9) | **8.0** (was wrong) | 13.4 |
| infraspinatus inferior, abduction at 75° | 8.0 | **−3.3** | 10.9 |
| infraspinatus inferior, flexion at 23° | 0.3 | 3.9 | −6.8 |
| subscapularis superior, abduction at 94° | −11.0 | −1.8 | −9.5 |
| subscapularis superior, flexion at 2.5° | 5.1 | 7.7 | 35.3 |
| subscapularis middle, abduction at 94° | −5.3 | **5.2** | −12.7 |
| subscapularis middle, flexion at 2.5° | **−1.8** | 5.4 | 24.2 |
| subscapularis inferior, abduction at 90° | −3.5 | **2.1** | −16.6 |
| subscapularis inferior, flexion at 2.5° | **−11.6** | **−8.7** | 10.4 |

Bold marks a sign opposite to the measured one where the measured arm is 10 mm or more.

- **Fixed girdle.** 2 wrong signs of 34: the middle and lower subscapularis at the start of flexion. 10 are more than 20 mm off.
- **Moving girdle.** 4 wrong signs: the lower infraspinatus at 75°, the middle and lower subscapularis at 90–94°, and the lower subscapularis in flexion. 11 are more than 20 mm off; the middle deltoid in abduction at 86° (7.4 against 29.1 mm) is new, from the steeper tilt.
- **Why the parts still miss.** The tendon's footprint, the far end of the contact area, is narrow (15 mm). So the parts' lines converge onto the head, and their insertion bands differ by only a few millimetres.
  - Ackland's subscapularis arms in flexion (10 to 35 mm) are larger than the head's radius (22.9 mm) for the upper two. Lines lying on the head cannot reach them.
  - The next step would be insertion bands over the whole footprint, or `vanbeesel2025`'s attachment meshes.
- **Fibre lengths.**
  - Fixed girdle: every part is within 0.4–1.7 except supraspinatus, the known failure.
  - Moving girdle: the middle subscapularis reaches **0.37** at one corner of the grid, held in `shoulder_fibre_lengths_with_the_moving_girdle` as a named exception. The corner is 66° of extension with 180° of abduction and 62° of external rotation, a posture the glenohumeral joint cannot reach. The whole muscle's line stayed above 0.4.

## 3. Measured volumes and shares

### The rule

This is tissue round 14's rule, applied to a second set.

- **The set.** The eight rows of `holzbaur2007vol`'s Table 2 that cross only the shoulder and that the atlas draws: DELT, SUPRA, INFRA, TMIN, SUBSCAP, TMAJ, PEC and CORACO.
- **The factor.** Each row takes its measured share of the set's fraction sum (42.6 %). The set keeps the atlas man's total, 1065.6 cm³ *(our arithmetic)*.
- **Latissimus dorsi** is left out of the set. The atlas does not draw it, and it already takes its measured 262.3 cm³. Its share of the set plus latissimus is 0.198, against 0.187 measured.
- **What follows.** Fibre lengths are kept, so peak force follows volume (PCSA = V/L₀).
- **Where it is recorded.** The factors are in `spec.toml` (`size`) and the register. `size_shares.rs` recomputes them and fails on a difference above 5e-5. `atlas_forearm.rs` checks every peak force.

| Row | Atlas (cm³) | Atlas share | Measured share (SD) | z | Factor |
|---|---|---|---|---|---|
| DELT | 318.43 | 0.299 | 0.357 (0.023) | −2.5 | 1.1940 |
| SUPRA | 33.65 | 0.032 | 0.047 (0.007) | −2.2 | 1.4867 |
| INFRA | 106.28 | 0.100 | 0.113 (0.016) | −0.8 | 1.1297 |
| TMIN | 32.78 | 0.031 | 0.026 (0.007) | +0.7 | 0.8393 |
| SUBSCAP | 46.49 | 0.044 | 0.155 (0.019) | −5.9 | 3.5510 |
| TMAJ | 37.44 | 0.035 | 0.031 (0.007) | +0.7 | 0.8685 |
| PEC | 469.44 | 0.441 | 0.251 (0.047) | +4.0 | 0.5701 |
| CORACO | 21.05 | 0.020 | 0.021 (0.007) | −0.2 | 1.0693 |

- **The SD** is the fraction's SD over the set's sum (judgement).
- **The atlas subscapularis** encloses 46.5 cm³, against 164.5 cm³ (SD 63.9) in Holzbaur's adults and 109.2 cm³ in `vanbeesel2025`'s one man. It is the most out-of-share muscle of the arm.
- **Vidt 2012's men** were not used as a check: only their elbow rows are in the local data (R14n withdrew the others).
- **The girdle's own muscles** (trapezius, serratus, rhomboids, levator, pectoralis minor) keep their atlas volumes. No registered living-adult volumes were found. DAS3's architecture is one embalmed man (`kleinbreteler1999`, not read).

### Strength

| Comparison | Fixed girdle (round 2 → 3) | Moving girdle (round 2 → 3) |
|---|---|---|
| Holzbaur 2007, abduction at 60° | 0.44 → **0.48** | 0.54 → **0.84** |
| Holzbaur 2007, adduction at 60° | 1.27 → **0.93** | 1.43 → **1.03** |
| Hughes 1999, mean over 16 directions | — | 1.03 → **1.14** |
| Hughes, adduction at 30 / 60 / 90° | — | 1.91 / 1.48 / 1.14 → 1.30 / 1.08 / 0.90 |
| Hughes, abduction at 30 / 60 / 90° | — | 0.77 / 0.88 / 1.21 → 1.16 / 1.39 / 1.72 |
| Hughes, internal rotation at 15 / 90° | — | 0.66 / 0.56 → 0.89 / 0.51 |
| Hughes, external rotation at 15 / 90° | — | 1.40 / 0.94 → 1.59 / 1.14 |

- **Adduction**, the largest error of round 2, is within 0.1 of Holzbaur's men with either girdle. Its 30° value against Hughes falls from 1.91 to 1.30.
- **Abduction** now exceeds Hughes's men above 30° (up to 1.72 at 90°) and is 0.84 of Holzbaur's. Holzbaur's men were the strongest abductors of every sample read (round 2, section 1.2).
- **Internal rotation at 90°** stays weak (0.51), despite subscapularis ×3.55.
- **Specific tension.** Modelling round M-A's refit, which fits Holzbaur's 30 moments by least squares (`muscle_dynamics.rs`), moves from 0.981 to **1.197** times 50.8 N/cm², that is 60.8 N/cm² (SE 3.0). The RMS residual falls from 23.7 to 17.0 N·m.
  - The cause: pectoralis major no longer covers for the weak abductors, so the fit raises every muscle.
  - 50.8 is now 3.3 standard errors from the refit, and the test's within-one-SE assertion fails.
  - Refitting would move every muscle in the model, so it is left as the owner's decision. Measured whole-muscle specific tensions are lower still (register finding specific-tension-by-method).
- **Tests.** The tests' bands are re-held: fixed girdle 0.4–0.6 and 0.8–1.1; moving girdle 0.7–0.95 and 0.9–1.15; Hughes mean 1.0–1.25.

## 4. The scapulothoracic gliding surface

### The surface (`crates/arm_builder/src/scapulothoracic.rs`)

- **Shape.** An ellipsoid with axes along the thorax's, as `seth2016` fits one to each subject's ribs. The centre is held on the midline, because only the right ribs are drawn.
- **Outer points.** Ribs 1–9 (the girdle's list). In each 10 mm × 5° bin, the vertex furthest from the cage's long axis is kept.
- **Sector.** Only bearings 45–170° from forward are used: the lateral and posterolateral wall the scapula and serratus lie over (the serratus lines span 69–136°). This is chosen, because an ellipsoid cannot follow the flat front and the paravertebral gutter as well.
- **Fit.** Linear least squares on `A f² + B u² + C r² + D f + E u = 1` over 541 points. The RMS radial residual is 10.8 mm and the largest 46.3 mm (the ribs and the gaps between them).
- **Envelope.** The surface is then enlarged ×1.068 about its centre, so that 95 % of the points lie within it. This is chosen, so that a path on it stays outside the ribs.
- **Result.** Centre (102.7, 1148.0, 0.6) mm; semi-axes **110.2 forward, 234.1 up, 149.0 right** (mm). AI and TS lie 8.6 and 3.0 mm outside it in the atlas pose, against 8.8 and 12.7 mm from the rib mesh.
- **Stored** in `arm.json` (`girdle.scapulothoracic`), with AI and TS as the scapula's sliding points.

### Serratus anterior over it

- **New obstacle.** `biomech::wrap::Obstacle::EllipticCylinder`, also in `definition::Surface`. An elliptic cylinder is developable, so the shortest path is the two tangents in the cross-section plus the elliptic arc, with height linear in unrolled length.
  - Tangency survives the affine map to the unit circle, so the tangent points come from the circle rule.
  - The arc length is by 5-point Gauss–Legendre on pieces of 0.1 rad.
  - Two unit tests: it equals the circular cylinder when the radii are equal, and the length's rate of change with either end point is the unit pull vector, to 1e-6.
- **The section.** Each serratus part wraps the ellipsoid's horizontal section at its level, times 0.98 of the least of 1 and the two ends' elliptic radii. This is the rule of every other wrapping surface.
- **Origins moved onto the surface.** The centre of a band of digitations on several curved ribs lies inside the cage. Each origin is moved straight out to the surface at the same height (derived): by 3.6, 20.0 and 29.8 mm for the upper, middle and lower parts. This fixes most of the depth.

| Line | Deepest inside the ribs (round 2 → 3), mm | Path over the ranges, mm |
|---|---|---|
| serratus anterior superior | 7.3 → **3.1** | 54.8–94.0 → 55.9–92.3 |
| serratus anterior middle | 10.0 → **5.5** | 89.9–111.3 → 95.1–107.8 |
| serratus anterior inferior | 17.0 → **1.2** | 69.6–93.9 → **25.6–108.6** |

The trapezius ascending (7.8 mm) and rhomboid major (5.9 mm) are unchanged: they do not wrap the ribs yet.

### Keeping the scapula on it

The rhythm turns the scapula about the acromioclavicular joint. With the composite's posterior tilt of 0.10 °/°, AI rose off the surface from 4.9 mm at rest to **38.9 mm at 150°**, which is winging. TS moved from 6.4 to 14.7 mm.

An exploratory scan (not committed) varied protraction (−0.02 to 0.08) and tilt (0.10 to 0.20) within r14m's measured ranges. Protraction's range is −0.02 to 0.17 and tilt's 0.03 to 0.20. The table gives the RMS change of AI's and TS's distances from the surface over 0–150°, from their values at rest:

| Protraction \ tilt | 0.10 | 0.15 | 0.18 | 0.20 |
|---|---|---|---|---|
| 0.00 | 12.2 | 7.2 | 4.9 | 4.2 |
| 0.02 | 12.7 | 7.3 | 4.6 | **3.5** |
| 0.05 | 13.6 | 8.0 | 5.1 | 3.6 |

- **Adopted.** Protraction 0.02 (the composite's) and posterior tilt **0.20**, the top of the measured range. This is chosen, and recorded in `spec.toml` and the register.
- **Result.** AI now runs 1.6–17.8 mm off the surface and TS 6.4–8.0 mm, against 5.5 and 6.6 mm at rest. `the_scapula_slides_on_the_gliding_surface` holds both between 0 and 20 mm over 0–150°.
- **Not a constraint.** The scapula is not held on the surface: the rhythm is still kinematic and linear in elevation. Holding AI and TS on it exactly (Seth's constraint) would need the rhythm to solve two angles per pose. That is not built.
- **Consequences** (section 6):
  - The lower serratus now shortens from 108.6 to 25.6 mm, an excursion 3.4 times round 2's.
  - The middle deltoid's abduction leverage at 86° falls to 7.4 mm with the girdle moving.
  - The capsule factor moves to 5.02.

## 5. The front deltoid's internal rotation at 40° of external rotation

**Evidence.**

- **`hik2019`** (systematic review; the PMC page read through WebFetch, second-hand for the values; licence not stated). The front deltoid's "internal rotation moment arm increased with external rotation to a peak of 16 and 28 mm", citing `kuechle2000` and `schwartz2013`, with the arm at the side. The same review calls the front deltoid "both an elevator and an internal rotator". One sentence of the same paragraph calls it "an external rotation agonist"; the review does not resolve this.
- **`kuechle2000`** (abstract): 10 shoulders, four positions. The posterior deltoid is among the strongest external rotators; the front deltoid is not singled out.
- **`ackland2011`** (abstract): the deltoid acts "either as an internal rotator or an external rotator", depending on abduction and rotation.

**Conclusion.** The measurements say the front deltoid still turns the arm inward at 40° of external rotation, and more so than at the side. So the check is **restored** (`shoulder_muscles_act_as_anatomy_says` at −40°, 0° and 30°). A new test, `the_front_of_the_deltoid_turns_the_arm_inward_across_rotation`, prints the curve and holds it from 40° out to 45° in.

**The model change.** The front deltoid winds round the front of the humerus's shaft at its insertion (`wraps = [shaft, passes anterior]`) in place of the head's sphere.

- **Why not both surfaces.** Kept with the sphere as well, the path did not settle (`wrap_sequence`).
- **Effect on rotation.**

  | Rotation (+ inward) | −60 | −40 | −20 | 0 | +30 | +45 |
  |---|---|---|---|---|---|---|
  | Fixed girdle (mm) | 2.2 | 3.0 | 3.9 | 4.8 | 5.8 | 6.0 |
  | Moving girdle (mm) | 1.8 | 2.5 | 3.3 | 4.0 | 4.9 | 5.2 |

- **Still wrong.** The model's leverage falls with external rotation, where the measured one rises, and it is 3 to 9 times smaller than the measured peaks.
- **Elevation is kept.** Flexion leverage at 120° is 21.2 mm (fixed) and 7.8 mm (moving), against 21.3 and 7.6 in round 2. Abduction is unchanged within 1 mm.

## 6. The default

`Girdle::Fixed` stays the default. What still blocks `Girdle::Rhythm`:

1. **Ackland signs with the girdle moving.** Four of 34 cuff comparisons have the wrong sign (section 2), against two with the girdle fixed. The parts' lines converge on the narrow tendon footprint.
2. **The lower serratus at rest.**
   - The steeper tilt that keeps the scapula on the gliding surface lengthens its excursion to 83 mm. Its fibres are bounded by the path's middle length (6.26 cm, against DAS3's 16.4 cm), so they run from 0.41 to 1.65 of optimal, at **1.59 at rest**.
   - In the whole-arm task with the girdle moving this releases 10.7 J of passive energy. Fibre work falls to 1.60 J (9.49 J in round 2), and latissimus and subscapularis work against the serratus's pull. The task still passes and closes its account to 1.5e-5 J.
   - The fix needs a measured operating length for the serratus, or a fibre length not bounded by the atlas path. Owner's decision.
3. **The middle subscapularis** reaches 0.37 of optimal at one corner of the grid (section 2).
4. **The specific tension.** With the shoulder's measured shares, the refit to Holzbaur's men is 1.197 × 50.8 (section 3). Whether to refit is the owner's decision, and it would move every strength above.
5. **The rest posture is still a fit** (clavicle retraction −1.44 SD), and the capsule's level rests on a calibration (owner-accepted).
6. **The tissue arm's scapula is not a body**, and flipping moves every shoulder number the chapters and labs quote.

What is better with the girdle moving:

- strength against Holzbaur (0.84 / 1.03) and Hughes (1.14 mean);
- supraspinatus (0.42–1.47);
- the deltoid's flexion and abduction leverage early in elevation.

Supraspinatus with the girdle fixed still fails at 0.38.

## 7. Tests and checks

**New tests:**

- `muscle_parts::tests::bands_of_equal_area_cover_the_area_once_highest_first`
- `scapulothoracic::tests::the_fit_recovers_an_ellipsoid_on_the_midline`
- `size_shares::tests::the_shoulder_muscles_take_their_measured_shares`
- `wrap::tests::an_elliptic_cylinder_with_equal_radii_is_a_cylinder`
- `wrap::tests::the_path_round_an_elliptic_cylinder_leaves_along_its_tangents`
- `the_front_of_the_deltoid_turns_the_arm_inward_across_rotation`
- `the_scapula_slides_on_the_gliding_surface`

**Changed tests:**

- **Ackland lists, fixed girdle:** 2 wrong and 10 far (were 2 and 8 of 30). The upper infraspinatus left the wrong list; the middle and lower subscapularis are on it.
- **Ackland lists, moving girdle:** 4 wrong and 11 far.
- **Holzbaur and Hughes bands** (section 3).
- **Capsule postures** (section 1).
- **Moving-girdle fibre test:** names the middle subscapularis's exception.
- **Whole-arm quoted numbers** (fixed girdle, grasp and welded):

  | Run | Stray | Fibre work | Energy gained | Tendons | Activations: infraspinatus superior / middle deltoid / front deltoid |
  |---|---|---|---|---|---|
  | Grasp, rigid tendons | 0.40° (0.37) | 9.90 J (10.10) | 9.03 J | — | 0.54 / 0.54 / 0.69 |
  | Grasp, stretching tendons | 0.32° (0.26) | 10.51 J (10.72) | 9.65 J | 0.50 J | 0.52 / 0.54 / 0.69 |
  | Welded, rigid tendons | 0.34° (0.35) | 9.96 J (10.16) | 9.09 J | — | 0.54 / 0.54 / 0.69 |
  | Welded, stretching tendons | 0.46° (0.36) | 10.60 J (10.80) | 9.73 J | 0.53 J | 0.52 / 0.54 / 0.70 |

  Earlier values are in brackets. The front deltoid now works harder than the middle deltoid.
- **Renamed muscles.** `infraspinatus` and `subscapularis` are now parts in every test, lab test and register entry. The arm has 48 paths (45 before).

**Bit-exactness:**

- The elliptic cylinder is a new variant; every existing obstacle's code path is unchanged.
- With the girdle fixed, the arm changes deliberately (items 2, 3 and 5).
- `tissue.json` is byte for byte the base's.

**Checks after merging the base at 8b5a3289:**

- **Workspace (measure profile):** 1,250 passed, 12 failed.
  - Three known model disagreements: wrist strength, supraspinatus with the fixed girdle, the evoked twitch.
  - The specific-tension refit (section 3).
  - Five chapter-number tests (book pass).
  - The grasp lab's source text, not this round's.
  - The two desktop headless renders of the shoulder-girdle lab (corner pixel and labels). The browser labcheck renders that lab correctly. The cause was not established.
- **Other checks:** clippy clean; `arm_builder --check` OK; `sources.py check` ok; `./book/build.sh` built; labcheck 109, 0 failed.

## Sources

**Registry ids used:** `ackland2008`, `ackland2011`, `hik2019`, `holzbaur2007vol`, `holzbaur2007mom`, `hughes1999` (registered in the book pass), `vanbeesel2025`, `seth2016`, `moore2010`, `drury2011`, `zhang2024`, `ward2006cuff`, `chadwick2014`, `kleinbreteler1999`, `webb2018`.

**New sources** (not in the registry):

| Proposed id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| `kuechle2000` | Kuechle DK, Newman SR, Itoi E, Niebur GL, Morrey BF, An KN (2000). The relevance of the moment arm of shoulder muscles with respect to axial rotation of the glenohumeral joint in four positions. Clin Biomech 15:322–329 | 10.1016/s0268-0033(99)00081-9 | closed | abstract |
| `schwartz2013` | Schwartz DG, Kang SH, Lynch TS et al. (2013). The anterior deltoid's importance in reverse shoulder arthroplasty: a cadaveric biomechanical study. J Shoulder Elbow Surg 22:357–364 | 10.1016/j.jse.2012.02.002 | closed | abstract (no rotation values) |
| `toledo2008` | Mahnic de Toledo J et al. (2008). Torque and force production during shoulder external rotation. J Appl Biomech 24:51–57 | — | not stated | full (it uses kuechle2000's moment arms; no value taken) |

**Registry update proposed:** `hik2019` is read "not read" in the registry. This round read its PMC page through WebFetch for the deltoid's rotation paragraph and Table 2 (the front deltoid's mean largest rotation arm, −22.2 mm, SE 6.2, internal). Its read depth should become "partial (second-hand values)".
