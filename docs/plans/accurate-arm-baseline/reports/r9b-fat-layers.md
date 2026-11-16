# R9b: layers, attachment, mechanics and distribution of arm fat (research round F2)

Collected on 2026-11-16. Three literature tasks were delegated and merged by the lead; the lead processed the two open data sets. This round follows F1 (`r9-fat.md`) and does not repeat it.

The owner asked: "Do we have sufficient research about fat, such as its types, physical properties, distribution, adhesion to other tissues, etc?" F1 covered:
- amounts and thickness by site;
- the fat share of segment mass;
- intramuscular fat percentages;
- generic adipose moduli;
- density;
- skin and fascia sliding.

This round gathers what F1 was thin on: the layers of fat, how fat attaches to other tissues, complete mechanical constants, and how thickness varies around and along the arm.

It builds nothing. No code, spec, register, chapter, plan, issue or ledger file was changed. The only change outside `reference/` is this report.

**How to read the labels.** These follow F1. Read depths are in the registry (`reference/sources/fat.toml`):
- `full`: the methods and the parts the numbers come from were read in the raw text.
- `abstract`: only the abstract was read; its numbers are leads.
- `registry`: only the bibliographic record was read.
- "As quoted": a number read in one paper and attributed by it to another.
- "Computed here": this project's arithmetic.
- **(judgement)**: a reading that no single source states.

## What was added

| Table (`reference/measurements/`) | Rows | Contents |
|---|---|---|
| `g_multi_arm_fat_thickness_open_data_r9b.csv` | 175 | Computed here from two open data sets. **MULTIS in vivo** (`neumann2018`): skin and fat thickness at 24 upper-arm and forearm sites of 100 adults, by sex, by BMI class, for young lean men, as ratios between sides, as a regression on age, sex and BMI, and the fat share of the mid-segment section. **SIO** (`hohne2025sio`): skin-to-muscle-label distances for both arms of the Visible Human Male, and why they are not a fat map |
| `k_multi_fat_layers_attachment_r9b.csv` | 86 | Superficial and deep adipose tissue, the superficial fascia, lobules and septa, retinacula cutis, and skin sliding over the elbow and the forearm bones |
| `k_multi_adipose_mechanics_r9b.csv` | 87 | Hyperelastic and viscoelastic constants of human and porcine subcutaneous fat (full texts of Sommer 2013, Comley and Fleck 2010 and 2012, Calvo-Gallego 2018), in vivo elastography, anisotropy, temperature, and effects of BMI, age and sex |
| `g_multi_arm_fat_distribution_r9b.csv` | 104 | Segment mean subcutaneous fat of the upper arm, forearm and hand; arm sites by BMI group in women; sex ratio by MRI; deltoid and forearm sections; MRI fat fraction of fat; arm intermuscular fat; lipid inside triceps fibres; brown fat |

- **Format.** All four tables use the long format of F1: `quantity, group, value, unit, spread, spread_type, n, condition, locator, read_depth, note, source_id`. Every row is one physical line with 12 columns.
- **Prefixes.** `k_` for soft-tissue layers and mechanics, `g_` for amounts and distribution, as in F1. The book's prefix table still lacks a `k_` row (F1; issue I40).
- **Sources.** 56 new entries in `reference/sources/fat.toml`: 36 full, 15 abstract, 4 registry, 1 not read.
  - Read further and upgraded: `sommer2013fat` (abstract to full), `comley2012` (registry to full), `comley2010` (not read to full), `calvogallego2018` (abstract to full).
  - Notes extended: `pirri2022`, `storchle2017`, `ruan2007`, `gallagher2005`. Also `neumann2018` (in `arm-muscle-geometry.toml`) and `hohne2025sio` (in `arm-connective-tissue.toml`), which now say what was processed.
- **Subject records.** 55 new records in `reference/measurements/subjects/fat.toml`. The `pirri2022` record now also names the layers table.
- **Check.** `python3 tools/book/sources.py check` passes at every commit (1177 sources).

## Short answer to the owner's question

**Is the research sufficient? For the model's stages (a) and (b), now yes. For (c) it is sufficient to decide, not to personalise. For a few things it is still not sufficient anywhere in the open literature.**

1. **Mass and inertia, stage (a): sufficient.**
   - The amount of arm fat is consistent across three methods: F1's dissection and DXA, and this round's MULTIS sections. MULTIS puts subcutaneous fat at 22 % of the mid-upper-arm section and 14 % of the mid-forearm section in young lean men.
   - Its split into subcutaneous and intermuscular fat is now measured: intermuscular fat is 2–5 % of arm fat.
   - Its dependence on age, sex and BMI is measured in 100 healthy adults.
2. **A subcutaneous layer, stage (b): sufficient for a first build.**
   - **Thickness.** Measured around and along the arm, by sex and BMI, in 100 living adults.
   - **Quasi-static stiffness.** Measured on human tissue: a relaxed shear modulus of 0.37–0.47 kPa (`calvogallego2018`, computed here). This confirms F1's μ ≈ 0.5 kPa.
   - **Relaxation spectra.** Measured on human tissue.
   - **Interfaces.** Their character is known: skin is bonded to the superficial fat, and the fat glides on the deep fascia through a loose layer. Skin sliding over bone is measured at the elbow and forearm.
   - **Still missing:** arm-specific fat stiffness; the stiffness or strength of any interface; the SAT:DAT split in the arm.
