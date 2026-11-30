# Own-mesh stage 3: the mean humerus, ulna and radius in the arm, staged as the variant `mean-bones`

Written on 2026-11-30 by the own-mesh lane, on branch `worktree-agent-ae8954762420a7b41` (fast-forwarded to `feature/accurate-arm-baseline` at `9e3521ff`). CPU limit 45 W; other lanes ran beside it (load 6–13 on 24 threads), so the wall times are indicative. No helper was used. The owner's decisions of 2026-11-29 are applied: **the mean weights the sexes equally**, every donor's sex is kept, and **the bones are at the donors' own mean size**.

**Labels.** **Computed here** marks `crates/bone_shape/src/bin/atlas_map.rs`, `crates/arm_builder/src/mean_bones.rs` and `tools/research/ownmesh3/`; every number below is in `models/imaging/multis-invitro/shape/stage3/atlas_map.json`, `tools/research/ownmesh3/out_tables.txt`, `out_test_changes.txt` or `out_variant_failures.txt`. **Constructed** marks a rule chosen here; **(judgement)** a reading of the evidence.

## Summary

1. **The mean bones are built** with each donor weighted 1/(2 n_sex) (women 0.125, men 0.100), at the donors' size. Measured by stage 1's rules, seated as the atlas row is seated, they sit within 0.16 SD of the nine donors (sexes equal) on every length, the head and the epicondylar width, and within 1 SD on the elbow-end relations (section 2). The exceptions are three posture readings, set to the atlas's posture by design, and the ulnar styloid, which averaging blunts (stage 2).
2. **The atlas is mapped onto them.** Each atlas bone was remeshed and fitted to its mean bone, at 0.023–0.037 mm mean and 0.07–0.10 mm 95th percentile both ways. The builder carries everything through that map (section 3):
   - every atlas surface (so every attachment found by contact);
   - the landmarks and fitted radii;
   - via points and wrap surfaces, which are built from those;
   - the ligament footprints (LG1's MCL footprints included), the cartilage map and the seated elbow, rebuilt on the mean bones;
   - the nerves' stations and wraps, the deep veins' centrelines, and the DRUJ, olecranon and forearm-membrane files, carried by the map.
3. **The elbow is re-seated on the mean bones** by the committed rules. The ulna moves 0.95 mm and turns 1.06° to seat, against 2.48 mm and 6.19° for the atlas. The notch then lies 1.76 mm from the trochlea (cartilage and clearance 2.11 mm); on the atlas it lay 3.54 mm away.
   - The atlas ulna's corrections of joint rounds 13–16 (shortening, head seat, olecranon extension) are **off**: they corrected faults the mean bones do not have.
   - The radioulnar joints are carried, not re-fitted (section 4).
4. **Staged toggle:** `variants.toml` variant `mean-bones` (`bones = "models/imaging/multis-invitro/shape/stage3"`). The default stays on the atlas: `arm_builder --check` passes, and the committed outputs are byte for byte unchanged.
5. **Validation (section 5): the variant is not ready to adopt.** The workspace tests were run on the variant with its files in place of the committed ones (tissue excepted).
   - **Committed model:** 1,508 passed, 36 failed (the base's), 129 ignored.
   - **Variant:** 73 tests newly fail and 2 newly pass.
   - **22 of the 73 are measured checks the committed model passes:**
     - the biceps' elbow lever peak (Murray);
     - elbow extension strength (Holzbaur);
     - seven shoulder checks;
     - forearm-rotation and wrist moment arms;
     - fibre lengths;
     - valgus–varus laxity at 120°;
     - the relaxed elbow's rest (no rest found);
     - the flexion axis against the humeral shaft (93.2° against 86.1 ± 2.5°, Bottlang);
     - two nerve checks;
     - and others.
   - These are reported, not loosened. The rest are chapter and lab quotes, internal consistency checks written for the atlas, or tests this run cannot judge.
   - **Two measured checks newly pass:** Delp's wrist deviation strength, and Loren's ECU deviation lever as the forearm turns.
6. **The atlas differs from the donors by more than their SD in 10 of 23 quantities** (section 6). The largest:
   - olecranon −3.9 SD;
   - coronoid +3.8 SD;
   - flexion axis to forearm −2.7 SD;
   - olecranon–coronoid span −2.2 SD;
   - trochlear groove −1.5 SD.
   - **New here:** the atlas's carrying angle is 0.3° seated, against 11.6 ± 3.2° (men) and 16.7 ± 2.6° (women) (`vanroy2005`). The mean bones' is 13.4°, which moves the variant's wrist about 72 mm laterally.

## 1. Inputs, code and what is committed

**Inputs.**
- Stage 2's correspondence (`<bone>_donors.ply`: each donor's fitted template in its own ISB frame).
- Stage 1's frames and landmarks (`tools/research/ownmesh1/out/d<d>_measure.json`, with sex).
- The atlas bones `FJ3368`, `FJ3391` and `FJ3349`, with `landmarks.json`.
- The atlas's ISB frames *as drawn* (`tools/research/ownmesh3/atlas_frames.py`). Stage 1 measured the atlas seated by `elbow-seated.json`; the frames are moved back by each bone's seating motion. The ulnar styloid landmark comes back to `landmarks.json`'s exactly.

**New code.**
- **`bone_shape::procrustes`:**
  - `sex_balanced_weights` (each sex one half; a sex not reported is a group of its own);
  - `weighted_average`;
  - `generalized_weighted` (size-kept GPA with a weighted mean);
  - `local_similarity` (the similarity of the correspondence within a radius of a point).
  - Two new unit tests: the weights, and a weighted mean of known sizes that equals the unweighted analysis for equal weights.
- **`bone_shape` binary `atlas_map`:**
  - the balanced means;
  - the atlas-to-mean fits (stage 2's fit and settings, held to stage 1's landmarks);
  - the placements, the shoulder seat and the hand's motion;
  - the checks;
  - `--check` rebuilds all seven files byte for byte ("all 7 files identical", 15 s).
- **`arm_builder::mean_bones`, and the `Atlas` on it:**
  - `Atlas::with_bones` carries the landmarks and fitted radii;
  - `Atlas::mesh` returns the mean bones, or a surface carried by the blend (cached);
  - `Atlas::on_hand` and `hand_rotation` carry the carpal seat's points;
  - `[bone_geometry]` in the spec (unset by default);
  - the variant's extra files (`write_variant_files`).
- **Builder changes** made for the mean bones. Each is checked unchanged on the atlas by `--check`:
  - the line model's supinator crest is found square to the ulna (`elbow.rs`; on the mean's valgus forearm the humerus's lateral put the "crest" at its window's end);
  - the trochlea's lateral crest may be carried from the atlas when the profile has one crest (`lateral_crest_from_groove_mm`, used only by the variant);
  - the annular ring's rays start where they enter the radial head (a deeper fovea);
  - the build report writes "no path" in a pose where a path cannot be found, instead of stopping;
  - a path error names its pose.

