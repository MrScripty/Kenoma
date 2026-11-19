# Carpus round 2: the seated hand, the wrist in series, the pisiform as its own body

Lane K, 2026-11-19. Base `feature/accurate-arm-baseline` at `9b941036`. Source rounds: carpus round 1 (`reports/carpus-round1.md`), line-model round 2, wrist (`line-model-round2-wrist.md`), R19a (`r19a-carpal-kinematics.md`) and R18d (`r18d-wrist-druj.md`). The owner approved the six items on 2026-11-19.

**Labels**, as in R19a: "measured" (a source's number), "computed here" (this round's code), **derived** (from sourced values and a stated rule), **(judgement)** (a reading no source states).

## Summary

| Item | What was done | Default | Key result |
|---|---|---|---|
| 1. Move the hand to its seated place | `arm_builder::hand_seat`: the builder's atlas hands out every surface where the seated wrist has it. The hand moved 5.25 mm (4.3 radial, 2.4 volar, 1.8 distal). The carpals sit at their adopted poses. | **on** | **17 of 17** joint spaces inside the CT range, measured on the built model (`tools/research/carpus2/joint_spaces.py`). Wrist moment arms: 10 of 12 within 2 SD of `garland2018`, as before. |
| 2. The series form | The hand hangs from the proximal row. The wrist's cylinders ride on the row, and their radii are re-derived by the builder's own clearance rule over every pose of both joints. FCU has no cylinder, because it runs through the pisiform. | **on** (it validates; see 2.3) | No path passes inside a cylinder; round 1 had FCU and both FDS parts inside. The hand's centre travels up to 2.45 mm. |
| 3. Distal-row re-posing | Kept: the trapezium, trapezoid and hamate keep the turns of round 1, and they are now applied to the model. | on | — |
| 4. FCU's measured volume | `size` factor 0.7463 on both heads (34.61 cm³, pooled over three in-vivo MRI series). | on | FCU peak forces 259.5 + 202.4 → 193.6 + 151.0 N |
| 5. The pisiform as its own body | `PISIFORM` body with its own driven turns and mesh. FCU inserts on it and runs on from its distal pole along the pisohamate and pisometacarpal ligaments to the hand. | **on**: it rides on the triquetrum with the row | FCU's deviation moment arm is 11.0 mm against 11.7 (4.2) measured (−0.2 SD). The rigid hand gave 17.3 (+1.3 SD) and the base 18.7 (+1.7 SD). |
| 6. The ulnar deviation check | Reported, not loosened. | — | 17.9 → **15.0 N·m**, +3.8 → **+2.5 SD**. This is now **inside** the test's window (1.5–3.0 SD). The test still fails, but only on its last check, where flexion peaks: −35° against 40° measured. That failure was already there, hidden behind the ulnar check. See section 6 for what the rest of the excess is made of. |

Commits: `18ed0a6b` (all model items), `b4eab089` (the held wrist, volume kept, quotes re-measured), the records, and the merge of the base at `8b5a3289` (`e84f05ca`).

## 1. The hand at its seated place

### 1.1 What was built (`crates/arm_builder/src/hand_seat.rs`)

`[carpus] seat_hand = true` gives the builder's `Atlas` a `HandSeat`, and every consumer of the atlas then measures on the seated wrist. That includes the skeleton (wrist centre, knuckle, grip), the muscles (attachments, centrelines, levels), the grasp, the forearm's soft-tissue split, the clearance report and the tissue bodies. Each surface is placed as follows:

