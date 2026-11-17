# R14i: measured sliding and shear between neighbouring muscles, and between muscle and fascia, in humans

Research round R14, topic i. Written on 2026-11-17 by one delegated research task, from base commit `5f0b1479`.

**Why this was asked.**
- R13c (`r13c-tissue-interfaces.md`) proposed a tangential law for the interfaces between muscles: a saturating elastic shear τ = τ_max tanh(k_t δ / τ_max), with k_t ≈ 1e6 Pa/m and τ_max ≈ 300 Pa.
- P10 built that law, off by default (`biomech::tissue::interface`, `Tangential::loose_tissue()`).
- R13c found no human measurement for the arm's own pairs after three searches. Its numbers are judgement, drawn from rat data and indirect human data.
- This round searches wider: any human muscle pair, fascia gliding, imaging methods, cadaver shear tests, age, injury, hyaluronan, animal data with clear scaling, and human epimuscular force transmission. It then derives the best-informed parameters with their uncertainty, and names the arm data that would settle them.

**What was done.**
- No code, book, plan, issue, ledger or registry file was changed. No cargo was run.
- "Computed here" arithmetic was done in a few lines of Python in the session's scratch directory.
- It does not repeat R13c (anatomy of the layers, hyaluronan viscosity, sliding demanded by the kinematics, the shared-surface method) or R10a section 6. It extends them.

**Labels** (as in `r10a-connective-tissue.md` and `r13c-tissue-interfaces.md`):

| Label | Meaning |
|---|---|
| `full` | The methods and the parts the numbers come from were read. |
| `partial` | The named sections were read. |
| `abstract` | Only the abstract was read. Its numbers are leads, not model inputs. |
| `record` | Only the bibliographic record or a search summary was checked. Nothing is taken from it except that the work or method exists. |
| "As quoted" | A number read in one paper and attributed by it to another. |
| "Computed here" | This round's arithmetic. |
| **(judgement)** | A reading of the evidence that no single source states. |
| **(derived)** | A value obtained by combining known values with a simple model, where nothing measures it directly. |

Registry ids are in `code font`. Ids that R13c proposed but that are not yet in the registry are written `id` (R13c). New ids are proposed in the Sources table.

## Summary

1. **There is still no measurement of sliding between biceps and brachialis, between the triceps heads, or between brachioradialis and brachialis.**
   - That was checked in Europe PMC and in general web searches (standard and extended), with 12 query families.
   - The nearest arm data are all indirect:
     - **Biceps–brachialis coupling exists in humans.** In 13 young men, passive pronation stiffened biceps on shear-wave elastography (an ultrasound method that infers stiffness from the speed of a shear wave). It also *lowered* the stiffness of the resting brachialis, most strongly distally with the elbow at 160° (`yoshitake2018`, abstract). That is evidence of force passing between neighbouring muscles. The numbers are behind a paywall.
     - **An open arm dataset tracks a muscle–muscle boundary.** It holds transverse ultrasound of triceps and brachialis in 36 adults, with frame-by-frame tracks of points at the triceps–brachialis boundary and on the humerus (`pallareslopez2026`, CC BY 4.0). It shows motion across the fibres, not along them, so it does not measure slip.
     - **Cine phase-contrast MRI of the biceps.** This MRI method measures tissue velocity in every pixel through a movement cycle. Its imaging plane ran through biceps to the humerus (`pappas2002`, full), so the raw data probably contain the brachialis too. Only biceps was reported.
2. **Human sliding measured elsewhere is millimetres, and relative.**
   - Thoracolumbar fascia about 1.4 mm per 15° trunk cycle (`langevin2011`, full).
   - Pectoralis major over minor about 2.3 mm (`zhao2024`, one case).
   - Calf aponeuroses 1.7–3.7 mm at maximal force (`bojsenmoller2004` (R13c), abstract).
   - A remote link: semimembranosus moved 3.8–4.8 mm while the gastrocnemius soft tissue moved 21–24 mm, in 55 adults (`mohr2023`, full).
   - The arm's demanded 25–58 mm (R13c) is an order of magnitude beyond anything measured between muscles.
3. **The first human interface shear test found:** carpal-tunnel subsynovial connective tissue (SSCT, the loose layered tissue round the finger flexor tendons) from cadavers. Shear modulus 2.7 ± 1.8 kPa and shear strength 23.3 ± 10.7 kPa; in carpal tunnel syndrome 22.8 and 54.6 kPa (`osamura2007`, abstract). Human SSCT shows step-wise damage from 90 % of its physiological excursion at 2 mm/s, and from 60 % at 60 mm/s (`vanhees2012` full; `filius2014` full).
4. **Best-informed law (derived; section 5):**
   - k_t = **2 × 10⁶ Pa/m**, range 5 × 10⁵ – 10⁷.
   - Passive τ_max = **300 Pa**, range 30–1000. R13c's value stands, now with three independent human bounds.
   - An optional activation term raises τ_max by up to about 3 kPa (range 1–10 kPa).
   - The slip at which the law saturates is τ_max/k_t ≈ 0.15 mm. The arm slips 25–58 mm, so **arm results depend almost only on τ_max**. k_t matters only below about half a millimetre.
5. **Modifiers (section 4).** Injury and immobilisation cut fascial shear strain by 20–52 % (human, `langevin2011`; pig, `bishop2016`). Carpal tunnel syndrome raises SSCT shear modulus 8-fold. Age makes Achilles sub-tendon motion 41 % more uniform at fast walking (`franz2015`). Healthy lumbar MRE slip showed no age or sex effect (`hojo2026`). Hydrorelease (saline injected between fascial layers) lowers gliding resistance by 4–6 % in cadavers (`shiwaku2025`).
6. **What would settle it:** a longitudinal ultrasound speckle-tracking study of biceps over brachialis (passive, and with stimulation of biceps), MR-elastography slip imaging of the upper arm, and a cadaver pull test of the biceps–brachialis plane (section 6).

## 0. Starting point

R13c and P10 leave this position:
- The law: τ = τ_max tanh(k_t|δ|/τ_max) along the slip direction. It is convex and bounded, with energy (τ_max²/k_t) ln cosh(k_t|δ|/τ_max).
- R13c's k_t came from rat subcutis G ≈ 0.9 kPa over 0.1–1 mm (`iatridis2003` (R13c), abstract), and from the rat intermuscular lumped stiffness, 0.24 N/mm over an assumed 50–150 mm² (`bernabei2016`).
- R13c's τ_max came from `tian2012` (< 5 N, abstract) and `diong2019` (≤ 0.034 N, full), each spread over an assumed area.
- P10: on two blocks and a sleeve the law works. On the atlas surfaces the shared interface fails for geometric reasons (rest gaps), not because of the law. So the law's parameters are not yet the limiting question in the code. They will be once gap-free surfaces exist.

