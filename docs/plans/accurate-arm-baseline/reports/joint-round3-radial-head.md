# Joint round 3: the radial head's dish, the notch's incongruity, the radial head's play, and the 90° valgus rigs

Written on 2026-11-17 by one delegated implementation task, on branch `worktree-agent-a53d57c1531b79ccf` (base `feature/accurate-arm-baseline` at 96e4e28d, R16 at 13cfc748). Specifications: `r15-radial-head-dish.md` (R15, tests T1–T6), `r16-pb-footprints-annular.md` (R16, arriving mid-round: the ring's stiffness, the oval head and the two cadaver rigs), the owner's approval of 2026-11-17 and the coordinator's R16 instructions. It follows `joint-round-seating-ligaments.md` and `joint-round2-pb-wrap.md`.

**In one paragraph.** Everything asked for is built. The atlas elbow is unchanged bit for bit (`arm_builder` rewrites only `elbow-seated.json` and `elbow-seated-report.md`), and the seated elbow stays an option. Within the seated elbow, the dish fit, the 2.0 mm depth and the incongruity are on by default, as approved. The radial head's play is a new option, off by default. **Most acceptance tests fail, and are reported as failures.** The incongruity behaves much as Eckstein measured. T3 passes four of its six checks and is just under at 1280 N: 54.7 % in contact against 55–80 %. Fitting the dish in neutral rotation centres it there, and the dish's tilt on the neck becomes 8.0°, inside the published 4.2–9.8°. But a rigid radius then rim-loads in every other rotation, the atlas's held supination among them. That breaks one seated check that used to pass: the joint now overlaps by 0.37 of the cartilage thickness. R16's ring, with the oval head, moves the head only 0.74 mm through rotation, against about 2 mm measured. The radial share rises from 12–24 % to 31–45 % at neutral (53 % at 0° with the play), but its mean stays at about 40 %, against 50–60 %. In the copies of the two cadaver rigs, the anterior-bundle-cut joint matches Roth's secant when the joint's slides are free. In Solitro's load-controlled rig it gives way between 2 and 5 N·m.

## 1. What was built, and the toggles

| Item | Option | Default | Where |
|---|---|---|---|
| 1. Dish fitted in neutral rotation; the tilt relabelled a derived seating rule, with the published angles printed beside it | `[seated.dish] fit_rotation_deg` (0 = thumb-up; the atlas pose is −77.4°) | on for the seated elbow (owner) | `arm_builder` `elbow/seating.rs`; report lines "Radial head dish" and "Dish tilt" |
| 2. Dish depth 2.0 mm at the cartilage, from the rim line (`luenam2021`) | `[seated.dish] depth_mm` | on for the seated elbow (owner) | as above |
| 3. Notch incongruity, R15's g(θ, u) | `HumeroulnarDefinition::incongruity` (in `elbow-seated.json`), switched off by `ElbowOptions::congruent_notch`, or by `ELBOW_NOTCH=congruent` in `real_elbow.rs` and `real_elbow_seating.rs` | on for the seated elbow (owner); absent from `elbow.json` | `biomech_arm::elbow_incongruity` (new), `[seated.incongruity]` |
| 4. Radial share with varus–valgus free | the test itself | — | `real_elbow_seating.rs::axial` (slides + valgus free); T4 in `real_elbow_round3.rs` |
| 5. Test (b) and C4 replaced by copies of the Roth and Solitro rigs | the test itself | — | `real_elbow_round3.rs::valgus_rigs_at_90_against_roth_and_solitro`; (b) removed from `posterior_bundle_fan_against_r14l`, C4 from `cut_states_against_r14l` |
| 6. Radial head play: two slides of the radius on the ulna square to the forearm's axis, a ring spring, the oval head | `ElbowOptions::radial_play: Option<RadialPlay>`; `RadialPlay::r16()` gives R16's derived values | **off** | `biomech_arm::radial_play` (new); `real_elbow.rs` (slides `radius_play_dorsal`, `radius_play_lateral`; element `annular_play`) |

**Bit-exactness.**
- `cargo run -p arm_builder` changed only `elbow-seated.json` and `elbow-seated-report.md`. `elbow.json` carries no incongruity: the field is skipped when absent.
- With `radial_play` off and `congruent_notch` false, the atlas elbow takes exactly the code path it took before. The congruent path calls the old `Revolution::patch` unchanged.
- The atlas `real_elbow.rs` suite gives its pinned numbers (section 4).

**Other code changes.**
- `SeatingDefinition::radial_neck` is a new optional field: the radial neck's own axis, fitted by the builder. It is used only by reports and tests (T5).
- `ElbowState::annular` and `RealElbow::annular` are new.
- There is a new error, `ElbowError::PlayAndFree`: the radius cannot be both freed on its notch and given play in its ring.

### 1.1 The dish (items 1, 2)

From `elbow-seated-report.md`:

- **Fit.** The dish is a 12.3 mm sphere (`griswold2023`), 2.00 mm deep, with a 33.1° half-angle (13.45 mm across the rim). R15's 33.4° used a different rim radius. The radius slides 0.63 mm towards the elbow; the old 2.84 mm dish needed 1.47 mm. The dish's axis faces the capitellum's centre with the forearm at 0°.
- **Tilt on the forearm's axis.** 16.0°, as before. The capitellum's centre is 3.26 mm off the axis, and rotation about the axis does not change that angle.
- **Published angles beside it.**
  - Neck axis on the forearm's axis: 8.1° here, fitted to edge crossings 14–22 mm below the tip (R15 had 8.3°). Published: 5.1 ± 2.2° (`velasquezgarcia2026`, abstract).
  - Head on its neck: **8.0°** here, inside the published 4.2–9.8°. The supinated fit gave 15.2° (R15).
  - So the neutral fit brings the dish's orientation on the radius into the published range. **(judgement)** That supports Geyer's congruence finding as the right seat.
- **In the atlas's supination (the reference pose).** The capitellum's centre is 73.7° from the dish's middle, and the least gap over the dish is −1.73 mm: the rim cuts into the capitellum. Every test that holds the forearm in the atlas pose now rim-loads (section 4).

### 1.2 The incongruity (item 3)

- **The gap.** g = min(0.3((θ−55)/25)², 0.3((θ−150)/20)², 1.0) mm × (1 + 1.45u²), added to the clearance of each patch point of the notch along the trochlea's normal.
- **θ, along the notch.** Mapped linearly from the coronoid end of the model's notch (the end facing forward in the seated pose: 1.391 rad) to the olecranon end. The model's notch spans 191°, against Eckstein's 180°.
- **u, across the notch.** Runs from −1 to 1 over the notch's extent along the trochlea's axis.

### 1.3 The play (item 6; R16 section 2)

- **The slides.** The radius gets two slides on the ulna, dorsal and lateral, square to the forearm's axis in the reference pose. The slides move the whole radius: the distal radio-ulnar joint does not hold its far end, the same simplification as `radius_free`.
- **The ring spring.** A spring at the head's point on the forearm's axis, at R16's derived whole-joint secants (`biewener2019`, full):
  - 40/1.55 = 25.8 N/mm front to back (the mean of 1.5 mm anterior and 1.6 mm posterior under 40 N);
  - 40/0.7 = 57 N/mm sideways.
  - **Label: derived.** These are joint values, not the ring's.
- **The oval head.**
  - Size: 23.95 × 21.86 mm (`deschrijver2019`, full).
  - Effect: the spring's rest position moves towards or away from the radial notch (lateral) by the oval's support, which changes by up to 1.05 mm as the radius turns. The energy's dependence on the turn gives a consistent torque about the axis.
  - Orientation: the long axis points at the notch in neutral rotation. This is **constructed**, because R16 does not give the orientation `deschrijver2019` measured.
- **Not done.** The PB attachments were not moved, as instructed (R16 section 1.3).

## 2. R15's tests T1–T6 (`tests/real_elbow_round3.rs`)

Seated elbow, line bundles, no gravity, muscles relaxed. The forearm's rotation is set by each test and not balanced. "Rigid" is the default model; "play" is `RadialPlay::r16()`.

### T1: the dish's bearing at the seat (neutral rotation). **FAIL** (2 of 4 cases)

| Flexion | Unloaded | 100 N axial | Band |
|---|---|---|---|
| 11.9° (the seat) | 13.8°, gap +0.38 mm: pass | 12.5°: pass | ≤ 20° from the dish's middle |
| 90° | 30.4°: **FAIL** | 21.5°: **FAIL** | |

- The bearing is measured on the dish, from its sphere's centre. The rim is at 33.1°.
- The unloaded rest at 90° shifts the ulna on the trochlea, and with it the dish, which no longer faces the capitellum's centre.
- The dish's axis lies 16.0° from the forearm's axis. The published composite is 9.8–12.2°; the atlas was expected above it.

### T2: the rotation sweep at 100 N. **FAIL** (rim loading off neutral)

| | Flexion | −77.4° (atlas) | −45° | 0° | +45° | Pronated against supinated area |
|---|---|---|---|---|---|---|
| Rigid | 30° | 26.1°, 30 mm², 62 N | 25.4°, 34 mm², 41 N | **16.9°**, 74 mm², 38 N | 22.6°, 51 mm², 60 N | 51 > 34: pass |
| Rigid | 90° | 26.0°, 30 mm², 71 N | 25.3°, 35 mm², 49 N | 21.5°, 56 mm², 36 N | 22.2°, 51 mm², 53 N | 51 > 35: pass |
| Play | 30° | 26.6°, 28 mm², 41 N | 24.0°, 44 mm², 32 N | **18.4°**, 72 mm², 50 N | **19.2°**, 71 mm², 56 N | 71 > 44: pass |
| Play | 90° | 26.5°, 28 mm², 47 N | 24.7°, 36 mm², 32 N | 21.6°, 59 mm², 47 N | 21.7°, 53 mm², 48 N | 53 > 36: pass |

Each cell gives the bearing angle (band ≤ 20°; rim at 33.1°), the radiocapitellar area and the radiocapitellar force.

- **Area.** The area is larger in pronation, as measured (`smithson2021`: 81.6 against 67.5 mm²).
- **Force.** The radiocapitellar force varies by up to 2× with rotation, where `hwang2018` found no significant difference.
- **The play's effect.** The head moves 0.45–0.86 mm under load, which recentres the dish only slightly.

### T3: Eckstein's notch test (radius removed, ligaments cut, 90°, load on the bisector, turns held). **FAIL** (2 of 6 checks)

| Load | Contact (incongruent) | Centre 90–120° | Peak | Check | Congruent notch |
|---|---|---|---|---|---|
| 10 N | 6.0 % | 0 | 1.06 MPa | 5–20 %: pass | 9.5 % |
| 40 N | 15.2 % | 0 | 2.14 | | 18.6 % |
| 80 N | 19.7 % | 0 | 3.01 | bicentric: pass | 24.8 % (centre in contact) |
| 160 N | 25.6 % | 0 | 4.18 | centre < ¼ peak: pass | 35.5 % |
| 640 N | 43.5 % | 28 mm², 2.55 MPa | 7.85 | centre < ¼ peak: **FAIL** (0.32) | 62.1 % |
| 1280 N | 54.7 % | 65 mm², 6.76 MPa | 10.76 | 55–80 %: **FAIL** (just under) | 70.0 % |

The contacts merge between 160 and 640 N (band 160–1280 N): pass.

- **Against Eckstein.** Eckstein measured about 10 % at 10 N and 64–73 % at 1280 N, merging at 640–1280 N.
- **The denominator.** The model's notch patch (736 mm²) includes rims that even the congruent notch never touches (70 % at 1280 N). So the contact fraction is a fraction of a larger face than Eckstein's notch outline **(judgement)**.
- **What the incongruity changes.** It halves the low-load area, keeps the centre free to 160 N, and gives the bicentric pattern.

### T4 and T6: the radial share with varus–valgus free, 100 N (and 1000 N at 0°). **FAIL**

The band is 39–75 % per condition and 50–60 % in the mean. Each cell is the radial share in %.

| | Rotation | 0° (100 N / 1000 N) | 30° | 60° | 90° | Mean |
|---|---|---|---|---|---|---|
| Rigid, incongruent | −45° | 42.1 / 35.7 | 29.2 | 27.7 | 30.2 | |
| | 0° | 40.7 / 44.7 | 38.2 | 33.3 | 31.1 | |
| | +45° | 60.9 / 49.1 | 52.2 | 46.2 | 44.9 | **40.4** |
| Rigid, congruent | 0° | 23.6 / 37.1 | 19.0 | 14.5 | 12.3 | 36.6 |
| Play, incongruent | −45° | 30.6 / 36.7 | 25.1 | 23.6 | 23.1 | |
| | 0° | 53.1 / 42.8 | 51.4 | 45.4 | 42.2 | |
| | +45° | 58.3 / 44.3 | 49.1 | 44.8 | 43.0 | **40.9** |
| Play, congruent | | | | | | 37.5 |

- **The incongruity's effect.** At neutral the share roughly doubles or triples: 12–24 % congruent against 31–45 % incongruent, and 42–53 % with the play.
- **Supination.** Supination stays low, because the dish rim-loads there.
- **Varus–valgus.** With it free, the joint turns 0.0–1.0°.
- **The mean.** About 40 % with or without the play.
- **T6 (ulnotrochlear area at 100 N with the incongruity, band 44–110 mm²).**
  - Rigid: 65–106 mm², except 111 and 114 mm² at 60° and 90° in neutral (**FAIL**).
  - Play: 83–101 mm²: all pass.
  - Congruent: 100–300 mm².

### T5: the sagittal offset (`geyer2025`) and the head's travel (`baeyens2006`). **FAIL**

Measured, as Geyer does it, on the radial neck's own axis, which turns with the radius. Elbow extended (0°), unloaded rest.

| | Supination (−77°) | Neutral | Pronation (+76°) | Change | Head travel on the ulna |
|---|---|---|---|---|---|
| Seated pose, unbalanced | +0.79 mm | | | | |
| Rigid | +0.70 | −0.43 | −3.02 | 3.73 mm | — |
| Play | +0.52 | −0.67 | −2.40 | 2.92 mm | **0.74 mm** |
| `geyer2025` (medians) | +2.4 (IQR 1.5–3.2) | | +0.7 (0.3–1.4) | 1.7 | `baeyens2006`: 1.96 ± 0.24 |

- **Direction.** The change has the measured sense: more dorsal in supination.
- **Size.** It is twice the measured change, and the pronated head lies anterior of the centre, not dorsal of it. The oval head turns the neck's offset line, and the rigid radius turns its neck about an axis 3.26 mm from the capitellum's centre.
- **The ring.** R16's ring lets the head travel 0.74 mm, against 1.5–2.5 mm. Most of the travel comes from the oval's 1.05 mm, acting sideways.

### R16 (ii): 40 N on the proximal radius, stripped (`biewener2019`). Pass by construction

The head moves 1.50 mm anteriorly, 0.69 mm laterally and 1.50 mm posteriorly, against 1.5, 0.7 and 1.6 mm. This checks the build; the spring is these secants.

## 3. The 90° valgus rigs (item 5; R16 section 3)

R14l's derived 17–39 N/mm of missing medial stiffness is **withdrawn**: R16 shows it came from comparing a secant with a tangent. The 0.9–1.3 N·m/° secant comparison is removed from the posterior-bundle test and from C4.

**Roth-type rig** (`roth2021`):
- Displacement control, 0–5° valgus from the rest at 90°.
- Forearm fully supinated (−85°), the capsule, LCL and extensor-origin groups kept.
- Two readings: every other freedom held (R16's judgement), and the slides and axial turn balanced at each angle.
- The secant is the torque at 5° divided by 5°; the slope is fitted over 2.5–5° (chosen).

| PB | State | Reading | Torque at 5° | Secant (band) | Slope (band) |
|---|---|---|---|---|---|
| single | intact | all held | 7.98 N·m (6.2–7.1) | 1.60 (1.25–1.42) **FAIL** | 1.85 (1.28–3.17) pass |
| single | intact | slides free | 4.39 | 0.88 **FAIL** | 1.09 **FAIL** |
| single | AB released | all held | 6.61 (1.9–3.3) | 1.32 (0.38–0.66) **FAIL** | 1.83 (0.57–1.89) pass |
| single | AB released | slides free | 2.20 | **0.44 pass** | **0.66 pass** |
| `pb_wrap` | intact | all held / slides free | 7.88 / 3.84 | 1.58 / 0.77 **FAIL** | 1.83 pass / 0.97 **FAIL** |
| `pb_wrap` | AB released | all held / slides free | 6.19 / 1.97 | 1.24 **FAIL** / **0.39 pass** | 1.71 pass / 0.57 **FAIL** (edge) |

**(judgement)** Holding every freedom jams the radial head into the capitellum: 5° about an axis through the joint centre pushes the lateral side about 1.7 mm into it. That makes cutting the anterior bundle almost irrelevant. With the slides free, the released state is Roth's, but the intact joint is too soft.

**Solitro-type rig** (`solitro2021`):
- Load control, 0.5–5 N·m at 90°, neutral rotation.
- Slides and axial turn free. Flexion is held: freed, with no muscles or gravity, it ran 45–95° away.
- Run with the capsule and LCL on, and off.

| PB | Capsule + LCL | Intact slope (1.52 ± 0.51) | AOL cut: slope (0.94–1.58) | Neutral zone (+3.69 ± 1.65°) | Secant at 2 N·m (≤ 0.41) |
|---|---|---|---|---|---|
| single | on | 1.25 pass | **0.06 FAIL** (4.4° at 0.5, 6.5° at 2, 56° at 5 N·m) | +2.90° pass | 0.31 pass |
| single | off | 1.24 pass | no balance **FAIL** | — | — |
| `pb_wrap` | on | 1.23 pass | **0.05 FAIL** (60° at 5 N·m) | +4.61° pass | 0.23 pass |
| `pb_wrap` | off | 1.23 pass | no balance **FAIL** | — | — |

**Reading (judgement).** Up to 2 N·m the cut joint is like the cadavers (neutral zone, secant). Between 2 and 5 N·m it gives way, opening to 56–60°, where Solitro's joints stayed linear to 5 N·m. So the model still lacks a restraint at large valgus after the anterior bundle is lost. The candidates are the coronoid's and the radial head's bony buttress at large opening, or a posterior bundle that is too slack. It is a tangent failure, not the secant one R14l chased.

## 4. The real-elbow suites and the 2 kg curl

**Atlas suite (`tests/real_elbow.rs`, default).** Unchanged.
- 6 passed and 1 failed, the ignored end-of-flexion test, as before.
- The 2 kg line-elbow curl gives its pinned numbers: 0.021°, 8.693 J, 1735 steps, 18.5 s.

**Seated suite (`ELBOW_DEFINITION=seated`, ignored tests included): 1 passed, 7 failed.**
- **Failing as in the joint rounds:** the atlas notch, loose coordinates at zero, moment arms, the strain survey (112 %, now 112 %), the end-of-flexion test (149 %), and the curl's pinned numbers.
- **New failure:** `the_joint_stays_congruent_and_turns_about_one_axis_through_flexion`. With the forearm relaxed and hanging, the joint overlaps by 0.365 of the cartilage thickness, against a limit of 0.25. This is the dish's rim in the atlas's supination (section 1.1).

**The 2 kg curl, seated, once** (release, `nice -n 10`, the forearm held in the atlas's supination):

| | Seated, joint round 2 | Seated, round 3 |
|---|---|---|
| Largest stray from the wanted bend | 0.027° | **0.109°** |
| End of the bend | 110.00° | 110.00° |
| Steps / wall time | 2162 / 24.8 s | 2267 / 21.6 s |
| Fibre work | 9.211 J | 9.193 J |
| Peak joint force (ulnar / radial) | 369 N | 369 N (264 / 132) |
| Holding force at the end | 235 N | 249 N |
| Largest slide / tip or twist | 1.32 mm / 2.50° | **2.04 mm / 7.29°** |
| Deepest cartilage overlap | 23.8 % | **66.4 %** |
| Elastic energy in ligaments / cartilage at the end | 16.1 mJ / – | 30.2 / 113.8 mJ |

The curl runs, but the rim-loaded supinated dish pushes the forearm 2 mm and tips it 7°. The tissue curl (`tissue_lift.rs`, about 16 min) does not read the seated elbow, so it was not run.

**`real_elbow_seating.rs` (ignored tests included): 7 passed, 2 failed.**
- **Failing as before:** the carrying angle and the forearm-axis distance.
- **The radial share, now with varus–valgus free, in the atlas's supination:**
  - seated: 73.6 / 47.4 / 37.7 / 34.4 % at 0° for 100 / 250 / 500 / 1000 N, and 50.2 / 42.2 / 49.6 % at 30 / 60 / 90°;
  - atlas: 21.4–41.0 % at 0°, 10–17 % at 30–90°.
  - The ulnotrochlear area at 100 N is 80–96 mm² on the seated elbow (77 ± 33: pass); it was 202–226 mm².
- **The posterior-bundle test.**
  - (a) slack to 60° now **fails** for every variant. Unloaded, the largest sub-band is 2.3–4.3 % strained at 10°.
  - (c) gives 12.9 % (single bundle), 13.2 % (fan) and 14.6 % (wrap), all fail. The late variant gives 7.7 %, a pass.
  - The cause is the supinated rim loading and the shorter radius slide: they shift the forearm at rest. **(judgement)** It should be re-judged in neutral rotation.
- **Cut states (C3).**
  - Seated intact valgus at 30/60/90/120°: 4.45 / 3.73 / 2.94 / 1.61°, against `liu2022mcl`'s 4.76 / 3.70 / 2.52 / 1.17°. Before this round: 2.75 / 2.39 / 2.24 / 1.25°.
  - AB cut at 30°: 6.91°, inside the derived 6.4–12.2°.
  - C5 still finds no balance.
  - L1 fails in varus without the extensor group, as before.

## 5. Values, sources and labels

- **Inputs, measured:**
  - `luenam2021` (full): dish depth 2.03 mm;
  - `eckstein1993`, `eckstein1994` (full): incongruity magnitudes and sectors;
  - `deschrijver2019` (full): head 23.95 × 21.86 mm;
  - `biewener2019` (full): 40 N movements.
- **Derived:**
  - the dish's tilt (a seating rule);
  - the ring's 25.8 and 57 N/mm (whole-joint secants, R16);
  - the neutral seat (R15's judgement from `geyer2025`, full).
- **Constructed:**
  - the incongruity's quadratic shape;
  - the linear mapping of the arc onto the model's 191° notch;
  - the oval's orientation (long axis at the notch in neutral).
- **Chosen:**
  - the neck slices (14–22 mm, R15);
  - Roth's slope window (2.5–5°);
  - holding flexion in the Solitro rig.
- **Printed beside the model, not used:**
  - `velasquezgarcia2026`, `swieszkowski2001` (abstracts);
  - `kadel2020` (full).
- **Registry.** None of the new sources is registered yet. Ids as proposed by R15 and R16:

| Proposed id | Proposed by | Used for |
|---|---|---|
| `luenam2021` | R15 | dish depth |
| `eckstein1993`, `eckstein1994` | R15 | incongruity |
| `geyer2025` | R15 | seat rotation, T5 |
| `kadel2020`, `velasquezgarcia2026`, `swieszkowski2001` | R15 | printed angles |
| `deschrijver2019` | R16 | oval head |
| `baeyens2006` | R16 | T5 travel (abstract) |
| `biewener2019` | existing | ring stiffness |
| `roth2021`, `solitro2021` | existing | rigs |

## 6. Checks

- **`arm_builder`:** rebuilt. Only `elbow-seated.json` and `elbow-seated-report.md` change.
- **Workspace (release, `--no-fail-fast`, after merging the base with R16):** 1,143 passed and 4 failed. All four are among the known seven: wrist strength, supraspinatus, the atlas 2 kg curl stray, and `a_muscle_held_at_both_ends_pulls…`.
- **clippy** (`biomech_arm`, `arm_builder`, all targets): clean.
- **rustfmt:** run on the changed files, which changed only lines this round wrote.
- **`./book/build.sh`** (WASM and the sources check): built. The check asks that a spec `source` be a registered id. So `[seated.incongruity] source` is empty, and Eckstein's papers are named in the note until the registry has them.
- **labcheck:** 100 laboratories, 0 failed.

## 7. For the owner

1. **The neutral seat makes the rigid radius rim-load in the atlas's supination**, which is where every held-forearm test and the curl run. It breaks one seated check that used to pass: `the_joint_stays_congruent…` overlaps by 0.37 of the thickness. Alternatives:
   - keep it, and run the seated tests in neutral rotation;
   - turn the play on by default;
   - seat in supination again.
   R16's ring as derived is too stiff to recentre the head (0.74 mm of travel against about 2).
2. **Should the play be stiffer or softer?** The 40 N secants are whole-joint values with the head pressed into the notch. Through rotation the head would need about half that stiffness, or a laxity, to travel 2 mm. Neither has a source.
3. **The oval head's orientation** is constructed. `deschrijver2019`'s measured orientation of the long axis in neutral should be read and used.
4. **T3's denominator.** Restrict the notch patch to the articular outline, so that the fraction is comparable?
5. **The valgus rigs.** The cut joint gives way between 2 and 5 N·m in Solitro's rig. Which restraint to look at next: bony buttress, posterior-bundle tension or transverse ligament?
