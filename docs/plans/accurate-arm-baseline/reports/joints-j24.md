# Joint round J24: the radius through forearm rotation

Written on 2026-11-30 by joint round J24, on branch `worktree-agent-aa21f706f7b087ee3`. The branch was fast-forwarded to `feature/accurate-arm-baseline` at `28968db4` (J23 merged).

**Build and timing.** Own `target/`, `measure` profile only; `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. Power was 45 W, with other lanes running (GPU2, tissue round 22, ST5, E4), so no wall times are compared.

**Helper.** One research helper read the literature and wrote no files. Its readings are marked "(helper)". `oki2019`'s abstract was re-read here (Europe PMC), and every new source was checked against Crossref.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here.
- **Judged**: a reading that no number states.
- Unlabelled numbers are the model's own output, from the tests named. "Base" is `28968db4`; "J24" is this round's default.

**Words.**
- **Sagittal offset** (Geyer's measure): the distance of the capitellum's centre from a line along the proximal radius, front to back, positive when the radius lies behind (dorsal of) the centre.
- **Forearm axis**: the line the radius turns about on the ulna. Its **proximal point** is where it passes the radial head.
- **Orbit**: the circle the radial head's centre runs round when that centre is off the axis.
- **Pre-load**: contact force present with no load applied.
- **Fault pass**: a measured check that passes only because of a modelling fault (owner, 2026-11-29). It does not count.

## Summary

1. **Who set the seat rule, and why (task 1).** The owner did.
   - **The proposal.** R15 recommended fitting the dish with the forearm in neutral rotation, as a judgement. Its evidence was `geyer2025`: the joint is most congruent in pronation, and the head lies 2.4 mm behind the capitellum's centre in supination and 0.7 mm in pronation. Neutral was chosen between the two.
   - **The decision.** The owner approved it on 2026-11-17 (R15 open question 2), and joint round 3 built it (`[seated.dish] fit_rotation_deg = 0`).
   - **Later rounds.** Joint round 3 asked whether to keep it (its "for the owner" item 1). Later rounds kept it. Joint rounds 10–11 "kept the seat at neutral", but that decision concerns the radius's slide along the axis, not the dish.
   - **So it is not changed here.** Section 1 gives the evidence and the owner question.
2. **What causes the volar neck and the short travel (task 2).** It is three parts, measured in Geyer's own terms (section 2).
   - **(a) Where the axis passes the capitellum.** The capitellum's centre lies 1.5–1.9 mm behind the forearm axis. Three studies independent of `geyer2025` put the radius 0.4–1.8 mm behind the centre (`schamberger2024`, `vieider2026`, `sandman2016`). That is a 2–3.5 mm disagreement, the largest part, and it holds in every rotation.
   - **(b) The neck line's tilt.** The line T5 reads along is fitted to the neck 14–22 mm below the tip. It lies 7.2° off the axis (published 5.1 ± 2.2°, `velasquezgarcia2026`). `oki2019` finds that the principal axis of the proximal 16 % of the radius coincides with the rotation axis. So the T5 line sweeps a cone that swings 4.5 mm at the capitellum, 2.0 mm of it forward in pronation.
   - **(c) The pre-load in pronation.** The radial head pre-loads its dish rim in pronation (least gap −0.16 mm at 60°). That pushes the forearm back by 1.7 mm and pushes the head backwards on the ulna.
   - **The head's travel was mostly in the reading.** The play's 1.12 mm head-centre offset existed only in the play's reading of the head's travel. The bone turned about an axis through its own fitted head centre. The 1.28 mm "travel" was about 0.5 mm of real motion plus a virtual orbit. Meanwhile the spring's sideways rest really moved the whole radius by minus that orbit's sideways part.
3. **What was fixed (task 3): the axis's proximal point, from measured anatomy.**
   - **The measurement.** `oki2019` (4-D CT, 10 living forearms) puts the rotation axis 0.0 mm radial and 0.4 mm posterior of the radial head's centre. `vanloon2025` (8 cadaver forearms) agrees within 0.51 mm. Both contradict the fitted 1.12 mm.
   - **The change.** The head-centre offset is now 0.4 mm, anterior of the axis in neutral rotation. The builder puts the axis's proximal point that offset from the fitted head centre, so the bone's own head orbits as the play's reading says.
   - **Re-fitted by its rule.** The seat rule then re-fitted the dish unchanged in kind: the radius slides 0.82 mm (was 0.66). The dish's axis is now 18.9° off the forearm axis, because the capitellum's centre lies 3.82 mm off the head's line (was 16.2° and 3.31 mm).
   - **Not tuned.** `geyer2025` and `baeyens2006` were not used to set anything.
4. **Results (task 4).**
   - **Geyer.** It still fails: +0.39 / −1.87 mm against 2.4 / 0.7 (was +0.66 / −2.04). The change of 2.26 mm is now inside 0.8–2.6.
   - **The head's travel is now the bone's own.** It is 0.89 mm (`baeyens2006` 1.96 ± 0.24: fail, as before).
     - `kim2011`'s 0.61–1.73 mm passes at 0 and 10 N (0.89 / 1.39 mm), but the head goes **backwards** in pronation, pushed by the rim pre-load, where Baeyens's went forwards. Judged a fault pass.
   - **Kahmann.** T4k is unchanged in kind: 66.7 %, with the radial head at 67.2 % of its thickness, so it is invalid. At 60° the head still touches unloaded, and the ulna does not carry until after 100 N.
   - **One new test failure.** It is T2 for the rigid-radius option at 90° (bearing 20.3° against ≤ 20°; area pronated 30 against supinated 33 mm²). The default play passes T2.
   - **One solver setting widened.** The olecranon stop's balance stalled at 2.0e-8 J; its tolerance was set to 1e-7 J (named J24). It reads −3.2° (was −3.6°), a pass.
   - **No measured band was loosened. Nothing was re-pinned.**
5. **The stiffening law, compared again (J22's toggle): not adopted.** Two measured checks regress, both within every law's bound:
   - `smithson2021`'s ulnotrochlear area at 0° flexion and 45° pronation: 51.2 → **43.3 mm²** (band 44–110);
   - `eckstein1993`'s contact fraction over the notch's outline at 1,280 N: 52.8–57.1 % → **40.1–44.8 %** (55–80 %).
6. **The tissue model is not reached.** Only `elbow-seated.json` and its report changed. `tissue.json` and the atlas `elbow.json` are byte-identical, so the curl, Liu's laxity and LG1 (all on the atlas elbow) are as in J23.

## 1. The seat rule's history and the owner question (task 1)

| When | Who | What |
|---|---|---|
| 2026-11-17 | R15 (research; `r15-radial-head-dish.md` §6.1, open question 2) | "Seat pose for the dish: **(judgement)** fit it at neutral rotation, not the atlas's supination: in vivo the joint is most congruent in pronation" (`geyer2025`) |
| 2026-11-17 | **Owner** | approved R15's items (joint round 3's brief; `fit_rotation_note`: "owner's approval of 2026-11-17") |
| 2026-11-17 | Joint round 3 | built `[seated.dish] fit_rotation_deg = 0.0`; asked the owner whether to keep it, run the held-forearm tests in neutral, or seat in supination again (its "for the owner" item 1) |
| 2026-11-18 – J23 | Joint rounds 4–J23 | kept it; J23 changed the dish's radius (20.6 mm) "seat rule unchanged" and asked the lead whether to take the seat through rotation |

**What the evidence says (judged from this round's runs).**
- **The fit rotation is not what pre-loads the head.** At rest the radiocapitellar least gap is:

  | Rotation | −45° | 0° | +45° | +60° |
  |---|---|---|---|---|
  | Base | −0.006 | +0.268 | −0.096 | −0.136 mm |
  | J24 | −0.011 | +0.026 | −0.113 | −0.155 mm |

  - The dish stands clear only in the rotation it was fitted in. In every other rotation it touches, because the capitellum's centre lies 3.3–3.8 mm off the line about which the head turns.
  - Any single fit rotation would move the clear rotation, not remove the pre-load.
- **Measured offsets.** The measured offset from the axis is 1.4 ± 1.9 mm medial (`galik2007`, abstract, 13 cadaver arms at 90°; helper), with no front-to-back component. The model's 2.7 mm medial part is within about 1 SD. Its 1.5–1.9 mm front-to-back part (C behind the axis) is where the radius-on-capitellum studies disagree with it (section 2.2).
- **The owner question.**
  - Keep fitting the dish at neutral (the owner's rule of 2026-11-17)?
  - Or fit it so that its gap is least in the mean over the measured arc (a least-squares seat through rotation)? That would trade neutral's clearance for a smaller pre-load in pronation.
  - **Recommendation (judged): keep it until the capitellum's place against the axis is measured** (data request 1.J24). The pre-load follows from that place, and no fit rotation removes it.

## 2. Tracing the volar neck and the short travel (task 2)

### 2.1 Geyer's offset taken apart (`t5_sagittal_radiocapitellar_offset_against_geyer`, extension, the default play)

| | Supination (−77°) | Neutral | Pronation (+76°) | Measured (`geyer2025`, 10 M / 10 F, medians) |
|---|---|---|---|---|
| T5 neck line, base | +0.66 | −0.52 | −2.04 | +2.4 (1.5–3.2) / 0.7 (0.3–1.4) |
| T5 neck line, J24 | +0.39 | −0.87 | −1.87 | |
| (a) the rotation axis at the capitellum, J24 | −2.05 | −1.51 | +0.16 | – |
| (b) neck line less axis (the cone), J24 | +2.44 | +0.64 | −2.03 | about 0 (`oki2019`: the proximal 16 % of the radius lies along the axis) |
| (c) the axis's move from neutral, J24 | −0.54 | 0 | +1.67 | – |

**Reading (judged).**
- **(a) is the largest and holds in every rotation.** The capitellum's centre is 1.5 mm behind the axis at neutral, so a radius line along the axis reads −1.5 mm. The radius-on-capitellum studies independent of Geyer read the radius 0.4–1.8 mm *behind* the centre:

  | Study | Subjects | Method | Reading |
  |---|---|---|---|
  | `schamberger2024` | 27 M / 26 F, MRI in extension and supination | line from the neck's centre through the head's midpoint | 1.77 ± 1.06 mm behind; M 1.88, F 1.67; sexes equal 1.78 (derived) |
  | `vieider2026` | 20 M / 20 F controls, Hackl's method as Geyer | – | 0.7 ± 1.2 mm behind |
  | `sandman2016` | 31 F / 20 M, radiographs, head centre against capitellum centre | – | −2 ± 7 % of the diameter in extension, about 0.4 mm behind (derived on a 22 mm capitellum) |

  - Pooled with the sexes equal where given, about 1.0 mm behind (derived; Sandman's and Vieider's are not by sex).
  - So the model's axis passes about 2.5 mm (1.9–3.3) too far in front of the capitellum's centre.
  - That place is the atlas's radius on its ulna, carried by the ulna's seat on the trochlea. The forearm and flexion axes pass 1.6 mm apart.
- **(b) The T5 line is not the line the studies draw.**
  - The neck fit (14–22 mm below the tip, R15's chosen window) is 7.2° off the axis, +1.0 SD of `velasquezgarcia2026`.
  - `oki2019` finds the proximal 16 % of the radius (about 38 mm) along the axis. Schamberger draws from the neck's centre at the supinator's level, and Geyer and Vieider draw "the long axis of the proximal radius" (Hackl's method, not read).
  - A line along the axis would read (a) alone: −2.05 / +0.16 mm, a change of the *wrong sign*. That is because of (c).
  - Whether to read T5 along a longer proximal-radius line is a like-for-like question left open: Hackl 2015's construction is unread (data request).
- **(c) The forearm moves back 1.7 mm in pronation.** It is pushed by the radial head's pre-load on its dish rim (section 1). This is the same pre-load that makes the ulna stand clear in Kahmann's rig at 60°.

### 2.2 The head's travel on the ulna

| | Supination → pronation | Front–back on the ulna (x, + anterior), 0 N | Reading |
|---|---|---|---|
| Base, the play's reading | 1.29 mm (0 N), 0.84 (10 N) | +0.13 → +1.34 | about 2.0 mm of it a virtual orbit of 1.12 mm the bone never made (derived: the orbit's front–back part between −77° and +76° at a pose of −25°) |
| J24, the bone's own head | 0.89 mm (0 N), 1.39 (10 N) | +0.24 → −0.62 | backwards in pronation |
| Measured | 1.96 ± 0.24 mm, posterior in supination to anterior in pronation (`baeyens2006`, abstract, 3 F, active); 1.17 ± 0.56 mm (`kim2011`, abstract, 12 elbows, static); 2.1 mm front–back and 1.6 mm sideways under tendon loads (`galik2007`, abstract, 13 cadavers; cutting the ring adds 24 and 44 %) | – | – |

**Reading (judged).**
- **The measured axis leaves little room for an orbit.** With the axis within 0.4–0.5 mm of the head's centre (`oki2019`, `vanloon2025`), an orbit gives at most about 0.8 mm of travel. Most of the measured 2 mm must therefore be translation of the head on the ulna.
- **The model has no such forward translation.** The ring (`biewener2019`'s secants) lets the head move only under force. At rest the only force on it in pronation is the rim pre-load, and that pushes it backwards.
- **So kim2011's pass is a fault pass.** It passes on the magnitude (0.89 / 1.39 mm) with the motion the wrong way round. It does not count.

### 2.3 Each candidate against measurement

| Candidate | Model | Measured | Verdict |
|---|---|---|---|
| Forearm axis's proximal point | through the fitted head centre (base); 0.4 mm behind it (J24) | 0.0 radial, 0.4 posterior (`oki2019`, n 10, sex not reported); ≤ 0.51 mm (`vanloon2025`, 7 F / 1 M) | **fixed** (J24) |
| Head-centre orbit | 1.12 mm, fitted, in the reading only | ≤ about 0.5 mm (same) | **fixed**: 0.4 mm, real |
| Axis against the capitellum, side to side | C 2.7 mm lateral | 1.4 ± 1.9 mm (`galik2007`, abstract, sex not given) | within about 1 SD |
| Axis against the capitellum, front to back | C 1.5–1.9 mm behind | radius 0.4–1.8 mm behind C (sexes equal where given) | **off by about 2.5 mm**: atlas placement, not fixed (no measurement of the axis itself; data request) |
| `gan2024`'s CT axis | – | it is the *flexion* axis (15 elbows, 8 M / 7 F), not the forearm's | not applicable; the flexion axis is not this round's |
| Ulnar head's glide (`matsuki2010`) | 2.51 mm | 3.9 ± 1.5 mm (5 M) | unchanged, passes |
| Annular ligament (the ring) | `biewener2019` 1.49 / 0.70 / 1.60 mm | 1.5 / 0.7 / 1.6 mm (8 specimens) | a calibration, unchanged; no forward translation under rotation |
| DRUJ | distal point unchanged; the axis's direction moved under 0.1° | `oki2019`: 2.0 mm radial and 1.2 mm volar of the fovea (the fovea, not the head's centroid) | unchanged; a lead for the DRUJ fit (not this round's) |
| T5's measuring line | neck 14–22 mm, 7.2° | 5.1 ± 2.2° (`velasquezgarcia2026`); proximal 16 % along the axis (`oki2019`) | like-for-like question; not changed |

## 3. The change (task 3)

**What was built.**

| Where | What |
|---|---|
| `biomech_arm::radial_play` | `HeadCentre::from_axis` (the centre's offset at a rotation); `slide_directions` (the one owner of the play's frame, used by `RealElbow::assemble` and the builder); `RadialPlay::j24()` (0.4 mm, lateral at −90°, so anterior at neutral) |
| `arm_builder` `elbow/seating.rs` | The seated forearm axis's proximal point is the fitted head centre less the play's head-centre offset at the reference rotation, found with the axis's direction in three passes. The dish's fit turns the capitellum about that line. `forearm_point` is the axis's point; `frames.radial_head` stays the head's centre (ligaments, annular attachment). |
| `elbow-spec.toml` | `[seated.radial_play] centre_offset_mm = 0.4`, `centre_lateral_at_deg = −90` (were 1.12, −25), with the note; `[seated.forearm_axis]` note |
| Register | `elbow.toml` `seated.radial_play.*` (an abstract-level input, `oki2019`) |
| Tests | T5's play list gains `j24` (the default; older plays are sensitivities whose orbit the bone no longer follows). Round 4's definition test checks `j24`. Round 17's olecranon stop's solver tolerance is 1e-7 J (named J24; the band is unchanged). |

**`elbow-seated-report.md`, before → after.**
- **The axis.** It is now 0.40 mm from the fitted head centre (was 0). It is 85.6° to the flexion axis (was 85.5°), and the least distance between the two axes is 1.6 mm (was 1.7).
- **The slide.** The radius slides 0.82 mm (was 0.66).
- **The dish.**
  - Its axis is 18.9° off the forearm axis (was 16.2°), because C lies 3.82 mm off the head's line (was 3.31).
  - The head on its neck is 11.8° (published 4.2–9.8°; was 9.1°).
  - The neck lies 7.2° off the axis (was 7.3°).
- **Judged.** The measured axis puts the head's line further from the capitellum, which shows part (a) of section 2 more plainly.

## 4. Re-runs (task 4)

Each column is the default seated elbow, −ln law, base against J24. "Invalid" means a contact was past its law's bound (J23's check).

| Reading (band) | Base | J24 | Note |
|---|---|---|---|
| Geyer T5, supination / pronation (1.5–3.2 / 0.3–1.4) | +0.66 / −2.04 | +0.39 / −1.87 | FAIL both |
| Geyer T5, change (0.8–2.6) | 2.71 | 2.26 | the change is now inside; the test asks all three |
| T5 head travel (`baeyens2006`, 1.5–2.5) | 1.29 (mostly virtual) | 0.89 (the bone's) | FAIL both |
| T5m `kim2011`, 0 / 10 N (0.61–1.73) | 1.29 / 0.84 | 0.89 / 1.39 | passes; judged a fault pass (backwards) |
| T4k, 60°, 1,000 N (39.0–75.4) | 69.7 %; radial head 66.1 %, ulna 28.8 % | 66.7 %; 67.2 %, 30.5 % | FAIL (validity) both |
| T4k, 60°, 100 N | 100 % (ulna clear) | 100 % (ulna clear) | – |
| Markolf varus (7–27) | 28.6 %, ulna 53.8 % | 20.8 %, ulna 78.1 % | invalid both (a fault pass in J24) |
| Markolf held (73–77) / free (88.2–93) | 68.8 / 75.2 | 67.0 / 75.1 | FAIL both |
| Roth intact, slides free: secant / slope | 1.35 / 1.81, invalid | 1.29 / 1.75, invalid | – |
| Roth released, slides free: secant / slope | 0.47 / 0.79, invalid | 0.51 / 0.84, invalid | – |
| Solitro, capsule and LCL on: intact / AOL / neutral zone / secant | 1.53 / 0.91 / 1.35 / 0.39 | 1.51 / 0.91 / 1.37 / 0.38 | all curves invalid (ulna 39–71 %) |
| T4h mean share (44.8–70.8) | 67.6 % | 64.1 % | pass |
| T6h (44–110 mm²) | 12 of 12 | 12 of 12 | pass |
| T2h (`smithson2021`, pronated > supinated) | FAIL (0°, 30°) | FAIL (0°, 60°, 90°) | FAIL both |
| T2 dish sweep, default play | pass | pass | – |
| T2 dish sweep, rigid-radius option | pass | **FAIL** at 90° (20.3°; 30 < 33 mm²) | new failure, an option |
| Biewener 40 N | 1.49 / 0.70 / 1.60 | same | calibration |
| DRUJ glide (`matsuki2010`) | 2.51 mm | 2.51 mm | pass |
| Olecranon stop first carries | −3.6° | −3.2° | pass (tolerance 1e-7 J) |
| Curl, Liu laxity, LG1 (atlas elbow) | as J23 | byte-identical model | – |

**Rounds 3, 4, 9, 17 and seating, test by test.** Only T2 (rigid option) changes from pass to fail, and the olecranon test passes after its tolerance. Rounds 5, 8, 14, 18 and 19 are unchanged in verdict.

### 4.1 The stiffening law through the toggle (J22's comparison)

Run A is J24 with the toggle off. Run B is `[contact.stiffening] on`, with `elbow.json`, `elbow-seated.json` and `ligaments.json` rebuilt, the same suites run, then everything restored.

| Reading (band) | A (−ln) | B (stiffening) |
|---|---|---|
| **T6h, 0°, 45° pronation (44–110 mm²)** | 51.2, valid | **43.3, valid: regression** |
| **T3o `eckstein1993`, 1,280 N over the outline (55–80 %)** | 52.8–57.1 % pass | **40.1–44.8 % FAIL: regression** |
| T4k 60°, 1,000 N | 66.7 %, invalid | 100 %; radial head 40.0 % > 30 % (54.7 MPa), invalid |
| Markolf varus / held / free | 20.8 (invalid) / 67.0 / 75.1 | 6.2 (invalid) / 68.3 / 75.8 |
| Roth intact, slides free: secant (1.25–1.42) | 1.29, invalid | 1.75, invalid |
| Roth released, slides free: secant (0.38–0.66) | 0.51, invalid | 0.70, valid, FAIL |
| Solitro intact / AOL / neutral zone / secant | 1.51 / 0.91 / 1.37 / 0.38 (invalid) | 1.81 / 1.33 / 1.26 / 0.43 |
| T5m 0 / 10 N | 0.89 / 1.39 | 0.91 / 1.43 |
| Curl (atlas elbow; J23's numbers, the model unchanged) | 25.9 % FAIL | 17.9 % pass |

**Decision: not adopted.** Two measured checks regress within every bound, so the rule keeps the toggle off. Nothing is re-pinned.

## 5. Checks

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, J24's default, toggle off): **1,551 passed, 51 failed, 142 ignored**, the same counts as J23.
- The 51 are J23's list, failing for the same reasons. Among them:
  - T4k (validity);
  - the curl (25.9 % against 0.25);
  - `ligament_strains_…`, `valgus_stiffness_…` and `the_real_elbow_agrees_…` (LG1);
  - `the_relaxed_elbow_rests_…` and `flexion_axis_against_the_humeral_shaft_bottlang`;
  - the hand, wrist and strength tests of other lanes.
- **The only verdict this round changes is in an ignored test.** It is T2's rigid-radius option in `real_elbow_round3` (section 4).
- **The olecranon test.** It stalled at its old solver tolerance and passes at 1e-7 J (named J24).
- **No model-own pin moved**, so nothing was re-pinned.

**The seated suites with ignored tests** (rounds 3, 4, 5, 8, 9, 14, 17, 18, 19 and seating) were run three times: base, A (J24) and B (J24 with the stiffening law). Verdicts and readings are in section 4.

**Tools.**
- **clippy** (`biomech`, `biomech_arm`, `biomech_labs`, `arm_builder`, all targets, `-D warnings`): clean, after one dead store in the axis loop was removed.
- **rustfmt** was run on `radial_play.rs`. The other changed Rust files had no new diffs; the base's `elbow/seating.rs` keeps its three old ones.
- **The builder.** `arm_builder --check` and `arm_builder --volume --check` pass. The change rewrites only `elbow-seated.json` and `elbow-seated-report.md`.
- `python3 tools/book/sources.py check`: 2,630 sources ok (five new).
- `./book/build.sh` built, with its usual warnings (the mdbook-katex version, the `<run>` tag in the sources page, the search index's size).
- `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs were not touched.
- **No tissue run.** The tissue model does not read the seated elbow (`tissue.json` is unchanged).