**Committed** (`models/imaging/multis-invitro/shape/stage3/`, 2.2 MB, read by the builder's variant):
- `<bone>_mean.ply`: the balanced mean, mean ISB frame, mm.
- `<bone>_atlas_map.ply`: the remeshed atlas bone as drawn, and its place on the placed mean (`mx my mz`), builder world frame, mm.
- `atlas_map.json`: weights with each donor's sex, placements, posture angles, shoulder seat, hand motion, fit residuals, contacts.

The headers credit MULTIS (CC BY 4.0) and BodyParts3D (CC BY 4.0). No CT, MRI or X-ray image was read or written.

## 2. The mean bones with the sexes weighted equally

| Bone | Against stage 2's mean (by number): mean / max shift | Extent along Y: balanced / by number | Volume: balanced / by number |
|---|---|---|---|
| Humerus | 0.94 / 2.06 mm | 321.3 / 323.5 mm | 185.8 / 190.9 cm³ |
| Ulna | 0.51 / 1.02 mm | 264.1 / 265.7 mm | 57.3 / 58.7 cm³ |
| Radius | 0.47 / 0.89 mm | 247.3 / 248.9 mm | 49.8 / 51.2 cm³ |

The women's lower weight under n moves the mean towards them by about 2 mm in length. The atlas bones' volumes are 0.84 (humerus), 0.66 (ulna) and 0.79 (radius) of the mean's.

**Measured like for like** (`out_tables.txt`). Both rows are seated, the variant by its own `elbow-seated.json`, the atlas by the committed one; the donors are stage 1's voxel readings (n 9).

| Quantity | Donors, sexes equal (by number) | Atlas | Variant |
|---|---|---|---|
| Humerus H1 | 321.8 ± 33.7 (324.0) mm | 309.8 (−0.35 SD) | 321.7 (−0.00) |
| Head sphere radius | 24.57 ± 2.37 | 23.27 (−0.55) | 24.85 (+0.12) |
| TEW | 65.1 ± 7.0 | 63.2 (−0.26) | 64.3 (−0.11) |
| Trochlear groove radius | 9.85 ± 1.05 | 8.27 (**−1.50**) | 10.01 (+0.16) |
| Capitellum sphere | 11.41 ± 1.30 | 10.09 (**−1.01**) | 10.96 (−0.34) |
| Ulna M1 / radius M1 | 264.7 ± 26.1 / 247.3 ± 25.6 | 255.1 / 237.5 (−0.37, −0.38) | 264.7 / 247.0 (0.00, −0.01) |
| Ulna − radius | 17.44 ± 2.53 | 17.60 (+0.06) | 17.72 (+0.11) |
| Ulnar styloid beyond the dome (jr13, ulna's axis) | 2.43 ± 1.84 | 0.44 (**−1.09**) | 0.64 (−0.97) |
| Same, neck rule | 1.81 ± 1.57 | 0.59 (−0.78) | 0.00 (**−1.16**) |
| Ulnar variance (jr13) | −0.82 ± 2.95 | +2.76 (**+1.21**) | −1.03 (−0.07) |
| Radial styloid beyond the rim | 7.77 ± 1.80 | 7.71 (−0.03) | 7.74 (−0.02) |
| Olecranon beyond the head's top | 29.68 ± 1.74 | 22.86 (**−3.92**) | 30.30 (+0.36) |
| Coronoid beyond the head's top | −2.35 ± 0.89 | +1.07 (**+3.83**) | −3.21 (−0.96) |
| Coronoid beyond the rim plane (Doornberg rule) | −2.27 ± 1.17 | −0.08 (**+1.87**) | −2.65 (−0.33) |
| Olecranon–coronoid span | 27.33 ± 1.57 | 23.93 (**−2.17**) | 27.09 (−0.15) |
| Notch arc | 190.5 ± 7.7° | 187.7 (−0.37) | 184.7 (−0.76) |
| Flexion axis to forearm axis | 86.9 ± 2.6° | 80.0 (**−2.65**) | 89.8 (**+1.11**) |
| Rotation proxy | 63 ± 33° | 18 (**−1.35**) | 14 (**−1.48**) |

**Against the joint fit's targets** (`jr15/joint_fit.py`'s relations, read like for like):
- `difference` 17.72 against 17.2 ± 3.17 (+0.16 SD);
- `styloid` 0.64 against 2.55 ± 1.86 (−1.03);
- `olecranon_span` 27.09 against 27.46 ± 1.52 (−0.24);
- ulnar variance −1.03 against −1.12 ± 1.5 (+0.06);
- `radius_m1` and `ulna_m1` 247.0 and 264.7 against `hong2021` × the atlas's stature, 240.2 and 257.5 ± 13 (+0.52, +0.55);
- `head_coronoid` −2.65 against Doornberg's 0.57 ± 0.74 (**−4.35 SD**). MULTIS's donors read the same (R24b item 3); the atlas reads −0.08 (−0.88). This relation stays unresolved: the nine arms and the published references disagree (fitting-to-ct chapter).

So on the mean bones the olecranon extension `o` and the ulna's shortening `c` are not needed. Whether the head seat (`dr`, `dv`) is still needed is not known: the DRUJ space was not re-measured (section 4).

## 3. The map, and how everything is carried

**Atlas onto mean.** Each atlas bone, moved into its own ISB frame, is remeshed to 1.5 mm edges, placed by the similarity of stage 1's landmarks (start scales 1.030, 1.027, 1.038) and fitted to the mean form (`bone_shape::fit`, stage 2's schedule).

