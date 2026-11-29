# R14h: the skin of the upper arm, elbow and forearm

Collected on 2026-11-17 by one delegated literature task (round R14, topic h), from base commit 5f0b1479. It builds nothing. No code, register, book, plan, issue, ledger or registry file was changed. No cargo was run. One small computation was made on the open MULTIS data with the project's own fetch and parse scripts (`tools/data/fat/`), kept in the scratchpad.

**What was already in hand, and is not repeated here.**

- R9 (`r9-fat.md`, section 2.3; `k_multi_skin_fascia_mechanics_r9.csv`): forearm dermis 0.84–0.87 mm (`santiago2022`), shear-wave speed 1.54 m/s, lumped skin-plus-fat apparent moduli 16–25 kPa from three devices (`junker2023`), in vivo tension and pre-stress from abstracts (`flynn2011`, `flynn2011b`), and the advice to make skin a 1.5–2 mm layer only when the arm meets outside contact.
- R9b (`r9b-fat-layers.md`, sections 2.1–2.3): MULTIS skin thickness at 24 arm sites by sex (`neumann2018`, 48 rows in `g_multi_arm_fat_thickness_open_data_r9b.csv`); the retinacula cutis (skin ligaments) and their strength; skin bonded to the superficial fat; skin sliding 19–79 mm over the elbow axis in flexion (`choi2023`) and about 3 mm per degree over the dorsal radius in pronation (`kulesh2015`); filmy retinacula over the olecranon (`francalancia2026`).
- R10a (section 9; `k_multi_skin_r10a.csv`): dermis by four arm sites, sex and age (`wang2023skin`); in vivo moduli from 8 kPa to 4 MPa by method; excised back skin in tension (`niannaidh2012`, then abstract only).
- R12b (sections 1 and 4): skin as a membrane, then solid-shell bricks; GOH models failed to capture bulge-test anisotropy (as quoted by `limbert2017`); contact against the outside as the one place where a barrier method (IPC) is worth its cost.
- R13c: the interface table (skin–superficial fat bonded; skin over the olecranon on a bursa; skin against the outside unilateral).

**What this round adds.**

1. Skin-thickness regression on age, sex and BMI from MULTIS, computed here (section 1.2).
2. Epidermis and stratum corneum thickness by site (section 1.3).
3. Layer moduli of the forearm in vivo from surface-wave elastography, and the in vivo anisotropy of forearm skin in extension (sections 2 and 3).
4. The full text of the GOH fit to human skin (`niannaidh2012b`), with a possible factor-2 error in its printed Abaqus constants and a demonstration that its parameters are not transferable without the fibre angle (section 8.1).
5. Retraction on excision and the composite natural pre-stretch (section 4).
6. Friction of arm skin against outside objects, from a full-text review and two full-text studies (section 6).
7. Skin strain fields over the elbow from 3D digital image correlation, and their consequences for the reference shape of the skin (section 7).
8. A recommended skin model, its attachment and its contact, with parameters and tests (section 10).

**How to read the labels.** As in `r10a-connective-tissue.md`:

- `full`: the methods and the parts the numbers come from were read.
- `partial`: the relevant section was read, through a summarising fetch tool or a section only; numbers taken from it should be rechecked before use as inputs.
- `abstract`: only the abstract was read. Its numbers are leads, not model inputs (`reference/sources/README.md`; issue I41).
- "As quoted": read in one paper and attributed by it to another.
- "Computed here": this project's arithmetic.
- **(judgement)**: a reading of the evidence that no single source states.
- **(derived)**: a value no source gives, obtained here from known values and a stated model, to be replaced by measurement.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written, except the one formula fixed in place.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §7.2 item 2, anterior skin stretch for Green −0.34 to −0.49 | 0.45–0.57 | 0.14–0.57 (the CSV row of section 11 already says so) | `tools/research/r14/r14h_arithmetic.py` |
| §7.2 item 2, wrinkle wavelength formula | λ = 2πh(E_f/3E_s)^⅓ | λ = 2πh(E_s/3E_f)^⅓, fixed in place; the 9–50 mm were computed with this form | `tools/research/r14/r14h_arithmetic.py` |
| §1.2, upper-arm thinning from 22 to 70 y | 0.14 mm | 0.15 mm with the unrounded coefficient | `tools/research/r14/r14h_skin_regression.py` |

## Summary

- **Thickness is known well; the stiffness of skin is not.**
  - *Dermis* is the leathery collagen layer that carries skin's strength.
  - *Epidermis* is the thin cellular surface layer over it.
  - *Hypodermis* is the fat beneath.
  - On the arm, epidermis plus dermis is 0.9–1.2 mm on the front and inner side and 1.3–1.9 mm on the back and outer side. Men's skin is about 0.1–0.3 mm thicker (MULTIS, 100 adults).
  - The epidermis is 60–110 µm.
- **Measured stiffness spans four orders of magnitude, because each method strains skin differently.**
  - Light indentation of the whole skin gives 8–25 kPa.
  - In-plane pulling of forearm skin in vivo gives 130–660 kPa, about five times stiffer along the limb than across it (abstract).
  - Excised skin in tension gives 40–160 MPa once its fibres are straight.
  - The model needs a law that is soft at first and stiffens sharply, with a preferred fibre direction. That is a *fibre-reinforced (GOH-type) membrane*, a thin sheet whose stiffness is carried in its plane.
- **Skin is pre-stretched in the body.**
  - Excised samples shrink 5–9 %, and in vivo tension is about 6–14 N/m.
  - The best-informed composite is a natural pre-stretch of 1.05–1.10, larger across the lines of tension.
- **Skin slides and folds at the elbow.**
  - Over the olecranon, skin stretches by up to about 40 % in each direction at 90° of flexion (Green strain 0.5; the *Green strain* is a large-strain measure of stretch).
  - In the cubital fossa (the front of the elbow) skin is compressed to half its length or less.
  - It also slides up to 79 mm relative to the joint.
  - So the skin cannot be glued to the muscles at the elbow, and its rest shape must hold slack over the olecranon.
- **Friction against objects.** For dry arm skin the *friction coefficient* (sliding force divided by pressing force) is about 0.4–0.5, with a range of 0.2–0.8. Moist skin roughly doubles it.
- **Recommendation.**
  - Stage S0: keep no skin for the curl. Skin carries about 2 % of a joint's passive stiffness in mid-range (cat; abstract).
  - Stage S1, when outside contact or the arm's surface matters: a pre-stretched GOH membrane on the outer surface of R9's fat sleeve.
    - It is bonded to the fat everywhere.
    - Over the olecranon it slides on a bursa.
  - Contact with objects uses Coulomb friction with μ 0.45.
- **Open questions for the owner.**
  1. Is outside contact (a cuff, a hand, a table) a planned goal? That alone justifies stage S1.
  2. The in vivo Ogden constants of Flynn et al. are paywalled (see Access needed).
  3. No one has measured skin-on-skin friction, the density of skin ligaments in the arm, or arm-skin time constants. The report proposes how to derive them.

## 1. Layer thicknesses by site, sex, age and BMI

### 1.1 Epidermis plus dermis by site (already in the tables)

From MULTIS (`neumann2018`, 100 adults, 20 MHz-class linear probe at < 2.2 N, full, computed in R9b), central level, men / women (mm):

| Site | Upper arm | Forearm |
|---|---|---|
| Anterior | 1.15 / 1.02 | see R9b table (proximal 1.00 / 0.94) |
| Posterior | 1.54 / 1.47 | proximal 1.29 / 1.07 |
| Medial | 1.14 / 1.00 | proximal 1.25 / 1.09 |
| Lateral | 1.92 / 1.61 | — |

The forearm central and distal rows are in `g_multi_arm_fat_thickness_open_data_r9b.csv`.

Dermis alone at 20–50 MHz (`wang2023skin`, 189 Chinese adults, full, via R10a): volar forearm 999 µm, dorsal forearm 1,209, anterior upper arm 915, posterior upper arm 1,342. People over 40 are 17–33 % thinner.

**Why sources differ by up to twofold.**
- The probe frequency sets where the dermis–fat boundary is drawn:
  - 18 MHz: 0.84–0.87 mm on the forearm (`santiago2022`);
  - 50 MHz: about 1.6 mm (`wang2025skin`);
  - MULTIS (14L5): 0.94–1.29 mm on the forearm.
- The older 2.0–2.4 mm upper-arm values come from diabetic cohorts (`sim2014`, `gibney2010`).
- **Composite (judgement):** take MULTIS for the model, because its probe force is controlled and it records per-subject demographics. Its values sit between the two high-frequency studies.

### 1.2 Regression on age, sex and BMI (computed here)

