# Grasp round 3: the hand's grip follows the load

Lane H, 2026-11-19. Base `feature/accurate-arm-baseline` at `9b941036`. The owner approved R19b's recommendations on 2026-11-19 (`r19b-grip-force-control.md`). Until now the handle's squeeze was constant, at the motion's largest need, with no margin above slipping (`grasp-round2-default.md`). Since this round the squeeze follows the load, as people's grip does, with a measured margin above the slip limit.

**Labels.** "Measured" numbers are printed by this round's runs. **Derived** is computed from sourced values plus a stated assumption; **chosen** marks a value with no source. Registry ids are in `reference/sources/`; ids not yet in the registry are listed under New sources.

**Terms.**

- **Squeeze** (grip force): the force pressing the handle between palm and fingers.
- **Load**: the force the hand must apply to the object, its mass times its acceleration less gravity. Its part *across* the squeeze is held by friction; its part *along* the squeeze presses one contact harder than the other.
- **Slip margin** (safety factor): how many times over the friction can hold the load. 1 is the edge of slipping.

## Summary

| Owner item | Outcome |
|---|---|
| 1. R19b's grip law | **Built and the default** (`biomech_arm::grasp::grip`). N = clamp(S·L⊥/(2wμ) + \|L∥\|/2 + N₀, N_min, N_max), S 1.67, τ 0, w 1.22. N₀ from White 2015 (item 5). Slip reflex: after 70 ms, the squeeze is raised by the ratio of the load felt to the load planned. N_min is **chosen** (half the static need) and unsourced. `KENOMA_GRIP=constant` restores grasp round 2's constant squeeze. |
| 2. Palm friction μ 0.45 | Done (`spec.toml` → `arm.json`), with the wrap factor 1.22 as a field of the handle. |
| 3. Contact stiffness 27 N/mm | Done (Dong 2013, palm and fingers in series). The critical damping follows: 368 → 135 N·s/m. |
| 4. The load along the squeeze | **Real, and fixed.** In the 2 kg curl the load along the squeeze is 6–17 N, against 7–20 N across it. The handle's contact force is the mean of the two contacts' normal forces. The weaker contact has half the along-load less, so the squeeze needs \|L∥\|/2 more. R19b's proposed term was the full L∥⁺; half is right for this model, because the object is carried half at each contact (section 1.3). |
| 5. White 2015 digitised | Done, reproducibly: `tools/research/grasp3/` (script, CSV of the 64 points, README with the method). It reproduces the paper's printed slopes to 0.08 N per step. |
| 6. Re-runs | See sections 3–4. Every weight-holding test passes but those listed in section 6. **The 2 kg tissue curl is met** (110.2°, 0.14° off; section 4). |

## 1. What was built

### 1.1 The handle (`arm.json`, `spec.toml`, `arm_builder`)

| Field | Before | Now | Source |
|---|---|---|---|
| friction μ | 0.29 (fingertip, sliding; `mcfarland2023`, secondary) | **0.45** (range 0.3–0.8) | R19b composite: palm on aluminium 0.80 (`seo2010`), fingertip static 0.33–0.6 (`buchholz1988`, `seo2009b`), sliding 0.25–0.34 (`tomlinson2009`) |
| wrap w (new) | — (1) | **1.22** | normal forces round a 48 mm cylinder sum to 2.43× the split-handle grip (`welcome2004`); 2.43/2 (derived) |
| stiffness | 200 N/mm (chosen) | **27 N/mm** (range 20–60) | `dong2013`: palm 36.8 and fingers 107 N/mm in series (dynamic; the quasi-static value is probably lower, judgement) |
| damping | 368 N·s/m | 135 N·s/m | critical on the fingers' inertia, as before (Dong measured 56–74) |

`HandleDefinition::wrap` has a serde default of 1, so older definition files still read. The friction capacity is now 2wμN.

### 1.2 The grip law (`crates/biomech_arm/src/grasp/grip.rs`)

