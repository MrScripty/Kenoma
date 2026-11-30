# Passive round M2: like-for-like elbow strength, a `pinter2010` test, and the flag for the passive curve's extrapolation

Written 2026-11-29 by one delegated implementation task (round M2), on branch `worktree-agent-abaf85bfb885ed441`. The base was `feature/accurate-arm-baseline` at `7a2f491c` (hand H2i merged). The work was committed at `7d8c028e`, then merged with the base at `aace7ce5` (carpus round 6) before the final checks.

Sources: the lead's brief of 2026-11-29 (decisions after R43a), `r43a-passive-long-lengths.md`, `passive-m1.md`, `r29a-passive-muscle.md`.

**Labels.**
- **Measured**: from this round's runs of the model, or a value printed in a source.
- **Derived**: computed from sourced values by a stated rule.
- **(judgement)**: a reading of the evidence.

**Words.**
- **l**: normalised fibre length, fibre length over optimal fibre length.
- **F0**: a muscle's peak isometric force.
- **Relaxed moment**: the joint moment of every muscle at activation 0. Only passive fibre force acts.
- **Set angle, measured angle**: the angle a dynamometer is set to, and the joint's angle measured during the contraction.

**Power.** Every run was at the 45 W limit. No wall times are compared.

## Summary

| Task | Result |
|---|---|
| 1. Frey-Law, like for like | The model now subtracts its relaxed moment at each angle, as Frey-Law did. **Flexion at 15°: 29.0 N·m, −2.03 SD before; 27.9 N·m, −2.11 SD after. The test still FAILS.** The relaxed moment there is +1.11 N·m, mostly brachioradialis's passive pull. That is the size R43a predicted (under 1 N·m … about 1 N·m). No other angle moves by more than 0.09 SD. |
| 2. `pinter2010` | **Printed:** Frey-Law at Pinter's measured angles. Set 15° is a measured 35.0°, where flexion is **−1.09 SD**; every point lies within 1.1 SD. **Two new tests**, flexion and extension, compare the torque–angle shape against measured angles in Pinter's posture, normalised as Pinter normalised it. **Both FAIL.** Flexion fails narrowly: its worst point is −2.08 SD at 104° (TH45), and near extension it agrees (+0.64 SD at 32°). Extension fails clearly: +3.27 SD at 20°, because the model's extension torque is nearly flat with angle. |
| 3. The flag | `persad2021`'s measured range, l = 1.344, is now recorded with the curve (`spec.toml` → `arm.json` `fibres.passive.measured_to`). `biomech_arm::passive_range` names every muscle beyond it, with the pose and its l. Flags are printed by every strength comparison in `biomech_arm`'s tests, by the grasp tenodesis test, and by a new test over the committed curl recording. The curve is unchanged. |
| 3. Tenodesis, found | Extensor indicis is flagged at l 1.39–1.42 with the fingers closed: beyond the measured range, but in balance at 0.11 F0. The test's thrown error is somewhere else. It comes at the bisection's **open** bound (grasp 0°). There extensor indicis jumps from l 1.229 at 5° to **2.005** at 0°: 46 mm, one full turn round its 7.4 mm knuckle pulley. **This is a wrap artefact in the grasp's extensor pulleys (`least_turn` +45°), not the passive curve.** It is reported, not fixed: it belongs to the hand/grasp lane (section 4.3). |
| 4. Data requests | Both of R43a's requests were already listed: `knutson2000`'s full text (section 1.R43a), and measured passive force beyond l = 1.34 (section 5, high priority). They are now annotated with M2's findings. None was sent. |

The workspace has 2 more failures than the base: the two new `pinter2010` tests. Both are measured misses, and neither test is loosened. The Frey-Law and tenodesis tests failed before this round and still fail.

## 1. Frey-Law like for like (task 1)

### 1.1 The correction

Frey-Law's Methods (re-read in R43a section 4.1) say: "Angle-specific passive torque was subtracted from the respective peak torques (isometric and isokinetic) to account for gravitational effects." So the published means contain neither gravity nor the relaxed tissues' moment.

