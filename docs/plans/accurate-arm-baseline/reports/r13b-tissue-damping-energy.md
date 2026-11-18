# R13b: damping of soft tissue, and energy-consistent time stepping with contact

Research round R13, topic b, 2026-11-17. The owner asked whether the tissue's damping has a source and whether it is physically accurate. P5 (`p5-tissue-dynamics.md`) found three things. The tissue has no damping of its own in a passive belly. Backward Euler damps the 10–13 Hz wobble numerically (0.29–0.37 of the amplitude kept per period at 5 ms). The trapezoidal rule gained up to 1.18 J of tissue kinetic energy in the fast curl, because the contact pressures and held planes are updated inside each solve. This round collects the evidence on tissue damping and on time stepping that keeps the energy accounted for, and recommends a path. It builds nothing. No code, book, plan, issue, ledger or registry file was changed, and no cargo was run.

**Labels.** As in R10a:
- **full**: the methods and the parts the numbers come from were read.
- **abstract**: only the abstract was read; its numbers are leads, not model inputs.
- **record**: only the bibliographic record was checked (Crossref or OpenAlex).
- **not read**: the content is known from citing literature or from general knowledge and must be checked before it is relied on. I flag these each time.

"Computed here" marks this round's arithmetic, done in a scratch script and recorded in this file. **(judgement)** marks a reading of the evidence that no single source states. Registry ids are used where they exist; new ids are proposed in section 9.

**Failures to report.**
- The two papers the owner named first, Wakeling & Nigg 2001 (J Appl Physiol) and Wakeling, Nigg & Rozitis 2002, are behind a publisher page that refused automated fetches (HTTP 403). For 2001 no author copy was found, so its numbers are **not read**: only its abstract is known. For 2002 an author-posted copy was found and read in full (section 2.1).
- No full text of Khassetarash et al. 2015 (damping ratios by vibration mode) could be obtained; abstract only.
- The HAL copies of Laursen & Chawla 1997, Armero & Petocz 1998, Hauret & Le Tallec 2006, Khenous, Laborde & Renard 2008 and Krenk 2006 are open access, but the HAL server's bot protection refused them. Only the abstracts of Laursen & Chawla, Laursen & Love and Deuflhard et al. were read. What section 6 says about the other contact schemes is **not read** and is marked so.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| summary 1, amplitude kept per period at ζ = 0.15 | 0.38 | 0.39 (0.3855; rounding) | `tools/research/r13/r13b_damping.py` |

## 1. Summary

1. **Is there a source for the arm's damping? Partly.** There is no measured damping ratio for the whole arm compartment.
   - `pain2002` (forearm, one man) says only that the motion died in "two small oscillations".
   - The best arm-specific number found is a local free oscillation of the relaxed biceps belly excited by a MyotonPRO probe (Mooney, Warner & Stokes 2013, full; 21 young men): 14.8 ± 0.9 Hz, logarithmic decrement 1.06 ± 0.12. That is a damping ratio ζ ≈ 0.17, so 0.35 of the amplitude is kept per period (computed here). The probe's mass and preload are part of the oscillator, so this measures tissue plus probe.
   - In vivo MR elastography of thigh muscle at 25–62.5 Hz fits a springpot (power-law) law with α ≈ 0.24–0.29 (Klatt et al. 2009, full, 4 men). That is a loss tangent of 0.40–0.49, nearly independent of frequency, and a modal damping ratio of about 0.20–0.25 (computed here).
   - Subcutaneous fat has a similar loss tangent: 0.34–0.38 (`geerligs2010`, full).
   - Leg compartments ring at 9–16 Hz relaxed (Wakeling et al. 2002, full). Their damping rises with muscle force (Wakeling & Nigg 2001, abstract).
   - **Best-informed composite (judgement):** relaxed arm soft tissue at 10–15 Hz has ζ = 0.15–0.25. That keeps 0.20–0.38 of the amplitude per period, which agrees with "two small oscillations".
2. **Is the current model physically accurate? No.**
   - Its passive tissue has no damping, so any decay seen comes from the integrator.
   - Backward Euler at 5 ms keeps 0.365 per period on the 10.4 Hz block, which happens to fall inside the measured range. But it keeps 0.60 at 2.5 ms and 0.13 at 10 ms, and it damps every mode by an amount set by the step, not by the tissue.
   - Bossak ρ∞ = 0.5 keeps 0.982. Its numerical log decrement (0.018) is 1–2 % of the physical one (computed here), small enough to keep alongside a material damping law.
3. **What dominates at 5–30 Hz (judgement, from the sources).** The intrinsic viscoelasticity of the muscle's extracellular matrix and fibres in shear, and of fat. These have a loss tangent of about 0.35–0.45 that varies little with frequency in the band.
   - Poroelastic flow is too slow to matter at these frequencies: the tissue is undrained, which supports the nearly incompressible model.
   - The active fibres' force–velocity term acts only along the fibre.
   - Sliding between layers is covered by R13c.
   - Mechanism by mechanism (section 3.1):
     - The passive rat fibre has a viscoelastic relaxation time of 11–44 ms at 10 °C, inside the band (Mutungi & Ranatunga 1996, abstract).
     - Active cross-bridges can do oscillatory work (negative loss) near tens of hertz (Kawai 2025, partial).
     - Tendon tan δ ≈ 0.045, measured to 11 Hz (Ker 1981, abstract; computed here).
     - Muscle permeability is 0.8–2.3 × 10⁻¹⁰ m⁴/(N·s) (Nudel 2019, abstract), giving drainage times of 0.4 s to 2 min over 1–10 mm.
     - Fat tan δ is 0.34–0.38 (`geerligs2010`).
     - No band figure was found for the intramuscular matrix alone or for skin.
   - Stress-relaxation data from slow tests are the wrong band. For example, Van Loocke et al. 2008 (full) fixed their Prony time constants at 0.6–300 s, which cannot damp a 75 ms period.
4. **Damping law, recommended.** A finite-strain visco-hyperelastic law on the isochoric (shape-changing) part of the matrix, with the strain measured as Green strain so that rigid motion is never damped. Rayleigh damping is rejected: its mass-proportional term damps rigid motion, and its stiffness-proportional term is not objective under large rotation.
   - **Stage 1 (one parameter):** Kelvin–Voigt in the Green-strain rate. η ≈ 21–31 Pa·s gives ζ = 0.17–0.25 at 13.4 Hz with μ = 5.23 kPa (computed here).
   - **Stage 2:** a four-term Prony series in the Simo (1987) / Holzapfel (1996) form, with τ = 2, 6, 20, 60 ms and g = 1.40, 0.34, 0.43, 0.43. This gives tan δ = 0.35 ± 0.01 from 5 to 50 Hz (computed here).
   - Both keep each step one Newton minimisation, exactly as `rate.rs` already does for the fibres' force–velocity term.
5. **Open problem found here: the elastic modulus depends on frequency.** A constant-loss material stiffens with frequency, by a factor of about 1.8 per decade for α = 0.25. The model's μ = 5.23 kPa (`eby2015`) is a shear-wave elastography number, measured at a few hundred hertz. Making the damping physical therefore raises a decision: which frequency is the elastic model calibrated for (owner decision 2)?
6. **Energy, Part B.** A time integrator should change the energy only through modelled physics. P5's trapezoidal failure is an energy leak at the contact, not an integrator bug: the contact potential is changed inside each step (multiplier updates, held planes taken again), which is unaccounted work.
   - **Fix:** freeze the active set, multipliers and held planes within a step and update them between steps, booking each update's energy change as a separate line of the ledger. Or use a pure penalty or barrier, which is a fixed potential.
   - **Exact conservation without leaving the minimisation structure:** the averaged-vector-field (AVF) discrete gradient. Its step is the minimiser of `(1/Δt²)‖Δ − Δt v₀‖²_M + ∫₀¹ [E(x₀+sΔ) − E(x₀)]/s ds`, a potential with a symmetric Hessian (derived here). It conserves total energy, contact included, whenever the contact is a fixed potential.
7. **Recommended path (all toggles, off by default).**
   - `contact=lagged` first: it is what makes any energy statement possible.
   - Then `damping=voigt:η`.
   - Then an `energy` ledger line for numerical dissipation in every dynamic run.
   - Then `dynamics=avf` as the verification integrator, keeping Bossak 0.5 as the working one.
   - Later `damping=prony` and a barrier for the unilateral pairs.

   Tests are in section 8.4: an energy budget closed to stated tolerances on the block and the arm, damping per period independent of the step, and no dissipation under rigid rotation.

## 2. Measured damping of whole soft-tissue compartments in vivo

### 2.1 What was found

