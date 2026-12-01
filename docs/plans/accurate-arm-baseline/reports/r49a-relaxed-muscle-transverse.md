# R49a: the relaxed muscle's stiffness across its fibres, and what the MULTIS probe measures

Research lane R49a, written on 2026-11-30 from `feature/accurate-arm-baseline` (fast-forwarded before work).

- **Low-resource lane.** No cargo, build, test or tissue run. Nothing in the model, the tests or the book was changed.
- **Arithmetic.** `tools/research/r49a/r49a_mapping.py` (standard library, `python3 -I`, under 1 s). Its output is `tools/research/r49a/out_r49a_mapping.txt`.
- **Helper.** One research helper read the MR elastography, the ex vivo compression tests and the fat-slip literature. Its readings are marked "(helper)".
- **Downloads.** Each went into its own new directory under `/tmp`. Nothing is committed.

**Why this was asked.** ST4's 3-D probe model (`soft-tissue-st4.md`) reproduces the MULTIS trials' fat alone. The fat plus muscle comes out 1.7–1.8 times too stiff at all four arm sites: 348 / 505 / 182 / 154 against 591 / 922 / 315 / 263 mm/MPa. The fit would need the muscle at 0.26–0.69 of its moduli. This lane asks four things:
- what the relaxed arm muscle's stiffness across its fibres measures;
- how the model's muscle law maps onto those measurements like for like;
- what state the MULTIS muscle was in;
- whether T-F7 has a measurement away from a vein.

**Labels.**
- *Measured*: read from a source.
- *Derived*: arithmetic on measured values.
- *Judged*: a reading no source states.
- *Lead*: an abstract or second-hand value, not a target.

**Jargon.**
- **μ_L**: the along-fibre shear modulus, for shear in a plane that contains the fibres.
- **μ_T**: the transverse shear modulus, for shear in the plane normal to the fibres.
- **r**: the ratio μ_T / μ_L.
- **SWE**: shear-wave elastography. Ultrasound times a shear wave and gives μ = ρc².
  - With the transducer along the fibres, the wave runs along them and SWE gives μ_L.
  - With the transducer across the fibres, the wave runs across them and is polarised across them, so SWE gives μ_T (`ngo2022`, equation 11).
- **MRE**: magnetic resonance elastography.

## Summary

1. **The probe engages μ_T exactly, in the solver's own law.**
   - The solver's transversely isotropic matrix (`prony.rs`, `MatrixShape`) gives these moduli for compression in z with the material flowing across the limb in x and the fibres held along y, the trials' near-plane-strain state:
     - **r μ_L** at small strain;
     - only the r-scaled neo-Hookean term at 10 % and 30 % (the anisotropic part is identically zero; computed here, section 2).
   - So the like-for-like measurement is **SWE across the fibres** (μ_T), not the along-fibre SWE μ_L = 5.23 kPa that the model's isotropic muscle carries.
   - ST4's 3-D and plane-strain blocks differ by only 0–5 % for the muscle, which confirms that the probe barely loads the along-fibre direction.
2. **The probe and SWE run at different rates.**
   - The trials load in 1.02–1.12 s; SWE runs at about 100–800 Hz.
   - With R14c's own Prony series (the one in `tissue_viscoelastic.rs`), the secant modulus at the end of a 1.0–1.1 s ramp is **0.245–0.250 of μ(300 Hz)** (derived). The power-law bracket is 0.135–0.44 (R14c's α 0.13–0.27, reference frequency 150–500 Hz).
   - The probe model's muscle uses neither the anisotropy nor the rate, so it is not like for like with the model's muscle.
