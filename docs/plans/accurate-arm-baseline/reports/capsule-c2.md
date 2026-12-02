# Capsule round C2: the shoulder capsule as a fibre-reinforced membrane

Written on 2026-12-02 by capsule round C2, on branch `worktree-agent-a40c5a936fc030003`, fast-forwarded to `feature/accurate-arm-baseline` at `4c902527` (capsule C1 merged).

**Build and timing.**
- Own `target/`, `measure` profile with `--features biomech/parallel`, as C1 ran it.
- `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`; one build, test or run at a time (the shared-machine rules of 2026-12-01).
- Power 45 W, under contention: wall times are rough costs only, never compared. Solver cost is given as Newton iterations.
- No helper agent was used.

**The lead's decision.** Under the owner's rule of 2026-12-01 (abstract-only measured values may be used, and become a default once an independent measured check passes, flagged on the gap list), build the fibre-reinforced membrane on `moore2004`'s and `moore2005`'s abstract stiffness ratios (3.3 and 4.8), flag them, and request their full texts.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here.
- **Constructed**: a rule of this round.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes.

**Words.**
- **Capsule, lines, membrane, meridian, clock, tension field**: as in C1's report.
- **Fibre-reinforced membrane**: a sheet whose tissue is stiffer along one direction (its collagen fibres) than across it.
- **Transverse ratio** `r`: the tissue's tangent modulus along the fibres over that across them.
- **Matrix**: the part of the fibre-reinforced law that resists stretch in every direction (here the measured law over `r`).
- **Slack range**: the rotation through which the capsule holds next to nothing.
- **Richardson extrapolation**: estimating a mesh's limit from results on meshes of known refinement and the observed rate at which they converge.

## Summary

1. **Research.**
   - **Fibre directions** (section 1.1). The capsule's bands run between their measured attachment clocks (`dekker2020`), and Moore's longitudinal samples were cut along the bands' axes. Gohlke describes crossing spirals in front and below, radial and circular fibres behind (`gohlke1994`, abstract).
   - **But the evidence on anisotropy conflicts** (section 1.2). Moore measured transverse ratios of 3.3 and 4.8 (abstracts). Rainis found the axillary pouch **isotropic** in two perpendicular directions, with tension and shear coefficients that **differ** (`rainis2009`, abstract; new). Debski found the pouch's collagen randomly oriented (`debski2003`, abstract).
   - **The fold-free posture.** Kim et al. found the capsule's folds, wrinkles and redundancy least at **30° of abduction and neutral rotation** (`kim2025capsule`, full, 6 men; new).
   - Four new registry entries (section 1.4).
2. **Built and staged** (section 2): `[girdle.capsule_membrane.fibre]`, `on = false`; file `models/arm/capsule-fibre-membrane.json`; variant `capsule-fibre-membrane`.
   - **Law (constructed):** the measured law along the fibres, the same law over `r` across them; exact in both directions (unit test).
   - **Geometry:** fibres along the meridians, which are the bands' axes. It is built in Kim's fold-free posture, where every meridian takes the lines' posture-independent rest length.
   - **The measured joint volume becomes a check:** the cavity is 26.5 mL against `guclu2024`'s 23.15 ± 3.48 (z +1.0).
   - No factor is fitted.
