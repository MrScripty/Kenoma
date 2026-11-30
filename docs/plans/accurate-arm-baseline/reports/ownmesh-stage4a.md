# Own-mesh stage 4a: the joint fits re-run on the mean bones, and the variant's failures sorted

Written on 2026-11-30 by the own-mesh lane, on branch `worktree-agent-ac120e9d9bed1e41e` (fast-forwarded to `feature/accurate-arm-baseline` at `e54ce7e2`, stage 3 merged; the base merged again at `7b39dec5` before the final checks). CPU limit 45 W; other lanes ran beside it, so wall times are indicative only. One read-only research helper looked for fault passes (section 4; its finding was checked here before use).

**Labels.**
- **Computed here** marks `tools/research/ownmesh4/` and the joint rounds' scripts run on the mean bones. Every number below is in an `out_*` file there, or in `models/imaging/multis-invitro/shape/stage3/fits/`.
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

## Summary

1. **Every fit that stage 3 carried through the atlas map was run again on the mean bones**, by its own committed script and rule, against the same data (section 1).
   - The variant reads the re-fits from `models/imaging/multis-invitro/shape/stage3/fits/`. The builder stops if a contact file was fitted on another seat of the elbow.
   - The default stays on the atlas. `arm_builder --check` passes, and no committed value changed.
2. **The joint fit's own choice is a genuine disagreement.** On the mean bones AIC chose to move and shorten the radius and to shorten the ulna 8.5 mm. Nearly all of that gain is one relation: the radial head against the coronoid (Doornberg, −4.4 SD).
   - The nine donors whose mean the bones are read the same way as the bones (−2.27 ± 1.17 mm).
   - With that relation left out, AIC chooses moving the carpus alone (70.1, against 70.4 for also seating the ulnar head). That is the variant's carpal seat:
     - no correction of the mean ulna;
     - 15 of the 17 carpal spaces inside the CT wrists' range;
     - distal radio-ulnar space 0.38 mm (CT wrists 0.12–0.28 mm).
3. **Of stage 3's 22 measured failures:**
   - 1 is fixed by a re-fit: the relaxed elbow now finds its rest, where living elbows rest.
   - 1 was a test fault. Bottlang's flexion-axis angle was read on the lateral side. Read on the medial side as measured, the committed atlas fails it (91.5° against 81.1–91.1°) and the variant passes (86.9°).
   - 17 come from atlas geometry carried onto the mean bones. That is group (b): the elbow-crossing muscles' surfaces and attachments (R44a's lane), the shoulder's attachments, the nerve's stations.
   - 3 are genuine disagreements, group (c): the MCL's anterior bundle never meets the mean humerus (2 tests), and Callaway's cut-bundle laxity at 120°.
   - The re-fits add 2 measured failures, both (c):
     - Kahmann's T4k share falls to 21 %, against 39–75 %;
     - the olecranon's stop meets at straight, not beyond −0.8°.
   - On the variant, `vanroy2005`'s carrying angle (11.8°) and Bottlang (86.9°) both pass. The committed model fails both.
4. **Fault pass found and corrected (section 4).** `real_elbow_seating::flexion_axis_against_the_humeral_shaft_bottlang` passed the atlas's varus axis only because it read the lateral angle. It is now an ignored, honest failure on the committed model, and it passes on the mean bones. The other candidates are listed, not yet confirmed.
5. **Not run, as the brief asks:** the long tissue curl and the tissue rebuild. Section 6 lists what they need.

## 1. The re-fits

How the fits read the mean bones (`tools/research/ownmesh4/README.md`):
- The variant's build writes the mean radius, ulna and humerus, and the carried landmarks, in the atlas's axes as fit inputs (`crates/arm_builder/src/mean_bones.rs`, `write_fit_inputs`).
  - `world`: as placed, unseated.
  - `hand`: pulled back by the hand's rigid move onto the mean radius. This is the frame in which the builder seats the atlas carpus.
- With `KENOMA_BONES` set, the shared readers of the joint rounds (`r14/atlas_obj.py`, `jr9/forearm_paths.py`, `jr17/geometry.py`) read those bones. Every model file is read from, and written to, the variant's build directory (`ownmesh4/variant_bones.py`). Unset, nothing changes.