3. **Intramuscular fat, stage (c): sufficient to keep F1's decision (do not model it in the young composite). Not sufficient to personalise.**
   - Lipid inside triceps fibres is only 0.14–0.22 % of fibre volume (`koh2017`).
   - So the 6.6–7.8 % MRI fat fraction of healthy arm muscles is fat outside the fibres plus the method's floor.
   - No open source gives arm-muscle fat by age, sex or BMI.
4. **Not in any open source found:**
   - the stiffness of arm fat itself;
   - peel or adhesion strength at any skin–fat–fascia interface in humans;
   - the density, angle and thickness of the arm's retinacula cutis;
   - the separate thicknesses of superficial and deep fat in the arm;
   - arm intermuscular fat in lean young adults;
   - the lipid fraction of arm fat.

## 1. Types and layers of fat in the limb

### 1.1 Superficial fat, the membranous layer, deep fat

- **The arm has both layers, separated by the superficial fascia.**
  - `pirri2022` (30 adults, ultrasound) saw the superficial fascia at all 8 arm and forearm sites, splitting superficial fat (SAT) from deep fat (DAT).
  - It is linear, laminate or bi-laminate, doubled over the posterior arm, and merges with the deep fascia toward the wrist.
  - Its thickness correlates with BMI (r 0.32–0.37).
  - Its thickness is 0.40–0.53 mm (F1).
- **The deep layer in the arm is "generally modest"** (`melfa2026`, as quoted). Deep lamellar fat collects posterolaterally and anterolaterally (`cala2024`, quoting Miotto 2018).
- **Most body regions have two layers.** Buttocks, palms and soles have the superficial layer only (`sakamoto2025`, restating `nakajima2004`). That the arm has two is consistent with `pirri2022`.
- **Membranous-layer thickness elsewhere:**
  - whole body, histology: 39–189 µm, with two or three components in the arm (`abuhijleh2006`, abstract);
  - abdomen: 847 µm (`lancerotto2011`, abstract);
  - thigh, histology: 147 µm (`pirri2022elastic`).
  - Ultrasound reads this layer about three times thicker than histology does (`fede2025`).
- **Composition and stiffness of the membranous layer:**
  - It is about 13 % elastic fibres by area, against 1.1 % in the fascia lata (`pirri2022elastic`).
  - In tension it has E 1.6–3.2 MPa (abdomen) and 12.8–24.9 MPa (back), twice as stiff side to side as lengthwise. It breaks at 38–47 % strain and keeps 37 % of its stress after 300 s (`berardo2024`, trunk).
  - It is a membrane four orders of magnitude stiffer than the fat around it.
- **Fibrous bands in the upper arm** (`li2011`, 25 adults, lateral upper arm):
  - About 2.1 horizontal bands cross the subcutaneous layer, each 0.48 mm thick.
  - They make up 22 % of the layer's area in a layer 8.2 mm thick.
  - The arm has fewer bands than the thigh (2.9) or the calf (2.4).
  - The bands are continuous with the dermis and the epimysium.
- **SAT:DAT thickness ratio in the arm: not measured.** No source gives the two layers' thicknesses separately in the arm or forearm, or where the deep layer thins out. A preprint notes that the clean split "is often lost" around the limbs (`francalancia2026`).

### 1.2 Lobules and septa

All of these are from sites other than the arm:
- **Superficial fat:** round lobules between short vertical septa that are close together.
- **Deep fat:** flat lobules between oblique septa that are far apart. Abdominal circularity is 0.86 against 0.47 (`lancerotto2011`, abstract; `sakamoto2025`; `markman1987`, abstract).
- **The septal network** is tortuous, not a set of planes (`querleux2002`, abstract).
- **Adipocyte diameter** plateaus at 111 µm (thigh) and 126 µm (buttock) as BMI rises (`ye2022`, meta-analysis). Porcine adipocytes are 77 µm (`comley2010`).
- **Not measured at any limb site:** lobule diameter, septum thickness or spacing.

### 1.3 Fat between muscles and inside them

**Fat between muscles (intermuscular, below the deep fascia)** (`gallagher2014`; whole-body MRI; 92 adults with type 2 diabetes, about 58 y, BMI about 32):
- The arms hold 0.07–0.13 kg of it, against 2.3–3.4 kg of subcutaneous fat. So it is 2–5 % of arm fat (computed here).
- It did not fall with weight loss.
- At 3 %, F1's 0.44 kg of upper-arm fat contains about 13 g **(judgement)**, within F1's guess of 10–30 g.
- No value for lean young adults: `ruan2007`, `gallagher2005` and `gallagher2009` were refused again.

**Fat inside muscle against lipid inside fibres** (definitions from `spence2026`):
- MRI "intramuscular fat" mixes lipid inside fibres, fat between fibres and fascicles, and some fat between muscles.
- Only proton spectroscopy separates lipid inside fibres from lipid outside them.
- **In the triceps of 10 elite young skiers** (`koh2017`, electron microscopy):
  - Lipid droplets inside fibres are 0.22 % (type 1) and 0.14 % (type 2) of fibre volume, a quarter of the vastus lateralis value.
  - 85–97 % of it lies between the myofibrils.
- **(judgement)** The 6.6–7.8 % Dixon fat fraction of healthy arm muscles (`hooijmans2022`, F1) is therefore almost entirely fat outside the fibres plus the method's floor.

