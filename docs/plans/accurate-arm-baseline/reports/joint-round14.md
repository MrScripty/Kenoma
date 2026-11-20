# Joint round 14: the drawn ulna, the ulnar head's shape, and the distal radio-ulnar joint's laxity

Written on 2026-11-19 by one delegated implementation task (lane J), on branch `worktree-agent-a8e0e177a7caea80f`. The base was `feature/accurate-arm-baseline` at `31e0a0fe` (joint round 13 merged). Source: `joint-round13.md` section 5, with `joint-round12.md`, `r18d-wrist-druj.md` and `r19a-carpal-kinematics.md`.

**Labels.**
- **Measured** numbers come from this round's runs (logs in this worktree's `tmp/runs/`, not committed).
- **Computed here** marks `tools/research/jr14/` (output committed as `out_*.txt`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **(judgement)** marks a reading of the evidence.

One helper agent did the DRUJ laxity literature (section 3.1). Every elbow run used `RADIAL_PLAY=r17`, the seated default.

## Summary

1. **The drawing now matches the model (correctness fix).**
   - The builder writes the ulna as the model has it, `models/arm/bones/ulna.obj`: the atlas file with every vertex moved by the builder's correction. `arm_builder --check` holds it to a fresh build.
   - Every drawing reads it through `biomech_arm::bone_surfaces`: the whole-arm labs (and so the desktop's bone fallback), the skeleton labs, the elbow lab and the bone-bending lab. The labs' copy of the atlas ulna is deleted. Bone strain reads it too, so the bending model's ulna is the same bone.
   - The desktop already drew the tissue definition's ulna, which the builder had corrected. A new test checks that every vertex of that surface is a vertex of the drawn file, and that the file is not the atlas's (its head has moved 1.7 mm).
2. **The ulnar head is not reshaped: like for like, it is already as measured.**
   - Joint round 13 read the atlas's dome along the seated forearm axis (0.00 mm below the ulna's tip) against the CT ulnae along their radius frame.
   - Read in the same frame, along each radius's own distal-shaft axis, the atlas's central dome lies **−2.11 mm** below its tip. The three CT heads read −0.87, −1.90 and −2.37 mm (mean −1.71).
   - With a second rule (the apex on the head sphere's axis), the atlas reads −3.81 mm against −1.74 to −3.54 (mean −2.38).
   - Lowering the dome would move the atlas away from the measured relation, not towards it. And the variance rule reads the styloid tip in all four bones (the tip stands 0.00–0.08 mm beyond the rule's dome), so a lower dome would not move the variance either.
   - So the variance stays at +1.08 mm and the 17 carpal joint spaces stay inside their CT windows (17 of 17), as joint round 13 left them. **The aim (the measured mean with every space in range) is not reached.** What blocks it is the lunate's place against the ulnar head, not the head's shape (section 2.3).
3. **The DRUJ is lax** (`ForearmPaths::PIVOTED_LAX`, **the seated default**).
   - The pivot slides on the ulna dorsally–palmarly and across the joint, held by a spring. Its dorsal–palmar stiffness is 4.38 N/mm in neutral, 5.68 in pronation and 5.62 in supination (`orbay2021`), interpolated to ±60°. Across the joint it is 17.7 N/mm (`lamas2023`'s osteotomised control, a lower bound).
   - It is freed in the rigs that keep the DRUJ (Biewener, the hand-loaded T4h, Markolf). It is not freed in Kahmann's potted rig, whose pot holds both bones.
   - Results:
     - T4h 72.2 → **70.8 %** (band 44.8–70.8; misses by 0.03 points, still FAIL);
     - T6h 8 → **10 of 12**;
     - Markolf's neutral case 77.7 → **75.8 %** (73–77, now pass);
     - Markolf free alignment 73.7 → 73.0 % (88–93, FAIL as before);
     - T4k 51.3 → 51.4 % (pass); T1 in Kahmann's rig 16.7° (pass);
     - Biewener 1.50 / 0.70 / 1.61 mm (pass, unchanged);
     - Roth and Solitro as before; T5m 1.24 mm (pass).
   - No like-for-like test got worse, so the lax pivot is the default (the owner's rule).
4. **T4h** stays a known disagreement until Smithson's mounting details arrive.

## 1. The drawn ulna (task item 1)

**What was wrong.** Joint round 13 shortened the ulna in the builder (`ulna_length.rs`). The tissue bodies, the seated elbow and the forearm's paths were built on the shortened bone. But every drawing read the atlas file (`crates/biomech_labs/assets/bones/ulna.obj`, a byte copy of `FJ3391.obj`) with a rigid placement. So the picture showed the ulnar head 1.70 mm beyond the model's.

**What was built.**
- `UlnaLength::obj` (`crates/arm_builder/src/ulna_length.rs`) writes the atlas file line for line. Each vertex is moved by the same `place` the model's surfaces use, in atlas axes and millimetres, to six decimals. The faces keep their vertex numbers; the atlas normals no longer fit and are left out. The header carries the CC BY 4.0 attribution and the change made.
- `arm_builder` writes it to `models/arm/bones/ulna.obj`. With `--check`, it compares. Without the correction it writes the atlas bone as drawn.
- `biomech_arm::bone_surfaces` holds it (`ULNA_OBJ`, `reshaped(file)`) for every reader. It is `include_str!`, so it also works under WASM.
- The readers changed:
  - `labs/arm/bones.rs`: the whole-arm labs and the desktop's `arm_bone_surfaces` fallback;
  - `labs/skeleton/bones.rs`, `labs/joints/elbow.rs`, `labs/arm/bone_bending.rs`;
  - `BoneTexts::read` in `bone_strain.rs` (the atlas file's sha256 is still checked).
- `crates/biomech_labs/assets/bones/ulna.obj` is deleted and the assets README updated.
- The desktop's replay draws the tissue definition's bone surfaces where it has them. Those were already the corrected ulna, and now the fallback agrees with them.

**Tests.**
- `bone_surfaces::the_drawn_ulna_is_the_bone_the_model_uses`: every vertex of the tissue definition's ulna (welded, world metres, to the micrometre) is within 2 µm of a vertex of the drawn file. The file has the atlas's vertex count and faces, and its head has moved more than 1.5 mm from the atlas's.
- `every_surface_the_model_lists_is_embedded_and_none_is_spare` now counts the reshaped ulna apart.
- `arm_builder --check` passes with the file committed.

## 2. The ulnar head against the CT heads (task item 2)

### 2.1 Like for like (computed here; `tools/research/jr14/ulnar_head_shape.py`, `out_ulnar_head_shape.txt`)

All the readings below are mm, along each radius's own distal-shaft axis (the centroid line of its slices 20–35 mm from its distal end), except the first row.

| Bone | Variance (joint round 11's rule) | Ulna's tip beyond the rule's dome | Central dome below the tip (joint round 13's rule) | Apex on the head sphere's axis, below the tip | Styloid off the sphere's axis | Lunate–ulna: gap, where on the head |
|---|---|---|---|---|---|---|
| Atlas, seated, along the forearm axis (joint round 13's atlas frame) | +4.26 | 0.00 | **0.00** | −1.07 | 3.9 | – |
| Atlas, seated, along the radius's shaft | +2.66 | 0.00 | **−2.11** | −3.81 | 6.4 | – |
| Atlas in the model's frame, model lunate | +2.08 | 0.00 | −2.20 | −3.78 | 6.4 | 3.12 at ρ 5.7, 128° from the styloid, 3.7 below the tip |
| CT participant 1 (F 39) | −0.65 | 0.00 | −0.87 | −1.74 | 4.7 | 4.70 at ρ 5.2, 138°, 4.6 below |
| CT participant 2 (M 38) | −1.11 | 0.02 | −1.90 | −1.87 | 6.6 | 2.03 at ρ 6.7, 144°, 2.2 below |
| CT participant 3 (F 29) | −1.56 | 0.08 | −2.37 | −3.54 | 6.7 | 3.75 at ρ 5.5, 129°, 3.8 below |
| **CT mean** | −1.11 | – | **−1.71** | **−2.38** | – | – |

(The CT variances differ from joint round 13's −0.58 / −0.86 / −0.87 by up to 0.7 mm because the surfaces are sampled 0.6 mm apart here against 1.0 mm there. The readings are that sensitive to sampling.)

### 2.2 Reading

- **Joint round 13's "the dome reaches the most distal point" was itself read in unlike frames.**
  - The atlas radius's distal shaft lies 13° from the forearm's rotation axis. The styloid stands 4–6 mm off the head's axis, so tilting the reading direction by 13° moves the styloid against the dome by about 1.3 mm (derived).
  - In the radius's own frame, the frame the CT readings use, the atlas's dome lies 2.11 mm below its styloid tip. The CT heads range from 0.87 to 2.37 mm (mean 1.71). By the sphere-axis rule the atlas is 3.81 mm against 1.74–3.54.
  - So the atlas's dome is level with the CT heads, or lower. **The measured relation asks for no lowering** (by the means, a rise of 0.4–1.4 mm, inside the three heads' spread).
- **The variance rule reads the styloid.**
  - Joint round 11's rule takes the most distal ulna point within 6 mm of the head's centroid line. That line leans towards the styloid, so in all four bones the rule's "dome" is the styloid tip, within 0.08 mm.
  - So a reshaped dome would not change the variance as read. Atlas and CT are read alike by it, so the comparison stands.
- **What remains is the lunate's place.**
  - In every bone, atlas and CT, the lunate comes closest to the head's radial rim, 5–7 mm off its axis and opposite the styloid. So the head's shape there decides the joint space, not its dome.
  - At the CT mean variance (3.88 mm of shortening) the atlas's space is 6.72 mm, against 2.04–4.71 (joint round 13). The atlas lunate sits 2–4 mm further from the ulnar head than the CT lunates at the same variance.
  - It already lies at the top of its radius window (lunate–radius 1.51 mm against 0.78–1.55).
  - **(judgement)** The residual is in the carpus's seat on the radius, or in the TFCC space the lunate rides on, not in the ulnar head.

### 2.3 Re-read

No geometry changed in this item (`arm_builder --check` passes; only the drawn file is new):
- variance along the radius's shaft: **+1.08 mm** (`tools/research/jr13/out_ulna_correction.txt`), against the CT mean −0.77 mm;
- carpal joint spaces: **17 of 17** inside the CT windows (lunate–ulna 4.67 mm against 2.04–4.71; `tools/research/jr13/out_joint_spaces_1.70.txt`).

**MULTIS.** Not used. Joint round 12's automated reading of the donors' distal ends failed; a segmentation with a carpal mask is still needed (`joint-round12.md` section 3.2).

## 3. The distal radio-ulnar joint's laxity (task item 3)

### 3.1 Measured translation and stiffness (helper; read as marked)

| Study | Subjects | Rotation | Load | Translation (mm) | Stiffness (N/mm) | Read |
|---|---|---|---|---|---|---|
| `orbay2021` (J Hand Surg Am, 10.1016/j.jhsa.2020.12.014) | 10 cadavers, intact controls | neutral, supination, pronation (angles not seen) | dorsal–palmar, to 50 N or 10 mm | – | **4.38 ± 0.55 neutral, 5.62 ± 0.37 supination, 5.68 ± 0.47 pronation** (printed "4,383 N/mm"; read as N/m, judgement) | abstract and quoted text |
| `kitamura2011` (10.1016/j.jhsa.2011.07.016) | 10 fresh-frozen; humerus and ulna fixed, elbow 90° | neutral, 60° pronation, 60° supination | 20 N, radius pushed palmar and dorsal | total 18.8 ± 5.4, 14.3 ± 4.1, 16.0 ± 4.1 | 2.1, 2.8, 2.5 (computed here) | abstract, numbers from text excerpt |
| `maniglio2019druj` (10.3205/19ifssh1284) | 8, aged 60–77 | neutral, 90° supination | ±15 N | total 6.8, 5.8 | 4.4, 5.2 (computed here) | conference abstract (CC BY) |
| `ferreira2020druj` (10.1186/s40634-020-00291-1) | 8 fresh-frozen, 67–77 y | neutral | about 142 N, to end of travel | dorsal 3.38 ± 0.9, volar 4.5 ± 1.8 | 42 dorsal, 32 volar (secant, computed here) | full (CC BY) |
| `lamas2023` (registered) | 12 fresh-frozen (6 M, 6 F, 74 y), **radius osteotomised, ligaments intact** | neutral | 25–100 N, "radioulnar (transverse)" | 1.41 ± 0.79 at 25 N … 4.17 ± 0.83 at 100 N | secant 17.7 → 24.0 (computed here) | full (CC BY-NC-ND) |
| `weber2023` (registered) | 40 adults (19 M, 21 F, 34 ± 8 y), in vivo ultrasound | **30° pronation**, 5 kg on the hand | – | 4.1 ± 1.08 relaxed, 1.2 ± 0.5 with FCU and ECU active | – | full (CC BY-NC) |
| `mukohara2021` (10.1186/s13018-021-02601-4) | 14 (7 M, 7 F), in vivo, electromagnetic tracking | 90° pronation | manual | total 6.00 ± 1.16 | – | full |
| `giddins2022` (10.1177/17531934211016668) | 50, uninjured side, in vivo rig | neutral | not seen | total 6.4 ± 0.8 | – | abstract |
| `yoshii2019` (10.1186/s13018-019-1237-3) | 9 men, in vivo ultrasound | pronated | 1–3 N | 0.10–0.44 | 8–14 at 1–3 N (computed here) | full |
| `jia2026` (10.1111/os.70322) | 101, in vivo skin clamps | neutral, 90° pronation, 90° supination | manual | total 13.3, 11.9, 12.4 | – | full; **the publisher's page shows it retracted** (not used) |
| `pickering2016` (10.1177/1753193415618110) | 50 adults, 10 cadavers | neutral and end ranges | not seen | less at pronation and supination | – | abstract |

Notes:
- **Corrections to the registry entries.**
  - `lamas2023`'s table row is the osteotomised control, not an intact forearm. Its load is across the joint, not dorsal–palmar.
  - `weber2023`'s 4.1 mm was measured in 30° pronation under 5 kg, not in neutral. (`r18d-wrist-druj.md` section 3 should say so.)
- **Synthesis.**
  - Pronation and supination stiffen the joint by a similar factor in every study: 1.30 and 1.28 (Orbay), 1.31 and 1.18 (Kitamura), 1.17 supination (Maniglio), computed here.
  - Neutral dorsal–palmar stiffness near the joint is about 4.4 N/mm (Orbay; Maniglio computed).
  - **(judgement)** Kitamura's 2.1 N/mm was read far from the joint (the radius pushed with the elbow fixed), and Ferreira's 32–42 N/mm is a secant to the end of travel at 142 N.
- **Adopted** (`druj_laxity::DRUJ_MEASURED`; the owner's rule that a default is the measured mean):
  - dorsal–palmar: Orbay's means, 4.38 / 5.62 / 5.68 N/mm, linear in rotation from neutral to ±60° and constant beyond. Orbay is the only study read with all three positions and a stiffness. Its angles were not seen; ±60° is Kitamura's (judgement).
  - across the joint: 17.7 N/mm, `lamas2023`'s 25 N secant. That is a lower bound (osteotomised); an intact joint, seated in the notch, is stiffer (judgement).
  - range ±8 mm (not reached).
  - linear: the toe region suggested by Lamas, Ferreira and Yoshii is not built. Its shape is poorly documented.

### 3.2 What was built (`druj_laxity.rs`, `real_elbow.rs`, `forearm_paths.rs`)

- **The coordinates.** `ForearmPaths::druj: Option<DrujLaxity>`. With the pivot, the pivot body gets two slides on the ulna, `radius_druj_dorsal` and `radius_druj_lateral`, before its two tilts. Their directions are the play's dorsal and lateral directions, square to the forearm axis in the reference pose.
- **The spring.** `DrujSpring`, a force element, holds the radius's point at the joint centre to the ulna's. Dorsal–palmar it uses k(φ) at the forearm's rotation φ; across the joint, the across stiffness. Its energy is ½ k(φ) s², and its derivative in φ gives the matching torque about the axis.
- **The coordinates in the solver.** `ElbowCoordinates::druj_slides` is included in `free()`, and `is_slide` counts the two slides. `RealElbow::druj` keeps the spring.
- **The rigs.** The slides are freed in the rigs that keep the joint: Biewener (distal ulna clamped, DRUJ kept), the hand-loaded T4h rig (Smithson), and Markolf's and Shepard's rigs (round 9, line 913). They are not freed in Kahmann's potted rig: both bones are potted, so the DRUJ cannot move, like for like.
- **Presets.** `ForearmPaths::PIVOTED_LAX` = `PIVOTED` with `DRUJ_MEASURED`. `ElbowOptions::default_forearm` builds it for the seated elbow.
- **`FOREARM_PATHS` keys:** `druj`, `pin` (the pin again), `pivoted-lax`. `pivoted` is joint round 13's pinned pivot.
- **Tests.**
  - `real_elbow_round14.rs`: two slides more on the pivot body, both free and both slides. A 1 mm slide gives the measured force: 4.38 N in neutral, 5.68 at 60° pronation, 5.62 at 60° supination, 17.7 across.
  - The druj unit test: least stiff in neutral, the slope consistent, the pronation ratio 1.25–1.35.
  - The structural tests in rounds 3 and 9 count the two slides.

### 3.3 The like-for-like tests (measured)

| Test (band) | Pinned pivot (joint round 13) | **Lax pivot (new default)** |
|---|---|---|
| T4k, Kahmann's potted rig, 60° pronation, 1,000 N (39.0–75.4) | 51.3 % | **51.4 % pass** |
| T1 in Kahmann's rig at 1,000 N (≤ 20°) | 16.7° | 16.7° pass |
| Biewener (1.5 / 0.7 / 1.6 ± 0.15) | 1.50 / 0.70 / 1.61 | 1.50 / 0.70 / 1.61 pass |
| T4h, hand-loaded, mean of 12 (44.8–70.8) | 72.2 % (T6h 8 of 12) | **70.83 % FAIL by 0.03** (T6h 10 of 12) |
| Markolf varus (7–27 %) | 23.6 % | 23.6 % pass |
| Markolf neutral (73–77) | 77.7 % FAIL | **75.8 % pass** |
| Markolf free (88–93) | 73.7 % FAIL | 73.0 % FAIL |
| Solitro intact / AOL cut (1.01–2.03 / 0.94–1.58) | 1.79 / 0.99 | 1.79 / 0.99 pass |
| Roth, slides free: secant (1.25–1.42); AB released (0.38–0.66) | 1.40; 0.64 | 1.40; 0.64 pass |
| T5m head travel, supination to pronation (R17 target 1.2–2.0) | 1.23 mm | 1.24 mm pass |
| Membrane length through rotation against `shiode2024` | pass | pass |

- **Under T4h's hand load** the membrane carries 3.8–13.0 % of the load (2.8–9.3 % pinned, against Pfaeffle's 19 %), and the TFCC 1.3–9.1 %. The radius can now shift on the ulna at the wrist, so some load reaches the ulna through the membrane.
- **The failing test functions** are the same as joint round 13's:
  - round 3: six known verdicts (T1, T2, T3, T4, T5, the valgus rigs' held cases);
  - round 4: one (Solitro with flexion free);
  - round 5: one (the closed chain);
  - round 9: T4h;
  - seating: the carrying angle and the axis distance;
  - `real_elbow`: the ignored end-of-flexion strain survey, run with `--include-ignored`.
- No verdict got worse. So `PIVOTED_LAX` is the default.

## 4. T4h (task item 4)

T4h reads 70.83 % against Smithson's 57.8 ± 13.0 % (band 44.8–70.8). It is 0.03 points over the band, so it is still a FAIL and a known model disagreement. The head's starting height was not tuned. Smithson's mounting and per-condition data stay in `data-requests.md`.

## 5. Checks

**Workspace** (measure profile, 20 min 8 s): 1,305 passed and 24 failed. Two were this round's own, fixed and re-run (`bone_strain`, 11 of 11 pass): `the_atlas_sections_match_r18f` and `the_two_kilogram_hold_matches_r18f_on_these_sections` reproduce R18f's printed numbers, which R18f computed on the atlas bones. They now read the atlas files (`BoneTexts::read_atlas`); the model's own runs read the corrected ulna (`BoneTexts::read`). That leaves **22 failing**:
- **21 as on the base** (joint round 13's 21, the same functions):
  - the three wrist-strength tests;
  - palmaris longus's fibre range;
  - supraspinatus with the fixed girdle;
  - the triceps tissue body;
  - the eleven `biomech_labs` chapter tests of the base;
  - joint round 13's four chapter numbers (held tendons, grasp, remeshing, the real elbow's moment arms).
- **1 is a chapter number this round moves**, listed for the book pass: `bone_bending_reproduces_the_worked_example`. The bone-bending lab now bends the model's ulna: the forearm's largest shaft strain is 771.6 µε where 767 is quoted (hand 8.55 mm, forearm turn 1.42°).

**Elbow suites** (`real_elbow`, rounds 3, 4, 5, 8, 9, 14 and seating, with `--include-ignored`): the same failing functions as joint round 13 (section 3.3), plus the ignored end-of-flexion strain survey, which is ignored as a known failure.

**Desktop:** `kenoma_desktop`'s tests, headless included, pass in the workspace run.

**Other checks:**
- `cargo clippy --workspace --all-targets -D warnings`: clean.
- `rustfmt --check`: clean on this round's files. The base's `elbow/seating.rs` differs and was not reformatted.
- `./book/build.sh`: built (WASM).
- Labcheck: 109 laboratories, 0 failed.
- `arm_builder --check`: passes.

**Unit tests:**
- `bone_surfaces::the_drawn_ulna_is_the_bone_the_model_uses`;
- `druj_laxity::the_joint_is_least_stiff_in_neutral_and_continuous`;
- `real_elbow_round14::the_lax_pivot_slides_on_the_ulna_at_the_measured_stiffness`.

## 6. For the owner

1. **The ulnar head is not reshaped.** Like for like, its dome-to-styloid relation is inside the three CT heads' range (section 2). The variance stays +1.08 mm against −0.77 mm.
   - The remaining excess goes with the lunate's place: the atlas lunate sits 2–4 mm further from the ulnar head than the CT lunates at the same variance.
   - The next step would be a joint re-seat of the carpus and ulna against the three wrists' lunate–ulna relation. Joint round 13's carpus re-seat at 3.88 mm did not converge, so it needs a new formulation. Approve?
2. **The DRUJ's across-joint stiffness** is `lamas2023`'s osteotomised 17.7 N/mm, a lower bound. An intact-joint measurement is wanted (`data-requests.md`: Nishiwaki 2005, Nakamura 2021, and Orbay 2021's full text, to settle its units and angles).
3. **The DRUJ spring is linear.** A toe region (2–3 mm per side at 3–5 N/mm, stiffening to tens of N/mm by 100 N) is suggested by Lamas, Ferreira and Yoshii, but its shape is not documented well enough to build.
4. **T4h** stays a known disagreement until Smithson's rig is known.

## Sources

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| Registered | `andreassen2026data`, `andreassen2026`, `bodyparts3d-2009`, `lamas2023`, `weber2023`, `stuart2000`, `biewener2019`, `kahmann2023`, `smithson2021`, `markolf1998`, `solitro2021`, `roth2021`, `shiode2024`, `pfaeffle2005` | as registered | – | as registry |
| `orbay2021` | Orbay JL et al. (2021). J Hand Surg Am | 10.1016/j.jhsa.2020.12.014 | closed | abstract and quoted text |
| `kitamura2011` | Kitamura T et al. (2011). J Hand Surg Am 36 | 10.1016/j.jhsa.2011.07.016 | closed | abstract |
| `maniglio2019druj` | Maniglio M et al. (2019), IFSSH congress abstract; (2021) J Wrist Surg | 10.3205/19ifssh1284; 10.1055/s-0041-1726309 | CC BY (abstract) | abstract |
| `ferreira2020druj` | Ferreira et al. (2020). J Exp Orthop 7 | 10.1186/s40634-020-00291-1 | CC BY | full |
| `mukohara2021` | Mukohara S et al. (2021). J Orthop Surg Res 16 | 10.1186/s13018-021-02601-4 | CC BY | full |
| `giddins2022` | Giddins G et al. (2022). J Hand Surg Eur | 10.1177/17531934211016668 | closed | abstract |
| `yoshii2019` | Yoshii Y et al. (2019). J Orthop Surg Res 14 | 10.1186/s13018-019-1237-3 | CC BY | full |
| `pickering2016` | Pickering GT et al. (2016). J Hand Surg Eur | 10.1177/1753193415618110 | closed | abstract |
| `jia2026` | Jia et al. (2026). Orthop Surg | 10.1111/os.70322 | CC BY-NC-ND | full; shown as retracted, not used |

The ids above are proposals for the registry; the registry was not edited.