## 1. Human measurements of sliding between neighbours

### 1.1 Relative displacement between neighbouring muscles, or between muscle and fascia

| Interface | Measured | Motion | Subjects | Method | Depth | Source |
|---|---|---|---|---|---|---|
| Biceps–brachialis (arm) | **not measured**; coupling inferred from stiffness: BB shear modulus rose from supination to pronation, BRA's fell; strongest distally at elbow 160° | passive forearm rotation at elbow 100° and 160° | 13 healthy young men | shear-wave elastography | abstract | `yoshitake2018` |
| Triceps–brachialis boundary (arm, transverse) | boundary and humerus point tracks; interface speed lower in experts (F(2,33) = 5.42, p = 0.009); no mm values printed | slow reaching, 6 s cycles | 36 adults, 26.1 ± 7.3 y, 15 M, 19 F, 2 non-binary | transverse B-mode, 7.5 MHz, 13 px/mm, DUSTrack point tracking | full (dataset paper); partial (`namburi2025` preprint) | `pallareslopez2026`, `namburi2025` |
| Biceps internal (arm) | shortening 21 % along the anterior boundary; non-uniform along the centreline | elbow flexion 7°→86°, 5 % and 15 % MVC | 12 (10 M, 2 F) | cine phase-contrast MRI in an oblique-sagittal plane through biceps to the humerus | full | `pappas2002` |
| Rectus femoris vs vastus intermedius | RF displaced more than VI in controls; after RF transfer RF still moved with the extensors but less than VI | active knee extension | 10 control limbs, 10 transfer limbs (6 subjects) | cine PC MRI | abstract | `asakawa2002` |
| MG vs soleus aponeuroses | knee extended: 12.6 ± 1.7 vs 8.9 ± 1.5 mm (3.7 mm); knee flexed 125°: 9.6 ± 1.0 vs 7.9 ± 1.2 mm (1.7 mm, reversed) | maximal isometric plantar flexion | 8, 30 ± 7 y, 76.8 kg, 1.83 m | ultrasound | abstract | `bojsenmoller2004` (R13c) |
| LG vs soleus aponeuroses | relative displacement smaller with LG stimulated than passive; plantar-flexion force 22 % higher | 20° knee-extension stretches | 11 | ultrasound with selective LG stimulation | abstract (full text not reachable, section 8) | `finni2017` (R13c) |
| MG and soleus with MG stimulated | both move; little coupling to FHL | passive knee extension, stimulation, hallux motion | 7 | ultrasound | abstract | `bojsenmoller2010` (R13c) |
| Pectoralis major over minor | shear strain 1.09 ± 0.18 (healthy side), about 2.3 mm if the windows abut | passive shoulder rotation 0.5 Hz | 1 woman, 49 y | speckle tracking | full | `zhao2024` |
| Thoracolumbar fascia, first loose plane | shear strain 70.2 ± 3.6 % (no pain) and 56.4 ± 3.1 % (pain). Strain = \|P2 − P1\|/2 mm, so about **1.40 and 1.13 mm** of relative slip (computed here). Women 75.4, men 64.7 (no pain) | 15° passive trunk flexion, 0.5 Hz | 121 (50 no pain, 71 pain), about 42–45 y | RF ultrasound cross-correlation, 2 × 10 mm sub-windows | full (re-read here for the definition) | `langevin2011` |
| Superficial fascia vs semimembranosus | 0.72 vs 5.70 mm (13 %) | passive dorsiflexion | 11 | ultrasound | full (R9) | `wilke2020` |
| Calf soft tissue → semimembranosus (remote, across the knee) | GM 24.4 ± 7.6 mm moved SM 4.83 ± 2.04 mm (knee extended); 21.4 ± 6.9 → 3.81 ± 2.36 mm (knee flexed 60°); regression slope 0.115 and 0.141 mm/mm | passive ankle plantar→dorsiflexion (ROM 26–28°), EMG-silent | 55 (24 F, 31 M), 25.4 ± 3.9 y, BMI 23.1 | ultrasound cross-correlation, ICC 0.7–0.99 | full | `mohr2023` |
| Lumbar QL–ES and ES–multifidus | normalised displacement discontinuity (a dimensionless index); repeatability wCV < 10 %; no association with age, sex or BMI in healthy volunteers; lower at L4 ES–M in moderate–severe pain | 30–90 Hz MRE vibration (µm amplitudes) | 41 healthy, 20 patients | MR-elastography slip interface imaging | partial (abstract, methods) | `hojo2026` |
| FDP finger compartments; thigh VL–VI, around RF | slip interfaces visible for each finger; clearer VL–VI slip with knee flexed than extended | MRE at 90 Hz (forearm), 40 Hz (thigh) | healthy volunteers | MRE slip interface imaging | abstract | `hojo2024` |
| FDS tendon against its SSCT (carpal tunnel) | shear index largest at ±60° wrist; higher at 10 than 2 mm/s | finger motion | 12 cadavers | fluoroscopy | abstract | `yoshii2009` (R13c), `yoshii2008` |
| Achilles fascicle layers (gastrocnemius vs soleus parts) | depth-dependent displacement differences 41 % smaller in old adults at 1.25 m/s, not at slower speeds | walking | 9 young (23.9 y), 8 old (69.9 y) | ultrasound | abstract | `franz2015` |

**Reading (judgement).**
- Every human measurement of relative motion between neighbours is a few millimetres, at sites whose demanded slip is small.
- None is between two muscles whose tendons cross a joint with very different moment arms, as biceps and brachioradialis over brachialis do.
- So no human data test whether the loose tissue can carry 25–58 mm of slip with little resistance. Anatomy says it must (R13c section 2.4). The arm's own measurement is the missing piece.

### 1.2 What the imaging methods can and cannot give

| Method | What it measures | Resolution and limits | Fit for the arm question |
|---|---|---|---|
| Longitudinal B-mode speckle tracking (`langevin2011`, `dilley2003` (R13c), `mohr2023`) | in-plane displacement of each window | about 0.3 mm error in vivo for tendon (Korstanje 2010, record); probe slip on skin; out-of-plane motion | **best**: biceps over brachialis lies in one longitudinal plane from the anterior arm |
| Transverse point tracking (`pallareslopez2026`) | motion across the fibres | 75.6 µm per pixel | only transverse coupling; cannot see slip along the fibres |
| Shear-wave elastography (`yoshitake2018`, `yanase2021`) | local shear modulus, an index of passive stress | indirect: shows force passing between muscles, not slip | a validation target for the 3-D model (section 7) |
| Cine phase-contrast MRI (`pappas2002`, `asakawa2002`) | velocity per pixel through a repeated cycle | about 0.4–1.3 mm/s velocity accuracy after correction (Jensen 2015, record); many repetitions | very good: one oblique-sagittal plane holds biceps, brachialis and humerus |
| MR-elastography slip interface imaging (`hojo2024`, `hojo2026`) | the jump in µm-amplitude vibration across an interface | dimensionless; small amplitude only | gives a bound on k_t (section 3.3), not on τ_max |
| Spin-tag MRI | material-point tracking | coarse in time | possible, rarely used for muscle pairs |