### 1.4 Elbow fat pads (R10a cross-check)

- Nothing new beyond `kato2025` and `mercer2007` (R10a, section 7).
- One lead (Zou 2014, in Chinese; anterior fat pad about 3.1 mm on radiographs) was seen only in a search-engine summary. No number was taken.

### 1.5 Brown or beige fat

**None in the arm proper.** Cold-activated brown fat lies in the cervical, supraclavicular, axillary, mediastinal and paraspinal depots:
- 67 % of it is in the first three (`leitner2017`, abstract);
- `kulterer2022`; `carpentier2023` (review).

The axillary depot sits at the root of the limb, outside the model's arm. Supraclavicular fat has an MRI fat fraction of 75 %, against about 90 % for fat under the skin (`franz2018`). **Negligible for the model.**

## 2. How fat is attached

### 2.1 Retinacula cutis (skin ligaments)

- **Structure** (`fede2025`, `si2023`, `nash2004` and `herlin2015` abstracts, `francalancia2026`):
  - The superficial retinacula, from the dermis to the superficial fascia, are short, vertical and dense.
  - The deep retinacula, from the superficial to the deep fascia, are rare, thin and oblique.
  - They hold collagen and elastin.
- **At the elbow** (`francalancia2026`, preprint, cadavers):
  - The retinacula are tight at the mid-lateral elbow and in the cubital fossa.
  - Over the olecranon they are thin and filmy, so the skin there is loosely tethered.
- **Stiffness**, back, 12 fresh female cadavers, 5 N pull (`si2023`): superficial retinacula 5.3–5.8 mm/N (about 0.18 N/mm); deep retinacula 7.5–19.3 mm/N (0.05–0.13 N/mm). The width of the tested strip is not given, so this cannot be turned into a stress or an interface stiffness per area.
- **Strength**, buttock (`rudolph2019`, abstract): the force to break the septa between the dermis and the superficial fascia is 38.5 N (SD 26.3) in men and 23.3 N (10.2) in women. Specimen size is unknown.
- **Not measured anywhere:** density per cm², angle, length or thickness of the arm's retinacula.

### 2.2 Bond of fat to skin, superficial fascia and deep fascia

- **Qualitative consensus** (`fede2025`, `si2023`, `sakamoto2025`):
  - The superficial fat is strongly bound to the skin and moves with it.
  - The deep fat is a loose gliding plane over the deep fascia.
- **No peel test, adhesion energy or interface shear strength for any human skin–fat or fat–fascia interface was found** (all three agents searched).

### 2.3 Sliding of skin over bone and fascia in the arm

- **Elbow flexion** (`choi2023`, 40 living adults, radiographic markers):
  - Total skin movement relative to the elbow axis is 19, 34, 51 and 79 mm at a quarter, half, three quarters and full flexion.
  - Single markers moved from −56 mm (ventral forearm near the elbow) to +29 mm (ventral upper arm near the elbow).
  - Skin on the flexor side moves away from the joint, and on the extensor side toward it.
  - Flexion angles are not reported, so no mm per degree can be computed.
- **Forearm rotation** (`kulesh2015`, 34 cadaveric limb pairs):
  - Relative to the radius, the proximal dorsal skin moves 31, 62 and 81 mm at 10, 30 and 70° of pronation, about 3 mm per degree near neutral (computed here).
  - Over the ulnar border the skin moves only 1–4 mm relative to the ulna.
  - In every position skin moved more than fascia, and fascia more than muscle.
- **Upper arm:**
  - No directional data on skin sliding over the humerus exist; `lavaill2022` assumed 0 ± 4 mm.
  - F1's `hamming2012` and `cutti2005` give the angular error.
  - An open data set (`pallareslopez2026`) tracks the humerus in a probe strapped to the skin and could give skin-on-humerus sliding. It was not processed.

## 3. Mechanical properties

### 3.1 Hyperelastic constants (human unless flagged)

| Source and test | Law and constants | μ (initial shear modulus) | Quality |
|---|---|---|---|
| `calvogallego2018`: abdomen, one woman, 57 y, 138 specimens; unconfined compression to 50 %; 37 °C; preconditioned | First-order Ogden. Internal-variable model at equilibrium: μ 0.115 kPa (IQR 0.069–0.176), α 8.2. Quasi-linear model at 50 %/s: instantaneous μ 4.78 kPa, α 8.5 | **Relaxed 0.47 kPa (IVV) and 0.37 kPa (QLV long-term)**, computed here | full; human; one donor |
| `sommer2013fat`: abdomen, 9 donors, 49 y, BMI 28; 37 °C; preconditioned | Neo-Hookean ground plus one dispersed fibre family. Biaxial: c 0.3 (SD 0.2), k1 0.8, k2 47.3, φ 47°, κ 0.09. Shear: c 0.02, k1 0.3. Combined: c 0.2, k1 9.5, k2 129 | c is μ: 0.3 kPa in tension, 0.02 kPa in shear | full; human. **Units of c and k1 are not printed; kPa is inferred** from the stress scale of Fig. 7. One law fitted to one mode fails in the other |
| `sommer2013fat`: failure | Ultimate stress 10 (SD 6) kPa transversal and 13 (11) longitudinal, at stretch 1.21 | n/a | full; replaces F1's second-hand values |
| `fontanella2022`: abdomen, 19 severely obese patients, BMI 46; frozen; room temperature; confined spherical indentation | Ogden μ 17.5 kPa, α 10.1; D printed as 65.66 /kPa (probably misprinted) | 17.5 kPa | full; outlier (confined, 50 % strain, frozen, obese) |
| `comley2012` (porcine jowl, 25 °C) | Ogden α 23; μ 0.4 kPa at 0–10 /s, 1.7 at 20–260 /s, 1120 at 1000–5700 /s; E about 1 kPa; tension and compression symmetric; locks up at about 25 % strain | 0.4 kPa quasi-static | full; animal |
| `comley2010` (porcine micromechanics) | The septa contribute only 31–90 Pa to E of about 1 kPa; the cell-wall network sets the small-strain modulus | n/a | full; animal |
| Sun 2021, as quoted in `horgan2022ogden` | Human Ogden exponents 5.6 and 13.4 (which mode each is from is not stated) | n/a | as quoted |