| Source (read depth) | Site, subjects | Excitation | Frequency | Damping as reported | As a damping ratio ζ and amplitude kept per period (computed here) |
|---|---|---|---|---|---|
| `pain2002` (full, registry) | anterior forearm, 1 man (martial artist) | palm-heel strike on a force plate | 13.4 ± 2.2 Hz (markers), 14.1 ± 2.1 Hz (sectors), with a low peak near 3 Hz | "two small oscillations after rebound"; tensing halved the motion | not quantifiable; "two oscillations" reads as about 0.2–0.4 kept per period **(judgement)** |
| Mooney, Warner & Stokes 2013 (full; author copy, University of Southampton) | relaxed biceps brachii belly, 21 healthy men aged 18–35, supine, elbow at 10–15° | MyotonPRO: 0.18 N preload, 0.4 N impulse for 15 ms, 3 mm probe | 14.8 ± 0.9 Hz (set 1), 14.9 ± 0.9 Hz (set 2), Table 2 | log decrement 1.06 ± 0.12 and 1.01 ± 0.10; within-session ICC 0.95; between-side difference 0.08 ± 0.08 | ζ = 0.166 (0.15–0.18 over ±1 SD); 0.35 kept per period |
| Wakeling, Nigg & Rozitis 2002 (full; author-posted PDF) | tibialis anterior, triceps surae, quadriceps, hamstrings; 20 subjects standing | platform vibration, 10–65 Hz, white noise and pulses | resonance peak (white noise) 14.4 ± 0.6, 15.9 ± 1.4, 14.7 ± 0.3, 15.2 ± 0.3 Hz (mean ± SE). Free vibration after 10 Hz pulses: 11.27, 9.83, 11.54, 9.22 Hz. Largest after faster pulses: 13.45, 14.25, 13.23, 11.63 Hz (Table 3) | power dissipation rose when the input was near the natural frequency; vibrations "strongly damped with typically no more than a couple of cycles" (introduction) | not reported as ζ |
| Wakeling & Nigg 2001, J Appl Physiol (abstract) | triceps surae, tibialis anterior, quadriceps | impacts during isometric and isotonic contractions | as quoted by Wakeling 2002 from this paper: "∼10 Hz for the relaxed condition to 50 Hz for a fully active state" | frequency and damping both rise with force and with shortening velocity; both are greater normal to the skin than along the segment | numbers not read (fetch refused) |
| Wakeling & Nigg 2001, J Biomech (abstract) | quadriceps; 0, 50, 100 % MVC; knee at 20–60° | impact during isometric holds | — | damped-sinusoid fit; frequency resolved to 2 % and damping to 7 % of their means | numbers not read |
| `behling2021` (full, registry) | medial gastrocnemius, 32 runners | heel strike | 10.5 ± 2.7 Hz | power decay 60.7 ± 21.7 s⁻¹ (hard shoe) | the amplitude decays at 30 s⁻¹, so ζ ≈ 0.42 and 0.06 is kept per period. This is an upper estimate: the input and the muscle activity continue during the window **(judgement)** |
| Khassetarash et al. 2015 (abstract) | gastrocnemius, sprinting | heel strike, split into modes (PEEMD) | several modes | every mode underdamped; the lower modes' damping ratios are about twice the higher modes' | numbers not read |
| Boyer & Nigg 2005, ISB abstract (full, 2 pages) | quadriceps, hamstrings, triceps surae; 14 men running | heel strike, expected and unexpected surface | one subject: 15.2, 21.0, 22.9 Hz | — | — |
| `xu2017` (full, registry) | upper-arm surface, 8 adults | hand-arm vibration | transmissibility peak about 1.5 at 7–12 Hz | whole-arm mode, not tissue relative to bone | a peak transmissibility of 1.5 is not a soft-tissue ζ |
| `dumas2017` (abstract, registry) | lower limb, skin and bone-pin markers | gait, running, hopping | 10–30 Hz | stiffness only | — |
| `christensen2017` (full, registry) | isolated rat gastrocnemius, scaled to human | drop | scaled to about 35 Hz for human muscle | — | — |

### 2.2 How the measures relate (computed here)

For a single mode, the conversions are:
- logarithmic decrement δ = ln(aₙ/aₙ₊₁) per period;
- ζ = δ/√(4π² + δ²);
- amplitude kept per period = e^(−δ);
- an exponential decay of amplitude at rate σ gives ζ = σ/√(ω_d² + σ²), with ω_d the measured (damped) angular frequency;
- a decay of power (amplitude squared) at rate c gives σ = c/2;
- in a body whose every stiffness carries the same loss tangent tan δ_m, each mode has ζ ≈ tan δ_m / 2 (light damping).

**Activation.** Wakeling's finding that the damping rises with force is, in their units, a damping coefficient (a decay rate, s⁻¹). Since σ = ζω, the rate rises with frequency even at constant ζ. Debernard et al. 2013 (full, section 3) found the springpot viscosity rising from 4.5 ± 1.64 Pa·s passive to 12.14 ± 1.47 Pa·s at 20 % MVC in vastus medialis, while μ rose from 3.67 to 11.29 kPa. η/μ is therefore 1.23 ms passive and 1.08 ms active (computed here): the ratio that sets the loss tangent hardly changes. Klatt et al. 2009 found α larger in contraction by 0.017 ± 0.003, which raises tan δ by about 0.03. So **(judgement)**: activation mainly raises the frequency, and the damping ratio changes little, at least up to 20 % MVC. This is a reading across different measures and needs the 2001 full text to confirm.

### 2.3 What is unknown

- No ζ for the arm's whole compartments, relaxed or active.
- No damping as a function of elbow angle or of muscle stretch.
- The Myoton number includes the probe; its moving mass was not found here, so the tissue's own ζ cannot yet be separated from it.
- Upper-arm whole-compartment (wobbling mass) studies were not found. The arm data are one man (`pain2002`) and the Myoton studies.

## 3. Physical mechanisms at 5–30 Hz

| Mechanism | Evidence | Size in the band | Judgement |
|---|---|---|---|
| **Viscoelasticity of the matrix and passive fibres in shear** (collagen–proteoglycan matrix, titin, fluid within the fibres) | MRE: springpot α 0.24–0.29 at 25–62.5 Hz, thigh, relaxed and contracted (Klatt et al. 2009, full). Multifrequency MRE at 70–110 Hz: Voigt, Zener and springpot all fit with η 4.5 Pa·s passive (Debernard et al. 2013, full) | tan δ 0.40–0.49 (springpot) | **Dominant** for the transverse wobble, which is a shear mode of the belly |
| **Fat** | `geerligs2010` (full): phase angle about 21° at 10 rad/s; power-law exponent 0.21 (0.18–0.25). Debernard: fat η 1.93 Pa·s and μ 1.61 kPa at 70–110 Hz | tan δ 0.34–0.38 | Same order as muscle; matters wherever fat is modelled (R9) |
| **Cross-bridges and force–velocity in active fibres** | Already modelled along the fibre (`rate.rs`: the force–velocity factor as a backward difference) | acts only on fibre stretch rate | Little effect on a transverse shear wobble; more on longitudinal modes **(judgement)** |
| **Poroelastic flow** (interstitial fluid through the matrix) | Drainage time scales as L²/(H_A k). With mm-to-cm lengths and soft-tissue permeabilities the times are seconds or longer (judgement; muscle permeability values not read this round) | negligible at 10 Hz: undrained | Supports nearly incompressible behaviour at wobble frequencies |
| **Slow relaxation** (Prony terms of 0.6–300 s) | Van Loocke et al. 2008 (full): porcine muscle in compression, five-term Prony series with τ fixed at 0.6, 6, 30, 60, 300 s, fitted at 0.05–10 %/s; viscous share about 50 % of the stress at 0.5 %/s | none at 75 ms periods: these terms are frozen | The data are real but from the wrong band for wobble |
| **Tendon and aponeurosis** | Hysteresis 7–19 % per cycle in the literature (Bennett et al. 1986; Maganaris & Paul 2000; **not read**, leads) | small loss tangent (a few hundredths, if those hystereses hold) | Minor for the compartment's wobble |
| **Sliding and friction between layers** (fascia, epimysium) | Covered by R13c (separate report); not treated here | — | see R13c |
| **Skin** | `flynn2011b` (abstract): quasi-linear viscoelasticity fits in vivo forearm skin | unknown in the band | Thin; minor for the wobble **(judgement)** |

**Wobbling-mass models** (`nikooyan2011mass`, abstract; Nigg & Liu 1999, record; Schmitt & Günther 2011, record) give dampers fitted to impacts, not to tissue measurements. They are useful as consistency checks, not as inputs.

### 3.1 Mechanism by mechanism: the quantified figures found

Added at the owner's request: each energy-loss mechanism separately. Sliding between layers is left to R13c.

**The test that matters.** The figure that bears on the 5–30 Hz wobble is a loss tangent (or a relaxation time) **in that band**. The band's angular frequency at 13.4 Hz is 84 rad/s, so 1/ω = 11.9 ms (computed here). A Prony term with τ ≫ 12 ms is frozen (elastic) in the band; one with τ ≪ 12 ms is fully relaxed. Either way it dissipates little. Each row below says what band its test covers. The last column extrapolates a fitted model to 13.4 Hz (computed here). That is only as good as the model's validity outside its tested band.

#### (a) The muscle fibres themselves (cross-bridges, titin)