| Bone | Template | Both ways mean / p95 / max | Landmark error, largest | Folds | Factorisations |
|---|---|---|---|---|---|
| Humerus | 13,719 vertices, Euler 2 | 0.023 / 0.067 / 0.63 mm | 0.04 mm | 35 | 105 |
| Ulna | 5,818, Euler 2 | 0.037 / 0.100 / 1.29 mm | 1.12 mm (US, dome) | 11 | 105 |
| Radius | 5,839, Euler 2 | 0.031 / 0.090 / 0.24 mm | 0.09 mm | 0 | 96 |

The ulna's styloid and dome landmarks keep 1.1 mm of error: the mean's blunted styloid (stage 2) cannot take the atlas's tip and dome apart.

**Placement in the atlas arm** (constructed; `atlas_map.json`):
- **The humerus** by the atlas humerus's ISB frame (origin at the head's centre). Its head is then seated against the atlas glenoid as the atlas's head was: the centre moves out of the glenoid by the difference of the sphere radii (atlas 22.93 mm; mean 24.35 mm, scaled by the map), 2.01 mm. Bone to bone it stands 1.69 mm from the scapula, against the atlas's 0.58 mm. Without the move it would have stood 0.02 mm from it, and the biceps' origin would have lain inside the shoulder's wrapping sphere.
- **The ulna and radius** by each donor's own placement relative to its humerus, weighted and averaged (chordal mean of rotations, mean of translations), after two turns:
  - each donor's forearm is turned to the atlas's elbow flexion (15.56°), about its own axis through the trochlea's and capitellum's centres, carried to the donor by the map;
  - each radius is turned to the atlas's forearm rotation (−7.64°), about its own axis from the radial head's top centre to the ulnar dome's centre.
  - The donors lay at 7.9–24.0° of flexion and −21 to −115° of rotation, so averaging unturned placements would have shortened the radius's arc by several millimetres. The average's radius needed −0.02° more.
