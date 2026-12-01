# R53a: the relaxed forearm muscles' stiffness across their fibres

Research lane R53a, written on 2026-12-01 from `feature/accurate-arm-baseline` at `ca046b4b` (ST5 merged).

- **Low-resource lane.** No cargo, build, test or tissue run. No model constant, test or chapter was changed.
- **Arithmetic.** `tools/research/r53a/r53a_mapping.py` (standard library, `python3 -I`, under 1 s). Its output is `tools/research/r53a/out_r53a_mapping.txt`.
- **Searching.** `tools/research/r53a/epmc.py` (Europe PMC and NCBI E-utilities) and web searches. Downloads went into `local/r53a-downloads/`, which is git-ignored. Nothing downloaded is committed.
- **No helper.**

**Why this was asked.** ST5 ran T-F3 untuned, with the solver's own muscle law in the probe block. The posterior forearm (LA_P) came out too compliant:
- flat block: 398 mm/MPa (348–398 over four meshes);
- the limb's section: 404;
- measured: 263 ± 102 (MULTIS).

That is +1.33 SD. The extensors under that probe carry brachialis's ratio r = 0.2696, which was measured on one volunteer (`gennisson2010`) and is derived for every other muscle. The question is whether any measurement of the forearm muscles' cross-fibre stiffness supports a stiffer value.

**Labels.**
- *Measured*: read from a source.
- *Derived*: arithmetic on measured values.
- *Judged*: a reading no source states.
- *Lead*: a value from an abstract or second-hand, not a target.
- *Abstract-only input*: a model input whose source was read only in abstract. The registry's rule allows one, but marks it in the parameter register and keeps it on the gap list (`reference/sources/README.md`).

**Jargon.**
- **μ_L** is the along-fibre shear modulus; **μ_T** is the cross-fibre (transverse-plane) shear modulus; **r = μ_T / μ_L**.
- The solver's muscle law gives a probe pressed across the fibres the modulus **μ_T = r·μ_L** exactly (R49a, section 2).
- **SWE** is shear-wave elastography.
  - With the transducer across the fibres (a "transverse scan"), the wave runs across the fibres and is polarised across them. It measures μ_T (`ngo2022`, equation 11).
  - Along the fibres, it measures μ_L.
- Most scanners report a "Young's modulus" E = 3ρc² with ρ = 1,000 kg/m³, so μ = E/3. The model's density is 1,060 kg/m³, so multiply by 1.06 (as ST5's T-M-transverse does).
- **MRE** is magnetic resonance elastography.
  - An *isotropic inversion* fits one shear modulus to waves running in all directions.
  - So it returns a mixture of μ_T and μ_L, not μ_T.
- **Myotonometry** (MyotonPRO) taps the skin and reads the damped oscillation. It gives a stiffness of skin, fat and muscle together, in N/m, not a modulus.

## Summary

1. **No measurement of the forearm extensors' cross-fibre stiffness exists that we could find.** This covers SWE across the fibres, indentation and MRE, for ECRL, ECRB, ED, EDM, ECU, anconeus and supinator.
   - The only cross-fibre measurement of any relaxed forearm muscle is `yin2018swe`. It is a flexor, the flexor carpi radialis (FCR), read in abstract only:
     - 20 adults (10 M, 10 F; 25 ± 5 y);
     - transverse scan: E 9.2 ± 1.6 kPa (2-D) and 9.1 ± 2.1 (3-D);
     - longitudinal scan: E 32.7 ± 5.2 kPa (2-D) and 34.9 ± 5.7 (3-D).
   - As μ_T that is **3.07 kPa** (ρ 1,000), or **3.25 kPa** at the model's density. That is **2.3 times the model's 1.43 kPa** (r μ_L at 300 Hz) for every forearm muscle (derived).
   - With 10 men and 10 women, the pooled mean is already the mean of the two sexes' means. The sexes are weighted equally, but their values are not given apart.
2. **Extensors against flexors.** Two studies compare them in the same subjects. Both put the extensors at or above the flexors.
   - `smith2023mre`: forearm MRE, 13 adults (11 M, 2 F). "Extensors exhibited higher SWSS than flexors." The inversion is isotropic and only the sign is usable.
   - `romano2021`: along-fibre SWE, 27 adults (15 M, 12 F). ECR 2.51 against FDP 2.30 m/s, a factor of 1.19 in modulus. The two muscles were measured in different postures.
   - `uffmann2004` (MRE, abstract) runs the other way, but against the biceps, not the extensors: FDP 8.7 against biceps 17.9 kPa.
