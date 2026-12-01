# Own-mesh stage 4b: the variant builds again; R44a's measured attachments in the variant and the default; elbow surfaces from the bone

Written on 2026-11-30 by the own-mesh lane, on branch `worktree-agent-a07d27e4972e33205` (fast-forwarded to `feature/accurate-arm-baseline` at `0d56f2bf`, stage 4a merged). CPU limit 45 W, other lanes running, so wall times are indicative only. No helper was used.

**Labels.**
- **Measured** marks a value used as a source prints it.
- **Derived** marks a value computed from sourced values by a stated rule.
- **Constructed** marks a rule chosen here.
- **Judged** marks a reading of the evidence.
- Numbers are from the committed build reports (`models/arm/build-report.md`, `models/arm/variants/mean-bones/build-report.md`), the probe `crates/biomech_arm/examples/elbow_levers.rs`, and three workspace runs: base, committed and variant (section 5).

## Summary

1. **The variant builds again (step 0).**
   - The builder's wrap error now names the muscle, the pose, the span's two points and every surface on the span, with each point's distance from the surface's axis or centre.
   - **Cause:** hand round H2r keeps a wrist cylinder that has a cam on the radius (`biomech_arm::carpus::carry_wraps`). The builder still sized that cylinder to clear the path's points as the proximal carpal row would carry it.
   - On the mean bones, FDS's carpal-tunnel point came 0.14 mm inside the radius-borne cylinder (11.60 mm from its axis, radius 11.74) at full ulnar deviation with the wrist extended.
   - **Fix (mapping):** the cylinder is now sized for the body that carries it. No point was deleted.
   - On the committed model FDS's cylinder goes from 11.2 to 11.6 mm and FDP's from 8.4 to 8.7 mm. The cams were refitted to the same measured levers (`rolecki1978`).
2. **R44a's pooled table is applied by the bone's landmarks (steps 1 and 3).** A new builder rule (`crates/arm_builder/src/sites.rs`) places a muscle end by own-mesh stage 1's landmarks in R44a's frames. The same rule runs on the atlas bones (the default) and the mean bones (the variant). The sites are:
   - the origins of ECRL, ECRB, ED, EDM, ECU and anconeus on `bernholt2020`'s footprints;
   - pronator teres's humeral origin at `frangiamore2018`'s centre;
   - triceps long and lateral 19.9 mm from the olecranon's tip;
   - the biceps insertion 34 mm distal to the radial head's top centre and −144° from the radial styloid;
   - brachialis unchanged: its point stands for the line of action (section 2).
   - **Bernholt's and Frangiamore's arms were all men's.** With the sexes weighted equally the female half is missing; this is recorded in each site's `subjects`, not filled.
3. **The biceps's late peak is not set by the wraps (step 2).** With every elbow and radius surface taken off the biceps, its peak moves by at most 3°.
   - On the variant it peaks at 104° with the atlas insertion and 109° with the measured one, with the forearm in neutral as Murray measured.
   - With the forearm palm up (the drawn posture R44a used) it peaks at 92°.
   - The late peak comes from the straight line to an insertion that turns behind the radius as the forearm turns to neutral. R44a's 92° was read in the drawn, supinated posture, and with the atlas's 12° reference angle where the mean bones' is 7.8°.
   - **Surfaces re-sized from the bone:** on bones other than the atlas's, each elbow surface without a measured layer is now the humerus's surface plus the atlas's own layer over its own bone (constructed), not the atlas muscle surface carried by the map. The variant's triceps long surface goes from 29.6 to 24.4 mm.
   - **The radius's shaft cylinder now ends where it would enter the elbow's cylinder of the same path,** as the humerus's shaft ends below the ball. Overlapping, the two left the measured biceps with no path at mid-flexion in pronation.
