# Joint round 9: like-for-like radial-share tests and the forearm's axial load paths

Written on 2026-11-19 by one delegated implementation task (lane J), on branch `worktree-agent-a073540af42b309ad`, base `feature/accurate-arm-baseline` at `58c8da5b` (the cleanup merge). It follows `r21d-radial-share.md` (R21d, the source), `joint-round8.md`, `r18d-wrist-druj.md` and `joint-round3-radial-head.md`.

**Labels.** "Measured" numbers come from this round's runs; the logs are in this worktree's `tmp/runs/` and are not committed. **Computed here** marks `tools/research/jr9/forearm_paths.py`. **Derived** marks a value computed from sourced values plus a stated assumption. **Constructed** marks a rule chosen here. **(judgement)** marks a reading of the evidence. No helper agent was used. Every run used the seated default (`RADIAL_PLAY=r17` in `real_elbow_round3`; the definition's play in `real_elbow_round9`), the notch at its fitted width (the cleanup's default).

## Summary

1. **T4k, a copy of Kahmann's rig, passes on the model's default:** 44.6 % through the radial column by the film's reading at 1,000 N in 60° pronation, against 57.2 ± 18.2 % (band 39.0–75.4 % for one elbow). The film's contact area is 388 mm² against Kahmann's 395 mm². In neutral rotation the share is 30.9 % (printed; Kahmann measured 60° pronation only).
   - The pass is fragile. In 60° pronation the rigid radius bears on the capitellum already at rest: at 100 N it carries everything. With the radius free to slide along the axis it backs off 0.45 mm at rest and T4k reads 29.0 % (FAIL). The share moves about 8 points per 0.5 mm of the radial head's seat height (20.7–36.3 % over ±0.5 mm).
2. **T4 is re-stated as built**, judged on its mean against R21d's derived statics band of 30.5–55.6 %: **36.5 %, pass**. The test still fails, on T6 (6 of 12).
3. **The forearm's axial load paths are built as options** (`ElbowOptions::forearm`, `FOREARM_PATHS=slide+membrane+seat:MM`), all off by default. With every option off the elbow is unchanged.
   - The radius slides along the forearm's axis, held by the radio-ulnar complex's spring (10.25 N/mm, derived from `shepard2001jor`).
   - The interosseous membrane's central band is two tension-only rods on the atlas bones (toe to 1 mm, then 43.53 N/mm for the band).
   - The wrist's split is either emergent (the spring carries what crosses through the TFCC, the triangular fibrocartilage complex) or prescribed (18 % on the ulnar head, for a rigid forearm).
   - The radial head's seat height is the spring's rest.
4. **The hand-loaded test (T4h), with the paths, is much closer to every measurement than the rigid forearm, but not inside every band** (section 4):
   - Mean film share over Smithson's 12 conditions: **71.5 %** against 44.8–70.8 % (FAIL, 0.7 points over). The default forearm reads 30.0 % (FAIL).
   - T6 re-judged in Smithson's own rig: 9 of 12 (default 5 of 12). T2 passes in both.
   - Markolf's alignment dependence at 90°: varus with a 2 mm gap gives 21.4 % (span of the means 7–27 %, pass), neutral 76.2 % (`pfaeffle2005` 75 ± 2, pass) and free alignment 72.5 % (valgus 88–93 %, FAIL). The rigid forearm gives 0.0 %, 6.2 % and 51.1 %.
   - The membrane carries 10.5 % of the load at neutral alignment (`pfaeffle2005`: 19 %). The TFCC carries 6.4 % (`pfaeffle2005`: 6 %; `palmer1984` as quoted: 18 %).
   - Shepard's gap test: the gap closes at 109 N intact (89 N measured) and 29 N with the membrane cut (25 N, the spring's input).
5. **Not adopted as default.** The paths do not pass every like-for-like test: T4k fails through the seat, T4h is just over its band, and free alignment does not reach valgus. The owner should decide (section 7).
6. **Not done:** item 5, the trochlear groove's helix on the MULTIS CT (no time left).
7. **A readout fix:** T6's film area (`area_above` in `real_elbow_round3.rs`) used the foundation's one thickness although joint round 8's cartilage map bears. It now uses the pair's own pressure. On the default this changes T6 from 5 to 6 passes of 12.

## 1. T4k: a copy of `kahmann2023`'s rig (task item 1)