3. **It fails the independent checks** (section 3, 72 × 18 mesh):
   - **Moore and Drury: pass.** 3 N·m at **47.2°** against 54.7 (z −0.3).
   - **Silence at rest: fail.** **5.40 N·m** at rest (C1's membrane 26.1; the lines 0; required under 0.05).
   - **`southgate2009`: 8 of 12 readings fail.** It now has a slack range in neutral, but a narrow one: a total of **37.4°** against 118 ± 22 (z −3.7). The lines fail 8 of 12, C1's membrane 10 of 12 (eight of them unreadable, as its neutral has no zero).
4. **Why** (section 3.2, a diagnostic).
   - The fibres alone, at the lines' measured rest lengths, carry almost nothing (0.003 N·m at 30° of external rotation with the arm down).
   - The **matrix** carries the rest: 3.51 of 3.59 N·m there, and 4.92 of 5.80 N·m at Moore's point.
   - The sheet's moment is its resistance to the in-plane shear of twisting, which is set by the transverse and shear law. That law is the quantity the evidence disagrees on (Moore against Rainis), and `rainis2009` says shear differs from tension.
   - Building it in Moore's inflated posture instead of Kim's (a sensitivity) moves the failures but does not remove them: 8.8 N·m at rest, a neutral total of 10.9°.
5. **Mesh** (section 4). On 48 × 12, 72 × 18, 108 × 27 and 144 × 36 the fibre membrane converges at **second order**. The extrapolated limits are:
   - **5.02 N·m** at 54.7° of external rotation (72 × 18: 5.80, 15 % high);
   - **4.53 N·m** at rest (5.40, 19 % high);
   - 20.3 N·m at 75°.

   The converged 3 N·m point moves outward by about 1.3° (derived), so no verdict changes.
6. **Recommendation** (section 5).
   - **Not the default.** Keep the fibre membrane staged, beside C1's, and keep the lines (flagged, rank 27).
   - The ratios are flagged as abstract-only (gap rank 28).
   - The missing data:
     - the capsule's **in-plane shear and transverse response at small strain** (the full texts of `rainis2009`, the Rainis thesis, `moore2004`, `moore2005`);
     - its **unfolded reference**: a capsule-only moment or strain at 0–30° of abduction, counted from a stated strain-free state.

     Data requests 1.C2.
7. **Workspace:** 1,588 passed, 64 failed, 158 ignored. The only new failures are the fibre membrane's two measured checks, failing honestly (section 6).

## 1. Research

### 1.1 Fibre directions

| Source | Depth | What it says | Used |
|---|---|---|---|
| `dekker2020` (registered) | abstract | Each band's glenoid and humeral clock (SGHL 12:30–12:45 to 1:18; MGHL 1:50–2:35 to 2:54; anterior band 3:30–4:05 to 4:36; posterior band 7:35–8:50 to 8:15) | The meridians run between the bands' clocks, interpolated round the face, so **the fibres along the meridians are the bands' axes** |
| `moore2004`, `moore2005` (registered) | abstract | Longitudinal samples cut along the axis of the anterior (pouch) or posterior band of the IGHL | The direction the ratio is measured along |
| `obrien1990` (registered) | abstract | The anterior and posterior bands are thickened bands of well-organised collagen bundles; the pouch between them | Supports one family along the bands |
| `gohlke1994` (registered) | abstract | 43 shoulders, polarised light: radial and circular fibres in the thin posterior capsule; complex cross-linking superiorly; crossing spirals anteriorly and inferiorly, the ligaments radiating obliquely from the rim | Not used numerically (no angles in the abstract); a lead for a second family |
| `debski2003` (registered) | abstract | 7 shoulders, small-angle light scattering: the axillary pouch randomly oriented, the anterior band random with local alignment; "can be modeled as a continuous sheet" | Recorded against anisotropy |
| `izumi2011` (registered as abstract; its CC BY full text opened here) | full text opened | The coracohumeral ligament runs from the coracoid's base to the greater and lesser tuberosities; 9 shoulders (6 M, 3 F) | The CHL stays a line, as in C1 |
| `voycheck2011diss` (new) | abstract | A structural (fibre-based) law predicted the capsule better than a phenomenological one; fibre orientations by region in the full text | Data request |

The coracohumeral and superior glenohumeral ligaments stay lines (as in C1), so the membrane's superior region carries the rotator interval's capsule between them.

### 1.2 The anisotropy, and the evidence against it

| Source | Depth | Specimens | Finding |
|---|---|---|---|
| `moore2004` | abstract | 10 shoulders, sex not given | Axillary pouch, tangent modulus 14.8 ± 13.1 (longitudinal) and 5.4 ± 2.9 MPa (transverse); **ratio 3.3 ± 2.8**; ultimate strain 33.3 and 23.5 % (not different) |
| `moore2005` | abstract | 11 shoulders, sex not given | Posterior capsule, 31.5 ± 12.7 and 10.3 ± 6.6 MPa; **ratio 4.8 ± 4.2** |
| `rainis2009` (new) | abstract | not given | Pouch in two perpendicular tensions and finite simple shear, inverse finite elements, isotropic law: **no difference between the two tensile directions**, and one direction predicts the other; **tension and shear coefficients differ**, so one law did not fit both |
| `rainis2006thesis` (new) | abstract | not given | Pouch and posterior capsule alike, isotropic; recommends one isotropic law with common coefficients; notes the tension-shear discrepancy |

- Moore's ratios are of **linear-region** tangent moduli, at strains beyond those the capsule works at near the ends of range. Rainis's isotropy is of the whole fitted law.
- The two are not reconciled in what can be read. The lead's decision uses Moore's ratios. This report records Rainis's finding beside them, and it turns out to matter (section 3.2).
- Neither abstract gives sex.

**Values used** (`spec.toml` `regions[*].transverse_ratio`):
- inferior 3.3 (`moore2004`, measured);
- posterior 4.8 (`moore2005`, measured);
- anterior 3.3 (judged: Moore's samples were cut along and across the anterior band's axis);
- superior 4.05, the mean of the two studies weighted equally (judged; no superior sample was tested).

### 1.3 The reference (slack) configuration

The brief's candidates, and what was found:

| Candidate | Source | What it gives | Used |
|---|---|---|---|
| The inflated capsule's shape or volume | `guclu2024` (23.15 ± 3.48 mL; the arm's posture is **not stated** in the paper, which C1 took to be at the side) | A volume, not a shape | **Became a check** (below) |
| Measured slack lengths per band | the lines' zero-load lengths from measured taut postures (`nourissat2024`, `moore2010`, `izumi2011`; R18c, OM7, D1) | Posture-independent rest lengths along the bands | **Used**: every meridian's natural length |
| The fold-free posture of the whole capsule | `kim2025capsule` (new, full, CC BY-NC-ND; 6 men, 51 y) | 30° of abduction in the scapular plane, neutral rotation, "minimized folds, wrinkles, and redundancy" | **Used**: the construction posture |
| The inflated strain-free posture | `moore2010` (one man) | 60° of abduction, 10° external, inflated to 5.2 kPa | C1's; run here as a **sensitivity** |

