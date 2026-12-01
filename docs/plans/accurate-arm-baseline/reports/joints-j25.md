# Joint round J25: the forearm seated where the capitellum's centre was measured against its axis

Written on 2026-11-30 by joint round J25, on branch `worktree-agent-af8aea8a7bd96f293`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `c251f617` (R52a merged), and `92157c78` was merged before the workspace run.

**Build and timing.** Own `target/`, `measure` profile only; `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. Power was 45 W, with other lanes running (GPU2, tissue round 22, ST5), so no wall times are compared. No helper was used.

**Labels.**
- **Measured**: a published measurement or R52a's CT reading, with its registry id.
- **Derived**: arithmetic here, or a seat fitted here to a measured relation.
- **Judged**: a reading that no number states.
- Unlabelled numbers are the model's own output, from the tests named. "Base" is J24's default (`c251f617`), run here with the same suites; "J25" is this round's default; "B" is J25 with the stiffening law.

**Words.**
- **C**: the capitellum's centre (the model's `humeroradial.centre`).
- **Forearm axis**: the line the radius turns about, from its proximal point (0.4 mm from the radial head's centre, `oki2019`) to its distal point at the ulnar head.
- **Offset**: C less its nearest point on the forearm axis; **+ anterior** along the axis crossed with the flexion axis, **+ lateral** along the flexion axis made square to the forearm axis (R52a's construction).
- **Fault pass**: a measured check that passes only because of a modelling fault (owner, 2026-11-29). It does not count.

## Summary

1. **The measured check (task 1).** `real_elbow_seating::capitellum_centre_against_the_forearm_axis_r52a` compares C against the seated forearm axis with the nine MULTIS donors' mean, sexes weighted equally: +0.33 ± 1.94 mm anterior, +0.68 ± 0.77 mm lateral (`multis-simtk`, `schimmoeller2020`; 4 F / 5 M, 39–65 y, cadavers, straight, unloaded). Band ±1 SD (judged).
   - **Sex and size cannot be separated.** The front-to-back reading follows the radial head's size (r = −0.81, n 9), and the women's arms are the smaller (judged; recorded in the test, the spec note and the register).
   - **Base:** −1.61 / +3.27 mm, FAIL side to side (+3.4 SD).
2. **The re-seat (task 2): derived, through the ulna's seat.** The ulna, with the radius and hand on it, is seated by the committed notch fit (the notch points most nearly one distance from the trochlea) made subject to C lying at the donors' mean against the forearm axis fitted on the moved bones (`[seated.capitellum_offset]`, `reseat = true`).
   - **Why not the axis's proximal point.** Putting it 3.2 mm off the radial head's centre would contradict `oki2019` (0.4 mm) and `vanloon2025` (0.51 mm). Moving the radius on the ulna instead would open the proximal radio-ulnar bone gap from 1.9 to about 4.5 mm (measured here: 1.93 mm base, 2.05 mm J25).
   - **The cost on the notch.** Its points' scatter about the trochlea rises from 0.48 to 0.70 mm rms (the atlas notch's own noise is about 0.5 mm, R14m). Against the notch's fit alone the forearm turns 5.25° (3.6° varus–valgus, 3.7° axial, 0.0° flexion). The radial head moves 2.74 mm, the ulnar head 8.64 mm and the olecranon's tip 2.23 mm.
   - **J25:** +0.33 / +0.68 mm, a pass by construction. On the default it is the seat's calibration, not an independent test.
   - **What it fixes in the geometry.** The dish's axis lies 3.2° off the forearm axis (was 18.9°), the head on its neck 4.3° (published 4.2–9.8°; was 11.8°), and the reference-pose least gap is +0.31 mm (was −1.58 mm).
   - **The fit rotation (owner's rule of 2026-11-17, unchanged).** With a rigid radius, the least gap over the dish through the arc spreads 0.11 mm fitted at neutral, 0.13 mm at −45° and 0.20 mm at +45°. On J24's seat it spread 1.96, 2.99 and 3.36 mm. The point the dish aims at moves 0.94 mm between the fit rotation and either end of the arc (was 4.53 mm). Section 2.3 has the numbers for the owner question.
3. **The mean-bones variant (task 3).** Own-mesh stage 4a's DRUJ contact, olecranon stop and membrane fits were re-run by their committed scripts, in its order, on J24's seat (`collect_fits.py`), so the variant builds again. Its spec keeps `reseat = false`.
   - **Its check:** +0.12 / −0.33 mm. It passes front to back and FAILS side to side by 0.24 mm, as R52a read; this one is independent.
4. **Re-runs (task 4), base → J25.** The rule's results:
   - **New honest failures** (every contact within its law's bound):
     - `smithson2021`'s hand-loaded mean radial share, 64.1 → **78.8 %** (44.8–70.8);
     - its ulnar areas in band, 12 → **7 of 12** (T6h at 0°, +45°: 51.2 → 32.7 mm²).
     - Their cause is not traced (section 3.3).
   - **`kim2011` (T5m): fault pass removed.** 0.89 / 1.39 → **0.42 / 0.61 mm**, FAIL (0.61–1.73). J24 judged its pass a fault pass, because the head moved backwards under the rim pre-load. That pre-load is now nearly gone.
   - **`geyer2025`:** +0.39 / −1.87 → **+2.77 / −2.01 mm**. Supination is now inside 1.5–3.2. Pronation and the change (4.78 mm) FAIL. Along the rotation axis itself it reads +0.51 / +0.53 / −0.09 mm, the measured sign; the neck line's 7.2° cone is most of what is left.
   - **`baeyens2006`:** 0.89 → 0.42 mm, FAIL.
   - **Kahmann (T4k):** 66.7 → 68.5 %, still invalid. The radial head is at 62.1 % and the olecranon, now touching in that rig, at 54.1 %. At 100 N every contact is within its bound, but the radius takes 100 %.
   - **Markolf:** varus 20.8 → 23.2 % (invalid both); held 67.0 → 71.4 % (73–77, FAIL); free 75.1 → 82.0 % (88.2–93, FAIL).
   - **Roth** (slides free): intact secant 1.29 → 1.34, released 0.51 → 0.72, invalid both.
   - **`eckstein1993` (T3o, 1,280 N over the outline):** 52.8–57.1 → 56.1–61.3 %, pass.
   - **Laxity, LG1 and the curl:** the atlas elbow is unchanged, so they are as J24 (curl 26.0 % FAIL).
   - **Others:**
     - the olecranon's stop first carries at −1.4° (was −3.2°, pass);
     - Lee's radiocapitellar gap is +0.47 mm (was −0.29, pass);
     - the relaxed elbow rests at 51.3° (was 49.9°, FAIL), stiffness 0.705 N·m/rad (was 0.580, pass);
     - T2 for the rigid-radius option passes again (J24's new failure).
   - **Already failing and worse (ignored tests):**
     - the forearm and flexion axes now pass 0.3 mm apart at 97.3° (`veeger1997` about 4 mm, 94–96°; was 1.6 mm, 94.4°);
     - the carrying angle is −1.9° (was −1.4°; `vanroy2005` 11.6 ± 3.2°).
5. **The stiffening law (J22's toggle) on J25: not adopted.** Two measured checks regress within every bound:
   - `eckstein1993`'s 1,280 N fraction falls 56.1–61.3 → **42.0–47.3 %** (FAIL);
   - the hand-loaded ulnar areas in band fall 7 → **4 of 12**.
   - The curl passes on it (17.9 %). No confirming run was needed. Nothing was re-pinned.
6. **A finding for the lead (judged): the capitellum sits on the flexion axis by construction.** The atlas humerus is fitted with "a ball for the capitellum centred on the axis". R52a found the donors' C 1.9–4.3 mm off their fitted flexion axis. So in the model an axis that passes near C must pass near the flexion axis. That is why `veeger1997`'s 4 mm gets worse here; the variant reads 0.1 mm too. Seating the capitellum's ball off the flexion axis as measured is the change that would let both measurements hold. It may also bear on Smithson's shares (not tested).
7. **The tissue model is not reached.** The change rewrites `elbow-seated.json` and its report, and the seated contact files `elbow-druj.json`, `elbow-olecranon.json` and `elbow-forearm-paths.json`. `tissue.json`, `arm.json` and the atlas `elbow.json` are byte-identical, so tissue round 22 is unaffected.

## 1. The measured check

**The test.** `crates/biomech_arm/tests/real_elbow_seating.rs`, `capitellum_centre_against_the_forearm_axis_r52a`. It reads C, `seating.forearm_point`, `seating.forearm_axis` and `humeroulnar.axis` from the seated definition, as R52a's `model_offset` does, and asserts both readings within ±1 SD of the donors' mean.

| Arm | Anterior (mm) | Lateral (mm) | Verdict |
|---|---|---|---|
| Donors, sexes equal (R52a; `multis-simtk`) | +0.33 ± 1.94 (F +1.59, M −0.93) | +0.68 ± 0.77 (F +1.17, M +0.20) | – |
| Base (J24's seat) | −1.61 (−1.0 SD) | +3.27 (+3.4 SD) | FAIL |
| **J25 default** | **+0.33** | **+0.68** | pass (calibration) |
| Mean-bones variant (not re-seated) | +0.12 (−0.1 SD) | −0.33 (−1.3 SD) | **FAIL** by 0.24 mm, independent |

The variant was checked by `tools/research/ownmesh3/variant_tests.sh` (the variant's files copied over the committed ones, restored after).

## 2. The re-seat

### 2.1 What was built

| Where | What |
|---|---|
| `arm_builder` `elbow/seating.rs` | `seat_ulna` takes an optional `OffsetGoal`. The notch's spread is minimised under a penalty on C's miss against the forearm axis, raised in six steps from 1e2 to 1e7 per m² from the unconstrained seat. The axis comes from the last seat's fit, taken back into the ulna's atlas pose and carried with the ulna. Then the forearm is placed and refitted (`place_forearm`, the old step 2 unchanged), and the miss is corrected three times. The miss is under 0.01 mm. `capitellum_offset` is R52a's construction. |
| `elbow-spec.toml` | `[seated.capitellum_offset]`: `source = "multis-simtk"`, 0.33 / 0.68 mm, SDs 1.94 / 0.77, `reseat = true`, and a note with the subjects, sexes, method and the sex–size caveat. |
| The variant's `fits/elbow-spec.toml` | `reseat = false`, with the note. |
| Register | `elbow.toml`: `seated.capitellum_offset.anterior_mm`, `.lateral_mm`, `.sd_mm`. |
| Report | `elbow-seated-report.md` gains two lines: the capitellum against the axis (the fit alone, the measured place, the seat, the notch's scatter and the move), and the fit rotation's sensitivity. |
| Re-fitted on the new seat, by their committed scripts | `tools/research/jr17/druj_contact.py --write` (clearance 2.32 mm, was 2.23; 771 notch points), `olecranon_contact.py --write` (the tip's layer meets at +1.23°, was −1.58°; bone at −2.19°, was −4.65°), `jr10/forearm_paths.py --write` and `jr11/forearm_restraints.py --write`. `druj_axis.py` on the new seat gives misfit 13.14 at no move (13.35 adopted), so the axis's distal point stands. |

**With `reseat = false` the builder reproduces J24's `elbow-seated.json` byte for byte.** That checks the refactor.

### 2.2 The seat against the notch's fit alone (`elbow-seated-report.md`)

| | Notch's fit alone (J24) | J25 |
|---|---|---|
| C against the axis, anterior / lateral | −1.61 / +3.27 mm | +0.33 / +0.68 mm |
| Notch points' rms about their mean | 0.48 mm | 0.70 mm |
| Ulna moved from the atlas (at the notch's middle), turned | 2.48 mm, 6.19° | 3.06 mm, 0.95° |
| Forearm axis to flexion axis; least distance | 85.6°; 1.6 mm | 82.7°; 0.3 mm |
| Radius slid along the axis | 0.82 mm | 1.16 mm |
| Dish axis off the forearm axis; C off the head's line | 18.9°; 3.82 mm | 3.2°; 0.66 mm |
| Head on its neck (published 4.2–9.8°) | 11.8° | 4.3° |
| Reference-pose least gap (rigid) | −1.58 mm | +0.31 mm |
| Carrying angle, seated (`vanroy2005` 11.6 ± 3.2°) | +0.3° | −1.9° |
| Proximal radio-ulnar bone gap (least) | 1.93 mm | 2.05 mm |

**Reading (judged).**
- **The relation, not the notch, fixes the seat.** The joint's notch surface is laid as the trochlea's mate whatever the seat, so the scatter's rise does not change the joint surface. The atlas notch's 59 points lie 2–5 mm from the trochlea either way. The carrying angle and the axes' distance move further from measurement (section 4).
- **The J25 seat turns the ulna less from the atlas (0.95°) than the notch's fit alone (6.19°).** So the measured relation is nearer the atlas's own drawing than J24's seat was.

### 2.3 The fit rotation (for the owner question)

The rigid radius's least gap over its dish (mm, cartilage to cartilage; 0.41 mm at the dish's middle in the fit rotation), printed by the builder:

| Seat | Dish fitted at | −77° | −45° | 0° | +45° | +60° | +77° | Spread |
|---|---|---|---|---|---|---|---|---|
| J24 | −45° | −0.02 | +0.42 | −0.23 | −1.69 | −2.17 | −2.57 | 2.99 |
| J24 | **0° (the rule)** | −1.54 | −0.40 | +0.42 | −0.26 | −0.73 | −1.37 | 1.96 |
| J24 | +45° | −2.94 | −2.01 | −0.38 | +0.42 | +0.33 | +0.03 | 3.36 |
| J25 | −45° | +0.39 | +0.42 | +0.39 | +0.33 | +0.31 | +0.29 | 0.13 |
| **J25** | **0° (the rule)** | +0.31 | +0.37 | +0.42 | +0.40 | +0.38 | +0.35 | **0.11** |
| J25 | +45° | +0.22 | +0.27 | +0.36 | +0.42 | +0.41 | +0.40 | 0.20 |

**With the play and the joint's balance** (`real_elbow_round9`, the default seat, unloaded), the radiocapitellar least gap is:

| | −45° | 0° | +45° | +60° |
|---|---|---|---|---|
| Base | −0.011 | +0.026 | −0.113 | −0.155 |
| J25 | +0.085 | +0.086 | −0.007 | −0.032 |

**Reading (judged).**
- **The neutral fit is now the least-spread choice of the three.** Its spread over the arc (0.11 mm) is a fifth of a millimetre or less from the alternatives, against 2–3 mm on J24's seat. A least-squares fit over the arc would differ from neutral by under 0.1 mm of gap.
- **A suggested question for the owner.** "On the re-seated forearm, the dish's fit rotation changes the radial head's gap by at most 0.1 mm over the arc (it changed it by 2 mm before). Keep fitting at neutral?" The recommendation (judged) is to keep it.

## 3. Re-runs

The suites `real_elbow`, rounds 3, 4, 5, 8, 9, 14, 17, 18, 19, `real_elbow_seating` and `atlas_forearm` were each run with `--include-ignored` three times: base, J25 and B (logs not committed). The joints labs and `ligament_solids` were run in the workspace run (J25) and once for B.

### 3.1 Verdict changes, base → J25

| Test | Base | J25 | Note |
|---|---|---|---|
| `real_elbow_seating::capitellum_centre_against_the_forearm_axis_r52a` (new) | FAIL | pass | calibration on the default |
| `real_elbow_round3::t2_rotation_sweep_of_the_dish` (ignored) | FAIL | pass | J24's rigid-radius option failure gone |
| `real_elbow_round4::t5_head_travel_with_the_muscles_acting` (ignored) | pass | **FAIL** | `kim2011`: J24's fault pass removed |

**Every other verdict in these suites is unchanged.** `t4h_hand_loaded_share_with_t2_and_t6_rejudged` failed already (on T2h), and now also fails on its share and T6h.

### 3.2 Readings (the default seat, −ln law)

| Reading (band) | Base | J25 | B (stiffening) |
|---|---|---|---|
| C against the axis, ant / lat (±1 SD of +0.33 / +0.68) | −1.61 / +3.27 FAIL | +0.33 / +0.68 | same |
| Geyer T5, supination / pronation (1.5–3.2 / 0.3–1.4) | +0.39 / −1.87 | **+2.77** / −2.01 | +2.74 / −2.00 |
| Geyer T5, change (0.8–2.6) | 2.26 | 4.78 FAIL | 4.75 |
| Along the rotation axis, sup / neutral / pron | −2.05 / −1.51 / +0.16 | +0.51 / +0.53 / −0.09 | +0.49 / +0.56 / −0.09 |
| T5 head travel (`baeyens2006`, 1.5–2.5) | 0.89 | 0.42 FAIL | – |
| T5m `kim2011`, 0 / 10 N (0.61–1.73) | 0.89 / 1.39 (fault pass) | 0.42 / 0.61 **FAIL** | 0.42 / 0.61 (10 N pass at the edge) |
| T4k 60°, 1,000 N (39.0–75.4) | 66.7 %; radial head 67.5 % | 68.5 %; radial head 62.1 %, olecranon 54.1 % — invalid | 100 %; radial head 36.8 % > 30 % — invalid |
| T4k 60°, 100 N | 100 %; radial head 25.9 % > 25 % | 100 %, every contact within | – |
| T4k neutral, 1,000 N (printed) | 8.5 % | 28.8 % | – |
| Markolf varus / held / free | 20.8 (invalid) / 67.0 / 75.1 | 23.2 (invalid) / 71.4 / 82.0 | 14.6 (invalid) / 72.3 / 82.6 |
| **T4h mean share (44.8–70.8)** | 64.1 % pass | **78.8 % FAIL** | 79.6 % |
| **T6h in band (44–110 mm²)** | 12 of 12 | **7 of 12** | 4 of 12 |
| T6h, 0°, +45° | 51.2 mm² | 32.7 | 28.6 |
| T4h membrane / TFCC share, 0°, neutral (19 / 6–18) | 15.5 / 8.5 % | 6.9 / 4.2 % | – |
| T2h (`smithson2021`, pronated > supinated) | FAIL (0°, 60°, 90°) | FAIL (0°, 30°) | FAIL |
| **T3o `eckstein1993`, 1,280 N over the outline (55–80 %)** | 52.8–57.1 % | 56.1–61.3 % pass | **42.0–47.3 % FAIL** |
| Roth slides free, intact / released secant | 1.29 / 0.51, invalid | 1.34 / 0.72, invalid | 1.75 / 0.95 |
| Solitro (capsule and LCL on): intact / AOL-cut slope | 1.51 / 0.91, invalid | 1.53 / 0.79, invalid | 1.85 / 1.14 |
| Lee's radiocapitellar gap at rest, 30° (≤ 0.55) | −0.29 | +0.47 | +0.47 |
| Olecranon stop first carries (beyond −0.8°, `cdc-normal-rom`) | −3.2° | −1.4° pass | −1.4° |
| DRUJ glide (`matsuki2010` 3.9 ± 1.5) | 2.51 mm | 2.57 mm pass | 2.57 |
| Biewener 40 N | 1.49 / 0.70 / 1.60 | same | same |
| Relaxed rest (`wiegner1986` 73 ± 10) / stiffness | 49.9° / 0.580 | 51.3° / 0.705 | 51.3° / 0.706 |
| Forearm to flexion axis, angle / distance (94–96°, about 4 mm) | 94.4° / 1.6 mm | 97.3° / 0.3 mm | – |
| Carrying angle, seated (5.2–18.0) | −1.4° | −1.9° | – |
| Curl, deepest overlap (atlas elbow; bound) | 26.0 % (0.25) FAIL | 26.0 % FAIL | **17.9 %** (0.30) pass |

### 3.3 What changed in the hand-loaded rig (judged; not traced)

**What changed.**
- In Smithson's rig the radius carries 70–91 % across the twelve postures (58–70 % before).
- The ulna's film area falls to 33–62 mm² (51–86 before).
- The membrane's and the TFCC's shares halve (15.5 → 6.9 % and 8.5 → 4.2 % at 0°, neutral).

**Candidates, not separated in this round.**
- **The membrane.** The forearm's paths were re-run on the new seat, and less load crosses at the membrane.
- **Load-line geometry.** The forearm sits 2.2° further into varus (carrying angle), and its axis passes 0.3 mm from the flexion axis instead of 1.6 mm, so the hand's load line moves to the radial side.
- **Where the gap closes.** The ulnotrochlear least gap at rest is now 0.000 mm and the radiocapitellar +0.09 mm. A Smithson load closes the radial side first.

A diagnostic round would hold one of these fixed at a time. Since every contact is within its bound, the failure is honest, not a fault pass of the base undone.

## 4. Disagreements this round makes visible

| Quantity | J25 | Measured | Reading |
|---|---|---|---|
| C against the forearm axis | +0.33 / +0.68 mm | +0.33 ± 1.94 / +0.68 ± 0.77 mm (9 MULTIS donors, sexes equal) | met by the seat (calibration) |
| Forearm axis to flexion axis, least distance | 0.3 mm | about 4 mm (`veeger1997`, abstract); 96.3° (`nikooyan2011`) | worse (1.6 mm before). **The model centres C on the flexion axis; the donors' C lies 1.9–4.3 mm off their fitted flexion axis (R52a section 1.5).** |
| Carrying angle | −1.9° | 11.6 ± 3.2° M, 16.7 ± 2.6° F (`vanroy2005`) | worse (+0.3° by the builder's reading before; −1.4° by the test's) |
| Smithson's hand-loaded share | 78.8 % | 57.8 ± 13.0 % (`smithson2021`) | new failure |
| Geyer's neck line, pronation | −2.01 mm | 0.7 (0.3–1.4) mm | still fails; the axis itself now reads −0.1 mm, so the neck line's cone is most of the rest |

## 5. Checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, J25's default, toggle off, after merging `92157c78`): **1,555 passed, 51 failed, 144 ignored**.
- **The 51 are the failures E4 counted by addition after merging J23 and J24** (1,554 / 51 / 144), failing for the same reasons. The one more pass is the new capitellum check. Among them:
  - T4k (validity: radial head 62.1 %, olecranon 54.1 %);
  - the curl (26.0 % against 0.25);
  - `ligament_strains_…`, `valgus_stiffness_…` and `the_real_elbow_agrees_…` (LG1);
  - `the_relaxed_elbow_rests_…` (51.3°);
  - `flexion_axis_against_the_humeral_shaft_bottlang`;
  - the hand, wrist, strength, tissue and GUI tests of other lanes.
- **The verdicts this round changes are in ignored tests** (section 3.1): T2's rigid option (pass), `t5_head_travel_with_the_muscles_acting` (now fails), and T4h's share and T6h (it failed already on T2h).
- **No model-own pin moved**, so nothing was re-pinned.

**Tools.**
- **clippy** (`biomech_arm`, `biomech_labs`, `arm_builder`, all targets, `-D warnings`): clean.
- **rustfmt** was run on `real_elbow_seating.rs`. `elbow/seating.rs` keeps the base's three old diffs only.
- **The builder.** `arm_builder --check` and `arm_builder --volume --check` pass. With `reseat = false` the builder reproduces J24's `elbow-seated.json`.
- **The variant.** `KENOMA_VARIANTS=mean-bones arm_builder --variants` builds, and `collect_fits.py --check` passes.
- `python3 tools/book/sources.py check`: 2,632 sources ok (no new sources).
- `./book/build.sh` built, with its usual warnings (the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs were not touched.
- **No tissue run.** `tissue.json` is unchanged.

## 6. Data requests (`data-requests.md` 1.J25, listed, never sent)

- `veeger1997` full text: the forearm axis's least distance from the flexion axis, with its SD, the subjects' sex, and where along the flexion axis the forearm axis crosses (against the capitellum's centre).
- A measurement, repeating 1.R52a's ask in living elbows of both sexes: the capitellum's centre against the forearm axis under muscle load, and against the flexion axis.

## Sources

No new registry entries.

| Id | Read | Used for |
|---|---|---|
| `multis-simtk`, `schimmoeller2020` | data, via R52a's reading of own-mesh stage 1 | the target and the check |
| `oki2019`, `vanloon2025` | as J24 | why the axis's proximal point stays |
| `galik2007` | abstract | side to side agrees |
| `veeger1997`, `nikooyan2011`, `vanroy2005`, `smithson2021`, `kahmann2023`, `markolf1998`, `roth2021`, `solitro2021`, `eckstein1993`, `geyer2025`, `baeyens2006`, `kim2011`, `matsuki2010`, `biewener2019`, `cdc-normal-rom`, `wiegner1986` | as registered | the re-runs |
