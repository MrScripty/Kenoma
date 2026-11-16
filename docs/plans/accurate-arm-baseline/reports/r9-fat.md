# R9: fat in the arm (research round F1)

Collected on 2026-11-16 by four delegated literature tasks and merged by the lead. The repository owner wrote: "our model does not include fat yet. This may change some of the phyical behaviour." This round asks four questions. How much fat does the arm hold, and where? What are its mechanical properties? What does it change in the arm's mechanics? How do other models include it? It then proposes how fat could enter the composite model (decision D8). It builds nothing. No code, spec, register, chapter, plan, issue or ledger file was changed. The only change outside `reference/` is this report.

**How to read the labels.** Every number below was read in this round, in the source named by its id. The source's read depth is in the registry, `reference/sources/fat.toml`:

- `full`: the methods and the parts the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs (`reference/sources/README.md`; issue I41).
- `registry`: only the bibliographic record was read.

"As quoted" marks a number read in one paper and attributed by it to another. "Computed here" marks this project's arithmetic. **(judgement)** marks a reading of the evidence that no single source states.

## What was added

| Table (`reference/measurements/`) | Rows | Contents |
|---|---|---|
| `g_multi_arm_subcutaneous_fat_r9.csv` | 107 | Subcutaneous fat thickness by site over the upper arm and forearm (ultrasound, skinfold, dissection), skin thickness at the same sites, the superficial fascia within the fat, and reference skinfolds and arm circumference by age and sex |
| `g_multi_arm_fat_composition_r9.csv` | 65 | Fat share of arm segment mass and volume (DXA, cadaver dissection), tissue densities, intramuscular fat fraction of the upper-arm muscles, and regressions of fat on anthropometry |
| `g_multi_wobbling_mass_r9.csv` | 55 | Soft-tissue (wobbling) mass shares, oscillation frequencies, damping and connection stiffness; effect on impact loads |
| `k_multi_adipose_mechanics_r9.csv` | 48 | Density of adipose tissue and lipid; hyperelastic, viscoelastic and acoustic constants of subcutaneous fat (human, and animal flagged as such) |
| `k_multi_skin_fascia_mechanics_r9.csv` | 26 | Thickness and stiffness of arm and forearm skin; brachial and antebrachial fascia thickness; fascia sliding and lubrication |
| `k_multi_fat_mechanical_effects_r9.csv` | 51 | Changes in segment mass with obesity and weight loss; soft-tissue artefact on the humerus against BMI; intramuscular fat and force; external pressure on muscle; cooling |
| `k_multi_fat_in_models_r9.csv` | 105 | Fat constants of published models, with each model's law, its stated origin and its validation |

- **Format.** All seven tables use the long format of data round 3: `quantity, group, value, unit, spread, spread_type, n, condition, locator, read_depth, note, source_id`. Every row is one physical line.
- **Sources.** 118 new entries in `reference/sources/fat.toml`: 62 full, 47 abstract, 7 registry, 2 not read.
- **Subject records.** 88 new records in `reference/measurements/subjects/fat.toml`. The records of `chambers2010` (eight groups), `saul2015`, `pain2006`, `neumann2023` and `dumas2017` now also name the new tables they appear in.
- **Check.** `python3 tools/book/sources.py check` passes (812 sources).
- **New prefix.** `k_` is new: "soft-tissue layers and fat: mechanics, effects and models". The prefix table of `book/src/appendix/data.md` has no `k_` row; like the missing `i_` and `j_` rows (issue I40), it needs one when the book is next edited.

## Summary

1. **The model already carries the arm's fat as mass.** The 1D arm's segment masses, centres of mass and radii of gyration are whole-segment values for living people (`deleva1996`), so they include those people's fat, rigidly attached to bone. What the model lacks is fat as a separate body. It cannot change its fat for another person, nor let its fat deform, slide or press.
2. **How much fat the model's arm holds (judgement):**
   - The model's man is 22 years old, 1.73 m and 65 kg, with 22.2 % whole-body fat (`nagaoka2002`). That is about the 30th percentile of US men aged 20–39 (`borrud2010`).
   - Adipose tissue is about 25 % of upper-arm mass (about 0.44 kg of 1.76 kg) and about 15 % of forearm mass (about 0.16 kg of 1.05 kg).
   - Mid-upper-arm subcutaneous fat is 4–6 mm thick depending on side; forearm fat is about 1.5 mm; skin about 2 mm lies over both.
   - Intramuscular fat in healthy upper-arm muscles is 6.6–7.8 % by MRI signal fat fraction, which includes a measurement floor.
3. **What fat changes in this model's behaviour, ranked** (detail in section 4):
   - **Moderate, and only for personalisation:** segment mass and inertia.
   - **Moderate, and only for validation:** fat enlarges the error of the skin-marker measurements the model is judged against.
   - **Small:** intramuscular fat's effect on force per area in young adults.
   - **Negligible** for the slow, muscle-driven motions the model simulates: wobbling of soft tissue relative to bone, confinement of muscle bulging by fat, padding, and heat.
4. **Recommendation (staged):**
   - **(a)** Split each 1D segment's mass into a fat part and the rest, without changing the totals now. This costs little and is what personalisation needs.
   - **(b)** A subcutaneous layer in the tissue arm: isotropic, nearly incompressible neo-Hookean, μ about 0.5 kPa (sensitivity range 0.1–3 kPa), bonded to the skin and to a deep fascia that slides frictionlessly on muscle. It is worth building only when the tissue arm meets external contact, or must reproduce the arm's surface. It is expensive (thin layers on a 5 mm lattice), and the evidence says it will not change joint moments measurably.
   - **(c)** Intramuscular fat: not warranted for the composite young adult. Record it as a later scalar correction of effective specific tension for older or obese arms.