## 2. Human force transmission between muscles

| Finding | Number | Subjects | Depth | Source |
|---|---|---|---|---|
| Arm: stretching biceps changes the resting brachialis's shear modulus | sign and region given; magnitude not read | 13 healthy young men | abstract | `yoshitake2018` |
| Quadriceps: passive hip extension or adduction raises the vasti's shear modulus at constant knee angle; strongest in the part of VM next to RF (lateral VM 8.5–32.6 % above medial VM) | — | 14 healthy men | abstract | `yanase2021` |
| Quadriceps: hip position and the vastus lateralis slack angle | negligible | 19 | abstract | `heroux2021` |
| Calf: soleus force change from gastrocnemius shortening | < 5 N | 15 | abstract | `tian2012` |
| Thumb to index | ≤ 0.034 ± 0.035 N, 0–0.1 % of index MVC | 15 (7 M, 8 F), 44 ± 11 y | full | `diong2019` |
| Meta-analysis of remote stiffness changes after local stretching | Hedges' g −0.54 (95 % CI −1.03 to −0.05), 12 studies, very low certainty | — | abstract | `kretschmer2026` |
| Cadaver RF: removing skin, deep fascia, then intermuscular connections changes the regional shear-modulus pattern | qualitative (Thiel-fixed) | 11 donors | abstract | `kodesho2024` |
| Cerebral palsy, intraoperative: co-activating the synergists or an antagonist raises spastic gracilis force by 24.5–71.9 % | 7 children | abstract | `kaya2019` |
| Same, semitendinosus with an antagonist active | +33.6 % (peak 87.6 ± 30.5 N) | 6 children, 11 limbs | abstract | `ates2018` |
| CP, FCU freed from its fascia | another 18 % of wrist torque lost | 15 | abstract | `debruin2011` |
| After rectus femoris transfer, RF still moves with the knee extensors | qualitative, scar coupling | 6 subjects | abstract | `asakawa2002` |

**Reading (judgement).**
- In healthy people at rest, the force crossing an interface between muscles is real but small. It is seen in stiffness indices (`yoshitake2018`, `yanase2021`) and hard to see in joint torques (`heroux2021`, `diong2019`).
- Activation raises it (`finni2017`; rat `bernabei2016`).
- Pathology (cerebral palsy, scar, transfer) raises it to tens of per cent of a muscle's force.
- The arm's healthy baseline should therefore have a small, bounded interface shear, with parameters that can be raised for activation and adhesion.

## 3. Shear stiffness and strength of the interface tissue

### 3.1 Direct shear tests

| Tissue | Quantity | Value | Subjects, test | Depth | Source |
|---|---|---|---|---|---|
| Human SSCT (carpal tunnel), controls | shear modulus | 2.7 ± 1.8 kPa | 10 specimens from 5 fresh-frozen cadavers, custom micro-tester | abstract | `osamura2007` |
| same | maximum shear strength | 23.3 ± 10.7 kPa | same | abstract | `osamura2007` |
| same, carpal tunnel syndrome | modulus; strength | 22.8 ± 15.4; 54.6 ± 20.3 kPa | 10 wrists, 8 patients (surgical) | abstract | `osamura2007` |
| same, thickness | 0.48 mm | as given in a search summary of a later paper; **not verified** | record | — |
| Human SSCT, repeated ramp stretch at 2 mm/s | energy ratio E2/E1: 0.94 ± 0.07 (60 %), 0.84 ± 0.11 (90 %), 0.68 ± 0.11 (120 % of physiological excursion); peak-force ratio 0.95, 0.89, 0.84; stiffness ratio 1.32–1.56 | 8 fresh-frozen wrists (6 M, 2 F), 60 y (40–88); 15 min recovery between cycles; 4 cm of tunnel intact | full | `vanhees2012` |
| Human SSCT at 60 mm/s | damage threshold falls from 90 % to 60 % of physiological excursion | 9 cadaver forearms | full | `filius2014` |
| Rabbit SSCT | shear force 317 ± 166 mN at full flexion (7.08 ± 0.77 mm excursion), which is 54.5 ± 19.4 % of the failure force; 5 % of maximum at 3.04 ± 0.99 mm; energy 0.29 mJ | 6 forepaws | abstract | `yamaguchi2008` |
| Human tibialis anterior, aponeurotic fascia over epimysium; TP over FDL (epimysium on epimysium) | gliding resistance after saline hydrorelease 91.0 ± 4.6 % and 94.8 ± 2.4 % of baseline (controls 97.4 and 99.1 %); absolute forces not given (baseline about 15 N of tendon tension) | 6 fresh-frozen donors, 12 legs, 82.5 y (72–90) | full (text; figures not seen) | `shiwaku2025` |
| Rat subcutis (loose tissue) in tension | E 2.75 kPa equilibrium, 4.77 kPa instantaneous; τ 3.8 s and 30 s | rat | abstract | `iatridis2003` (R13c) |
| Rat SO to LG + PL pathway, maximally active | 239.8, 171.7, 143.9 mN/mm over 0–3 mm; 7.7 % of tendon force | 7 rats | full | `bernabei2016` |

**Computed here.**
- **Human SSCT as an interface spring:** k_t = G/h.
  - 2.7 kPa over 0.3–1 mm gives 2.7 × 10⁶ – 9 × 10⁶ Pa/m. Over the unverified 0.48 mm it gives 5.6 × 10⁶ (1.9–9.4 × 10⁶ across ± 1 SD).
  - SSCT is a dense, multilayer tendon sheath tissue, and the specimens are from elderly cadavers. It is therefore an **upper** analogue for loose intermuscular tissue **(judgement)**.
- **Strength as a slip scale:** 23.3 kPa / 2.7 kPa = 8.6. If the tissue stayed linear, it would fail at a shear strain of 8.6, about 4 mm of slip over 0.48 mm.
  - Real SSCT stiffens before failure (rabbit: 5 % of the maximum at 3 mm, 54 % at 7 mm), so the elastic range is shorter.
  - The human damage onset at 60–90 % of a finger tendon's excursion fits the same picture. The loose network is elastic over millimetres and is damaged or rearranged beyond.
