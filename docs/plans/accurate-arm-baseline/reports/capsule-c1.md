# Capsule round C1: the shoulder capsule as a membrane, and the capsule's measured end-range checks

Written on 2026-12-01 by capsule round C1, on branch `worktree-agent-a7be77cf3ccf28e93`, fast-forwarded to `feature/accurate-arm-baseline` at `89a8ec05` (defaults round D1 merged).

**Build and timing.**
- Own `target/`, `measure` profile with `--features biomech/parallel`, as D1 ran it.
- `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`; one build, test or run at a time (the shared-machine rules of 2026-12-01).
- Power 45 W, under contention, so wall times are given only as rough costs, never compared.
- No helper agent was used.

**The lead's decisions.** Keep D1's flip. Flag the sheet factor as exceeding its physical basis. Build the capsule as a membrane, staged, its stiffness from measured thickness times measured stiffness, and compare it and the lines with every measured torque check.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here.
- **Constructed**: a rule of this round.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes.

**Words.**
- **Capsule**: the sleeve of fibrous tissue round the shoulder joint, from the rim of the socket (the glenoid) to the neck of the humerus.
- **Lines**: the model's present capsule, six one-dimensional bands; the four with a tissue law have their cross-sections multiplied by the **sheet factor** (12.10 since D1).
- **Membrane**: a sheet that carries load only in its own plane. Here it is made of triangles whose corners are **nodes**.
- **Meridian**: one line of nodes from the glenoid to the humerus. A **clock** gives a position round the joint (12 superior, 3 anterior, right shoulder).
- **Tension field**: a thin sheet wrinkles instead of carrying compression; a **wrinkled** triangle carries tension in one direction only, a **slack** one none.
- **Veronda–Westmann law**: the exponential stress–strain law fitted to capsule tissue (`rainis2012`, `voycheck2010`), with two constants C₁ and C₂.

## Summary