4. **The default model now carries the measured sites, and some checks it passed now fail (step 3).** Research beats the atlas. Adopting the sites changed 25 test outcomes from pass to fail and 1 from fail to pass (section 5). The measured comparisons that now fail are:
   - **Murray's biceps peak:** 105° against 80–93° + 10°. A fault pass: it passed at 99° only because the insertion sat 44° round the radius from its measured place, on a radius whose tuberosity is turned 80° from every measured one.
   - **ECRL's peak:** 25.6 mm against 26–45 mm. It is in the same test, after the biceps.
   - **Holzbaur's elbow extension strength:** 0.81 against the window.
   - **Holzbaur's wrist extension strength:** 0.43 of measured. ECRB's measured origin no longer shortens it as the elbow bends.
     - `lieber1997acta` measured ECRB lengthening through 90° of elbow flexion (3.34 to 3.81 µm), so the base's shortening ECRB contradicted that measurement (judged a fault pass).
     - On the mean bones, with the same sites, the check passes, so the atlas's forearm also takes part (section 5).
   - **The relaxed elbow's rest:** 51.2° against `wiegner1986`'s 73 ± 10° (−2.18 SD).
   - The rest are chapter and lab quotes, internal windows and a qualitative check from Gray (section 5). **None was loosened or re-pinned here** (section 6).
   - **Pronator teres now peaks inside Murray's range in size and angle:** 18.8 mm at 101°, against 17 (13–20) mm at 94–113°. Before, it peaked at 15.9 mm at 69°.
5. **The variant's tests (step 4):** section 4.
6. **The tissue:** the builder rebuilt `tissue.json` and `tissue-forearm.json` from the changed line paths. The long curl was not run; section 7 lists what its re-record needs (tissue round 22 is told through the queue).

## 1. Step 0: why the variant stopped

**What changed between `7b39dec5` and `c894a67f`.** Hand round H2r added cams to the held wrist cylinders of FDS (both heads) and FDP, from `rolecki1978`'s measured levers. It also changed `biomech_arm::carpus::carry_wraps` so that a cylinder with a cam stays on the radius. Before, the cylinder moved onto the proximal row, so that the cam's angle would not follow wrist deviation.

**The fault.** `muscles.rs` sized every wrist cylinder in series to clear the path's points as the proximal row carries it (`carrier = PROXIMAL_ROW`). A cam-carrying cylinder ends on the radius, where the hand's point turns about it with both wrist coordinates. On the atlas the margin held. On the mean bones the clearance grid's pose put FDS's retinaculum point 0.14 mm inside:
- elbow −0.8°, forearm pronation −85°, wrist extension 23.7°, ulnar deviation 40°;
- 11.60 mm from the axis, against a radius of 11.74 mm.

The new error message says exactly this. **Fix:** `carrier = "radius"` when the wrap has measured `levers`.

