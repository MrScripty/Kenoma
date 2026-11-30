# Carpus round 7: the measured pisiform adopted and re-seated, its ligaments, and the thumb's base

Written on 2026-11-29 by the carpus lane on `worktree-agent-a0e883fda65363572`, from `feature/accurate-arm-baseline` at `aace7ce5` (carpus round 6 merged). One research helper read the ligament literature; its readings are marked "(helper)".

Sources: the lead's brief and the owner's decision of 2026-11-29 (adopt the measured pisiform; passes that rest on a modelling fault do not count); `carpus-round6.md`, `carpus-round5.md`, `hand-h2i.md`.

**Labels.** **Measured**: a source's number. **Derived**: computed from measured numbers by a stated rule (`tools/research/cr7/carpal_relations.py`). **Judged**: a reading no source states. **Model**: this round's runs (measure profile).

**Timing.** The CPU limit was 45 W throughout. No solver cost or wall time is compared.

**The configurations.**

| Name | Pisiform motion | Pisiform seat | Ligaments |
|---|---|---|---|
| **Row** (until this round; variant `pisiform-on-row`) | rides on the proximal row | joint round 15 (atlas) | tendon |
| **P** (task 1's confirming run; variant `pisiform-atlas-seat`) | measured coupling | joint round 15 (atlas) | tendon |
| **P + B** (**the default now**) | measured coupling | Brown database (`carpus_seating_cr7.json`) | tendon |
| P + slack | measured | atlas | slack-capable |
| P + B + slack (variant `pisiform-ligament-slack`) | measured | Brown | slack-capable |

## Summary

1. **The measured pisiform is the default** (`pisiform_measured = true`; owner, 2026-11-29). Confirmed by a full workspace run on P (section 8.1).
   - Moojen's pisiform turns now pass (0 of 32 beyond 2 SD; 6 on the row).
   - Delp's Table 1 at full ulnar deviation becomes two **honest failures**: 7.94 N·m against 2.3–7.3 and −1.85 against 1.4–12.4 (on the row they passed, at 4.27 and 4.61, only because FCU's lever collapsed and flipped). Not loosened; recorded in `book/src/accuracy/disagreements.md` and `book/src/arm/limits.md` (item 1a).
   - FCU's tendon slack length follows (226.8 → 222.3 mm; ulnar head 166.7 → 162.1 mm). FCU crosses the elbow, so 12 model quotes moved (whole-arm task, real-elbow curl, five lab quote tests); all re-pinned with comments naming this round.