## 6. Data requests (`data-requests.md` 1.J24, listed, never sent)

- `oki2019` full text: the axis's offsets with SDs, the rotation the head's centre was read in, and the subjects' sex.
- `galik2007` full text: the front-to-back component of the axis against the capitellum's centre, with sex.
- `baeyens2006` full text: the direction and path of the head through the arc (3 F).
- Hackl et al. 2015 (J Hand Surg Am, doi 10.1016/j.jhsa.2015.04.029): how "the long axis of the proximal radius" is drawn, for a like-for-like T5 line.
- A new measurement, repeating 1.J23's: the capitellum's centre against the forearm's rotation axis, front to back and side to side, in living elbows of both sexes. A CT-based reading on the MULTIS donors is a research lane's job, not a request.

## Sources

| Id | Citation | Read | Used for |
|---|---|---|---|
| `oki2019` (new) | Oki S et al. 2019, Surg Radiol Anat 41:423, doi 10.1007/s00276-018-2131-0 | abstract (re-read here) | the axis's proximal point; the proximal-radius line |
| `vanloon2025` (new) | van Loon DFR et al. 2025, Clin Biomech 127:106590, doi 10.1016/j.clinbiomech.2025.106590 (CC BY) | full (helper) | the axis within 0.51 mm of the head's centre |
| `schamberger2024` (new) | Schamberger CT et al. 2024, Biomedicines 12:2660, doi 10.3390/biomedicines12122660 (CC BY) | full (helper) | the radius 1.77 mm behind the capitellum, by sex |
| `sandman2016` (new) | Sandman E et al. 2016, World J Orthop 7:117, doi 10.5312/wjo.v7.i2.117 | full (helper) | the head's centre against the capitellum's |
| `vieider2026` (new to the registry; R15 had read it) | Vieider RP et al. 2026, KSSTA 34:2545, doi 10.1002/ksa.70410 (CC BY) | full | the radius 0.7 mm behind the capitellum |
| Registered before | `geyer2025`, `baeyens2006`, `kim2011`, `galik2007`, `matsuki2010`, `tay2010`, `velasquezgarcia2026`, `biewener2019`, `deschrijver2019`, `gan2024`, `smithson2021`, `kahmann2023`, `markolf1998`, `roth2021`, `solitro2021`, `eckstein1993` | as registered | – |
| Leads (helper, not registered) | Hollister AM et al. 1994, Clin Orthop 298:272 (the axis through the head's centre, abstract); Shiode R et al. 2024, Sci Rep 14:5518 (the radius's axial travel 1.8 mm); Fu E et al. 2009 | abstract | – |
