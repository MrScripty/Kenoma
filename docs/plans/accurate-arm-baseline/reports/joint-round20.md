# Joint round 20: the bias-corrected joint spaces as a measured test, the re-seated carpus staged

Written on 2026-11-28 by lane J. The round was started on `worktree-agent-a5c526ca405db50b5` and stopped early (commit `52c080c8`, its status note), then resumed and finished on `worktree-agent-a42f77b9ab86e3c7e`. That branch was fast-forwarded to `feature/accurate-arm-baseline` and merged the stopped round. It was merged forward to `70218ee0` before the final checks, and to `64dbd230` (publish preparation) at the end. Neither merge changed a model, spec or wrist test.

Sources:
- the lead's brief of 2026-11-28 (decisions 1–4, unchanged on resuming);
- `joint-round19.md`, `carpus-round4.md`, `r30a-wrist-ulnar.md`;
- `tools/research/jr15/`, `jr19/`, `jr20/`.

No helper was used.

**Labels.**
- **Measured** numbers come from this round's runs.
- **Computed here** marks `tools/research/jr20/` (outputs committed as `out_*`).
- **Derived** marks a value computed from sourced values plus a stated rule.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

**Timing.** The CPU limit was 45 W throughout. No solver cost is compared.

## Summary

1. **The like-for-like test is built** (decision 1): `crates/biomech_arm/tests/joint_round20.rs`. It covers the 17 carpal spaces and the DRUJ against the bias-corrected windows.
   - **It fails on the committed model:** 3 of 17 carpal spaces are inside, and the DRUJ reads 0.02 mm against 1.10–1.42.
   - No window is wider than the propagated uncertainty.
2. **The re-seated carpus is staged as the variant `carpus-ct-bias`** (decision 2). It is **not made the default.**
   - **The joint spaces improve:** 14 of 17 are inside (was 3). The DRUJ is unchanged, because the ulna is held.
   - **But one measured check that passes now starts failing.** The wrist's flexion moment at 40° of flexion rises from 15.7 to 16.9 N·m against `delp1996`'s 12.2 (3.7): from +0.95 to **+1.27 SD**, and the test requires under 1 SD.
   - **Gains:**
     - ulnar deviation strength goes from −1.13 to −0.77 SD (its check would pass);
     - across studies, ulnar goes from −0.72 to −0.38;
     - ECU's two Garland levers come closer to their means.
   - **Costs:**
     - four centroid coordinates lie 0.5–0.6 mm beyond the three wrists' own range;
     - ECU's rotation trend gets slightly worse (−2.9 → −3.1 mm);
     - FCU's lever stays flatter than `loren1996`'s.
3. **The ulna-free fit (decision 3), reported only:**
   - ulna − radius: 17.25 → 16.60 mm (−0.2 SD);
   - DRUJ closest-surface space: 0.02 → 0.93 mm, still below the corrected window of 1.10–1.42;
   - the contact's clearance would fall by about 0.75 mm, to about 1.5 mm (derived, first order);
   - olecranon: 3.56 → 3.71 mm, with the olecranon-to-coronoid span at 27.64 mm (+0.1 SD).
4. **Re-measured on both seats (decision 4):**
   - Garland's ECU and FCU levers;
   - FCU's lever against wrist angle beside `loren1996`: the model's zero crossing is at 27.2° ulnar on the base and beyond 30° on the variant, against 21.4°;
   - carpus round 4's rotation test.

## 1. The bias-corrected windows and the measured test (decision 1)

### 1.1 The windows (derived; `tools/research/jr20/windows.py`, `out_windows.json`)

The windows are built in three steps:
- **The raw window** is the three CT wrists' range of the least closest-surface space (`../jr15/ct_relations.json`; `andreassen2026data`).
- **The shift** is joint round 19's bias b, with its standard uncertainty u (`../jr19/out_ct_bias.json`). The bias comes from the cartilage on both facing bones (`miyamura2020`, `moore2011carpal`, `podolsky2019`, `koff2003`), less the three wrists' mean space.
- **The corrected window** is the raw window moved by b, with its half-width h widened in quadrature by u: h' = √(h² + u²) (constructed). This is the same rule `joint_fit.py --ct-bias` applies to each target's SD.