| Fit | Committed rule (script) | On the atlas (committed) | On the mean bones (variant) |
|---|---|---|---|
| Shoulder seat | R18c's glenoid patch; median bone gap to the head's sphere = measured combined cartilage (`atlas_map.rs`, new; stage 3 had used the radius difference, constructed) | atlas as drawn: median gap 3.37 mm (R18c 3.4) | 3.10 mm (derived: `carlson2023` and `schleich2017` pooled by subject, sexes equal). The head moved 1.25 mm out of the glenoid, 1.89 mm in all (stage 3: 2.01) |
| Joint fit | `jr15/joint_fit.py`, 14 candidates, AIC; CT wrists carried onto the radius (`ct_relations.py`) | c 3.91, dr 2.34, dv 0.81, o 3.56 mm; carpus | AIC: everything (c 8.47, L −5.59, p −3.09, dr 1.05, dv −0.60 mm), 76.4, driven by Doornberg (section 2). Without that relation: the carpus alone, 70.1. Built: the carpus alone (89.0 with the relation) |
| Carpal seat | `write_seating.py`, then carpus round 7's pisiform, then the thumb ray carried (H2l) | 15 of 17 spaces inside; hand 4.77 mm from the atlas | 15 of 17 inside (Trapezium–Trapezoid 0.21 against 0.12–0.20, Capitate–Hamate 0.37 against 0.07–0.29); hand 5.35 mm; pisiform moved 2.15 mm distal, 0.45 ulnar, 0.19 palmar |
| DRUJ contact | `jr17/druj_contact.py` | seat radius 7.67 mm (rms 0.48); clearance 2.22 mm | seat radius 7.77 mm (rms 0.19; `li2026druj` 8.3, 6.45–11); notch 75.2 mm²; clearance 1.70 mm; bone space −0.42 to +0.80 mm through the range |
| Forearm axis's distal point | `jr17/druj_axis.py` (matsuki2010 offset and translation, the contact's spread) | 0.65 dorsal, 0.5 radial; misfit 37 → 13 | 0.15 dorsal, 0.0 radial; misfit 26.85 → 13.96 (offset −2.5 SD, translation 2.96 mm, spread 1.22 mm). The script's Gauss-Newton steps diverge here (26.85 → 43.08), so its own 1 mm grid and a 0.25 mm scan were used (`druj_axis_scan.py`). After the rebuild the scan's least is at no move |
| Olecranon stop | `jr17/olecranon_contact.py` | bone meets at −4.65°, cartilage at −1.58°; tip sphere 3.20 mm | With the 8 mm tip region the rule finds no meeting: the olecranon's lateral side stands 0.36–0.83 mm from the humerus from 60° down to 15°, and inside it from about 12° (`out_olecranon_contact_mean_reach8.txt`). With the region narrowed to 3 mm (`--tip-reach 2`, constructed): bone meets at −1.62°, cartilage at +2.12°; tip sphere 5.81 mm (rms 0.20); fossa patch 302 mm² |
| Membrane levels and restraints | `jr10/forearm_paths.py`, `jr11/forearm_restraints.py` | crests 4–10 mm apart at the band | crests 4.8 and 9.1 mm apart; ulnar ends moved 7.1 and 7.7 mm for 21°; the three restraints 18.5–19.7° to the axis |
| Joint round 8's flank | fitted by the builder past the lateral crest (`elbow.rs`); read by `jr8/model_flank.py` | 5 mm past the crest: 13–14 mm behind, 6.4–6.7 mm in front, against 7.45 mm | 5 mm past the constructed crest: 15.8 mm behind, 9.0–9.6 in front, against 11.09 mm. The bone climbs 4.7 mm behind and falls 1.5–2.1 mm in front: the same pattern as the atlas and the MULTIS humeri. The round-8 tests' thresholds (5 mm, 4–6 mm widening) were set on the atlas |
| Rig fit (radial play's head) | `jr16/rig_fit.py grid`, then joint round 17's scan, on test binaries built with the variant's files (`rig_fits.sh`) | 1.12 mm, −25°; misfit 44.19 | **0.60 mm, −45°**; misfit 425.91 (1.12 mm, −25°: 434.27). Kim's T5m passes: 1.22 / 1.34 mm, against 2.04 / 2.13 at 1.12. A fixed 400 is Solitro's cut-anterior-bundle rig, which finds no balance at any setting (section 3, group c) |

**The re-fitted elbow-spec values** (`fits/elbow-spec.toml`) are set in the variant's copy of `elbow-spec.toml`: the axis's distal point and the play's head. The builder refuses a key the committed specification lacks.

**Order.** Each step used the previous step's build. Changing the axis changes the seat's radius slide, so the contacts were fitted again on the new axis.

## 2. The joint fit on the mean bones

`out_joint_fit_mean.txt`. The relations are as committed: the three CT wrists were carried onto the mean radius by carpus round 1's registration (scales 1.149, 1.055, 1.069, against 1.041, 0.963, 0.966 on the atlas).

| Candidate | Misfit | Unknowns | AIC |
|---|---|---|---|
| None | 107.3 | 0 | 107.3 |
| Carpus | 41.0 | 24 | 89.0 |
| Seat the ulnar head + carpus | 37.3 | 26 | 89.3 |
| Shorten the ulna + carpus | 39.6 | 25 | 89.6 |
| Re-place the radius + carpus | 30.3 | 25 | 80.3 |
| Everything (c, L, p, dr, dv + carpus) | 18.4 | 29 | **76.4** |
| Olecranon candidates (o) | 36.9–37.2 | 28–29 | 93.2–94.9 |

- Every candidate keeps the Doornberg residual at −4.4 SD unless it moves the radius. "Everything" brings it to −0.2 SD.
- In doing so it shortens the radius 5.6 mm and the ulna 8.5 mm. Ulna − radius goes to 14.84 mm (−0.7 SD), and the coronoid sits 2.55 SD from the nine donors' own reading.
- The builder cannot build L or p (`write_seating.py` refuses), and the change would move measured bones off their own measurement.
- **Sensitivity** `--without head_coronoid` (`out_joint_fit_mean_without_doornberg.txt`): AIC chooses the carpus alone (70.1). Seating the ulnar head adds 2 unknowns for 3.7 of misfit (70.4). Shortening the ulna and extending the olecranon do not pay.
- So on the mean bones the atlas ulna's three corrections are not needed, and the ulnar-head seat is a near tie.

**Built** (the carpus alone, `out_joint_fit_mean_carpus.txt`):
- the DRUJ space 0.41 mm by the fit's sample (+1.9 SD), 0.38 mm by the closest surface;
- the ulnar head on the radius −1.2 / +0.8 / +0.5 SD (the atlas's corrections applied to the mean bones would give −5.1 / +2.5 / −2.7);
- variance −0.84 mm (+0.2);
- lunate–radius 1.32 and lunate–ulna 4.16 mm (+0.5 each);
- styloid −1.0 SD;
- Doornberg −4.4 SD (reported, section 3).

## 3. The variant's tests, sorted

`tools/research/ownmesh3/variant_tests.sh`, run before and again after the final base merge (`7b39dec5`), with the same changed outcomes both times. Results: `out_test_changes.txt` (after the merge), messages in `out_variant_failures.txt`.
- Committed run after the merge: 1,515 passed, 38 failed (the base's: the 36 of stage 3, less H2q's two hand fixes, plus lane S1's three tissue failures, which its report lists), 131 ignored.
- Variant: 1,442 passed, 111 failed, 131 ignored.

The groups:
- **(a)** fixed by a re-fit;
- **(b)** caused by atlas geometry carried onto the mean bones: attachment sites and the muscle surfaces whose wraps set the paths (R44a's lane covers the elbow-crossing muscles; some below lie outside it);
- **(c)** a genuine disagreement.

| # | Measured check (stage 3's 22) | Variant reads now | Group | Why |
|---|---|---|---|---|
| 1 | `atlas_arm` Murray, biceps lever peak | 104° (80–93°) | b | R44a: the insertion is where measured; a straight line peaks at 92°. The path's wrap radii come from the warped atlas surface. |
| 2 | `atlas_arm` Holzbaur elbow strength | extension 0.82 | b | Triceps and anconeus paths carried. The build report puts the medial head's insertion 8.8 mm inside the mean ulna; R44a puts the triceps footprint centre about 20 mm from the tip, against 13.6–16.5 carried. |
| 3 | `atlas_forearm` forearm-rotation moment arms | biceps at 30°: −12.4 mm (−8.7 to −6.6) | b | Biceps insertion turned about the tuberosity by the map (R44a item 2) |
| 4 | `atlas_forearm` wrist moment arms | APL deviation 2.77, now also ECU and APL flexion (stage 3: APL deviation only) | b (judgement) | Forearm muscle surfaces carried by the blend, and the atlas-sized carpus on the larger mean radius. The carpal re-fit moved the hand 0.6 mm more and added two entries. APL is outside R44a's scope. |
| 5 | `atlas_forearm` fibre lengths | −2.3 SD at 0° | b | Slack lengths follow the carried paths |
| 6 | `atlas_forearm` acts as anatomy says | anconeus at 0°: −19.8 mm | b | Anconeus origin 9 mm proximal (R44a) |
| 7 | `atlas_forearm` three extensors at 90° | ECRB 14.5 mm | b | Lateral extensors' origins 10–19 mm posterior (R44a item 4) |
| 8 | `atlas_shoulder` Ackland | 9 flexion entries | b (judgement; outside R44a) | The cuff, pectoralis and latissimus insertions carried onto the larger humerus. The shoulder seat re-fit did not change them. |
| 9 | `atlas_shoulder` Holzbaur shoulder strength | adduction 1.11 | b (judgement; outside R44a) | As 8 |
| 10 | `atlas_shoulder` fibre lengths with the moving girdle | supraspinatus out of reach | b (judgement; outside R44a) | As 8 |
| 11 | `atlas_shoulder` capsule only at the ends | posterior IGHL 10.5 mid-range | b (judgement; outside R44a) | Capsule lines' humeral ends carried; head 24.35 against 22.93 mm |
| 12 | `atlas_shoulder` held kilogram to a target | ECRB 0.10 against 0.12 | b | ECRB's path |
| 13 | `atlas_shoulder` stretching tendons | (0.747, 1.074) | b (judgement) | Slack lengths of the carried paths |
| 14 | `atlas_shoulder` tendons at slack length | ended 2.05° after the merge (2.61° before; stage 3: 6.62°) | b (judgement) | As 13 |
| 15 | `real_elbow` valgus–varus laxity at 120° | Callaway's cut-bundle gain | c | The MCL's anterior bundle, placed by LG1's measured rules on the mean bones (not carried), never meets the humerus (as 22). |
| 16 | `real_elbow_round19` rests where living elbows do | **passes** | **a** | No rest was found with the carried contacts. With the re-fitted DRUJ, olecranon and axis it rests (ablation: carried contacts and committed axis, still no rest). |
| 17 | `real_elbow_round19` stiffness about the rest | 1.756 N·m/rad against 1.06 ± 0.34 (stage 3: no rest) | b (judgement) | Now measurable. Passive muscle stiffness follows the carried paths' slack lengths. |
| 18 | `real_elbow_seating` Bottlang | **passes, 86.9°**, read medially | test fault | Section 4. The committed atlas fails (91.5°); now ignored there. |
| 19 | `nerves` ulnar strain above the tunnel | 4.94 % (6.7–11.9) | b (judgement; outside R44a) | The nerve's stations and the groove are carried by the blend, not re-fitted. NV4's turn radius is not measured either (`accuracy/disagreements.md`). |
| 20 | `nerves` corrected landmarks | FDS arcade not 75 mm from the epicondyle | b (judgement; outside R44a) | A carried landmark on a longer forearm |
| 21 | `carpus_round2` forms of the wrist | ECU's path inside a wrap | b | ECU's carried path against the wrist's wraps |
| 22 | `ligament_solids` every contact point takes part | MCL anterior bundle never meets the humerus | c | As 15. A ligament-geometry question for the ligament lane, not an attachment carried from the atlas |

**New measured failures from the re-fits** (both c):
- **`real_elbow_round9::t4k_radial_share_in_kahmanns_potted_rig`**: 21 % against 39–75 % (stage 3 passed).
  - Ablation: with the carried contacts and the committed axis it reads 39.0 %, failing by rounding.
  - So the re-fitted forearm axis (Matsuki's relations by joint round 17's rule) and Kahmann's rig disagree on the mean bones. No play setting reaches it (20–36 % over the whole grid).
- **`real_elbow_round17::the_olecranon_meets_its_fossa...`**: the stop carries force at +0.0°, against beyond −0.8° and `cdc-normal-rom` 3.85 ± 4.85°. It also fails with the stage-3 carried sphere.
  - The mean olecranon is +0.4 SD of the donors.
  - (judgement) The averaged humerus's fossa is shallower than a donor's, as averaging blunted the styloid. This is not an attachment question.

**Others newly failing on the variant, not measured comparisons:**
- `real_elbow_round4::the_seated_definition_carries_the_default_play...` expects joint round 17's play (internal);
- `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_the_moving_girdle`: 0.18° short of the pose, a tolerance window;
- `arm_catchup::the_rhythm_is_near_the_measured_ratio_and_the_capsule_is_silent_mid_range`: the capsule's torque mid-range, as 11.

**Passing on the variant only:**
- `carpus_round4` Loren's ECU lever (as in stage 3);
- the ignored `real_elbow_seating::carrying_angle_against_van_roy` (seated 11.8°, men 11.6 ± 3.2°);
- Bottlang (86.9°).

Delp's wrist-deviation strength, which stage 3's variant passed, fails again, as it does on the committed model.

**Not judged against a measurement:** the remaining changed outcomes are the chapters' and labs' quotes, the atlas-specific internal checks, and the tests that read the atlas OBJs or the committed tissue (stage 3 section 5). They are unchanged in kind.

## 4. Fault passes on the committed model

1. **Bottlang's flexion axis** (`bottlang2000`, 86.1 ± 2.5°, n 7). Confirmed and corrected.
   - The test took the angle from the lateral-positive axis, so it read the lateral angle. Its comment said medial.
   - Bottlang's 86.1° (humerus) and 85.4° (ulna) are both acute. Their complements add to about 8.5° of valgus, a carrying angle, which only the medial reading of a valgus axis gives.
   - Read medially, the atlas reads 91.5° (seated 91.4°). That is a varus axis, +2.2 SD, and fails.
   - The mean bones read 86.9°, which passes.
   - The test is now `#[ignore = "fails ..."]` on the committed model, as the carrying-angle test already was. This is the 0.3° carrying angle's own fault pass.
2. **Suspected, not confirmed** (the helper's survey, checked against the code but not ablated):
   - `nerves::ulnar_strain_proximal_to_the_cubital_tunnel` (committed 6.84 %, 0.14 % inside the band; the turn's radius is not measured);
   - `real_elbow_round17` olecranon (it passes at −5.2° only after the atlas's olecranon was extended; the coronoid is still +3.8 SD);
   - `real_elbow` laxity (the joint gap was chosen against Liu, so it is not an independent check).
   - The carrying angle is otherwise asserted only by the ignored van Roy test.

## 5. What changed in the code and files

- `crates/bone_shape/src/bin/atlas_map.rs`: the measured shoulder seat. The stage-3 files are regenerated, and `atlas_map --check` passes.
- `crates/arm_builder/src/mean_bones.rs`, `variants.rs`, `atlas.rs`:
  - the variant writes its fit inputs;
  - it takes `fits/` contact files (seat-checked) and `fits/elbow-spec.toml` values;
  - its build report lists what was re-fitted.
- `models/arm/variants.toml`: `mean-bones` reads `fits/carpus_seating.json`.
- `crates/biomech_arm/tests/real_elbow_seating.rs`: Bottlang read medially, ignored as a failure.
- The joint rounds' scripts take `KENOMA_BONES`. New options:
  - `--relations`, `--out` and `--without` (`joint_fit.py`, `ct_relations.py`);
  - `--seat-in`, `--seat-out` and `--out` (`cr7`);
  - `--variant-seat` (`h2k`);
  - `--tip-reach` (`olecranon_frame.py`).
  - `jr17/geometry.samples` splits one level less on the mean bones, to keep the atlas's sample density (0.4 against 0.6 mm).
  - Every committed output reproduces unchanged without `KENOMA_BONES`.
- `book/src/joints/fitting-to-ct.md`: the fit on the mean bones.

## 6. What the tissue rebuild and the long curl would need (not run)

1. **The variant's tissue:** `tissue.json` and `tissue-forearm.json` built on the variant's `arm.json`, with the mean bones as the bone surfaces. The bodies would come from the atlas muscle surfaces carried by the blend, or better, from R44a's measured attachments once the line model takes them.
2. **The tissue's own fits** on those bodies: the binding reach, the origin patches and the forearm tissue's bone contact (tissue lane S1's files; not touched here).
3. **The long tissue curl** (`tissue_*` ignored tests, the recorded curl), and the nerve bed's tissue test (`nerves::the_bed_moves_with_the_tissue...`).
4. **Disk and time:** a tissue build plus one long curl, as the tissue lane runs them.

## 7. Next

1. R44a's build lane, for group (b) at the elbow:
   - path wraps from measured geometry, not the warped surfaces;
   - the lateral extensors' and anconeus's origins;
   - the biceps insertion's turn.
2. Extend the same work to the shoulder's insertions and the capsule's humeral ends (items 8–11), and carry the nerve's stations by a measured rule (19–20).
3. The ligament lane: the MCL's anterior bundle on the mean humerus (15, 22, and Solitro's cut-bundle rig).
4. The olecranon fossa of the mean humerus against measured fossa depths (`haque2024` gives width and height only). T4k against the re-fitted axis.
5. The owner: whether Doornberg's relation should keep its weight in the joint fit while the nine donors contradict it (section 2).

## 8. Checks run

**After the last base merge (`c894a67f`: hand round H2r, soft-tissue rounds ST2/ST3), the variant does not build.** `KENOMA_VARIANTS=mean-bones arm_builder --variants` stops with `specification: a path point lies inside the wrapping obstacle`.
- The committed model builds, and `arm_builder --check` passes.
- Setting the long finger flexors' new `[operating]` poses back to `middle` does not cure it, so the cause is elsewhere in that merge. It is not located; the error names no muscle.
- Everything in sections 1–3 was measured on the base at `7b39dec5`, and the re-fits are unchanged by the merge.
- The variant's last workspace run, made with that build's files, is not valid for the merged base and is not quoted.

- Workspace tests (measure profile, committed model):
  - after the last base merge (`c894a67f`): 1,530 passed, 41 failed, 137 ignored;
  - after the merge at `7b39dec5`: 1,515 / 38 / 131;
  - before the merges: 1,507 / 36 / 130.
  - Every failure is the base's. The three new ones after `c894a67f` are those H2r and ST2/ST3 report: the retinacula's wrist levers, the two held-tendon pulley checks, and T-F3's fat compliance. Wrist strength now passes on the base.
- `cargo clippy --profile measure --workspace --all-targets`: see the ledger.
- `arm_builder --check` passes before and after the merge: the committed model is unchanged.
- `atlas_map --check`: all 7 files identical, by the documented command (`cargo run --profile measure -p bone_shape --bin atlas_map`). Built together with `arm_builder` in one cargo invocation, the binary reads differently in the last digits. Feature unification changes its floating point, so build it alone.
- `collect_fits.py --check`: the committed re-fits match the variant's build.
- `python3 tools/book/sources.py check`: 2,541 sources ok. `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched. The long tissue curl not run (section 6).
- **Timing** (45 W, other lanes running, indicative only):
  - the joint fit, 14 candidates on 8 workers, about 45 min;
  - the DRUJ contact about 20 min, the olecranon stop about 15 min;
  - the rig grid, 54 evaluations, about 15 min;
  - each workspace run about 25 min.

## Sources

No new registry entries. Used:
- `carlson2023` and `schleich2017` (the joint space; `reference/joints/cartilage.csv`);
- `bottlang2000`, `vanroy2005`;
- the joint rounds' sources as their scripts cite them (`andreassen2026data`, `matsuki2010`, `li2026druj`, `miyamura2020`, `miyamura2019`, `cdc-normal-rom`, `kim2011`, `smithson2021`, `kahmann2023`, `roth2021`, `solitro2021`, `biewener2019`, `akhbari2019`, `moore2007`, `doornberg2006`, `vanriet2007`, `hong2021`, `waris2023uv`);
- `multis-simtk` and `bodyparts3d-2009`.