3. **The model's own constants, used like for like, give the softness the upper arm needs. Nothing is fitted.**
   - **Anterior upper arm, model:** biceps μ_T = 0.6914 × 5.23 = 3.62 kPa at the SWE band, which is 0.90 kPa at the ramp; brachialis 1.41 → 0.35 kPa.
   - **Anterior upper arm, needed:** ST4's fit needs **0.77 kPa** (halves 0.69 / 2.42).
   - **Measured transverse SWE in the trials' posture (arm straight, supine):**
     - biceps 2.2–2.5 kPa (`vuorenmaa2022`, GE scanner) and 5.2–5.4 kPa (Canon), 18 F and 6 M;
     - biceps 6.2 and brachialis 3.2 kPa (`gennisson2010`, one subject, 165°).
     - At the ramp these are **0.59–1.54 kPa** (brackets 0.32–2.70).
   - The upper-arm miss is therefore not a softer muscle to be fitted. It comes from the probe model's muscle: R25b's isotropic linear fit (2.9–5.5 kPa) stands in for the solver's anisotropic, rate-dependent muscle.
4. **The other three sites do not follow.**
   - Every muscle there takes brachialis's derived ratio 0.27, so the same mapping gives **0.35 kPa** (bracket 0.19–0.62).
   - ST4 needs 1.39 (posterior upper arm), 2.52 (anterior forearm) and 2.17 kPa (posterior forearm).
   - No transverse SWE of the triceps or of a forearm muscle was found.
   - Like for like, the posterior upper arm and both forearm sites would be **too compliant** with the model's present constants: a predicted honest failure in the other direction (derived).
   - The forearm's need, about 2.2–2.5 kPa at 1 s (about 9–10 kPa at 300 Hz across the fibres), is above every transverse measurement of any limb muscle found, and above the forearm muscles' along-fibre SWE (6.5–7.7 kPa, R38a). So at the forearm the miss is probably not the muscle's modulus. The judged candidates are:
     - the probe block's geometry (one flat bonded bone against the radius, the ulna and the interosseous membrane);
     - the forearm's thick deep fascia and its septa;
     - the surrogate fit's extrapolation (ST4 2.4).