- **The hand** moves rigidly with the radius's distal 20 mm (734 template points; residual 1.55 mm rms, 3.18 max). The mean distal radius is not the atlas's shape scaled, so the carpal seat (joint rounds 15–20) does not fit it exactly.
- **Contacts as placed:**
  - ulna on humerus: 1 vertex 0.12 mm inside, least gap 0.10 mm elsewhere (atlas 0.26 mm);
  - radius to ulna 0.48 mm (atlas 1.65);
  - radius to humerus 1.11 mm (atlas 4.52).
  - The builder's seating then re-seats the elbow.

**Carrying everything else** (`mean_bones.rs`; constructed):
- **Surfaces:**
  - the thorax's bones (clavicle, scapula, sternum, ribs) stay;
  - the hand's 27 bones move rigidly with the hand;
  - every other surface moves point by point by a blend of the bones' moves. Each bone moves the point by the move of its nearest point (interpolated over the template triangle), weighted by 1/(d² + ε²)², with ε = 1 mm.
  - A point on a bone therefore moves with it, so every attachment found by contact with the atlas bone (`contact_reach_mm`) is found at the corresponding place on the mean bone.
- **Muscle volumes** (`mesh_as_drawn`, which set peak forces) are **not** carried: the muscles keep their measured strengths (`muscle_volumes`), and only their paths move. Peak forces are unchanged; tendon slack lengths change (biceps long 203.9 → 217.2 mm, FCU 222.3 → 236.8, pronator teres 66.1 → 75.4).
- **Landmarks:**
  - a surface landmark moves by the blend;
  - a sphere's centre (`*_centre`) moves by the local similarity of its bone's map within its radius + 3 mm, and the fitted radius scales with it: humeral head 22.93 → 24.35 mm.
- **Via points and wrap surfaces** come out of these by the existing rules, as do joint centres and axes, the borrowed models' frames and the bone levels.
- **The carpal seat's points** (radiocarpal centre, the seated bones' transforms, the thumb CMC's frame) move with the hand.
- **The real elbow** (`elbow.json`, `elbow-seated.json`, `ligaments.json`, `cartilage.json`) is rebuilt on the mean bones from the committed specifications. Two changes, both constructed:
  - the humerus fit's windows are scaled by the map's local size about the elbow's centre, 1.0337;
  - the trochlea's lateral crest, which the mean's profile does not show (averaging smooths the lateral ridge), is taken 6.40 mm lateral of the groove: the atlas's 6.19 mm, scaled.
  - So **LG1's MCL footprints** and every other ligament footprint, the cartilage map and the seat are found on the mean bones by their measured rules, not mapped point by point. The LUCL is 37.6 mm on the mean (35.0 mm on the atlas).
- **Nerves and veins:** the 78 nerve station and wrap points and 2,840 vein centreline points are carried by the blend. The radii and diameters stay as drawn.
- **`elbow-druj.json`, `elbow-olecranon.json`, `elbow-forearm-paths.json`:** each point is moved from the atlas's seat, through the map, onto the variant's seat (the interosseous membrane's and restraints' attachments, the notch and fossa points, the ulnar head). The fitted sizes (the ulnar head's profile, the olecranon tip's sphere) stay the atlas's.

