# R14d: tendon and aponeurosis viscoelasticity, along and across the fibres

Research round R14, topic d, 2026-11-17. Base commit `5f0b1479`.

The question comes from P9 (`p9-tissue-damping.md`). P9 damps tendon only in its ground substance: a Kelvin–Voigt viscosity on the shape-changing part, sized from `ker1981`'s loss tangent of 0.045. Damping along the fibres is not modelled. The owner said: if real tendons damp along their fibres, model it.

This round answers that question with the literature, recommends a law and its parameters, and proposes tests. It builds nothing. No code, book, plan, issue, ledger or registry file was changed, and no cargo was run.

**Labels.** As in R10a and R13b:
- **full**: the methods and the parts the numbers come from were read.
- **partial**: the full text was searched for the named items; the rest was not read.
- **abstract**: only the abstract was read. Its numbers are leads, not model inputs.
- **record**: only the bibliographic record was checked.
- **not read**: the content is known from citing literature or general knowledge and must be checked before use.

"Computed here" marks this round's arithmetic. The scratch script is `calc2.py` in the session scratchpad; its formulas are written out where they are used. **(judgement)** marks a reading that no single source states. Registry ids are used where they exist; new ids are proposed in section 15.

**Failures to report.**
- **Ker 1981 is still abstract-only.** The JEB full text went to a paywall page, and the guessed PDF path returned 404. That leaves the best in-band tendon figure (7 % loss, 0.22–11 Hz) without its methods: n, temperature and strain amplitude are unknown.
- **No viscoelastic measurement of any distal arm tendon was found.** That covers the distal biceps, triceps and the forearm tendons, in vivo or ex vivo. The nearest are:
  - human long head of biceps tendon QLV fits, from arthroplasty patients (`kurdziel2015`, abstract, values not given);
  - human flexor digitorum profundus creep, as power laws (`goldstein1987`, abstract, no numbers).
- **No in vivo hysteresis of any arm tendon or aponeurosis was found.** The only elbow-flexor ultrasound tendon study reports compliance, not hysteresis (Ohta et al. 2004, Japanese journal, search snippet only).
- **These full texts could not be fetched:**
  - Bonifasi-Lista 2005, the human ligament loss along, across and in shear: abstract only;
  - Lujan 2009, human MCL dynamic phase (the APS site returned 403; PMC gave only the abstract);
  - Woo 1987 and Lam 1990 on temperature (Lam 1990 was not even found in PubMed);
  - Pekedis 2025, human Achilles phase angle against frequency;
  - Lichtwark & Wilson 2005 (the JEB page served a different article).
- **No human tendon complex modulus in 10–30 Hz was found.** Above 11 Hz, all along-fibre numbers below are extrapolations.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §9.1, tendon slow relaxation (Huang at 37 and 22 °C) | 37–53 % lost | 53–63 % lost (37 % is the stress left at 37 °C) | `tools/research/r14/r14d_tendon_viscoelasticity.py` |
| summary 2 and §4, brum2014 tan δ at 500 Hz | 0.008–0.027 (summary 0.01–0.03) | 0.003–0.027 (η 1.7 Pa·s with μ 1537 kPa) | `tools/research/r14/r14d_tendon_viscoelasticity.py` |
| §3.2, extra phase of a 4 ms delay from 0.1 to 1 Hz | 1.4° | 1.3° (1.4° needs 4.3 ms) | `tools/research/r14/r14d_tendon_viscoelasticity.py` |
| rounding: Huang 37 °C at 1 Hz; 37/22 °C ratio; summary weights; 1 − 1/1.13; T5 at 0.05 | 0.107; 1.19; 0.066, 0.028; 11 %; 1.087 | 0.106; 1.20; 0.065, 0.027; 11.5 %; 1.088 | `tools/research/r14/r14d_tendon_viscoelasticity.py` |

## 1. Summary

1. **Tendons do damp along their fibres.** The measured loss along the fibres is about 5–10 % of the energy per load–unload cycle in vitro: the loss tangent is about 0.03–0.07. It is roughly independent of frequency from 0.1 to 11 Hz.
   - **Sources:** `ker1981` (7 %, sheep, 0.22–11 Hz, abstract); `bennett1986` (6–11 %); `pollock1994` (H = 8.89 M_b^−0.03 % across 18 species, so 7.8 % at 70 kg, computed here, abstract); `peltonen2013` (5 ± 2 % SE in vivo, human Achilles, careful synchronisation, full).
   - So the owner's condition is met: along-fibre damping is real and should be modelled.
2. **Matrix damping (across fibres and in shear) is about the same loss tangent as along the fibres.** In human MCL, the phase angle did not differ between longitudinal tension, transverse tension and along-fibre shear, and it rose with frequency (`bonifasilista2005`, abstract).
   - The transverse tensile moduli of sheep tendon are rate-independent at quasi-static rates (`lynch2003`, abstract).
   - In vivo shear-wave dispersion across Achilles fibres gives a viscosity of 1.7–4 Pa·s against moduli of 473–1537 kPa: tan δ about 0.01–0.03 near 500 Hz (computed here, `brum2014`, abstract).
   - P9's 0.045 on the tendon matrix is therefore consistent with the evidence and can stay.
3. **In vivo hysteresis values of 18–35 % are mostly measurement artefact.** These come from ultrasound of the tibialis anterior, gastrocnemius and Achilles (`maganaris2000`, `maganaris2002`, `kubo2002scand`, `lichtwark2005`).
   - With careful time alignment, the same group measured 5 ± 2 % (SE), with individual values from −7 to 21 % (`peltonen2013`, full).
   - The authors show that a one-frame desynchronisation at 100 Hz over a 1 s cycle shifts hysteresis by about 10 %.
   - **(judgement)** In vivo figures are upper bounds, not model inputs.
4. **The composite along-fibre loss tangent is 0.045, range 0.03–0.09**, flat over 0.1–30 Hz. It is the same number P9 already uses for the matrix (section 9 gives the reasoning). Over this round's frequency band, the ex vivo phase data agree with the energy data:
   - a QLV refit of human supraspinatus tendon gives 0.07–0.11 at 37 °C (`huang2009`, full; extrapolated to the band, computed here);
   - bovine patellar tendon phase gives 0.066–0.091 at 0.1–1 Hz. Its modulus rises only 4 % per decade, which implies 0.027–0.030 (`ristaniemi2018`, full; Kramers–Kronig estimate computed here). The gap could be instrument phase lag.
5. **Aponeurosis has almost no data in the band.**
   - Porcine triceps aponeurosis Prony terms (`grega2020`, full) give tan δ of 0.25 at 0.1 Hz, 0.12 at 1 Hz and 0.009 at 13.4 Hz. The test cannot see τ < 0.5 s (computed here).
   - Embalmed elderly human calf aponeurosis has 34 % hysteresis along and 54 % across (`shan2019`, full). Embalming and the slow rate make these unusable as inputs.
   - In vivo "tendon structures" (tendon plus aponeurosis) give 11–22 % (Kubo papers, abstracts).
   - **(judgement)** Use the tendon values for aponeurosis until better data exist, and flag it as a gap.
6. **Mechanisms.**
   - Fibre and fibril sliding dominates stress relaxation (`gupta2010`, abstract).
   - Collagen fibrils are themselves viscoelastic (`shen2011`; `svensson2010`, human, abstract).
   - Glycosaminoglycans do not matter (`fessel2009`; `lujan2009`, human MCL; abstracts).
   - Water matters for rate sensitivity (`haut1997`, human patellar tendon, abstract).
   - The interfascicular matrix is more lossy than fascicles (`thorpe2015`, equine, partial).
   - Relaxation rate depends on strain, so QLV is only approximate (`duenwald2009`, `hingorani2004`, abstracts).
7. **Temperature: the sign is not settled.**
   - Human supraspinatus QLV C rises from 0.093 at 22 °C to 0.143 at 37 °C (`huang2009`, full). That is a loss tangent about 1.2 times higher at 10 Hz (computed here).
   - Canine MCL hysteresis *fell* with temperature from 2 to 37 °C (`woo1987`, abstract).
   - **(judgement)** No temperature correction. Carry ±30 %.
8. **Recommended law.** A fibre-direction generalised Maxwell (Prony) branch on the tendon fibre's elastic stress, in the discrete-spectrum QLV form (`puso-weiss-1998`, record).
   - Five branches with τ = 1 ms to 10 s and weights 0.073, 0.066, 0.061, 0.061, 0.028 give tan δ 0.047–0.053 flat over 0.1–30 Hz (computed here).
   - It fits Kenoma's "each step is one Newton minimisation" structure. It needs 5 scalars per fibre Gauss point, against P9's 18.
   - A Kelvin–Voigt viscosity along the fibre is the cheap fallback. Its loss is proportional to frequency, so it is right at one frequency only.