**Method.**
- Data: MULTIS in vivo (`neumann2018`, CC BY 4.0), 100 adults aged 20–82 (mean 40.7), BMI 17.3–45.0 (mean 27.1), right arm.
- The per-subject site means were built with the project's `tools/data/fat/multis_fetch.py` and `multis_parse.py` and the exclusions of `multis_stats.py`.
- Ordinary least squares: skin = b₀ + b₁·age + b₂·female + b₃·BMI.
- The response is the mean of the 12 sites of a segment (subjects with at least 10 sites), or the mean of the three levels of one side. Pure-Python fit, script in the scratchpad (`r14/skin_reg2.py`).
- **Computed here.**

| Response | n | Mean (SD) mm | b₀ | per year | female | per kg/m² | R² | Residual SD |
|---|---|---|---|---|---|---|---|---|
| Upper arm, 12 sites | 99 | 1.338 (0.193) | 1.211 (SE 0.085) | −0.0030 (0.0011) | −0.162 (0.033) | +0.0122 (0.0031) | 0.30 | 0.16 |
| Upper arm, anterior | 100 | 1.051 (0.169) | 0.975 | −0.0027 (0.0010) | −0.119 (0.031) | +0.0091 (0.0028) | 0.22 | 0.15 |
| Upper arm, posterior | 100 | 1.533 (0.265) | 1.495 | −0.0030 (0.0016) | −0.164 (0.050) | +0.0089 (0.0046) | 0.14 | 0.25 |
| Upper arm, medial | 99 | 1.059 (0.150) | 0.944 | −0.0022 (0.0009) | −0.108 (0.027) | +0.0095 (0.0025) | 0.25 | 0.13 |
| Upper arm, lateral | 100 | 1.700 (0.350) | 1.509 | −0.0038 (0.0020) | −0.273 (0.063) | +0.0178 (0.0058) | 0.22 | 0.31 |
| Forearm, 12 sites | 100 | 1.233 (0.191) | 1.277 (SE 0.090) | −0.0028 (0.0011) | −0.141 (0.035) | +0.0052 (0.0033) | 0.18 | 0.18 |
| Forearm, anterior | 100 | 1.195 (0.230) | 1.297 | −0.0043 (0.0014) | −0.156 (0.042) | +0.0056 (0.0039) | 0.18 | 0.21 |
| Forearm, posterior | 99 | 1.247 (0.258) | 1.089 | −0.0021 (0.0016) | −0.156 (0.049) | +0.0118 (0.0046) | 0.15 | 0.24 |
| Forearm, medial | 100 | 1.232 (0.217) | 1.324 | −0.0024 (0.0014) | −0.101 (0.043) | +0.0020 (0.0039) | 0.08 | 0.21 |
| Forearm, lateral | 100 | 1.262 (0.231) | 1.364 | −0.0027 (0.0014) | −0.145 (0.044) | +0.0030 (0.0041) | 0.12 | 0.22 |

**Reading.**
- Skin thins by about 0.03 mm per decade, about 0.14 mm from 22 to 70 years. Women's skin is 0.10–0.27 mm thinner. Skin thickens slightly with BMI on the upper arm (+0.012 mm per kg/m²), and barely on the forearm.
- Most of the variation is individual: R² is 0.08–0.30 and the residual SD is 0.13–0.31 mm.
- For the model's man (22 y, male, BMI 21.7), the prediction is 1.41 mm on the upper arm and 1.33 mm on the forearm (segment means; computed here).
- The forms agree in sign with `sim2014` (skin = 1.284 − 0.002·age − 0.283·female + 0.029·BMI; diabetic cohort, R9). The MULTIS coefficients are about half as large.
- Age here is cross-sectional. It is consistent with the 17–33 % thinning of the dermis after 40 at 20–50 MHz (`wang2023skin`) only in sign. MULTIS's boundary (14L5 probe) blurs the thin papillary changes.

### 1.3 Epidermis and stratum corneum

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Stratum corneum, dorsal forearm / shoulder | 18.3 (SD 4.9) / 11.0 (2.2) µm | 71 Nordic volunteers, biopsy, microscopy | abstract | `sandbymoller2003` |
| Cellular epidermis, dorsal forearm / shoulder | 56.6 (11.5) / 70.3 (13.6) µm | as above; men thicker (p < 0.0001); no age effect | abstract | `sandbymoller2003` |
| Epidermis, volar forearm, OCT | 60–128 µm across seven OCT studies (young 65–102, aged 61–75 µm) | review table | full (as quoted) | `maiti2016`, Table 1 |
| Epidermis, volar forearm, change with posture | 108 ± 14 µm at 90° flexion, 90 ± 12 µm at full extension (−20 %, p = 0.001) | 1 man, 38 y, OCT | full | `maiti2016` |
| Epidermis, dorsal forearm, OCT | 80 and 82 µm | 2 adults (M, F, early 30s) | full | `feng2022oce` |

- **Composite (judgement):** epidermis 80 µm (range 60–110) and stratum corneum 15–20 µm on the forearm.
- Neither is a separate mechanical layer at the model's scale. Both stay inside the skin membrane's thickness.
- The stratum corneum matters only to friction (section 6).

### 1.4 The dermis–hypodermis boundary

- It is a ragged interface into which fat lobules and the superficial retinacula insert (R9b section 2.1). Its position by ultrasound depends on frequency (section 1.1).
- No arm study gives its roughness or the depth of its interdigitation.
- For the model it is a bonded surface (R13c row 17).

## 2. Mechanical properties in vivo

### 2.1 What each method measures

| Method | Arm site | Value | Subjects | Depth | Source | What dominates |
|---|---|---|---|---|---|---|
| Indentation, 0.5–2 g | site not stated | E* 8.3 ± 2.1 kPa | 20, 55–70 y | abstract | `zahouani2009` | whole skin and fat in compression |
| Suction, indentation, shear devices | volar forearm | apparent E 15.8–25.2 kPa | 5 men | full (R9) | `junker2023` | lumped skin + fat |
| Dynamic indentation, 10 Hz | (forearm, per secondary record) | complex modulus 10.7 ± 2.6 kPa (youngest) to 7.2 ± 2.1 kPa (oldest); Kelvin–Voigt | 46, 18–70 y | abstract | `boyer2009` | out-of-plane, viscoelastic |
| Surface (Rayleigh) wave OCT elastography, 0.2–10 kHz | dorsal forearm | E epidermis 4.57 / 3.48 MPa; dermis 52 ± 7 / 27 ± 1 kPa; hypodermis 18 ± 2 / 12 ± 1 kPa | 2 (M, F, early 30s) | full | `feng2022oce` | small strain, each layer separately |
| Shear-wave elastography (VTIQ) | forearm | 1.54 m/s, μ ≈ 2.4 kPa | 140 | full (R9) | `santiago2022` | guided wave, an underestimate |
| Suction + ultrasound, taut membrane model | volar forearm | E 129 ± 88 kPa; initial stress 13.5 ± 5 kPa | 10 men | abstract | `diridollou2000` | in-plane, pre-stressed membrane |
| Uniaxial extensometer, four directions, FE inversion | forearm | E₁ 657 kPa near the limb axis, E₂ 130 kPa across, G₁₂ 132 kPa; main direction 5.3 ± 5.8° from the axis | 63, various ages | abstract | `khatyr2004` | in-plane, in situ, toe region |
| Micro-robot in-plane and 3D, Ogden + QLV + initial stress | anterior forearm, posterior upper arm | max tension 6.2, 11.4, 5.6 N/m; Ogden constants not in the abstract | not in abstract | abstract | `flynn2011` | in-plane, large strain |
| Suction device index (DermaLab) | 4 forearm + 2 upper-arm points | 1.6–3.9 MPa | 49 | full (R10a) | `peperkamp2019` | device index only |
| Excised back skin, uniaxial, 0.012 s⁻¹ | back (not arm) | initial slope 0.5–2.0 MPa; linear modulus 38–112 MPa; failure stretch 1.43–1.74; UTS 10.6–28.9 MPa, by orientation (table in section 3) | 56 samples, 7 donors, 89 ± 6 y | full (author preprint, UCD repository; table as reproduced in `niannaidhdestrade2019`) | `niannaidh2012` | in-plane, fibres straightening |
| Excised back skin, 0.06–167 s⁻¹ | back | modulus 160.8 ± 53.2 MPa parallel and 70.6 ± 59.5 MPa perpendicular to Langer lines; UTS 28.0 ± 5.7 and 15.6 ± 5.2 MPa | 33 samples, 1 cadaver | abstract | `ottenio2015` | rate-stiffening |

**Why the spread is four orders of magnitude (judgement).**

1. **Direction of load.** Indentation, suction at small apertures and shear waves load skin through its thickness or in shear. There the dermis behaves as ground substance (the gel between the fibres) with a modulus of a few to about 50 kPa (`geerligs2010`, `feng2022oce`). In-plane tension engages the collagen network: about 0.1–0.7 MPa while the fibres are still crimped, then 40–160 MPa once they are straight.
2. **Strain level.** Skin's stress–stretch curve has a long soft toe and a stiff linear part. A test at 2 % and a test at 30 % report different "moduli" of the same skin.
3. **The fat beneath.** Whole-skin indentation mostly measures the hypodermis (`zahouani2009`, `junker2023`).
4. **Pre-stress.** In vivo tests start from a stretched state, so their small-strain stiffness is already partway up the toe (`diridollou2000`, `boyer2009`).