- **Carpals:** each of the eight at its adopted pose from carpus round 1 (`carpus_seating.json`, `adopted`). This includes the re-posing of the scaphoid, the pisiform and, as item 3 asks, the trapezium, trapezoid and hamate.
- **Hand bones:** the metacarpals, the phalanges and the flexor retinaculum move with the capitate by a translation: (−4.41, −2.83, −0.38) atlas mm, 5.25 mm in all. The capitate is not turned by the seating, and the builder checks this.
- **Muscles that end on the hand or carpus:** these are the surfaces of the muscles whose insertion bone is carried by the hand. They take a share w of the hand's move. The share grows linearly along the forearm, from 0 at the lunate's proximal pole (the radiocarpal joint, −9.1 mm from the atlas's radiocarpal centre) to 1 at the midcarpal centre (+2.4 mm). The reasoning is that the extensor retinaculum and the flexor bellies hold the tendons to the radius above the wrist, and the tendons ride with the carpus beyond it **(judgement: no source measures how the soft tissue over the carpus follows a re-seated hand)**. A vertex with w = 0 is returned unchanged, bit for bit.
- **Everything else as drawn:** the forearm and arm bones, and the muscles that end on the forearm. A first version also moved those muscles' surfaces near the wrist. It shifted brachioradialis's tendon on the radial styloid (its contact area fell from 222 to 195 vertices), so they are now excluded.
- **Volumes:** a muscle's volume, and so its peak force, comes from its surface as drawn (`Atlas::mesh_as_drawn`). Moving a tendon must not change a muscle's strength. The shear over the carpus stretches a tendon along the forearm and changed ECRL's enclosed volume by 0.03 %. A sheared surface is therefore scaled back to its drawn volume. The scaling is centred on its moved part and applied in proportion to each vertex's share of the move, so a vertex the seat leaves stays bit for bit (`HandSeat::seat_mesh`). Without this correction the tissue test `the_tissue_definition_belongs_to_the_arm` failed on ECRL by 3e-4.

**Drawing.** `carpus.hand_seated` and `carpus.seated` now list the placement of every moved bone: the eight carpals and the 19 other hand bones. The labs place each surface there (`biomech_labs::labs::arm::bones`, `placed_asset`), and so does the desktop replay, which uses the same surfaces.

**Precision.** `carpus_seating.json` stored the poses to 1e-4. The bones lie up to 1 m from the atlas origin, so that rounding moved their surfaces by up to 0.1 mm. On the built model, three joint spaces that round 1 had left at the edge of their windows then fell just outside: scaphoid–trapezium 0.37 against 0.41–0.75, scaphoid–trapezoid 0.19 against 0.22–0.53, triquetrum–hamate 0.38 against 0.40–0.44. `carpus_reseat.py` now writes poses to 1e-9 and was re-run with `--write`. The poses are otherwise unchanged.

### 1.2 Joint spaces on the built model (computed here; `python3 -I tools/research/carpus2/joint_spaces.py`)

The script reads `arm.json`, places each atlas bone where the model draws it, and measures the signed closest-surface distance (`carpus_reseat.gap`).

| Pair | Model (mm) | CT window |
|---|---|---|
| Scaphoid–lunate | 2.09 | 0.61–2.11 |
| Scaphoid–trapezium | 0.41 | 0.41–0.75 |
| Scaphoid–trapezoid | 0.24 | 0.22–0.53 |
| Scaphoid–capitate | 0.38 | 0.36–0.55 |
| Scaphoid–radius | 0.64 | 0.62–0.91 |
| Lunate–triquetrum | 0.77 | 0.52–0.78 |
| Lunate–capitate | 0.73 | 0.52–0.77 |
| Lunate–hamate | 1.08 | 0.70–3.86 |
| Lunate–radius | 1.51 | 0.78–1.55 |
| Lunate–ulna | 3.14 | 2.04–4.71 |
| Triquetrum–pisiform | 0.62 | 0.60–0.86 |
| Triquetrum–capitate | 4.69 | 2.09–6.96 |
| Triquetrum–hamate | 0.40 | 0.40–0.44 |
| Pisiform–hamate | 5.41 | 3.83–6.12 |
| Trapezium–trapezoid | 0.20 | 0.12–0.20 |
| Trapezoid–capitate | 0.44 | 0.07–0.45 |
| Capitate–hamate | 0.08 | 0.07–0.29 |

All 17 are inside their windows. Many sit at a window's edge, as in round 1, because the relaxation stops as soon as a gap is inside. **Carpometacarpal joints** (no CT window; the participants' metacarpals are not committed): trapezium–Mc1 −2.06 mm, capitate–Mc3 0.04, hamate–Mc4 −0.19, hamate–Mc5 −0.96, trapezoid–Mc2 3.11. The trapezium overlaps Mc1, as the atlas trapezium already does, by 1.07 mm. Its re-posing makes this worse. The participants' metacarpal meshes (in the local download) would give these joints windows.

