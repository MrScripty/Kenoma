# Book lane W11: the solver and tendon rounds since W10

Written on 14 December 2026 by book lane W11, from `feature/accurate-arm-baseline` at `8058ec98` (T27 merged, PR #58). Writing only: no model code, test, proof or simulation was touched or run. One read-only helper checked every quoted number in the touched chapters against the reports; its findings were corrected (section 3). Every number written comes from a merged report, a test's name or the code's named constants; none was measured by this lane.

**Scope.** OM11, SOLVE2, GPU6, GPU7, GPU8, GPU9, SOLVE3, T26 and T27. Each lane had updated its own chapters; this pass made them coherent.

## 1. What was changed

| Chapter | Change |
|---|---|
| `solving/efficiency.md` | Restructured into one current story. New *What is on today*: the solver items on by default (`predict-carry`, the energy test, `shift-certify`), the stiffness-free trials, the back end, the card's exact paths, and the three model settings that changed the cost (the measured tendon law, the force by station, the smallest cube weight) with their switches; built-and-off options and diagnostics listed. The SOLVE2 section moved before *What was tried*; GPU5's covering options and GPU7's whole-curl verdict joined the table. *Why the searches creep* now runs SOLVE3 → owner's rejection of cap and floor → T26 → T27, past tense for the removed cap. *Where the time goes now* gives three dated measurements (GPU5, GPU7's whole curl, GPU9's quiet pair, 124 ms). The honest summary is dated 13 December: the last whole curl on both back ends is GPU7's 4.3×; GPU8 and GPU9 each a few per cent on the same path; the model changed twice and the card has not run the whole curl since GPU8; ten times needs about 65 ms. Summary rewritten (the stale "as of 3 December 1.4–2.3×" and "a question for the owner, the switch off" removed). |
| `solving/back-ends.md` | Dated GPU1–GPU9 and the tendon rounds; *What runs where* as of 13 December (GPU9's node sums, ratios, vectors; T27's law on the card; the Prony scaled laws on the CPU); bytes paragraph with GPU9; four new agreement rows (GPU6, GPU7, GPU9, T27); GPU7's row in the spread table; a full `KENOMA_CUDA_*` switch table with defaults, checked against the code; *The bottleneck now* became *The bottleneck, round by round*, with a current standing and what became of GPU5's four-point plan; a new *After rounds SOLVE3, T26 and T27* (889/767 → 427/499 → 449/525 iterations); leaves-out and summary brought up to date. |
| `solving/equations-to-code.md` | Dates to 13 December; work balance 0.0002 J since GPU7; the 57 % failures marked "before the skipped shifts"; trials without the stiffness and `shift-certify` as exact rewritings in the text and table; a note that T26/T27 are model changes judged against measurement, not the spread. |
| `interfaces/tendon-volumes.md` | The paragraph that described the force-scaled law as current now says every tendon cube takes the measured law since T27, and why the force by station still matters; the toe's end labelled derived, with the donors' sex not reported; −2.8 % / +3.8 % in place of "3–4 %"; the shortfall compared end to end (−29.1 → −19.0 N·m); the fully active fibre angle 9.6° under the default. |
| `tissue/fibres.md` | A pointer: the scaled tendon curve is the lab's law and was the arm's until T27. |
| `solving/line-and-tissue.md` | *Check against the run* on T27's recording (0.03°, 1.53°, its work balance), the older T24 readings labelled; "the forearm's turn is held still" corrected (free since T23). |
| `solving/linear-systems.md`, `solving/two-runs.md` | GPU5's options judged in GPU7 (off); the GPU history carried to 4.3× and "not ten times"; GPU7's spread and T26's byte-for-byte control curl; the recording made again since P20's band. |
| `solving/trust.md`, `muscle/whole-arm-1d.md` | OM11's "still to do": the Frey-Law flexion values on today's model (40.5, 61.2, 23.6 N·m, −2.43 SD); Pinter's z-scores (+2.77, +3.46); the 15°/90° ratio and the summary's −2.38 / 0.32 SD brought to OM11's −2.43 / 1.04. |
| `accuracy/disagreements.md` | Counts for OM11 (1,608/82/159) and SOLVE3, T26, T27 (82 each); 82 failing since OM11, 78 against measurement (derived); the moving-blade Ackland test ignored; the lateral triceps (19.3 N) and the controller's estimates (−19.0, −0.53 N·m) on T27's recording. |
| `arm/limits.md` | The tissue curl's bullet and the lateral triceps on T27's recording. |
| `appendix/build.md` | The optional CUDA back end's requirement and a task row. |
| Glossary | Ten terms: consistency check, event, ghost penalty, interleaved pairs, item (of the solver), nonlinear elimination, Rayleigh quotient; reference stress, station, toe-linear law. |

`book-pass-numbers.md` has a section "W11" listing every new quote with its source.

## 2. Superseded statements removed

- SOLVE3's stress cap described as an open question with "the switch off" (efficiency summary); now past tense, removed in T26 on the owner's word.
- T26's rule described as setting the tendons' stiffness today (tendon-volumes, efficiency "It is the default").
- "The bodies pull harder" (T26's curl) corrected to "needed more activation for the same moment".
- The GPU5 bottleneck and "Rounds GPU6 and SOLVE2 were at work on this" presented as current.
- Old curl figures (T23, T24) presented as current in line-and-tissue, disagreements and limits.
- No chapter in this lane's files said the hold's activation came from the path rather than the tendons (T26's first reading); the helper found none in T28's chapters either.

## 3. Checks

- The helper's number check found no wrong number in the T26/T27/GPU figures; it found ten imprecise or superseded quotes, all corrected: mixed bases for bytes (GPU5's 12 steps against GPU9's whole run), "shifted" for all factorisations, "every other tendon brick" (one at 853 MPa), "sliding" for "sliding or touching", the 64 % base, a section citation (GPU3 summary), the fully active angle under the default, the surface claim (above SOLVE1's CPU pairs, not GPU1's 30.1 mm), and two OM11-stale lines of `whole-arm-1d.md`. One inherited imprecision is left: `equations-to-code.md`'s "0.27 to 0.90° apart" is SOLVE1 section 5's own wording and includes pairs that also differ by back end.
- `python3 tools/book/sources.py check`: 2,705 sources ok; 2,711 after merging the feature branch with XR1 (no conflicts).
- `./book/build.sh` under `flock /tmp/kenoma-build.lock` (cargo `-j 2`, `nice`): built with the base's three warnings only (the mdbook-katex version, `<run>` in `appendix/sources.md`, the search index's size).
- `node tools/labcheck/labcheck.mjs` (under the lock): 113 laboratories checked, 0 failed.
- After the helper's corrections (text only), `mdbook build book` under the lock: the same three warnings.
- No laboratory was added or changed.

## 4. For the lead: fixes needed in T28's chapters (not edited here)

- `arm/whole-arm-3d.md` line 79: "the card was not run on the whole curl again" — GPU8 section 6 ran it on 10 December (2,972 s, GPU7's path). Should say the card has not run it since GPU8, before the tendon changes.
- `arm/whole-arm-3d.md` line 83 and `tissue/muscle-3d.md` line 45: "−19.0 N·m in the hold (−29.3 in T26's)" mixes end and hold. T27's −19.0 is at the end; T26's is −29.1 at the end, −29.3 in the hold.
- `arm/whole-arm-3d.md` line 89: "up to 3.3 times … (4.5 times in brachioradialis)" contradicts itself; "3 to 4.5 times". The same paragraph says T27's curl leaves the CPU's spread only in pull; T27 section 9 has the surface outside it too (25.4 against 12.4 mm).
- `muscle/load-sharing.md` line 227: the biceps and brachioradialis activation ranges "across both tendon rules" cannot be checked against T27 section 3.2, which breaks the muscles down only for the measured law.
- `tissue/muscle-3d.md` line 50: "the whole −0.44 N·m of tissue round 23's curl" is T23's figure; T27's recording gives −0.53 N·m.

## 5. Left for later

- No chapter-number test pins any quote of these chapters.
- The whole curl on the card on today's model, and a calibrated band, are not run; the chapters say so.
- OM11's date: `muscle/whole-arm-1d.md` says 2 December, `trust.md` and `disagreements.md` 3 December (the round ran 2–3 December).