Nothing else widens a window. Each side widens by 0.01–0.22 mm; the joints that take the intercarpal mean bias (u 0.30) widen most.

### 1.2 The test (`crates/biomech_arm/tests/joint_round20.rs`)

**How it measures.** The test reproduces `carpus_reseat.gap` (carpus round 1):
- the signed closest-surface gap, vertex to surface both ways;
- negative by the deepest vertex inside the other bone (generalised winding number above 0.5);
- only vertices within 6 mm of the other bone's box compared.

**The bones:**
- each atlas carpal at its seated placement in the arm definition, read through `common::variant`. The world placement is turned back into atlas millimetres: R = Wᵀ R_w W, t = 1000 Wᵀ t_w;
- the atlas radius;
- the model's ulna (`models/arm/bones/ulna.obj`).

**The DRUJ.** Both bones are clipped to their last 45 mm along the RCS distal axis, as `joint_reseat.clip` does.

**The windows** are recomputed from the same two JSON files. A third test checks them against `out_windows.json` to 1e-4 mm.

**It reproduces the Python scripts exactly.** Every space agrees to 0.01 mm with `write_seating.py` and with `windows.py FIT…`, on both seats.

| Pair | Raw CT window | Bias-corrected window | Committed model | Inside | `carpus-ct-bias` | Inside |
|---|---|---|---|---|---|---|
| Scaphoid–lunate | 0.61–2.11 | 0.90–2.66 | 1.60 | yes | 1.80 | yes |
| Scaphoid–trapezium | 0.41–0.75 | 1.40–1.86 | 0.58 | no | 1.62 | yes |
| Scaphoid–trapezoid | 0.22–0.53 | 1.24–1.73 | 0.39 | no | 1.50 | yes |
| Scaphoid–capitate | 0.36–0.55 | 1.12–1.74 | 0.44 | no | 1.05 | **no** (0.07 short) |
| Scaphoid–radius | 0.62–0.91 | 1.31–1.74 | 0.77 | no | 1.37 | yes |
| Lunate–triquetrum | 0.52–0.78 | 1.39–1.79 | 0.62 | no | 1.54 | yes |
| Lunate–capitate | 0.53–0.77 | 1.30–1.95 | 0.62 | no | 1.50 | yes |
| Lunate–hamate | 0.70–3.86 | 1.29–4.49 | 2.26 | yes | 3.46 | yes |
| Lunate–radius | 0.78–1.55 | 1.16–2.08 | 0.61 | no | 0.71 | **no** (0.45 short) |
| Lunate–ulna | 2.04–4.71 | 2.63–5.34 | 5.59 | no | 5.68 | **no** (0.34 over) |
| Triquetrum–pisiform | 0.60–0.86 | 1.38–2.03 | 0.75 | no | 1.70 | yes |
| Triquetrum–capitate | 2.09–6.96 | 2.68–7.58 | 4.61 | yes | 6.16 | yes |
| Triquetrum–hamate | 0.40–0.44 | 1.35–1.54 | 0.44 | no | 1.43 | yes |
| Pisiform–hamate | 3.83–6.12 | 4.41–6.76 | 4.23 | no | 5.25 | yes |
| Trapezium–trapezoid | 0.12–0.20 | 1.34–1.59 | 0.18 | no | 1.56 | yes |
| Trapezoid–capitate | 0.07–0.45 | 0.88–1.59 | 0.23 | no | 1.10 | yes |
| Capitate–hamate | 0.07–0.29 | 0.84–1.47 | 0.23 | no | 0.85 | yes |
| **Carpal spaces inside** | | | **3 of 17** (raw: 14) | | **14 of 17** (raw: 4) | |
| DRUJ | 0.12–0.28 | 1.10–1.42 | 0.02 | **no** | 0.02 | **no** |

**Test results:**
- `the_carpal_spaces_lie_in_their_bias_corrected_ct_windows`: **FAILS** on both seats. On the base, 14 pairs are outside; on the variant, scaphoid–capitate, lunate–radius and lunate–ulna.
- `the_distal_radioulnar_space_lies_in_its_bias_corrected_ct_window`: **FAILS** on both (0.02 mm against 1.10–1.42).
- `the_bias_corrected_windows_are_the_ones_written_for_the_round`: passes.