- **The arm's demanded slip is 25–58 mm.** No single elastic layer survives that (R13c section 4.1). The tissue must accommodate it by layer-on-layer gliding and network rearrangement (`guimberteau2025`, qualitative; `vanhees2012`'s layer-recruitment reading). That supports a bounded (saturating) law over a stiffening one at large slip **(judgement)**.
- **Hydrorelease:** a 4–6 % fall in resistance after saline injection says that the loose layer's state matters, but by little in healthy cadaver tissue. Cadaver interfascial tissue is more viscous than living tissue (`kim2019` (record) as summarised), so cadaver gliding forces are upper bounds **(judgement)**.

### 3.2 Bounds on τ_max from human force transmission (computed here; areas assumed)

| Source | Measured | Interface and assumed area | τ bound |
|---|---|---|---|
| `tian2012` (abstract) | < 5 N passive, knee 0–90° (gastrocnemius slip of tens of mm) | gastrocnemius over soleus, 50–150 cm² | ≤ 330–1000 Pa |
| `diong2019` (full) | ≤ 0.034 N at the index fingertip; × about 4 for the fingertip-to-tendon lever (assumed) gives about 0.14 N; up to 0.5 N if more paths share it | FPL beside FDP, 10–30 cm² | ≤ 11–500 Pa (central 50–150) |
| `bernabei2016` (full) with `finni2023` (R13c)'s "under 1 % passive" | 1 % of 6.6 N (LG + PL force computed from 0.51 N = 7.7 %) | rat calf, 50–150 mm² | passive ≤ 440–1300 Pa at 3 mm; active 3.4–10 kPa at 3 mm, not yet saturated |
| `yoshitake2018` (abstract) | a measurable change in the BRA shear modulus | biceps over brachialis | > 0 (a lower bound, not a value) |

**Reading.** Three independent routes give a passive human τ_max of about 10²–10³ Pa. Activation raises the rat value to several kPa.

### 3.3 A small-amplitude bound on k_t from MR-elastography slip imaging (derived)

- **Setup.** A plane shear wave of frequency f crosses an interface between two like half-spaces of shear modulus G and density ρ. The interface carries a tangential spring k_t per unit area.
- **Result.** The jump in displacement across the interface, relative to the incident amplitude A, is

  ```text
  |Δu| / A = (G κ / k_t) / sqrt(1 + (G κ / 2 k_t)²),   κ = 2π f / sqrt(G/ρ)
  ```

  This follows from the spring condition τ = k_t Δu and continuity of traction; the grouping G κ = ω ρ c is the shear impedance times ω.
- **Values (computed here).** For muscle with G = 2–5 kPa and ρ = 1060 kg/m³, G κ is 2.7 × 10⁵ – 4.3 × 10⁵ Pa/m at 30 Hz and 8 × 10⁵ – 1.3 × 10⁶ at 90 Hz.

  | k_t (Pa/m) | Δu/A at 30 Hz | Δu/A at 90 Hz |
  |---|---|---|
  | 3 × 10⁵ | 0.8–1.2 | 1.6–1.8 |
  | 1 × 10⁶ | 0.27–0.42 | 0.76–1.1 |
  | 2 × 10⁶ | 0.14–0.22 | 0.40–0.62 |
  | 1 × 10⁷ | 0.03–0.04 | 0.08–0.13 |

- **Reading (judgement).** MRE shows clear slip at healthy muscle–muscle interfaces at 30–90 Hz (`hojo2024`, `hojo2026`). That fits k_t ≲ 2–3 × 10⁶ Pa/m at small amplitude, and argues against 10⁷.
- **Caveats.**
  - This is the dynamic (instantaneous) stiffness. `iatridis2003`'s ratio 1.7 puts the quasi-static value lower.
  - Muscle is viscoelastic and anisotropic, and the interface is not plane.
  - The calculation is a model of the measurement, not a measurement of k_t.

## 4. Modifiers: age, sex, injury, disuse, disease, hyaluronan

| Factor | Effect | Subjects | Depth | Source |
|---|---|---|---|---|
| Chronic low back pain | TLF shear strain −20 % (70.2 → 56.4 %) | 121 | full | `langevin2011` |
| Sex | women 75.4, men 64.7 % (no pain) | same | full | `langevin2011` |
| Fascial injury, movement restriction (pig) | each lowers TLF shear strain; together −52 % against controls, −28 % against restriction alone; injury thickens fascia | 20 pigs (5 per group), 8 weeks | partial (abstract, methods; values in a figure) | `bishop2016` |
| Carpal tunnel syndrome | SSCT G × 8.4, strength × 2.3 | 8 patients vs 5 cadavers | abstract | `osamura2007` |
| Surgical adhesion (rat mesh) | intermuscular stiffness × 2.3–3.5 | rat | full | `bernabei2016` |
| Tendon transfer scar | transferred RF still moves with the extensors | 6 patients | abstract | `asakawa2002` |
| Age (Achilles fascicle layers) | 41 % more uniform displacement at 1.25 m/s; no difference at 0.75–1.0 m/s | 9 young, 8 old | abstract | `franz2015` |
| Age (rat epimysium) | linear stiffness +98 % old vs young; thickness unchanged | rat | full | `gao2008` |
| Age, sex, BMI (lumbar MRE slip, healthy) | no association | 41 | partial | `hojo2026` |
| Hyaluronan | viscous shear negligible (0.4–15 Pa, R13c); hydrorelease −4 to −6 % gliding resistance | cadaver | full | `shiwaku2025`; R13c |
| Activation | smaller SOL–LG relative displacement with LG stimulated; 22 % more force | 11 | abstract | `finni2017` (R13c) |

**Reading (judgement).**
- Disease, scar and disuse change interface mobility by tens of per cent to several-fold.
- Healthy ageing has a weak, task-dependent effect where it has been measured. Nothing exists for the arm.
- Hyaluronan's mechanical role is to keep the layers from adhering, not to carry load.
- None of this is needed for the healthy baseline. It defines the range of a later "personalisation" parameter.

## 5. Best-informed interface law for the arm

### 5.1 Composite parameters

