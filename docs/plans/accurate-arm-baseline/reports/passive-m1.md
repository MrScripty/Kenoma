# Passive round M1: the relaxed muscles' passive tension, on the measured curve and operating lengths

Written on 2026-11-28 by one delegated implementation task (round M1), on branch `worktree-agent-ab128b9ff88490e26`. The base was `feature/accurate-arm-baseline` at `26fc146d` (R40a merged). It was merged with the base at `e49e4f8d` before the final checks, and with `0666e349` (research tools and documents only) before hand-back.

Sources:
- the lead's brief of 2026-11-28 (decisions 1–6);
- `joint-round19.md` section 3, `r29a-passive-muscle.md`, `r29b-slack-lengths.md` (section 4.3 is the run done here), `book-b2-muscle.md`.

**Labels.**
- **Measured** numbers come from this round's runs.
- **Derived** marks a value computed from sourced values by a stated rule.
- **(judgement)** marks a reading of the evidence.

**Power.** Every run was at the 45 W limit. No wall times are compared; solver cost is not at issue in this round.

## Summary

1. **The passive curve (decision 1).** Every line muscle now takes `persad2021`'s curve: shape 9.86, strain 0.50 at F0 (**derived**; one gracilis, n 11; its transfer to the arm is **judged**).
   - `PassiveForceLength { shape, strain_at_one }` replaces the single strain in `MuscleParameters`. The published curve (4, 0.6) stays the library default and the OpenSim comparisons' curve.
   - The arm takes its curve from `spec.toml [fibre_dynamics.passive]`, through `arm.json`'s `fibres.passive`.
   - The 3-D tissue's fibre law keeps the published curve (section 2).
   - The Lean passive-curve theorems now hold for any positive shape (`proofs/Kenoma/Muscle.lean`).
2. **Operating lengths (decision 2).**
   - Triceps 0.789 at 10°, relabelled **measured** (cadaver): `murray2000`, `kleinbreteler1996`.
   - Biceps 1.307 at 25° with the shoulder abducted 85°, its own `[operating.biceps]`: `adkins2021pnas` + `sanchez2015`, in vivo, n 8.
   - Brachioradialis 1.42: `murray2005isb`'s 11 limbs, first-hand, pooled with `lieber2005br`'s 8.
   - Brachialis stays calibrated.
   - The builder re-derived every tendon slack length (section 3).
