# R19d: what a real arm can curl, and the evoked twitch

Research round R19, topic d, 2026-11-19. Base `feature/accurate-arm-baseline` at `9b941036`. No model value, test, registry or book file was changed. Every "computed here" number comes from `tools/research/r19d/r19d_curl.py` (63 of 63 match) or `r19d_twitch.py` (20 of 20); see that folder's README.

Labels as in R18:
- **derived**: from sourced values plus a stated assumption;
- **(judgement)**: an opinion;
- read depth is given per source; abstract-only numbers are leads.

## Summary

### 1. Curl capacity

The weight-curl lab moves the elbow from 20° to 110° in 1 s along a minimum-jerk path (a smooth path whose acceleration starts and ends at zero). Its tendons are rigid and the model is the unscaled atlas man (1.72 m, 65 kg).

**What the move needs** (computed here from `models/arm/arm.json`):
- Forearm and hand: 1.449 kg, with a moment of inertia of 0.0565 kg·m² about the elbow axis. The moment of inertia is the rotational counterpart of mass.
- The weight hangs 0.291 m from the axis.
- **9 kg needs 21.9 N·m at 0.20 s**, where the lab stops 0.2 N·m short. At that instant the elbow is at 25°, turning at 69°/s; 7.4 N·m goes to accelerating the arm and 14.3 N·m to holding it against gravity. So the model's elbow flexors can supply about 21.7 N·m there.
- The move's largest need comes later: **26.9 N·m at 0.45 s** (56°, 165°/s).

**Is the model too weak near extension? Yes.**
- `freylaw2012`'s 30 young men, scaled to the atlas man's size by the model's own rule (÷ 1.313), hold **31.6 N·m in the state where the model fails**. The model's 21.7 N·m is 0.69 of that.
- Isometrically (at a fixed angle) the model holds 0.52 of the men's moment at 15° and 0.74 at 40°, but 1.05–1.13 from 65° to 110°.
- The men keep 0.94 of their 90° moment at 15°; the model keeps 0.43.
- The cause found by earlier rounds stands: small moment arms (leverage) near extension. The operating length does not explain it (below).

**But the lab's limit is about right.**
- The measured strength surface (torque by angle and speed) gives the mean young man, at the atlas man's size, **8.8 kg** as the heaviest weight for this exact move.
- For him the move binds mid-way (61°, 168°/s), where shortening speed costs the most strength. Near the start he has spare.
- 1 SD weaker in every cell: 6.3 kg. 1 SD stronger: 11.2 kg. Freylaw's men at their own size (1.80 m, 81.5 kg): 11.8 kg.
- The model meets the measured surface mid-move (it holds at least 0.99 of it at 56°, 165°/s with 8.7 kg) and falls short near the start. It reaches about the same weight by failing in a different place.

**Real curls** (measured one-repetition maximum, 1RM: the heaviest weight lifted once):
- Trained young men curl 22.6 (SD 5.7) kg one-armed with a dumbbell (`nuzzo2023`, 12 men, 30 y, 1.81 m, 83.8 kg) and 22.7 (4.2) kg (`parpa2025`, 11 trained men).
- That is about 17–17.5 kg scaled to a 65 kg man.
- These are slow lifts: Nuzzo's paced repetitions used a 2-s lift. A slow lift is limited by isometric strength near 90° (15.7 kg for Freylaw's mean man at the atlas size, computed here), not by the 1-s move's speed.
- No study of untrained young men's dumbbell 1RM with stated lift speed was found.

**Operating length.**
- The model's flexors sit at 1.23 of their optimal fibre length at 10°; the best band in the calibration sweep is 1.09–1.15.
- Moving into that band gains about 0.6 N·m at 15° at the atlas size: 3 % of the gap to the measured men, or about 0.3 kg in the lab near the start.
- It may decide whether 9 kg passes, but it does not explain the near-extension weakness.
- The in vivo sarcomere evidence (1.31) points the other way.

**Recommendation for the lab's heaviest weight: 8.5 kg** (the slider's 0.5-kg step at or below both the measured 8.8 kg and the model's 8.7–8.9 kg).
- Provenance: the measured strength surface of `freylaw2012`'s men, scaled to the atlas man, for the default 1-s move.
- The near-extension weakness should stay a recorded model disagreement. It should not be hidden by the slider.

### 2. The evoked twitch

