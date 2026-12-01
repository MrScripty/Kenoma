# Hand round H2v: a robust LP for the hand tests; a second splinted study

Lane H, round H2v, 2026-12-01. Base: `feature/accurate-arm-baseline` at `05e4fc99` (H2u and J26 merged), fast-forwarded. Inputs read: `hand-h2u.md` and `hand-h2t.md` in full, the hand sections of `execution-ledger.md`, the hand tests' LP code (`crates/biomech_arm/tests/common/lp.rs`, the H2u wrapper in `hand_h2_grip.rs`), `didomizio2008` in full (the local copy from R45a's helper, `local/research-data/r45a-helper/domizio2008/`, not committed), `bhardwaj2011`'s methods (PMC, open access). No helper (the brief forbade sub-agents).

**Labels.** *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, 45 W, the machine shared with another repository's builds, cargo `-j 2`). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it.

**Terms.**
- **LP**: the linear programme each hand strength test solves: the largest load the muscles (each between 0 and its strength) and the contacts (each within its friction cone) can hold with every joint balanced.
- **Balance residual**: how far an LP answer leaves a joint unbalanced (N·m; the reading row in N).
- **Dual certificate**: the solver's dual values `y` give an upper bound on what any balanced set of forces could hold (weak duality); an answer within a small gap of that bound is shown to be the largest.
- **Fault pass**: a test that passes only because of a fault; it does not count.
- **Braced** / **held**: the wrist held by a splint (the LP balances only the finger joints) / by the model's own muscles.

## Summary

| Item | Outcome |
|---|---|
| 1. Robust LP | **Replaced.** The hand LP (`tests/common/lp.rs`) now solves with `microlp` 0.8 (Apache-2.0; pure Rust; bounded-variable dual simplex with presolve, scaling, an LU basis and Harris's ratio test) and **checks every answer**, panicking on a failure: bounds and every row's balance within 1e-9 of the row's largest term + 1e-9 absolute, optimality by a dual certificate (gap ≤ 1e-8 of the objective), and every "infeasible" confirmed by the rows' least violation. H2u's retry wrapper is gone. Over every hand test (22,546 answers in `hand_h2_grip` alone, ignored diagnoses included): **no check failed**; largest imbalance 9.1e-11 N·m; worst gap 4.9e-10. 3,043 sampled LPs re-solved by HiGHS (scipy) agree (worst 2.9e-8, HiGHS's own answer being 1.7e-9 unbalanced). |
| 2. Verdicts | **No verdict changed. No fault pass exposed**: every pass rested on a balanced answer. Numbers that moved: the H2 Kaufmann pull in the measured posture **0 → 10.34 kgf** (−0.88 SD; printed only; the old "the flexors cannot balance" was the old solver's sub-optimal answer), solved **14.84 → 16.53 kgf** (+4.28 SD); the held measured posture at 45° now has an answer (179 N, 30.2 %; none before); vertex-dependent muscle patterns in pinches. |
| 3. `CHOICE_TOLERANCE` | **Kept at 1e-4** (comment updated). With every LP checked, two solved postures still miss by 1.0e-5 of the grip (2.2e-3 N of 218 N; 3.9e-3 N of 373 N), reported converged: the load sharing's precision, not the LP's. At 1e-5 two tests stop with an error. |
| 4. Di Domizio | **New like-for-like tests**, both **pass**: H1 braced 23.9 % at 30° (elbow 105°), H2 on 50 mm bars 14.1 % (measured posture; solved 18.4 %), against `didomizio2008`'s splinted **23.1 %** (5 F, 5 M; Fig. 1 digitised from its pixels), window 10 points (judged, Bhardwaj's). `bhardwaj2011`'s tests unchanged (both still fail). Disagreement recorded in `accuracy/disagreements.md`, protocols compared like for like. |

## 1. The robust LP

### 1.1 What was wrong

The old solver (`common::lp::optimum`) was a dense big-M tableau (M = 1e6) with Bland's rule, absolute pivot tolerances (1e-9 on reduced costs, 1e-12 in the ratio test) and no check of its answer. H2u found it breaking balances by up to 0.04 N·m. This round found a second fault: on some LPs it stopped at a **balanced but not largest** answer, which H2u's check (balances and bounds only) could not see. In the H2 Kaufmann pull with both clamps it returned 0 in the measured posture, where the largest is 10.34 kgf.

### 1.2 Choice