**Run time.** `atlas_map` takes 15 s; the variant builds in 7 s (its tissue is not rebuilt).

## 4. The elbow and the radioulnar joints on the mean bones

From the variant's build reports, against the committed model's:

| | Atlas (committed) | Mean bones (variant) |
|---|---|---|
| Trochlea fit | 142 points, rms 0.26 mm; crests 12.8 / groove 7.8 / 9.6 mm | 446 points, rms 0.24 mm; 13.4 / 9.4 / 10.4 mm |
| Capitellum | 10.34 mm, rms 0.41 | 11.01 mm, rms 0.46 |
| Notch, as placed | 3.96 mm mean from the trochlea's bone (1.09–6.49) | 1.38 mm (0.26–3.24) |
| Seat: ulna moved / turned | 2.48 mm / 6.19° | 0.95 mm / 1.06° |
| Notch after seating | 3.54 mm (2.52–4.46) against 2.13 | 1.76 mm (1.05–2.94) against 2.11 |
| Radial head to capitellum, as placed | 7.95 mm (5.17–10.57) | 3.42 mm (1.16–6.58) |
| Carrying angle, elbow straight (seated) | 0.3° | 13.4° (`vanroy2005`: men 11.6 ± 3.2°, women 16.7 ± 2.6°) |
| Flexion axis against the humeral shaft, frontal plane | passes `bottlang2000` | 93.2° against 86.1 ± 2.5° (**fails**) |
| Ulnar variance at the wrist (rough rule) | −2.1 mm | −1.8 mm |

**The radioulnar joints are not re-fitted.**
- The DRUJ contact (`jr17/druj_contact.py`), the olecranon contact (`jr17/olecranon_contact.py`) and the membrane levels (`jr10`, `jr11`) are Python fits on the atlas bones. They were carried (section 3), not repeated.
- Neither was the joint fit (`jr15/joint_fit.py`) with its carpal and DRUJ relations.
- Section 2 gives every length and elbow relation it weighs; the DRUJ space and the 17 carpal spaces on the mean bones are not measured.

## 5. Validation: the tests on the variant