## 1. How much fat, and where: what is measured, and how well

### 1.1 Definitions that decide whether two numbers can be compared

- **A skinfold is not a fat thickness.**
  - A caliper skinfold is a compressed double fold of skin and fat.
  - The ratio of skinfold to ultrasound fat thickness varies several-fold between people (`muller2016`, `sengeis2019`).
  - Clauser's cadavers (`clauser1969`): dissected triceps fat 8.23 mm (SD 5.22, n 13 men).
  - Clauser also quotes the Lee and Ng (1965) conversion, fat = 0.89 × skinfold − 0.44 mm. It makes one layer about as thick as the double fold, so it is suspect. It is recorded as quoted and not used.
- **Ultrasound reports differ in what they include.**
  - `maruyama1991` and `yuasa1987` give skin plus fat.
  - `sim2014`, `gibney2010` and `tai2026` give skin separately.
  - `muller2016` and `sengeis2019` measure fat alone, uncompressed, at 1450 m/s. This is the current standard and the best single-layer method.
- **DXA and dissection measure different things.**
  - DXA "fat" is lipid mass. Dissection "adipose tissue" is the whole tissue, of which lipid is 0.54–0.85 by mass, rising with adiposity (`martin1994`, abstract).
  - No source read gives the lipid fraction of arm adipose tissue in particular.
- **The NHANES DXA arm includes the hand** (`borrud2010`).

### 1.2 Subcutaneous thickness by site

| Site | Young men | Young women | Source and method |
|---|---|---|---|
| Upper arm, upper third: anterior / lateral / posterior / medial | 6.92 / 4.84 / 5.00 / 3.73 mm (SD 1.6–2.7) | 13.54 / 7.54 / 8.70 / 7.72 | `maruyama1991`, B-mode 7.5 MHz, skin + fat; 59 men (21.9 y, 62.7 kg, 9.5 % fat), 66 women |
| Upper arm, lower third: same order | 5.09 / 3.11 / 4.85 / 3.92 | 10.54 / 5.53 / 10.27 / 9.34 | same |
| Forearm, upper third | 2.27 / 2.79 / 2.42 / 2.44 | 3.30 / 5.27 / 4.05 / 4.76 | same |
| Forearm, lower third | 2.34 / 2.27 / 2.48 / 2.13 | 3.49 / 3.29 / 3.44 / 3.79 | same |
| Posterolateral upper arm, fat only | 4.06 mm (whole group 5.50, SD 2.68; women 7.19) | | `sim2014`, 156 Korean adults with diabetes, 62 y; skin 2.00 mm |
| Posterolateral upper arm, fat only, by BMI | <25: 7.7 (3.9); 25–30: 9.9; ≥30: 13.5 mm | | `gibney2010` (rows from its CC BY supplement), 388 US adults with diabetes; skin 2.05–2.39 mm |
| Distal triceps / brachioradialis, fat only | 2.3 / 0.5 mm (medians) | 6.0 / 2.1 | `sengeis2019`, elite judokas |
| Triceps skinfold (double fold) | 14.3 mm, men 20–29 (median 12.7; P5–P95 5.0–29.4) | 21.8 | `mcdowell2008`, NHANES 2003–06 |

- **Women.** Women are thicker at all 16 sites of `maruyama1991` (p < 0.01).
- **Superficial fascia.** A superficial fascia splits the fat into superficial and deep layers. It is 0.40 mm thick (anterior) to 0.53 mm (posterior) in the upper arm and about 0.40 mm in the forearm (`pirri2022`).
- **Deep fascia.** Under the fat, the brachial fascia is 0.60–0.61 mm thick in front and 0.80–0.81 mm behind; the antebrachial fascia is 0.70–0.72 mm everywhere (`pirri2021`, 25 adults, 50 arms, ultrasound).

**Composite estimate for the model's man (judgement).** Single-layer fat at mid upper arm is anterior 5 mm (range 2–9), posterior 6 (3–10), lateral 4 (1.5–7) and medial 4 (1.5–7). At mid forearm it is about 1.5 mm (0.5–3) on every side. About 2 mm of skin lies over both. The evidence is moderate behind the upper arm (three ultrasound studies) and weak for the other sides and the forearm (one study, skin included).

### 1.3 Fat share of segment mass and volume

- **DXA (`borrud2010`, NHANES 1999–2004, right arm with hand, fat ÷ arm mass).**
  - Men: 16–19 y 21.5 %; 20–39 y 23.8 % (P5/P25/P50/P75/P95 14.1/19.0/23.2/27.7/35.8); 40–59 y 26.5 %; 60–79 y 29.8 %; 80+ 30.9 %.
  - Women, same adult age bands: 40.5, 43.9, 46.9 and 45.0 %.
  - Arm % fat over whole-body % fat is 0.91–0.97 in men and 1.07–1.11 in women.
  - At 22.2 % whole-body fat, the model's arm-plus-hand lipid share is therefore about 20 %.