### 1.3 Effect on the wrist (computed here; hand moved, rigid wrist, FCU at the atlas volume)

Moving the hand 4.3 mm radially moves the deviation axis with it. The ulnar deviators gain leverage (ECU 24.2 → 26.1 mm) and the radial deviators lose it (ECRL −16.9 → −14.8, ECRB −9.2 → −7.2). Garland's twelve values stay ten within 2 SD.

On strength, ulnar deviation rose from 17.9 to 18.4 N·m (+4.0 SD) and radial deviation fell from 11.8 to 10.5. Flexion fell from 19.3 to 19.0 at its peak, and from 15.7 to 14.8 at 40° of flexion. Extension rose from 7.6 to 8.2. So the move alone made the ulnar excess slightly worse. Items 2, 4 and 5 then reduce it (section 6).

## 2. The series form

### 2.1 What was built

- **The rig.** The builder now builds the carpus before the muscles (`main.rs`). Its `Rig`, the skeleton it measures paths on, therefore has the proximal row and the pisiform. They enter the rig's chain between the radius and the hand, with the wrist's coordinates, which `Rig::between` de-duplicates.
- **The wraps.** In series (`[carpus] series = true`), the clearance limit of each wrist cylinder is taken on the row (`least_distance` from `proximal_row`), and so is its winding. The limit is "as large as clears every path point on either side of it in every pose of both joints". The definition still writes the cylinders on the radius. `biomech_arm::carpus::carry_wraps` carries them onto the row at assembly, as in round 1.
- **The anatomy behind the rule.** The flexor retinaculum spans both rows: the scaphoid tubercle and the pisiform proximally, the trapezium ridge and the hook of the hamate distally (R18d section 7). The extensor retinaculum ends on the triquetrum and pisiform. A cylinder on the row that the hand turns about is therefore the two-joint counterpart of round 1's cylinder on the radius.
- **FCU.** Its cylinder is removed. No retinaculum holds FCU, and the pisiform is its pulley (section 5).
- **Default.** `ArmDefinition::with_wrist_beside_row()` restores round 1's form.

### 2.2 Re-derived wraps (computed here)

The radii below are from `models/arm/build-report.md` ("wrist wrapping radius"), base against this round. Each change combines the seated hand, which moves the axis, and the two-joint clearance.

| Muscle | Cylinder | Radius, base → round 2 (mm) |
|---|---|---|
| FDS, both parts (held) | front, flexion axis | 12.2 → 11.3 |
| FDP (held) | front, flexion | 9.1 → 8.5 |
| FPL (held) | front, flexion | 8.3 → 7.9 |
| FCR (held) | front, flexion | 13.1 → 12.7 |
| PL (free) | front, flexion | 17.5 → 17.4 |
| FCU, both heads (free) | front, flexion | 13.9 and 12.5 → **removed** (the pisiform is its pulley) |
| ED, EI, EDM, EPL, ECRL, ECRB (held) | back, flexion | within ±0.3 mm |
| ECU, ECU ulnar head (free) | ulnar side, deviation | 11.7 and 13.2 → 16.8 and 16.9 |
| APL, EPB (free) | radial side, deviation | 15.0 and 10.0 → 17.7 and 13.3 |