Three options were weighed (the brief's): a pure-Rust LP crate; a two-phase simplex with Bland's rule written here; another sound method. The standards say to reuse an established library for difficult numerical semantics. Candidates found: `microlp` 0.8.0 (fork of `minilp`; Apache-2.0; dual simplex with bounded variables, presolve, scaling, LU factorisation with updates, Harris's ratio test with bound shifting, anti-cycling; it checks each returned solution against the problem as written, and returns duals and reduced costs) and `clarabel` (Apache-2.0; interior point, heavier, and its answers are not vertices). Chosen: **`microlp`**, as a dev-dependency only (`[workspace.dependencies]`; `biomech_arm` and `biomech_labs` dev-dependencies, since `biomech_labs`'s tests include the same module). Its dependency tree: `sprs`, `ndarray`, `log`, `web-time`, `num-*`, `smallvec`, `matrixmultiply`, `rawpointer`, `portable-atomic*`: all MIT or Apache-2.0. Its own disclaimer says it cannot guarantee optimality on every problem; hence the checks.

### 1.3 The checks (`common::lp::check`)

Every answer of `optimum`, `largest` and `largest_with` is checked before it is returned; a failure panics, so a broken balance can never pass silently.
- **Bounds**: each force within `[−1e-9, upper + 1e-9]` N.
- **Balance**: each row's residual within `BALANCE_TOLERANCE · scale + BALANCE_FLOOR`, `scale` the row's largest term `|a_ij x_j|` (or its right-hand side); `BALANCE_TOLERANCE` = 1e-9, `BALANCE_FLOOR` = 1e-9 (N·m or N).
  - Justification: the rows are joint moments (terms 10⁻³ to 10² N·m) and the reading (N). The solver holds each row to its feasibility tolerance, set to its minimum, 1e-10; the floor is ten times that, so the solver's own contract plus rounding always passes. The largest imbalance found over every hand test was 9.1e-11 (7 % of its allowance). On a grip's largest moment (a few N·m) 1e-9 relative is a few nN·m, a few µN on a 1 mm lever, against the 0.1 N to which grips are printed; H2u's 0.04 N·m is ten million times larger.
- **Optimality**: with the solver's duals `y`, `d = cost − rowsᵀy`; the gap `y·(rhs − rows·x) + Σ (max(d_j,0)·u_j − d_j·x_j)` is the bound less the answer. Accepted if ≤ 1e-8 of the objective (a 300 N grip at most 3 µN short); worst found 4.9e-10. A reduced cost within 1e-9 of its terms counts as zero (rounding): some thumb muscles' capacities reach 1e12 to 4e18 N (the passive force–length curve extrapolated far past its range), and 1e-18 × 4e18 would otherwise read as a 1.6 N gap (this was seen once, `the_median_block…`'s second-phase LP; HiGHS agreed with the answer to 2e-17). A negative gap is allowed only down to what the tolerated imbalances and bound excesses explain.
- **Infeasibility**: an "infeasible" report is confirmed by the least summed violation of the rows (a phase-one LP, itself checked); it must exceed the balance tolerance. Five hand LPs were proved infeasible (least violations 3.3e-4 to 0.18 in row units, at least 1.9e-5 of the rows' scale).
- An unbounded report or a solver failure panics (with a non-zero goal and bounded forces neither can occur).

### 1.4 Verification

- **`hand_lp`** (new, 4 tests, pass): 300 random bounded problems (2–3 rows, 6–7 variables, coefficients 10⁻³–1, bounds 1–1,000) against every vertex of their feasible sets: 199 feasible agree within 1e-8, 101 infeasible agree; Beale's cycling example ends at 1/20; a small balance with known answers (40 N, 30 N with an offset, none when the offset cannot be held); the check refuses a 0.04 N·m imbalance, a force 1e-6 N past its bound and a balanced answer 1 N short, and accepts an imbalance of half its tolerance.
- **Survey** (`KENOMA_LP_LOG`): 21,297 answers over `hand_h2`, `hand_h2_grip` and `grasp` with their ignored diagnoses: largest imbalance 9.2e-11; gap median 0, 99.9th percentile 1.4e-11, largest 4.9e-10.
- **Independent solver** (`KENOMA_LP_DUMP`, `tools/research/h2v/cross_check_lps.py`): every 7th LP of that run, 3,043, re-solved with HiGHS's dual simplex and interior point: all agree; worst relative difference 2.9e-8, where HiGHS's answer is the higher and leaves a row unbalanced by 1.7e-9 (this round's is balanced to 1e-16).
- **Counts** (solver cost): `hand_h2_grip` with its ignored diagnoses, 22,546 checked answers and 642,066 simplex iterations; `grasp` 39 answers, 652 iterations. The old solver counted no iterations. Wall time of `hand_h2_grip` with its diagnoses, one thread, the same session: 90.0 s before, 91.9 s after (45 W, shared; not a solver comparison).

### 1.5 Every hand test re-run (`hand_h2`, `hand_h2_grip`, `hand_h2k`, `hand_h2_curl`, `grasp`, ignored included; and `biomech_labs`)

Before (old solver) and after, both single-threaded on the same build session, every printed line diffed.

**Verdicts: none changed.** `hand_h2` 11 / 1; `hand_h2_grip` 13 / 10 with ignored (the export test fails without its environment variable, as before) plus the new Di Domizio test (passes); `hand_h2k` 3 / 0; `grasp` 14 / 2 plus the new Di Domizio test (passes); `biomech_labs` 330 / 4 / 5, as H2u's. **No fault pass exposed**: every passing test's LPs pass the checks; no pass rested on a broken balance.

**Numbers that moved** (all printed, none asserted):

| Where | Before | After |
|---|---|---|
| H2 Kaufmann pull, both clamps, measured posture | 0.0 kgf (−9.50 SD) | **10.34 kgf (−0.88 SD)**, 2.80 N of tendon per N read |
| same, posture solved under load | 14.84 kgf (+2.86 SD) | **16.53 kgf (+4.28 SD)** |
| same, FDS alone, solved | 6.05 kgf (−0.65 SD) | 6.07 kgf (−0.63 SD) |
| FDP alone, FDS alone, measured posture; FDP alone solved | 0, 0, 7.96 kgf | unchanged (0 proved largest) |
| `diagnose_the_flexed_wrists_loss`, measured posture, wrist held, no passive extras, 45° | no answer (−inf) | **179 N, 30.2 %** |
| same, solved posture, wrist held, neutral | 314 N, 30.0 % at 30° | 313 N, 29.9 % |
| `survey_…`, cylinder 45° solved: friction share; middle proximal / distal loads | 46.9 %; 21 / 27 N | 47.1 %; 23 / 28 N |
| `diagnose_the_proximal_phalanges…`: extensors' MCP moment | −0.970 N·m | −0.969 N·m |
| Least-activation grip at −35°: Σa² chosen (vertex) | 13.3460 (14.2716) | 13.3462 (14.1748) |
| Tip, palmar and key pinches: muscle forces in the printed patterns | e.g. tip FPL 13, EPL 22 N | FPL 33, EPL 63 N (at its ceiling); the loads unchanged |
| `hand_h2` index abduction pattern | FDS index slip 1 N | FDS radial index slip 1 N |
| "−0.0 %" in four block prints | −0.0 | 0.0 |

The pinch and abduction patterns are vertices of non-unique optima (the load is the same; H2s's lesson: a maximum-force LP's muscle pattern is one vertex, not a prediction). Every asserted number is unchanged: the two-bar test (299 N, 13.4 %; solved 409 N, 18.8 %), Mogk held (30.9 %; solved 37.7 %), T-G1, Neumann, the thumb tests, the posture test.

**Corrections to earlier reports:** H2t's "in H2's fixed measured posture the flexors alone cannot balance the fingers … the reading is 0" (both clamps) and H2u's 14.84 kgf were the old solver's. H2u's comment that the Mogk held test needs the passive extras because "without them the small simplex finds no balanced answer" was also the solver: without them the measured posture reads 256 / 179 N (30.2 %). The test keeps the extras (the model's own laws); comments corrected.

### 1.6 `CHOICE_TOLERANCE` reviewed

Probed with 1e-5 and the robust LP, every call logged (133 calls in `hand_h2_grip`): shortfalls up to **1.04e-5 of the grip**: 2.19e-3 N of 218.07 N (`survey_the_posture_solved_under_load`) and 3.88e-3 N of 373.08 N (the two-bar test's solved sweep at 20° of extension), both reported converged by `share_load`; 11 calls unconverged but within 1e-5. So the misses are the load sharing's own precision, not a broken LP. **Kept at 1e-4** (judged, model-own); the comment records why.

## 2. Di Domizio et al. 2008, like for like

### 2.1 The source (read in full)

`didomizio2008` (J Appl Biomech 24:298–303; technical note):
- 10 healthy volunteers, **5 F, 5 M**, 22.6 (2.8) y, 73.4 (11.0) kg, 173.5 (7.0) cm; one woman left-handed; all tested on the right hand. Not split by sex; equal numbers, so the mean weights the sexes equally.
- Protocol "outlined previously" (Mogk & Keir 2003a = `mogk2003`: seated, elbow 105°). Forearm supported mid-prone; the wrist, hand and dynamometer unsupported. MIE dynamometer, constant **50 mm** span, power grip.
- Custom dorsal Plexiglas splints, 12–15 cm long, 4 mm thick, taped just proximal to the wrist crease and across the distal palm, holding 30° flexion, neutral, 30° extension, no radioulnar deviation.
- 24 trials **randomised** between splinted and free, three postures and four efforts (12.5, 25, 50, 100 % of maximum); each 10 s, force averaged over 3 s at the target. Maximum: free neutral wrist, repeated until two efforts within 5 %. "Use of a splint did not significantly alter grip force at any target force level."

### 2.2 Digitised (`tools/research/h2v/digitise_didomizio2008_fig1.py`, output `out_fig1.txt`)

Fig. 1 is a raster (869 × 594 px). Gridlines at every 10 % found and checked (each within 0.1 %); bars split by their top edges and whisker caps. 100 % target, % of the free neutral maximum, mean (SD):

| | Flexion 30° | Neutral | Extension 30° |
|---|---|---|---|
| Free | 45.42 (12.09) | 70.76 (11.89) | 78.17 (16.96) |
| Splinted | **55.17 (12.67)** | **71.73 (9.94)** | 82.26 (13.06) |

Derived (ratio of means; per-subject losses not printed): **splinted 23.1 %** less at 30° of flexion, free 35.8 %. Reading uncertainty about 1 px (0.2 %), the loss ±0.4 points. R45a's helper's graph reading (55 / 72, 24 %) agrees. The loss's own SD is not printed; from the bars, first order, 15.4 (correlation 0.5) to 20.6 points (0).

### 2.3 The tests (decided before the runs)

Window 10 points (judged: `bhardwaj2011`'s braced window; the derived spread is wider, so 10 is the narrower). Elbow 105° (the cited protocol), forearm at its zero.

| Test | Model | Measured | Verdict |
|---|---|---|---|
| `grasp::the_braced_grip_at_30_degrees_of_flexion_against_didomizio2008` (H1, closing moment alone) | 294 → 223 N, **23.9 %** | 23.1 % | **passes** |
| printed: H1 held by its muscles | 219 → 167 N, 24.1 % | free 35.8 % | (unlike: held vs free; printed) |
| `hand_h2_grip::the_braced_grip_on_an_mie_handle_at_30_degrees_of_flexion_against_didomizio2008` (H2, two bars 50 mm, braced; measured posture asserted) | 265 → 228 N, **14.1 %** | 23.1 % | **passes** (9.0 points off) |
| printed: solved posture | 346 → 282 N, 18.4 % | | inside |
| printed: H2 held, measured / solved | 22.8 % / 28.8 % | free 35.8 % | |

These are new passes, not fault passes: Di Domizio's subjects simply lost less than Bhardwaj's. The H2 measured posture's pass is near the window's edge.

### 2.4 Bhardwaj kept as its own target

Both `bhardwaj2011` tests are unchanged and still fail (H1 laboratory 23.2 % at elbow 90°; H2 two-bar 13.4 %). Merging the two into one band (23–46 %) would loosen both measured tests, so they stay separate. The disagreement is recorded in `book/src/accuracy/disagreements.md` ("Two splinted studies disagree on the bent wrist"), protocols like for like. Bhardwaj's methods were re-read (PMC): 100 adults (60 M, 40 F, 19–56 y), standing, arm at the side, elbow 90°, forearm neutral, Jamar (handle position not stated), dorsal thermoplastic splints with an aluminium strip, unsplinted first and then the splints in sequence, one attempt per position, 15–30 s apart; the splint cost 19–25 %. What may separate them (judged, untested): single attempts in a fixed order and a costly stiff splint (Bhardwaj), standing vs seated with the forearm supported, a 3-second held force and n = 10 (Di Domizio).

## 3. Tests and checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, `-j 2`, 4 test threads, 45 W, shared): **1,564 passed, 53 failed, 148 ignored** (on this branch: H2u, J26 and ST5 merged). Against H2u's 1,555 / 53 / 146 (before ST5's and J26's merges):
- **failed: the same 53 by name** as H2u's list (section 5 of `hand-h2u.md`), except that ST5 moved the fat pads' volume test into a unit test of `tissue_fat_pads` (still failing). No failure is this round's.
- **passed +9:** this round's six new tests (`hand_lp` ×4, the two Di Domizio tests); J26's report gives +2 passed and +2 ignored for J26 and ST5 together; one more pass was not traced by name.
- **ignored +2:** J26's trace and ST5's (J26's report).
The 53: wrist muscles 10 (`atlas_forearm` ×6, `carpus_round4`, `carpus_round5`, `carpus_round6` ×2); wrist bones 2 (`joint_round20`); elbow 19 (`atlas_arm` ×4, `atlas_forearm` Ettema ×4, `flexor_sharing` ×4, `real_elbow` ligaments, `real_elbow_round9` T4k, `real_elbow_seating` Bottlang, `real_elbow_round19` relaxed rest, `arm_part` Murray, `joints` ×2); shoulder 1; hand 13 (`grasp` held and Kaufmann, `arm_catchup` braced against Bhardwaj, `hand_h2` T-F2, `hand_h2_grip` ×9); soft tissue 2 (`soft_tissue_probe`, `tissue_fat_pads` unit test); nerves 2; the base's `tissue_belly` ×2, the real elbow's curl, and the desktop window check (`headless`, environmental).

**After merging `feature/accurate-arm-baseline` (ST6, `cabcaa39`):** no conflict; ST6 touched no hand file. `hand_h2`, `hand_h2_grip`, `hand_lp` and `grasp` re-run on the merge: the same verdicts (`hand_h2_grip` 9 passed, 9 failed, 6 ignored; `grasp` 13 / 2 / 2; `hand_lp` 4 / 0); `sources.py check` 2,642 ok; the book builds. The whole count was not run again (ST6's report gives its own tests' verdicts).

**`biomech_labs`:** 330 passed, 4 failed (`arm_catchup` braced grip against Bhardwaj, `arm_part` Murray, `joints` ×2: the base's), 5 ignored; the same as H2u's.

**New tests:** `hand_lp` ×4 (pass); `grasp::the_braced_grip_at_30_degrees_of_flexion_against_didomizio2008` (passes); `hand_h2_grip::the_braced_grip_on_an_mie_handle_at_30_degrees_of_flexion_against_didomizio2008` (passes).

**Changed, not loosened:** no measured window moved. Removed: H2u's `solves` / `verified_largest` / `UNSOLVED` (superseded by the checks). Model-own `CHOICE_TOLERANCE` kept. `two_bar_with_elbow` and `grip_with_the_elbow_at` / `held_grip_with_the_elbow_at` added (elbow as a parameter; the old callers keep 90°).

**Other checks:**
- `cargo clippy --profile measure --all-targets -- -D warnings` on `biomech_arm` and `biomech_labs`: clean. rustfmt: this round's files clean.
- `arm_builder --check` and `--volume --check`: pass (`arm.json` unchanged; no model value changed).
- `python3 tools/book/sources.py check`: 2,642 sources ok.
- `./book/build.sh`: built (the usual warnings: mdbook-katex's version, a large search index, the unclosed `<run>` tag in `appendix/sources.md` from another lane's entry). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.
- Not run by this round: `hand_h2_curl`'s ignored long curl fails in 0.2 s with `Derivative(Muscle { flexor_digitorum_superficialis_ring, InvalidInput })`; it calls no LP (H2u reports the curl stopping at its start for want of strength); not run on the base here.

## 4. For the owner and the lead

1. **The bent-wrist target** (H2u's question, now with data). Two splinted studies disagree by a factor of two (46.3 % against 23.1 %). The model meets Di Domizio's (H1 23.9 %; H2 14–18 %) and fails Bhardwaj's. Both stay as separate tests. Is Di Domizio's randomised, sex-balanced protocol to be treated as the primary braced target (Bhardwaj's test kept, its failure reported as a protocol disagreement), or should both count equally until a study like the one in data requests 1.H2v settles it?
2. Some thumb muscles' capacities in the pinch LPs reach 1e12–4e18 N: `common::lp::capacity` takes the passive force–length curve far past its measured range (fibres stretched well beyond 1.34 of optimal). The LP answers are unaffected (those muscles carry ~1e-6 N), but the bound is not physical; a check in `capacity` (or the `passive_range` flag) would say where. Worth a look in a thumb round.

## 5. Sources and requests

**New:** none. **Updated:** `didomizio2008` (`reference/sources/r45a.toml`): protocol re-read in full, Fig. 1 digitised, the tests it is the target of.
**Used, already registered:** `didomizio2008`, `bhardwaj2011`, `mogk2003`, `kaufmann2007jamar`, `caumes2019`, `popp2023wrist`, `shimawaki2019`, `neumann2019grip`, `wimer2009cyl`.
**Software:** `microlp` 0.8.0 (crates.io, Apache-2.0, <https://github.com/Specy/microlp>); HiGHS via scipy 1.18.1 (MIT) for the offline cross-check only.
**Data requests** (`data-requests.md` 1.H2v; listed, not sent): `didomizio2008`'s and `bhardwaj2011`'s per-subject grips with sex; a study separating the protocol differences.
