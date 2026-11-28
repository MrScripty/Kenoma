# Book lane B3: the wrist's ulnar side, and "When two runs disagree"

Written 2026-11-28 by book lane B3 on `worktree-agent-af023b53fbd806f84`, fast-forwarded to `feature/accurate-arm-baseline` at `d20fc846`. This was a writing lane in low-resource mode: no cargo, no build, no test and no model run. Every number in the chapters is copied from a merged report. Each is listed in `book-pass-numbers.md`, "From B3".

## Summary

| Task | Outcome |
|---|---|
| 1. `arm/carpus.md`, the wrist's ulnar side | **Done.** There is a new section, "The little-finger side of the wrist", with four parts: ECU in its groove; FCU through the pisiform; the strength test and why it is not like for like; the wrist bones against CT, corrected. "What this model leaves out" gains four bullets, and the summary gains four. |
| 2. "When two runs disagree" | **Done** as a new page, `solving/two-runs.md`, placed after `trust.md` in `SUMMARY.md`. `trust.md`'s Next line and its "leaves out" list point to it. The new page's Next line is `trust.md`'s old one, to `fast-methods.md`. |
| 3a. `featherstone-2008`'s read level | **Not changed; listed.** See section 3. |
| 3b. Jargon | **Done** for quasi-Newton (`fast-methods.md`), dual-energy X-ray absorptiometry (`scaling.md`), algebraic and geometric multigrid (`multigrid.md`) and tether (`nerves.md`, the first use in `SUMMARY.md` order). All are in the glossary. |

## 1. `arm/carpus.md`

**Sources:** `carpus-round4.md`, `r30a-wrist-ulnar.md`, `joint-round19.md`, and joint round 20's status note (unmerged, read with `git show worktree-agent-a5c526ca405db50b5:…`).

- **ECU's groove.** The section gives the groove's place (`nemeth2015`; 40° derived) and the subsheath's span (`shoap2024`). It links to `joints/forearm-rotation.md#a-tendon-in-a-groove-extensor-carpi-ulnaris` for how the point was built, rather than repeating it.
- **ECU's levers.** A table of the three series (`garland2018`, `nichols2015` read off figures, `loren1996`) gives their subjects and methods. The pooled 22.8 mm is labelled carpus round 4's judgement. The model's 20.2 mm lies inside the measured range of 17.5–29.3 mm.
- **The failing rotation trend.** The trend gap is 10.1 mm (derived). The section gives R30a's half-circle reading of why a point fixed to the ulna cannot rise into pronation (judged), and `lee2009ecu`'s tendon positions in a table, with subject metadata. R30a's two round-5 changes (the DRUJ glide in the line model; a hold on the TFCC carried by the radius) are marked **planned**. The pose-by-pose table stays in `forearm-rotation.md`.
- **FCU through the pisiform.** A table gives R30a's three pooled levers (derived), the model's values and their SDs. Loren's curve is set against the model's: Loren's peaks in radial deviation and crosses zero at 21.4° ulnar, where the model collapses later and more abruptly. Three judged causes follow (the pisiform's height, the last span's direction, the pisiform's own motion), with `moojen2001` and `okeefe2013` (abstracts) labelled as such.
- **The strength test.** The present test is described with its failing value. Delp's protocol differs from it in two ways:
  - the forearm: palm horizontal; palm down is R30a's reading, labelled **judged**, and the question is listed as a data request;
  - the wrist angles: three angles, and the peak is each subject's greatest of the three.

  R30a's like-for-like replacement is marked **planned**. It is stricter, not looser: the window stays at 1 SD, and the model at the neutral wrist is −1.75 SD (derived).
- **CT bias.** Joint round 19's counts are given (3 of 18 inside the corrected windows; 10 of 18 after a carpus-only re-seat; moves of up to 4.5 mm), with a link to `fitting-to-ct.md` and `forearm-rotation.md`. The correction is not repeated. Joint round 20 is described as planned:
  - the windows are shifted by the bias and widened in quadrature;
  - the re-seat becomes a staged variant, adopted only if no measured test regresses.
- **Round 20's numbers are deliberately left out.** Its status note is unmerged, and the common brief allows only merged reports to be quoted. Its examples (for instance triquetrum–hamate 1.35–1.54 mm) can be added when the round merges.
- **A count that looks inconsistent and is not.** The chapter's earlier "15 of the 17 neighbouring joint spaces" comes from the fit's own relations. Joint round 19's "14 of 18" counts closest-surface gaps, with the DRUJ as the eighteenth. The new text names the rule, so the two counts do not read as a contradiction. A later pass may want to reconcile them.

## 2. `solving/two-runs.md`

**Sources:** `p20-solver-band.md` and `p19-solver-cost.md`. Every number is marked on the page as a report value, measured at `af85a62f` or earlier.

**Contents:**
- **The idea, in small steps.** Each balance is found only to a tolerance. The Levenberg–Marquardt shift is perturbed by 10⁻⁵ and 10⁻⁶ (the table of `n1`–`n3`). The spread is saturated, and P20's three-part diagnosis explains why:
  - the paths part at the stopping level;
  - the move and the controller amplify the difference;
  - the share between the long head of biceps and brachialis is not unique (judgement).

  Tightened stops were measured on 12 steps only, and the whole-curl effect is untested. The stale recording is the "same model first" lesson.
- **The reproducibility band:**
  - (a) the envelope, with its half-width dilated over ±1 frame and floored at the I46 tolerances (envelope table);
  - (b) the claim and contact checks;
  - (c) the end-of-hold window, 0.024° and 0.139 N·m;
  - the leave-one-out margin (125 / 68 / 39 / 23 outside at margins 0 / 1 / 3 / 6). It is built and not calibrated.