The model's strength leaves gravity out but includes the relaxed fibres' passive pull. Two new functions, in `crates/biomech_arm/src/strength.rs`, remove that pull:
- `relaxed_moment` sums every muscle's tension at activation 0, with tendons in balance as `strength` reckons them, times its lever.
- `strength_less_relaxed` subtracts that moment from the strength in the coordinate's positive direction and adds it in the negative direction. That is what subtracting a relaxed dynamometer reading does to a flexion peak and to an extension peak.

The comment in `elbow_strength_compared_with_frey_law_2012` quotes the source and says why this is not a loosening: the 2-SD rule and the five angles are unchanged. The test prints the unsubtracted value beside the new one.

The same correction is applied wherever the model is compared with Frey-Law:
- the strength refit's Frey-Law points (`strength_refit.rs`);
- the elbow-flexor calibration sweep's criterion (`muscle_dynamics.rs`, `worst_against_frey_law`).

The book's elbow-strength laboratory (`biomech_labs`, `elbow_strength.rs`) still plots the model unsubtracted. That is a book-pass item (section 6).

### 1.2 Before and after (measured; model scaled to 1.801 m and 81.5 kg)

| | 15° | 40° | 65° | 90° | 110° |
|---|---|---|---|---|---|
| relaxed moment, N·m (flexion +) | **+1.11** | +0.73 | +0.14 | −0.01 | −0.10 |
| flexion, N·m: as built → less relaxed | 29.0 → **27.9** | 45.7 → 44.9 | 64.8 → 64.6 | 68.8 → 68.8 | 55.7 → 55.8 |
| flexion, z | −2.03 → **−2.11** | −1.16 → −1.21 | +0.14 → +0.13 | +0.67 → +0.67 | −0.05 → −0.04 |
| extension, N·m | 38.7 → 39.8 | 41.9 → 42.6 | 44.4 → 44.5 | 45.5 → 45.4 | 43.7 → 43.6 |
| extension, z | −0.13 → −0.04 | −0.59 → −0.54 | −0.62 → −0.61 | −0.45 → −0.45 | −0.16 → −0.17 |

- At 15° brachioradialis is at l 1.423 (flagged), and its relaxed tension, 52.8 N (0.22 F0), carries most of the relaxed moment.
- **`elbow_strength_compared_with_frey_law_2012` still FAILS, at −2.11 SD.** The like-for-like value is further from the mean, as R43a predicted: passive force cannot explain a 28 N·m shortfall.
- **The strength refit** (`strength_refit`, which passes):
  - the factor with each study counted once moves from 1.0198 to 1.0196 (SE 0.101);
  - the RMS z is 1.68 at the present tension, unchanged, and 1.65 → 1.66 fitted;
  - the specific tension is unchanged.

## 2. `pinter2010`'s angle mapping and a like-for-like test (task 2)

### 2.1 What was read, and how

**Pinter et al. 2010** (`pinter2010`, read in full). The study measured 11 adults: 6 M and 5 F, 22–44 y, right arms. The setup:
- Biodex in the transverse plane, with the humerus at shoulder height and the forearm in neutral rotation.
- 3-s maximal contractions at ten set angles and two horizontal adductions, TH20 and TH45. The adductions realised during the contractions were 18° and 44° in flexion, and 20° and 46° in extension.
- The elbow angle was measured from photographs during every contraction (Table 1).
- Each subject's torques were normalised by their own average over the 20 contractions in that direction (Fig. 3).
- No relaxed torque was subtracted. Gravity acts across the plane of motion.

**Fig. 3, read from its vector drawing** (derived; `tools/research/m2/pinter2010_fig3.py`, `python3 -I`, all three checks pass, output in `out_pinter2010_fig3.txt`).
- The author's PDF draws Fig. 3 as vectors. The script inflates the page's content stream with zlib and reads the coordinates of the mean markers and the SEM band polygons. Nothing in the PDF is executed, and the PDF stays in `local/`.
- **Checks:**
  1. The TH20 markers sit at Table 1's measured angles, within 1°.
  2. Each band is centred on its mean, within 0.003, so the band is mean ± SEM.
  3. Of the 16 sign choices for Table 2's printed cubic, only (+, −, +, −) peaks within the measured range near the stated 95°, and it averages 1.017 over Table 1's angles.