**Why Kim's posture.** It was chosen for what it does to the inputs, before the checks were run on it:
- In Kim's posture every capsule line is slack (the lines' strains there: SGHL −26.5 %, MGHL −25.5 %, anterior IGHL −34.6 %, posterior IGHL −20.2 %, posterior capsule −18.1 %; model-own).
- So every meridian is bowed out to its lines' rest length, and none is built shortened.
- The common inflation bow is then nought. The cavity this gives, **26.5 mL**, is a check against `guclu2024`'s 23.15 ± 3.48 (z +1.0, within the measured spread) rather than an input.
- In Moore's posture two lines' rest lengths are defined (their strain there is nought), and the volume must be imposed by a constructed common bow.
- Neither posture was chosen against `southgate2009`; both were run.

**What Kim's strains say about slack** (judged).
- Kim's strains are counted from the fold-minimised state, not from a strain-free one. At 60° of abduction the inferior capsule is at +0.11 to +0.18 at 15–30° of external rotation, where Southgate's capsule-only shoulders hold far less than 1 N·m (their external end at 60° is 79 ± 26°).
- So the fold-free shape is still slack by some tenths of strain before the tissue carries load. How much is not measured anywhere found (data request).

### 1.4 Sources

| Id | What | Depth |
|---|---|---|
| `rainis2009` (new) | The pouch isotropic in tension; shear differs | abstract |
| `rainis2006thesis` (new) | Isotropic law for pouch and posterior capsule | abstract (full text refused this machine) |
| `voycheck2011diss` (new) | Structural law better; fibre orientations | abstract (in copyright; PDF refused this machine) |
| `kim2025capsule` (new) | Fold-free posture; regional strains at 0–90° of abduction, ±60° of rotation | full (CC BY-NC-ND 4.0; derived values only) |
| Used as registered | `moore2004`, `moore2005`, `debski2003`, `gohlke1994`, `obrien1990`, `dekker2020`, `izumi2011`, `guclu2024`, `southgate2009`, `moore2010`, `drury2011`, `rainis2012`, `voycheck2010` | |

