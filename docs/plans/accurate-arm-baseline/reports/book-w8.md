# Book lane W8: the book brought up to carpus round 7, hand rounds H2j to H2l, and lanes LS1 and L1

Written on 2026-11-29 by the book-writing lane W8, from `feature/accurate-arm-baseline` at `0620e5af` (H2l merged). No helper was used. Every number written comes from a merged report and is listed with its source, and the test that prints it, in `book-pass-numbers.md`, section "W8". Nothing was re-measured.

## 1. What changed, chapter by chapter

| Chapter | Change |
|---|---|
| `muscle/load-sharing.md` | The research update rewritten for LS1: the curl's ratios placed as a different task; two new evidence bullets (`vanbolhuis1999`, `borzelli2013`); a new section "Tested like for like (lane LS1)" (Naito's posture in the model; **held** and **balanced** joints; the **activation floor**; the four tests' table and reading); "What sets the split" (the forearm held against balanced, palm down's over-correction, the capacity table with each operating length's provenance, the cost table, Σa² kept); "What is next" replaces "Planned". The check section, leaves-out (a forearm balanced in the curl; Crowninshield's cost) and summary updated. |
| `accuracy/disagreements.md` | A new elbow entry for LS1's four tests; the CT entry at 4 of 17 and the re-seat's staging after CR7; T-F2's palmar 37.7 N and the index spread 21.7 N (H2j); across studies −1.56 / +1.29 and Holzbaur 0.85 (H2k); ignored count 126; the elbow and cause summaries. The counts (32 failures, 31 against measurement, through H2l) were already current. |
| `arm/limits.md` | Group 1's across-studies and Holzbaur numbers (H2k); a new group 8, the elbow flexors' sharing (LS1); "Eight groups"; the summary no longer lists the tenodesis (passes since H2j) or the pisiform's turns (pass since CR7) as failing. |
| `arm/carpus.md` | The re-seat's staging: since CR7 the committed model fails the FCU check that kept it staged (+2.12 SD), and no round has judged it again; the variants now carry the thumb seat (H2l); the section's list of rounds; the summary. The rest (measured pisiform default, FCU slack 222.3 mm, the Brown seat, the honest Table 1 failures, FCU at 20° and why, L1's lab) was already in the chapter from CR7, H2k and L1, and was checked. |
| `joints/fitting-to-ct.md` | 4 of 17 (3 before CR7); the staging after CR7; the seat files the builder and the variants read. No number `joints_ct_fit.rs` reads was changed. |
| `muscle/whole-arm-1d.md` | The wrist-strength table and text on H2k's values (10.48, 7.89, 6.71, 17.0 N·m), the row's values kept as history; across studies and Holzbaur's men (H2k); APL's Garland levers 5.0 and 19.3 mm (H2k). |
| `arm/fingers.md` | The CT digit table's sex weights (H2j: the man 0.5, each woman 0.25), scale 1.0745, index links 46.1 / 24.6 / 20.7 mm; a new paragraph "Where the pulley's ends are" (H2l: the A2 pulley's far edge, 0.59 of the phalanx; the 10 mm judged point before the knuckle); a check-table row for the all-paths continuity test (1,492 sweeps, 85 breaks before); T-F2's palmar and the index spread (H2j); leaves-out (the PIP and DIP points); summary. |
| `muscle/retinacula.md` | New section "When a held tendon's ends pass each other": the unrolled length, the jump of twice the rise, the worked example of FPL at its knuckle (H2l's F = 8.19 − 16.63 q mm, 28.2°, 0.80 mm), why the rule was kept and the anatomy fixed; leaves-out and summary. |
| `accuracy/evidence.md` | "Four cases": the load-sharing comparison replaced like for like; the fault-pass rule's later uses (the pisiform's seat, H2k's thumb); the index spread. |
| `solving/trust.md` | One sentence: a right total can hide a wrong split (LS1). |
| Glossary | New: activation floor, balanced joint, held joint (`muscle.md`); sexes weighted equally (`accuracy.md`); carried by, A2 pulley (`arm.md`). Extended: held pulley, sesamoid. |

**Checked, not redone:** `arm/thumb.md` (H2k and H2l's own edits, current), `arm/grasp.md` and `joints/passive-elbow.md` (H2j's tenodesis text), the labs' chapters (`muscle/whole-arm-1d.md` "Try it" on `strength_less_relaxed`, `arm/carpus.md` "Try it: Delp's tests"; L1, current), `disagreements.md`'s counts and wrist entries (H2l).

## 2. Pins

**No pin was moved.** No chapter-number test reads any number this lane changed. The only chapter touched that a quote test reads is `joints/fitting-to-ct.md` (`joints_ct_fit.rs`); its "15 of the 17 joint spaces" and the other read quotes are unchanged, and the test passes.

## 3. Not verified

- The staged hand's grip (344 N and the bent-wrist values in `arm/fingers.md`) and T-F2's distal and lateral forces were not re-reported by H2j, H2k or H2l; they are kept as H2g's, labelled.
- Whether `carpus-ct-bias` would now be adopted: no report has judged the re-seat against the post-CR7 model; the book says so.
- Holzbaur's extension ratio (0.45) and the "bending back" strength (6.2 N·m) are from earlier rounds, labelled.

## 4. Checks

- `python3 tools/book/sources.py check`: 2,492 sources ok.
- `./book/build.sh` (with `CARGO_TARGET_DIR` at the main checkout's `target/`): built; only mdbook-katex's version note. The new anchors and source ids resolve; no KaTeX error in the changed chapters.
- `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- `cargo test --release -p biomech_labs` (same target): every test passes but the base's `arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist` (a measured miss, known since Q1).
- Simulator workspace tests: not run (the brief).