- `GripLaw` holds S, τ, the movement's frequency, the floor, the ceiling and the reflex's latency and rise. `Default` gives R19b's values. `for_movement(T)` sets the frequency to 1/(2T): one movement is half a cycle.
- `GripLaw::plan(arm, mass, pose, times)` samples the load from the planned motion (`grasp::handle_load`, central differences 1 ms apart, as `planned_squeeze` did). It applies the law at each time plus τ and interpolates with a natural cubic spline, so the target has a continuous acceleration.
- `GripPlan::angle(t)` gives the grasp's target angle, speed and acceleration. The angle is the one at which the handle pushes back with the planned squeeze: closure + N/(k·lever). The controller holds angles, not forces. It counts the handle's push (`counted_by_controller`, grasp round 2), so it drives the finger flexors to close the fingers to that angle against the handle. `GripPlan::steer` writes it into a `Target`. Nothing in `biomech`'s controller (`task.rs`) had to change.
- `ArmDefinition::grasping_with(mass, motion, times, law)` closes the fingers on the plan's first squeeze and returns the plan. `grasping(mass)` (a still hold, used by the tissue arm) now gives the law's squeeze for the weight's worst orientation, W·√(g² + ¼) with g = S/(2wμ): 31.4 N for 2 kg. `grasping_through` keeps grasp round 2's constant squeeze, with item 4's fix.
- **N₀** = g·m·max(0, 19.52 f − 11.08) N. The load-equivalent offset from White's Figure 3B (section 2) is turned into squeeze with the law's own gain. Zero below 0.57 Hz: zero for every movement in the tests (all 1 s or longer, so 0.5 Hz or less).
- **N_min** = 0.5·S·W/(2wμ), **chosen**: R19b found no power-grip measurement of the grip that remains when the load across the squeeze is small. It does not bind in any run here: the least wanted squeeze in the curl is 17.2 N against a floor of 14.9 N.
- **N_max** = 341 N, the model's maximal grip with the wrist extended (`line-model-round-wrist-hand.md`).
- **Slip reflex** (`GripReflex`). It watches the weaker contact's margin on accepted steps only, so every trial step of the integrator sees the same target. The first time the margin falls below 1, it raises the squeeze 70 ms later (`johansson1987`, 74 ± 9 ms). The raise is by the ratio of the load felt to the load planned, ramped in over 50 ms (minimum jerk), and it is kept. The step's size and rise are **chosen**.

### 1.3 Item 4: the load along the squeeze

The object is carried half at the palm's contact and half at the fingers'. Take the forces along the squeeze direction n (palm to fingers) on the fingers and on the hand, with F the load the hand applies:

- The fingers feel N_c + F·n/2. Physically they feel N_fingers.
- The hand feels −N_c − F·n/2. Physically it feels −N_palm.

So N_palm = N_c + F·n/2 and N_fingers = N_c − F·n/2. The handle's contact force N_c is their mean, and the flexors are already loaded correctly. Friction must hold the load across the squeeze at both contacts. On a cylinder whose load passes through its axis, the two friction forces must be equal, or the cylinder turns in the hand. The weaker contact governs: 2wμ(N_c − |F·n|/2) ≥ L⊥. Hence:

- the law's |L∥|/2 term;
- `HandleContact::contact_margin`, the margin every run now reports;
- `planned_squeeze` and `needed_squeeze_with`, which include it.

R19b's L∥⁺ (the full along-load, one sign only) would double-count the half the mass split already gives the fingers. It would also miss the other sign, where the fingers' contact is the weaker one.

