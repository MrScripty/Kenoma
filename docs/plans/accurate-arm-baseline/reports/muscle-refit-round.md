# Muscle refit round: activation matched to each strength study, brachialis's elbow lever, one specific tension for every study

Lane F, 2026-11-19. Base `feature/accurate-arm-baseline` at `a41a02f0` (carpus round 2 and shoulder round 3 merged). Source rounds: R19c (`reports/r19c-strength-test-activation.md`), R20a (`r20a-flexor-moment-arms-extension.md`), R19d (`r19d-curl-capacity-twitch.md`), shoulder round 3, carpus round 2 and line-model round 2 (wrist). The owner approved the items on 2026-11-19.

**Labels**, as in R19c and R20a:
- "measured": a source's number;
- "computed here": this round's code (`crates/biomech_arm/src/strength.rs`, `crates/biomech_arm/tests/strength_refit.rs`, `tools/research/refit/brachialis_mri.py`);
- **derived**: from sourced values and a stated rule;
- **(judgement)**: a reading no source states.

The twitch's deactivation time is not changed (pending with the owner).

## Summary

| Item | What was done | Result |
|---|---|---|
| 1. Per-study activation rules | `biomech_arm::strength`: a `Protocol` for each study's conditions, each value with its source and the subjects' metadata (`Record`). Every strength comparison of the line model uses its study's protocol. The rule before this round is `Protocol::Full`. | With the rules (before the refit) the wrist's comparisons fall from RMS z 2.55 (mean +1.13) to 1.53 (mean −0.70); the elbow's and shoulder's rise (the rules take 4–25 % off the model's moments there). |
| 2. Brachialis's elbow lever | **15.6 mm, interim** (`murray1995`'s two cadaver arms, R20a), used by the builder. The builder now takes every elbow lever **where the muscle crosses the joint line**; a wrap may carry a **measured layer**. Brachialis's layer, measured here on MULTIS MRI (donor 005): **7.8 mm thick, 1.5 mm off the cortex**, which on the atlas humerus gives **14.3 mm**, 0.57 of the cadavers' SD from the interim value. | Brachialis's lever 11.4 → 15.5 mm at 0–40°. Elbow flexion at 15° against `freylaw2012`: 29.6 → 33.1 N·m (rule unchanged). The joint-line rule also moved brachioradialis 13.2 → 14.1 mm and ECRL 4.9 → 4.0 mm; the other elbow wraps are held by their end points. |
| 3. Specific tension refitted to every study | One factor fitted, in z-scores, to **67 comparisons of 9 studies** (each study counted once): **1.155 (SE 0.117) × 50.8 = 58.7 N/cm² (SE 5.9)**, now in `spec.toml`. | RMS z over the 67: **2.40** before the round → 2.19 with the rules at 50.8 → **1.89** after the refit. Every point counted once gives 1.266 (SE 0.049); Holzbaur's men alone 1.442 (SE 0.071). |
| 4. Re-checks | `freylaw2012` at 15° and 40°; the curl lab's 8.5 kg; supraspinatus. | 15°: **−1.87 SD** (−1.98 before); 40°: **−1.19 SD** (−1.09). The model now raises **11.0 kg** in the lab's move (11.5 kg stops at 0.18 s); the lab's measured 8.5 kg stands. Supraspinatus unchanged (geometry only). |

Commits: `3f76e60d` (levers and the brachialis layer), `29f307a2` (the rules and the refit), then the records.

## 1. Activation matched to each study

### 1.1 What was built

`crates/biomech_arm/src/strength.rs` (new; the library, so a laboratory can use it):
- `Group::of(name)` sorts the 48 muscles: the elbow's own (biceps, brachialis, brachioradialis, pronator teres, anconeus, triceps); FDS; FDP with FPL; the long extensors of the fingers and thumb; the forearm's other muscles (abductor pollicis longus among them **(judgement)**: it ends on the first metacarpal and deviates the wrist radially); the shoulder's.
- `Protocol::activation(effort)` gives a muscle's activation from its group, whether it pulls the tested way, the direction of the effort and the joint's angle. Every activation lies between rest (0.01) and 1 (unit test).
- `Protocol::record()` gives the sources, the subjects, the conditions and which values are judged.
- `strength(arm, coordinate, q, protocol)` is the strength evaluation of `tests/common::strength` with the protocol's activations. `Protocol::Full` reproduces the old rule (unit test).

### 1.2 The rules

