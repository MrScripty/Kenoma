# Elbow round E2: ECRB's line at Bernholt's proximal point, confirmed and re-judged

Written on 2026-11-30 by elbow round E2, on branch `worktree-agent-a9987a1899ee8a716`, fast-forwarded to `feature/accurate-arm-baseline` at `f68bb4c4` (R50a merged), then merged with it again at `e319e91a` (lane GPU1). CPU limit 45 W; other lanes (GPU1, tissue round 22, ST5, J21) were running, so no wall times are quoted. No helper. Every build and run used the main checkout's shared `target/`, release profile, `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`.

**Labels.**
- **Measured** marks a value as a source prints it.
- **Derived** marks arithmetic on sourced or model values.
- **Judged** marks a reading that no measurement decides.
- Every other number is the model's own output, read from a test's print or a probe (`crates/biomech_arm/examples/elbow_parts.rs`, outputs in `tools/research/e2/`).

## Summary

1. **The change (the lead's decision on R50a).** ECRB's line origin moved from the midpoint of `bernholt2020`'s footprint (EL + 10.3 distal, 11.85 anterior, 2.3 medial; constructed) to its proximal point (EL + 0.1 proximal, 5.5 anterior, 3.7 medial), placed by the builder's site rule (`models/arm/spec.toml`, `kind = "judged"`: the point is measured, its use as the line's origin judged). It lands 0.6 mm from the staged tissue body's tendon-of-origin point, which uses the same Bernholt point by the atlas's own landmarks.
2. **R50a's derived levers, confirmed by running them** (elbow flexion moment arm, mm, positive flexes; build report):

   | Forearm | 0° | 60° | 85° | 90° | 110° |
   |---|---|---|---|---|---|
   | R50a, derived | −0.2 | +4.3 | +5.1 | – | +4.9 |
   | mid-prone (0°) | +0.7 | +4.58 | +4.96 | +4.92 | +4.40 |
   | mean over ±30° | – | +4.55 | +4.95 | – | +4.42 |
   | −75° (palm up) | 0.0 | +4.3 | – | +5.0 | +4.7 |
   | +60° (palm down) | +0.6 | +4.4 | – | +4.8 | +4.3 |

   Within about 1 mm of R50a's arithmetic at every angle; closest with the forearm palm up. Before: +4.9 / −2.2 / ≈−4.9 / −5.3 / −6.6 mm mid-prone. The tendon slack length rose 195.1 → 205.4 mm (the operating rule re-applied on the new path).
3. **New test `the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do` passes** (`atlas_forearm.rs`). Criterion as the body's test: flexion inside the three arms' range at 60, 85 and 110° (0.7–13.9, 1.3–17.0, 3.4–19.7 mm, from `a_ettema1998_table2_elbow_forearm_moment_arms.csv`), asked both mid-prone and as the ±30° mean of Ettema's truncated fit. The staged body's own test (ignored) was re-run on the rebuilt `tissue-forearm.json` (section 4).
4. **Gray.** `three_forearm_extensors_assist_elbow_extension_as_gray_says` is now `ecu_and_extensor_digitorum_assist_elbow_extension_as_gray_says`: ECU and ED at 0° and 90°, with p. 456 cited in a comment and p. 323's grouping explained. It passes (ECU −2.91 / −4.70, ED −2.71 / −0.97 mm). Not a loosening: Gray never gave ECRB an elbow action.
5. **Lieber, printed** (`ecrb_sarcomere_change_with_elbow_beside_lieber_1997`; rigid tendon, forearm +60°, wrist straight): model 3.45, 3.41, 3.32, 3.20 µm at 0, 30, 60, 95°, a net −0.26 µm. Lieber's groups (R50a, derived from Fig. 2): −0.17 µm (minimum at 30°, 7 patients) and +0.19 µm from the rounded group means (R50a's text gives +0.21); pooled by number −0.00 µm. The model lies 0.09 µm beyond the shortening group. Not asserted (tennis-elbow patients, unchecked wrist, no spreads, the sexes within each group not reported).
6. **Re-judged** (section 3):
   - **Holzbaur wrist extension: 0.454, passes its window (0.45–0.70) by 0.004.** The window is the model's own (centred on the earlier shortfall), so this is not agreement with the men; the model holds less than half their extension, and across the six other studies of men it is −1.77 SD (a failing test). Not judged a fault pass: ECRB now acts from its own measured footprint with levers inside Ettema's. Stage 4b's fault-pass verdict rested on the misread Lieber values and is withdrawn; the pre-4b pass is still judged not like for like (atlas origin on ECRL's footprint, levers to +19 mm, beyond Lieber's bound; R50a, judged).
   - **Holzbaur elbow extension: 0.806 (0.812 before), flexion 0.94 (0.93).** At M2's size ECRB's 0.27 N·m of extension became 0.34 N·m of flexion; extension 48.93 → 48.65 N·m. Still a pass of a model-own window (0.7–0.9, Q2); it says nothing about the men.
   - **The relaxed rest: 51.4° (−2.16 SD), fails** (51.2°, −2.18 before). ECRB's relaxed pull at 50–60° is +0.004 N·m (E1: −0.001 to −0.003 under stage 4b, +0.016 with the atlas origin). The muscles' zero moves 53.5° → 53.8°, not back towards 58.1°: the atlas origin's larger lever, not ECRB's sign, carried the pre-4b quarter. The rest now waits on the triceps's lever against angle (E1).
7. **Workspace: 1,549 passed, 46 failed, 141 ignored** after merging GPU1 (8 new tests, all passing); 1,541 / 46 / 141 before it by count (Q2: 1,537 / 48 / 141; two new tests here). 13 pass → fail were all model-own quotes or windows and are re-pinned with comments naming E2; two more tests that fail on the base on a measurement or a chosen limit had model-own quotes in front of that check, re-pinned too (section 5); 2 fail → pass (Gray, Holzbaur wrist); no measured test loosened. Every one of the 46 fails on the base too (section 5).
8. **Tissue.** `tissue-forearm.json` changed (ECRB's cut is square to the line's first span: insertion cap 77.3 → 78.3 mm², origin cap 99.3 → 97.4 mm²). **`tissue.json` did not change.** Tissue round 22 should take the new `tissue-forearm.json`. `arm_builder --check` and `--volume --check` both pass.

## 1. The change

- `models/arm/spec.toml`, ECRB's `origin.site`: `proximal_mm = 0.1, anterior_mm = 5.5, lateral_mm = -3.7, kind = "judged"`; the note gives Bernholt's Table 2 point with its 95 % CI, the subjects (10 men, 42 y; the female half recorded as missing, not filled), the midpoint it replaces and why (R50a section 3: the capsular distal 20.4 % is not humerus-fixed).
- The site rule put the point on the bone's nearest surface point, 0.6 mm from the target; 15.8 mm from the atlas contact centre (26.5 mm for the midpoint).
- The build report's "forearm extensors at the elbow" paragraph (from `spec.toml`) was rewritten: it still quoted Gray p. 323 and the pre-4b atlas levers.
- `arm.json`: ECRB's humeral point and slack length only. `build-report.md`: ECRB's site note, its three elbow-lever rows, its forearm-rotation row, its fibre-range row and its clearance rows.

## 2. Tests added or changed

| Test | Kind | Result |
|---|---|---|
| `atlas_forearm::the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do` | new, measured (`ettema1998`, 3 embalmed arms, sex and age not reported) | passes |
| `atlas_forearm::ecu_and_extensor_digitorum_assist_elbow_extension_as_gray_says` | renamed from `three_forearm_extensors_…`; ECRB out (Gray p. 456) | passes (failed on ECRB) |
| `atlas_forearm::ecrb_sarcomere_change_with_elbow_beside_lieber_1997` | new, printed only | passes (no assertion) |
| `atlas_forearm::three_forearm_extensors_elbow_levers_are_the_models_own` | model-own pin; ECRB 4.86 / −5.33 → 0.72 / 4.92 mm | re-pinned |

## 3. Re-judged checks

**Holzbaur wrist extension** (`wrist_strength_compared_with_each_man_of_holzbaur_2007`). M1–M5 ratios 0.38, 0.48, 0.36, 0.56, 0.49; mean 0.454 (flexion 0.93). The window 0.45–0.7 was set to "hold the model to this known shortfall so that a change is noticed" (its comment): a regression window, not a band about 1.0. So:
- the pass is honest in the sense that no known fault produces it;
- it is not agreement: the shortfall against these men is 55 %, and against every isometric study of men extension is −1.77 SD (`wrist_strength_compared_with_every_isometric_study_of_men`, fails; −1.81 under stage 4b);
- the window was not moved.

**Holzbaur elbow extension** (`elbow_strength_compared_with_each_man_of_holzbaur_2007`). Extension 41.5 / 48.6 / 53.9 / 42.7 / 53.5 N·m, ratios 0.67 / 0.84 / 1.03 / 0.62 / 0.87, mean 0.806; flexion 0.94. At M2's size (`out_strength_M2_e2.txt`): ECRB lever +5.10 mm at 90° (forearm −75°), l/l0 1.104, flexion 0.34 N·m, extension −0.01 N·m (E1: −4.75 mm, 0.27 N·m of extension); totals 75.42 / 48.65 N·m (E1: 75.06 / 48.93). The window (0.7–0.9) is model-own; E1's triceps-lever reading stands.

**The relaxed rest** (`real_elbow_round19::the_relaxed_elbow_rests_where_living_elbows_do`). 51.4°, z −2.16, fails; stiffness 0.564 N·m/rad (passes, unchanged). Muscles alone in the test's posture (`out_relaxed_e2.txt`, shoulder flexed 90°, forearm 45° pronated): total +0.061 N·m at 50° and −0.098 at 60°, zero at 53.8° (E1: 53.5°). ECRB +0.004 N·m at 30–60°, l/l0 1.26–1.22 (it now shortens as the elbow bends).

## 4. The staged ECRB body

`tissue_muscles::the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do` (ignored; release, `biomech/parallel`, 4 threads) on the rebuilt `tissue-forearm.json`: **passes**, +4.3 / +5.0 / +4.7 mm at 60 / 85 / 110° half active (tissue round 20: +4.2 / +4.9 / +4.7), so the body still turns the elbow as Ettema's arms did. The line (mid-prone) and the body now agree within 0.3 mm at every angle (+4.58 / +4.96 / +4.40), where before E2 they differed in sign. 2,051 nodes on 8 mm cubes; 602 s at 4 threads (45 W, other lanes running).

## 5. Workspace run and every failure

`cargo test --release --workspace --no-fail-fast` before the re-pins: 1,528 passed, 59 failed, 141 ignored. The 13 that pass on the base model files and fail on E2's (checked by running them on `HEAD`'s `arm.json` and `tissue-forearm.json`):

