# Joint round 17: the distal radio-ulnar joint's contact, the olecranon's stop, and the forearm axis re-fitted

Written on 2026-11-28 by one delegated implementation task (lane J), on branch `worktree-agent-af5463c44e0b48eff`. The base was `feature/accurate-arm-baseline` at `61fa1595` (joint round 16 merged); `20fe934c` (the forearm share round, hand H2d) was merged before the final checks.

Sources:
- the lead's brief of 2026-11-28 (decisions 1–3);
- `joint-round16.md`, `joint-round15.md` sections 7–9, `r24b-multis-elbow-wrist.md`;
- `tools/research/jr15/`, `jr16/`.

One research helper read the literature (its readings are marked "(helper)"); it wrote no files.

**Labels.**
- **Measured** numbers come from this round's runs.
- **Computed here** marks `tools/research/jr17/` (outputs committed as `out_*`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

## Summary

1. **The DRUJ contact is built and on by default** (`biomech_arm::druj_contact`, `ForearmPaths::PIVOTED_CONTACT`).
   - **Geometry** (constructed, from the model's own bones; `druj_contact.py`):
     - the ulnar head's seat is a surface of revolution fitted where the notch sweeps it: radius 7.67 mm (`li2026druj` 8.3, 6.45–11), rms 0.48 mm;
     - the sigmoid notch is the atlas notch sized to its measured articular area, 75.6 mm² (n-weighted `yi2026` 63.1 and `malone2016` 80.75).
   - **Material**: the elbow's cartilage law (large strain, 6 MPa, ν 0.4).
   - **Layers**: notch 0.64 mm (`miyamura2020`). The head's layer was not found measured, so it is taken as equal (judgement).
   - **Clearance (derived)**: 2.22 mm. It makes the bone space at neutral rotation equal to `li2026druj`'s relaxed living gap, 1.3 mm.
2. **The contact showed the axis was off (section 2), so the axis is re-fitted.**
   - **What the contact showed.** On joint round 16's axis, the rigid turn's bone space spread 2.7 mm through the range. With no clearance, the contact preloaded the unloaded joint 15–18 N.
   - **The fit** (`druj_axis.py`): one weighted fit of `matsuki2010`'s offset and translation, and of the spread the contact may hold (from `gordon2006jb` and `lamas2023`, derived).
     - The axis's distal point is now 0.65 mm dorsal and 0.5 mm radial of the head's centre (was 1.9 dorsal).
     - Misfit falls from 37 to 13.
   - **The head's dorsal glide** in the notch from supination to pronation is now **2.49 mm**. That is `matsuki2010`'s 3.9 ± 1.5 at −0.9 SD, near `li2026druj`'s 2.2 and `olerud1988`'s 1.3–2.2 mm. It passes the new test.
3. **The olecranon's stop is built and on by default** (`biomech_arm::olecranon_stop`).
   - **Geometry**: the tip is a sphere of 3.20 mm (rms 0.25) plus the olecranon part's cartilage, 0.78 mm (`miyamura2019`), against its fossa on the humerus.
   - **Where it meets**: the stop first carries force at **−5.2°**. That is +0.3 SD within the measured passive hyperextension, 3.85 ± 4.85° (`cdc-normal-rom`, 674 people), and beyond the −0.8° limit. It passes the new test.
   - **What it holds**: with relaxed muscles and no default anterior capsule, it holds only small extending moments: −13° at 0.5 N·m, −20° at 2 N·m. Without it, nothing stops extension (no balance).
4. **The radial play's pose was re-fitted** by joint round 16's own grid on the new model: `RadialPlay::jr17`, 25° of supination (was 15°).
5. **Rigs** (section 4): every pass and fail is as on the base; only which two T6h cases fail has changed.
   - **T5m at 10 N is now 0.65 mm**: still inside `kim2011`'s 0.61–1.73 mm, but nearer its edge. T4k rises to 63.4 %.
   - Misfit 54.97 → 44.19.
   - Still failing: Roth's released secant (0.68, band 0.38–0.66), Markolf free (75.3 %, band 88–93), Solitro's neutral zone and secant, and T6h's two cases (now 0° of flexion in 45° of pronation and of supination).
   - No measured band was loosened.

## 1. The DRUJ contact (decision 1)

### 1.1 What was measured, and what is used

| Quantity | Value | Source (read) | Used as |
|---|---|---|---|
| Sigmoid notch cartilage | 0.64 ± 0.13 mm, 17 cadaver wrists | `miyamura2020` (abstract) | the notch's layer |
| Ulnar head seat cartilage | not found measured. Buck 2010 (MRI arthrography, n 10) gives no numbers in its abstract; an ASSH chapter snippet says "about 2 mm", unverified (helper) | – | head layer = the notch's (judgement) |
| Notch articular area | 63.1 ± 8.6 mm² (11 cadavers); 80.75 mm² (52.4–99.5, 24 fresh-frozen) | `yi2026` (full); `malone2016` (full, CC BY) | n-weighted 75.2 mm² (derived), the patch's size |
| Notch dorsal-volar length | 17.47 ± 1.67 mm | `yi2026` | check: the model's patch spans 12.2 mm (−3.2 SD) |
| Head / notch radius of curvature | 8.3 (6.45–11) / 17.1 (10.5–29.2) mm, 38 living wrists, 4-D CT | `li2026druj` (full) | check: the fitted seat is 7.67 mm |
| Relaxed DRUJ gap | 1.3 mm relaxed, 2.0 mm with a clenched fist (coronal, distal notch) | `li2026druj` (abstract part, helper) | the clearance (derived) |
| Cartilage law | large strain, E 6 MPa, ν 0.4 | `bei2004`, `kahmann2023` (the elbow's precedent) | as the elbow |
| Head's dorsal glide, supination → pronation | 3.9 ± 1.5 mm (10 forearms); 2.2 mm (38); 1.3–2.2 mm (10, MRI, Table 1) | `matsuki2010` (abstract); `li2026druj`; `olerud1988` (full, helper) | fit and test (matsuki), checks (others) |
| DRUJ load in unresisted rotation | 2–10 N, 7 cadavers, instrumented ulnar head | `gordon2006jb` (abstract, helper) | the spread's SD (derived) |
| DRUJ load per rotator | biceps 8–33 %, pronator teres 6–19 %, supinator 4–9 %, pronator quadratus 2–10 % of the muscle's load (10–80 N) | `gordon2006` (abstract) | survey (section 1.4) |
| Contact travel on the notch | 4.7 mm pronation + 2.3 mm supination (in vivo); 8.5–10.5 mm (cadaver) | `chen2013druj`, `gammon2018` (abstracts) | check |

**A registry correction.** `teule2026`'s 15.2 % (registered as a contact centre's range) is the travel of the ulnar "epicentre", where the ulna's long axis meets its cortex. It is not a contact centre (helper, full text, Table 1). The registry's note is corrected.

### 1.2 Built

- **`tools/research/jr17/druj_contact.py`** writes `models/arm/elbow-druj.json`, about 4 minutes.
  - **Notch (constructed).** The radius's surface samples within 20 mm of its distal end that come within a reach of the joint's closest approach at some rotation of the range. The reach is set by the measured area.
  - **Seat (constructed).** The same rule on the ulna. A revolution is fitted to those samples about an axis parallel to the forearm axis. Freed, the axis turns 38°, because the seat is a narrow band.
  - **Cartilage surfaces.** The seat is its bone fit plus its layer. Each notch point is its bone sample moved out along its normal by its layer.
- **`crates/biomech_arm/src/druj_contact.rs`**: `DrujContactDefinition::pair`, a `ContactPair` between the ulna's seat and the radius's notch.
  - It is applied in `RealElbow::assemble` when `ForearmPaths::druj_contact` is set.
  - `ElbowState::druj_contact` reports it.
  - `FOREARM_PATHS` takes `druj-contact`, `pivoted-contact` and `no-contact`.
- **The clearance (derived): 2.22 mm.**
  - The rigid turn's bone space at neutral is −0.92 mm on the adopted axis. It is set to `li2026druj`'s relaxed gap, 1.3 mm.
  - So the cartilage surfaces stand 0.02 mm apart at neutral.
  - **(judgement)** The 2.2 mm clearance undoes most of joint round 15's seat. That seat used the CT wrists' 0.12–0.28 mm closest-surface space (`andreassen2026data`), and that space cannot hold the joint's 1.28 mm of cartilage. Section 6 asks the owner to settle this.

### 1.3 Through rotation (computed and measured; `real_elbow_round17 druj_contact_through_rotation`)

Unloaded, elbow extended, every loose coordinate free.

| Model | Contact force through the range | Where it touches |
|---|---|---|
| Joint round 16's axis, no clearance | **15–18 N** from −85° to +40°, falling to 0 at +76.9°; area 14–16 mm², peak 2.1–2.5 MPa; the radius slides 2.5 mm dorsally | its centre travels 4.5 mm along the notch, dorsal in pronation (`olerud1988`'s sense) |
| Same, clearance 1.49 mm (sensitivity) | 0.5–5.8 N from −75° to +40°; none at either end | 4.4 mm of travel |
| **Adopted** (re-fitted axis, clearance 2.22 mm) | at most 0.03 N (−20° to −5°); otherwise apart by up to 1.3 mm | – |

- **(judgement)** The adopted joint is seated at the living relaxed gap, so unloaded rotation barely touches it. That matches a living joint whose cartilage is just in contact.
- `gordon2006jb`'s 2–10 N came from a simulator driven by muscles. Without them the conditions are unlike, so it is used only to derive the spread's SD (section 2).

### 1.4 Under one rotator (survey; `druj_contact_under_one_rotator`)

Elbow at 90°, rotation held, each muscle at 20, 40 and 80 N. Share of the muscle's tension, %:

| Muscle | −45° | 0° | +45° | `gordon2006` |
|---|---|---|---|---|
| biceps (both heads) | 0 | 0 | 0 | 8–33 |
| pronator teres (both heads) | 0–2.1 | 1.1–3.0 | 0 | 6–19 |
| supinator | 7.8–13.8 | 14.0–14.4 | 0–2.7 | 4–9 |
| pronator quadratus | 45–55 | 62–64 | 20–45 | 2–10 |

- **(judgement)** These are not a like-for-like test. The abstract does not give the posture, nor whether rotation was held, and the implant was a prosthesis. So no test was made.
- The pronator quadratus's large share is its single line wrapped on a 6.2 mm cylinder round the ulna: it pulls the radius onto the ulna. Joint round 15 section 8 found the same line short of leverage, and it is a muscle-path item (section 6).

## 2. The forearm axis re-fitted (decision 1, "if the contact shows it is off")

- **What the contact showed.**
  - On joint round 16's axis (1.9 mm dorsal of the head's centre, `matsuki2010`), the radius turned rigidly runs from −0.19 mm (reference) to −1.40 mm (mid-arc) to +1.33 mm (pronation).
  - That is a 2.7 mm spread no seat can hold: in contact it preloads the joint, and with clearance it loses contact at both ends (section 1.3).