5. **The MULTIS muscle state** (MULTIS's in vivo testing specification, read in full):
   - **Posture:** supine for the anterior sites and prone for the posterior ones, "in anatomical position (palms up)" with the arm "abducted away from the body about 45 degrees", the elbow straight.
   - **No instruction to relax and no EMG.** "Relaxed" is judged (the subjects lay passively), not verified.
   - **Muscle lengths:** the elbow flexors are lengthened (elbow extended, forearm supinated) and the triceps is short.
   - Transverse SWE barely changes with that stretch (`gennisson2010` Table 2: biceps 2.27 → 2.48 m/s from 90° to 165°), whereas the along-fibre value triples.
6. **T-F7 away from a vein: no measurement exists** (helper).
   - The only depth-resolved skin-driven slip data on a limb are `yamada2024` (over the cephalic vein) and `wilke2020` (thigh, superficial against deep fascia, under joint motion).
   - `engell2016` (thoracic, manual loading; lead) is not like for like.
   - T-F7 stays a vein-site test (section 6).
7. **Correction.** `gennisson2010`'s Table 1 (brachialis 1.58 / 5.86 kPa) is **one volunteer** (no. 1; Figures 7–8), not n = 5. Five subjects appear only in Figure 5's group velocities.
   - The registry, `tissue-spec.toml`, the parameter register and `tissue_viscoelastic.rs` say n = 5.
   - The biceps ratio 0.6914 (Table 2) is also volunteer no. 1.
8. **Sexes.** No transverse study reports its sexes apart.
   - Mixed or unreported: `vuorenmaa2022` 18 F / 6 M pooled; `gennisson2010` not reported.
   - One woman: `knight2021`.
   - So no average here can weight the sexes equally. Each value is recorded with its cohort, and a per-sex request is listed.

## 1. Measured evidence: the relaxed muscle across its fibres

### 1.1 Shear-wave elastography, along and across the fibres

μ = ρc² with ρ = 1000 kg/m³ (the scanners' convention; ×1.06 for the model's 1060). Computed in `r49a_mapping.py` B.

| Source (read) | Muscle, posture | n, sex | μ_T across (kPa) | μ_L along (kPa) | r | Label |
|---|---|---|---|---|---|---|
| `vuorenmaa2022` (full, CC BY) | biceps, supine, arm fully extended, palms up (the MULTIS posture) | 24 (18 F, 6 M), 27–55 y; one muscle count unclear in the text | GE LOGIQ S8: 2.22 / 2.50 (two operators); Canon Aplio i800: 5.24 / 5.43 | 12.96–15.68 | 0.17–0.36 (along raised by stretch) | measured (speeds; μ derived) |
| `vuorenmaa2022` | tibialis anterior, supine, ankle 90° (analogue) | same | GE 1.88–2.10; Canon 5.52–6.05 | 8.9–10.6 | — | measured |
| `gennisson2010` (full; Table 2, volunteer 1) | biceps, at rest, elbow 90 / 115 / 140 / 165° | 1, sex not reported | 5.15 / 4.62 / 3.57 / 6.15 | 7.45 / 7.56 / 15.4 / 32.3 | 0.69 → 0.19 | measured (speeds) |
| `gennisson2010` (Table 2) | brachialis, same | 1 | 1.51 / 1.32 / 1.04 / 3.17 | 9.67 / 7.13 / 16.7 / 30.9 | 0.16 → 0.10 | measured (speeds) |
| `gennisson2010` (Table 1, Voigt fit) | brachialis, elbow 90° | **1** (not 5) | 1.58 ± 0.15 | 5.86 ± 0.20 | 0.27 | measured |
| `knight2021` (full, author manuscript) | vastus lateralis, relaxed, side-lying (analogue) | 1 F, 53 y, 4 acquisitions | 1.93 ± 0.41 | 5.77 ± 1.00 | 0.345 ± 0.111 | measured |
| `chino2017` (abstract) | biceps, medial gastrocnemius, rectus femoris, rectus abdominis, transverse and longitudinal planes | 31 M | values differ by plane in three of the four muscles; numbers not in the abstract | — | — | lead |

**Reading (judged):**
- **Scanner disagreement.** The two scanners disagree across the fibres by a factor of 2.3 on the same subjects. The transverse wave is dispersive (`gennisson2010`: "perpendicularly … dispersive"), so a scanner's band changes its μ_T more than its μ_L.
- **Measured range in the MULTIS posture:** biceps 2.2–6.2 kPa, brachialis 3.2 kPa (n = 1).
- **Effect of stretch:** μ_T changes little with passive stretch, while μ_L rises up to four-fold (Table 2). The along-fibre value at the straight arm (13–32 kPa) is the stretched fibres' tension, which the model's fibre law carries (as `eby2015`'s 16.1 kPa at extension).

### 1.2 MR elastography (helper; abstracts unless stated)

| Source | Muscle | n | μ_T (kPa) | μ_L (kPa) | Note | Label |
|---|---|---|---|---|---|---|
| `guo2016` | soleus / gastrocnemius / tibialis anterior | 10 | μ12 (the plane of isotropy) 1.06 / 0.90 / 1.26 | μ13 1.33 / 1.30 / 1.27 | storage moduli, multifrequency 3-D MRE; r 0.69–0.99 | lead |
| `green2013` | medial gastrocnemius / soleus / tibialis anterior | 10 | 0.66 / 0.65 / 0.66 | 0.86 / 0.83 / 0.78 | r 0.77–0.85 | lead |
| `papazoglou2006` | biceps brachii | 5 | 5.5 ± 0.9 (median) | 29.3 ± 6.2 | posture not in the abstract; r 0.19 | lead |
| `uffmann2004` | biceps / flexor digitorum profundus | 12 | — | 17.9 ± 5.5 / 8.7 ± 2.8 (isotropic inversion) | — | lead |
| `klatt2010` | thigh | 7 | — | springpot 2.68 ± 0.23, α 0.253 (parallel to the fibres) | already used by R14c for the rate | lead |

**Reading (judged):**
- The lower-leg MRE at 25–60 Hz puts μ_T at 0.65–1.3 kPa. Carried down from about 50 Hz to a 1 s ramp, with the same power law (ratio about 0.36), that is 0.24–0.45 kPa, the same order as the model's 0.35–0.90.
- The biceps's MRE (5.5 / 29.3 kPa) matches `gennisson2010`'s stretched biceps more than its slack one. The posture is unknown.

### 1.3 Across-fibre compression and indentation of passive muscle

| Source | Specimen | Result | Label |
|---|---|---|---|
| `vanloocke2009` (helper, full, author copy) | porcine hind limb, unconfined compression, 6 per direction | equilibrium small-strain E: across 1.29 kPa, along 1.01; instantaneous about 6.1 across / 11.8 along (helper's arithmetic). μ_T ≈ E_T/4–E_T/3 = 0.32–0.43 kPa at equilibrium | measured (porcine) |
| `palevski2006` (abstract) | porcine gluteus, 8 muscles, transverse indentation | short-term G 5.7–8.5 kPa, long-term 0.61–0.81 kPa (about 20 s) | lead |
| `bosboom2001` (abstract) | rat tibialis anterior, transverse compression in vivo, n 4 | Ogden μ 15.6 ± 5.4 kPa, α 21.4 (convention unverified) | lead |
| `sahani2025` (full, author manuscript) | rat EDL, TA, soleus ex vivo, quasi-static shear at 5 %/min, about 78 cubes | μ_∥ 3.3–3.4, μ_⊥ 1.9–2.2 kPa; along up to 1.45 times across, not significant | measured (rat) |
| `segain2024` (registered, abstract) | human thigh in vivo, two-layer indentation, 7 | muscle Ogden μ 1.68 ± 1.13 kPa (α 22) | lead |
| `then2007` (abstract) | human gluteal, MRI and indentation | long-term G∞ of muscle 1.03 kPa | lead |
| `sengeh2016` (registered, abstract) | transtibial stump | muscle Ogden c 5.20 kPa (μ about c/2 if FEBio's convention; atrophied) | lead |

**Reading (judged):**
- The slow or long-term transverse modulus of passive muscle is about 0.3–2 kPa in every species and method found. The fast (SWE or short-term) value is 1.5–8.5 kPa.
- **No human cadaver transverse compression test was found.**

### 1.4 Pooled numbers

- **Cannot be weighted by sex:** no source separates the sexes.
- **Unweighted central value in the MULTIS posture** (biceps): the mean of the two scanners in `vuorenmaa2022` is 3.85 kPa, against `gennisson2010`'s 6.15 kPa (n = 1). It is not used as a constant; section 4 keeps the model's own μ_L and r and checks them against this range.

## 2. How the model's muscle maps onto the measurements

**The law** (`crates/biomech/src/tissue/prony.rs`):

ψ̂ = (r/2)(Ī₁ − 3) + (1 − r)[½(Ī₅/Ī₄ − Ī₄) + ⅜(Ī₄ − 1)²], scaled by μ_L.

Other constants:
- μ_L = 5.23 kPa (`tissue-spec.toml`, `eby2015`, SWE along the fibres of the slack biceps);
- bulk 1.0 × 10⁸ Pa (chosen);
- fibre law: the passive curve (`persad2021`) and the active curve.

**Default:** isotropic, r = 1. The `matrix-anisotropic` path gives brachialis 0.2696 (measured), biceps 0.6914 (derived), and the others 0.2696 (derived). `matrix=prony` adds R14c's seven-branch series.

**Finite differences of ψ̂** (`r49a_mapping.py` A, per unit μ_L):

| Deformation | r 0.2696 | r 0.6914 | Measurement it matches |
|---|---|---|---|
| Simple shear in the plane normal to the fibres (x–z) | 0.2696 | 0.6914 | SWE across the fibres (`ngo2022` eq. 11, SH mode: C66) |
| Simple shear in a plane containing the fibres (x–y, z–y) | 1.000 | 1.000 | SWE along the fibres (C44) |
| Plane-strain compression in z, flow across (x), fibres held: **the probe** | 0.2696 | 0.6914 | μ_T |
| The same, flow along the fibres (y) | 0.8175 | 0.9229 | mixed |
| Finite transverse compression 10 % and 30 % | anisotropic part identically 0 | — | μ_T at finite strain |

What follows:
- **The probe engages μ_T.**
  - The probe is 45 mm along the limb, 3–5.6 times its width.
  - ST4 measured the muscle's 3-D / plane-strain ratio at 0.95–1.00.
  - Transverse SWE is insensitive to fibre pre-tension: the wave neither runs along the fibres nor is polarised along them.
  - So **SWE across the fibres in the trials' posture is the like-for-like measurement** of what the probe loads.
- **Fibre pre-tension.**
  - The model's fibre law enters the probe only through the dimple along the limb at the probe's ends: tension × curvature, at the straight arm's stretched biceps.
  - Its size is not computed here. It is judged second order, because it is the same 3-D effect that ST4 measured at 0–5 %.
- **Bulk modulus.**
  - The probe block gives the muscle 500 μ (`FAT_BULK_RATIO`); the tissue model gives it 1.0 × 10⁸ Pa.
  - Under a probe that is not wide against the muscle's depth (half-width 4–7.5 mm against 11–27 mm), the difference is judged small.
  - Like for like means the tissue's own value.
- **Strain stiffening.**
  - Real muscle stiffens in transverse compression faster than a neo-Hookean solid: `segain2024`'s α 22, `vanloocke2009`'s cubic term.
  - At the trials' 30 % muscle thinning, a neo-Hookean layer with the measured small-strain μ_T is if anything too soft in the stiffening, which would move a fit lower still (judged).

### 2.1 The rate

| Quantity | Value | Basis |
|---|---|---|
| The trials' ramp to peak (medians) | 1.02 / 1.12 / 1.03 / 1.05 s (UA_A / UA_P / LA_A / LA_P) | R25b section 2 (measured) |
| SWE's band | about 100–800 Hz; R14c takes 300 Hz (150–500) | `gennisson2010`, R14c (judged) |
| Secant at the end of the ramp, R14c's series (G∞ 448 Pa; G′(300 Hz) 5,293 Pa) | 1,284–1,307 Pa, **0.245–0.250 of μ(300 Hz)** | derived (`r49a_mapping.py` C) |
| Power-law bracket (α 0.13–0.27, f_ref 150–500 Hz) | 0.135–0.44 (central 0.248) | derived; α composite judged by R14c |

The fat's modulus (6.33 kPa) and the skin's were fitted on the same trials, or measured slowly, so only the muscle is out of step.

**The probe block's muscle** (`FITTED_MUSCLE_SHEAR` = 2.92 / 2.95 / 3.66 / 5.53 kPa):
- These are R25b's isotropic linear-section fits at 1 s, re-made at 6.33 kPa fat. They are not the solver's muscle and not a refit "in the solver's own law", as the constant's comment says.
- **ST4's comparison of the solver's muscle with T-F3 therefore never used the solver's muscle.**

## 3. The MULTIS trials' muscle state

Read in full on MULTIS's wiki: `multis-wiki-invivo`, the in vivo testing specification and its mock-up discussion.

| Item | What the protocol says | Label |
|---|---|---|
| Posture, anterior sites | "Instruct the subject to lie supine"; "Place the right arm in anatomical position (palms up) and abducted away from the body about 45 degrees"; "verify that the arm and leg remain in an anatomical position throughout scanning" | measured |
| Posture, posterior sites | "the subject will maintain the anatomical position with the arm abducted 45 degrees, but in a prone position" | measured |
| Elbow, forearm, wrist | anatomical position: elbow extended, forearm supinated, wrist neutral; the palm on the table when prone (judged from "anatomical position") | judged |
| Relaxation | **not stated**; no EMG; the subject lies on a mat with a pillow; the operator presses by hand | judged relaxed, not verified |
| The XMLs | `Configuration/*.xml` hold demographics and anthropometry; `State.cfg` holds the probe and load cell; the thickness XMLs hold skin, fat and muscle with force. **No posture or muscle-state field.** `TestingNotes.txt` mentions no posture deviation | measured (read here) |
| Muscle lengths | elbow flexors lengthened (biceps and brachialis at extension with supination), triceps short, forearm muscles near neutral | judged |

**Consequences:**
- At UA_A the biceps's along-fibre SWE is 13–32 kPa (stretched), while its transverse value is 2.2–6.2 kPa. Only the transverse one is like for like.
- An EMG-free supine rest admits low-level tone. `nordez2010`'s 3 % EMG multiplies μ_L several-fold. Transverse μ barely changes with contraction (`gennisson2010` Table 1: 1.07–1.97 kPa from 0 to 4 kg), so the probe is insensitive to it (judged).

## 4. Proposed like-for-like constants for the build lane

**Nothing here is fitted to T-F3.**

| Constant | Proposed | Label | Basis |
|---|---|---|---|
| Muscle law in the probe block | the solver's muscle: transversely isotropic matrix (`MatrixShape`) with fibres along the limb, the passive fibre law at each muscle's straight-arm length, bulk 1.0 × 10⁸ Pa, in place of `FITTED_MUSCLE_SHEAR`'s isotropic wedges | like for like | section 2 |
| μ_L | **5.23 kPa unchanged** (R38a's per-muscle values as a sensitivity: brachialis 7.69, ECRB 6.5, flexor-pronators 7.7, pooled 6.08) | measured (`eby2015`) | — |
| r, brachialis | 0.2696; **its basis is n = 1** (volunteer 1), not 5 | measured | `gennisson2010` Table 1 |
| r, biceps | 0.6914 | derived (n = 1) | `gennisson2010` Table 2 |
| r, every other muscle | 0.2696 kept as the default (derived). **Bracket 0.27–0.69.** Measured slack in vivo values: brachialis 0.27, biceps 0.69, vastus lateralis 0.345 ± 0.111 (one subject each; mean 0.44). Leg MRE: 0.69–0.99 (`guo2016`) and 0.77–0.85 (`green2013`), leads | derived; bracket measured | 1.1, 1.2 |
| Rate | run the probe with `matrix=prony` at each trial's ramp; or, in the wedges, the elastic stand-in **μ_T(ramp) = r μ_L × 0.249** (bracket 0.135–0.44) | derived | 2.1 |
| Expected stand-ins (isotropic wedge in plane strain, kPa) | UA_A: biceps 0.90, brachialis 0.35 (a biceps-over-brachialis split needs each subject's depths; judged half and half); UA_P 0.35; LA_A 0.35; LA_P 0.35 | derived | `r49a_mapping.py` D |

**What the build lane should expect (derived):**
- UA_A close to the trials. ST4 needed 0.77; the like-for-like range is 0.35–0.90.
- **UA_P, LA_A and LA_P too compliant**, needing 1.39–2.52.
- Report both as they fall. If they fail, they are honest failures: the forearm's and triceps's μ_T are unmeasured, and the forearm's need exceeds any transverse measurement.

**Not proposed:**
- A muscle default change. The arm's isotropic 5.23 kPa matrix is a 300 Hz along-fibre value used in every plane and at every rate.
- The evidence here supports R14c's Prony series and P17's anisotropy as the like-for-like law. Adopting them as defaults is a tissue round's decision, after a confirming run of the curl (its contact and passive tests).

## 5. Which tests should change

| Test | Change | Why |
|---|---|---|
| T-F3 (`soft_tissue_probe.rs` `the_probe_section_matches_each_sites_measured_compliance` and the ignored 3-D test) | **Target unchanged** (measured, MULTIS). The probe block's muscle becomes the solver's muscle as in section 4, at the trial's rate; `FITTED_MUSCLE_SHEAR` stays only as a labelled bracket. Correct its comment (R25b's linear fit, not ST4's solver-law fit) | the present comparison is unlike: an isotropic 1 s linear fit stands in for an anisotropic, rate-dependent muscle |
| New: **T-M-transverse** (a measured check of the model's muscle) | the model's μ_T at the SWE band (r μ_L) for biceps and brachialis against transverse SWE in the straight-arm posture: biceps 2.2–6.2 kPa (`vuorenmaa2022`, both scanners; `gennisson2010` 165°), brachialis 1.0–3.2 kPa (`gennisson2010`, 90–165°, n = 1). The model's 3.62 and 1.41 lie inside (predicted pass, derived). Print `knight2021`'s vastus lateralis as an analogue | like for like with SWE; independent of T-F3 |
| T-F3 at UA_P, LA_A and LA_P | keep the target; if the like-for-like muscle fails compliant, record it as a failure of the unmeasured μ_T and of the forearm geometry (two bones, interosseous membrane, deep fascia), not of the fat | section 4 |
| T-F7 | unchanged: Yamada's vein site. Its like-for-like share is the vein site's (0.13 local, R47a); R48b's 0.5 holds away from veins. Running it at 0.5 compares a vein measurement with an off-vein layer (ST4 3, already flagged) | section 6 |
| Register, `tissue-spec.toml`, `tissue_viscoelastic.rs` (`TRANSVERSE_RATIO`) | correct "n = 5" to one volunteer (Table 1) | section 1.1 |

## 6. T-F7 away from a superficial vein

No study measures, on a limb away from a vein, how each depth of the subcutis moves as a fraction of an imposed skin shift.

**What exists (helper):**
- `yamada2024`: forearm, over the cephalic vein, 5 men. Already T-F7's source.
- `wilke2020`: thigh. Superficial fascia against muscle under passive joint motion, not skin-driven; registered.
- `engell2016`: thoracic paraspinals, prone, manual-therapy preload. Layer displacements about 0.93 and 0.83 of the superficial layer; inter-layer shear 2.1 % and 4.4 %; n and sex unverified. Lead, not like for like (no vein, but the back, a different load, and the top layer is perhaps not skin).
- `langevin2011`: thoracolumbar fascia shear strain under trunk flexion. Not the subcutis.
- Brandl & Schleip 2025, Kawanishi & Kudo 2020 and Dones et al. 2024: no layer fractions.

So T-F7 stays at the vein site. An off-vein version needs a new measurement (data request).

## 7. Data requests (listed in `data-requests.md` 1.R49a, not sent)

- **Transverse SWE**, transducer across the fibres, of the triceps, the forearm flexors and extensors, biceps and brachialis:
  - posture: arm straight, supine or prone, as MULTIS;
  - one scanner whose band is stated;
  - both sexes, reported apart, with the along-fibre value at the same sites.
- **`chino2017` full text** (31 men, biceps, transverse and longitudinal values).
- **`papazoglou2006` and `guo2016` full texts:** posture, frequency and sex.
- **A new measurement:** Yamada's skin-shear protocol away from veins on the forearm and upper arm (depth-resolved fraction of the skin's shift), both sexes.

## 8. Sources

**New** (registered in `reference/sources/r49a.toml`):

| Id | Read | Use |
|---|---|---|
| `vuorenmaa2022` | full (CC BY) | biceps and TA, transverse and longitudinal SWE at the straight arm |
| `knight2021` | full (author manuscript) | VL μ_L, μ_T, r in vivo (1 F) |
| `ngo2022` | full (CC BY) | which SWE mode measures which modulus |
| `sahani2025` | full (author manuscript) | rat μ_∥ and μ_⊥, quasi-static |
| `chino2017` | abstract | transverse against longitudinal planes (lead) |
| `guo2016`, `green2013`, `papazoglou2006`, `uffmann2004`, `klatt2010` | abstract (helper) | MRE μ_T and μ_L (leads) |
| `vanloocke2009` | full (helper, author copy) | porcine transverse compression |
| `palevski2006`, `bosboom2001`, `then2007` | abstract | transverse indentation and compression (leads) |
| `engell2016` | abstract (helper) | layer displacement, back (lead) |
| `multis-wiki-invivo` | full | MULTIS's in vivo protocol: posture |

**Already registered:** `gennisson2010` (re-read in full: Tables 1–3 and the passive extension), `eby2015`, `eby2013`, `nordez2010`, `neumann2018`, `neumann2023`, `multis-simtk`, `segain2024`, `sengeh2016`, `hatt2023`, `langevin2011`, `wilke2020`, `yamada2024`, `abuhijleh2006`, `persad2021`.

## Checks

- `python3 -I tools/research/r49a/r49a_mapping.py` reproduces every derived number above.
- `python3 tools/book/sources.py check`: see the ledger entry.
- No cargo, book build or labcheck: no code, chapter or lab was touched.