**Plain terms used above.**
- *Loss tangent (tan δ)*: the ratio of the energy a material loses to the energy it stores in one cycle of vibration, divided by 2π.
- *Hysteresis*: the fraction of the energy put in during loading that is not returned during unloading.
- *Stress relaxation*: the fall in force while a stretch is held.
- *Creep*: the slow lengthening under a held force.
- *QLV (quasi-linear viscoelasticity)*: Fung's law, in which the elastic force–stretch curve is multiplied by a relaxation function of time.
- *Prony series*: a relaxation function written as a sum of decaying exponentials, each with its own time constant τ.
- *Kelvin–Voigt*: a spring in parallel with a dashpot; its loss grows in proportion to frequency.
- *Aponeurosis*: the flat tendon sheet on a muscle's surface or inside it, onto which fibres attach.
- *Kramers–Kronig*: the rule that ties loss to how stiffness changes with frequency, so a material that loses energy must stiffen as it is driven faster.

## 2. What the model does now

| Item | Value | Where |
|---|---|---|
| Tendon fibre law | 1-D tendon curve per fibre; stress = `reference_stress` (F₀/area) × the curve's normalised force; zero below slack | `crates/biomech/src/tissue/fibre.rs` (`TendonFibre`) |
| Tendon matrix (ground substance) | μ = 50 kPa, κ = 100 MPa, both **assumed** from `blemker2005` (aponeurosis and fascia values, "chosen within a physiological range") | `models/arm/tissue-spec.toml` |
| Tendon matrix damping (P9) | Kelvin–Voigt on dev(d), η = 0.045 × 50 kPa / (2π × 13.4 Hz) = **26.7 Pa·s** (computed here) | `biomech_arm::tissue_damping` (`TENDON_LOSS_TANGENT`, `TUNING_FREQUENCY`) |
| Tendon fibre damping | none | — |
| Aponeurosis | modelled as tendon regions (origin, insertion, internal); no separate material | `tissue/regions.rs` |

**What along-fibre damping would change (rough, computed here).**
- **Energy stored in one tendon.** BIClong has F₀ ≈ 624 N and tendon slack length 0.215 m (`arm.json`). With a Thelen-type toe region (F_toe = 0.33 F₀ at strain 0.0298 for a strain of 0.049 at F₀), the tendon stores about F₀ L_s × 0.00276 ≈ **0.37 J** at a third of F₀.
- **Energy lost per load–unload cycle.** At tan δ 0.045 the hysteresis is about 7 %, so roughly 0.026 J per cycle in that tendon. Over all elbow flexors it is perhaps 0.1 J per curl.
- **Comparison.** P9's fast curl had 13.4 J of fibre work and 0.43 J of viscous dissipation in the muscle matrix. So tendon fibre damping is small in the energy account (under 1 % of fibre work), but not negligible next to the matrix term (about 20 % of it).
- **Where it matters more (judgement).** In the stop and rebound after a fast movement, and in small oscillations about a held posture. There the tendon's series compliance takes part in the 3–12 Hz modes of the forearm on its muscles.

## 3. Along the fibres: measurements

### 3.1 Energy loss per cycle (hysteresis) and loss tangent

Conversion used throughout (computed here, as in r13b): a linear viscoelastic material cycled from zero to a peak and back loses π E″ ε_a² per cycle against a loading work of 2 E′ ε_a². So **h = (π/2) tan δ** and **tan δ = 0.637 h**.

| Source | Tissue, subjects | Method, rate, temperature | Hysteresis h | tan δ (computed here) | Read |
|---|---|---|---|---|---|
| `ker1981` | sheep plantaris tendon (n not read) | dynamic tensile oscillation, 0–~1 kN, **0.22–11 Hz**; temperature not read; tangent modulus 1.65 GPa, "independent of frequency" | ≈ 7 % | 0.045 | abstract |
| `bennett1986` | various mammalian leg and tail tendons | in vitro cycling | 6–11 % | 0.038–0.070 | abstract (registry) |
| `pollock1994` | digital flexor, ankle extensor and digital extensor tendons of 18 species, 0.5–545 kg | in vitro cyclic tension | H = 8.89 M_b^−0.03 %, so 7.8 % at 70 kg (computed here). No difference between spring-like and positional tendons | 0.050 | abstract |
| `shadwick1990` | pig digital flexor and extensor | in vitro | mature flexors have about half the extensors' loss (values not in abstract); newborn tendons lose more | — | abstract |
| `peltonen2013` | **human Achilles in vivo**, 14 (10 M, 4 F), 36 ± 13 y, life-long active | ankle dynamometer, motion-capture-assisted ultrasound; loading 0.589 s and unloading 0.588 s (about 0.85 Hz equivalent); 10–80 % MVC | **5 ± 2 % (SE)**, range −7 to 21 % | 0.032 | **full** |
| `maganaris2000` | human tibialis anterior in vivo, 6 men | electrical stimulation, ultrasound | 19 % | 0.12 | abstract |
| `maganaris2002` | human gastrocnemius tendon in vivo, 6 men | voluntary contraction | 18 ± 3 % | 0.11 | abstract (registry) |
| `lichtwark2005` | human Achilles in vivo, 10 men | one-legged hopping | IQR 17–35 % (Peltonen quotes the range 15–39 %) | 0.11–0.22 | abstract |
| `kubo2002scand` | human MG tendon + **aponeurosis** in vivo, n = 19 | ramp isometric plantar flexion | 22.2 ± 8.8 % (9.7–37.2) | 0.14 | abstract |
| `kubo2003` | same structure; 16 men, 13 women | same | men 18.7 % (SD cut off in the record), women 11.1 ± 5.9 % | 0.12 / 0.071 | abstract |
| `kubo2002jap` | same structure; 8 men | same; before and after 3 weeks of stretching | 19.9 ± 11.7 → 12.5 ± 9.5 % | 0.13 → 0.080 | abstract |
| `kouno2021` | VL and MG tendon structures in vivo | ramp against ballistic contractions | hysteresis higher in ballistic | — | abstract |

**Reading.**
- In vitro and the carefully synchronised in vivo study agree on 5–10 %.
- The other in vivo values are 2–4 times higher. `peltonen2013` (full) gives three reasons:
  1. signal desynchronisation: one frame at 100 Hz over a 1 s cycle moves hysteresis by about 10 %;
  2. synergists stretching the Achilles unevenly;
  3. rejecting negative values, which biases the mean upward.
- The Kubo "tendon structures" figures also include aponeurosis, and the force there is an estimate.
- **(judgement)** Treat 18–35 % as upper bounds that include artefact. The stretching-training effect (20 → 12.5 %) shows the in vivo index responds to something real, but not how much of it is material loss.

### 3.2 Frequency dependence

| Source | Tissue | Frequencies | Result | Read |
|---|---|---|---|---|
| `ker1981` | sheep plantaris | 0.22–11 Hz | modulus and loss "independent of frequency" (abstract wording; the loss is given as one figure) | abstract |
| `ristaniemi2018` | **bovine** patellar tendon, n = 10; also ACL, LCL, MCL, PCL | 0.1, 0.5, 1 Hz at 8 % strain ± 0.5 %, after 30 min relaxation; PBS, temperature not stated in the text read (the preparation thawed at room temperature) | phase difference (read by eye from Fig. 2): **3.8 ± 0.8°, 4.4 ± 0.5°, 5.2 ± 1.0°**, so tan δ 0.066, 0.077, 0.091 (computed here). Dynamic modulus (Table 1): 115.8 ± 93.0, 119.4 ± 97.2, 120.5 ± 99.1 MPa | full (accepted manuscript, CC BY-NC-ND) |
| `bonifasilista2005` | human MCL | sinusoidal oscillations at three strain levels (frequencies not read) | phase rises significantly with frequency; dynamic stiffness rises modestly; **no effect of test mode** (along, across, shear) on phase | abstract (registry) |
| `pekedis2025` | human Achilles, amputation specimens, diabetic and not | cyclic loading at several frequencies | phase angle rises with frequency; midsubstance dissipates more | abstract |
| `lujan2009` | human MCL | dynamic tests (frequencies not read) | phase shift and dynamic modulus reported; GAG removal had no effect | abstract |

