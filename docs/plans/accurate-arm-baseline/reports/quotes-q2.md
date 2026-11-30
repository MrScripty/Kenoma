# Quotes lane Q2: stage 4b's and E1's quotes and windows re-pinned; the chapters brought to the model

Written on 2026-11-30 by quotes lane Q2, on branch `worktree-agent-aa43f5d4921cc9f6c`, fast-forwarded to `feature/accurate-arm-baseline` at `2bb72fa9` (own-mesh stage 4b and elbow round E1 merged), then merged with ST4 (`8f95cee2`) and R49a (`a69802f5`). No helper. Every build and run used the main checkout's shared `target/` (release profile), `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. Power 45 W, other lanes running; no wall times are compared. No model file was changed.

**Labels.** Every number is the model's own output, read from a test's print or a laboratory's readout, unless marked **measured** (a published value) or **derived** (arithmetic here). All new chapter numbers, with the test that pins each, are in `book-pass-numbers.md`, section "Q2".

## Summary

1. **Every failing quote and window test was classified by basis** (section 1). Of stage 4b's 24 changed outcomes, 18 pinned only the model's own values and are re-pinned, each with a comment naming stage 4b or E1, and pass; 4 compare with a measurement and stay failing; 2 mixed both. The extensors' test was split into its model pin (passes) and Gray's statement (fails); the real elbow's curl had its quotes re-pinned and now fails on a chosen validity limit. One more base failure, the real elbow's holding forces, was a model-own quote in front of a measured check; it is re-pinned and now fails on the measurement.
2. **E1's claim is verified.** Holzbaur's elbow-extension window, 0.6–0.8, is centred on the model's own shortfall (0.71 when set; its comment calls it "a regression window on the model's value, not a measurement's band"); a band from Holzbaur's ratios would be centred on 1.0. It is re-pinned to 0.7–0.9 about the new 0.81, with E1's trace and its judgement that the triceps's constant lever is likely too large at 90°.
3. **The weight-curl example still starts.** Stage 4b's "7.8 N·m short at 0.02 s" is the last step of the chapter's example: 8.5 kg in 0.5 s, a move meant to be too fast (it fell 6.1 N·m short before). Every other run of the example, 2 kg from 20° to 110° and 8.5 kg in 1 s, completes. So no new posture or weight was derived; the shortfall's quote is re-pinned and the chapter says why it grew (the biceps's measured insertion has less leverage near the straight arm, 18.3 against 23.5 mm at 20° palm up).
4. **Twelve chapters now quote the current model** (section 2), with stage 4b's and E1's failures and the count in `accuracy/disagreements.md` and `arm/limits.md`.
5. **Workspace: 1,537 passed, 48 failed, 141 ignored** (65 failed before). 44 of the 48 compare with a measurement or a source; the other four are two tissue consistency checks, the real elbow's cartilage past its contact law's chosen limit, and the desktop check (section 3).
6. **Two findings for the lead:**
   - **The real elbow's cartilage.** Since stage 4b the curl's peak joint force is 434 N (412 before) and the cartilage overlaps 26.2 % of its thickness, past the 25 % below which the linear contact law is taken to hold (`DEEPEST`, chosen). That bound is not a regression pin and was not moved; `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` fails on it.
   - **ECRB's line against Ettema.** From its measured origin ECRB's line now straightens the elbow from 60° to 110° (−1.2 to −6.2 mm, forearm −75°; build report), where all three of `ettema1998`'s arms bent it (0.7 to 19.7 mm). Gray (qualitative) and `lieber1997acta` (surgical sarcomere lengths that do not shorten as the elbow bends) point the other way. No test compares the line with Ettema; the tissue lane's staged ECRB body, held at the footprint's first point, still bends the elbow and passes its Ettema test. Which source the line should follow is the owner's question.

## 1. The failures, by basis

