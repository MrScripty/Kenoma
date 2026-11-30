# Hand round H2k: the thumb ray's seat on the trapezium

Lane H, round H2k, 2026-11-29. Base: `feature/accurate-arm-baseline` at `57e7afb4` (carpus round 7 and LS1 merged), fast-forwarded; the base merged again before the final run (`5fac3985`: labs lane L1). Inputs: `carpus-round7.md` (section 4), `hand-h2j.md` and `hand-h2i.md`, read in full. No helper was used.

**Labels.** *Measured*: a source's number, or printed by this round's runs (`cargo test --profile measure`, the scripts named). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it. **Timing:** the CPU limit was 45 W throughout; no solver cost or wall time is compared.

**Terms.** The thumb's **ray** is its first metacarpal (MC1) and its two phalanges. The **trapeziometacarpal (TM) joint**, the thumb's CMC, is MC1's saddle on the trapezium. The **TM space** is the signed closest-surface gap between the two bones (carpus round 1's rule: negative by the deepest vertex of one inside the other). **RCS**: the radius coordinate system (distal, ulnar, palmar). **c**: the point on MC1's long axis where H2h's transform takes Smutz's levers to act (judged in H2h).

## Summary

| Task | Outcome |
|---|---|
| 1. The seat | **Built.** The thumb ray is carried by the trapezium, not the capitate: its placement is the trapezium's carpal seat composed with a placement relative to it (`models/atlas/bodyparts3d/carpus_seating_h2k.json`, `adopted.thumb_ray`, written by `tools/research/h2k/thumb_seat.py`). The relative placement is carpus round 7's derived fit to the Brown carpal database (60 wrists, 15 F and 15 M, the sexes weighted equally): 7.44 mm from where the capitate carried it (RCS −1.19 distal, −5.86 ulnar, −4.43 palmar), MC1's attitude kept (judged). **TM space −2.54 → +0.54 mm** (Brown 0.57, SD 0.25); the base's place within 0.6 SD on each axis. The old seat is the variant `thumb-on-capitate`. |
| 1. The tendons | The surfaces of the four long thumb muscles take the ray's extra move by a judged share along MC1's long axis: from the radial styloid's tip to MC1's base, and for FPL from the flexor retinaculum's distal edge to MC1's head. A first band that moved FPL inside the carpal tunnel shrank its wrist lever 8.0 → 6.6 mm and failed `moment_arms_compared_with_the_published_models`; it was replaced before any number was adopted. |
| 2. What follows | H2i's CMC axes follow the trapezium and do not move (table matches). **Crisco's FE axis no longer runs through MC1's base** (6.75 mm inside it before; 0 now), as `crisco2015` and `hollister1992` place it. H2's MC1 frame turns with the line to MC2: the atlas posture's CMC rotation −3.8 → −9.7°. The `--own-line` levers were re-derived to a fixed point (3 rounds, then 2 after the FPL band); MC1's long axis now passes 9.6 mm from Crisco's FE axis (4.1 before), so **every muscle's flexion lever about it fell 4.3 to 5.5 mm**. |
| 2. Thumb tests | T-M1 passes (consistency, to 0.01 mm). The strength tests all still fail, most further from measurement: free pinches 0.54 / 0.51 / 0.72 → 0.63 / 1.17 / 0.77 kg (the palmar one only with the CMC yielding 2.4 of Cooney's SD); CMC flexion capacity in the tip pinch +3.98 → +2.12 N·m (asked 4.89: 1.24 → 2.3× short); T-P3 2 → 1 of 10 cells; T-P4 −1.41 → −1.78 SD; T-P5 −1.42 → −1.84 SD; `valerio2024` +2.7…+10.3 → +3.3…+11.6 SD. Under the owner's rule the earlier numbers rested on MC1's base inside its trapezium, so they were not passes; the seat is adopted and these are honest failures. |
| 2. CT spaces | The 17 carpal spaces and the DRUJ do not change (4 of 17; 0.02 mm). The new TM test passes. |
| 3. Paths | New test `hand_h2k.rs`: every muscle crossing the wrist (H1) is continuous over wrist flexion, deviation and forearm rotation, quarter-degree steps (passes). In H2 every thumb muscle is continuous over every thumb coordinate **except FPL at the MCP**: its path shortens 0.80 mm at once between 28.15° and 28.40° of MCP flexion (lever −0.3 → 1.5 mm). **The break is older than this round** (0.56 mm with `thumb-on-capitate`); it lies in FPL's MCP pulley with Franko's cam and was not fixed here. |
| 4. Model files | `arm_builder --check` and `--volume --check` pass (the volume does not change; `tissue.json` is unchanged). Five model quotes moved and were re-pinned with comments (section 7). Thumb and carpus chapters updated. |
| Default | **H1 stays the default hand.** In H1 the thumb is rigid with the palm, but its four long muscles cross the wrist, so the wrist's numbers moved by hundredths of a newton-metre (section 5). No test was loosened and no lever tuned. |

## 1. The seat

### 1.1 Why the trapezium carries the ray

- The first metacarpal articulates with the trapezium alone (the TM saddle). The capitate carries the second and third metacarpals (`rainbow2012`, the builder's reason for moving the hand with it), not the first.
- Until this round the builder moved every non-carpal hand bone with the capitate's translation (`hand_seat.rs`). Joint round 15's seat had turned the trapezium 23.2° and moved it 7.0 mm, so MC1, left with the capitate, ended 2.54 mm inside it (carpus round 7, section 4.2).

### 1.2 The placement (derived; `tools/research/h2k/thumb_seat.py`)

- **Input:** carpus round 7's fit (`tools/research/cr7/out_carpal_relations.json`, `thumb_ray_fit`): the translation of the ray in the RCS that brings MC1's base relation to the trapezium and the TM space nearest the Brown equal-sex means, each in its SD. MC1's attitude is kept (judged: the attitude is the thumb's posture, which the CMC's coordinates set; the Brown wrists' MC1 axis lies 29.6° from the model's).
- **Composition:** the ray's placement is x ↦ R_tz (R_rel x + t_rel) + t_tz, with R_rel, t_rel chosen so that it equals the capitate's translation plus the fit today. The file records both the relative placement and what it composes to; the builder refuses a file in which they disagree (a re-seated trapezium without a rewritten file).
- **Script:** reads only committed inputs (the cr7 seat, the cr7 fit, the atlas OBJs, `landmarks.json`), recomputes every relation with carpus round 7's `meshes.gap` and `base_of`, and `--check` matches.

| Relation (atlas-scaled, RCS mm) | Brown, equal-sex mean (SD) | MC1 with the capitate (before) | Carried as the atlas draws it on the trapezium | **Seated (H2k)** |
|---|---|---|---|---|
| TM space | 0.572 (0.253) | −2.537 (−12.3 SD) | −1.071 (−6.5 SD) | **0.545 (−0.11 SD)** |
| Base from the trapezium's centroid, distal | 2.05 (1.47) | 3.83 (+1.21) | 5.49 (+2.33) | **2.65 (+0.40)** |
| ulnar | −5.95 (1.49) | −0.50 (+3.66) | −2.11 (+2.58) | **−6.36 (−0.28)** |
| palmar | −2.87 (2.15) | +0.27 (+1.46) | −0.37 (+1.16) | **−4.16 (−0.60)** |

The middle column is the "carry the atlas's relation on the trapezium's seat" alternative: it would turn the ray 23.2° with the trapezium and still leave the base 1.07 mm inside it (the atlas's own overlap). The measured fit is adopted.

### 1.3 The builder (`crates/arm_builder/src/hand_seat.rs`, `carpus.rs`)

- `HandSeat` reads `adopted.thumb_ray` when present (`ThumbRay`): the ray's files leave the capitate-moved set, are placed by the composition, and appear in `placements()` (so arm.json's `carpus.seated` draws them there).
- Every consumer that reads atlas surfaces through the seat follows: H2's MC1 frame, the MCP and IP centres laid from MC1's base, H2g's thenar lines, H1's tendon attachments.
- A new provenance entry, `thumb_ray_seated`, records the move (7.44 mm) and the soft band.
- Without the block (`carpus_seating_cr7.json`, `_jr15`, `_jr20`) the builder behaves exactly as before.

## 2. The tendons over the move (judged)

The surfaces of the muscles that end on the ray (APL on MC1, EPB on the proximal phalanx, EPL and FPL on the distal phalanx) are moved by the hand's share, as before, plus the ray's extra move times a second share. That share rises linearly with the vertex's drawn position along MC1's long axis:

- **APL, EPB, EPL:** from 0 at the level of the radial styloid's tip (12.56 mm proximal of the drawn base along MC1's axis; the first dorsal compartment holds APL and EPB to the radius there) to 1 at the base;
- **FPL:** from 0 at the flexor retinaculum's distal edge (3.40 mm beyond the base: the carpal tunnel holds FPL past the base, and FPL is not attached to MC1) to 1 at MC1's head (45.57 mm).

The volume correction of `seat_mesh` uses the larger of the two shares. **The first try** used the APL band for FPL too. It moved FPL's surface inside the carpal tunnel: its wrist cylinder (radius from the centreline) fell 8.0 → 6.6 mm, its mean wrist flexion lever 8.2 → 6.8 mm, and `moment_arms_compared_with_the_published_models` failed (FPL 0.49 of `gonzalez1997`'s model value). With FPL's own band the cylinder is 8.0 mm again and the lever 8.3 mm. The surfaces are a judgement (no source measures how the soft tissue follows a re-seated bone); the attachments are not: each insertion is the centre of its contact patch on the moved bone.

