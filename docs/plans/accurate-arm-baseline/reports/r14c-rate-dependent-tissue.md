# R14c: how the stiffness and damping of arm soft tissue depend on loading rate and frequency

Research round R14, topic c, 2026-11-17. Base commit `5f0b1479`. This round extends R13b (`r13b-tissue-damping-energy.md`) and P9 (`p9-tissue-damping.md`).
- R13b estimated that tissue is about 1.8 times stiffer at 13 Hz than under slow loading. It got that by extending the thigh MR elastography of Klatt et al. 2009 with a constant-loss model, and it left open which frequency the model's shear modulus stands for (its owner decision 2).
- P9 built a Kelvin–Voigt damping with η = 25 Pa·s, the middle of a 21–31 Pa·s composite. The 21 came from a MyotonPRO study of the biceps, and P9 set it aside because the probe's mass takes part in the oscillation.

This round answers four questions:
1. How do the stiffness and the loss of muscle change with frequency, by body site and method?
2. What is the MyotonPRO probe, and does its mass bias the biceps damping?
3. What do collagen, fat and skin do between 5 and 30 Hz?
4. Which rate-dependent law and parameters should the model use, and which slow stiffness should its μ represent?

It builds nothing. No code, book, plan, issue, ledger or registry file was changed, and no cargo was run.

**Labels** (as in R10a and R13b):
- **full**: the methods and the parts the numbers come from were read.
- **partial**: the named sections were read.
- **abstract**: only the abstract was read. Its numbers are leads, not model inputs.
- **record**: only the bibliographic record was checked.

"Computed here" marks this round's arithmetic. It was done in two scratch scripts (`calc.py` and `prony.py`, in the session scratchpad, not committed), and every number used is written into this file. **(judgement)** marks a reading of the evidence that no single source states. Registry ids are used where they exist. New ids are proposed in the Sources table.

**Failures to report.**
- The Klatt et al. 2010 full text (Phys Med Biol, IOP) is paywalled, so only its abstract was read. Its springpot numbers are leads. The 2009 ISMRM abstract from the same group was read in full and states the convention (η fixed at 1 Pa·s).
- No published moving mass of the **MyotonPRO** probe was found. The manufacturer's manual (Rev. 39, read) uses `m_probe` in its stiffness formula but gives no value. The 18 g used here is the published testing-probe mass of the older **Myoton-3** (Vain et al. 2015, full). Its weight, 0.177 N, matches the 0.18 N preload. Section 4 shows that the damping correction hardly depends on this mass.
- No in vivo, quasi-static (slow) measurement of the shear modulus of relaxed human upper-arm muscle was found. **The "slow μ" of section 6 is therefore an extrapolation and is labelled derived.**
- Four papers were seen as abstracts only: Deffieux et al. 2009 (shear-wave spectroscopy of the biceps, IEEE), Chatelin et al. 2015 (biceps dispersion), Palevski et al. 2006 (relaxation time constants) and van Turnhout et al. 2005 (frequency curves). They are in the "Access needed" table.
- The PubMed web pages and ResearchGate refused automated fetches. NCBI E-utilities served the abstracts and PMC texts instead.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §3.2, Klatt 2009 α 0.24–0.29 as tan δ | 0.39–0.47 | 0.40–0.49 (so the thigh-MRE η is 25–31 Pa·s) | `tools/research/r14/r14c_rate_dependence.py` |
| tan(0.1π) | 0.33 in places | 0.325 | `tools/research/r14/r14c_rate_dependence.py` |
| §4.3, corrected Myoton upper bounds ζ, tan δ | 0.167, 0.334 | 0.168, 0.335 (rounding) | `tools/research/r14/r14c_rate_dependence.py` |
| §4.3, Voigt tan δ at 13.4 Hz | 0.271 | 0.270 (rounding) | `tools/research/r14/r14c_rate_dependence.py` |
| summary 3 and §6.1, long-time plateau 0.45–0.65 / 0.5–0.7 kPa | no method stated | the §6.3 Prony law gives G(20–100 s) = 0.49–0.58 kPa, G∞ 0.45 kPa | `tools/research/r14/r14c_rate_dependence.py` |

## 1. Summary

1. **Where the model's μ comes from.** μ = 5.23 kPa is `eby2015` Table 1: the slack long head of biceps at 90° elbow flexion, 45 adults aged 20–29.
   - It was measured by **shear wave elastography** (SWE: an ultrasound push launches a sideways shear wave, and the wave speed c gives μ = ρc²). The scanner was a SuperSonic Aixplorer with the SL15-4 probe.
   - That method's shear waves carry roughly **100–800 Hz** (Gennisson et al. 2010, full, same technology). μ = 5.23 kPa is therefore a value at a few hundred hertz, not a slow one.
   - With the probe along the fibres, it measures the **along-fibre shear modulus** μ_LT (shear in a plane containing the fibres). Across the fibres, the brachialis gives 1.6 kPa (Gennisson 2010).