3. **Answer to question 1: yes, the measurements support stiffer relaxed forearm muscles than r = 0.2696 gives.** The support is indirect: one flexor, read in abstract, carried to the extensors by judgement.
   - **Proposed** (derived, from an analogue; abstract-only input): the forearm extensors' **r = 0.61** (band 0.51–0.86). μ_T is then 3.25 kPa at SWE's band (2.69–4.54), and **0.81 kPa at a 1 s ramp** by R49a's ×0.249 (0.44–1.43 by its bracket).
   - The forearm flexors take the same 0.61 (band 0.51–0.72) from the FCR's own value.
   - μ_L stays 5.23 kPa.
   - Interpolated on ST5's two runs, LA_P moves from 398 to about **316 mm/MPa (+0.52 SD)**; the band gives 258–342. That lies inside 263 ± 102, which r = 0.41 or more passes (derived; the mesh scatter of ST5 2.3 applies).
4. **The other reading does not suffice.** Keep r = 0.2696 and raise μ_L to the extensors' along-fibre SWE (`romano2021` 6.68 kPa, `seo2018` 6.91 kPa): μ_T becomes 1.8–1.9 kPa and LA_P about 380, still failing.
   - The FCR's own along-fibre value is 2.1–2.2 times the model's μ_L, and its within-study E_T/E_L is 0.26–0.28, brachialis's ratio.
   - So the FCR's anisotropy matches the model's ratio, but its absolute stiffness is about twice the model's in both directions.
   - The probe sees only μ_T. Changing the ratio r moves exactly what the probe engages, and leaves the along-fibre modulus (which the curl's other tests read) alone. That is why r is the constant proposed (judged).
5. **Answer to question 2.** Usable direct data on the extensors do not exist. What would settle it is listed in `data-requests.md` 1.R53a, not sent:
   - transverse SWE of the extensors and flexors in MULTIS's posture, both sexes apart;
   - the `yin2018swe` full text;
   - the forearm MRE group's rest values, or an anisotropic inversion.
   - **A per-site fitted ratio is not needed** if the lead stages the derived 0.61. That value is independent of MULTIS, so LA_P stays a test.
   - A ratio fitted to MULTIS would make LA_P a calibration, not a check. It would have to be reported that way. The lead decides.

## 1. What was searched

- **Europe PMC full-text and abstract queries:**
  - SWE, elastography or shear modulus;
  - each extensor and flexor by name, "wrist extensor(s)" and "forearm";
  - "transverse", "perpendicular", "short axis", "anisotropy" and "probe orientation";
  - MR elastography of the forearm;
  - forearm indentation.
- **Web searches** for rotational and 3-D SWE, continuous-wave and crawling-wave elastography, and forearm indentation with a finite-element fit.
- **Read in full:**
  - `smith2023mre` (PMC author manuscript);
  - `romano2021` (re-read for its postures);
  - `tantipoon2023` and `paramalingam2021`.
- **Abstracts:** everything else in the tables below.

## 2. Sources, one by one

### 2.1 Extensors

| Source | n, sex, age | Posture | Method, frequency or rate | Relaxed how | Values | Like for like with r·μ_L? |
|---|---|---|---|---|---|---|
| — | — | — | **No cross-fibre SWE, indentation or anisotropic MRE of ECRL, ECRB, ED, EDM, ECU, anconeus or supinator was found** | — | — | — |
| `smith2023mre` (full) | 13 (11 M, 2 F), 22–35 y | prone, head first, the right arm overhead; forearm on the driver under the ulna; wrist at −15, 0, +15° of flexion, radial-ulnar neutral | MRE at 80 Hz, nonlinear inversion, **isotropic** viscoelastic model; reports SWSS = μ/ρ (ρ 1,000) for APL, EPL, ED, EDM, ECRL, ECRB and ECU, beside 6 flexors | rest = no torque cued, force sensor zeroed; **no EMG** | "Extensors exhibited higher SWSS than flexors" (mixed model over all states; muscle type F 16.51, p 0.0019). **No absolute rest values are printed** (figures normalised) | **No.** An isotropic inversion averages μ_T and μ_L by the waves' directions. **Sign only**; the sexes are not equal (11 M, 2 F) |
| `romano2021` (full; registered) | 27 (15 M, 12 F), 26.5 ± 3.1 y (Protocol 2) | ECR: supine, elbow 90° on a pillow; biceps the same; FDP: supine, arm straight | Canon Aplio i800, probe **along** the fibres | positioned "in the most optimally relaxed state"; no EMG | ECR 2.51 ± 0.37 m/s, μ_L 6.30 kPa (6.68 at ρ 1,060); FDP 2.30 m/s, 5.29; biceps 1.95 m/s, 3.80 (derived) | **No** (μ_L). Used only for the ratio ECR/FDP of 1.19, judged to carry to μ_T; the sexes are pooled, 15/12 |
| `seo2018` (full, R38a; registered) | 20 M, 28.8 ± 3.7 y | supine, shoulder abducted 30°, elbow 90°, forearm and wrist neutral | Siemens ARFI SWE **along** the ECRB fascicles | rest posture; no EMG stated | E 19.56 ± 7.67 kPa (= 3ρV²), μ_L about 6.5 kPa (R38a) | **No** (μ_L, men only) |
| `kim2025elasto` (full; registered) | 10 M, 28–35 y | not re-read here (the registry note gives only "at rest") | Canon Aplio 500 SWE | at rest | "wrist extensor muscle" 20.8 ± 5.7 and 22.7 ± 6.8 kPa (two examiners; modulus type unstated) | **No** (orientation and modulus type unstated) |

### 2.2 Flexors

| Source | n, sex, age | Posture | Method, frequency or rate | Relaxed how | Values | Like for like with r·μ_L? |
|---|---|---|---|---|---|---|
| `yin2018swe` (abstract) | 20 (10 M, 10 F), 25 ± 5 y | **not in the abstract** | 2-D and 3-D SWE (scanner not named; E in kPa, read as 3ρc²), **transverse and longitudinal scanning** | "in the relaxed state"; how is not stated | transverse: 2-D 9.2 ± 1.6, 3-D 9.1 ± 2.1 / 9.1 ± 2.0 / 8.8 ± 2.1 kPa (three planes); longitudinal: 2-D 32.7 ± 5.2, 3-D 34.9 ± 5.7 kPa | **Yes, in mode.** A transverse scan measures μ_T, the same reading T-M-transverse already accepts for the biceps. Posture unknown (μ_T barely changes with stretch: `gennisson2010` Table 2). The sexes are equal in n, so the pooled mean weights them equally. **Abstract only: not a target** |
| `smith2023mre` | as above | as above | as above, for FCR, PL, FDS, FCU, FDP and FPL | as above | flexors below extensors | No (isotropic) |
| `uffmann2004` (abstract; registered by R49a) | 12, sex not in the abstract | not in the abstract | MRE, isotropic inversion | — | FDP 8.7 ± 2.8 kPa, biceps 17.9 ± 5.5 | No (isotropic); lead |
| `hoshika2024` (full; registered) | 22 M, 29 ± 6 y | elbow 90°, shoulder abducted 90° | Aixplorer SWE (orientation along the fibres judged from the long-axis check) | at rest | pronator teres 23.3 ± 4.2, FDS 22.9 ± 3.2, FCU 22.9 ± 3.5 kPa (modulus type unstated) | No (μ_L, men only) |
| `tantipoon2023` (full) | 25 (12 M, 13 F), 29.6 ± 9.8 y | seated, elbow about 90°, forearm supinated, wrist and fingers relaxed | Verasonics comb-push SWE **along** the fibres, E = 3ρc²; MyotonPRO | no EMG (stated) | FDS E: men 35.86 ± 8.74, women 27.47 ± 5.59 kPa (sexes equal 31.66; men/women 1.31); MyotonPRO 355 / 304 N/m | No (μ_L; myotonometry not a modulus). It is the only per-sex forearm muscle value found |

### 2.3 Indentation and the rest

| Source | What it gives | Use |
|---|---|---|
| `iivarinen2011` (abstract) | forearm indentation in 9 subjects at rest and under flexor or extensor load, with a layered FE fit: skin 210 kPa, fat 1.9 kPa; the response was 9–16 times more sensitive to skin than to fat and muscle | excluded: no muscle modulus |
| `iivarinen2014` (abstract) | 11 subjects, pQCT-based FE: skin 130 kPa, fat 2.5 kPa; skin 4.9 times more influential than muscle | excluded |
| `kolb2021` (abstract) | forearm SWE in two orientations in systemic sclerosis; 22 controls on "the same protocol", values not in the abstract | lead (data request) |
| `paramalingam2021` (full) | the forearm had no SWE (deltoid and vastus lateralis only) | excluded |
| MULTIS (`multis-simtk`) | the forearm indentation itself | the test, not a source for μ_T |

**Sex.** Only `tantipoon2023` reports a forearm muscle by sex, along the fibres: men 1.31 times women. Every cross-fibre value is pooled. For `yin2018swe` the pooled mean equals the sex-equal mean (10 and 10).

## 3. Like for like with the model

### 3.1 The model now (`r53a_mapping.py` A)

- **Default:** every forearm muscle carries r = 0.2696 on the anisotropic path. The default build is isotropic (r = 1), so this applies only to the staged `matrix-anisotropic` path that ST5's probe uses.
- **At SWE's band:** μ_T(300 Hz) = 0.2696 × 5.23 × 1.012 = **1.43 kPa** (band 1.23–1.56).
- **At a 1 s ramp,** by R49a's ×0.249: 0.36 kPa (0.19–0.63).

### 3.2 The FCR's measured value (B)

| Quantity | Value | Label |
|---|---|---|
| μ_T, transverse scan (2-D) | 3.07 ± 0.53 kPa (ρ 1,000); **3.25** at ρ 1,060 | derived (E/3 assumed: the abstract gives "Young modulus" in kPa) |
| μ_T, 3-D, three planes | 2.93–3.03 kPa (3.11–3.22) | derived |
| Against the model's 1.43 | **×2.28** | derived |
| r that makes r·μ_L·1.012 equal it | **0.614** (±1 SD 0.507–0.721) | derived |
| The scanner's band (R14c's G′ over 150–500 Hz) | moves it by ×0.92–1.16: 0.56–0.71 | derived |
| The FCR's μ_L (longitudinal) | 10.9–11.6 kPa, ×2.1–2.2 the model's 5.23 | derived |
| Within-study E_T / E_L | 0.281 (2-D), 0.261 (3-D) | derived |