**Reading (judgement).**
- The two human quasi-static data sets at 37 °C (Calvo-Gallego, compression, relaxed; Sommer, tension) agree on μ of about 0.3–0.5 kPa.
- Comley's porcine 0.4 kPa agrees.
- F1's choice of μ = 0.5 kPa, from an abstract and from analogues, now rests on human full texts.
- Shear is softer (Sommer c 0.02 kPa, if the units are kPa). The sensitivity range of 0.1–3 kPa stays.

### 3.2 Viscoelasticity

- **Relaxation spectra, human:**
  - `calvogallego2018`, quasi-linear: g = 0.654, 0.222, 0.049, 0.024 and 0.023 at τ = 0.01, 0.1, 1, 10 and 100 s, with g∞ 0.018. About 70 % of the stress relaxes within seconds and more than 90 % within 15 min. The constants did not depend on the ramp rate (50–70 %/s).
  - `fontanella2022`: γ1 0.60 (τ 1.41 s), γ2 0.26 (τ 52.6 s), so γ∞ 0.14.
  - F1's plantar fat: γ∞ 0.24.
  - `sommer2013fat`: 39–58 % of the peak shear stress remains after 5 min (from a figure, one donor).
- **Rate:**
  - In Sommer's biaxial tests, 10 times faster stretching gave +50 % stress and 20 times faster +100 %.
  - In Juliar's rheometry G′ rose 3.4-fold from 1 to 100 rad/s: 10.6, 12.7 and 35.8 kPa at 1, 10 and 100 rad/s, 0.1 % strain, 37 °C, in 16 obese donors (`juliar2020`).