Values are activations (0–1). VA is voluntary activation, **0.96** (`arney2025` 96.0 (SD 3.7) % in 14 young men, 24.0 y, 1.79 m, 81.9 kg, by TMS; `kohn2018` 93.0 (5.2) % in 11 men, 23 y; R19c's central value). It is measured for the elbow flexors and applied to every prime mover **(judgement)**.

| Protocol (tests) | Prime movers | Finger muscles that pull the tested way | Finger muscles that pull the other way | Other antagonists | Sources; subjects |
|---|---|---|---|---|---|
| `Delp1996FlexionExtension` (`delp1996` flexion and extension) | VA, falling linearly from 40° to **0.4×** at the end of the range where the agonists are longest **(the shape is a judgement; the 0.4 is measured)** | VA × the same fall (fingers held flexed by bands; the men told to include them) | 0.12 (`seo2008` least grip, 0.11–0.12) | flexion: wrist extensors **0.25** from 40° of extension to 20° of flexion, rest beyond; extension: 0.05 | `delp1996` (full), `seo2008`; 10 healthy men, 23–33 y, size not given |
| `Delp1996Deviation` (`delp1996` deviation; every gripped deviation **(judgement)**) | VA | flexors **0.30**, extensors **0.15** (**judged**: no finger-flexor EMG in deviation exists) | as left, except the finger extensors at **0.63** in radial pulls (`rezende2023`) | ulnar pulls: radial deviators **0.26** (`rezende2023`, FCR); radial pulls: rest | `delp1996`; `rezende2023` (22 adults, 14 F 8 M, 24.5 y, figure read) |
| `HandleGripped` (`yoshii2015`, `ikeda2025`, `ladelfa2015`, `plewa2016`, Holzbaur's wrist **(judgement)**) | VA | flexion: FDS **0.57**, FDP **0.76**; extension: finger extensors VA **(judged)** | flexion: finger extensors 0.10 **(judged)**; extension: FDS 0.19, FDP 0.17 | flexion: 0.12; extension: 0.11 | `seo2008` preferred grip; 6 M + 6 F, 18–35 y (27.1, SD 5.4) |
| `Seo2008(grip)` (`seo2008`'s men, taken at the preferred grip **(judgement)**) | FCR (and FCU, PL) 0.68/0.76/0.84 in flexion; ECR (and ECU) 0.75/0.79/0.85 in extension | FDS, FDP by grip level (Table 1) | finger extensors at ECR's level **(judged)** | the other side's wrist muscles at their measured level | `seo2008` Table 1 |
| `Decostre2015` | VA | flexion: FDS 0.32, FDP 0.64; extension: extensors VA **(judged)** | flexion: extensors 0.10 **(judged)**; extension: FDS 0.11, FDP 0.12 | 0.11 / 0.10 | `seo2008` least grip; `decostre2015`'s men of 20–29, metacarpals in a support |
| `Elbow` (`freylaw2012`, Holzbaur's elbow) | VA | wrist and finger muscles crossing the elbow that pull the tested way: **0.3 (judged)** | rest | flexion: triceps and anconeus **0.10** (26 % measured, crosstalk; R19c's central); extension: biceps, brachialis, brachioradialis, pronator teres **0.05** (`bazzucchi2006`) | `arney2025`, `kohn2018`, `bazzucchi2006` (abstract), `cadigan2017`; young men |
| `Shoulder` (Holzbaur's shoulder, `hughes1999`) | VA **(judged from the elbow)** | — | — | rest (no source read) | as the elbow |
| `Grip` (O'Driscoll 1992 by way of `mcfarland2023`) | VA on the finger flexors **(judged)** | — | — | rest; `rezende2023` found EDC at 95 % of its maximum in grip, **not applied** (owner) | as the elbow |

**Subject metadata carried with the rules** (`Record`): sex and age band, whether the hand gripped, forearm rotation (VA falls to 0.71 pronated, `kohn2018`), and where the wrist was in its range. Older men co-activate about 5 % more (`klein2001`); the personalisation is not built.

### 1.3 Effect, before the refit (computed here; tension 50.8 N/cm²; the levers of item 2)

| Joint (comparisons) | RMS z, rule before | RMS z, rules | mean z, before → rules |
|---|---|---|---|
| Elbow (20) | 1.98 | 2.79 | −1.28 → −2.36 |
| Shoulder (10) | 2.70 | 2.83 | −2.12 → −2.34 |
| Wrist (36) | 2.55 | 1.53 | +1.13 → −0.70 |
| Grip (1) | 0.47 | 0.57 | −0.47 → −0.57 |

- **Wrist:** the excess goes. Ulnar deviation against `delp1996` falls from 15.0 to 7.5 N·m (+2.5 → −0.9 SD); the finger muscles gave 7.4 N·m of it. `ladelfa2015`'s pronated ulnar deviation, +8.7 SD under the old rule, falls to about +0.2.
- **The wrist's flexion peak moves toward the measured one.** With the agonists' drive falling to 0.4 at full extension, the model's flexion moment is a plateau from 40° of extension to 25° of flexion (17.0–17.2 N·m after the refit) where it rose to 50° of extension before (19.3 N·m). The peak search now finds 25° of flexion (was 35° of extension). It is still 1.4 SD above the men's peak, and 16.1 N·m at 40° of flexion (+1.05 SD).
- **Elbow:** the measured co-contraction and VA take 4–25 % off the model's moments; triceps at 0.10 and the wrist and finger muscles at 0.3 are most of it.

## 2. Brachialis's elbow lever

### 2.1 The builder's rule (`crates/arm_builder/src/muscles.rs`)

- **Where the muscle crosses the joint line.** Each elbow wrap's radius was 0.98 × the least distance of the atlas centreline from the axis anywhere. It is now 0.98 × the distance where the centreline crosses the joint line: the plane through the elbow's centre across the humerus (`joint_line_crossing`). It falls back to the old rule if a centreline does not cross it. The cap by the path's end points is unchanged.
- **A measured layer** (`spec.toml`: `layer = { thickness_mm, gap_mm, source, note }` on a wrap). The radius is the bone's surface at the joint line (`bone_reach`: over the middle half of the condyle's width, in 1-mm stations, the furthest humerus vertex within 20° of the muscle's bearing; the median), plus the gap, plus half the thickness. This replaces the atlas surface's own thickness (3.5 mm for brachialis, R20a) where a measurement exists.
- **An interim radius** (`interim_radius_mm`, `interim_sd_mm`, `interim_source`) is used in its place while the layer rests on too few arms. The build fails if the layer departs from it by more than the SD. The build report prints both.

Radii (computed here; base → this round):

| Wrap | Base | Now | Why |
|---|---|---|---|
| brachialis | 11.5 mm | **15.6 mm** (interim); its MRI layer gives 14.3 mm | owner's interim value; layer reported beside it |
| brachioradialis | 13.2 | 14.1 | crossing the joint line |
| ECRL | 4.9 | 4.0 | crossing the joint line |
| biceps (both heads), pronator teres, anconeus, triceps (three heads) | 15.5, 10.5, 10.8, 21.8/21.3/18.1 | unchanged | held by the end points' cap |

Brachialis's moment arm (forearm neutral): 11.4 → **15.5 mm** from 0° to 40° (`murray1995`'s two arms at 25°: 15.6 (SD 2.3); at 40°: 16.9 (1.9)); from 50° on it is unchanged (17.4–28.2 mm).

### 2.2 The brachialis's thickness on MULTIS MRI (`tools/research/refit/brachialis_mri.py`, computed here)

**Data.** MULTIS in vitro donors 005–007 (`multis-simtk`, `schimmoeller2020`; CC BY 4.0): fresh-frozen right arms, straight in a neutral fixture, 3 T T1 and fat-saturated T1, 0.469 mm in plane, 2 mm slices with 1 mm gaps. The set is 9 donors, 4 F and 5 M, 39–65 y, BMI 19–25. The files read do not give each donor's sex and age.

**Method.** The script finds the humerus's marrow in 3-D and the flexion axis's level as the level of the condyle's greatest front-back depth (the fossae thin the bone above it and the condyle is a cap below it). Then it casts rays forward from the axis over the middle half of the condyle's width. Brachialis is the muscle lying on the capsule at this level, since it inserts on the coronoid below it; the biceps tendon and the vessels lie in front of it in fat. Details are in the script's header.

| Donor | Axis level (slice) | Bone front from the axis (mm) | Gap (mm) | Muscle (mm) | Its middle from the axis (mm) | Used? |
|---|---|---|---|---|---|---|
| 005 | 120.7 | 10.4 | 1.5 | **7.8** (7.0–8.5 by the fascia rule) | **15.8** | yes |
| 006 | 96.4 | 9.2 | 2.5 | 18.6 (15–22) | 21.1 | no: no plane between brachialis and the muscle in front of it, so this is an upper bound |
| 007 | 100.0 | — | — | — | — | no: the marrow rule did not reach the condyle (the shaft's marrow is not fat-suppressed in this donor) |

So one donor sets the layer. Its middle, 15.8 mm in front of its own axis, agrees with the cadaver levers (15.6, from 14.0 and 17.2). On the atlas humerus, whose front at the joint line is 8.9 mm from the model's axis (d005's: 10.4 mm), the same layer gives 14.3 mm. **Interim:** 15.6 mm is used, as the owner approved; the layer's 14.3 mm is −0.57 of the cadavers' SD from it.

**What would firm it up:** more donors (the six other MULTIS arms; the T1-only rule needs a better marrow seed for donors like 007), and a living, contracting brachialis (R20a's Access-needed list; `akagi2012`).

## 3. One specific tension for every strength study

### 3.1 Method (`crates/biomech_arm/tests/strength_refit.rs`)

- **Comparisons:** every isometric strength comparison of men in the line model's tests, 67 points from 9 studies, each in its study's posture, scaling and protocol:
  - `freylaw2012`: 10;
  - `holzbaur2007mom`: 30 (5 men × 6 actions; each action's SD is the five men's);
  - `delp1996`: 4 peaks;
  - `yoshii2015`: 6;
  - `seo2008`: 2;
  - `ikeda2025`: 2;
  - `ladelfa2015`: 8;
  - `plewa2016`: 4 (its flexion and extension are shown but not fitted, as in `atlas_forearm.rs`);
  - `decostre2015`: 2;
  - grip (O'Driscoll, by way of `mcfarland2023`): 1.
  - `hughes1999` has no SDs in the registered table, so it is shown as ratios only.
- **Fit:** every moment is proportional to the specific tension, so the factor on the present value minimises Σ w (f M − m)² / s². Each study's points share a weight of 1, so every study counts once. Its standard error is from the weighted residual on (studies − 1) degrees of freedom (**derived**: the points of one study are not independent).
- **Results:**

| Weighting | Factor on 50.8 | SE | N/cm² |
|---|---|---|---|
| **Every study once (adopted)** | **1.155** | **0.117** | **58.7 (SE 5.9)** |
| Every point once | 1.266 | 0.049 | 64.3 |
| `holzbaur2007mom` alone, in z | 1.442 | 0.071 | 73.3 |
| `holzbaur2007mom` alone, in N·m (saul2015's method, `muscle_dynamics.rs`) | 1.178 × 58.7 / 50.8 = 1.361 | — | 69.1 |

After the refit the committed model's factor is 0.9999 (SE 0.101), and `the_specific_tension_is_the_best_fit_to_every_strength_study` passes.

Shoulder round 3's 1.197–1.203 was Holzbaur's men alone under the old rule. The rules raise it, because they take moment off. Weighting by study lowers it, because the wrist studies, where the model is still strong in flexion, then count as much as Holzbaur's thirty moments. Measured whole-muscle specific tensions are lower still (register finding `specific-tension-by-method`); 58.7 is a model calibration of volume over optimal fibre length, as `saul2015`'s 50.8 was.

### 3.2 Every comparison, before and after (z = (model − measured) / SD)

"Before" is the base (`a41a02f0`): the old rule at 50.8 with the old levers. "Levers only" adds item 2 under the old rule. "Rules at 50.8" adds item 1. "After" adds the refit (the committed model). Model moments are N·m (grip: N).

| Study | Comparison | Measured mean (SD) | Before: model, z | Levers only | Rules at 50.8 | After refit: model, z |
|---|---|---|---|---|---|---|
| freylaw2012 | elbow flexion at 15° | 56.4 (13.5) | 29.6, -1.98 | -1.73 | -2.18 | 31.2, -1.87 |
| freylaw2012 | elbow flexion at 40° | 62.9 (14.8) | 46.8, -1.09 | -0.97 | -1.60 | 45.3, -1.19 |
| freylaw2012 | elbow flexion at 65° | 63.0 (12.9) | 66.2, +0.25 | +0.26 | -0.83 | 60.4, -0.20 |
| freylaw2012 | elbow flexion at 90° | 60.3 (12.6) | 67.8, +0.60 | +0.55 | -0.88 | 56.9, -0.27 |
| freylaw2012 | elbow flexion at 110° | 56.4 (14.0) | 58.6, +0.16 | +0.11 | -1.23 | 45.2, -0.80 |
| freylaw2012 | elbow extension at 15° | 40.2 (11.3) | 36.6, -0.32 | -0.35 | -1.05 | 32.8, -0.66 |
| freylaw2012 | elbow extension at 40° | 50.5 (14.7) | 38.0, -0.85 | -0.85 | -1.26 | 37.0, -0.92 |
| freylaw2012 | elbow extension at 65° | 52.8 (13.6) | 39.1, -1.01 | -1.00 | -1.33 | 40.1, -0.93 |
| freylaw2012 | elbow extension at 90° | 50.7 (11.6) | 42.5, -0.70 | -0.70 | -1.06 | 44.3, -0.55 |
| freylaw2012 | elbow extension at 110° | 45.4 (10.8) | 43.4, -0.19 | -0.18 | -0.51 | 46.1, +0.07 |
| holzbaur2007mom | shoulder_abduction M1 | 75.1 (10.8) | 30.6, -4.11 | -4.11 | -4.23 | 33.8, -3.81 |
| holzbaur2007mom | shoulder_adduction M1 | 81.4 (11.3) | 75.3, -0.54 | -0.54 | -0.80 | 83.6, +0.20 |
| holzbaur2007mom | elbow_flexion M1 | 78.2 (8.1) | 63.1, -1.86 | -1.92 | -3.84 | 54.4, -2.93 |
| holzbaur2007mom | elbow_extension M1 | 62.3 (6.2) | 35.5, -4.33 | -4.32 | -4.91 | 36.8, -4.12 |
| holzbaur2007mom | wrist_flexion M1 | 22.7 (7.1) | 20.1, -0.38 | -0.38 | -1.00 | 18.1, -0.66 |
| holzbaur2007mom | wrist_extension M1 | 14.0 (3.4) | 7.9, -1.79 | -1.79 | -2.67 | 5.6, -2.45 |
| holzbaur2007mom | shoulder_abduction M2 | 55.6 (10.8) | 35.8, -1.83 | -1.83 | -1.98 | 39.5, -1.48 |
| holzbaur2007mom | shoulder_adduction M2 | 91.1 (11.3) | 88.1, -0.26 | -0.26 | -0.57 | 97.8, +0.60 |
| holzbaur2007mom | elbow_flexion M2 | 68.3 (8.1) | 73.5, +0.64 | +0.56 | -1.68 | 63.2, -0.63 |
| holzbaur2007mom | elbow_extension M2 | 57.6 (6.2) | 41.5, -2.59 | -2.58 | -3.27 | 43.1, -2.34 |
| holzbaur2007mom | wrist_flexion M2 | 26.6 (7.1) | 23.5, -0.44 | -0.44 | -1.18 | 21.1, -0.77 |
| holzbaur2007mom | wrist_extension M2 | 12.9 (3.4) | 9.2, -1.08 | -1.08 | -2.11 | 6.5, -1.85 |
| holzbaur2007mom | shoulder_abduction M3 | 79.7 (10.8) | 39.6, -3.70 | -3.70 | -3.86 | 43.8, -3.31 |
| holzbaur2007mom | shoulder_adduction M3 | 111.7 (11.3) | 97.7, -1.24 | -1.24 | -1.58 | 108.4, -0.29 |
| holzbaur2007mom | elbow_flexion M3 | 90.8 (8.1) | 81.4, -1.15 | -1.23 | -3.72 | 70.0, -2.56 |
| holzbaur2007mom | elbow_extension M3 | 52.3 (6.2) | 46.1, -1.01 | -1.00 | -1.77 | 47.8, -0.73 |
| holzbaur2007mom | wrist_flexion M3 | 37.2 (7.1) | 26.0, -1.58 | -1.58 | -2.40 | 23.4, -1.95 |
| holzbaur2007mom | wrist_extension M3 | 19.3 (3.4) | 10.2, -2.65 | -2.65 | -3.80 | 7.3, -3.51 |
| holzbaur2007mom | shoulder_abduction M4 | 79.3 (10.8) | 31.3, -4.44 | -4.44 | -4.56 | 34.6, -4.13 |
| holzbaur2007mom | shoulder_adduction M4 | 88.9 (11.3) | 77.2, -1.04 | -1.04 | -1.31 | 85.6, -0.29 |
| holzbaur2007mom | elbow_flexion M4 | 82.1 (8.1) | 64.0, -2.23 | -2.29 | -4.26 | 54.9, -3.35 |
| holzbaur2007mom | elbow_extension M4 | 69.1 (6.2) | 36.4, -5.27 | -5.27 | -5.87 | 37.8, -5.05 |
| holzbaur2007mom | wrist_flexion M4 | 22.4 (7.1) | 20.6, -0.26 | -0.26 | -0.90 | 18.5, -0.55 |
| holzbaur2007mom | wrist_extension M4 | 9.8 (3.4) | 8.1, -0.51 | -0.50 | -1.41 | 5.7, -1.19 |
| holzbaur2007mom | shoulder_abduction M5 | 82.3 (10.8) | 38.8, -4.02 | -4.02 | -4.18 | 42.9, -3.64 |
| holzbaur2007mom | shoulder_adduction M5 | 95.6 (11.3) | 95.8, +0.02 | +0.02 | -0.32 | 106.3, +0.95 |
| holzbaur2007mom | elbow_flexion M5 | 78.1 (8.1) | 78.0, -0.02 | -0.11 | -2.54 | 66.4, -1.44 |
| holzbaur2007mom | elbow_extension M5 | 61.4 (6.2) | 45.4, -2.57 | -2.56 | -3.32 | 47.2, -2.29 |
| holzbaur2007mom | wrist_flexion M5 | 18.9 (7.1) | 25.6, +0.95 | +0.95 | +0.15 | 23.1, +0.59 |
| holzbaur2007mom | wrist_extension M5 | 13.8 (3.4) | 10.0, -1.09 | -1.09 | -2.23 | 7.1, -1.95 |
| delp1996 | wrist flexors peak | 12.2 (3.7) | 17.1, +1.33 | +1.33 | +0.73 | 17.2, +1.36 |
| delp1996 | wrist extensors peak | 7.1 (2.1) | 8.2, +0.53 | +0.53 | -0.14 | 7.9, +0.36 |
| delp1996 | ulnar deviators peak | 9.5 (2.2) | 15.0, +2.50 | +2.50 | -0.90 | 8.7, -0.37 |
| delp1996 | radial deviators peak | 11.0 (2.0) | 11.6, +0.28 | +0.28 | -1.27 | 9.8, -0.61 |
| yoshii2015 | flexion (neutral) | 8.0 (3.0) | 17.2, +3.06 | +3.06 | +1.78 | 15.4, +2.47 |
| yoshii2015 | flexion (pronation) | 8.3 (3.1) | 18.1, +3.17 | +3.17 | +1.90 | 16.4, +2.62 |
| yoshii2015 | flexion (supination) | 11.9 (2.9) | 17.0, +1.75 | +1.75 | +0.38 | 15.0, +1.08 |
| yoshii2015 | extension (neutral) | 4.6 (1.0) | 7.0, +2.41 | +2.40 | -0.24 | 5.0, +0.43 |
| yoshii2015 | extension (pronation) | 6.5 (1.4) | 6.8, +0.21 | +0.20 | -1.69 | 4.8, -1.23 |
| yoshii2015 | extension (supination) | 5.5 (1.2) | 7.9, +1.99 | +1.99 | -0.20 | 6.1, +0.48 |
| seo2008 | flexion (semi-prone) | 13.7 (3.5) | 17.4, +1.05 | +1.05 | -0.58 | 13.5, -0.06 |
| seo2008 | extension (semi-prone) | 8.4 (2.8) | 7.1, -0.48 | -0.48 | -1.88 | 3.6, -1.70 |
| ikeda2025 | extension (neutral) | 8.2 (1.4) | 7.6, -0.42 | -0.42 | -2.26 | 5.8, -1.71 |
| ikeda2025 | flexion (neutral) | 13.6 (2.8) | 16.9, +1.19 | +1.19 | -0.24 | 14.9, +0.48 |
| ladelfa2015 | flexion (pronation) | 12.3 (2.5) | 17.9, +2.25 | +2.25 | +0.67 | 16.1, +1.54 |
| ladelfa2015 | flexion (supination) | 10.1 (1.8) | 16.5, +3.49 | +3.49 | +1.34 | 14.5, +2.40 |
| ladelfa2015 | extension (pronation) | 8.8 (2.1) | 7.0, -0.87 | -0.87 | -2.17 | 5.0, -1.85 |
| ladelfa2015 | extension (supination) | 6.5 (1.6) | 8.2, +1.05 | +1.05 | -0.66 | 6.4, -0.11 |
| ladelfa2015 | ulnar deviation (pronation) | 5.9 (0.8) | 12.6, +8.73 | +8.73 | +0.19 | 6.9, +1.41 |
| ladelfa2015 | ulnar deviation (supination) | 7.8 (2.0) | 13.5, +2.83 | +2.83 | -0.45 | 7.9, +0.07 |
| ladelfa2015 | radial deviation (pronation) | 9.4 (1.5) | 11.1, +1.17 | +1.18 | -1.49 | 8.2, -0.76 |
| ladelfa2015 | radial deviation (supination) | 5.4 (0.8) | 11.1, +7.34 | +7.35 | +2.09 | 8.1, +3.51 |
| plewa2016 | flexion (not stated in napper2023) | 4.1 (1.7) | 16.6, +7.36 (not fitted) | +7.36 (not fitted) | +5.10 (not fitted) | 14.8, +6.27 (not fitted) |
| plewa2016 | extension (not stated in napper2023) | 3.0 (1.4) | 7.1, +2.94 (not fitted) | +2.94 (not fitted) | +1.04 (not fitted) | 5.2, +1.55 (not fitted) |
| plewa2016 | ulnar deviation (not stated in napper2023) | 7.5 (2.7) | 13.5, +2.25 | +2.25 | -0.21 | 8.0, +0.20 |
| plewa2016 | radial deviation (not stated in napper2023) | 5.8 (2.5) | 10.9, +2.03 | +2.03 | +0.43 | 8.0, +0.85 |
| decostre2015 | flexion (men of 20-29, right) | 14.5 (2.8) | 20.3, +2.06 | +2.06 | -0.24 | 16.0, +0.53 |
| decostre2015 | extension (men of 20-29, right) | 11.4 (2.1) | 8.5, -1.38 | -1.38 | -2.51 | 7.1, -2.05 |
| mcfarland2023 (grip) | grip force, strongest wrist angle (N) | 402.1 (131.4) | 340.9, -0.47 | -0.47 | -0.57 | 378.7, -0.18 |

By joint (RMS z / mean z): elbow 1.99 / −1.28 → **2.13 / −1.64**; shoulder 2.70 / −2.12 → **2.44 / −1.52**; wrist 2.55 / +1.13 → **1.57 / −0.14**; grip 0.47 / −0.47 → **0.18 / −0.18**. All 67: 2.40 → **1.89**.

By study (RMS / mean, before → after): `freylaw2012` 0.89/−0.51 → 0.90/−0.73; `holzbaur2007mom` 2.31/−1.68 → 2.41/−1.83; `delp1996` 1.45/+1.16 → 0.79/+0.19; `yoshii2015` 2.32/+2.10 → 1.64/+0.98; `seo2008` 0.82/+0.29 → 1.20/−0.88; `ikeda2025` 0.89/+0.39 → 1.26/−0.61; `ladelfa2015` 4.45/+3.25 → 1.82/+0.78; `plewa2016` (deviations; all four shown) 2.14/+2.14 → 0.62/+0.53; `decostre2015` 1.75/+0.34 → 1.50/−0.76.

**Reading it.**
- The wrist's excess was the rule's: the model drove the finger muscles fully in every wrist test. Under each study's conditions the wrist is on the measured means on average (mean z −0.14). Extension with a gripped handle is now low (`ikeda2025` −1.7, `seo2008` −1.7, `decostre2015` −2.1): the gripping finger flexors oppose it. Radial deviation in `ladelfa2015`'s supinated trial is +3.5 SD (5.4 N·m measured, 9.4 pronated: the review's two postures differ by 1.7 times).
- **Holzbaur's five men are stronger than every other sample** at the elbow (flexion 0.78 of them, extension 0.71) and at the shoulder in abduction (0.53, fixed girdle). With the fit spread over all studies, those comparisons stay low. That is the gap between the factor fitted to them alone (1.36 of 58.7 in N·m) and the composite.
- `freylaw2012` stays within 2 SD everywhere.

## 4. Re-checks

### 4.1 Elbow flexion near extension (`freylaw2012`, A3 criterion < 2 SD)

| Angle | Base | Levers only | Rules at 50.8 | After |
|---|---|---|---|---|
| 15° | 29.6 N·m, −1.98 | 33.1, −1.73 | 27.0, −2.18 | **31.2, −1.87** |
| 40° | 46.8, −1.09 | 48.5, −0.97 | 39.2, −1.60 | **45.3, −1.19** |
| 90° | 67.8, +0.60 | 67.5, +0.57 | 49.3, −0.88 | 56.9, −0.27 |

`elbow_strength_compared_with_frey_law_2012` passes (furthest 1.87 SD). The lever gained 3.5 N·m at 15°, as R20a computed. The measured co-contraction then took 6 N·m back, and the refit returned 4. The men's moment at 15° is 0.94 of theirs at 90°; the model's is now 0.55 (0.43 before). The rest of the near-extension shortfall is not leverage (R20a): the register finding `elbow-flexion-near-extension` keeps its cause.

### 4.2 The curl lab's heaviest weight (8.5 kg)

Computed here with a scratch scan, since removed (the lab's control widened to 12 kg, in 0.5 kg steps): the default move (20° to 110° in 1 s) now raises **11.0 kg**. 11.5 kg stops at 0.18 s, 0.1 N·m short, near the start. Before the round 8.7 kg was raised and 9 kg stopped at 0.20 s.

- The lab's 8.5 kg is measured (R19d: the mean of `freylaw2012`'s men, scaled to the atlas man, moves 8.8 kg in this move; 1 SD stronger, 11.2 kg). It stands. `weight_curl_raises_its_heaviest_weight_with_muscles_at_full_activation` still passes: some muscle still reaches full activation at 8.5 kg.
- **Why the model now outlifts the measured mean man:** the lab's controller may drive every muscle to 1.0 with no antagonist, while the specific tension was fitted to men who drove theirs to 0.96 and co-contracted. Capping the controller at the voluntary activation is an owner decision. The lab's chapter numbers at 8.5 kg move (book items).

### 4.3 Supraspinatus

Its fibre-length range is geometry with rigid tendons, which this round did not touch. With the girdle fixed it still reaches 0.38 of optimal (0.38 to 1.38), and `shoulder_fibre_lengths_over_the_ranges_of_motion` still fails, as at the base. The moving girdle's 0.42–1.47 is unchanged.

## 5. Tests

**Workspace** (`cargo test --profile measure --workspace`, after commit `29f307a2`): **1,253 passed, 39 failed.** The 13 failing targets were run again on the base's `arm.json`, `tissue.json` and tests. 26 of the 39 fail there too. One base failure now passes: `fibre_properties_are_the_published_ones_and_peak_forces_come_from_atlas_volumes`.

**Still failing from the base (25), unchanged in cause:**
- Model disagreements:
  - `wrist_strength_compared_with_measurements`: now at the 40° check, +1.05 SD. The flexion plateau ends at 25°, not 30–50°, and is +1.4 SD.
  - `shoulder_fibre_lengths_over_the_ranges_of_motion`: supraspinatus 0.38 with the girdle fixed, unchanged.
  - `an_evoked_twitch_…`: the deactivation time was not changed, as asked.
  - `fibre_lengths_stay_within_reach_…`: palmaris longus 0.398, from carpus round 2. ECRL is now 0.355 with its 4.0 mm elbow pulley; it is already an accepted exception.
  - `a_muscle_held_at_both_ends_pulls…`.
  - `the_specific_tension_is_the_best_fit_to_the_strength_of_holzbaurs_men`: now 1.178 (SE 0.060) on the new value. Owner decision 2.
- Chapter numbers and lab claims for the book pass: `weight_curl_gives_the_numbers_its_chapter_quotes`, which now also fails on the biceps never being fully on at 8.5 kg; `grasp_…`, `bone_bending_…`, `beside_the_bodies_…`, `held_tendons_…`, `shoulder_girdle_…`, `six_freedoms_…`, `fit_to_person_…` (three), `joint_levers_…` (two), `every_path_is_in_the_chapter_tables…`, `grip_strength_against_measurement_and_the_flexed_wrist`, `flexion_moment_arms_on_the_real_elbow…`, `the_laboratory_reproduces_the_chapter`, `the_real_elbow_agrees_with_the_arm_tests…`, `a_held_tendon_keeps_its_leverage…`.
- `kenoma_desktop` headless: the shoulder-girdle lab's background.

**New failures (14), each with its cause:**

| Test | Cause | Kind |
|---|---|---|
| `wrist_strength_compared_with_every_isometric_study_of_men` | n-weighted extension −1.50 SD (criterion within 1; was −0.55): the finger flexors co-contract in gripped extension (`seo2008` 0.17–0.19). Radial deviation +1.09 also exceeds the new within-1 check: `ladelfa2015`'s supinated 5.4 N·m against 9.4 pronated. | model against measurement |
| `wrist_strength_compared_with_each_man_of_holzbaur_2007` | flexion 0.85 of the men (window 0.9–1.1) with a gripped handle, judged | model against measurement |
| `elbow_strength_compared_with_each_man_of_holzbaur_2007` | extension 0.71, just above the window that held the known shortfall (0.45–0.7) | held window (owner decision 4) |
| `shoulder_strength_in_every_direction_against_hughes_1999` | mean 1.26, just above the window that held the found value (1.0–1.25) | held window (owner decision 4) |
| `the_tissue_definition_belongs_to_the_arm` | the line model's peak forces now use 58.7 N/cm²; the tissue specification still uses 50.8 (tissue lane; owner decision 8) | consistency, deliberately left to the tissue lane |
| `the_whole_arm_moves_a_held_kilogram_to_a_target_pose`, `…with_stretching_tendons` | the quoted strays and work moved (largest stray 0.375° against the quoted 0.43; 0.257 against 0.31): the same torque at lower activation | quotes for the book pass |
| `the_whole_arm_moves_a_held_kilogram_with_the_moving_girdle` (not the default) | the energy account closes to 1.9e-5 J, but the check is relative to the fibre work, now −0.15 J: the passively stretched fibres (lower serratus, shoulder round 3) release 12.5 J and the fibres do almost no net work | check ill-conditioned with near-zero work; the cause is shoulder round 3's serratus |
| `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` | quoted fibre work, steps and joint forces moved (fibre work 8.75 against 9.05 J; peak joint force 516 against 541 N) | quotes |
| `elbow_set_sizes_reproduces_the_worked_example`, `the_line_models_elbow_set_takes_the_measured_shares` | the labs quote peak forces at 50.8 N/cm² | chapter numbers |
| `joint_levers_compares_elbow_peaks_with_murray_2002`, `joint_levers_lays_its_chart_out_for_a_phone` | labels quote moments made with the old forces ("45.5 mm, 12.72 N·m"); brachialis's lever moved | chapter numbers |
| `weight_curl_stays_in_view_with_its_labels_apart_through_the_run` | 8.5 kg from 5° to 130° now completes its move, and the arm fills just under 60 % of the view in one frame | lab framing (labs lane) |

**Other checks:**
- the strength rule's 4 unit tests and `the_specific_tension_is_the_best_fit_to_every_strength_study` pass;
- `elbow_strength_compared_with_frey_law_2012` and `grip_strength_compared_with_measurements` pass;
- `weight_curl_raises_its_heaviest_weight_with_muscles_at_full_activation` passes;
- clippy (`biomech_arm`, `arm_builder`, all targets) is clean;
- `arm_builder --check` passes;
- `sources.py check` passes, with the new layer parameters registered;
- `./book/build.sh` built; labcheck: 109 laboratories, 0 failed.

**Windows changed** (tightened, never loosened):
- `delp1996` ulnar deviation: from the held excess (+1.5 to +3.0 SD) to within 1 SD;
- across studies: flexion from 1.5–3.5 SD to within 1, and ulnar deviation from > 3.0 to within 1. The "above every study" checks are removed with the excess they held. Radial deviation is now checked, within 1 SD.
- `muscle_dynamics.rs` pins the Holzbaur-only factor at its new value, 1.178. Its within-one-SE assertion is kept and fails.


## 6. For the owner

1. **The interim 15.6 mm:** keep it, or use the MRI layer's 14.3 mm (one donor)? More MULTIS donors would decide (section 2.2).
2. **Retire `the_specific_tension_is_the_best_fit_to_the_strength_of_holzbaurs_men`?** It asks that the specification's value be the fit to Holzbaur's five men alone; the approved method fits every study. It fails at 1.178 (SE 0.060) on the new value.
3. **Weighting of the refit:** every study once (adopted, 58.7 N/cm²) or every point once (64.3 N/cm²)?
4. **Re-pin the windows that held the old values so that a change is noticed:** Hughes mean 1.0–1.25 (now 1.26); Holzbaur elbow extension 0.45–0.7 (now 0.71). They are not loosened here and fail.
5. **The judged values:** the finger drive in deviation (0.30/0.15), the wrist and finger muscles crossing the elbow (0.3), the elbow flexors' VA for every prime mover, abductor pollicis longus as a wrist muscle, gripped deviation trials as `delp1996`'s.
6. **The lab's controller** may drive muscles beyond the voluntary 0.96 (section 4.2).
7. **`seo2008`'s grip-level table as a new like-for-like check** (R19c question 3): the protocol is built (`Protocol::Seo2008`), the check is not.
8. **The tissue model's specific tension** (`models/arm/tissue-spec.toml`, `[constants.specific_tension]`, 50.8) is the tissue lane's. It should follow the line model's 58.7 once tissue round 16 is merged; this round did not edit tissue files by hand. The rebuild changed only two rule strings in `tissue.json` (fibre lengths quoted to 0.1 mm).

## Sources

All registered: `delp1996`, `seo2008`, `rezende2023`, `bazzucchi2006`, `cadigan2017`, `kohn2018`, `arney2025`, `klein2001`, `decostre2015`, `yoshii2015`, `ikeda2025`, `ladelfa2015`, `plewa2016`, `napper2023`, `freylaw2012`, `holzbaur2007mom`, `mcfarland2023`, `hughes1999`, `murray1995`, `murray2000`, `saul2015`, `multis-simtk`, `schimmoeller2020`. No new source.

## Proposed CSV rows

For a new `reference/measurements/a_multis_brachialis_layer_mri.csv` (computed here; read depth: image analysis):

```
donor,quantity,value_mm,method,locator,source_id,used
005,brachialis thickness in front of the humerus at the flexion axis,7.81,"3 T T1+FS MRI, rays over the middle half of the condyle, fascia gap 0.5 mm",tools/research/refit/brachialis_mri_summary.csv,multis-simtk,yes
005,gap from cortex to brachialis at the flexion axis,1.46,as above,as above,multis-simtk,yes
005,brachialis middle in front of the flexion axis,15.81,as above,as above,multis-simtk,yes
006,muscle run in front of the humerus at the flexion axis (upper bound),18.6,as above; no plane between brachialis and the muscle in front,as above,multis-simtk,no
```

## Proposed book sections

- **"Who is pushing?"** (`muscle/whole-arm-1d.md`, after the strength rule): a measured moment is net. The model must be driven as the subjects drove themselves: R19c's rules, and the wrist's +2.5 → −0.1 SD as the example.
- **"Leverage near a straight elbow"** (R20a's proposal, with this round's numbers): the brachialis's pulley at 15.6 mm, the MRI layer and the cadaver levers.
- **"One tension for every study"**: the refit across studies, its weighting, and Holzbaur's strong men.

## Proposed labs

- **"Who is pushing?"** (R19c's proposal): a protocol selector and sliders for the finger, antagonist and VA drives, against each study's mean ± SD. Compute: one static evaluation per change (`biomech_arm::strength::strength`).
- **"Move the brachialis's pulley"** (R20a's proposal).

## Proposed Lean statements

- **Provable** (R19c): for fixed moment arms and forces, the net moment is monotone in each agonist's activation (non-decreasing) and each antagonist's (non-increasing). So `Protocol::Full` bounds every protocol from above. A short lemma on finite sums; the unit test `every_activation_lies_between_rest_and_full` is its premise.
- **Provable:** the weighted least-squares factor f = Σ w M m / Σ w M² minimises Σ w (f M − m)², and is scale-equivariant: refitting after multiplying the tension by f gives 1.