- Check 3 settles R43a's open sign question (derived). The test does not use the cubic; it uses the figure's means and SEMs.
- The values are in `reference/measurements/c_pinter2010_fig3_table1_elbow_torque_angle.csv`: 40 rows (two directions × two adductions × ten angles). Their subject record is in `subjects/muscle-tendon-and-body.toml`.
- The paper gives the sexes' peak torques separately but not their normalised curves. So the table cannot be split by sex, and an equal-weight average of the sexes is not possible from it.

### 2.2 Frey-Law at Pinter's measured angles (printed, not asserted)

Each Frey-Law set angle is mapped to a measured angle by linear interpolation in Table 1 (TH20): the flexion row for flexion, the extension row for extension. The model is then evaluated in Frey-Law's posture, less its relaxed moment.

| Direction | Set → measured | Model, N·m | Frey-Law mean (SD) | z |
|---|---|---|---|---|
| flexion | 15° → 35.0° | 41.7 | 56.4 (13.5) | **−1.09** |
| flexion | 40° → 52.0° | 54.6 | 62.9 (14.8) | −0.56 |
| flexion | 65° → 73.0° | 68.8 | 63.0 (12.9) | +0.45 |
| flexion | 90° → 94.0° | 66.9 | 60.3 (12.6) | +0.52 |
| flexion | 110° → 109.0° | 56.5 | 56.4 (14.0) | +0.01 |
| extension | 15° → 21.5° | 40.8 | 40.2 (11.3) | +0.05 |
| extension | 40° → 35.0° | 42.2 | 50.5 (14.7) | −0.56 |
| extension | 65° → 53.0° | 43.6 | 52.8 (13.6) | −0.68 |
| extension | 90° → 78.0° | 45.3 | 50.7 (11.6) | −0.46 |
| extension | 110° → 98.5° | 45.0 | 45.4 (10.8) | −0.04 |

- R43a estimated −1.04 SD at 35° by interpolating the model between 15° and 40°. The model run at 35° gives −1.09.
- **(judgement)** The transfer is judged: Pinter's posture is not Frey-Law's (humerus at 90° elevation and forearm neutral, against shoulder flexed 25° and forearm supinated).
- At the mapped angles every point lies within 1.1 SD. The original comparison at the set angles stays the test.

### 2.3 The new tests: the shape against measured angles (measured)

The two tests are `elbow_flexion_torque_angle_shape_compared_with_pinter_2010` and `elbow_extension_torque_angle_shape_compared_with_pinter_2010`, in `atlas_arm.rs`.

**The model's posture.**
- The shoulder is flexed 90° and abducted 90° − h, where h is the realised horizontal adduction. This is the only decomposition of the model's shoulder coordinates that leaves the humerus level. It is checked against the target direction (error below 3°; found exact).
- The humerus is then turned until the forearm lies level and forward at 90° of elbow flexion, so that the elbow flexes in the horizontal plane. That turn is +82.3°.
- **(judgement)** +82.3° is past the rotation coordinate's listed range of −92° to +58°. That range is set for the arm hanging (`moromizato2016`). After 90° of flexion, the coordinate's zero points the forearm up, about 90° of anatomical external rotation. The posture itself is ordinary, and the muscle paths depend only on where the bones are.

**Like for like.**
- The muscles are driven by `Protocol::Elbow` (R19c). Pinter's own antagonist EMG was 0.26 (SEM 0.05) in flexion and 0.14 (0.04) in extension, which R19c reads as an upper bound because of crosstalk.
- The torque is net, the relaxed muscles' pull included, as the dynamometer read it.
- It is normalised by the model's average over the same 20 contractions. The model is not scaled, because a size factor cancels.
- SD = SEM × √11. Each point must lie within 2 SD, the Frey-Law rule.

