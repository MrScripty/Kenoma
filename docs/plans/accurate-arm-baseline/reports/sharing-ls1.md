# LS1: how the elbow flexors share a held load, tested like for like

Lane LS1, 2026-11-29. Branch `worktree-agent-a561513168d8685fd`, from `feature/accurate-arm-baseline` at `82144145`. One research helper read the literature on sharing criteria (section 4). Every run used the measure profile at the 45 W limit. No wall times are compared.

Sources: R35a (`r35a-flexor-sharing.md`), `passive-m1.md`, `passive-m2.md`, and `naito1998`, re-read in full from its page images.

**Labels.**
- *Measured* means printed by a source, with its registry id.
- *Read off* means read from a figure, about ±2 %Max.
- *Model* means a number from this lane's runs.
- *Derived* means our arithmetic.
- **(judgement)** marks a reading of the evidence.

**Words.**
- **BL, BS, BA, BR:** the long and short heads of biceps, brachialis, brachioradialis.
- **%Max:** a muscle's EMG as a percentage of its EMG in a maximal voluntary contraction.
- **Balanced forearm:** the muscles must hold the forearm's rotation themselves. Nothing else holds it.
- **Held forearm:** a support holds the forearm's rotation, as the curl's controller assumes (`HELD_JOINTS`).
- **Activation floor:** the 0.01 activation the controller never goes below (OpenSim's default minimum).

## Summary

1. **Tests built.** `crates/biomech_arm/tests/flexor_sharing.rs` holds four tests and one printed survey. They run on the line model's controller: `Model::track_coordinates`, which shares the load by least Σa².
   - The tests are R35a's T1 (supine and prone), T2 and T3, built to its stated windows.
   - The measured tables are new: `c_naito1998_fig4_fig5_elbow_flexor_emg.csv` and `c_grinspan2023_table1_elbow_flexor_shear_modulus.csv`, each with a subject record.
   - **All four tests fail. Nothing was tuned, and no model value changed.**

   | Test (study's posture and load) | Model | Measured | Verdict |
   |---|---|---|---|
   | T1 supine, 4.8 N·m (`naito1998`) | BA/BL 1.29, BS/BL 0.20, BR/BL 0.42, BR/BA 0.32 | windows 0.36–1.80, 0.06–1.19, 0–0.89, 0–0.80 | all inside |
   | T1 supine, 7.2 N·m | **BA/BL 1.34**, BS/BL 0.18, BR/BL 0.48, BR/BA 0.36 | **0.30–1.20**, 0.17–0.95, 0.04–0.58, 0.07–0.76 | **FAIL** (BA/BL) |
   | T1 prone, sign test | BA/BL 20–31; **BR/BL 1.00** (BR and both biceps heads at the floor) | BA/BL 14 and 5.4; BR/BL 4.1 and 2.8 | **FAIL** (BR/BL not above 1) |
   | T2: each activation within mean ± SD | supine: every muscle 0.5–1.7 SD low; prone 7.2 N·m: BR −2.33 SD | Fig. 4 | **FAIL** (7 of 16) |
   | T3: elastography profile at 10 and 15 % MVC (`grinspan2023`) | 0.33 and 0.50 for every muscle | biceps 0.05 and 0.15, BA 0.86 and 1.03 | **FAIL** (biceps +3.6 SD) |

2. **The 2.15 and 1.47 were measured in a different task.** They came from tissue round 20's 2 kg curl at 110°, with the forearm held.
   - The committed recording now gives activation ratios 1.61 and 1.13.
   - The line controller gives 1.56 and 1.12 at the same posture.
   - So the bodies carry the line controller's ratios, as R35a said.
   - In `naito1998`'s own task, with its posture, its load and the forearm balanced, the controller gives 1.34 and 0.48.
3. **Diagnosis** (section 3):
   - **The largest single cause of the curl's high BR/BL is holding the forearm.** Supine, that rule alone takes BR/BL from 1.02 to 0.48.
     - In a supinated forearm, BR pronates (+10.6 mm lever) and biceps supinates (−3.8 mm). Balancing the forearm makes them each other's partners.
     - Nothing holds the forearm in either task, so balancing it is anatomy and needs no calibration.
   - **BA/BL stays high because brachialis's capacity is high.** Its elbow capacity is 44 % of the four flexors'. That is built from measured volume, measured fibre length and a measured lever (26.8 mm, against 26 ± 3 mm in `murray2002`). Only its operating length is calibrated.
   - **The short head is nearly powerless in this posture.** With the shoulder flexed 90°, it sits at l 0.556 with active fraction 0.14. Its slack length copies the long head's in vivo measurement, which is *measured* only for the long head.
   - **In pronation the controller silences BR and biceps.** Both supinate a pronated forearm (BR −10.0 mm, BL −10.7 mm). Pronator teres both flexes and pronates, so it is the cheap answer.
     - The activation floor of the supinators (−0.15 N·m about the forearm) adds to the demand.
     - **Every power-law cost tested silences BR here.** Measured, BR runs at 22 %Max.
   - **The cost function** (section 4): no tested cost passes every T1 window on these capacities.
     - The best direct test of criteria against elbow EMG (`vanbolhuis1999`) favours the squared family, which includes Kenoma's Σa². But it lumped BA and BR together.
     - The evidence for any criterion is weak (`borzelli2013`: R² 0.02 for Σa²).
4. **No change was made.**
   - The one change measured evidence supports is to balance the forearm in the curl's controller. That is tissue code (`tissue_elbow::HELD_JOINTS`; the tissue skeleton also holds the rotation), so it is proposed to the lead (section 5).
   - No cost function is supported well enough to replace Σa².
   - Since nothing changed, no strength or curl quote moved.

## 1. What was built

| File | What |
|---|---|
| `crates/biomech_arm/tests/flexor_sharing.rs` | Four tests and one ignored survey (below), and a test-local solver for Σ wᵢ aᵢᵖ used only by the survey |
| `reference/measurements/c_naito1998_fig4_fig5_elbow_flexor_emg.csv` | 24 printed regressions (Fig. 5 caption: 3 angles × 2 forearm positions × 4 muscles); 16 bar means and SDs at 90° (Fig. 4). Supine rows from R35a; prone rows read off by LS1 at 600 dpi |
| `reference/measurements/c_grinspan2023_table1_elbow_flexor_shear_modulus.csv` | Table 1, both trials, 3 muscles × 7 levels, means and SDs |
| `reference/measurements/subjects/muscle-tendon-and-body.toml` | Records `naito1998` (9 subjects: 6 M, 3 F, 22–34 y) and `grinspan2023` (13 M, 27.9 ± 6.9 y, 1.799 m, 84.7 kg) |
| `tools/book/sources.py` | Method class `in vivo electromyography` added to the allowed list |
| `tools/research/ls1/naito1998_fig4.py` | Reads Fig. 4's bars and whiskers from a page image (Pillow only; `python3 -I`) |
| `reference/sources/ls1.toml` | 12 new sources (section 6) |

The paper stays in `local/research-data/ls1/naito1998/` and is not committed.

### 1.1 How a hold is computed (the model's side of like for like)

- **The controller.** The line model's own controller: `Model::track_coordinates` with the curl's `Tracking` (`ElbowSettings::default`).
  - Rigid tendons, as the curl's controller reckons them.
  - Activation floor 0.01.
  - Load shared by least Σa² (`share_load`).
- **Who holds what.** The muscles hold the tracked coordinates; a support holds the rest.
- **The extra elbow moment** enters as the controller's own model-error correction does (`LineMuscles::corrected_target`), through the wanted accelerations: q̈_T = M_TT⁻¹ e_elbow τ.
  - That changes the wanted joint forces by τ at the elbow and by nothing elsewhere.
  - Gravity and the passive elements are counted as the controller counts them.
- **`naito1998`** (Methods and Fig. 1, re-read):
  - Seated, upper arm on a table, shoulder flexed about 90°, elbow at 90°.
  - The load pulls the distal forearm through a wrist belt and a cord perpendicular to the forearm. It gives no rotation torque.
  - Subjects held the forearm prone or supine during a slow rotation, with nothing else holding it.
  - In the model:
    - shoulder flexed 90°, other shoulder coordinates zero, supported (the table);
    - **tracked:** elbow, forearm rotation and wrist (the belt is on the forearm and the hand is free).
  - **(judgement)** Supine is the atlas's reference supination, −78.2° (range end −85°). Prone is +70° (range end +76.9°). The survey prints ±15°.
  - **(judgement)** The model is the unscaled default man (1.72 m, 65 kg). The paper gives no stature or mass. The model's forearm is 25.4 cm, against the subjects' 22.5–25.0 cm. In the model's pose the forearm is 3.8° from vertical.
- **`grinspan2023`:**
  - Shoulder and elbow at 90°, forearm supinated, on a dynamometer.
  - The model is scaled to the subjects (1.799 m, 84.7 kg).
  - **Tracked:** the elbow only. **(judgement)** The dynamometer holds the forearm and hand; the paper does not say how.
  - MVC is the model's own maximal flexion there under `Protocol::Elbow`: 61.1 N·m (*model*).
- **What stands for what.**
  - Activation stands for EMG %Max: R35a's judgement, as `gastaldi2021` makes it.
  - Tendon force stands for what the shear modulus tracks (`bouillard2011`, `barron2022`).

### 1.2 The tests (windows are R35a's, section 3.2, unchanged)

- **T1 supine:** `elbow_flexor_activation_ratios_in_supination_compared_with_naito_1998`.
  - Ratios BA/BL, BS/BL, BR/BL, BR/BA at 4.8 and 7.2 N·m.
  - Window: the ratio of Fig. 4's bar means ± that ratio × √(CV₁² + CV₂²), clipped at 0. It is computed from the CSV.
- **T1 prone:** `elbow_flexor_activation_ratios_in_pronation_compared_with_naito_1998`.
  - BA/BL > 1 and BR/BL > 1 at 4.8 and 7.2 N·m: R35a's sign test.
- **T2:** `elbow_flexor_activations_compared_with_naito_1998`.
  - Each flexor's activation within Fig. 4's mean ± SD, supine and prone, at 4.8 and 7.2 N·m.
- **T3:** `elbow_flexor_force_profiles_compared_with_grinspan_2023`.
  - Each muscle's force rise as a share of its rise to 30 % MVC, compared at 10 and 15 % MVC with the modulus profile ± SD.
  - Profile rule as R35a section 1.3: the mean of the two trials, with the trial-1 SD over the rise.
- **Survey:** `survey_what_sets_the_elbow_flexors_shares` (ignored; run with `--ignored --nocapture`).
- **Prone bars read off by LS1** (`naito1998` Fig. 4, 90°, mean ± SD %Max):

  | Torque | BL | BS | BA | BR |
  |---|---|---|---|---|
  | 4.8 N·m | 2.2 ± 4.3 | 1.8 ± 2.0 | 31.5 ± 12.5 | 9 ± 8 |
  | 7.2 N·m | 7.8 ± 6.0 | 5.1 ± 6.7 | 42.4 ± 15.5 | 22 ± 9 |

  - LS1's reading of the supine bars agrees with R35a's within 1.5 %Max.

## 2. Results (model)

### 2.1 T1 and T2: `naito1998`, forearm balanced

| | BL | BS | BA | BR | BA/BL | BS/BL | BR/BL |
|---|---|---|---|---|---|---|---|
| supine 4.8 N·m, model activation | 0.111 | 0.022 | 0.143 | 0.046 | 1.29 | 0.20 | 0.42 |
| supine 7.2 N·m, model | 0.154 | 0.027 | 0.207 | 0.074 | **1.34** | 0.18 | 0.48 |
| supine 7.2 N·m, measured %Max (Fig. 4) | 48 ± 22 | 27 ± 14 | 36 ± 14 | 15 ± 11 | 0.75 | 0.56 | 0.31 |
| supine 7.2 N·m, measured regressions | 41.3 | 23.8 | 35.0 | 11.3 | 0.85 | 0.58 | 0.27 |
| prone 7.2 N·m, model | 0.010 | 0.010 | 0.306 | 0.010 | 30.6 | 1.00 | **1.00** |
| prone 7.2 N·m, measured (Fig. 4, LS1) | 7.8 | 5.1 | 42.4 | 22 | 5.4 | 0.65 | 2.8 |

- **T2 amplitudes.** Supine, every model activation is below the measured mean: z −0.5 to −1.7.
  - The model holds 7.2 N·m at 15.6 % of its own MVC in this posture (46.1 N·m, *model*). Yet the subjects' EMG was 35–48 %Max for BL and BA.
  - **(judgement)** EMG %Max is not activation one for one at low force: the subjects' EMG is about three times their likely force fraction. So T2's amplitudes are weaker evidence than T1's ratios. A concave EMG–force relation also pulls ratios towards 1, but it cannot turn the model's 1.34 into a measured 0.75–0.85.
  - The test stays as R35a designed it, and it fails.

### 2.2 T3: `grinspan2023` (model profile against measured ± SD)

| % MVC | biceps | brachioradialis | brachialis |
|---|---|---|---|
| 10 | 0.33 vs 0.05 (0.08), **+3.6** | 0.33 vs 0.43 (0.26), −0.35 | 0.33 vs 0.86 (0.34), **−1.5** |
| 15 | 0.50 vs 0.15 (0.16), **+2.2** | 0.50 vs 0.82 (0.29), **−1.1** | 0.50 vs 1.03 (0.34), **−1.6** |

- As R35a derived, with fixed capacities and least Σa² every force rises in proportion to the moment. The profile is x/30 for every muscle.
- The elastography shows brachialis first, brachioradialis next and biceps last. That order is the opposite of the EMG-based reading of biceps against brachialis (R35a section 1.3: kept as separate families, never pooled).

## 3. Diagnosis: what sets the split, and which inputs are measured

### 3.1 The inputs (survey section 1; naito posture, supine, 7.2 N·m)

| Muscle | F0 (N) | l/L0 | active fraction | lever elbow / forearm (mm) | elbow capacity, share | provenance |
|---|---|---|---|---|---|---|
| BL | 359 | 0.735 | 0.755 | +48.1 / −3.8 | 12.9 N·m, 26 % | L0 measured (`holzbaur2005`); volume share measured (`holzbaur2007vol`), F0 derived (`saul2015` tension); slack length measured in vivo (`adkins2021pnas`); path from the atlas |
| BS | 244 | **0.556** | **0.141** | +48.0 / −2.6 | 1.6 N·m, 3 % | as BL; its slack length uses the long head's measured operating length (**judged** to transfer) |
| BA | 874 | 0.923 | 0.944 | +26.8 / 0 | 21.9 N·m, 44 % | L0, pennation measured; F0 derived from measured volume; slack length **calibrated** (`freylaw2012`); tendon strain assumed |
| BR | 191 | 1.083 | 0.971 | +71.6 / +10.6 | 13.1 N·m, 26 % | L0 measured; slack length measured (`murray2005isb`); attachments from the atlas (owner decision I9) |

- **Elbow levers against measurement.** The model's peaks (forearm neutral): BL 46.1 mm at 100°, BA 28.2 at 110°, BR 76.9 at 108°. `murray2002` (10 limbs) gives biceps 47 ± 4 at 88°, BA 26 ± 3 at 88°, BR 77 ± 7 at 108°. **All agree.**
- **Forearm levers against measurement** (`ettema1998`, 3 embalmed limbs, ±30° only; supination negative):

  | Muscle | 30° pronation, model / measured | neutral, model / measured | 30° supination, model / measured |
  |---|---|---|---|
  | BL | −11.1 / −8.0 | −10.4 / −9.1 | −9.2 / −7.7 |
  | BR | −5.0 / −7.3 | +0.5 / −2.2 | +6.0 / +2.1 |
  | PT | +5.7 / +6.9 | +6.5 / +8.5 | +5.9 / +8.6 |

  - The levers are within a few millimetres. BR's sign change sits about 15° further into supination in `ettema1998` than in the model.
  - There is no measurement beyond ±30°. The model's −78° (BR +10.6 mm) and +70° (BR −10.0 mm) are extrapolations of the atlas paths.

### 3.2 Which joints the muscles must hold (survey section 2)

| | Forearm balanced (like for like) | Forearm held (the curl's rule) |
|---|---|---|
| supine 7.2 N·m: BA/BL, BS/BL, BR/BL | 1.34, 0.18, 0.48 | 1.64, 0.20, 1.02 |
| prone 7.2 N·m: BA/BL, BS/BL, BR/BL | 30.6, 1.00, 1.00 | 1.40, 0.56, 0.85 |
| the curl's end posture (110°, atlas shoulder, 2 kg at the grip): BA/BL, BR/BL | 1.29, 0.62 | **1.56, 1.12** |
| the committed tissue recording, last frame (110.1°): activation ratios; pull ratios | – | 1.61, 1.13; pulls 2.77, 1.13 |

- **Supine:** balancing the forearm brings BR/BL inside the window and moves BA/BL towards it. That is the mechanism R35a section 3.3 ranked first (`buchanan1989`; `gielen1986`, abstract).
- **Prone:** balancing over-corrects.
  - BL and BS are silenced, as measured (7.8 and 5.1 %Max).
  - BR is silenced too, against a measured 22 %Max.
  - Pronator teres takes 0.235 activation: it flexes and pronates at once.
- **Elbow angle** (survey section 3, supine, 7.2 N·m). The model's BA/BL goes 1.14 / 1.16 / 1.34 at 30 / 60 / 90°; the regressions give 0.89 / 0.89 / 0.85. BR/BL goes 0.19 / 0.49 / 0.48 against 0.29 / 0.30 / 0.27. The model's BA/BL is too high at every angle.
- **Forearm angle.** Moving supine 15° towards neutral raises BR/BL to 0.68. At neutral, BR/BL is 3.25 (BR is about lever-neutral there). The supine verdicts depend on the judged "supine" angle.

### 3.3 The prone hold: passive state and activation floor (survey section 4b)

- **The relaxed forearm moment.** At +70° the relaxed muscles give −0.150 N·m (supination).
  - Most of it is the activation floor on the supinators, not passive fibre force: BL −0.038 at l 0.94, BS −0.020, BR −0.019, supinator −0.017 N·m.
  - With that moment cancelled, BR rises only to 0.034. BR/BL passes the sign test, but only because BL stays at the floor.
  - So the floor adds to the prone silence, but the main cause is the cost structure: BR's supination must be paid for by a pronator. Pronator quadratus's forearm lever is 0 at +70°, so pronator teres takes it.
- **Supine.** The relaxed moment is +0.066 N·m. Cancelling it changes BR/BL from 0.48 to 0.60.
- **The passive curve** (`persad2021`, M1) plays almost no part here: every flexor is at l ≤ 1.08.

### 3.4 The sharing rule, on the same capacities (survey section 4; forearm balanced, 7.2 N·m)

| Cost | supine BA/BL | BS/BL | BR/BL | prone BR/BL |
|---|---|---|---|---|
| Σa² (the controller) | 1.34 ✗ | 0.18 ✓ | 0.48 ✓ | 1.00 ✗ |
| Σa³ | 1.13 ✓ | 0.38 ✓ | 0.62 ✗ | 1.00 ✗ |
| Σa⁴ | 1.08 ✓ | 0.52 ✓ | 0.68 ✗ | did not converge |
| Σ stress² (F/PCSA) | 0.99 ✓ | **3.37** ✗ | 0.49 ✓ | 1.00 ✗ |
| Σ stress³ (`crowninshield1981`) | 0.88 ✓ | **4.11** ✗ | 0.58 (edge) | 1.00 ✗ |
| Σ force² | 0.19 ✓ | 6.99 ✗ (BS activation 1.26) | 0.96 ✗ | 23 ✓ |

- **No cost passes every window.**
- Higher powers pull every ratio towards 1. That fixes BA/BL and breaks BR/BL.
- The stress costs make the short head almost free to recruit, because its active fraction is 0.14, so its activation balloons.
- In pronation, every cost but Σ force² silences BR.
- **(judgement)** The split cannot be fixed by the choice of exponent or weight while BA's capacity is the largest and BS's the smallest. Measured, BS is at 0.58 of BL and BA at 0.85.
  - The capacity inputs are measured, except BA's operating length (calibrated) and BS's (transferred from BL).
  - So the two places to look are the short head's operating length with the shoulder flexed, and whether people use a rule other than least effort.

### 3.5 Measured, judged and calibrated: summary

| Input | Status | Effect on the split |
|---|---|---|
| The sharing rule (Σa²) | **judged** (the field's default; book: "a reasoned choice, not a measured fact") | sets activation ∝ capacity |
| Which joints the muscles hold | **chosen**: the curl's controller holds the forearm | the largest single effect on BR/BL (1.02 → 0.48 supine) |
| Elbow moment arms | derived from the atlas; agree with `murray2002` | no fault found |
| Forearm moment arms | derived; agree with `ettema1998` within ±30°, extrapolated beyond | drives the prone silence |
| Volumes, fibre lengths, tension | measured (volume shares, L0); tension fitted to 67 strength comparisons | BA 44 % of capacity |
| BA operating length | **calibrated** (`freylaw2012`) | BA at l 0.92 |
| BS operating length | **judged**: the long head's measured value transferred | BS at l 0.556, active fraction 0.14 |
| Activation floor 0.01 | **chosen** (OpenSim default) | −0.15 N·m about the forearm in pronation |
| Passive curve | derived (`persad2021`), judged transfer | negligible here |

## 4. What the measured evidence says about sharing criteria (helper, read depths in `reference/sources/ls1.toml`)

- **`vanbolhuis1999`** (full; n 7):
  - Elbow 60/90/120°; 20 N isometric in 16 directions.
  - Wire EMG of brachialis; surface EMG of BR and biceps.
  - The pseudoinverse and every **p = 2** cost (Σa², Σσ², ΣF²) fit the directional tuning best (r ≈ 0.75). p = 1 and p = 3 were significantly worse.
  - **But BA and BR were one group in the model.** The split among the flexors was not tested.
- **`borzelli2013`** (full; 5 M, 4 F): least Σa² over individual muscles explained R² 0.02 ± 0.20 of 17 muscles' EMG (no brachialis). A synergy-level effort explained 0.65. People co-contract more than Σa² predicts.
- **Already in R35a:**
  - `buchanan1996`: no criterion adequate.
  - `praagman2006` (abstract): energy beats stress against oxygen use.
  - `vanwijk2011`: R² ≤ 0.30 for the flexors.
  - `gastaldi2021`.
- **Leg evidence only.** Σσ³ and minimum fatigue (`crowninshield1981`, `dul1984b`, `prilutsky2002`, `prilutsky2000`) are supported for walking and cycling (r 0.6–0.9). They have no elbow validation.
- **Forearm rotation.** Supination effort lowers biceps thresholds and raises those of BA and BR (`gielen1986`, `buchanan1989`, `jamison1993`; abstracts). That is qualitative support for balancing the forearm. Nothing quantifies it in `naito1998`'s posture.
- **(judgement)** The evidence for any criterion is weak. What there is mildly favours the squared family Kenoma uses. **It does not support changing the cost.**
  - Section 3.4 also shows that no cost reaches the measured split on these capacities.
  - So the cost is reported, not changed.

## 5. Proposals (none made here)

1. **Balance the forearm's rotation in the curl's controller** (for the tissue lane and the lead).
   - In a hand-held curl nothing holds the forearm's rotation, so its muscles must. This is anatomy, not a fit.
   - In the line controller at the curl's end posture, it takes BA/BL from 1.56 to 1.29 and BR/BL from 1.12 to 0.62.
   - It needs `HELD_JOINTS` and `Wrist::controller_held` to free `forearm_pronation`. For like for like, the tissue skeleton should also free it, which the bodies' meshes and bindings must allow.
   - Tissue code, so not changed here. After it, run the curl, the strength suites and these tests.
   - The atlas line curl (`atlas_lift.rs`, every joint but the elbow held) could take the same change. It was left alone so that the curl's quotes stay one owner's.
2. **The short head's operating length.**
   - BS at l 0.556 with the shoulder flexed 90° rests on the long head's in vivo sarcomere length, transferred to the short head **(judgement)**.
   - Data request: an in vivo sarcomere or fascicle length for the short head, or its MRI path with the shoulder flexed.
3. **Brachialis's operating length** is still calibrated. M1's owner question 2 stands.
4. **The activation floor** (0.01) puts −0.15 N·m of supination into the prone hold. It is a chosen numerical floor. Whether the controller should treat the floor's moments as part of what it balances is a question for the owner.
5. **Keep Σa².** Re-evaluate the cost only against these tests and only after items 1–2 (R35a's plan, item 5).
6. **Data requests** (added to `data-requests.md`):
   - `vanbolhuis1997`'s intramuscular share data;
   - `buchanan1989` and `vanzuylen1988jn` (already listed by R35a);
   - BR's forearm lever beyond ±30°;
   - the biceps short head's operating length.

## 6. Sources

New registry file `reference/sources/ls1.toml`: `vanbolhuis1999`, `borzelli2013`, `an1984minmax`, `an1989`, `dul1984b`, `prilutsky2002`, `prilutsky2000`, `gielen1986`, `buchanan1986`, `hamilton2004`, `grinspan2024laus`, `vanbolhuis1997`.

Used and already registered: `naito1998`, `grinspan2023`, `murray2002`, `ettema1998`, `holzbaur2005`, `holzbaur2007vol`, `saul2015`, `adkins2021pnas`, `murray2005isb`, `freylaw2012`, `persad2021`, `bouillard2011`, `barron2022`, `gastaldi2021`, `buchanan1989`, `buchanan1996`, `praagman2006`, `vanwijk2011`, `jamison1993`, `crowninshield1981`.

## 7. Checks

The base (`82144145`) did not move during the lane, so no merge was needed.

- **Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, `-j 4`, `nice -n 10`): **1,491 passed, 32 failed, 126 ignored.**
  - **4 are this lane's new measured tests** (sections 1.2 and 2). Each fails against measurement; none is loosened.
  - **28 are the base's**, the set H2j's ledger lists:
    - wrist strength and deviation ×6;
    - carpus rounds 4 and 6 ×4;
    - CT windows ×2;
    - fibre reach ×2;
    - Frey-Law;
    - `pinter2010` ×2;
    - the held-weight squeeze;
    - the hand's six;
    - the ulnar strains ×2;
    - `arm_catchup` grip;
    - the headless render.
- `cargo clippy --profile measure --workspace --all-targets -- -D warnings`: clean.
- `cargo run -p arm_builder -- --check`: passes. `--volume` was not run; the volume is not touched.
- `python3 tools/book/sources.py check`: 2,483 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- `proofs/check.sh`: not run; no proof was touched.
- **Disk:** 41 GB free at the lowest. The measure profile plus the book's WebAssembly release build.