3. **Stiffness target (decision 3):** the pooled 1.06 ± 0.34 N·m/rad (`wiegner1986` + `howell1993`, n 32). `wu2018catch` and `vandervelden2022` are printed.
4. **The anterior capsule (decision 4):** 1.12 ± 0.47 mm, pooled from `fukai2022` and `cohen2007` (27 elbows). It was 1.3 mm.
5. **The full balance (decision 5): every measured check passes, so `RelaxedMuscles::Passive` is the default.**

   | Check (the model's posture: shoulder flexed 90°, forearm pronated 45°) | Before (round 19) | **M1** | Measured |
   |---|---|---|---|
   | Rest angle | 72.8° | **57.3° (−1.57 SD)** | 73 ± 10° (`wiegner1986`) |
   | Stiffness about rest (±30°) | 2.66 N·m/rad | **0.515 (−1.60 SD)** | 1.06 ± 0.34 (pooled) |
   | Beyond straight, 5 / 10 / 15° | 2.49 / 3.77 / 6.07 N·m | **0.73 / 1.03 / 2.24 (−1.44 / −1.24 / −1.03 SD)** | `chen1986` |
   | Cadaver rigs (`Slack`) | misfit 44.31 | **44.21; the same verdicts** | as round 19 |

   - **It is fragile**, as R29b found (section 5.3). One standard error on the triceps' cadaver mean, or reading "extended" as 0°, moves a check out.
   - **Printed, not tested.** Over `howell1993`'s own window (the first 50° of extension from rest), the model's slope is **0.395 N·m/rad**, against 1.20 ± 0.17: −4.7 SD.
   - `ElbowOptions::cadaver()` keeps every comparison with stripped specimens, or with the joint's own structures, at `Slack`.
6. **What moved (decision 6).** Full tables are in section 6.
   - **Frey-Law, flexion at 15°:** −1.84 → **−2.03 SD. FAILS.** The calibration it replaced had been fitted to this test. It is recorded, not loosened.
   - **Holzbaur's five men:** flexion ratio 0.87 → 0.93, extension 0.72 → 0.74.
   - **The strength refit:** RMS z 1.78 → 1.68; the factor fitted with every study counted once 1.033 → 1.020.
   - **The twitch:** with 0.068 s it relaxed in 69.6 ms (+0.33 SD). The deactivation time was re-fitted by its own rule: 0.068 → **0.063 s**.
   - **The curl (line model):** the fibres do 2.2 J more work (8.60 → 10.84 J), and the joint carries less (472 → 407 N at the peak).
   - **The 2 kg tissue curl,** run once: still MET (110.0°), but it strays 2.98° (0.96° on the committed recording) and its contact check fails (1.57 mm into a muscle, limit 1 mm). The controller now reckons with the softer line curve, while the bodies keep the published one (section 5.5).
   - **The tenodesis test fails.** `extensor_indicis` finds no equilibrium below 5 F0: the curve's extrapolation beyond its measured range (l ≤ 1.34). See section 7.

## 1. Built

| File | Change |
|---|---|
| `crates/biomech/src/muscle/curves.rs` | `PassiveForceLength { shape, strain_at_one }`: `value`, `energy`, `DE_GROOTE_2016`. The free functions `passive_force_length` and `passive_energy` stay the published shape 4. |
| `crates/biomech/src/muscle/unit.rs`, `model.rs` | `MuscleParameters::passive_force_length` replaces `passive_strain_at_one_norm_force`. The energy account uses its `energy`. |
| `crates/biomech_arm/src/definition.rs`, `lib.rs` | `FibreDynamicsDefinition::passive` (`PassiveCurveDefinition`; defaults to the published curve). Every arm muscle takes it, checked positive. |
| `crates/arm_builder/src/{spec,main}.rs` | `[fibre_dynamics.passive]` (shape, strain, kind, source, note) goes into `arm.json` and the build report. |
| `crates/biomech_arm/src/tissue_arm.rs` | The tissue fibre law keeps the published strain, 0.6, explicitly (section 2). |
| `crates/biomech_arm/src/real_elbow.rs` | `RelaxedMuscles::Passive` is the default. `ElbowOptions::cadaver()` gives `Slack`. |
| `models/arm/spec.toml` | `[fibre_dynamics.passive]`; `[operating.triceps]` 0.789, measured; `[operating.biceps]` new; `[operating.brachioradialis]` 1.42; the elbow flexors' note; the deactivation time 0.063 s; the elbow strength finding. |
| `models/arm/elbow-spec.toml` | `anterior_thickness_mm` 1.12, with the pooling in the note. |
| `models/arm/*.json`, reports | Regenerated by `arm_builder`: `arm.json`, `elbow-seated.json`, `tissue.json` and their reports. |
| `proofs/Kenoma/Muscle.lean`, `claims.toml` | The passive curve's four theorems take the shape `k > 0` as a parameter. |
| `crates/biomech/tests/proved_properties.rs` | Their Rust twins sample shapes 4 and 9.86, and strains including 0.50. |
| Labs | `fibre_force`, `stage_arm` and the whole-arm lab test read each muscle's own curve. The joint labs (`real_elbow`, `joint_balance`, `six_freedoms`) take `cadaver()`. |

## 2. The passive curve (decision 1)

- **The curve.** `f(l) = (exp(k(l−1)/e0) − exp(k(0.2−1)/e0)) / (exp(k) − exp(k(0.2−1)/e0))`, with k = 9.86 and e0 = 0.50.
  - R29a's fit to `persad2021`'s two points gives e0 = 0.499; the lead's 0.50 is used.
  - f(1.0) = 5 × 10⁻⁵, f(1.2) = 0.0027, f(1.34) = 0.043 (corrected 2026-11-29, R43a; was printed as 0.084), f(1.5) = 1, f(1.6) ≈ 7.
  - On the old curve: f(1.0) = 0.018, f(1.5) = 0.62.
- **Not the tissue.** The 3-D bodies' fibre law (`tissue_arm.rs`) used to take the line muscle's strain at peak. It now keeps the published curve's 0.6, with shape 4.
  - **(judgement)** `persad2021` is a whole-muscle element. R29a showed that fibre and fascicle curves are not like for like with one, and the converse holds for a continuum's fibres.
  - Giving the tissue a strain of 0.50 at shape 4 would also have made an unsourced hybrid.
  - This is an item for the tissue lane (section 9).
  - The tissue still changes through its line muscles and its build (section 5.5).
- **Proofs.** `passiveForceLength_strictMono`, `passiveForceLength_reference_points`, `hasDerivAt_passiveForceLength` and `passiveEnergy_antiderivative` now take `(hk : 0 < k)`. The claims name `PassiveForceLength::value` / `energy`.

## 3. Operating lengths and slack lengths (decision 2)

| Muscle | Entry | n at pose | Kind, sources | Tendon slack length, mm (before → M1) |
|---|---|---|---|---|
| triceps, long | `triceps` | 0.789 at 10° (was 0.75) | measured (cadaver): `murray2000` Fig. 2B, 2.13 µm, 5 arms; `kleinbreteler1996` Table C2, 2.135 µm, 1 man; pooled 2.131 / 2.7 | 153.8 → 148.4 |
| triceps, lateral | `triceps` | as above | as above | 95.4 → 91.8 |
| triceps, medial | `triceps` | as above (judged to share) | as above | 23.7 → 20.3 |
| biceps, long | `biceps` (new) | 1.307 at 25°, shoulder abducted 85°, forearm 0 (mid-rotation) | measured in vivo: `adkins2021pnas` 3.59 µm × 7, `sanchez2015` 3.10 × 1 | 215.3 → 203.9 |
| biceps, short | `biceps` | as above | as above | 169.3 → 172.2 |
| brachioradialis | `brachioradialis` | 1.42 at full extension (was 1.40) | measured, intraoperative: `murray2005isb` 3.78 ± 0.27 µm × 11 (first-hand), `lieber2005br` 3.90 × 8; pooled 3.83 / 2.7 = 1.418 | 78.6 → 75.1 |
| brachialis, pronator teres (humeral), ECRL | `elbow_flexors` | 1.23 at 10°, unchanged | calibrated (`freylaw2012`) | unchanged |

- **Brachioradialis.** "1.42, from 11 limbs" was read as R29b's proposal: `murray2005isb`'s 11 limbs replace the second-hand 12 (`murray2006`), pooled with `lieber2005br`'s 8. `murray2005isb` alone would give 3.78 / 2.7 = 1.40.
- **The biceps pose.** The 10° of horizontal flexion in `adkins2021pnas` is not represented: the model's shoulder coordinates do not give it directly (judged small).
- **Moving girdle.** With the girdle moving, the biceps' slack lengths change by +9.5 / +8.0 mm from the fixed girdle (+4.4 / +2.8 before). The biceps' pose is now abducted 85°, where the scapula's rhythm counts.
- **Ranges of fibre length** (build report; least to greatest over the joints' ranges):
  - triceps long 0.67–1.66 → 0.71–1.70;
  - lateral 0.71–1.30 → 0.74–1.34;
  - medial 0.71–1.25 → 0.75–1.29;
  - biceps long 0.04–1.48 → 0.14–1.58;
  - brachioradialis 0.61–1.42 → 0.63–1.44.

## 4. The stiffness target and the capsule (decisions 3, 4)

- **Stiffness.** `real_elbow_round19`'s target is `POOLED_STIFFNESS` = 1.06 ± 0.34 N·m/rad. The ±2 SD window narrows from 0.16–1.76 to 0.37–1.75; it is not loosened.
  - The slope is still the least-squares fit within ±30° of rest. The moments now step by 0.025 N·m, not 0.125, to give enough points on a soft elbow.
  - The test prints:
    - the slope over `howell1993`'s own window;
    - `wu2018catch` (0.97 ± 0.46);
    - `vandervelden2022` (median 0.63).
- **Capsule.** `anterior_thickness_mm` is 1.12. The anterior lines' stiffness falls by 0.86.
  - The joint's own resistance beyond straight (`real_elbow_round18`, `Slack`) is now 0.00 / 0.12 / 0.76 N·m at 5 / 10 / 15°, against 0.07 / 0.13 / 0.77 in round 19. The test still passes.

## 5. The full balance (decision 5, R29b section 4.3)

### 5.1 Against living elbows (`real_elbow_round19`, measured; the full balance, every loose coordinate free, no gravity)

| | Model | Measured | z | Verdict |
|---|---|---|---|---|
| Rest | 57.3° | 73 ± 10° (`wiegner1986`, 19) | −1.57 | pass |
| Stiffness about rest, ±30° | 0.515 N·m/rad | 1.06 ± 0.34 (pooled, 32) | −1.60 | pass |
| at 5° beyond straight | 0.73 N·m | 3.66 ± 2.03 (`chen1986`, 10 men) | −1.44 | pass |
| at 10° | 1.03 | 7.08 ± 4.86 | −1.24 | pass |
| at 15° | 2.24 | 12.16 ± 9.65 | −1.03 | pass |
| *printed:* slope over the first 50° of extension from rest | 0.395 | 1.20 ± 0.17 (`howell1993`, 13) | −4.7 | not a test |
| *printed:* `wu2018catch`, `vandervelden2022` | – | 0.97 ± 0.46; median 0.63 | – | references |

- **Against R29b's estimate** (hinge × 0.894, case E): rest 55.1°, stiffness 0.44, and 0.56 / 0.73 / 1.51 N·m beyond straight. The full balance is slightly stiffer and rests 2° further flexed. It is also more resistant beyond straight, now with the thinner capsule.
- **Every check is low.** The rest is 16° more extended than living elbows, and the stiffness is half theirs. Beyond straight the model carries a fifth to a third of `chen1986`'s moments. Each is inside 2 SD only because the measured spreads are wide.

### 5.2 Survey (`passive_muscles_survey`, ignored; measured)

| Posture | Rest | Stiffness |
|---|---|---|
| upper arm forward (the test's) | 57.3° | 0.52 N·m/rad |
| the same, stretchy tendons | 57.5° | 0.49 |
| upper arm to the side | 61.7° | 0.69 |
| arm hanging | 97.5° | 0.20 |
| weightless posture (shoulder flexed 36°, abducted 49°) | 72.9° (`kim2019nbp` 58°, `mount2003nbp` about 69°) | 0.36 |

- **Who carries the passive moment** (upper arm forward, the hinge's loose coordinates at zero). Brachioradialis dominates:
  - at 0°: 25.4 N, +0.35 of +0.47 N·m; brachialis 5.3 N; biceps long 2.4 N;
  - at 30°: 9.3 N, +0.25 of +0.26 N·m;
  - the triceps carries under 1 N in mid-range.
  - Under the old curve brachialis carried 79 N at 0°.
- **Beyond straight the joint gives way.** In `chen1986`'s posture, the moment–angle curve reaches 22.4° at 6 N·m. It then jumps to 64° beyond straight at 8 N·m, and to 83° at 20 N·m.
  - That is past where `chen1986` measured (15°), so no test reads it.
  - With the arm hanging or the upper arm to the side, it reaches 26° at 12 N·m without the jump.
  - **(judgement)** The joint's extension stop yields under a few newton-metres once the muscles no longer stiffen near full extension. That is a joint-side item (section 9).

### 5.3 The fragility R29b found (`passive_balance_fragility_survey`, ignored; measured)

Each row re-derives only the triceps' three tendon slack lengths, by the builder's rule. The standard error is 0.33 µm / √6 / 2.7 = 0.050 (judged; the SD was read off `murray2000` Fig. 2B).

| Triceps operating length | Rest (z) | Stiffness (z) | Beyond straight 5 / 10 / 15° (z) | Verdict |
|---|---|---|---|---|
| **as built: 0.789 at 10°** | 57.3° (−1.57) | 0.515 (−1.60) | 0.73 / 1.03 / 2.24 (−1.44 / −1.24 / −1.03) | pass |
| "extended" = 0° | 53.1° (**−1.99**) | 0.662 (−1.17) | as built | pass, by 0.01 SD |
| "extended" = 20° | 61.3° (−1.17) | 0.409 (**−1.91**) | as built | pass, by 0.09 SD |
| n − 1 SE (0.739) | 64.5° (−0.85) | 0.342 (**−2.11**) | as built | **FAIL** (stiffness) |
| n + 1 SE (0.839) | 49.6° (**−2.34**) | 0.821 (−0.70) | as built | **FAIL** (rest) |

- As R29b predicted, the rest angle and the stiffness pull against each other, and one standard error on the cadaver mean fails one of them either way.
- The moments beyond straight do not depend on the triceps.
- **(judgement)** The pass is real on the measured inputs, but not robust. The deciding measurement is still a living triceps' sarcomere length (R29b section 6, data request).

### 5.4 The cadaver rigs (`Slack`, like for like; `tools/research/jr17/rigs.py contact`)

Run on the pre-merge tree; output in `tools/research/m1/out_rigs_slack.txt`.

| Reading | Round 19 (`Slack`, capsule 1.3 mm) | **M1 (`Slack`, capsule 1.12 mm)** |
|---|---|---|
| Misfit | 44.31 | **44.21** |
| T4h | 69.3 % | 69.3 % (pass) |
| T6h | 10 of 12 | 10 of 12 |
| T4k | 63.2 % | 63.2 % |
| Markolf varus / neutral / free | 15.7 / 73.1 / 75.3 | 15.7 / 73.1 / 75.3 |
| Roth secants intact / released | 1.37 / 0.68 | 1.37 / 0.68 (released FAILS, as before) |
| Solitro neutral zone | 1.67° | 1.67° |
| Biewener | 1.49 / 0.70 / 1.60 | 1.49 / 0.70 / 1.60 |
| T5m | 0.99 / 0.64 | 0.99 / 0.65 |

- The rigs' specimens were stripped of muscle, so `Slack` stays like for like. The thinner anterior capsule changes no verdict.
- The released Roth secant fails, as it did on the base.

### 5.5 The curl

Run once on the merged tree (`tissue_lift`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, measure profile, `--features biomech/parallel`, 8 threads, `nice -n 10`, 45 W, under another lane's tissue run). It wrote to `/tmp`; the committed recording is untouched, and tissue round 20 re-records it.

A baseline run on the same base was not possible in the time: see section 8. The comparison is with the committed recording's run, soft-tissue ST1 section 5.1, C: filler on, merged, 45 W. Since C, the base has also taken R26b, carpus round 4 and the H2g/H2h hand rounds, so **the differences are not this round's alone**.

| | C (ST1, committed recording) | **M1, run once** |
|---|---|---|
| Claim | MET, peak 110.2°, 0.07° off | **MET**, peak 110.0°, 0.01° off (−0.011 rad/s) |
| Stray: lead-in; from the move's start | 1.27°; 0.96° | 0.51°; **2.98°** (the tissue elbow lags: 102.6° against 104.8° at 1.00 s, 106.3° against 109.2° at 1.10 s) |
| End: wanted; model-error estimate; tissue; line muscles in the tissue's state | 6.75; −15.04; 5.75; 20.61 N·m | 7.19; **−28.63**; 5.60; **34.45** N·m |
| Brachialis activation at the end, tissue / line | 0.55 / – | **0.800** / 0.168 |
| Into bone; paired muscles; deepest overlap | 0.40; 0.40; 0.35 mm | 0.40; **1.57 mm**; 0.56 mm (pronator teres in brachialis at 1.10 s) |
| Work: tissue, line muscles beside the bodies; skeleton gained | – | 10.179, 0.897; 10.406 J (unaccounted +0.0000 J) |
| Counts: searches; iterations; assemblies; line-search trials | 759; 13,719; 14,478; 40,771 | 1,342; 19,793; 21,135; 46,459 (×1.77; ×1.44; ×1.46; ×1.14) |
| Iterations a solve (345 solves) | 27.3 | 33.4 |
| Peak memory | – | 599 MB |
| Test verdict | passed | **FAILED**: a contact point went 1.57 mm into a muscle (limit 1 mm) |

**Reading (judgement).**
- The claim (a 2 kg curl to 110°) is met, but the run strays three times as far and its contact check fails.
- The controller's estimate of the model's error doubles, to −28.6 N·m. It reckons with the line model, now on `persad2021`'s softer curve, while the tissue bodies' fibres keep the published, stiffer curve (section 2). Their relaxed antagonists resist more than the controller expects, and brachialis ends at 0.80 activation.
- The base's other changes since C were not separated from this one.
- **For the tissue lane:**
  - the controller and the bodies now use different passive curves;
  - `tissue.json`'s biceps origin moved with the line fibre length (140.4 → 154.2 mm);
  - the 1.57 mm penetration.

  The question of which curve the tissue should take is section 9, item 3.

## 6. The strength suites and what else moved (decision 6; measured, base → M1, z in SD)

### 6.1 `atlas_arm`: Frey-Law (the model scaled to 1.801 m, 81.5 kg)

| | 15° | 40° | 65° | 90° | 110° |
|---|---|---|---|---|---|
| flexion, N·m | 31.6 → 29.0 | 47.2 → 45.7 | 65.1 → 64.8 | 64.0 → 68.8 | 50.7 → 55.7 |
| flexion, z | −1.84 → **−2.03** | −1.06 → −1.16 | +0.17 → +0.14 | +0.30 → +0.67 | −0.41 → −0.05 |
| extension, N·m | 32.7 → 38.7 | 36.9 → 41.9 | 40.2 → 44.4 | 44.6 → 45.5 | 46.5 → 43.7 |
| extension, z | −0.67 → −0.13 | −0.93 → −0.59 | −0.92 → −0.62 | −0.52 → −0.45 | +0.10 → −0.16 |

- **`elbow_strength_compared_with_frey_law_2012` FAILS** (flexion at 15°, −2.03 SD). It is a like-for-like measurement test, so it is not loosened.
  - The cause is the biceps' measured operating length. It replaced the calibration (`elbow_flexors`, 1.23 at 10°) that had been fitted to this criterion. R29b section 3.2 anticipated this.
  - The finding is recorded in `spec.toml`'s elbow strength statement and in the `elbow_flexors` note.
  - Brachialis's calibrated entry was **not** re-fitted (the lead: it stays calibrated). Owner question, section 9.

### 6.2 Holzbaur's five men

| | Flexion | Extension |
|---|---|---|
| M1 | 60.4 → 64.1 N·m (−2.19 → −1.74) | 37.0 → 38.1 (−4.08 → −3.91) |
| M2 | 70.3 → 74.7 (+0.25 → +0.79) | 43.4 → 44.6 (−2.29 → −2.09) |
| M3 | 77.9 → 82.8 (−1.59 → −0.99) | 48.1 → 49.5 (−0.68 → −0.45) |
| M4 | 61.2 → 65.1 (−2.58 → −2.09) | 38.0 → 39.2 (−5.01 → −4.83) |
| M5 | 74.3 → 79.4 (−0.47 → +0.16) | 47.5 → 49.1 (−2.24 → −1.99) |
| mean ratio of model to measured | 0.87 → 0.93 | 0.72 → 0.74 |

### 6.3 The strength refit (`strength_refit`, 67 comparisons of 9 studies) and the twitch

- **The refit.**
  - The factor on the present specific tension, every study once: 1.0325 (SE 0.108) → 1.0198 (0.101).
  - Every point once: 1.107 → 1.086. Holzbaur alone: 1.195 → 1.169.
  - RMS z: present 1.78 → 1.68, fitted 1.73 → 1.65.
  - The test passes. The specific tension is unchanged (58.7 N/cm²).
- **Changes of 0.1 SD or more** (all others under 0.1):

  | Comparison | Base → M1 (z) |
  |---|---|
  | shoulder abduction M1–M5 | −3.33 → −3.16, −0.92 → −0.71, −2.69 → −2.46, −3.64 → −3.45, −3.03 → −2.75 |
  | shoulder adduction | M2 +0.67 → +0.50, M3 −0.20 → −0.39, M4 −0.22 → −0.37, M5 +1.06 → +0.84 |
  | wrist extension M1, M2 | −2.49 → −2.40, −1.90 → −1.79 |
  | `delp1996` wrist extensors' peak | −0.34 → −0.17; the peak moves from −5° to −25° |
  | `delp1996` radial deviators | −0.81 → −0.69 |
  | `yoshii2015` extension | neutral +0.28 → +0.47, pronation −1.39 → −1.17, supination −0.56 → −0.32 |
  | `ikeda2025` extension | −2.23 → −1.96 |
  | `ladelfa2015` | extension in pronation −1.90 → −1.78; radial deviation in supination +0.44 → +0.58 |
  | `plewa2016` extension | +1.52 → +1.66 |
  | `decostre2015` extension | −2.08 → −1.97 |

  Grip (`mcfarland2023`) is 411.7 → 405.8 N (+0.07 → +0.03).
- **`muscle_dynamics`.**
  - Holzbaur's men alone: the factor 1.1345 (SE 0.0507) → 1.1222 (0.0461), and the RMS residual 15.3 → 14.1 N·m.
  - The evoked twitch with 0.068 s relaxed to half in **69.6 ms**, against 66.1 ± 10.6 (+0.33 SD), outside the fit's ±2 ms.
  - The deactivation time was re-fitted by the calibration's own procedure (`fit_the_deactivation_time…`), as carpus round 3 did: **0.0631 → 0.063 s**. The twitch now relaxes in 66.0 ms. The published 0.060 s gives 64.1 ms, so that model window was re-pinned, with a comment.
- **`atlas_forearm`.** The same 4 failures as the base (wrist strength ×3, fibre reach). Wrist extension rises 0.1–0.4 N·m; flexion is unchanged.

### 6.4 The shoulder (`atlas_shoulder`) and the line curls

- **The held kilogram, rigid tendons** (quotes of the model, re-pinned with comments): largest stray 0.39 → 0.41°; error at the end 0.06 → 0.10°; fibre work 8.85 → 11.40 J; gained 7.99 → 10.53 J.
- **With stretching tendons:** 0.29 → 0.44°; 0.02 → 0.06°; 9.31 → 11.87 J; gained 8.44 → 11.01 J; tendons 0.23 → 0.40 J.
  - The arm gains the same height energy, 11.07 J. But the relaxed fibres now give back only 0.46 J of passive energy; before, about 3 J (derived: gained less height).
- **Medial head of triceps.** Its fibres now run 0.751–1.050 of optimal (0.711–1.004), so that window was re-pinned 1.01 → 1.06, with a comment.
- **The slack-reckoned wrist** (a model window) now ends 3.8° off and strays 14.6°. It ended 11.6° off before. Re-pinned.
- **`shoulder_fibre_lengths_over_the_ranges_of_motion`** fails as on the base.
- **The line model's 2 kg curl** (`atlas_lift`, `real_elbow`):
  - the hinged arm's fibre work 8.595 → 10.835 J, energy gained 7.890 → 10.129 J;
  - the real elbow's peak joint force 472 → 407 N (24.1 → 20.7 times the weight), holding 262 → 170 N;
  - the deepest cartilage overlap 17.4 → 22.8 %;
  - 2097 → 2215 steps.
  - The quotes were re-pinned, with comments. They had been stale since R26b, and the test now passes.
  - The start balance was found the same way (the curl gives its muscles' whole tensions). It now carries far less antagonist passive tension, which is why the joint force falls.

### 6.5 The workspace (measure profile, `--no-fail-fast`)

On the merged tree (merge `302d4795` with the base at `e49e4f8d`; the later merge `32bb0341` with `0666e349` brought only research tools and documents): **1,459 passed, 37 failed, 123 ignored.**

**This round adds 7 failures.** Each is a measured comparison that is not loosened, the model breaking where the curve is extrapolated, or a chapter quote left for the book pass:

| Test | Cause |
|---|---|
| `atlas_arm::elbow_strength_compared_with_frey_law_2012` | Flexion at 15° is −2.03 SD: the biceps' measured operating length (section 6.1). A recorded disagreement. |
| `grasp::the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest` | `extensor_indicis` has no equilibrium below 5 F0: the curve extrapolated beyond l = 1.34 (section 7). |
| `arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist` | The chapter quotes 412 N; the model gives 406 N (book pass). |
| `arm_part::joint_levers_compares_elbow_peaks_with_murray_2002`, `joint_levers_lays_its_chart_out_for_a_phone` | The chapter's "45.6 mm, 14.76 N·m": the biceps' force at its new slack length (book pass). |
| `arm_part::the_tendons_and_forces_the_anatomy_chapter_singles_out` | The triceps medial head's slack length is 23.7 → 20.3 mm (book pass). |
| `interfaces_remesh::the_laboratory_reproduces_the_chapter` | Triangles 2320 → 2346: `tissue.json`'s biceps origin follows the line fibre length (book pass). |

**This round fixes 5 of the base's failures:**
- `real_elbow::the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up` (its quotes re-pinned);
- `real_elbow_round19::the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest` (it now passes the pooled target);
- `grasp::the_arm_curls_two_kilograms_held_by_friction`;
- `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`.

Both of the last two pass on the pre-merge run too. Their mechanism was not traced.

**The other 30 are the base's:**
- **Environment, not the model** (7): `biomech` `geometry` ×7. They read `education/data/elbow-v1/sources/bodyparts3d/*.obj`, which the base removed from git (`e49e4f8d`, the publish preparation), and this worktree has no local copy.
- `atlas_forearm` ×4 (wrist strength ×3, fibre reach);
- `atlas_shoulder::shoulder_fibre_lengths_over_the_ranges_of_motion`;
- `carpus_round4` ECU;
- `grasp`'s held-weight squeeze;
- `hand_h2` T-F2 and `hand_h2_grip` ×5 (H2h's);
- `joint_round20` ×2 (fails on the committed model, by design);
- `nerves` ulnar strain;
- `biomech_labs`: `arm_catchup` beside the bodies, `arm_part` fit to person ×3 and joint levers' worked example, `arm` weight curl, `joints` real-elbow chapter.

Each of the 30 failed in the same function before the merge, or is listed in H2h's and I1's reports.

On the pre-merge tree (base `26fc146d` + M1): 1,453 passed, 35 failed, 123 ignored, against the base's 1,464 / 24 / 122 run here first. The base's biomech_arm doc-test failure in that first run was this round's editing during the run, not the base's.

## 7. The curve beyond its measured range

- `persad2021` measured up to l = 1.34. Above that the exponential is an extrapolation, and it is steep: f(1.5) = 1, f(1.58) ≈ 5, f(1.6) ≈ 7.
- Over the joints' ranges (build report, other joints at zero), 31 of 48 tabulated muscles exceed 1.34 somewhere, 11 exceed 1.5, and 4 exceed 1.6:
  - ECRB 1.61;
  - FCR 1.62;
  - palmaris longus 1.63;
  - triceps long head 1.70, with the shoulder abducted 150° and the elbow flexed 145°.
- **Consequence: `grasp::the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest` fails.** At 60° of wrist flexion, with the fingers at the bisection's bound, `extensor_indicis` has no equilibrium below 5 F0, the stretchy tendon's search limit.
- **Not fixed.** Raising the search limit would only admit a passive pull of over 5 F0, which no measurement supports. Capping the curve would be a choice not made from data. Owner question, section 9.

## 8. Checks

- **Workspace:** section 6.5.
- `cargo clippy --profile measure --workspace --all-targets -- -D warnings`: clean.
- rustfmt on every changed Rust file. One file it touched that this round did not change (`arm_builder/src/elbow/seating.rs`) was restored.
- `cargo run -p arm_builder -- --check` on the merged tree: passes. `--volume --check` was not run: the volume is not touched.
- `python3 tools/book/sources.py check`: 2,433 sources ok, after the register was brought to the new values (the passive curve, the biceps' entry, the triceps as measured, brachioradialis, the deactivation time).
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- `proofs/check.sh`: OK, 134 theorems. The Lean `MuscleParameters` gains `passiveShape`.
- **Runs**, one long run at a time, `nice -n 10`, cargo `-j 4`, 45 W:
  - the base workspace;
  - the base strength suites (saved binaries);
  - M1's workspace before and after the merge;
  - the round-19 surveys;
  - the rigs (`tools/research/m1/out_rigs_slack.txt`);
  - the deactivation fit;
  - the 2 kg tissue curl (section 5.5).
  - A baseline tissue curl was started on the pre-merge base's binary without the tissue's threads, and stopped after an hour at its start: single-threaded it would have taken several hours. So the curl is compared with the committed recording (section 5.5).
- **Disk:** 49–78 GB free; the measure profile only.

## 9. For the owner and the lead

1. **The passive curve beyond l = 1.34.** It makes passive forces of several F0 at the ends of the wrist's and shoulder's ranges, and it breaks the tenodesis test (section 7).
   - Is a whole-muscle passive measurement at longer lengths to be sought (data request below)?
   - Until then, should poses beyond the measured range be flagged rather than simulated?
2. **The Frey-Law 15° failure** (−2.03 SD). The `elbow_flexors` calibration (brachialis, pronator teres humeral, ECRL) was fitted with the biceps inside it.
   - Should it be re-fitted now that the biceps is measured (`sweep_the_elbow_flexors_operating_length_against_frey_law_2012`), as a calibration by its own criterion?
   - Or should it be kept, with the failure recorded, until brachialis is measured?
3. **The 3-D tissue's fibre law** keeps the published curve. Should the tissue lane take `persad2021` for the bodies, or wait for a fibre-scale human curve?
4. **The `howell1993` window** (0.40 against 1.20 ± 0.17) and the low rest angle. The model's relaxed elbow is about half as stiff as living ones, and it rests 16° more extended.
   - **(judgement)** R29a's remainder (skin, fascia, the capsule's mid-range) and R29b's fascicle shares (0.65–0.75) both point at structure the line model lacks, not at a parameter to tune.
5. **The elbow's extension stop gives way** between 6 and 8 N·m, at about 22° beyond straight, with the upper arm forward (section 5.2). This is for the joint lane.

**Data requests** (added to `data-requests.md`, not sent): human whole-muscle passive force against sarcomere length beyond 3.6 µm (l > 1.34), with PCSA; and R29b's living-triceps request, which still decides the fragility.

## Sources

No new registry ids. Used: `persad2021`, `murray2000`, `kleinbreteler1996` (through `veeger2024-4tu`), `adkins2021pnas`, `sanchez2015`, `murray2005isb`, `lieber2005br`, `wiegner1986`, `howell1993`, `wu2018catch`, `vandervelden2022`, `chen1986`, `fukai2022`, `cohen2007`, `freylaw2012`, `holzbaur2007mom`, `arney2025`, `degroote2016`, `bindermarkey2021`, `debruin2014`, `kim2019nbp`, `mount2003nbp`.
