# Own-mesh stage 10: Ackland's comparisons one by one; pectoralis major's measured trunk origins as fans, on by default

Written on 2026-12-02 by the own-mesh lane, on branch `worktree-agent-abd8039ade2e6e029`, fast-forwarded to `feature/accurate-arm-baseline` at `b80b6b0c` (own-mesh stage 9 merged).

**Build and timing.**
- Own `target/`, `measure` profile only; `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads; the workspace without `biomech/parallel`, as own-mesh stages 8 and 9 ran it, so the counts compare with theirs.
- One build, test or run at a time (shared-machine rules of 2026-12-01). Power 45 W under contention, so no wall times are compared.
- No helper, no sub-agent, no nested worktree.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here on measured values.
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter, lab or window pins; not compared with any measurement.

**Words.**
- **The deposit**: the Delft shoulder deposit `veeger2024-4tu` (CC0). Its VU study digitised each muscle as "proportional elements", lines whose ends the dissectors spread over the attachment, in a frame with its origin in the jugular notch (IJ), "the Y-axis directed cranially, the Z-axis in the sagittal plane towards the back and the X-axis along the frontal plane towards the right shoulder", set in the intact, upright specimen (`VUstudy_intro.htm`).
- **Fan**: a muscle part drawn as several lines from several origins to its one insertion, sharing its force equally.
- **Fixed / moving girdle**: the model with the shoulder blade and collar bone fixed to the trunk, and moved by the model's rhythm.
- **GH angle**: the glenohumeral angle, the humerus against the shoulder blade.
- **Fault pass**: a measured check that passes only because of a modelling fault; it does not count (owner, 2026-11-29).

## Summary

1. **Ackland re-read in full** (PMC2644775, as text, no automated summary). Two things the repository did not record:
   - **The angles and the levers are glenohumeral.** Moment arms are "the gradient of the plot of tendon excursion vs. joint angle", the angles "glenohumeral joint angles" from pins in the humerus and the scapula, and the scapulohumeral parts' pulleys were "fixed to the rotary frame" with the scapula, so their lines "remained fixed relative to the scapula during rotation". For those twelve parts the rig's rhythm changes nothing: the like-for-like model is the humerus turned against a still scapula, which is the **fixed** girdle. The aggregate moving-girdle test (`girdle_moment_arms_compared_with_ackland_2008`) reads the lever about the shoulder coordinate, which with the girdle moving measures the humerus against the trunk, at a humerus-to-trunk angle equal to Ackland's GH angle: **not like for like** (own-mesh stage 9 called it the like-for-like one). Kept unchanged, as asked.
   - **Pectoralis major's and latissimus dorsi's lines were modelled, not the specimens'**: "Lines-of-action were determined using a computational model ... (Garner & Pandy, 2001)", through holes in Perspex plates, which the Discussion names a limitation ("based on the anatomy of the Visual Human Male ... not representative of specimen-specific anatomy").
2. **Ackland's spread.** "The standard deviation of each moment arm across the eight specimens was computed", but Table 1 prints means only and Figures 3–5 have no bars. The text prints six SDs (2.1–3.5 mm). The other 28 comparisons use the largest printed, 3.5 mm (constructed; never wider than a spread Ackland measured). The band is two SDs.
3. **Per-comparison tests** (`crates/biomech_arm/tests/ackland_parts.rs`, new): the 34 comparisons, one test each, on the fixed girdle. On this round's default **16 pass and 18 fail**, every verdict pinned in the test's doc comment with its trace (section 1.4). The two aggregate tests are unchanged and still fail.
4. **Pectoralis major's fans** (section 2): each part is now three, three and two lines from the deposit's element origins (6 right shoulders, 4 M 2 F, the sexes weighted equally) to its measured insertion. Measured input replacing an atlas guess, so **flipped** (`trunk_origins` on) after a run of every shoulder measured test and the labs on the variant `shoulder-trunk-origins`.
   - **Verdict changes, by name:** `ackland_parts::pectoralis_major_inferior_abduction` **FAIL → pass** (−44.0 → −38.2 mm against −33.6 ± 3.5; z −2.98 → −1.30). No measured test changed the other way. The aggregate tests still fail, with pectoralis major's middle abduction leaving the fixed girdle's 20 mm list (−54.0 → −51.1 mm) and its inferior abduction leaving the moving girdle's.
   - **The trace of own-mesh stage 9 corrected:** the one-point origin was not the main cause of the middle part's excess. With the measured fan it shrinks by 2.9 mm of 21; what is left lies between the measured insertion far down the shaft and a rig whose lines came from one man's model (judged). Data request 1.OM10.
   - **Model-own, re-pinned with comments:** fit-to-person's pulling-down ratios (1.17–1.35 → 1.13–1.30; the chapter's table), the held kilogram's stray with stretching tendons (0.23 → 0.24°). Two lab layout faults and one scaling fault the fans exposed were fixed (sections 2.5, 2.6).
5. **`arm_origins`: staged, not flipped.** Tissue round T23 had not merged when tasks 1 and 2 were done (section 3).
6. **OM6's blockers 2a, 4 and 6: not worked** (section 4).
7. **Workspace** (section 5): before 1,588 / 65 / 158; after **1,605 / 83 / 158**. Every difference is one of the 35 new tests (17 pass, 18 fail, each traced); none of the 1,588 + 65 tests of the base changed its verdict.
8. **Owner question:** none that is a genuine trade-off. One point for the lead: the aggregate moving-girdle Ackland test compares unlike conditions (finding 1); by the owner's rule it should be replaced by a like-for-like test, which the per-comparison tests now are. It was kept unchanged because this round's brief said so.

## 1. Ackland's comparisons, one by one

### 1.1 What the paper says (read in full, 2026-12-02)

| Point | Quotation | Where |
|---|---|---|
| Angles | "converted into glenohumeral joint angles"; the reference "the lowest achievable joint angle below 2.5° of glenohumeral abduction" | Experimental apparatus, protocol |
| Lever | "the gradient of the plot of tendon excursion vs. joint angle at each of the 2.5° intervals of joint angle" | Experimental protocol |
| Scapulohumeral lines | pulleys "fixed to the rotary frame" ... "This ensured the lines-of-action of these muscles remained fixed relative to the scapula during rotation of the rotary frame"; the deltoid's through eyelets at its origins, "the clavicle was pinned in the anatomical position" | Experimental apparatus |
| Trunk muscles' lines | "Lines-of-action were determined using a computational model as described elsewhere (Garner & Pandy, 2001)"; "Fifteen different holes were used to represent 15 lines-of-action of each individual muscle sub-region" | Experimental apparatus |
| Their limitation | "the lines-of-action of the pectoralis major and latissimus dorsi were based on the anatomy of the Visual Human Male ... and were not representative of specimen-specific anatomy" | Discussion |
| Spread | "The standard deviation of each moment arm across the eight specimens was computed and used as the measure of the dispersion of results" | Data analysis |
| Printed SDs | supraspinatus anterior and posterior in flexion "41.8 ± 2.6 mm and 43.5 ± 3.1 mm"; middle deltoid in flexion "12.2 ± 3.2 mm"; teres major "peak adduction and extensor moment arms of 46.1 ± 2.3 mm and 54.4 ± 3.5 mm"; superior pectoralis major in flexion "53.7 ± 2.1 mm" | Results, Discussion |
| Scaling | each moment arm multiplied "by the ratio of the average humeral head radius of all specimens to the humeral head radius of the given specimen" (the mean radius is not printed) | Experimental protocol |
| Planes | "the coronal plane was defined 30° posterior to the scapular plane, and the sagittal plane ... 60° anterior to the scapular plane"; "No internal/external rotation of the humerus was applied" | Experimental protocol |
| Specimens | eight, four male and four female, 81–98 y, fresh-frozen | Specimen preparation |

Table 1 prints means only; Figures 3–5 draw the mean curves without bars (looked at, not committed). The registry note for `ackland2008` records all of this.

### 1.2 The like-for-like reading

- **The twelve scapulohumeral parts** (deltoid ×3, supraspinatus ×2 on one model line, infraspinatus ×2, subscapularis ×3, teres minor, teres major): the model with its girdle fixed, the coordinate set to Ackland's GH angle, the lever about it. With the girdle fixed the coordinates turn the humerus against the scapula alone. The plane differs: the model abducts in the trunk's coronal plane, the atlas scapula is protracted 15.5°, Ackland's coronal plane lay 30° behind the scapular plane (judged near, about 15° apart).
- **Pectoralis major and latissimus dorsi**: read the same way, the trunk held at rest against the scapula (judged the nearest the model allows). A reading with the girdle moved by the model's rhythm until the humerus had turned Ackland's angle against the scapula, the lever taken about the glenohumeral joint with the girdle held (`Multibody::generalized_force_held`), was built and **rejected**: it does not reproduce the scapulohumeral parts, whose lever must not depend on the girdle (the middle deltoid at 95° of abduction reads 15.9 mm that way and 27.0 mm with the scapula still; supraspinatus at 120° 15.0 against 9.2), because the model's rhythm tilts and protracts the scapula where Ackland's rig only pivoted it. Probe log `local/om10/runs/debug-held-vs-fixed.log` (not committed).
- **Not done**: replacing the aggregate moving-girdle test. It stays unchanged; this report records that it is not like for like.

### 1.3 The band

- Two SDs either side of Ackland's mean (constructed; R54a's and own-mesh stage 9's convention for a measured check: a model inside it reads as one more specimen).
- The six printed SDs for their comparisons; 3.5 mm, the largest printed, for the other 28 (constructed). The six lie between 2.1 and 3.5 mm whatever the size of the lever (12.2 to 54.4 mm), so 3.5 mm is the widest spread Ackland reports, not a guess wider than it.
- No head-radius scaling of the model (the specimens' mean radius is not printed; the atlas's head is 22.9 mm, CT's mean 23.3 mm, `zhang2023-humerus`).
- Sex: four men and four women, so the mean weighs the sexes equally; per-specimen values by sex are a data request.

### 1.4 The 34 tests and their verdicts (default after this round)

`ackland_parts` (plus `ackland_comparisons_listed`, which prints all 34 and checks nothing). Values in mm; z against the SD used; * the largest printed SD.

| Test | Model | Ackland (SD) | z | Verdict | Trace |
|---|---|---|---|---|---|
| `deltoid_anterior_abduction` | 28.6 | 30.2 (3.5*) | −0.44 | pass | |
| `deltoid_anterior_flexion` | 22.1 | 40.0 (3.5*) | −5.12 | **fails** | right way, half the lever; Ackland flags its anterior deltoid ("the clavicle was pinned"); not traced further |
| `deltoid_middle_abduction` | 26.8 | 29.1 (3.5*) | −0.65 | pass | |
| `deltoid_middle_flexion` | 10.9 | 12.2 (3.2) | −0.41 | pass | |
| `deltoid_posterior_abduction` | −12.6 | −15.9 (3.5*) | +0.94 | pass | |
| `deltoid_posterior_flexion` | −38.6 | −33.0 (3.5*) | −1.61 | pass | |
| `supraspinatus_anterior_abduction` | 20.6 | 23.2 (3.5*) | −0.75 | pass | |
| `supraspinatus_anterior_flexion` | 9.8 | 41.8 (2.6) | −12.30 | **fails** | measured lever ~2 head radii; one line over the head's top |
| `supraspinatus_posterior_abduction` | 20.7 | 26.8 (3.5*) | −1.76 | pass | |
| `supraspinatus_posterior_flexion` | 9.8 | 43.5 (3.1) | −10.87 | **fails** | as the anterior half |
| `infraspinatus_superior_abduction` | 6.6 | 13.4 (3.5*) | −1.94 | pass (edge) | |
| `infraspinatus_superior_flexion` | 2.7 | 7.1 (3.5*) | −1.25 | pass | |
| `infraspinatus_inferior_abduction` | 8.5 | 10.9 (3.5*) | −0.70 | pass | |
| `infraspinatus_inferior_flexion` | +5.0 | −6.8 (3.5*) | +3.36 | **fails** | measured insertion behind the head's centre (as teres minor, OM8 1.1) |
| `subscapularis_superior_abduction` | +0.5 | −9.5 (3.5*) | +2.86 | **fails** | line near the centre in abduction on its measured ends; not traced further |
| `subscapularis_superior_flexion` | −5.6 | +35.3 (3.5*) | −11.69 | **fails** | measured lever > head radius; line below the centre (OM9 2.2) |
| `subscapularis_middle_abduction` | −11.2 | −12.7 (3.5*) | +0.43 | pass | |
| `subscapularis_middle_flexion` | −13.3 | +24.2 (3.5*) | −10.72 | **fails** | line on the head below its centre |
| `subscapularis_inferior_abduction` | −19.5 | −16.6 (3.5*) | −0.83 | pass | |
| `subscapularis_inferior_flexion` | −23.0 | +10.4 (3.5*) | −9.53 | **fails** | as the middle part |
| `teres_minor_abduction` | 3.6 | 5.1 (3.5*) | −0.42 | pass | |
| `teres_minor_flexion` | +7.8 | −18.7 (3.5*) | +7.58 | **fails** | measured insertion behind the centre (OM8 1.1) |
| `teres_major_abduction` | −38.6 | −46.1 (2.3) | +3.25 | **fails** | 7.5 mm short of a printed SD of 2.3; not traced |
| `teres_major_flexion` | −46.2 | −54.4 (3.5) | +2.35 | **fails** | 8.2 mm short; not traced |
| `pectoralis_major_superior_abduction` | 36.0 | 11.2 (3.5*) | +7.07 | **fails** | modelled lines in the rig (1.1); section 2 |
| `pectoralis_major_superior_flexion` | 19.9 | 53.7 (2.1) | −16.12 | **fails** | as above |
| `pectoralis_major_middle_abduction` | −51.1 | −32.9 (3.5*) | −5.20 | **fails** | section 2.4 |
| `pectoralis_major_middle_flexion` | 8.3 | 15.9 (3.5*) | −2.16 | **fails** | as above |
| `pectoralis_major_inferior_abduction` | −38.2 | −33.6 (3.5*) | −1.30 | **pass (since OM10)** | the measured lower costal origins |
| `pectoralis_major_inferior_flexion` | −48.1 | −9.3 (3.5*) | −11.09 | **fails** | stands off the still scapula; modelled lines in the rig |
| `latissimus_dorsi_middle_abduction` | −36.5 | −38.6 (3.5*) | +0.61 | pass | |
| `latissimus_dorsi_middle_flexion` | −39.1 | −7.8 (3.5*) | −8.95 | **fails** | one trunk point; modelled lines in the rig |
| `latissimus_dorsi_inferior_abduction` | −36.0 | −38.1 (3.5*) | +0.59 | pass | |
| `latissimus_dorsi_inferior_flexion` | −38.6 | −10.8 (3.5*) | −7.94 | **fails** | as the middle bundle |

- On the default before this round (the atlas's one-point pectoralis origins) the same tests read 15 pass, 19 fail: `pectoralis_major_inferior_abduction` failed (−44.0, z −2.98); the other pectoralis values were 32.3, 15.9, −54.0, 7.6 and −50.9 mm.
- No pass is known to be a fault pass. `infraspinatus_superior_abduction` sits at the band's edge (z −1.94).
- With 2 SD bands only 16 of 34 pass, where the aggregate's 20 mm line passed 23. A 20 mm line is 5.7 to 9.5 of Ackland's SDs; it is not a measured spread.

## 2. Pectoralis major's lines (task 2)

### 2.1 Data and rule (`tools/research/ownmesh10/pect_fan.py`, `out_pect_fan.json`)

- **Specimens:** the VU study's six right shoulders with element data, K1, K2, K6, K7 (men) and K4, K5 (women), 74–90 y, embalmed, palpator digitiser (SD 0.96 mm a coordinate). 15 pectoralis major elements each. The sexes weighted equally (the mean of the men's mean and the women's); the SD is between specimens. Klein Breteler's l1091r is **not** used: its file's thorax origin is not the jugular notch (its sternoclavicular joint lies 1.4 mm from the origin's sagittal plane), so its trunk points are not in the VU frame.
- **Parts by origin** (constructed): clavicular, origin above the notch (up > 5 mm) and right of the midline (the notch is the manubrium's top, so such an origin lies on the clavicle); abdominal (Ackland's "lower-costal fibers"), origin 30 mm or more to the right and 100 mm or more below the notch (lower costal cartilages, the sheath of the abdominal muscles); sternocostal, the rest. Elements per specimen: clavicular 5–8, sternocostal 3–7, abdominal 2–6.
- **Lines** (constructed): in each specimen a part's elements are ordered along their attachment (clavicular medial to lateral, sternocostal top down, abdominal medial to lateral) and cut into bands of consecutive elements, three for the clavicular and sternocostal parts and two for the abdominal (two specimens have two abdominal elements); each band's origin centroid is a line's origin. Equal shares of the part's force (the elements are spread in proportion over the attachment; judged).
- **Frames** (constructed): offsets as shares of the specimen's |IJ − AC| (the deposit's acromioclavicular landmark; men 186.2, women 168.9 mm; the atlas 159.3 mm).
  - *thorax* (sternocostal, abdominal): the deposit's right, up and back, laid on the atlas's world axes from its notch (the atlas stands upright, as the specimens did; judged).
  - *clavicle* (clavicular): along IJ → AC, up made square to it, back square to both. The specimens' shoulders sit higher than the atlas's (AC 0.24–0.52 of |IJ − AC| above the notch; the atlas 0.15), and in the thorax frame the clavicular origins land 6–18 mm from the atlas clavicle; along the clavicle's own line, 1.2–5.5 mm.

| Part, line | Frame | Shares of \|IJ − AC\| (sexes equal) | SD between specimens | Placed on the atlas (mm) | To the bone |
|---|---|---|---|---|---|
| clavicular 1 (medial) | clavicle | 0.206, 0.033, −0.049 | 0.063, 0.038, 0.065 | (131.8, 1331.8, 34.3) | 1.2 mm |
| clavicular 2 | clavicle | 0.356, 0.055, −0.066 | 0.100, 0.032, 0.073 | (125.5, 1335.9, 58.6) | 5.5 |
| clavicular 3 (lateral) | clavicle | 0.479, 0.051, −0.082 | 0.089, 0.032, 0.067 | (115.1, 1339.8, 74.8) | 2.0 |
| sternocostal 1 (top) | thorax | 0.028, −0.071, −0.045 | 0.065, 0.048, 0.044 | (149.5, 1319.3, 7.6) | 9.0 |
| sternocostal 2 | thorax | −0.008, −0.391, −0.176 | 0.060, 0.137, 0.070 | (172.1, 1261.7, 1.6) | 5.6 |
| sternocostal 3 (bottom) | thorax | 0.064, −0.667, −0.267 | 0.032, 0.107, 0.056 | (186.8, 1219.2, 12.3) | 6.4 |
| abdominal 1 (medial) | thorax | 0.327, −0.860, −0.276 | 0.072, 0.159, 0.068 | (196.4, 1187.3, 61.4) | 15.3 |
| abdominal 2 (lateral) | thorax | 0.454, −0.869, −0.243 | 0.108, 0.207, 0.083 | (185.6, 1184.8, 80.9) | 10.1 |

(World mm, x forward, y up, z right; IJ at (138.7, 1322.4, 2.8). "To the bone": how far the builder's nearest-point rule moved the laid point onto the clavicle or the front of the chest. The abdominal origins on the sheath lie off the bone; they are put on the lower cartilages, as every measured site is put on its bone.)

- The path's own line against the atlas's one origin per part (the build report): clavicular 10.7 mm away, sternocostal 18.9 mm, **abdominal 73.6 mm** (the atlas's at (206.0, 1116.3, 63.3), the lines about 70 mm higher).
- Tendon slack lengths (operating rule unchanged): clavicular 14.9 → 14.9 mm, sternocostal 88.6 → 92.8, abdominal 134.9 → 74.7 (the path shorter by the higher origin).

### 2.2 How the fan is built (`crates/arm_builder/src/muscles.rs`, `spec.rs`)

- `spec.toml` `fan = { stage = "trunk_origins", bone, frame, lines, ... }` on each part; `[shoulder_sites]` stage `trunk_origins` (`sites::STAGES`).
- The middle line (or the lateral one of two) is the path's own; the others are `parts` (`biomech::path::PathPart`, hand H2b's mechanism): each line from the insertion back to its origin, round the same shaft cylinder, its sense reversed and its winding window measured for that line over the shoulder's rotation; the path's own line taken back by all but its share (share −(1 − 1/n)). The path's length is then the mean of the lines', and each line pulls with 1/n of the tension.
- **Checked in the builder**: the fan's length equals the mean of its lines drawn alone to 10⁻⁹ m in seven poses over flexion, abduction and rotation (a build error otherwise). It passed for all three parts.
- The girdle carries a part's points as it carries a path's (`CarriedPointDefinition::part`): the clavicular part's three origins ride on the clavicle with the moving girdle; no sternocostal or abdominal point lies within the 10 mm reach.
- Register: `spec.toml:muscles[pectoralis_major_*].fan.lines` (`models/arm/register/arm.toml`).

### 2.3 Staged, then flipped

- Variant `shoulder-trunk-origins` (the four committed stages and `trunk_origins`). Run on it: `atlas_shoulder`, `shoulder_sites`, `ackland_parts`, `muscle_dynamics` (biomech_arm), and `arm_catchup`, `arm_part`, `arm` (biomech_labs) (`local/om10/runs/shoulder-variant.log`, `labs-variant.log`; not committed).
- **Measured verdicts against the default:** one gain (`ackland_parts::pectoralis_major_inferior_abduction`), no loss. Unchanged: both aggregate Ackland tests (failing), Gray's `shoulder_muscles_act_as_anatomy_says` (pass), the Holzbaur strength tests (pass), `girdle_shoulder_strength_compared_with_holzbaur_2007` (pass), the fibre-length bands (failing, as before), `shoulder_sites` (the origins test failing as before), the capsule tests.
- **Model-own:** `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold`, `fit_to_person_steps_read_as_the_chapter_says`, `the_whole_arm_moves_a_held_kilogram_with_stretching_tendons`; and three lab layout tests (`elbow_strength_labels_stay_apart_at_every_angle_of_the_chapter`, `whole_arm_stays_in_view_with_its_labels_apart_in_every_pose_of_the_chapter`, `whole_arm_view_follows_the_pose_and_moves_only_a_little_at_a_time_while_playing`).
- **Flipped**: `spec.toml` `[shoulder_sites] on = [..., "trunk_origins"]` (dated comment). `arm.json` and `build-report.md` rebuilt; the rebuilt `arm.json` has the same muscles and girdle as the variant's (the variant also writes the staged capsule membrane's block, off). `tissue.json` and the elbow's files unchanged.

### 2.4 What moved, and the traces

Strength (printed; fixed girdle unless said):

| Quantity | Before | After |
|---|---|---|
| Holzbaur's five men, abduction / adduction | 0.70 / 1.10 | 0.70 / 1.05 |
| moving girdle, about the coordinate | 0.73 / 1.13 | 0.73 / 1.06 |
| moving girdle, glenohumeral | 0.57 / 1.13 | 0.57 / 1.08 |
| pooled 30 / 22 men, fixed | 0.93 / 1.15 | 0.93 / 1.10 |
| pooled, moving, glenohumeral | 0.75 / 1.20 | 0.75 / 1.15 |
| Hughes's young men, six directions (moving) | 1.11 (0.62–1.57) | 1.10 (0.61–1.52) |

Ackland's aggregate lists:
- fixed girdle: wrong sign unchanged (4); the 20 mm list 12 → **11** (pectoralis major middle abduction leaves: −54.0 → −51.1 mm, 18.2 off).
- moving girdle: wrong sign unchanged (5); the 20 mm list loses pectoralis major inferior abduction (−54.4 mm before).

Traces:
- **Lower part (abdominal), abduction at 64°: gain.** Its measured origins lie about 70 mm higher than the atlas's point, so its lines run nearer the joint's centre.
- **Middle part (sternocostal), abduction at 41°: still 18 mm too large.** The fan moves it 2.9 mm (−54.0 → −51.1). Own-mesh stage 9 put the excess on the one-point origin of a fan (judged); with the fan measured, that judgement is withdrawn. What stays is the measured insertion 84.6 mm from the joint's centre (the deposit's; it passes its own check) and Ackland's modelled line. Neither can be separated from the other without the lines Ackland's rig used (Garner and Pandy 2001; data request 1.OM10) or pectoralis levers measured with the specimens' own fibres (1.OM10).
- **Upper part (clavicular), abduction at 120°: worse** (32.3 → 36.0 mm against 11.2). The clavicle origins spread along the clavicle (one line 22 mm nearer the midline than the atlas's point) and lie up to 12 mm higher; the lines then pass further above the joint at 120°. Flexion at 71° better (15.9 → 19.9 against 53.7 ± 2.1) but far short.
- **Flexion of the middle and lower parts and of latissimus**: lines from the trunk standing off a still scapula; Ackland's from one man's model. Not traced further.
- No wrap was added beyond the existing shaft cylinder at the insertion (judged from the anatomy: the fibres lie superficial to the ribs from origin to tendon). Whether any line enters the rib cage in a raised pose was not probed; the trunk is not a wrapping surface in the model (next round, with a probe).

### 2.5 Two lab faults the fans exposed (fixed)

- **The labs' outline** (`labs/arm/support.rs` `muscle_points`) took each path's own points only, so a fan's other lines were drawn outside the space the callouts keep clear of (`whole_arm_stays_in_view...`, `whole_arm_view_follows...`). It now takes the points of every part that is drawn (share > 0; the hand's tendon-network branches are such parts too).
- **The elbow-strength lab's small figure** reached the top of the view by up to 0.02 with the clavicle's higher origins. Its shoulder is placed 0.05 lower in the wide chart (0.45 → 0.40) and 0.03 lower in the narrow one (−0.12 → −0.15); model-own layout constants, commented.

### 2.6 A fault in scaling the fans exposed (fixed)

- `ArmDefinition::scaled` (`crates/biomech_arm/src/scaling.rs`) scaled a muscle's points and wraps but not its `parts`. With the fans on, the first whole-workspace run after the flip failed `scaling::lengths_scale_with_stature_fibres_keep_their_length_and_force_follows_body_mass` ("pectoralis_major_clavicular: path length"): a scaled arm's fan lines kept the atlas's size. The parts' points, wraps and offsets now scale with length; the test passes. The hand's tendon-network parts are added after scaling, so nothing else changed.
- The shoulder's strength tests and the labs were run again with the fix (`local/om10/runs/shoulder-after2.log`, `labs-after2.log`): every printed ratio and the re-pinned fit-to-person values are the same to the digits quoted.

## 3. `arm_origins` (task 3)

Tissue round T23 had not merged into `feature/accurate-arm-baseline` when tasks 1 and 2 were done (the branch tip was `b80b6b0c`, own-mesh stage 9). `arm_origins` stays staged; nothing of it was flipped, the curl was not re-recorded. OM8's re-pins for it (book pass "OM8") stand; they now sit on a default with the fans, so the strength-dependent ones (fit-to-person, the held kilogram) must be re-read at that flip, not copied.

## 4. OM6's blockers 2a, 4 and 6 (task 4)

Not worked this round (time). OM8's narrowing of 2a stands (the window has to be measured from the rim point the solved path finds); 4 and 6 as OM6 traced them.

## 5. Checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast -- --test-threads=4`, `-j 2`; logs in `local/om10/runs/`, not committed; compared by binary and test name with `tools/research/ownmesh8/counts.py`).

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| Before (`b80b6b0c`, the base) | 1,588 | 65 | 158 |
| After the flip (`e16673d5`, before the scaling fix) | 1,604 | 84 | 158 |
| **After** (`19524118`: the flip, re-pins, lab and scaling fixes; `feature/accurate-arm-baseline` at `60529a0a` merged, no content) | **1,605** | **83** | **158** |