**Procedure.**
- `tools/research/ownmesh3/variant_tests.sh` copies the variant's eleven model files over the committed ones and runs `cargo test --profile measure --workspace --no-fail-fast`. Most tests read the files through `include_str!`, not `KENOMA_VARIANT`.
- It restores the committed files from git on exit (checked clean afterwards).
- `compare_tests.py` sets the outcome beside the committed run on the same binaries and machine.
- The long tissue curl (ignored tests) was not run.
- **Committed:** 1,508 passed, 36 failed (the base's own, as LG1 listed), 129 ignored.
- **Variant:** 1,436 passed, 107 failed. 73 tests newly fail, and 2 newly pass.

**Measured checks the committed model passes and the variant fails** (honest failures of the variant; none loosened). Messages are in `out_variant_failures.txt`.

| Test | Variant reads |
|---|---|
| `atlas_arm::elbow_moment_arms_compared_with_murray_2002` | biceps long's lever peaks at 104°, measured 80–93° |
| `atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007` | extension 0.82 of measured |
| `atlas_forearm::forearm_rotation_moment_arms_compared_with_measurements` | biceps at 30°: −12.4 mm, measured −8.7 to −6.6 |
| `atlas_forearm::wrist_moment_arms_compared_with_measurements` | APL radial–ulnar deviation 2.52 |
| `atlas_forearm::fibre_lengths_compared_with_measurements` | −2.3 SD at 0° |
| `atlas_forearm::forearm_and_wrist_muscles_act_as_anatomy_says` | anconeus at 0°: −19.8 mm |
| `atlas_forearm::three_forearm_extensors_bend_the_elbow_at_a_right_angle` | ECRB at 90°: 14.5 mm |
| `atlas_shoulder::shoulder_moment_arms_compared_with_ackland_2008` | 9 flexion entries outside |
| `atlas_shoulder::shoulder_strength_compared_with_each_man_of_holzbaur_2007` | adduction 1.11 |
| `atlas_shoulder::shoulder_fibre_lengths_with_the_moving_girdle` | supraspinatus out of reach |
| `atlas_shoulder::the_capsule_restrains_only_the_ends_of_the_range` | 0.756 |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_to_a_target_pose`, `..._with_stretching_tendons`, `tendons_reckoned_at_slack_length_...` | the targets missed (strayed 6.62°) |
| `real_elbow::valgus_and_varus_laxity_compared_with_cadaver_measurements` | fails at 120° |
| `real_elbow_round19::the_relaxed_elbow_rests_where_living_elbows_do`, `..._is_as_stiff_as_living_elbows_about_its_rest` | no rest found |
| `real_elbow_seating::flexion_axis_against_the_humeral_shaft_bottlang` | 93.2° against 81.1–91.1° |
| `nerves::ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` | 4.93 % |
| `nerves::the_corrected_landmarks_lie_where_the_measurements_put_them` | FDS arcade not 75 mm from the epicondyle |
| `carpus_round2::the_forms_of_the_wrist_side_by_side` | ECU's path lies inside a wrap in a posture |
| `ligament_solids::every_contact_point_the_definition_names_takes_part` | the MCL's anterior bundle never meets the humerus |

**Newly passing measured checks:**
- `atlas_forearm::wrist_deviation_strength_compared_with_delp_1996_in_its_posture`;
- `carpus_round4::ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996`.

(judgement) These are not fault passes: the variant has no correction that the committed model lacks.

**Not judged against a measurement (38):**
- **Quotes and worked examples, the model's own values pinned (34)** (re-pin on adoption, with a comment): `arm.rs` 4, `arm_catchup` 6, `arm_part` 9, `arm_nerves` 2, `arm_vessels` 1, the joint labs (`joints.rs`) 9, `joints_ct_fit` 1, `nerves` round-1 and R23a reproductions 2.
- **The model's own earlier values held as windows (4):** `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm` and `bone_strain`'s three R18f windows. The joint labs and `bone_strain` also read the atlas bones' OBJ files themselves.

**Invalid on this run (6)** (the test reads something the variant does not rebuild):
- `tissue_muscles` and `nerves::the_bed_moves_with_the_tissue...` read the committed tissue;
- `bone_surfaces::the_drawn_ulna...` and `labs::skeleton::bones` read the atlas OBJs;
- `atlas_shoulder::subacromial_space_with_the_moving_girdle` reads the atlas humerus;
- `real_elbow_round17::the_olecranon_meets_its_fossa...` uses the atlas tip sphere carried, not re-fitted.

**Internal checks written for the atlas build (7):**
- `carpus::the_joint_centres...` expects the thumb ray's seated rotation to be the identity; the hand's rotation is now composed into it;
- `real_elbow::with_its_loose_coordinates_at_zero...` and `flexion_moment_arms_match_the_hinged_arm`: triceps lateral and FCR at 80° differ from the hinged arm by 2.1 mm;
- `real_elbow_seating::the_seated_elbow_moves_the_forearm...`;
- `real_elbow_round8` ×2: the flank of joint round 8 and the widened notch, which are fits to the atlas's lateral ridge;
- `real_elbow::the_joint_surfaces_fit_the_atlas_humerus_within_half_a_millimetre`: it asserts that the bones stand further apart in the atlas pose than the cartilage. That holds for the atlas's open joint; the mean's notch lies 1.38 mm from the trochlea, under the 1.87 mm of cartilage.

**Why the variant fails** (judgement, from the messages). Three causes:
1. **Real anatomy that moves tuned values:**
   - the carrying angle swings the forearm and the hand 72 mm laterally, which changes every path that crosses the elbow and every pose target in world coordinates;
   - the longer bones lengthen the paths, which changes slack lengths and so operating lengths.
2. **Things fitted to the atlas and carried, not re-fitted:**
   - the carpal seat (1.55 mm rms off the mean radius);
   - the shoulder: the head seat rule, Ackland's and Holzbaur's shoulder checks, the capsule;
   - the joint round 8 flank;
   - the DRUJ and olecranon fits.
3. **The atlas muscle surfaces, warped:** the elbow-crossing muscles (biceps, anconeus, ECRB) take the blend's displacement between humerus and forearm. This bends their centrelines towards the new carrying angle without the anatomy that sets them.

The biceps' late lever peak (104°) and anconeus's sign at 0° point to (3).

## 6. Where the mean bones and the atlas differ by more than the measured SD

From section 2's table: the atlas lies more than one SD from the nine donors in 10 of 23 quantities (`ownmesh3_measures.csv`):
- olecranon projection −3.92;
- coronoid at the head's top +3.83;
- flexion axis to forearm −2.65;
- span −2.17;
- coronoid at the rim plane +1.87;
- trochlear groove −1.50;
- rotation proxy −1.35 (posture);
- ulnar variance +1.21;
- styloid −1.09;
- capitellum −1.01.

**What each moves in the model:**
- **Elbow end (olecranon, coronoid, span):** the elbow's extension stop, the notch's cartilage map, and the joint fit's `o` (3.56 mm on the atlas, none needed on the mean).
- **Trochlea and capitellum radii:** the contact surfaces and the flexors' and extensors' levers at the elbow.
- **Flexion axis to forearm:** the carrying angle. The atlas seated is 0.3° against `vanroy2005`'s 11.6 ± 3.2° (men) and 16.7 ± 2.6° (women), about −4 SD weighting the sexes equally. The mean is 13.4°.
- **Variance and styloid:** the DRUJ and the carpal seat (joint rounds 13–20).

On the variant's bones only the ulnar styloid by the neck rule (−1.16, averaging), the flexion axis to forearm (+1.11) and the rotation proxy (−1.48, the atlas's posture by design) lie beyond one SD.

The surfaces differ too. Scaled to equal area and aligned, they lie 1.1–2.0 mm apart, most at the joints (stage 2). The atlas ulna has 0.66 of the mean's volume.

## 7. What adoption would need

1. **Re-fit what was fitted on the atlas:**
   - the carpal seat on the mean radius (joint rounds 15 and 20, `jr15/joint_reseat.py`, carpus round 7's pisiform, H2k's thumb);
   - the DRUJ and olecranon contact (`jr17`) and the membrane levels (`jr10`, `jr11`);
   - joint round 8's lateral flank;
   - the joint fit (`jr15/joint_fit.py`) run on the mean bones, which also settles whether the ulnar head seat is still needed.
2. **The shoulder:**
   - seat the mean head against the glenoid by a measured rule (the joint space), not the sphere-radius rule;
   - re-check the cuff's levers against Ackland, the capsule and the moving girdle.
3. **The muscles that cross the elbow:**
   - for the line model, attachment sites measured on the bones in place of atlas surfaces warped between humerus and forearm; at least the biceps, brachialis, anconeus, brachioradialis and the wrist extensors' origins (stage 2's plan item 2);
   - the forearm muscles' paths for the 13.4° carrying angle.
4. **The tissue:** rebuild `tissue.json` and `tissue-forearm.json` on the mean bones (the atlas muscle surfaces carried; the tissue lane). Then run **the long tissue curl, which adoption reaches**. It was not run here, as the brief asks.
5. **The book's quotes and worked examples:** re-pin with a comment (38 tests).
6. **The tests that read atlas OBJs directly:** `bone_strain`'s sections, the labs' bone drawings, `bone_surfaces`, the subacromial test. Read the model's bones instead.
7. **Then run the measured checks again.** Adopt when the variant passes every measured check the committed model passes, or fails one for a measured reason that removes a fault pass (the owner's rule).

## 8. Checks run

- `cargo test --profile measure --workspace --no-fail-fast` (committed, after this lane's changes): 1,508 passed, 36 failed, 129 ignored, 21 min.
  - The 36 failures are the base's own (LG1's list).
  - The two new `bone_shape` unit tests pass.
  - The variant's run is in section 5.
- `cargo clippy --profile measure --workspace --all-targets`: clean.
- `cargo fmt`: the two crates' new code (an unrelated file it touched, `elbow/seating.rs`, was restored).
- `arm_builder --check`: passes, so the committed model is unchanged.
- `atlas_map --check`: all 7 files identical.
- `python3 tools/book/sources.py check`: 2,510 sources ok. `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.

## Sources

No new registry entries. Used:
- `multis-simtk` and `schimmoeller2020` (the donors);
- `bodyparts3d-2009` (the atlas);
- `umeyama1991`, `gower1975` and `amberg2007nicp` (methods, as stage 2);
- `vanroy2005` (carrying angle) and `bottlang2000` (flexion axis against the shaft), both read through the builder's existing notes;
- `hong2021`, `doornberg2006` and `waris2023uv` (the joint fit's targets, unchanged).

The blend's weights and every placement rule are constructed and labelled so.
