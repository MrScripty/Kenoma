# Book lane W6: the book brought up to passive round M1, neurovascular round 3 and tissue round 20

Written on 2026-11-29 by the book-writing lane W6, on branch `worktree-agent-a30cb0497575c2269`, from `feature/accurate-arm-baseline` at `dc2af0ef1` (equal to GitHub's `main` after the 2026-11-29 rewrite). One helper wrote the tissue and nerve chapters; this lane wrote the rest and checked the helper's diffs.

**Low-resource mode.** No cargo, no `./book/build.sh`, no labcheck, no tests. Run: `python3 tools/book/sources.py check` (2,437 sources ok) and `mdbook build book` (builds; only mdbook-katex's version note; no `katex-error` in the changed pages). **The full book build and labcheck were not run; the lead runs them.** Every number quoted comes from a merged report or a merged test's pinned output, and is listed with its source in `book-pass-numbers.md`, section "W6".

## 1. What changed, chapter by chapter

### Passive round M1 (this lane)

| Chapter | Change |
|---|---|
| `joints/passive-elbow.md` | Rewritten from "The relaxed muscles' passive pull" on. `Passive` is the default; the three inputs (Persad's curve 9.86 / 0.50, the three measured operating lengths, the pooled target); the new table (0.73 / 1.03 / 2.24 N·m, 57.3°, 0.515 N·m/rad, all pass, all low) beside joint round 19's; Howell's window printed (−4.7 SD); the survey of postures; who pulls; the joint giving way past 22°; the curve's formula and its extrapolation beyond 1.34; the tissue keeping the published curve; R29a's predictions relabelled as history; the fragility table; "What the change moved elsewhere" (Frey-Law fails, tenodesis fails, the curl, the twitch). The worked example, the capsule (1.12 mm adopted), the summary and the leaves-out list are updated. |
| `joints/real-elbow.md` | The passive paragraph (default since M1); the curl and energy tables and the joint force (407 N, 170 N), from `real_elbow.rs`'s M1 re-pins; the lab paragraph keeps only the 110° holding force (170 N) and says plainly that its 25°, 60° and welded readings were not re-read. |
| `muscle/whole-arm-1d.md` | The slack-length bullets (measured biceps, triceps and brachioradialis; the calibration now covers three paths and its test fails); the Frey-Law tables (driven-as-the-men columns from M1; the fully-active column removed, not re-printed); bending and straightening paragraphs; Holzbaur's ratios; the held kilogram and the slack-reckoned wrist (from `atlas_shoulder.rs`'s M1 re-pins); the medial tendon. Dated notes on the worked example and on the two labs whose readings were not re-read. |
| `muscle/tendon.md` | The research update is now "built": the table's columns, the slack-length comparison, each muscle's bullet (old → new slack lengths), the outcome paragraph with the fragility. |
| `muscle/force-length.md` | The arm's line muscles' curve beside the default (a second table); the gracilis comparison qualified; the research update's "Planned" replaced by "Built". |
| `muscle/activation.md` | The twitch re-fit: 0.063 s, 66.0 ms (69.6 ms with 0.068). |
| `arm/grasp.md` | Grip 406 N (+0.03 SD); a paragraph on the failing tenodesis test; summary. |
| `arm/anatomy.md` | The medial tendon 20.3 mm; a dated note on the worked example of the joint levers. |
| `arm/scaling.md` | A dated note above Holzbaur's table (not re-read; M1's driven ratios given). |
| `accuracy/evidence.md` | The capsule adopted; Mihata at the paper's posture (6.39 %) and the path, not the bed; the SD-score example and the "Predict, then check" step on 0.515; "Why calibration is refused" finished with the outcome and its price. |
| `accuracy/disagreements.md` | The count replaced: T20's run on `4f2c6b0f`, 1,468 passed and 32 failed (19 against measurement, 12 chapter-number tests, 1 desktop check), with the earlier counts kept. The elbow: Frey-Law at 15° (new), the stiffness now passing. The hand: tenodesis (new), H2h's four thumb tests, the pinches at 0.00 kg. The wrist bones: joint round 20's tests. The nerves: both Mihata assertions and NV3's diagnosis. T-B1 from the new recording. "Comparisons with the model itself": both now pass; the passive-curve mismatch printed. Summary. |
| `arm/limits.md` | Groups 6 (strength at 15°, tenodesis) and 7 (Mihata); the relaxed-elbow item; two passive curves; the re-recorded curl; ECRB staged with its tendon of origin; T-B1 in the bursae row; veins only to 60°; the calibrated table (three paths; 63 ms); the summary. |
| `appendix/proofs.md` | The passive-curve properties hold for any positive shape. |
| `appendix/build.md` | "Where the checks run": CI no longer runs the simulator's tests (they run locally); CI builds the book, exercises every lab in a browser, checks the registry, the builder's and the bone surfaces' reproducibility and the lints, and builds the proofs. No other chapter described CI. |
| Glossary | New: continuous integration, extrapolation (`accuracy.md`); cuff pressure, no-slide bound, tissue pressure (`arm.md`); weightless posture (`joints.md`); clamp (`tissue.md`). "Strain at $F_0$" corrected (0.50 for the line muscles, 0.6 default). |

### Tissue round 20 and neurovascular round 3 (the helper; diffs reviewed)

`tissue/attachment.md` (the long head on Wegmann's measured insertion, 140 mm² on the atlas, 221 mm² on the volume; why footprints are measured from the tip as built; the lever's cost, 16.5 mm), `tissue/muscle-3d.md`, `arm/whole-arm-3d.md`, `solving/inertia.md` (the re-recorded curl: 0.10°, 2.14°, contact 0.92 / 0.80 / 0.75 mm, −23.1 N·m, the relaxed lateral triceps' 177.5 N against its line's 8.8 N; the "Not yet re-measured" notes replaced; numbers the recording did not re-print removed), `solving/line-and-tissue.md` (ECRB's clamp, its tendon of origin, Ettema's test passing, its curl run to the end with the contact check failed, still staged), `solving/two-runs.md` (what doubled the cost: the 459 mm² binding), `muscle/moment-arms.md` (the "unmerged" hedges dropped, "Still staged"), `muscle/load-sharing.md` (the recorded curl's activations; R35a's ratios kept and dated), `accuracy/convergence.md`, `arm/vessels.md` (−470 mmHg; the 60° / 110° sweep and its failure), `arm/nerves.md` (summary: two failures), and dated notes in `interfaces/membranes.md` and `arm/bone-bending.md`.

## 2. What the book now says fails and what is staged

- **Fails, against measurement:** the elbow's bending strength at 15° (−2.03 SD); the fingers' tenodesis (extensor indicis beyond the curve's measured range); Mihata's elbow series (6.39 %) and wrist series (0.12 %); T-B1 (4.47 / 5.29 mm against 0.2 mm, printed); plus every earlier failure (wrist strength ×3, fibre ranges, ECU, supraspinatus, the squeeze, the staged hand's fingertip, pinches and four thumb tests, joint round 20's two CT-window tests).
- **Passes now:** the relaxed elbow's three checks (low, fragile); the triceps body against its line (0.860 / 0.963); the welded hand.
- **Staged:** ECRB's body (contact 1.06 mm, overlap 1.83 mm); the staged hand H2; the re-seated carpus; the veins' two-way load; the moving girdle; the seated elbow's rigs (`Slack`, like for like).
- **Printed, not tested:** Howell's window (−4.7 SD); the bodies' and lines' passive-curve mismatch (177.5 against 8.8 N).

## 3. For the lead: chapter-number tests

Changed quotes that a Rust test pins in its own source (re-pin when the tests are run):
1. `crates/biomech_labs/tests/arm_part.rs`, `the_tendons_and_forces_the_anatomy_chapter_singles_out`: `0.0237` → about `0.0203` (the model's 0.0202871; the chapter now says 20.3 mm).
2. `crates/biomech_labs/tests/arm_catchup.rs`, `grip_strength_against_measurement_and_the_flexed_wrist`: `quoted(strongest, 412.0, 1.0)` → 406 (the chapter now says 406 N). Check that 328 N with the wrist flexed still holds.

Quotes left stale because no report gives the new value (each now carries a dated "awaiting re-measurement" note, or was removed):
- `arm_part.rs` joint levers: 45.57 mm, 323.8 N, 14.76 N·m and the other three rows, 83.40 / −40.00 N·m (`arm/anatomy.md`), and `muscle/whole-arm-1d.md`'s worked example (215.32 mm, 323.84 N) and whole-arm lab steps.
- `arm.rs` weight curl: 8.61 J fibre work (M1's book-pass items give 10.88 J), 10.54 J, −2.63 J and the other steps (`muscle/whole-arm-1d.md`).
- `joints.rs`: the real elbow lab's holding forces 261.3 / 322.7 / 317.1 N and the range 246.7–363.9 N (T20 read 169.8 N at 110°); the chapter quotes only 170 N now.
- `interfaces_remesh.rs`: 2,320 triangles (M1 read 2,346, T20's later run 2,360); `interfaces/remeshing.md` not touched.
- `arm_part.rs` `fit_to_person…`: `arm/scaling.md`'s table and lab steps.
- The elbow-strength lab's steps in `muscle/whole-arm-1d.md` (82.59, 64.58, 78.45 N·m; the shares at 15° and 110°), not pinned.

## 4. Proposed labs (not built)

- **`passive-elbow` curve switch:** the relaxed elbow's moment–angle curve on the published and the measured passive curves, with the fragility's five triceps lengths as a slider, and the 2 SD windows drawn.
- **Extrapolation marker** in the `fibre-force` lab: shade $l > 1.34$ where Persad's curve is no longer measured.

## 5. Questions

None new. The open owner questions are the rounds' own (M1 section 9; T20 section 7; NV3 section 6).