**Every difference between before and after, by name:**
- New, pass (17): `ackland_parts::ackland_comparisons_listed` (prints, checks nothing) and the 16 comparisons marked pass in section 1.4.
- New, FAIL (18): the 18 comparisons marked fails in section 1.4, each an honest failure with its trace in its doc comment.
- No test of the base changed verdict. The first run after the flip had one more: `scaling::lengths_scale_with_stature_fibres_keep_their_length_and_force_follows_body_mass` (pass → FAIL), the fault of section 2.6, fixed; it passes in the final run.
- The re-pinned model-own tests (`fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold`, `fit_to_person_steps_read_as_the_chapter_says`, `the_whole_arm_moves_a_held_kilogram_with_stretching_tendons`) and the three lab layout tests pass, as before the round.

**The 83 failures after**, by name: the base's 65 (own-mesh stage 9's 65, by name: `local/om10/runs/fail-before.txt`; among them both aggregate Ackland tests, the two fibre-length bands, `shoulder_origins_against_the_delft_deposit_r54a`, the olecranon's reach, the capsule membranes' checks and the elbow, wrist and hand failures of earlier rounds) and the 18 new comparisons (`local/om10/runs/fail-after.txt`).

| Check | Result |
|---|---|
| `arm_builder --check`, `--volume --check` (after the flip and the merge) | pass; pass |
| Variants `shoulder-trunk-origins`, `shoulder-only-sites`, `shoulder-sites`, `shoulder-arm-origins`, `shoulder-capsule`, `mean-bones`, `mean-bones-shoulder`, `shaft-rims` build | pass (8 of 8; `mean-bones` now carries the fans) |
| `python3 -I tools/research/ownmesh4/collect_fits.py --check` | pass |
| `cargo clippy --profile measure --workspace --all-targets -- -D warnings` | clean (after one doc-comment fix of this round's) |
| rustfmt on the changed Rust files | clean in this round's hunks (the base's two in `muscles.rs` left as they were) |
| `python3 tools/book/sources.py check` | 2,658 sources ok (register entries for the fans added) |
| `./book/build.sh` | built (its usual warnings: an HTML tag in the sources page, the search index's size) |
| `node tools/labcheck/labcheck.mjs` | 113 laboratories, 0 failed |
| Proofs | not touched |

## 6. Data requests (`data-requests.md` 1.OM10; listed, never sent)

- `ackland2008`: every largest moment arm's SD, and the specimens' values by sex (authors).
- Garner and Pandy 2001: the lines of action of pectoralis major's and latissimus dorsi's parts that Ackland's rig used (closed; library).
- Pectoralis major levers measured with each part's own fibres, with sex.
- The deposit's thorax landmarks (PX, C7, T8) and raw origin points (depositors).
- The girdle's posture in embalmed cadavers digitised upright.

## Sources

No new registry entries. Used, as registered: `ackland2008` (re-read in full; registry note extended), `veeger2024-4tu`, `kleinbreteler1996` (not used for the trunk points, reason given), `holzbaur2007mom`, `hughes1999`, `zhang2023-humerus`.