From the workspace run on `2bb72fa9` (1,515 / 65 / 139, release; the same set as E1's). "Model-own" means the test pins the model's earlier value or a window centred on it.

**Re-pinned (model-own), each with a comment naming stage 4b or E1:**

| Test | Before → now |
|---|---|
| `atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007` | extension window 0.6–0.8 → 0.7–0.9 (mean 0.81; flexion 0.93 in its unchanged 0.7–1.0) |
| `atlas_forearm::three_forearm_extensors_bend_the_elbow_at_a_right_angle` | split: `…_elbow_levers_are_the_models_own` (ECRB / ECU / ED 4.86 / −2.91 / −2.71 mm straight, −5.33 / −4.70 / −0.97 at 90°; before 15.8 / 4.2 / 6.6 at 90°) passes; Gray's check, below |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_to_a_target_pose` | ECRB 0.15 → 0.14; 0.24° → 0.23°, 11.40 → 11.41, 10.53 → 10.54 J, deltoid 0.39 / 0.51 → 0.38 / 0.49 |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_stretching_tendons` | 0.02° → 0.03°, 11.89 → 11.92, 11.02 → 11.06, tendons 0.41 → 0.44 J, deltoid 0.38 / 0.49 |
| `atlas_shoulder::tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target` | wrist flexion's end 1.96° → 0.96°, window 1.46–2.46 → 0.46–1.46 (stray 5.32° in its unchanged window) |
| `real_elbow::flexion_moment_arms_match_the_hinged_arm` | pronator teres joins the four medial flexors at 120° (−2.12 mm) |
| `real_elbow::the_real_elbow_curls_…` (its quotes) | 434 N peak, 26.2 % overlap, 2,007 steps … (all in `book-pass-numbers.md`); then fails on the overlap limit (below) |
| `biomech_labs::arm::whole_arm_worked_example_and_steps_read_as_the_chapter_says` | path 314.90 → 320.23 mm, slack 203.85 → 207.74, 16.07 → 16.58 N·m; 30°: 20.75 → 17.82 mm |
| `…::elbow_strength_steps_read_as_the_chapter_says` | 68.81 → 69.60, 45.45 → 49.40 N·m; shares 40/27/20 → 45/23/17 % |
| `…::wrist_strength_steps_read_as_the_chapter_says` | 19.78 → 19.66 N·m, Table 1 values (ECRB, ED, EDM, ECU origins moved) |
| `…::weight_curl_gives_the_numbers_its_chapter_quotes` | 21 quotes, the too-fast move 6.1 → 7.8 N·m |
| `arm_catchup::beside_the_bodies_reproduces_the_worked_example` | bodies 54.8 → 57.2, lines 12.5 → 6.4 N·m; top three lines now FCR, FCU, FDS |
| `arm_part::joint_levers_reproduces_the_worked_example`, `…_lays_its_chart_out_for_a_phone`, `…_steps_read_as_the_chapter_says` | biceps 45.57 → 46.68 mm; triceps long −21.76 → −24.54; sides 79.87 / −41.84; the three extensors now negative at 90° |
| `arm_part::fit_to_person_reproduces_the_worked_example`, `…_steps_…`, `…_shows_each_persons_measurement_and_the_chapter_tables_hold` | 71.72 → 68.87 N·m own size, 1.027 → 0.986; the elbow-bending count 4 → 3; the chapter's two tables |
| `arm_part::scaling_keeps_brachioradialis_and_biceps_inside…` | biceps 46.1 / 46.3 → 48.3 / 48.6 mm; band 1.57–2.01 → 1.57–1.91 m |
| `joints::flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives` | 14 → 13 within 2 mm (largest 1.80 → 1.68); pronator teres among the far ones (it has an elbow cylinder, exempted from the no-wrap assertion); the separator for the other origins 23 → 24 mm (ED and EDM at 23.5 mm) |
| `joints::the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` (its quotes; a base failure) | 168.6 / 258.7 / 234.4 → 168.0 / 270.6 / 248.4 N; 143.7–272.6 → 153.1–292.4 N; "seven to fourteen" → "seven to fifteen" times; posterior bundle 8.59 → 9.07 %. Now fails on the measured failure strain (below) |

`joint_levers_compares_elbow_peaks_with_murray_2002` was reordered, not loosened: its model-own label is checked first and its Murray count (still `== 9`) last.

**Left failing: compare with a measurement or a source (stage 4b and E1):**
- `atlas_arm::elbow_moment_arms_compared_with_murray_2002`: biceps 105° against 80–93° (+10); ECRL 25.6 mm against 26–45 behind it. Fault pass made honest (stage 4b).
- `arm_part::joint_levers_compares_elbow_peaks_with_murray_2002`: 8 of 9 inside Murray's ranges (ECRL).
- `atlas_forearm::wrist_strength_compared_with_each_man_of_holzbaur_2007`: extension 0.43.
- `real_elbow_round19::the_relaxed_elbow_rests_where_living_elbows_do`: 51.2° against 73 ± 10 (−2.18 SD).
- `atlas_forearm::three_forearm_extensors_assist_elbow_extension_as_gray_says` (new name, split from the old test): Gray 1918's "assist extension", now asked at 0° and 90°; fails on ECRB straight (+4.86 mm). At 90°, where the old test recorded a deviation, all three now extend.

**Left failing: a chosen limit, not a pin:**
- `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up`: overlap 26.2 % against `DEEPEST` 25 % (Summary 6).

**H2s/H2t leftovers.** None was model-own. H2t's three new hand tests (Kaufmann, the two-bar handle, Neumann's phalanx loads) compare with measurements and stay failing; the held-kilogram runs H2t settled were re-pinned above for stage 4b's change only.