## 2. What was built

**Runtime** (`crates/biomech_arm/src/capsule_membrane.rs`):
- `Reinforcement` (new): per triangle, the fibres' unit direction in the triangle's reference frame and the ratio `r`. The energy per unit reference area is
  `W = W_relaxed(C)/r + (1 − 1/r)·t·W_uniaxial(a·C·a)`.
  - `W_relaxed` is C1's tension-field Veronda–Westmann sheet.
  - `W_uniaxial` is the measured law's uniaxial energy, nought below a fibre stretch of one.
  - Stretched along the fibres with the sheet free across, the nominal stress is the measured law's exactly; across, it is that over `r`. A new unit test checks both, and the gradient test now covers a reinforced triangle.
- The relaxation is applied to the matrix and the fibres separately (constructed; each carries no compression).
- C1's regularisation, balance, contact and joint forces are unchanged.
- `MembraneTriangleDefinition.fibre` (optional; absent in C1's file, which is byte for byte unchanged).
- `GirdleDefinition.capsule_fibre_membrane` (optional, staged; never assembled). Scaling scales it as it scales C1's.

**Builder** (`crates/arm_builder/src/capsule_membrane.rs`, `girdle.rs`, `main.rs`, `variants.rs`):
- `[girdle.capsule_membrane.fibre]` builds a second membrane on C1's ends, regions, laws, thicknesses and joint-volume rule, in its own construction posture, with fibres along the meridians.
- The lines' strains are re-read in that posture.
- Staged, it is written to `models/arm/capsule-fibre-membrane.json`. With `on`, as in the variant `capsule-fibre-membrane`, it takes the isotropic membrane's place in the assembled arm.
- `check_meshes` (off) builds further meshes for the report's convergence check.
- The build report now also gives each membrane's moment at the reference pose.

**Model files:**
- `spec.toml`: the `transverse_ratio` of each region, with provenance, and the `fibre` table.
- `variants.toml`: `capsule-fibre-membrane`.
- `capsule-fibre-membrane.json` (new) and `build-report.md` rebuilt.
- `arm.json` and `capsule-membrane.json` are unchanged.

**The built sheet** (model-own):
- 72 × 18: 1,368 nodes (1,224 free), 2,592 triangles.
- 5,091 mm² in the construction shape: superior 1,692, anterior 1,271, inferior 692, posterior 1,436.
- Meridians 1.22 to 1.52 times their path over the head; largest bow 11.0 mm.

## 3. Against the checks

`crates/biomech_arm/tests/shoulder_capsule.rs`. New tests:
- `the_capsule_fibre_membrane_rotation_range_against_southgate_2009` (fails);
- `the_capsule_fibre_membrane_is_silent_at_rest_and_in_mid_range` (fails).

`the_capsule_membrane_holds_3_nm_where_moore_and_drury_measured_it` now checks both membranes, and passes. The model is read exactly as in C1 (section 2 of its report).

### 3.1 The three models

| Check | Lines (factor 12.10) | C1 membrane (isotropic) | **C2 fibre membrane** | C2 built at Moore's posture (sensitivity) |
|---|---|---|---|---|
| 3 N·m at 60° (54.7°, SD 26 judged) | 54.7° (fitted) | 49.1° (z −0.2) | **47.2° (z −0.3): pass** | 1.83 N·m at 54.7° (3 N·m beyond it) |
| Moment at 54.7° | 3.00 | 5.49 | **5.80** (converged 5.02) | 1.83 |
| Silent at rest (< 0.05 N·m) | 0: pass | 26.1: fail | **5.40: fail** (converged 4.53) | 8.8: fail |
| In the target posture | 0: pass | 18.0: fail | **6.77: fail** | not run |
| Southgate's neutral zero | −13.4° | none | **+2.4°** | none |
| 0°: ER / IR / total | 27.2 / −26.7 / 53.9 | not read | **18.4 / −18.9 / 37.4** (z −3.5 / +3.6 / −3.7) | — / — / 10.9 (z −4.9) |
| 30° | 26.7 / −34.6 / 61.3 | total 37.1 | **36.5 / −26.8 / 63.3** (z −1.8 / +3.1 / −2.5) | total 58.7 (z −2.6) |
| 60° | 23.1 / −20.8 / 43.9 | total 62.1 | **39.4 / −2.0 / 41.4** (z −1.5 / +2.4 / −2.0) | total 71.8 (z −1.4) |
| 90° | 80.1 / 66.6 / 13.5 | total 24.5 | **57.8 / 50.8 / 7.0** (z −0.6 / +2.9 / −1.7) | total 38.4 (z −1.1) |
| Southgate readings outside 2 SD or unreadable | 8 of 12 | 10 of 12 (no zero, so the eight ends are unreadable; totals fail at 0 and 30°) | **8 of 12** | 10 of 12 (likewise) |

The lines and C1 columns are from this round's workspace run (section 6); they repeat C1's values, as their files are unchanged. Southgate's means (SD) are as in C1: 60 (12) / −58 (11) / 118 (22) at 0°; 73 (20) / −67 (13) / 140 (31) at 30°; 79 (26) / −55 (22) / 134 (46) at 60°; 75 (30) / −18 (24) / 93 (50) at 90°.

**Readings.**
- **The fibre membrane is a step, not a solution.** It holds a fifth of C1's moment at rest and, for the first time, has a slack range in neutral. But that range is a third of the measured one, and it still holds 5.4 N·m with the arm at the side.
- **At 60° and 90° the internal end lies on the external side** of the neutral's zero, as the lines' does: the inferior capsule is too tight under internal rotation once the arm is abducted. Southgate saw the inferior capsule tighten at 90° too, but 18 ± 24° on the internal side.
- **Moore's posture is worse in adduction and better in abduction.** Built at 60° the sheet is long where abduction needs it and short where adduction does: a neutral total of 10.9°, while the totals at 60 and 90° pass.

### 3.2 Which part of the law holds the moment

Ignored diagnostic `the_capsule_fibre_membrane_by_part_of_its_law`. The committed membrane is compared with its fibres alone (matrix a millionth) and its matrix alone (the law over `r`, no fibres). Moment about rotation against the scapula, N·m, positive internal:

| Posture | As built | Fibres alone | Matrix alone |
|---|---|---|---|
| 0° abduction, neutral | 0.051 | 0.001 | 0.065 |
| 0°, 30° external | 3.585 | 0.003 | 3.505 |
| 0°, 30° internal | −2.365 | −1.181 | −1.176 |
| 30°, 30° external | 0.500 | 0.001 | 0.496 |
| 60°, 54.7° external | 5.799 | 0.403 | 4.919 |

The same split for the build at Moore's posture: as built 7.27 N·m at 0°/30° external, of which the fibres carry 0.01 and the matrix 6.69.

**Reading (judged, from these numbers).**
- At the lines' measured rest lengths the bands' fibres are slack through the mid-range. They engage only towards their measured taut postures: the posterior fibres under internal rotation with the arm down; 0.40 N·m at Moore's point.
- That is the slack range Southgate measured. The fibres alone would pass the silence check.
- The moment comes from the **matrix**: the sheet's resistance to the in-plane shear and diagonal stretch that twisting the sleeve imposes. Section 3.3 of C1's report shows that geometry.
- So the membrane's verdict turns on the capsule's transverse and shear law at small strain, not on its fibres.
  - Moore's ratios divide the matrix by 3.3–4.8, which is not enough.
  - Rainis found no transverse softening at all, but found shear to differ from tension, in a direction and by an amount the abstract does not give.
- Nothing here licenses a smaller matrix. It would be a fit to the checks. It is recorded as the missing measurement.

### 3.3 Numerics

Ignored diagnostic `the_capsule_membrane_at_rest_by_continuation`. The at-rest balances are not tangled local minima. Started afresh or carried in 40 steps from 60°/10° external or from 30°/0°, the fibre membrane at rest gives:
- 9.234, 9.229 and 9.235 N·m (Moore-posture build), energies within 0.03 %;
- the same agreement at 0°/0° and at 0°/30° external.

C1's membrane likewise: 27.37 N·m about the scapular rotation at rest from a fresh start, 27.37 and 27.38 carried from either posture (some carried steps restarted afresh when a warm balance stalled; counted in the output). So its 26 N·m (about the model's coordinate) is a real minimum of its model, not a solver artefact.