| Mechanism and parameter | Value (units) | Tissue, method | Rate or frequency | Subjects | Read depth | At 13.4 Hz (computed here) |
|---|---|---|---|---|---|---|
| Passive fibre **viscosity coefficient** (along the fibre) | slow (soleus) 2 ± 0.01 kN·s·m⁻² (that is, 2 kPa per L₀/s); fast (EDL) 0.8 ± 0.1 kN·s·m⁻² (mean ± SEM) | intact resting rat fibre bundles, ramp stretches of 1–3 % L₀ | 0.01–12 L₀/s; 10 °C; sarcomere about 2.7 µm | n = 12 slow, 20 fast | abstract (Mutungi & Ranatunga 1996) | a stress of 2 kPa per unit strain rate along the fibre. Against a passive fibre modulus of tens of kPa this is a large loss in the band, but at 10 °C (judgement) |
| Passive fibre **viscoelastic relaxation time** | slow 44 ± 2 ms; fast 11 ± 1 ms | as above | as above | as above | abstract | **inside the band**: ωτ = 0.9–3.7 at 13.4 Hz, near the peak of a Maxwell branch's loss. Not cross-bridge: insensitive to BDM, and it grows with sarcomere length, which the authors take as a non-cross-bridge (titin or matrix) structure. At 37 °C it would be faster by an unread Q₁₀ |
| Active **cross-bridge kinetics**: Pi-release / force-generation step | r₄ ≈ 56 s⁻¹, r₋₄ ≈ 129 s⁻¹ (Table 2, adjusted to 20 °C) | rabbit psoas skinned fibres, sinusoidal analysis | sinusoidal 0.25–350 Hz in the underlying studies; 20 °C | many studies reviewed | partial (Kawai 2025 review, PMC; Tables 2–4 and section 5 searched, not read through) | the apparent rate of Process B, 2πb ≈ r₄ + r₋₄ ≈ 185 s⁻¹, so b ≈ 29 Hz at 20 °C (approximation). In Process B's band active fibres do **oscillatory work** (stretch activation): along the fibre the loss modulus is negative, so they *give* energy to an oscillation |
| **Short-range stiffness** | scales with active force (stiffness ∝ force / optimal fibre length); described the force-dependent endpoint stiffness of the human arm without fitting | model with literature scaling, against measured arm endpoint stiffness | small, fast perturbations | human arm data (earlier experiments) | abstract (Hu, Murray & Perreault 2011) | elastic, not dissipative, for small motions; it raises the frequency with activation. Its scaling factor was not read |
| **Muscle stiffness under stochastic against step perturbations** | stochastic: "predominantly linear and elastic". Steps: "mainly viscous" and nonlinear | decerebrate cat isolated muscle | continuous random against step stretches | cats (n not read) | abstract (Kirsch, Boskov & Rymer 1994) | for a continuing oscillation (like the wobble) the active muscle behaves mostly elastically; for a sudden stretch, mostly viscously |
| **Joint-level intrinsic viscosity of the elbow** | intrinsic stiffness and viscosity "generally increased with mean background muscle torque" | human elbow, random angular perturbations, nonlinear system identification separating reflexes | low bandwidth | 6 subjects | abstract (Zhang & Rymer 1997) | joint level (all tissues, about the hinge), not tissue level; numbers not read |
| **In vivo shear damping with activation** (whole tissue, includes fibres) | springpot η 4.5 ± 1.64 → 12.14 ± 1.47 Pa·s and μ 3.67 → 11.29 kPa, passive → 20 % MVC (vastus medialis) | multifrequency MRE | 70–110 Hz | 13 subjects | full (Debernard 2013) | η/μ 1.23 → 1.08 ms: loss tangent about constant with activation |
| as above | springpot α: Δα = 0.017 ± 0.003 contracted against relaxed | multifrequency MRE, quadriceps | 25–62.5 Hz | 4 men | full (Klatt 2009) | tan δ rises about 0.03 with contraction |

**Reading (a), judgement.**
- The passive fibre has a viscoelastic element whose relaxation time (11–44 ms at 10 °C) falls in the wobble's band. This is the best candidate for the "intrinsic" loss MRE sees, along with the matrix (b).
- Active cross-bridges add stiffness and, along the fibre, can add or remove energy depending on frequency.
- No human-fibre complex modulus at 37 °C in the 5–30 Hz band was found.
- The net in vivo effect of activation measured by MRE is a nearly unchanged loss tangent at a higher stiffness.

#### (b) The collagen extracellular matrix, tendon and aponeurosis

| Tissue and parameter | Value (units) | Method | Rate or frequency | Subjects | Read depth | At 13.4 Hz (computed here) |
|---|---|---|---|---|---|---|
| **Tendon**: energy lost per cycle; tangent modulus | 7 % of the energy applied; 1.65 GPa, independent of frequency | sheep plantaris tendon, dynamic tensile oscillation 0–1 kN | **0.22–11 Hz** | sheep (n not read) | abstract (Ker 1981) | for a linear material cycled from zero, loss / loading work = (π/2) tan δ, so tan δ ≈ 0.045. Measured in the band: the best tendon figure found |
| Tendon hysteresis, human in vivo | not read | ultrasound and dynamometry | — | — | record (Maganaris & Paul 2000) | lead |
| **Aponeurosis** (porcine triceps brachii): normalised Prony QLV terms | G₁ 0.423 (τ₁ 0.551 s), G₂ 0.130 (τ₂ 8.86 s), G₃ 0.0978 (τ₃ 100 s) | tensile stress relaxation | ramp and hold, 100 s range | 20 samples, 4 shoulders | full (`grega2020`, registry; row in `k_multi_aponeuroses_origins_r10a.csv`) | extrapolated tan δ = 0.009, but the test does not constrain τ < 0.5 s |
| **Knee MCL** (analogue): Prony | S₁ 0.15 (100 ms), S₂ 0.026 (11.7 s), S₃ 0.348 (163 s) | human bone–MCL–bone, FE optimisation | quasi-static to 0.1 mm/ms | n = 1 | full (`untaroiu2005`, not peer reviewed) | extrapolated tan δ = 0.018 |
| **Deep fascia** (fascia lata): relaxation | residual stress 55–57 % at 60 s, 42–44 % at 300 s, with Prony constants | uniaxial tension, stress relaxation | slow | 4 donors | full (`bonaldi2023`, registry) | slow band; not read for τ < 1 s |
| **Muscle tissue (fibres + matrix) in compression**: Prony | five terms, τ fixed at 0.6, 6, 30, 60, 300 s; viscous share about 50 % of stress at 0.5 %/s | porcine, unconfined ramp and hold | 0.05–10 %/s | 6 samples per direction | full (Van Loocke 2008) | the shortest τ (0.6 s) gives ωτ = 50: essentially no loss in the band (about 0.002 for terms summing to 0.5) |
| **Endomysium, perimysium, epimysium** | no viscoelastic figure found for the matrix alone | — | — | — | — | gap. R10a's sliding and ECM rows are elastic (`k_multi_muscle_sliding_r10a.csv`) |

**Reading (b), judgement.**
- Measured in or near the band, tendon loses little (tan δ ≈ 0.045).
- The slow-band Prony fits of aponeurosis, ligament and muscle extrapolate to tan δ 0.002–0.02 at 13 Hz. These numbers say only that those tests could not see the band.
- No figure isolates the intramuscular matrix's loss in the band. The whole-tissue MRE loss (tan δ about 0.4) is therefore not yet apportioned between fibres and matrix.

#### (c) Fluid flow (poroelasticity)

| Parameter | Value (units) | Method | Range | Subjects | Read depth | Consequence (computed here) |
|---|---|---|---|---|---|---|
| **Hydraulic permeability** of muscle | "between 80 and 230 mm⁴/(N·s)" under physiological loading, that is 0.8–2.3 × 10⁻¹⁰ m⁴/(N·s). The unit is printed "mm4N s" on the source's page; the reading is mine. Permeability falls with pre-compression and with dehydration; similar across species | falling-head permeameter with pre-compression | physiological pressures | porcine, beef, chicken, lamb samples | abstract (Nudel, Hadas & deBotton 2019, via the publisher's research portal) | drainage time τ ≈ L²/(H_A k), with an assumed drained modulus H_A ≈ 10 kPa (judgement): 4–13 ms over 0.1 mm, 0.4–1.3 s over 1 mm, 43–125 s over 10 mm |
| Permeability against orientation and strain | "a constant, isotropic permeability is appropriate"; visco-poroelastic fits compression better than viscoelastic alone | direct measurement plus FE | compression | porcine (n not read) | abstract (Wheatley et al. 2017, CMBBE; PMC copy not retrievable) | values not read |
| Poroelastic fit to confined compression | drained modulus, void ratio, permeability fitted per sample (values not read) | inverse FE of 31 porcine samples (fast and slow confined compression) | — | 31 samples | abstract (Lavigne et al. 2022) | values not read |
| Microvascular (capillary) filtration | capillary filtration coefficients in cat muscle (Grände group, several papers) | plethysmography | minutes | cats | abstracts seen | transcapillary, minutes: irrelevant to the band |

**Reading (c), judgement.**
- Over the sizes of a belly (cm), flow is far too slow to dissipate at 10 Hz: the tissue is undrained, which supports the nearly incompressible model.
- Over the size of a fibre or fascicle (0.05–0.1 mm), the drainage time (4–13 ms) does fall in the band. But the wobble is mainly isochoric shear, and shear drives flow only where it creates pressure gradients.
- Poroelastic loss in the wobble is therefore expected to be small but not proven so. A biphasic micro-model (Wheatley et al. 2025, abstract) could estimate it.

#### (d) Fat and skin

