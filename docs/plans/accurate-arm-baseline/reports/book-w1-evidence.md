# Book lane W1: where the numbers come from, and where the model and the measurements disagree

Writing lane W1, 2026-11-28, on `worktree-agent-a4db1238935d9d080`. Base `feature/accurate-arm-baseline` at `87eb86c8` (book pass, neurovascular round 2), fast-forwarded to `2811e131` (ST1, P20, own-mesh stage 2) before writing the failure list. Low-resource mode (`local/agent-briefs/writing-common.md`): no cargo, no builds of the simulator, no tests. **The full book build (`./book/build.sh`) and labcheck were not run**; the lead runs them.

## Summary

| Item | Outcome |
|---|---|
| `book/src/accuracy/evidence.md` | **Written.** "Where the numbers come from": the three labels and the register; a default is the mean of the measured distribution, with subject metadata kept; pooling (subject-weighted mean and pooled SD, with a worked example that reproduces R29a's 1.06 ± 0.34 N·m/rad); when to pool and when to print (index abduction, the capsule's 1.12 mm, R26a's judged rule); like-for-like tests (T4 restated as a statics check, the CT joint-space bias, Mihata's opened bed, holzbaur2007vol's unlike PCSA); research over the atlas (ulna 3.91 mm, the olecranon's beak, ECU's groove, the thenar origins); SD scores, which spread, weighted misfit and AIC (linked to `joints/fitting-to-ct.md`, not repeated); why calibration is refused (R29a's table of passive curves). A pencil-and-paper "Try it"; no lab. |
| `book/src/accuracy/disagreements.md` | **Written.** "Where the model and the measurements disagree": the counts and why they differ; every failing measured comparison by region (wrist muscles, shoulder, elbow, the wrist's bones against CT, the hand, the nerves, the soft tissues), each with source and n, the model's value and SD score, the cause in the reports' words and what is planned; the two failing comparisons of the model with itself; a link to `arm/limits.md` for printed disagreements. |
| `SUMMARY.md` | Both pages at the end of "How good is the answer?". `other-methods.md`'s **Next** now leads to the evidence page; the disagreements page's leads to `shapes/swept-sections.md`. |
| `arm/limits.md` | One sentence in "Comparisons that fail" linking both pages. No number changed. |
| Glossary (`appendix/glossary/accuracy.md`) | Ten terms: chapter-number test, default (of a value), finding (of the register), ignored test, like-for-like comparison, parameter register, printed reference, SD score, subject metadata, weighted misfit. Measured, derived and judged value, pooled SD and subject-weighted mean already existed. |
| `book-pass-numbers.md` | Section "From W1 (evidence pages)": every number quoted, with report and section (and test name where there is one); rows a chapter-number test could pin are marked. |

## 1. How the failure list was built

From the reports the brief names (`book-pass-2026-11-28.md`, `joint-round19.md`, `hand-h2g.md`, `carpus-round4.md`, `neurovascular-volume-2.md`, `r26a-*.md`, `r26b-*.md`, `r29a-passive-muscle.md`), the register's findings (`models/arm/register/*.toml`), and the reports these point to for a cause or a measured value (`joint-round9.md`, `joint-round16.md`–`18.md`, `r21d-radial-share.md`, `r28a-hand-gaps.md`, `line-model-forearm-shares.md`, `neurovascular-volume.md`, `nerves-round1.md`). `soft-tissue-st1.md` merged during the lane and is included (its printed misses). `ownmesh-stage2.md` and `p20-solver-band.md` merged too; neither has a failing comparison of the model with a measurement (own-mesh's styloid and notch readings are of the donors' mean shape, not the model; P20's band is the solver's own spread).

**The count, as the page gives it.** The book pass's 12 failures (all comparisons with measurement or the line model, after the chapter-number tests were re-pinned) at `32d4e8f1`; then H2g (index abduction now passes), carpus round 4 (ECU through rotation, new, failing) and neurovascular round 2 (`mihata2025`, failing) merged after it (commit times: book-pass merge 13:58, H2g and carpus round 4 14:18). No workspace run has counted the merged model since. The page does not print a new total, because no run measured one.

## 2. Where the reports disagree (all 2026-11-28)

| What | One report | Another | On the page |
|---|---|---|---|
| Failing tests | book pass: 12 (1,420 passed, 117 ignored) | lanes: joint round 19 34, H2g 32, carpus round 4 37 (34 after re-pins), R26b 33, ST1 34 | both, with why: the lanes ran before the book pass re-pinned about twenty chapter-number tests |
| Ulnar deviation strength | R26b and the book pass −1.16 SD | carpus round 4 −1.13 SD (after ECU's groove) | both |
| Wrist strength across studies | R26b, book pass: extension −1.87, flexion +1.14 | carpus round 4: −1.79, +1.13 | both |
| ECU's measured leverage | R26b: "23–29 mm in every measurement" | carpus round 4: `nichols2015` about 17.5–19.5 mm, so 17.5–29.3 mm | both, quoted |
| `mihata2025` | neurovascular round 1: "The test passes either way: 6.30 % against 7.03 %" | round 2: 6.30 % fails the 6.7–11.9 % band | both; round 1's statement is wrong on its own band |
| Relaxed elbow stiffness score | joint round 19: +4.3 SD (against `wiegner1986`) | R29a: +4.7 SD (against the proposed pooled 1.06 ± 0.34) | both, labelled; the committed test still uses `wiegner1986` alone (`real_elbow_round19.rs`, `WIEGNER_STIFFNESS`) |

## 3. Numbers: traced, derived here, dropped

- **Traced:** every number on both pages is in `book-pass-numbers.md`, "From W1", with its source.
- **Traced to the register or a test's output, not a report:** the ulnar-deviation limit's 28.3° → 39.9° → 40° and its 582 adults (finding `wrist-ulnar-deviation-low`); "6 to 27 men" in the strength studies (finding `wrist-strength-across-studies`); `delp1996`'s 10 men (register); supraspinatus's 0.377 (finding `supraspinatus-shortest-with-fixed-blade`); the pinch norms' 18–25 y and the carrying angle's 11.6 ± 3.2° (the tests' printed lines, as their reports quote them).
- **Derived in the chapter** (worked example and "Try it", from R29a's inputs, shown step by step): 18.24, 15.60, 2.88, 0.35, 3.23, 0.18, 0.26, 0.44; and 1.0 × √7 ≈ 2.6 (`nerves-round1.md` gives the SD from the SEM). The worked example's result reproduces R29a's 1.06 ± 0.34; the same formula reproduces H2g's 26.8 (14.1) N and R29a's 1.12 ± 0.47 mm (checked by hand here, not printed beyond the quoted results).
- **Untraced, dropped from the chapter:** Roth's "two groups of ten", Solitro's "twelve elbows" and Veeger's "five specimens". They appear in an existing chapter or in registry notes, not in a report read here; the registry note for `veeger1997` also says the 4 mm is reported for one specimen. The page gives the measured values without these counts.
- **Not used, for the lead:** `arm/limits.md` states "0.45 of their extension" for Holzbaur's men and the posterior bundle's 10.0 %; neither is in the reports this lane read. The disagreements page links `limits.md` for them rather than quoting.

## 4. For the lead

1. **Re-count on the merged model.** The next workspace run settles the failure count; the page's "How many tests fail" then wants its book-pass paragraph updated.
2. **When R29a's plan is applied** (the pooled stiffness target, the capsule's 1.12 mm), both pages' entries move: the evidence page describes both as proposals as of 28 November 2026.
3. **`arm/limits.md`'s "Five groups"** predates carpus round 4's ECU test, Mihata's assertion and H2g's pass; it is consistent with the disagreements page in what it lists but no longer complete. Re-dating it is a book-pass item.
4. **Proposed lab (not built; needs WebAssembly):** "Pool and score". Two to four studies, each a mean, SD and n, with a switch per study, "like for like" or "printed"; the pooled mean and SD update, and a number line shows the model's value with the ±1 and ±2 SD bands of the pooled target and of each study. Presets: the relaxed elbow (Wiegner, Howell, Wu printed; model 2.66), index abduction (Tracy, Cho, Sars printed; model 22.3), the capsule (Fukai, Cohen). A second panel toggles SD against SEM for Mihata (±2.6 against ±1.0) to show why the standard error is not the band.

## 5. Checks

- `python3 tools/book/sources.py check`: 2,263 sources ok; 2,265 after merging `5c4f6710` (book lanes W2 and W3). `sources.py render`: ok (the rendered pages are git-ignored).
- After that merge the disagreements page links W2's `arm/fingers.md` and `arm/thumb.md` and W3's `joints/passive-elbow.md` and `joints/forearm-rotation.md`; the conflicts in `book-pass-numbers.md` and `execution-ledger.md` were append-only, both sides kept.
- `mdbook build book` (`.tools/cargo/bin`): built; both pages render, with no KaTeX errors in their HTML; lab widgets are absent, as expected without compiled labs.
- Every source link on the two pages resolves to an anchor in the rendered sources page.
- **Not run:** `./book/build.sh`, `node tools/labcheck/labcheck.mjs`, any cargo command or test.

## Sources

No new registry entry. Ids cited on the pages: `wiegner1986`, `howell1993`, `wu2018catch`, `persad2021`, `murray2000`, `holzbaur2005`, `tracy2015`, `cho2026himdna`, `sars2018`, `fukai2022`, `cohen2007`, `kahmann2023`, `andreassen2026data`, `mihata2025`, `holzbaur2007vol`, `bodyparts3d-2009`, `nemeth2015`, `garland2018`, `mirakhorlo2016data`, `loren1996`, `delp1996`, `nichols2015`, `holzbaur2007mom`, `burkholder2001`, `ward2009`, `hauraix2018`, `horii1993`, `chen1986`, `markolf1998`, `roth2021`, `solitro2021`, `smithson2021`, `veeger1997`, `vanroy2005`, `kursa2005`, `valerocuevas1998`, `valerocuevas2007`, `massywestropp2023`, `li2003thumbmotor`, `kalshoven2024`, `kleinrensink1995`, `vedsted2006`.