The failures are left as measured disagreements and are not loosened.

**The ulna-free fit** (`../jr19/out_joint_fit_bias.json`, through `windows.py`) puts 13 of 18 inside (DRUJ 0.93 mm, out).

## 2. The re-seated carpus, staged (decision 2)

### 2.1 What was built

- **Builder.** `crates/arm_builder/src/main.rs` has a new `prepared_atlas(root, spec)`: the hand seated from `[carpus] seating`, then the ulna corrected and checked against the seating file's record of the ulna.
- **Variant field.** `crates/arm_builder/src/variants.rs` adds `carpus_seating`. A variant with it re-seats the atlas from that file, so every wrist and hand surface and path follows.
- **The staged seating file**, `models/atlas/bodyparts3d/carpus_seating_jr20.json`, written by `tools/research/jr15/write_seating.py --fit ../jr19/out_joint_fit_bias_carpus.json --windows ../jr20/out_windows.json --out …`:
  - joint round 19's carpus-only fit against the corrected targets (`--ct-bias --hold-built --only 1`, misfit 84.6);
  - its `ulna` record is identical to `carpus_seating_jr15.json`'s.
- **The variant entry**, `carpus-ct-bias` in `models/arm/variants.toml`. It keeps the committed `tissue.json`, whose bodies were built on the committed seat (noted there).
- **Tests read the variant.** The wrist, carpus, DRUJ and grasp suites now read the model through `common::variant` (`arm_definition()`, and the new `arm(tendon)`). This covers `carpus*.rs`, `atlas_forearm.rs`, `grasp.rs`, `hand_h2_grip.rs` and `real_elbow_round17`/`18`. Unset, they read the committed files exactly as before.

**Checks that the default is unchanged:**
- `arm_builder --check` passes after the refactor.
- `write_seating.py --check` with no options matches the committed `carpus_seating_jr15.json`.
- With `--fit … --out … --check`, it matches the staged file.

**What the variant changes in the arm** (`models/arm/variants/carpus-ct-bias/`, not committed):
- the midcarpal centre moves 1.1 mm, and with it the wrist centre and the hand;
- the elbow–wrist length goes from 253.8 to 254.9 mm;
- the pisiform's distal pole moves 2.8 mm and FCU's `ligament_end` 1.4 mm;
- 18 of 48 muscles' points move: FCU 2.8 mm, the others 0.9–1.6 mm;
- the radiocarpal centre is unchanged, and so are the rotations: the fit translates the bones only.

### 2.2 The suites, committed against staged (measure profile)

| Suite | Committed | `carpus-ct-bias` | Change |
|---|---|---|---|
| `joint_round20` | 2 of 4 pass | 2 of 4 pass | spaces 3 → 14 of 17 (section 1) |
| `carpus` | 5 of 5 | **4 of 5** | `the_joint_centres_lie_where_the_axes_were_measured` pins the hand's move from the atlas, 4.77 mm (a quote of the model). The staged seat moves it 4.88 mm. It would be re-pinned on adoption; it is not a measurement. |
| `carpus_round2`, `carpus_round3` | pass | pass | – |
| `carpus_round4` | 1 of 2 | 1 of 2 | ECU's rotation trend −2.9 → −3.1 mm (`loren1996` +7.2); section 4.3 |
| `atlas_forearm` | 8 of 12 | 8 of 12 | the same four tests fail, but `wrist_strength_compared_with_measurements` now stops at an earlier, measured check (below) |
| `grasp` | 7 of 9 | 7 of 9 | 3.94 N per newton both; the welded hand's finger flexors 34.5–38.7 → 34.8–39.0 N |
| `hand_h2_grip` | 6 of 7 | 6 of 7 | pinch unchanged (0.27 / 0.47 / 0.00 kg) |
| `real_elbow_round17`, `real_elbow_round18` | pass | pass | the DRUJ's glide and the olecranon stop are unchanged (the ulna is held) |

**Wrist strength** (`atlas_forearm`, `delp1996` and the across-studies test):