- **The fit** (`druj_axis.py`; the axis's distal point moved square to it, its proximal end held at the radial head). Residuals in measured SDs:
  1. `matsuki2010`'s offset, 1.9 ± 0.7 mm dorsal of the head's centroid, read by the builder's sphere rule;
  2. `matsuki2010`'s dorsal translation of the head in the notch, supination to pronation, 3.9 ± 1.5 mm;
  3. the spread of the rigid turn's bone space through the range, against 0: 0.45 mm per SD. That is `gordon2006jb`'s 2–10 N over `lamas2023`'s 17.7 N/mm across the joint (derived).
- **Grid** (0.25 mm steps): the least misfit lies in a flat valley at 0.5 mm radial, from 1.0 to 1.75 mm volar of the old point.
  - **Chosen**: 1.25 mm volar and 0.5 mm radial. The builder's spec is now `dorsal_of_ulnar_head_mm` 0.65 and a new `radial_of_ulnar_head_mm` 0.5 (`crates/arm_builder/src/elbow/seating.rs`).
  - **On the rebuilt model** (`out_druj_axis_adopted.txt`): offset 0.42 mm (−2.1 SD), translation 2.57 mm (−0.9 SD), spread 1.29 mm (+2.9 SD); **misfit 37 → 13**.
- **Like for like.**
  - The translation agrees better with `li2026druj` (2.2 mm) and `olerud1988` (1.3–2.2 mm) than with `matsuki2010`.
  - **(judgement)** The fit trades `matsuki2010`'s abstract-level offset for the spread. matsuki measures from the head's centroid; the builder uses a sphere fitted to the head (rms 1.2 mm).
- **What else moved.** Only `elbow-seated.json`: the seated forearm axis, which turned 0.3°, and the frames built on it. The line model's `arm.json` is unchanged.
- **Test.** `the_ulnar_head_glides_dorsally_in_its_notch_as_the_forearm_pronates`: the model's head on its notch, settled, moves 2.49 mm dorsally from −85° to +76.9° (`matsuki2010` ± 2 SD). It passes.

## 3. The olecranon's stop (decision 2)

| Quantity | Model | Measured |
|---|---|---|
| Tip sphere (constructed: the extended tip's samples within 4 mm of the point that meets first) | 3.20 mm, rms 0.25 mm; plus 0.78 mm cartilage | the notch's olecranon part 0.78 ± 0.30 mm (`miyamura2019`, full, 20 elbows); the beak's own covering and the fat pad under it were not found measured |
| Fossa patch (constructed: humerus samples within 4 mm of the tip's sphere, facing it, from 3° before meeting down to −25°) | 181.6 mm², 13.3 × 13.5 mm | the whole fossa 24.24 ± 2.52 × 16.86 ± 2.62 mm (`haque2024`, abstract, 100 dry humeri) |
| Bone meets bone, rigid hinge (`olecranon_contact.py`) | −4.65° (layer −1.58°) | – |
| The stop first carries force, the hinge held and the rest free | **−5.2°** | passive hyperextension 3.85 ± 4.85° (`cdc-normal-rom`, public dataset, 674 people, 2–69 y, supine goniometry; helper read the CDC documents) |

- **Built.** `models/arm/elbow-olecranon.json` (from `olecranon_contact.py`) and `crates/biomech_arm/src/olecranon_stop.rs`.
  - It is a `ContactPair`: a sphere on the ulna, points on the humerus, the elbow's cartilage law.
  - `ElbowOptions::olecranon_stop` (default on; seated elbow only); `ElbowState::olecranon`.
  - The coronoid–coronoid-fossa contact was not built. No data were found on whether the coronoid or radial head meets its fossa in full flexion. The CDC protocol ends flexion where muscle meets muscle (helper).
- **Test.** `the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight`: the first force lies within 2 SD of the measured passive hyperextension and beyond −0.8°. It passes.
  - **(judgement)** This is like for like: the measured end point is where the examiner meets a hard end feel.
- **Holding (survey, `olecranon_stop_in_hyperextension`).** An extending moment on the free hinge, with relaxed muscles:

  | Moment | With the stop | Without |
  |---|---|---|
  | 0.5 N·m | −13.0° | no balance |
  | 1 N·m | −16.3° | no balance |
  | 2 N·m | −19.9° | no balance |
  | 5 N·m | no balance | no balance |

  - **Why it holds so little.** The tip's force runs about 14 mm from the trochlea's axis. The ulna pivots about the tip and opens the joint in front, which only the collateral ligaments resist. The default elbow has no anterior capsule (groups `capsule`, `capsule_lead` are options).
  - With `capsule` the angles are −12.5 / −15.7 / −19.4°; with `capsule_lead` −10.8 / −13.8 / −17.5°.
  - **(judgement)** The bony stop is real now, but extension is held by bone and soft tissue together. The anterior capsule, its stiffness against hyperextension, and the flexors' passive tension are missing. Section 6.
- **Effect on the rigs.** Under axial load at 0° of flexion the ulna rides up and the tip touches its fossa. Smithson's T6h at 0° in 45° of supination drops from 57.4 to 44.5 mm² on the re-fitted axis, and to 43.5 mm² (just under 44) on the adopted model. T4h's mean rose to 70.9 %, just outside its band, and the play's re-fit followed (section 4).

## 4. The rigs, before and after (decision 3; `rigs.py`, joint round 16's `rig_fit.py`)

| Reading (band as the test holds it) | Base (joint round 16) | Contact, round 16's axis, no clearance | Re-fitted axis | **Adopted** (axis, both contacts, play at −25°) |
|---|---|---|---|---|
| T4h mean (44.8–70.8 %) | 69.5 pass | 68.6 pass | 70.1 pass (70.9 FAIL with the stop at −15°) | **69.3 pass** |
| T6h (44–110 mm² each) | 10 of 12 | 10 of 12 | 10 of 12 | 10 of 12 (fail: 0° flexion at 45° of pronation, 31.4, and of supination, 43.5 mm²; the base failed 0° and 30° at 45° of pronation) |
| T4k (39.0–75.4 %) | 59.9 | 59.2 | 61.1 | **63.4** |
| Markolf varus / neutral / free (7–27 / 73–77 / 88–93) | 20.1 / 73.8 / 72.9 FAIL | 14.0 / 73.4 / 72.7 FAIL | 20.4 / 74.3 / 75.0 FAIL | **15.7 / 73.1 / 75.3 FAIL** |
| Roth intact / released secant (1.25–1.42 / 0.38–0.66) | 1.36 / 0.67 FAIL | **1.16 FAIL** / 0.57 | 1.37 / 0.68 FAIL | **1.37 / 0.68 FAIL** |
| Solitro intact, AOL slope (1.01–2.03, 0.94–1.58); neutral zone (2.04–5.34); secant ≤ 0.41 | 1.80, 0.99; 1.63 FAIL; 0.44 FAIL | **0.76, 0.46 FAIL**; 3.53; 0.19 | 1.81, 1.00; 1.67 FAIL; 0.44 FAIL | 1.81, 1.00; 1.67 FAIL; 0.44 FAIL |
| Biewener (± 0.15) | 1.50 / 0.70 / 1.60 | 1.40 / 0.69 / 1.61 | 1.49 / 0.70 / 1.60 | 1.49 / 0.70 / 1.60 |
| T5m 0 N / 10 N (`kim2011` 0.61–1.73) | 1.22 / 0.79 | 1.21 / 0.79 | 1.21 / 0.77 | **1.01 / 0.65** |
| Weighted misfit | 54.97 | 63.44 | 45.21 | **44.19** |

- **The play's pose** was re-fitted by joint round 16's own method (`out_rig_grid.txt`; a scan at −17.5, −20, −22.5 and −25°).
  - The offset stays at 1.12 mm, the grid's least overall (at −15° to −60°; 1.00 mm reads less at 0° and beyond). The least misfit is at **−25°** (44.19).
  - −15° reads 45.95, with T4h 70.9 % (FAIL by 0.1); −20° reads 45.11, with T6h 11 of 12.
  - The fit is flat (44.2–45.9 from −30° to −15°). **(judgement)** As in joint round 16, the least misfit decides: `RadialPlay::jr17`.
- **The contact without clearance** broke Roth's intact secant and Solitro's slopes (its preload turns the radius in those rigs, whose forearm rotation is free). It is not adopted.
- **The adopted contact touches none of the rigs.** Their readings are the re-fitted axis's to the printed digit.
- **No measured band was loosened.** Roth's released secant (0.68) and Markolf free (75 %) still fail, as on the base. T5m at 10 N stays inside `kim2011` but moves to 0.65 mm.

**The suites** (rounds 3, 4, 5, 8, 9, 14, seating and `real_elbow`, `--include-ignored`, the end-of-flexion strain survey skipped): see section 5.

## 5. Checks

**Workspace** (measure profile, `--no-fail-fast`, after merging `20fe934c`): **1,399 passed, 32 failed, 113 ignored.**
- **None of the 32 is this round's.** They are the base's, as hand H2d listed them:
  - wrist strength ×3; fibre ranges ×2; stature; fit-to-person ×3; joint levers ×4;
  - the anatomy chapter's tables ×2; beside-the-bodies; held tendons; the laboratory's chapter;
  - the real elbow's moment arms and joint force; valgus stiffness; opening under a moment;
  - the weight curl; bone bending; six freedoms; ligament bundles;
  - a muscle held at both ends (the long triceps' tissue body, tissue round 20's);
  - `grasp.rs` ×2; H2's three hand targets.
- H2d counted 34: grip strength, the grasp chapter and a third real-elbow test now pass, which comes from the merged lanes.
- **The `biomech_labs` failures read the atlas elbow.** None builds the seated one, so neither contact nor the axis reaches them. Their numbers are as quoted before: six freedoms 253.82 mm, the cut joint at 30° 29.55°, 2.273° under 2 N·m, a slack length of 20.3999 mm, least joint force 149.97 N.

**The elbow and forearm suites** (`--include-ignored`, the end-of-flexion strain survey skipped) fail in the same functions as the base:
- round 3's six; round 4's one; round 5's one;
- round 9's `t4h_hand_loaded_share_with_t2_and_t6_rejudged`, on T6h's two cases;
- seating's two: the forearm axis to the flexion axis is now 85.5° (was 85.4°) and 1.7 mm apart (1.8; Veeger's "about 4 mm", FAIL as before); the carrying angle −0.5°.
- `real_elbow` passes with the curl.
- `real_elbow_round17` passes (2 tests, 3 surveys).

**Tools.**
- `cargo clippy --workspace --all-targets -D warnings`: clean.
- `rustfmt --check` on this round's files: clean. The base's `elbow/seating.rs` (lines 57, 76, 1043) differs, as before, and was not reformatted.
- `cargo run -p arm_builder -- --check`: passes after the merge. `druj_contact.py` and `olecranon_contact.py` read the checked `elbow-seated.json`.
- `python3 tools/book/sources.py check`: 2,156 sources ok after the merge (the parameter register holds the axis's two offsets).
- `./book/build.sh`: built (WASM and mdBook). `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- Proofs: not touched.

**After the last merge** (`b0dba0d4`: the neurovascular lane, the MULTIS whole-arm data; two appended-docs conflicts resolved keeping both): `arm_builder --check` passes, sources 2,157 ok, and `real_elbow_round17`, `real_elbow_round9` and the `biomech_arm` unit tests pass. The full workspace and clippy were not re-run after it.

## 6. For the owner

1. **The DRUJ's seat against its cartilage.**
   - Joint round 15 seated the ulnar head 2.34 mm towards the radius, to the CT wrists' 0.12–0.28 mm bone-to-bone space. With the joint's measured cartilage (1.28 mm combined), that seat overlaps the cartilage through the whole arc.
   - The contact now carries a 2.22 mm clearance, derived from `li2026druj`'s relaxed 1.3 mm gap.
   - Should the joint fit (`jr15/joint_fit.py`) replace the CT's closest-surface space with a cartilage-consistent relation, such as `li2026druj`'s gap or the layers, so that the bones themselves are seated where the contact is?
2. **Matsuki's offset.** The re-fitted axis reads 0.42 mm dorsal of the head's centre, against 1.9 ± 0.7 (−2.1 SD). Matsuki's full text, its centroid's definition, and whether its translation is measured in the notch's frame would decide it.
3. **The extension stop holds little** (−13° at 0.5 N·m). The anterior capsule is an option, not the default, and no measured stiffness of the elbow near full extension was found. `engin1987` measured it, but its numbers were not readable. Should a capsule round take this?
4. **The pronator quadratus loads the DRUJ with 45–64 % of its pull**, against `gordon2006`'s 2–10 %. Its single line on the ulna's cylinder is the cause; two heads (joint round 15 section 8) would change it.
5. **The head's cartilage layer**: not found measured. Buck 2010's MRI arthrography (n 10) measured it; its full text is wanted.

## Sources

| Id | Citation | Read |
|---|---|---|
| Registered before | `miyamura2020`, `miyamura2019`, `yi2026`, `malone2016`, `li2026druj`, `matsuki2010`, `lamas2023`, `gordon2006`, `teule2026` (note corrected), `bei2004`, `kahmann2023`, `cdc-normal-rom`, `andreassen2026data`, `kim2011`, `smithson2021`, `kahmann2023`, `markolf1998`, `pfaeffle2005`, `roth2021`, `solitro2021`, `biewener2019` | as registry |
| `olerud1988` (new) | Olerud C, Kongsholm J, Thuomas KA (1988). Acta Orthop Scand 59:183–185 | full (helper) |
| `gordon2006jb` (new) | Gordon KD et al. (2006). J Biomech 39:1335–1341. doi:10.1016/j.jbiomech.2005.03.002 | abstract (helper) |
| `chen2013druj` (new) | Chen YR, Tang JB (2013). J Hand Surg Am 38:1513–1519. doi:10.1016/j.jhsa.2013.04.023 | abstract (helper) |
| `gammon2018` (new) | Gammon B et al. (2018). J Hand Surg Am 43:283.e1–9. doi:10.1016/j.jhsa.2017.08.010 | abstract (helper) |
| `haque2024` (new) | Haque SMA et al. (2024). Mymensingh Med J 33:356–359 (PMID 38557510) | abstract (helper) |
| Leads, not registered | Buck FM et al. 2010, AJR 194:W202 (ulnar head cartilage by MRI arthrography); Ross M et al. 2017, Bone Joint J 99-B:369; Engin AE, Chen SM 1987, J Biomech Eng 109:318 (passive resistance beyond full extension); Gammon 2019, J Wrist Surg 8:10; Shaaban 2007, Clin Biomech 22:313; Abraham 2024, Comp Med 74:320 (olecranon–coronoid angle and terminal extension) | abstracts (helper) |