| Test | Before → now (model-own) |
|---|---|
| `atlas_forearm::three_forearm_extensors_elbow_levers_are_the_models_own` | ECRB 4.86 / −5.33 → 0.72 / 4.92 mm |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_to_a_target_pose` | ECRB activation 0.14 → 0.15 (0.147) |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_stretching_tendons` | end 0.03° → 0.02°, gained 11.06 → 11.05 J |
| `biomech_labs::arm::elbow_strength_steps_read_as_the_chapter_says` | 69.60 → 69.95 N·m (+0.77 SD), 49.40 → 49.13 (−0.14), −0.04 → −0.03, 54.36 → 54.62, 65.67 → 65.98, 24.26 → 24.09 (−2.39); shares 23 → 24 %, 42 → 41 % |
| `…::weight_curl_gives_the_numbers_its_chapter_quotes` | 10.90 → 10.89, −0.34 → −0.35, 3.33 → 3.32, 11.62 → 11.61, 0.48 → 0.49°, 10.97 → 10.96, 10.26 → 10.25 J; too-fast move 7.8 → 8.1 N·m short |
| `…::wrist_strength_steps_read_as_the_chapter_says` | 19.66 → 19.76 (2.34 → 2.36), 23.11 → 23.03, 6.77 → 6.78 at −30 → −17°, 18.37 → 18.35, Table 1 and the greatest of three |
| `arm_catchup::beside_the_bodies_reproduces_the_worked_example` | lines 6.4 → 7.3 N·m at 110°, 2.9 → 2.6 at 20° |
| `arm_part::joint_levers_reproduces_the_worked_example` | sides 79.87 / −41.84 → 80.63 / −41.20 N·m |
| `arm_part::joint_levers_steps_read_as_the_chapter_says` | ECRB now positive at 90° (4.920) and 20° (2.323, was 2.757); ECU and ED still negative |
| `arm_part::fit_to_person_reproduces_the_worked_example` | 68.87 / 77.14 / 0.986 → 69.76 / 78.13 / 0.999; 40.87 / 45.83 / 0.736 → 40.11 / 44.98 / 0.722 |
| `arm_part::fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` | the chapter's two tables re-read (it reads `arm/scaling.md`) |
| `arm_part::fit_to_person_steps_read_as_the_chapter_says` | 78.62 → 79.64, F5 2.59 → 2.63, M2 1.318 → 1.335, 1.081 → 1.095, means 1.119 → 1.134, 0.991 → 1.003 |
| `joints::flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives` | the largest of the thirteen 1.68 (triceps long) → 1.83 mm (ECRB, at 120°) |