- **Reading (judgement).** The equilibrium fraction depends on the mode, from 0.01–0.02 in unconfined compression to about 0.4 in shear after 5 min. For a quasi-static arm the relaxed modulus is the right one. If the rate-dependent solve is used, a two-term Prony series of g about 0.6 at τ about 1 s and g about 0.25 at τ about 50 s is supported by two human data sets (`fontanella2022`; `calvogallego2018`'s 1–100 s terms combined).

### 3.3 In vivo stiffness of fat (dynamic, so upper bounds on the quasi-static value)

| Method and site | Value | Source |
|---|---|---|
| MR elastography, buttock, 50 Hz, 10 women | \|G*\| 752 (SD 204) Pa, against muscle about 1000 Pa. Stiffens with compression: \|G*\| = 748.5 C_yy^−1.18 Pa. Under a plate the fat thinned 8.7 % and the muscle 25 % | `hatt2023` |
| MR elastography, thigh, 90 Hz, 29 adults | μ 3.04 kPa | `chakouch2015` |
| MR elastography, 70 Hz (site uncertain: "upper arm" in one place, vastus medialis in another) | 1.66 kPa | Debernard 2013, as quoted in `hatt2023` |
| Shear-wave elastography, abdomen, 7 patients with diabetes | 1.29 m/s, so G of about 1.6 kPa (computed here) | `sato2022swe` |
| Acoustic radiation force, abdomen and breast | E 3.8–5.6 kPa | `nightingale2003` (abstract) |

**No elastography of arm or forearm fat itself was found.** The closest leads are lymphoedema shear-wave studies that measure the healthy arm (Polat 2020, Demirci 2025; closed).

### 3.4 Anisotropy from the septa

- **Sommer 2013:** fat is stiffer along the body's long axis in most biaxial specimens, though two were reversed. Failure stress does not depend on direction. Shear anisotropy is marginal. Histology found no preferred orientation of the septa.
- **`sun2021acta`** (abstract): direction-dependent response, but no preferred fibre orientation.
- **`comley2010`:** the septa carry little at small strain.
- **(judgement)** An isotropic law is defensible for a quasi-static layer. Anisotropy appears in tension at large stretch.

### 3.5 Temperature

- In porcine fat in compression there is no significant difference between 25 °C in air and 37 °C in saline (`comley2012`, primary; F1 had it as quoted).
- Porcine fat in small-strain shear halves its modulus from 20 to 37 °C (`geerligs2010`, F1).
- The lipid's viscosity falls from 60.6 to 36.8 mPa·s from 25 to 37 °C (`comley2010`).
- No human comparison was found. The human sets used here (Sommer, Calvo-Gallego, Juliar) were tested at 37 °C, so the question does not arise for them.

### 3.6 BMI, age and sex

- **Within severe obesity: no significant effect.**
  - Sex, age or BMI: `fontanella2022` (p > 0.25).
  - BMI, age, sex or diabetes: `juliar2020`.
- **Fibrosis.** Abdominal fat stiffness rises with fibrosis (ρ 0.48), falls with DXA fat mass (R −0.25), and is higher in diabetes (`abdennour2014`, abstract; `sasso2016`, abstract).
- **Age.** The upper fat layer of the cheek softens with age (`mizukoshi2021`, abstract).
- **Mice.** Diet-induced obese fat is softer and diabetic fat stiffer (`abuhattum2022`).
- **No lean-to-obese human gradient with numbers was found.**

### 3.7 Bulk behaviour

- **No measured Poisson's ratio or quasi-static bulk modulus** was found.
- Under 50 % compression porcine fat expressed less than 1 % of its volume as fluid (`comley2012`), which supports near-incompressibility.

## 4. Distribution

### 4.1 Around and along the arm: MULTIS (`neumann2018`, computed here)

**Data set.** 100 adults, 50 men and 50 women:
- age 20–82 y (mean 40.7);
- BMI 17.3–45.0 (mean 27.1);
- right arm, at minimal probe force (< 2.2 N).

**Sites and processing.**
- Four sides at three levels (about 27, 57 and 84 % of upper-arm length from the shoulder landmark; 14, 55 and 94 % of forearm length from the elbow; computed here).
- The archive is open and CC BY 4.0. The 2,400 per-trial XML files were read and summarised.
- Six trials were excluded on the project's own testing notes.
- Repeatability of fat (paper): 0.49 mm within an observer, 0.78 mm between observers.

**Fat (mm), central level, mean (SD):**

| Group | Upper arm A / P / M / L | Forearm A / P / M / L |
|---|---|---|
| Men aged 18–35, BMI 18.5–25 (n 13; 27 y, BMI 23.0) | 2.9 (0.9) / 5.9 (2.7) / 4.6 (2.3) / 8.7 (4.7) | 3.5 (1.5) / 2.2 (1.0) / 2.7 (2.0) / 2.6 (1.4) |
| All men (n 50) | 3.5 / 6.0 / 5.6 / 11.8 | 4.9 / 2.3 / 3.0 / 3.4 |
| All women (n 49–50) | 6.8 / 15.2 / 10.5 / 20.2 | 6.5 / 3.7 / 5.3 / 4.8 |

**Patterns:**
- **Along the arm:**
  - Upper-arm fat thins distally on the anterior and posterior sides. In young lean men the anterior side is 5.5, 2.9 and 2.3 mm at the proximal, central and distal levels, and the posterior side 8.2, 5.9 and 5.0 mm.
  - The lateral side varies less (6.8–8.7 mm), and the medial side thickens distally (3.5, 4.6 and 5.0 mm).
  - Forearm fat is thickest at the central anterior site (over the flexor bellies) and thinnest distally on the lateral side (1.6 mm).
- **Around the arm** (within-subject medians, central level):
  - Upper arm, relative to anterior: lateral 3.2, posterior 1.9 (men) and 2.6 (women), medial 1.5.
  - Forearm, relative to anterior: posterior 0.5, medial 0.6–0.8, lateral 0.7.
- **Sex.** Women carry 1.5–2.5 times the men's fat at the 12 upper-arm sites and 1.2–2.2 times at the forearm sites (ratios of the site means, computed here).
  - Consistent with `orkunoglu2008`'s MRI ratio of 1.49 in 517 young adults, and with F1's `maruyama1991`.
- **BMI.** Mean of the 12 sites of a segment:

  | Group | Upper arm, BMI < 25 / 25–30 / ≥ 30 | Forearm, BMI < 25 / 25–30 / ≥ 30 |
  |---|---|---|
  | Men | 5.2 / 6.5 / 9.3 mm | 2.5 / 3.4 / 4.5 mm |
  | Women | 8.8 / 12.4 / 16.7 mm | 3.9 / 4.6 / 6.9 mm |

  - r with BMI: upper arm 0.70 (men) and 0.87 (women); forearm 0.60 and 0.74.
- **Regression** (OLS, n 99–100; computed here):
  - Upper arm: fat = −7.49 − 0.007·age + 5.38·female + 0.535·BMI mm (R² 0.78, residual SD 2.15 mm).
  - Forearm: fat = −1.92 + 0.002·age + 1.72·female + 0.190·BMI mm (R² 0.61, residual SD 1.14 mm).
  - Age has no effect once sex and BMI are known (both age coefficients lie within one SE of zero).
  - This replaces F1's form from `sim2014`, which came from adults with diabetes.
  - For the model's man (22 y, 1.72 m, 65 kg, BMI 22.0), it gives a mean of 4.1 mm over the upper arm and 2.3 mm over the forearm (computed here).
- **Skin.** Upper arm 1.0–1.2 mm anteriorly and medially, 1.5–1.9 mm posteriorly and laterally; forearm 0.9–1.4 mm. Men's skin is slightly thicker than women's at every site. This is thinner than F1's 2 mm, which came from older diabetic cohorts.
- **Share of the section** (circular section assumed; computed here). Subcutaneous fat is:
  - young lean men: 0.22 (SD 0.08) of the mid-upper-arm section and 0.14 (0.05) of the mid-forearm;
  - all men: 0.24 and 0.16;
  - all women: 0.45 and 0.26.

**Disagreements to keep in view:**
- **Lateral upper arm.** MULTIS puts the thickest upper-arm fat laterally (8.7 mm in young lean men). F1's `maruyama1991` put the lateral side among the thinnest (about 3 mm of fat after removing skin, in Japanese students), and `kowatari2023` gives 4.7–5.9 mm with skin over the deltoid in young Japanese men. The MULTIS lateral central site may include fibrous or septal tissue at the brachialis–triceps boundary, or may differ in population. Not resolved.
- **Absolute level.** MULTIS is about twice the Graz compression-free method in lean young men:
  - `storchle2018`, 10 young men, means over the whole segment: upper arm 3.0 mm, forearm 1.15 mm, hand 0.33 mm (fibrous tissue included);
  - MULTIS young lean men, the mean of the 12 sites: 5.5 and 2.6 mm (computed here).
  - The methods differ in contact (minimal force against a thick gel standoff), in sites (12 fixed against 216 random), in population (US against Austrian) and in sound speed. **(judgement)** Use MULTIS for its sites and its population model, and `storchle2018` as the lower bound of the sensitivity range.

### 4.2 Other distribution data this round

- **Women by BMI group** (`lackner2026`, Graz method, 107 women aged 18–40), medians:
  - distal triceps: 3.9, 10.2, 14.8 and 17.9 mm (anorexia, normal, overweight, obese);
  - brachioradialis: 1.1, 4.2, 6.7 and 7.6 mm.
  - The triceps skinfold is a steady 1.8–1.9 times the ultrasound thickness (computed here).
- **Over the deltoid:**
  - ultrasound, skin included, young Japanese adults: men 4.7–5.9 mm, women 6.2–8.0 mm, +0.62–0.66 mm per kg/m² (`kowatari2023`);
  - CT, oncology patients of median 68 y: men 9.6 mm, women 15.5 mm (`sebro2022`).
- **Forearm section by pQCT, older adults** (`patel2018`): fat 1020 mm² (men) and 1749 mm² (women), against muscle 4019 and 2564 mm². Fat (subcutaneous and intermuscular) is about 20 % and 39 % of the section (computed here).
- **Whole-body share.** Upper arms hold 6.5 % of the body's subcutaneous fat, forearms 1.9 % and hands 0.4 % (`storchle2018`, thickness times area).

### 4.3 Lipid fraction of arm fat

- **No arm-specific value exists in any source read.**
- MRI proton-density fat fraction of subcutaneous fat:
  - buttock: 89.7 % (SD 2.9), rising with BMI (r 0.48) (`franz2018`);
  - abdomen: 93.7–94.2 % in obesity (`han2025`).
- That fraction counts only lipid and water protons, so it is not lipid mass over tissue mass **(judgement)**, and is not comparable with F1's `martin1994` (0.54–0.85, from density).
- **Thomas 1962** (lead `thomas1962`), the classic chemical analysis by site, is in Q J Exp Physiol 47:179. Wiley refused it.

### 4.4 Open data sets for a thickness map

| Data set | What it gives | Fit for a map |
|---|---|---|
| MULTIS in vivo (`neumann2018`) | Skin, fat and muscle thickness at 24 arm sites; age, sex, height, mass, race, activity, limb lengths and circumferences; 100 adults; CC BY 4.0; open HTTP without login (`archive.simtk.org/multis`) | **Yes, at 12 points per segment.** Processed in this round. The raw ultrasound images would allow re-measurement or an SAT/DAT split |
| MULTIS in vitro (`schimmoeller2020`) | Whole-arm CT and MRI of 9 donors, unsegmented | Yes, after in-house segmentation of 9 arms (not done) |
| SIO, Visible Human Male (`hohne2025sio`) | 1 mm labels: arm skin, all arm muscles lumped, and "unclassified tissue" (fat, fascia, vessels, nerves, tendons) | **No, without re-segmentation.** Processed in this round (labels only, 9 MB by HTTP range of the 395 MB zip). Only the proximal upper arm (7–9 mm) is plausible as fat. The skin lies directly on the muscle label over at least a quarter of the right mid upper arm. The two arms differ twofold. The distal forearm layer holds the wrist tendons. The humerus is labelled only proximally |

## 5. What the model needs, stage by stage (F1's staged proposal)

### (a) Mass and inertia in the 1D arm: **the data now suffice**

- **Needs:**
  - the adipose share of each segment's mass;
  - its distribution about the bone (for long-axis inertia);
  - a rule that changes it with body composition.
- **Has:**
  - **Share.** About 25 % of the upper arm and 15 % of the forearm by mass (F1). This round's independent check:
    - subcutaneous fat is 22 % and 14 % of the mid-segment section in young lean men (MULTIS);
    - intermuscular fat adds 2–5 % of arm fat (`gallagher2014`).
    - The two agree within their spreads **(judgement)**.
  - **Distribution.** Per-site thickness for the shell, in place of F1's four-number composite:
    - Upper arm: anterior about 3 mm, posterior 6, medial 4.5, lateral 5–9 (lateral disputed). It is thicker proximally anteriorly and laterally.
    - Forearm: 2–3.5 mm, thickest at the central anterior site.
  - **Personalisation.** The MULTIS regression on sex and BMI, from 100 healthy adults of 20–82 y. It is stronger than `sim2014`'s. Within one sex, use BMI, or better body fat percentage, which F1 recommends because BMI fails in athletes.
  - **Hand.** 0.33 mm of mean subcutaneous fat, 0.4 % of subcutaneous fat (`storchle2018`).
- **Remaining weakness:** arm intermuscular fat has been measured only in older adults with diabetes.

### (b) A subcutaneous layer in the tissue arm: **sufficient for a first build; the arm's own fat stiffness and the interfaces are not measured**

| Needs | Value now supported | Basis and quality |
|---|---|---|
| Thickness by site, upper arm and forearm | Section 4.1 table (young lean men), with 12-point profiles; skin 1.0–1.9 mm | MULTIS, n 13 in the subgroup and 100 overall, living, full. Lower bound `storchle2018` |
| Law and μ | Isotropic, nearly incompressible neo-Hookean (the existing ground law with no fibres), **μ 0.4–0.5 kPa relaxed**; test range 0.1–3 kPa | `calvogallego2018` (human, 37 °C, full) and `sommer2013fat` (human, 37 °C, full; units inferred); `comley2012` (porcine). No arm tissue |
| Large-strain behaviour, if needed | Ogden α about 8 (compression), or Sommer's ground plus fibre law (tension) | Human, full |
| Rate, if the dynamic solve is used | Prony g about 0.6 at about 1 s and about 0.25 at about 50 s | `fontanella2022`, `calvogallego2018` (human, full) |
| Bulk | Nearly incompressible (K/μ as for muscle) | No measurement; < 1 % fluid expressed (`comley2012`) |
| Skin–fat interface | **Bonded** | Qualitative consensus (section 2.2) |
| Fat–deep fascia interface | **Sliding with weak ties.** The deep retinacula are sparse, thin and oblique, with a compliance of 7.5–19.3 mm/N (back) | Qualitative; one cadaver stiffness set without area |
| Where skin is fixed to bone | Ulnar border (1–4 mm of relative motion), epicondyles and the mid-lateral elbow, cubital fossa. Not the olecranon (filmy retinacula) | `kulesh2015`, `francalancia2026` (preprint) |
| Membranous layer | Optional. A membrane of 0.4–0.5 mm, E of order MPa | `pirri2022`, `berardo2024` (trunk) |

**Tests against measurement:**
- **Layer thickness by site:** the built layer against MULTIS's 24 sites (identity at build).
- **Skin sliding:**
  - in elbow flexion, against `choi2023` (19–79 mm total by flexion quarter);
  - in pronation, against `kulesh2015` (about 3 mm per degree over the dorsal radius, 1–4 mm over the ulna).
  - These test the interface rule, the one choice the data cannot fix directly.
- **Indentation:** against MULTIS's own force–thickness trials at the central anterior and posterior sites of both segments. Those trials are in the same archive (`_I-` files) and were not processed in this round. This is the one test of μ_fat in the arm itself.
- **F1's tests 3–5 stand:** no change in muscle force or moment, volume within A7, and fascia sliding.

The cost is unchanged from F1. The layer is 2–9 mm thick, so on the 5 mm lattice it is one to two cubes through in the upper arm and less than one in the forearm.

### (c) Intramuscular fat: **data suffice to keep F1's decision, not to personalise**

- **The decision stands.**
  - The 6.6–7.8 % MRI fat of healthy arm muscles is fat outside the fibres plus the floor; lipid inside fibres is about 0.2 % (`koh2017`).
  - It is already inside the MRI volumes to which specific tension was fitted, so the young composite needs nothing.
- **Personalisation** would need arm-muscle fat fraction by age, sex and BMI. None was found in open sources: UK Biobank work is thigh and abdomen, and `zoller2025` and `hooijmans2022` (F1) are two age points. The scalar correction of F1 section 5.3 remains the plan, without data to drive it.

## 6. Remaining gaps, and what would fill them

Ranked by use to the model **(judgement)**:

1. **Stiffness of arm fat itself.**
   - Wanted: shear-wave elastography of arm or forearm subcutaneous fat in healthy adults.
   - Leads (closed): Polat 2020 ([10.1002/jum.15162](https://doi.org/10.1002/jum.15162)) and Demirci 2025 ([10.1089/lrb.2024.0088](https://doi.org/10.1089/lrb.2024.0088)), both on the healthy arm of lymphoedema patients; Debernard 2013 (J Musculoskelet Res 16(2), possibly upper-arm MR elastography; not located).
   - Best open route: process MULTIS's indentation trials, which are already in the archive.
2. **Interface mechanics** (bond, peel or shear strength between skin, fat and fascia): no human measurement exists.
   - Closest leads: `si2023` (back, compliance without area) and `rudolph2019` ([10.1097/PRS.0000000000005407](https://doi.org/10.1097/PRS.0000000000005407), buttock, abstract).
   - An analogue in skin ligaments: Bhattarai 2026 (breast suspensory ligaments, PMC12860196, not read).
3. **SAT:DAT split in the arm.**
   - Leads: Hammoudeh 2022 ([10.1097/PRS.0000000000009631](https://doi.org/10.1097/PRS.0000000000009631), many sites, closed); Pirri 2021 J Anat ([10.1111/joa.13360](https://doi.org/10.1111/joa.13360), thigh, not open); Abu-Hijleh 2006 ([10.1007/s00276-006-0142-8](https://doi.org/10.1007/s00276-006-0142-8), closed).
   - Alternatively, re-measure the MULTIS raw ultrasound images, where the superficial fascia is visible.
4. **Arm retinacula: density, angle, thickness.**
   - Nash 2004 ([10.1002/ca.10203](https://doi.org/10.1002/ca.10203)), Nakajima 2004 ([10.1080/02844310410029543](https://doi.org/10.1080/02844310410029543)), Querleux 2002 ([10.1034/j.1600-0846.2002.00331.x](https://doi.org/10.1034/j.1600-0846.2002.00331.x)), Dowlatshahi 2026 ([10.1007/s12565-026-00936-8](https://doi.org/10.1007/s12565-026-00936-8)); all paywalled.
5. **Human tension constants with BMI and collagen.** Alkhouli 2013 ([10.1152/ajpendo.00111.2013](https://doi.org/10.1152/ajpendo.00111.2013)).
   - APS returns 403. The Cardiff ORCA accepted manuscript (eprint 82155) is behind a bot check and can probably be opened by hand.
   - Its donors' BMI is 28.9 (as quoted in `juliar2020`).
6. **Human compression and shear Ogden constants.**
   - Sun 2021 ([10.1016/j.jmbbm.2020.104112](https://doi.org/10.1016/j.jmbbm.2020.104112)) and its Acta paper ([10.1016/j.actbio.2021.05.021](https://doi.org/10.1016/j.actbio.2021.05.021)), closed.
   - Samani 2003 ([10.1088/0031-9155/48/14/310](https://doi.org/10.1088/0031-9155/48/14/310)) and Samani 2007 ([10.1088/0031-9155/52/6/002](https://doi.org/10.1088/0031-9155/52/6/002)): IOP lists them as free to read but serves a captcha to automated download, so they can be read by hand.
7. **Arm intermuscular fat in lean young adults.**
   - Ruan 2007 ([10.1152/japplphysiol.00304.2006](https://doi.org/10.1152/japplphysiol.00304.2006)), Gallagher 2005 ([10.1093/ajcn/81.4.903](https://doi.org/10.1093/ajcn/81.4.903)) and Gallagher 2009 ([10.3945/ajcn.2008.26955](https://doi.org/10.3945/ajcn.2008.26955)).
   - PMC author manuscripts exist behind a bot check; they can be opened by hand.
8. **Compression-free arm fat by BMI in men.** Störchle 2017 ([10.1016/j.ultrasmedbio.2016.09.014](https://doi.org/10.1016/j.ultrasmedbio.2016.09.014); the publisher returns 403). Müller 2020 ([10.1007/s40279-019-01192-9](https://doi.org/10.1007/s40279-019-01192-9)) is open, with arm sites for athletes in its supplement; not fetched.
9. **Arm-muscle fat fraction by age, sex and BMI:** no open source. Proton spectroscopy of lipid inside the fibres of any arm muscle: none.
10. **Lipid fraction of limb fat:** Thomas 1962 ([10.1113/expphysiol.1962.sp001589](https://doi.org/10.1113/expphysiol.1962.sp001589); Wiley 403).
11. **Arm skin sliding on the humerus in vivo:** process `pallareslopez2026`. Humeral artefact: Warner and Heller 2025 ([10.1016/j.jbiomech.2025.112893](https://doi.org/10.1016/j.jbiomech.2025.112893)), and Blache 2017 (HAL, bot check); both from F1.

## 7. Caveats

- **Copies posted by authors.** Sommer 2013 was read from the publisher's PDF on the Graz Institute of Biomechanics publication page. Comley and Fleck 2010 and 2012 were read from N.A. Fleck's own publication page. These are the authors' own postings, not shadow libraries, but the copies are the publisher's versions. **The owner should confirm that this counts as lawful for the project.** The registry's licence fields say where each was read.
- **Sommer's units.** The tables of `sommer2013fat` do not print the units of c and k1; kPa is inferred. If they were MPa the fit would be a thousand times stiffer than every other measurement, so kPa is very likely, but it is marked as inferred.
- **NLM terms.** The SIO rows are derived from Visible Human data. Besides SIO's CC BY 4.0, the credit "Courtesy of the U.S. National Library of Medicine" applies (`nlm-vhp-terms`). R10a's question about committing derived segmentations stays with the owner; only summary statistics are committed here.
- **Doubtful values in the rows:**
  - Fontanella's D (probably misprinted).
  - Calvo-Gallego's relaxed μ is a product of medians.
  - Sommer's relaxation fractions were read from a figure.
  - `choi2023` defines "total" movement unclearly.
  - `kulesh2015`'s two rows per position are read as pronation and then supination.
  - `francalancia2026` is a preprint.
- **Scripts not committed.** The MULTIS and SIO rows were computed by scripts kept outside the repository. The method is in each row's condition and note and in the subject records:
  - MULTIS: the mean of the three analysed frames per trial; six trials excluded on the testing notes; OLS by least squares.
  - SIO: a truncated 3D Euclidean distance transform to the arm-muscle label from each outer arm-skin voxel, less the skin distance, binned by thirds of the centreline arc length.
- **Unpaywall** refuses the placeholder address; OpenAlex locations were used instead.

## Commits

| Commit | Contents |
|---|---|
| `7652c75` | MULTIS and SIO open-data table, subject records, source notes |
| `9dec78b` | Layers and attachment (agent L) |
| `100fba5` | Mechanics (agent M), with the four upgraded full texts |
| `1b07d4c` | Distribution and composition (agent D) |
| `599a671` | Section share of subcutaneous fat from MULTIS |
| this commit | This report |