## 4. Mesh convergence

The builder's `check_meshes` (fibre membrane, Kim's posture). Moment about the model's rotation coordinate, N·m; Newton iterations in brackets:

| Mesh | Triangles | 30° external | 54.7° | 75° | At rest |
|---|---|---|---|---|---|
| 48 × 12 | 1,152 | 0.53 (80) | 6.71 (55) | 24.40 (59) | 6.37 |
| **72 × 18** (committed) | 2,592 | 0.41 (75) | 5.80 (63) | 22.22 (46) | 5.40 |
| 108 × 27 | 5,832 | 0.36 (57) | 5.38 (69) | 21.19 (60) | 4.94 |
| 144 × 36 | 10,368 | 0.34 (77) | 5.23 (61) | 20.84 (68) | 4.77 |
| **Extrapolated limit** (derived) | | 0.32 | **5.02** | 20.3 | **4.53** |

- **The observed order is about 2** (1.84–2.16 from the three coarsest meshes). The limit from the two finest meshes agrees with that from the middle three within 0.07 N·m.
- The committed 72 × 18 mesh reads 15 % (54.7°) to 19 % (at rest) above the limit; 144 × 36 within 5 %.
- **Converged verdicts:**
  - the 3 N·m point moves outward by about 1.3° (derived from the curve's slope), to about 48.5°: still a pass;
  - at rest 4.5 N·m: still a fail;
  - Southgate's totals widen by a few degrees: still 8 failures.
- **C1's membrane** converged at first order (7.35, 5.49, 4.24 N·m at 54.7°; extrapolated about 1.7, C1's report). Its mesh also re-ran the volume bisection, which the fibre membrane, needing no inflation bow, does not; that is the likely difference (judged). Its at-rest moment (26.1 N·m on 72 × 18) is an order of magnitude above silence on any mesh.
- The committed mesh stays 72 × 18, as C1's: a check of the full Southgate sweep costs about 6 minutes on it, and no verdict depends on the remaining 15–19 %.

