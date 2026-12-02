# Own-mesh stage 6: blockers 1–6 of the mean-bones set, worked on the variant

Written on 2026-12-01 by the own-mesh lane, on branch `worktree-agent-a6790dd3dd0f3c58d`, fast-forwarded to `feature/accurate-arm-baseline` at `02100d52` (own-mesh stage 5 merged) and merged with it again at `8120406a` (R54a) before the final runs.

**Build and timing.**
- Own `target/`, `measure` profile only.
- `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads.
- One build, test or fit at a time, under the shared-machine rules of 2026-12-01.
- Power 45 W, under contention, so no wall times are compared.
- No helper was used.

**What changed in the default.** Nothing the default model reads. `arm_builder --check` and `--volume --check` pass: `arm.json`, `elbow.json`, `tissue.json` and the other committed outputs are byte for byte unchanged. Blocker 2's rule is built and **staged off** (`[shaft_rims] on = false`): tissue round T24 had not merged by the end of the round, so it was not turned on (section 2.4).

**Labels.**
- **Measured**: a published measurement, with its registry id, or a reading on the MULTIS CT bones.
- **Derived**: arithmetic here.
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter, lab or regression window pins.
- Unlabelled numbers are the model's output, from the logs and probes named.

**Words.**
- **The set**: the variant `mean-bones`, the MULTIS mean humerus, ulna and radius (own-mesh stages 3–5).
- **Fault pass**: a measured check that passes only because of a modelling fault. It does not count (owner, 2026-11-29).
- **Wrap**: a surface a muscle's path winds round. A **spool** is a wrap cylinder of finite length, like a bone's shaft, with **ends**; its **rim** is the circle where its side meets an end.
- **Winding window**: the range of turns about a wrap's axis, a full turn wide, that the builder measures for a path so that it winds the anatomical way (`least_turn`).

## Summary

1. **Blocker 1, the seat (section 1): cleared on the set; two fault passes confirmed.**
   - The set now takes J24's measured head offset (the forearm axis 0.4 mm behind the radial head's centre, `oki2019`) and J25's re-seat (the capitellum's centre at R52a's measured place). J23's 20.6 mm dish and the owner's neutral fit rotation were already the committed ones and are unchanged.
   - Its contact, membrane and axis fits were run again on that seat by their committed scripts (twice: the forearm axis's distal point moved 0.25 mm dorsal by stage 4a's scan, then stood).
   - **Lee's rest gap now passes: 0.44 mm** (≤ 0.55, `lee2016mra`; it was 1.00 mm). R52a passes, now as the seat's calibration, as on the default. T2's rotation sweep passes.
   - **`kim2011`'s pass was a fault pass.** On the measured play the head travels 0.40 / 0.51 mm (0 / 10 N), against 1.17 ± 0.56: an honest failure, as on the default (0.41 / 0.60).
   - **`smithson2021`'s share still cannot be counted.** On the measured seat it reads 54.6 % (44.8–70.8; stage 5 56.1 % on the 1.00 mm gap), T6h 11 of 12 and T2h pass, but the olecranon is pressed 85–144 % of its layer into the humerus at 0° and 30° of flexion, past its law's bound, so the test fails on validity. The share hardly moved with the gap; what keeps it from counting now is the olecranon's fossa (blocker 7), which the re-seat brought 2.4° nearer straight.
   - Still failing: T1's bearing at 7.8° (23.3° against ≤ 20°), the axis's wander, Kahmann's T4k (28.0 % at 1,000 N, invalid) and Markolf.
2. **Blocker 2, the biceps's jump (section 2): fixed in the default, staged; reduced on the set.**
   - **The rule (constructed, from the anatomy):** a path that would touch a shaft wrap beyond its end now passes over the end's rim, as the biceps tendon passes over the tuberosity's proximal margin onto the narrower neck, instead of being "left straight" through the bone. The rim point is where the length is least, so the length is continuous and its pulls are a taut string's (`biomech::wrap::rims`).
   - **The default with the rule (variant `shaft-rims`):** no jump anywhere on the grid or along the held-kilogram motion (was 6.1 / 7.4 mm). Every reading of the biceps tests, Pinter's shapes, both curls and the lab's weight curl is unchanged to the printed digit. The rule also reaches the other 12 shaft wraps: seven shoulder tendons lengthen by 0.09–0.48 mm, and in the whole workspace one chapter quote changes (latissimus dorsi superior's lever at the side, 6.394 → 7.724 mm: its old path ran through the humerus). Counts 1,572 / 57 / 151 either way.
   - **The set:** the end's jump is gone and the held-kilogram motion is smooth (was 3.2 / 2.0 mm), so the two held-kilogram runs' energy accounts close; they now fail only on model-own pins, as on J28's variant. The length still jumps by up to 10.4 mm in strong pronation where the turn about the shaft leaves its winding window (section 2.3): a second fault, of the window the builder measures on the mean bones, not of the end.
   - **A fault pass found: Pinter's flexion shape on the set.** It passed in stage 5 and fails with the rule (+2.09 SD at 81°); without the rule it passes again. The rule changes a path only where its straight line enters the shaft, so stage 5's pass was read on a biceps cutting through the radius.
   - **New test:** `atlas_forearm::the_biceps_path_length_is_continuous_past_the_radius_shafts_end` (the grid of stage 5's probe). It fails on the default until the rule is on (a new counted failure, the fault's), and on the set (the window).
3. **Blocker 3, the triceps (section 3): not cleared; a likely fault pass on the default found.** E4's rule is already the set's. Its quantity, the olecranon's reach behind the axis plus half `keener2010`'s tendon, is 33.7 mm at 30° on the mean olecranon, above all ten of Murray's arms (17.1–28.0), before any circle is fitted to it. So no cylinder that follows the rule can pass Murray on a donor-mean olecranon. The default passes at 26.3 mm only because the atlas olecranon is 3.9 SD short (judged a probable fault pass; section 3 gives the confirming reading).
4. **Blocker 4, APL and ECU at the wrist (section 4): not cleared.** Both tendons are held by the same measured rules on both bone sets. The three failing levers (ECU flexion −2.3 SD, APL flexion −2.1 SD and deviation +2.8 SD) come from where the atlas carpus sits on the mean radius, not from the paths' rules (judged; traced to the held points and insertions).
5. **Blocker 5, the ulnar nerve (section 5): placed by its rules; one measured check traded for another.** The set's nerves are now placed by their own measured rules on the mean bones' landmarks and humerus. **Mihata's strain above the tunnel passes: 8.43 %** (6.7–11.9; was 4.94 %), and every corrected station lies at its measured distance. But **Novak's excursion 3 cm above the tunnel now fails: 12.07 mm** (7 ± 3). Both follow the nerve's offset behind the axis at the tunnel, which the judged rule (the tunnel midway between the medial epicondyle and the olecranon's tip) puts at 13.9 mm on the mean bones and 9.7 on the atlas; the atlas's short olecranon again (section 5).
6. **Blocker 6, the MCL's anterior bundle (section 6): not cleared.** It is already placed by LG1's measured attachments on the set. Cutting it opens the elbow 0.46° at 120° (the test asks more than 0.5°; Callaway's gain 3.0°), and 3 of its 65 contact points start within the humerus's reach (the check asks 98 %).
7. **Workspace (section 7):** default **1,572 passed, 57 failed, 151 ignored** (stage 5's 1,569 / 56 / 151, plus the three new wrap tests and the new continuity test, which fails until the rule is on); the set **1,504 / 125 / 151**. Default → set: 72 tests newly fail and 4 newly pass (stage 5: 73 and 5). The measured regressions fall from 18 to 15: Lee, R52a and Mihata's strain leave the list, Novak's excursion joins it; the stage-5 gain of Pinter's flexion shape is withdrawn as a fault pass.
8. **Owner question:** none new. Stage 5's (switch before the shoulder's insertions, or wait) stands.

## 1. Blocker 1: the elbow's seat rules on the set

### 1.1 What was applied

| Rule | Before (stage 4a) | Now |
|---|---|---|
| J23's dish (20.6 mm, from `luenam2021`'s depth and `farr2023`'s diameter) | already shared (`[seated.dish]`) | unchanged |
| J24's head offset: the forearm axis 0.4 mm behind the radial head's centre (`oki2019`) | stage 4a's fit, 0.60 mm at −45° (`fits/elbow-spec.toml`) | the committed 0.4 mm at −90° (the override removed) |
| J25's re-seat: the capitellum's centre at R52a's place against the forearm axis | `reseat = false` (J25 kept the set as an independent check) | `reseat = true` |
| The owner's neutral fit rotation (2026-11-17) | shared | unchanged |

- **The seat** (`elbow-seated-report.md` of the variant): the notch's fit alone puts the capitellum's centre +0.55 mm anterior and −0.45 mm lateral of the axis (+0.1, −1.5 SD); the re-seat turns the forearm 1.76° and moves the radial head's centre 0.97 mm. The notch points' scatter rises from 0.40 to 0.48 mm. The dish then faces the capitellum within 3.1° of the forearm axis, and the head sits 4.5° on its neck (published 4.2–9.8°).
- **The dish against the mean radius's own fovea** (J23's open item): not read. The mean radius has 5,173 vertices, about 1.7 mm apart at the head, too coarse to fit a 2 mm deep dish (a trial fit gave a 3 mm sphere through 14 points). The committed dish is from measured depth and diameter and needs no atlas or mean mesh.

### 1.2 The fits on the new seat (`tools/research/ownmesh6/refits.sh`)

Each committed script, on the variant's bones (`KENOMA_BONES`), in J25's order. The builder refuses a fit stamped with another seat, so the old fits were set aside and the set built once with carried contacts.

| Fit | Stage 4a's seat | First pass | Second pass (adopted) |
|---|---|---|---|
| DRUJ contact (`jr17/druj_contact.py`) | clearance 1.70 mm; seat radius 7.77 mm | 1.63 mm; 7.74 mm | **1.82 mm**; 7.74 mm (rms 0.20; `li2026druj` 8.3, 6.45–11) |
| Forearm axis's distal point (`ownmesh4/druj_axis_scan.py`) | 0.15 dorsal, 0.0 radial | least 0.25 mm more dorsal (misfit 14.95 → 14.53) | **0.40 dorsal**; the scan's least is at no move (14.28) |
| Olecranon stop (`jr17/olecranon_contact.py --tip-reach 2`) | bone meets at −1.62°, the tip's layer at +2.12° | +0.78°, +4.46° | **+0.78°, +4.45°**; tip sphere 5.80 mm |
| Membrane (`jr10`, `jr11`) | crests 4.8 / 9.1 mm apart | 4.9 / 9.2 | as first (restraints 18.1–19.4° to the axis) |

- On this seat the tip's layer already meets the humerus at +4°, where the script's scan began; it gains `--scan-from` (+10° here). The olecranon now meets its fossa before straight: the fossa is blocker 7 (stage 4a's data request, kept).
- `collect_fits.py --check` passes on the final build.

### 1.3 The seat's checks on the set

| Check (band) | Stage 5 (the set) | Now | Default | Verdict on the set |
|---|---|---|---|---|
| `radiocapitellar_gap_at_rest_against_lee` (≤ 0.55 mm) | 1.00 mm FAIL | **0.44 mm** (atlas elbow 0.50) | 0.47 | **FAIL → pass** |
| `capitellum_centre_against_the_forearm_axis_r52a` | −0.33 lateral FAIL | +0.33 / +0.68 (calibration) | calibration | **FAIL → pass** (by construction, as on the default) |
| `t2_rotation_sweep_of_the_dish` (rig) | 21.6° at 30°, +45° FAIL | pass | pass | **FAIL → pass** |
| `t1_dish_bearing_at_the_seat` (rig) | 23.3° FAIL | 23.3° at 7.8°, unloaded and at 100 N (≤ 20°) | pass | FAIL both rounds |
| `the_joint_stays_congruent_and_turns_about_one_axis…` | FAIL | FAIL (the axis wanders) | pass | unchanged |
| `t5_head_travel_with_the_muscles_acting` (`kim2011` 1.17 ± 0.56) | 1.04 / 1.02 mm pass (not counted) | **0.40 / 0.51 mm** | 0.41 / 0.60 FAIL | **pass → FAIL: the stage-5 pass was a fault pass** (the fitted play) |
| `the_seated_definition_carries_the_default_play…` (internal) | FAIL (stage 4a's play) | pass | pass | FAIL → pass |
| `t4h_hand_loaded_share_with_t2_and_t6_rejudged` (`smithson2021` 44.8–70.8 %) | 56.1 %, T6h 12/12, T2h pass (not counted) | 54.6 %, T6h 11/12, T2h pass; the olecranon 85–144 % past its law's bound at 0° and 30° | 76.6 %, T6h 8/12, T2h FAIL | **pass → FAIL** (validity: not countable until the fossa, blocker 7) |
| `t4k_radial_share_in_kahmanns_potted_rig` (39.0–75.4 %) | 22–31 % FAIL, invalid | 12.8 % at 100 N to 28.0 % at 1,000 N, invalid | FAIL (invalid) | unchanged |
| Markolf (`t4h_alignment_dependence…`) | FAIL | FAIL (a contact past its bound) | FAIL | unchanged |
| `the_olecranon_meets_its_fossa…` (beyond −0.8°) | 0.0° FAIL | +0.0° | pass | unchanged (blocker 7) |

## 2. Blocker 2: the biceps's path at the end of the radius's shaft

### 2.1 The anatomy and the rule

- **Where the shaft wrap ends.** Since stage 4b the radius's shaft cylinder ends where its surface would enter the elbow's cylinder (constructed). Past the end, a path whose contact would lie beyond it was "left straight", through the bone; where the contact crossed the end the length jumped.
- **What the tendon meets there (measured, abstracts).** The tuberosity's centre lies 34 ± 2.4 mm below the radial head's articular centre (`hilgersom2021`, 18 controls, 16 M 2 F, CT, full); it is 22 ± 3 mm long (`mazzocca2007`, 178 radii, sex not reported); the insertion starts about 23 mm below the head's articular margin (`athwal2007`, 15 limbs). Proximal to it the radius narrows to its neck inside the annular ligament. The tendon lies in its bursa over the tuberosity's front, the sac reaching 3–5 cm proximally (`bhatia2021`, 20 limbs), and winds round the radius in pronation (`tamborrini2020`, review). None of these sources has the tendon leave the bone abruptly.
- **The rule (constructed): over the rim.** A path that would touch the shaft beyond its end passes over the end's rim, the edge from which the narrower neck continues: it reaches the rim at the point where its whole length is least, winds on the side in the spool's sense and window, and leaves along a tangent; where that rim point has passed the far point's tangent it leaves the rim straight. While the contact lies between the ends nothing changes.
- **Why it is continuous.** Where the contact reaches the end, the least-length rim point is the tangent point (the length's rate of change with the rim point is zero there), so the two rules agree; where the straight line stops entering the solid, the rim point lies on that line. The rim point is found by bisection on the length's closed-form rate of change, exact to rounding, so the solver's settling (10⁻¹³ m) is kept.
- **Code.** `biomech::wrap::rims` (new), `Obstacle::Spool { rims }`, the definition's `Surface::Cylinder { rims }` (skipped in JSON when false, so committed files are unchanged), the builder's `[shaft_rims]` (`spec.toml`, staged off), and variant flag `shaft_rims` (`mean-bones` on; new variant `shaft-rims`, the default with it on).
- **Unit tests** (`biomech` `wrap`, 3 new, 24 of 24 pass): the length over a 120 mm sweep of the first point steps at most the step (the old rule jumps 0.85 mm there); the rim path is never longer than round the unbounded shaft nor shorter than the straight line; and over one rim, from inside the shaft's continuation, and over both rims, the length's gradient is the unit pull from the leaving point (to 10⁻⁶).

### 2.2 The default (variant `shaft-rims`)

`examples/path_jumps.rs` (`tools/research/ownmesh6/out_path_jumps.txt`): elbow 0–140° in 0.1° steps at every 10° of forearm rotation, and the held-kilogram motion in 1 ms steps.

| Arm | Grid | Held-kilogram motion |
|---|---|---|
| Default | biceps long +6.106 mm at 25.1° (+70°), +7.387 mm at 27.1° (+80°) | none |
| Default with the rule | **none** | none |

The biceps subset run on both (`tools/research/ownmesh6/blocker_tests.sh`, `ONLY=biceps`; logs `local/om6/rims/`):
- `the_biceps_path_length_is_continuous…` FAIL → **pass**;
- Schmidt, the rotation levers, Murray (fails both: the biceps's peak, as before), Pinter's flexion and extension shapes (fail both), the real elbow's curl (fails both on its overlap, 26.0 %) and the lab's weight curl (7 of 7 pass both): **every printed reading identical**. No pose those tests use reaches the end.

### 2.3 The set

| Arm | Grid (largest) | Held-kilogram motion |
|---|---|---|
| The set, old rule | both heads at −30° to +80°, up to +16.774 mm (long, +80°, 54.8°) | long +3.155 mm at 0.739 s, short +1.972 mm at 0.671 s |
| The set, the rule | long 1.4 mm at +20° (34.9°) to 10.4 mm at +80° (54.9°); short to 8.5 mm | **none** |

- **What is left is the window, not the end** (`examples/rim_probe.rs`, `out_rim_probe_mean_80.txt`). At +80° of pronation between 54.80° and 54.85° of flexion the path comes over the same rim (19.84 mm along the shaft) on both sides; on one it goes straight to the insertion, on the other it winds 30.8 mm round the shaft. The turn from the incoming point (on the humerus, 221 mm from the shaft's axis) to the insertion crosses the edge of the winding window the builder measured (from −7.8°), so the cord's count of turns jumps by one.
- **Why it shows on the set and not the default.** The builder measures the window from the span's points over each coordinate's range; on the mean bones the turn at strong pronation and mid-flexion reaches the window's edge. Two trials were made and not kept: searching the rim's whole circle when an end point lies beyond the end (it removed most of the set's jumps but made a new 1.2 mm one on the default, where the incoming point crosses the end with the cord wound), and starting the sweeps over the elbow's and the shaft's wraps from two places (no change).
- **Judged:** the end's fault is fixed by the rule; the window's is a second fault of the set's biceps, for the next round (a window measured with the rule, or one that does not apply to a cord coming over an end).
- **What it clears on the set.** The held-kilogram motion is smooth, and the two held-kilogram runs' energy accounts close: `…_to_a_target_pose` now fails only on its pinned activation (ECRL 0.23 against 0.22) and `…_with_stretching_tendons` on its model-own stray window (0.181 against at least 0.2), as on J28's variant. `…_with_the_moving_girdle` still ends 0.16° off its shoulder flexion target (bound 0.1°) without any jump, so stage 5's reading of that as the jump's was wrong: it is the run's model-own tolerance on the mean bones.
- **What it does not.** Schmidt (+2.46 to +2.83 SD) and the rotation lever at 30° (−12.8 mm) fail with and without the rule: their poses never reach the end, so they are the shaft's size on the mean radius (10.1 mm), as stage 5 found.
- **Pinter's flexion shape (`pinter2010`).** With the rule the set fails it (+2.09 SD at 81°); without it, it passes, as in stage 5 (`local/om6/norims/`, the set built with `shaft_rims = false`). The rule changes a path only where the straight line between its points enters the shaft (`rims::over_rims` returns the straight line otherwise), so the stage-5 pass was read on a biceps whose path cut through the radius: a fault pass, withdrawn. The extension shape fails on both (+4.62 SD at 20°; the default +4.02).

### 2.4 The default switch

Not made: the lead had not reported tissue round T24 merged by the end of the round (`feature/accurate-arm-baseline` at `8120406a`). The rule stays staged (`[shaft_rims] on = false`).

**What the switch changes in `arm.json`** (the variant `shaft-rims` against the committed file):
- `"rims": true` on all 14 shaft wraps: the biceps's two and pronator teres's two, pronator quadratus's and the supinator's on the forearm, and the humerus's shaft for the clavicular deltoid, teres major, the three parts of pectoralis major and three of latissimus dorsi's.
- **Seven shoulder muscles' tendon slack lengths**, 0.09–0.48 mm longer: the slack length is set from the middle of each path's range of length over the joints' ranges, and at the ends of the shoulder's range those paths too were left straight through the humerus beyond their shafts' ends. Clavicular deltoid 33.14 → 33.48 mm (moving girdle 40.54 → 40.70), teres major 36.47 → 36.61 (36.35 → 36.83), pectoralis major 10.54 → 10.63, 81.49 → 81.63 and 133.86 → 134.01 (abdominal, girdle 131.66 → 132.14), latissimus dorsi middle 44.28 → 44.42 and inferior 63.25 → 63.45 mm.
- Nothing else.

So the switch is not the biceps's alone. **The whole workspace with the rule on** (`shaft-rims`'s `arm.json` over the committed one; `local/om6/suite/workspace-rims.log`): **1,572 / 57 / 151, the same counts; two verdicts change:**
- `atlas_forearm::the_biceps_path_length_is_continuous…` FAIL → pass;
- `biomech_labs` `arm_part::joint_levers_steps_read_as_the_chapter_says` pass → FAIL, a chapter quote: with the shoulder at the side, raised sideways and the elbow at 90°, latissimus dorsi superior's abduction lever reads **7.724 mm, not the 6.394 mm** `arm/anatomy.md` quotes. Under the old rule that path was left straight through the humerus beyond its shaft's upper end in that pose (the rule changes a path only where its straight line enters the shaft). The quote is re-pinned at the switch (book pass OM6); the chapter's point stands and grows (the textbook lists latissimus among the muscles that bring the arm down; the model's superior bundle raises it).
- Every measured shoulder check keeps its verdict (Ackland, Holzbaur's shoulder strength, the subacromial space, the fibre lengths, the capsule, the held-kilogram runs).

## 3. Blocker 3: the triceps on the mean olecranon

E4's rule is the set's already (`olecranon.rs` reads the variant's ulna): the outline of the ulna within half the tendon's width (`keener2010`, 23.7 mm) of the insertion's level, its reach behind the axis square to the humerus over the range, plus half the tendon's thickness (`keener2010`, 6.8 mm), and the circle through the insertion that matches it best.

| | 0° | 30° | 60° | 90° | 120° |
|---|---|---|---|---|---|
| The rule's reach, mean olecranon (bone + 3.4 mm) | 33.9 | **33.7** | **27.4** | 19.9 | 16.6 |
| The rule's reach, atlas olecranon (default) | 28.8 | 26.3 | 23.2 | 18.6 | 16.7 |
| Murray's ten arms (`murray2002` Fig. 5; 5 M, 5 F) | – | 17.1–28.0 | 18.0–25.6 | 15.0–20.5 | 10.7–19.0 |
| The set's lines: long / lateral / medial (mm) | 30.0 / 26.8 / 20.6 | 29.7 / 30.1 / – | 26.8 / 28.5 / 14.1 | 22.1 / 23.1 / 10.7 | 16.7 / 15.4 / – |

- **The rule's own quantity is out of the arms' range before any fit.** At 30° and 60° the mean olecranon's reach plus half the tendon, 33.7 and 27.4 mm, is above every arm (28.0, 25.6). A cylinder that follows the rule, fitted or not, cannot pass there. The fitted circles then misfit the reach by 4.1 (long), 8.3 (lateral) and 13.6 mm (medial): the medial head's 41 mm circle puts its lines 4–7 mm below the arms at 50–100°.
- **So E4's pass on the default rests on a short olecranon (judged: a probable fault pass).** The atlas olecranon stands 22.9 mm beyond the head's top against the donors' 29.7 ± 1.7 (−3.9 SD; stage 3), 26.4 mm after joint round 16's extension. On it the reach at 30° is 26.3 mm; on the donors' mean (+0.4 SD) it is 33.7.
- **Not changed (rule: never tune to pass).** What would decide it: the same reach read on each of the nine MULTIS donors' own ulnae and humeri, set against Murray's arms (a reading, next round), and a source for the tendon's thickness over the olecranon's tip rather than at the insertion (`keener2010` abstract only; data request).
- **The stiffness about rest** now reads 2.199 N·m/rad (1.06 ± 0.34; stage 5 2.009) and the rest 51.2° (73 ± 10°; the default 51.3°): both fail, as before.

## 4. Blocker 4: APL and ECU at the wrist

| Lever (`garland2018` Table 1, mean (SD)) | Default | The set |
|---|---|---|
| ECU flexion (−4.0 (0.9) mm) | −5.3 mm, −1.4 SD | −6.1 mm, −2.3 SD |
| APL flexion (6.8 (1.9) mm) | 5.0 mm, −0.9 SD | 2.8 mm, −2.1 SD |
| APL deviation (−23.6 (2.5) mm) | −19.3 mm, +1.7 SD | −16.7 mm, +2.8 SD |
| ECU deviation (23.7 (3.3) mm) | 20.2 mm, −1.1 SD | 20.6 mm, −0.9 SD |

The three that fail on the set are the three nearest their band's edge on the default too; the set moves each by 0.8–2.2 mm the same way.

- **The paths' rules are the same on both bone sets** (the builder reports): APL held at the radial styloid 10.7 mm in front of the wrist's flexion axis (`garland2018`'s MRI line); ECU held in its groove 40° from the styloid's tip (`nemeth2015`), 7.6 mm from the forearm axis on the mean ulna (7.5 on the atlas), and over the triquetrum by the retinaculum.
- **What differs is the carpus under them (judged).** The hand and carpus are the atlas's, seated on the mean radius by stage 4a's joint fit (the carpus alone). The levers are read about the carpus's axes, and the insertions (APL on the first metacarpal, ECU on the fifth) are the atlas's, moved with the hand; the mean radius is 4.4–4.7 % longer and wider. Stage 5 classed these as carried wrist paths; read here, they are the carried hand.
- **Not cleared.** No measured rule of the paths is wrong to correct. A scaled or measured carpus on the mean radius is the carpus lane's (stage 4a's carpal seat is the best the builder can build).
- `carpus_round2::the_forms_of_the_wrist_side_by_side` still fails on ECU's `PointInside`, and `fibre_lengths_compared_with_measurements` on −2.0 SD at 0°.

## 5. Blocker 5: the ulnar nerve's stations

- **Rule:** `tools/meshes/nerves_from_annotations.py`'s own build, run on the variant's files (`tools/research/ownmesh6/variant_nerves.py`): its arm, its bones' landmarks (the builder now writes `landmarks.json` in the atlas file's form, each landmark where the mean bones have it), the mean humerus for the epicondyle and the groove's floor, and its carried brachial artery. The annotated course between the measured stations is carried by the nearest station's move (constructed). The builder uses the result (`fits/nerves.json`) in place of carrying, and keeps the carried file as `nerves-carried.json`.
- **What moved** (`out_variant_nerves.txt` against the default's build): the ulnar nerve's offset behind the axis at the cubital tunnel −9.74 → **−13.92 mm** (the held cylinder's radius); the roof from the medial epicondyle to the olecranon's tip 31.25 → 26.34 mm; the trochlea's medial boundary −23.39 → −22.96 mm; the groove's proximal end (M3) 24.0 mm on both; the radial division −13.22 → −15.90 mm; the median's anterior offset 11.00 → 11.21 mm.

| Check (band) | Stage 5 (the set) | Now | Verdict |
|---|---|---|---|
| `ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion` (`mihata2025` 9.3 ± 2.6 %, band 6.7–11.9) | 4.94 % FAIL | **8.43 %** | **FAIL → pass** |
| `the_corrected_landmarks_lie_where_the_measurements_put_them` | FDS arcade not 75 mm from the epicondyle | every station at its measured distance; the last line, R23a's atlas arithmetic for the radial division (−13.2 mm), reads −15.9 on the mean bones' landmarks | FAIL (on an atlas-only line, not a measurement) |
| `ulnar_excursion_above_the_epicondyle_with_elbow_flexion` (`novak2012` 7 ± 3 mm at 3 cm, 2 ± 2 at 14 cm) | pass | **12.07 mm** at 3 cm | **pass → FAIL** |

- **Why the two move together (judged).** Both scale with the radius of the cylinder the nerve is held on behind the elbow, the cubital tunnel station's offset from the flexion axis. R18a's rule puts that station midway between the medial epicondyle and the olecranon's tip (judged, no measured distance): 9.7 mm behind the axis on the atlas and 13.9 mm on the mean bones, whose olecranon is not short. On the atlas the strain sits 0.14 % inside its band (6.84 %; stage 4a suspected a fault pass there); on the mean bones the excursion leaves its band. No single place of a judged station decides it: the tunnel's measured place against the epicondyle and the olecranon, by sex, is the missing input (data request).

The test reads the atlas's landmark file; with the variant's standing in (`tools/research/j28/runs.sh` now copies it), it reads the mean bones'. Its last line checks R23a's weighted arithmetic against the atlas's printed value and cannot hold on other bones; it is listed for the switch-over's variant-aware tests (stage 5's blocker 10).

## 6. Blocker 6: the MCL's anterior bundle

- **Already measured on the set.** LG1's rules place it on the mean bones (stage 4a): its humeral origin 12.3 mm from the medial epicondyle's apex (`camp2018`, `frangiamore2018`), its ulnar footprint from the sublime tubercle, its widths, thickness and stiffness measured (`ikezu2020`, `reynolds2024`). Nothing in it is carried from the atlas.
- **What still fails:**
  - `real_elbow::valgus_and_varus_laxity_compared_with_cadaver_measurements`: cutting the bundle opens the elbow 0.46° at 120° (the test asks more than 0.5°; `callaway1997` via Labott 3.0°). At 30°, 60° and 90° the gains are 3.37, 2.79 and 1.76° (measured 1.6, 2.8, 3.2). The intact laxity is within Liu's 2 SD at all four angles.
  - `ligament_solids::every_contact_point_the_definition_names_takes_part`: 62 of the bundle's 65 contact points take part against the humerus (the check asks 98 %): the builder keeps the points its own probe finds clear, and the element's distance grid reads three of them within reach on the mean humerus. An internal check of the construction.
- **Not cleared.** At 120° the bundle's chord strains are +6.7 to +7.9 % (the default +7.3 to +9.1 %); its reference stretch is 0.904 against 0.936. Whether the set's slacker bundle is the mean bones' or the band's laying over them is the ligament lane's question (the cut gain's spread is not read: data request).

## 7. Workspace and checks

**Runs.** `tools/research/j28/runs.sh off|on` (now copying the variant's `landmarks.json` too) at `78623301`, the set built with every change of this round; logs in `local/om6/suite/` (not committed), compared with `tools/research/ownmesh3/compare_tests.py`. The blocker subsets: `tools/research/ownmesh6/blocker_tests.sh` (`local/om6/full/`, `rims/`, `norims/`).

| Run | Default (passed / failed / ignored) | The set |
|---|---|---|
| Workspace | **1,572 / 57 / 151** | **1,504 / 125 / 151** |
| Rigs (ignored, run) | 46 / 24 | 36 / 34 |
| Seating and axes | 4 / 5 | 8 / 1 |
| Murray and triceps levers | 1 / 1 | 0 / 2 |

- **The default's 57:** stage 5's 56 (after its merge) and the new continuity test, failing on the fault it tests until `[shaft_rims]` is on. The three new `wrap` unit tests pass. No other verdict of the default changed (no file it reads changed). The rigs' one more failure is the same continuity test (the rigs' run includes `atlas_forearm`).
- **The default with the rule on:** 1,572 / 57 / 151; the continuity test passes and one chapter quote fails (section 2.4).
- **Default → set, the workspace: 72 newly fail, 4 newly pass.**
  - **Newly pass (4, measured):** `real_elbow_seating::flexion_axis_against_the_humeral_shaft_bottlang`, `forearm_axis_against_the_flexion_axis_multis_j26`, `ulnar_diaphysis_against_the_flexion_axis_bottlang_j27`, `carpus_round4::ecu_deviation_moment_arm…_loren_1996`. Stage 5's fifth, Pinter's flexion shape, is withdrawn (section 2.3). In the seating run the carrying angle also passes (ignored test).
  - **Newly fail, measured (15):**
    - the seat: `real_elbow::the_joint_stays_congruent…`;
    - the fossa: `real_elbow_round17::the_olecranon_meets_its_fossa…`;
    - the MCL: `real_elbow::valgus_and_varus_laxity…` (120°);
    - the triceps: `atlas_arm::the_triceps_lines…`, `real_elbow_round19::the_relaxed_elbow_is_as_stiff…` (2.199 N·m/rad, +3.35 SD);
    - the biceps: `atlas_forearm::the_biceps_supinates_as_schmidt_2019_measured`, `forearm_rotation_moment_arms…`;
    - the wrist: `atlas_forearm::wrist_moment_arms…`, `fibre_lengths_compared_with_measurements` (−2.0 SD at 0°);
    - the nerve: `nerves::ulnar_excursion_above_the_epicondyle_with_elbow_flexion` (**new**, section 5);
    - the shoulder (5): `atlas_shoulder::shoulder_moment_arms_compared_with_ackland_2008`, `shoulder_strength_compared_with_each_man_of_holzbaur_2007`, `subacromial_space_with_the_moving_girdle`, `shoulder_fibre_lengths_with_the_moving_girdle`, `the_capsule_restrains_only_the_ends_of_the_range`.
    - **Left the list since stage 5:** `real_elbow_seating::radiocapitellar_gap_at_rest_against_lee`, `capitellum_centre_against_the_forearm_axis_r52a`, `nerves::ulnar_strain_proximal_to_the_cubital_tunnel_with_elbow_flexion`; and `nerves::the_corrected_landmarks…`, which now fails only on an atlas-only line (below).
  - **Lab and chapter quotes (31) and layouts (2):** as stage 5 (`arm.rs` ×4 and its weight-curl layout, `arm_catchup` ×7, `arm_nerves` ×2, `arm_part` ×7 and its chart layout, `arm_vessels`, `joints.rs` ×9, `joints_ct_fit`).
  - **Model-own windows (7):** `atlas_forearm::three_forearm_extensors_elbow_levers_are_the_models_own`; `atlas_shoulder::tendons_reckoned_at_slack_length…` (1.64°); the three held-kilogram runs (section 2.3: an activation pin, a stray window, a 0.1° end bound); `nerves::a_frictionless_bed_is_round_1`, `the_bed_reproduces_r23a_s_one_dimensional_results`.
  - **Consistency (1):** `tendon_friction_motion::friction_in_wrist_motions_with_a_held_weight` ("friction gave energy", stage 5's c; not traced). Stage 5's a and b (the held-kilogram energy accounts) close now.
  - **Internal checks written for the atlas (7):** `real_elbow::the_joint_surfaces_fit_the_atlas_humerus…`, `flexion_moment_arms_match_the_hinged_arm`, `real_elbow_seating::the_seated_elbow_moves_the_forearm…`, `real_elbow_round8` ×2, `carpus::the_joint_centres…`, and `nerves::the_corrected_landmarks…`'s last line (R23a's atlas arithmetic).
  - **The fossa's unit check (1):** `olecranon_stop::tests::the_stop_reads_with_the_measured_layer` asks the committed fit's bone to meet in extension; on the re-seated set it meets at +0.78° (blocker 7).
  - **Carried constructions (2):** `ligament_solids::every_contact_point…` (62 of 65), `carpus_round2::the_forms_of_the_wrist_side_by_side` (ECU `PointInside`).
  - **Not valid on a variant (6):** `bone_surfaces::the_drawn_ulna…`, `labs::skeleton::bones…`, `bone_strain` ×2 (atlas OBJs), `nerves::the_bed_moves_with_the_tissue…` and `anchorage::the_atlas_bodies_are_bound…` (the atlas tissue read against the set's landmarks, which the runs now swap in).
  - 15 + 31 + 2 + 7 + 1 + 7 + 1 + 2 + 6 = 72.
- **Rigs, default → set:** 10 newly fail (the 5 `atlas_forearm` tests above, the olecranon, the stiffness, T1, `real_elbow_round8` ×2). `t2_rotation_sweep_of_the_dish` and `the_seated_definition_carries_the_default_play…` now pass on both; `t4h_hand_loaded_share…` and `t5_head_travel…` fail on both (section 1.3).

**After merging `95611bac`** (soft-tissue ST7, CUDA GPU3; conflicts in the ledger and book pass only, both sides kept) at `589684c3`: the default workspace **1,577 / 57 / 151**, the same 57 failures by name and the five new ST7 and GPU3 tests passing; clippy clean; `arm_builder --check` and `--volume --check` pass; the set builds, `collect_fits.py --check` and `variant_nerves.py --check` pass; `sources.py check` 2,651 ok; the book builds and labcheck passes (below). The set's suite was not run again on the merge (neither round touches a file the set's checks read differently).

**Checks** (at `78623301` plus this round's last commits):

| Check | Result |
|---|---|
| `arm_builder --check`, `--volume --check` | pass (the default unchanged) |
| `KENOMA_VARIANTS=mean-bones arm_builder --variants`; `collect_fits.py --check`; `variant_nerves.py --check` | pass |
| `cargo clippy --profile measure --workspace --all-targets -- -D warnings` | clean |
| `cargo test -p biomech --lib wrap` | 24 of 24 |
| `python3 tools/book/sources.py check` | 2,648 sources ok |
| `./book/build.sh` | built (its usual warnings: the `<run>` tag in the sources page, the search index's size, the mdbook-katex version) |
| `node tools/labcheck/labcheck.mjs` | 113 laboratories, 0 failed |
| rustfmt | the new and touched code is formatted; the diffs it reports in `muscles.rs` are the base's |
| Proofs | not touched |

## 8. What still blocks the set

| # | Blocker | State after this round |
|---|---|---|
| 1 | The seat | **cleared** (Lee, R52a, T2); T1 and the axis's wander still fail; Kim an honest failure; Smithson waits on the fossa (7) |
| 2 | The biceps's shaft end | **fixed, staged** (default switch after T24); on the set Pinter's flexion pass withdrawn as a fault pass |
| 2a | The set's winding window for the biceps on the radius | new: up to 10.4 mm |
| 3 | The triceps | rule applied; disagreement with Murray on a normal olecranon; the default's pass probably a fault pass |
| 4 | APL and ECU | traced to the atlas carpus on the mean radius |
| 5 | The ulnar nerve | **placed by its rules**: Mihata's strain passes, Novak's excursion now fails; the judged tunnel station decides both |
| 6 | The MCL | placed by measured attachments already; cut gain at 120° and the contact check fail |
| 7–10 | Fossa, shoulder, tissue, switch-over | unchanged (stage 5) |

## 9. Data requests (`data-requests.md` 1.OM6; listed, never sent)

- `keener2010` full text: the triceps tendon's thickness over the olecranon's tip and along the insertion, with sex (blocker 3).
- A study giving the olecranon's depth behind the trochlea and the triceps's lever in the same arms, by sex (blocker 3; literature search).
- `callaway1997` full text: the anterior bundle's cut gain at each angle with its spread and sex (blocker 6).
- An MRI study of the biceps tendon's turn about the radius through pronation at several elbow angles (blocker 2a; widening OM5's request).
- The cubital tunnel's place (Osborne's band) against the medial epicondyle and the olecranon's tip, by sex (blocker 5; literature search): the judged midpoint decides both Mihata's strain and Novak's excursion.

## Sources

No new registry entries. Used, as registered: `oki2019`, `vanloon2025`, `luenam2021`, `farr2023`, `multis-simtk`, `schimmoeller2020`, `lee2016mra`, `kim2011`, `baeyens2006`, `smithson2021`, `kahmann2023`, `markolf1998`, `matsuki2010`, `li2026druj`, `haque2024`, `cdc-normal-rom`, `hilgersom2021`, `mazzocca2007`, `athwal2007`, `bhatia2021`, `tamborrini2020`, `schmidt2019`, `murray2002`, `pinter2010`, `keener2010`, `miyamura2019`, `wiegner1986`, `howell1993`, `garland2018`, `nemeth2015`, `mihata2025`, `patra2026`, `caetano2018fds`, `qawasmi2025pin`, `theeuwes2017`, `caetano2020rb`, `camp2018`, `frangiamore2018`, `ikezu2020`, `reynolds2024`, `callaway1997`, `liu2022`.