**The rig, as read** (R21d section 1, `kahmann2023` full text):
- Radius and ulna were cut 7 cm distal of the joint, potted together and fixed in all six freedoms.
- The humerus was pushed along its shaft at 0.6 mm/min, from 10 N to 1,000 N in 100 N steps.
- The elbow was at full extension, the forearm in 60° pronation.
- Tekscan 5040 film covered both joints.
- Result: 57.2 ± 18.2 % through the radial column at 1,000 N (FE 51.7 ± 15.7 %), and a contact area of 395.4 mm².

**The copy** (`real_elbow_round9.rs::t4k_radial_share_in_kahmanns_potted_rig`):
- The elbow's three slides are re-oriented so that the first runs along the humeral shaft, from the trochlea's axis point to the shoulder's centre. This gives the same three freedoms, so the approach can be freed alone.
- The unloaded rest is found with every loose coordinate free. From it, only the approach is free.
  - Valgus, axial turn, flexion (0°), rotation (60° pronation), the radial play and the axial slide are all held.
  - Holding them stands for the pots and the fixture.
- The ulna is pushed along the shaft in 100 N steps to 1,000 N.

**The readout.** Force is read the way the film reads it: Σ pressure × area over the points at or above the film's threshold, in each joint.
- The pressure includes joint round 8's cartilage map.
- The threshold is 162 kPa, the 4041 film's (joint round 7). Tekscan's page gives no rated pressure for sensor 5040, so it could not be derived for Kahmann's film.
- The axial-component readout of T4 is printed beside it.

| Variant | 60° pron., 1,000 N: film share | axial share | film area (radial + ulnar) | radius at rest on its slide | T1 bearing (≤ 20°) |
|---|---|---|---|---|---|
| **Default (rigid forearm)** | **44.6 % pass** (39.0–75.4) | 46.7 % | 84 + 304 = **388 mm²** (395) | – | 18.2° pass |
| Rigid + prescribed wrist split | 44.6 % | 46.7 % | 388 mm² | – | 18.2° |
| Slide | 29.0 % FAIL | 30.6 % | 66 + 322 = 388 mm² | −0.451 mm | 21.1° FAIL |
| Slide + membrane | 29.0 % FAIL | 30.6 % | 388 mm² | −0.451 mm | 21.1° FAIL |
| Neutral rotation (printed), default / slide + membrane | 30.9 / 30.8 % | 31.8 / 31.7 % | 454 mm² | 0.000 / −0.002 mm | 3.5° |

**With load** (default, 60° pronation): 100 N 100 % radial (the head is loaded at rest; the notch is not yet touched), 500 N 58.0 %, 1,000 N 44.6 %. Kahmann reports contact incomplete below about 400 N.

**Seat height** (slide + membrane, 60° pronation, 1,000 N; `t4k_seat_height_sensitivity_and_t1_bearing`):

| Seat height (mm, towards the elbow) | −0.50 | −0.25 | 0 | +0.25 | +0.50 |
|---|---|---|---|---|---|
| Film share | 20.7 % | 24.7 % | 29.0 % | 32.6 % | 36.3 % |

**Reading** (judgement):
- The default's pass rests on the rigid radius's pre-load at rest in 60° pronation, where the eccentric oval head (joint round 4) presses into the capitellum.
- A radius free to slide backs off that pre-load, and the share falls out of the band.
- The seat height is therefore the controlling variable in a potted rig, as R21d section 5.4 expected. No measurement of the elbow's "radial seat height" (the analogue of ulnar variance) was found.

## 2. T4 re-stated, and T1, T2, T6 re-judged (task item 2)

**T4** (`real_elbow_round3.rs::t4_radial_share_with_free_alignment_and_t6_ulnar_area`) keeps its conditions. They are ulna-loaded, on a line through the trochlea's axis point, with varus–valgus free and no muscles.
- Its mean is judged against R21d's **derived** band of 30.5–55.6 %.
- The band is the lever rule. The load line lies 14.9 mm medial of the capitellum's centre. With the ulnar resultant between the notch's middle (−6.5 mm) and its medial end (−18.7 mm), the radial share is 30.5 % and 55.6 % respectively (`tools/research/r21/r21d_radial_share.py`).
- The measured bands moved to like-for-like tests: the per-condition 39–75 % (`kahmann2023` ±1 SD) to T4k, and the 50–60 % mean (`smithson2021`, `asik2022`) to T4h.
- Per condition the share is now printed against the statics cap of 55.6 %, with the valgus turn beside it. A cell above the cap carries ligament moment.
- Source and derivation are in the test comment and in `STATICS_BAND`.