**Committed effect:**
- FDS 11.2 → 11.6 mm, FDP 8.4 → 8.7 mm.
- Cam share 0.899 → 0.932 (FDS), 1.018 → 1.042 (FDP); the levers still reach the measured 14.9/10.3 and 14.8/9.3 mm.
- FDS slack length 294.7 → 294.8 mm.
- `tendons_held_by_the_retinacula_keep_their_wrist_moment_arms` fails on the base already (H2r's held-tendon window).

## 2. The measured sites

**Landmarks** (`spec.toml` `[sites]`): `models/imaging/multis-invitro/shape/stage3/atlas_map.json`, the `atlas` column on the default model and the `mean` column on the variant. Stage 1's rules measured both sets of bones alike, so R44a's frames are the same on either. The committed ulna's landmarks move with the ulna as built (joint rounds 13 and 16).

**Placing rules** (constructed; `sites.rs`, `SiteFrame`):
- **humerus:** an epicondyle plus offsets, put on the bone's nearest point;
- **radius:** a level and a bearing, R44a's rule: the surface point within 6° of the bearing furthest from the 2 mm slice's centroid;
- **olecranon:** the ulna's surface point at the measured distance from the tip nearest the atlas contact centre (the attachment slid over the bone).

| Muscle end | Site (R44a section 3) | Label; subjects | Default model: moved from the atlas contact centre | Variant: moved from the carried contact centre |
|---|---|---|---|---|
| ECRL origin | EL + 20.5 proximal, 1.35 anterior, −11.1 lateral (midpoint of Bernholt's extremes) | constructed from measured; 10 M | 9.8 mm (put 3.3 mm onto the bone) | 7.8 mm (5.2) |
| ECRB origin | EL − 10.3, 11.85, −2.3 | as ECRL | 26.5 mm (2.4) | 25.0 mm (2.2) |
| ED origin | EL − 6.0, 3.15, −2.45 (EDC with EDM) | as ECRL | 14.7 mm | 15.6 mm |
| EDM origin | as ED (not measured apart) | as ECRL | 12.7 mm | 14.2 mm |
| ECU origin | EL − 11.15, 2.65, −2.75 | as ECRL | 18.3 mm (2.0) | 18.7 mm |
| Anconeus origin | EL − 9.4, −6.8, −18.45 | as ECRL | 13.2 mm | 10.3 mm |
| Pronator teres origin | EM + 9.4, 2.4, 7.4 (`frangiamore2018` centre) | measured; 10 M, 54 y | 16.1 mm (from the `from_axis` point) | 17.0 mm |
| Triceps long insertion | 19.9 mm from the olecranon tip | derived (pooled n 128: 82 elbows of 20 M 21 F not split; 46 sex not reported) | 3.8 mm (atlas centre 16.2 mm from the built tip) | 5.6 mm (13.8 from the tip) |
| Triceps lateral insertion | as long | as long | 2.1 mm (17.9 from the tip) | 2.8 mm (16.6) |
| Biceps insertion (both heads) | 34 mm distal, −144° from RS | derived; distance 16 M 2 F (not split), bearing 50 radii sex not reported (abstracts) | 7.1 mm; placed at −139.7° | 3.9 mm; placed at −148.0° |

**Kept as they were** (R44a):
- **Brachialis's point:** it stands for the line of action, and Murray's lever puts it 16 mm from the coronoid tip, where it is.
- **Binding the body over its measured footprint** (11.1–41.2 mm from the coronoid tip, 224.5 mm²) is a tissue change. The variant has no tissue of its own yet (stage 4a section 6). It is listed for the variant's tissue build.
- **Triceps medial head** (12.4 mm on the atlas, inside the measured deep footprint 7.4–12.9 mm);
- **the common flexors** (within 3 mm of Frangiamore's centre);
- **brachioradialis** (inside Gray's span).

**Removed:** pronator teres's `from_axis` band (carpus round 3, Murray's regression). Its register entry is replaced by the site's.

**Registered here** (lead's decision on R44a), `reference/sources/ownmesh-stage4b.toml`:
- `vymazalova2015` (full; 68 limbs, 40 women's and 28 men's; septal origin 70.6 %, 28.4 ± 11.4 mm wide);
- `mistry2021` (abstract through DOAJ; R13a read the full text; CC BY-NC-ND, facts only; the publisher's DOI does not resolve).

## 3. Step 2: what sets the biceps's late peak, and the surfaces re-sized

**Ablation** (the probe on copies of `arm.json` with surfaces taken off; peak over 20–120°, Murray's rule):

| Model | Forearm | As built | No elbow cylinder | No radius shaft | Neither |
|---|---|---|---|---|---|
| Atlas, atlas insertion (base) | neutral | 99° (46.1 mm) | 99° | 99° | — |
| Variant, carried insertion (stage 4a) | neutral | 104° (47.4 mm) | 104° | 103° | 103° |
| Variant, carried insertion | 40° towards palm up | 95° | — | — | — |
| Atlas, measured insertion (default now) | neutral | 105° (48.3 mm) | — | 102° | — |
| Atlas, measured insertion | palm up | 95° | — | 95° | — |
| Variant, measured insertion | neutral | 109° (47.2 mm) | 109° | 106° | — |
| Variant, measured insertion | palm up | 92° | — | 92° | — |

- **Neither the elbow cylinder nor the shaft sets the peak.** The elbow cylinder never changes it (the path has left it well before 80°). The shaft cylinder delays it by 3° at most.
- **R44a's straight line gave 92°** because it was read in the drawn posture: the forearm palm up, at −78.2° in the model's coordinate. It also used the atlas's elbow reference angle (12.0°) on the mean bones, whose reference is 7.8°.
- **In Murray's posture** (forearm neutral) the line to the measured insertion peaks at 105–109°. The insertion turns 78° about the forearm's axis, behind the radius, so its lever arm turns too.
- **(judged)** In a living arm the tendon wraps round the radius there, so its line leaves the bone at the front. The model's shaft cylinder should give that, and does not: it moves the peak the wrong way, later by 3°.
- **The next item for the biceps:** the shaft cylinder's winding sense and the side it is passed on, now that the insertion is measured.

**Overlap of the radius shaft with the elbow cylinder.**
- The shaft cylinder reached the whole bone: on the variant, 35 mm above the insertion to the radial head's top.
- The elbow cylinder (radius 16 mm about the flexion axis) took in that continuation.
- With the measured insertion, the turn onto the elbow cylinder fell inside the shaft in pronation from about 40° and near 30° of flexion: "a path point lies inside", or "did not settle".
- **Rule (constructed):** the radius's shaft ends where its surface would enter the elbow cylinder of the same path, as the humerus's ends below the shoulder's ball. On the radius the head lies in the joint, inside the annular ligament.
- **Effect:** the biceps shaft ends 28.5 mm (default; 34.5 before) and 19.8 mm (variant; 35.3 before) above the insertion. Every probed pose (forearm −85° to 77°, elbow 0–140°) then has a path.
- One clearance-grid pose of the variant's biceps short head still does not settle: shoulder flexion −66°, abduction 60°, rotation 58°, elbow 48°, pronation 23°. The clearance report now lists such poses instead of stopping.

**Elbow surfaces from the bone** (`atlas_layer_mm`, constructed).
- An elbow surface without a measured layer was sized from the atlas centreline where it crosses the joint line. On the mean bones that centreline is the atlas surface warped by the map.
- The atlas build now reports each such surface's layer over the humerus there:
  - biceps 6.7 mm;
  - brachioradialis 5.2;
  - pronator teres 4.8;
  - triceps long 12.0, lateral 10.3, medial 6.2.
  - ECRL's centreline lies inside the bone's reach, so it is left out.
- On other bones the surface is that bone's surface plus that layer. It is used only off the atlas, so the default model is unchanged by it (`arm_builder --check` passes).

| Variant surface | Humerus's surface (mean) | From the bone | Carried by the map (before) |
|---|---|---|---|
| biceps long (and short) | 10.0 mm | 16.7 mm | 16.1 mm |
| brachioradialis | 10.0 | 15.2 | 15.9 |
| pronator teres | 10.0 | 14.8 | 13.9 |
| triceps long | 12.4 | 24.4 | 29.6 |
| triceps lateral | 12.4 | 22.7 | 21.1 |
| triceps medial | 12.2 | 18.4 | 20.2 |

Brachialis keeps its interim lever (15.6 mm, owner-approved). Its layer, measured on the MULTIS MRI, gives 15.4 mm on the mean humerus.

**Triceps long head on the variant.**
- Its lever is now 24.4 mm on the cylinder from 50°.
- Near extension the line from the farther insertion clears the cylinder: 29.3–30.1 mm at 0–20°.
- Murray's peak (20–120°) reads 29.3 mm, against 18–28.
- On the default model it reads 24.5 mm (on the cylinder throughout), inside.

## 4. The variant's tests

`tools/research/ownmesh3/variant_tests.sh --workspace`, against this branch's default run:
- default: 1,505 passed, 66 failed, 138 ignored;
- variant: 1,457 passed, 114 failed, 138 ignored.
- 54 outcomes differ, 3 of them in the variant's favour:
  - Holzbaur's wrist strength;
  - Loren's ECU lever;
  - Bottlang's axis, 86.9° (ignored on the default as a failure since stage 4a).

**Stage 4a's 17 atlas-carried failures, re-classified:**
- **a:** fixed;
- **b:** still carried atlas geometry;
- **b-out:** carried, outside R44a's scope;
- **c:** a disagreement with measured anatomy now on the variant;
- **m:** a model-own window.

| # | Check | Stage 4a | Now (variant) | Class | Why |
|---|---|---|---|---|---|
| 1 | Murray biceps peak | 104° | 109° | c (judged) | Not the wraps (section 3). The line to the measured insertion, which turns behind the radius in neutral. The default fails too (105°): a fault pass made honest |
| 2 | Holzbaur elbow extension | 0.82 | 0.81 | c | The same on the default (0.81) with the measured triceps insertions. Not carried geometry; the cause is not located (the triceps' operating rule and levers) |
| 3 | Forearm-rotation levers | biceps at 30° −12.4 mm | −12.8 mm (−6.6 to −8.7) | c (judged) | The insertion is measured and the shaft is the mean radius's own (10.1 mm against the atlas's 6.3). The default, with the same rule, passes |
| 4 | Wrist moment arms | APL deviation, ECU and APL flexion | the same three | b-out | APL's and ECU's wrist paths against the wrist's surfaces |
| 5 | Fibre lengths (forearm) | −2.3 SD at 0° | −2.0 SD | b (judged) | Slack lengths of the carried paths |
| 6 | Anconeus acts as anatomy says | −19.8 mm at 0° | **passes** | **a** | The origin on Bernholt's footprint |
| 7 | Three extensors at 90° | ECRB 14.5 mm | ECRB flexes straight, +3.4 mm | c | Bernholt's origin against Gray's "assist extension" near straight. At 90° all three now extend. The default fails the same way |
| 8 | Ackland shoulder levers | 9 flexion entries | the same | b-out | The cuff, pectoralis and latissimus insertions carried onto the larger humerus |
| 9 | Holzbaur shoulder strength | adduction 1.11 | 1.11 | b-out | As 8 |
| 10 | Shoulder fibre lengths | supraspinatus | supraspinatus | b-out | As 8 |
| 11 | Capsule only at the ends | posterior IGHL 10.5 | 10.49 | b-out | The capsule's humeral ends carried |
| 12 | Held kilogram to a target | ECRB 0.10 / 0.12 | the energy balance, as on the default | m | Fails on the default too since 4b (ECRB's activation 0.08) |
| 13 | Held kilogram, stretching tendons | (0.747, 1.074) | the energy balance | m | As 12 |
| 14 | Tendons at slack length | 2.05° | −1.75° | m | As 12 (default −5.85°) |
| 17 | Stiffness about the rest | 1.756 N·m/rad | 1.749 (1.06 ± 0.34) | b (judged) | Passive slack lengths |
| 19 | Ulnar strain above the tunnel | 4.94 % | 4.94 % | b-out | The nerve's stations and groove carried |
| 20 | Corrected nerve landmarks | FDS arcade | fails | b-out | A carried landmark on a longer forearm |
| 21 | Forms of the wrist | ECU inside a wrap | the same (ECU `PointInside`) | b-out | ECU's carried path against the wrist's surfaces. ECRB's relaxed length at elbow 90° and wrist 80° is now printed beyond `persad2021`'s curve (l 1.446), as Lieber's lengthening implies |

**Others on the variant:**
- **The relaxed rest** now fails on the variant too: 52.5°, against 73 ± 10°. It passed in stage 4a. The measured sites lower it on both sets of bones.
- **Stage 4a's genuine (c) failures are unchanged:**
  - the MCL's anterior bundle (`every_contact_point…`, laxity at 120°);
  - T4k;
  - the olecranon stop.
- **Outside R44a's scope, next work:**
  - the shoulder's insertions and capsule (8–11);
  - the nerve's stations (19, 20);
  - the wrist paths of APL and ECU (4, 21).

## 5. The default model's tests

Base (`0d56f2bf` model files) against this branch's, both on this branch's code, measure profile:
- base: 1,529 passed, 42 failed, 138 ignored;
- this branch: 1,505 passed, 66 failed, 138 ignored.
- Changed outcomes: 25 pass → fail and 1 fail → pass.

**Measured comparisons, now failing:**

| Test | Now | Measured | Fault pass before? |
|---|---|---|---|
| `atlas_arm::elbow_moment_arms_compared_with_murray_2002` | biceps long 105° (short 103°); ECRL 25.6 mm | 80–93° (+10° allowed); ECRL 26–45 mm | **Yes, biceps:** it passed at 99° with the insertion at 100° from the styloid, on a radius whose tuberosity points 80° away from every measured one (R44a). ECRL: its origin is now on Bernholt's footprint; its peak falls 0.4 mm short |
| `atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007` | extension 0.81 | Holzbaur's men | Not judged: triceps long and lateral insert 2–4 mm further from the tip; their surfaces are capped by the insertion (24.5, 22.8 mm, from 21.8, 21.3), and their slack lengths follow `murray2000`'s rule |
| `atlas_forearm::wrist_strength_compared_with_each_man_of_holzbaur_2007` | extension 0.43 | Holzbaur's men | **Judged yes:** before, ECRB (and ED, ECU) shortened as the elbow bent (flexion levers up to +19 mm). `lieber1997acta` measured ECRB's sarcomeres lengthening from 3.34 to 3.81 µm through 90° of elbow flexion; with Bernholt's origin ECRB now lengthens a little (−7 to +5 mm levers), so at 90° it sits where Lieber found it, on the descending limb. On the mean bones with the same sites the check passes, so the atlas forearm takes part too |
| `real_elbow_round19::the_relaxed_elbow_rests_where_living_elbows_do` | 51.2° | 73 ± 10° (`wiegner1986`) | Not judged (passive pulls of the moved extensors and triceps) |

**Quotes, internal windows, and Gray:**
- Chapter and lab quotes: `arm.rs` (four), `arm_catchup.rs` (two), `arm_part.rs` (eight), `joints.rs`, `real_elbow.rs` (two). They quote the model's own numbers: the biceps lever at 30° (20.75 → 17.82 mm), strengths, the fit-to-person tables, the elbow peak table, and the real elbow's list of muscles that flex at 90°, to which pronator teres is added.
- **The weight curl (`arm.rs::weight_curl_gives_the_numbers_its_chapter_quotes`) cannot start:** at 0.02 s the muscles fall 7.8 N·m short of the chapter's weight. The biceps' lever near extension in supination fell (at 20°: 23.5 → 18.3 mm; 30°: 29.5 → 24.8 mm), because the measured insertion stays on the elbow cylinder longer.
- `atlas_shoulder` (three): ECRB's activation 0.08 against the pinned 0.10, a stray of 0.34 against the 0.42 window, and the held arm ending −5.85° off. Model-own windows.
- `atlas_forearm::three_forearm_extensors_bend_the_elbow_at_a_right_angle`:
  - Gray 1918 has the extensors assisting elbow extension. The base model had them flexing at 90°, a deviation the build report stated.
  - With Bernholt's origins, ECRB, ED and ECU now **extend** the elbow at 90° (−5.3, −1.0, −4.7 mm), as Gray says.
  - ECRB flexes near straight (+4.9 mm), against the test's "extends straight".
  - The 90° values the test pins (15.8, 4.2, 6.6 mm) are the base model's own.

**Fail → pass:** `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` (a base tissue failure; the line paths it reads changed).

## 6. Not done, and why

- **No quote or window was re-pinned.** Twenty-one of the 25 failures read the model's own numbers. Re-pinning them means rewriting the quoting chapters' numbers (the weight-curl chapter needs a new example weight or posture). That is a book-pass job, listed in `book-pass-numbers.md`, and it should follow the lead's decision on adopting the sites in the default.
- **No measured test was loosened.**
- The long tissue curl was not run (section 7).

## 7. The tissue and the curl re-record

- `tissue.json` and `tissue-forearm.json` are rebuilt by the builder from the changed line model. The changes are the tissue bodies' line-derived quantities:
  - biceps, pronator teres, ECRL and triceps tendon lengths and attachments;
  - ECRB's cap, 80.0 → 77.3 mm².
- `tissue-report.md` and `tissue-forearm-report.md` show the changed rows.
- **The curl re-record needs:**
  1. this branch merged before tissue round 22 records (noted in the queue);
  2. the long tissue curl (`tissue_*` ignored tests) and the recorded curl re-run on the new `tissue.json`;
  3. the binding reach and origin patches re-fitted where the line attachments moved: ECRB, ED, EDM, ECU and anconeus origins; pronator teres origin; triceps insertions; biceps insertion. These are tissue lane S1's files;
  4. the variant's own tissue (stage 4a section 6), which would bind brachialis over its measured footprint.

## 8. Next

1. **Biceps:** the radius shaft cylinder's winding and passing side with the measured insertion. The peak at neutral should move earlier, not later. Then re-check Murray in neutral and the supination lever.
2. **ECRB against `lieber1997acta`:** a like-for-like check of ECRB's sarcomere change through 90° of elbow flexion (3.34 to 3.81 µm), measured on the model's path. It would decide the wrist-extension strength question on evidence.
3. **Outside R44a's scope (from stage 4a's 17, still carried atlas geometry on the variant):**
   - the shoulder's insertions and capsule (Ackland's flexion levers, Holzbaur shoulder strength, supraspinatus reach, the capsule's mid-range torque, the held-kilogram runs);
   - the ulnar nerve's stations and groove (strain above the tunnel, the FDS arcade landmark);
   - APL's and ECU's wrist paths against the wrist's wraps.
4. **R44a's unmeasured sites:** the supinator's, brachialis's and the triceps's humeral origins; separate FCR, PL, FCU and FDS centres; any female footprint. These are a MULTIS MRI segmentation lane (R44a section 4.6).
5. **The owner:** whether the default keeps the measured sites while the quoted chapters and the weight-curl example are rewritten.

## 9. Checks run

**Workspace tests** (measure profile, 45 W, other lanes running; about 35 min per run):
- before the last base merge: base model files 1,529 / 42 / 138; this branch 1,505 / 66 / 138; variant 1,457 / 114 / 138.
- **After merging `feature/accurate-arm-baseline` at `d5024a5b`** (H2s, H2t, R48a, R48b): **1,513 passed, 65 failed, 139 ignored.**
  - 24 failures are this lane's (section 5's 25, less `arm_catchup::grip_strength_as_the_grasp_chapter_quotes_it`, which passes after H2s's re-pin).
  - 3 are H2t's new hand checks (`grasp.rs::the_flexor_tendons_pulled_on_a_jamar_handle…`, `hand_h2_grip.rs::the_grip_on_a_two_bar_dynamometer…`, `hand_h2_grip.rs::the_phalanx_loads…`), which its report lists.
  - The remaining 38 are the base's: its 42, less 4 that H2s fixed.

**Other checks:**
- `cargo clippy --profile measure --workspace --all-targets`: clean (the probe needed the crate's indexing allowance, as its tests have).
- `arm_builder --check`: passes after the merge.
- The variant builds after the merge (`KENOMA_VARIANTS=mean-bones arm_builder --variants`).
- `python3 tools/book/sources.py check`: 2,585 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs not touched.
- The long tissue curl not run.

## Sources

**New in `reference/sources/ownmesh-stage4b.toml`:**

| Id | Read | Used for |
|---|---|---|
| `vymazalova2015` | full (journal PDF; licence not stated) | pronator teres's septal origin (70.6 % of 68 limbs, 28.4 ± 11.4 mm), quoted since carpus round 3 without an entry |
| `mistry2021` | abstract (DOAJ API; R13a read the full text); CC BY-NC-ND, facts only | brachialis's two heads, quoted by R13a without an entry |

**Used:**
- R44a's sources as its section 3 names them: `bernholt2020`, `frangiamore2018`, `hilgersom2021`, `forthman2008`, `hutchinson2008`, `weinberg2016`, `daneshvar2020`, `mazzocca2007`, `wegmann2022`, `keener2010`, `yamamoto2026`;
- `murray2002` and `murray2000`, `holzbaur2007mom`, `wiegner1986`, `lieber1997acta`, `rolecki1978`, `gray1918`.