| Tissue and parameter | Value (units) | Method | Frequency or rate | Subjects | Read depth | At 13.4 Hz |
|---|---|---|---|---|---|---|
| **Fat**: dynamic shear modulus, phase angle | Gd 14.9 ± 4.8 kPa at 10 rad/s, 20 °C; about 7.5 kPa at 37 °C (time–temperature superposition); phase angle about 21° | rheometer, parallel plates, 0.1 % strain | 0.1–10 rad/s (0.016–1.6 Hz) | porcine back fat (Landrace) | full (`geerligs2010`) | tan δ = 0.38 at 1.6 Hz |
| Fat: relaxation power law | G(t) ∝ t^−p, p = 0.21 (0.18–0.25) | relaxation | 1–100 s | as above | full (`geerligs2010`) | a power law has tan δ = tan(pπ/2) = 0.34 at every frequency. If it extends to 13 Hz, fat's loss there is about 0.34 (judgement) |
| Fat: in vivo MRE | μ 1.61 ± 0.37 kPa, springpot η 1.93 ± 0.32 Pa·s | multifrequency MRE, subcutaneous fat of the thigh | 70–110 Hz | 13 subjects | full (Debernard 2013) | η/μ = 1.2 ms, the same as passive muscle |
| Fat: Prony from indentation | μ 0.53 ± 0.31 kPa; Prony α 0.39 ± 0.03, τ 700 ± 255 s | MRI confined indentation, inverse FE | slow | porcine | abstract (`sims2010`) | slow band; no loss at 13 Hz from this term |
| Fat: rate dependence | E about 1 kPa and rate-insensitive below 10 s⁻¹; stiffening above | unconfined compression | 0.002–5700 s⁻¹ | porcine jowl | full (`comley2012`) | wobble strain rates (about 0.1–1 s⁻¹) are in the insensitive range |
| **Skin**: in vivo forearm and upper arm | Ogden or Tong–Fung with QLV; fit errors 13.7–21.5 %; pre-stress 28–92 kPa | multi-axis in vivo indentation and extension | not stated in abstract | (n not read) | abstract (`flynn2011b`) | no band figure |
| Skin: dermis and subcutis viscoelasticity with age (face) | qualitative | ultrasound elastography | — | 77 women | abstract (`mizukoshi2021`) | no band figure |
| Skin: dermis shear modulus | "a few kPa"; stratum corneum 4–12 kPa | rheometry | low frequency | abdominoplasty skin, women 35–55 | full (`geerligs2010`, chapter 3) | phase not recorded in the registry notes |

**Reading (d), judgement.**
- Fat's loss tangent is the best-supported of any tissue across frequency: about 0.34–0.38 from 0.016 Hz upward, matching its power-law relaxation.
- Skin has no figure in the band; it is thin and adds little to a compartment's wobble.

#### Summary of (a)–(d) for the model **(judgement)**

| Component | Loss tangent in 5–30 Hz | How well supported |
|---|---|---|
| Whole muscle tissue in shear (fibres plus matrix), relaxed and active | 0.35–0.45 | in vivo MRE, two studies; Myoton consistent |
| Passive fibres alone | a Maxwell element in the band (11–44 ms at 10 °C) | one rat study, abstract |
| Active cross-bridges (along the fibre) | small and possibly negative (oscillatory work) near tens of Hz | fibre kinetics, rabbit, 20 °C |
| Tendon | about 0.045 | sheep, measured to 11 Hz |
| Aponeurosis, ligament, fascia | unknown in the band; slow tests only | — |
| Fat | about 0.34–0.38 | porcine rheometry and in vivo MRE |
| Skin | unknown | — |
| Poroelastic flow | small for shear wobble | permeability measured; not modelled |
| Sliding between layers | see R13c | — |

The recommended law (section 5) therefore applies one loss tangent of about 0.35 to the isochoric matrix of muscle and fat. It leaves tendon and aponeurosis elastic, or uses tan δ about 0.045 for tendon when one is wanted.

## 4. Viscoelastic laws used in finite-element muscle models