- **Dissection (`marfelljones1984`, the Brussels cadavers; 6 embalmed, 3 men and 3 women, 16–79 y; read from the scanned thesis tables).** Mean adipose share:
  - Upper arm: 37.1 % (SD 17.2) left and 35.9 % (15.8) right by mass; 39.9 and 38.6 % by volume.
  - Forearm: 25.3 and 21.8 % by mass; 27.7 and 24.2 % by volume.
  - The rest: skin 6.6–9.0 %, muscle 42 % (upper arm) and 50–53 % (forearm), bone 15–17 %.
  - Ranges are 5–53 % (upper arm) and 2–46 % (forearm). In every donor the forearm share is 0.6–0.7 of the upper-arm share.
  - The one young donor (a man of 16, 80 kg) has 33–35 % in the upper arm and 20–21 % in the forearm.
  - This "adipose" includes fat found during muscle dissection, so it contains most intermuscular fat.
- **Densities.** Adipose 957 kg/m³ (computed here from the same data) and 961 kg/m³ (`clauser1969`, preserved tissue). The volume share therefore runs 2.5–3 points above the mass share.

**Composite estimate (judgement).**
- Upper arm: adipose about 25 % of mass (15–35 %) and about 27 % of volume, about 0.44 kg. The Marfell-Jones regression, given triceps skinfold 12.7 mm and acromiale–radiale 32 cm, gives 406 g (23 %).
- Forearm: about 15 % of mass (8–22 %) and about 17 % of volume, about 0.16 kg.
- The evidence is weak in number: six embalmed donors, and DXA that includes the hand. It is consistent between the two methods once lipid is distinguished from adipose tissue.

### 1.4 Intermuscular and intramuscular fat

- **Intermuscular fat.** No arm value was read.
  - `ruan2007` has upper-arm and forearm MRI slice values, but only its abstract could be read.
  - `gallagher2005` gives 44–58 g of intermuscular fat per kg of total adipose tissue, whole-body (abstract).
  - **(judgement)** It is a few per cent of the arm's adipose tissue in lean young men, of order 10–30 g in the upper arm.
- **Intramuscular fat** (`hooijmans2022`, 15 healthy controls, median 38 y, 4-point Dixon MRI; values checked against the raw Table 2).
  - Median signal fat fraction: brachialis 7.8 % (6.8–11.8), biceps 7.6 % (6.6–9.9), triceps 6.6 % (5.9–9.3).
  - These include the method's floor and are not lipid mass.
  - `zoller2025` gives biceps 9.3 % (SD 2.1) in people of median age 80.
  - No forearm or deltoid control values, and no age, sex or BMI dependence for arm muscles, were found in open sources.

### 1.5 Variation with sex, BMI and age

| Factor | Size | Source |
|---|---|---|
| Sex | Women 1.5–2.6× the upper-arm fat of men. At equal age and BMI, +3.3 mm (Sim). DXA arm fat 40.5 % vs 23.8 % | `maruyama1991`, `sengeis2019`, `sim2014`, `borrud2010` |
| BMI | +0.40 mm of upper-arm fat per kg/m² (Sim); about 4 mm per 10 kg/m² (Gibney) | `sim2014`, `gibney2010` |
| Age | −0.29 mm per decade at fixed sex and BMI. DXA arm fat share +3 points per 20 years in men. Men's triceps skinfold is flat from 20 to 79 | `sim2014`, `borrud2010`, `mcdowell2008` |
| Training | In athletes BMI does not predict fat thickness | `sengeis2019`, `muller2016` |

In athletes BMI fails to predict fat, so a personalised model should drive fat from body-fat percentage (or fat mass), not from BMI.

## 2. Mechanical properties of subcutaneous fat, skin and fascia

### 2.1 Fat: constants as measured, as initial shear modulus μ

| Tissue and test | Constant | μ (computed here where marked) | Source |
|---|---|---|---|
| Human subcutaneous fat, uniaxial tension, n 19 | Initial E 1.6 (0.8) kPa → 11.7 (6.4) kPa at 30 % strain | 0.53 kPa initially; tangent 3.9 kPa at 30 % (computed here) | `alkhouli2013` (abstract) |
| Human abdominal fat, biaxial tension (Sommer 2013), fitted | Neo-Hookean ground c 9.47 Pa plus three exponential fibre families, k1 0.429 kPa, k2 11.6; too stiff in shear | n/a | `lanzl2025` |
| Human vs porcine, tension, as quoted | Cauchy stress at 15 % stretch: human 2.5 kPa, porcine 0.1 kPa. Human ultimate biaxial 10–13 kPa at stretch 1.21; +50 % stress per 10× rate | n/a | `lanzl2022` |
| Breast fat, indentation and polynomial fit, as quoted | E 3.25 (0.91) kPa; C10 0.31 kPa, C01 0.30 kPa | 1.08 kPa; 1.22 kPa (computed here) | `teixeira2023` (quoting Samani 2007, Samani and Plewes 2004) |
| Human plantar fat, compression, room temperature | Ogden μ 0.07–0.14 kPa, α −4 to −8. Prony g1 0.58 (τ 0.39 s), g2 0.18 (τ about 63 s). E0 0.25–0.73 kPa at 7 %/s, 1.6–2.0 kPa at 700 %/s; 75 % of stress relaxes in 300 s | 0.07–0.14 kPa | `pettenuzzo2023` |
| Porcine fat, oscillatory shear, 0.1 % strain | Gd 14.9 (4.8) kPa at 20 °C and 10 rad/s; 7.5 kPa at 37 °C; 5.6 kPa at 0.1 rad/s. Power-law exponent 0.21. Linear only to 0.1 % strain; history-independent to 0.15 | Extrapolates to about 1.8 kPa at 0.01 rad/s (computed here) | `geerligs2010` (thesis) |
| Ovine fat, confined compression | Aggregate modulus: long-term 10.3 kPa; short-term 18–29 kPa (preconditioned / not) | n/a | `gefen2007` (abstract) |
| Human arm in vivo, ultrasound-probe indentation, n 95 | Apparent fat E 22–37 kPa; muscle 53–118 kPa (from the fitted inverse moduli) | n/a: apparent compressive moduli inflated by the wide probe | `neumann2023` |
| Human abdomen in vivo, skin + fat + muscle lumped | Ogden c 6.6 kPa | 3.3 kPa | `remus2024` |