**Two base failures with model-own quotes in front of their real check**, re-pinned after merging J21 so that each fails only where it failed on the base (found by comparing every failure message with the base's):

| Test | Before → now (model-own) | Still fails on |
|---|---|---|
| `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` | 0.020 → 0.019°, 10.856 / 10.913 → 10.848 / 10.904 J, 884 / 2007 → 881 / 1959 steps, overlap 26.2 → 25.9 %, 169 → 168 N holding, 10.202 → 10.194 J, 18.1 → 18.2 mJ | `DEEPEST` (25.9 % against the chosen 25 %; J21) |
| `biomech_labs::joints::the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` | 168 → 167 N held at 110° (167.06) | the posterior bundle against the pooled failure strain (9.10 % at 140°, 9.07 before) |

**The 46 left failing**, each failing on the base too (Q2's 48 less the Gray check and Holzbaur wrist extension):
- 42 against measurement or a source: the wrist's muscles 10 (Delp ×3, studies of men −1.77 SD, passive at full extension 0.4 against 1.2 N·m, FCR/PL fibre ranges, ECU against Loren, the pisohamate span, FCU's sign change and its lever at 20°); the wrist's bones against CT 2; the elbow 14 (Bottlang; Frey-Law at 15°, −2.39 SD; Pinter ×2, +2.48 and +3.10; LS1 ×4; LG1 ×3, the posterior bundle 9.10 % at 140°; Murray's biceps peak 105° and the lab's count, 8 of 9; the rest 51.4°); the shoulder 1 (supraspinatus); the hand 11 (the default hand's two bent-wrist grips, the held-wrist one now 29.7 % against 43.6, 31.0 % before; Kaufmann; the staged hand's eight, unchanged); soft tissue 2 (ST4's probe and pads); nerves 2 (Mihata);
- two tissue consistency checks in `tissue_belly` (lane S1), the real elbow's curl on its chosen 25 % overlap limit (25.9 %, 26.2 % before), and the desktop window check (`shot.time > 0.0` here; its message on the base was not captured).

## 6. Checks

- Workspace (release): above; the 13 re-pinned tests then pass (re-run by binary).
- `cargo clippy --release -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean. `rustfmt` on the six changed test files.
- `arm_builder --check`: passes. `arm_builder --volume --check`: passes (the volume does not read ECRB's line).
- `python3 tools/book/sources.py check`: 2,610 sources ok (after merging GPU1 and J21).
- `./book/build.sh`: built (its usual warnings: mdbook-katex's version note, the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched; the long tissue curl not run.

## 7. Next

- ECU's line against Ettema like for like (R50a section 4.2, test 4): Ettema's three arms flex with ECU (1.3–15.9 mm); Gray (p. 456) has it extend; the model's ECU extends (−4.7 mm at 90°).
- The triceps's lever against angle (E1): it now carries the whole of the rest's failure and Holzbaur's extension.
- Tissue round 22: build on the new `tissue-forearm.json`.

## Sources

No new sources. Used: `bernholt2020`, `ettema1998`, `lieber1997acta`, `gray1918`, `holzbaur2007mom`, `wiegner1986`, `freylaw2012`, `pinter2010`, `delp1996`, `seo2018` (via R50a).