**Is it real?** Yes. In the 2 kg curl the along-load is +6 N at 20° of flexion, +16 N in mid-curl and +16.5 N in the hold at 110°. The across-load is 19 N falling to 7–11 N. Without the term, the weaker contact's margin in the hold would be 2wμ(N − 8.3)/10.6 instead of the planned S. At grasp round 2's constant squeeze (re-run on this round's handle), the least margin of the weaker contact is 1.02. Round 2's own squeeze (34.1 N at μ 0.29, no wrap) leaves the weaker contact 0.97 at the start and 0.79 at 0.3 s (computed here from the loads in the table of section 3.1). The object would have slipped through the first half of that curl, though round 2 reported a least margin of 1.00.

## 2. White 2015's Figure 3, digitised (item 5)

`white2015` (Front Integr Neurosci 9:7, CC BY 4.0) had 6 adults (5 F, 25.3 y) move an instrumented cylinder held in a precision grip 30 cm up and down. There were 8 masses (0.235–0.733 kg) and 4 frequencies (0.66–1.66 Hz). A line GF = α·LF + β was fitted to each 30 s trial. The text gives α and β only in Figure 3, as means over the participants.

**Method** (`tools/research/grasp3/white2015_digitise.py`; README beside it):

- The publisher's rendering of the figure is fetched once into `reference/_staging/` (git-ignored) and checked by SHA-256.
- The axes are calibrated from the tick labels' pixel positions by least squares.
- The 64 filled disks are found by colour. A 15 × 15 window must hold at least 60 % pixels of the series colour, which lines and error bars do not reach and a disk crossed by another series' line still does.
- Each disk is assigned to its mass label. The 64 points are in `white2015_fig3.csv`.
- The error bars (between-participant SD) are not digitised.

**Check against the text.** The paper prints the slope of offset on mass label per frequency: 0.18, 0.73, 1.14, 1.41 N per step. The digitised means give 0.25, 0.67, 1.20, 1.49, within 0.08 N per step. The text's slopes are probably fitted to trials, not means (judgement).

**The digitised values.** Offset β, N, by mass (kg) and frequency:

| Hz \ kg | 0.235 | 0.283 | 0.358 | 0.433 | 0.508 | 0.583 | 0.658 | 0.733 |
|---|---|---|---|---|---|---|---|---|
| 0.66 | 0.34 | 0.47 | 0.65 | 0.84 | 1.17 | 1.49 | 1.35 | 2.37 |
| 1.00 | 0.74 | 1.11 | 1.30 | 2.46 | 2.32 | 3.44 | 4.27 | 5.61 |
| 1.33 | 1.85 | 2.04 | 3.07 | 6.63 | 5.57 | 5.20 | 9.04 | 10.48 |
| 1.66 | 3.34 | 4.77 | 6.35 | 7.43 | 11.27 | 11.36 | 12.94 | 12.75 |

The gain α is 0.85 on average over masses 1–7 and every frequency (range 0.65–0.97). At the heaviest mass it is 1.05–1.15, as the text says.

**Fitted surface (derived):** β = m·(16.51 f − 9.38) N, RMS residual 0.98 N over the 32 means. It is zero below 0.57 Hz. Divided by the mean gain, the offset as a load is m·(19.52 f − 11.08) N. The model uses that, multiplied by its own gain S/(2wμ). Flanagan & Wing 1995 (abstract) report that slipperier surfaces raise gain and offset together, so the ratio, not β itself, is the transferable quantity **(judgement)**.

**Where it applies.** White's grip is a two-digit pinch on a 0.2–0.7 kg object. The model's is a whole-hand power grip on 1–2 kg, so the surface is extrapolated in mass by up to 2.7 times **(judgement; flagged)**. Every test movement lasts 1 s or more, an equivalent of 0.5 Hz or less. That is below the surface's 0.57 Hz threshold, so N₀ is zero in every run here. Fast or repeated movements (above about 0.6 Hz) will see it.

**Validation targets (R19b section 6.2).**

| # | Target | Model | Verdict |
|---|---|---|---|
| V1 | Static hold, safety factor 1.25–2.0 (`hiramatsu2015`) | 1.72–1.73 in the hold after the curl (planned 1.67; the grasp's angle tracking gives 2–3 % more squeeze) | **met** |
| V2 | Grip and load rise together, r > 0.9 (chosen threshold) | r 0.9996 of the squeeze against the law's need; r 0.986 against the load across alone | **met** (no lift from a table is modelled: the preload phase is not tested) |
| V3 | Lag of grip on load −12 to +17 ms (`toma2020`) | the squeeze leads the need by 11 ms (cross-correlation, 1 ms grid, 0.05–1.45 s), all of it from the controller's look-ahead; the law plans τ = 0 | **met** |
| V4 | Gain independent of mass and frequency; offset rising with both (`white2015`) | by construction: one gain; the offset is White's fitted surface (RMS 0.98 N on the 32 means). The model's gain 1.52 N/N cannot be set against White's 0.85 without the manipulandum's friction, which the paper does not give | **met by construction**; not independent evidence |
| V5 | Grip at a given load inversely proportional to μ | unit test `the_grip_scales_inversely_with_friction`: (N − \|L∥\|/2)·μ constant for μ 0.3, 0.45, 0.8 | **met** (exact by the law's form) |
| V6 | Power grip during an elbow curl | no open numeric trace (Gao 2012, abstract only) | **not testable** |
| V7 | Slip after an unplanned load, recovery 70–200 ms (`johansson1987`; `willemet2025`) | object 2 kg, grip planned for 1 kg (`gordon1991`'s size–weight illusion): margin 0.76 at the start, reflex fires at once, raises the squeeze 2.00×, margin back above 1 after **81 ms** and never below 1.009 after | **met** (the 50 ms rise is chosen) |

## 3. The 2 kg curl in the line model: how the grip follows the load (measured)

`tests/grasp.rs`: the curl of `atlas_lift.rs` (elbow 20° → 110° in 1 s, minimum jerk, held 0.5 s; every joint but the elbow and the grasp held; rigid tendons). The grip law is the default. The constant squeeze is grasp round 2's rule on this round's handle (`KENOMA_GRIP=constant`).

### 3.1 The grip through the curl (grip law)

| t (s) | elbow (°) | load across, along (N) | squeeze planned, held (N) | weaker contact's margin | FDS + FDP (N) |
|---|---|---|---|---|---|
| 0.0 | 20.0 | 18.6, +6.2 | 31.4, 32.2 | 1.72 | 116.8 |
| 0.1 | 20.8 | 19.2, +10.2 | 34.3, 34.7 | 1.69 | 120.3 |
| 0.2 | 25.2 | 19.6, +12.8 | 36.2, 36.7 | 1.70 | 123.9 |
| 0.3 | 34.7 | 19.7, +14.6 | 37.3, 37.7 | 1.70 | 124.7 |
| 0.4 | 48.6 | 18.3, +15.8 | 35.8, 35.9 | 1.68 | 114.9 |
| 0.5 | 65.0 | 14.7, +16.0 | 30.3, 29.9 | 1.63 | 89.5 |
| 0.6 | 81.4 | 9.7, +14.8 | 22.2, 21.5 | 1.59 | 56.2 |
| 0.7 | 95.3 | 7.1, +13.0 | 17.2, 17.1 | 1.65 | 36.1 |
| 0.8 | 104.8 | 8.5, +11.9 | 18.9, 19.3 | 1.72 | 33.3 |
| 0.9 | 109.2 | 10.0, +12.7 | 21.6, 22.2 | 1.74 | 35.3 |
| 1.0–1.5 (hold) | 110.0 | 10.6, +16.5 | 24.4, 24.9–25.0 | 1.72–1.73 | 37.9–38.2 |

- **How the grip follows the load.** The load across the squeeze is largest with the forearm low. At 20–50° the weight pulls nearly straight across the handle, and the upward acceleration adds to it. It falls to a third by 95°, where the deceleration takes weight off and the forearm's tilt turns the weight along the squeeze. The squeeze follows: 31 → 37 → 17 → 24 N. The flexors follow it: 117 → 125 → 33 → 38 N.
- **The tracking.** The held squeeze follows the planned one within 1 N (3 %), slightly above it in the hold, where the grasp's angle sits 0.04° past its target. The least margin is **1.59**, at 0.6 s, where the planned squeeze falls fastest and the held squeeze trails it by 0.7 N.
- The floor (14.9 N) and the ceiling (341 N) never bind.

### 3.2 Against the constant squeeze and the welded hand

| | Welded | Constant squeeze (round 2's rule, new handle) | **Grip law** | Round 2 as reported (μ 0.29, 200 N/mm) |
|---|---|---|---|---|
| Elbow stray; end | 0.018°; 0.0000° | 0.018°; 0.0001° | **0.019°; 0.0000°** | 0.018° |
| Least margin (weaker contact) | — | 1.02 | **1.59** | 1.003 (both contacts together; 0.79 for the weaker, section 1.3) |
| Margin in the hold | — | 1.82–1.83 | **1.72–1.73** | — |
| FDS + FDP | 27.6–33.4 N | 40.3–99.8 N | **33.2–125.3 N** | 58.1–119.0 N |
| FDS; FDP | 16.2–21.9; 11.5 N | 22.6–52.2; 17.7–47.6 N | **19.0–66.5; 14.1–58.9 N** | 31.4–62.1; 26.7–57.0 N |
| Interossei | — | 12.9–29.7 N | **10.9–35.8 N** | 18.1–35.1 N |
| Long finger extensors | 8.9–16.4 N | 13.7–19.9 N | **13.7–20.2 N** | 13.5–19.7 N |
| Largest tension across the wrist | 148.4 N | 214.6 N | **246.4 N** | 234.0 N |
| Largest tension across the elbow | 558.4 N | 592.7 N | **606.0 N** | 602.2 N |
| Finger muscles' elbow moment | −0.088 to +0.193 N·m | −0.133 to +0.218 | **−0.134 to +0.217** | −0.131 to +0.227 |
| Steps | 715 | 709 | **896** | 739 |

- **The finger flexors.** With the law they carry more where the load is largest (125 N at 0.3 s, +5 % on round 2) and far less with the forearm raised (33–38 N, against 58 N). At the end they carry about what the welded hand asks of them. The constant squeeze on the new handle peaks lower (100 N), because it holds no margin. Its margin rises to 1.83 where the load is small.
- **Wrist and elbow.** The tension across the wrist peaks at 246 N (+5 % on round 2, +66 % on the welded hand); across the elbow at 606 N (+1 %; +9 %).
- **Steps.** The time-varying grasp target costs 25 % more steps on the hinged arm (896 against 709).
- **Statics** (`a_held_weight_needs_a_squeeze_the_finger_flexors_make`). 2 kg held still with the forearm horizontal: squeeze 29.8 N (slip limit 17.9 N), knuckle moment 1.01 N·m, FDS 37.2 N, FDP 36.3 N. That is **3.74 N of FDS + FDP per newton held**, now inside R18e's derived band of 1.5–3.9 (round 2: 4.24, above it).

### 3.3 The other weight-holding runs (measured)

| Run | Round 2 (constant squeeze) | Grip law | Test |
|---|---|---|---|
| `atlas_lift.rs`, rigid: stray; fibre work; steps | 0.018°; 8.966 J; 739 | 0.019°; 8.939 J; 907 | passes |
| `atlas_lift.rs`, stretching tendons | 0.029°; 9.062 J; 856 | 0.028°; 9.023 J; 919 | passes |
| `real_elbow.rs`, hinged; real: stray | 0.018°; 0.021° | 0.019°; 0.024° | passes (quotes updated) |
| real elbow: peak joint force | 529 N at 30° (471 ulnar, 74 radial) | **532 N at 31°** (477, 73) | |
| real elbow: holding at 110° | 272 N | **269 N** | |
| real elbow: peak, holding over the weight | 27.0, 13.9 | 27.1, 13.7 | |
| real elbow: deepest overlap; slide; tip or twist | 20.5 %; 1.14 mm; 2.4° | 21.0 %; 1.14 mm; 2.5° | |
| real elbow: fibre work; gained; steps | 9.048; 8.339 J; 2,117 | 9.023; 8.313 J; 2,125 | |
| real elbow: stored in ligaments; cartilage; handle | 2.3; 31.7; 2.9 mJ | 2.5; 28.9; 11.7 mJ | |
| `atlas_shoulder.rs`, 1 kg whole arm, rigid: stray; fibre work; gained | 0.37°; 10.10; 9.23 J | 0.37°; 10.09; 9.22 J | see section 6 |
| whole arm, rigid: ECRL, ECRB, FDS, FDP, interossei, ED (largest activation) | 0.155, 0.165, 0.061, 0.117, 0.27, 0.207 | 0.140, 0.146, 0.055, 0.112, 0.22, 0.189 | |
| whole arm, stretching: stray; fibre work; gained; tendons | 0.26°; 10.72; 9.85; 0.49 J | 0.26°; 10.70; 9.83; 0.48 J | see section 6 |

- **The elbow's load** barely moves. The squeeze is larger early in the curl, where the peak joint force falls (+3 N), and smaller at the end (−3 N holding).
- **The handle stores four times the energy** at the softer, measured stiffness (11.7 mJ for 25 N at 27 N/mm). The cartilage's share is reported with it taken out.
- **In the whole arm** the co-contraction of a power grip is a little smaller: ECRB 0.146 against 0.165, interossei 0.22 against 0.27. The kilogram's static squeeze at μ 0.45 with the margin (about 16 N) is below round 2's (17 N at μ 0.29 with none).

## 4. The 2 kg tissue curl (measured)

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`. Defaults, `--profile measure --features biomech/parallel`, 8 threads, `nice -n 10`. The machine was shared, at a load of 15–20. The run started before the merge of `ebff1968`. That merge brought no change to the tissue arm's physics (a function moved to `tissue_binding.rs`) and none to `arm.json` but this lane's. In the tissue arm the grasp is held closed on the handle (grasp round 2), so the law's still squeeze for 2 kg (`grasping`: 31.4 N at 27 N/mm) only closes the fingers 1.97° past the handle (round 2: 0.29°). That moves the hand's mass a little.

| | Tissue round 15, merged (book catch-up re-run) | **Grasp round 3** |
|---|---|---|
| Claim | MET, 110.2°, 0.15° off | **MET, peak 110.2°, 0.14° off** (turning at −0.020 rad/s) |
| Largest stray (lead-in) | 1.48° (0.98°) | **1.47° (0.98°)** |
| Into bone; between paired muscles | 0.40; 0.39 mm | 0.40; 0.40 mm (0.38 mm of surface overlap) |
| Deepest overlap of any two surfaces | — | 2.03 mm (biceps long in brachioradialis at 0.60 s) |
| Moment at the end: tissue; the 22 line muscles | 5.78; 1.15 N·m | 5.77 N·m; line muscles' elbow moment −0.27 to +1.19 N·m over the move |
| Fibre work; on the skeleton (tissue; line muscles) | 11.66; 10.33; 0.74 J | 11.65; 10.31; 0.74 J |
| Tissue solves; iterations a solve | — ; 8.2 | 389; 9.0 |
| FDS + FDP (line muscles beside the bodies) halfway; at the end | 98.5 N; — | 103.3 N; 43.2 N |
| Steps; whole run | 1,063 s | 1,399 s; 1,703 s (load 15–20) |
| Peak memory | — | 371 MB (650 MB resident by `time`) |
| The line model of the nine: stray; fibre work | — | 0.022°; 8.932 J |

**The claim is met**, and the curl moves by hundredths of a degree. The recording was written to the main checkout's `local/recordings/elbow-curl-grasp3.kenrun` (2,015,407 bytes). The committed `models/arm/recordings/elbow-curl.kenrun` is left for the lead to replace or keep.

## 5. Code and tests changed

- `crates/biomech_arm/src/grasp/grip.rs` (new): `GripLaw`, `GripPlan`, `GripReflex`, with unit tests: the spline, the reflex's latency, V5's friction scaling, White's offset, and the static squeeze's worst orientation.
- `crates/biomech_arm/src/grasp.rs`:
  - `HandleDefinition::wrap`;
  - `handle_load`, the load's parts across and along the squeeze;
  - `planned_squeeze`, which counts the along-load;
  - `grasping` (law, still), `grasping_with` (law, motion) and `grasping_through` (constant);
  - `HandleContact::{contact_margin, needed_squeeze_with}`; `slip_margin` and `needed_squeeze` include the wrap.
  - The fingers body's source is a registry id, `deleva1996`, not prose (lead's item; see below).
- `crates/arm_builder/src/{grasp,spec}.rs`, `models/arm/spec.toml`, `arm.json`:
  - the handle's friction, wrap and stiffness, and their provenance;
  - the grasp joint's `source` is `bain2015` (it was the range note, prose; the note moved to the grasp's provenance as "range").
  - `arm_builder` rewrote `arm.json` and `build-report.md`. This lane's entries only: the grasp section.
- **Tests:**
  - `tests/common/hand.rs`: `holding_weight` takes the movement's duration and returns the plan; `Steer` writes it into a target; `KENOMA_GRIP=constant`.
  - `atlas_lift.rs`, `atlas_shoulder.rs` (whole-arm runs) and `real_elbow.rs` (hinged and real curls) steer the grasp's target. The whole arm's end error is taken against the grasp's last planned angle. `real_elbow.rs`'s grasped quotes are updated, with round 2's in comments.
  - `tests/grasp.rs`: the curl in four forms (welded, constant, law, expecting 1 kg), the weaker-contact margin, the trace. New tests: `the_grip_follows_the_load_with_a_measured_margin` (V1, V2, V3) and `an_object_heavier_than_it_looks_slips_and_the_reflex_recovers_the_grip` (V7). Two expectations moved with the measured handle:
    - the contacts' mean now lies 1.07 mm from `grip` (0.16 mm at 200 N/mm);
    - the flexor-load comparison with the welded hand is restated, because with the forearm raised the law asks the flexors for about what the welded hand does.
- **Lead's item (registry):** `every_lab_source_is_in_the_registry` (biomech_labs) failed on the grasp joint's prose source and then on the fingers body's. Both are now registry ids, and the test passes. The handle's provenance cites `seo2010`, `welcome2004` and `dong2013`. These are R19b's proposed ids, not yet in the registry. No lab cites them, so the test does not see them; they are in the table below for registration.
- **Not changed:** `biomech`'s controller (`task.rs`). The handle was already counted (grasp round 2), and the plan enters only as the grasp's target.
- **Not changed:** the laboratories. They still weld their weights. The `grasp` lab reads μ from the arm (now 0.45) and has no wrap, so its worked-example test fails until the chapter is updated (section 6).

## 6. Checks

- **Workspace tests** (`--profile measure`, after merging `ebff1968`): **1,251 passed, 10 failed**, 99 ignored. A later fix makes two of the ten pass, leaving 8:
  - **Fixed after the run:** the two whole-arm runs of `atlas_shoulder.rs` failed on their quotes and on the energy account's 1e-5 J. The handle's damping now dissipates about 4e-5 J, because the squeeze changes. It is now counted (`elements_lost`), and the quotes are updated. Re-run: all three whole-arm runs pass, the moving girdle's included. The account closes to 1.4e-6 and 3.4e-7 J.
  - **Known model disagreements:** wrist ulnar deviation, supraspinatus with the fixed girdle, the evoked twitch, and the weight-curl lab's 9 kg lift (2 tests).
  - **This round's, for the book pass:** `grasp_reproduces_the_worked_example` (biomech_labs, `arm_catchup.rs`). The lab reads μ from the arm, so the chapter's 0.29 example becomes 0.45 (listed in `book-pass-numbers.md`).
  - **Not this round's, not verified on the base:** `kenoma_desktop` `headless.rs` (2 tests): "shoulder-girdle has no labels". The shoulder-girdle lab does not use the grasp or the handle.
- **Weight-holding tests** on the merged tree: `grasp.rs` 9/9, `atlas_lift.rs`, `real_elbow.rs` (8, one ignored as before), `atlas_shoulder.rs` whole-arm runs 3/3, the `grip` unit tests 5/5.
- **Lead's item:** `every_lab_source_is_in_the_registry` passes.
- **Clippy** (`biomech_arm`, `arm_builder`, `biomech_labs`, all targets): clean. rustfmt: clean on every file changed.
- `python3 tools/book/sources.py check`: 1,899 sources ok. The parameter register (`models/arm/register/arm.toml`) carries the new friction, wrap and stiffness. The R19b ids are named in the text only, because a register candidate must be registered.
- `./book/build.sh` (WASM and mdBook): built. **labcheck:** 109 laboratories, 0 failed.
- `arm_builder --check`: passes on the merged tree.
- `python3 -I tools/research/grasp3/white2015_digitise.py` reproduces `white2015_fig3.csv` byte for byte.
- **Runs:**
  - the tissue curl: 28:36 wall, 650 MB resident, `nice -n 10`, 8 threads, at a load of 15–20;
  - the line-model weight tests: a few minutes;
  - one long run at a time.
- **Welded hand:** not re-run. No code on the welded path changed, and the handle's data is not used there.

## 7. For the owner

1. **N_min is unsourced** (chosen: half the static need across the squeeze). No power-grip measurement of the residual grip at small load was found (R19b). It never binds in today's runs. A search for it (e.g. grip during a handle's rotation in the hand) would settle it.
2. **White 2015's offset is extrapolated** from a 0.2–0.7 kg pinch to a 1–2 kg power grip. The movement's frequency, 1/(2T), is a chosen equivalence for a single movement. Neither matters for today's slow curls (N₀ = 0), but both will matter for fast or repeated movements.
3. **The slip reflex's step and its 50 ms rise are chosen.** The step restores the planned margin for the load felt. Johansson's papers give the latency, not the size; reading them in full (R19b's "Access needed") might.
4. **The laboratories** still weld their weights (grasp round 2's open item). The `grasp` lab now opens at μ 0.45 without the wrap, and its chapter test fails until the book pass (listed in `book-pass-numbers.md`).
5. **The recording**: the committed `elbow-curl.kenrun` is from before this round. The re-run's recording is in `local/recordings/`.
6. **Sources to register:** the handle's provenance cites `seo2010`, `welcome2004` and `dong2013`, and the report also cites `white2015`, `toma2020`, `gordon1991` and `willemet2025`. None is in the registry yet (table below).
7. **Cost:** the time-varying grasp target costs 25 % more steps on the hinged line-model curl (896 against 709), and less on the real elbow (2,125 against 2,117).

## New sources

Proposed by R19b (its Sources table has the full rows); not yet in `reference/sources/`. The registry was not edited.

| Proposed id | Citation | DOI | Licence | Read | Used for |
|---|---|---|---|---|---|
| `white2015` | White O (2015). The brain adjusts grip forces differently according to gravity and inertia: a parabolic flight experiment. Front Integr Neurosci 9:7 | 10.3389/fnint.2015.00007 | CC BY 4.0 | full; Figure 3 digitised here | N₀; V4 |
| `dong2013` | Dong RG, Welcome DE, McDowell TW, Wu JZ (2013). J Sound Vib 332:1125–1140 | 10.1016/j.jsv.2012.10.003 | author manuscript | full, tables (R19b's helper) | contact stiffness 27 N/mm |
| `welcome2004` | Welcome D, Rakheja S, Dong R, Wu JZ, Schopper AW (2004). Int J Ind Ergon 34:507–518 | 10.1016/j.ergon.2004.06.005 | closed (CDC Stacks copy) | full (R19b's helper) | wrap 1.22 |
| `seo2010` | Seo NJ, Armstrong TJ, Young JG (2010). Ergonomics 53:92–101 | 10.1080/00140130903389035 | author manuscript | full (R19b's helper) | palm friction (composite 0.45) |
| `toma2020` | Toma S, Caputo V, Santello M (2020). Front Hum Neurosci 14:198 | 10.3389/fnhum.2020.00198 | CC BY 4.0 | full (R19b) | τ; V3 |
| `gordon1991` | Gordon AM, Forssberg H, Johansson RS, Westling G (1991). Exp Brain Res 83:477–482 | 10.1007/BF00229824 | closed | abstract (R19b) | V7's scenario |
| `willemet2025` | Willemet L et al. (2025). J Physiol | 10.1113/JP286486 | PMC open access | full (R19b) | V7's range |

Registry ids used: `hiramatsu2015`, `johansson1987`, `westling1984`, `mcfarland2023`, `bain2015`, `hume1990`, `deleva1996`, `lee2015-finger`, `jacobson1992`, `kursa2005`.