| Law | Form | Physical? | Fits the minimisation-per-step structure? | Measured parameters found |
|---|---|---|---|---|
| **Rayleigh** `C = a M + b K` | modal ζ = a/(2ω) + bω/2 | No. `a M` damps rigid translation and rotation (drag against the world frame). `b K` with K at rest is not objective under large rotation. Its ζ grows linearly with frequency, unlike tissue (constant tan δ). Hall 2006 (record) documents spurious damping forces from its misuse; Brown et al. 2018 (abstract) note that it removes angular momentum | Yes: a quadratic dissipation potential | none for tissue: fitted, not measured |
| **Kelvin–Voigt (viscous) on the rate of deformation** `σ_v = 2η dev(d) (+ η_b tr d I)` | ζ = ηω/(2μ) per mode | Partly. Objective and conserving momentum; zero for rigid motion. Loss ∝ frequency, so it is right in one band only | Yes: per Gauss point, a dissipation potential in the step's strain increment (section 4.1) | MRE Voigt fits: η about 4.5 Pa·s at 70–110 Hz (Debernard 2013, full). Supersonic shear imaging of the brachialis (Gennisson et al. 2010, record) gives Voigt η along and across fibres (values not read) |
| **Quasi-linear viscoelasticity (Fung)** `S(t) = ∫ G(t−s) ∂S^e/∂s ds` with a Prony G | separable strain–time | Phenomenological. Good for relaxation tests | Yes, with an exponential update (Puso & Weiss 1998, record, give the FE algorithm) | Van Loocke 2008 (full) for porcine muscle in compression: τ 0.6–300 s. Ligaments: `untaroiu2005` (full, n = 1), `bonifasilista2005`, `pioletti1998` (abstracts) |
| **Finite-strain visco-hyperelastic, internal variables** (Simo 1987; Holzapfel 1996; records) `S = S^∞(C) + Σ Qᵢ`, `Q̇ᵢ + Qᵢ/τᵢ = gᵢ Ṡ^iso` | Prony in the isochoric part, with no volumetric viscosity | Phenomenological. Its loss spectrum can be shaped to the measured constant tan δ | Yes: with Simo's exponential update, the step's stress is `(1 + Σ gᵢ βᵢ) ∂ψ^iso/∂E + Hₙ` with a fixed history Hₙ, the gradient of a potential within the step (judgement from the algorithm's structure; Simo 1987 not re-read) | parameters to be fitted to the band (section 5) |
| **Finite viscoelasticity far from equilibrium** (Reese & Govindjee 1998, record) | multiplicative split `F = F_e F_v` | For large viscous strains | Yes, via a variational constitutive update (Ortiz & Stainier 1999, record) | none for muscle found |
| **Fractional (springpot)** | `G* = μ^(1−α) η^α (iω)^α` | Matches MRE in the band | Needs the whole history: approximate by Prony | Klatt 2009: α 0.24–0.29; Debernard 2013: springpot μ and η |
| **Hyper-viscoelastic fits to impact or tension** (Takaza, Moerman & Simms 2013; Wheatley et al. 2016–2017; Bosboom et al. 2001; records) | QLV or Prony on Ogden or HGO | ex vivo, high rate | yes | parameters in the full texts, not read |

### 4.1 Why Kelvin–Voigt in the Green-strain rate fits the existing structure

`rate.rs` already turns a rate-dependent fibre stress into a step potential: the rate is a backward difference, and within a step the stress is a function of the end shape only. The same holds for a viscous stress.

Take the dissipation potential `φ = η |dev(d)|²`. It is a pseudo-potential: half the power the viscous stress dissipates, `σ_v : d = 2φ`. Use `d = F⁻ᵀ Ė F⁻¹` and lag the metric to the step's start (`C⁻¹ → Cₙ⁻¹`), as Brown et al. 2018 lag theirs. The step term at each Gauss point is then

```text
D(x) = (η V / Δt) · tr( Cₙ⁻¹ ΔE Cₙ⁻¹ ΔE )_dev,   ΔE = E(x) − Eₙ.
```

This is quadratic in ΔE and so a smooth term in x, added to `Π` like the inertia term. Its stationarity adds the viscous force.

- **Objectivity.** E is unchanged by any rigid rotation, so a rigid motion of any size dissipates nothing. This is a Lean statement (section 10.3) and a test (section 8.4).
- **Momentum.** The term depends on x only through E, so it is invariant under translation and rotation and exerts no net force or moment (judgement; standard Noether reasoning).
- **Energy.** The energy each step dissipates is `D` evaluated at the solution times 2 for an exact quadratic rate (computed here for the linear case: `σ_v : d Δt = 2 φ Δt`). It goes into the ledger.

## 5. Recommended damping law and parameters

**Target band and value (best-informed composite, judgement).** Relaxed arm tissue at 5–30 Hz: tan δ = 0.35 (range 0.3–0.5), so modal ζ = 0.15–0.25. The sources:
- MRE springpot α 0.24–0.29, giving tan δ 0.40–0.49;
- the Myoton biceps, giving ζ 0.17 and so tan δ ≈ 0.33;
- fat, tan δ 0.34–0.38;
- leg compartments decaying within "a couple of cycles";
- the forearm's "two small oscillations".

Activation: keep tan δ unchanged up to the evidence's 20 % MVC (section 2.2); the frequency rises through the stiffness the model already has. Record subject metadata (sex, age, body fat, relaxation by EMG or not) with each value, per the data policy.

**Stage 1: Kelvin–Voigt, one parameter.**
- η = ζ μ / (π f). With μ = 5.23 kPa, f = 13.4 Hz and ζ = 0.17–0.25, η = 21–31 Pa·s (computed here).
- Note that this is 5–7 times Debernard's Voigt fit at 70–110 Hz (4.5 Pa·s). A Voigt law cannot match both bands: tuned to the 13 Hz wobble it overdamps modes above about 50 Hz. On the arm those modes carry little energy, so the error is acceptable for the first build **(judgement)**.
- Applied to the matrix's isochoric part only. No bulk viscosity: the bulk penalty κ = 1000 μ is numerical, so damping it is the integrator's job (section 6.2).

**Stage 2: Prony series on the isochoric matrix (Simo/Holzapfel form).**
- Fitted here to tan δ = 0.35 over 3–50 Hz: τ = 2, 6, 20, 60 ms with gᵢ = 1.40, 0.34, 0.43, 0.43 (relative to G∞).
- Result: tan δ is 0.354, 0.348, 0.347, 0.349, 0.354, 0.343 at 5, 10, 13.4, 20, 30, 50 Hz, then 0.27 at 100 Hz and 0.21 at 1 Hz.
- But G′/G∞ is 1.47 at 5 Hz, 1.84 at 13.4 Hz and 3.0 at 100 Hz (computed here).
- **The consequence (owner decision 2).** A physically damped material stiffens with frequency. If μ = 5.23 kPa is the shear-wave (a few hundred hertz) value, the quasi-static G∞ would be about 1.5–2 kPa, and the slow curl's tissue would be softer than now. If instead μ is taken as the quasi-static value, the 13 Hz wobble frequency rises by √1.84 = 1.36. The block's 10.4 Hz would become about 14 Hz, closer to the measured 13.4 Hz (computed here; judgement that the scaling carries to the block).
- No source read here settles which frequency the elastography number represents. The shear-wave elastography centre frequency for `eby2015`'s machine was not read.

**Not recommended:** Rayleigh damping (section 4); reusing slow relaxation data (Van Loocke's τ ≥ 0.6 s) for wobble.

**Fibre and tendon.** No separate viscosity on the fibre term yet. The force–velocity factor already dissipates in active fibres. Tendon's loss is small and unread.

## 6. Energy

### 6.1 Why the integrator must neither create nor destroy energy (except through modelled physics)

The model's claim is that motion comes only from muscle. The energy identity is the check that it does:

```text
fibres' work + work by prescribed motion (bones on bound nodes)
  = Δ(kinetic + elastic + contact + gravitational) + viscous dissipation + (numerical dissipation)
```

An integrator that adds energy creates motion that no muscle caused; P5's trapezoidal run is the example. One that removes energy hides missing physics, the way backward Euler supplies a decay the tissue does not have. Both make the decay of a wobble a property of Δt. The rule this round proposes **(judgement)**: numerical dissipation is allowed only in modes the step does not resolve, and it must be booked, as a ledger line, and small against the physical dissipation in the resolved band.

### 6.2 Numerical dissipation compared with physical damping (computed here from P5's measurements)

| Integrator, 5 ms, 10.4 Hz block | Amplitude kept per period | Log decrement | Against physical ζ 0.17–0.25 (δ = 1.1–1.6) |
|---|---|---|---|
| backward Euler | 0.365 | 1.01 | as large as the physics: double-counts once a damping law is added. Step-dependent: 0.60 at 2.5 ms, 0.13 at 10 ms |
| BDF2 | 0.958 | 0.043 | 3–4 % of the physics |
| Bossak ρ∞ = 0.5 | 0.982 | 0.018 | 1–2 % of the physics |
| trapezoidal | 1.004 | 0 (to within the nonlinearity) | none, but not robust (section 6.3) |

**When high-frequency numerical damping is defensible (judgement).** When the damped modes are not physical at that resolution:
- The model's bulk modes: κ = 1000 μ is a penalty, not water's 2 GPa, so its pressure waves are about 32 times faster than shear (√1000) and are artefacts of the penalty.
- Tendon modes (E ≈ 1.2 GPa) at kilohertz.
- Contact chatter.
- The lattice's mesh-scale modes.

Bossak or generalised-α (Hilber, Hughes & Taylor 1977; Chung & Hulbert 1993; records) are built for this: second order, with ρ∞ setting the damping at infinite frequency. Kuhl & Crisfield 1999 (record) compare energy-conserving and energy-decaying schemes for nonlinear dynamics.

The trapezoidal rule (Newmark average acceleration) conserves energy exactly only for linear systems. For nonlinear elasticity it can gain energy and lose stability: this is the motivation for the energy-momentum methods of Simo & Tarnow 1992 and Gonzalez 2000 (records; **not read** here). Krenk 2006 (record) analyses Newmark energy conservation. So even with a perfect contact, the trapezoidal rule is not a safe choice for the large-deformation tissue **(judgement)**.

### 6.3 What P5's failure was (judgement, from P5's numbers and `coupled.rs`)

Three things change the potential inside a step, and each is work done by no modelled agent.
1. **Multiplier updates within a solve.** `Augmentation` updates λ after each balance and solves again (up to `max_updates`). Each update changes the potential: P5 measured 0.29–2.2 J of stored-energy change per curl (`augmentation_energy`).
2. **Held planes re-taken.** With `pair_planes`, the planes the paired muscles are held against are re-taken at each update. The obstacle moves, with no bone moving it.
3. **Stopping before convergence.** `STALLED_UPDATES`, `pressure_change` and `tolerance` all stop the updates before the multipliers converge. The force applied is then not the derivative of the energy that is booked.

In the quasi-static model these only move the balance. With inertia, the jump between consecutive balances becomes velocity. A dissipative integrator removes it within a few steps; the trapezoidal rule keeps it.

## 7. Energy-consistent contact in implicit dynamics

| Scheme (read depth) | What it guarantees | Cost | Fit with Kenoma's Newton minimisation |
|---|---|---|---|
| **Active set, multipliers and planes frozen within a step**, updated between steps (lagged augmented Lagrangian) | Each step minimises one fixed potential, so the integrator's energy property holds within the step. Each update's energy jump is a known number for the ledger (computed: `E(x, λ_new) − E(x, λ_old)` at the step's end) | none extra; fewer solves than now | Exact fit: the code already keeps λ "from one solve to the next" |
| **Plain penalty** `½ k A d²` (`contact.rs`) | A conservative potential. With an energy-conserving integrator, energy is conserved through impacts. Penetration is p/k | stiff contact modes; Newton iterations | Exact fit |
| **Barrier, IPC** (`li2020-ipc`, registered; r12b read sections 2, 4–5, 8, 9) | A conservative C² potential; no intersection at any iterate; continuous collision detection keeps the straight-line path between iterates free of intersection | collision detection in every line search; one solve per step | Exact fit; gap d̂ is part of the model (r12b) |
| **Laursen & Chawla 1997** (abstract) | Exact conservation of linear and angular momentum and energy by a Lagrange-multiplier enforcement of a contact **rate** (persistency) condition. Its penalty form "sacrifices the energy conservation property, but is dissipative under all conditions of changing contact", and augmented-Lagrangian iteration on it recovers the conserving solution | midpoint configuration; constraint in rate form | Poor: midpoint evaluation of contact and a non-standard constraint. Its lesson stands: penalties should dissipate, never create, on contact changes |
| **Laursen & Love 2002** (abstract) | Keeps conservation while restoring geometric admissibility (no penetration at step ends), via a "discrete contact velocity" applied as a post-convergence velocity update. Works with penalty or multipliers | post-step velocity update | Good: the update is after the solve, so it needs no change to the minimisation |
| **Armero & Petocz 1998** (**not read**; record) | Energy-momentum conserving (and dissipative) schemes for penalty contact, using a discrete-gradient (Gonzalez-type) form of the penalty | midpoint/discrete gradient | Section 7.1 gives a minimisation-compatible way to the same property |
| **Hauret & Le Tallec 2006** (**not read**; record) | Energy-controlling time integration for nonlinear elastodynamics with low-velocity impact (title); conserving or controllably dissipative schemes | — | To be read before adopting |
| **Khenous, Laborde & Renard 2008** (**not read**; record) | Mass redistribution: removing mass from the contact nodes makes the semi-discrete problem well-posed and removes spurious contact-stress oscillations; with a midpoint-type scheme, energy is conserved (as known from citing literature) | a changed mass matrix | Awkward: Kenoma's contact points are embedded inside lattice cells, not at nodes **(judgement)** |
| **Deuflhard, Krause & Ertel 2008** (abstract) | Contact-stabilised Newmark: an L²-projection at contact interfaces avoids artificial oscillations and is energy-dissipative; local with lumped mass | negligible with lumped mass | Possible as a predictor tweak; dissipative, not conserving |
| **Kane, Repetto, Ortiz & Marsden 1999** (record; described in Deuflhard's abstract) | Variational, nonsmooth contact with implicit non-penetration; energy-dissipative at contact | — | Variational, close to Kenoma's structure |
| **Mortar** (r12b) | Patch test, smooth forces; energy property depends on the integrator | segmentation | Orthogonal to the energy question |

### 7.1 An energy-conserving step that stays a minimisation (derived here)

**The step.** For `Mv̇ = −∇E(x)`, the averaged-vector-field (AVF) discrete gradient takes

```text
(x₁ − x₀)/Δt = (v₀ + v₁)/2,    M(v₁ − v₀)/Δt = −∫₀¹ ∇E(x₀ + sΔ) ds,    Δ = x₁ − x₀.
```

**It is a minimisation.** Eliminating v₁ gives `(2/Δt²) M(Δ − Δt v₀) + ∫₀¹ ∇E(x₀ + sΔ) ds = 0`. That is the stationarity, in Δ, of

```text
Π_AVF(Δ) = (1/Δt²)(Δ − Δt v₀)ᵀ M (Δ − Δt v₀) + F(Δ),   F(Δ) = ∫₀¹ [E(x₀ + sΔ) − E(x₀)]/s ds,
```

because `∂/∂Δ [E(x₀ + sΔ)/s] = ∇E(x₀ + sΔ)`. The Hessian of F is `∫₀¹ s ∇²E(x₀ + sΔ) ds`, which is symmetric.

**It conserves energy.** Dotting the momentum equation with Δ gives `ΔK + E(x₁) − E(x₀) = 0`, by the fundamental theorem of calculus along the segment. This holds for **any** E, including penalty or barrier contact, provided E does not change within the step.

**In practice.**
- The s-integral is taken by Gauss quadrature, 2–3 points: two or three energy evaluations per Newton iteration. Conservation then holds to quadrature accuracy. It is exact for a polynomial E, and the error is small for smooth hyperelastic E. Penalty kinks reduce the accuracy.
- With IPC's continuous collision detection, the segment from x₀ to x₁ is free of intersection, so the barrier is finite at every quadrature point. This is a good fit.
- External work (bound nodes moved by bones, activation changes, gravity) is evaluated at the midpoint.
- The AVF method for Hamiltonian ODEs is Quispel & McLaren 2008 (record, not read). Its use as an incremental potential here is this round's derivation, to be checked by the unit tests in section 8.4.

This is the conserving reference ("does the ledger close with no numerical dissipation?"), not the working integrator. Bossak stays the working one, because AVF damps nothing at high frequency.

## 8. Recommended path for Kenoma

### 8.1 Order of work (each a toggle, off by default, bit-exact when off)

1. **`contact=lagged`**: contact multipliers, active set and held planes frozen within each step and updated once after it. Each update's energy change `E(x₁; λ_new, planes_new) − E(x₁; λ_old, planes_old)` is booked as "contact update work".
   - Optionally, refuse an update that increases the stored energy by more than a tolerance, in the spirit of Laursen & Chawla's dissipative penalty.
   - The penetration tolerance may be met only over several steps; record the penetration it reaches.
   - Expected effect: the trapezoidal and AVF rules become usable, and the curl's path changes within I46-size tolerances (not run; judgement).
2. **`damping=voigt:η`** (stage 1, section 5). Green-strain-rate Kelvin–Voigt on the isochoric matrix, lagged metric, per Gauss point, with η per region (muscle, fat). It is added like the inertia term, with its dissipation booked.
3. **Energy ledger with a numerical-dissipation line** for every dynamic run:
   `fibres + bones + gravity = ΔK + ΔE_stored + D_viscous + W_contact-update + D_numerical`. D_numerical is the residual, reported, never hidden.
4. **`dynamics=avf`**: the conserving reference (section 7.1). **Bossak ρ∞ = 0.5** stays the working integrator; backward Euler stays for robustness only and is labelled as damping physically.
5. **`damping=prony:...`** (stage 2), once owner decision 2 settles which frequency the elastic μ is for.
6. **Barrier contact** for the unilateral pairs (r12b), when skin or deep flexion is built.

### 8.2 What each piece gives

| Combination | Energy statement that can be tested |
|---|---|
| lagged contact + AVF + no damping | total energy conserved to quadrature and solver tolerance between contact updates; each update booked |
| lagged contact + AVF + Voigt | energy decreases by exactly the booked viscous dissipation |
| lagged contact + Bossak 0.5 + Voigt | numerical dissipation is less than 5 % of viscous in the resolved band (target, judgement) |
| current contact + anything | the in-step updates are unbooked work; no closed statement possible |

### 8.3 Cost (estimate, judgement)

- Lagged contact: no cost or less (fewer re-solves); it may need smaller steps where contact closes fast.
- Voigt: one 3 × 3 product per Gauss point and a term in the Hessian of the same pattern; negligible against the hyperelastic term.
- AVF: 2–3 times the energy evaluations per Newton iteration.
- Prony: four 3 × 3 symmetric history tensors per Gauss point. Memory is 24 doubles per point: about 1.5 MB per 8,000 bricks of 8 points.

### 8.4 Tests that would show the energy is accounted for

1. **Unit, oscillator.** AVF keeps the energy of a nonlinear one-degree spring (for example quartic) to 1e-12 per step at any Δt. Voigt with backward Euler, trapezoidal and AVF dissipates the exact booked amount. The damping ratio of a Voigt SDOF equals `ηω/(2μ)`-equivalent within 1 % at Δt = T/32.
2. **Block free vibration (P5 block, 10.4 Hz).** With `damping=voigt:η` tuned to ζ = 0.2, the amplitude kept per period is 0.28 ± 0.02 with Bossak 0.5 at 2.5, 5 and 10 ms. It must be **independent of Δt** within 0.02, unlike backward Euler's 0.60/0.37/0.13. Measure with AVF as well.
3. **Block sudden stop (P5).** Carriage work = ΔK + ΔE + D_viscous + D_numerical. Require |D_numerical| < 0.5 % of the work with AVF, and report it with Bossak.
4. **Rigid rotation.** Spin the undeformed block at 10 rad/s with damping on: viscous dissipation exactly 0 (to rounding), angular momentum constant with AVF. Repeat with a Rayleigh `a M + b K` for contrast: it fails.
5. **Contact energy.** A block dropped onto a rigid table with lagged penalty contact and AVF, no damping, over 20 bounces: total energy constant to tolerance between updates, each update's work booked; with plain penalty (no updates), constant throughout. Trapezoidal with the current in-solve updates: show the energy gain (P5's failure as a regression test).
6. **Arm fast curl (P5 1 kg, 0.3 s).** The full ledger line by line. Pass if D_numerical with Bossak is less than 5 % of D_viscous and the contact-update work is reported. Also report the stop's swing (P5: 12.6–15.8 mm) with damping on.
7. **Validation against data.**
   - (a) A forearm or upper-arm tissue impulse: tap the bound tissue's carriage as in P5 and fit frequency and decay; compare 13.4 ± 2.2 Hz (`pain2002`) and 0.2–0.38 kept per period (section 5).
   - (b) A Myoton-like local test on the biceps belly: 3 mm probe, 0.18 N preload, 0.4 N for 15 ms; compare 14.8 ± 0.9 Hz and decrement 1.06 ± 0.12 (Mooney et al. 2013). The probe's moving mass is needed (lead: the Myoton technical specification, not read).

## 9. Sources

Registry ids used: `pain2002`, `pain2006`, `behling2021`, `xu2017`, `dumas2017`, `christensen2017`, `geerligs2010`, `eby2015`, `flynn2011b`, `nikooyan2011mass`, `untaroiu2005`, `bonifasilista2005`, `pioletti1998`, `li2020-ipc`, `simo-laursen-1992`, `gast2015-optimization-integrator`, `holzapfel2000`.

`debernard2013` is registered as "not read" with unverified details; this round read it in full, so its entry should be updated with the row below. P5's proposed ids `wakeling-nigg-2001-jap` and `wakeling-nigg-2001-jb` map to `wakeling2001a` and `wakeling2001b` below. P5's `wood-bossak-zienkiewicz-1980`, `chung-hulbert-1993` and `newmark-1959` stand.

| Proposed id | Citation | DOI / URL | Licence | Read depth |
|---|---|---|---|---|
| `debernard2013` (update) | Debernard L, Leclerc GE, Robert L, Charleux F, Bensamoun SF (2013). In vivo characterization of the muscle viscoelasticity in passive and active conditions using multifrequency MR elastography. Journal of Musculoskeletal Research 16(2):1350008 | 10.1142/S0218957713500085; https://utc.hal.science/hal-03809974 | author version on HAL; journal copyright | full (HAL author version: abstract, methods 2.3, results 3.1–3.2) |
| `mooney2013` | Mooney K, Warner M, Stokes M (2013). Symmetry and within-session reliability of mechanical properties of biceps brachii muscles in healthy young adult males using the MyotonPRO device. Working Papers in the Health Sciences 1(3), University of Southampton, ISSN 2051-6266 | https://www.southampton.ac.uk/assets/centresresearch/documents/wphs/Symmetry%20and%20withinsession%20reliability.pdf | not stated (institutional working paper) | full |
| `klatt2009ismrm` | Klatt D, Hamhaber U, Papazoglou S, Rettig K, Nuzha H, Braun J, Sack I (2009). Multifrequency MR elastography on human thigh muscle in relaxation and in contraction. Proc. Intl. Soc. Mag. Reson. Med. 17:2499 | https://cds.ismrm.org/protected/09MProceedings/PDFfiles/02499.pdf | not stated | full (one-page abstract; α read from its Figure 2 axis range 0.24–0.29) |
| `wakeling2002` | Wakeling JM, Nigg BM, Rozitis AI (2002). Muscle activity damps the soft tissue resonance that occurs in response to pulsed and continuous vibrations. Journal of Applied Physiology 93(3):1093–1103 | 10.1152/japplphysiol.00142.2002 | journal copyright; author-posted copy (squarespace PDF of the published version) | full |
| `wakeling2001a` | Wakeling JM, Nigg BM (2001). Modification of soft tissue vibrations in the leg by muscular activity. Journal of Applied Physiology 90(2):412–420 | 10.1152/jappl.2001.90.2.412 | closed | abstract (publisher refused fetch) |
| `wakeling2001b` | Wakeling JM, Nigg BM (2001). Soft-tissue vibrations in the quadriceps measured with skin mounted transducers. Journal of Biomechanics 34(4):539–543 | 10.1016/S0021-9290(00)00203-7 | closed | abstract |
| `khassetarash2015` | Khassetarash A, Hassannejad R, Enders H, Ettefagh MM (2015). Damping and energy dissipation in soft tissue vibrations during running. Journal of Biomechanics 48(2):204–209 | 10.1016/j.jbiomech.2014.11.051 | closed | abstract |
| `boyer2006` | Boyer KA, Nigg BM (2006). Soft tissue vibrations within one soft tissue compartment. Journal of Biomechanics 39(4):645–651 | 10.1016/j.jbiomech.2005.01.027 | closed | abstract |
| `boyer2007` | Boyer KA, Nigg BM (2007). Changes in muscle activity in response to different impact forces affect soft tissue compartment mechanical properties. Journal of Biomechanical Engineering 129(4):594–602 | 10.1115/1.2746384 | closed | abstract |
| `boyer2005isb` | Boyer KA, Nigg BM (2005). Soft tissue compartment response to an unexpected surface change. ISB XXth Congress – ASB 29th Annual Meeting, abstract 998 | https://media.isbweb.org/images/conf/2005/abstracts/0998.pdf | not stated | full (2 pages) |
| `enders2014` | Enders H, von Tscharner V, Nigg BM (2014). The effects of preferred and non-preferred running strike patterns on tissue vibration properties. Journal of Science and Medicine in Sport 17(2):218–222 | 10.1016/j.jsams.2013.03.015 | closed | abstract |
| `martinez2019` | Martínez A, et al. (2019). Soft tissue vibration dynamics after an unexpected impact. Physiological Reports 7(2):e13990 | 10.14814/phy2.13990; PMC6339545 | CC BY | partial (Europe PMC XML: methods, damping definition, results text) |
| `vanloocke2008` | Van Loocke M, Lyons CG, Simms CK (2008). Viscoelastic properties of passive skeletal muscle in compression: stress-relaxation behaviour and constitutive modelling. Journal of Biomechanics 41(7):1555–1566 | 10.1016/j.jbiomech.2008.02.007; https://orbi.umons.ac.be/bitstream/20.500.12907/14219/1/ | author's personal copy (UMONS repository) | full (abstract, sections 3–4, Table 1; Table 2 numbers not extracted) |
| `gennisson2010` | Gennisson JL, Deffieux T, Macé E, Montaldo G, Fink M, Tanter M (2010). Viscoelastic and anisotropic mechanical properties of in vivo muscle tissue assessed by supersonic shear imaging. Ultrasound in Medicine & Biology 36(5):789–801 | 10.1016/j.ultrasmedbio.2010.02.013 | closed | record |
| `takaza2013` | Takaza M, Moerman KM, Simms CK (2013). Passive skeletal muscle response to impact loading: experimental testing and inverse modelling. J Mech Behav Biomed Mater 27:214–225 | 10.1016/j.jmbbm.2013.04.016 | closed | record |
| `wheatley2017` | Wheatley BB, Odegard GM, Kaufman KR, Haut Donahue TL (2017). A validated model of passive skeletal muscle to predict force and intramuscular pressure. Biomech Model Mechanobiol 16(3):1011–1022 | 10.1007/s10237-016-0869-z | closed | record |
| `bosboom2001` | Bosboom EMH, Hesselink MKC, Oomens CWJ, Bouten CVC, Drost MR, Baaijens FPT (2001). Passive transverse mechanical properties of skeletal muscle under in vivo compression. Journal of Biomechanics 34(10):1365–1368 | 10.1016/S0021-9290(01)00083-5 | closed | record |
| `maganaris2000` | Maganaris CN, Paul JP (2000). Hysteresis measurements in intact human tendon. Journal of Biomechanics 33(12):1723–1727 | 10.1016/S0021-9290(00)00130-5 | closed | record (hysteresis value not read) |
| `bennett1986` | Bennett MB, Ker RF, Dimery NJ, Alexander RMcN (1986). Mechanical properties of various mammalian tendons. Journal of Zoology 209(4):537–548 | 10.1111/j.1469-7998.1986.tb03609.x | closed | record |
| `nigg1999` | Nigg BM, Liu W (1999). The effect of muscle stiffness and damping on simulated impact force peaks during running. Journal of Biomechanics 32(8):849–856 | 10.1016/S0021-9290(99)00048-2 | closed | record |
| `schmitt2011` | Schmitt S, Günther M (2011). Human leg impact: energy dissipation of wobbling masses. Archive of Applied Mechanics 81(7):887–897 | 10.1007/s00419-010-0458-z | closed | record |
| `fung1981` | Fung YC (1981). Biomechanics: Mechanical Properties of Living Tissues. Springer (quasi-linear viscoelasticity) | ISBN 9780387904726 | closed | not read |
| `simo1987` | Simo JC (1987). On a fully three-dimensional finite-strain viscoelastic damage model: formulation and computational aspects. Computer Methods in Applied Mechanics and Engineering 60(2):153–173 | 10.1016/0045-7825(87)90107-1 | closed | record |
| `holzapfel1996` | Holzapfel GA (1996). On large strain viscoelasticity: continuum formulation and finite element applications to elastomeric structures. International Journal for Numerical Methods in Engineering 39(22):3903–3926 | 10.1002/(SICI)1097-0207(19961130)39:22<3903::AID-NME34>3.0.CO;2-C | closed | record |
| `reese-govindjee-1998` | Reese S, Govindjee S (1998). A theory of finite viscoelasticity and numerical aspects. International Journal of Solids and Structures 35(26–27):3455–3482 | 10.1016/S0020-7683(97)00217-5 | closed | record |
| `puso-weiss-1998` | Puso MA, Weiss JA (1998). Finite element implementation of anisotropic quasi-linear viscoelasticity using a discrete spectrum approximation. Journal of Biomechanical Engineering 120(1):62–70 | 10.1115/1.2834308 | closed | record |
| `ortiz-stainier-1999` | Ortiz M, Stainier L (1999). The variational formulation of viscoplastic constitutive updates. Computer Methods in Applied Mechanics and Engineering 171(3–4):419–444 | 10.1016/S0045-7825(98)00219-9 | closed | record |
| `brown2018-dissipative` | Brown GE, Overby M, Forootaninia Z, Narain R (2018). Accurate dissipative forces in optimization integrators. ACM Transactions on Graphics 37(6):282 | 10.1145/3272127.3275011 | closed | abstract |
| `hall2006-rayleigh` | Hall JF (2006). Problems encountered from the use (or misuse) of Rayleigh damping. Earthquake Engineering & Structural Dynamics 35(5):525–545 | 10.1002/eqe.541 | closed | record |
| `hilber-hughes-taylor-1977` | Hilber HM, Hughes TJR, Taylor RL (1977). Improved numerical dissipation for time integration algorithms in structural dynamics. Earthquake Engineering & Structural Dynamics 5(3):283–292 | 10.1002/eqe.4290050306 | closed | record |
| `kuhl-crisfield-1999` | Kuhl D, Crisfield MA (1999). Energy-conserving and decaying algorithms in non-linear structural dynamics. International Journal for Numerical Methods in Engineering 45(5):569–599 | 10.1002/(SICI)1097-0207(19990620)45:5<569::AID-NME595>3.0.CO;2-A | closed | record |
| `krenk2006` | Krenk S (2006). Energy conservation in Newmark based time integration algorithms. Computer Methods in Applied Mechanics and Engineering 195(44–47):6110–6124 | 10.1016/j.cma.2005.12.001; https://hal.science/hal-03282182 | HAL copy (refused to automated fetch) | record |
| `simo-tarnow-1992` | Simo JC, Tarnow N (1992). The discrete energy-momentum method. Conserving algorithms for nonlinear elastodynamics. ZAMP 43(5):757–792 | 10.1007/BF00913408 | closed | record |
| `gonzalez2000` | Gonzalez O (2000). Exact energy and momentum conserving algorithms for general models in nonlinear elasticity. Computer Methods in Applied Mechanics and Engineering 190(13–14):1763–1783 | 10.1016/S0045-7825(00)00189-4 | closed | record |
| `quispel-mclaren-2008` | Quispel GRW, McLaren DI (2008). A new class of energy-preserving numerical integration methods. Journal of Physics A 41(4):045206 | 10.1088/1751-8113/41/4/045206 (from memory, to check) | closed | not read |
| `kane2000-variational` | Kane C, Marsden JE, Ortiz M, West M (2000). Variational integrators and the Newmark algorithm for conservative and dissipative mechanical systems. International Journal for Numerical Methods in Engineering 49(10):1295–1325 | 10.1002/1097-0207(20001210)49:10<1295::AID-NME993>3.0.CO;2-W | closed | record |
| `kane1999-contact` | Kane C, Repetto EA, Ortiz M, Marsden JE (1999). Finite element analysis of nonsmooth contact. Computer Methods in Applied Mechanics and Engineering 180(1–2):1–26 | 10.1016/S0045-7825(99)00034-1 | closed | record |
| `laursen-chawla-1997` | Laursen TA, Chawla V (1997). Design of energy conserving algorithms for frictionless dynamic contact problems. International Journal for Numerical Methods in Engineering 40(5):863–886 | 10.1002/(SICI)1097-0207(19970315)40:5<863::AID-NME92>3.0.CO;2-V; https://hal.science/hal-01435617 | HAL copy (refused) | abstract |
| `laursen-love-2002` | Laursen TA, Love GR (2002). Improved implicit integrators for transient impact problems — geometric admissibility within the conserving framework. International Journal for Numerical Methods in Engineering 53(2):245–274 | 10.1002/nme.264 | closed | abstract |
| `armero-petocz-1998` | Armero F, Petőcz E (1998). Formulation and analysis of conserving algorithms for frictionless dynamic contact/impact problems. Computer Methods in Applied Mechanics and Engineering 158(3–4):269–300 | 10.1016/S0045-7825(97)00256-9; https://hal.science/hal-01435615 | HAL copy (refused) | record |
| `hauret-letallec-2006` | Hauret P, Le Tallec P (2006). Energy-controlling time integration methods for nonlinear elastodynamics and low-velocity impact. Computer Methods in Applied Mechanics and Engineering 195(37–40):4890–4916 | 10.1016/j.cma.2005.11.005; https://hal.science/hal-00111458 | HAL copy (refused) | record |
| `khenous2008` | Khenous HB, Laborde P, Renard Y (2008). Mass redistribution method for finite element contact problems in elastodynamics. European Journal of Mechanics A/Solids 27(5):918–932 | 10.1016/j.euromechsol.2008.01.001; HAL hal-00582045 | HAL copy (refused) | record |
| `mutungi-ranatunga-1996` | Mutungi G, Ranatunga KW (1996). The viscous, viscoelastic and elastic characteristics of resting fast and slow mammalian (rat) muscle fibres. Journal of Physiology 496(3):827–836 | 10.1113/jphysiol.1996.sp021730 | journal; free archive | abstract |
| `kawai2025-review` | Kawai M (2025). The elementary step that generates force and sinusoidal analysis in striated muscle fibers. Journal of Muscle Research and Cell Motility 46:83–118 | 10.1007/s10974-025-09693-z; PMC12271259 | open access (PMC) | partial (Tables 2–4 and section 5 searched in Europe PMC XML) |
| `hu2011-srs` | Hu X, Murray WM, Perreault EJ (2011). Muscle short-range stiffness can be used to estimate the endpoint stiffness of the human arm. Journal of Neurophysiology 105(4):1633–1641 | 10.1152/jn.00537.2010; PMC3075303 | free (PMC) | abstract |
| `kirsch1994` | Kirsch RF, Boskov D, Rymer WZ (1994). Muscle stiffness during transient and continuous movements of cat muscle: perturbation characteristics and physiological relevance. IEEE Transactions on Biomedical Engineering 41(8):758–770 | 10.1109/10.310091 | closed | abstract |
| `zhang-rymer-1997` | Zhang LQ, Rymer WZ (1997). Simultaneous and nonlinear identification of mechanical and reflex properties of human elbow joint muscles. IEEE Transactions on Biomedical Engineering 44(12):1192–1209 | 10.1109/10.649991 | closed | abstract |
| `ker1981` | Ker RF (1981). Dynamic tensile properties of the plantaris tendon of sheep (Ovis aries). Journal of Experimental Biology 93:283–302 | 10.1242/jeb.93.1.283 | free archive (JEB) | abstract |
| `nudel2019` | Nudel I, Hadas O, deBotton G (2019). Experimental study of muscle permeability under various loading conditions. Biomechanics and Modeling in Mechanobiology 18(4):1189–1195 | 10.1007/s10237-019-01138-0 | closed | abstract (via Ben-Gurion University research portal) |
| `wheatley2017-poro` | Wheatley BB, Odegard GM, Kaufman KR, Haut Donahue TL (2017). A case for poroelasticity in skeletal muscle finite element analysis: experiment and modeling. Computer Methods in Biomechanics and Biomedical Engineering 20(6):598–601 | 10.1080/10255842.2016.1268132; PMC5580854 | author manuscript in PMC (not retrievable here) | abstract |
| `lavigne2022` | Lavigne T, Sciumè G, Laporte S, Pillet H, Urcun S, Wheatley B, Rohan PY (2022). Numerical investigation of the time-dependent stress–strain mechanical behaviour of skeletal muscle tissue in the context of pressure ulcer prevention. Clinical Biomechanics 93:105592 | 10.1016/j.clinbiomech.2022.105592 | closed | abstract |
| `wheatley2025-biphasic` | Wheatley BB, Bhuiyan MU, Lorza SS, Moerman KM, Rohan PY (2025). A biphasic microstructural model of skeletal muscle to study structure–function mechanisms under multiaxial tensile and compressive conditions. Acta Biomaterialia 205:491–504 | 10.1016/j.actbio.2025.08.049 | closed | abstract |
| `pavan2014` | Pavan PG, Pachera P, Stecco C, Natali AN (2014). Constitutive modeling of time-dependent response of human plantar aponeurosis. Computational and Mathematical Methods in Medicine 2014:530242 | 10.1155/2014/530242; PMC3950543 | open access | abstract (about 40 % relaxation over 240 s, independent of strain; lead) |
| `deuflhard2008` | Deuflhard P, Krause R, Ertel S (2008). A contact-stabilized Newmark method for dynamical contact problems. International Journal for Numerical Methods in Engineering 73(9):1274–1290 | 10.1002/nme.2119 | closed | abstract |

## 10. Proposals for the book, labs and Lean

### 10.1 Book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **Why a wobble dies: damping in soft tissue** | Loss tangent, damping ratio and log decrement as one quantity. What MRE, Myoton and impact studies measure. Constant-loss tissue against Kelvin–Voigt's loss ∝ frequency. Why Rayleigh damping is not physics | `tissue/fibre-speed.md` (rate-dependent stress as a step potential); P5's inertia section |
| **A stiffness that depends on how fast you ask** | A damped material stiffens with frequency; elastography and slow loading see different moduli; which one the model uses | `tissue` chapters' elastography sources (`eby2015`) |
| **Energy is the referee** | The ledger: work in = Δ(K + stored) + dissipation. Numerical against physical dissipation; why the trapezoidal rule failed with in-step contact updates | `solving/stiff-steps.md`, P5's inertia material |
| **A step that keeps energy and is still a minimisation** | The AVF incremental potential; contact as a fixed potential within a step; booking contact updates | `tissue/equilibrium.md` (incremental potential), `tissue/contact.md` |

### 10.2 Labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| **wobble-decay** | A 1-D chain or a 4 × 4 × 8 brick block. Choose integrator (BE, Bossak, trapezoidal, AVF), Δt, and Voigt η or tan δ; tap it | BE's decay changes with Δt and the material's does not; overlays for the Myoton (1.06) and MRE (tan δ 0.4) bands | about 100–400 unknowns, a few hundred steps |
| **voigt-vs-prony** | Plot G′ and tan δ against frequency for Voigt, springpot and a 4-term Prony; drag the Prony weights | Constant loss needs several time constants; the modulus rises with frequency | analytic, instant |
| **energy-ledger** | A block dropped on a table with penalty or lagged-AL contact; toggle in-step updates | The bar chart of K, stored, dissipated and "unbooked" energy; the in-step updates pump energy into the trapezoidal run | 2-D, about 300 unknowns |
| **rigid-spin** | Spin a block with Green-strain Voigt or with Rayleigh damping | Rayleigh brakes a rigid rotation; the objective law does not | 2-D, about 200 unknowns |

### 10.3 Lean statements

What can honestly be proved:
1. **AVF conserves energy (one coordinate).** For differentiable E on ℝ, if `(x₁ − x₀)/h = (v₀ + v₁)/2` and `(v₁ − v₀)/h = −∫₀¹ E′(x₀ + s(x₁ − x₀)) ds`, then `v₁²/2 + E(x₁) = v₀²/2 + E(x₀)`. This uses the fundamental theorem of calculus along the segment (Mathlib `intervalIntegral.integral_deriv_eq_sub` after the change of variable).
2. **The AVF step is the stationarity of Π_AVF**, one coordinate, for C¹ E: the derivative of `F(Δ) = ∫₀¹ (E(x₀ + sΔ) − E(x₀))/s ds` is `∫₀¹ E′(x₀ + sΔ) ds`. This needs differentiation under the integral; it is harder, but feasible for C¹ E on a compact interval.
3. **Green-strain damping ignores rigid rotation.** If `QᵀQ = I`, then `(QF)ᵀ(QF) = FᵀF`, so E and ΔE, and hence the dissipation term, are unchanged. This is pure matrix algebra.
4. **Viscous energy identity (oscillator).** For `m(v₁ − v₀)/h = −k x̄ − c v̄` with trapezoidal averages, the energy change is `−c h v̄²` exactly. With backward Euler the loss exceeds `c h v₁²` by the numerical term `m(v₁ − v₀)²/2 + k(x₁ − x₀)²/2`.
5. **Conversions.** `ζ = δ/√(4π² + δ²)` inverts `δ = 2πζ/√(1 − ζ²)` for 0 ≤ ζ < 1. This is algebra.

What must be tested instead:
- conservation for the 3-D hyperelastic and contact energies under Gauss quadrature in s;
- the sizes of numerical against viscous dissipation on the arm;
- the damping law's agreement with tissue data;
- the convergence of lagged multipliers over steps;
- the claim that a tensed muscle keeps its tan δ (an empirical question).

## 11. Owner decisions

1. **Adopt a tissue damping law, as a toggle?** Recommended: Green-strain-rate Kelvin–Voigt on the isochoric matrix, η = 21–31 Pa·s (ζ 0.17–0.25 at 13.4 Hz), muscle and fat alike. The Prony series comes later.
2. **Which frequency is μ for?** The model's μ = 5.23 kPa is an elastography value. A physically damped tissue is about 1.8 times stiffer at 13 Hz than quasi-statically (tan δ 0.35). Options:
   - (a) keep μ as the quasi-static value; the wobble frequency rises by about 1.36;
   - (b) treat μ as the high-frequency value; the quasi-static tissue softens to about 1.5–2 kPa;
   - (c) defer, with stage 1 (Voigt), which keeps the static μ.

   Recommendation: (c) now. Then read the shear-wave frequency band of `eby2015`'s machine, and find quasi-static in vivo stiffness data for the relaxed biceps.
3. **Lagged contact.** Freeze multipliers and held planes within each dynamic step and book each update. This is needed for any energy statement and for the trapezoidal or AVF rules. It changes the curl's path within I46-size tolerances (judgement; not run).
4. **Working integrator.** Recommended: Bossak ρ∞ = 0.5 with the damping law; backward Euler only as a labelled fallback; AVF as the verification integrator.
5. **Validation data to seek.**
   - The Wakeling & Nigg 2001 full text (library access).
   - Khassetarash 2015's damping ratios.
   - The Myoton probe's moving mass.
   - Any upper-arm impulse decay with EMG-confirmed relaxation.
   - Contracted biceps Myoton decrement (several studies exist; not read).
