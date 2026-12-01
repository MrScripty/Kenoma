# Joint round J28: a measured ulna, staged

Written on 2026-12-01 by joint round J28, on branch `worktree-agent-a037cb86a52a53ff0`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `3b6b5f0a` (J27 and H2v merged).

**Build and timing.** Own `target/`, `measure` profile only; `nice -n 10`, `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads; one build, test or run at a time (the shared-machine rules of 2026-12-01). Power was 45 W, under contention, so no wall times are compared. No helper was used.

**Labels.**
- **Measured**: a published measurement, or a reading made here on the MULTIS CT bones (`tools/research/j28/`), with its registry id.
- **Derived**: arithmetic here.
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- Unlabelled numbers are the model's own output, from the tests named. **"Off"** is the committed model (the toggle off; J27's model); **"on"** is the variant `measured-ulna` (the toggle on).

**Words.**
- **Diaphysis**: the shaft of a long bone. **b2'**: the angle between the flexion axis's medial end and the ulna's diaphysis (J27; `bottlang2000`'s 94.6 ± 3.8°). Over 90° means the shaft runs into valgus (away from the body).
- **Forearm axis**: the line the radius turns about, from the radial head's centre to the ulnar head's.
- **Valgus / varus**: the forearm angled away from / towards the body.
- **PRUJ / DRUJ**: the proximal / distal radio-ulnar joint, where the radius meets the ulna near the elbow / at the wrist.
- **Fault pass**: a measured check that passes only because of a modelling fault (owner, 2026-11-29). It does not count.

## Summary

1. **Where the atlas ulna differs (measured).** `tools/research/j28/ulna_profile.py` read the whole ulna in the frontal plane of the flexion axis on the nine MULTIS donors (`multis-simtk`; 4 F, 44–62 y; 5 M, 39–65 y; sexes equal) and on the seated atlas.
   - **The notch is the donors'; the forearm below it is not.** The atlas radial head stands 20.6 mm lateral of the trochlear groove (donors 19.9 ± 2.8). From just below the coronoid the atlas shaft lies 16.3° into varus of the donors' (10–25 % of its length, −3.8 SD), 13.9° over 25–50 %, 9.6° over 50–75 % and 6.6° over 75–90 %. Its ulnar head lies 10.9 mm medial of the groove (donors 33.3 ± 18.3 mm lateral).
   - **The radius goes with it.** Read signed, the forearm axis lies **81.9°** from the flexion axis's medial end, against **93.65 ± 4.73°** (F 96.65, M 90.66). The ulna's diaphysis and the forearm axis differ by 1.2° on the atlas and 1.8 ± 1.2° on the donors. So the whole atlas forearm leans about 12° into varus below the coronoid.
2. **A fault pass found and corrected.** J26's `forearm_axis_against_the_flexion_axis_multis_j26` read that angle unsigned (the larger of it and its supplement). The atlas's 82.75° read as 97.25° and passed J26's 95.45 ± 1.95°. Read signed on the same donors and axes the band is 93.65 ± 4.73° (two men's forearms run into varus, 84.2° and 86.8°, which the unsigned reading folded and narrowed). **The default now fails it at 82.75° (−2.3 SD)**, counted; the distance part still passes (−0.33 mm).
3. **The two candidates (task 1; section 2).** (a) The mean-bones ulna in the atlas arm: an ulna 9.6 mm longer than the atlas's beside the atlas radius (ulna − radius 27.2 against 17.4 ± 2.5 mm, +3.9 SD), a notch sized for the mean trochlea (groove 10.0 mm) on the atlas's (8.3 mm), the atlas radius with no rule to place it, and every joint fit to redo. (b) The atlas ulna with its shaft turned: the notch, the coronoid, the olecranon, the seat and the cartilage untouched; the DRUJ, the carpus and the membrane carried exactly. **Recommended and built: (b).** (a) was not built: it is the stage-4a work over again, for a hybrid that the set's replacement removes.
4. **Built, staged, off (section 3).** `[ulna_shape]` in `spec.toml` (`on = false`), `crates/arm_builder/src/ulna_shape.rs`, the variant **`measured-ulna`**. Every point of the ulna turns about an axis through the capitellum's centre, square to the ulna's diaphysis and the flexion axis, by a share rising smoothly over 12.5–25 % of its length; the radius and hand turn rigidly by **10.10°** (derived: the turn that brings the diaphysis to the donors' 95.47°, one secant step from 12.38°). The builder carries every other surface and landmark through the mean-bones machinery. With the toggle off `arm_builder --check` passes: the committed files are unchanged.
   - **On, it reads like the donors:** the diaphysis 95.18° (builder 95.3°; −0.1 SD), every shaft segment within 1.3 SD, the forearm axis 93.27° (−0.1 SD), the ulnar head 35.9 mm lateral (+0.1 SD).
   - **Its cost:** turning about the capitellum's centre moves the radial head 2.9 mm laterally (23.4 mm, +1.2 SD), away from the ulna's radial notch: the bones' least gap there is 4.09 mm against 0.60 ± 0.43 (2.05 mm on the atlas). The hand moves 44 mm laterally.
5. **Verdict changes, off → on (section 4).**
   - **Measured checks that now pass:** `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27` (84.00° → **95.26°**), `forearm_axis_against_the_flexion_axis_multis_j26` (signed; 82.75° → **93.67°**), `carrying_angle_against_van_roy` (ignored; seated −1.9° → **8.8°**, band 6.4–21.9°; atlas elbow −2.6° → 7.4°).
   - **Measured readings that move but keep their verdict:** Kahmann 65.3 → **51.1 %** (invalid both: contacts past the law's bound); Smithson 76.6 → **78.1 %** (FAIL both; T6h 8 of 12 both); Markolf held 67.7 → 69.3 %, free 80.6 → 83.9 % (FAIL both, nearer), varus membrane 51.9 → **55.7 %** (51–54 measured, now outside); Roth released 0.72 → 0.68 N·m/° (FAIL, invalid both); Solitro's secant at 2 N·m 0.48 → 0.35 (pass; the rig invalid both); Geyer 4.68 → 4.53 mm (FAIL both); `kim2011` 0.60 → 0.57 mm (FAIL both); `eckstein1993` 56.1–61.3 % (pass both); Pfaeffle at 90° 20.5 % both; Shepard 92 → 91 N; the olecranon's stop −1.4° → −1.2° (pass both); the curl's overlap 25.96 → 25.84 % (FAIL both).
   - **Readings that newly fail:** T2h now fails at 30° as well as 0°; `t2_rotation_sweep_of_the_dish` finds **no rest pose** with the default play at 30°, +45°; the printed `baeyens2006` mark at 80 N (1.76 → 1.62 mm). Murray's biceps peak (105° → 106°), Ettema's lines, the triceps against Murray Fig. 5, anconeus and `schmidt2019` keep their verdicts.
   - **The workspace:** off **1,566 passed, 55 failed, 149 ignored**; on 1,527 / 94 / 149: 2 newly pass (the two above), 41 newly fail: 28 quote the model's own numbers (re-pin on adoption), 2 check a lab's layout, 5 read the atlas bones' OBJ files (not valid on the variant), 2 are internal checks written for the atlas build, 2 are carried constructions (a nerve station 75 mm from the epicondyle; the LUCL's contact with the radius), and 2 are behaviour, **not traced**: the shoulder's held arm strays 5.75° and the lab's weight curl stops at 0.02 s with the muscles 8.3 N·m short.
6. **Tissue (task 4).** `arm.json`, `elbow.json` and `tissue.json` are unchanged with the toggle off (`arm_builder --check`, `--volume --check`). The variant does not rebuild the tissue. Tissue round 22 is not affected.
7. **The mean-bones variant** builds and `collect_fits.py --check` passes after the shared builder code was generalised.
8. **Recommendation (judged): keep it staged; do not make it the default now.** It removes the counted ulnar failure, the newly found fault pass and the carrying angle's failure, by measurement. But it opens the proximal radio-ulnar joint, worsens Smithson's share and the varus membrane share, loses a rest pose and stops the lab's weight curl, and its default swap needs some 30 quotes re-pinned and the tissue rebuilt. The mean bones read the donors' angle without the PRUJ cost; the swap belongs with them, as the lead decided. **No owner question**; one lead question (section 8).

## 1. Where the atlas ulna differs (measured)

### 1.1 Method

Script: `tools/research/j28/ulna_profile.py` (about a minute):

```
.tools/seg-env/bin/python -I tools/research/j28/ulna_profile.py <root> [--variant=<name>:<variant dir>] [--write]
```

Inputs: the own-mesh stage 1 bone surfaces and landmarks (no scan read), J26's per-donor flexion axes (the model's construction) and capitellum centres, and for the atlas BodyParts3D's bones seated by `elbow-seated.json`. A variant's bones are read from its `fit-inputs/world` and its own seat. Outputs: `out_ulna_profile.txt`, `out_ulna_profile.json`.

| Reading | Rule |
|---|---|
| Frame | L, the flexion axis, pointing laterally; the lateral coordinate is the distance along L from the trochlear groove's centre (R24a's groove). Flexion turns about L, so the donors' differing flexion in the CT does not enter. |
| Segments | J27's `shaft_line` (2 mm sections square to the ulna's principal axis, centroids, a fitted line) over 10–25, 25–50, 50–75, 75–90 and 25–75 % of the ulna's length below its proximal end; the angle is the flexion axis's medial end against the line's distal direction (J27's b2'). |
| Forearm axis | R52a's: the radial head's wall centre to the ulnar head's centre, signed as above (J26 read it unsigned). |
| Proximal | the capitellum's centre against the groove and the radial head's centre; the least bone distance from the radius's proximal 25 mm to the ulna (rough: the PRUJ's space). |

### 1.2 Per donor and the atlas

| Donor | Sex | Age | 10–25 % | 25–50 % | 50–75 % | 75–90 % | 25–75 % (b2') | Forearm axis | Radial head lat (mm) | Ulnar head lat (mm) |
|---|---|---|---|---|---|---|---|---|---|---|
| 004 | F | 56 | 112.26 | 102.70 | 96.27 | 99.46 | 98.88 | 95.77 | +18.29 | +38.18 |
| 005 | M | 65 | 110.93 | 96.53 | 91.33 | 96.07 | 93.61 | 92.32 | +18.46 | +27.51 |
| 006 | M | 55 | 113.02 | 96.63 | 93.69 | 101.05 | 94.58 | 93.22 | +20.66 | +32.93 |
| 007 | F | 55 | 110.87 | 100.24 | 95.48 | 97.64 | 97.32 | 95.78 | +16.11 | +36.43 |
| 008 | F | 62 | 111.58 | 100.17 | 96.60 | 102.72 | 97.55 | 97.12 | +20.54 | +51.51 |
| 009 | M | 44 | 102.25 | 89.26 | 84.80 | 89.14 | 86.58 | 84.20 | +22.84 | −2.35 |
| 010 | F | 44 | 113.76 | 101.06 | 96.99 | 102.66 | 98.32 | 97.91 | +17.15 | +44.27 |
| 011 | M | 46 | 108.97 | 101.85 | 98.26 | 101.25 | 99.82 | 96.76 | +23.11 | +52.26 |
| 012 | M | 39 | 102.49 | 93.86 | 87.12 | 90.82 | 89.96 | 86.81 | +24.16 | +9.64 |
| **Atlas (seated)** | – | – | **93.56** | **84.39** | **84.05** | **91.58** | **83.09** | **81.87** | +20.56 | **−10.92** |
| **`measured-ulna`** | – | – | 104.24 | 97.57 | 95.65 | 103.43 | 95.18 | 93.27 | +23.43 | +35.87 |

### 1.3 Pooled (sexes equal)

| Reading | Donors: mean ± SD [F; M] | Atlas | `measured-ulna` |
|---|---|---|---|
| Segment 10–25 % | 109.82 ± 4.26 [112.12; 107.53] | 93.56 (−3.8 SD) | 104.24 (−1.3) |
| Segment 25–50 % | 98.33 ± 4.31 | 84.39 (−3.2) | 97.57 (−0.2) |
| Segment 50–75 % | 93.69 ± 4.63 | 84.05 (−2.1) | 95.65 (+0.4) |
| Segment 75–90 % | 98.14 ± 5.01 | 91.58 (−1.3) | 103.43 (+1.1) |
| **b2' (25–75 %)** | **95.47 ± 4.39** [98.02; 92.91] | 83.09 (−2.8) | **95.18 (−0.1)** |
| Groove to the ulnar head | 98.05 ± 4.28 | 87.35 (−2.5) | 98.75 (+0.2) |
| **Forearm axis, signed** | **93.65 ± 4.73** [96.65; 90.66] | **81.87 (−2.5)** | **93.27 (−0.1)** |
| b2' less the forearm axis | 1.81 ± 1.19 | 1.22 (−0.5) | 1.90 (+0.1) |
| Radial head lateral of the groove (mm) | 19.93 ± 2.84 | 20.56 (+0.2) | 23.43 (+1.2) |
| Ulnar head lateral of the groove (mm) | 33.30 ± 18.27 | −10.92 (−2.4) | 35.87 (+0.1) |
| Capitellum's centre lateral of the groove (mm) | 19.81 ± 3.06 | 22.45 (+0.9) | 22.45 (+0.9) |
| Capitellum's centre lateral of the radial head's (mm) | −0.12 ± 1.12 | +1.89 (+1.8) | −0.98 (−0.8) |
| PRUJ least bone distance (mm, rough) | 0.60 ± 0.43 [0.57; 0.63] | 2.05 (+3.3) | **4.09 (+8.0)** |

**Reading (judged).**
- **The notch and the radial head's place are the donors'**; the varus starts below the coronoid and reaches the wrist. The ulna's diaphysis and the forearm axis lie as close together on the atlas as on the donors, so the radius does not compensate: the atlas forearm as a whole leans 12° in.
- **The proximal shaft differs most** (16° over 10–25 %, the donors' strongest valgus angulation), so a reshape belongs there.
- **The atlas's capitellum stands 2.6 mm further lateral of the groove than the donors' mean (+0.9 SD).** No rigid turn of the forearm can keep both its relation to the capitellum and its relation to the ulna's radial notch: one of them pays.

## 2. The two candidates (task 1)

| | (a) the mean-bones ulna in the atlas arm | (b) the atlas ulna, its shaft turned (**built**) |
|---|---|---|
| The notch and the DRUJ | The mean notch fits the mean trochlea (groove 10.0 mm); the atlas's is 8.27 mm (−1.5 SD), so the notch's fit, the seat and the cartilage map change. The mean ulnar head against the atlas radius's sigmoid notch: not fitted. | The notch, the coronoid and the olecranon are untouched (the turn starts at 12.5 %; the ulna within 4 mm of the humerus ends at 12.4 %). The seat is solved again on the same notch points (0.69 mm spread, 0.70 before). The ulnar head and the radius turn together: the DRUJ and the carpus are carried exactly. |
| Lengths | Ulna 264.7 mm beside the atlas radius 237.5 mm: ulna − radius 27.2 against 17.44 ± 2.53 mm (+3.9 SD), unless scaled. | The atlas's lengths and joint round 13's measured variance. |
| Muscle attachments | Contact-found attachments move with a mixed map; `sites.rs`'s landmark-placed sites would need a mixed `atlas`/`mean` column. | Contact-found attachments move with the bone (the blend); `sites.rs`'s sites are placed on the atlas column and carried (`Atlas::on_reshaped`). The olecranon's sites (triceps) do not move. |
| The membrane and the radius | The atlas radius has no rule to sit on the mean ulna; stage 3 placed both forearm bones by the donors' placements against the mean humerus. | The radius turns with the ulna's shaft about the capitellum's centre; the membrane's attachments are carried. |
| The atlas radius | Inconsistent (a mean ulna beside an atlas radius). | Consistent: both atlas bones, the same turn. |
| Effort against the own-mesh plan | The stage-4a re-fits again (DRUJ, olecranon, membrane, carpus, joint fit), for a hybrid the set's replacement removes. | Code plus five spec numbers; nothing re-fitted. Removed with the set. |
| What it does not fix | – | The atlas proximal ulna's own faults (olecranon −3.9 SD, coronoid +3.8 SD; stage 3), which joint round 16's extension patches. |

**Recommendation (judged): (b).** It changes only what the measurement says is wrong, keeps every measured fit at the joints, and costs no re-fits. (a) was not built: it is not cheap, and it would mix bones the set's replacement will replace together.

## 3. The build (task 1)

### 3.1 The rule

`crates/arm_builder/src/ulna_shape.rs` (constructed; numbers from `tools/research/j28/reshape.py`, `spec.toml` `[ulna_shape]`):

- **The turn's axis and centre.** Through the capitellum's centre C, square to the ulna's diaphysis u and the flexion axis L (k = u × L), from the default seat. A turn about C keeps the radial head's dish on the capitellum and C against the forearm axis (R52a's +0.33 / +0.68 mm, held by J25's seat), because both move rigidly about C.
- **Its size: 10.10°** (derived). The donors' mean b2' less the atlas's by the same rule is 12.38°; built, that read 97.75° (script) and 97.8° (builder), because the ulna as built is extended at the olecranon and shortened at the head (joint rounds 13 and 16) and J25's seat, solved again, turned the ulna 1.1° further. One secant step: 12.38 − 2.28 = 10.10°, which reads 95.18° and 95.3°.
- **The ulna.** Each point turns by w(s) × 10.10°, s its distance below C along the ulna's long axis, w the quintic smoothstep (zero first and second derivatives at both ends) over **12.5–25 %** of its length (19.4–51.3 mm below C; judged: from the notch's lowest point to J27's diaphysis window).
- **The radius and the hand** turn rigidly by the whole turn; **the humerus** stays.
- **Frame.** The numbers are in the builder's world frame of the bones as drawn: the default seat pulled back, since the builder reshapes the bones before it seats the elbow.

### 3.2 How the builder carries it

`MeanBones::from_maps` (new, `crates/arm_builder/src/mean_bones.rs`) takes each bone's surface as the builder has it and where each vertex goes; the rest is own-mesh stage 3's machinery: every other surface and landmark is carried by the bones' blended moves, the hand rigidly, the thorax fixed. Changes made for it, each checked unchanged on the atlas (`--check`) and on the mean bones (`collect_fits.py --check`):
- `mean_bones::Kind` (`Mean`, `Reshaped`) and optional re-fits; the mean bones' window scaling and lateral crest are applied only to them (the reshaped ulna keeps the atlas humerus);
- `Atlas::with_bones` carries each landmark from the bone as built (the ulna's corrections first); `Atlas::landmark` does not apply them twice;
- `sites.rs` reads the atlas column on the reshaped bones and carries it (`Atlas::on_reshaped`);
- `prepared_atlas` applies the reshape after the ulna's corrections (`[ulna_shape] on`); `variants.toml` `ulna_shape = true`;
- the seated elbow's DRUJ, olecranon and membrane files are carried from the atlas's seat through the reshape onto the variant's seat. They describe joints that move rigidly (the DRUJ and the membrane's radial and distal-ulnar ends with the turned forearm; the olecranon untouched), so carrying is exact, not an approximation.
- New unit test `ulna_shape::tests::the_notch_stays_and_the_shaft_turns_with_the_radius`.

### 3.3 The seat on the reshaped ulna

| | Atlas (committed) | `measured-ulna` |
|---|---|---|
| Seat: ulna moved / turned | 3.06 mm / 0.95° | 3.08 mm / 1.49° |
| Notch points' spread about their mean | 0.70 mm | 0.69 mm |
| C against the forearm axis | +0.33 / +0.68 mm | +0.33 / +0.68 mm |
| The radius's slide to meet the capitellum | 1.16 mm | 0.64 mm |
| b1 / b2' / carrying angle between the diaphyses | 86.7° / 84.0° / −2.7° | 86.7° / 95.3° / **+8.5°** |

## 4. The measured checks, off and on (task 2)

Runs: `tools/research/j28/runs.sh off|on` (the workspace; the joint suites' ignored rigs with `FOREARM_VARIANT=9`; the seating and Murray checks with their output). "On" copies the variant's files over the committed ones and restores them from git afterwards (as `tools/research/ownmesh3/variant_tests.sh`, now `VARIANT=`-aware, does). The tissue stays the committed one, so tissue tests on the "on" run are not valid for the variant. Logs not committed.

| Check (band) | Off | **On** | Verdict |
|---|---|---|---|
| `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27` (87.0–102.2°) | 84.00° FAIL | **95.26°** | **FAIL → pass** |
| Carrying angle between the diaphyses (Bottlang 8.5°, donors 10.28 ± 5.42°) | −2.72° | +8.54° | printed |
| `carrying_angle_against_van_roy` (ignored; 6.4–21.9°) | −1.9° seated, −2.6° atlas | **8.8°** seated, 7.4° atlas | **FAIL → pass** |
| `flexion_axis_against_the_humeral_diaphysis_bottlang_j27` (81.1–91.1°) | 86.72° | 86.72° | pass both |
| `flexion_axis_against_the_humeral_shaft_bottlang` (81.1–91.1°) | 92.0° | 91.9° | FAIL both |
| `forearm_axis_against_the_flexion_axis_multis_j26`, signed (88.92–98.38°; −1.91–1.97 mm) | 82.75°, −0.33 mm | **93.67°**, −0.33 mm | **FAIL → pass** (pass before J28's correction: a fault pass) |
| `forearm_axis_against_the_flexion_axis_veeger_nikooyan` (ignored, unsigned) | 97.3° | 93.7° | FAIL both |
| `capitellum_centre_against_the_forearm_axis_r52a` | +0.33 / +0.68 mm | +0.33 / +0.68 mm | pass both |
| `radiocapitellar_gap_at_rest_against_lee` (≤ 0.55 mm) | 0.47 mm | 0.45 mm | pass both |
| T5m `kim2011`, default play, 0 / 10 N (0.61–1.73 mm) | 0.41 / 0.60 | 0.41 / 0.57 | FAIL both |
| T5m `baeyens2006` at 80 N, printed (1.72–2.20) | 1.76 pass | 1.62 FAIL | printed mark changes; the test fails both |
| T5 head travel, play-j24 (1.5–2.5; `baeyens2006`) | 0.41 | 0.41 | FAIL both |
| T5 `geyer2025`, supination − pronation | 4.68 mm (rigid 4.63) | 4.53 (rigid 4.33) | FAIL both |
| `schmidt2019`, the biceps's supination lever | pass | pass | pass both |
| `forearm_rotation_moment_arms_compared_with_measurements` | pass | pass | pass both |
| DRUJ: `druj_path_through_rotation`, `druj_contact_through_rotation`, `druj_contact_under_one_rotator`, `the_ulnar_head_glides_dorsally_…` | pass | pass | pass both |
| Wrist: `carpus_round4/5/6` Loren's ECU/FCU levers, `wrist_strength_*`, Delp | fail | fail | unchanged |
| Wrist: `joint_round20` carpal and DRUJ spaces | fail | fail (reads the atlas radius as drawn: not valid on the variant) | unchanged |
| T4h `smithson2021` (44.8–70.8 %) | 76.6 % | **78.1 %** | FAIL both, worse |
| T6h ulnar areas (44–110 mm²) | 8 of 12 | 8 of 12 | unchanged |
| T2h (pronated radial area larger) | FAIL at 0° | FAIL at 0° and 30° | worse |
| T4k `kahmann2023`, 60°, 1,000 N (39.0–75.4 %) | 65.3 %, invalid (radial head 60.6 %, olecranon 54.0 % > 25 %) | **51.1 %**, invalid (humeroulnar 27.5 %, radial head 53.0 %, olecranon 44.5 %) | FAIL both; nearer Kahmann's 57.2 % |
| Markolf varus: proximal-radius share (7–27 %); membrane (51–54 %) | 21.3 %; 51.9 % (invalid) | 17.5 %; **55.7 %** (invalid) | membrane now outside |
| Markolf held (73–77 %) / free (88.2–93 %) | 67.7 / 80.6 % | 69.3 / 83.9 % | FAIL both, nearer |
| Markolf free: the membrane (4.0–9 %) | 10.5 % | 9.8 % | nearer |
| Roth, slides free: intact / released secant (1.25–1.42 / 0.38–0.66) | 1.34 / 0.72, invalid | 1.34 / 0.68, invalid | FAIL both (validity) |
| Solitro, capsule + LCL: intact; AOL cut; secant at 2 N·m (≤ 0.41) | 1.53; 0.79; 0.48, invalid | 1.46; 0.79; **0.35**, invalid | FAIL both (validity) |
| T3o `eckstein1993`, 1,280 N (55–80 %) | 56.1–61.3 % | 56.1–61.3 % | pass both |
| Pfaeffle (`pfaeffle2005`, like for like): membrane at 90° / straight (19 %) | 20.5 / 10.8 % | 20.5 / 11.5 % | printed |
| Shepard's gap (89 N) | 92 N | 91 N | printed |
| Radial head under 40 N (`biewener2019`) | 1.47 / 0.68 / 1.60 mm | 1.48 / 0.70 / 1.59 mm | pass both |
| The olecranon's stop (beyond −0.8°) | −1.4° | −1.2° | pass both |
| `t2_rotation_sweep_of_the_dish` | pass | **no rest pose** (default play, 30°, +45°) | **pass → FAIL** |
| Murray 2002, the elbow's levers (`atlas_arm`) | biceps long peaks at 105° FAIL | 106° FAIL | FAIL both |
| Ettema's lines (`atlas_forearm`; ECRB 4.58 → 4.64 mm at 60°, BR 76.8 → 78.2 mm at 110°) | 4 lines fail | the same 4 fail | unchanged |
| The triceps against Murray Fig. 5 | pass | pass | pass both |
| Anconeus (`forearm_and_wrist_muscles_act_as_anatomy_says`) | pass | pass | pass both |
| The curl (2 kg, atlas elbow; overlap ≤ 25 %) | 25.96 % | 25.84 % (the elbow rebuilt on the reshaped bones) | FAIL both |
| The relaxed elbow's rest (`wiegner1986` 73 ± 10°) | 51.3° | 52.3° | FAIL both |

**The 41 workspace tests that newly fail on** (messages from `failure_messages.py`):
- **Quotes of the model's own numbers (28; re-pin on adoption, with a comment):** `biomech_labs` `arm.rs` ×3 (the elbow and wrist strength steps, the worked example), `arm_catchup` ×4, `arm_nerves` ×2, `arm_part` ×7 (`joint_levers_reproduces_…`, `joint_levers_steps_…`, `fit_to_person_*` ×3, `scaling_keeps_…` 78.2 against 76.9 mm, `the_tendons_and_forces_…`), `joints.rs` ×6 (the real-elbow labs, bundle strains, a pinned varus opening), `joints_ct_fit` (the built ulna's length), `atlas_forearm::three_forearm_extensors_elbow_levers_are_the_models_own`, `nerves` ×2 (the bed's round-1 and R23a reproductions), `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_*` ×2 (pinned activations and fibre work).
- **A lab's layout (2):** `arm.rs::whole_arm_stays_in_view_…` (the arm behind the trunk), `arm_part::joint_levers_lays_its_chart_out_for_a_phone` (a pinned label).
- **Not valid on the variant (5):** `bone_surfaces::the_drawn_ulna_is_the_bone_the_model_uses` and `labs::skeleton::bones` (read the atlas OBJs), `bone_strain` ×3 (atlas OBJ sections; R18f's windows).
- **Internal checks written for the atlas build (2):** `carpus::the_joint_centres_…` (the thumb ray's seated rotation is the identity there), `real_elbow::flexion_moment_arms_match_the_hinged_arm` (FCU at 100° 2.0 mm from the hinged arm), as on the mean bones.
- **Carried constructions (2):** `nerves::the_corrected_landmarks_…` (the FDS arcade no longer 75 mm from the medial epicondyle) and `ligament_solids::every_contact_point_…` (the LUCL never meets the radius: the radial head moved 2.9 mm).
- **Behaviour (2, not traced):** `atlas_shoulder::tendons_reckoned_at_slack_length_…` (strayed 5.75°) and `biomech_labs` `arm.rs::weight_curl_gives_the_numbers_its_chapter_quotes` (**the lab's curl stops at 0.02 s, the muscles 8.3 N·m short**).
- **In the rigs' run (1 more):** `real_elbow_round3::t2_rotation_sweep_of_the_dish` (no rest pose).

## 5. The tissue (task 4)

`arm.json`, `elbow.json` and `tissue.json` are **unchanged** with the toggle off: `arm_builder --check` and `arm_builder --volume --check` pass. The variant writes its own `arm.json`, `elbow.json`, `elbow-seated.json`, ligaments, cartilage and contact files into `models/arm/variants/measured-ulna/` (not committed) and does not rebuild the tissue. Adopting it would change `tissue.json` and `tissue-forearm.json` (the forearm's muscle surfaces are carried 44 mm at the wrist). Tissue round 22's curls on the current default are not affected.

## 6. The variants (task 3)

- `KENOMA_VARIANTS=mean-bones arm_builder --variants`: builds; `python3 -I tools/research/ownmesh4/collect_fits.py --check`: passes (exit 0) after the shared builder code was generalised.
- `KENOMA_VARIANTS=measured-ulna arm_builder --variants`: builds (about three minutes).

## 7. Checks

- **Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, `-j 2`, 4 test threads, 45 W, shared), the committed model with J28's changes: **1,566 passed, 55 failed, 149 ignored**. J27 gave 1,560 / 54 / 149 before H2v's merge; this round adds one pass (`ulna_shape::tests::the_notch_stays_and_the_shaft_turns_with_the_radius`) and turns one pass into a failure (`real_elbow_seating::forearm_axis_against_the_flexion_axis_multis_j26`, the fault pass), so the rest (+6 passes) are H2v's and the base's; not traced by name, as no base run was made.
  - **The 55 failures:** the J26 check (intended), J27's `ulnar_diaphysis_…` and `flexion_axis_against_the_humeral_shaft_bottlang`, and the kinds J27 listed for the same reasons (T4k's validity, the curl at 25.96 %, LG1's three, the relaxed elbow's rest at 51.3°, the strength, wrist, hand, tissue, nerve and lab tests of other lanes).
- **The variant's run** (section 4): 1,527 / 94 / 149.
- **clippy** (`arm_builder`, `biomech_arm`, `biomech_labs`, all targets, `-D warnings`): clean. rustfmt: the new and touched code is formatted; the diffs it still reports (`seating.rs`, `muscles.rs`, `elbow_levers.rs`, `real_elbow_round9.rs`) are the base's.
- **The builder.** `arm_builder --check` and `arm_builder --volume --check`: both pass; every committed output is byte for byte unchanged.
- **The variants.** mean-bones builds and `collect_fits.py --check` passes; measured-ulna builds.
- `python3 tools/book/sources.py check`: 2,642 sources ok (the six `[ulna_shape]` values registered in `models/arm/register/arm.toml`).
- `./book/build.sh`: built, with its usual warnings (the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs were not touched.

## 8. Recommendation and questions

- **On making it the default (judged): not now.** The measured ulna answers three measured checks the atlas fails (the ulna's diaphysis, the signed forearm axis, the carrying angle) and moves Kahmann's and Markolf's shares towards their bands. Against it: the radial head stands 4.1 mm off the ulna's radial notch (donors 0.6 ± 0.4 mm), Smithson's share and the varus membrane share get worse, one rotation-sweep posture finds no rest, and the lab's weight curl stops; adoption also needs about 30 quotes re-pinned, the tissue rebuilt and the curl re-run. The mean-bones variant reads the donors' angle with its own radius and humerus, so it has no PRUJ cost. As the lead decided, the default swap goes with the set; until then `measured-ulna` stands beside the default as the measured carrying angle's reference.
- **For the lead (genuine):** before any adoption of either variant, trace why the lab's weight curl (`biomech_labs` `arm.rs`) stops on the reshaped arm with the muscles 8.3 N·m short, and the lost rest pose in the dish's rotation sweep. Both may be the 44 mm the hand moved, which changes every path crossing the elbow; neither was traced this round.
- **The pivot (recorded, not asked):** no rigid turn keeps both the radial head's relation to the capitellum (R52a, measured) and its place in the ulna's radial notch, because the atlas capitellum stands 2.6 mm further lateral of the groove than the donors' mean. The turn about C keeps the measured one. A PRUJ measurement by sex would settle it (data request).
- **No owner question**: J27's question was answered by the lead (staged, off; the swap with the set).

## 9. Data requests (`data-requests.md` 1.J28, listed, never sent)

- A CT study of the proximal radio-ulnar joint, by sex: the radial head's centre against the ulna's radial notch and against the capitellum, in the frontal plane of the flexion axis (literature search). It would set the reshape's centre.
- A CT study of the ulna's frontal-plane centreline (the proximal shaft's valgus angulation below the coronoid) in both sexes, more than nine arms (J27's request, widened: it would set the band and the size of the turn from more than nine arms).
- `vanroy2005` full text: the carrying angle's landmarks, to read the model's shoulder–elbow–wrist line like for like.

## Sources

No new registry entries.

| Id | Read | Used for |
|---|---|---|
| `multis-simtk`, `schimmoeller2020` | data, via own-mesh stage 1 | the donors' ulnae, radii and humeri |
| `bottlang2000` | as registered (J27: full) | b2', the carrying angle between the diaphyses |
| `vanroy2005` | as registered (abstract) | the carrying angle, sexes equal |
| `bodyparts3d-2009` | as registered | the atlas bones |
| `smithson2021`, `kahmann2023`, `markolf1998`, `markolf2000`, `shepard2001jbjs`, `shepard2001jor`, `roth2021`, `solitro2021`, `eckstein1993`, `pfaeffle2005`, `kim2011`, `baeyens2006`, `geyer2025`, `schmidt2019`, `biewener2019`, `cdc-normal-rom`, `murray2002`, `ettema1998`, `wiegner1986` | as registered | the re-runs |
