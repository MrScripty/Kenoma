# Defaults round D1: the shaft rims and the capsule's humeral ends on by default

Written on 2026-12-01 by defaults round D1, on branch `worktree-agent-a9ceb0d854d921e30`, fast-forwarded to `feature/accurate-arm-baseline` at `9bd13e9c` (tissue round T24 merged).

**Build and timing.**
- Own `target/`, `measure` profile only, with `--features biomech/parallel` as tissue round T24 ran the workspace.
- `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads.
- One build or test at a time (the shared-machine rules of 2026-12-01).
- Power 45 W, under contention, so no wall times are given.
- No helper was used.

**The lead's decisions.** Tissue round T24 has merged, so two staged changes become the default. Each changed no verdict when tested alone (own-mesh stages 6 and 7):
1. `[shaft_rims]` on (own-mesh stage 6, blocker 2): a path that would touch a shaft wrap beyond its end passes over the end's rim.
2. The `capsule` stage of `[shoulder_sites]` on (own-mesh stage 7): the capsule's six humeral ends are placed on the head frame. `head`, `origins` and `shaft` stay off.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes, which a chapter, lab or regression window pins.
- Unlabelled numbers are the model's output, from the logs named.

**Words.**
- **Shaft wrap**: a cylinder of finite length that stands for a bone's shaft, which a muscle's path winds round. Its **rim** is the circle where its side meets an end.
- **Head frame**: the humeral head's own sphere, the axis through the middle of its cartilage (the **articular axis**), and the **articular margin**, the cartilage's edge, 76° from that axis (`zhang2023-humerus`). A **clock** gives a position round the head: 12 is superior and 3 anterior.
- **Sheet factor**: the one number the builder multiplies the capsule lines' cross-sections by, so that the capsule holds the measured 3 N·m (a calibration).
- **IGHL**: the inferior glenohumeral ligament, with an anterior and a posterior band. **MGHL**: the middle glenohumeral ligament.

## Summary

1. **Both flips made.** In `spec.toml`, `[shaft_rims] on = true` and `[shoulder_sites] on = ["capsule"]`, each with a dated note.
   - The builder rewrote `arm.json` and `build-report.md`.
   - No other generated file changed: `tissue.json`, `tissue-forearm.json`, `tissue-volume.json`, the elbow's files and the drawn ulna are byte for byte the same.
2. **Workspace: one verdict changed, the intended one.**
   - Before: **1,582 passed, 60 failed, 151 ignored**. These are T24's post-merge counts and its 60 failures by name.
   - After: **1,583 passed, 59 failed, 151 ignored**.
   - The one change: `atlas_forearm::the_biceps_path_length_is_continuous_past_the_radius_shafts_end`, FAIL → **pass**.
   - `biomech_labs` `arm_part::joint_levers_steps_read_as_the_chapter_says` keeps passing after its one model-own re-pin. Latissimus dorsi superior's lever at the side went from 6.394 to **7.724 mm**: its old path in that pose ran straight through the humerus beyond the shaft wrap's upper end.
   - Within the 59 failing tests, one printed value moved: the clavicular deltoid's shortest fibre length in `atlas_shoulder::shoulder_fibre_lengths_over_the_ranges_of_motion` went from 0.61 to 0.60, inside the test's 0.4–1.7 band. That test fails on supraspinatus, 0.38, as before.
   - No measured test regressed, so neither flip was withheld.
3. **The capsule.**
   - The IGHL band lengths are now a passing measured check: **39.2 and 49.1 mm** against 47 ± 6 and 54 ± 7 (`nourissat2024`; z −1.3 and −0.7).
   - `the_capsule_restrains_only_the_ends_of_the_range` passes. The capsule is silent at rest, in mid-range and at the strain-free reference, and holds 3 N·m at 54.7°.
   - The sheet factor is **12.10** (5.02 before).
4. **Is 12.10 within its stated basis?** It is within the basis as written, but outside what that basis stands for (section 3).
   - **As written, yes.** The basis is one factor on the four tissue-law lines, set so that the capsule holds 3 N·m at 54.7° of external rotation (`moore2010`, `drury2011`), and kept by the owner's decision of 2026-11-19 until a capsule membrane replaces it. The procedure, the target and the owner's condition are unchanged. The basis states no bound on the factor.
   - **What it stands for, no (derived).** The factor stands for "the sheet between and beside the bands". At the fit pose only the MGHL and the anterior IGHL pull, and 12.10 times their cross-sections is 662 mm². The whole capsular sleeve at the humeral margin, at its measured thickness and at the per-specimen stiffness, is equivalent to about 579 mm² at the averaged law the lines use; its anterior half is equivalent to 289–323 mm². At 5.02 (275 mm²) the factor lay within the anterior half; at 12.10 it exceeds the whole sleeve.
5. **Default curl not re-recorded.** No default tissue file changed, and the curl reads none of the shoulder's capsule lines or shaft-wrap paths that moved (section 4).
6. **Owner question (section 6):** keep the capsule's measured ends with a factor that now exceeds the sleeve it stands for, or bring the capsule membrane forward?

## 1. What changed

### 1.1 `[shaft_rims]`

`spec.toml`: `on = true`, and the note is dated. The builder writes `"rims": true` on all 14 shaft wraps:
- forearm: the biceps's two heads, pronator teres's two heads, pronator quadratus and the supinator;
- humerus: the clavicular deltoid, teres major, the three parts of pectoralis major and three parts of latissimus dorsi.

As own-mesh stage 6 predicted (its section 2.4), seven shoulder tendon slack lengths grow by 0.09–0.48 mm. At the ends of the shoulder's range those paths had also been drawn straight through the humerus beyond their shafts' ends:

| Muscle | Before (mm) | After (mm) |
|---|---|---|
| clavicular deltoid | 33.14 | 33.48 |
| teres major | 36.47 | 36.61 |
| pectoralis major, clavicular | 10.54 | 10.63 |
| pectoralis major, sternocostal | 81.49 | 81.63 |
| pectoralis major, abdominal | 133.86 | 134.01 |
| latissimus dorsi, middle | 44.28 | 44.42 |
| latissimus dorsi, inferior | 63.25 | 63.45 |

The moving girdle's values follow (for example, the clavicular deltoid goes from 40.54 to 40.70 mm). `examples/path_jumps.rs` was not run again: own-mesh stage 6 ran it on this same `arm.json` (variant `shaft-rims`), and the workspace's continuity test now passes on the default's own grid.

### 1.2 The `capsule` stage

`spec.toml`: `on = ["capsule"]`, and the section's comment is dated. On the atlas humerus the head frame fits a sphere of 22.20 mm and a margin of 82.1° from the bone, and the sites are placed from the measured 76°. Each humeral end lies at its band's clock (`dekker2020`, abstract), half its band's width beyond the margin (`momma2018`), and at least 1 mm outside the model's head sphere.

| Line | End before | End now: from the articular axis | Length in its first taut posture |
|---|---|---|---|
| SGHL | 97° from the glenoid-facing centre, fitted to 31.6 mm | 82.6° | 44.0 mm |
| CHL | 95°, fitted to 29.9 mm | 82.7° | 46.8 mm |
| MGHL | 75° | 86.2° | 39.0 mm |
| IGHL anterior | 110°, fitted to 47 mm | 94.1° | **39.2 mm** (47 ± 6, z −1.3) |
| IGHL posterior | 70°, fitted to 54 mm | 92.6° | **49.1 mm** (54 ± 7, z −0.7) |
| posterior capsule | 75° | 86.8° | 41.0 mm |

SGHL's and CHL's 31.6 and 29.9 mm were derived lengths (R18c), not measurements. Their lines carry a structural stiffness in N/mm, which the length does not change. These match own-mesh stage 7's section 3.3: the variant `shoulder-capsule` and this default build the same capsule.

**The build report's label.** The shoulder-sites line said "own-mesh stage 7, staged" whatever was on. It now reads "own-mesh stage 7, `[shoulder_sites]`" (`muscles.rs`, one string). The line goes on to list the stages that are on: here, `capsule`.

### 1.3 Variants

- `shaft-rims` and `shoulder-capsule` now build the committed `arm.json`. They are kept, with a comment, so that earlier reports' runs can be repeated by name.
- **`mean-bones` now inherits the capsule stage**, because the variant starts from `spec.toml`. Its sheet factor is **17.43**. Own-mesh stage 7 measured the set's anterior IGHL at 34.5 mm (−2.1 SD) with every stage on. The capsule-only set was not run through the shoulder tests this round (it is not the default). That is for own-mesh stage 8 or the set's switch-over.

## 2. The workspace, by name

`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast -- --test-threads=4`, `-j 2`. The results were parsed by binary and test name (`target/d1/`, not committed). Failure messages and each failing test's printed output were compared line by line.

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| Before (`9bd13e9c`) | 1,582 | 60 | 151 |
| After (`3d2a3914`, both flips and the re-pin) | **1,583** | **59** | 151 |

**Every verdict change:**
- `atlas_forearm::the_biceps_path_length_is_continuous_past_the_radius_shafts_end`: FAIL → pass. Before, it printed "biceps_long at +70° of pronation: +6.106 mm at elbow 25.1°" and "+7.387 mm at elbow 27.1°" at +80°.

**Kept passing by a model-own re-pin (with a comment):**
- `biomech_labs` `arm_part::joint_levers_steps_read_as_the_chapter_says`: latissimus dorsi superior's lever with the arm raised sideways from the side went from 6.394 to 7.724 mm.
- Own-mesh stage 6 measured this whole workspace with the rule on and found that it would fail without the re-pin. The change was re-pinned before the after-run, so the after-run shows it passing.

**Printed values that moved in failing tests:**
- `atlas_shoulder::shoulder_fibre_lengths_over_the_ranges_of_motion`: the clavicular deltoid's shortest fibre length went from 0.61 to 0.60. That follows from its 0.34 mm longer tendon slack length, and the value is inside the band. The test fails on supraspinatus, 0.38 → 0.38.
- `hand_h2_grip::the_grip_on_a_two_bar_dynamometer…`: its count of LP answers checked went from 5,109 to 5,139. This is the solver's own bookkeeping, not a model value; T24 saw it move between runs too (5,165 → 5,104). The measured values printed are the same.
- `atlas_forearm::fibre_lengths_stay_within_reach…`: the same two muscles are listed in a different order (hash-map order); the values are the same.
- Every other failing test prints exactly what it printed before (line numbers and thread ids aside).

**The 59 failures after the round** are T24's 56, by name (its report, section 6), plus the three staged-site tests from own-mesh stage 7, which fail on the committed sites:
- `shoulder_sites::shoulder_insertion_distances_against_moatshe_2018`;
- `shoulder_sites::shoulder_origins_against_the_delft_deposit_r54a`;
- `shoulder_sites::shoulder_shaft_insertions_against_the_delft_deposit_r54a`.

**Measured checks of the capsule (pass, before and after):**
- `shoulder_sites::inferior_glenohumeral_band_lengths_against_nourissat_2024`. Before, it printed "fitted to the measured length; not a check". It now checks: 39.2 mm (z −1.3) and 49.1 mm (z −0.7).
- `atlas_shoulder::the_capsule_restrains_only_the_ends_of_the_range`. Its readings are in section 3.

## 3. The capsule's calibration

### 3.1 The curve, before and after (`atlas_shoulder.rs`, the moving girdle at 94.1° of shoulder abduction)

In this table, rotation is the model's shoulder rotation; +30.2° is the strain-free reference and −14.5° is 54.7° of external rotation against the scapula. Tensions are in N.

| Model rotation | Before: N·m (MGHL, IGHL-A) | After: N·m (MGHL, IGHL-A) |
|---|---|---|
| +40 | 0.00 | −0.06 (–, 18) |
| +25 | 0.13 (6, 11) | 0.12 (23, –) |
| +10 | 0.71 (29, 53) | 0.63 (104, 18) |
| −12.5 | 2.74 (83, 183) | 2.68 (286, 140) |
| −20 | 3.74 (109, 243) | 4.05 (370, 227) |
| −50 | 8.33 (257, 499) | **14.78** (716, 940) |

At 90° of abduction, under internal rotation, the capsule's moment at 60° is **−8.26 N·m** after the flip, against −0.34 before. That is the posterior lines, which the same factor scales.

**Readings:**
- **Up to the fitted point the curve is nearly the same.** Beyond it, it is steeper (14.8 against 8.3 N·m at −50°). Under internal rotation it is much stiffer. No test measures either end beyond the one fitted point.
- **The lines pull more for the same moment.** Near the fitted point, before: 266 N for 2.74 N·m, an effective lever of about 10 mm. After: 426 N for 2.68 N·m, about 6 mm (derived). The ends now lie nearer the articular axis, so the lines pass nearer the axis the arm turns about. The unscaled lines also hold less there: 3.0 / 12.10 = 0.25 N·m, against 0.60 at 5.02. Force is linear in the factor, and SGHL and CHL are slack there.
- **10° inside the reference** (+40°), the anterior IGHL pulls 18 N (−0.06 N·m). The anterior IGHL's strain-free length is set at Moore's reference, and its new end leaves its shortest length near that reference, so it lengthens slightly on both sides (judged). The test's requirement of silence at the reference itself holds (−0.00 N·m).

### 3.2 The stated basis

The builder's provenance on each tissue-law line says: "The band's cross-section times 12.10, the one factor on every tissue-law line at which the capsule's lines hold 3 N·m against external rotation at 60° of glenohumeral abduction and 54.7° of external rotation (the sheet between and beside the bands carries load too, moore2010) … A calibration, not a measurement: kept by the owner's decision of 2026-11-19 until a capsule membrane replaces the lines' sheet factor."

Shoulder round 2, which set it, adds: "Part of it may also be the averaged-curve C₁ against the per-specimen means, which are twice as large (R18c)."

**Within the basis as written, yes:**
- the same procedure (bisection on one factor);
- the same measured target (3 N·m at 54.7°, `moore2010`, `drury2011`);
- the same owner's condition.

The basis states no bound on the factor.

**Within what the factor stands for, no.** The derived bound below uses measured inputs and judged assumptions:
- **The lines that pull at the fit pose:** MGHL and the anterior IGHL, at 16.4 × 1.8 and 14 × 1.8 mm, 54.7 mm² together. Times 12.10 that is **662 mm²**; at 5.02 it was 275 mm².
- **The sleeve at the humeral margin:**
  - Its circumference is 2π × 22.20 × sin 76° = 135.3 mm (derived from the head frame's fitted sphere and the measured margin, `zhang2023-humerus`).
  - Its thickness at the humerus is 2.17 mm (`ciccone2000`, histology, abstract; anterior 2.42 mm).
  - So the whole sleeve's cross-section is 294 mm², and its anterior half 147–164 mm².
- **Stiffness:** the lines use `rainis2012`'s averaged-curve C₁, 0.36 MPa. The per-specimen mean is 0.71 MPa, 1.97 times larger. At the averaged law the sleeve is therefore equivalent to **579 mm²** (whole) and **289–323 mm²** (anterior half).
- **Reading:**
  - At 5.02 the two pulling lines stood for about the anterior half of the sleeve at the per-specimen stiffness: consistent with "the sheet between and beside the bands" and shoulder round 2's C₁ remark.
  - At 12.10 they stand for more than the whole sleeve, including the posterior half, which is slack under external rotation.
  - At the per-specimen mean plus one SD (1.22 MPa, 3.4 times), the anterior half would give 498–555 mm², still under 662.
- **Assumptions (judged):**
  - the sheet strains as the bands do, in parallel with them, at the same lever;
  - the sheet's law is the anterior band's.

  A sheet beside the bands can lie farther from the axis than the lines' paths do, and would then need less area. That is what the membrane round would measure.

**So the calibration still meets its measured target, but the number it now needs is a sign of what the lines leave out, not a plausible sheet.** The lines' measured ends put them nearer the turning axis. The 1-D line model cannot hold the capsule's moment with measured ends and a measured material in a sheet-sized cross-section. This adds weight to the roadmap's capsule membrane (R18c stage 3), but it is not a reason to keep the unlike-for-like ends: those were placed by fitting the IGHL lengths, and made 5.02 look plausible only by that fit.

## 4. The default curl

The default tissue files are unchanged: `tissue.json`, `tissue-forearm.json` and `tissue-volume.json` are byte for byte the same after `arm_builder` and `arm_builder --volume` (and both `--check` runs pass). The curl and its line model read `arm.json`'s elbow and forearm muscles. Of what changed:
- the forearm shaft wraps' rims do not move any pose the curl uses: every biceps reading, both curls and the weight-curl lab were identical to the printed digit in own-mesh stage 6, and `bone_strain::the_recorded_tissue_curl` and the recording's tests pass;
- the capsule acts only in the moving girdle, which the curl does not use.

So the curl was not re-recorded, as the lead's rule says when no tissue file changes.

## 5. Records and checks

**Chapters:**
- `arm/anatomy.md`: step 4's quote, 7.724 mm. The measured-sites paragraph now says the capsule's ends are the default.
- `arm/shoulder-girdle.md`:
  - *The capsule* paragraph: the ends from the cartilage's edge, about 0.25 N·m unscaled, the factor 12.10, and why it is large.
  - *Check against measurement*: 12.10, and the IGHL lengths as a check.
  - *Built, but not the default*: the calibration bullet now reads 12.10, and the bullet on the unlike-for-like ends is removed.
- `arm/limits.md`: the calibrations table and the eight values set to make the model agree (12.10).
- `accuracy/disagreements.md`: the biceps-jump bullet; the rule is the default and the test passes.
- `arm/bone-shapes.md`: the biceps's path line, "the default since defaults round D1".

**Other records:**
- `atlas_shoulder.rs`: the capsule comment (12.10).
- `register/gaps.toml` rank 26: the capsule clocks are now default values resting on an abstract, allowed by the owner's rule because their independent check passes.
- `book-pass-numbers.md` "D1", `execution-ledger.md`, `complete-arm-roadmap.md`.

| Check | Result |
|---|---|
| `arm_builder --check`, `--volume --check` | pass |
| `KENOMA_VARIANTS=mean-bones arm_builder --variants`; `collect_fits.py --check`; `variant_nerves.py --check` | pass |
| `cargo clippy --profile measure --features biomech/parallel --workspace --all-targets -- -D warnings` | clean |
| `python3 tools/book/sources.py check` | 2,651 sources ok |
| `./book/build.sh`; `node tools/labcheck/labcheck.mjs` | built (its usual warnings: the `<run>` tag in the sources page, the search index's size); 113 laboratories, 0 failed |
| rustfmt on the changed Rust files | clean on this round's lines (the diffs it reports in `muscles.rs` are the base's, as own-mesh stages 6 and 7 found) |
| Workspace | 1,583 / 59 / 151 (section 2) |
| Proofs | not touched |

## 6. For the lead and the owner

1. **Owner question: the capsule's sheet factor.** With the measured ends, the one calibrated factor is 12.10. It meets the measured 3 N·m at 54.7°, but it asks the two pulling lines for more cross-section than the whole capsular sleeve could give at the measured stiffness (section 3.2). The choice:
   - keep the measured ends with this calibration until the capsule membrane (R18c stage 3) replaces the lines, as the owner's decision of 2026-11-19 allows;
   - or bring the membrane forward, because the 1-D lines can no longer stand for the sheet plausibly.

   Recommended: keep the flip, which is like for like and changes no verdict, and rank the membrane higher. The moving girdle, the only place the capsule acts, is not yet the default either.
2. **The mean-bones variant now has the capsule stage** (factor 17.43). Own-mesh stage 8 should re-read the set's shoulder checks with it, or turn it off explicitly in the set if that is wanted for comparison.
3. **The capsule is stiffer beyond the fitted point,** under external rotation (14.8 N·m at −50°) and much more under internal rotation at 90° of abduction (−8.26 N·m at 60°, against −0.34). No measured check covers either. A passive internal-rotation range at 90° of abduction would test it (data request below).

## 7. Data requests (listed in `data-requests.md` 1.D1, not sent)

- The capsule's moment against internal rotation at 90° of glenohumeral abduction, capsule only, by sex. Cadaver rigs like Moore's or Drury's, but under internal rotation.
- The capsular sleeve's cross-section at the humeral margin (circumference and thickness, by region), by sex, in full text. `ciccone2000` is read in its abstract only.

## Sources

No new registry entries. Used, as registered: `moore2010`, `drury2011`, `nourissat2024`, `dekker2020` (abstract), `momma2018`, `zhang2023-humerus`, `ciccone2000` (abstract), `rainis2012`, `hilgersom2021`, `mazzocca2007`, `athwal2007`, `bhatia2021`, `tamborrini2020` (the rim rule's anatomy, through own-mesh stage 6).