1. **Research.**
   - **Checks found:** `southgate2009` (read in full, authors' postprint): capsule-only shoulders (all muscle removed; 8 analysed, 5 men of 9, not split by sex) turned by ±1 N·m at 0, 30, 60 and 90° of abduction. The ranges are wide: a total of 118 ± 22° in neutral, 93 ± 50° at 90°. With `moore2010` and `drury2011` (3 N·m at 54.7° of external rotation, 60° of abduction) these are the checks.
   - **Thickness:** `itoi1993caps` read in full (calliper, 12 shoulders) beside `ciccone2000` (histology, abstract) and `nourissat2024`: pooled 1.60 superior, 1.96 anterior, 2.02 inferior, 1.31 mm posterior. No study splits thickness by sex.
   - **Stiffness:** the averaged-curve Veronda–Westmann fits (`rainis2012` full; `voycheck2010`, R18c's reading); `voycheck2010`'s abstract gives the coefficients by sex, which do not differ.
   - **Glenoid ends:** the rim at `dekker2020`'s glenoid clocks, as the lines (`momma2018`'s glenoid widths are 4.6–7.6 mm).
   - **Inflated shape:** the joint's volume, 23.15 ± 3.48 mL in 21 controls (`guclu2024`, full, CC BY).
   - Three new registry entries, two re-read (section 1).
2. **The lines fail the new checks.** The lines' ±1 N·m range is far too narrow: 53.9° in neutral against 118 ± 22 (z −2.9). At 90° of abduction it is 13.5° wide, with its internal end 66.6° on the external side of neutral (against −18 ± 24, z +3.5). **8 of 12 readings fail.** The factor that buys 3 N·m at one point makes the capsule too stiff almost everywhere else, as D1 predicted.
3. **The membrane is built and staged** (`[girdle.capsule_membrane]`, `on = false`).
   - It is 72 × 18 triangle pairs between the lines' measured ends.
   - Each region has its measured law and thickness, with no factor.
   - Its natural lengths come from the lines' measured taut postures, inflated to the measured joint volume.
   - It acts only in the variant `capsule-membrane`; the committed `arm.json` carries it so that the tests measure it beside the lines.
4. **The membrane fails too, in the other direction.**
   - It passes Moore and Drury's point with no fit: 3 N·m at **49.1°** of external rotation against 54.7 (z −0.2, SD judged from Southgate).
   - But it is far too stiff away from the posture it is built in:
     - **26.1 N·m** against rotation with the arm at rest, where the lines hold nothing;
     - no slack range in neutral (never below 0.15 N·m);
     - ±1 N·m totals of 37.1° at 30° (z −3.3), 62.1° at 60° and 24.5° at 90° of abduction.
   - **Cause (measured in the model):** an isotropic sheet resists twist and shear, and the capsule twists through the range. With the arm at its side the sheet's largest strains reach 100–300 %. The real capsule's redundancy (folds, the axillary pouch) and its fibre architecture, which make it slack there, are not in this reference shape.
5. **Recommendation:**
   - Neither model is fit to be the shoulder capsule. Keep the lines as the default (they act only with the moving girdle, itself not the default), flagged.
   - Keep the membrane staged, off.
   - The membrane needs two measured inputs before it can replace the lines: the capsule's inflated geometry and its fibre directions and anisotropy (data requests 1.C1).
6. **Flags written:** `gaps.toml` rank 27 and `arm/limits.md`.
7. **Workspace:** 1,588 passed, 62 failed, 155 ignored. D1's 59 failures are unchanged by name, and the only new failures are 3 new measured checks, failing honestly (section 6).

## 1. Research

### 1.1 Measured passive moments of the glenohumeral joint (the checks)

| Source | Specimens | Preparation | Moment and positions | Values used |
|---|---|---|---|---|
| `southgate2009` (new; full, authors' postprint) | 9 unpaired shoulders, 5 male (4 female by subtraction), 61 y (47–70); 8 analysed; not split by sex | All muscle removed; scapula, humerus (cut mid-shaft) and capsule; 6-dof rig, no compression | ±1 N·m about the humeral axis in 0.1 N·m steps, at 0, 30, 60, 90° of abduction in three planes; zero where the joint rests unloaded, offset so each specimen's neutral curve averages to nought | Table 1, scapular plane: ER / IR / total (SD) 60 (12) / −58 (11) / 118 (22) at 0°; 73 (20) / −67 (13) / 140 (31) at 30°; 79 (26) / −55 (22) / 134 (46) at 60°; 75 (30) / −18 (24) / 93 (50) at 90° |
| `moore2010`, `drury2011` (registered; full) | 2 male shoulders | Capsule and coracohumeral ligament only; 22 N compression | 3 N·m of external rotation at 60° of abduction | 52 and 57.3°; mean 54.7° (the lines' fitted point) |
| `gerber2003` (new; abstract) | 8 shoulders | Not stated in the abstract | 0.5 or 1 N·m | Second-hand through Southgate: at 0.5 N·m, ER 53, 104, 133° and IR 45, 39, 31° at 0, 30, 60°. A lead only |
| `kuhn2000`, `kuhn2005` (abstracts; not registered) | 20 and 15 shoulders | Rotator cuff loaded with 22 N | ER torque | Not capsule-only; not used |

The brief asked for the ends of external and internal rotation at 0° and 90° of abduction: Southgate gives both, and 30° and 60° too.

### 1.2 Thickness by region

| Source | Specimens | Method | Superior | Anterior | Inferior | Posterior |
|---|---|---|---|---|---|---|
| `ciccone2000` (abstract) | 8, sex not in the abstract | Histology, 2.5 cm off the glenoid | – | 2.42 | 2.80 | 2.22 |
| `itoi1993caps` (re-read in full here; J-STAGE scan) | 12, 62.8 y, sex not reported | Calliper, humeral half | 1.6 ± 0.4 | 1.8 ± 0.3 | 1.5 ± 0.3 | 1.0 ± 0.4 |
| `nourissat2024` (full) | 12, 8 M 4 F, not split | Calliper | – | anterior band 1.8 | – | posterior band about 1 |
| **Pooled by shoulders (derived)** | | | **1.60** | **1.96** | **2.02** | **1.31** mm |

- Ciccone also finds the capsule thinning from 3.03 mm at the glenoid to 2.17 mm at the humerus; the membrane keeps each region uniform along its meridians (judged).
- Histology reads about a millimetre thicker than calliper. No study gives sex.

### 1.3 Stiffness and the stress–strain law

| Region (humeral clock) | Law | Source |
|---|---|---|
| Superior (10:30–1:30) | C₁ 0.36 MPa, C₂ 4.6 (chosen: no superior test read) | `rainis2012` |
| Anterior (1:30–5) | 0.36 MPa, 4.6 | `rainis2012` (full: 6 shoulders, 4 M 2 F; each specimen's curve averaged, then fitted; per specimen 0.71 ± 0.51 MPa, 3.2 ± 1.8) |
| Inferior (5–7:30) | 0.16 MPa, 9.3 | `voycheck2010` (R18c's full reading; abstract by sex: men 0.28 ± 0.39 / 8.2 ± 4.1, women 0.23 ± 0.12 / 7.7 ± 3.0) |
| Posterior (7:30–10:30) | 0.34 MPa, 8.5 | `voycheck2010` (abstract by sex: men 0.49 ± 0.26 / 7.8 ± 2.9, women 0.34 ± 0.20 / 7.2 ± 3.0) |

- These are the laws the lines use, so the two models differ only in their geometry.
- The per-specimen means are larger in C₁; their run was written but not made this round (ignored test `the_capsule_membrane_with_the_per_specimen_coefficients`). A stiffer law would only make the membrane's failures worse.

### 1.4 The capsule's ends

- **Humeral:** R54a's head frame, as D1 placed the lines' ends: `dekker2020`'s clocks (abstract) and half `momma2018`'s widths beyond the 76° margin (`zhang2023-humerus`). Round the clock face the membrane interpolates between the lines' clocks and distances.
- **Glenoid:** the rim of the glenoid's articular patch (R18c's rule) at `dekker2020`'s glenoid clocks: SGHL 12:30–12:45, MGHL 1:50–2:35, anterior band 3:30–4:05, posterior band 7:35–8:50. `momma2018`'s glenoid attachment widths (4.6–7.6 mm) are reported, not used: the lines' natural lengths, which the membrane borrows, are measured from the rim.

### 1.5 The inflated reference shape

- `moore2010`'s strain-free reference is the whole capsule inflated to 5.2 kPa, with every fold gone, at 60° of abduction and 10° of external rotation.
- How far an inflated capsule stands off the head is its volume. `guclu2024` (full, CC BY) measured the joint's volume on 3-D MR arthrography in 21 controls (14 M, 7 F, 35.7 y, not split): **23.15 ± 3.48 mL**, distended until the plunger rebounded.
- Its regional volumes (rotator interval 4.58, anterior 6.61, posterior 7.65, biceps sheath 0.90, axillary recess 3.41 mL) are recorded, not used.

### 1.6 Sources

| Id | What | Depth |
|---|---|---|
| `southgate2009` (new) | Capsule-only ±1 N·m rotation ranges at four abductions | full (postprint) |
| `guclu2024` (new) | Joint volume, total and by recess | full (CC BY 4.0) |
| `gerber2003` (new) | Ranges at 0.5 N·m (second-hand) | abstract |
| `itoi1993caps` (re-read) | Regional thickness, strength, modulus | full (was abstract) |
| `voycheck2010` (note added) | Coefficients by sex | abstract (averaged curves via R18c) |
| Used as registered | `moore2010`, `drury2011`, `rainis2012`, `ciccone2000`, `nourissat2024`, `dekker2020`, `momma2018`, `zhang2023-humerus`, `harryman1992ri`, `yamamoto2006` | |

## 2. The lines against the checks

`crates/biomech_arm/tests/shoulder_capsule.rs`, `the_capsule_lines_rotation_range_against_southgate_2009` (new; fails).

**How the model is read.** Postures are against the scapula (`biomech_arm::scapular_posture`, the builder's reading moved into the runtime crate). The moment about that rotation is the capsule's joint forces times the pose's rate of change with rotation, which includes the moving girdle. For each abduction the capsule is swept in 2° steps from the middle of its slack range until it holds 1 N·m each way, and the ends are read by interpolation. The neutral's zero is Southgate's: the mean of the rotations at −1.0, −0.9, …, +1.0 N·m.

| Abduction | ER (Southgate) | IR | Total |
|---|---|---|---|
| 0° | 27.2 (60 ± 12; z −2.7) | −26.7 (−58 ± 11; z +2.8) | **53.9** (118 ± 22; z −2.9) |
| 30° | 26.7 (73 ± 20; z −2.3) | −34.6 (−67 ± 13; z +2.5) | **61.3** (140 ± 31; z −2.5) |
| 60° | 23.1 (79 ± 26; z −2.2) | −20.8 (−55 ± 22; z +1.6) | 43.9 (134 ± 46; z −2.0) |
| 90° | 80.1 (75 ± 30; z +0.2) | **66.6** (−18 ± 24; z +3.5) | 13.5 (93 ± 50; z −1.6) |

**Readings.**
- **Everywhere but the fitted point the lines are too stiff.** The range is about half the measured range at 0–60°.
- **At 90° the range collapses and moves outward.** The posterior lines, scaled by the same factor, already hold 1 N·m against internal rotation at 66.6° of external rotation from neutral. D1 reported this stiffness (−8.26 N·m at 60° of internal rotation); it now has a measured check, and fails it.
- The neutral's zero lies at −13.4° (model-own) against the scapula.
- The lines still hold 3.00 N·m at 54.7°: it is their fit.

## 3. The membrane

### 3.1 What was built

**Runtime** (`crates/biomech_arm/src/capsule_membrane.rs`):
- **Law:** each triangle stores its thickness times the incompressible Veronda–Westmann energy in plane stress. Stretched uniaxially it is the lines' law exactly (unit test). Beyond the fitted stretch (1.15) the exponential continues as its second-order Taylor polynomial (as the lines' stress continues at its last slope).
- **Tension field:** the energy is relaxed. Taut, wrinkled (tension along one direction only, where λ₂ < λ₁^−½) and slack states are continuous in energy and gradient (unit tests).
- **Small isotropic stiffness:** 10⁻³ of the law's small-strain shear modulus in every state (constructed). It removes the directions of zero stiffness that kept the balance from settling.
- **Contact:** a frictionless penalty on the head's sphere, 10¹⁰ Pa/m (numerical). The largest penetration printed is 0.5 mm at 55° and 1.4 mm at 75° of external rotation (48 × 12 mesh before inflation).
- **Balance:** Newton's method with a Levenberg–Marquardt shift and a line search, on the tissue solver's sparse Cholesky. Each triangle's stiffness is the finite difference of its gradient, made positive semi-definite. It is accepted when every free node carries under 2 mN, or under 10⁻⁵ of the largest force on a bone, or 20 mN with the energy stalled. Carrying each such balance on with a strict tolerance moved the moment by at most 0.003 N·m (diagnostic test).
- **Joint forces:** the sheet's pull on its bound nodes and the head's contact, passed to the joints by the skeleton's `generalized_force`. As a `ForceElement` it starts each balance from the last.
- **Assembly:** with `on` it replaces the lines in `replaces` (the middle glenohumeral, both inferior glenohumeral and the posterior capsule). The superior glenohumeral and coracohumeral lines, with their measured stiffnesses, stay.
- **Scaling** scales its places and thickness with length.

**Builder** (`crates/arm_builder/src/capsule_membrane.rs`, called from `girdle.rs`):
1. **Meridians:** 72 round the clock face. Each runs from the glenoid rim at the clock the lines' glenoid–humeral pairs give (interpolated) to the humeral ring by the head frame, at the distance beyond the margin the lines' bands give (interpolated).
2. **Natural lengths:** in `moore2010`'s posture each meridian is the shortest path over the head. Its natural length carries the strain the lines' measured taut postures give the lines there: SGHL −20.6 %, MGHL 0.0 %, anterior IGHL 0.0 %, posterior IGHL −12.9 %, posterior capsule −24.5 % (model-own), interpolated round the clock face. A meridian longer than its path is bowed outward by a half sine.
3. **Inflation:** every bow is raised to at least a common bow, found by bisection so that the joint's cavity in that posture is 23.15 mL. The cavity is the sleeve's closed volume less the head's share, counted on a 0.6 mm grid. Result: **8.25 mm** (constructed rule on a measured volume).
4. **Mesh:** 1,368 nodes (1,224 free), 2,592 triangles, 4,958 mm² in the construction shape: superior 1,233, anterior 1,528, inferior 832, posterior 1,365 mm².
5. **Records:** the glenoid's frame (`girdle.glenoid`) is written for the posture reading. The builder's report gives the membrane's moment at 60° of abduction.

**Staging:**
- `spec.toml` `[girdle.capsule_membrane] on = false`; the variant `capsule-membrane` turns it on.
- The committed `arm.json` gains `girdle.glenoid` and `girdle.capsule_membrane` (data only). With `on = false` no assembled arm changes.
- The builder now takes about 4.6 minutes of wall time (rough, under contention). The volume bisection adds part of that; the finer check mesh is off by default for this reason.

### 3.2 Against the checks

| Check | Membrane (no factor) | Lines (factor 12.10) |
|---|---|---|
| 3 N·m at 60° of abduction (`moore2010`, `drury2011`: 54.7°; SD judged 26°, Southgate's ER SD at 60°) | **49.1°**, z −0.2: **pass** (5.49 N·m at 54.7°) | 54.7° (fitted, no check) |
| Silent at rest (lines' own test) | **26.1 N·m** about rotation, 25.5 about abduction: **fail** | 0: pass |
| Silent in the whole-arm task's target posture | 18.0 N·m: **fail** | 0: pass |
| Southgate, 0°: slack range and ±1 N·m ends | No slack range (smallest moment 0.15 N·m); ends not read: **fail** | 53.9° total (z −2.9): fail |
| Southgate, 30° total | 37.1° (z −3.3): **fail** | 61.3° (z −2.5): fail |
| Southgate, 60° total | 62.1° (z −1.6) | 43.9° (z −2.0) |
| Southgate, 90° total | 24.5° (z −1.4) | 13.5° (z −1.6) |
| Southgate ER and IR ends against the neutral's zero | not read (no zero) | 6 of 8 fail |

New tests: `the_capsule_membrane_holds_3_nm_where_moore_and_drury_measured_it` (passes), `the_capsule_membrane_rotation_range_against_southgate_2009` (fails), `the_capsule_membrane_is_silent_at_rest_and_in_mid_range` (fails).

### 3.3 Why the membrane is too stiff

Diagnostic tests (ignored; run on the committed membrane):
- **At rest** the arm is at 3.5° of abduction and 37.9° of external rotation against the scapula. The sheet stores 12.0 J. Its largest strains by meridian reach 0.70–1.53 superiorly and anteriorly and **3.04 at 4 o'clock**, while the meridians' lengths are only 0.66–1.07 of their reference. The strain is shear and hoop distortion, not stretch along the meridians.
- **At 0° of abduction and neutral rotation** 6.5 J and strains up to 1.43. At 30° of abduction 0.04 J: near its construction posture the sheet is soft.
- **Under external rotation at 60°** (the uninflated 48 × 12 build, before the volume rule): the meridians at 3–4 o'clock reached 15–20 % beyond their reference at 54.7°, against the lines' 9–12 %. The triangles' largest strains averaged about 50 % anteriorly and inferiorly. `moore2010` measured a mean largest strain of 14.3 % (peak 54.9 %) in the IGHL at 52° and 25 N of anterior load.

**Reading (judged, from these numbers):**
- An isotropic sheet built from one strain-free posture resists twist and shear with its full modulus, and the capsule twists through tens of degrees between postures.
- Inflating it to the measured volume softened the moment at 54.7° from about 41 to 5.5 N·m. That bought the Moore–Drury point, but not the range away from the construction posture.
- The real capsule is folded and redundant where it is slack (the axillary pouch at rest; `amadi2008`'s folds), and its collagen runs in regional directions, with a transverse stiffness a third to a fifth of the longitudinal (`moore2004`, `moore2005`, abstracts; `gohlke1994`, `debski2003`). Neither is in this membrane.

**The mesh.** The moment at 54.7° is 7.35, 5.49 and 4.24 N·m on 48 × 12, 72 × 18 and 108 × 27 meshes (75°: 31.7, 26.4, 22.7). The convergence is first order (derived exponent 0.98), and Richardson's extrapolation gives about 1.7 N·m at 54.7° (derived). The committed 72 × 18 mesh is about 30 % stiffer than that limit near the fit point. That does not change a verdict: the at-rest moments are an order of magnitude too large on any mesh, and the 3 N·m point would move outward, still within its band.

## 4. Recommendation

- **The membrane: not the default.** It meets Moore and Drury's point with no fitted factor, but fails Southgate's ranges and is loaded with the arm at the side. Staged off; the variant `capsule-membrane` makes it act.
- **The lines: kept, flagged.** Their factor (12.10) exceeds what the sleeve could carry (D1, derived), and against `southgate2009` they fail 8 of 12 readings. They act only in the moving girdle, which is not the default. Every moving-girdle result that depends on the capsule's end range now carries that flag (`gaps.toml` rank 27, `arm/limits.md`).
- **Next for the membrane** (data requests 1.C1):
  1. a fibre-reinforced (anisotropic) law from the capsule's measured fibre directions and anisotropy ratio;
  2. a reference shape with the capsule's redundancy, from the inflated capsule's measured geometry rather than one common bow;
  3. Southgate's per-specimen curves with sex, to check the whole curve.

## 5. Records and checks

**Code:**
- `biomech_arm`: `capsule_membrane.rs` (new), `scapular_posture.rs` (new; the builder's posture reading moved here), `definition.rs` (`GlenoidFrameDefinition`, `CapsuleMembraneDefinition`), `lib.rs` (assembly), `scaling.rs`.
- `arm_builder`: `capsule_membrane.rs` (new), `girdle.rs` (glenoid frame, the membrane, the posture reading delegated), `variants.rs` (`capsule_membrane`), `main.rs`.
- No change to `sites.rs` or the wrap code (own-mesh stage 8's files).

**Model files:**
- `spec.toml` `[girdle.capsule_membrane]`.
- `variants.toml` `capsule-membrane`.
- `arm.json` and `build-report.md` rebuilt. No other generated file changed.

**Register:**
- `girdle.toml`: 7 entries for the membrane.
- `gaps.toml`: rank 27, the factor exceeds its physical basis.
- Sources: `capsule-c1.toml` (3 new), `itoi1993caps` and `voycheck2010` updated.

**Tests:** `crates/biomech_arm/tests/shoulder_capsule.rs` (new: 4 run, 4 ignored diagnostics or measurements); 4 unit tests in `capsule_membrane.rs`.

The check results and the workspace run are in section 6.

## 6. Checks and the workspace

`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast -- --test-threads=4`, `-j 2`, after merging the base at `9f99cd84` (D1's pull request; no change of tree). Results parsed by binary and test name (`local/c1-scripts/parse_tests.py`, not committed).

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| D1 (its report) | 1,583 | 59 | 151 |
| C1 | **1,588** | **62** | **155** |

- **The 59 earlier failures are the same tests by name** (T24's 56 and own-mesh stage 7's three).
- **No existing verdict changed.** The committed arm is unchanged: `arm.json` gains only `girdle.glenoid`, and the membrane, while off, lives in `capsule-membrane.json`.
- **Twelve tests are new:**
  - 4 unit tests in `capsule_membrane.rs`: pass.
  - `shoulder_capsule::the_capsule_membrane_holds_3_nm_where_moore_and_drury_measured_it`: pass.
  - **3 new measured checks fail honestly:**
    - `the_capsule_lines_rotation_range_against_southgate_2009`;
    - `the_capsule_membrane_rotation_range_against_southgate_2009`;
    - `the_capsule_membrane_is_silent_at_rest_and_in_mid_range`.
  - 4 ignored diagnostics and measurements (`--ignored`): the membrane by region under external rotation, its meridians against the lines, the membrane at rest by region, and the per-specimen coefficients (the last not run this round).
- No measured test was loosened.

| Check | Result |
|---|---|
| `arm_builder --check`, `--volume --check` | pass |
| `KENOMA_VARIANTS=mean-bones,capsule-membrane arm_builder --variants`; `collect_fits.py --check`; `variant_nerves.py <human-nerves> --check` | built; pass; pass |
| `cargo clippy --profile measure --features biomech/parallel --workspace --all-targets -- -D warnings` | clean |
| `python3 tools/book/sources.py check` | 2,654 sources ok |
| rustfmt on the new files and `girdle.rs` | clean (the base's own diffs in `muscles.rs` and `elbow/seating.rs` left alone, as D1 found) |
| `./book/build.sh`; `node tools/labcheck/labcheck.mjs` | built (its usual warnings: the `<run>` tag in the sources page, the search index's size, mdbook-katex's version note); 113 laboratories, 0 failed |
| Proofs | not touched |