| Quantity | Committed | `carpus-ct-bias` | Measured | Check |
|---|---|---|---|---|
| Flexion at 40° of flexion | 15.7 N·m, **+0.95 SD** | 16.9 N·m, **+1.27 SD** | 12.2 (3.7) | within 1 SD: **passes → FAILS** |
| Flexion peak | 19.3 at −35°, +1.9 | 19.2 at −25°, +1.9 | 12.2 (3.7) | fails on both |
| Extension peak | 6.4, −0.3 | 6.4, −0.3 | 7.1 (2.1) | passes on both |
| Radial deviation peak | 9.4, −0.8 | 9.6, −0.7 | 11 (2) | passes on both |
| Ulnar deviation peak | 7.0 at 20°, −1.13 | 7.8 at 20°, **−0.77** | 9.5 (2.2) | within 1 SD: fails → would pass (not reached on the variant) |
| Across studies (extension / flexion / ulnar / radial) | −1.79 / +1.13 / −0.72 / −0.51 | −1.79 / +1.22 / −0.38 / −0.53 | | extension fails on both |
| Holzbaur's five men, flexion ratio | 0.83 | 0.85 | 0.9–1.1 | fails on both |
| Fibre ranges, least FCR / PL | 0.381 / 0.372 | 0.380 / 0.370 | ≥ 0.40 | fails on both |