**Reading (judged).**
- The FCR is about twice as stiff as the model's matrix in both directions, with the model's anisotropy.
- Its μ_T (3.1–3.3 kPa) lies inside the range already measured across the fibres of relaxed limb muscle (section F of the script):
  - brachialis 1.1–3.4 (n = 1);
  - biceps 2.4–5.8 (two scanners);
  - vastus lateralis 2.1 (1 F).
- So it is not an outlier.
- **Scanner effect.** The same subjects' biceps read 2.3 times apart on two scanners (`vuorenmaa2022`). The FCR's scanner is not named in the abstract. A 3-D SWE probe in 2016 suggests SuperSonic's Aixplorer (judged). The Aixplorer is `gennisson2010`'s scanner, whose biceps reading (6.15 kPa at 165°) sits with the Canon's, not the GE's. This is the largest unquantified uncertainty.

### 3.3 From the flexor to the extensors (C)

- `smith2023mre`: extensors above flexors (sign).
- `romano2021`: ECR / FDP along the fibres, 1.19.
- No study puts the extensors below the flexors.
- **Factor applied to the FCR's μ_T (judged): 1.00–1.19.** 1.00 is taken as the central value, because only the sign is like for like.

### 3.4 Proposed constants (D, E)

**Proposed, not applied.** Labels are given in full so that the lead can place them in `tissue-spec.toml` and the register.