ECU's and the first compartment's cylinders are free. The paths reach them only when they would otherwise pass inside, and their deviation moment arms stay within 1 SD of `garland2018`. The held tendons keep their moment arms within 3–13 % over 45° towards their side (`tendons_held_by_the_retinacula_keep_their_wrist_moment_arms` passes).

### 2.3 Validation

| Check | Result |
|---|---|
| No path passes inside a cylinder at 20 poses over the wrist's range (`in_series_the_hand_keeps_its_orientation_and_its_centre_travels`) | none (round 1: FCU, FDS, FDS radial) |
| The hand's orientation equals its coordinates' (to 1e-12) | met |
| The hand's centre travels with the row | up to 2.45 mm (bound 3 mm) |
| Coupling, shares and centres (round 1's targets) | unchanged, met |
| Moment arms against `garland2018` | 10 of 12 within 2 SD (the same two outside: ECU flexion, APL flexion) |
| Moment arms against the published models (0.5–2 ×) | pass. FPL is 8.1 mm against 16.0, a ratio of 0.51; with the hand moved but not in series it was 0.49 and failed. |
| Fibre lengths over the ranges (0.4–1.7) | **fails by 0.002 on palmaris longus**: it shortens to 0.398 with the elbow and wrist fully flexed. In round 1's form, with the hand seated, it stayed in range. The test is not loosened; see section 7. |

Made the default: the series form is the anatomical chain, its paths are valid, and it validates on every target but that one marginal fibre-length check.

## 3. The distal row's re-posing

Kept as in round 1. The trapezium (23.2°), trapezoid (20.7°) and hamate (14.4°) are turned to their measured attitudes relative to the capitate. With the hand seated these poses are now applied to the line model's geometry and drawing, not only stored as data.

## 4. FCU at its measured volume

Both heads carry `size = { volume_factor = 0.7463, source = "holzbaur2007vol", … }`. The atlas volume is 26.05 + 20.32 = 46.37 cm³. The pooled measured volume is (37.1 × 10 + 31.0 × 10 + 45.8 × 1)/21 = 34.61 cm³: `holzbaur2007vol` in full, `smeulders2010` as an abstract, `greybe2013` in full, as line-model round 2 pooled them. Both heads keep the atlas's split between them (56/44 %). `liu2014`'s dissection, 34/66, is not applied. Peak forces fall from 259.5 + 202.4 to 193.6 + 151.0 N. The test `fibre_properties_are_the_published_ones_and_peak_forces_come_from_atlas_volumes` now derives FCU's factor from the measurement CSV and the two other series.

## 5. The pisiform as its own body (`crates/arm_builder/src/pisiform.rs`, `biomech_arm::carpus::PisiformDefinition`)

### 5.1 Anatomy and path

The pisiform lies on the triquetrum's palmar facet, inside the FCU tendon. Beyond it the tendon continues as the pisohamate ligament, to the hook of the hamate, and the pisometacarpal ligament, to the base of Mc5 (R18d section 4.1). The model represents this as follows:

- FCU's path ends in three points: its measured insertion on the pisiform, the pisiform's distal pole (both on the pisiform's body), and the ligaments' end on the hand.
- The ligaments' end is the middle of the hook of the hamate (its most palmar vertices) and the palmar half of Mc5's base (within 6 mm of its proximal end). Those two points are 8.9 mm apart, and the ligaments are 9.0 mm long from the distal pole.
- The spec marks each FCU head with `sesamoid`. Without `pisiform_body`, FCU inserts on the pisiform as on the hand, as before.
- The ligaments' length is part of the tendon's slack length (judgement: they are much stiffer than the tendon).

### 5.2 Its motion

- **Default (`pisiform_body = true`, `pisiform_slides = false`):** the pisiform rides on the triquetrum with the proximal row. This is R19a section 5.5's rule until the Brown database gives its motion. Its two driven turns from the radius have the row's coupling about the radiocarpal centre, but it is its own body with its own links and mesh.
- **Sensitivity, not adopted (`pisiform_slides`).** In this rule the pisiform keeps the triquetrum's attitude and its contact with the facet, and slides on the facet just as far as keeps the ligaments at their length. The rule moves it up to 18.4 mm from the row over four fifths of the wrist's ranges. That is more than the facet allows, so in life the ligaments must stretch or the pisiform must tilt.
  - Two driven turns with a fitted centre cannot follow the rule: Levenberg–Marquardt from three starts leaves about 5.8 mm RMS (15.8 mm greatest).
  - With those fitted turns FCU's deviation moment arm was 11.5 mm. Riding on the row gives 11.9 mm with the hand beside the row and 11.0 mm in series. FCU's moment arm is therefore not sensitive to the choice, and the simpler, exactly represented rule is the default.

### 5.3 FCU's moment arms (computed here; `carpus_round2.rs`; heads weighted by peak force; mm)

| Form | Flexion, sweep mean | Flexion, neutral | Deviation, sweep mean | Deviation, neutral |
|---|---|---|---|---|
| Base (hand as drawn, rigid wrist) | 13.4 | 13.0 | 18.7 | 18.6 |
| Hand seated, rigid wrist | 12.8 | 14.8 | 17.3 | 17.5 |
| Hand seated, beside the row, pisiform on the row | 13.4 | 14.0 | 11.9 | 15.7 |
| **Committed default** (seated, series, pisiform) | **14.1** | **14.9** | **11.0** | **14.6** |
| Measured (`garland2018`, 10 wrists, tendon excursion) | 11.3 (2.1) | | 11.7 (4.2) | |
| Pooled excursion (line-model round 2: four series, n 33) | | | 15.5 | |

The deviation moment arm falls from +1.7 SD to −0.2 SD of `garland2018`, and the flexion moment arm rises from +1.0 to +1.3 SD. Line-model round 2 had predicted this: the pisiform rides with a row that takes part of the deviation (R18d), so FCU's excursion is smaller than a rigid hand's.

## 6. The wrist's ulnar deviation check (owner item 6)

**Peak moments** (`atlas_forearm.rs`, unscaled, elbow 90°, against `delp1996`'s ten men):

| Direction | Base | Hand seated | Committed default | Measured mean (SD) |
|---|---|---|---|---|
| Flexion, peak | 19.3 at −50° | 19.0 at −50° | 17.1 at −35° | 12.2 (3.7) |
| Flexion at 40° | 15.7 | 14.8 | 14.8 | 12.2 (3.7) |
| Extension, peak | 7.6 at −45° | 8.2 | 8.2 at −45° | 7.1 (2.1) |
| Radial deviation | 11.8 at −5° | 10.5 | 11.6 at 40° | 11.0 (2.0) |
| **Ulnar deviation** | 17.9 at 15° (+3.8 SD) | 18.4 (+4.0) | **15.0 at 15° (+2.5 SD)** | 9.5 (2.2) |

- The ulnar check (window +1.5 to +3.0 SD) **passes**. The test was not changed.
- `wrist_strength_compared_with_measurements` still fails, on its last assertion: flexion peaks at −35°, where 40° of flexion was measured. Its comment records that disagreement, and it was hidden until now by the ulnar check that came before it.
- Against every registered isometric study of men, weighted by number, the model is now +3.88 SD in ulnar deviation (+5.47 at the base) and +1.96 in flexion (+2.51). Extension is −0.43 SD and radial deviation +3.06.
- **Holzbaur's five men:** flexion 0.95 of theirs (1.02 at the base) and extension 0.67. The check (0.9–1.1) passes. With the hand seated and FCU smaller but the hand still beside the row, it fell to 0.90 and failed; the series form restores it.

**Where the remaining ulnar moment comes from** (`where_the_ulnar_deviation_moment_comes_from`, at the peak, every ulnar-moment muscle fully active):

| Muscle | Moment arm (mm) | Moment (N·m) |
|---|---|---|
| ECU, humeral and ulnar heads | 27.3, 26.1 | 3.21 + 1.88 |
| FCU, both heads (34.6 cm³, through the pisiform) | 12.1, 12.1 | 1.67 + 1.29 |
| **FCU and ECU together** | | **8.05** |
| ED | 10.3 | 2.07 |
| FDS, both parts | 5.0, 5.0 | 1.51 + 0.56 |
| FDP | 4.8 | 1.61 |
| EDM | 22.6 | 1.05 |
| PL, EI | 3.9, 4.9 | 0.44 + 0.12 |
| **Finger, thumb and other muscles** | | **7.37** |
| Total, with the resting antagonists | | 14.99 |

FCU and ECU alone give 8.05 N·m, −0.66 SD from `delp1996`'s 9.5 (2.2). This agrees with line-model round 2's estimate (9.4 N·m with FCU at the pooled volume and moment arm). Half of the model's moment comes from the finger and thumb muscles, which the strength rule activates fully.

The remaining excess lies in the finger and thumb muscles, which the strength rule activates fully. That is what R19c is studying (finger co-activation in maximal wrist efforts). This round changes no part of the strength rule.

## 7. Tests and checks

- **New and changed tests:**
  - `crates/biomech_arm/tests/carpus_round2.rs` (3, all pass): the forms side by side, the pisiform as its own body, and the ulnar moment by muscle.
  - `carpus.rs` (5, all pass), rewritten for the new default: the series form has no path inside a cylinder; the seated placements and the 5.25 mm move are checked; and beside the row every path but FCU's equals the rigid wrist's, bit for bit.
  - `tools/research/carpus2/joint_spaces.py`: 17 of 17.
  - `carpus_reseat.py`, re-run with `--write`, changes only the poses' precision.
- **Workspace** (measure profile, after merging the base at `56884e3e`): 1,261 passed and 26 failed. Earlier runs gave 1,223 and 25 on `8b5a3289`, and 1,247 and 24 on `426142cc`, where the base had fixed the lab-registry failure listed below. Shoulder round 3, merged with `56884e3e`, brought two failures of its own: the specific-tension refit, now 1.203 with this round (its quote updated, failing as designed on the owner's open decision), and `shoulder_girdle_reproduces_the_worked_example`, a chapter number.
  - **Known model disagreements (4, with the specific-tension refit from shoulder round 3):**
    - `wrist_strength_compared_with_measurements`: now only on where flexion peaks; the ulnar check passes.
    - `shoulder_fibre_lengths_over_the_ranges_of_motion` (supraspinatus 0.38).
    - `an_evoked_twitch_of_the_elbow_flexors_relaxes_as_measured`.
  - **Failing already with the base's `arm.json` (2; checked by building the labs and the desktop on it):**
    - `every_lab_source_is_in_the_registry` failed on `8b5a3289` (the grasp's knuckle range note written as a joint's source). It passes on `426142cc`.
    - `kenoma_desktop` headless `every_lab_renders_to_a_png…` and `every_lab_renders_as_a_whole_window`: "shoulder-girdle has no labels". After the base's lab-label fix (`3fcf7881`, merged last), `…as_a_whole_window` passes. `…to_a_png…` still fails on the shoulder-girdle lab's background pixel, with the base's `arm.json` as with this round's.
  - **Caused by this round, model (2):**
    - `fibre_lengths_stay_within_reach_over_the_ranges_of_motion`: palmaris longus reaches 0.398 in series (section 2.3).
    - `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`: the triceps tissue body pulls 0.825 of its line muscle half active at 11.9°, against more than 0.85. The cause runs as follows:
      - `tissue.json` changed because ECRL's tissue body inserts on the moved second metacarpal;
      - the builder relaxes every tissue body's overlap together, so the long head's surface changed too (a first version of the seat, without the volume correction, passed it);
      - this tissue test was among the known failures until 2026-11-18.

      For the tissue lane.
  - **Caused by this round, chapter numbers and a lab claim (17, all in `biomech_labs`):** these tests quote numbers the hand's move changes, and the book pass updates them (`book-pass-numbers.md`). They are:
    - `arm`: `weight_curl_gives_the_numbers_its_chapter_quotes`;
    - `arm_catchup`: the bone-bending, beside-the-bodies, grasp and held-tendons worked examples, and `grip_strength_against_measurement_and_the_flexed_wrist`;
    - `arm_part`: the chapter tables (FCU's force), joint levers (2) and fit to person (3);
    - `interfaces_remesh`: the median edge, 4.06 against 4.05 ± 0.005 mm;
    - `joints`: the real elbow's chapter numbers (3).

    One is a claim rather than a number: `a_held_tendon_keeps_its_leverage_like_a_pulley_and_a_cut_one_bowstrings`. In series a held tendon's moment arm about the hand's coordinate can exceed its cylinder's radius, because the cylinder rides on a row that turns about another centre. The chapter's "like a pulley" needs that qualification.
  - **Quotes re-measured and updated in this round:**
    - the whole-arm runs (`atlas_shoulder.rs`, on the base merged at `56884e3e`, with grasp round 3's grip law and shoulder round 3's shares): rigid stray 0.39 → 0.43°, 9.03 → 9.04 J, middle and front deltoid 0.54 → 0.53 and 0.69 → 0.68; stretching stray 0.32 → 0.31°, 10.49 → 10.50 J, 9.62 → 9.64 J, front deltoid 0.69 → 0.68;
    - the real elbow's curl (`real_elbow.rs`): 24 values, for example fibre work 8.939 → 9.050 J, 897 → 902 time steps and peak joint force 532 → 541 N. The triceps' long and medial heads now differ from the hinged arm by 2.5 and 2.1 mm at 20°;
    - R18f's lever (`bone_strain.rs`): reproduced with R18f's own 0.314 m. The model's lever is now 0.3157 m.
- **Other checks:**
  - `cargo clippy --workspace --all-targets`: clean.
  - `arm_builder --check`: passes.
  - `./book/build.sh` built, after two register entries were added for FCU's volume factor (`models/arm/register/arm.toml`).
  - labcheck: 109 laboratories, 0 failed.

## 8. For the owner

1. **Palmaris longus's fibre range** in the series form: it shortens to 0.398 of optimal length with the elbow and wrist fully flexed, against the test's 0.40. Options:
   - leave it as a measured near-miss (the current state);
   - re-examine PL's slack-length rule, the middle of its range at 1.0;
   - give PL its own operating length from a measurement, if one is found.

   The test is not loosened.
2. **The pisiform's motion.** It rides on the triquetrum by default. The sliding rule is too coarse to fit with the model's linear drives (5.8 mm RMS). The Brown database (`akhbari2019`, which the owner is obtaining) would measure the pisiform's motion directly. Whichever rule is used, FCU's deviation moment arm is about 11 mm.
3. **Soft tissue over the carpus.** The tendons of the muscles that end on the hand take the hand's move linearly over the carpus, from the radiocarpal to the midcarpal joint. This is a judgement. With it, FPL is at 0.51 of the published models' moment arm, a borderline pass.
4. **The tissue bodies.** `tissue.json` changed because ECRL's tissue body inserts on the moved second metacarpal, and the overlap relaxation couples every body. The triceps body's pull test now fails: 0.825 of the line muscle, against more than 0.85. The tissue curl was not re-run this round: it is `#[ignore]`d and takes 18 minutes.
5. **Strength rule (R19c, now merged).** The ulnar check now passes, but the model is still +2.5 SD against `delp1996`. The finger muscles' full activation is the largest remaining term: 7.4 of the 15.0 N·m. R19c reads `delp1996` as recording no finger EMG in its deviation trials, so full activation there is an assumption, not a measurement.

## Sources

Every value cites a registered id, or a proposed id of line-model round 2 (`smeulders2010`, `greybe2013`, `liu2014`; not yet registered). No new source was read this round.