2. **How muscle stiffness depends on frequency.** Six independent methods agree on a weak power law, G′ ∝ f^α with α ≈ 0.1–0.29. A power law of this kind is a constant-loss material: its loss tangent tan δ (the ratio of the energy lost to the energy stored in each cycle) stays the same at every frequency.
   - in vivo thigh MR elastography (MRE), 25–62.5 Hz: α 0.24–0.29 (`klatt2009ismrm`, full); 0.253 ± 0.009 (Klatt 2010, abstract);
   - in vivo brachialis SWE dispersion along the fibres, 100–800 Hz: equivalent α ≈ 0.13 at 300 Hz (computed here from Gennisson's Voigt fit);
   - porcine muscle in cyclic compression, 0.22–80 Hz: the stress amplitude rose 4.1–5 times, so α ≈ 0.24–0.27 (computed here, `vanloocke2009`, partial);
   - porcine indentation relaxation from 2 ms to 20 s: modulus ratio 7–14, so α ≈ 0.21–0.29 (computed here, Palevski 2006, abstract);
   - rat muscle in transverse shear, 1–100 rad/s: α ≈ 0.09–0.12, tan δ 0.1–0.3 (van Turnhout 2005, abstract);
   - bovine muscle in shear: tan δ 0.23–0.24 (Tan 2015, abstract).
3. **Composite (judgement): α = 0.20, range 0.13–0.27.** That is tan δ = 0.33 (0.21–0.45).
   - Anchored at 5.23 kPa at 300 Hz (range 150–500 Hz), the storage modulus (the in-phase, spring-like part) is 2.8 kPa at 13.4 Hz (2.1–3.8) and 1.7 kPa at 1 Hz (1.1–2.7).
   - It plateaus at about 0.45–0.65 kPa after tens of seconds, which matches Palevski's long-term 0.6–0.8 kPa (computed here).
   - So the 13 Hz/slow ratio is about 1.7 between 13.4 Hz and 1 Hz, and about 4–6 against fully relaxed. R13b's 1.8 stands, but the bigger finding is that **5.23 kPa is about 1.9 times the 13 Hz value and about 3 times the 1 Hz value.**
4. **The Myoton question is resolved.**
   - The probe is a flat 3 mm rod. Preload 0.18 N, tap 0.42 N for 15 ms, decrement D = ln(a₁/a₃) over one period (manual).
   - For a light, linear viscoelastic contact the measured damping ratio is ζ ≈ tan δ(ω_test)/2, whatever the probe's mass (derived here). The probe's mass only sets the test frequency (14.8 Hz), so the "probe correction" is 0 under constant loss and −10 % under Voigt.
   - The only real correction is wave radiation into the tissue under the probe: Δζ ≈ 0.017 (0.012–0.023 for 10–37 g; derived from Lysmer's formula).
   - Mooney's biceps therefore gives tan δ = 0.30 (0.26–0.33) at about 15 Hz for skin, fat and muscle together.
   - Vain et al. 2015 report that a 37 g probe lowers the frequency but leaves the decrement unchanged. That is what a constant-loss material does; a Voigt material would lower the decrement by 30 %.
5. **Damping value, recommended: η = 20 Pa·s (range 16–30)**, applied on top of the current elastic μ = 5.23 kPa. That is ζ = 0.16 at 13.4 Hz.
   - The arm-specific Myoton, corrected, gives 16–21 Pa·s. The composite α 0.2 gives 20. Thigh MRE gives 25–30.
   - P9's 25 Pa·s lies inside the range. It leans on the thigh data, not on the arm.
   - High-frequency Voigt fits (Gennisson η 0.65 Pa·s at 100–800 Hz) **cannot** be carried down: they predict a Myoton decrement of 0.14 against the measured 1.06 (computed here).
6. **Collagen, fat, skin in 5–30 Hz.**
   - Fat: tan δ 0.34–0.38 (`geerligs2010`, power law to 1.6 Hz; Debernard MRE 70–110 Hz).
   - Skin: tan δ 0.22–0.23 at 0.1–12 Hz (Holt 2008, full, ex vivo human). In vivo forearm 10–60 Hz: Kelvin–Voigt, |E*| 7–11 kPa at 10 Hz (Boyer 2009, abstract).
   - Perimysium and endomysium: **no measurement in the band exists** (section 5).
7. **Law, recommended (Stage 2):** a Prony series (a sum of decaying exponentials, each a spring and dashpot) on the isochoric (shape-changing) part. It has seven terms, τ = 0.1 ms to 100 s, one per decade, and G∞ = 448 Pa. It fits the α = 0.2 power law within 2 % in storage and gives tan δ 0.31–0.34 from 0.01 to 800 Hz (computed here, section 6.3).

**Open questions for the owner**:
- (a) Accept that μ = 5.23 kPa is a high-frequency value and move to the Prony law? Or keep the elastic μ and set it to the frequency of interest (about 1.7 kPa for slow curls, 2.8 kPa for the wobble)?
- (b) η = 20 or keep 25 Pa·s?
- (c) Write to Myoton AS for the MyotonPRO's moving mass and its decrement on an elastic test body.

## 2. Where μ = 5.23 kPa came from, and which frequency it represents

- **Repository.** `models/arm/tissue-spec.toml` `[constants.muscle_shear_modulus]` = 5230 Pa, `kind = "measured"`, `source = "eby2015"`. The same number is in `models/arm/register/tissue.toml:55` and `labs.toml` (rounded to 5 kPa) and in many tests, and `crates/biomech_arm/src/tissue_damping.rs` pairs it with the damping. The note says it is "the shear modulus of the ground substance of every muscle", taken at 90° because the muscle is slack.
- **The measurement** (`eby2015`, full, registry; methods re-read this round in PMC4298479):
  - Aixplorer, SL15-4 probe (8.5 MHz), SWE mode, musculoskeletal preset, circular ROI of 9.4 mm mean diameter;
  - Young's modulus E from the scanner, converted to G = E/3 (ν ≈ 0.5, ρ = 1000 kg/m³);
  - the probe was held "over the mid-substance" of the long head. The orientation relative to the fibres is **not stated**; longitudinal is the usual practice **(judgement)**;
  - relaxation was judged by eye, not EMG.
- **The band.** Supersonic shear imaging is the same technology as Gennisson et al. 2010 (full, author-posted copy). There, shear-wave spectroscopy "determines the shear wave phase velocity between 50 and 1800 Hz in the best cases", with an 800 Hz low-pass. Their muscle data cover **100–800 Hz**.
  - An SWE μ is ρ × (group velocity)², an average over that band. Here it is taken as **the value near 300 Hz**, with 150–500 Hz as the uncertainty **(judgement)**. The scanner's own spectrum was not published in anything read.
  - In a dispersive tissue (one whose wave speed changes with frequency), ρc² is close to |G*|, the size of the complex shear modulus, and so a few per cent above the storage modulus G′. That is within the other uncertainties.
- **Direction.** Along the fibres, SWE measures μ_LT: shear in a plane containing the fibres, with the wave travelling along them. Klatt 2010's MRE "encodes the fast-transverse shear wave component parallel to the muscle fibres", which is the **same modulus** (by the symmetry of the shear stress σ_LT; judgement). Across the fibres, SWE measures μ_TT:
  - brachialis at rest: 1.58 ± 0.15 kPa against 5.86 ± 0.20 along (Gennisson 2010, Table 1);
  - group speeds 1.23 against 3.11 m/s (Table 2).
  - The model's ground substance is isotropic and uses μ_LT for every direction. This matters for the cross-fibre wobble. It is a separate issue, flagged for R12/R13 follow-up.
- **The 90° condition.** At 90° the biceps is slack. Gennisson's passive brachialis rose 5.40 → 29.5 kPa along the fibres from 90° to 165° (Table 3), while across the fibres it stayed near 1 kPa. The fibre law carries that rise, as the spec note says.

## 3. Frequency dependence of muscle stiffness and loss

### 3.1 By method

Muscle in every row unless stated. G′ is the storage modulus (the in-phase, elastic part), G″ the loss modulus, tan δ = G″/G′.

| Source (read depth) | Site; in vivo / ex vivo; species; subjects | Method | Frequency or rate range | Direction | Result |
|---|---|---|---|---|---|
| `eby2015` (full, registry) | biceps long head, in vivo, human, 45 adults 20–29 y (21 M, 24 F) | SWE (Aixplorer) | ~100–800 Hz (section 2) | along fibres (presumed) | μ 5.23 ± 1.86 kPa at 90°; 16.13 ± 4.51 at full extension |
| Gennisson et al. 2010 (full) | brachialis (and biceps maps), in vivo, human, n = 5 (sex and age not in the text read) | SSI group velocity; shear-wave spectroscopy + Voigt fit | 100–800 Hz | along and across | rest, along: μ 5.86 ± 0.20 kPa, η 0.65 ± 0.10 Pa·s; across: 1.58 kPa, 0.92 Pa·s (Table 1). "Along the fibers the brachialis is non dispersive"; across it is dispersive. Voigt "not validated" (attenuation not measured) |
| Hoyt et al. 2008 (full, PMC) | biceps brachii, rectus femoris, biceps femoris, medial gastrocnemius; in vivo; 1–2 healthy men | crawling-wave sonoelastography + Voigt fit | 80–200 Hz vibration | along fibres | relaxed biceps μ 6.09 kPa, η 10.55 Pa·s (Table 2); second subject 8.68 kPa, 9.73 Pa·s relaxed, 11.88 / 13.22 contracted |
| `klatt2009ismrm` (full) | quadriceps, in vivo, 4 men, 38.8 ± 5.6 y | multifrequency MRE, springpot (η fixed at 1 Pa·s) | 25, 37.5, 50, 62.5 Hz | in the isotropic plane | α 0.24–0.29 (figure), μ 2–5 kPa; contraction Δα 0.017 ± 0.003, Δμ 1.10 ± 0.34 kPa |
| Klatt et al. 2010 (abstract) | femoral muscles, in vivo, 7 volunteers | multifrequency MRE, springpot | 25–62.5 Hz | fast-transverse component, polarised along fibres | μ 2.68 ± 0.23 → 3.87 ± 0.50 kPa (relaxed → loaded); α 0.253 ± 0.009 → 0.270 ± 0.009. As G′ (computed here, η = 1 Pa·s convention): 1.03 kPa at 13.4 Hz, 1.44 at 50 Hz, 2.26 at 300 Hz; tan δ 0.42 |
| `debernard2013` (full in r13b) | vastus medialis, in vivo, 13 subjects | multifrequency MRE | 70–110 Hz | — | springpot μ 3.67 → 11.29 kPa, η 4.5 → 12.14 Pa·s, passive → 20 % MVC (r13b) |
| Chakouch et al. 2016 (abstract) | four thigh muscles, in vivo, 5 volunteers | multifrequency MRE, four rheological models | 70, 90, 110 Hz | along the wave's displacement | Zener best fit; "α equivalent to G″/G′ at 90 Hz"; numbers not read |
| Uffmann et al. 2004 (abstract) | biceps brachii, FDP, soleus, gastrocnemius; in vivo; 12, 27–38 y | MRE, single frequency | not in the abstract | — | biceps μ 17.9 ± 5.5 kPa (repeat: 11.3 and 13.3 kPa). MRE values differ several-fold between groups, a method bias, not physiology **(judgement)** |
| Dresner et al. 2001 (abstract) | biceps brachii in vivo (n = 5); bovine ex vivo (n = 10) | MRE | not in the abstract | along | stiffness rises linearly with load, 14.5 ± 1.77 kPa/kg passive |
| `vanloocke2009` (partial: author postprint, results and Fig. 10 text) | porcine muscle, ex vivo, fresh, 6 samples per test | unconfined cyclic compression at 25 % mean strain, 2 % and 10 % cycles | 0.22–80 Hz | fibre, 45°, 60°, cross-fibre | 2 % at 0.22 Hz: linear; cross-fibre 1.2 times stiffer. 10 % cycles: the stress-cycle amplitude rises "approximately fivefold from 0.22 to 80 Hz" (abstract: 4.1). The QLV model fitted to relaxation "does not predict the increase in stiffness" above 5 Hz |
| van Turnhout et al. 2005 (abstract) | rat hind-leg muscle, in vitro | rotational rheometer (DMTA), strain < 0.003 | 1–100 rad/s (0.16–16 Hz) | transverse | 29 °C: G′ 22 → 33 kPa, G″ 4.5 → 3.5 kPa; 4 °C: G′ 24 → 42, G″ 7 → 4. Time–temperature superposition invalid |
| Tan et al. 2015 (abstract) | bovine muscle, ex vivo | eccentric rheology, LAOS (large-amplitude oscillatory shear) | frequency not in the abstract | fibres ⊥ shear plane / ∥ shear / ⊥ shear direction | G′ 12.3 / 10.6 / 5.5 kPa, G″ 3.0 / 2.4 / 1.3 kPa, so tan δ 0.24 / 0.23 / 0.24 (computed here). ECM damage above 10 % strain |
| Palevski et al. 2006 (abstract) | porcine gluteus, in vitro, 8 muscles of 5 pigs | indentation stress relaxation, 4 mm at 2000 mm/s | from about 2 ms to more than 20 s | transverse | short-term G_S 8.5 kPa (not preconditioned) / 5.7 kPa (preconditioned); long-term G_L 0.61 / 0.81 kPa; biexponential; plateau at about 20 s |
| `vanloocke2008` (full in r13b) | porcine, ex vivo | compression ramp and hold | 0.05–10 %/s | fibre / cross | Prony τ fixed at 0.6–300 s; viscous share about 50 % at 0.5 %/s |
| `takaza2013` (abstract) | porcine, ex vivo | drop-tower compression | 116–378 s⁻¹ | fibre / cross | cross-fibre stress at stretch 0.7: 5.95 → 43.7 kPa from 116 to 378 s⁻¹. Impact band; Ogden + three-term QLV |
| `sengeh2016` (abstract, registry) | transtibial residuum, in vivo, human | robotic indentation + inverse FE | ramp and hold | — | muscle–soft tissue: Ogden c 5.20 kPa, QLV τ 0.34 s (leg, not arm) |
| Mutungi & Ranatunga 1996 (abstract, r13b) | rat single fibres, 10 °C | ramp stretches | 0.01–12 L₀/s | along | relaxation time 11–44 ms |

### 3.2 One exponent across methods (computed here)

| Evidence | Exponent α in G′ ∝ f^α | tan δ |
|---|---|---|
| Klatt 2009 (full): thigh MRE 25–62.5 Hz | 0.24–0.29 | tan(απ/2) = 0.39–0.47 |
| Klatt 2010 (abstract): 0.253 | 0.253 | 0.42 |
| Gennisson 2010 (full): Voigt along fibres; tan δ = ωη/μ = 0.07 at 100 Hz, 0.21 at 300 Hz, 0.56 at 800 Hz | equivalent α 0.13 at 300 Hz | 0.21 at 300 Hz |
| Van Loocke 2009 (partial): stress amplitude × 4.1–5 over 0.22–80 Hz | ln(4.1…5)/ln(364) = 0.24–0.27 | — (nonlinear, 10 % cycles) |
| Palevski 2006 (abstract): G_S/G_L = 7.1 (PC), 14.0 (NPC), over 2 ms → 20 s | ln(ratio)/ln(10⁴) = 0.21–0.29 | — |
| van Turnhout 2005 (abstract): 22 → 33 kPa over two decades (29 °C), 24 → 42 (4 °C) | 0.09–0.12 | 0.20 → 0.11 (29 °C), 0.29 → 0.10 (4 °C) |
| Tan 2015 (abstract): bovine shear | — | 0.23–0.24 |
| Mooney 2013 (full): biceps Myoton, 14.8 Hz, after the radiation correction (section 4) | — | 0.30 (0.26–0.33) |

**Reading (judgement).**
- In vivo MRE and both porcine tests (compression cycles, relaxation) put α at 0.21–0.29.
- The along-fibre SSI dispersion and the rat rheometry put it lower, 0.09–0.13. The rat test is cold, post mortem and stiff (22 kPa). For the along-fibre SSI the Voigt model was not validated.
- The arm-specific in-band loss (Myoton, tan δ 0.30) sits between: tan δ 0.30 is α = 0.19.
- **Composite: α = 0.20, range 0.13–0.27; tan δ 0.33, range 0.21–0.45.**

### 3.3 Activation

- Gennisson (brachialis, loads 0 → 4 kg at the wrist, along the fibres): μ 5.9 → 41–101 kPa and η 0.65 → 2.6–6.7 Pa·s. Across the fibres μ stays 1.1–2.0 kPa, and η rises 0.92 → 2.4–2.9.
  - Along the fibres, tan δ at 300 Hz is 0.21 at rest, 0.23 at 1 kg and 0.22 at 2 kg, then 0.05–0.07 at 3–4 kg (computed here).
- Klatt 2010: α 0.253 → 0.270, so tan δ 0.42 → 0.45.
- Hoyt: biceps 8.68 kPa / 9.73 Pa·s → 11.88 kPa / 13.22 Pa·s, so ωη/μ is constant within 1 %.
- Debernard: η/μ 1.23 → 1.08 ms.
- **Reading (judgement, as r13b):** activation raises stiffness many-fold along the fibres, and the loss tangent changes by less than ±0.05 up to moderate loads. Keep one tan δ for passive and active matrix. The fibre law and its force–velocity term carry the active part.

### 3.4 What is unknown

- No multi-frequency in vivo measurement on **biceps, brachialis or triceps below 25 Hz.** Deffieux 2009 (biceps, 75–600 Hz) and Chatelin 2015 were not read past their records or abstracts.
- No quasi-static in vivo shear modulus of a slack upper-arm muscle. Indentation in vivo exists only for the leg (`sengeh2016`), and it mixes skin, fat and muscle.
- Triceps: nothing frequency-resolved found.

## 4. The MyotonPRO probe and the corrected biceps damping

### 4.1 The device (manufacturer and method papers)

| Item | Value | Source (read depth) |
|---|---|---|
| Probe | flat-ended cylindrical rod, 3 mm diameter (polycarbonate on p. 6, PMMA in the specification) | MyotonPRO User Manual Rev. 39, 20 May 2026 (full: definitions, appendices 2–3) |
| Preload | 0.18 N, "automatic and independent of the measurement direction" | same |
| Tap | 0.42 N for 15 ms (automatically reducible to 5 ms); tap interval 0.8 s; recording 400 ms | same |
| Mechanism | "frictionless translation motion, driven by solenoid actuator"; 3-axis accelerometer, 13-bit at ±8 g; digital displacement sensor | same |
| Formulas | F = f_max of the FFT spectrum; S = a_max · m_probe / Δl; **D = ln(a₁/a₃)**, with a₁ the first maximum and a₃ "the maximum displacement of the second oscillation period" (one period apart) | same, Appendix 2 |
| Moving mass | `m_probe` is used but not given; the legend lists `m_probe` beside "Pre-load force" | same |
| Co-oscillation | the tissue measured, "the pre-compressed subcutaneous tissue layers above", and "the Device probe and measurement system" | same, p. 108; Mooney 2013 Fig. 1 caption |
| Ranges | F 6–80 Hz; S 70–2000 N/m; D 0.20–3.50; device CV 0.5 / 1.8 / 2.0 % | same |
| Myoton-3 testing probe | **18 g**, 2 mm diameter, kick 15 ms, up to 0.4 N, sampling 3200 Hz; D = ln(a₂/a₄) | `vain2015` (full, methods) |
| Myoton-2 against Myoton-3 | Myoton-2 has "a larger mass of the testing end ... (37 g and 18 g, respectively), which is accompanied by lower values of tone characteristics and larger values of stiffness but no differences in the measurement of elasticity" | `vain2015` (stated without data or citation) |
| Myoton-3 stiffness | "Stiffness = f/Δl = m × a_max/Δl, where m is the mass of the testing end" | `chuang2012chapter` (partial, section 4.2) |

**Derived:** the MyotonPRO's effective probe mass is about 18 g. The preload of 0.18 N equals the weight of 18.3 g, and the Myoton-3's 18 g probe supplied its preload by its own weight. This is a judgement, to be confirmed by the maker (Access needed).

### 4.2 Why the probe's mass does not bias the decrement (derived here)

Treat the probe of mass m on the tissue as one degree of freedom with a complex contact stiffness K*(ω) = k′(ω)[1 + i tan δ(ω)], where tan δ is the tissue's loss tangent. Free vibration needs m ω² = K*(ω). For light damping, the root's damping ratio is **ζ ≈ tan δ(ω_n)/2**, with ω_n = √(k′/m). The mass cancels.
- For a **constant-loss** tissue, ζ is the same for any probe mass. This is what Vain 2015 reports for 18 g against 37 g ("no differences in elasticity").
- For a **Voigt** tissue, tan δ = ωη/μ. A heavier probe lowers ω and so ζ. From 18 g to 37 g the frequency falls by √(18/37) = 0.70, and so would ζ (computed here). Vain's statement therefore argues against Voigt **(judgement; the statement has no numbers)**.
- The probe's mass changes only *the frequency at which tan δ is sampled*: 14.8 Hz instead of the model's 13.4 Hz. Under Voigt, carrying tan δ to 13.4 Hz scales it by 13.4/14.8 = 0.905. Under constant loss, nothing changes.

**The correction that does matter: radiation.** A probe on a large body also loses energy to shear and pressure waves spreading into the tissue. For a rigid disc of radius a on an elastic half-space, Lysmer's analogue gives ζ_rad ≈ 0.425/√B, with B = (1−ν)/4 · m/(ρa³) (Lysmer & Richart 1966, as used in foundation dynamics; **record, not read; to check**).
- With m = 18 g, a = 1.5 mm, ρ = 1060 kg/m³ and ν = 0.5: B = 629 and **ζ_rad = 0.017**. For 10, 26 and 37 g it is 0.023, 0.014 and 0.012 (computed here).
- The tissue's participating mass is of order ρa³ ≈ 4 mg, negligible against the probe.
- Over a thin layer on bone, radiation is smaller still, so 0.017 is the upper estimate.

**The contact is not a muscle half-space (derived).**
- With μ = 5.23 kPa, a rigid 3 mm punch has k = 8μa = 63 N/m. With 18 g that rings at 9.4 Hz, not 14.8 Hz. Reaching 14.8 Hz needs k ≈ 156 N/m, or μ ≈ 13 kPa as a half-space.
- The extra stiffness plausibly comes from three sources:
  - skin pre-tension: 28–92 kPa pre-stress (`flynn2011b`) over 1.5 mm of skin is 42–138 N/m of membrane tension, which gives a point stiffness of about 2πT/ln(R/a) = 100–330 N/m for R = 20 mm;
  - the nonlinearity of tissue pre-pressed by 25 kPa (0.18 N on 7.1 mm²);
  - the thin layer over the humerus.
- Mooney's dynamic stiffness S = 225 N/m implies S/ω² = 26 g. That mismatch with 18 g also shows that S is not simply k.
- **So the Myoton measures a skin, fat and muscle composite, and it cannot calibrate μ.** It can calibrate the in-band loss of the composite.

### 4.3 Corrected values (computed here)

Mooney 2013 (full): right biceps, 21 men aged 18–35 (25.8 ± 4.1 y, 76.2 ± 10.9 kg, BMI 23.9 ± 2.5), supine, elbow at 10–15°, site 75 % of acromion to cubital fossa, 10 taps a set. Results: 14.8 ± 0.9 Hz, D 1.06 ± 0.12 (set 2: 1.01 ± 0.10), S 225.2 ± 28.0 N/m.

| Step | ζ | tan δ | η at 13.4 Hz with μ = 5.23 kPa |
|---|---|---|---|
| Raw: ζ = D/√(4π² + D²) | 0.166 (0.148–0.185 over ±1 SD) | 0.333 | 20.7 Pa·s |
| Minus radiation 0.017 | 0.149 (0.131–0.167) | **0.299 (0.262–0.334)** | **18.6 Pa·s (16.3–20.8)**, constant loss |
| Same, if Voigt (× 13.4/14.8) | — | 0.271 at 13.4 Hz | 16.8 Pa·s |

**Two high-frequency Voigt fits carried down to the Myoton's 14.8 Hz** (computed here):
- Gennisson (5.86 kPa, 0.65 Pa·s): tan δ = 0.010, so D ≈ 0.14 including radiation.
- Hoyt (6.09 kPa, 10.55 Pa·s): tan δ = 0.16, so D ≈ 0.62.
- Measured: D = 1.06.

**Voigt parameters fitted at hundreds of hertz cannot be used at 13 Hz.** Constant loss can.

## 5. Collagen network, fat and skin, 5–30 Hz

| Tissue (read depth) | Site; species; subjects | Method; range | Result | In the 5–30 Hz band |
|---|---|---|---|---|
| **Perimysium, endomysium** | — | — | **no in-band measurement found** | Gap. `meyer2011` (registry; abstract): the ECM is "highly nonlinearly elastic" from fibre against bundle tests; stress relaxation, slow band. Meyer, McCulloch & Lieber 2011 (abstract): mouse fibre viscosity is nonlinear in strain and strain rate. Tan 2015 (abstract): ECM damage above 10 % shear strain |
| Tendon (`ker1981`, abstract) | sheep plantaris | tensile oscillation 0.22–11 Hz | 7 % loss per cycle, so tan δ ≈ 0.045 | in band; an upper bound for dense collagen **(judgement)** |
| Aponeurosis (`grega2020`, r13b) | porcine triceps | relaxation over 100 s | Prony with τ ≥ 0.55 s | slow band only |
| **Fat** (`geerligs2010`, full, registry) | porcine back fat | rheometer, 0.016–1.6 Hz; relaxation 1–100 s | G_d 14.9 kPa at 20 °C, about 7.5 kPa at 37 °C; phase about 21°; power law p 0.21 (0.18–0.25) | tan δ 0.34–0.38 if the power law holds to 30 Hz |
| Fat (`debernard2013`) | thigh subcutaneous, in vivo, 13 subjects | MRE 70–110 Hz | μ 1.61 kPa, η 1.93 Pa·s | above the band; η/μ as muscle |
| Fat (`comley2012`, registry) | porcine jowl | compression 0.002–5700 s⁻¹ | rate-insensitive below 10 s⁻¹ | wobble strain rates (0.1–1 s⁻¹) are in the insensitive range |
| Fat (Patel et al. 2005, abstract) | human abdominal, ex vivo | rheometry, frequency sweep | viscoelastic, shear-thinning; "begins to fail at higher strains and frequencies" | values not read |
| Fat (`alkhouli2013`, `calvogallego2018`, `sommer2013fat`; registry) | human | tension, compression relaxation; triaxial shear | two-exponential relaxation; IVV–Ogden best (Calvo-Gallego) | slow band; no in-band numbers |
| **Skin** (Holt, Tripathi & Morgan 2008, full, PMC) | human skin (biopsies), ex vivo, 37 °C | rheometry 0.628–75.4 rad/s (0.1–12 Hz) at 0.5 % (whole skin) and 0.04 % (dermis) | G′ ~ G″ ~ ω^β, β 0.05 (whole), 0.16 (dermis); phase 12.4° and 13.1° | tan δ 0.22–0.23 (computed here) to 12 Hz |
| Skin (Boyer et al. 2009, abstract) | forearm, in vivo, 46 subjects aged 18–70 | dynamic indentation 10–60 Hz, 1–10 µm | Kelvin–Voigt fits; |E*| at 10 Hz 10.7 ± 2.6 kPa (youngest) to 7.2 ± 2.1 kPa (oldest); reflects "the natural tense state of the skin" | in band; damping numbers not read |
| Skin (Lamers 2013, abstract) | human, through-plane | LAOS | dynamic shear modulus 8 kPa (epidermis) → 2 kPa (dermis) | frequency not stated |
| Skin (Liang & Boppart 2010, abstract) | in vivo, several sites | dynamic OCE surface waves | moduli by site, direction and frequency | values not read |

**Reading (judgement).**
- Fat's tan δ ≈ 0.35 is the best supported across frequency.
- Skin is less lossy, about 0.22, and nearly frequency-independent (β 0.05–0.16). But in vivo its pre-tension makes it a large part of any surface-probe stiffness (section 4.2).
- The intramuscular collagen network has no in-band figure.

**Proposed derivation of the collagen network's loss (derived).**
1. Take the whole-muscle in vivo loss (tan δ 0.33).
2. Subtract a fibre share from the Mutungi & Ranatunga relaxation (a Maxwell element, a spring and dashpot in series, with τ 11–44 ms at 10 °C, scaled to 37 °C by a Q₁₀ still to be found).
3. Weight by the stiffness shares that a fibre-plus-matrix micro-model gives (e.g. Meyer & Lieber's fibre and bundle moduli).

Until then, the collagen network is given the same tan δ as the muscle it sits in.

## 6. Recommended law and parameters

### 6.1 What μ should represent

Anchored at μ(300 Hz) = 5.23 kPa (computed here; storage modulus G′ in kPa):

| α (tan δ) | f_ref (Hz) | 13.4 Hz | 1 Hz | 0.1 Hz | 0.01 Hz |
|---|---|---|---|---|---|
| 0.13 (0.21) | 150 / 300 / 500 | 3.82 / 3.49 / 3.27 | 2.73 / 2.49 / 2.33 | 2.02 / 1.85 / 1.73 | 1.50 / 1.37 / 1.28 |
| **0.20 (0.33)** | 150 / **300** / 500 | 3.23 / **2.81** / 2.54 | 1.92 / **1.67** / 1.51 | 1.21 / **1.05** / 0.95 | 0.76 / **0.67** / 0.60 |
| 0.25 (0.41) | 150 / 300 / 500 | 2.86 / 2.40 / 2.12 | 1.49 / 1.26 / 1.11 | 0.84 / 0.71 / 0.62 | 0.47 / 0.40 / 0.35 |

**Recommendation (judgement).**
- Treat 5.23 kPa as the **high-frequency (about 300 Hz) along-fibre value**, which is what was measured.
- The slow curl (about 1 s, content below 2 Hz) sees about **1.7 kPa (1.1–2.7)**. The 13 Hz wobble sees about **2.8 kPa (2.1–3.8)**.
- Long holds relax to about **0.5–0.7 kPa**, in line with Palevski's G_L 0.6–0.8 kPa (porcine, abstract).
- These values are **derived**, not measured: no slow in vivo arm value exists.

This is R13b's option (b), with numbers. Effects to expect:
- The quasi-static tissue becomes about three times softer in shear.
- The block's wobble falls from 12.5 Hz to about 12.5 × √(2.8/5.23) = 9.1 Hz (computed here; it assumes the block's frequency scales with √μ). That is still inside the relaxed leg compartments' 9–16 Hz (`wakeling2002`). Against the forearm's 13.4 ± 2.2 Hz (`pain2002`, one man, with skin and fascia) it is low, which is itself a test.

### 6.2 Stage 1, now: Voigt on the current elastic μ

Keep μ = 5.23 kPa elastic and set η so that the mode's ζ at 13.4 Hz matches the in-band loss: η = tan δ · μ/ω.

| Basis | tan δ at 13–15 Hz | η (Pa·s) |
|---|---|---|
| Myoton biceps, radiation removed (arm-specific) | 0.30 (0.26–0.33) | 18.6 (16.3–20.8) |
| Myoton raw (P9's 21) | 0.33 | 20.7 |
| Composite α = 0.20 | 0.325 | 20.2 |
| Thigh MRE α 0.24–0.29 | 0.39–0.47 | 24–29 |
| **Recommended** | **0.32** | **20 (range 16–30)** |

- η = 20 Pa·s gives ζ = 0.16 at 13.4 Hz. P9's 25 Pa·s (ζ 0.20) is inside the range but leans on thigh MRE.
- The probe-mass objection that led P9 away from the arm value does not hold (section 4.2). The arm value, corrected only for radiation, is 16–21.

### 6.3 Stage 2: Prony series on the isochoric matrix (Simo/Holzapfel form, as r13b section 4)

Fitted here (`prony.py`, non-negative least squares on G′ and G″, relative error, 0.01–1000 Hz) to G′ = 5.23 kPa · (f/300 Hz)^0.20 and tan δ = tan(0.1π) = 0.325:

| Term | τ (s) | gᵢ (Pa) |
|---|---|---|
| G∞ | — | 448 |
| 1 | 1 × 10⁻⁴ | 4178 |
| 2 | 1 × 10⁻³ | 2021 |
| 3 | 1 × 10⁻² | 1325 |
| 4 | 0.1 | 828 |
| 5 | 1 | 522 |
| 6 | 10 | 348 |
| 7 | 100 | 105 |

- Instantaneous modulus G₀ = 9774 Pa.
- G′ is 651 / 1043 / 1649 / 2803 / 3638 / 5292 Pa at 0.01 / 0.1 / 1 / 13.4 / 50 / 300 Hz. The targets are 665 / 1055 / 1671 / 2809 / 3655 / 5230.
- tan δ is 0.31–0.34 everywhere from 0.01 to 800 Hz.
- Relaxation G(t) is 3591 / 2653 / 1674 / 1058 / 581 / 487 Pa at 2 ms / 10 ms / 0.1 / 1 / 20 / 100 s. G(2 ms)/G(20 s) = 6.2, against Palevski's 7–14.
- For a run that never resolves below 1 ms (Δt = 2.5–10 ms), term 1 acts as an instant spring. It can be folded into the elastic part at that step (judgement; it adds 4.2 kPa of stiffness only above about 1 kHz).
- **Memory:** 6 or 7 symmetric 3 × 3 history tensors per Gauss point. That is about 36–42 doubles, twice r13b's four-term estimate.
- **Fat:** the same law with α = 0.21 (`geerligs2010`), scaled to fat's modulus.
- **Skin**, when it has bodies: α ≈ 0.1 (Holt).
- **Tendon:** elastic, or tan δ 0.045.

**Alternative (simpler, if the slow curl is the only quasi-static use):** keep the elastic model and set μ = 1.7 kPa for quasi-static runs. Use the Voigt η = tan δ · G′(13.4 Hz)/ω = 0.325 × 2810/84.2 = 10.8 Pa·s, with μ = 2.8 kPa, for dynamic runs. Two parameter sets are a judgement call against one law. The Prony series is the consistent choice.

### 6.4 Validation tests

1. **Spectrum (unit).** The Prony law's G′ and tan δ from a simulated sinusoidal shear of one brick at 1, 13.4, 50 and 300 Hz equal the table in 6.3 within 2 %. Its relaxation after a step matches G(t) within 2 %.
2. **Rigid motion and energy.** A rigid rotation dissipates nothing (P9's test, repeated for Prony). The ledger books the Prony dissipation and closes to the Newton tolerance.
3. **Block wobble.** The measured ζ equals tan δ(f_mode)/2 within 0.02, and is independent of Δt within 0.02 (Bossak 0.5 and 0.8). Report f_mode. Predicted about 9 Hz for the 32 mm block with α = 0.20.
4. **Myoton lab (axisymmetric, separate model).** An 18 g, 3 mm rigid disc on skin (1.5 mm, pre-tensioned 28–92 kPa), fat (Mooney's subjects' skinfold not reported; use 3–6 mm from R9) and muscle over bone. Apply 0.18 N preload and a 0.42 N, 15 ms tap.
   - Pass if f = 14.8 ± 0.9 Hz, D = 1.06 ± 0.12 and S = 225 ± 28 N/m (Mooney 2013).
   - This tests the layered composite and the skin-tension explanation of section 4.2. It is also how the Myoton number becomes a model input without assuming it.
5. **Simulated SWE.** A 2-D strip (0.5 mm cells, a 300 Hz push) along the fibres must give a group velocity of √(5230/1060) = 2.22 m/s within 5 %. It must be nearly non-dispersive along the fibres, 100–800 Hz, as Gennisson found. With α = 0.2 the phase speed rises (800/100)^0.1 = 1.23 times over that band; Gennisson calls along-fibre dispersion slight. **This is a test the composite α could fail**, and α along the fibres may need to be lower than across.
6. **Simulated MRE.** 25–62.5 Hz shear waves in a cylinder of the law's material give α within 0.03 of the input, and of Klatt's 0.253.
7. **Indentation relaxation.** A 4 mm step indentation in 2 ms gives G_S/G_L within Palevski's 7–14 (porcine; test of shape, not of absolute values).
8. **Arm tap.** Repeat r13b 8.4.7(a) on the forearm with the Prony law: 13.4 ± 2.2 Hz and 0.2–0.38 of the amplitude kept per period (`pain2002`).
9. **Slow curl.** The I46 tolerances on angle and moment with μ∞ = 448 Pa plus Prony, against the current elastic μ. The expected change is in surface shape and contact pressure, not torque (judgement).

## 7. Proposed measurement rows (CSV, for `reference/measurements/`)

Columns as `k_multi_skin_r10a.csv`.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"shear modulus along fibres, brachialis, rest (Voigt mu)","brachialis, human, in vivo",5.86,kPa,0.20,SD,5,"elbow 90 deg, prone, arm horizontal; SSI spectroscopy 100-800 Hz",Table 1,full,"Voigt eta 0.65 (0.10) Pa s; across fibres 1.58 (0.15) kPa, 0.92 (0.06) Pa s; Voigt not validated (attenuation not measured)",gennisson2010
"shear modulus along fibres, brachialis, passive extension","brachialis, human, in vivo",5.40,kPa,0.25,SD,1,"volunteer 1, elbow 90 deg; 8.46 at 115, 15.80 at 140, 29.52 at 165 deg",Table 3,full,"eta 0.59-1.57 Pa s; across fibres 0.05-1.03 kPa",gennisson2010
"shear wave group velocity along fibres, biceps / brachialis","biceps brachii and brachialis, human, in vivo",2.73,m/s,0.02,SD,1,"elbow 90 deg, passive; brachialis 3.11 (0.02); across fibres biceps 2.27, brachialis 1.23",Table 2,full,"5.68 / 5.56 m/s at 165 deg",gennisson2010
"shear modulus and viscosity, biceps brachii, relaxed (Voigt)","biceps brachii, human, in vivo",6.09,kPa,,,1,"one healthy man; crawling waves, 80-200 Hz, along fibres",Table 2,full,"eta 10.55 Pa s; second subject 8.68 kPa / 9.73 Pa s relaxed, 11.88 / 13.22 contracted",hoyt2008
"springpot alpha, thigh, relaxed","quadriceps, human, in vivo",0.253,1,0.009,SD,7,"multifrequency MRE 25-62.5 Hz, fast-transverse component polarised along fibres; springpot with eta = 1 Pa s",abstract,abstract,"mu 2.68 (0.23) kPa relaxed, 3.87 (0.50) loaded; alpha 0.270 (0.009) loaded; G' at 13.4 Hz 1.03 kPa computed here",klatt2010
"springpot alpha, quadriceps, relaxed","quadriceps, human, in vivo",0.265,1,0.24-0.29,range,4,"4 men 38.8 (5.6) y; MRE 25/37.5/50/62.5 Hz; eta fixed 1 Pa s",Fig. 2,full,"delta alpha with contraction 0.017 (0.003), delta mu 1.10 (0.34) kPa; value is the figure's range midpoint",klatt2009ismrm
"stress-cycle amplitude ratio, 80 Hz vs 0.22 Hz","porcine muscle, ex vivo",5,1,4.1-5,range,6,"unconfined compression, 25 % mean, 10 % cycles; all orientations similar",Results text and Fig. 10; abstract,partial,"implied power-law exponent 0.24-0.27 (computed here); 2 % cycles linear, cross-fibre 1.2 x stiffer",vanloocke2009
"short-term / long-term shear modulus, indentation relaxation","porcine gluteus, in vitro",5711,Pa,,,8,"8 muscles of 5 pigs; 4 mm at 2000 mm/s, transverse; preconditioned; G_L 807 Pa (NPC: 8509 / 609)",abstract,abstract,"biexponential; plateau about 20 s; implied exponent 0.21-0.29 (computed here)",palevski2006
"storage and loss modulus, transverse shear","rat hind-leg muscle, in vitro",22,kPa,,,,"29 C, strain < 0.003, 1 rad/s; 33 kPa at 100 rad/s; G'' 4.5 to 3.5 kPa",abstract,abstract,"4 C: 24-42 kPa, G'' 7-4 kPa; TTS invalid; tan delta 0.10-0.29 computed here",vanturnhout2005
"storage / loss modulus, bovine muscle, three fibre alignments","bovine muscle, ex vivo",12.3,kPa,1.3,SD,,"fibres perpendicular to plane of shear; parallel to shear 10.6 / 2.4; perpendicular to shear direction 5.5 / 1.3",abstract,abstract,"G'' 3.0 (0.35) kPa; tan delta 0.23-0.24 computed here",tan2015
"Myoton frequency, biceps brachii, relaxed","biceps brachii, human, in vivo",14.8,Hz,0.9,SD,21,"right arm, 21 men 18-35 y (25.8 (4.1) y, BMI 23.9 (2.5)); supine, elbow 10-15 deg; MyotonPRO 0.18 N preload, 0.42 N 15 ms tap, 3 mm probe",Table 2,full,"decrement 1.06 (0.12), set 2 1.01 (0.10); stiffness 225.2 (28.0) N/m",mooney2013
"loss tangent of skin-fat-muscle composite at 14.8 Hz, biceps","biceps brachii site, human, in vivo",0.30,1,0.26-0.33,range,21,"from Mooney 2013 decrement minus wave radiation (0.017, Lysmer analogue, 18 g, 3 mm)",section 4.3,derived,"derived here; probe mass shown not to bias it",mooney2013
"testing probe mass, Myoton-3","device",18,g,,,,"diameter 2 mm, kick 15 ms, up to 0.4 N, 3200 Hz; Myoton-2 37 g",Equipment,full,"MyotonPRO mass not published; 0.18 N preload = weight of 18.3 g",vain2015
"loss tangent, human skin, 0.1-12 Hz","skin, human, ex vivo",0.22,1,0.22-0.23,range,,"37 C rheometry, whole skin 0.5 % and dermis 0.04 % strain; phase 12.39 and 13.13 deg",Results,full,"power-law beta 0.05 (whole), 0.16 (dermis); tan computed here",holt2008
"complex modulus, forearm skin, 10 Hz","skin, human, in vivo",10.7,kPa,2.6,SD,46,"youngest group of 46 subjects 18-70 y; dynamic indentation 10-60 Hz, 1-10 um; oldest 7.2 (2.1)",abstract,abstract,"Kelvin-Voigt fit; damping numbers not read",boyer2009
```

## 8. Owner decisions

1. **Which μ.** Is 5.23 kPa the high-frequency (about 300 Hz) along-fibre value, as measured?
   - Recommended: yes. Then either adopt the Prony law (6.3) or use μ = 1.7 kPa for quasi-static runs. Both are derived values.
   - Before either, run tests 5 (simulated SWE dispersion) and 4 (Myoton lab). They are the checks that the composite α survives the arm-specific data.
2. **η for Stage 1.** Recommended 20 Pa·s (16–30) in place of 25. The difference is ζ 0.16 against 0.20 at 13.4 Hz. The probe mass does not justify setting aside the arm value.
3. **Anisotropy of the matrix.** Along-fibre 5.9 kPa against cross-fibre 1.6 kPa in the brachialis at rest (Gennisson). The isotropic ground substance uses the along-fibre value. A transversely isotropic ground would follow R12's material work.
4. **Access requests** (table below): the Myoton moving mass; the Klatt 2010 and Deffieux 2009 full texts.

## 9. Proposals for the book, labs and Lean

### 9.1 Book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **A stiffness that depends on how fast you ask** (extends r13b's proposal) | Constant-loss (power-law) tissue: G′ ∝ f^α and tan δ = tan(απ/2). Why elastography, MRE, Myoton and relaxation tests give different "stiffnesses" of one tissue, and how one exponent ties them | `tissue` chapters' `eby2015` material; P9's damping section |
| **What a tapping probe measures** | A probe's mass sets the frequency, not the damping ratio (ζ ≈ tan δ/2). Radiation damping. A surface probe measures a layered composite, and skin tension dominates its stiffness | the damping chapter (r13b/P9) |
| **One law for slow and fast: the Prony series** | Fitting a sum of exponentials to a power law; the instantaneous and equilibrium moduli; why a model calibrated at 300 Hz is too stiff for a slow curl | `tissue/fibre-speed.md` (rate terms as step potentials) |

### 9.2 Labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| **power-law-moduli** | Choose α and an anchor (method and frequency); overlay Eby, Gennisson, Klatt, Myoton, Palevski and van Turnhout | One exponent links the methods; the 1 Hz value is a third of the SWE value | analytic, instant |
| **myoton-probe** | Change the probe mass (10–40 g), the tissue model (Voigt or constant loss) and skin tension; tap | Frequency moves with mass; decrement stays (constant loss) or falls (Voigt); radiation adds about 0.017 | 1 degree of freedom plus an analytic half-space impedance; instant. Layered axisymmetric FE version: about 2,000 unknowns, a few hundred steps |
| **prony-fit** | Drag the number of terms and τ spacing; see G′, tan δ and G(t) | One term a decade keeps tan δ within ±0.02 | analytic, instant |

### 9.3 Lean statements

What can honestly be proved:
1. **The probe mass cancels in the loss.** For m ω² = k(1 + i t) with k, m > 0 and t ≥ 0, the root ω = ω_r + i ω_i satisfies 2ω_iω_r/(ω_r² − ω_i²) = t. That is, the decay-to-frequency relation depends on t only, not on m. This is algebra on complex numbers (Mathlib `Complex`).
2. **A power law has constant phase.** For G*(ω) = c(iω)^α with c > 0 and 0 < α < 1, arg G* = απ/2 for all ω > 0. Hence tan δ = tan(απ/2). This uses `Complex.cpow` with a positive real base times i^α.
3. **The Prony moduli are positive and monotone.** For gᵢ, τᵢ > 0, G′(ω) = G∞ + Σ gᵢ ω²τᵢ²/(1 + ω²τᵢ²) is non-decreasing in ω, and G″ ≥ 0. This is real analysis on finite sums.
4. **The Voigt loss grows with frequency.** tan δ = ωη/μ is strictly increasing in ω. It is trivial, but it is the formal reason a high-frequency η cannot be reused low.

What must be tested instead:
- that tissue follows a power law (empirical);
- the value of α and the anchor frequency;
- the Myoton lab's agreement with Mooney;
- the 3-D SWE dispersion test;
- whether the matrix's α differs along and across the fibres.

## 10. Sources

Registry ids used: `eby2015`, `debernard2013` (r13b's full reading; registry entry still "not read"), `klatt2009ismrm` and `mooney2013` (proposed in r13b/P9, not yet in the registry), `geerligs2010`, `comley2012`, `sims2010`, `alkhouli2013`, `calvogallego2018`, `sommer2013fat`, `sengeh2016`, `flynn2011b`, `pain2002`, `ker1981`, `meyer2011`, `chakouch2015`. The following are proposed in r13b section 9 and used here unchanged: `vanloocke2008`, `takaza2013`, `mutungi-ranatunga-1996`, `wakeling2002`.

| Proposed id | Citation | DOI / URL | Licence | Read depth |
|---|---|---|---|---|
| `gennisson2010` (update r13b's "record") | Gennisson JL, Deffieux T, Macé E, Montaldo G, Fink M, Tanter M (2010). Viscoelastic and anisotropic mechanical properties of in vivo muscle tissue assessed by supersonic shear imaging. Ultrasound in Medicine & Biology 36(5):789–801 | 10.1016/j.ultrasmedbio.2010.02.013; https://www.institut-langevin.espci.fr/IMG/pdf/2010_viscoelastic_and_anisotropic_mechanical_properties_of_in_vivo_muscle_tissue_assessed_by_supersonic_shear_imaging.pdf | journal copyright; author-lab copy | full (methods, results, Tables 1–3, discussion) |
| `hoyt2008` | Hoyt K, Kneezel T, Castaneda B, Parker KJ (2008). Quantitative sonoelastography for the in vivo assessment of skeletal muscle viscoelasticity. Physics in Medicine and Biology 53(15):4063–4080 | 10.1088/0031-9155/53/15/004; PMC4426854 | author manuscript (PMC) | full (PMC text; Tables 2–3) |
| `klatt2010` | Klatt D, Papazoglou S, Braun J, Sack I (2010). Viscoelasticity-based MR elastography of skeletal muscle. Physics in Medicine and Biology 55(21):6445–6459 | 10.1088/0031-9155/55/21/007 | closed | abstract |
| `deffieux2009` | Deffieux T, Montaldo G, Tanter M, Fink M (2009). Shear wave spectroscopy for in vivo quantification of human soft tissues visco-elasticity. IEEE Transactions on Medical Imaging 28(3):313–322 | 10.1109/TMI.2008.925077 | closed | record (biceps, 75–600 Hz, 3 volunteers, per search summary) |
| `chatelin2015` | Chatelin S, Gennisson JL, Bernal M, Tanter M, Pernot M (2015). Modelling the impulse diffraction field of shear waves in transverse isotropic viscoelastic medium. Physics in Medicine and Biology 60(9):3639–3654 | 10.1088/0031-9155/60/9/3639 | closed | abstract |
| `chakouch2016` | Chakouch MK, Pouletaut P, Charleux F, Bensamoun SF (2016). Viscoelastic shear properties of in vivo thigh muscles measured by MR elastography. Journal of Magnetic Resonance Imaging 43(6):1423–1433 | 10.1002/jmri.25105 | closed | abstract |
| `uffmann2004` | Uffmann K, Maderwald S, Ajaj W, Galban CG, Mateiescu S, Quick HH, Ladd ME (2004). In vivo elasticity measurements of extremity skeletal muscle with MR elastography. NMR in Biomedicine 17(4):181–190 | 10.1002/nbm.887 | closed | abstract |
| `dresner2001` | Dresner MA, Rose GH, Rossman PJ, Muthupillai R, Manduca A, Ehman RL (2001). Magnetic resonance elastography of skeletal muscle. Journal of Magnetic Resonance Imaging 13(2):269–276 | 10.1002/1522-2586(200102)13:2<269::AID-JMRI1039>3.0.CO;2-1 | closed | abstract |
| `vanloocke2009` | Van Loocke M, Simms CK, Lyons CG (2009). Viscoelastic properties of passive skeletal muscle in compression—cyclic behaviour. Journal of Biomechanics 42(8):1038–1048 | 10.1016/j.jbiomech.2009.02.022; https://orbi.umons.ac.be/handle/20.500.12907/9791 | author postprint (UMONS) | partial (abstract, methods, results text, Fig. 10, conclusions) |
| `vanturnhout2005` | van Turnhout M, Peters G, Stekelenburg A, Oomens C (2005). Passive transverse mechanical properties as a function of temperature of rat skeletal muscle in vitro. Biorheology 42(3):193–207 | PMID 15894819 | closed | abstract |
| `tan2015` | Tan K, Cheng S, Jugé L, Bilston LE (2015). Characterising skeletal muscle under large strain using eccentric and Fourier Transform-rheology. Journal of Biomechanics 48(14):3788–3795 | 10.1016/j.jbiomech.2015.08.025 | closed | abstract |
| `palevski2006` | Palevski A, Glaich I, Portnoy S, Linder-Ganz E, Gefen A (2006). Stress relaxation of porcine gluteus muscle subjected to sudden transverse deformation as related to pressure sore modeling. Journal of Biomechanical Engineering 128(5):782–787 | 10.1115/1.2264395 | closed | abstract |
| `eby2013` | Eby SF, Song P, Chen S, Chen Q, Greenleaf JF, An KN (2013). Validation of shear wave elastography in skeletal muscle. Journal of Biomechanics 46(14):2381–2387 | 10.1016/j.jbiomech.2013.07.033; PMC3818126 | author manuscript (PMC) | abstract (porcine brachialis; SWE shear modulus against MTS Young's modulus slope 0.194 parallel) |
| `koo2013` | Koo TK, Guo JY, Cohen JH, Parker KJ (2013). Relationship between shear elastic modulus and passive muscle force: an ex-vivo study. Journal of Biomechanics 46(12):2053–2059 | 10.1016/j.jbiomech.2013.05.016 | closed | abstract |
| `bernabei2020` | Bernabei M, Lee SSM, Perreault EJ, Sandercock TG (2020). Shear wave velocity is sensitive to changes in muscle stiffness that occur independently from changes in force. Journal of Applied Physiology 128(1):8–16 | 10.1152/japplphysiol.00112.2019; PMC6985815 | free (PMC) | abstract |
| `bilston2015` | Bilston LE, Tan K (2015). Measurement of passive skeletal muscle mechanical properties in vivo: recent progress, clinical applications, and remaining challenges. Annals of Biomedical Engineering 43(2):261–273 | 10.1007/s10439-014-1186-2 | closed | abstract |
| `meyer2011visc` | Meyer GA, McCulloch AD, Lieber RL (2011). A nonlinear model of passive muscle viscosity. Journal of Biomechanical Engineering 133(9):091007 | 10.1115/1.4004993; PMC3705798 | author manuscript (PMC) | abstract |
| `myotonpro-manual` | Myoton AS (2026). MyotonPRO User Manual, Rev. 39, 20 May 2026. Tallinn, Estonia | https://www.myoton.com/UserFiles/Updates/MyotonPRO_User_Manual.pdf | manufacturer document, copyright | full (definitions pp. 5–6, 13; Appendices 2–3) |
| `vain2015` | Vain A, Kums T, Ereline J, Pääsuke M, Gapeyeva H (2015). Gastrocnemius muscle tone, elasticity, and stiffness in association with postural control characteristics in young men. Proceedings of the Estonian Academy of Sciences 64(4):525–534 | 10.3176/proc.2015.4.07; https://digar.ee/arhiiv/en/download/230684 | open (journal archive) | full (introduction, methods) |
| `chuang2012chapter` | Chuang LL, Wu CY, Lin KC (2012). Myotonometric measurement of muscular properties of hemiparetic arms in stroke patients. In: Rehabilitation Medicine (ed. Kim C), InTech, chapter 3 | https://cdn.intechopen.com/pdfs/37903/ | CC BY 3.0 | partial (section 4.2, Myoton-3 formulas) |
| `agyapong-badu2016` | Agyapong-Badu S, Warner M, Samuel D, Stokes M (2016). Measurement of ageing effects on muscle tone and mechanical properties of rectus femoris and biceps brachii in healthy males and females using a novel hand-held myometric device. Archives of Gerontology and Geriatrics 62:59–67 | 10.1016/j.archger.2015.09.011 | closed | abstract (123 adults; biceps numbers not in abstract) |
| `lysmer1966` | Lysmer J, Richart FE (1966). Dynamic response of footings to vertical loading. Journal of the Soil Mechanics and Foundations Division (ASCE) 92(SM1):65–91 | ASCE, no DOI checked | closed | record (formula as used in foundation dynamics, from knowledge; to check) |
| `holt2008` | Holt B, Tripathi A, Morgan J (2008). Viscoelastic response of human skin to low magnitude physiologically relevant shear. Journal of Biomechanics 41(12):2689–2695 | 10.1016/j.jbiomech.2008.06.008; PMC2584606 | author manuscript (PMC) | full (PMC text: methods, frequency and creep results) |
| `boyer2009` | Boyer G, Laquièze L, Le Bot A, Laquièze S, Zahouani H (2009). Dynamic indentation on human skin in vivo: ageing effects. Skin Research and Technology 15(1):55–67 | 10.1111/j.1600-0846.2008.00324.x | closed | abstract |
| `lamers2013` | Lamers E, van Kempen THS, Baaijens FPT, Peters GWM, Oomens CWJ (2013). Large amplitude oscillatory shear properties of human skin. J Mech Behav Biomed Mater 28:462–470 | 10.1016/j.jmbbm.2013.01.024 | closed | abstract |
| `liang2010` | Liang X, Boppart SA (2010). Biomechanical properties of in vivo human skin from dynamic optical coherence elastography. IEEE Transactions on Biomedical Engineering 57(4):953–959 | 10.1109/TBME.2009.2033464; PMC3699319 | author manuscript (PMC) | abstract |
| `patel2005` | Patel PN, Smith CK, Patrick CW (2005). Rheological and recovery properties of poly(ethylene glycol) diacrylate hydrogels and human adipose tissue. Journal of Biomedical Materials Research A 73(3):313–319 | 10.1002/jbm.a.30291 | closed | abstract |

## 11. Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Myoton AS: MyotonPRO technical data | info via myoton.com | the probe's moving mass; the instrument's own decrement on an elastic reference body; what `m_probe` is in S = a·m/Δl. These settle section 4 without the Myoton-3 proxy | Myoton AS, Tallinn (manufacturer) |
| Klatt et al. 2010, Phys Med Biol 55:6445 | 10.1088/0031-9155/55/21/007 | per-frequency G′/G″ for seven subjects; sex and age; the springpot convention for 2010 | library (IOP) or the authors (Charité, Sack group) |
| Deffieux et al. 2009, IEEE TMI 28:313 | 10.1109/TMI.2008.925077 | biceps dispersion 75–600 Hz in vivo: the only biceps multi-frequency data found | library (IEEE) |
| Chatelin et al. 2015, PMB 60:3639 | 10.1088/0031-9155/60/9/3639 | biceps dispersion profile against an anisotropic viscoelastic model | library (IOP) |
| Palevski et al. 2006, J Biomech Eng 128:782 | 10.1115/1.2264395 | G₁, G₂, τ₁, τ₂ of the biexponential: a direct Prony check | library (ASME) |
| van Turnhout et al. 2005, Biorheology 42:193 | PMID 15894819 | full G′(ω), G″(ω) curves, transverse muscle | library (IOS Press) |
| Boyer et al. 2009, Skin Res Technol 15:55 | 10.1111/j.1600-0846.2008.00324.x | in vivo forearm skin stiffness and damping 10–60 Hz (Kelvin–Voigt parameters) | library (Wiley) |
| Chakouch et al. 2016, JMRI 43:1423 | 10.1002/jmri.25105 | Zener and springpot parameters for four thigh muscles, 70–110 Hz | library (Wiley) |
| Wakeling & Nigg 2001, J Appl Physiol 90:412 | 10.1152/jappl.2001.90.2.412 | compartment damping against activation (carried from r13b) | library (APS) |