## 5. Recommendation

- **The fibre membrane: not the default.** It passes Moore and Drury's point with no fitted factor. It fails the at-rest silence check (5.40 N·m; 4.53 converged) and 8 of Southgate's 12 readings. Under the owner's rule its abstract-only ratios cannot become a default until those checks pass. Staged: `[girdle.capsule_membrane.fibre] on = false`; variant `capsule-fibre-membrane`.
- **C1's isotropic membrane:** staged, unchanged.
- **The lines:** kept as the default capsule of the moving girdle (itself not the default), flagged (rank 27). All three models fail Southgate, 8 or more of 12.
- **Flags:** `gaps.toml` rank 28 (the ratios, abstract-only, contradicted by `rainis2009`).
- **What is missing** (data requests 1.C2):
  1. the capsule's **transverse and in-plane shear response at small strain**: the full texts of `rainis2009` and the Rainis thesis (tension and shear coefficients of the pouch and posterior capsule), and of `moore2004` and `moore2005` (toe-region moduli, preload);
  2. the **unfolded reference**: a capsule-only moment or regional strain against rotation at 0 and 30° of abduction, counted from a stated strain-free state, by sex;
  3. the fibre orientations as angles (`voycheck2011diss`, `gohlke1994`, `debski2003`), for a second, crossing family.