**Why the constants scatter a hundredfold:**
- **Rate and relaxation.** Fat loses about 75 % of its stress in 300 s, and its shear modulus falls a decade in 100 s.
- **Strain level.** It is linear only to 0.1 % in shear.
- **Test mode.** Shear is far softer than tension or compression, and a fit to one mode fails in another (`lanzl2025`).
- **Preconditioning.** Gefen's short-term modulus falls from 28.9 to 18.1 kPa.
- **Species.** Even the sign of the difference between human and porcine fat differs between studies.
- **Temperature.** Fat is about half as stiff at 37 °C in shear; there is no effect in compression.
- **Site.** Plantar and breast fat are built differently from limb fat.

**Not measured:**
- Arm subcutaneous fat ex vivo, or by elastography of the fat itself.
- The effect of BMI on fat stiffness.
- The paywalled Ogden constants for non-plantar human fat: Comley and Fleck 2012, Sun 2021, Calvo-Gallego 2018 (registered as leads).

**For a quasi-static, nearly incompressible solid:** take an isotropic, isochoric neo-Hookean law with μ about 0.5 kPa. That is about a tenth of the model's muscle ground substance (5.23 kPa, `eby2015`). Use a sensitivity range of 0.1–3 kPa. Where large tensile stretch of fat matters, `lanzl2025`'s ground-plus-fibre law is the alternative.

### 2.2 Density and bulk behaviour

- **Density.**
  - Lipid 900.7 kg/m³ and fat-free mass 1100 kg/m³ (the Siri constants, as quoted in `levitt2007`).
  - Adipose tissue 925–970 kg/m³ (`martin1994`, abstract, 6 dissected cadavers); 957 kg/m³ (Marfell-Jones, computed here); 961 kg/m³ (`clauser1969`); 950 kg/m³ (`cardoso2012`, compiled); 920 kg/m³ (`levitt2007`, model).
  - The tissue arm is massless, so density matters only for mass accounting in proposal (a). Use the dissection value, about 0.96 g/cm³, because it is the arm's own adipose tissue, unlike the lipid-only 0.90.
- **Bulk modulus.** No quasi-static bulk modulus or Poisson ratio of fat was found.
  - Speed of sound 1468–1488 m/s at 950 kg/m³ gives K = ρc² = 2.05–2.10 GPa (computed here). That is an upper bound at ultrasonic frequency.
  - Over minutes fat drains fluid: the confined aggregate modulus is only about 10 kPa (`gefen2007`).
  - Published models assume ν 0.495–0.499.
  - Nothing argues against the near-incompressibility the tissue arm already uses (section 5.2).

### 2.3 Skin

- **Thickness.**
  - Forearm dermis: 0.84–0.87 mm at 18 MHz (`santiago2022`, n 140).
  - Forearm and upper-arm dermis: about 1.61 mm, full skin about 1.73 mm, at 50 MHz (`wang2025skin`, n 74).
  - Upper-arm skin: 2.0–2.4 mm (`sim2014`, `gibney2010`).
  - The twofold spread comes from the method.
- **Stiffness.**
  - Volar forearm in vivo: apparent E 15.8, 17.6 and 25.2 kPa from three devices (`junker2023`). That is μ of about 5–8 kPa for skin and subcutis lumped.
  - Skin's resting tension and pre-stress are large in vivo: 5.6–11.4 N/m and 28–92 kPa (`flynn2011`, `flynn2011b`, abstracts).
  - A neo-Hookean law cannot fit skin in tension.

### 2.4 Deep fascia and its sliding on muscle

- **Thickness:** see section 1.2 (`pirri2021`).
- **Stiffness of the arm's fascia:** not measured. The only datum read is the tensile strength of rabbit fascia.
- **Friction between fascia and muscle:** not measured in humans. `stredanska2024` (review) states that no study has measured those forces. A proxy is rabbit fascia sliding on silicone with hyaluronan: coefficient 0.029–0.056.
- **Relative sliding, measured outside the arm:**
  - Thoracolumbar shear strain of about 70 % across a 2 mm layer, about 1.4 mm of sliding per 15° flexion cycle (`langevin2011`; computed here).
  - In the thigh, the superficial fascia moves 13 % as far as the muscle (0.7 of 5.7 mm) and the skin not at all (`wilke2020`).
- **Lubricant:** fascia attached to muscle (deltoid) holds 6 µg/g of hyaluronan, against 35 µg/g in fascia lata (`fede2018`).
- **Attachments:** the brachial fascia is partly free to glide, but is tied at the epicondyles and the intermuscular septa.
- **Not measured:** any tangential shear stiffness of this interface.

## 3. What other models do