The test compares the model's biceps twitch with `arney2025`'s 0.228 (doublet torque over maximal voluntary torque). `arney2025`'s methods (read in full):
- **Stimulation:** a supramaximal doublet (two pulses 10 ms apart, 100 Hz, 100 µs, 400 V), delivered **through 2.0 × 4.5 cm electrodes over the biceps belly**: cathode midway between the deltoid's front edge and the elbow crease, anode over the distal biceps tendon.
- **Timing:** at rest just after each maximal effort, so the twitches are **potentiated** (made larger by the preceding contraction).
- **Posture:** shoulder flexed 50°, elbow 90°, forearm fully supinated.
- **Co-stimulation:** the paper does not say whether brachialis or brachioradialis were stimulated. `todd2003` describes the same placement as stimulating "intramuscular nerve fibres innervating biceps and brachialis".

**The comparison is not like for like in four ways:**
1. **The ratio mixes groups.** The doublet is the 14 young men's (15.1 N·m), but the denominator, 66.1 N·m, is the mean of all 31 men, young and old. The young men's own maximal torque is not printed. **Derived** from the pooled means, assuming age lowers strength by the same factor in both sexes, it is 75.3 N·m, so the share is about 0.20 (0.19–0.23).
2. **Brachialis is very likely co-stimulated** (`todd2003`'s description of the method). The model stimulates biceps alone. With brachialis included, the model's twitch share would be about 1.8 times as large for the same pulse (derived).
3. **The doublet is potentiated.** `kohn2018`'s single twitches at the same site, 11 men, grew 1.58-fold after a maximal effort (0.103 → 0.163 of MVC). `zoughaib2026`'s triceps twitches grew 2.24-fold. The model has no potentiation.
4. **The denominators differ.** Measured MVC is voluntary, about 96 % of the muscles' true maximum and net of antagonists. The model's denominator is every flexor fully active.

**What the test should compare:**
- the model's twitch of biceps **and** brachialis;
- against a target of the young men's doublet over the young men's MVC, about 0.20, corrected to the true maximum, about 0.19;
- with the deactivation time re-fitted to the half-relaxation time of potentiated twitches, since the 66.1 ms is a potentiated doublet's.

Better still, use a pulse-free check: fit the deactivation time to the half-relaxation alone and record the twitch's size as a separate, documented comparison (section 2.4).

**Open questions for the owner.**
1. Set the lab's heaviest weight to 8.5 kg on this measured basis?
2. Change the twitch test to stimulate biceps and brachialis against a young-men-only target, about 0.20?
3. Should the model's elbow flexor leverage near extension be the next modelling item? It is the cause of both the A3 margin at 15° and the curl's near-start failure.

## 1. Curl capacity

### 1.1 The lab and the model

From `crates/biomech_labs/src/labs/arm/weight_curl.rs`:
- Only the elbow is free. Every other joint is held at the atlas pose: arm hanging, forearm supinated (pronation coordinate at its reference, −77°).
- The weight is a point mass at the `grip` landmark.
- Elbow damping 0.2 N·m·s/rad.
- Minimum-jerk target from 20° to 110° in 1.0 s.
- The controller asks for the torque the target needs. The run stops when the muscles fall more than 0.05 N·m short.

As found by earlier rounds:
- 8.7 kg is raised. 9 kg stops at 0.20 s, 0.2 N·m short (tissue round 14).
- 9.5 kg is 0.2 N·m short "near the start, where the elbow is nearly straight" (code comment); 10 kg is 0.6 N·m short.

Model quantities (computed here; arm.json sha256 `a6ab6d25…`):

| Quantity | Value |
|---|---|
| Ulna + radius + hand bodies | 1.449 kg |
| Their moment of inertia about the elbow axis | 0.0565 kg·m² |
| Grip's distance from the elbow axis | 0.291 m |
| Inertia with 9 kg at the grip | 0.821 kg·m² |
| Elbow reference angle (atlas pose) | 11.9° |
| Forearm and hand's own gravity moment at 90° | 2.28 N·m |
| Gravity moment per kg at the grip, 90° | 2.78 N·m/kg |
| Move: peak speed / peak acceleration (at 0.211 s, 26.0°) | 168.8°/s / 9.07 rad/s² |

### 1.2 What the default move needs at 9 kg

Need = inertia × acceleration + gravity's moment + damping. Measured capacity is `freylaw2012`'s men in that state (angle, speed), bilinearly interpolated and divided by 1.313 for the atlas man's size. All values are computed here.

| t (s) | Angle (°) | Speed (°/s) | Need (N·m) | of which inertia | of which gravity | Measured capacity, atlas size (N·m) |
|---|---|---|---|---|---|---|
| 0.1 | 20.8 | 21.9 | 18.06 | 5.57 | 12.41 | 39.64 |
| **0.2** | **25.2** | **69.1** | **21.94** | 7.43 | 14.27 | **31.59** |
| 0.3 | 34.7 | 119.1 | 24.84 | 6.50 | 17.93 | 28.70 |
| 0.4 | 48.6 | 155.5 | 26.65 | 3.71 | 22.39 | 27.05 |
| 0.5 | 65.0 | 168.8 | 26.55 | 0.00 | 25.96 | 26.01 |
| 0.6 | 81.4 | 155.5 | 24.24 | −3.71 | 27.41 | 25.41 |
| 0.7 | 95.3 | 119.1 | 20.81 | −6.50 | 26.89 | 26.30 |
| 0.8 | 104.8 | 69.1 | 18.44 | −7.43 | 25.63 | 27.67 |
| 0.9 | 109.2 | 21.9 | 19.30 | −5.57 | 24.79 | 37.35 |

Reading the table:
- The largest need at 9 kg is 26.9 N·m at 0.45 s (56°, 165°/s); at 8.7 kg it is 26.1 N·m.
- At 0.20 s, 9 kg needs 21.9 N·m and 8.7 kg 21.3 N·m; each kilogram adds 2.24 N·m there.
- The model stops 0.2 N·m short at 0.20 s, so its capacity there is about **21.7 N·m**. That allows about **8.9 kg** near the start. The lab found 8.7 kg raised and 9 kg not; the difference lies in the controller's feedback and the rounding of the printed shortfall **(judgement)**.

Passive muscle forces are left out of the need. They sit inside both the model's capacity and the men's measured torques: `freylaw2012` subtracted only gravity.

### 1.3 Measured strength near extension and at speed

`freylaw2012`, Table 4, men (read in full, author manuscript; 30 men, 24.2 (5.1) y, 1.801 (0.063) m, 81.5 (9.2) kg; Biodex System 3; seated, shoulder about 25° flexed, forearm supinated; gravity torque subtracted; the torque unit is not printed and N·m is assumed, as the registry notes). Peak flexion torque, mean (SD), N·m:

| Velocity | 15° | 40° | 65° | 90° | 110° |
|---|---|---|---|---|---|
| 0 (isometric) | 56.4 (13.5) | 62.9 (14.8) | 63.0 (12.9) | 60.3 (12.6) | 56.4 (14.0) |
| 60°/s | 41.2 (11.0) | 43.9 (10.4) | 44.7 (10.0) | 42.3 (9.5) | 35.7 (7.9) |
| 120°/s | 36.1 (9.5) | 38.0 (8.8) | 38.7 (8.3) | 36.8 (7.5) | 27.9 (6.4) |
| 180°/s | 32.1 (9.5) | 33.9 (8.1) | 33.1 (8.7) | 29.2 (8.8) | 18.7 (8.1) |

(240 and 300°/s are omitted: more than half the men could not reach those speeds at the low angles. The registry's CSV transcribes only some of the isokinetic cells; the full table is above and in the script.)

**Model against measured** (both at `freylaw2012`'s size; model values from `models/arm/build-report.md`; computed here):

| Angle | Model isometric (N·m) | Model / men |
|---|---|---|
| 15° | 29.6 | 0.52 (−1.99 SD; the build report gives 1.98 from unrounded values) |
| 40° | 46.8 | 0.74 |
| 65° | 66.3 | 1.05 |
| 90° | 68.2 | 1.13 |
| 110° | 59.1 | 1.05 |

**In the lab's failing state** (25.2°, 69°/s):
- The men hold 41.5 N·m, or 31.6 N·m at the atlas size.
- The model holds about 21.7 N·m: **0.69 of the men**.
- The model's dynamic share there, 21.7 over its own isometric 27.9 N·m (interpolated, atlas size), is 0.78. The men's is 0.70. So the model's force–velocity behaviour is not the cause: it loses *less* to speed than the men do. The deficit is isometric, near extension.

**Mid-move** (56°, 165°/s): the men at the atlas size hold 26.4 N·m, and the model held at least 26.1 N·m with 8.7 kg (0.99 of them).

**Other measurements:**
- `arney2025`'s young men lifted a load of 20 % of their maximal torque through 80° (10° to 90° of flexion) on a Biodex at a mean 184.3 (9.4)°/s, with mean torque 34.4 (4.9) N·m and power 102.6 (20.5) W (Table 2; 14 men, 24.0 y, 1.79 m, 81.9 kg). This is a dynamic check for a later round.
- A second torque–angle study of men's elbow flexion, to test `freylaw2012`'s unusually flat curve (0.94 of the peak at 15°), was sought and not read. The leads are `sato2022` (20°, 55°, 90°; sedentary young adults), `philippou2004` (14 young men, 20–130°), `tsunoda1993`, `knapik1983` and `hasan1985`; none is open (Access needed).
- The register finding `elbow-flexion-near-extension` already notes that no measured moment arm of the elbow flexors near full extension is registered.

### 1.4 Measured curl maximums

| Study (depth) | Subjects | Exercise | 1RM | Other loads |
|---|---|---|---|---|
| `nuzzo2023` (full, CC BY; PMC10191922) | 12 men, 30.2 (7.7) y, 1.806 m, 83.8 kg; 8.4 y of resistance training | One-arm standing dumbbell curl, forearm supinated, no lumbar extension or shoulder flexion allowed; 0.5–1 kg increments | **22.6 (5.7) kg**; 0.27 (0.05) of body mass | Repetitions to failure: 60 % 1RM 12.3 (4.4), 80 % 1RM 6.5 (2.7); paced 2 s up, 1 s pause, 2 s down |
| `parpa2025` (full, CC BY; PMC12550948) | 11 trained men, 25.4 (6.3) y, 1.774 m, 86.9 kg | Standing dumbbell curl, supinated ("a dumbbell in each hand") | **22.73 (4.22) kg** (16–30) | — |
| `massini2022` (full, CC BY; PMC8997733) | 30 well-trained men, 23.7 y, 1.787 m, 78.7 kg | Arm curl (bar, both arms) | 44.8 (9.3) kg (both arms) | — |

Scaled to a 65 kg man by body mass (lifted mass ∝ torque ÷ forearm length ∝ body mass under the model's rule; **derived**):
- `nuzzo2023`: 17.5 kg; `parpa2025`: 17.0 kg.
- `freylaw2012`'s mean man (untrained, not selected for training) holding a weight still at 90°: 15.7 kg (computed here).
- A 1RM is a slow lift. These numbers are upper bounds for the lab's 1-s move, which binds on speed mid-way, not on the 90° isometric moment.

No dumbbell 1RM of untrained young men with the lift's speed recorded was found. `hubal2005` (585 adults, elbow flexor 1RM by preacher curl, untrained) gives baselines only in its full text (Access needed).

### 1.5 The operating length (1.23 against a best band of 1.09–1.15)

From `models/arm/build-report.md` and `spec.toml [operating.elbow_flexors]`:
- With the elbow muscles at their measured shares, every operating length from 1.02 to 1.24 keeps flexion within 2 SD at all five angles.
- The best is 1.92 SD low at 15°, for 1.09–1.15; the model's 1.23 gives 1.98.

Computed here:
- The difference is 0.06 SD × 13.5 N·m = 0.81 N·m at `freylaw2012`'s size, 0.62 N·m at the atlas size.
- That is **3 %** of the 26.8 N·m gap to the men at 15°.
- If it were kept wholly in motion, it would add about 0.28 kg near the start.

**Assessment:**
- The operating length does not explain the model's weakness near extension.
- At most it decides whether 9 kg clears the start. 8.7 kg plus 0.28 kg is about 9.0 kg, and then the mid-move need, 26.9 N·m at 9 kg, against the model's unmeasured mid-move capacity, decides.
- The in vivo biceps sarcomere lengths (n-weighted 3.53 µm, 1.31 of 2.7 µm; `adkins2021pnas`, `sanchez2015`, in the spec note) point to a longer operating length, not a shorter one.
- So moving to 1.09–1.15 would trade one piece of evidence for a 3 % gain **(judgement: not worth it on its own)**.
- The cause recorded in the register (finding `elbow-flexion-near-extension`) is leverage: the model's flexor moment arms at 15° are biceps 21, brachialis 12 and brachioradialis 14 mm. A measured moment-arm curve near extension is the evidence needed.

### 1.6 Recommendation for the lab's heaviest weight

**8.5 kg.**
- The measured basis is `freylaw2012`'s men's angle–velocity strength surface, scaled to the atlas man's size by the model's own rule. The mean man could move 8.8 kg in the default move; a man 1 SD weaker, 6.3 kg.
- The slider steps by 0.5 kg, so 8.5 kg is the largest step at or below both the measured mean and the model's own limit.
- The lab's comment should cite this report and say that the model reaches the limit in a different place from the men: near the start, where its leverage is low, where they reach it mid-way.

If the owner prefers the slider to show where the model fails, 9 kg or more makes that visible. That is a teaching choice, not a measurement **(judgement)**.

## 2. The evoked twitch

### 2.1 What `arney2025` did (read in full, CC BY 4.0)

**Subjects:** 14 young men (24.0 (2.2) y, 1.79 m, 81.9 kg), 14 young women, 17 older men and 15 older women.

**Setup:**
- Biodex System 4, seated.
- Shoulder flexed 50°, elbow on a pad at 90°, forearm fully supinated in an orthosis.
- Side not stated.

**Muscle stimulation (section 2.2.4):**
- "The BB muscle was directly stimulated to produce a maximal twitch of the elbow flexor muscles."
- Paired stimuli (400 V, 100 µs, 100 Hz), i.e. a doublet.
- Custom electrodes 2.0 × 4.5 cm. "The cathode was placed directly over the muscle belly, midway between the anterior edge of the deltoid and the elbow crease. The anode was placed over the distal biceps tendon."
- Intensity: raised to a plateau of the twitch torque, then by 20 % more.

**Timing (section 2.3.2, Fig. 1):** the doublet was delivered "during the MVIC and at rest following the MVIC", so the resting doublets are **potentiated**. Table 3 calls them "potentiated twitch torque".

**Other stimulation:**
- Brachial plexus single pulses (cathode at the supraclavicular fossa) gave Mmax of biceps, brachioradialis and triceps.
- TMS gave voluntary activation, 96.0 (3.7) % in young men.

**Results:**
- Potentiated doublet torque 15.1 (4.0) N·m in young men (Table 3), with half-relaxation 66.1 (10.6) ms.
- MVIC pooled by age (young 54.9 (25.1), older 43.7 (17.8) N·m) and by sex (males 66.1 (17.0), females 30.6 (6.7) N·m). **No young-men MVIC is printed** (Fig. 3 only).

**Brachialis and brachioradialis:**
- The paper does not say whether they were co-stimulated.
- `todd2003` (full, PMC2343213) describes the same montage, a surface cathode over the muscle with the anode over the bicipital tendon 2–3 cm above the elbow, as stimulating "intramuscular nerve fibres innervating biceps and brachialis".
- Brachialis lies directly under the distal half of biceps, beneath the cathode's position. With a plateau-plus-20 % intensity, current reaching it is expected **(judgement, supported by `todd2003`)**.
- Brachioradialis lies lateral and distal. It is not described as stimulated by this montage anywhere read.

### 2.2 The four mismatches

1. **The group in the ratio** (computed here).
   - The test's 0.228 is 15.1 (young men) over 66.1 (all 31 men). Over the young adults' 54.9 it would be 0.275.
   - The young men's own MVIC: the four group means satisfy three independent pooled means (the age and sex totals agree to 0.9 N·m). Assuming the older/young ratio is the same in both sexes, the fit gives a ratio of 0.78, young men 75.3 N·m and young women 34.5 N·m (**derived**). The young men's share is then **0.201**.
   - Bounds: older men at 0.7 of young men gives 79.1 N·m (0.191); at 1.0, 66.1 N·m (0.228).
2. **Biceps alone or biceps and brachialis** (derived).
   - With the model's peak forces (biceps 521.9 N, brachialis 756.6 N) and `murray2000`'s moment arms, biceps plus brachialis moves 1.80 times as much as biceps alone (peak arms 4.7 and 2.6 cm) or 1.82 times (average arms).
   - The model's 50-ms biceps pulse reached 0.176. Brachialis included, the same pulse would reach roughly 0.32 (the model's nonlinearity makes this approximate).
   - A real twitch-length pulse would reach about 0.20 well within the search range, instead of needing 149 ms, which the test comment rightly calls no longer a twitch.
3. **Potentiation.**
   - `kohn2018` (full, CC BY; 11 men, 23 (3) y; biceps-belly stimulation with 4 × 4 cm electrodes; supinated): single twitches of 22.1 (7.7) N at rest and 34.9 (8.1) N potentiated, against an MVC of 213.6 (49.6) N. That is 0.103 and 0.163 of MVC, a 1.58-fold potentiation (computed here).
   - `zoughaib2026`'s triceps: 3.4 against 7.6 N·m, 2.24-fold.
   - The model has no potentiation. An unpotentiated equivalent of 0.201 is about 0.13 at `kohn2018`'s 1.58 (derived across studies).
   - The doublet over a potentiated single twitch: 0.201 against 0.163, 1.23-fold (derived across studies).
4. **The denominator.**
   - `arney2025`'s MVIC is voluntary: 96.0 % activation in young men, net of triceps co-activation.
   - Over the young men's true maximum the share is about 0.193 (derived).
   - The model's maximum is every elbow-crossing flexor, wrist and finger muscles included, fully active. R19c section 3.4 discusses why that is an upper bound.

### 2.3 Is the comparison like for like?

No. The test stimulates a smaller muscle set than the measurement did (biceps against biceps plus, very likely, brachialis). It divides by a group mean that includes older men. And it targets a potentiated doublet with an unpotentiated model.

The first two errors work in opposite directions:
- The group mismatch overstates the target: 0.228 instead of about 0.20.
- The muscle-set mismatch understates the model's twitch, by about 1.8 times.

The half-relaxation target is also a potentiated doublet's (66.1 ms in young men). Potentiation may shorten relaxation a little: `zoughaib2026`'s triceps 63 → 58 ms, `kohn2018`'s supinated 42.2 → 37.3 ms, not significant. Doublets relax more slowly than single twitches.

### 2.4 What it should compare (proposal)

1. **Stimulate biceps (both heads) and brachialis** in `elbow_flexors()`, as `todd2003` describes the montage. Leave brachioradialis unstimulated.
2. **Target the young men's own ratio:** 0.20 (0.19–0.23 from the bounds above), not 0.228. Recompute it from a young-men MVIC if one can be read from `arney2025`'s Fig. 3 or obtained from the authors (Access needed).
3. **Model potentiation or compare unpotentiated twitches.** Either:
   - target the unpotentiated equivalent, about 0.13 (derived); or
   - better, keep the twitch size out of the deactivation fit. Fit the deactivation time to the half-relaxation with a pulse of fixed, physiological length (two pulses of the activation model's shortest response), and record the size ratio as its own documented comparison with this report's caveats.
4. **Re-fit the deactivation time** (currently 85 ms, fitted with the old shares) after 1–3, and re-run `fit_the_deactivation_time_to_the_pooled_half_relaxation`.
5. **Set the posture to `arney2025`'s:** shoulder flexed 50° (the test now uses the arm at the side). This changes biceps long head's length slightly.

## Proposed CSV rows

```
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,source_id
one-arm dumbbell curl 1RM,trained men 30.2 y 1.806 m 83.8 kg,22.6,kg,5.7,SD,12,standing; supinated; 0.5-1 kg increments,Table 1,full,nuzzo2023
dumbbell curl 1RM over body mass,trained men 30.2 y,0.27,ratio,0.05,SD,12,as above,Table 1,full,nuzzo2023
repetitions to failure at 60% 1RM,trained men,12.3,repetitions,4.4,SD,12,dumbbell curl; 2 s up 1 s pause 2 s down,Table 1,full,nuzzo2023
repetitions to failure at 80% 1RM,trained men,6.5,repetitions,2.7,SD,12,as above,Table 1,full,nuzzo2023
dumbbell biceps curl 1RM,trained men 25.4 y 1.774 m 86.9 kg,22.73,kg,4.22,SD,11,standing; supinated; range 16-30 kg,Table 1,full,parpa2025
arm curl 1RM (both arms),well-trained men 23.7 y 1.787 m 78.7 kg,44.8,kg,9.3,SD,30,bar,Table 1,full,massini2022
elbow flexion peak torque 15 deg 60 deg/s,men 24.2 y 1.801 m 81.5 kg,41.2,N m,11.0,SD,30,Biodex; supinated; gravity subtracted,Table 4,full,freylaw2012
elbow flexion peak torque 40 deg 60 deg/s,men,43.9,N m,10.4,SD,30,as above,Table 4,full,freylaw2012
elbow flexion peak torque 15 deg 120 deg/s,men,36.1,N m,9.5,SD,30,as above,Table 4,full,freylaw2012
elbow flexion peak torque 15 deg 180 deg/s,men,32.1,N m,9.5,SD,30,as above,Table 4,full,freylaw2012
mean torque in max-velocity lifts of 20% MVIC,young men 24.0 y,34.4,N m,4.9,SD,14,Biodex isotonic; 80 deg range from 10 deg; mean 184.3 deg/s,Table 2,full,arney2025
elbow flexor single twitch over MVC (resting),men 23 y,0.103,ratio,,,11,biceps-belly stimulation; supinated; elbow 110 deg included,Table 1 and Abstract (computed),full,kohn2018
elbow flexor single twitch over MVC (potentiated),men 23 y,0.163,ratio,,,11,as above,Table 1 and Abstract (computed),full,kohn2018
young men's elbow flexion MVIC (derived),young men 24.0 y,75.3,N m,,,14,derived from pooled means assuming equal age ratio by sex; bounds 66.1-79.1,Results 3.3 (derived),full,arney2025
```

(The `freylaw2012` isokinetic cells marked here are those missing from `c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv`. The full men's and women's tables could be transcribed into it.)

## Proposed book sections

1. **"Speed costs strength"** (whole-arm-1d, after the weight curl).
   - Principle: a lift's limit depends on angle and speed together. The mean man fails this curl mid-way, at its fastest; the model fails at the start, where its leverage is low. Both stop near 8.7 kg.
   - Prerequisites: force–velocity, moment arms, the weight-curl lab.
2. **"What a twitch measures"** (muscle dynamics chapter).
   - Principle: an evoked twitch depends on which muscles the current reaches, whether the muscle was just active (potentiation), and what it is divided by.
   - Prerequisites: activation dynamics, the twitch test.

## Proposed labs

1. **"Where the curl fails"** (extends the weight-curl lab).
   - Overlay on the run the torque needed and the measured men's capacity in the same state (angle and speed, `freylaw2012`), scaled to the model's size.
   - The reader sees the measured limit binding mid-way and the model's near the start.
   - Compute: a bilinear lookup per step, negligible.
2. **"Twitch, doublet, potentiation"**
   - Sliders: pulse count (1 or 2), stimulated set (biceps, plus brachialis), potentiation factor (1.0–2.2).
   - The plot shows twitch torque and half-relaxation against `arney2025` and `kohn2018`.
   - Compute: the existing 0.4 s RK4 twitch at 0.1 ms steps, 4,000 steps × a few muscles, well under 50 ms in WASM.

## Proposed Lean statements

- **Provable:** for a rigid one-joint arm on a minimum-jerk path, the required torque is I·θ̈ + G(θ) + c·θ̇. With I, c ≥ 0 and G monotone on [0, π/2], the need is bounded by I·max|θ̈| + max G + c·max θ̇. The move's peak acceleration is 10√3/3 × Δθ/T² (5.77 Δθ/T²) at t/T = 1/2 − √3/6. Both are exact statements about the quintic.
- **Provable:** the heaviest liftable mass is monotone in the capacity surface. If capacity C₁ ≥ C₂ pointwise, then m₁ ≥ m₂.
- **Must be tested, not proved:** that `freylaw2012`'s isokinetic surface applies to an accelerating lift, and that strength scales by mass × stature.

## Sources

| Proposed id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `freylaw2012` (registered) | Frey-Law LA, Laake A, Avin KG, Heitsman J, Marler T, Abdel-Malek K (2012). Knee and elbow 3D strength surfaces: peak torque-angle-velocity relationships. J Appl Biomech 28:726–737. | doi:10.1123/jab.28.6.726; PMC7050840 | closed (author manuscript) | full (Table 4 re-read for the isokinetic cells) |
| `arney2025` (registered) | Arney BE, Kuplic A, Adam MD, Sundberg CW, Hunter SK (2025). Mechanisms for the age-related increase in fatigability of the elbow flexor muscles in healthy adults. Physiol Rep 13:e70581. | doi:10.14814/phy2.70581; PMC12495135 | CC BY 4.0 | full (methods 2.2–2.4, Tables 1–3, Results 3.3) |
| `todd2003` | Todd G, Taylor JL, Gandevia SC (2003). Measurement of voluntary activation of fresh and fatigued human muscles using transcranial magnetic stimulation. J Physiol 551:661–671. | doi:10.1113/jphysiol.2003.044099; PMC2343213 | publisher's free PMC copy; licence not checked | methods (stimulation, posture); Table 1 read through a garbled copy, not used |
| `kohn2018` | Kohn S, Smart RR, Jakobi JM (2018). Voluntary activation and twitch potentiation of the elbow flexors across supinated, neutral, and pronated forearm orientations. Physiol Rep 6:e13560. | doi:10.14814/phy2.13560; PMC5789656 | CC BY | full |
| `zoughaib2026` (registered) | Zoughaib WS et al. (2026). Muscle Nerve 73:815–821. | doi:10.1002/mus.70172 | CC BY 4.0 | as registered |
| `murray2000` (registered) | Murray WM, Buchanan TS, Delp SL (2000). J Biomech 33:943–952. | | closed | as registered (Table 2) |
| `nuzzo2023` | Nuzzo JL, Pinto MD, Nosaka K (2023). Muscle strength and activity in men and women performing maximal effort biceps curl exercise on a new machine that automates eccentric overload and drop setting. Eur J Appl Physiol 123:1381–1396. | doi:10.1007/s00421-023-05157-9; PMC10191922 | CC BY 4.0 | full (methods, Table 1) |
| `parpa2025` | Parpa K, Vasiliou A, Michaelides M, Govindasamy K, Chernov A, Intziegianni K (2025). An exploratory study of biceps brachii electromyographic activity during traditional dumbbell versus Bayesian cable curls. Muscles 4:45. | doi:10.3390/muscles4040045; PMC12550948 | CC BY | full (methods, Table 1) |
| `massini2022` | Massini DA, Macedo AG, Almeida TAF, et al. (2022). Single- and multi-joint maximum weight lifting relationship to free-fat mass in different exercises for upper- and lower-limbs in well-trained male young adults. Int J Environ Res Public Health 19:4020. | doi:10.3390/ijerph19074020; PMC8997733 | CC BY | full (Table 2, participants) |
| `sato2022` | Sato S, Yoshida R, Murakoshi F, et al. (2022). Effect of daily 3-s maximum voluntary isometric, concentric, or eccentric contraction on elbow flexor strength. Scand J Med Sci Sports 32:833–843. | doi:10.1111/sms.14138 | closed | abstract (lead: torque at 20°, 55°, 90°) |
| `philippou2004` | Philippou A, Bogdanis GC, Nevill AM, Maridaki M (2004). Changes in the angle-force curve of human elbow flexors following eccentric and isometric exercise. Eur J Appl Physiol 93:237–244. | doi:10.1007/s00421-004-1209-z | closed | abstract (lead) |
| `hasan1985` | Hasan Z, Enoka RM (1985). Isometric torque-angle relationship and movement-related activity of human elbow flexors. Exp Brain Res 59:441–450. | PMID 4029320 | closed | abstract (lead) |
| `hubal2005` | Hubal MJ et al. (2005). Variability in muscle size and strength gain after unilateral resistance training. Med Sci Sports Exerc 37:964–972. | PMID 15947721 | closed | abstract (lead: untrained 1RM baselines) |
| `knapik1983` (registered, not read) | Knapik JJ et al. (1983). Phys Ther 63:938–947. | doi:10.1093/ptj/63.6.938 | | not read (lead) |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Arney et al. 2025, Fig. 3 data | 10.14814/phy2.70581 | young men's own MVIC, to replace the derived 75.3 N·m | the authors (Hunter, Marquette University); the CC BY figure could also be digitised |
| Philippou et al. 2004; Sato et al. 2022; Hasan & Enoka 1985; Tsunoda et al. 1993; Knapik et al. 1983 | see Sources | a second torque–angle curve of men's elbow flexion near extension, to test `freylaw2012`'s flat curve | Library |
| Hubal et al. 2005, Med Sci Sports Exerc 37:964 | PMID 15947721 | baseline elbow-flexor 1RM and MVC of 243 untrained men | Library |
| A measured elbow-flexor moment-arm curve near full extension (0–30°) | none registered | the cause of the near-extension weakness (register finding `elbow-flexion-near-extension`) | a literature round (MRI or tendon-excursion studies at 0–30°) |