**Composite for the model (judgement and derived).**

- **In-plane, in vivo, small strain:** 130 kPa across and 660 kPa along the forearm axis (`khatyr2004`, abstract; the only in vivo directional measure found).
  - Derived from this: a matrix (ground-substance) shear modulus μ ≈ E₂/3 ≈ 40 kPa, if the fibres carry nothing across the axis.
  - Range of μ: 10–200 kPa. The low end is `feng2022oce` (dermis E 27–52 kPa); the high end is the ex vivo GOH fit, μ 201 kPa (`niannaidh2012b`, elderly back skin).
- **Large strain:** the tangent modulus must reach about 40–160 MPa near a stretch of 1.3–1.4 from the excised (unstressed) state, and failure must lie at 1.4–1.7 (`niannaidh2012`, `ottenio2015`).
- **Out of plane:** the skin's through-thickness stiffness is of the same order as the fat's (tens of kPa). A membrane, which ignores it, loses little.

### 2.2 Variation with age and sex

- Dermis thins 17–33 % after 40 (`wang2023skin`, full via R10a).
- Torsional modulus doubles with age (`agache1980`, abstract).
- Dynamic-indentation modulus falls with age, from 10.7 to 7.2 kPa (`boyer2009`, abstract). This is out of plane and pre-stress-dependent, so it is not a contradiction of `agache1980` (judgement).
- Forearm anisotropy rises with age: the Reviscometer index rose linearly with age, R² 0.59, p < 0.0005, in 78 volunteers aged 3–93, with no sex effect (`niannaidhdestrade2019`, full). (The *Reviscometer* times an acoustic pulse along the skin in each direction.)

## 3. Anisotropy, Langer and Kraissl lines

- **Langer lines** are the directions in which round stab holes gape into slits, that is, the directions of greatest natural tension. **Kraissl lines** follow wrinkles, perpendicular to the pull of the muscles beneath. Both are surgical maps and differ in places (`niannaidhdestrade2019`, full; the maps themselves were not read).
- **Collagen follows Langer lines.**
  - The preferred fibre direction measured in histology correlated with the perceived Langer direction with R² 0.95 (p < 0.001).
  - The data were 12 back samples from two donors, 81 F and 89 M (`niannaidh2012b`, full, Table 1).
  - Dispersion κ = 0.10–0.17 (mean 0.1404 ± 0.0028).
  - κ is the *dispersion parameter*: 0 means perfectly aligned fibres and 1/3 means no preferred direction. So skin fibres are moderately dispersed.
- **Mechanical anisotropy ex vivo,** by orientation to Langer lines (`niannaidh2012` Table 1, as reproduced in `niannaidhdestrade2019`, full):

  | Orientation | n | UTS (MPa) | Linear modulus (MPa) | Initial slope (MPa) | Failure stretch |
  |---|---|---|---|---|---|
  | Parallel, middle back | 9 | 28.6 ± 9.0 | 112.5 ± 36.5 | 1.21 ± 0.97 | 1.46 ± 0.07 |
  | Parallel, lower back | 7 | 17.6 ± 4.8 | 73.8 ± 19.4 | 1.95 ± 1.34 | 1.74 ± 0.32 |
  | 45°, upper / middle / lower | 12 / 9 / 5 | 22.7 / 28.9 / 20.2 | 82.6 / 103.5 / 82.8 | 0.99 / 1.33 / 1.30 | 1.52 / 1.52 / 1.43 |
  | Perpendicular, middle / lower | 9 / 5 | 16.5 / 10.6 | 63.8 / 37.7 | 0.91 / 0.54 | 1.52 / 1.61 |

  Parallel to Langer lines the linear modulus is about 1.8 times higher than perpendicular (computed here, middle back, 112.5 / 63.8).
- **In vivo, forearm.**
  - The stiff direction lies 5.3 ± 5.8° from the limb axis, with E₁/E₂ ≈ 5.1 (computed here from 657/130 kPa; `khatyr2004`, abstract).
  - On one 21-year-old woman's lower volar forearm the fast and slow acoustic directions were at right angles (`niannaidhdestrade2019`, full). They are given in device angles that are not tied to the limb axis in the text.
- **In vivo, posterior upper arm** (`laiacona2019`, abstract):
  - aspiration at 17 kPa found asymmetric strain ratios between 1 and −0.75;
  - a transversely isotropic 2D model fits;
  - the measured lines agree with published maps on average but differ significantly between individuals.
- **What is not known.**
  - A measured map of tension-line direction over the whole arm, elbow and forearm of living people.
  - How the lines move with elbow angle.
  - **Proposal (derived):** take the fibre direction of the model's skin as the limb axis on the forearm (`khatyr2004`). Elsewhere, take it as the direction of greatest principal pre-stretch, from a pre-stress computation (section 10.3). Record per-subject overrides from aspiration or Reviscometer data later.

## 4. Natural pre-stress and pre-stretch

| Quantity | Value | Subjects, site | Depth | Source |
|---|---|---|---|---|
| Initial stress, taut-membrane fit to suction | 13.5 ± 5 kPa | 10 men, volar forearm | abstract | `diridollou2000` |
| Maximum in vivo tension (FE-identified) | 6.2 N/m lower anterior forearm, 11.4 N/m upper anterior forearm, 5.6 N/m posterior upper arm | micro-robot | abstract | `flynn2011` |
| Pre-stress (FE-identified, several volunteers) | 28–92 kPa | forearm, upper arm | abstract | `flynn2011b` |
| Shrinkage of excised human skin | 9 % parallel to Langer lines, 5 % perpendicular | Ridge and Wright 1966, as quoted | full (as quoted) | `niannaidhdestrade2019` |
| Change on excision, elderly back skin | 73 % of samples **expanded** (mean +5.1 ± 3.4 %); 27 % shrank (−3 ± 2.9 %); samples often expanded after the fat was removed | 56 samples, 7 donors, 89 ± 6 y; thickness 2.56 ± 0.39 mm | full (author preprint, UCD repository) | `niannaidh2012` |
| Maximum shrinkage reported for human and pig skin | human up to 20 % (Jansen and Rottier 1958); pig 40 % (Jor et al. 2011) | as quoted | full (as quoted) | `niannaidh2012` |
| Excised sample shrinkage and wound gaping (dog) | sample area −33 % (−23 % parallel, −10 % perpendicular); wound area +9 % (+16 % parallel, −10 % perpendicular) | dog cadavers | full (as quoted) | `niannaidhdestrade2019` (Deroy et al. 2017) |
| Effect of posture on in vivo strain | volar forearm E₁ +26 % (Green) from 90° to 180° | 1 man | full | `maiti2016` |

**Consistency check (computed here).**
- A stress of 13.5 kPa in a 1.0–1.3 mm skin is a tension of 13.5–17.6 N/m. That is within a factor of about 2 of Flynn's 5.6–11.4 N/m.
- Flynn's 28–92 kPa would give 28–120 N/m. It is high against both, and is from the abstract only.
- At the in vivo small-strain moduli of section 2.1, 13.5 kPa corresponds to a pre-strain of about 2 % along the forearm axis (13.5/657) and 10 % across (13.5/130).
- Excised shrinkage of 5–9 % (Ridge and Wright) sits within that range.
- Elderly back skin mostly expanded on excision (`niannaidh2012`). Residual stress varies with age and site, and may even change sign after the fat is removed. So the pre-stretch of a young adult's arm is not fixed by any one study.

**Composite (judgement):**
- natural pre-stretch λ₀ = 1.05 (range 1.02–1.10) along the stiff direction and 1.08 (1.05–1.12) across it;
- equivalently, an in-plane tension of 10 N/m (range 5–20) at rest;
- the order of the two (larger stretch across, larger tension along) follows from the anisotropy (judgement).
- No arm-specific excision-shrinkage measurement was found.

## 5. Viscoelasticity

- **In vivo arm skin.**
  - A four-parameter model (two elastic, two viscous) fitted creep and relaxation with the same constants on the forearms of 63 people (`khatyr2004`, abstract). The constants are not in the abstract.
  - Kelvin–Voigt in dynamic indentation (`boyer2009`, abstract).
  - Quasi-linear viscoelasticity was needed to fit the micro-robot data (`flynn2011`, abstract).
  - Elastic recovery falls with age, the viscous part stays constant, and creep time shortens linearly with age (`escoffier1989`, abstract).