| Constant | Now | Proposed | Band | Label | Basis |
|---|---|---|---|---|---|
| `matrix_transverse_ratio`, forearm extensors (ECRL, ECRB, ED, EDM, ECU, anconeus, supinator; with them the deep extensors under the LA_P probe) | 0.2696 (brachialis's, derived) | **0.61** | 0.51–0.86 (±1 SD of the FCR's transverse value, extensor factor 1.00–1.19) | **derived from an analogue; abstract-only input** (`yin2018swe`), carried to the extensors by `smith2023mre` and `romano2021` (judged). On the gap list until the full text or an extensor measurement replaces it | 3.2, 3.3 |
| `matrix_transverse_ratio`, forearm flexors (FCR, PL, FDS, FDP, FCU, FPL, pronator teres) | 0.2696 | **0.61** | 0.51–0.72 (±1 SD) | derived; abstract-only input (`yin2018swe`, the FCR itself; the others carried, judged) | 3.2 |
| μ_L | 5.23 kPa | unchanged | — | measured (`eby2015`) | 4 |
| brachialis, biceps, triceps r | 0.2696 / 0.6914 / 0.2696 | unchanged | — | as now | not asked; T-M-transverse passes |

**What it does to LA_P.** This is interpolated linearly in r between ST5's two flat-block runs, 0.2696 → 398.1 and 0.6914 → 298.0 (derived; judged linear):