**A consistency check (computed here).**
- For a material whose loss tangent is constant, the storage modulus must rise with frequency as ω^n, with tan δ = tan(πn/2).
- Ristaniemi's patellar tendon modulus rose by a factor 1.040 per decade (0.1 → 1 Hz), so n = 0.0172 and the implied tan δ is **0.027**. From 0.1 → 0.5 Hz it implies 0.030.
- The measured phase (0.066–0.091) is 2–3 times larger and rises with frequency.
- A fixed time delay of about 4 ms between the force and displacement channels would add 1.4° between 0.1 and 1 Hz. That is exactly the rise seen.
- **(judgement)** Some of the measured phase is probably instrument lag. The tendon's own loss is between 0.03 and 0.07.
- The same rule says that Ker's tan δ of 0.045 should come with a modulus rise of about 7 % per decade, about 12 % over 0.22–11 Hz. Ker calls the modulus independent of frequency. Either his precision could not see 12 %, or the loss is lower at one end. The abstract cannot say which.

### 3.3 Stress relaxation and creep (slow time scales)

| Source | Tissue, subjects | Protocol | Result | Read |
|---|---|---|---|---|
| `huang2009` | **human supraspinatus tendon**, posterior strips 1.5 × 6.5 × 20 mm; Group I 62 ± 9 y (n 6), Group II 65 ± 19 y (n 6); sex not given | saline with enzyme inhibitors, ±1 °C; 20 cycles 0–5 % at 0.01 s⁻¹ preconditioning; ramp to 5 % at 0.01 s⁻¹; 30 min hold; temperatures in sequence 37/27/17 or 42/32/22 °C | QLV (Table 1, mean ± as printed): C 0.089, 0.093, 0.107, 0.112, **0.143**, 0.165 at 17, 22, 27, 32, **37**, 42 °C; τ₁ 1.75–2.52 ms; τ₂ 330–426 s; A 0.21–0.32 MPa, B 23.4–31.0, no temperature effect on A or B. Fit printed as "C = 0.0021·e^(0.089T + 0.08)"; only **C = 0.0021 e^{0.089 T} + 0.08** (T in °C) reproduces Table 1 (computed here) | **full** (PMC author manuscript, via WebFetch) |
| `johnson1994` | **human patellar tendon**, central third; 15 aged 29–50 y, 15 aged 64–93 y | preconditioning, stress relaxation 15 min, cyclic stress relaxation, failure | stress fell **46 ± 9 %** (younger) and 50 ± 6 % (older) in 15 min; QLV fitted (constants not in abstract); modulus 660 ± 266 and 504 ± 222 MPa | abstract |
| `pavan2014` | human plantar aponeurosis, donors 67–78 y | relaxation at 4, 6, 8 % for 240 s | about 40 %, independent of strain; transversely isotropic visco-hyperelastic fit | abstract (r13b lead) |
| `goldstein1987` | human FDP, 25 tendons from 12 hands, both sexes | step stress and cyclic loads in intact hands | elastic response a power of stress; viscous response a power of time; strain accumulates under physiological loading | abstract |
| `duenwald2009` | porcine digital flexor tendon | relaxation at 1–6 % strain; recovery | relaxation *rate* rises with strain (not QLV); recovery incomplete against QLV and nonlinear superposition | abstract |
| `hingorani2004` | rabbit MCL, 30 from 15 animals | relaxation and creep to ≈ 5 % and 55 MPa | relaxation rate *falls* with strain; creep rate falls with stress | abstract |
| `kurdziel2015` | **human long head of biceps tendon**, intra-articular part, arthroplasty patients, n 18 per group | relaxation and failure; QLV and structural fits | no difference with rotator-cuff state; values not in abstract; tissue degenerate | abstract |

**What QLV implies in the band (computed here).** Fung's box spectrum, with relaxation weight C spread evenly over ln τ from τ₁ to τ₂, gives:

```text
G″/G∞ = C [arctan(ωτ₂) − arctan(ωτ₁)]
G′/G∞ = 1 + (C/2) ln[(1 + ω²τ₂²)/(1 + ω²τ₁²)]
tan δ = G″/G′
```

With Huang's Table 1:

| T | tan δ at 0.1 Hz | at 1 Hz | at 10 Hz | at 30 Hz | stress left at 100 s | at 1800 s |
|---|---|---|---|---|---|---|
| 22 °C | 0.097 | 0.085 | 0.071 | 0.058 | 0.51 | 0.47 |
| 37 °C | 0.127 | 0.107 | 0.084 | 0.065 | 0.42 | 0.37 |

**Caveat.** A 5 s ramp cannot resolve τ₁ ≈ 2 ms (`abramowitch2004`, abstract: τ₁ shifts by an order of magnitude depending on the ramp treatment). The in-band numbers are an extrapolation of the box shape, not a measurement. They are the upper end of the composite.

## 4. Across the fibres and in shear (the matrix)