- **Owner question:** none that this round can answer. Whether the matrix may be softened needs data, not a decision.

## 6. Records, checks and the workspace

**Code:**
- `biomech_arm`: `capsule_membrane.rs` (`Reinforcement`; 1 new unit test, 1 extended), `definition.rs` (`MembraneFibreDefinition`, `capsule_fibre_membrane`), `scaling.rs`; `tests/shoulder_capsule.rs` (2 new checks, 1 extended; 2 new ignored diagnostics; the ignored diagnostics read `KENOMA_CAPSULE_MODEL=fibre`; `KENOMA_CAPSULE_FIBRE_JSON` names another build for sensitivity runs).
- `arm_builder`: `capsule_membrane.rs`, `girdle.rs`, `main.rs`, `variants.rs`.
- No change to `sites.rs` or the wrap code (own-mesh stage 8's files).

**Register:** `girdle.toml` (2 entries), `gaps.toml` rank 28; sources `capsule-c2.toml` (4 new).

**Workspace.** `cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast -- --test-threads=4`, `-j 2`, after merging the base at `a8c23a6c` (soft-tissue ST8). Parsed by binary and test name (`local/c2-scripts/parse_tests.py`, not committed).

| Run | Passed | Failed | Ignored |
|---|---|---|---|
| C1 (its report, before ST8) | 1,588 | 62 | 155 |
| ST8 (its report, before C1) | 1,580 | 60 | 152 |
| **C2** (with both) | **1,588** | **64** | **158** |

- **Two new failures, both new measured checks failing honestly:**
  - `the_capsule_fibre_membrane_rotation_range_against_southgate_2009`;
  - `the_capsule_fibre_membrane_is_silent_at_rest_and_in_mid_range`.
- **The other 62 are the base's own:**
  - C1's three capsule checks, with the same printed values as C1's report (section 3.1);
  - T24's and the hand, elbow, forearm, carpus, nerve and tissue failures the earlier rounds list;
  - `kenoma_desktop::headless::every_lab_renders_as_a_whole_window`. It fails at `shot.time > 0`; earlier rounds record it as environmental, and it failed again when run alone here. No desktop or lab file changed.
- This run was not compared by name with a run of the merged base; no base run was made here (shared machine). No test outside `shoulder_capsule` reads the new code paths: `arm.json` and `capsule-membrane.json` are byte for byte unchanged.
- **New tests:**
  - 1 unit test (passes), and 1 extended to the reinforced triangle (passes);
  - 2 checks (fail);
  - the Moore–Drury check extended to the fibre membrane (passes);
  - 2 ignored diagnostics.
- No measured test was loosened. No model-own value was re-pinned.

| Check | Result |
|---|---|
| `arm_builder --check`, `--volume --check` | pass |
| `KENOMA_VARIANTS=capsule-fibre-membrane,capsule-membrane,mean-bones arm_builder --variants`; `collect_fits.py --check` | built; pass (`variant_nerves.py` not run: it needs the local nerve data) |
| `cargo clippy --profile measure --features biomech/parallel --workspace --all-targets -- -D warnings` | clean |
| `python3 tools/book/sources.py check` | 2,658 sources ok |
| rustfmt on the changed files | clean (the base's own diffs in `muscles.rs` and `elbow/seating.rs` left alone, as C1 and D1 found) |
| `./book/build.sh`; `node tools/labcheck/labcheck.mjs` | built (its usual warnings: the `<run>` tag in the sources page, the search index's size, mdbook-katex's version note); 113 laboratories, 0 failed |
| Proofs | not touched |

**After merging own-mesh stage 8** (`31a6115b`, merged at the end). Stage 8 changed only builder files (`sites.rs`, `muscles.rs`, `atlas.rs`, `mean_bones.rs`, `main.rs`, `variants.rs`), staged sites in `spec.toml`, and two examples; `arm.json` and the runtime crates are unchanged, so no quoted value can move. Re-run after the merge: `arm_builder --check` and `--volume --check` pass (both capsule files unchanged), clippy clean, `sources.py check` 2,658 ok. The workspace was not run again.