| T4 (round 3 test) | Default | `FOREARM_PATHS=slide+membrane` |
|---|---|---|
| Mean radial share, incongruent (30.5–55.6) | **36.5 % pass** | 10.7 % FAIL |
| Mean, congruent (printed) | 34.1 % | 8.6 % |
| T6, ulnotrochlear film area at 100 N (44–110 mm²) | **6 of 12** (5 before the readout fix) | 1 of 12 |
| Test | **FAIL** (on T6) | FAIL |

With the slide, the ulna-loaded rig leaves the radius pushed only by its contact, so the radius rides down the ulna and unloads. T4's condition does not describe a real forearm once the radius can slide (judgement).

**Re-judging where the sources' rigs match:**

| Test | Source and its rig | Re-judged in | Default | Slide + membrane |
|---|---|---|---|---|
| T1 (bearing ≤ 20° of the dish's middle) | R15's own criterion; no cadaver rig | T4k at full extension, the only shared condition (T1's 90° has no potted counterpart) | 18.2° pass (60° pron.); 3.5° (neutral) | 21.1° FAIL (60° pron.); 3.5° |
| T2 (radiocapitellar area larger in pronation; 81.6 against 67.5 mm²) | `smithson2021`, hand-loaded film | T4h (section 4) | pass at 0/30/60/90° (46/33 … 39/28 mm²) | pass (68/51 … 97/55 mm²: close to Smithson's values) |
| T6 (ulnotrochlear film area 77 ± 33 mm²) | `smithson2021`, hand-loaded film | T4h | 5 of 12 | **9 of 12** |
| T1 in round 3 (unchanged test) | – | – | 11.9° unloaded 30.4° FAIL, 100 N 6.9° pass; 90° 30.4° / 23.6° FAIL | 100 N: 20.1° / 28.2° FAIL |

## 3. The forearm's axial load paths (task item 3)

Module `crates/biomech_arm/src/forearm_paths.rs`; the attachments are in `models/arm/elbow-forearm-paths.json`, written by `tools/research/jr9/forearm_paths.py`. The edits in `real_elbow.rs` are confined to these:
- `ElbowOptions::forearm`;
- `ElbowCoordinates::radius_axial`, which is included in `free()` and `is_slide()`;
- `RealElbow::{axial, membrane}` and `ElbowState::{axial, membrane}`;
- one joint inserted on the radius;
- a builder function `forearm_elements`;
- a new error, `SeatNeedsSlide`.

| Path | Option | What it is | Values and labels |
|---|---|---|---|
| Radius's axial slide | `ForearmPaths::slide` | A slide of the radius on the ulna along the forearm's axis (`radius_axial`, ±6 mm), first of the radius's joints | – |
| Radio-ulnar complex | with `slide` | A linear spring along the axis at the ulnar head, between radius and ulna. The hand rides on the radius, so this spring is also the TFCC's path from hand to ulna | **10.25 N/mm, derived:** 0.82 × 25 N / 2 mm. `shepard2001jor` (abstract): 25 N closed a 2 mm radiocapitellar gap with the membrane cut. 82 % of that load enters the radius (`palmer1984`, as quoted). Linear both ways (constructed) |
| Membrane, central band | `ForearmPaths::membrane` | Two tension-only rods, proximal and distal parts, on the bones' interosseous borders at `shiode2024`'s attachments (radius 64 / 53 %, ulna 44 / 29 % of bone length from distal) | R18d's derived law: quadratic toe to 1 mm, then 43.53 N/mm for the band (`carrillo2020`, mean of 5; median 34.02), half per rod. Zero load at neutral rotation with the radius seated (constructed; `rougereau2022`'s band is least stiff near neutral) |
| Seat height | `ForearmPaths::seat_height` | The spring's rest along the axis, towards the elbow | 0 (the seating's). No measurement found |
| Wrist split, prescribed | `wrist_loads(…, Some(0.18))` | For a forearm without the slide: 18 % of a hand load put on the ulnar head | `palmer1984` as quoted (lead) |

**Geometry (computed here, atlas in the seated pose):**
- Bone lengths: radius 234.3 mm, ulna 254.3 mm.
- Proximal rod: 35.2 mm long, 6.3° from the axis.
- Distal rod: 49.9 mm long, 9.3° from the axis.
- The atlas forearm's interosseous space is 4–14 mm.
- The rods are more nearly axial than the anatomical band's 20–25°, because the atlas bones lie close together **(judgement)**.

**Checks of the paths alone** (`real_elbow_round9.rs`):

| Check | Measured | Model | Verdict |
|---|---|---|---|
| Band length change through rotation, 60° supination to 60° pronation (`shiode2024`, full: 1–2 %) | 1–2 % | −0.6 to +0.1 % | consistent (nearly isometric) |
| Gap test at 90°, varus with a 2 mm gap: load to close it, intact (`shepard2001jor`, abstract) | 89 N | 109 N | 22 % high |
| The same with the membrane cut (the spring's input) | 25 N | 29 N | – |
| Radius's travel before contact (`markolf2000`, abstract) | 1.1 mm | 2.54 mm | the 2 mm gap at the nearest dish point needs 2.5 mm along the axis |

**Bit-exactness.** With `ForearmPaths::default()` no joint, element or coordinate is added. `forearm_elements` returns nothing and the code path is the old one.
- T4's mean (36.5 %) equals joint round 8's `narrow+flat` row, the cleanup's default.
- The fast test `with_every_path_off_the_elbow_is_unchanged_and_each_path_adds_its_part` checks the coordinate counts and elements.
- With `FOREARM_PATHS` unset every existing test takes its old path.

**Time.** The whole `real_elbow_round9` suite (six ignored tests, four variants) takes 2.5 s. `real_elbow_round3`'s T1, T2 and T4 take 1.14 s off and 1.37 s with slide + membrane (release, 8 threads, a loaded machine).

## 4. The hand-loaded test, T4h (task item 4)

**The rig.**
- Load: 100 N at the wrist's centre along the forearm's axis, on the hand. The hand rides on the radius.
- Postures: 0/30/60/90°, and 45° supination, neutral and 45° pronation (`smithson2021`).
- The humerus is held.
- Free: the elbow's slides, the radial play and the axial slide.
- Varus–valgus is held at its unloaded rest, because Smithson does not state the restraint.
- Readout: film (162 kPa) and axial component.
- Judged: the mean of the 12 film shares against `smithson2021`'s ±1 SD (44.8–70.8 %), T6 per condition, and T2 per flexion.

| Variant | Mean film share (44.8–70.8) | Range over conditions | T6h (of 12) | T2h | Membrane, % of load | TFCC, % of load |
|---|---|---|---|---|---|---|
| **Default (rigid forearm)** | **30.0 % FAIL** | 4.9–65.0 % (neutral 4.9–24.3) | 5 | pass | – | – |
| Rigid + wrist split 18 % | 30.0 % FAIL | same | 5 | pass | – | 18 (prescribed) |
| Slide | 74.8 % FAIL | – | 8 | pass | – | – |
| **Slide + membrane** | **71.5 % FAIL** | 59.6–92.8 % | **9** | pass | 1.5–11.8 | 3.7–8.6 |

- The test fails because the default fails.
- With the paths the share falls with flexion and is highest in neutral rotation (92.8 % at 0°, 70.1 % at 90°). Smithson found no significant effect of either; `asik2022` (fixator rig) peaks at 30° **(judgement)**.
- **The prescribed split changes nothing** with the alignment held. It only moves the load's line, and the held turn takes that moment.

**Alignment dependence** (`t4h_alignment_dependence_against_markolf_and_shepard`): 90°, neutral rotation, 134 N; proximal-radius share by axial component. The sources give cohort means from abstracts, so the shares are printed, not asserted.

| Alignment | Measured | Default | Rigid + split | Slide | **Slide + membrane** |
|---|---|---|---|---|---|
| Varus, 2 mm radiocapitellar gap (set, held) | 7.0 / 20.9 / 27 % (`markolf1998`, `shepard2001jbjs`, `markolf2000`) | 0.0 % | 0.0 % | 37.3 % | **21.4 %** (membrane 46.7 %; `shepard2001jor`: 51 %) |
| Held at rest | 75 ± 2 % (`pfaeffle2005`, neutral alignment) | 6.2 % | 6.2 % | 84.0 % | **76.2 %** (membrane 10.5 %, TFCC 6.4 %) |
| Free (valgus case) | 88.2 / 88.9 / 93 % | 51.1 % (+1.31°) | 53.2 % | 77.4 % (−0.99°) | 72.5 % (−0.39°) FAIL |

**Reading** (judgement):
- The rigid forearm cannot reproduce a hand-loaded rig. In it the radius's head and the notch share the load as two contacts on one rigid body.
- With the slide and the membrane, the varus and neutral alignments fall in the measured ranges.
- Free alignment does not swing into valgus as Markolf's does. The model's forearm stays within 1° of its rest. The medial collateral's slack and the line of the hand load (31.4 mm lateral, R21d) set that.
- The membrane carries half of Pfaeffle's 19 % at neutral alignment. The rods are near-axial, and the radius rides up less than 1 mm (in the toe).

## 5. The trochlear helix (task item 5): not done

There was no time left in this round. The ray-map scripts of joint rounds 7 and 8 (`tools/research/jr7/ct_notch_map.py`) are the starting point.

## 6. Tests and checks

- **New:** `crates/biomech_arm/tests/real_elbow_round9.rs`.
  - One fast test: the paths off are unchanged, and each adds its part.
  - Six ignored: T4k, T4k seat and T1, T4h with T2h/T6h, the alignments, the gap test, the rotation lengths.
  - `forearm_paths` unit tests: the definition reads, the band runs from the proximal radius to the distal ulna, and the spring's derivation.
- **Changed:** `real_elbow_round3.rs`:
  - T4's band and comment;
  - T6's readout uses the pair's own pressure;
  - `FOREARM_PATHS` passes through `model()` and `axial_free()`.

  `tests/common/forearm_variant.rs` is new.
- **Results:**
  - T4k passes (default).
  - T4h FAILS (default 30.0 %; paths 71.5 %).
  - T4 mean passes; the T4 test FAILS on T6 (6 of 12).
  - T1 and T2 as in joint round 8.
- **Workspace** (release, `--no-fail-fast`, all but `kenoma_desktop`): **1,147 passed and 8 failed**. These are the same eight the cleanup pass lists:
  - wrist strength ×3 (Holzbaur, every isometric study, the measurements);
  - forearm fibre lengths (palmaris longus);
  - shoulder fibre lengths (supraspinatus);
  - `a_muscle_held_at_both_ends…`;
  - the weight-curl lab's framing;
  - the held tendon's leverage.

  The cleanup counted 1,288 passes in the measure profile with `kenoma_desktop`; the profile and package set differ here.
- **Other checks:** clippy clean (workspace, all targets); `./book/build.sh` built; labcheck 109 laboratories, 0 failed.

## 7. For the owner

1. **T4k's acceptance.** Is Kahmann's rig the radial-share acceptance test? The default passes it, but only through the rigid radius's pre-load at rest in pronation.
2. **The forearm paths as default?**
   - They bring the hand-loaded rig to within 0.7 points of Smithson's band, Markolf's varus and Pfaeffle's neutral into their ranges, and T6 in its own rig to 9 of 12.
   - They cost T4k (29.0 %) and T1 at T4k (21.1°). The cause is the seat height: the radius backs off its pre-load.
   - The ulna-loaded T4 falls to 10.7 %, which is expected of that rig once the radius can slide.
   - Anatomy says the slide is real **(judgement)**. Switching it on also needs the seated tests of rounds 4, 5 and 8 and the seating suite re-run, which this round did not do.
3. **The seat height** controls the potted share by about 16 points per mm. A source for the radial head's axial position against the trochlea, unloaded (the elbow's ulnar variance), would settle T4k. Candidates: CT of the radial head's height, or `hackl2017`'s full text.
4. **The wrist split.** `pfaeffle2005` (6 %) and `palmer1984` as quoted (18 %) disagree. The model's emergent TFCC share is 4–9 %. The prescribed split is kept as an option but changes nothing with the alignment held.
5. **The membrane's transfer** is half of Pfaeffle's. It could rise with the anatomical band's obliquity (20–25°, `hamze2020forearm` meshes) or with Pfaeffle's per-width stiffness (an upper bound, R18d).
6. **The helix** (item 5) is still to do.

## Sources

| Id | Citation | Read |
|---|---|---|
| Existing | `kahmann2023`, `smithson2021`, `asik2022`, `markolf1998`, `markolf2000`, `shepard2001jbjs`, `shepard2001jor`, `pfaeffle2005`, `palmer1984`, `carrillo2020`, `shiode2024`, `rougereau2022`, `bodyparts3d-2009` | as registry / R21d / R18d |

- **No new sources.**
- Tekscan's product page for sensor 5040 was searched for a rated pressure; none is printed (https://www.tekscan.com/products-solutions/pressure-mapping-sensors/5040).