**The rest of the 48** are the base's measured failures, unchanged in kind: the wrist's (Delp ×3, studies of men, passive at full extension, FCR/PL fibre ranges, ECU and FCU against Loren ×3, the pisohamate span), CT spaces ×2, Bottlang, Frey-Law at 15°, Pinter ×2, LS1 ×4, LG1 ×3 (`ligament_strains…`, `valgus_stiffness…`, and the real elbow's holding check above, now on its measured part), supraspinatus, the default hand ×3 (both bent-wrist grips, Kaufmann), the staged hand ×8, ST4's two soft-tissue tests (merged mid-lane; they replace ST3's fat test), Mihata ×2; plus tissue_belly ×2 (lane S1's internal consistency checks) and the desktop window check.

## 2. Chapters changed

- `muscle/whole-arm-1d.md`: worked example and its paragraph, try-it steps 1, 2, 4, 5, 6; fibre travel; strength steps and both Frey-Law tables; bending, straightening and Pinter text; Holzbaur 0.81 and the window's re-pin; supination lever 9.4 mm; weight curl steps 2–7 and a "Since own-mesh stage 4b" note; the held kilogram's three runs; the summary.
- `arm/anatomy.md`, `arm/scaling.md`, `arm/carpus.md`, `solving/line-and-tissue.md`, `joints/real-elbow.md`, `joints/passive-elbow.md` (a stage 4b column; surveys marked as M1's), `joints/fitting-to-ct.md` (E1's bearing note), `muscle/moment-arms.md` (ECRB against Ettema), `arm/limits.md` (item 9, items 1, 1a, 6, the relaxed elbow, summary), `accuracy/disagreements.md` (the elbow section, the count), `accuracy/evidence.md` (the attachments under "research beats the atlas"; two fault passes).

## 3. Checks

- **Workspace** (`cargo test --release --workspace --no-fail-fast`, after merging ST4): **1,537 passed, 48 failed, 141 ignored.** Against the first run: 18 re-pinned tests now pass; the extensors' test is replaced by its two halves (the model pin passes, Gray's half fails); ST4 replaced ST3's fat test with two tests that fail. 65 − 18 + 1 = 48. Every remaining failure's basis is in section 1.
- **`biomech_labs`** (in that run): 4 failures, all against measurement: the bent-wrist grip (`bhardwaj2011`), Murray's count, `roth2021`'s valgus stiffness, and the real elbow's posterior bundle against the pooled failure strain.
- `cargo clippy --release -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean (after a type alias for the new helper). `rustfmt --check` on the changed test files: clean.
- `arm_builder --check`, `sources.py check`, `./book/build.sh` and labcheck: section 4.

## 4. Build, sources and laboratories

On the branch after merging `feature/accurate-arm-baseline` at `a69802f5` (ST4, R49a):
- `arm_builder --check`: passes (no model file changed).
- `python3 tools/book/sources.py check`: 2,602 sources ok (R49a added 16).
- `./book/build.sh`: built with the shared `CARGO_TARGET_DIR` (the script now reads it). Warnings: mdbook-katex's version note, the older `<run>` tag in the sources page, and the search index's size.
- `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched; the long tissue curl not run.

## Sources

No new sources. Used: `murray2002`, `murray1995`, `holzbaur2007mom`, `freylaw2012`, `pinter2010`, `wiegner1986`, `chen1986`, `delp1996`, `ettema1998`, `lieber1997acta`, `gray1918`, `bernholt2020`, `frangiamore2018`, `hilgersom2021`, `sugisaki2010`, `schmidt2019`, `roth2021`.