| Parameter | Value | Range (about 90 %, log-uniform) | Basis | Confidence |
|---|---|---|---|---|
| k_t, passive, quasi-static | **2 × 10⁶ Pa/m** **(derived)** | 5 × 10⁵ – 1 × 10⁷ | Four independent estimates: rat subcutis G/h with h = 0.3 mm, 3 × 10⁶ (`iatridis2003`); human SSCT, 5.6 × 10⁶, an upper analogue (`osamura2007`); rat pathway, active, 1.6–4.8 × 10⁶, an upper bound for passive (`bernabei2016`); MRE slip, ≲ 2–3 × 10⁶ dynamic (section 3.3). Geometric mean of the four, 2.7 × 10⁶ (computed here), lowered for the two upper-bound estimates | low; but see 5.2: it barely matters |
| τ_max, passive | **300 Pa** **(derived)** | 30–1000 | section 3.2: `tian2012`, `diong2019`, rat passive | moderate for the order of magnitude, low for the value |
| Saturation slip δ* = τ_max/k_t | 0.15 mm (computed here) | 0.003–2 mm | — | — |
| τ_max, activation term (optional, off by default) | τ_max(a) = τ_p + a·τ_a, a the larger activation of the pair; **τ_a ≈ 3 kPa** **(judgement)** | 1–10 kPa | rat active 3.4–10 kPa at 3 mm, not saturated (`bernabei2016`); human activation stiffens the coupling (`finni2017`) | low |
| Viscous part (optional) | parallel Maxwell branch, instantaneous/equilibrium 1.7, τ_v 2–4 s; slow anchor relaxation 30–110 s | — | `iatridis2003`; rate dependence of human SSCT (`filius2014`, `yoshii2008`) | low |
| Adhesion or scar | k_t and τ_max × 3 (pathway), up to × 8 (SSCT in CTS) | × 2–10 | `bernabei2016`, `osamura2007` | moderate (direction), low (size) |
| Damage beyond the physiological range | none in the baseline; mark slip beyond about 1× a pair's measured physiological slip as out of range | — | `vanhees2012`, `filius2014` | — |

**Why not move k_t further.** R13c's 10⁶ lies inside the composite range. P10 built 10⁶ as the default. The change to 2 × 10⁶ is within the uncertainty. Either is defensible; 2 × 10⁶ is the better-centred estimate, and the choice moves arm results very little (5.2).

### 5.2 What the arm is sensitive to (computed here)

- **The tail of the law.** For |δ| ≥ 3δ* the traction is within 0.5 % of τ_max, because 1 − tanh x ≤ 2e^(−2x). With δ* = 0.15 mm, that is beyond 0.45 mm of slip.
  - Biceps over brachialis slips 25–35 mm and brachioradialis over brachialis about 58 mm (R13c). Over more than 98 % of that the law is a constant traction τ_max opposing slip.
  - **Arm moments and fibre strains therefore depend on τ_max and the interface area, and hardly at all on k_t.**
- **The total interface force at saturation** (biceps over brachialis, about 40 cm², assumed):

  | τ_max | Force | Share of biceps' 260 N |
  |---|---|---|
  | 30 Pa | 0.12 N | 0.05 % |
  | 300 Pa | 1.2 N | 0.46 % |
  | 1000 Pa | 4 N | 1.5 % |
  | 3 kPa (active) | 12 N | 4.6 % |

  All are consistent with the human passive estimates (≤ 0.1 % to a few %) and the rat active figure (about 10 %).
- **A warning about the elastic law at large slip (judgement).**
  - Held at 120° of flexion, the tanh law keeps pulling with τ_max, because it is elastic about the rest pairing.
  - Real loose tissue relaxes within seconds to minutes (`iatridis2003`) and recovers fully after 15 min at sub-damage slips (`vanhees2012`).
  - For curls of 0.5–2 s the elastic law is adequate. For held postures, a slow anchor relaxation (the reference point drifts with time constant 30–110 s) would be more faithful. That is a later refinement.

### 5.3 Proposed rows for `reference/measurements/` (not written)