## 3. What follows from the seat

### 3.1 H2i's CMC axes

`thumb_cmc_on_atlas_trapezium.json` is in the trapezium's own coordinates and follows its seat, so it does not change (`h2i_cmc_axes.py --check`: matches). Where the axes now lie on the bones (`h2i_cmc_axes.py` on the final arm.json; the script now reads the seating file's `thumb_ray`):

| | `crisco2015` / `hollister1992` | Before (H2j) | **H2k** |
|---|---|---|---|
| FE inside the trapezium | yes | 13.75 mm | 13.75 mm |
| FE inside MC1's base (atlas posture) | no | 6.75 mm | **0 (1.62 mm outside)** |
| AA inside MC1 | yes | 9.25 mm | 8.75 mm |
| FE pierces X–Y, mean frame (mm) | −2.1 (1.6) / +3.1 (1.9) | unchanged | unchanged |

### 3.2 H2's MC1 frame and the CMC's zero

- The CMC's zero is the ISB neutral; flexion and abduction at the atlas posture are unchanged (12.8°, −12.3°), since MC1's attitude is kept.
- The axial rotation's reference changes, −3.8 → −9.7°: H2c lays MC1's volar direction from the line MC1 → MC2 (plus the CT's measured head turn), and moving MC1 7.4 mm turns that line.
- At the CMC's zero, FE moves MC1's head (5.94, 35.63, −16.80) mm per radian (hand's distal, palmar, radial; was 3.07, 30.85, −21.27) and AA (−13.28, 25.43, 3.98) (was −12.13, 22.09, 2.38). The axes' angle (54.0°), distance (9.7 mm) and conjunct rotations (0.358, 0.422) are unchanged.

### 3.3 The levers (`h2h_cmc_levers.py`, own line; re-derived, not tuned)

Iterated to a fixed point: 20 differences → 5 → 2 → 0 with the first band, then 2 → 0 with FPL's band. In the transform's own report, c now lies 9.6 mm from Crisco's FE axis and 4.9 mm from the AA axis (H2i: 4.1 and 5.8).

| Muscle | Smutz F / A | H2j (MC1 in the trapezium) | **H2k** | No offsets (H2k) |
|---|---|---|---|---|
| FPL | +14.30 / +0.20 | +7.42 / −8.46 | **+3.08 / −8.95** | +8.23 / −4.51 |
| EPL | −8.07 / −9.50 | −13.30 / −6.19 | **−18.85 / −8.53** | −12.00 / −4.82 |
| EPB | −13.00 / +3.20 | −3.96 / +5.63 | **−8.47 / +4.73** | −2.66 / +9.33 |
| APL | −7.17 / +10.50 | +1.97 / +8.53 | **−4.13 / +6.00** | +2.97 / +9.16 |
| AdP oblique | +32.00 / −18.80 | +2.14 / −30.76 | **−2.94 / −31.81** | +1.78 / −27.04 |
| AdP transverse | +32.00 / −18.80 | +3.24 / −28.78 | **−1.81 / −30.44** | +2.59 / −26.09 |
| OP | +12.90 / +4.80 | +13.18 / −3.13 | **+8.82 / −3.86** | +12.21 / +0.93 |
| APB | +3.93 / +16.50 | +17.67 / +11.53 | **+12.16 / +9.98** | +17.59 / +14.55 |
| FPB superficial | +13.50 / +10.50 | +19.19 / +5.06 | **+13.65 / +3.29** | +19.15 / +7.73 |
| FPB deep | +13.50 / +10.50 | +17.72 / +2.94 | **+12.27 / +1.66** | +17.97 / +6.33 |

mm, about the model's Crisco FE / AA axes at the CMC's zero. The axial levers (r_L) are unchanged (H2g's laid lines are in MC1's frame), and T-M1 projects every muscle back onto Smutz to 0.01 mm. The "no offsets" column is the transform without the (c − p) × F term: the fall is the offset term, which grows with c's distance from the FE axis.

**Reading.** c is a judgement (H2h: the point of MC1's long axis nearest the common perpendicular of Crisco's axes). With MC1 overlapping the trapezium it lay 4.1 mm from the FE axis; seated as measured, 9.6 mm, near the AA axis, which Crisco puts 9.2 (2.5) mm from the FE axis. Moving c 5 mm either way along the long axis still leaves every flexion lever below H2j's (the transform's own ±5 mm columns). So the thumb's CMC flexion now turns mainly on that judgement and on Smutz's adductor abduction lever (H2j section 4).

## 4. The tests, before and after (measured)

"Before" is the base at `57e7afb4`, run this round before any change; "after" is the final model. Measure profile.

| Test | Measured | Before | **After** | Verdict |
|---|---|---|---|---|
| **New:** MC1 on the trapezium (`joint_round20`, `the_first_metacarpal_sits_on_the_trapezium_as_in_the_brown_database`) | Brown, within 2 SD | TM −2.54 mm (−12.29 SD); base +1.21 / +3.66 / +1.46 SD | **0.54 mm (−0.11); +0.40 / −0.28 / −0.60 SD** | **passes** (fails on `thumb-on-capitate`) |
| T-M1, `moment_arms_by_excursion_lie_within_the_measured_spread` | Smutz within 2 SD | passes | passes | pass (consistency) |
| CMC axes apart; conjunct rotation; thenar pronation | | pass | pass, unchanged | pass |
| Tip pinch, CMC free | 5.80 (2.16) kg | 0.54 kg (−2.44 SD); CMC flexion −0.9° from posture | 0.63 kg (−2.40); −16.4° (−1.26 Cooney SD) | fail |
| Palmar pinch, CMC free | 7.50 (2.29) kg | 0.51 kg (−3.05) | 1.17 kg (−2.76), the CMC flexion −31.3° from the posture (−2.41 Cooney SD): not a pinch in the measured posture | fail |
| Key pinch, CMC free | 8.45 (2.35) kg | 0.72 kg (−3.29) | 0.77 kg (−3.27) | fail |
| Pinches, no restraint | | 0.53 / 0.42 / 0.00 kg | 0.48 / 1.01 / 0.75 kg | reported |
| CMC flexion the muscles give: tip / palmar / key (asked) | | +3.98 / +4.12 / +4.40 (+4.92 / +5.89 / +5.16) | **+2.12 / +2.09 / +2.19 (+4.89 / +6.49 / +5.31): 2.3 / 3.1 / 2.4× short** | printed |
| MCP abduction they give, tip (asked) | | +0.80 (+3.08) | +0.81 (+2.91) | printed |
| T-P3 cells within 1 SD (`valerocuevas2003`) | 10 | 2 (key distal −0.55, key medial −0.56) | **1** (opposition medial −0.55) | fail |
| T-P4, envelope area (`li2004block`) | 20,628 (7,747) N² | 9,728 (−1.41 SD) | **6,821 (−1.78 SD)**; flexion 57.1, abduction 63.3, extension 27.1, adduction 22.0 N | fail |
| T-P5, after the median block | 10,700 (4,474) N² | 4,337 (−1.42), 44.6 % kept | **2,451 (−1.84)**, 35.9 % kept (paper 51.9) | fail |
| `valerio2024` F / Ab / Ad / E | 0.10 / 0.20 / 0.12 / 0.24 rad | 0.391 / 0.440 / 0.637 / 0.463 (+9.70, +2.67, +10.34, +3.72 SD) | 0.427 / 0.501 / 0.702 / 0.501 (+10.89, +3.34, +11.63, +4.35 SD) | fail |
| `li2003thumbmotor` IP report, CMC free: F / E / Ab / Ad | 104.8 / 26.0 / 59.9 / 48.4 N | 15.3 / 18.2 / 29.8 / 11.3 | 5.6 / 15.2 / 36.0 / 11.0 | reported |
| T-F2 (the index) | | palmar 37.7, medial 2.2, dorsal 4.1 N | unchanged | fail |
| CT carpal spaces in the corrected windows (`joint_round20`) | 17 | 4 of 17 | 4 of 17 | fail |
| DRUJ space | 1.10–1.42 mm | 0.02 mm | 0.02 mm | fail |

**T-P3 by cell, after** (N, CMC free; SD distance): key dorsal 7.4 (−1.63), palmar 14.8 (−1.82), distal 24.8 (−1.44), medial 8.6 (−1.63), lateral 6.6 (−2.69); opposition dorsal 5.7 (−2.15), palmar 13.8 (−1.25), distal 17.7 (−1.12), medial 16.9 (−0.55), lateral 6.9 (−1.38). Before, the dorsal cells overshot (+1.96, +1.40); every cell now falls short.

**`valerio2024` moved away** because the load at MC1's head has a longer lever about the FE axis now that MC1 sits beyond the trapezium; the cadaver law is unchanged (H2i section 5).

**Why the strength tests moved away, by the owner's rule.** Every flexion lever about Crisco's FE axis fell 4.3 to 5.5 mm (section 3.3), because MC1's base was inside the trapezium and so c lay 5.5 mm nearer the axis than the measured anatomy puts it. The better numbers of H2i and H2j rested on that fault. The measurement removes it, a confirming run was made (this section), and the seat is adopted. The pinches, T-P3, T-P4, T-P5 and `valerio2024` are recorded as honest failures; none was loosened.

## 5. The wrist (H1, the default)

The four long thumb muscles cross the wrist in H1, with the thumb rigid on the palm. Their insertions moved with the ray; FPL's wrist lever is unchanged (8.3 mm), EPL's flexion −8.9 → −9.1 mm, EPB's −7.1 → −8.2 mm, and **APL** changed most:

| APL (`garland2018`, 10 wrists) | Measured | Before | After | Test |
|---|---|---|---|---|
| Flexion–extension, mean motion | 6.8 (1.9) mm | 7.4 (+0.3 SD) | **5.0 (−0.9 SD)** | `wrist_moment_arms_compared_with_measurements`: passes |
| Radial–ulnar deviation | −23.6 (2.5) mm | −22.2 (+0.6) | **−19.3 (+1.7)** | passes |

Every other wrist claim moved by a few hundredths:

| Claim | Before | After | Verdict |
|---|---|---|---|
| Bending at 40° (`delp1996`, 11.1 (3.66) N·m) | 17.06, +1.63 SD | 16.98, +1.60 SD | fails, as before |
| Greatest ulnar, palm down (9.5 (2.2)) | 7.94, −0.71 | 7.89, −0.73 | passes |
| Ulnar at neutral (9.1 (2.2)) | 6.66, −1.11 | 6.71, −1.09 | fails, as before |
| Greatest radial (11 (2), 1.5 SD) | 10.54, −0.23 | 10.48, −0.26 | passes |
| Table 1: full radial U / R; neutral U / R; full ulnar U / R | 3.98 / 10.54; 6.66 / 5.88; 7.94 / −1.85 | 4.04 / 10.48; 6.71 / 5.83; 7.89 / −1.80 | 2 of 6 inside, fails as before |
| Across studies, weighted SD: extension / flexion / ulnar / radial | −1.62 / +1.31 / +0.09 / −0.44 | −1.56 / +1.29 / +0.12 / −0.47 | fails, as before |
| Holzbaur's five men, flexion | 0.85 | 0.85 | fails, as before |

## 6. Path continuity (`crates/biomech_arm/tests/hand_h2k.rs`)

- **The rule** (H2j's regression test, generalised): each step of 0.25° may change the path by no more than twice the larger of its two moment arms times the step, plus 0.1 µm.
- **H1** (`the_wrist_and_thumb_muscles_paths_are_continuous_over_the_wrists_range`): the 18 muscles that cross the wrist, over wrist flexion at deviation −20°, 0°, +30°; wrist deviation at flexion −60°, 0°, +60°; forearm rotation at the neutral wrist. **Passes**; the largest step is 0.18 mm per 0.25° (extensor digiti minimi).
- **H2** (`the_thumb_muscles_paths_are_continuous_over_the_thumbs_ranges`): the 10 thumb muscles, over each of the 6 thumb coordinates at the reference posture and with the CMC flexed (+21°) or adducted (−22°), and over wrist flexion and deviation. **Fails on one muscle and one joint**:
  - FPL at the thumb MCP shortens 0.804 mm between 28.15° and 28.40° of MCP flexion, its lever dipping from 14 mm to −0.3 mm and back to 18 mm over 25–34°;
  - with `thumb-on-capitate` the same break is 0.559 mm at the same angle;
  - every other muscle passes everywhere (largest step 0.14 mm, adductor oblique).
- **The break is not this round's.** It sits in FPL's MCP spool, a held pulley with Franko's cam (`crates/biomech/src/path.rs`, `Cam`; `wrap.rs`, `around_cylinder`), not in the seat. It is past the posture any pinch takes (MCP 8.7–16.5°). Left failing and reported (section 8).

## 7. Model quotes re-pinned (the model's own values, with comments)

| Test | Before | After |
|---|---|---|
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_to_a_target_pose` | strays 0.41°, ends 0.09° | 0.40°, 0.07° |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_stretching_tendons` | 0.44°, 0.05°, gains 11.01 J, tendons 0.40 J | 0.43°, 0.02°, 11.00 J, 0.39 J |
| `atlas_shoulder::tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target` | ends 2.1°, strays 13.8° | 1.23°, 12.35° (windows ±0.5° about them) |
| `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` | 894 and 2,224 steps | 896 and 2,238 |
| `biomech_labs::arm_part::fit_to_person_…` (scaling chapter, men's wrist columns) | M1–M5 flexion 1.04, 1.04, 0.82, 1.08, 1.59; mean 1.11; M4 extension 0.96 | 1.02, 1.02, 0.81, 1.06, 1.57; 1.10; 0.97 |
| `biomech_labs::arm::wrist_strength_steps_read_as_the_chapter_says` (L1's lab, after the merge) | 17.06 N·m and 1.63 SD at 40°, 19.54 greatest, straightening 6.78 at −29°, 18.74 at −40°, Table 1 as in section 5 | 16.98, 1.60, 19.17, 6.83 at −24°, 18.36, Table 1 as in section 5 |

Chapters: `muscle/whole-arm-1d.md`, `joints/real-elbow.md`, `arm/scaling.md`, `arm/carpus.md` (Delp's tests, the bending curve, Table 1, the lab's steps, the thumb's base, leaves-out, summary) and `arm/thumb.md` (new section "The metacarpal on its trapezium", the check table, "Why the pinches still fail", "What is next", leaves-out, summary).

**Changed tests that are not quotes.** `carpus::the_joint_centres_lie_where_the_axes_were_measured` held every non-carpal hand bone to the capitate's translation; it now holds the three ray bones to one placement, 7.44 mm beyond the hand's, with no turn (structure, not measurement). `joint_round20.rs`'s seating helper was factored out for the new TM test.

## 8. For the owner and the lead

1. **The seat is adopted under the fault-pass rule** (section 4): every thumb strength test moved away from measurement because the passes it had came from MC1's base inside the trapezium. `thumb-on-capitate` restores the old seat with no other change.
2. **The CMC's flexion now turns on c, a judgement** (section 3.3): the point where H2h's transform lets Smutz's levers act lies 9.6 mm from Crisco's FE axis. No source places Smutz's intersecting centre on the bones; Smutz's full text (a data request since H2j) would say where his axes crossed.
3. **FPL's MCP spool breaks at 28.2°** (section 6), before and after this round. For the hand lane: the held spool with a cam (`path.rs`, `wrap.rs`). The new H2 continuity test fails until it is fixed.
4. **Variants without the thumb's seat.** `carpus-ct-bias` (`carpus_seating_jr20.json`) and `pisiform-atlas-seat` (`_jr15`) read seating files with no `thumb_ray`, so on them MC1 moves with the capitate again. Adding the block to them is a `thumb_seat.py` run each, if those variants are to be compared like for like.
5. **The other metacarpals.** The seat file records overlaps at the other CMC joints too (Hamate–Mc5 −0.96, Hamate–Mc4 −0.19 mm); not in this round's scope.
6. **Through the range** the CMC still has no bone contact: at 30° of extension and of adduction the seated base goes 1.39 and 2.17 mm into the trapezium (3.64 and 4.11 before); at the atlas posture, the zero and ±30° of flexion or +30° of abduction, none (`h2i_cmc_axes.py --contact`).

## 9. Checks

Measure profile only, 45 W.

**Focused runs, before and after** (`hand_h2`, `hand_h2_grip`, `grasp`, `joint_round20`, `atlas_forearm`, `carpus`, `carpus_round2`–`6`, and after also `hand_h2k`): the same tests fail before and after, all against measurement and all the base's, except the new H2 continuity test (section 6); the new TM test passes. `moment_arms_compared_with_the_published_models` failed with the first soft band and passes with the final one (section 2).

**First workspace run on the seat** (before the re-pins and the base merge): 1,489 passed, 38 failed, 126 ignored: the base's 32, the new H2 continuity test, and five model quotes (three whole-arm runs, the real elbow's steps, scaling's table), all re-pinned since (section 7).

**Final workspace run** (`cargo test --profile measure --workspace --no-fail-fast`, after merging `5fac3985` and re-pinning L1's lab): **1,499 passed, 33 failed, 126 ignored.**
- **The base's 32, unchanged in cause** (L1 counted the same 32 on the base): `atlas_arm` ×3 (Frey-Law; Pinter ×2); `atlas_forearm` ×7 (Delp ×3: bending at 40°, the deviation test, Table 1; the passive flexion moment, Holzbaur's men, across studies, the FCR/PL fibre ranges); `atlas_shoulder` ×1 (supraspinatus 0.38); `carpus_round4` (ECU's rotation trend); `carpus_round5` (FCU at 20°); `carpus_round6` ×2; `flexor_sharing` ×4 (LS1); `grasp` (the squeeze); `hand_h2` (T-F2); `hand_h2_grip` ×5 (the pinches, T-P3, T-P4, T-P5, `valerio2024`); `joint_round20` ×2 (carpal spaces 4 of 17, DRUJ); `nerves` ×2; `biomech_labs::arm_catchup` (the bent-wrist grip); `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental, as in every round since 5).
- **This round's, 1:** `hand_h2k::the_thumb_muscles_paths_are_continuous_over_the_thumbs_ranges`, FPL's MCP break, which is older than the round (section 6).
- **Passing new:** `joint_round20::the_first_metacarpal_sits_on_the_trapezium_as_in_the_brown_database`, `hand_h2k::the_wrist_and_thumb_muscles_paths_are_continuous_over_the_wrists_range`.

**Other checks:**
- `cargo clippy --profile measure -p arm_builder -p biomech_arm --all-targets -- -D warnings`: clean; rustfmt on the changed Rust files.
- `arm_builder --check`: passes. `arm_builder --volume --check`: passes (the volume does not read the thumb; `tissue.json` is unchanged).
- `KENOMA_VARIANTS=thumb-on-capitate arm_builder --variants`: builds; on it the TM test fails (−2.54 mm) and FPL's MCP break is 0.56 mm.
- Data: `thumb_seat.py --check` matches; `h2i_cmc_axes.py --check` matches; `h2h_cmc_levers.py --check` and `h2g_thenar_map.py --check`: 0 differences.
- `python3 tools/book/sources.py check`: 2,486 sources ok.
- `./book/build.sh`: built (the usual mdbook-katex version warning).
- `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.
- **Recordings:** `models/arm/recordings/elbow-curl.kenrun` was already out of date in FCU's line (carpus round 7); the four long thumb tendons now differ too (their slack lengths changed with their insertions). Not re-recorded.

## Sources

**Used, already registered:** `akhbari2019`, `moore2007` (the Brown carpal database, through carpus round 7's derived table), `crisco2015`, `halilaj2013`, `hollister1992`, `smutz1998`, `valerocuevas2003`, `mirakhorlo2016data`, `andreassen2026data`, `kalshoven2024`, `valerio2024`, `li2004block`, `li2003thumbmotor`, `cooney1981`, `massywestropp2023`, `franko2011`, `garland2018`, `gonzalez1997`, `delp1996`, `rainbow2012`, `wu-isb-upper-limb-2005`.

**New sources:** none.