**Flexion** (model average 44.1 N·m; Pinter's normaliser 50 N·m). **FAILS**, worst point TH45 104°: −2.08.

| Measured angle (TH20) | 32° | 38° | 42° | 57° | 69° | 81° | 94° | 105° | 113° | 120° |
|---|---|---|---|---|---|---|---|---|---|---|
| model, normalised | 0.644 | 0.730 | 0.787 | 1.056 | 1.235 | 1.343 | 1.339 | 1.216 | 1.069 | 0.916 |
| Pinter (SD) | 0.599 (0.071) | 0.719 (0.087) | 0.804 (0.075) | 0.949 (0.063) | 1.088 (0.076) | 1.213 (0.067) | 1.315 (0.085) | 1.228 (0.079) | 1.170 (0.138) | 0.996 (0.124) |
| z | +0.64 | +0.13 | −0.22 | +1.70 | +1.93 | +1.94 | +0.29 | −0.16 | −0.73 | −0.65 |

TH45 (31°–118°): +0.43, +0.36, +0.48, +1.29, +1.18, +0.78, −0.47, **−2.08** (104°), −1.83, −0.83.

**Extension** (model average 30.4 N·m; Pinter's normaliser 41 N·m). **FAILS**, worst point TH20 20°: +3.27.

| Measured angle (TH20) | 20° | 23° | 31° | 37° | 49° | 61° | 78° | 92° | 105° | 116° |
|---|---|---|---|---|---|---|---|---|---|---|
| model, N·m | 32.3 | 32.3 | 32.3 | 32.2 | 31.8 | 31.2 | 30.2 | 29.1 | 27.8 | 26.7 |
| model, normalised | 1.063 | 1.065 | 1.064 | 1.062 | 1.047 | 1.027 | 0.994 | 0.958 | 0.915 | 0.878 |
| Pinter (SD) | 0.639 (0.130) | 0.820 (0.125) | 0.959 (0.190) | 1.103 (0.122) | 1.241 (0.141) | 1.241 (0.210) | 1.137 (0.196) | 1.015 (0.187) | 0.941 (0.159) | 0.936 (0.125) |
| z | **+3.27** | +1.95 | +0.55 | −0.33 | −1.38 | −1.02 | −0.73 | −0.31 | −0.16 | −0.46 |

TH45 (24°–116°): +1.59, +0.74, +0.93, −0.35, −1.36, −0.73, −0.87, −0.23, −0.30, −0.32.

**Reading** *(judgement)*.
- **Flexion near extension agrees with Pinter.** At measured angles near 31–42°, the model's normalised flexion torque is within 0.7 SD of the mean. Its misses are elsewhere:
  - from 57° to 81° it is high (up to +1.94 SD);
  - beyond its peak it falls faster than living elbows (−2.08 at 104°, TH45).
- Together with section 2.2, this supports R43a's reading. The Frey-Law 15° failure is largely a comparison at a set angle the men were probably not at. It is not a passive force. It is also not a gross error in the model's near-extension shape.
- **Extension is a real shape miss.** The model's triceps moment is nearly flat with angle, falling 17 % from 20° to 116°. Pinter's extensors rise from 0.64 at 20° to a peak near 50–60° and then fall.
- Near extension (20–23°) the model is far too strong relative to its own average. The triceps' operating lengths in this posture are the place to look (`passive-m1.md` section 3: the triceps' operating length is measured in cadavers only, at 0.789 at 10°).
- These misses are recorded, not tuned. They are not the passive curve's doing: the flagged muscles here are brachioradialis near extension and the triceps' long head in flexion beyond 78°.

## 3. The extrapolation flag (task 3)

### 3.1 Where the measured range is recorded

`models/arm/spec.toml` `[fibre_dynamics.passive]` gains two fields:
- `measured_to = 1.344`: `persad2021`'s JC4, 3.63 µm / 2.7 µm;
- `measured_to_note`, which gives the source, the decision, and the measured operating lengths beyond it (ECRB 1.41–1.43, brachioradialis 1.42, FCU 1.54–1.56).

The builder carries the value into `arm.json` (`fibres.passive.measured_to`) and into the build report. `PassiveCurveDefinition::measured_to` is `None` for the published curve, which is not a measurement's, and `Arm::assemble` checks that the value is positive.

`arm_builder --check` passes. The committed `arm.json` changes by that one field and its note.

### 3.2 The module and where it prints

`crates/biomech_arm/src/passive_range.rs` provides:
- `measured_to(arm)`;
- `beyond_measured(arm, q, tendon)`: every muscle whose relaxed fibres (activation 0) are longer than the range. Each is reckoned with the caller's tendon: rigid, or stretchy in balance.
  - If a stretched tendon has no balance below 5 F0, the rigid-tendon length is given and labelled as an upper bound.
- `flag` and `flags`: one line per muscle, naming the muscle, the pose and its l, with its relaxed tension in N and in F0.

Three unit tests cover the committed range, a curve without a range, and the line format.

Where the flags print:
- **Every strength comparison in `biomech_arm`'s tests.** `common::strength_as` and `common::strength_at` print flags for their pose, given in words, for example "shoulder_flexion 25.0°, elbow_flexion 15.0°, forearm_pronation −75.0° (strength about elbow_flexion)". This covers the Frey-Law, Holzbaur, `pinter2010`, wrist, grip and refit comparisons.
- **The grasp tenodesis test**, at each wrist angle, at the drawn grasp angle and at the bisection's two bounds, before the moment is computed.
- **The committed recording.** `tests/passive_range.rs` reads `models/arm/recordings/elbow-curl.kenrun` on its line model and summarises each flagged muscle's frames and its longest state. It reads the recording only; nothing of the tissue is changed.

### 3.3 What is flagged (measured)

| Where | Muscle, pose, l |
|---|---|
| Frey-Law's posture | brachioradialis at 15° (l 1.423, 52.8 N, 0.22 F0) and 40° (1.369, 0.08 F0); at the mapped 35° (1.385) and 21.5° (1.415) |
| Pinter's posture | brachioradialis near extension, 20–33° (1.350–1.385); the triceps' long head at 78–120° (1.345–1.444, up to 191 N, 0.33 F0, at TH45 118°) |
| The committed 2 kg curl | brachioradialis in 12 of 35 frames (0.00–0.55 s); longest l 1.407 at 0.10 s, elbow 19.4° (rigid tendon, 30.3 N, 0.16 F0) |
| Grasp tenodesis, wrist 60°, fingers closed (90°) | extensor indicis 1.388 (in balance, 4.1 N, 0.11 F0); extensor digitorum 1.372; extensor digiti minimi 1.356 |
| Grasp tenodesis, wrist 60°, fingers open (0°) | extensor indicis **2.005** (rigid-tendon bound, no balance below 5 F0); extensor digitorum 1.578 (4.70 F0). Both come from the wrap artefact in section 4.3 |

- Brachioradialis's flags at full extension agree with its measured operating length, 1.42 (`murray2005isb`, `lieber2005br`): the flag marks an unmeasured force, not a modelling error.
- The triceps' long head beyond 1.34 at the end of flexion, with the humerus abducted, has no measurement to set beside it.

## 4. The grasp tenodesis test (task 3)

### 4.1 The flag

The test prints the flags of section 3.3 and then stops with "extensor_indicis: no equilibrium exists with a tendon force below five times the maximum isometric force". **It still FAILS.** The 5 F0 search limit was not raised and the curve was not capped.

### 4.2 Extensor indicis's lengths (measured; `survey_the_finger_extensors_lengths_against_wrist_and_grasp`, ignored, a printed survey: R43a section 5 item 4)

l with a rigid tendon. The lever about the grasp is −7.4 mm at every angle.

| Wrist | grasp 0° | 5° | 15.8° (drawn) | 45° | 60° | 90° |
|---|---|---|---|---|---|---|
| 60° flexed | **2.005** | 1.229 | 1.253 | 1.316 | 1.349 | 1.415 |
| 30° | **1.899** | 1.124 | 1.147 | 1.211 | 1.243 | 1.309 |
| 0° | **1.791** | 1.017 | 1.040 | 1.104 | 1.136 | 1.202 |

- With the fingers closed and the wrist flexed 60°, extensor indicis reaches l 1.415 (rigid) or 1.388 (in balance).
  - That is beyond the measured range, and is flagged.
  - It is inside R43a's judged plausible range for the living muscle, 1.3–1.45.
  - Its relaxed pull there is 0.11 F0.
- The model's excursion is 0.0022 of l per degree of grasp: 0.20 of L0 over 90°, as R43a derived. `llewellyn2008` measured 0.057 of l for extensor digitorum over full finger flexion.

### 4.3 The cause of the thrown error: a wrap that winds a full turn (measured; derived)

- **Where it is.** The error is not at the closed bound. It is at the bisection's open bound, grasp 0°, 15.8° more open than the drawn fingers.
- **The size of the jump.** Between 5° and 0° extensor indicis lengthens by 0.776 L0 = 45.8 mm at every wrist angle, and extensor digitorum by a similar amount. One full turn round the 7.4 mm knuckle pulley is 2π × 7.4 = 46.5 mm (derived).
- **The mechanism.** The extensors' knuckle cylinders (`arm.json` `grasp.tendons[*].knuckle`) have `sense = "positive"` and `least_turn = +0.785` (45°). `biomech::wrap` takes the turn "between `least_turn` and a full turn more". So when opening the fingers takes the extensor's wrap below 45°, the path winds one more full turn. The flexors' pulleys have `least_turn = −45°` and do not do this.
- **What it means.** The tenodesis test fails because of this path artefact at grasp 0°, which is inside the grasp's range (0°–90°). The passive curve's extrapolation only makes the artefact's 2.0 l impossible to balance.
- **(judgement)** With the extensors' path continuous, extensor indicis at grasp 0° would be near l 1.22, and the test would get past its first bisection bound. Whether the test would then pass was not run.
- **Not fixed here.** The grasp's pulleys belong to the hand/grasp lane, and hand round H2j is running. The fix to examine is the extensors' `least_turn`: perhaps −45° as for the flexors, or 0. It needs that lane's check of the wrap's intent. This is a finding for the lead.

## 5. Data requests (task 4)

Both requests R43a names are in `data-requests.md`:
- `knutson2000`'s full text: section 1.R43a, first row. Annotated: the grasp test now flags extensor indicis beyond the measured range there.
- Human whole-muscle passive force beyond l = 1.34: section 5, high priority. Annotated: each pose that reaches it is flagged.

`pinter2010`'s published Table 2 row is annotated too. It is no longer needed for the test, and the signs were recovered (section 2.1); the published table would confirm them. **No request was sent.**

## 6. For the book pass and the lead

**Chapter quotes that move:**
- `book/src/muscle/whole-arm-1d.md` line 259: 15° "29.0 (31.6) | 56.4 (13.5) | −2.03 SD (−1.84)". Now 27.9 N·m less relaxed (29.0 as built), −2.11 SD.
- `book/src/accuracy/disagreements.md` line 93; `book/src/joints/passive-elbow.md` lines 180 and 213; `book/src/arm/limits.md` line 50. These quote −2.03 SD and should give the like-for-like −2.11, the mapped-angle −1.09, and the `pinter2010` results.
- `book/src/arm/grasp.md` line 65, `passive-elbow.md` line 181, and `disagreements.md` line 129 say that the tenodesis test fails from the curve's extrapolation. The thrown error is the wrap artefact of section 4.3. With the fingers closed, extensor indicis is beyond the measured range (1.39–1.42), but in balance.

**The book's elbow-strength laboratory** (`crates/biomech_labs/src/labs/arm/elbow_strength.rs`) still plots the model against Frey-Law unsubtracted. It should take `strength_less_relaxed` as the test now does; its quotes would move by up to 1.1 N·m.

**For the lead:**
1. **The grasp extensors' `least_turn`** (section 4.3), for the hand/grasp lane.
2. **The model's extension torque–angle shape** (section 2.3): nearly flat, against Pinter's rise to 50–60°. The triceps' operating length in vivo remains R29b's open data request.
3. **The flexion shape** passes near extension but falls too fast beyond 100° (−2.08 SD, TH45).

## 7. Built

| File | Change |
|---|---|
| `crates/biomech_arm/src/passive_range.rs` (new) | The measured range, `beyond_measured`, `flag`, `flags`; 3 unit tests |
| `crates/biomech_arm/src/strength.rs` | `relaxed_moment`, `strength_less_relaxed` |
| `crates/biomech_arm/src/definition.rs`, `lib.rs` | `PassiveCurveDefinition::measured_to` (optional, checked positive) |
| `crates/arm_builder/src/{spec,main}.rs` | `[fibre_dynamics.passive] measured_to`, `measured_to_note` → `arm.json` and the build report |
| `models/arm/spec.toml`, `arm.json`, `build-report.md` | `measured_to = 1.344` and its note; regenerated |
| `crates/biomech_arm/tests/atlas_arm.rs` | Frey-Law less relaxed, with the mapped printout; the two `pinter2010` tests |
| `crates/biomech_arm/tests/common/mod.rs` | `pose_words`, `flag_passive_range`; the strength helpers print flags |
| `crates/biomech_arm/tests/grasp.rs` | Flags in the tenodesis test; the ignored survey of the finger extensors' lengths |
| `crates/biomech_arm/tests/passive_range.rs` (new) | The committed curl recording, flagged |
| `crates/biomech_arm/tests/strength_refit.rs`, `muscle_dynamics.rs` | Frey-Law points less relaxed |
| `reference/measurements/c_pinter2010_fig3_table1_elbow_torque_angle.csv` (new), `subjects/muscle-tendon-and-body.toml` | `pinter2010`'s 40 rows and subject record |
| `tools/research/m2/pinter2010_fig3.py`, `out_pinter2010_fig3.txt` (new) | The figure reading and its three checks |

## 8. Checks

- **Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, `-j 4`, `nice -n 10`, 45 W, before the merge with `aace7ce5`): **1,488 passed, 26 failed, 125 ignored.**
  - **2 are this round's new measured tests:** the two `pinter2010` tests (section 2.3).
  - **24 are the base's**, the same 24 H2i lists:
    - wrist strength ×3;
    - carpus round 5's three;
    - fibre lengths ×2;
    - ECU's deviation arm;
    - Frey-Law (now −2.11);
    - the flexed-wrist grip;
    - the held-weight squeeze;
    - tenodesis (section 4);
    - the CT windows ×2;
    - the ulnar strains ×2;
    - the hand's six;
    - the headless render (environmental).