Columns as `k_multi_muscle_sliding_r10a.csv`. File name proposed: `k_multi_interface_shear_r14i.csv`.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
SSCT shear modulus (controls),"subsynovial connective tissue, human carpal tunnel, cadaver",2.7,kPa,1.8,SD,10,"10 specimens from 5 fresh-frozen cadavers without CTS; custom micro-tester",Abstract,abstract,"CTS patients 22.8 +/- 15.4 kPa (10 wrists, 8 patients). Upper analogue for intermuscular loose tissue.",osamura2007
SSCT maximum shear strength (controls),"subsynovial connective tissue, human carpal tunnel, cadaver",23.3,kPa,10.7,SD,10,same,Abstract,abstract,CTS 54.6 +/- 20.3 kPa.,osamura2007
SSCT energy ratio second/first ramp at 90 % physiological excursion,"subsynovial connective tissue, human, cadaver",0.84,ratio,0.11,SD,8,"8 fresh-frozen wrists (6 M 2 F), 60 y (40-88); FDS3 pulled at 2 mm/s; 15 min recovery",Table 1,full,"0.94 +/- 0.07 at 60 %; 0.68 +/- 0.11 at 120 %; step-wise damage from 90 %.",vanhees2012
gliding resistance after hydrorelease (TA aponeurotic fascia over epimysium),"interfascial loose tissue, human leg, cadaver",91.0,% of baseline,4.6,SD,6,"6 fresh-frozen donors, 12 legs, 82.5 y (72-90); 4 x 2.5 ml saline; baseline about 15 N tendon tension",Results text,full,"Control 97.4 +/- 1.3 %. TP over FDL 94.8 +/- 2.4 % (control 99.1 +/- 0.7 %). Absolute N not given.",shiwaku2025
semimembranosus displacement during passive dorsiflexion (knee extended),"remote myofascial coupling calf to thigh, human, in vivo",4.83,mm,2.04,SD,55,"55 adults (24 F 31 M), 25.4 +/- 3.9 y, BMI 23.1; prone, dynamometer; EMG-silent; ankle ROM 26.0 deg",Results,full,"GM soft tissue 24.36 +/- 7.58 mm; regression slope 0.115 mm/mm. Knee flexed 60 deg: SM 3.81 +/- 2.36, GM 21.43 +/- 6.87 mm, slope 0.141.",mohr2023
"TLF relative slip across the first loose plane, no-LBP (computed from shear strain x 2 mm)","thoracolumbar fascia, human, in vivo",1.40,mm,0.07,SEM (from strain SEM),50,"50 adults without LBP (24 M 26 F), 41.8 +/- 2.3 (SEM) y; 15 deg passive trunk flexion at 0.5 Hz",Methods (definition); Results,full,"Computed here from 70.2 +/- 3.6 % and the 2 mm sub-window spacing. LBP 1.13 mm (56.4 %). Women 75.4 %, men 64.7 %.",langevin2011
TLF shear strain reduction with injury plus movement restriction,"thoracolumbar fascia, pig, in vivo",52,% reduction vs control,not reported,not reported,20,"20 pigs, 5 per group, 8 weeks; passive hip flexion; RF ultrasound",Abstract; Results,partial,"Restriction alone reduced shear strain; injury plus restriction 28 % below restriction alone. Animal.",bishop2016
Achilles depth-dependent displacement difference in old vs young at 1.25 m/s,"intratendinous sliding (gastrocnemius vs soleus fascicles), human, in vivo",41,% smaller (old),not reported,not reported,17,"9 young (23.9 y), 8 old (69.9 y); treadmill walking 0.75-1.25 m/s; ultrasound",Abstract,abstract,No age difference at 0.75 and 1.0 m/s.,franz2015
"interface tangential stiffness k_t, composite (derived)","loose intermuscular connective tissue, human arm (model value)",2.0e6,Pa/m,5e5-1e7,range (about 90 %),not applicable,"derived from iatridis2003, osamura2007, bernabei2016 and an MRE slip bound",this report section 5.1,derived,"Model input, not a measurement; arm results insensitive to it beyond 0.5 mm slip.",r14i
"interface shear limit tau_max, passive, composite (derived)","loose intermuscular connective tissue, human arm (model value)",300,Pa,30-1000,range (about 90 %),not applicable,"derived from tian2012, diong2019 and rat passive transmission",this report section 5.1,derived,Model input; activation term 1-10 kPa proposed separately.,r14i
```

Subject metadata for `subjects/connective-tissue.toml` (proposed, not written): `osamura2007` (5 cadavers, ages not read; 8 patients), `vanhees2012` (8 wrists, 6 M 2 F, 60 y, 40–88), `shiwaku2025` (6 donors, 82.5 y, sex not reported), `mohr2023` (55, 24 F, 25.4 y), `bishop2016` (20 pigs), `franz2015` (9 + 8, by age), `yoshitake2018` (13 young men), `hojo2026` (41 healthy, 20 patients).

## 6. Which arm data would settle the parameters

Ranked by value for the cost **(judgement)**:

1. **Longitudinal ultrasound of biceps over brachialis** (anterior arm, 40–60 mm linear probe, speckle tracking across the plane).
   - Protocol:
     - passive elbow flexion 20–120° at 10°/s and 60°/s, EMG-silent;
     - passive forearm rotation at elbow 100° and 160° (biceps changes length, brachialis does not), as in `yoshitake2018`;
     - selective NMES (electrical stimulation through the skin) of biceps, recording brachialis displacement (the `finni2017` design).
   - Gives: slip δ(θ) along the interface, its distribution along the belly, and how much brachialis is dragged.
   - Fitting the 3-D model to it with τ_max free gives τ_max directly, because the drag is τ_max × area resisted by brachialis's stiffness.
   - 10–15 adults, both sexes, recorded age, BMI and arm circumference. Repeat for brachioradialis beside brachialis, from the lateral arm.
2. **The open `pallareslopez2026` dataset** (Figshare, CC BY 4.0, about 2 GB).
   - It needs the owner's approval to download (disk space).
   - Gives transverse boundary-to-humerus motion during reaching in 36 adults. That is a check of the model's cross-fibre coupling, not of slip.
3. **Yoshitake et al.'s numbers** (behind a paywall). The change in brachialis shear modulus per change in biceps length is a direct validation target for the full 3-D arm with the interface law. It is cheap once the paper is read.
4. **Cine PC MRI of the upper arm.**
   - Pappas et al.'s raw data may already show brachialis in the same plane: a data request to the Stanford lab.
   - A new acquisition would give both muscles' velocity fields through flexion. 1.5 T, about 10–15 min, 5–10 subjects.
5. **MR-elastography slip imaging of the upper arm.** The Mayo group already images FDP and thigh. It bounds k_t (section 3.3) and maps where the arm's interfaces slip and where they are bonded (septa, fleshy origins). That checks the interface table of R13c section 7.
6. **A cadaver pull test of the biceps–brachialis plane.**
   - Distal biceps tendon pulled at 2 and 60 mm/s against a fixed brachialis.
   - Repeated after the plane is dissected, so the difference is the interface force (the `vanhees2012` and `shiwaku2025` designs).
   - Gives τ(δ) over the real area, in N, with the area measured.
   - Fresh-frozen tissue, preferably donors under 70. It is an upper bound because cadaver loose tissue is more viscous.

## 7. Answers to the brief, plainly

- **Human biceps–brachialis, triceps-head or brachioradialis–brachialis sliding:** still unmeasured. One stiffness study shows biceps–brachialis force coupling exists.
- **Other human muscle pairs:** calf (1.7–3.7 mm aponeurosis shear at MVC; smaller with activation), quadriceps (RF moves more than VI; vasti stiffen with RF stretch), hamstrings (remote, 3.8–4.8 mm SM from 21–24 mm calf), forearm (FDP slip interfaces on MRE; FPL–FDP force ≤ 0.1 % MVC), pectorals (about 2.3 mm, one case), back (TLF 1.1–1.4 mm; lumbar MRE).
- **Elastography and imaging:** speckle tracking, cine PC MRI and MRE slip imaging all work in humans. Shear-wave elastography gives force coupling, not slip.
- **Cadaver shear tests:** human SSCT (G 2.7 kPa, strength 23 kPa, damage from 60–90 % of physiological excursion); hydrorelease of tibialis anterior fascia (−6 %). No cadaver test of a limb's intermuscular plane was found.
- **Age, injury, hyaluronan:** section 4.
- **Animal data with clear scaling:**
  - Interface *stress* (Pa) is an intensive quantity and may be carried across species if the tissue is alike.
  - Interface *stiffness per area* scales as 1/(layer thickness), and the saturation slip as the thickness. Human layers are thicker than rat, so human k_t should be lower than rat-derived values **(judgement)**.
  - This is why rat values were used only as upper bounds on k_t and as the stress scale for τ_max.
- **Human epimuscular force transmission:** small in health (≤ 0.1 % to a few %), larger with activation, tens of % in cerebral palsy and after surgery (section 2).

## 8. Access needed / data requests (for the owner to request later)

| Citation | DOI / URL | What it would give us | Who to ask |
|---|---|---|---|
| Yoshitake Y, Uchida D, Hirata K, Mayfield DL, Kanehisa H (2018). Mechanical interaction between neighboring muscles in human upper limb. J Biomech 73:250–254 (pages not verified) | 10.1016/j.jbiomech.2018.04.036; core.ac.uk/download/158602977.pdf returned 403 | BB and BRA shear moduli (kPa) by region, forearm position and elbow angle: the only arm validation target | publisher, library, or the authors (Kanehisa lab, NIFS Kanoya) |
| Finni T, Cronin NJ, Mayfield D, Lichtwark GA, Cresswell AG (2017). Effects of muscle activation on shear between human soleus and gastrocnemius muscles. Scand J Med Sci Sports 27(1):26–34 | 10.1111/sms.12615; JYX handle 123456789/54899 (server returned 503) | passive and active relative aponeurosis displacement in mm; how activation scales τ_max | retry JYX; or T. Finni (Jyväskylä) |
| Bojsen-Møller J et al. (2004) J Appl Physiol 97:1908; (2010) J Appl Physiol 109:1608 | 10.1152/japplphysiol.00084.2004; 10.1152/japplphysiol.01381.2009 (403 to this tool) | shear-versus-force curves; displacement with MG stimulation | journal site in a browser (APS opens back issues) |
| Tian M, Herbert RD, Hoang P, Gandevia SC, Bilston LE (2012). J Appl Physiol 113:517 | 10.1152/japplphysiol.00111.2012 | the soleus fascicle change and relative slip behind "< 5 N" | browser; or NeuRA (Herbert, Bilston) |
| Osamura N et al. (2007). Clin Biomech 22:999–1003 | 10.1016/j.clinbiomech.2007.07.009; PMC2040304 (bot check blocked this tool) | specimen thickness and area, test rate, the strain range of G: needed to turn G into k_t properly | read PMC in a browser |
| Iatridis JC et al. (2003). Connect Tissue Res 44:208 | 10.1080/03008200390244069 | the loose tissue's full stress–strain and relaxation data | library |
| Asakawa DS, Blemker SS, Gold GE, Delp SL (2002). J Biomech 35:1029 | 10.1016/S0021-9290(02)00048-9 | RF and VI displacements in mm (control vs transfer) | library |
| Pappas GP et al. (2002) raw cine PC MRI data | `pappas2002`; Stanford NMBL | brachialis velocity in the same oblique-sagittal plane as biceps: the first biceps–brachialis slip estimate | S. Delp lab (data request) |
| Pallarès-López et al. (2026) dataset | 10.6084/m9.figshare.31030252 (about 2 GB) | transverse triceps–brachialis boundary tracks, 36 adults | owner's approval to download (open, CC BY 4.0) |
| Namburi P et al. (2025) Efficient elastic tissue motions indicate general motor skill (Sci Rep 15:36532; preprint 10.1101/2025.02.25.636457) | as given | interface speeds in mm/s by group; data "on reasonable request" | P. Namburi, MIT |
| Hojo E et al. (2024). MRM, MRE slip imaging feasibility (FDP, thigh) | 10.1002/mrm.30087; PMC11142878 | FDP inter-compartment slip maps; an arm SII protocol | Mayo Clinic MRE group (Ehman, Yin) for upper-arm scans |
| Bernabei M, Maas H, van Dieën JH (2016) | `bernabei2016` | the interface area of the rat pathway, to normalise stiffness to Pa/m | H. Maas, VU Amsterdam |
| Shiwaku K et al. (2025). BMC Musculoskelet Disord 26:306 | 10.1186/s12891-025-08533-y | absolute gliding forces in N (only % given) | authors (Sapporo Medical University) |
| Franz JR, Thelen DG (2015). J Appl Physiol 119:242 | 10.1152/japplphysiol.00114.2015; PMC4526706 | depth-dependent displacements in mm by age | read PMC in a browser |

## 9. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| Why neighbouring muscles slide, and how far | Joints with different moment arms make neighbouring muscles move relative to each other by tens of mm; anatomy fills the gap with loose tissue rather than leaving a void | moment arms; muscle–tendon excursion (R13c's numbers) |
| What a bounded shear law means | A saturating interface is stiff for sub-mm slip and behaves like a constant traction beyond; at large slip only its limit matters | energy functions; contact (existing tissue chapters) |
| Measuring tissue sliding in living people | Speckle tracking, cine PC MRI, MRE slip imaging and shear-wave elastography: what each measures, with their errors | none beyond ultrasound basics |
| How much force crosses between muscles | Small in health, larger when active, large after scar; a model must allow all three | muscle force, activation |

## 10. Proposed labs (WASM-sized)

1. **Interface-law explorer.** Two blocks slide 30 mm; the reader varies k_t and τ_max and sees traction against slip and the total force over an area. It shows that above about 3δ* the curve is flat, so k_t stops mattering. A few hundred points; trivial compute.
2. **Shear wave across an interface.** A 1-D wave crosses a spring interface; the reader varies k_t and frequency and sees the jump that MRE detects (section 3.3). Analytic or a 1-D finite-difference grid of about 10³ cells.
3. **The Yoshitake test, later.** Two parallel 2-D muscles with separate tendons, one lengthened by a moving insertion, the interface law between them. The reader sees the neighbour's stress fall distally and rise proximally, and compares the signs with the measurement. A 2-D grid of about 10⁴ cells; seconds per solve in WASM.

## 11. Proposed Lean statements

What can honestly be proved:
- **Saturation bound.** For x ≥ 0, 0 ≤ 1 − tanh x ≤ 2e^(−2x). Hence for |δ| ≥ c·τ_max/k_t, |τ(δ)| ≥ τ_max(1 − 2e^(−2c)). This proves the insensitivity claim of 5.2.
- **Force bound.** For any slip field on an interface of area A, the total tangential force is at most τ_max·A. (R13c's boundedness property, integrated.)
- **Spring-interface transmission.** For two identical elastic half-spaces with a tangential spring k_t, the displacement jump of a normally incident time-harmonic shear wave is (Gκ/k_t)/sqrt(1 + (Gκ/2k_t)²) times the incident amplitude. Then: it decreases monotonically in k_t, it tends to 0 as k_t → ∞, and it tends to 2 as k_t → 0. This is algebra over ℂ once the wave equation's plane-wave solution is assumed.

What must be tested instead:
- That the arm's moments and fibre strains change by less than a set tolerance when k_t moves over 5 × 10⁵ – 10⁷ at fixed τ_max (a simulation sweep).
- That the 3-D model reproduces the sign pattern of `yoshitake2018`.
- That modelled biceps–brachialis slip matches a future ultrasound measurement.

## Sources

Existing registry ids used: `pallareslopez2026`, `pappas2002`, `langevin2011`, `wilke2020`, `zhao2024`, `tian2012`, `heroux2021`, `diong2019`, `bernabei2016`, `maas2010`, `maas2019`, `gao2008`, `fede2018`, `osamura2007`, `filius2014`, `debruin2011`, `guimberteau2025`, `murray2000`.

Ids proposed by R13c and still to be added (cited as there): `iatridis2003`, `cowman2015`, `finni2023`, `finni2017`, `bojsenmoller2004`, `bojsenmoller2010`, `dilley2003`, `yoshii2009`.

New sources:

| Proposed id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `yoshitake2018` | Yoshitake Y, Uchida D, Hirata K, Mayfield DL, Kanehisa H (2018). Mechanical interaction between neighboring muscles in human upper limb: evidence for epimuscular myofascial force transmission in humans. Journal of Biomechanics 73 (pages not verified) | 10.1016/j.jbiomech.2018.04.036 | closed | abstract |
| `namburi2025` | Namburi P et al. (2025). Efficient elastic tissue motions indicate general motor skill. Scientific Reports 15:36532 (as cited by `pallareslopez2026`); preprint bioRxiv | 10.1101/2025.02.25.636457 | preprint (licence not read) | partial (first half of the preprint) |
| `asakawa2002` | Asakawa DS, Blemker SS, Gold GE, Delp SL (2002). In vivo motion of the rectus femoris muscle after tendon transfer surgery. Journal of Biomechanics 35(8):1029–1037 | 10.1016/S0021-9290(02)00048-9 | closed | abstract |
| `mohr2023` | Mohr L, Vogt L, Thiel C, Behringer M, Wilke J (2023). Myofascial force transmission between the calf and the dorsal thigh is dependent on knee angle: an ultrasound study. Scientific Reports 13:3738 | 10.1038/s41598-023-30407-3; PMC9988973 | CC BY 4.0 | full (methods, results, table 1; read through a page summary) |
| `hojo2026` | Hojo E, Ito D, Sui Y, Shan X, Rossman P, Manduca A, Powell GM, An KN, Ehman RL, et al. (2026). Reduced lumbar myofascial mobility in chronic low back pain quantified using MR elastography-based slip interface imaging. European Radiology Experimental 10:148 | 10.1186/s41747-026-00812-0; PMC13631199 | CC BY 4.0 | partial (abstract, aims, methods excerpt) |
| `hojo2024` | Hojo E, Sui Y, Shan X, Zheng K, Rossman P, Manduca A, Powell GM, An KN, Zhao KD, Bauer BA, Ehman RL, et al. (2024). MR elastography-based slip interface imaging (SII) for functional assessment of myofascial interfaces: a feasibility study. Magnetic Resonance in Medicine | 10.1002/mrm.30087; PMC11142878 | closed (NIH manuscript in PMC) | abstract |
| `vanhees2012` | Vanhees M, Morizaki Y, Thoreson AR, Larson D, Zhao C, An KN, Amadio PC (2012). The effect of displacement on the mechanical properties of human cadaver subsynovial connective tissue. Journal of Orthopaedic Research 30(11):1732–1737 | 10.1002/jor.22143; PMC3417089 | NIH author manuscript | full (methods, results, table 1, discussion opening) |
| `yamaguchi2008` | Yamaguchi T, Osamura N, Zhao C, Zobitz ME, An KN, Amadio PC (2008). The mechanical properties of the rabbit carpal tunnel subsynovial connective tissue. Journal of Biomechanics 41(1):153–157 (pages not verified) | 10.1016/j.jbiomech.2007.06.004; PMC2635883 | NIH author manuscript | abstract |
| `yoshii2008` | Yoshii Y, Zhao C, Henderson J, Zhao KD, Zobitz ME, An KN, Amadio PC (2008). Effects of carpal tunnel release on the relative motion of tendon, nerve, and subsynovial connective tissue in a human cadaver model. Clinical Biomechanics 23(9) | 10.1016/j.clinbiomech.2008.06.006; PMC2828934 | NIH author manuscript | abstract |
| `shiwaku2025` | Shiwaku K, Otsubo H, Suzuki D, Pirri C, Kodesho T, Kamiya T, Taniguchi K, Ohnishi H, Teramoto A, Stecco C (2025). Biomechanical effects of fascial hydrorelease: a cadaveric study. BMC Musculoskeletal Disorders 26:306 (correction 26:579) | 10.1186/s12891-025-08533-y; PMC11951565 | CC BY-NC-ND 4.0 (derived values only; no verbatim copy) | full (text; figures not seen) |
| `bishop2016` | Bishop JH, Fox JR, Maple R, Loretan C, Badger GJ, Henry SM, Vizzard MA, Langevin HM (2016). Ultrasound evaluation of the combined effects of thoracolumbar fascia injury and movement restriction in a porcine model. PLoS ONE 11(1):e0147393 | 10.1371/journal.pone.0147393; PMC4731465; data Dryad 10.5061/dryad.7kk48 | CC BY 4.0 | partial (abstract, methods, results text) |
| `franz2015` | Franz JR, Thelen DG (2015). Depth-dependent variations in Achilles tendon deformations with age are associated with reduced plantarflexor performance during walking. Journal of Applied Physiology 119(3):242–249 | 10.1152/japplphysiol.00114.2015; PMC4526706 | closed (NIH manuscript) | abstract |
| `tijs2015` | Tijs C, van Dieën JH, Maas H (2015). Effects of epimuscular myofascial force transmission on sarcomere length of passive muscles in the rat hindlimb. Physiological Reports 3(11):e12608 | 10.14814/phy2.12608; PMC4673637 | CC BY | partial (abstract, conclusions); not used for numbers |
| `yanase2021` | Yanase K, Yagi M, Nakao S, et al. (2021). Epimuscular myofascial force transmission from biarticular rectus femoris elongation increases shear modulus of monoarticular quadriceps muscles. Journal of Biomechanics 122:110421 | 10.1016/j.jbiomech.2021.110421 | closed | abstract |
| `kodesho2024` | Kodesho T, Kato T, Nakao G, et al. (2024). Effects of superficial tissue and intermuscular connections on rectus femoris muscle shear modulus heterogeneity. Journal of Ultrasound | 10.1007/s40477-022-00769-x; PMC11333411 | closed | abstract |
| `kaya2019` | Kaya CS, Bilgili F, Akalan NE, Temelli Y, Ateş F, Yucesoy CA (2019). Intraoperative experiments combined with gait analyses indicate that active state rather than passive dominates the spastic gracilis muscle's joint movement limiting effect in cerebral palsy. Clinical Biomechanics 68 | 10.1016/j.clinbiomech.2019.06.005 | closed | abstract |
| `ates2018` | Ateş F, Temelli Y, Yucesoy CA (2018). Effects of antagonistic and synergistic muscles' co-activation on mechanics of activated spastic semitendinosus in children with cerebral palsy. Human Movement Science 57 | 10.1016/j.humov.2017.11.011 | closed | abstract |
| `kretschmer2026` | Kretschmer L, Wilke J (2026). Remote changes of mechanical stiffness following local stretching or contraction: a systematic review with meta-analysis. Sports Medicine – Open | 10.1186/s40798-026-01030-z; PMC13230384 | CC BY (stated OA; not read) | abstract |
| `kim2019` | Living versus cadaver fascial plane injection (search summary only; authors and venue not verified) | researchgate 335763905 | — | record |
| `korstanje2010` | Korstanje JWH et al. (2010). Development and validation of ultrasound speckle tracking to quantify tendon displacement. Journal of Biomechanics | (record; DOI not read) | — | record |
| `jensen2015` | Jensen ER, Morrow DA, Felmlee JP, Odegard GM, Kaufman KR (2015). Error analysis of cine phase contrast MRI velocity measurements used for strain calculation. Journal of Biomechanics 48 | 10.1016/j.jbiomech.2014.10.035; PMC4274255 | NIH manuscript | abstract |
