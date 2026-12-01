# Joint round J23: the rigs' validity check, the seated radial dish from its own measurements, and the two laws compared again

Written on 2026-11-30 by joint round J23, on branch `worktree-agent-a6e49c401f1563839`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `07ee1887` (J22 merged).

**Build and timing.** Own `target/`, `measure` profile only; `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. Power was 45 W, with other lanes running (GPU2, tissue round 22, ST5, E4), so no wall times are compared.

**Helper.** One research helper read the literature and wrote no files. Its readings are marked "(helper)". `griswold2023`, `farr2023` and `luenam2021` were re-read here in full from Europe PMC.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here.
- **Judged**: a reading that no number states.
- Unlabelled numbers are the model's own output, from the tests named.

**Words.**
- **Overlap share** (x): the overlap of the undeformed cartilage surfaces over the combined thickness *at the same point*. J22 divided the deepest overlap by the pair's mean thickness; J23's numbers use each point's own thickness, as the law does.
- **Validity bound**: the largest x for which a contact's pressure law is meant (`CartilageDefinition::deepest_valid_overlap`): 0.25 for the −ln (large-strain) law, chosen; 0.30 for the stiffening law, measured.
- **Fault pass**: a measured check that passes only because of a modelling fault (owner, 2026-11-29). It does not count as a pass.

## Summary

1. **Validity check (task 1).** Every contact's overlap in the Kahmann, Markolf and Roth rigs is now checked against its law's bound. The code is `ContactState::peak_overlap_share` (in `biomech`) and `RealElbow::overlap_checks` (in `biomech_arm`).
   - **T4k now fails, honestly.** The base's 67.0 % share (in band) was read with the radial head at 61.7 % of its thickness against a 0.25 bound, and the ulna at 30.8 %.
   - **Markolf's varus share (15.3 %) and every Roth reading of the base are also fault passes.** In Markolf's varus case the ulna is at 96.5 %. In Roth's rig the radial head is at 51–81 %.
   - No band was loosened.
2. **The small contact area was misread, and a real fault sits behind it (task 2).**
   - **Like for like, the area is not small.** The 17–32 mm² came from `real_elbow_seating`, which holds the forearm in the atlas's supination (−78°), where the dish was known to rim-load.
     - In Smithson's own rig (T4h, 100 N, ±45° and neutral) the radiocapitellar film area averaged 91 mm² (46–118), against 76 ± 27 mm².
     - In Kahmann's rig the whole dish bore by 1,000 N (135 of 141 mm²), at 12.35 MPa, against the film's 10.1 ± 3.3 MPa.
   - **The fault: the dish's radius had no source.** The dish was a 12.3 mm sphere taken from `griswold2023` (R14m to J22). Read in full, that 12.3 mm is the radius of the radial head's **convex peripheral rim**, measured on axial MRI at the proximal radio-ulnar joint. It is not the concave dish.
     - The dish's own measurements give **20.6 mm** (derived): its depth at the cartilage, 2.03 mm (`luenam2021`), and its diameter with cartilage, 17.1–18.6 mm (`farr2023`, new).
     - The measured curvatures agree: 21.1 and 18.7 mm (`farr2023`), 20.27 mm (`swieszkowski2001`) and the atlas's 19.3 mm.
     - The old dish was 13.45 mm across, against 17–19 mm measured. It was nearly concentric with the capitellum, so it rim-loaded in every rotation but neutral, the one it was fitted in.
   - **Adopted.** `[seated.dish] radius_mm = 20.6` (seat rule unchanged). The dish is now 17.7 mm across, and its bearing point stays 2–16° from its middle (rim at 25.5°).
3. **The comparison on the corrected dish (task 3): the stiffening law is not adopted.**
   - **What changes with the law.** The curl passes on the stiffening law (17.9 % against 0.30) and fails on the −ln law (25.9 % against 0.25).
   - **One measured check regresses** with the stiffening law: `smithson2021`'s ulnotrochlear film area at full extension and 45° pronation, 47.0 mm² (−ln) against **40.7 mm²** (band 44–110). It is within every law's bound in both runs, so this is an honest regression.
   - **The other rig readings decide nothing.** T4k, Markolf's varus case and Roth's readings fail, or pass only past a bound, under both laws.
   - **The rule.** It allows adoption only if no measured test regresses, so the toggle stays off and nothing is re-pinned.
4. **What still keeps T4k out of range (judged).**
   - **The −ln law cannot be valid in Kahmann's rig for any anatomy.** Kahmann's own measured peak, 10.1 MPa, is x = 1 − e^(−10.1/12.86) = 54 % under that law (derived); −1 SD (6.8 MPa) is 41 %.
   - **Under the stiffening law the measured peak is 23 %** (27 % at +1 SD), inside its 0.30 bound (derived).
   - **What keeps the stiffening law out of range.** At 60° of pronation the radial head already touches at rest, while the ulna's gap stays open. The radius takes 100 % of the load, at 45.7 MPa and 38.8 %.
   - **This is the seat's rotation dependence.** At neutral rotation the radial head instead has a 0.3–0.4 mm gap and the ulna takes all the load. `geyer2025`'s offsets agree that the radius sits wrongly through rotation: the model's neck axis is about 2 mm too volar in pronation (−2.04 against +0.7 mm), and the head travels 1.28 against 1.96 mm (`baeyens2006`).
5. **The mean-bones variant (task 4).**
   - **It takes the fix.** It builds its dish from the same `[seated.dish]` rule and spec value, so the 20.6 mm dish applies to it too.
   - **Its head and capitellum differ.** Its capitellum is larger (11.01 mm bone against the atlas's 10.34; own-mesh stage 3), and its radial head lies 3.42 mm from the capitellum as placed (atlas 7.95).
   - Whether the MULTIS mean radius's own fovea fits a 20.6 mm sphere is for own-mesh stage 4 to measure.
6. **The tissue model is not reached.** The tissue bodies do not use `Foundation` or the elbow definitions; `tissue.json` is unchanged.

## 1. The validity check (task 1)

**Code.**

| Where | What |
|---|---|
| `biomech::joint::contact::ContactState` | `peak_overlap_share`: the largest d/h, each point's overlap over its own combined thickness (with layers) or the foundation's (without). |
| `biomech_arm::real_elbow` | `deepest_valid_overlap(law)` (the one owner of the bounds; `CartilageDefinition::deepest_valid_overlap` calls it); `OverlapCheck`; `RealElbow::overlap_checks(&state)`, covering the humero-ulnar and humero-radial joints and the radio-ulnar, distal radio-ulnar and olecranon contacts the elbow has. |
| `tests/common/validity.rs` (new) | `validity` (pass and text) and `keep_worst` (deepest per contact over a curve). |
| `real_elbow_round9.rs` T4k | The judged share at 1,000 N in 60° pronation counts only with every contact within its bound at every step of that rotation up to 1,000 N. The peaks printed are now local shares. |
| `real_elbow_round9.rs` Markolf | Asserted for the model's default in its three alignments. The shares stay printed only, as before. |
| `real_elbow_round3.rs` Roth | Each reading counts only with every contact within its bound over the 0–5° curve. Solitro and T4h print validity, not asserted (used to apply the fault-pass rule in section 3). |
| `real_elbow_round9.rs` | `radiocapitellar_contact_map_in_kahmanns_rig` (ignored diagnostic): the dish ring by ring at rest and at 100, 400 and 1,000 N; `MAP_ROTATIONS` picks rotations. |

**The base (before the dish fix), −ln law:**

| Rig | Reading (band) | Deepest overlap | Verdict |
|---|---|---|---|
| T4k, 60° pronation, 1,000 N | share 67.0 % (39.0–75.4) | radial head 61.7 %, ulna 30.8 % (bound 25 %) | **FAIL** (was a pass) |
| T4k, same, 100 N | share 92.8 % | radial head 25.9 % | already past |
| Markolf varus, 2 mm gap | 15.3 % (7–27) | ulna 96.5 %, radial head 31.9 % | **FAIL** (fault pass) |
| Markolf held / free | 76.0 % (73–77) / 77.5 % (88–93) | within | pass / FAIL |
| Roth intact, slides free | secant 1.13 (1.25–1.42), slope 1.50 | ulna 34.5 %, radial head 66.7 % | FAIL |
| Roth released, slides free | secant 0.68 (0.38–0.66), slope 0.88 | ulna 49.0 %, radial head 50.6 % | FAIL |
| Roth, all held | secants 2.04 / 2.33 | radial head 81 % | FAIL |

## 2. Tracing the small contact area (task 2)

### 2.1 Where the 17–32 mm² came from

| Test | Forearm | Radiocapitellar area at 100 N | Measured |
|---|---|---|---|
| `real_elbow_seating::contact_area_…` (printed) | atlas reference pose, −78° (supinated) | 28–32 mm² (17 mm² staged law) | `smithson2021` 76 ± 27 mm², at −45°, 0°, +45° |
| T4h (Smithson's own rig, hand-loaded) | −45°, 0°, +45°, 0–90° | 46–118 mm², mean 91 | same |
| T4k (Kahmann's rig) | 60° pronation | 59 mm² film | – |

- **Not like for like.** The seating test holds the forearm where the dish was known to rim-load: in the atlas's supination the capitellum's centre lay 73.6° from the dish's middle, past its 33.1° rim (`elbow-seated-report.md`).
- **Like for like the area was within the measurement.** It was 91 mm² against 76 ± 27 mm².
- **In Kahmann's rig the dish was fully loaded.** The radial head's whole dish bore by 1,000 N (135 of 141 mm²). The peak, 12.35 MPa, lies within about one SD of the film's 10.1 ± 3.3 MPa (`kahmann2023`; extrapolated film).
- **The overlap follows from the measured pressure (derived).** The −ln law puts that pressure at 54 % of the thickness: x = 1 − e^(−p/S).

### 2.2 The contact map: rim loading through rotation (old dish)

`radiocapitellar_contact_map_in_kahmanns_rig`, the old 12.3 mm dish (rim at 33.1°), deepest point at rest and at 1,000 N:

| Rotation | At rest | 1,000 N |
|---|---|---|
| −60° | lateral rim in contact (−0.20 mm), middle open 1.09 mm | lateral rim ring at 57.7 %, 11.1 MPa; middle nearly unloaded |
| −30° | lateral rim touching | 37 % in ring 4 |
| 0° (the fit rotation) | uniform gap 0.30–0.36 mm | every ring 21–25 %, 3.1–3.7 MPa: congruent |
| +30° | posterior rim −0.04 mm | 49.8 % in ring 4 |
| +60° (Kahmann) | posterior rim −0.17 mm, middle +0.33 mm | whole dish, 40.5 % (middle) to 61.7 % (ring 4), 12.35 MPa |

- **Congruent only at the fit rotation.** The dish was congruent only at neutral, the rotation in which its axis was aimed at the capitellum's centre (the committed seat rule, joint round 3). Anywhere else a wedge of 0.3–1.3 mm across it pressed its rim into the capitellum.
- **This is R15's sensitivity.** A 12.3 mm dish on a capitellum of 11.42 mm plus 0.41 mm of clearance is nearly concentric, so a 2° error of its axis puts the bearing on the rim.

### 2.3 The anatomy against measurement

| Quantity | Model (before) | Measured | Source, subjects | Reading |
|---|---|---|---|---|
| Dish curvature at the cartilage | **12.3 mm** | 21.1 ± 3.7 (photograph), 18.7 ± 3.9 mm (CT); 20.27 ± 4.61 mm (largest radius of the concave surface); atlas 19.3 mm | `farr2023` (full; 22 radii, 11 fresh donors, 4 F / 7 M, 78.5 y); `swieszkowski2001` (abstract; 17, all male, 40–70 y); R14m | **wrong** (misread source) |
| What `griswold2023`'s 12.3 mm is | read as the dish | the head's convex peripheral rim, axial oblique MRI at the proximal radio-ulnar joint; outer diameter 24.3 ± 2.1 mm | `griswold2023` (re-read in full; 83, 57 M / 26 F, 43 y; no values by sex) | – |
| Dish diameter | **13.45 mm** (141 mm²) | 17.1 ± 1.9 (min), 18.6 ± 1.9 mm (max), direct, cartilage on; 16.9 / 18.0 on CT | `farr2023` | **too small** |
| Dish depth at the cartilage | 2.0 mm | 2.03 ± 0.20 mm | `luenam2021` (full; 8 elbows of 7 formalin cadavers, 4 M / 3 F) | right |
| Capitellum radius at the cartilage | 11.42 mm (sphere) | 11.9 mm sagittal (IQR 1.7; `griswold2023`); bone 10.7 ± 1.1 sagittal and 13.0 ± 1.1 mm transverse (Giannicola 2023, abstract, helper; 24 M / 26 F) | – | within; the capitellum is not a sphere (a lead, not changed) |
| Dish cartilage | 0.73 mm middle to 1.10 mm rim | 0.77 / 1.10 mm (`miyamura2019`); rim 0.76–1.73 mm, men thicker (Yeung 2015, abstract, helper) | – | within |
| Capitellum cartilage | 0.67–1.23 mm by zone | `miyamura2019`; 1.4 mm mean (Springer 1998, abstract, helper); 0.51–0.59 mm by 1.5 T MRI (`misir2021`, 90 M / 90 F, resolution-limited) | – | within |
| Radial neck's sagittal offset from the capitellum's centre, extension | +0.50 (supination), −1.62 mm (pronation) | 2.4 (IQR 1.5–3.2), 0.7 (0.3–1.4) mm | `geyer2025` (full; healthy group 10 M / 10 F, 28.5 y, helper) | **about 2 mm too volar** (seat; not changed here) |
| Head travel on the ulna, supination to pronation | 1.00 mm | 1.96 ± 0.24 mm | `baeyens2006` (abstract) | short (play; not changed here) |
| Atlas radial head | side wall 10.35 mm radius (20.7 mm across) | 22–24 mm across (`deschrijver2019`, `luenam2021`, `farr2023`) | – | small; the play's oval head carries the measured size |

**The sexes.**
- **Values by sex.** None of the dish's sources gives them (`farr2023`, `luenam2021`, `swieszkowski2001` all male), so the derived radius cannot weight the sexes equally. The subjects' sexes are recorded above.

**The fix.** The 20.6 mm radius is derived as follows:
- **The arithmetic (derived).** A spherical cap through the measured depth and diameter has a radius of (8.925² + 2.03²) / (2 × 2.03) = 20.6 mm.
- **The seat rule is unchanged.** The axis still faces the capitellum's centre at neutral rotation, and the radius is slid until the dish's middle stands 0.41 mm off the cartilage. The radius's slide is therefore unchanged (0.66 mm), and so are the distal radio-ulnar joint and the olecranon's stop.
- **What changes.** Only the dish's sphere, its half-angle (25.5°) and the provenance (now derived).

**Not done (judged).** Three anatomical changes were judged beyond this round:
- **A toroidal capitellum** (sagittal about 10.7, transverse about 13.0 mm). It is from abstracts only.
- **The seat's sagittal offset** (`geyer2025`). Fixing it means changing the committed seat rule or the forearm axis.
- **A wider atlas head.** The play's oval head already carries the measured size.

### 2.4 The new dish (−ln law)

The map, the new dish, the −ln law:
- **At neutral.** The dish stands 0.36–1.39 mm off at rest.
- **At −60°.** The contact sits in rings 1–5 around 14.8° (rim at 25.5°).
- **At 60° pronation.** It bears 2–16° from the middle.
- T5's bearing is 21.6° (supination), 2.1° (neutral) and 16.0° (pronation), with the least gap −0.15 / +0.27 / −0.18 mm. Before, it was 29.5 / 24.9 / 27.6°, against a rim at 33.1°.

| Measured check | Old dish, −ln | New dish, −ln | Note |
|---|---|---|---|
| T6h, ulnotrochlear area at 100 N (44–110 mm²) | 9 of 12 | **12 of 12** | all within every bound |
| T2h, radiocapitellar area pronated > supinated (`smithson2021`) | pass (97 against 46 mm² at 0°) | **FAIL** (59.5 against 67.8 at 0°) | the rim loading made supination small |
| T4h mean share (44.8–70.8 %) | 70.5 | 67.6 | pass |
| T4h radiocapitellar area, mean of 12 (76 ± 27) | 91 mm² | 58 mm² (49–68) | printed |
| T4k at 1,000 N, 60° pronation | 67.0 %, invalid | 69.7 %, invalid (radial head 66.1 %, ulna 28.8 %) | FAIL both |
| Markolf varus / held / free | 15.3 (invalid) / 76.0 / 77.5 | 28.6 (invalid) / **68.8** / 75.2 | the held case now fails (73–77) |
| Roth slides free, intact secant / released secant | 1.13 / 0.68, invalid | 1.35 / 0.47, invalid | fault passes |
| Solitro intact / AOL cut slope; secant at 2 N·m | 1.50 / 1.00; 0.44 | 1.53 / 0.91; 0.39 | all past the bound (printed; ulna 39–71 %) |
| T5m `kim2011` 0 / 10 N (0.61–1.73 mm) | 1.00 / 0.57 | 1.29 / **0.84** | 10 N now passes |
| Geyer supination − pronation (0.8–2.6) | 2.12 | 2.71 | FAIL both |
| Rigs' weighted misfit | 39.0 | 50.5 | Markolf's held (−3.1 SD) and free (−5.7 SD) |

**Reading (judged).**
- **Adopted under the owner's rule.** Measured anatomy removes a fault, the misread 12.3 mm and the rim loading it caused, so it is adopted after this confirming run. The checks that now fail are reported as honest failures: T2h and Markolf's held case.
- **What the old passes rested on.** Markolf's held case passed on a dish that pre-loaded at its rim. The higher misfit is that fault's absence, not a worse elbow.

## 3. The comparison on the corrected dish (task 3)

**Method.**
- **The two runs.** Run A has the toggle off. Run B has `[contact.stiffening] on`, with the model files rebuilt.
- **The set.** Each run covers J22's set (the elbow suites, the seated Kahmann test, the round-17 surveys, the welded-hand curl and the joints labs), plus T4h, Markolf, Roth with Solitro, Geyer's T5, the contact map and `rigs.py contact`.
- **The sensitivity runs.** B = 6 and 12 use `ELBOW_VARIANT=stiffening:B` for T4k and T4h, and J22's rebuilt atlas elbows for the curl. The curl uses the atlas elbow, which this round did not change.
- **The fault-pass rule.** A reading read past a bound does not count. Solitro and T4h were run under both laws with validity printed (`ELBOW_VARIANT=large` and `stiffening:9`).

| Reading (band) | −ln (A) | Stiffening, B 9 (B) | B 6 | B 12 |
|---|---|---|---|---|
| Curl, deepest overlap (bound) | **25.9 %** (0.25) FAIL | **17.9 %** (0.30) pass; 5.75 MPa | 20.3 %; 5.09 MPa | 16.1 %; 6.33 MPa |
| Curl, welded hand | 19.3 %, 2.76 MPa | 14.1 %, 3.63 MPa | – | – |
| T4k 60°, 1,000 N | 69.7 %; radial head 66.1 %, 13.9 MPa; ulna 28.8 % — FAIL (validity) | 100.0 %; radial head 38.8 %, 45.7 MPa; ulna untouched — FAIL | 98.1 %; 47.2 % — FAIL | 100.0 %; 33.1 % — FAIL |
| T4k neutral, 1,000 N (printed) | 11.5 % | 2.9 % | 5.4 % | 1.6 % |
| T4k approach 400–1000 N, mm | 0.791 → 1.113 | 0.452 → 0.620 | – | – |
| Markolf varus (7–27) | 28.6 % FAIL (ulna 53.8 %) | 19.3 % in band, ulna 42.7 % > 30 % — fault pass | – | – |
| Markolf held (73–77) / free (88–93) | 68.8 / 75.2 FAIL | 70.3 / 75.8 FAIL | – | – |
| Roth intact, slides free: secant (1.25–1.42) / slope (1.28–3.17) | 1.35 / 1.81, invalid (radial head 43 %) | 1.77 FAIL / **2.50 pass, valid** | – | – |
| Roth released, slides free: secant (0.38–0.66) / slope (0.57–1.89) | 0.47 / 0.79, invalid | 0.67 / 1.15, invalid (ulna 31.5 %) | – | – |
| Solitro, capsule and LCL on: intact slope / AOL slope / neutral zone / secant | 1.53 / 0.91 / 1.35 / 0.39, all invalid (ulna 39–71 %) | 1.83 (valid) / 1.32 / 1.25 / 0.43, cut curve invalid (ulna 35 %) | – | – |
| T4h mean share (44.8–70.8) | 67.6 pass | 67.8 pass | 67.8 | 67.8 |
| **T6h (44–110 mm²)** | **12 of 12**, all valid | **11 of 12**: 0°, +45° **40.7 mm²**, valid — **regression** | 11 (40.6) | 11 (39.3) |
| T2h | FAIL | FAIL | – | – |
| T5m 0 / 10 N (0.61–1.73) | 1.29 / 0.84 | 1.28 / 0.80 | – | – |
| Biewener | 1.49 / 0.70 / 1.60 | same | – | – |
| Laxity (Liu 2022, 2 SD) | pass: 3.52 / 3.09 / 2.69 / 1.99° | pass: 3.48 / 3.06 / 2.66 / 1.96° | – | – |
| Anterior bundle cut at 30° (gain 1.6°) | +26.0° | +12.4° | – | – |
| LG1: ligament strains | FAIL, 1.502 of failure | FAIL, 1.497 | – | – |
| LG1: `valgus_stiffness_…` (`roth2021`) | FAIL, 1.59 N·m/° | FAIL at its model-own pin (J22) | – | – |
| LG1: `the_real_elbow_agrees_…` | FAIL (pooled failure strain) | FAIL at its model-own pin (least force 149.4 against 150.0 N) | – | – |
| DRUJ glide; olecranon stop first carries | pass; −3.6° | pass; −3.6° | – | – |
| Geyer T5 change (0.8–2.6) | 2.71 FAIL | 2.76 FAIL | – | – |
| Rigs' weighted misfit | 50.5 | 62.8 | – | – |

**Decision (task 3): not adopted.**
- **The regression.** T6h at full extension and 45° pronation is a measured check (`smithson2021`'s ulnotrochlear film area). It passes within every bound on the −ln law (47.0 mm²) and fails within every bound on the stiffening law (40.7 mm²; 40.6 and 39.3 at B 6 and 12).
- **The rule.** It allows adoption only if no measured test regresses, so the toggle stays off.
- **The other differences fall outside the rule.**
  - T4k, Markolf's varus case and Roth's secants fail or are fault passes under both laws.
  - The Solitro secant's −ln pass at 0.39 was read with the ulna at 39–71 %, so it does not count.
  - The curl and Roth's intact slope improve.
- **Nothing is re-pinned.** On the default law the only tests that changed state are T4k (the new validity check) and T2h and Markolf's held case (printed or ignored, the dish).
- **A judged note: the regression is small.** It is 3.3 mm² below the band's edge in one of twelve conditions, and the area falls because the stiffer law takes less overlap. The rule makes no exception for size, and this round makes none.

## 4. What still keeps T4k out of range

**The −ln law (derived).**
- **Arithmetic.** x = 1 − e^(−p/S) with S = 12.86 MPa: 6.8, 10.1 and 13.4 MPa (Kahmann's −1 SD, mean and +1 SD) give 41, 54 and 65 %.
- **Reading.** No anatomy that reproduces Kahmann's measured pressures keeps that law within its 25 %. The bound is a 3.70 MPa cap that measured elbows exceed (J21).

**The stiffening law.**
- **Kahmann's own pressures sit inside its bound.** They are x = ln(1 + p/A)/B: 0.20, 0.23 and 0.26 (derived), within 0.30.
- **The model's 60° rig.** The ulna never engages, and the radius carries all 1,000 N.
- **The gap at rest decides it (the map).** At 60° the dish's posterior part already touches. The ulna's approach under 1,000 N, 0.62 mm, does not close the ulna's gap. At neutral the reverse holds: the radial head is 0.36 mm off, and the radius takes 3 %.
- **The cause (judged): the radial head's height against the ulna changes about 0.5 mm with rotation.** The capitellum's centre lies 3.31 mm off the forearm's rotation axis, so the tilted dish's middle rises and falls on the capitellum as the forearm turns.
- **Measured evidence that the seat through rotation is wrong.** The neck's sagittal offset is about 2 mm too volar in pronation (`geyer2025`), and the head travels 1.28 against 1.96 mm (`baeyens2006`). In vivo, loading moves the contact 1.0 ± 0.5 mm towards the head's centre in pronation (Bian 2021, abstract, helper).
- **No source gives the axis-to-capitellum distance** (helper: `matsuki2010`, Hollister 1994 and Tay 2010 put the axis through the radial head's centre, abstracts).

**For the lead.** Should the next round take the seat through rotation, with the T5 offsets (`geyer2025`) and the head's travel (`baeyens2006`) as targets?
- **What it would change.** The committed fit-rotation rule (owner, 2026-11-17), or the forearm axis's proximal point, which would move the distal radio-ulnar joint and the olecranon stop's fits.
- **What it would unlock (judged).** Until the radial head stops pre-loading in pronation, neither law can be judged on Kahmann's rig.

## 5. The mean-bones variant (task 4)

- **The dish follows the fix.** The variant builds its seated elbow by the same `[seated.dish]` rule, from `models/arm/elbow-spec.toml` (its own spec overrides only the forearm axis and the radio-ulnar fits), so it takes the 20.6 mm dish.
- **Its head and capitellum differ from the atlas's** (own-mesh stage 3):
  - its capitellum is 11.01 mm at the bone (atlas 10.34);
  - its radial head lies 3.42 mm (1.16–6.58) from the capitellum as placed (atlas 7.95).
- **Left to own-mesh stage 4.** Whether the MULTIS mean radius's own fovea matches 20.6 mm, and whether its capitellum centre lies nearer the forearm axis, is for own-mesh stage 4, which re-seats the radio-ulnar joints.

## 6. Data requests (`data-requests.md` 1.J23, listed, never sent)

- Vanhees 2018 and van Riet 2004 (paywalled): the radial dish's long and short diameters and curvature, with sex.
- `kahmann2023`'s per-joint film area at each step (repeating 1.J22): the radiocapitellar share of the 395 mm².
- Pucher 2026 (`kahmann2023`'s group, 50–400 N, native elbows): area and pressure per joint with rotation.
- Bian 2021: in vivo radiocapitellar contact under load in pronation and supination, with the load and the area values.
- Giannicola 2023 full text: the capitellum's sagittal and transverse radii by sex.

## 7. Checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, the corrected dish, toggle off): **1,551 passed, 51 failed, 142 ignored.**
- **Against J22** (1,552 / 50 / 141):
  - The one more ignored test is the new contact-map diagnostic.
  - The one more failure is `real_elbow_round9::t4k_radial_share_in_kahmanns_potted_rig`. It fails on the new validity check: the radial head at 66.1 % and the ulna at 28.8 % against the −ln law's 0.25. That is the intended honest failure.
- **The other 50 are J22's list, failing for the same reasons.** Among them:
  - the curl (25.9 % against 0.25);
  - `ligament_strains_…` (1.50 of the failure strain);
  - `valgus_stiffness_…` (`roth2021`, 1.59 N·m/°);
  - `the_real_elbow_agrees_…` (the pooled failure strain);
  - `the_relaxed_elbow_rests_…` and `flexion_axis_against_the_humeral_shaft_bottlang`.
- **No model-own pin moved**, so nothing was re-pinned.
- **Ignored tests that now fail.** Markolf's (validity) and Roth's (validity) were run in section 3. T4h was failing already (T6h 9 of 12 on the old dish; T2h on the new one).

**Tools.**
- `cargo clippy --profile measure -p biomech -p biomech_arm -p biomech_labs -p arm_builder --all-targets -- -D warnings`: clean, after one type alias for Roth's reading.
- `rustfmt` was run on the changed Rust files (not on the base's unformatted `elbow/seating.rs`, where only two strings and a comment changed).
- `arm_builder --check` and `arm_builder --volume --check` pass. The dish changes only `elbow-seated.json` and `elbow-seated-report.md`.
- `python3 tools/book/sources.py check`: 2,625 sources ok (`farr2023` new; the register entry's derivation is `pooled`).
- `./book/build.sh`: built, with its usual warnings (the mdbook-katex version note, the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched.
- **No tissue run.** The tissue model does not use the joint contact or the seated elbow (`tissue.json` is unchanged).

## Sources

| Id | Citation | Read | Used for |
|---|---|---|---|
| `farr2023` (new) | Farr S et al. 2023, Arch Orthop Trauma Surg 143:1747, doi 10.1007/s00402-022-04460-y (CC BY 4.0) | full | the dish's diameter and curvature |
| `griswold2023` | as registered | full (re-read) | what its 12.3 mm measures |
| `luenam2021` | as registered | full (re-read, Table 1) | the dish's depth at the cartilage |
| Registered before | `swieszkowski2001`, `miyamura2019`, `smithson2021`, `kahmann2023`, `markolf1998`, `roth2021`, `solitro2021`, `geyer2025`, `baeyens2006`, `kim2011`, `biewener2019`, `deschrijver2019`, `misir2021`, `robinson2016cartilage`, `bei2004` | as registered | – |
| Leads (helper, not registered) | Giannicola 2023 (doi 10.1007/s00068-022-02053-3); Vezeridis 2016; Yang 2024 (doi 10.1186/s12891-024-07858-4; capitellum 22.25 mm M, 19.62 mm F across); Yeung 2015; Springer 1998; Miyake 2026; Adams 2024; Bian 2021 (doi 10.1016/j.jse.2020.08.042); France 2024; Pucher 2026; Bachman 2015; Omori 2016; Reddy 2023 (Cureus, doi 10.7759/cureus.41170; fovea depth 2.32 ± 0.48 mm, 30 radii, 8 M / 7 F donors) | abstract or helper | – |
