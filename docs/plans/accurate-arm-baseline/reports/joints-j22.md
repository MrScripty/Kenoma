# Joint round J22: R51a's strain-stiffening cartilage law, built, run and left staged

Written on 2026-11-30 by joint round J22, on branch `worktree-agent-a4e02fce8dc61601c`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `b971bc1b` (R51a merged), and `f6055a23` (elbow round E3, tests and documents only) was merged before the workspace run.

**Build and timing.** Own `target/`, `measure` profile only; `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. Power was 45 W, with other lanes running (GPU2, tissue round 22, ST5, E3), so no wall times are compared. No helper was used.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here or in R51a.
- **Judged**: a reading that no number states.
- Unlabelled numbers are the model's own output, from the tests named.

**Words.**
- **Overlap share** (x): the overlap of the undeformed cartilage surfaces over the pair's combined thickness.
- **Staged toggle**: a switch in the spec that builds a part into the model files without making it the default.
- **Fault pass**: a measured check that passes only because of a modelling fault (owner, 2026-11-29). It does not count as a pass.

## Summary

1. **The law is built, behind a staged toggle.**
   - **The law.** p = A (e^{Bx} − 1). The code is `FoundationLaw::Exponential` in `crates/biomech/src/joint/contact.rs`.
     - The pressure, the energy, the thickness derivative and the exact tangent (`Foundation::stiffness_at`) are all analytic.
     - Past x = 0.9 the law continues as a straight line, as the large-strain law does.
   - **The constants.**
     - B = 9.0, derived from a human knee analogue (`robinson2016cartilage`).
     - A = S/B = 1.43 MPa, derived. It is computed from the confined modulus, so the slope at zero depth is exactly `kahmann2023`'s 12.86 MPa.
     - A calibrated A can be given (`stiffening_scale`).
   - **The toggle.** It is `[contact.stiffening] on` in `elbow-spec.toml`. When on, the builder writes `stiffening_exponent` into both joints of `elbow.json` and `elbow-seated.json`, and into the radio-ulnar cartilage of `ligaments.json`.
   - **The other contacts follow.** The distal radio-ulnar joint and the olecranon's stop now take the humero-ulnar cartilage's law (`CartilageDefinition::take_law`).
2. **The validity bound** is `CartilageDefinition::deepest_valid_overlap`. It is used by the curl, the sweep and the real-elbow lab.
   - **The stiffening law: 0.30.** This is the measured human range (`robinson2016cartilage`, 0–30 % at 20 %/s), about 19.8 MPa (derived).
   - **The large-strain law keeps its chosen 0.25** while it is the default.
3. **The confirming run: the law is not adopted.**
   - **The curl passes** on the stiffening law: 17.9 % overlap at 5.75 MPa, against the 0.30 bound.
     - B = 6 gives 20.3 % at 5.09 MPa; B = 12 gives 16.1 % at 6.33 MPa.
     - With the weight welded to the hand: 14.1 % at 3.63 MPa.
   - **Measured rigs of the seated elbow regress:**
     - `kahmann2023`'s radial share at 1000 N goes from 67.0 % (pass) to **93.2 %** (band 39.0–75.4, FAIL);
     - `markolf1998`'s varus share goes from 15.3 % (in its 7–27 % band) to **0.6 %**;
     - Roth's intact secant goes from 1.13 (below its 1.25–1.42 band) to 1.90 (above it);
     - the rigs' weighted misfit goes from 39.0 to 76.1.
   - **The refit of A fails.** Kahmann's force–approach slope over 400–1000 N rises **110 %** (at 60° of pronation) and 93 % (neutral), far past the 12 % trigger. No scale A from 0.2 to 1.43 MPa brings it back within 12 %: at 0.2 MPa it is still +83 %. The radial share also *rises* as A falls.
   - **Result.** The toggle is left off. Nothing is re-pinned, and the curl still fails honestly on the large-strain law's quarter (25.9 %).
4. **Why the rigs regress (a fault in the seated radial head, found here).**
   - In Kahmann's rig at 1000 N the seated radiocapitellar contact is pressed through **58 %** of its mean combined thickness under the large-strain law (12.4 MPa). At 400 N it is already 41.5 %.
   - Under the stiffening law the same contact is pressed through 36 % (39 MPa).
   - **Both are past their law's bound.** So the base's passing share rests on the large-strain law used far outside its range.
   - **The small area.** The seated radial head bears on 17–32 mm² at 100 N (measured 76 ± 27 mm², `smithson2021`; `real_elbow_seating` prints it). This small area is what drives both laws out of range (judged).
   - **The question for the lead** is in section 6.
5. **Other items.**
   - **Kahmann's protocol.** The wording in `elbow-spec.toml` (`[contact.material]`) is corrected: each 100 N step was held 60 s, and the film was calibrated only to about 1.4 MPa, so its 10.1 MPa peaks are extrapolated. `elbow.json` and `elbow-seated.json` were regenerated with the builder.
   - **R51a's table.** Its 10 % and 20 % pressures were an arithmetic slip: 2.09 and 7.21 MPa, not 2.11 and 7.80. Its 30 % value (19.83 MPa) and its overlaps at 3.70 and 10.1 MPa are right.
   - **The tissue model's bone contact is not reached.** The tissue bodies do not use `Foundation` or the elbow definitions (`tissue.json` is unchanged). Nothing changes for tissue round 22.

## 1. The law and its plumbing (task 1)

**Code.**

| Where | What |
|---|---|
| `biomech::joint::contact` | `FoundationLaw::Exponential { stiffening, scale }` (`Eq` dropped from the enum: it now holds floats). `FoundationLaw::exponential_matching(B, S)` gives A = S/B. `Foundation::stiffness_at` is the exact tangent of all three laws. `pressure` and `pressure_at` are analytic, with `e^z − 1 − z` summed as a series below \|z\| = 10⁻³ to avoid cancellation. The existing two laws' code paths are untouched. |
| `biomech_arm::real_elbow::CartilageDefinition` | `stiffening_exponent` and `stiffening_scale` (both optional; absent in older files). `law()`, `foundation()`, `confined_modulus()`, `take_law()`, `deepest_valid_overlap()`. |
| `druj_contact.rs`, `olecranon_stop.rs`, `RealElbow::assemble` | The two extra contacts are built from `cartilage.foundation()` and take the humero-ulnar cartilage's law. |
| `arm_builder` (`elbow.rs`, `elbow/seating.rs`) | `[contact.stiffening]` (`on`, `exponent`, `source`, `note`). When on, the provenance entries "cartilage pressure law" and "… of the seated elbow" become *derived*, citing `robinson2016cartilage`. |
| Tests | Unit test `the_stiffening_law_is_its_energys_derivative_meets_small_strain_and_has_an_exact_tangent`: pressure against the energy's derivative, the tangent against finite differences, the slope at zero depth equal to S/h, the 6.05-fold rise from 10 to 30 %, R51a's values, and the scale. The layered-pressure test covers the new law too. `ELBOW_VARIANT` gains `stiffening:B` and `stiffening-scale:MPA`; `large` and `small` clear the stiffening law. |
| `real_elbow.rs` (curl) | Prints the peak cartilage pressure over the curl beside `kahmann2023`'s 10.1 ± 3.3 MPa (information, not asserted), and asserts against the law's own bound. |
| `real_elbow_round9.rs` (T4k) | Prints each contact's peak pressure and overlap share at every step. |
| `biomech_labs` real-elbow lab | The notice uses the law's bound and no longer says "a quarter" (its test checks the new wording). |

**Values of the law** (A 1.43 MPa, B 9; derived, pinned by the unit test):

| x | 0.10 | 0.20 | 0.25 | 0.30 |
|---|---|---|---|---|
| p, MPa | 2.09 | 7.21 | 12.13 | 19.83 |
| −ln law, MPa | 1.36 | 2.87 | 3.70 | 4.59 |

## 2. The validity bound (task 2)

- **For the stiffening law it is 0.30**, the strain range of the human short-time curve B is fitted to (`robinson2016cartilage`).
  - Past it, the one analogue measured further (`li2021cartilage`, canine) stiffens less than the exponential (R51a).
  - Under the law, 0.30 is 19.8 MPa (derived).
- **For the linear and large-strain laws it stays 0.25.** That value was chosen on 2026-11-13 for the linear law and is a 3.70 MPa cap under the large-strain law (J21).
  - The bound lives in one place (`CartilageDefinition::deepest_valid_overlap`).
  - Its doc comment and the `real_elbow.rs` helper name their sources.
- **This is not a loosened test.** The 0.25 compared with no measurement. The 0.30 is the range of the measured curve.

## 3. The runs (task 3)

**Method.**
- Two complete runs of the elbow suites on one tree:
  - `real_elbow`, rounds 3, 4, 5, 8, 9, 14, 17, 18 and 19, `real_elbow_seating`, `ligament_solids`, `cartilage_layers`;
  - the seated Kahmann test and the round-17 surveys (ignored, run);
  - the welded-hand curl;
  - `biomech_labs` `joints` and the joints labs' unit tests.
- The first run was on the base (toggle off), the second with the toggle on and the model files rebuilt.
- The rigs (T4h, T6h, T4k, Markolf, Roth, Solitro, Biewener, T5m) are read by J17's `tools/research/jr17/rigs.py contact`, which drives the tests' own binaries.
- Outputs were kept in `/tmp`; the numbers are quoted here.

### 3.1 The curl (`real_elbow.rs::the_real_elbow_curls_…`)

| | Large-strain (base) | Stiffening, B 9 | B 6 | B 12 |
|---|---|---|---|---|
| Deepest overlap | **25.9 %** (bound 25 %: FAIL) | **17.9 %** (bound 30 %) | 20.3 % | 16.1 % |
| Peak cartilage pressure | 3.86 MPa | 5.75 MPa | 5.09 MPa | 6.33 MPa |
| Peak joint force (ulna / radius) | 434 N (411 / 41) | 435 N (423 / 20) | 435 N (419 / 27) | 436 N (427 / 14) |
| Holding at the end | 168 N | 168 N | 168 N | 168 N |
| Stored in the cartilage | 18.2 mJ | 13.5 mJ | – | – |
| Real-elbow time steps | 1,959 | 1,959 | 1,915 | 1,957 |
| Welded hand: overlap, pressure | 19.3 %, 2.76 MPa | 14.1 %, 3.63 MPa | – | – |

- The deepest point stays at the medial edge of the coronoid half (J21's map: row 0, column 29–30).
- The stiffening law takes about half the radius's share at the peak (41 → 20 N) onto the ulna (judged: the radial head's small dish contact stiffens first).
- `kahmann2023`'s film read 10.1 ± 3.3 MPa at 1000 N (measured; extrapolated film). The curl's 5.75 MPa at 435 N is of that order.
- The energy account closes in every run.

### 3.2 Kahmann's rig (T4k) and the refit of A

**The share at 1000 N, the default forearm** (measured: 57.2 ± 18.2 %, band 39.0–75.4; 8 elbows of 4 donors, 1 F / 3 M, 78 y):

| Law | 60° pronation (judged reading) | Neutral (printed) | Radiocapitellar at 1000 N, 60° | Ulnotrochlear |
|---|---|---|---|---|
| Large-strain | **67.0 %** pass | 26.9 % | 12.35 MPa at 58.0 % overlap | 4.72 MPa at 39.9 % |
| Stiffening B 6 | 87.7 % FAIL | 19.9 % | 27.9 MPa at 42.1 % | 3.62 MPa at 29.3 % |
| Stiffening B 9 | **93.2 %** FAIL | 15.3 % | 39.4 MPa at 35.8 % | 3.65 MPa at 25.0 % |
| Stiffening B 12 | 95.8 % FAIL | 11.3 % | 52.5 MPa at 31.4 % | 3.66 MPa at 22.0 % |

The overlap shares are each contact's deepest overlap over the pair's mean combined thickness. The seated elbow's layers vary by region, so they are indicators.

**The force–approach curve over 400–1000 N** (60° pronation; slope by least squares, as `kahmann2023` linearised force over displacement above 400 N):

| Law, A | Slope, N/mm | Change | Approach at 400 / 1000 N, mm | Share at 1000 N |
|---|---|---|---|---|
| Large-strain | 1,638 | – | 0.764 / 1.130 | 67.0 % |
| B 9, A 1.43 MPa (= S/B) | 3,448 | **+110 %** | 0.486 / 0.660 | 93.2 % |
| B 9, A 0.70 | 3,230 | +97 % | – | 94.1 % |
| B 9, A 0.50 | 3,147 | +92 % | – | 94.8 % |
| B 9, A 0.30 | 3,054 | +86 % | – | 95.9 % |
| B 9, A 0.20 | 3,005 | +83 % | – | 96.7 % |
| B 6, A 2.14 (= S/B) | 2,683 | +64 % | – | 87.7 % |

- **The refit of A fails.**
  - The curve moves far past the 12 % trigger (R51a: `kahmann2023`'s own FE-to-test force error).
  - No A brings it back. Even at 0.2 MPa, whose small-strain stiffness of 1.8 MPa is a seventh of `kahmann2023`'s 12.86 MPa, the slope is +83 %.
  - **The reason (derived).** The rig's stiffness comes from the radiocapitellar contact at 30–60 % overlap. There the exponential's tangent, A B e^{Bx}, is set by e^{Bx}. Lowering A seven-fold only moves the overlap by ln 7 / 9 = 0.22 of the thickness.
  - The neutral rotation moves +93 %.
- **Not re-pinned and not refitted.** A stays derived (S/B) in the spec.
- `kahmann2023`'s measured joint stiffness (its Table 1, not transcribed) would be the right target for any calibration; it is a data request (section 7).

**Seated rig at 0° of bend** (`real_elbow_seating::contact_area_and_radial_share_against_smithson_and_kahmann`; printed, not judged):

| | Share at 1000 N (50–60) | Radiocapitellar area at 100 N (76 ± 27 mm²) | Peak radiocapitellar / ulnotrochlear at 1000 N |
|---|---|---|---|
| Large-strain | 54.6 % pass | 28 mm² FAIL | 19.55 / 5.15 MPa |
| Stiffening | 69.5 % FAIL | 17 mm² FAIL | 72.10 / 9.38 MPa |

### 3.3 The rigs (`rigs.py contact`; residuals in SD)

| Reading (band) | Large-strain | Stiffening B 9 |
|---|---|---|
| T4h mean (44.8–70.8 %) | 70.5 pass | 70.3 pass |
| T6h (44–110 mm² each) | 9 of 12 | 9 of 12 (the three at 0° and 30° supination/pronation lower: 20.9, 25.8, 34.6 mm²) |
| T4k (39.0–75.4 %) | 67.0 | **93.2** |
| Markolf varus / neutral / free (7–27 / 73–77 / 88–93) | 15.3 / 76.0 / 77.5 FAIL | **0.6** / 76.3 / 77.6 FAIL |
| Roth intact / released secant (1.25–1.42 / 0.38–0.66) | 1.13 FAIL / 0.68 FAIL | 1.90 FAIL / 0.98 FAIL |
| Roth intact / released slope (2.23 ± 0.74 / 1.08 ± 0.52) | 1.50 / 0.88 | 2.82 / 1.36 |
| Solitro intact, AOL slope; neutral zone; secant ≤ 0.41 | 1.50, 1.00; 1.57; 0.44 | 1.77, 1.45; 1.52; 0.48 |
| Biewener (± 0.15) | 1.49 / 0.70 / 1.60 | 1.49 / 0.70 / 1.60 |
| T5m 0 N / 10 N (`kim2011` 0.61–1.73) | 1.00 / 0.57 | 0.92 / 0.41 |
| Weighted misfit | **39.0** | **76.1** |

**Readings (judged).**
- **Regressions.** T4k and Markolf's varus share fail newly. Roth's intact secant crosses its band, too stiff instead of too soft, and T5m at 10 N falls further below `kim2011`.
- **Improvements.** Roth's slopes and Solitro's AOL slope move towards their means.
- **The base is no longer J17's.** J17 recorded the base at misfit 44.2, with Roth's intact secant passing at 1.37. Rounds since then (LG1's anterior bundle, among others) have moved it to 39.0, with Roth's intact secant now failing at 1.13. These are the base's, not this round's.

### 3.4 Laxity, the LG1 tests and the DRUJ and stop

| Test | Large-strain | Stiffening |
|---|---|---|
| `valgus_and_varus_laxity_compared_with_cadaver_measurements` (Liu 2022, 2 SD) | pass: 3.52 / 3.09 / 2.69 / 1.99° | pass: 3.48 / 3.06 / 2.66 / 1.96° |
| The same, anterior bundle cut at 30° (measured gain 1.6°, Callaway via Labott) | +29.55° | +15.90° (closer, still far) |
| `ligament_strains_follow_the_published_pattern_and_stay_below_failure` | FAIL: 1.502 of the failure strain | FAIL: 1.497 |
| `valgus_stiffness_of_the_joint_lies_within_the_measured_spread` (`roth2021`) | FAIL: 1.59 N·m/° | FAIL earlier, at its model-own pin (1.913° at 1 N·m against 1.92), which hides the measured check |
| `the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` | FAIL (the notice's old wording, then the pooled failure strain) | FAIL at its model-own pin (least force 149.4 against 150.0 N) |
| DRUJ glide (J17; `matsuki2010` 3.9 ± 1.5 mm) | 2.52 mm, pass | 2.51 mm, pass |
| The olecranon's stop first carries force | −3.6° | −3.6° |
| Stop under an extending moment, 0.5 / 1 / 2 N·m | −12.64 / −16.00 / −19.89° | −11.54 / −14.08 / −17.87° |

**The labs.**
- On the staged law, four more `biomech_labs` tests fail, all on model-own pins:
  - the real-elbow lab's worked example;
  - the joint-balance lab's worked example (3.09° at 60°);
  - the opening under a moment (3.48 against 3.52° at 30°);
  - the thirteen levers' largest (1.80 against 1.83 mm).
- They would be re-pinned with the law; they are not, since it is not adopted.
- `cartilage_contact` and `newton_balance` keep their own laws and bounds. The first is a worked example of the linear law's closed form; the second is a Newton demonstration on a linear layer. Neither describes the elbow, so neither adopts the stiffening law (judged).

## 4. Decision (task 4)

**Not adopted. The toggle stays off.**
- **The rule.** The lead's rule is to adopt only if no measured test regresses. T4k's share and Markolf's varus share do regress.
- **Is the base's T4k pass a fault pass?** That cannot be settled here (judged).
  - It rests on the radiocapitellar cartilage pressed through 58 % of its thickness, more than twice the large-strain law's own bound.
  - The stiffening law's failing reading is also past its bound (36 %).
  - Neither reading is inside its law's range, so the rig does not decide between the laws. It shows the seated radial head carrying the load on too small an area: 17–32 mm² at 100 N, against 76 ± 27 mm² measured.
- **What stays the same.**
  - No model-own value was re-pinned.
  - The large-strain law and its 0.25 bound stay the default.
  - The curl fails on that bound as before (25.9 %).

## 5. `elbow-spec.toml`'s Kahmann wording (task 5)

- **`[contact.material]` note.** "A joint-level fit of the response over seconds" is replaced by the protocol:
  - 0.6 mm/min;
  - 30 preconditioning cycles;
  - 100 N steps to 1000 N, each held 60 s;
  - three repetitions;
  - the stiffness linearised above 400 N;
  - peaks steady to 0.04 MPa over a hold.
- **The film.** The note adds that the film was conditioned to 110 % of 1.27 MPa, so the 10.1 ± 3.3 MPa peaks are extrapolated (an order of magnitude, not a tight target).
- **The JSONs.** `elbow.json` and `elbow-seated.json` were regenerated with `arm_builder`. `--check` and `--volume --check` pass (section 8).
- **`[contact.stiffening]`'s note** records the law, its sources and this round's outcome.

## 6. For the lead

**Fix the seated radial head's contact before deciding on the law?**
- **The evidence.**
  - In Kahmann's rig the seated radial head bears on less than half the measured area. Its cartilage is then pressed past every law's bound: 58 % under the default law, at 12.4 MPa.
  - The stiffening law makes it carry 93 % of the load at 39 MPa, which is inside `kerin1998`'s bovine surface-damage range of 14–59 MPa.
- **The trade-off.**
  - **Adopt now.** The curl would pass inside a measured bound. But T4k and Markolf's varus share would fail, on a contact that is out of range under either law.
  - **Wait.** The curl keeps failing on a chosen bound until the dish is fixed and the rigs are re-run on both laws.
- **The recommendation (judged): wait.** Next, a joints round on the seated dish's congruence (its area against `smithson2021`'s 76 ± 27 mm² and `kahmann2023`'s), and then re-run this round's comparison, which needs only the toggle.

## 7. Data requests (listed in `data-requests.md` 1.J22, never sent)

- **`kahmann2023` Table 1 and the supplement.** Each specimen's measured axial stiffness (N/mm above 400 N), film area and peak per joint at each step, and each donor's sex. That stiffness is the like-for-like target for calibrating A, in place of the default law's curve.
- **Radiocapitellar contact area against load in cadaver elbows** (film or casts, with donors' sex). A second target for the seated dish's congruence beside `smithson2021`.

## 8. Checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, after merging E3; toggle off): **1,552 passed, 50 failed, 141 ignored.**
- **Against E3.** E3 had 1,551 / 50 / 141. The one more pass is this round's unit test of the stiffening law, and the 50 failures are E3's.
- **The ones in code this round touched fail as on the base, for the same reasons:**
  - the curl (25.9 % against the large-strain law's 0.25);
  - `ligament_strains_…` (1.50 of the failure strain);
  - `valgus_stiffness_…` (`roth2021`, 1.59 N·m/°);
  - `the_real_elbow_agrees_…` (the posterior bundle past the pooled failure strain).
- **One change in the last of these.** It now fails at that measured check: its notice assertion, which the lab's new wording broke at first, was updated (model-own text).
- **The rest.** `the_relaxed_elbow_rests_…` and `flexion_axis_against_the_humeral_shaft_bottlang` fail as on the base.

**Tools.**
- `cargo clippy --profile measure -p biomech -p biomech_arm -p biomech_labs -p arm_builder --all-targets -- -D warnings`: clean.
- `rustfmt` was run on the changed files. The base's unformatted `elbow/seating.rs` was left as it was.
- `arm_builder --check` and `arm_builder --volume --check` pass. With the toggle off the model files differ from `main` only in the `[contact.material]` wording, which `elbow.json` and `elbow-seated.json` carry.
- `python3 tools/book/sources.py check`: 2,624 sources ok. The new spec parameter `contact.stiffening.exponent` is registered in `models/arm/register/elbow.toml` (analogue; candidates `robinson2016cartilage`, `park2004cartilage`, `li2021cartilage`).
- `./book/build.sh`: built, with its usual warnings (the mdbook-katex version note, the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched; no tissue run (the tissue model does not use the joint contact).

## Sources

No new sources. Used as registered:
- **R51a's:** `robinson2016cartilage` (cadavers 1 M / 2 F, patients 4 M / 6 F; sex per plug not given), `park2004cartilage`, `li2021cartilage` (12 dogs, sex not reported), `liu2010gait` (6 M / 2 F), `bingham2008`, `wan2008ankle`, `kerin1998`.
- **The elbow's:** `kahmann2023` (8 elbows of 4 donors, 1 F / 3 M, 78 y), `smithson2021`, `markolf1998`, `roth2021`, `solitro2021`, `biewener2019`, `kim2011`, `matsuki2010`, `bei2004`, `schenck1994`.