2. **The ligaments** (task 2). No source measures the stiffness, slack length or length of the pisohamate (PH) or pisometacarpal (PM) ligament (helper; section 2.1). A slack-capable continuation is **built and staged** (`MusclePath::with_slack_end`, `[carpus] pisiform_ligament_slack`, slack length = the neutral-wrist span, judged). FCU's zero crossing is **not reproduced** on any configuration: with the ligaments slack, FCU pulls on the pisiform alone, which still deviates ulnarly by about 4 mm, so its lever cannot change sign. Not adopted: the slack length is judged, it gives the lever a step (16.7 → 4.2 mm across the neutral wrist), and in living wrists the span does not shorten (Brown), so there is no slack to take up.
3. **The pisiform's seat** (task 3). Fitted to the Brown database's relations (60 wrists, sexes weighted equally): moved 1.4 mm distal and 1.9 mm ulnar, attitude kept (judged). **Adopted.** Every relation is within 1.5 SD (before: up to 1.6). The CT space pisiform–hamate enters its bias-corrected window (4 of 17, was 3). The span test still fails 4 of 12 bins: the cause is the pisiform's missing ulnar slide, not its seat. **One measured claim moves to failing:** FCU's lever at 20° ulnar, 15.4 mm against Loren's 5.4 (+2.12 SD; +1.96 on the atlas seat). Read under the owner's rule: the atlas seat contradicts the measurement, so its pass does not count (section 5).
4. **The first metacarpal in the trapezium** (task 4). **Cause: the seat, not the posture.** The atlas already draws MC1's base 1.07 mm into the trapezium; the joint-round-15 seat re-posed the trapezium (7.0 mm, 23.2°) while MC1 moves only with the capitate, which deepens it to 2.54 mm (closest-surface rule; H2i's vertex depth 3.37 mm). Against the Brown database MC1's base sits 5.5 mm too ulnar and 3.1 mm too palmar relative to the trapezium (3.7 and 1.5 SD), and the overlap persists over ±30° of both CMC angles (H2i). A measured fix is **derived, not built**: translate the thumb ray (−1.2 distal, −5.9 ulnar, −4.4 palmar mm, RCS) to TM space 0.54 mm (Brown 0.57, SD 0.25). It moves every thumb line and H2's MC1 frames, which are H2j's lane now.
5. **Long recordings** (task 5): `models/arm/recordings/elbow-curl.kenrun` is out of date in one line muscle, FCU (its tendon 4.5 mm shorter; the line muscles' fully active bending moment at 110° 12.4 → 12.6 N·m). Not re-recorded (no long curls run). No test reads the change.

## 1. Task 1: the measured pisiform made the default

**Change.** `models/arm/spec.toml` `[carpus] pisiform_measured = true` (comment names carpus round 7 and the owner's decision). `variants.toml`: `pisiform-measured` and `carpus-ct-bias-pisiform` removed (now the default and `carpus-ct-bias`); `pisiform-on-row` added to measure the old rule. The variant field `pisiform_measured` became `Option<bool>` so a variant can turn it off.

**Regenerated.** `arm_builder` rewrote `arm.json` and `build-report.md`. `--check` passes. `--volume --check` passes (no tissue body moved; `tissue.json` and `tissue-volume.json` unchanged).

**Every change in pass or fail** (the full workspace run on P against carpus round 6's committed run; section 8.1):

| Test | Row (round 6) | P | Why |
|---|---|---|---|
| `carpus_round6::pisiform_turns_compared_with_moojen_2001_in_living_wrists` | fail (6 of 32) | **pass** (0) | the measured turns |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_to_a_target_pose` | pass | fail → re-pinned | model quote: end error 0.10 → 0.091° |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_stretching_tendons` | pass | fail → re-pinned | model quote: 0.06 → 0.046° (P + B) |
| `atlas_shoulder::tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target` | pass | fail → re-pinned | regression window: ended 3.8 → 2.7° (2.1 on P + B) |
| `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` | pass | fail → re-pinned | model quote: steps 896/2215 → 894/2214 |
| `biomech_labs::arm::elbow_strength_steps_read_as_the_chapter_says` | pass | fail → re-pinned | 87.52 → 87.66 N·m etc. |
| `arm_catchup::beside_the_bodies_reproduces_the_worked_example` | pass | fail → re-pinned | lines' moment 12.4 → 12.6 N·m |
| `arm_nerves::the_chapter_quotes_the_model` | pass | fail → re-pinned | 0.18 → 0.14 %, 2.9 → 2.8 % |
| `arm_part` ×4 (worked examples, steps, tables) | pass | fail → re-pinned | elbow and wrist-flexion ratios |
| `atlas_forearm::wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges` | fail (3 of 6 out) | fail (4 of 6 out) | the two full-ulnar rows now fail honestly |
| `atlas_forearm::wrist_deviation_strength_compared_with_delp_1996_in_its_posture` | fail (peak −1.83 SD) | fail (neutral −1.28 SD; peak passes) | |
| all other tests | | unchanged | |

**Why the elbow quotes moved.** The builder sets each tendon's slack length from the muscle's operating length over its joints' ranges. With the pisiform's own turns, FCU's path over the wrist's range changes, so its tendon is re-set (226.8 → 221.5 mm on P, 222.3 on P + B). FCU's humeral head crosses the elbow, so the elbow's strength, the whole-arm task and the curl shift by small amounts. Carpus round 6 judged that nothing would move, from the reference pose alone; the tendon re-set was missed there.

**Re-pinned quotes** (all model values, each with a comment naming carpus round 7; on the final P + B model): `atlas_shoulder.rs` (end errors 0.09 and 0.05°; the slack-length run's window 1.6–2.6° and 13.3–14.3°), `real_elbow.rs` (894 and 2214 steps; 2224 after the base merge, section 8.5), `biomech_labs/tests/arm.rs` (87.66 N·m, +2.17 SD, 68.28, 82.28), `arm_catchup.rs` (12.6 N·m), `arm_part.rs` (83.36; 71.72, 80.31, 1.027, by hand 80.43; M4/F5 81.74; F5 2.70; M2 1.371 and 1.125; means 1.164 and 1.030), with the chapters that quote them (`book-pass-numbers.md`, CR7). `joints_ct_fit.rs` reads the ulna from the adopted seating file (unchanged ulna).

## 2. Task 2: the pisohamate and pisometacarpal ligaments

### 2.1 What is measured (helper; my checks of the registry)

| Quantity | Value | Source; read | Subjects, method |
|---|---|---|---|
| PH vs PM | PH shorter, wider and thicker than PM; PM resists proximal force, PH ulnar, the ulnar pisotriquetral ligament radial | `rayan2005`, abstract | 12 cadaver arms, sequential sectioning |
| PH size | 5.9 × 6.1 × 4.8 mm (and 5.2 mm in passive flexion, 5.9 in extension) | `rayan2005`, **unverified** search excerpts only; paywalled, no open copy | — **not used** |
| Ligament types | A: both from the palmar-distal pisiform 52.5 %; B 41.3 %; C 6.2 % | `yamaguchi1998pt`, abstract | 80 embalmed wrists, 55 M, 25 F |
| Pisiform–hamate radiographic gap | 7.5 mm neutral, 8 extension, 2 active and 0 passive flexion; pisiform 2.5 mm distal in extension, 2–3 mm proximal in flexion | `jameson2002`, abstract | 45 living wrists, radiographs and fluoroscopy |
| Pisohamate arcade | 21.5 mm (18–26) neutral, 24.5 mm in flexion | `ombaba2010` (new), abstract | 10 fresh-frozen hands; an arch over the ulnar tunnel, judged not PH |
| Entheses | fibrocartilaginous at both ends of PH and PM | `adamczyk2008` (new), abstract | elderly dissecting-room cadavers |
| Ligament thicknesses by ultrasound | in the paywalled text | `moraux2012` (new), abstract | — a lead |
| Stiffness of other carpal ligaments | 10.0–46.4 N/mm; tangent modulus 22.6–119 MPa | `savelberg1992`, full text Table 1 (helper) | 14 fresh-frozen wrists, 63–78 y, sex not stated. **PH and PM were not tested.** |
| Pole to hook in vivo | 13.8 mm neutral (round 6); 12.1 mm (SD 2.0) scaled to the atlas triquetrum (this round); within ~2 mm over the range | Brown database, derived | 60 wrists |

**Not measured in any source found:** PH or PM stiffness, failure force, modulus or strain; their zero-strain (slack) length or their strain over wrist motion; PM's length; how FCU's force divides between PH, PM and the pisotriquetral joint. `nowalk1991` (abstract) tested SL, LT, RL and RC only. Loren 1996's full text (read by R26b) gives FCU's fits; no other series shows FCU's deviation lever crossing zero (`horii1993`, `garland2018`, `nichols2015` by its text).

**Reading (judged; helper and lane agree).** Nothing measures PH or PM going slack. When FCU pulls, it draws the pisiform proximally (as measured in flexion) and takes up any slack, so the pisotriquetral contact and capsule carry the rest. In ulnar deviation the measured pole-to-hook distance holds, so there is no slack in living wrists.

### 2.2 What was built (staged)

- **`biomech::path::MusclePath::with_slack_end(length)`:** the path's last span is a ligament. At least `length` long, it is tendon. Shorter, it is slack: the path's length counts `length` (continuous) and the span pulls on neither end, so the moment arm is that of the path to the pisiform, still −∂L/∂q. A wrap on that span is refused. Focused test: `biomech/tests/path.rs`, `a_slack_end_counts_its_length_and_pulls_only_when_taut` (length, moment arms against the plain paths and a central difference).
- **`MuscleDefinition::slack_end`**, scaled with body size; **`PisiformDefinition::ligament_slack`**: the span at the neutral wrist (both wrist coordinates zero), 9.67 mm on P and 9.31 mm on P + B.
- **`[carpus] pisiform_ligament_slack`** (off) and the variant **`pisiform-ligament-slack`**.
- **Stiffness:** none is measured, so the ligaments stay inextensible, as the rigid tendon is (judged). The proxy stiffnesses of other carpal ligaments are not applied.

### 2.3 FCU's zero crossing and lever, all configurations (model)

FCU's force-weighted deviation lever, neutral forearm, elbow 90° (mm):

| Ulnar deviation | Row | P | P + B | P + slack | P + B + slack | `loren1996` |
|---|---|---|---|---|---|---|
| −15° | 12.4 | 15.4 | 16.5 | 15.4 | 16.5 | 29.6 |
| 0° | 13.9 | 15.6 | 16.7 | 15.6 | **4.2** | 23.0 |
| +5° | | 15.6 | 16.7 | 3.7 | 4.3 | 21.8 |
| +20° | 14.0 | 14.6 | 15.4 | 3.8 | 4.4 | 5.4 |
| +30° | −17.3 | 11.6 | 11.1 | 3.8 | 4.4 | −81 (fit extrapolated) |
| at 40° | −25.4 | 3.4 | 0.8 | 3.9 | 4.4 | |
| Zero crossing (window 18.7–23.2°) | 27.3° | none | none | none | none | 21.4° |

| Claim (window) | Row | P | P + B | P + slack | P + B + slack |
|---|---|---|---|---|---|
| FCU at 0° (2 SD) | −1.94 | −1.57 | −1.33 | −1.57 | **−3.99 F** |
| FCU at 20° (2 SD) | +1.82 | +1.96 | **+2.12 F** | −0.34 | −0.22 |
| Sweep mean (2 SD) | +0.03 | +0.43 | +0.63 | −0.88 | −1.01 |
| Flexion lever at 20° (2 SD) | −0.33 | −0.24 | −0.27 | −0.80 | −0.78 |
| Crossing | F | F | F | F | F |

**Why the crossing is not reproduced.** Slack, the ligaments carry nothing and FCU's lever is the span to the pisiform alone: +3.7 to +4.4 mm, ulnar, because the measured pisiform tilts ulnarly with the hand (0.29°/°) and FCU inserts on its ulnar side. A lever of the pisiform alone cannot change sign, so no slack-length choice crosses. Loren's fall comes from the x⁵ term of a fit to five arms (23.0 − 0.24x − 4.0·10⁻⁶x⁵), and his other postures cross at 27° (pronated) and 49° (supinated) by the same fits (derived). Not tuned.

**Strength with the slack option** (palm down): P + slack puts the full-ulnar ulnar moment at 7.30 N·m, at the edge of Delp's 2.3–7.3, but drops the neutral ulnar moment to 5.88 (out of range, −1.47 SD); P + B + slack drops it to 2.36 (−3.06 SD). The option fails more like-for-like claims than it passes and rests on a judged length: **staged.**

## 3. Task 3: the pisiform's seat against the Brown carpal relations

### 3.1 Method (`tools/research/cr7/carpal_relations.py`; derived)

- **Data:** the neutral static CT surfaces of every wrist of `Orthog_Tasks` and `CombinedMotion_Tasks` in the Brown database (`akhbari2019`, `moore2007`; MIT; local only, parsed with `python3 -I`): 30 subjects, 15 women and 15 men, 60 wrists. Each wrist's sex and age are kept in `out_carpal_relations.json` (`each_wrist`).
- **Frame:** each wrist's radius coordinate system, as carpus round 6 built it (distal along the shaft, ulnar, palmar). The atlas's is the seat file's `rcs_axes_in_atlas`.
- **Relations:** the pisiform's volume centroid from the triquetrum's; the pisotriquetral and pisiform–hamate spaces by carpus round 1's signed closest-surface gap (`meshes.py`, a vectorised copy of `carpus_reseat.gap`); pole to hook. Lengths scaled to the atlas by the cube root of the triquetrum's volume ratio (0.97 women, 0.86 men); spaces not scaled (carpus round 1's rule).
- **Means:** the mean of the women's and the men's means; the SD is that of the equal mixture.
- **Fit:** the pisiform's translation in the RCS, its attitude kept (judged: Brown gives no attitude relation this round's rule could carry without a registration), least squares over five residuals in their SDs.

### 3.2 Results

| Relation | Brown, women / men / **equal-sex mean (SD)** | Atlas seat (jr15) | Fitted seat |
|---|---|---|---|
| Pisiform from triquetrum, distal (mm) | 6.71 / 6.76 / **6.73 (2.71)** | 4.22 (−0.93 SD) | 5.60 (−0.42) |
| ulnar | 1.74 / 2.42 / **2.08 (1.49)** | 0.61 (−0.99) | 2.54 (+0.31) |
| palmar | 8.59 / 7.92 / **8.25 (2.12)** | 11.63 (+1.60) | 11.40 (+1.49) |
| Pisotriquetral space | 0.80 / 1.01 / **0.91 (0.28)** | 0.75 (−0.54) | 0.86 (−0.15) |
| Pisiform–hamate space | 4.76 / 5.86 / **5.31 (1.35)** | 4.23 (−0.80) | 4.78 (−0.39) |
| Pole to hook (scaled) | 12.15 / 12.08 / **12.11 (1.98)** | 10.64 | 11.35 |

(Unscaled, the relation is 7.45 / 2.30 / 9.02 mm: the brief's "4.6 mm more distal, 3.0 more ulnar" is that against carpus round 6's helper's model reading.)

- **The move:** 1.375 mm distal, 1.927 ulnar, −0.225 palmar (RCS). `carpus_seating_cr7.json` is `carpus_seating_jr15.json` with the pisiform's translation changed and its gaps re-recorded (Triquetrum–Pisiform 0.86 mm, inside its raw CT window 0.60–0.86; Pisiform–Hamate 4.78, inside 3.83–6.12).
- **What stays:** the pisiform sits 3.2 mm more palmar on the triquetrum than measured (+1.5 SD). Moving it down pushes it into the triquetrum: the atlas triquetrum's shape differs from the scanned ones' (judged).

### 3.3 The tests on the new seat (P + B against P)

| Claim | P | P + B |
|---|---|---|
| Moojen's turns | 0 of 32 out | 0 of 32 |
| Pisohamate span, bins beyond 2 SD | 4 of 12 | 4 of 12 (+4.69, +3.39, −2.59, −6.26 SD; every flexion bin passes) |
| Pole to hook at neutral (the test's measure; Brown unscaled 13.83) | 11.0 mm | 12.0 mm |
| FCU at 0° / 20° / sweep (round 5) | −1.57 / +1.96 / +0.43, pass | −1.33 / **+2.12 F** / +0.63 |
| FCU flexion lever at 0° / 20° / mean ±60° | +0.03 / −0.24 / +0.40 | +0.01 / −0.27 / +0.37 |
| FCU sarcomere length at full flexion (`lieber2002`) | 1.94 µm, −0.44 SD | 1.95, −0.43 |
| Garland FCU deviation / flexion | 15.2 (+0.8) / 13.0 (+0.8) | 16.1 (+1.1) / 12.9 (+0.8) |
| Delp Table 1, inside | 2 of 6 | 2 of 6 |
| — full radial, ulnar / radial | 3.65 yes / 10.55 no | 3.98 yes / 10.54 no |
| — neutral, ulnar / radial | 6.28 yes / 5.88 no | 6.66 yes / 5.88 no |
| — full ulnar, ulnar / radial | 8.46 no / −1.86 no | 7.94 no / −1.85 no |
| Greatest ulnar, palm down (1 SD) | 8.46, −0.47 | 7.94, −0.71 |
| Ulnar at neutral (1 SD) | 6.28, −1.28 F | 6.66, −1.11 F |
| Greatest radial (1.5 SD) | 10.55, −0.23 | 10.54, −0.23 |
| Flexion at 40° (1 SD) | 17.09, +1.64 F | 17.06, +1.63 F |
| CT carpal spaces in the corrected windows | 3 of 17 | **4 of 17** (pisiform–hamate 4.78 in 4.41–6.76) |
| DRUJ | 0.02 mm, F | 0.02 mm, F |

Every other suite in the comparison (`carpus`, `carpus_round5`'s sarcomere test, `joint_round20`'s other test, `atlas_forearm`'s other eleven) passes and fails the same tests on both.

**Span test, the cause.** The seat does not change the span's shortening in ulnar deviation (−4.0 to −5.8 mm where Brown holds +2.0 to −1.3). The measured pisiform slides 0.16 mm ulnarly per degree of ulnar deviation on the triquetrum (carpus round 6), which no single centre of turning gives; with the hook moving 0.97°/° with the hand and the pisiform turning 0.29°/°, the span must shorten. A driven slide is the next step (section 7).

## 4. Task 4: the first metacarpal's base in the trapezium

### 4.1 Measured (`carpal_relations.py`; derived from the Brown neutral scans)

| Relation | Brown, women / men / **equal-sex (SD)** |
|---|---|
| Trapeziometacarpal space (closest surface) | 0.52 / 0.63 / **0.57 (0.25) mm** |
| MC1 base (its 3 mm most proximal) from the trapezium's centroid, distal / ulnar / palmar (scaled by the trapezium's size) | **2.05 (1.47) / −5.95 (1.49) / −2.87 (2.15) mm** |
| MC1's long axis in the RCS (distal, ulnar, palmar) | **0.44 / −0.82 / 0.02** |

The ReadMe warns that the metacarpals' motions are unreliable; only the neutral surfaces are used.

### 4.2 The model

| | TM space | MC1 base from the trapezium (d / u / p) | MC1 axis from Brown's mean |
|---|---|---|---|
| Atlas as drawn (both bones unseated) | **−1.07 mm** (overlap) | 5.39 / −1.68 / 1.69 | |
| Seated (jr15 trapezium; MC1 with the capitate) — the model | **−2.54 mm** | 3.83 / −0.50 / 0.27 | 29.6° |
| MC1 carried with the trapezium's seat instead | −1.07 mm | 5.49 / −2.11 / −0.37 | |

**Cause.** The seat. The atlas draws MC1 1.07 mm into its trapezium already; joint round 15 re-posed the trapezium by 7.0 mm and 23.2° (to the CT wrists) while MC1 follows only the capitate's translation, which deepens the overlap to 2.54 mm. The base is 5.9 mm too ulnar and 3.1 mm too palmar against the measured relation (3.7 and 1.5 SD). The thumb's posture is also 29.6° from the Brown wrists' mean MC1 direction, but posture alone does not cause the overlap: H2i found it 2.7–4.1 mm deep over ±30° of both CMC angles, so the base is in the wrong place whatever the posture.

**The measured fix (derived, not built).** A translation of the thumb ray, MC1's attitude kept, fitted the same way as the pisiform: −1.19 mm distal, −5.86 ulnar, −4.43 palmar (RCS; 7.4 mm). After it the TM space is 0.54 mm (Brown 0.57) and the base relation is within 0.6 SD on each axis.

**Why it is not built here.** It moves MC1 and the thumb's phalanges, so every thumb muscle's attachment (APL's insertion on MC1's base among them, a wrist muscle in H1) and H2's MC1-fixed CMC abduction axis (`thumb_cmc_on_atlas_trapezium.json`). H2j is changing the thumb's lines in `digit_joints.py` now. The numbers are in `out_carpal_relations.json` (`thumb_ray_fit`) for that lane and the lead.

## 5. Decisions by the owner rules

- **The measured pisiform (task 1):** adopted, by the owner's decision, after the confirming run. Its two full-ulnar Table 1 failures are honest; the passes it removes rested on the path fault.
- **The Brown seat (task 3):** adopted. It fails one measured claim the atlas seat passes, FCU's lever at 20° ulnar (+2.12 SD against +1.96). Under the rule "research beats the atlas" and "fault passes don't count", the atlas seat's pass rests on a seat the measurement contradicts (1.5 mm radial, the direction that shortens FCU's ulnar lever), so it does not count. The margin is small and Loren's SD is judged (4.7 mm). **If the lead reads it otherwise**, the variant `pisiform-atlas-seat` restores the atlas seat with no other change.
- **The slack-capable ligaments (task 2):** staged. No measured slack length; the step at the neutral wrist; more like-for-like claims fail with it; the measured span does not shorten.
- **The thumb ray (task 4):** derived, not built; for H2j and the lead.

## 6. What was built

- `crates/biomech/src/path.rs`: `MusclePath::with_slack_end`, `slack_end`; `PathError::SlackEnd`. Test in `crates/biomech/tests/path.rs`.
- `crates/biomech_arm`: `MuscleDefinition::slack_end`, `PisiformDefinition::ligament_slack` (both optional, skipped when absent); path assembly; scaling.
- `crates/arm_builder`: `[carpus] pisiform_ligament_slack` (`carpus.rs`, `pisiform.rs`, `muscles.rs`); the variant fields `pisiform_measured: Option<bool>` and `pisiform_ligament_slack`.
- `models/arm/spec.toml`: `pisiform_measured = true`; `seating = carpus_seating_cr7.json`. `variants.toml`: `pisiform-on-row`, `pisiform-atlas-seat`, `pisiform-ligament-slack`.
- `tools/research/cr7/carpal_relations.py`, `meshes.py`, `out_carpal_relations.json`; `models/atlas/bodyparts3d/carpus_seating_cr7.json`.
- `reference/sources/carpus-round7.toml`: `ombaba2010`, `adamczyk2008`, `moraux2012` (Europe PMC records checked).
- Book: `arm/carpus.md` (new section on the pisiform's motion and seat; the strength test like for like; the CT spaces; leaves-out; summary), `arm/limits.md` (item 1a), `accuracy/disagreements.md` (four wrist entries), `muscle/whole-arm-1d.md`, and the chapters behind the re-pinned quotes. `book-pass-numbers.md`: CR7.

## 7. For the owner and the lead

1. **The Brown seat and FCU at 20°** (section 5): adopted under the fault-pass rule; `pisiform-atlas-seat` reverses it.
2. **The pisiform's slide** (0.16 mm/° ulnar, measured): a third driven link along the facet would let the span hold its length in ulnar deviation, the one measured mechanism left for the span test. It does not touch Loren's crossing, which no measured mechanism here reproduces.
3. **The thumb ray** (section 4): 7.4 mm, measured from 60 wrists. For H2j's lane: build it with the thumb's lines, or the lead assigns it.
4. **`elbow-curl.kenrun`** is out of date in FCU's line (section 8.3).

## 8. Checks

Run on the final model, measure profile, 45 W.

### 8.1 The confirming run on P (task 1)

`cargo test --profile measure --workspace --no-fail-fast` on P (the measured pisiform on the atlas seat, before the re-pins): **1,475 passed, 37 failed, 124 ignored.** 26 are the base's or carpus round 6's (unchanged; below), 11 are the model quotes listed in section 1, all re-pinned since. Moojen's test passes (was failing).

### 8.2 The final run before the base merge (P + B, quotes re-pinned)

`cargo test --profile measure --workspace --no-fail-fast` on the final model before the base merge (`5ee249ac`; section 8.5 for after it): **1,486 passed, 27 failed, 124 ignored.** Every re-pinned quote passes.

**This round's, both measured and deliberate (2):**
- `carpus_round5::fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm`: FCU at 20° ulnar 15.4 mm against 5.4 (+2.12 SD), new with the Brown seat (section 5).
- `atlas_forearm::wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges`: failing before too (3 of 6 out), now 4 of 6 out, the two full-ulnar rows honest failures.

**Carpus round 6's, still failing, causes in sections 2 and 3 (2):** `carpus_round6::fcu_deviation_lever_changes_sign_where_loren_1996_measured` (no crossing to 40°); `carpus_round6::the_pisohamate_span_keeps_its_length_as_in_the_brown_database` (4 of 12 bins; the missing slide). Moojen's test now passes.

**The base's, unchanged in cause (23):**
- `atlas_arm` ×1: Frey-Law at 15° (passive M1).
- `atlas_forearm` ×6: Delp's deviation in his posture (neutral −1.11 SD), flexion at 40° (+1.63 SD), the passive flexion moment (`wrist_strength_compared_with_measurements`), Holzbaur's men, across studies, the FCR/PL fibre ranges (0.381 / 0.372).
- `atlas_shoulder` ×1: supraspinatus 0.38.
- `carpus_round4` ×1: ECU's rotation trend.
- `grasp` ×2: the squeeze (extensor indicis equilibrium) and the tenodesis.
- `hand_h2` ×1 and `hand_h2_grip` ×5: H2i's six thumb and index tests.
- `joint_round20` ×2: carpal spaces 4 of 17 (3 before this round); DRUJ 0.02 mm.
- `nerves` ×2: the ulnar strain at Mihata's postures.
- `biomech_labs::arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist` (0.183).
- `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental, as in rounds 5 and 6; no desktop file changed).

### 8.3 Long recordings

- `models/arm/recordings/elbow-curl.kenrun` (the tissue curl): FCU is one of the 22 line muscles beside the bodies; its tendon is 4.5 mm shorter, so the recording no longer matches the model in that line (the lines' fully active bending moment at 110° 12.4 → 12.6 N·m). Re-record when the lead schedules it. Not run here.
- No other recording is committed.

### 8.4 Other checks

- `arm_builder --check`: passes, before and after the base merge. `--volume --check`: passes (the volume does not change).
- The variants `pisiform-on-row`, `pisiform-atlas-seat` and `pisiform-ligament-slack` build (`KENOMA_VARIANTS=… arm_builder --variants`; git-ignored outputs).
- `carpal_relations.py --check`: matches (`.tools/seg-env/bin/python3 -I`).
- `cargo test -p biomech --test path`: passes, the slack-end test included.
- Clippy (`--profile measure --workspace --all-targets -D warnings`): clean after the merge. rustfmt on the changed crates (two unrelated files it touched were restored).
- `python3 tools/book/sources.py check`: 2,474 sources ok.
- `./book/build.sh`: built (one mdbook-katex version warning, as before). `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- Proofs: not touched.
- Disk: one profile (measure); `target/` 13 GB; 40–50 GB free throughout. Scratch scripts and logs under `target/cr7/` are not committed.

### 8.5 After merging the base (`7b3d4173`: H2j, passive round M2, book pass W7)

`cargo test --profile measure --workspace --no-fail-fast`: **1,491 passed, 29 failed, 125 ignored.** Against 8.2:
- **new, the base's:** `atlas_arm::elbow_flexion_torque_angle_shape_compared_with_pinter_2010` and `…_extension_…` (passive round M2's two measured tests, failing on its own branch);
- **passes now:** `grasp::the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest` (H2j's grasp fix);
- **one model quote, re-pinned after the run:** `real_elbow`'s curl, 894 and 2,224 steps (H2j had re-pinned 2,200 on the row; with both changes 2,224). `real_elbow` then passes, and `biomech_labs` fails only the bent-wrist grip.

So the merged branch fails **28: 27 against measurement and the desktop check**, every one listed in 8.2 or above. The merge conflicts were the carpus chapter (W7 had written carpus rounds 5 and 6 into it; its text was kept and brought to this round), `whole-arm-1d.md` and `real-elbow.md` (quotes, re-measured), and the ledger and book-pass file (both sides kept). W7's "being adopted" sentences in `evidence.md`, `limits.md`, `anatomy.md`, `disagreements.md` and the glossary now say what was adopted.

**Then LS1** (`34bf49d4`, the base at `86778790`: four elbow-flexor load-sharing tests, no model change). Run on this model, `flexor_sharing` fails its four tests with the same numbers LS1 reports (BA/BL 1.34 supine at 7.2 N·m, BR/BL 1.00 prone, brachioradialis −2.33 SD, biceps +3.59 SD against `grinspan2023`): FCU is not among the muscles they read. With them the branch fails 32 (31 against measurement and the desktop check), as LS1 counted on the base. `sources.py check`: 2,486 ok after the merge. The workspace was not run a fourth time.

## 9. Sources

**New** (`reference/sources/carpus-round7.toml`): `ombaba2010`, `adamczyk2008`, `moraux2012` (helper, abstracts).

**Used as registered:** `akhbari2019`, `moore2007` (the Brown database), `moojen2001`, `loren1996`, `garland2018`, `horii1993`, `nichols2015`, `delp1996`, `lieber2002`, `rayan2005`, `pevny1995`, `yamaguchi1998pt`, `jameson2002`, `savelberg1992` (helper read its Table 1: PH and PM not tested), `nowalk1991`, `okeefe2013`, `beckers1998`, `crisco2015`, `andreassen2026data`.