- **Worked example: `predict-carry`.** It takes 0.65 of the iterations (the check 7,206 ÷ 11,137 = 0.647 is worked), and is put through the three parts of the band. It is not adopted, for two reasons: the band is uncalibrated, and there is only one run. The rule "the band is set by the default alone" is stated.
- **Counting work, not seconds.** The page says only that the machine's power setting changed during the runs, with no hardware specifics. The one wall-time ratio quoted, 0.73, compares two runs at the same setting. The page notes that the counts themselves vary by about ±10 %.
- **What this page leaves out, and a summary.**

**Glossary (`glossary/solving.md`):** assembly, envelope (of runs), frame-quantity, leave-one-out, Levenberg–Marquardt shift, line-search trial, perturbation (of a run), reproducibility band, saturated (spread), plus quasi-Newton method and geometric multigrid from task 3. `glossary/arm.md` gains tether and total SD (of pooled series). `glossary/skeleton.md` gains DXA.

**Not changed:** `fast-methods.md`'s older line, "the tangent prediction tried above cost 1.37 times as much on twelve steps". It describes a different predictor, an earlier one, over 12 steps. It does not contradict P19 and P20's whole-curl `predict-carry` figures, but a reader may confuse the two. A later pass could add a pointer from it to `two-runs.md`.

## 3. Editorial leftovers

- **`featherstone-2008`: not verified, so not changed.**
  - `skeleton/chain-dynamics.md` cites chapters 5 and 6 for the two-sweep recursive Newton–Euler algorithm and the composite-rigid-body mass matrix.
  - The registry's "registry" level is accurate: Crossref confirms only the chapter titles ("Inverse Dynamics", pp. 89–100; "Forward Dynamics — Inertia Matrix Methods", pp. 101–118), and gives no abstract.
  - Springer's chapter pages need a login. No lawful local copy exists in `local/` or `reference/`.
  - **To settle it:** the owner's copy of the book, or a library reading, could raise it to "full". Until then, a later pass could add to the chapter that the description is of the simulator's own code, as the registry note already says.
- **Jargon:** see the summary. The editorial list's other items remain: Q2/P1 (spelled out in its sentence), the licence names in `shapes/conforming-meshes.md`, and the terms the W5 report notes are already in the glossary.

## 4. Proposed labs (not built; they need WebAssembly)

1. **`ecu-half-circle`** (for `carpus.md`). It would show the wrist seen from the hand's frame, with ECU's held point on the ulna as the forearm turns from −85° to +77°.
   - **Readouts:** the point's place (dorsal, ulnar, palmar), the model's tilting lever, and Loren's three values.
   - **Exercise:** predict where the lever peaks, near neutral; then compare with Loren's flat neutral-to-pronated values.
   - **A toggle:** "glide the radius" would apply the DRUJ offset of joint round 17, as a sensitivity. It would be labelled as not the default until round 5.
2. **`fcu-lever-curve`** (for `carpus.md`). FCU's tilting lever against wrist angle, from 15° radial to 28° ulnar, with Loren's neutral curve (23.0 − 0.24x − 4.0e-6x⁵) beside the model's.
   - **Readouts:** each curve's zero crossing (Loren's at 21.4°; the model's somewhere between 20° and 28°, where it goes from 14.0 to −5 mm), and the mean over the sweep, set against the pooled 13.15 mm.
3. **`delp-three-angles`** (for `carpus.md`). It would compare the present test (a thumb-up sweep peak) with the planned one (palm down, neutral / 29° radial / 35° ulnar, greatest of three).
   - **Readouts:** the model's moments from the already merged values (7.0 N·m at the sweep peak, 5.25 at the neutral wrist, thumb-up), and Delp's 9.5 and 9.1.
   - **Palm down:** blank, marked "not computed", until carpus round 5 runs it.
4. **`curl-band`** (for `two-runs.md`). It would read the P20 runs' frame tables, which would first need committing as a small CSV (they are in `local/p20-records/`).
   - **Display:** the envelope of `n0`–`n3` per quantity, with a slider for the margin, and `pc1` overlaid.
   - **Readouts:** frame-quantities outside, and the leave-one-out counts.
   - **Exercise:** find the smallest margin at which `pc1` passes (6), then see that the default itself does not pass leave-one-out at 6.
   - **Caveat:** the recordings are large and from an older base. A lab would need a reduced, committed extract re-measured on the current base.
5. **`saturated-spread`** (for `two-runs.md`). A toy: a stiff two-spring search, stopped at a tolerance, fed through an amplifying controller.
   - **Exercise:** show that the final difference between two runs is set by the tolerance, not by the perturbation's size. Shrink the perturbation tenfold and the difference stays the same; tighten the tolerance and it shrinks.
   - It is a closed-form teaching model, not the arm.

## 5. Checks

- `python3 tools/book/sources.py check`: 2,332 sources ok, before and after the final merge of `feature/accurate-arm-baseline` (B1 and B2 in; the ledger and book-pass-numbers conflicts kept both sides).
- `sources.py render`: ok. `mdbook build book`: built. The only warnings are mdbook-katex's version notice and the search index's size. Lab widgets are absent, as expected.
- The new anchors and every source id cited in the new text resolve in the built HTML.
- **Not run (by the brief): the full book build (`./book/build.sh`), labcheck, and any cargo build or test.** The lead runs them later. No chapter-number test was re-run. The new numbers are listed for pinning.
