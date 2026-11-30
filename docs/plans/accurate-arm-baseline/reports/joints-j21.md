# Joint round J21: the real elbow's curl past its contact law's overlap limit

Written on 2026-11-30 by joint round J21, on branch `worktree-agent-af28e627536b70cf5`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `149b8716` (Q2 merged), and `f68bb4c4` (R50a, documents only) was merged before the checks.

**Build and timing.** Own `target/` in release; `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. Power was 45 W, with other lanes running, so no wall times are compared.

**Helper.** One research helper read the literature and wrote no files. Its readings are marked "(helper)". The `li2021cartilage` and `liu2010gait` numbers were re-checked here against Europe PMC.

**Labels.**
- **Measured**: a published measurement.
- **Model**: a published model's result.
- **Derived**: arithmetic here.
- **Judged**: a reading of the evidence.
- Unlabelled numbers are this model's own output, from the curl test's prints.

## Summary

1. **The cause (task 1).** The deepest overlap is at the **medial edge of the coronoid half of the trochlear notch** (row 0 of 16, 41° about the axis, 0.49 mm = 26.2 % of 1.87 mm).
   - **The grasp sets it.** The finger flexors in the grasp press the ulna onto the medial wall of the trochlear groove.
     - With the weight welded to the hand, the overlap is 19.6 % at 379 N on the ulna.
     - In the grasp it is 26.2 % at 411 N.
     - The force's tilt out of the bending plane goes from 3.1° to 4.8°.
   - **Stage 4b's share is the biceps.** Its measured insertion has less leverage early in the lift.
     - Taking stage 4b's muscles back one group at a time: biceps 434 → 411 N, 26.2 → 24.9 %; extensors 26.2 → 25.9 %; pronator teres → 25.9 %; triceps → 26.1 %.
     - All four groups together reproduce stage 4a's 412 N and 24.1 %.
   - **Where the force points barely changed.** Its direction moved 22.7° → 22.4° about the axis.
2. **The joint force (task 2) is plausible.** It is 22.1 times the weight.
   - No living elbow's force has been measured. OrthoLoad lists no elbow implant (helper; `meijering2023`).
   - Models give 20 times (`king2019` via `meijering2023`, 2.3 kg, cyclic) and 15 times (`varadarajan2019`/`kincaid2013`, quasi-static, peak near 10°).
3. **Neither the limit nor the stiffness is a tissue measurement (task 3).**
   - **The limit.** `DEEPEST` was chosen on 2026-11-13 for the linear law. Since joint round 6 the law is `bei2004`'s large-strain one, under which the overlap share is set by the peak pressure alone: d/h = 1 − exp(−p/S). So 25 % **is a peak-pressure cap of 3.70 MPa** (derived). The curl reaches 3.91 MPa.
   - **The stiffness.** It is `kahmann2023`'s joint-level fit. Its own film measured **10.1 ± 3.3 MPa** at 1000 N, which is past the cap.
   - **`schenck1994`** (0.8 MPa) is drained, so it does not compare like for like (R40a).
   - **Measured cartilage stiffens far more than the law.** In `li2021cartilage` the tangent modulus rises about ten-fold from 10 to 30 % strain at 5 %/s; the law's rises 1.29-fold (derived).
   - **Living strain reaches the same size.** Knee cartilage is pressed 7–23 % within a gait stance (`liu2010gait`).
4. **No research-supported fix was found (task 4).** Nothing in the model was changed.
   - **Thickness.** The measured layers at the deep point are thinner than the mean (1.65 mm, derived from `miyamura2019`), which gives 27.2 %. Even a generous young adult's 2.2 mm gives 25.0 %. Young living elbows are not measurably thicker (helper: `giannicola2016b`, `misir2021`).
   - **Seat.** The seated elbow (measured incongruity and layer map) overlapped 57–68 % in its curl in joint rounds 3–5. Its curl was not finished here: stopped after 27 minutes.
   - **Law.** A strain-stiffening law is the likely right direction. Its only measured short-time curve is canine and unconfined, and the elbow's stiffness is fitted at joint level, so it was not adopted. That decision goes to the owner (section 5).
   - **The test still fails honestly** on its unchanged limit. No limit or measured test was loosened.

## 1. Where and why the cartilage overlaps (task 1)

The curl test now prints a map of the humero-ulnar overlap over the notch's 16 × 40 patch, at the deepest pose and at the peak force (`humeroulnar_contact_map` in `real_elbow.rs`).
- Row 0 is the medial edge; columns run from the olecranon end (−95.9°) to the coronoid end (+83.9°).
- The force's angle is that of the force on the ulna, about the trochlear axis, in the ulna's frame.

**At the deepest pose** (45.4° of bend):
- **Depth.** 0.490 mm at row 0, column 30 (41° about the axis, the coronoid half).
- **Gradient.** Rows 0–3 carry 10–26 %, rows 4–9 under 10 %, and rows 10–14 (lateral) 10–19 %.
- **The ulna is tipped.** The gradient across the rows is about 0.05 mm per 1.2 mm row, so the ulna is tipped about 2.4° (derived). The curl reports the largest tip or twist as 2.4°.
- **The force on the ulna** points 22° about the axis, 28° towards the coronoid from the notch's middle. It lies 4.8° out of the plane square to the axis, a lateral push on the ulna, which a medial-wall contact supplies.

**Variant runs** (`target/` scratch; `KENOMA_ARM_JSON`, `KENOMA_HAND`, `ELBOW_DEFINITION=<path>`):

| Run | Peak force, N (ulna / radius) | Deepest overlap | Force out of plane |
|---|---|---|---|
| Committed model (grasp) | 434 (411 / 41) | **26.2 %** | 4.8° |
| Stage 4b's four groups all taken back | 412 (389 / 38) | 24.1 % | 4.5° |
| Biceps taken back (both heads) | 411 (388 / 38) | 24.9 % | 4.6° |
| Extensors taken back (anconeus, ECRL, ECRB, ECU, ED, EDM) | 437 (414 / 42) | 25.9 % | 4.8° |
| Pronator teres taken back | 434 (410 / 41) | 25.9 % | 4.7° |
| Triceps long and lateral taken back | 432 (408 / 41) | 26.1 % | 4.8° |
| Weight welded to the hand (`KENOMA_HAND=welded`) | 407 (379 / 37) | **19.6 %** | 3.1° |
| Foundation thickness 1.65 mm (measured local, derived) | 434 (414 / 34) | 27.2 % | 4.0° |
| Foundation thickness 2.20 mm (young upper case, judged) | 434 (406 / 50) | 25.0 % | 5.9° |

**Reading (judged).**
- **The grasp.** The grasp's finger flexors cross the elbow on its medial side; `flexor_digitorum_superficialis`'s humeral head arises on the medial epicondyle. Their pull tilts the joint force towards the medial wall and concentrates it there. This is what took the overlap from the welded hand's 16.6 % to 21–24 % in grasp rounds 2–3 and hand rounds H2p–H2s (the curl's comment history). It is anatomy the flexor-pronator mass really has, as a dynamic stabiliser against valgus, and not a fault found here.
- **Stage 4b.** It added the last two points, mostly through the biceps's measured insertion (`hilgersom2021`), whose smaller lever early in the lift asks for more muscle force. E1 and Q2 recorded that lever (18.3 against 23.5 mm at 20°, palm up).
  - The biceps's peak angle against Murray (105° against 80–93°) is the muscle lane's open item, not this joint's.
  - ECRB's line (R50a) explains only a third of a point.
- **The chapter's earlier attribution was wrong.** It named the extensors and triceps; it now names the biceps.

## 2. The joint force against published values (task 2)

| Source | What | Value | Label |
|---|---|---|---|
| OrthoLoad (helper, checked directly) | instrumented implants | hip, knee, shoulder, spine; **no elbow** | – |
| `meijering2023` (full; scoping review) | in vivo elbow force | none; every study is a model or inverse dynamics | – |
| `king2019` via `meijering2023` | flexion–extension holding 2.3 kg; 1 man (helper) | 450 N, **19.9 ×** | model |
| `varadarajan2019` (full), from `kincaid2013` | quasi-static, 100 N in the hand, peak near 10° | 1511 N, **15.1 ×** | model |
| `chadwick2000` (abstract) | pick and place; 10 subjects, sex not in abstract | humero-ulnar ≤ 1600 N | model |
| This model | 2 kg curl, 1 s, peak at 37° | 434 N, **22.1 ×** | – |

- **Judged: plausible.** It is within 11 % of the only dynamic comparison. It sits 1.5 times above the quasi-static equation (296 N for 2 kg at 10°, derived from `kincaid2013`), which leaves out the lift's acceleration.
- **Subjects.** `king2019`: 1 man, age not reported. The others are models whose subjects' sex is not reported.

## 3. Where the limit and the stiffness come from (task 3)

**The limit.**
- `const DEEPEST: f64 = 0.25` in `crates/biomech_arm/tests/real_elbow.rs` (also in `biomech_labs`' real-elbow lab) dates from the real elbow's first commit (`e816e746`, 2026-11-13). Its stated reasons were "the linear pressure law and the neglect of the layers' spreading".
- **Chosen**, with no source. The first reason lapsed in joint round 6, when the atlas elbow took `bei2004`'s p = −S ln(1 − d/h). That law was adopted precisely because cartilage cannot be pressed through its thickness. The second reason stands: each spring acts alone.
- **Derived.** Under that law the share at any point is 1 − exp(−p/S). With S = 12.86 MPa:
  - the 25 % limit is a peak pressure of **3.70 MPa**;
  - the curl's 26.2 % is 3.91 MPa (the printed peak pressure).

**Stiffness: `kahmann2023`.**
- **Where it comes from.** A joint-level fit of E = 6 MPa at ν = 0.4 (fixed) to 8 cadaver elbows (4 donors, 1 F, 3 M, 62–89 y), loaded axially to 1000 N.
- **Its own measured peaks reach past the cap.**
  - At 1000 N the film read **10.1 ± 3.3 MPa** (measured; 6 of 7 peaks on the radius), with a 395 ± 69 mm² area (helper).
  - Scaled in proportion, about 4 MPa at 411 N (derived).
  - `merz1997` (abstract, helper): film above 2 MPa at the front and back of the notch.
  - So a measured elbow under the curl's load would pass the cap.
- **A finding to check (helper, Kahmann's thesis).** The rig loaded at 0.6 mm/min, each 100 N step held 60 s.
  - The spec and register call the fit "the response over seconds". A minute is still short of a 1 mm layer's 18–24 minute drainage (R40a, derived), but it is not seconds.
  - The registry's note was not changed; Kahmann's thesis is a lead to register when read here.

**`schenck1994`.** 0.8 MPa and ν 0.07 are equilibrium values (second-hand, R40a). They are not like for like with a 1 s curl. No change.

**The short-time regime (R40a).**
- R40a placed the model's 6 MPa in the short-time regime: 4.4–27 MPa at 20 ms, `shepherd1997`.
- New here, the measured shape at large strain:
  - **`li2021cartilage`** (full; 12 beagles, 3 y, sex not reported; unconfined, 5 %/s): medial condyle tangent modulus 1.28, 4.61, 12.79, 23.82 MPa at 10, 20, 30, 40 % (Table 1). That is about ten-fold from 10 to 30 %; the law's 1/(1 − x) is 1.29-fold (derived).
  - **`liu2010gait`** (abstract; full text by helper: 6 M, 2 F, 32–49 y): living tibiofemoral cartilage pressed to 7–23 % of its thickness within a stance phase (under 1 s).
  - Helper leads, not registered: `bingham2008`, 24–30 % in a lunge; `li2008` ankle, 24–38 % in 20 s.
- **Judged.** Living cartilage works at about a quarter of its thickness within a second. A law that stiffens as measured would be valid deeper, and would hold the curl shallower. No source bounds the −ln law's validity by overlap (helper: `volokh2007` bounds the *linear* law at 30 % for equilibrium confined compression; `abraham2013` finds linear springs over-predict peak pressure about 40 % against neo-Hookean FE in a hip).

## 4. Fixes weighed (task 4)

| Candidate | Evidence | Result | Adopted? |
|---|---|---|---|
| Measured thickness map | `miyamura2019` (20 embalmed elbows, 6 M / 6 F donors, 86 y): coronoid part thin medially (base 0.65 mm, the seated map's construction), trochlea 0.91–1.12 mm, so about 1.65 mm combined at the deep point (derived) | 27.2 % (worse) | no: it does not remove a fault |
| Younger, thicker cartilage | `giannicola2016b` (78 elbows, 19 F / 20 M, 21–32 y, MRI): trochlea 1.00 mm (0.62–1.83); `misir2021` (180, 90 F / 90 M, 18–79 y): 0.51–0.72 mm, no fall with age (helper) | 2.2 mm gives 25.0 % (still past) | no: no measured basis for thicker |
| The seat: measured incongruity (seated elbow) | `eckstein1993` casts | the seated curl overlapped 56.6–67.9 % in rounds 3–5 (the curl was stopped unfinished after 27 min here) | no: deeper, not shallower |
| A law valid to larger strain | `li2021cartilage` (canine, unconfined), `liu2010gait` | not built | no: owner's decision (section 5) |
| The limit | – | – | not moved (brief) |

**Not a fault, so not touched (judged).**
- The grasp's medial flexors, which are anatomy.
- The biceps's measured insertion, owned by the muscle lane; its Murray peak angle is that lane's item.
- ECRB's line, R50a's.

**The failure stands as an honest failure:** `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up`, overlap 0.262 against `DEEPEST` 0.25. Its assertion is now split from the slide and turn checks, so its message names the overlap.

## 5. For the owner

**A short-time contact law fitted to measured stiffening?**
- **The problem.** The elbow's law is held to a peak pressure of 3.70 MPa. Measured elbows exceed that under loads the curl reaches (`kahmann2023` 10.1 MPa at 1000 N). Measured cartilage, pressed quickly, stiffens about ten-fold between 10 and 30 % (`li2021cartilage`).
- **A candidate.** A Fung-type foundation, p = A (e^{B x} − 1) with x = d/h:
  - B from a measured short-time curve;
  - A refitted so that `kahmann2023`'s joint stiffness and the rigs (Roth, Markolf, Solitro, Smithson, Kahmann) still hold;
  - its validity limit set by the measured curve's range (40 %).
- **What it needs.**
  - Human, confined or in situ short-time data at 20–40 % strain. Elbow data would be best; the knee or ankle would do. This is data-requests section 1.J21.
  - A full re-run of the elbow's rigs and laxity tests.
- **The question.** Proceed with that round, or keep the −ln law and its judged 25 % limit, with the curl failing?

**Kahmann's loading time.** If the fit was to steps held 60 s, should the register's "seconds" wording change, and should Kahmann's thesis be registered?

## 6. Checks

**Tests run on this branch** (release; the model unchanged, so these are the base's results):
- `real_elbow.rs`, every test: 5 passed, 2 failed, 2 ignored.
  - Failing: the curl (overlap, above); `ligament_strains_follow_the_published_pattern_and_stay_below_failure` (LG1's measured failure strain, as on the base).
  - The laxity test passes.
- **LG1's tests:**
  - `ligament_strains_follow_the_published_pattern_and_stay_below_failure` fails (measured failure strain);
  - `biomech_labs`' `valgus_stiffness_of_the_joint_lies_within_the_measured_spread` fails (`roth2021`);
  - `the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured` fails (pooled failure strain).

  All three fail as on the base (LG1, Q2).
- **The Kahmann tests:**
  - `real_elbow_round9::t4k_radial_share_in_kahmanns_potted_rig` passes.
  - `real_elbow_seating::contact_area_and_radial_share_against_smithson_and_kahmann` (ignored, run) passes.
  - `cartilage_layers::axial_load_against_kahmann_and_asik` (ignored, solid layers, an option) **did not finish**. It printed its 250 N step (radial share 22.0 %, as logged before) and was stopped by a 40-minute timeout during the next step. Its outputs stay those logged in `ligament-solid-report.md`.

## 7. Workspace and tools

- **Workspace** (`cargo test --release --workspace --no-fail-fast`, after merging `f68bb4c4`): **1,537 passed, 48 failed, 141 ignored**. This is the same count as Q2's run, and no test changed state.
  - The 48 are Q2's list: 44 compare with a measurement or a source; two are tissue_belly's consistency checks; one is the curl on `DEEPEST`; one is the desktop window check.
  - `the_cmc_yields_under_valerio2024s_laxity_loads_as_measured` (hand, measured) is among them.
- `cargo clippy --release -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean. `rustfmt` was applied to `real_elbow.rs`.
- `cargo run -p arm_builder -- --check`: passes; no model file changed.
- `python3 tools/book/sources.py check`: 2,609 sources ok (3 new here; R50a's merged).
- `./book/build.sh`: built. Warnings: the mdbook-katex version note, the `<run>` tag in the sources page, and the search index's size.
- `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched; the long tissue curl not run.

## Sources

| Id | Citation | Read | Used for |
|---|---|---|---|
| `li2021cartilage` (new) | Li H et al. 2021, Sci Rep 11:6128, doi:10.1038/s41598-021-85716-2 | full (CC BY) | the measured short-time stiffening |
| `liu2010gait` (new) | Liu F et al. 2010, J Biomech 43:658, doi:10.1016/j.jbiomech.2009.10.028 | abstract (full by helper) | living cartilage strain within a second |
| `kincaid2013` (new) | Kincaid BL, An KN 2013, J Biomech 46:2331, doi:10.1016/j.jbiomech.2013.07.027 | abstract (helper) | the quasi-static joint force model |
| Registered before | `kahmann2023`, `miyamura2019`, `bei2004`, `schenck1994`, `shepherd1997`, `meijering2023`, `king2019`, `varadarajan2019`, `chadwick2000`, `hilgersom2021`, `giannicola2016b`, `misir2021`, `eckstein1993`, `murray2002` | as registered | – |
| Leads (helper, not registered) | Kahmann SL, doctoral thesis (Cologne), the rig's loading rate; Merz B et al. 1997, J Biomech 30:713 (film > 2 MPa front and back of the notch); Eckstein F et al. 1999, Anat Embryol 199:85 (FE, 2.5–3 MPa); Bingham JT et al. 2008, Rheumatology (knee 24–30 %); Li G et al. 2008, J Biomech (ankle 24–38 %); Herberhold C et al. 1999, J Biomech (patella, 7 % of the final deformation in the first minute); Kurz B et al. 2001, J Orthop Res (injury above 0.1/s at 50 %); Volokh KY et al. 2007, Mol Cell Biomech 4:67; Abraham CL et al. 2013, J Biomech (PMC3623562) | helper | – |