| Approach | Models (source ids) | Fat constant | Origin as stated | Validation |
|---|---|---|---|---|
| **Rigid share:** fat lumped into rigid segment mass | MoBL-ARMS (`saul2015`; humerus 1.998 kg for a 75 kg man); Holzbaur 2005 (`holzbaur2005`, kinematic, no inertia); Kenoma now | none | segment tables | as for the models |
| **Wobbling mass:** all soft tissue (muscle, fat, skin) is a second body on springs and dampers | `pain2006`, `wilson2006`; `dumas2017` (abstract) | Soft-tissue share: shank 67.5 %, thigh 75.7 %, trunk 89.6 %. `wilson2006` F = (−kx − bẋ)\|x\|, k 306–384, b 0.6–6.2 (the header's "×10⁻³" leaves the scale ambiguous). Stiffness 2.3–55.5 kN/m at 10–30 Hz | Both share the Clarys and Marfell-Jones cadaver split; the springs are fitted to force-plate data | `pain2006`: thigh soft-tissue motion 2.8 cm (model) vs 3.2 (0.9) cm (measured); peak ground force 16.2 body weights, and 40.5 with all soft tissue fixed to bone |
| **Separate fat layer** | `chen2026` (hand and forearm), `lee2022` (2D upper-arm section under a cuff), `sengeh2016` (skin and fat together), `vathulya2026`, `wang2021buttock`, `jia2023`; `segain2024`, `linderganz2007`, `aldirini2016` (abstracts) | μ from 0.53 kPa (`chen2026` Fat1, from `sims2010`) to Ogden μ 49/9/40 kPa (`chen2026` Fat3, from `wei2020`). `segain2024`: 537 Pa against muscle 1675 Pa. `lee2022`: E 37 kPa (fat), 55 kPa (muscle) | Mostly reused from breast, buttock or hand models | `chen2026`: the choice of fat law moved R² from below zero to 0.972 at one forearm site, and the set that fitted best there gave R² 0.344 at another. `sengeh2016`: 7 (3) % force error at 14 held-out sites, with fat as stiff as muscle |
| **Fat given muscle's constants** | `ramasamy2018` (constants of `rohrle2017`), `mordhorst2015` (constants of `heidlauf2013`), `schiebl2025` (G 4 kPa) | as muscle | the authors say it "yields a very compliant behaviour for the fat/skin tissue" (`mordhorst2015`) | `schiebl2025`: lumped FE arm within a factor of 2 of measured cuff stiffness; body-fat % correlated weakly with that stiffness (\|r\| ≤ 0.30) |
| **One bulk "flesh" law** | PIPER (`liu2023`, μ 3 kPa, via Comley and Fleck 2012); `doherty2022` (arm flesh C1 3.4–3.6 kPa); `ranger2023` (c 5.4–10.5 kPa); `henao2020`, `atehortua2026` (C10 11.6 kPa from `affagard2015`) | 3–12 kPa | calibration to indentation, or reuse | PIPER: seat-pan peak pressure −6.4 % against measurement |
| **Fat infiltrated into muscle** | `rahemi2015` (3D gastrocnemius) | W = 0.13e6 (I1 − 3) Pa, so μ 260 kPa, stiffer than the muscle base material; κ 0.25e6 against 1.0e6 for muscle | breast model (Tanner 2006) and heel pad (Natali 2012) | none: "25% and 45% decrease in force for 10% and 20% of fat accumulation" |

What the published models show:
- **The constants disagree.** Across the models read, fat's shear modulus spans 0.5 to 260 kPa.
  - Four models make fat softer than muscle and four make it equal.
  - Three make it stiffer, one of them a hundredfold stiffer (`rahemi2015`).
  - Measurements on fat itself put it 3–10 times softer in shear than this model's muscle.
- **The constants are reused, not measured.** Muscle constants are copied onto fat in three models, and fat is lumped with no identity of its own in six. Two models reuse one buttock fit unchanged. None of the arm models measured arm fat.
- **The arm stays rigid, even in whole-body wobbling-mass models** (`wilson2006`, Table 1). No musculoskeletal model of the arm read here gives fat its own compliant body.
- **Mechanical effects found:**
  - On surface pressure and indentation force: thicker fat spread seat load, with peak pressure falling from 0.149 to 0.052 MPa as fat went from 6 to 30 mm (`wang2021buttock`).
  - On impact loads: `pain2006`.
  - **No model read shows subcutaneous fat changing quasi-static muscle force or a moment arm.**
- **Not obtained:** the THUMS, GHBMC and VIVA+ adipose material cards (not openly published, or in a supplement that could not be fetched).

## 4. What fat changes in this model's behaviour, ranked by size

The model as it stands: a 65 kg man; segment masses from `deleva1996`, which include fat; muscle-driven motions of 1–1.5 s with up to a 1 kg load; a quasi-static, massless tissue arm of nine muscles with no external contact.

| Rank | Effect | Size, with evidence | Matters for |
|---|---|---|---|
| 1 | **Segment mass, centre of mass and inertia** | Already included as rigid mass for de Leva's lean young men. Between people it is moderate. `matrangola2008` (19 obese men, MRI): 13.8 % weight loss cut forearm mass 9.5 % and upper-arm mass 15.7 %, but moved centre of mass and long-axis radius of gyration by at most 1.4 % of segment length. In older adults the obese forearm share is 8–14 % lower and the upper-arm share −0.4 to +6.9 % different (`chambers2010`, computed here). Obese men's upper arm is 3.64 % of body mass (`matrangola2008`) against de Leva's 2.71 %. Fat lies outside the muscle, so as a shell at about 48 mm it holds roughly 28 % of the upper arm's long-axis inertia with 25 % of its mass, and about 18 % of the forearm's (computed here) | Personalisation; humeral and forearm rotation inertia |
| 2 | **Error of the measurements the model is judged against** | Skin-marker artefact on the humerus grows with BMI: axial-rotation error 4.4–4.9° larger with BMI > 25, elevation error about 1° ("of little practical significance"; `hamming2012`, bone pins, n 19). Baseline errors are 1–2° in elevation and 5–14° (up to 30°) in axial rotation. Skin markers miss 20–48 % of true axial rotation (`cutti2005`, abstract) | Validation: read marker-based humeral rotation against the cohort's BMI (D8) |
| 3 | **Muscle contraction moving segment mass** (not fat as such) | Shank centre of mass moved 1.1–1.7 cm on contraction; long-axis inertia +5 %, transverse −8 % (`pain2001jab`, n 3). If the forearm moved 1 cm by analogy, the elbow's gravity torque would change by about 2 % (computed here) | A later tissue arm that carries its own mass |
| 4 | **Intramuscular fat lowering force per area** | Small at 22 y. Healthy arm muscles have 6.6–7.8 % signal fat fraction, and the model's specific tension (`saul2015`) was fitted to young men's MRI volumes that include it **(judgement:** bias of 1–2 %). Larger with age and obesity: r = 0.26 between muscle attenuation and specific force in 2627 people aged 70–79 (`goodpaster2001`, abstract); fat causes a tension deficit beyond simple replacement (`biltz2020`, mice); obese older fibres lose about 50 % of power (`choi2016`, abstract). No human slope of % force per % fat was found; the 25 %/45 % of `rahemi2015` is a model's | Personalisation by age and obesity |
| 5 | **Soft tissue wobbling relative to bone** | Negligible for these motions. Forearm soft tissue 0.87 kg (0.83 of segment mass, the split of `pain2002`), natural frequency 13.4 Hz (`pain2002`, one man), so k = 6.2 kN/m (within `dumas2017`'s 2.3–55.5 kN/m). Damping ratio 0.46 (from `behling2021`, runners' leg). Hanging, it sags 1.4 mm on bone. A 1.5 s reach (dominant frequency below 1 Hz) gives a frequency ratio of about 0.05: its inertial force is in error by about 0.25 %, against forces dominated by gravity (all computed here). It becomes large only in impacts: soft tissue carries 70 % of the forearm's energy in a palm strike (`pain2002`), and joint loads fall by up to about 50 % against a rigid model (`pain2006`) | Not now; impacts or ballistic motions of under about 0.25 s |
| 6 | **Fat confining muscle bulging** | Negligible. Measured external loads do lower muscle force: 1.3 N/cm² gives −4.8 % (rat, `siebert2014`); a 108 N calf sling gives −4.8 %, 59 N gives −3.2 % (n.s.) (`siebert2018`); a 5–10 kg sling gives no change (`ryan2020b`). But a fat sleeve of μ 0.5 kPa, 5 mm thick at radius 45 mm and 5 % hoop strain, presses with about 8 Pa (E·ε·t/R, with E = 3μ; computed here), three orders of magnitude below those loads. Skin pre-tension (5.6–11.4 N/m over R 50 mm gives 110–230 Pa) and the deep fascia (stiffness unmeasured) are the layers that could confine muscle, and even they are far below 13 kPa | The tissue arm's muscle shape: fascia, not fat |
| 7 | **Padding and contact over bone** | Matters only under external contact. Over the olecranon and epicondyles no thickness or pressure was found. Elsewhere thicker fat spreads load (`wang2021buttock`) | A future external load (support, cuff, grasp) |
| 8 | **Added mass inside the muscle; heat** | Negligible. Added mass changed muscle work only at 85–123 % of muscle mass (`ross2020`, rat). Fat delays cooling (`otte2002`), but the model has no temperature | none |

Moment arms and lines of action: no source read suggests that subcutaneous or intramuscular fat changes them in healthy arms. Where the evidence says an effect is small, it says so in the sources' own words:
- The stiffness of wobbling-mass connections changed peak force by under 1 % (`challis2008`).
- Upper-body mass barely affects the impact peak (`liu2000`).
- The BMI effect on elevation error is "of little practical significance" (`hamming2012`).
- A 59 N sling had no significant effect (`siebert2018`).
- Weight loss moved centre of mass and radius of gyration by at most 1.4 % (`matrangola2008`).

## 5. Staged proposal for adding fat to the composite model

Proposals for the owner and a later modelling round. Nothing is changed by them.

### 5.1 (a) The fat share of segment mass and inertia in the 1D arm

**What.**
- Keep each segment's total mass, centre of mass and radii of gyration as they are (`deleva1996`).
- Record a split of each segment's mass into an adipose part and the rest:
  - **Upper arm:** adipose 25 % of mass, range 15–35 %.
  - **Forearm:** 15 %, range 8–22 %.
  - **Hand:** no data read.
  - **Basis:** `marfelljones1984` for the forearm-to-upper-arm ratio (0.6–0.7); `borrud2010` for the level at 22.2 % whole-body fat; adipose density 0.96 g/cm³.
- Give the adipose part its own centre and inertia, as a cylindrical shell over the segment's muscle with the site thicknesses of section 1.2. The lean part is then the total less the shell.
- In the forearm, split the shell between the radius-borne and ulna-borne parts in the same ratio as the existing `radius_share_of_forearm` (0.1745; chosen), since the measured thickness is nearly uniform around the forearm.

**Why now.** Totals unchanged means no result moves. The split is what personalisation needs (D8): changing body fat then changes the shell, and with it mass and, more than in proportion, long-axis inertia.

**Tests against measurement:**
- The split reproduces de Leva's totals exactly (identity).
- A change of whole-body fat reproduces `matrangola2008`'s segment mass changes (−9.5 % forearm, −15.7 % upper arm for −13.8 % body mass) to within their spread. It must also leave centre of mass and radius of gyration within 1.4 % of length.
- The arm's fat-to-whole-body ratio stays within 0.91–0.97 for men (`borrud2010`).
- Varying segment mass by Clauser's SD (`clauser1969`, 0.22 and 0.15 % of body mass) on the existing whole-arm reach gives the sensitivity of the reach's work and peak activations to segment mass. That bounds how much fat-driven mass error can matter.

**Cost.** Small: about ten spec values with register entries, a builder function, and two tests. No change to the solver.

**Wobbling mass.** Not proposed. Its effect on the model's motions is about 0.25 % (rank 5). Keep the calculation of rank 5 as a check: if a future motion has energy above about 3 Hz, or an impact, revisit it.

### 5.2 (b) A subcutaneous layer in the tissue arm

**What.** A sleeve between the outer surfaces of the muscle bodies (with the deep fascia) and the skin.
- **Geometry.**
  - **Outer surface.** The atlas has no arm skin of its own. Its whole-body skin surface, FJ2810, has not been downloaded (`r4-atlas-geometry.md`). Either download it and clip it to the arm, or build the outer surface by offsetting the muscle envelope by the site thicknesses of section 1.2.
  - **Thickness, upper arm:** about 5 mm anterior, 6 posterior, 4 lateral and medial.
  - **Thickness, forearm:** about 1.5 mm.
  - **Check.** The offset sleeve's volume should match the 27 % (upper arm) and 17 % (forearm) volume shares within their ranges.
- **Law.** Isotropic, nearly incompressible, isochoric neo-Hookean: W = (μ/2)(Ī₁ − 3) plus the existing volumetric term, with no fibres. This is the tissue arm's existing ground-substance law with the fibre energy set to zero, so no new law is needed.
  - **μ = 500 Pa.** Basis: `alkhouli2013`'s human initial 0.53 kPa (abstract), the quoted breast-fat 1.1–1.2 kPa, and the relaxed (quasi-static) porcine shear extrapolation of about 1.8 kPa at 20 °C, which halves at 37 °C (`geerligs2010`). The test range is 0.1–3 kPa.
  - **Bulk modulus K = 1e7 Pa.** That is the same ratio to μ (about 2e4) that the muscle uses (1e8 to 5230). With μ this small a fat solid barely changes volume under any load the arm puts on it. No quasi-static bulk measurement exists (section 2.2).
  - **Rate.** If the tissue arm's rate-dependent solve is used, a Prony term of g about 0.6 and τ about 0.4 s is the only measured human value. It is plantar fat (`pettenuzzo2023`) and so an analogue.
- **Skin.** Optional: a 1.5–2 mm layer of μ about 5 kPa (`junker2023`, lumped with subcutis). Real skin is pre-stressed and fibrous (`flynn2011`); add a fibre term and pre-stretch only if skin stretch becomes a claim.
- **Interfaces.**
  - Bond the fat to the skin and to the deep fascia.
  - Let the fascia slide on the muscles without friction. The tissue arm's contact is already frictionless, and the only proxy coefficient is ≤ 0.05.
  - Tie the fascia to bone at the epicondyles and along the intermuscular septa.
  - The deep fascia itself (0.6–0.8 mm, `pirri2021`) has no measured stiffness. Using the tendon/fascia μ 5e4 Pa of `blemker2005` would be an analogue and must be marked so.
- **Mass.** None. The tissue arm stays massless, and the fat's mass is in the segments, as (a) records.

**Tests against measurement:**
1. **Layer thickness by site** after building, against `maruyama1991` less skin, `sim2014` and `muller2016`.
2. **Indentation.**
   - Normal probe force against displacement on the upper arm and forearm, against `neumann2023`'s effective moduli (apparent; compare like with like, probe size included).
   - Forearm indentation forces of `chen2026` (0.62, 2.83 and 1.43 N at three sites, one man).
   - This is the one test that would check μ_fat in the arm itself.
3. **Muscle force and elbow moment with and without the layer,** across the full range and full activation. Expected: < 0.1 % change (rank 6). A larger change would mean the layer is wrong, not that fat matters.
4. **Volume:** the fat's volume change under the arm's motions stays within acceptance claim A7.
5. **Sliding:** relative displacement of fascia and muscle in elbow flexion. The only measurement is an analogue (thigh: fascia moves 13 % as far as muscle, `wilke2020`).

**Cost.** Large, for little effect on today's claims.
- **The lattice is too coarse.** The layer is 1.5–6 mm thick, so on the 5 mm lattice it is at most one cube through. The forearm's 1.5 mm cannot be resolved at all. It needs a finer or conforming mesh, or a shell (two-surface) formulation.
- **It adds bodies.** One sleeve per segment would add several thousand nodes. It also needs a new tie (fat to fascia), a fascia surface with its bone ties, and the skin geometry.
- **It earns its cost** when the tissue arm must carry an external load (a support, a cuff, a grasp, a contact) or must produce the arm's surface for the 3D tool. It does not earn it for joint moments or motions.

### 5.3 (c) Intramuscular fat

**Not warranted for the composite young adult.** Its 6.6–7.8 % signal fat fraction lies inside the MRI volumes to which the specific tension was fitted (`saul2015`, `holzbaur2007vol`). Counting it again would double-count it. It is also within the measurement floor of `hooijmans2022`.

**For later personalisation:** a scalar.
- Effective specific tension = fitted value × (1 − f_IMF + f_IMF,ref) / (1 − f_IMF,ref) for an arm whose fat fraction f_IMF exceeds the young-adult reference f_IMF,ref (about 7 %).
- Optionally add a further deficit if human data appear (none was found; `biltz2020` is mouse).
- Do not mix fat into the 3D ground substance as `rahemi2015` does. Its fat (μ 260 kPa) is about 500 times stiffer in shear than the fat measured in section 2.1, and 50 times stiffer than this model's muscle ground substance, and the result is unvalidated.

**Tests.**
- Strength by age against the existing strength tables (`c_decostre2015_table1_wrist_torque_by_age_sex.csv`, `c_freylaw2012_table1_subjects.csv`), with each cohort's fat fraction where recorded.
- The correction must not move the young-adult moments (`c_holzbaur2007mom_table1_max_isometric_moments.csv`).

**Cost.** Small for the scalar, but the data to drive it (arm-muscle fat fraction by age, sex and BMI) are not yet in hand.

## 6. Data that would later let fat vary with body composition

Recorded now (D8), not built:
- `sim2014`:
  - Upper-arm fat (mm) = −0.614 − 0.029·age + 3.345·female + 0.403·BMI (adjusted R² 0.632).
  - Skin (mm) = 1.284 − 0.002·age − 0.283·female + 0.029·BMI.
  - 156 adults with diabetes, 62 y. The form transfers; refit the constants on healthy adults.
- `marfelljones1984`, n 6, so use the form and refit it:
  - Upper-arm adipose (g) = 24.08·triceps skinfold (mm) − 14.46·acromiale–radiale (cm) + 562.4 (R² 0.80, SEE 154 g).
  - Forearm adipose (g) = 14.82·forearm skinfold (mm) − 11.13·radiale–stylion (cm) + 307.4 (R² 0.82, SEE 49 g).
- `borrud2010`: arm fat percentage by sex, age band and percentile, and the arm-to-whole-body fat ratio by sex.
- `maruyama1991`: ratios between sites, to spread one mean thickness around the arm. Percentage fat correlates with mean thickness at r 0.91 (men) and 0.83 (women).
- `mcdowell2008`: triceps skinfold and arm circumference by age and sex (NHANES 2003–06).
- `matrangola2008`, `chambers2010`: segment mass, centre of mass and inertia against weight loss and obesity. Together with the round-3 DXA segment tables (`merrill2019`, `chambers2010` in `g_multi_segment_inertia_round3.csv`), these test any composition-driven mass model.
- `hooijmans2022`, `zoller2025`: young-to-middle-aged and 80-year-old arm-muscle fat fractions; nothing in between, and no sex or BMI effect.

**Still missing:**
- Compression-free ultrasound arm fat by BMI stratum in healthy adults (`storchle2017`, abstract; the full text was refused).
- Arm intermuscular fat (`ruan2007`, abstract).
- Arm fat in mid-arm MRI or CT of young adults.
- The lipid fraction of arm adipose tissue.
- Forearm skin thickness by sex.
- Arm-muscle fat fraction by age, sex and BMI.
- Any stiffness of arm fat or brachial fascia.
- The open Multis data set (`neumann2023`; Neumann 2018, Sci Data, 10.1038/sdata.2018.193). It gives per-subject skin, fat and muscle thickness and indentation for 100 people with demographics. It is the most useful single lead for both personalisation and test 2 of (b).

## 7. Leads not read (DOIs in the registry where registered)

- **Paywalled, with constants in the full text:** Sommer 2013 (`sommer2013fat`), Comley and Fleck 2012 (`comley2012`), Alkhouli 2013 (full text), Sun 2021, Calvo-Gallego 2018, Samani 2007, Samani and Plewes 2004, Gefen 2007, Flynn 2011 (both papers).
- **Open, but refused automated download:** Comley and Fleck 2010 (`comley2010`, publisher), Störchle 2017, Ruan 2007, Gallagher 2005, Clarys and Marfell-Jones 1986 (`clarys1986`, Wayne State).
- **Open, but blocked by a bot check:** the HAL copies of Blache 2017, Dumas 2017, Begon 2017, Segain 2024 and Affagard 2015.
- **Open, not yet read:** Wei 2020 (hand FE with a fat layer, 10.1007/s10439-019-02439-2); Neumann 2018 and Schimmoeller 2020 (Sci Data, the Multis data sets); Warner and Heller 2025 (humeral axial-rotation artefact, 10.1016/j.jbiomech.2025.112893).
- **Wobbling-mass sources, abstracts only:** Wakeling and Nigg 2001 and 2002 (soft-tissue frequency and damping of the leg); Schmitt and Günther 2011 (wobbling-mass ratios); Gruber 1998, Liu and Nigg 2000, Gittoes and Kerwin 2006 (`gruber1998`, `liu2000`, `gittoes2006jab`).
- **Caveats on rows recorded:**
  - `wilson2006`'s spring constants are as printed under an ambiguous "×10⁻³" header.
  - `chen2026`'s Fat1–Fat3 labels are taken from the row order of its Table 4.
  - `rahemi2015`'s fat constant is read from an equation image. Its 25 % and 45 % force losses were checked verbatim in the page text.
  - `stutzig2019` and `ryan2019` probably report one experiment, so do not count them twice.