- **Not found:** any published relaxation time constant for arm skin in a form the model could use. Cutometer indices such as Uv/Ue are device ratios at a fixed 0.1 s, not material constants.
- **Nearest usable data:** loose subcutis (rat) with instantaneous modulus 4.77 kPa, equilibrium 2.75 kPa and time constants of about 2–4 s and 30–110 s (Iatridis et al. 2003, abstract, via R13c).
- **Proposal (derived):** give the skin membrane the same Prony form as P9's tissue damping. Use one fast term (τ ≈ 0.1–1 s) and one slow term (τ ≈ 30–100 s), each with a relative modulus of 0.2–0.4.
  - The relative moduli come from the 42 % unrestored energy in forearm suction (`diridollou2000`, abstract).
  - Fit them later to the `khatyr2004` constants once the full text is in hand.
  - Viscosity is not needed for the quasi-static curl.

## 6. Friction against outside objects

Main source: Derler and Gerhardt 2012, a review of 60+ studies with an analysis of contact pressure (`derler2012`, full, published version in the Empa repository).

| Condition | Value | Notes | Source |
|---|---|---|---|
| Dry skin, spherical probes, mostly inner forearm | typically about 0.5, "greater than 0.2"; pressure exponent b = −0.10 (SE 0.21), i.e. no clear pressure effect | power law μ = a·pᵇ fitted to 40 data points | `derler2012`, Fig. 6, Sect. 3.1.1 |
| Wet skin, spherical probes | typically > 1; b = −0.53 (SE 0.37): μ rises as pressure falls | adhesion-dominated | `derler2012` |
| Dry inner forearm, non-spherical sliding probes | 0.24–1.0, mean 0.61 ± 0.25; wet / dry ratio 1.7–1.8 | copper, gold, steel | `derler2012`, Sect. 3.1.1 |
| Dry skin, rotating probes (many sites) | 0.53 ± 0.39, median 0.42 | PTFE, polyamide, aluminium | `derler2012`, Sect. 3.1.2 |
| Inner forearm against hospital textile, natural | men 0.41 ± 0.04, women 0.42 ± 0.03 | 22 adults, 31.7 ± 8.4 y; 14.8 N over 44 cm² (3.4 kPa); 140 mm/s | `gerhardt2008`, full via a summarising fetch (partial) |
| Same, completely wet fabric | men 0.88 ± 0.08, women 0.95 ± 0.04 | friction rises linearly with skin moisture in every subject | `gerhardt2008` |
| Ventral and dorsal forearm, index pad, against aluminium | dorsal forearm lowest, index pad highest; μ_dynamic = 0.85 μ_static (R² 0.97); μ rises with age, room temperature and humidity, and falls with hair | 50 adults (34 M, 16 F), 1.2 N, 10 mm/s; median values are in table images (not read) | `veijgen2013`, full (author copy) |
| Microrelief and deformation component (computational) | a local μ of 0.2 gives a global 0.18–0.23, depending on direction and age-specific microrelief | FE of forearm skin; not a measurement | `diosa2021`, partial |

**Composite (judgement).** For arm skin against dry everyday objects (fabric, wood, plastic, metal):
- static μ_s = 0.5 and dynamic μ_d = 0.45, with a range of 0.2–0.8;
- multiply by 1.7–2 for moist or sweating skin;
- use 0.2–0.3 against PTFE or lubricated surfaces.
- The pressure dependence is weak for dry skin, so a constant Coulomb coefficient is defensible.

**Not measured:** skin-on-skin friction, which matters for the forearm against the arm in deep flexion. **Proposal (derived):** use the dry value 0.5, and run sensitivity at 0.3 and 1.0. The contact pressures there are low (a few kPa), where moist skin's friction is largest.

## 7. Tethering to deep fascia and sliding over the elbow

### 7.1 Already known (R9b, R13c)

- **Structure.** Superficial retinacula are short, dense and vertical, and bind skin to the superficial fascia. Deep retinacula are sparse and oblique.
- **At the elbow.** The skin is tethered tightly at the mid-lateral elbow and the cubital fossa, and loosely (filmy retinacula over a bursa) over the olecranon (`francalancia2026`, preprint).
- **Sliding.**
  - Skin slides 19, 34, 51 and 79 mm relative to the elbow axis at a quarter, half, three quarters and full flexion (`choi2023`, 40 adults).
  - It slides about 3 mm per degree of pronation over the dorsal radius, but only 1–4 mm over the ulnar border (`kulesh2015`).
- **Not measured.**
  - No stiffness per unit area of any skin–fascia tether exists.
  - The only data are back-skin retinacula at 0.05–0.18 N/mm with unknown strip width (`si2023`), and buttock septa breaking at 23–39 N (`rudolph2019`, abstract).

### 7.2 Skin strain fields during elbow motion (new)

**3D digital image correlation over the elbow** (Obropta and Newman; `obropta2020patent`, the granted patent with the six-subject data, read as text through a summarising fetch, so partial; the IEEE 2015 paper and the MIT thesis were not read):

- Six subjects (A–F), 23.2 ± 2.8 y, with forearm lengths 24–29 cm and upper-arm lengths 28.5–34 cm.
- Flexion ran from 0° to about 135° in 15° steps.
- Resolution was about 1 mm².
- **Principal Green–Lagrange strain at 90° flexion, range across the elbow, per subject (Table 3):**

  | Subject | A | B | C | D | E | F |
  |---|---|---|---|---|---|---|
  | min | −0.41 | −0.43 | −0.34 | −0.44 | −0.42 | −0.49 |
  | max | 0.46 | 0.36 | 0.49 | 0.60 | 0.42 | 0.46 |

  The row header was "Ei", unspecified, so read these as the extremes of the principal strains. The values came through a summarising fetch; recheck them against the patent PDF before use as targets.
- **Subject A:**
  - Near the olecranon, E₁ ≈ 0.5 and E₂ ≈ 0.3. The back of the elbow is in tension in both directions.
  - In the cubital fossa, E₂ falls to ≈ −0.4. The front is compressed along the limb and stretched around it.