| r | μ_T at 300 Hz (kPa) | at 1 s (×0.249; 0.135–0.44) | LA_P (mm/MPa) | against 263 ± 102 |
|---|---|---|---|---|
| 0.2696 (now) | 1.43 | 0.36 (0.19–0.63) | 398 (ST5) | +1.33 SD, fails |
| 0.507 (low) | 2.69 | 0.67 (0.36–1.18) | 342 | +0.77 SD |
| **0.614 (central)** | **3.25** | **0.81 (0.44–1.43)** | **316** | **+0.52 SD** |
| 0.731 (factor 1.19) | 3.87 | 0.96 (0.52–1.70) | 288 | +0.25 SD |
| 0.859 (high) | 4.54 | 1.13 (0.61–2.00) | 258 (extrapolated) | −0.05 SD |

- LA_P passes for **r ≥ 0.41** (derived). The whole proposed band passes.
- Caveats:
  - ST5 found the site's result scatters by 348–398 over four meshes at r = 0.27, so these readings carry that ±7 % too.
  - ST5 also found R49a's ×0.249 stand-in 1.2–1.3 times more compliant than a run at the trials' rate. The 1 s values above are for comparison only; the solver applies its own Prony series to r·μ_L.
  - The flat block, not the section, is interpolated. The section read 404 against the block's 398 at r = 0.27.
- **The alternative reading** (keep r, raise μ_L to the extensors' slack along-fibre SWE, 6.7–6.9 kPa) gives μ_T 1.8–1.9 kPa and LA_P about 378–380, still failing. It is not proposed, for the reasons in Summary 4.

**Fault-pass check (owner's rule).** The proposal comes from a measurement of the quantity the probe engages, not from the trials. A pass after it would rest on a measured (if analogue and abstract-only) input, not on a modelling fault. It must be labelled so: LA_P passes on an analogue.

## 4. Question 2: without direct data, what is needed, and a fitted ratio?

**Needed** (listed in `data-requests.md` 1.R53a, not sent):
1. **Transverse SWE of the extensors and flexors** in MULTIS's posture:
   - prone and supine, elbow straight, forearm supinated, shoulder abducted 45°;
   - ECRL, ECRB, ED, ECU, FCR, FDS and FCU, across and along the fibres at the same site;
   - EMG-confirmed rest;
   - one scanner, its band stated;
   - both sexes, reported apart.

   This is R49a's high-priority row, narrowed to the forearm and to MULTIS's probe sites.
2. **The `yin2018swe` full text:** posture, scanner, how rest was confirmed, and the values by sex. It would turn the abstract-only input into a full-text one and give the FCR's posture.
3. **`smith2023mre`'s rest values per muscle and per subject with sex** (the authors). An anisotropic inversion of the forearm data from the same group would be better still: they have one for the gastrocnemius.
4. `uffmann2004` full text (posture, frequency, sex) and `kolb2021` full text (the controls' forearm values by orientation).

**A per-site fitted ratio meanwhile?**
- Not needed if the derived 0.61 is staged. It comes from outside MULTIS, so T-F3 at LA_P stays a check.
- A ratio fitted to the LA_P trials (about 0.84 to hit the mean, extrapolated; 0.41 to reach the band's edge) would be labelled **fitted**. LA_P would then be a calibration, reported as such, not a pass.
- Recommendation (judged): stage the derived value, keep the fitted one only as a printed bracket.
- **The lead decides.**

## 5. Data requests

`data-requests.md` 1.R53a (listed, never sent). See section 4.

## 6. Sources

**New** (registered in `reference/sources/r53a.toml`; Crossref-checked 2026-12-01):

| Id | Read | Use |
|---|---|---|
| `yin2018swe` | abstract | the FCR across and along the fibres, 10 M / 10 F: the proposed r's basis |
| `smith2023mre` | full (author manuscript) | forearm MRE: extensors above flexors (sign) |
| `tantipoon2023` | full (CC BY) | FDS along the fibres by sex |
| `iivarinen2011`, `iivarinen2014` | abstract | forearm indentation; muscle unresolved (excluded) |
| `kolb2021` | abstract | forearm SWE in two orientations (lead) |
| `paramalingam2021` | full (CC BY) | checked and excluded (no forearm SWE) |

**Already registered:**
- `romano2021`, `seo2018`, `kim2025elasto`, `hoshika2024`;
- `uffmann2004`, `vuorenmaa2022`, `gennisson2010`, `knight2021`, `ngo2022`;
- `eby2015`, `multis-simtk`, `multis-wiki-invivo`.

## Checks

- `python3 -I tools/research/r53a/r53a_mapping.py` reproduces every derived number here. Its interpolation returns ST5's two runs exactly.
- `python3 tools/book/sources.py check`: 2,639 sources ok.
- No cargo, book build or labcheck: no code, chapter or lab was touched.