- **After the merge** with `aace7ce5`: carpus round 6 stages a pisiform variant and changes only `arm.json`'s pisiform note. Rerun on the merged tree:
  - `arm_builder --check` passes;
  - the `biomech_arm` unit tests: 76 passed;
  - `passive_range` and `strength_refit` pass;
  - `atlas_arm` fails 3: Frey-Law and the two `pinter2010` tests, as before;
  - `grasp` fails 2: the base's held-weight squeeze and tenodesis;
  - `carpus_round6` fails 3: that round's own reported measured misses (pisiform turns, pisohamate span, FCU's sign change).
  - So the merged tree's expected total is the base's 27 plus this round's 2. The full workspace was not rerun after the merge.
- `cargo clippy --profile measure --workspace --all-targets -- -D warnings`: clean.
- `cargo fmt --check` on `arm_builder` and `biomech_arm`: only `arm_builder/src/elbow/seating.rs`, which this round did not touch.
- `python3 -I tools/research/m2/pinter2010_fig3.py <pdf>`: 3 of 3 checks.
- `python3 tools/book/sources.py check`: 2,467 sources ok. The new `measured_to` parameter is in the register (`models/arm/register/arm.toml`).
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- `proofs/check.sh`: not run; no proof was touched.
- Disk: 51 GB free at the lowest; the measure profile only, plus the book's WebAssembly release build (`target/` 6.8 GB before it).

## Sources

No new registry ids. New data:
- `c_pinter2010_fig3_table1_elbow_torque_angle.csv`, from `pinter2010`, registered by R43a; its note is updated.
- the `pinter2010` subject record.

Used: `freylaw2012`, `pinter2010`, `persad2021`, `murray2005isb`, `lieber2005br`, `ljung1999`, `lieber1997acta`, `lieber1997fcu`, `lieber1996fcu`, `llewellyn2008`, `knutson2000`, `moromizato2016`, `lee2015-finger`, `bazzucchi2006`, `arney2025`, `kohn2018`.