**Verdict on the lead's rule (measured; judgement on its reading).**
- The joint-space count improves (3 → 14 of 17).
- But a measured check that passes on the committed model, the flexion moment at `delp1996`'s measured peak angle, fails on the staged seat.
- The test function fails on both seats either way, but the claim it now fails on is a new one. I read "no measured test that passes now starts failing" at the level of the measured claim, so **the seat stays staged.**
- The ulnar gain is real, but `r30a-wrist-ulnar.md` section 4 shows that the ulnar test compares unlike postures (Delp's forearm was palm-horizontal). Its improvement should be judged after carpus round 5 makes it like for like.

### 2.3 Centroid residuals against the three wrists' own values (computed here; `jr20/centroids.py`, `out_centroids.txt`)

The joint fit weighs each centroid against the three wrists' mean and sample SD (n = 3, floored at 0.5 mm). With n = 3 the SD is itself uncertain, so the model is also placed against the wrists' own range.

| Coordinate (RCS) | Re-seat off the mean | SD | Three wrists about their mean | Beyond the range |
|---|---|---|---|---|
| Hamate x (ulnar) | +1.43 mm | 0.72 (2.0 SD) | −0.53 to +0.82 | **+0.61** |
| Capitate z (distal) | +1.40 | 0.80 (1.8 SD) | −0.61 to +0.91 | **+0.49** |
| Hamate z | +1.97 | 1.29 (1.5 SD) | −1.17 to +1.39 | **+0.58** |
| Triquetrum x | +2.36 | 1.57 (1.5 SD) | −1.22 to +1.77 | **+0.59** |
| Lunate z | +0.54 | 0.50 (1.1 SD) | −0.27 to +0.28 | +0.26 |
| Lunate x | +0.56 | 0.53 (1.1 SD) | −0.31 to +0.60 | 0 |

- **The re-seat** has 17 of 24 centroid coordinates inside the three wrists' range. The other seven lie 0.05–0.61 mm beyond it.
- **The committed seat** has 23 of 24 inside; lunate z is 0.18 mm beyond.
- **Reading (judgement).** The four worst all move the distal row ulnarly and distally. That is the bias-corrected spaces opening the carpal column by about 1 mm a joint.
  - The CT centroids are not biased by an outward edge (a uniform offset leaves a centroid in place); the spaces are.
  - With the atlas carpals about 0.88 of the CT bones' volume and 5 % shorter (R19a section 5.1; `jr19/out_bone_sizes.txt`), opening the spaces like for like pushes the smaller bones past where the persons' larger bones sit.
  - This is the conflict joint round 19 foresaw. It is a bone-size limit of the atlas, not a fit error.

### 2.4 Each bone's move against the in-vivo carpal kinematics in the registry

| Bone | Move from carpus round 1 (RCS mm; jr19) | Magnitude | Final place against the three wrists (2.3) |
|---|---|---|---|
| Pisiform | (−0.47, −0.96, −4.51) | 4.6 | inside on x and z, 0.08 mm volar of the range |
| Trapezium | (1.69, 2.58, 3.17) | 4.4 | inside on all three |
| Hamate | (0.68, 2.60, 2.08) | 3.4 | x +0.61 and z +0.58 beyond |
| Triquetrum | (0.92, −2.02, −1.65) | 2.8 | x +0.59 beyond |
| Trapezoid | (−0.04, −1.47, 0.94) | 1.7 | inside |
| Scaphoid | (−0.31, 0.92, 0.68) | 1.2 | x 0.05 beyond |
| Capitate | (0.65, −0.29, 0.63) | 0.9 | z +0.49 beyond |
| Lunate | (−0.39, −0.06, −0.74) | 0.8 | z +0.26 beyond |

Against the registry's in-vivo kinematics:
- **`andreassen2026data`** (R19a section 4, computed there):
  - Through a flexion–extension or deviation trial, the capitate's centroid travels 3.9–11.0 mm, the scaphoid's 3.5–7.2 and the lunate's 2.8–5.1.
  - The moves here are smaller than one trial's travel, but they are not motions: the neutral pose is the same posture in which the three wrists' neutral centroids were read.
  - So the like-for-like comparison is the centroid check above, and every move ends inside or within 0.61 mm of the three wrists' range.
- **Rotations are not touched.** The fit translates the bones only, so:
  - the coupling from R19a (0.61 / −0.70 / 0.32), `wolfe2000`'s scaphoid, lunate and capitate rotations and `crisco2005`'s radiocarpal rotations are unchanged;
  - those two papers are registered from abstracts as leads, and give rotations, not neutral positions.
- **`rainbow2013` is not in the registry.** `rainbow2012`, the helical-axis study, is. Its radiocarpal axes pass within 1.6–3.6 mm of the capitate's proximal pole (R19a T-C5). The staged seat leaves the radiocarpal centre where it was and moves the midcarpal centre 1.1 mm. That is inside the axes' 2 mm median scatter (judgement).

**Reading (judgement).** No bone's move contradicts a measured in-vivo position or rotation by more than the three wrists' own spread plus 0.61 mm. The pisiform's 4.5 mm proximal move ends near the middle of the wrists' range (their pisiform z spans 6.6 mm). The cost lies in the distal row's ulnar and distal shift (2.3).

## 3. The ulna-free fit (decision 3; reported, not adopted)

From `../jr19/out_joint_fit_bias.json` (`joint_fit.py --ct-bias`, every unknown free; misfit 58.3, AIC 114.3). The fit sets c 4.71 mm (built 3.91), dr 1.58 (2.34), dv 0.68 (0.81) and o 3.71 (3.56).

| Quantity | Built model | Ulna-free fit | Measured | Change |
|---|---|---|---|---|
| Ulna − radius (M1) | 17.25 mm (0.0 SD) | **16.60 mm (−0.2 SD)** | 17.20 (3.17) | −0.65 mm |
| Ulnar variance | −1.70 mm (−0.4 SD) | −2.51 mm (−0.9 SD) | −1.12 (1.50) | −0.81 |
| DRUJ closest-surface space (the test's measure) | 0.02 mm | **0.93 mm** | corrected window 1.10–1.42 (raw 0.12–0.28) | still out, 0.17 mm short |
| DRUJ space, fit's measure | 0.11 mm (−6.7 SD) | 0.95 mm (−1.9 SD) | 1.28 (0.17) | |
| The contact's clearance (joint round 18: 1.28 mm of layers less the least seat space, −0.95 mm) | 2.23 mm | **about 1.5 mm** (derived, first order: the head 0.75 mm less radial raises the least seat space by up to that much) | – | needs joint round 18's survey re-run |
| Ulnar head's radial place | +2.8 SD | **+4.3 SD** | – | worse |
| Olecranon extension | 3.56 mm | **3.71 mm** | – | +0.15 |
| Olecranon to coronoid tip | 27.50 (0.0 SD) | 27.64 (+0.1 SD) | 27.46 (1.52) | |
| Olecranon tip beyond the radial head (reported) | 26.42 (−2.04 SD) | 26.57 (−1.95 SD) | 29.78 (1.65) | |
| Lunate–ulna space | 5.58 | 6.43 | corrected 2.63–5.34 | further out |
| Carpal spaces in the corrected windows | 3 of 17 | 13 of 17 (capitate–hamate 0.83 is out) | | one fewer than the carpus-only seat |

**Reading (judgement).** Freeing the ulna buys the DRUJ 0.9 mm of space at the cost of the ulnar head's radial place (+4.3 SD), the variance (−0.9 SD) and the lunate–ulna space. It still does not reach the corrected DRUJ window. That agrees with joint round 18: the atlas ulnar head cannot sit on its cartilage in the atlas notch.

## 4. Re-measured after the re-seat (decision 4)

### 4.1 ECU's and FCU's wrist levers against `garland2018` (tendon excursion, forearm mid-prone, mean over the range)

| Lever | Committed | `carpus-ct-bias` | `garland2018` |
|---|---|---|---|
| ECU deviation | 20.2 mm (−1.1 SD) | 20.5 (−1.0) | 23.7 (3.3) |
| ECU flexion–extension | −5.3 (−1.4) | −5.0 (−1.1) | −4.0 (0.9) |
| FCU deviation | 13.3 (+0.4) | 14.2 (+0.6) | 11.7 (4.2) |
| FCU flexion–extension | 13.2 (+0.9) | 13.2 (+0.9) | 11.3 (2.1) |

All twelve of Garland's levers stay within 2 SD on both seats.

FCU's sarcomere length (`atlas_forearm`) is 1.94 / 2.62 / 3.35 µm at 60° of flexion / neutral / 60° of extension on the base, and 2.07 / 2.77 / 3.48 on the variant.

### 4.2 FCU's lever against wrist angle beside `loren1996`

Measured with `joint_round20.rs`, `fcu_deviation_lever_against_the_wrist_angle_beside_loren_1996`, a report for carpus round 5:
- the two heads weighted by peak force;
- the elbow at 90°;
- the forearm neutral or ±60° (judged; Loren gives no angles).

| Ulnar deviation | Base, neutral forearm | Variant, neutral | `loren1996` neutral | Base ±60° spread | Loren pronated / supinated |
|---|---|---|---|---|---|
| −15° | 12.4 mm | 13.0 | 29.6 | 12.6 / 13.0 | 22.2 / 28.8 |
| 0° | 13.9 | 14.6 | 23.0 | 14.2 / 14.4 | 19.0 / 22.0 |
| 10° | 14.4 | 15.1 | 20.2 | 14.8 / 14.8 | 18.1 / 17.5 |
| 20° | **14.0** | 14.5 | **5.4** | 14.4 / 14.3 | 11.5 / 13.0 |
| 25° | 9.9 | 13.0 | −22.1 | 10.3 / 10.2 | 4.3 / 10.8 |
| 30° | −17.3 | 8.3 | −81.4 | −16.9 / −17.0 | −6.4 / 8.5 |
| **Zero crossing, neutral** | **27.2° ulnar** | **beyond 30°** | **21.4°** (R30a, derived) | | 27.3° / 48.9° |

- The model's 14.0 mm at 20° matches what R30a quoted (R26b).
- **The re-seat makes the curve flatter, not more like Loren's.** It is 0.7 mm higher at the neutral wrist, its peak moves later, and it does not cross zero by 30°.
- **The model's curve hardly depends on forearm rotation** (±0.4 mm between ±60°). Loren's pronated and supinated curves differ from its neutral one by up to 4 mm at the neutral wrist.

### 4.3 Carpus round 4's rotation test (`carpus_round4.rs`; fails on both)

| Forearm | Committed | `carpus-ct-bias` | `loren1996` |
|---|---|---|---|
| Supinated, the limit (−85°) | 19.4 | 19.7 | 21 |
| Supinated 60° | 20.3 | 20.6 | 21 |
| Pronated 60° | 17.1 | 17.2 | 28.2 |
| Pronated, the limit (+77°) | 16.5 | 16.6 | 28.2 |
| **Pronated less supinated** | **−2.9 mm** | **−3.1 mm** | +7.2 |

The groove placement is read on the ulna and is unchanged (40.0°, 7.5 mm; that test passes on both).

## 5. For carpus round 5 (R30a's plan)

1. **The committed seat is unchanged.**
   - The variant `carpus-ct-bias` is built by `KENOMA_VARIANTS=carpus-ct-bias cargo run -p arm_builder -- --variants`.
   - The wrist suites read it with `KENOMA_VARIANT=carpus-ct-bias`, so every item of R30a's plan can be measured on both seats.
2. **Item 1 (Delp like for like) bears on the adoption decision.**
   - The staged seat raises the ulnar moment by 0.8 N·m (7.0 → 7.8 at 20°) and the flexion moment at 40° by 1.2 N·m (now +1.27 SD, failing).
   - Whatever round 5 does to the ulnar test should be measured on both seats.
3. **Item 3 (FCU's lever against angle):**
   - the re-seat does not bring the collapse earlier; it makes it later (section 4.2);
   - so R30a's next candidates stand: the pisiform's own motion (`moojen2001`) and the PH insertion's variation (`yamaguchi1998pt`);
   - the model's lack of any rotation effect on FCU is a further disagreement with `loren1996`;
   - the report test in `joint_round20.rs` can become the measured test, once its SD and angles are settled.
4. **Item 2 (ECU's rotation trend)** is independent of the seat (−2.9 against −3.1 mm).
5. **Item 5 (FCU's operating length, `lieber2002`):** the staged seat lengthens FCU by about 0.15 µm throughout (section 4.1). Measure it on both seats.
6. **If the seat is adopted later:**
   - re-pin `carpus.rs`'s 4.77 mm to 4.88 mm, with a comment;
   - rebuild the tissue on the new seat (the variant uses the committed `tissue.json`);
   - re-run `joint_round20` (the DRUJ will still fail until the ulnar head is reshaped).

## 6. For the owner

1. **Adopt the bias-corrected carpal seat?**
   - **For:** 14 of 17 corrected joint spaces against 3, the ulnar strength −0.77 SD against −1.13, and ECU closer to Garland.
   - **Against:**
     - the flexion moment at Delp's measured peak angle goes to +1.27 SD (fails);
     - four centroid coordinates lie about 0.5–0.6 mm beyond the three wrists' range;
     - the corrections rest on whole-bone cartilage means from 2 wrists (`moore2011carpal`).

   The lead's rule says not yet. Should it wait for carpus round 5's like-for-like strength test, or for the own-mesh stage-2 carpal shapes, which may remove the bone-size conflict (2.3)?
2. **The DRUJ** fails the corrected window on every seat tried (0.02 mm; 0.93 with the ulna free). This confirms joint rounds 18 and 19: it waits for bones reshaped from CT.

## Sources

No new sources. Used as registered: `andreassen2026data`, `trentadue2024`, `miyamura2020`, `moore2011carpal`, `podolsky2019`, `koff2003`, `delp1996`, `garland2018`, `loren1996`, `holzbaur2007mom`, `ladelfa2015`, `plewa2016`, `wolfe2000`, `crisco2005`, `rainbow2012`, `moojen2001`, `yamaguchi1998pt`, `lieber2002`, `bodyparts3d-2009`. `rainbow2013`, named in the brief, is not in the registry; `rainbow2012` is the registered study of the same group.

## 7. Checks (after merging `70218ee0`; measure profile, 45 W)

### 7.1 The workspace

`cargo test --profile measure --workspace --no-fail-fast`: **1,466 passed, 26 failed, 122 ignored.**

**Two failures are this round's, and they are deliberate.** They are the new measured test's two comparisons in `joint_round20.rs`:
- `the_carpal_spaces_lie_in_their_bias_corrected_ct_windows`: 3 of 17 inside;
- `the_distal_radioulnar_space_lies_in_its_bias_corrected_ct_window`: 0.02 mm against 1.10–1.42.

They are like-for-like disagreements (section 1) and are not loosened.

**The other 24 are the base's.** The committed model is unchanged (`arm_builder --check` passes). The re-routed wrist tests read exactly the committed files when `KENOMA_VARIANT` is unset, and their outcomes match the per-suite base runs of section 2.2. Each failure and its cause:
- **`atlas_forearm` ×4**, R26b's and carpus round 4's:
  - wrist strength (ulnar −1.13 SD);
  - across studies (extension −1.79);
  - Holzbaur's flexion ratio 0.83;
  - the FCR and PL fibre ranges (0.381 / 0.372).
- **`atlas_shoulder` ×1:** supraspinatus 0.38.
- **`carpus_round4` ×1:** ECU's rotation trend, −2.9 mm.
- **`grasp` ×2:** 3.94 N per newton; the welded hand's finger flexors at 34.5–38.7 N.
- **`hand_h2` ×1:** the index tip forces, from H2f.
- **`hand_h2_grip` ×1:** pinch 0.27 / 0.47 / 0.00 kg.
- **`nerves` ×1:** ulnar strain 6.30 %.
- **`real_elbow` ×1:** the curl's quoted digits (8.686 against 8.684 J; 2097 against 2074 steps). R26b's and later rounds' muscle changes, as joint round 19 found.
- **`real_elbow_round19` ×1:** passive stiffness 2.66 N·m/rad, joint round 19's measured failure.
- **`tissue_muscles` ×1:** a muscle held at both ends.
- **`biomech_labs` chapter-quote tests:**
  - `arm` ×1, the weight curl;
  - `arm_catchup` ×1, beside the bodies;
  - `arm_part` ×5, joint levers and fit-to-person;
  - `interfaces` ×1, the strips;
  - `joints` ×1, 322.65 N quoted as 323;
  - `joints_ct_fit` ×1: `fitting-to-ct.md` does not quote the 4.65° extension stop.

  These are the book pass's items, not this round's.

### 7.2 Other checks

- **Clippy.** `cargo clippy --profile measure --workspace --all-targets -D warnings` is clean, after removing three needless `Ok(…?)` wrappers the re-routing introduced. `carpus`, `carpus_round2` and `grasp` were re-run afterwards, with the same results.
- **rustfmt** was run on `joint_round20.rs`; the other edits are one-line substitutions.
- **The builder.** `cargo run -p arm_builder -- --check` passes, before and after the merge. The variant builds with `KENOMA_VARIANTS=carpus-ct-bias … --variants`.
- **The scripts:**
  - `write_seating.py --check` (default) matches `carpus_seating_jr15.json`;
  - with `--fit … --windows … --out carpus_seating_jr20.json --check` it matches the staged file;
  - `windows.py --check` matches `out_windows.json`.
- **The CT originals.** Under `strace -e openat`, `write_seating.py`, `windows.py` and `centroids.py` never open anything under `models/ct/`. They read only the committed derived `ct_relations.json`, and `joint_round20.rs` reads the same file and the BodyParts3D atlas. So the move of `models/ct/andreassen2026/original/` to `local/` does not affect this round.
- **`python3 tools/book/sources.py check`:** 2,417 sources ok.
- **`./book/build.sh`:** built.
- **`node tools/labcheck/labcheck.mjs`:** 112 laboratories, 0 failed.
- **Proofs:** not touched.

### 7.3 After merging `64dbd230` (publish preparation)

That merge moved Andreassen's original meshes to `local/` and changed no Rust code. Re-run after it:
- `write_seating.py --check`, default and staged: both match;
- `windows.py --check`: matches, and `centroids.py` gives the same output;
- `arm_builder --check`: passes;
- `joint_round20`: the same 2 passes and 2 measured failures;
- `sources.py check`: 2,425 sources ok;
- `./book/build.sh`: built.

The ledger conflict (both entries appended at its end) was resolved by keeping both. The workspace was not re-run after this merge, since no crate changed.

### 7.4 Runs and disk

- One long run at a time, at `nice -n 10`: the builder, the variant, the suites on both seats, the workspace, clippy.
- Only the measure profile was built for the tests. `target/` is 11 GB.
- Free disk fell from 81 to 48 GB during the round, through other lanes as well.
- Scratch files are under `target/scratch/` and were deleted at the end.