- **Lines of non-extension.**
  - These are the skin lines that keep their length (Iberall's concept).
  - They changed length by about 6 % over the motion, against 17 % for lines along the principal directions (54 and 46 lines).
  - They exist only where the principal strains have opposite signs.
- **The literature's summary of the IEEE paper:** principal strains at the elbow crease changed by −41 % (anterior) and +44 % (posterior) between full extension and 90° (as quoted by `maiti2016`).

**Volar forearm, flexion to extension** (`maiti2016`, 1 man, 38 y, 3D DIC with OCT, CC BY, full):
- From 90° to 180°: Exx −5.6 ± 1.0 %, Eyy (along the forearm) +23.3 ± 2.2 %, Exy 7.6 ± 1.7 %, E₁ 26.1 ± 2.3 %, E₂ −8.4 ± 1.2 % (Table 3).
- Strain exceeds 30 % towards the elbow and is under 20 % near the wrist.
- The epidermis thins 20 % and the stratum corneum and the dermal–epidermal junction smooth by 41–50 %.

**What follows (computed here and judgement).**

1. **The posterior skin is stretched a great deal.**
   - A Green strain of 0.46–0.60 is a stretch of 1.39–1.48, measured from the skin at full extension (computed here).
   - Ex vivo, a stretch of 1.4–1.7 from the unstressed state is failure (section 3).
   - The skin over the olecranon therefore cannot be taut at full extension. It must carry slack (the visible folds over the extended elbow) and slide (`choi2023`).
   - **(judgement)** The skin's rest shape must not be the shape at full extension. Use an unstressed shape with slack over the olecranon, or a reference shape near mid-flexion. Without this, a pre-stretched membrane bonded at full extension would demand near-failure stress at 90°.
2. **The anterior skin is compressed to a stretch of 0.45–0.57 along the limb** (Green −0.34 to −0.49; computed here). A membrane cannot carry that compression; it folds.
   - An elastic wrinkle of a 1–1.5 mm sheet of E 130–660 kPa on fat of E 1.5–15 kPa would have a wavelength of about 9–50 mm (computed here, λ = 2πh(E_s/3E_f)^⅓; corrected 2026-11-17, the original text had the moduli inverted).
   - Real cubital creases are fixed lines where tight retinacula pin the skin (`francalancia2026`).
   - **(judgement)** The model should let the membrane go slack in compression (tension-field behaviour: zero stiffness when compressed), and not try to resolve folds at an 8 mm cell size.
3. **The sliding is large compared with the cell size.** 79 mm of skin slip is about ten 8 mm cells. Skin bonded to muscle would drag muscle surfaces. Interfaces 16 and 18 of R13c (deep fat on deep fascia, skin over the olecranon) must slide, as R13c already proposed.

## 8. Constitutive laws used for skin, with parameters

### 8.1 Gasser–Ogden–Holzapfel fitted to human skin (`niannaidh2012b`, full, arXiv author copy)

- **Law** (the paper's Eq. 6, two mechanically equivalent fibre families at ±γ to the load axis, common dispersion κ):
  Ψ = (μ/2)(I₁ − 3) + (μ k₁ / k₂){exp[k₂(κI₁ + (1 − 3κ)I₄ − 1)²] − 1}.
  Here k₁ is dimensionless, a multiple of μ.
- **Fit:** μ = 0.2014 MPa, k₁ = 243.6, k₂ = 0.1327, κ = 0.1404 ± 0.0028. R² 99.5 % parallel to the Langer lines and 97.96 % for the perpendicular prediction.
- **Specimens:** back skin of 81- and 89-year-old donors; uniaxial at 0.012 s⁻¹; 68 mm free length, 2.25 mm thick.
- **Abaqus constants as printed:** C₁₀ = 0.1007 MPa, k₁ = 24.53 MPa, k₂ = 0.1327. The paper states the conversion k₁(Abaqus) = k₁μ. That gives 243.6 × 0.2014 = **49.06 MPa, not 24.53** (computed here).
  - Abaqus's HGO energy is C₁₀(Ī₁ − 3) + (k₁/2k₂) Σ over the N families of [exp(k₂Ē²) − 1]. Summing two equivalent families makes the paper's Eq. 6 match k₁(Abaqus) = μk₁.
  - So the printed 24.53 MPa looks like a factor-2 slip, or Eq. 6 is per family. **Check the published version before use.**
- **Not transferable without γ (computed here).**
  - The paper's small-strain modulus (Eq. 16) is E₁ = μ[3 + 8k₁(1 − 3κ)²(1 − 3cos²γ sin²γ)] / [1 + 2k₁(1 − 3κ)² sin⁴γ].
  - With the fitted constants, E₁ is 132 MPa at γ = 0°, 5.2 MPa at 30°, 1.13 MPa at 41°, 0.80 MPa at 45° and 0.63 MPa at 60°.
  - The fibre angle of each sample came from that sample's histology (Table 2, an image, not read).
  - **(judgement)** The fitted triplet describes those samples. A model that uses it must use their γ, or refit.
- The authors note: uniaxial data alone do not make the fit unique. Biaxial and shear tests are needed. The fit covers the dermis only, in 2D, with fibres normal to the surface ignored.

### 8.2 Other laws and parameters found

| Model | Law | Parameters | Data | Depth | Source |
|---|---|---|---|---|---|
| Forearm skin with microrelief (FE) | one-term Ogden per layer; stratum corneum neo-Hookean | epidermis μ 7.75 MPa, α 2.43; dermis μ 20.5 kPa, α 3.30; hypodermis μ 9.4 kPa, α 4.03; SC E 360 MPa dry, 6 MPa wet; thicknesses SC 20 µm, epidermis 50 µm, dermis 0.84 mm, hypodermis 2 mm | taken from Groves et al. 2012 (CMBBE 15:73–82) and others | partial | `diosa2021` |
| In vivo forearm and upper arm | Ogden + QLV + orthogonal initial stress | constants in the body only; neo-Hookean could not fit | micro-robot | abstract | `flynn2011` |
| In vivo forearm and upper arm, several volunteers | Ogden and Tong–Fung, with pre-stress | error of fit 13.7–21.5 % | rich deformations | abstract | `flynn2011b` |
| In vivo forearm, 4 subjects | non-linear anisotropic membrane (a published law) | 10 parameter sets; large differences between subjects and between left and right arms | multiaxial loading | abstract | `kvistedal2009` |
| Excised human and mouse skin | Weiss transversely isotropic fibres in a Veronda–Westmann matrix, 3 fibre families | in the body only | uniaxial on circular specimens, three axes | abstract | `groves2013` |
| Excised human back skin | GOH | see 8.1 | uniaxial | full | `niannaidh2012b` |
| Bulge test vs Langer lines | 2D and 3D GOH | failed to capture bulge-test anisotropy | — | as quoted (R12b) | `limbert2017` |

**Reading (judgement).**
- One-term Ogden fits each test well but carries no direction.
- GOH carries direction, but its constants depend on γ and its uniaxial fits are not unique.
- The in vivo arm constants that would settle this (Flynn 2011, Kvistedal 2009) are behind paywalls (Access needed).
- **Choice:** a GOH-type membrane with one fibre family plus dispersion, calibrated to in vivo arm data (section 10.2). Do not import the back-skin triplet unchanged.

## 9. Does skin matter for what the model does now? (derived)

- **Passive joint torque.** In the classic dissection study, skin carried 2 % of the torque needed to move a joint in its mid-range. The capsule carried 47 %, muscles 41 % and tendons 10 % (cat wrist; Johns and Wright 1962, abstract; `johnswright1962`).
- **An upper bound near the end of flexion (derived).**
  - Posterior skin at stretch 1.4, if bonded and taut, with a membrane stiffness of E₁h ≈ 0.66 MPa × 1.2 mm ≈ 0.8 kN/m and linear response (a lower bound on stress for a stiffening law), would carry about 300 N/m.
  - Over half of a 26 cm forearm circumference (about 13 cm), that is about 40 N. At about 2.5 cm from the elbow axis it would resist flexion with about 1 N·m (computed here).
  - That is comparable to passive end-range elbow moments. It is far above the 2 % share above.
  - The gap is the slack and the sliding of section 7.2: real skin is not taut over the olecranon at extension.
  - **(judgement)** Skin can be left out of the curl, provided that, when it is added, its rest shape carries the slack. If added without slack, it would wrongly stiffen deep flexion by up to about 1 N·m.
- **Muscle shape and lines of pull:** negligible. Skin is outside the fat (R9: fat confinement is negligible).
- **Outside contact:** essential. Skin and fat together set the contact patch and the load spread under a cuff, hand or table (R9 stage b; R12b).

## 10. Recommendation

### 10.1 Stages

| Stage | What | When | Cost |
|---|---|---|---|
| S0 (now) | No skin. The validation targets that come from skin markers keep R9's caveat on soft-tissue artefact | the curl, as now | none |
| S1 | Skin as a pre-stretched, fibre-reinforced membrane on the outer surface of R9's fat sleeve; tension-field (no compression); bonded to the fat; on a sliding patch over the olecranon | when outside contact, cuffs, or the arm's surface shape become goals | one triangulated surface per segment (a few thousand triangles at 4–8 mm); one new material; no new volume unknowns if the membrane nodes are the fat sleeve's outer nodes |
| S2 | Skin as solid-shell bricks or a Kirchhoff–Love shell, two layers (epidermis + dermis), with bending | only if wrinkles, creases or contact pressure under sharp objects are claims | high; below the 8 mm cell size |

### 10.2 S1 material (composite, with ranges)

| Parameter | Value | Range | Basis |
|---|---|---|---|
| Thickness h | MULTIS by site, sex, age and BMI (section 1) | ±0.3 mm | `neumann2018`, full |
| Density | 1,100 kg/m³ **(assumed; not researched here)** | 1,000–1,200 | — |
| Matrix shear modulus μ | 40 kPa | 10–200 | derived from `khatyr2004` (abstract) E₂; `feng2022oce`; `niannaidh2012b` |
| Fibre direction | limb axis on the forearm; elsewhere the major principal direction of the pre-stretch solution | ±15° (`khatyr2004` 5.3 ± 5.8°; `laiacona2019` individual variation) | section 3 |
| Fibre dispersion κ | 0.14 | 0.10–0.17 | `niannaidh2012b`, full |
| Fibre k₁ (absolute, per family) | 0.13 MPa | 0.05–0.5 | derived: the initial fibre tangent 4k₁ = E₁ − E₂ ≈ 0.53 MPa (`khatyr2004`) |
| Fibre k₂ | 5 | 3–10 | derived: with k₁ 0.13 MPa, the fibre tangent dσ/dλ of the uniaxial Cauchy fibre stress reaches 76 MPa at a stretch of 1.3 and 1,532 MPa at 1.4 (computed here; printed 78 and 1,560 until R25b's correction, which were rounding errors). That brackets the ex vivo 40–160 MPa near 1.3. Higher k₂ stiffens too early |
| Pre-stretch λ₀ | 1.05 along the fibre, 1.08 across | 1.02–1.12 | section 4 |
| Compression | none (tension field) | — | section 7.2 |
| Viscosity | none for the curl; later two Prony terms (τ 0.1–1 s and 30–100 s, relative moduli 0.2–0.4) | — | section 5, derived |
| Failure check | flag stretch > 1.4 from the unstressed state | 1.4–1.7 | `niannaidh2012`, `ottenio2015` |

**Caveat.** The fibre constants are **derived** from an abstract (`khatyr2004`) and an ex vivo study. They are a starting point to be fitted to in vivo arm data (tests T2–T4), not inputs.

### 10.3 How to set the pre-stretch and the rest shape

1. Build the skin on the fat sleeve's outer surface at a mid-flexion posture, about 60–90° **(judgement)**. The skin is closest to taut everywhere there.
2. Compute the unstressed shape by inverse elastostatics, or by multiplicative pre-stretch: F = F_e · F₀⁻¹ with F₀ = diag(λ₀₁, λ₀₂). Choose it so that the membrane carries 10 N/m (5–20) in the reference posture (section 4).
3. Over the olecranon, reduce λ₀ towards 1 (or below, as slack), so that full extension is slack and 90–135° flexion stays below a stretch of 1.4. The amount is set by test T3.
4. The fibre direction is the major principal direction of the resulting in-plane pre-stress, except on the forearm, where it is the limb axis.

### 10.4 Attachment

- **Skin to superficial fat:** bonded, sharing nodes (R13c row 17; dense vertical superficial retinacula). No interface law is needed.
- **Fat to deep fascia:** sliding with sparse ties, which is R13c row 16 (T1 with a tangential stiffness k_t, unknown per area).
  - **Proposal (derived):** fit k_t so that skin slides 19–79 mm relative to the elbow axis through flexion (`choi2023`) and 1–4 mm over the ulnar border in rotation (`kulesh2015`).
  - The lower bound on stiffness (barely tied) is the olecranon. The upper bound is the cubital fossa and the epicondyles, which should be tied (`francalancia2026`).
- **Over the olecranon:** skin and fat on the subcutaneous bursa, frictionless sliding (R13c row 18).
- **At creases** (cubital fossa, wrist): tie the membrane to the deep fascia along the crease lines **(judgement)**. This makes the fold appear where it does in life.

### 10.5 Contact with outside objects

- Unilateral contact on the membrane's outer surface, with regularised Coulomb friction: μ_s 0.5 and μ_d 0.45 dry, ×1.8 when wet (section 6).
- Self-contact between forearm and upper-arm skin in deep flexion uses the same law at μ 0.5 (unmeasured; sensitivity 0.3–1.0).
- The method follows R12b. Use IPC (a barrier method that never lets surfaces cross) for contacts that open and close, off by default because its distance parameter changes the model. Otherwise use P7's semismooth Newton active set.
- The skin's outer surface needs only point–triangle and edge–edge queries against the obstacle. It does not need the tissue's internal contact set.

### 10.6 Tests

| Test | What | Target | Pass |
|---|---|---|---|
| T1 Thickness | membrane h at the 24 MULTIS sites | MULTIS by sex (R9b rows) and the regression (section 1.2) | within 1 SD |
| T2 In-plane stiffness | simulate a uniaxial in vivo extensometer on the model's volar forearm, along and across the axis | E₁ 657 kPa, E₂ 130 kPa (`khatyr2004`, **lead only, abstract**); E₁/E₂ ≈ 5 | within the range once the full text gives the spread |
| T3 Elbow strain field | flex 0°→90°, compare the skin's principal Green strains | olecranon E₁ ≈ 0.5, E₂ ≈ 0.3; cubital fossa E₂ ≈ −0.4; extremes −0.34 to −0.49 and +0.36 to +0.60 (`obropta2020patent`) | extremes within the six-subject range; signs right by region |
| T4 Volar forearm extension | 90°→180° | E₁ 26 ± 2 %, Eyy 23 ± 2 %, Exx −6 ± 1 % (`maiti2016`) | within 2 SD |
| T5 Skin slide | marker displacement relative to the elbow axis at ¼, ½, ¾ and full flexion | 19, 34, 51, 79 mm (`choi2023`) | within 25 % |
| T6 Rotation slide | dorsal proximal skin vs the radius at 10, 30 and 70° pronation | 31, 62, 81 mm; ulnar border 1–4 mm (`kulesh2015`, cadaver) | within 25 % |
| T7 Rest tension | membrane tension at mid-flexion on the forearm and posterior upper arm | 5–20 N/m (section 4) | in range |
| T8 Passive moment | elbow passive moment with and without skin, 0–135° | skin adds < 5 % of the passive moment in mid-range (`johnswright1962`, lead) and does not stiffen end-range by more than 0.2 N·m **(judgement)** | yes |
| T9 Friction | slide a rigid block over the model's forearm at 1–15 N | μ_d 0.45 dry (the input), with the deformation component adding ≤ 0.05 (`diosa2021`) | yes |
| T10 Indentation | 0.5–2 g and a 5 mm sphere on the volar forearm, skin + fat + muscle | E* 8 kPa (`zahouani2009`, abstract) to 16–25 kPa (`junker2023`, full) | within the range |
| T11 Patch test | membrane under uniform biaxial stretch; GOH stress against the closed form | analytic | to round-off |

## 11. Proposed CSV rows

For a new table `reference/measurements/k_multi_skin_r14h.csv`, in the column layout of `k_multi_skin_r10a.csv`. Rows that only restate R9, R9b or R10a are not repeated.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"stratum corneum thickness, dorsal forearm","skin, human, living (biopsy)",18.3,um,4.9,SD,71,"71 volunteers of Nordic ancestry; biopsy, microscopy with a damage-preventing preparation",Abstract,abstract,"Shoulder 11.0 (2.2), buttock 14.9 (3.4) um; thinner with years of smoking.",sandbymoller2003
"cellular epidermis thickness, dorsal forearm","skin, human, living (biopsy)",56.6,um,11.5,SD,71,as above,Abstract,abstract,"Shoulder 70.3 (13.6), buttock 81.5 (15.7) um; men thicker (p<0.0001); no age effect.",sandbymoller2003
"epidermal thickness, volar forearm, 90 deg elbow flexion","skin, human, living",108,um,14,SD,1,"1 Caucasian man, 38 y, right arm, shaved; OCT (VivoSight), 600 images",Results 3.2; Fig 9,full,"Full extension 90 +/- 12 um (-20 %, p=0.001). Single subject.",maiti2016
"principal Green-Lagrange strain E1, volar forearm, 90 to 180 deg","skin surface, human forearm, living",26.1,%,2.3,SD,1,"1 man, 38 y; 3D DIC, 5.9 cm2 area; reference at 90 deg flexion",Table 3,full,"Exx -5.6 +/- 1.0, Eyy 23.3 +/- 2.2, Exy 7.6 +/- 1.7, E2 -8.4 +/- 1.2 %. Eyy > 30 % near the elbow, < 20 % near the wrist.",maiti2016
"principal Green strain, maximum over the elbow at 90 deg flexion","skin surface, human elbow, living",0.46,dimensionless,0.36-0.60,range,6,"6 subjects (23.2 +/- 2.8 y); 3D DIC, ~1 mm2 resolution; reference at full extension",Patent Table 3,partial,"Per subject 0.46, 0.36, 0.49, 0.60, 0.42, 0.46 (A-F). Stretch 1.31-1.48 (computed here). Olecranon: E1 ~0.5, E2 ~0.3 (subject A).",obropta2020patent
"principal Green strain, minimum over the elbow at 90 deg flexion","skin surface, human elbow, living",-0.42,dimensionless,-0.49 to -0.34,range,6,as above,Patent Table 3,partial,"Per subject -0.41, -0.43, -0.34, -0.44, -0.42, -0.49 (A-F). Cubital fossa (compression along the limb). Stretch 0.14-0.57 (computed here).",obropta2020patent
"length change of lines of non-extension over elbow flexion","skin surface, human elbow, living",6,%,not reported,not applicable,6,as above,Patent text,partial,"Lines along principal directions: 17 %. 54 LoNEs, 46 principal lines.",obropta2020patent
"in-plane Young's modulus near the forearm axis (extensometer, FE inversion)","skin, human forearm, living",657,kPa,not reported,not applicable,63,"63 people of various ages; uniaxial in vivo extension in four directions; orthotropic FE inversion",Abstract,abstract,"Across the axis E2 130 kPa; G12 132 kPa; main direction 5.33 +/- 5.78 deg from the limb axis. Four-parameter viscoelastic model fits creep and relaxation.",khatyr2004
"Young's modulus of dermis, dorsal forearm (Rayleigh-wave OCE, 0.2-1 kHz)","skin (dermis), human forearm, living",52,kPa,7,SD,1,"subject 1, man, early 30s; dermal thickness assumed 1 mm",Table 3,full,"Subject 2 (woman): 27 +/- 1 kPa. Epidermis 4.57 / 3.48 MPa (4-10 kHz); hypodermis 18 +/- 2 / 12 +/- 1 kPa. Preprint.",feng2022oce
"complex modulus, dynamic indentation 10 Hz, youngest group","skin, human, living",10.7,kPa,2.6,SD,46,"46 subjects 18-70 y in three age groups; Kelvin-Voigt",Abstract,abstract,"Oldest group 7.2 +/- 2.1 kPa. Weak correlation with suction parameters.",boyer2009
"GOH matrix modulus mu (uniaxial fit, parallel sample)","skin (dermis), human back, excised",0.2014,MPa,not reported,not applicable,1,"back skin, donors 81 F and 89 M; 0.012 1/s; Van Gieson histology for fibre angle",Section 3.2,full,"k1 243.6 (x mu; = 49.06 MPa computed here, printed Abaqus 24.53 MPa), k2 0.1327, R2 99.5 %. Depends on gamma from that sample's histology.",niannaidh2012b
"collagen dispersion factor kappa","skin (dermis), human back, excised",0.1404,dimensionless,0.0028,SE (as printed +/-),12,"12 samples, two donors (81 F, 89 M); 2D histology parallel to the epidermis",Abstract; Table 1,full,"Sample values 0.1009-0.1675. Preferred fibre orientation vs Langer lines R2 0.95, p<0.001.",niannaidh2012b
"shrinkage of excised human skin, parallel to Langer lines","skin, human, excised",9,%,not reported,not applicable,not reported,"Ridge and Wright 1966",Section 2.2,full (as quoted),"Perpendicular 5 %.",niannaidhdestrade2019
"anisotropy index trend with age (Reviscometer), volar forearm","skin, human forearm, living",R2 0.59 linear rise,qualitative,not applicable,not applicable,78,"78 volunteers (37 F, 41 M), 3-93 y; Reviscometer RRTmax/RRTmin",Section 3; Fig 9,full,No sex effect. Outliers among Asian volunteers.,niannaidhdestrade2019
"strain asymmetry ratio under 17 kPa aspiration","skin, human posterior upper arm and calf, living",1 to -0.75,dimensionless range,not applicable,not applicable,not reported,"subjects 18-30 y; aspiration device with dermal camera",Abstract,abstract,"Transversely isotropic 2D model fits; orientations differ significantly between individuals.",laiacona2019
"friction coefficient, dry skin, spherical probes (pooled)","skin, human, mostly inner forearm, living",0.5,dimensionless,>0.2,lower bound,not applicable,"review of type A studies; pressure from Hertz estimates",Abstract; Sect. 3.1.1; Fig 6,full,"Power law b = -0.10 (SE 0.21) dry, -0.53 (SE 0.37) wet; wet typically > 1.",derler2012
"friction coefficient, dry inner forearm, non-spherical sliding probes","skin, human inner forearm, living",0.61,dimensionless,0.25,SD,not applicable,"studies Sivamani, Li, Nakajima, Gupta",Sect. 3.1.1,full,"Range 0.24-1. Wet/dry 1.7-1.8.",derler2012
"friction coefficient, dry skin, rotating probes (pooled)","skin, human, many sites, living",0.53,dimensionless,0.39,SD,not applicable,"PTFE, PA, aluminium rings and discs",Sect. 3.1.2,full,"Median 0.42.",derler2012
"friction coefficient, inner forearm against hospital textile, natural skin, men","skin, human inner forearm, living",0.41,dimensionless,0.04,SD,11,"11 men (all 22: 31.7 +/- 8.4 y); force plate; 14.8 N on 44 cm2 (3.4 kPa); 140 mm/s",Sect. 3.2; Fig 10,partial,"Women 0.42 +/- 0.03. Wet fabric 0.88 +/- 0.08 (men), 0.95 +/- 0.04 (women).",gerhardt2008
"ratio of dynamic to static friction coefficient, skin on aluminium","skin, human forearm and index pad, living",0.85,dimensionless,R2 0.97,fit quality,50,"50 adults (34 M, 16 F; median age 28); aluminium cylinder 20 mm, 1.2 N, 10 mm/s",Results,full,"Friction rises with age, room temperature and humidity; falls with body hair and height; dorsal forearm lowest of three sites.",veijgen2013
"share of joint torque carried by skin, mid-range","skin, cat wrist",2,%,not reported,not applicable,not reported,"dissection sequence on cat wrist",Abstract,abstract,"Capsule 47 %, muscle 41 %, tendon 10 %.",johnswright1962
```

The MULTIS regression rows of section 1.2 would be added to `g_multi_arm_fat_thickness_open_data_r9b.csv`, or to a new `g_` table, in that file's layout.

## 12. Gaps

1. **In vivo arm constitutive constants:** Flynn 2011 (Ogden + QLV + pre-stress), Kvistedal 2009 and Khatyr 2004, all closed. These would replace the derived fibre constants of 10.2.
2. **A tension-line map of the living arm** and its change with elbow angle. Reviscometer or aspiration surveys could give it (`laiacona2019`, `niannaidhdestrade2019`).
3. **Retinacula cutis per area in the arm** (density, angle, stiffness), needed for the tangential tie k_t. None found (R9b). Derive k_t from skin slide (test T5).
4. **Skin-on-skin friction.** None found.
5. **Viscoelastic time constants of arm skin.** None usable.
6. **Arm skin's excision shrinkage.** Only back skin (human, as quoted) and dog.
7. **Obropta's elbow data in full** (MIT thesis, DSpace, open, rate-limited at fetch time; IEEE 2015 paper closed). It would give strain maps at 15° steps.

## Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| Skin is a pre-stretched sheet | A membrane carries load only in tension and in its plane; pre-stretch sets its small-strain stiffness and why cuts gape | hyperelasticity, fibre-reinforced materials (tissue chapters) |
| Why skin stiffness depends on how you measure it | The same tissue gives 8 kPa to 100 MPa: direction of load, strain level, the layer beneath and pre-stress | stress and strain, the toe region of collagen (tendon chapters) |
| Fibres, dispersion and tension lines | GOH with dispersion κ; anisotropy from fibre direction and from pre-stretch cannot be told apart in one test | fibre-reinforced law of the muscle chapter |
| Skin over a moving joint | Large stretch behind the elbow, folding in front, sliding between them; why the rest shape must carry slack | elbow kinematics; interfaces (`tissue/attachment.md`, `tissue/contact.md`) |
| Friction of skin | Coulomb friction; adhesion vs deformation components; moisture | contact chapter |

## Proposed labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| Stretch a skin patch | Pulls a square GOH membrane patch biaxially; turns the fibre angle γ and dispersion κ; toggles pre-stretch | The toe and stiffening; E₁ from 0.6 to 130 MPa as γ goes from 60° to 0° (section 8.1); pre-stretch moves the operating point | analytic or one element; instant |
| Langer's experiment | Punches a round hole in a pre-stressed anisotropic sheet | The hole gapes into an ellipse along the tension; the excised disc shrinks 5–9 % | 2D membrane, ~2,000 triangles; a few Newton solves |
| Skin over the elbow | Flexes a cylinder pair with a skin sleeve, bonded or sliding, with or without slack over the olecranon | Stretch behind, folding in front, and the passive moment the skin adds when it has no slack (section 9) | 2D axisymmetric or ~5,000-triangle membrane on rigid bodies; under a second per step |
| Friction under a cuff | Presses and drags a block on a skin–fat layer, dry or wet | Coulomb stick–slip, the contact patch, μ ×1.8 when wet | 2D plane strain, ~3,000 elements |

## Proposed Lean statements

| Statement | Honest to prove? | Otherwise test |
|---|---|---|
| A membrane with tension-field energy (stress zero when either principal stretch < 1) has non-negative stored energy, and zero energy exactly in the unstretched and slack states | yes: algebra on principal stretches | — |
| For the GOH energy with two equivalent families, the small-strain modulus E₁(γ) equals the closed form of Eq. 16, and is minimised for γ in (45°, 90°) and maximised at γ = 0 for k₁ > 0 | the closed form yes, by symbolic differentiation of the 2D incompressible energy; the extremum claim is a calculus exercise for fixed κ < 1/3 | numeric plot (lab 1) |
| A uniform pre-stretch λ₀ of an incompressible isotropic membrane gives a uniform in-plane tension T = h₀ ∂W/∂λ / λ₀ (the relation behind section 4's consistency check) | yes | — |
| Coulomb friction with the dissipation form satisfies the maximum-dissipation inequality | yes; already a classic convex-analysis result | — |
| The fitted constants reproduce in vivo strains (T3–T5) | no | tests T2–T10 |

## Access needed

| Citation | DOI/URL | What it would give | Who to ask |
|---|---|---|---|
| Flynn C, Taberner A, Nielsen P (2011). Mechanical characterisation of in vivo human skin using a 3D force-sensitive micro-robot and finite element analysis. Biomech Model Mechanobiol 10(1):27–38 | 10.1007/s10237-010-0216-8 (ResearchSpace holds a text copy, login required) | Ogden μ, α, QLV constants and initial stresses for the anterior forearm and posterior upper arm: the in vivo arm skin law | University of Auckland library, or the authors (Flynn, Taberner) |
| Flynn C, Taberner AJ, Nielsen PMF (2011). Modeling the mechanical response of in vivo human skin under a rich set of deformations. Ann Biomed Eng 39(7):1935–1946 | 10.1007/s10439-011-0292-7 | Ogden and Tong–Fung constants and pre-stress per volunteer | as above |
| Khatyr F et al. (2004). Model of the viscoelastic behaviour of skin in vivo and study of anisotropy. Skin Res Technol 10(2):96–103 | 10.1111/j.1600-0846.2004.00057.x | Spread of E₁, E₂, G₁₂; the four viscoelastic constants by age | Wiley; authors (FEMTO-ST, Besançon) |
| Kvistedal YA, Nielsen PMF (2009). Estimating material parameters of human skin in vivo. Biomech Model Mechanobiol 8(1):1–8 | 10.1007/s10237-007-0112-z | Ten in vivo forearm anisotropic membrane parameter sets | Springer; authors |
| Pailler-Mattei C, Bec S, Zahouani H (2008). In vivo measurements of the elastic mechanical properties of human skin by indentation tests. Med Eng Phys 30(5):599–606 | 10.1016/j.medengphy.2007.06.011 | Two-layer skin and subcutis moduli on the forearm (not confirmed here) | Elsevier; authors (Lyon) |
| Groves RB et al. (2013). An anisotropic, hyperelastic model for skin. J Mech Behav Biomed Mater 18:167–180 | 10.1016/j.jmbbm.2012.10.021 | Weiss + Veronda–Westmann constants for human skin; source of the Ogden layer constants used by `diosa2021` (via Groves 2012) | Elsevier; Cardiff authors |
| Obropta EW, Newman DJ (2015). A comparison of human skin strain fields of the elbow joint for mechanical counter pressure space suit development. IEEE Aerospace Conference | 10.1109/AERO.2015.7119176 (DOI not verified here); thesis at dspace.mit.edu/handle/1721.1/98588 (open, rate-limited at fetch time) | Strain maps at 15° steps for four subjects | retry DSpace later |
| Boyer G et al. (2009). Dynamic indentation on human skin in vivo: ageing effects. Skin Res Technol 15(1):55–67 | 10.1111/j.1600-0846.2008.00324.x | Kelvin–Voigt stiffness and damping by age | Wiley; authors |
| Johns RJ, Wright V (1962). Relative importance of various tissues in joint stiffness. J Appl Physiol 17(5):824–828 | 10.1152/jappl.1962.17.5.824 | Method and data behind the 2 % skin share | APS (old issues often free) |

## Sources

Registry update proposed: `niannaidh2012` can move from `abstract` to `full`. Its author preprint is open at researchrepository.ucd.ie/rest/bitstreams/11956/retrieve.

Existing registry ids used: `santiago2022`, `wang2025skin`, `junker2023`, `flynn2011`, `flynn2011b`, `neumann2018`, `wang2023skin`, `peperkamp2019`, `diridollou2000`, `zahouani2009`, `niannaidh2012`, `agache1980`, `escoffier1989`, `geerligs2010`, `sim2014`, `gibney2010`, `choi2023`, `kulesh2015`, `francalancia2026`, `si2023`, `rudolph2019`, `limbert2017`, `li2020-ipc`. Iatridis et al. 2003 is cited through R13c and is not in the registry.

New sources proposed:

| Proposed id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `niannaidh2012b` | Ní Annaidh A, Bruyère K, Destrade M, Gilchrist MD, Maurini C, Otténio M, Saccomandi G (2012). Automated estimation of collagen fibre dispersion in the dermis and its contribution to the anisotropic behaviour of skin. Annals of Biomedical Engineering 40(8):1666–1678 | 10.1007/s10439-012-0542-3; arXiv:1203.4733 | arXiv author copy | full (arXiv version) |
| `niannaidhdestrade2019` | Ní Annaidh A, Destrade M (2019). Tension lines of the skin. In: Limbert G (ed.), Skin Biophysics, Springer, pp. 265–280 | 10.1007/978-3-030-13279-8_8 (DOI not verified); author copy maths.universityofgalway.ie/~destrade/Publis/destrade_chapter_book_19.pdf | author-posted copy | full |
| `maiti2016` | Maiti R, Gerhardt L-C, Lee ZS, Byers RA, Woods D, Sanz-Herrera JA, Franklin SE, Lewis R, Matcher SJ, Carré MJ (2016). In vivo measurement of skin surface strain and sub-surface layer deformation induced by natural tissue stretching. Journal of the Mechanical Behavior of Biomedical Materials 62:556–569 | 10.1016/j.jmbbm.2016.05.035; eprints.whiterose.ac.uk/101138 | CC BY 4.0 | full |
| `obropta2020patent` | Obropta EW Jr, Newman DJ (2020). Digital image correlation for measuring skin strain and deformation. US Patent 10,555,697 B2 (filed 2015-10-05, granted 2020-02-11), Massachusetts Institute of Technology | patents.google.com/patent/US10555697B2 | US patent (public) | partial (text via summarising fetch) |
| `feng2022oce` | Feng X, Li G-Y, Ramier A, Eltony AM, Yun S-H (2022). In vivo stiffness measurement of epidermis, dermis, and hypodermis using broadband Rayleigh-wave optical coherence elastography. arXiv:2201.12258 | arxiv.org/abs/2201.12258 | CC BY 4.0 | full (preprint) |
| `khatyr2004` | Khatyr F, Imberdis C, Vescovo P, Varchon D, Lagarde JM (2004). Model of the viscoelastic behaviour of skin in vivo and study of anisotropy. Skin Research and Technology 10(2):96–103 | 10.1111/j.1600-0846.2004.00057.x | — | abstract |
| `laiacona2019` | Laiacona D, Cohen JM, Coulon K, Lipsky ZW, Maiorana C, Boltyanskiy R, Dufresne ER, German GK (2019). Non-invasive in vivo quantification of human skin tension lines. Acta Biomaterialia 88:141–148 | 10.1016/j.actbio.2019.02.003 | — | abstract |
| `ottenio2015` | Ottenio M, Tran D, Ní Annaidh A, Gilchrist MD, Bruyère K (2015). Strain rate and anisotropy effects on the tensile failure characteristics of human skin. JMBBM 41:241–250 | 10.1016/j.jmbbm.2014.10.006 | — | abstract |
| `boyer2009` | Boyer G, Laquièze L, Le Bot A, Laquièze S, Zahouani H (2009). Dynamic indentation on human skin in vivo: ageing effects. Skin Research and Technology 15(1):55–67 | 10.1111/j.1600-0846.2008.00324.x | — | abstract |
| `sandbymoller2003` | Sandby-Møller J, Poulsen T, Wulf HC (2003). Epidermal thickness at different body sites: relationship to age, gender, pigmentation, blood content, skin type and smoking habits. Acta Dermato-Venereologica 83(6):410–413 | 10.1080/00015550310015419 | open access (journal) | abstract |
| `derler2012` | Derler S, Gerhardt L-C (2012). Tribology of skin: review and analysis of experimental results for the friction coefficient of human skin. Tribology Letters 45(1):1–27 | 10.1007/s11249-011-9854-y; dora.lib4ri.ch/empa/item/empa:5111 | repository copy (published version) | full |
| `gerhardt2008` | Gerhardt L-C, Strässle V, Lenz A, Spencer ND, Derler S (2008). Influence of epidermal hydration on the friction of human skin against textiles. Journal of the Royal Society Interface 5(28):1317–1328 | 10.1098/rsif.2008.0034; PMC2607440 | PMC free copy (© Royal Society) | partial (summarising fetch) |
| `veijgen2013` | Veijgen NK, Masen MA, van der Heide E (2013). Variables influencing the frictional behaviour of in vivo human skin. JMBBM 28:448–461 | 10.1016/j.jmbbm.2013.02.009; ris.utwente.nl/ws/files/6891785/2013-Veijgen-JMBBM.pdf | author copy | full (tables are images, not read) |
| `diosa2021` | Diosa JG, Moreno R, Chica EL, Villarraga JA, Buganza Tepole A (2021). Changes in the three-dimensional microscale topography of human skin with aging impact its mechanical and tribological behavior. PLoS ONE 16(7):e0241533 | 10.1371/journal.pone.0241533 | CC BY 4.0 | partial (summarising fetch) |
| `kvistedal2009` | Kvistedal YA, Nielsen PMF (2009). Estimating material parameters of human skin in vivo. Biomechanics and Modeling in Mechanobiology 8(1):1–8 | 10.1007/s10237-007-0112-z | — | abstract |
| `groves2013` | Groves RB, Coulman SA, Birchall JC, Evans SL (2013). An anisotropic, hyperelastic model for skin: experimental measurements, finite element modelling and identification of parameters for human and murine skin. JMBBM 18:167–180 | 10.1016/j.jmbbm.2012.10.021 | — | abstract |
| `johnswright1962` | Johns RJ, Wright V (1962). Relative importance of various tissues in joint stiffness. Journal of Applied Physiology 17(5):824–828 | 10.1152/jappl.1962.17.5.824 | — | abstract (via search record) |
| `pailler-mattei2008` | Pailler-Mattei C, Bec S, Zahouani H (2008). In vivo measurements of the elastic mechanical properties of human skin by indentation tests. Medical Engineering and Physics 30(5):599–606 | 10.1016/j.medengphy.2007.06.011 | — | abstract (no numbers in it) |