| Source | Tissue | Measure | Result | Read |
|---|---|---|---|---|
| `bonifasilista2005` | human MCL | phase in longitudinal tension, transverse tension and along-fibre shear | no effect of test type on phase; at least two relaxation times in every mode; 60–80 % of initial stress left at 1000 s | abstract |
| `weiss2002` | human MCL, along-fibre shear | relaxation; rates 1.3–130 %/s | peak load fell > 40 % in 30 min; **rate-independent** across 1.3–130 %/s | abstract (registry) |
| `lynch2003` | sheep flexor tendon, along (n 24) and across (n 22) | incremental relaxation against constant rate | transverse moduli E₂ 0.055 (toe) and 0.157 MPa (linear), about 1/100 of along; **transverse properties not rate-dependent**; along-fibre linear modulus is rate-dependent | abstract |
| `brum2014` | human Achilles in vivo, 10 tendons | shear-wave dispersion along and across fibres, viscoelastic plate in fluid | along: dispersion explained by guided-wave geometry, not viscosity; across: elasticity 473–1537 kPa, viscosity **1.7–4 Pa·s**, so tan δ ≈ 0.008–0.027 at 500 Hz (computed here) | abstract |
| `cortes2015` | human Achilles in vivo, n 7, 18–48 y | continuous shear-wave elastography, 200–600 Hz, isotropic Voigt fit | μ₁ 71.7 ± 49.2 kPa, μ₂ 64.6 ± 13.3 Pa·s. As a Voigt model that is tan δ 1.1–3.4 (computed here), which is not physical for tendon. The fit lumps guided-wave dispersion into viscosity (Brum's point) | partial |

**Reading (judgement).**
- In ligament, the matrix-dominated modes (across and in shear) dissipate with about the same phase as the fibre mode.
- Transverse tension in tendon is close to rate-independent at slow rates.
- In vivo transverse shear loss near 500 Hz is about 0.01–0.03.
- A single loss tangent of about 0.045 on the tendon's isochoric matrix (P9) is consistent with all three, within their spread.
- The open question is the matrix *modulus*, not its loss tangent. P9's μ = 50 kPa is an assumption (`blemker2005`). Sheep transverse moduli (0.05–0.16 MPa, so μ about 20–50 kPa if incompressible) support it. In vivo shear-wave moduli of hundreds of kPa measure along-fibre shear, which the fibre term carries in the model.

## 5. Aponeurosis

| Source | Tissue, subjects | Result | Read |
|---|---|---|---|
| `grega2020` | porcine triceps brachii aponeurosis, 20 samples from 4 shoulders, 2 relaxation steps of 1–2 %, 300 s | normalised Prony g 0.423, 0.130, 0.098 at τ 0.551, 8.86, 100 s; relaxation nearly independent of strain. As a complex modulus (computed here): tan δ 0.18 at 0.01 Hz, **0.25 at 0.1 Hz**, 0.12 at 1 Hz, **0.009 at 13.4 Hz** | full (registry; CSV row exists) |
| `shan2019` | human triceps surae aponeuroses, 13 formalin-embalmed donors (6 M, 7 F; 82.2 ± 10.1 y), uniaxial cycles at 25 mm/min, third cycle | MG posterior region, middle site: hysteresis **33.9 ± 9.9 % along, 54.0 ± 17.8 % across** (transverse larger at most sites) | full (registry; CSV row exists) |
| `pavan2014` | human plantar aponeurosis, 67–78 y | about 40 % relaxation in 240 s | abstract |
| Kubo papers | human MG tendon + aponeurosis in vivo | 11–22 % (section 3.1) | abstract |
| `azizi2009` (registry as `azizi2009biax`) | turkey gastrocnemius aponeurosis | biaxial strain, variable stiffness; no loss figure used | — |

**Reading (judgement).**
- Grega's porcine aponeurosis loses a great deal at 0.1–1 Hz: tan δ 0.12–0.25 if the Prony fit holds there. That is 3–5 times tendon.
- Shan's embalmed tissue loses more again, but formalin cross-links collagen and changes its viscoelasticity. Both tests are slow.
- The likely truth is that aponeurosis behaves like tendon along its fibres at physiological rates, and like a lossier sheet across them. **No measurement in 1–30 Hz exists.**
- Stage 1 should give aponeurosis regions the tendon law (tan δ 0.045 along and in the matrix).
- The porcine Prony set is the slow-time option for aponeurosis if long holds matter.

## 6. Mechanisms

| Mechanism | Evidence | Size and time scale | Read |
|---|---|---|---|
| Sliding between fibres and fibrils (interfibrillar shear) | Synchrotron X-ray plus imaging of rat tail tendon during relaxation: fibre sliding was "clearly the largest contributor to relaxation"; fibril strain relaxes too; two-stage exponential kinetics; fitted by a Voigt fibril in series with two Maxwell elements (`gupta2010`) | seconds to hundreds of seconds | abstract |
| The collagen fibril itself | Isolated sea-cucumber fibrils: Maxwell–Wiechert τ **7 ± 2 s** and **102 ± 5 s**, E 123 ± 46 MPa; faster than tissue relaxation, so the authors credit the non-collagenous matrix for tissue relaxation (`shen2011`). Two human patellar-tendon fibrils (AFM, PBS): viscous stress linear in strain, rising with strain rate as a power 0.24 and 0.17 (`svensson2010`) | seconds; power-law rate dependence | abstract |
| Proteoglycans and glycosaminoglycans | 93 % GAG removal in rat tail fascicles left storage modulus unchanged at 0.05–5 %/s; loss modulus +19 % at one rate only (`fessel2009`). 83 % removal in **human MCL**: no effect on relaxation, dynamic modulus or phase beyond the control's own change (`lujan2009`) | none | abstract |
| Water | Human patellar tendon relaxed faster and was stiffer at 50 %/s in hypotonic (swollen) than hypertonic baths (`haut1997`). In human MCL a 10 % difference in water content had a minor effect (`lujan2009`) | modulates rate sensitivity | abstract |
| Interfascicular matrix (IFM) | Equine SDFT and CDET: 10 preconditioning cycles at 1 Hz; IFM hysteresis 8–13 points above fascicles; total over 10 cycles 36–58 % (Table 1, not per cycle); IFM less lossy in the energy-storing SDFT (`thorpe2015`). IFM sliding enables extension (`thorpe2012`) | per-cycle loss not given | partial / abstract |
| Fibre recruitment (crimp) | Recruitment plus fibril creep plus a viscoelastic matrix reproduces strain-dependent relaxation and cyclic loading of rat tail fascicles with one parameter set (`shearer2020`) | — | abstract |
| Heat | Ker: the temperature rise during oscillation matched the measured power loss (`ker1981`). Equine SDFT core reached 43–45 °C in a gallop, 5.4 °C above the surface (`wilson1994`) | confirms the loss is real dissipation | abstract |

**Reading (judgement).**
- The fast, in-band loss (milliseconds to a second) and the slow relaxation (seconds to minutes) probably have different sources, as `bonifasilista2005` suggests.
- The slow part is mainly fibril and fibre sliding through the matrix, plus fibril creep.
- For the fast part no study isolates the source. Collagen's own molecular friction and water flow at the fibril scale are both candidates.
- For the model this means two things:
  1. The along-fibre loss belongs to the fibre term, because it is the fibre load path that slides and dissipates. It cannot be put on the isotropic matrix: the matrix carries 1/100 of the fibre stress.
  2. A Prony series fitted only to slow relaxation (Grega, Huang's τ₂) cannot be trusted in the band.

## 7. Temperature, hydration, preconditioning and storage

| Factor | Evidence | Size | Read |
|---|---|---|---|
| Temperature | Human supraspinatus: C 0.093 (22 °C) → 0.143 (37 °C), × 1.54; A and B unchanged (`huang2009`). In-band tan δ × 1.19 at 10 Hz (computed here) | +20 % loss from bench to body | full |
| Temperature | Canine MCL, 2–37 °C: hysteresis area **decreased** with temperature; cyclic relaxation plateaued higher at low temperature; load at a set strain fell with temperature (`woo1987`) | opposite sign for hysteresis | abstract |
| Temperature in vivo | Tendons near the skin are cooler than the core (the equine SDFT core is 5.4 °C above its surface at gallop; `wilson1994`). The temperature of human distal arm tendons was not found | — | abstract |
| Hydration | Section 6 | modulates rate sensitivity | abstract |
| Freezing | One freeze–thaw cycle does not alter tendon viscoelasticity (as quoted by `thorpe2015` from Huang et al. 2011) | — | partial |
| Preconditioning | Most ex vivo loss figures come after preconditioning; first-cycle loss is larger (`thorpe2015`, Table 1, total over 10 cycles) | — | partial |

**Reading (judgement).**
- The two temperature studies disagree in sign, and Ker's test temperature is unknown.
- The model should not correct for temperature. The ±30 % range on the loss tangent covers both directions.
- If a correction is wanted later, Huang's C(T) is the only human relation.

## 8. Constitutive laws for tendon viscoelasticity

| Law | What it does | Parameters available for human tendon | Fits Kenoma's step potential? | Read |
|---|---|---|---|---|
| **Fung QLV**, box spectrum (`fung1981`) | elastic curve × reduced relaxation G(t); 5 constants (A, B, C, τ₁, τ₂) | `huang2009` (supraspinatus, by temperature); `johnson1994` (patellar, constants not read); `kurdziel2015` (LHBT, not read) | Through its discrete form (next row) | full / abstract |
| **Discrete-spectrum QLV** (`puso-weiss-1998`) | Prony series on the elastic stress; one recursive internal stress per branch; transversely isotropic; used in FEBio | spectrum chosen to fit G(t) | **Yes.** Each branch's update is linear in the new elastic stress, so the step is a minimisation of b·W(λ) + c·λ (section 9.3) | abstract |
| **Separate fibre and matrix relaxation** (Holzapfel & Gasser 2001; `vena2006`; `limbert2006`) | one relaxation function for the isotropic matrix and one for the fibres; Limbert adds a fibre-direction viscous potential | ligament fits (MCL in Vena; PCL at crash rates in Limbert); none for arm tendon | **Yes.** It is the structure recommended here | abstract / not read (Holzapfel–Gasser) |
| Pioletti 1998 (`pioletti1998`) | large-strain viscous potential in the rate of deformation; 2 elastic + 1 viscous constant; human ACL, PCL, patellar tendon at several rates | constants not read | Yes (Voigt-like) | abstract (registry) |
| Nonlinear (Schapery, strain-dependent relaxation) (`duenwald2009`, `hingorani2004`) | relaxation rate a function of strain | rabbit, porcine | Possible but needs more state | abstract |
| Recruitment + fibril creep (`shearer2020`) | fibrils with a distribution of slack lengths, each linear viscoelastic, plus a viscoelastic matrix | rat tail fascicles | Heavier; future option | abstract |
| Reactive viscoelasticity (Ateshian, FEBio) | bonds break and reform; thermodynamically consistent | — | Yes, in principle | not read |
| 1-D serial damping element (`haeufle2014`) | a damper in series with the muscle's contractile element, in parallel with the tendon spring, in a Hill-type model | model constants, not tendon measurements | It is the 1-D analogue of fibre damping | record |
| Kelvin–Voigt along the fibre | σ_v = η_f λ̇ / λ in the fibre direction | η_f = tan δ E_t / ω₀ | Yes, the same form as P9 | — |

## 9. Recommendation

### 9.1 Composite values

| Quantity | Composite | Range | Basis | Why this value |
|---|---|---|---|---|
| **Tendon, along fibres**: tan δ, 0.1–30 Hz | **0.045**, flat | 0.03–0.09 | `ker1981` 0.045 (to 11 Hz); `pollock1994` 0.050; `bennett1986` 0.038–0.070; `peltonen2013` 0.032 (human in vivo, full); `ristaniemi2018` 0.027–0.030 (Kramers–Kronig) and 0.066–0.091 (phase); `huang2009` 0.065–0.107 (37 °C, QLV extrapolated) | The direct energy measurements (Ker, Pollock, Bennett) agree at 7–8 % hysteresis. Human in vivo with careful synchronisation is lower (5 %). Phase and QLV figures are higher but carry instrument-lag and extrapolation errors. 0.045 is the middle, and it is the number P9 already uses, so tendon fibre and matrix share one loss tangent. Frequency: Ker and Ristaniemi show little change in 0.1–11 Hz; the 11–30 Hz band is extrapolated **(judgement)** |
| **Tendon, matrix** (across fibres, in shear) | 0.045 (keep P9) | 0.01–0.09 | `bonifasilista2005` (same phase in every mode, human MCL); `brum2014` (0.008–0.027 near 500 Hz, in vivo); `lynch2003` (transverse rate-independent at slow rates) | Same loss as the fibres, by Bonifasi-Lista. The in vivo shear value is lower but at 500 Hz and with a Voigt fit **(judgement)** |
| **Aponeurosis**, along and matrix | the tendon values | along 0.03–0.25 | no in-band data; `grega2020` (porcine, slow); `shan2019` (embalmed); Kubo (in vivo, with tendon) | Gap. Use tendon until measured **(judgement)** |
| Tendon slow relaxation (held postures, 10–1000 s) | about 45 % of stress lost in 15–30 min at 4–5 % strain | 37–53 % (Huang at 37 and 22 °C, computed here), 46 ± 9 % (Johnson, younger) | `huang2009`, `johnson1994` | Only matters for holds of a minute or more. Separate toggle |
| Temperature | no correction | ±30 % on tan δ | `huang2009` against `woo1987` | Conflicting signs |
| Strain dependence of loss | none in Stage 1 | — | `duenwald2009`, `hingorani2004` disagree in sign between tissues | Not resolved for human tendon |

### 9.2 The law

**Stage 1 (recommended).** A generalised Maxwell branch on the tendon fibre stress, in the discrete-spectrum QLV form of `puso-weiss-1998`. It is applied to tendon and aponeurosis regions only, with the matrix keeping P9's Voigt term.

```text
fibre stress   S(λ, t) = S∞(λ) + Σᵢ hᵢ(t)
branch i       ḣᵢ + hᵢ/τᵢ = γᵢ dS∞/dt          (γᵢ ≥ 0, τᵢ > 0)
```

- S∞(λ) is the existing 1-D tendon curve (`TendonFibre`), taken as the **relaxed** (long-time) response. **(judgement)** This keeps every quasi-static solve and every 1-D comparison unchanged.
- The branches add stiffness at higher rates. With the weights below scaled to tan δ 0.045, E′ is 1.05 times the 1-D curve's tangent at 0.1 Hz, 1.13 times at 1 Hz and 1.21 times at 13.4 Hz, rising to 1.35 instantaneously (computed here).
- That stiffening is within the spread of the in vivo tendon curves the 1-D curve came from (`smart2021`: stiffness 170 ± 133 N/mm). Those curves were themselves measured over ramps of about a second, so they already contain part of it.
- If the owner prefers the 1-D curve to be the 1 Hz storage response instead, divide S∞ and its branches by 1.13. Quasi-static solves would then be 11 % softer than the 1-D curve (decision 1, section 13).

**Spectrum (computed here).** The τᵢ are one per decade, and the weights γᵢ (relative to the instantaneous modulus) come from a non-negative least-squares fit to tan δ = 0.05 over 0.1–30 Hz. Re-scaling the weights by 0.9 gives 0.045.

| τᵢ | 1 ms | 10 ms | 100 ms | 1 s | 10 s |
|---|---|---|---|---|---|
| gᵢ (fraction of instantaneous, for tan δ 0.05) | 0.0733 | 0.0655 | 0.0605 | 0.0610 | 0.0275 |

| f (Hz) | 0.1 | 1 | 3 | 13.4 | 30 | 100 | 1000 |
|---|---|---|---|---|---|---|---|
| tan δ | 0.048 | 0.051 | 0.049 | 0.052 | 0.048 | 0.047 | 0.013 |
| E′ / E_instantaneous | 0.757 | 0.817 | 0.850 | 0.888 | 0.915 | 0.946 | 0.998 |

- The relaxed fraction is 1 − Σg = 0.712, so γᵢ in the relaxed-curve form are gᵢ / 0.712.
- Ripple over 0.1–30 Hz is 0.047–0.053.
- The 1 ms branch lets the loss fall off above about 300 Hz, so the tendon's kilohertz axial modes are not over-damped the way a Voigt dashpot would damp them.
- Two slow branches (τ = 100 s and 1000 s, weights fitted to Huang's 37 °C curve) can be added later under a separate toggle for held postures.

**Why not Kelvin–Voigt along the fibre.**
- A fibre dashpot η_f = tan δ E_t/ω₀ is the cheapest form: one lagged quadratic per fibre Gauss point.
- Its loss is proportional to frequency. Tuned at 13.4 Hz it gives 0.0045 at 1.3 Hz, and at 1 kHz it gives 3.4.
- It would make a 5 ms load rise in the sudden stop 7 times too lossy and too stiff.
- With E_t = 1.2 GPa and tan δ 0.05, η_f is 0.71 MPa·s at 13.4 Hz, a time constant of 0.6 ms (computed here).
- It is acceptable only as a first build to exercise the plumbing, with the frequency error documented.

### 9.3 As a step potential

The Puso–Weiss recursion is exact for strain linear in time over a step:

```text
hᵢⁿ⁺¹ = aᵢ hᵢⁿ + γᵢ βᵢ [S∞(λ) − S∞(λₙ)],   aᵢ = e^{−Δt/τᵢ},   βᵢ = (1 − aᵢ)/(Δt/τᵢ)
```

- hᵢⁿ⁺¹ depends on the unknown λ only through S∞(λ).
- The fibre's step energy is therefore `(1 + Σ γᵢβᵢ) W∞(λ) + [Σ (aᵢ hᵢⁿ − γᵢβᵢ S∞(λₙ))] λ`, with W∞ the existing exact tendon energy (`tendon_energy`). This is convex wherever W∞ is (computed here, by inspection).
- The step remains one Newton minimisation. The new Hessian is the old fibre Hessian scaled by (1 + Σ γᵢβᵢ), so it costs nothing extra.
- **State:** 5 scalars per tendon fibre Gauss point. P9's Voigt term carries 18 per Gauss point.
- **Dissipation for the ledger.** D = Σᵢ (hᵢ²/γᵢ) Δt/τᵢ, in the linearised sense. Per step the ledger line is work in minus Δ(stored), where stored includes Σ hᵢ²/(2γᵢ E_t). For a nonlinear S∞ that expression is approximate (section 12.3).
- **Under Newmark integrators.** P9 found that a backward-difference rate lags by half a step. The exponential recursion above has no such lag for strain linear over the step. Under the trapezoidal rule it should be second order **(judgement, to test)**.
- **Rigid motion.** The fibre stretch λ = |F a₀| is invariant, so nothing is dissipated.

### 9.4 What stays as it is

- P9's Voigt term on the tendon matrix (tan δ 0.045, η 26.7 Pa·s). It is consistent with section 4.
- The muscle matrix (η 25 Pa·s) and fat values are out of scope.

## 10. Tests

| # | Test | Pass criterion | Basis |
|---|---|---|---|
| T1 | One tendon brick, sinusoidal fibre strain about 2 % ± 0.25 % at 0.1, 1, 3, 13.4, 30 Hz, 10 cycles, Bossak 0.5 and trapezoidal, Δt = T/40 | measured tan δ (from the stress–strain phase, and independently from the loss per cycle divided by π E′ ε_a²) within 0.042–0.058 at every frequency (design 0.045 ± 0.003 ripple, plus discretisation) | 9.2 |
| T2 | Same, Δt = T/20, T/40, T/80 | tan δ spread across steps < 0.003 | P9's step-independence check |
| T3 | Load–unload ramp 0 → F₀/3 → 0 in 0.25 + 0.25 s | hysteresis 5–9 % (design about 7 %) | `ker1981`, `pollock1994`, `peltonen2013` |
| T4 | Stress relaxation: ramp to 4 % in 0.4 s, hold 300 s (Stage 1 branches, tan δ 0.045; a linear check on the normalised curve) | 4.5 % relaxed at 1 s, 9.1 % at 10 s, 10.2 % at 100 s, then flat (computed here, linear convolution). The Stage 1 set deliberately relaxes far less than tissue does over minutes; with the optional slow branches, 40–55 % by 1800 s | spectrum (computed here); `huang2009`, `johnson1994` |
| T5 | Storage-modulus slope | E′(13.4 Hz)/E′(1 Hz) = 1.077 ± 0.01 at tan δ 0.045 (1.087 at 0.05) | Kramers–Kronig consistency (section 3.2) |
| T6 | Rigid rotation of a stretched tendon brick, 2 rad in 4 steps | dissipation < 10⁻¹² J | P9's rigid-motion test |
| T7 | Ledger | tendon viscous line ≥ 0 every step; the ledger closes to the Newton tolerance on the contact-free block | P9 |
| T8 | All toggles off | bit-exact with the base commit on the curl's 12 steps | P9's 28/28 check |
| T9 | Arm, fast curl and sudden stop | report the tendon dissipation line (expect about 0.05–0.2 J) and the stop's swing against P9's 9.5 mm. No pass value: a measurement | section 2 estimate |
| T10 | Finite differences | branch force against the step energy's derivative, stiffness against force, to 10⁻⁶ relative | P9's unit tests |

## 11. Proposed CSV rows

Proposed new table `reference/measurements/d_multi_tendon_viscoelasticity_r14d.csv`, with the column scheme of `k_multi_aponeuroses_origins_r10a.csv`: quantity, subject_group, value, unit, dispersion, dispersion_type, n, conditions, locator, read_depth, note, source_id.

```csv
quantity,subject_group,value,unit,dispersion,dispersion_type,n,conditions,locator,read_depth,note,source_id
"tendon hysteresis, Achilles, in vivo, fast rate","14 adults (10 M, 4 F), 36 +/- 13 y, life-long physically active",5,%,2,SE,14,"ankle dynamometer, motion-capture-assisted ultrasound, loading 120 +/- 6 %MVC/s (0.589 s), unloading 0.588 s, 10-80 % MVC",Table 1; Results,full,"range -7 to 21 %; tan delta 0.032 (computed here, h = pi/2 tan delta)",peltonen2013
"tendon stiffness, Achilles, in vivo, fast vs slow rate","10 of the same subjects",193; 207,N/mm,22; 18,SE,10,"120 vs 21 %MVC/s","Results",full,"no rate effect (P = 0.105)",peltonen2013
"tendon hysteresis, tibialis anterior, in vivo","6 men",19,%,,,6,"electrical stimulation 0-100 % max voltage moment, ultrasound",Abstract,abstract,"upper bound: in vivo artefacts (peltonen2013)",maganaris2000
"tendon structures (MG tendon + aponeurosis) hysteresis, in vivo","19 subjects",22.2,%,8.8,SD (assumed; +/- as printed),19,"ramp isometric plantar flexion to MVC, ramp relaxation, ultrasound",Abstract,abstract,"range 9.7-37.2 %",kubo2002scand
"tendon structures (MG) hysteresis, in vivo, by sex","16 men; 13 women",18.7; 11.1,%,; 5.9,SD,29,"as above",Abstract,abstract,"men's SD cut off in the PubMed record",kubo2003
"tendon structures (MG) hysteresis, in vivo, before/after 3 wk stretching","8 men",19.9; 12.5,%,11.7; 9.5,SD (assumed),8,"as above",Abstract,abstract,,kubo2002jap
"tendon hysteresis, Achilles, in vivo, hopping","10 men",17-35,%,,IQR,10,"one-legged hopping, ultrasound + inverse dynamics",Abstract,abstract,"range 15-39 % as quoted by peltonen2013",lichtwark2005
"tendon hysteresis allometry, in vitro","18 quadruped species 0.5-545 kg; digital flexor, ankle extensor, digital extensor",8.89,% x Mb^-0.03,,,18 species,"cyclic tensile test in vitro",Abstract,abstract,"7.8 % at 70 kg (computed here); E = 1.22 Mb^0.00 GPa",pollock1994
"tendon phase difference, patellar tendon, 0.1 / 0.5 / 1 Hz","bovine knees",3.8; 4.4; 5.2,deg,0.8; 0.5; 1.0,SD (read by eye),10,"PBS, 8 % strain +/- 0.5 %, 20 cycles per frequency after 30 min relaxation","Fig. 2 (read by eye)",full,"tan delta 0.066/0.077/0.091 (computed here); part may be instrument lag (see report 3.2)",ristaniemi2018
"tendon dynamic modulus, patellar tendon, 0.1 / 0.5 / 1 Hz","bovine knees",115.77; 119.38; 120.45,MPa,93.03; 97.18; 99.14,SD,10,"as above",Table 1,full,"slope implies tan delta 0.027-0.030 under constant loss (computed here)",ristaniemi2018
"QLV C, supraspinatus tendon, 17/22/27/32/37/42 C","human cadaver shoulders; Group I 62 +/- 9 y, Group II 65 +/- 19 y; sex not given",0.089; 0.093; 0.107; 0.112; 0.143; 0.165,dimensionless,0.012; 0.015; 0.014; 0.023; 0.027; 0.058,+/- as printed,6 per group,"posterior strips 1.5x6.5x20 mm, saline + inhibitors, 5 % strain at 0.01/s, 30 min hold",Table 1,full,"tau1 1.75-2.52 ms, tau2 330-426 s; A 0.21-0.32 MPa, B 23.4-31.0 (no T effect); C(T) = 0.0021 exp(0.089 T) + 0.08 (as reconstructed here)",huang2009
"stress relaxation in 15 min, patellar tendon","human, 29-50 y; 64-93 y",46; 50,%,9; 6,SD,15 + 15,"central third, fresh-frozen, non-irradiated",Abstract,abstract,"QLV constants in full text (not read)",johnson1994
"transverse shear viscosity, Achilles, in vivo","10 Achilles tendons",1.7-4,Pa s,,range,10,"shear-wave dispersion, transverse isotropic viscoelastic plate in fluid; elasticity 473-1537 kPa",Abstract,abstract,"tan delta about 0.008-0.027 at 500 Hz (computed here); along-fibre dispersion attributed to geometry, not viscosity",brum2014
"isotropic Voigt shear parameters, Achilles, in vivo","7 healthy, 18-48 y (28.8 +/- 9.6)",71.7; 64.6,kPa; Pa s,49.2; 13.3,SD,7,"continuous shear-wave elastography 200-600 Hz",Results,partial,"not usable as damping: implies tan delta > 1; guided-wave dispersion lumped into viscosity",cortes2015
"fibril relaxation times, isolated collagen fibrils","sea cucumber dermis",7; 102,s,2; 5,+/- as printed,,"MEMS creep and relaxation; E 123 +/- 46 MPa",Abstract,abstract,mechanism only,shen2011
"viscous stress rate exponent, single human fibrils","human patellar tendon fibrils",0.242; 0.168,dimensionless,,,2,"AFM tensile, PBS, pre-yield",Abstract,abstract,mechanism only,svensson2010
"transverse tensile moduli, flexor tendon","sheep",0.055; 0.157,MPa,0.044; 0.154,SD,22,"toe and linear region, incremental relaxation and constant rate",Abstract,abstract,"rate-independent across fibres; along E1 34.0 +/- 15.5 MPa",lynch2003
```

## 12. Proposals for the book, labs and Lean

### 12.1 Book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **The tendon that is almost a spring** | Hysteresis, loss tangent and h = (π/2) tan δ. Why tendon returns 90–95 % of its energy and muscle matrix far less. Why in vivo hysteresis numbers are inflated (synchronisation, synergists) | the tendon curve chapter (`fibre.rs`'s curves in the book's tissue chapters); r13b's proposed "Why a wobble dies" |
| **Flat loss and the Kramers–Kronig rule** | A material whose loss does not change with frequency must stiffen slowly with frequency, about (2/π) tan δ per e-fold. Using it to check a measurement (Ristaniemi's phase against its modulus) | r13b's proposed "A stiffness that depends on how fast you ask" |
| **Building a flat loss from springs and dashpots** | The generalised Maxwell model; one branch per decade; why a single dashpot (Voigt) is right at one frequency only | P9's Voigt section |
| **Where the energy goes in a tendon** | Fibre and fibril sliding, fibril viscoelasticity, water; what is ruled out (GAGs); heat as evidence | tissue chapters on collagen (`tissue/stored-energy.md`) |

### 12.2 Labs

| Lab | What the reader does | What it shows | WASM compute |
|---|---|---|---|
| **tendon-loop** | Drags a slider for loading period (0.01–10 s) and amplitude on a 1-D tendon with the five-branch spectrum, or with a single Voigt dashpot | the load–unload loop and its area; the Voigt loop balloons at fast rates and vanishes at slow ones, while the Prony loop stays about 7 % | 1-D, 5 internal variables, about 10⁴ steps; negligible |
| **phase-and-stiffness** | Plots tan δ(f) and E′(f) for the Prony set, the Voigt set and Huang's QLV at 22 and 37 °C; overlays Ker, Pollock, Peltonen and Ristaniemi | the Kramers–Kronig link; temperature's effect; why in-band numbers from slow tests are extrapolations | closed-form; trivial |
| **in-vivo-hysteresis-error** | Shifts the force signal against the elongation signal by 0–3 frames at 25–200 Hz sampling on a synthetic 5 % loop | apparent hysteresis from −10 % to +30 % (`peltonen2013`'s argument) | trivial |

### 12.3 Lean statements

What can honestly be proved:
1. **Loss per cycle.** For ε(t) = ε_a(1 − cos ωt) and σ = E′ε + (E″/ω) ε̇, the work over one period is π E″ ε_a², and the loading work over the first half-period is 2 E′ ε_a² + (π/2) E″ ε_a². With loss / loading work defined against the elastic part, h = (π/2) tan δ. The proof uses integrals of sin² and of sin over [0, 2π] (Mathlib `integral_sin_sq`).
2. **Maxwell branch dissipates.** For ḣ + h/τ = γ E ε̇ with γ, τ, E > 0, the branch power h ε̇ minus d/dt(h²/(2γE)) equals h²/(γ E τ) ≥ 0.
3. **The exponential update is non-expansive.** With a = e^{−Δt/τ} ∈ (0, 1) and β = (1 − a)/(Δt/τ) ∈ (0, 1), both are in (0, 1) for Δt > 0. The discrete stored energy of a branch with no further strain decreases.
4. **Prony loss is non-negative and bounded.** For gᵢ ≥ 0, Σgᵢ < 1, E″(ω) ≥ 0 for all ω ≥ 0.
5. **Rigid invariance.** For F = R F₀ with R a rotation, |F a₀| = |F₀ a₀|, so the fibre branches see no change.

What must be tested instead:
- the parameter values and the tan δ ripple (T1, T2);
- Newmark coupling and second-order accuracy (T2);
- the ledger's closure with a nonlinear S∞ (T7): the stored-energy expression for a nonlinear QLV branch is not a proven free energy;
- any agreement with the arm's measured behaviour (T9).

## 13. Open questions and decisions for the owner

1. **Which response is the 1-D tendon curve?** The relaxed one (recommended: quasi-static solves unchanged; dynamic tendon 5–21 % stiffer over 0.1–13.4 Hz), or the 1 Hz one (dynamic matches the curve near 1 Hz; quasi-static tendon 11 % softer)?
2. **Fibre damping on aponeurosis regions** with tendon values (recommended), or leave aponeurosis undamped along fibres until data exist?
3. **Slow relaxation branches** (τ 100–1000 s) for held postures: build now under a separate toggle, or defer?
4. **Temperature:** accept no correction, given conflicting signs?
5. **Tendon matrix shear modulus** (50 kPa, assumed): R14d found sheep transverse moduli that support it, but no human measurement. Should a later round look for one?

## 14. Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Ker 1981, J Exp Biol 93:283 | 10.1242/jeb.93.1.283 | n, temperature, strain amplitude, loss per frequency (0.22–11 Hz): the key in-band along-fibre source | JEB archive by hand in a browser (often free), or the owner |
| Bonifasi-Lista et al. 2005, J Orthop Res 23:67 | 10.1016/j.orthres.2004.06.002 | human phase angle and dynamic stiffness by frequency in longitudinal, transverse and shear modes | Weiss lab (Utah) author copy, or library |
| Lujan et al. 2009, J Appl Physiol 106:423 | 10.1152/japplphysiol.90748.2008; PMC2644241 | human MCL phase and dynamic modulus at baseline | PMC by browser (author manuscript exists) |
| Woo et al. 1987, J Biomech Eng 109:68 | 10.1115/1.3138645 | hysteresis against temperature, 2–37 °C | library |
| Lam et al. 1990, J Biomech Eng (temperature, rabbit MCL) | not found in PubMed | second temperature study | library search |
| Pekedis et al. 2025, J Biomech Eng 147:051004 | 10.1115/1.4068015 | human Achilles phase angle against frequency; human hysteresis | library or authors |
| Johnson et al. 1994, J Orthop Res 12:796 | 10.1002/jor.1100120607 | human patellar-tendon QLV constants | library |
| Kurdziel et al. 2015, J Orthop Res 33:1158 | 10.1002/jor.22895 | the only arm-region (long head of biceps) QLV constants | library |
| Maganaris & Paul 2000, J Biomech 33:1723 | 10.1016/S0021-9290(00)00130-5 | the in vivo loop and its error handling | library |
| Lichtwark & Wilson 2005, J Exp Biol 208:4715 | 10.1242/jeb.01950 | in vivo hysteresis method and distribution | JEB by browser (free) |
| Holzapfel & Gasser 2001, CMAME 190:4379 | 10.1016/S0045-7825(01)00179-4 | separate fibre and matrix viscoelastic branches at finite strain: the reference formulation | library |
| Limbert & Middleton 2004, Int J Solids Struct 41:4237 | 10.1016/j.ijsolstr.2004.02.057 (from memory, to check) | fibre-direction viscous potential | library |
| Goldstein et al. 1987, J Biomech 20:1 | 10.1016/0021-9290(87)90261-2; Deep Blue PDF (fetch returned no text) | human FDP creep power-law constants | Deep Blue in a browser |

## 15. Sources

Existing registry ids used: `ker1981`, `bennett1986`, `maganaris2002`, `maganaris1999`, `smart2021`, `grega2020`, `shan2019`, `bonifasilista2005`, `weiss2002`, `pioletti1998`, `thorpe2012`, `blemker2005`, `eby2015`, `azizi2009biax`. Ids proposed in r13b and reused here: `maganaris2000`, `pavan2014`, `puso-weiss-1998`, `fung1981`.

| Proposed id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| `maganaris2000` | Maganaris CN, Paul JP (2000). Hysteresis measurements in intact human tendon. J Biomech 33(12):1723–1727 | 10.1016/S0021-9290(00)00130-5 | closed | abstract (now read; r13b had record) |
| `peltonen2013` | Peltonen J, Cronin NJ, Stenroth L, Finni T, Avela J (2013). Viscoelastic properties of the Achilles tendon in vivo. SpringerPlus 2:212 | 10.1186/2193-1801-2-212; PMC3661039 | CC BY | full |
| `finni2013` | Finni T, Peltonen J, Stenroth L, Cronin NJ (2013). Viewpoint: On the hysteresis in the human Achilles tendon. J Appl Physiol 114(4):515–517 | 10.1152/japplphysiol.01005.2012 | closed | record |
| `lichtwark2005` | Lichtwark GA, Wilson AM (2005). In vivo mechanical properties of the human Achilles tendon during one-legged hopping. J Exp Biol 208(24):4715–4725 | 10.1242/jeb.01950 | free archive (JEB) | abstract |
| `kubo2002scand` | Kubo K, Kawakami Y, Kanehisa H, Fukunaga T (2002). Measurement of viscoelastic properties of tendon structures in vivo. Scand J Med Sci Sports 12(1):3–8 | 10.1034/j.1600-0838.2002.120102.x | closed | abstract |
| `kubo2002jap` | Kubo K, Kanehisa H, Fukunaga T (2002). Effect of stretching training on the viscoelastic properties of human tendon structures in vivo. J Appl Physiol 92(2):595–601 | 10.1152/japplphysiol.00658.2001 | closed | abstract |
| `kubo2002jp` | Kubo K, Kanehisa H, Fukunaga T (2002). Effects of resistance and stretching training programmes on the viscoelastic properties of human tendon structures in vivo. J Physiol 538(1):219–226 | 10.1113/jphysiol.2001.012703; PMC2290007 | free (PMC) | abstract |
| `kubo2003` | Kubo K, Kanehisa H, Fukunaga T (2003). Gender differences in the viscoelastic properties of tendon structures. Eur J Appl Physiol 88(6):520–526 | 10.1007/s00421-002-0744-8 | closed | abstract |
| `kouno2021` | Kouno M, Ishigaki T, Ikebukuro T, Yata H, Kubo K (2021). Effects of the strain rate on mechanical properties of tendon structures in knee extensors and plantar flexors in vivo. Sports Biomech 20(7):887–900 | 10.1080/14763141.2019.1615541 | closed | abstract |
| `pollock1994` | Pollock CM, Shadwick RE (1994). Relationship between body mass and biomechanical properties of limb tendons in adult mammals. Am J Physiol 266(3):R1016–R1021 | 10.1152/ajpregu.1994.266.3.R1016 | closed | abstract |
| `shadwick1990` | Shadwick RE (1990). Elastic energy storage in tendons: mechanical differences related to function and age. J Appl Physiol 68(3):1033–1040 | 10.1152/jappl.1990.68.3.1033 | closed | abstract |
| `ristaniemi2018` | Ristaniemi A, Stenroth L, Mikkonen S, Korhonen RK (2018). Comparison of elastic, viscoelastic and failure tensile material properties of knee ligaments and patellar tendon. J Biomech 79:31–38 | 10.1016/j.jbiomech.2018.07.031; https://erepo.uef.fi/handle/123456789/7108 | accepted manuscript CC BY-NC-ND 4.0 (derived values only; no verbatim copy in the repo) | full (accepted manuscript; Fig. 2 read by eye) |
| `huang2009` | Huang CY, Wang VM, Flatow EL, Mow VC (2009). Temperature-dependent viscoelastic properties of the human supraspinatus tendon. J Biomech 42(4):546–549 | 10.1016/j.jbiomech.2008.11.013; PMC2684675 | NIH author manuscript | full (Methods and Table 1 via WebFetch; the fitted equation's layout reconstructed here) |
| `johnson1994` | Johnson GA, Tramaglini DM, Levine RE, Ohno K, Choi NY, Woo SL (1994). Tensile and viscoelastic properties of human patellar tendon. J Orthop Res 12(6):796–803 | 10.1002/jor.1100120607 | closed | abstract |
| `abramowitch2004` | Abramowitch SD, Woo SL (2004). An improved method to analyze the stress relaxation of ligaments following a finite ramp time based on the quasi-linear viscoelastic theory. J Biomech Eng 126(1):92–97 | 10.1115/1.1645528 | closed | abstract |
| `lujan2009` | Lujan TJ, Underwood CJ, Jacobs NT, Weiss JA (2009). Contribution of glycosaminoglycans to viscoelastic tensile behavior of human ligament. J Appl Physiol 106(2):423–431 | 10.1152/japplphysiol.90748.2008; PMC2644241 | closed (PMC manuscript) | abstract |
| `haut1997` | Haut TL, Haut RC (1997). The state of tissue hydration determines the strain-rate-sensitive stiffness of human patellar tendon. J Biomech 30(1):79–81 | 10.1016/s0021-9290(96)00108-x | closed | abstract |
| `gupta2010` | Gupta HS, Seto J, Krauss S, Boesecke P, Screen HRC (2010). In situ multi-level analysis of viscoelastic deformation mechanisms in tendon collagen. J Struct Biol 169(2):183–191 | 10.1016/j.jsb.2009.10.002 | closed | abstract |
| `shen2011` | Shen ZL, Kahn H, Ballarini R, Eppell SJ (2011). Viscoelastic properties of isolated collagen fibrils. Biophys J 100(12):3008–3015 | 10.1016/j.bpj.2011.04.052; PMC3123930 | free (PMC) | abstract |
| `svensson2010` | Svensson RB, Hassenkam T, Hansen P, Magnusson SP (2010). Viscoelastic behavior of discrete human collagen fibrils. J Mech Behav Biomed Mater 3(1):112–115 | 10.1016/j.jmbbm.2009.01.005 | closed | abstract |
| `fessel2009` | Fessel G, Snedeker JG (2009). Evidence against proteoglycan mediated collagen fibril load transmission and dynamic viscoelasticity in tendon. Matrix Biol 28(8):503–510 | 10.1016/j.matbio.2009.08.002 | closed | abstract |
| `thorpe2015` | Thorpe CT, Godinho MSC, Riley GP, Birch HL, Clegg PD, Screen HRC (2015). The interfascicular matrix enables fascicle sliding and recovery in tendon, and behaves more elastically in energy storing tendons. J Mech Behav Biomed Mater 52:85–94 | 10.1016/j.jmbbm.2015.04.009; PMC4655227 | CC BY | partial (methods, Table 1, discussion searched) |
| `shearer2020` | Shearer T, Parnell WJ, Lynch B, Screen HRC, Abrahams ID (2020). A recruitment model of tendon viscoelasticity that incorporates fibril creep and explains strain-dependent relaxation. J Biomech Eng 142(7):071003 | 10.1115/1.4045662 | closed | abstract |
| `duenwald2009` | Duenwald SE, Vanderby R, Lakes RS (2009). Viscoelastic relaxation and recovery of tendon. Ann Biomed Eng 37(6):1131–1140 | 10.1007/s10439-009-9687-0 | closed | abstract |
| `hingorani2004` | Hingorani RV, Provenzano PP, Lakes RS, Escarcega A, Vanderby R (2004). Nonlinear viscoelasticity in rabbit medial collateral ligament. Ann Biomed Eng 32(2):306–312 | 10.1023/b:abme.0000012751.31686.70 | closed | abstract |
| `vena2006` | Vena P, Gastaldi D, Contro R (2006). A constituent-based model for the nonlinear viscoelastic behavior of ligaments. J Biomech Eng 128(3):449–457 | 10.1115/1.2187046 | closed | abstract |
| `limbert2006` | Limbert G, Middleton J (2006). A constitutive model of the posterior cruciate ligament. Med Eng Phys 28(2):99–113 | 10.1016/j.medengphy.2005.03.003 | closed | abstract |
| `holzapfel-gasser-2001` | Holzapfel GA, Gasser TC (2001). A viscoelastic model for fiber-reinforced composites at finite strains: continuum basis, computational aspects and applications. Comput Methods Appl Mech Eng 190(34):4379–4403 | 10.1016/S0045-7825(01)00179-4 | closed | not read (from citing literature) |
| `haeufle2014` | Haeufle DFB, Günther M, Bayer A, Schmitt S (2014). Hill-type muscle model with serial damping and eccentric force–velocity relation. J Biomech 47(6):1531–1536 | PMID 24612719 | closed | record |
| `woo1987` | Woo SL, Lee TQ, Gomez MA, Sato S, Field FP (1987). Temperature dependent behavior of the canine medial collateral ligament. J Biomech Eng 109(1):68–71 | 10.1115/1.3138645 | closed | abstract |
| `wilson1994` | Wilson AM, Goodship AE (1994). Exercise-induced hyperthermia as a possible mechanism for tendon degeneration. J Biomech 27(7):899–905 | 10.1016/0021-9290(94)90262-3 | closed | abstract |
| `brum2014` | Brum J, Bernal M, Gennisson JL, Tanter M (2014). In vivo evaluation of the elastic anisotropy of the human Achilles tendon using shear wave dispersion analysis. Phys Med Biol 59(3):505–523 | 10.1088/0031-9155/59/3/505 | closed | abstract |
| `cortes2015` | Cortes DH, Suydam SM, Silbernagel KG, Buchanan TS, Elliott DM (2015). Continuous shear wave elastography: a new method to measure viscoelastic properties of tendons in vivo. Ultrasound Med Biol 41(6):1518–1529 | 10.1016/j.ultrasmedbio.2015.02.001; PMC4426016 | NIH author manuscript | partial (methods and results searched) |
| `lynch2003` | Lynch HA, Johannessen W, Wu JP, Jawa A, Elliott DM (2003). Effect of fiber orientation and strain rate on the nonlinear uniaxial tensile material properties of tendon. J Biomech Eng 125(5):726–731 | 10.1115/1.1614819 | closed | abstract |
| `goldstein1987` | Goldstein SA, Armstrong TJ, Chaffin DB, Matthews LS (1987). Analysis of cumulative strain in tendons and tendon sheaths. J Biomech 20(1):1–6 | 10.1016/0021-9290(87)90261-2; https://deepblue.lib.umich.edu/handle/2027.42/26842 | repository copy | abstract |
| `kurdziel2015` | Kurdziel MD, Moravek JE, Wiater BP, et al. (2015). The impact of rotator cuff deficiency on structure, mechanical properties, and gene expression profiles of the long head of the biceps tendon. J Orthop Res 33(8):1158–1164 | 10.1002/jor.22895 | closed | abstract |
| `pekedis2025` | Pekedis M, Ozan F, Melez M (2025). Location-dependent biomechanical characterization of the human Achilles tendon in diabetic and nondiabetic patients. J Biomech Eng 147(5):051004 | 10.1115/1.4068015 | closed | abstract |
| `obuchowicz2019` | Obuchowicz R, Ekiert M, Kohut P, et al. (2019). Interfascicular matrix-mediated transverse deformation and sliding of discontinuous tendon subcomponents control the viscoelasticity and failure of tendons. J Mech Behav Biomed Mater 97:238–246 | 10.1016/j.jmbbm.2019.05.027 | closed | abstract |
