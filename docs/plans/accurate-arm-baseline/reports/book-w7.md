# Book lane W7: the book brought up to carpus rounds 5 and 6, hand round H2i and passive round M2

Written on 2026-11-29 by the book-writing lane W7, on branch `worktree-agent-a5cd9a3caf0a8629f`, from `feature/accurate-arm-baseline` at `e7cafe53` (passive round M2 merged). No helper was used.

**Low-resource mode.** No cargo, no `./book/build.sh`, no labcheck, no tests. Run: `python3 tools/book/sources.py check` (2,467 sources ok), `sources.py render` (needed for `mdbook` to find `appendix/sources.md`; its outputs are git-ignored) and `mdbook build book` (builds; only mdbook-katex's version note; no KaTeX render failure after one fix in `arm/carpus.md`). **The full book build and labcheck were not run; the lead runs them.** Every number quoted comes from a merged report and is listed with its source, and the measured test that prints it, in `book-pass-numbers.md`, section "W7".

**The owner rules of 2026-11-29** are applied in the text: the Brown database's pisiform coupling is quoted with the women's and men's fits beside their equal-weight mean; the two full-ulnar Table 1 rows are described as passes that came from a fault, which do not count; the measured pisiform is described as being adopted (carpus round 7), with carpus round 6's runs of the staged option quoted as such and no number carpus round 7 has not produced.

## 1. What changed, chapter by chapter

| Chapter | Change |
|---|---|
| `arm/carpus.md` | Rewritten from "Flexor carpi ulnaris through the pisiform" to the end. The pooled-lever table on carpus rounds 5–6's numbers; the curve's shape and the new crossing test (27.3° against 18.7–23.2°); "The model's crossing is an artefact" (the 10 → 1 mm span, the flip, the Brown database's 13.8 mm); a new section "The pisiform's own motion" (Brown coupling table by sex, Moojen's 32 comparisons and the abstract-versus-tables conflict, "Being adopted", the lever table with and without the measured pisiform, the pisohamate span, FCU's sarcomere length, the slack-ligament mechanism, where the atlas pisiform sits); "The strength tests, made like for like" (Delp re-read, mean of peaks against the ensemble average, a worked example of an SD from a 95 % interval, the three tests, the Fig. 2 table, Delp's fingers, Table 1 with the two fault passes and the honest result with the measured pisiform); the CT section with joint round 20's tests and why the re-seat stays staged (round 5's reason, then round 6's with the fault discounted); the MC1–trapezium overlap; the leaves-out list and summary. The intro's pisiform paragraph and FCU bullet (now +0.4 SD against Garland), and ECU's "planned for carpus round 5" corrected. |
| `arm/thumb.md` | The check table gains the pinches' SD scores and the before-H2i values of T-P3, T-P4, T-P5; `valerio2024` labelled as a test of the cadaver law. "Why the pinches still fail" opens with H2i's four reasons in numbers. "What this model leaves out" gains the metacarpal's seat on the trapezium. |
| `accuracy/disagreements.md` | The 29 November counts (H2i, carpus round 6, M2) and the expected 29 failures on the merged tree (28 against measurement), split by region. The wrist: "Delp's ten men, like for like", "Flexor carpi ulnaris and the pisiform" (carpus round 6's three tests), "The wrist's passive moment" (what `wrist_strength_compared_with_measurements` now fails on); across-studies extension −1.62. The CT re-seat's reason. The elbow: Frey-Law like for like (−2.11), the set-angle reading (−1.09, judged, printed); a new entry for the two `pinter2010` tests. The hand: tenodesis put on the wrap artefact (found, being corrected in H2j); the pinches and thumb tests on H2i's numbers and causes. Summary. |
| `muscle/whole-arm-1d.md` | The Frey-Law tables re-cast: a like-for-like column (relaxed moment subtracted) beside the value as built; the Methods quote; "The angle the men were at" (set and measured angles, the mapping, −1.09); "The shape against measured angles" (both `pinter2010` tests); straightening re-read. The elbow-strength lab's limitation stated in step 1 (it counts the relaxed pull; about 1 N·m at 15°). The wrist-strength table and paragraphs on carpus round 5's like-for-like values; across studies −1.62 / −0.70. The calibration bullet and the summary. |
| `joints/passive-elbow.md` | "A flag where it stops" (the recorded measured range 1.344 and the flags); the tenodesis cause corrected; "What the change moved elsewhere" with the like-for-like −2.11 and the set-angle reading; the summary. |
| `arm/grasp.md` | The tenodesis paragraph rewritten: where the search fails, the 46 mm jump, one turn round the 7.4 mm pulley, the `least_turn` cause, what is not at fault; being corrected in H2j, not re-run. Summary. |
| `arm/limits.md` | Group 1 (wrist strength and FCU, like for like, the fault passes); group 6 (−2.11, the set-angle reading, `pinter2010`, tenodesis's cause); the calibrated-values row; the passive-curve bullet's flags; the summary; the section dated 29 November. |
| `accuracy/evidence.md` | −2.11 like for like; a paragraph on the owner's rule that a pass from a fault is not a pass. |
| `solving/trust.md` | A dated "Since then" note after the calibration paragraph, whose figures (32.2 N·m, 1.79 SD) are from the calibrating round. |
| `muscle/force-length.md` | The tenodesis cause; the recorded measured range. |
| `joints/fitting-to-ct.md` | One added sentence: the corrected spaces are tests since joint round 20, and the re-seat is staged. Only text was added; no number `joints_ct_fit.rs` reads was changed. |
| `arm/anatomy.md` | The pisiform's measured turns are being adopted (a parenthesis with a link). |
| Glossary | New: artefact, confidence interval (95 %), ensemble average, pass from a fault (`accuracy.md`); least turn, relaxed moment, set angle and measured angle (`muscle.md`); hook of the hamate (`arm.md`). Updated: pisiform. Pisiform, sesamoid, trapezium, pisohamate and pisometacarpal ligaments, registration and conjunct rotation were already there. |

## 2. What the book now says fails, passes and is staged

- **Fails, against measurement (new or re-cast):** Delp's three like-for-like wrist tests (+1.35 SD; −1.83 SD; 3 of 6 in range); carpus round 6's three (Moojen 6 of 32; the pisohamate span 6 of 12; FCU's crossing 27.3°); the wrist's passive moment (0.3 against 1.2 N·m); Frey-Law at 15° (−2.11 SD like for like); `pinter2010` bending (−2.08 SD) and straightening (+3.27 SD); the staged thumb's pinches (0.96 / 0.74 / 0.69 kg), T-P3 (3 of 10), T-P4 (−1.45), T-P5 (−1.58), `valerio2024`; tenodesis (from the wrap artefact).
- **Passes that came from a fault:** Table 1's two full-ulnar values on the committed model. The book says they do not count.
- **Being adopted:** the measured pisiform (carpus round 7). Carpus round 6's runs of the option are quoted as such: Moojen 0 of 32, the span 4 of 12, no crossing to 40°, the ulnar peak −0.47 SD (a pass of the wrong shape, judged), the two full-ulnar values outside their ranges.
- **Staged:** the bias-corrected carpal seat (`carpus-ct-bias`), now kept staged by FCU's lever at 20° with the measured pisiform on both seats (+2.14 against +1.96 SD).
- **Found, not fixed:** the grasp extensors' `least_turn` wrap artefact (hand round H2j).
- **Printed, not tested:** Frey-Law at Pinter's measured angles (all within 1.1 SD; 15° at −1.09).

## 3. For the lead: chapter-number tests

**No number that a chapter-number test pins was changed.** I checked the laboratories' quote tests (`crates/biomech_labs/tests/*.rs`) and the tests that read chapter files (`nerves`, `vessels`, `whole-arm-3d`, `fitting-to-ct`, `attachment`). The only one of those chapters touched is `joints/fitting-to-ct.md`, where a sentence was added and no quoted number moved. The elbow-strength lab's pinned steps (87.52, 48.72, 68.18, 82.17 N·m; `arm.rs`, `elbow_strength_steps_read_as_the_chapter_says`) are unchanged.

**New quotes a later pass could pin** (all printed by measured tests, listed in `book-pass-numbers.md` "W7"): the Frey-Law like-for-like table (`atlas_arm::elbow_strength_compared_with_frey_law_2012`, which prints both columns and the mapped angles); the `pinter2010` worst points; Delp's three tests and the Fig. 2 table (`atlas_forearm`); carpus round 6's four tests; H2i's pinch and thumb values (`hand_h2_grip`). When carpus round 7 merges, the carpus chapter's "with the measured pisiform" numbers should be replaced by its confirming run's, and the committed-model columns re-read.

## 4. The elbow-strength laboratory (proposed change; not built)

`crates/biomech_labs/src/labs/arm/elbow_strength.rs` plots the model's strength as built, with the relaxed muscles' passive pull included, against Frey-Law's means, which had the relaxed torque subtracted. The chapter now says so in step 1 (about 1 N·m at 15°, under 0.2 N·m from 65°). The lab also drives the prime movers at 0.96 with the others at rest, not with the measured co-contraction the test uses; the chapter already said that.

**Proposed:**
- the lab takes `biomech_arm::strength::strength_less_relaxed` for the plotted model curve, as the test does, and shows the relaxed moment as its own small readout ("relaxed pull, N·m");
- optionally, a toggle "set angles / measured angles" that moves Frey-Law's points to Pinter's measured angles (Table 1, TH20), so the reader can see the 15° failure close up;
- re-pin `arm.rs::elbow_strength_steps_read_as_the_chapter_says` afterwards. At 90° the relaxed moment is −0.01 N·m (M2 section 1.2), so steps 1 to 3 should move by about 0.01 N·m; step 4's shares at 15° would move most. The chapter's step text would then drop its new caveat.

**Other proposed labs** (not built):
- **`two-row-wrist`, a pisiform switch:** the pisiform on the row or on its measured turns, with FCU's last span drawn and its length and FCU's tilting lever as readouts, so the reader can watch the span collapse and flip near 28° on the row and not with the measured turns.
- **A wrist-strength lab for Delp's protocol:** the model's flexion curve beside Fig. 2's mean curve and 95 % band, and Table 1's six ranges as bars, palm down.

## 5. Questions

None new. The open owner questions are the rounds' own: carpus round 6 section 5 (now answered by the owner for the pisiform; the slack-ligament mechanism and the pisiform's seat remain next work), H2i section 8 (the transform's force line), M2 section 6 (the grasp extensors' `least_turn`, in hand round H2j).

## 6. Checks

- `python3 tools/book/sources.py check`: 2,467 sources ok.
- `python3 tools/book/sources.py render`, then `mdbook build book` (with `.tools/cargo/bin` on PATH): builds. One KaTeX failure in the new worked example (`N·m` inside `\text`) was fixed; none remain.
- The new anchors (`#the-pisiforms-own-motion`, `#the-strength-tests-made-like-for-like`, `#the-wrist-bones-against-ct-corrected`) and the source ids cited (`akhbari2019`, `moojen2001`, `moojen2003thesis`, `moore2007`, `pinter2010`, `lieber2002`) exist in the built book.
- Not run (low-resource mode): `./book/build.sh`, labcheck, any cargo test.
