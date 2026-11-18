# R14a2: the triceps medial head's fibre length and body size

Research round of 2026-11-17, base commit `5f0b1479`. It extends R14a (`r14a-triceps.md`, section 2: composite 75 mm, range 60–95 mm) and R13a. Nothing in code, spec, registry, book, plan, issues or ledger was changed. Every "computed here" number comes from `tools/research/r14a2/r14a2_fibre_scaling.py`; its README gives the inputs, their checksums and the expected output (82 of 82 values match).

**How to read the labels** (as in R10a):

- `full`: the methods and the parts the numbers come from were read.
- `abstract`: only the abstract was read. Its numbers are leads, not model inputs.
- "As quoted": a number read in one paper and attributed by it to another.
- "Read from figure": digitised by eye from a published graph, to about ±0.1 cm.
- "Computed here": this project's arithmetic, done by the script above.
- **(judgement)**: a reading of the evidence that no single source states.
- *Derived*: a model value built from measured values and stated assumptions, not measured itself.

## Summary

**The owner's question.** Can a person's size (height, humerus length) give the medial head's fibre length, for example through its ratio to the lateral head?

**Short answer.** Size cannot set fibre length. The ratio between heads can, and it gives about 85 mm.

1. **Body size does not predict fibre length, within any study that tested it.**
   - **Son, Ward and Lieber 2024** dissected 896 muscles from 34 legs and normalised every fibre to sarcomere length. (Normalising means rescaling the measured length to the length it would have at the sarcomere length where force peaks, 2.7 µm, so that fixation posture drops out.) Their subjects were 152–188 cm tall and 58–105 kg.
     - None of the 28 muscles' fibre lengths correlated with body mass (mean r² 0.04).
     - None of the 13 thigh muscles correlated with femur length (r² 0.06).
     - None of the 11 leg muscles correlated with tibia length.
     - The authors advise that models "should not scale fiber length with body size or bony segment length" (`son2024`, full).
   - **Murray 2000** measured 10 arms. Fascicle length correlated with bone length only in brachioradialis and ECRL, not in the triceps (`murray2000`, full). The reason is arithmetic:
     - the humeri varied by 4.4 % (CV, coefficient of variation: SD over mean);
     - the lateral head's fascicles varied by 30 %.
     - Even if fibres grew exactly in proportion to the humerus, humerus length could explain at most 2 % of the lateral head's variance and 7 % of the long head's. Detecting that would need 107–360 arms *(computed here)*.
2. **Correcting for size between studies changes almost nothing for this model.**
   - The atlas humerus is 309 mm long, 0.967 of Murray's mean.
   - Scaling Murray's lateral head by that ratio moves it from 89.7 to 86.7 mm *(computed here)*. This 3 % is far below the 18–23 % scatter between studies.
   - Most studies give no height or bone length anyway (table 1.1).
3. **The ratio between heads in the same study is usable, and is the best lever we have.** Same-study ratios cancel each study's fixation and method bias. Composites (n-weighted geometric means, *computed here*):

   | Ratio | Composite | Between-study SD of ln(ratio) | Studies |
   |---|---|---|---|
   | medial / lateral | 0.89 | 0.18 | 3 |
   | medial / long | 0.89 | 0.23 | 4 |
   | medial / geometric mean of the other two | 0.85 | 0.17 | 3 |

   Applied to Murray's sarcomere-normalised heads, renormalised to the model's 2.7 µm, they give three *derived* values for the medial head:
   - **80 mm** (67–96) via the lateral head;
   - **89 mm** (75–105) via the geometric mean;
   - **109 mm** (87–136) via the long head.

   The long-head route is inflated because Murray's lateral head is short against his long head: a ratio of 0.73, against 0.78–1.20 elsewhere.
4. **A new direct in-vivo measurement.** Akima's group imaged the medial and long heads of 13–17 young adults (20 y, 165 cm, 58 kg) with extended-field-of-view ultrasound (panoramic images long enough to hold whole fascicles).
   - At rest the medial head measured **8.7, 8.2 and 7.6 cm** at 120°, 90° and 60° of elbow flexion. The long head measured 8.7, 8.2 and 8.0 cm.
   - The medial/long ratio was 1.00, 1.00 and 0.95.
   - Source: read from figure, KAKENHI 17H02142 final report; the paper itself is `akima2020`, abstract only.
   - Under Murray's assumption about sarcomere length near full extension, 82 mm at 90° implies an optimal length of **73–90 mm** (*derived*, section 4).
5. **The model's lateral head is right; R14a's "96 mm at 2.7 µm" is a slip.**
   - Renormalising 93 mm from 2.8 to 2.7 µm multiplies it by 2.7/2.8, giving 89.7 mm, which is the model's 90 mm.
   - The long head's 134 mm is Holzbaur 2005's. It is not Murray's 127 mm renormalised (122.5 mm) *(computed here)*.

**Recommendation.**

- Set the medial head's optimal fibre length to **85 mm, range 70–100 mm, labelled *derived***. This is the centre of the three routes that do not lean on Murray's long head (80, 89, and 73–90 in vivo).
- It replaces R14a's 75 mm. The two overlap: the change is within the uncertainty, but every route now centres at 80–90 mm.
- Run the sensitivity at 70 and 100 mm.
- Do not add a body-size term for fibre length.
- Separately, the book's scaling rule multiplies every optimal fibre length by the stature ratio (`book/src/arm/scaling.md`). The 2024 data contradict that in the leg. The owner should decide whether to keep it.

**Open questions for the owner.**

- Accept 85 mm (*derived*) in place of 75 mm?
- Should the scaling chapter stop scaling fibre lengths with stature, as Son 2024 recommends, or keep it and note the evidence against it?
- Who can obtain Fridén & Lieber 2001 (normalisation, SD or SEM) and Langenderfer 2004 (the three heads with sarcomere lengths)? These two would replace this derivation with measurements.

## 1. Every study with triceps head fibre lengths, and who was measured

### 1.1 Subjects and methods

| Study | n, sex, age | Height, mass | Humerus / forearm | Method, fixation, posture | Sarcomere length | Heads (mm) as reported | Read |
|---|---|---|---|---|---|---|---|
| `murray2000` | 10 arms of 9 cadavers (5 M, 5 F); age not given | not per specimen; 5'0" to 6'4" overall | humerus 29.4–34.0 cm (32.0 ± 1.4); radius 22.1–26.6; ulna 24.0–28.9 (per specimen, Table 1) | fresh-frozen, thawed 36–48 h; frozen extended (5) or at about 90° (5); fascicles by dissection | laser diffraction; normalised to 2.8 µm | lateral 93 ± 28 (n 8); long 127 ± 21 (n 9); **medial not studied** | full |
| `ruggiero2016` | 1 woman, 104 y | 1.69 m, 73.4 kg | not given | embalmed; fascicles by rule | light microscopy: lateral 2.18, long 2.01, medial 2.10 µm; normalised to 2.7 | lateral 47; long 52; medial 32 | full |
| `friden2001deltoid` | 10 fresh cadaver specimens; sex and age not in abstract | not in abstract | not in abstract | high-pressure formaldehyde perfusion; microdissection | measured; whether lengths were normalised is not in the abstract | lateral 66.5 ± 5.4; long 85.3 ± 9.5; medial 64.5 ± 3.8 | abstract |
| `li2016tong` | 5 healthy controls (age and sex not stated); 5 stroke (3 M, 2 F, 44–63 y) | not stated | not stated | B-mode 7.5 MHz, 38 mm probe; mid-arm; 90° elbow, maximal contraction | none (in vivo) | controls: lateral 110 ± 28; long 92 ± 23; medial 88 ± 22 | full (R14a) |
| `akima2020` and the KAKENHI 17H02142 report | 13 (paper's abstract) or 17 (report's methods) young men and women, 20.1 ± 1.5 y | 165.3 ± 9.9 cm, 58.4 ± 11.3 kg | not given | EFOV B-mode; at rest and at 50/75 % MVC; 60°, 90° and 120° extension (180° = straight) | none (in vivo) | at rest, medial = long: 87 / 87 at 120° flexion; 82 / 82 at 90°; 76 / 80 at 60° (read from figure) | report full (Japanese); paper abstract |
| `langenderfer2004` (as quoted by `li2016tong`) | 2 women, 28 and 91 y | 65.9 and 63.6 kg; height not quoted | not quoted | cadaver; laser diffraction, 120 sarcomeres per muscle | normalised (convention not quoted) | lateral 103; long 176; medial 145, possibly belly lengths (R14a) | as quoted |
| `nelson2016` | 11 (6 F, 5 M), 23–71 y | **not measured** ("we did not quantify anthropometric data") | not measured | EFOV, 45 mm probe, passive; 25°, 55°, 80° flexion; distal half of the lateral head only | none | lateral (distal) up to 75 (mean of the longest subject); values in the figure only | full |
| `nelson2018` | 11 stroke survivors, 53.7 ± 13.3 y (both arms) | not given | not given | as nelson2016 | none | non-paretic lateral (distal), about 62 (0.98 cm is 15.9 %) *(computed here: 9.8/0.159)* | full |
| `lim2001` | 12 of 23 fresh-frozen limbs | not in abstract | not in abstract | dissection | not in abstract | long only: 108 superficial, 82 deep | abstract |
| `amis1979` (as quoted by `murray2000`) | 1 | — | — | not normalised | none | lateral 68; long 74 | as quoted |
| `an1981` (as quoted by `murray2000`) | 4 | — | — | serial sections; not normalised | none | lateral 84; long 102 | as quoted |
| `holzbaur2005` (model input) | none | — | — | copies Murray (said to be) | renormalised to 2.7 | lateral 114 (not Murray's mean), long 134, medial 114 (copied) | full |
| **This model** (`models/arm/arm.json`) | the BodyParts3D man | 1.72 m, 65 kg | atlas humerus 309.35 mm greatest length (R14g2's script); 274.8 mm shoulder to elbow centre *(computed here)* | — | 2.7 µm convention | lateral 90; long 134; medial 114 (copied) | — |

**DTI** (diffusion tensor imaging, an MRI method that traces fibre directions): no triceps fascicle length from DTI was found in any language. `chianca2023` (R14a) segmented the three heads for diffusion metrics only. DTI tractography of the arm has been validated against dissection for biceps only (search results: Charles et al. 2017, abstract seen, not read).

### 1.2 Normalised values

**To optimal sarcomere length (2.7 µm, the model's convention):**

- Murray: lateral 89.7 mm, long 122.5 mm *(computed here: × 2.7/2.8)*.
- Ruggiero: as printed (47, 52, 32).
- The others cannot be normalised. Fridén's normalisation is unknown. The in-vivo studies have no sarcomere length.

**To humerus length.** Only Murray gives humerus length with fascicles, and only as group means:

- lateral 89.7 / 320 = 0.28;
- long 122.5 / 320 = 0.38;
- the model's lateral head is 90 / 309 = 0.29.

**To height.** Only Ruggiero (1.69 m) and Akima (1.653 m mean) give a height. Akima's subjects are 0.96 of the model's stature *(computed here)*. Proportional scaling would raise 82 mm to 85 mm, which is within the reading error of the figure.

## 2. Does fibre length scale with humerus length or height?

### 2.1 Within studies

- **Murray 2000** (`murray2000`, full, Results p. 949): "Optimal fascicle length was significantly correlated to humerus (r = 0.656), radius (r = 0.671) and ulna lengths (r = 0.720) in brachioradialis, and radius (r = 0.753) and ulna lengths (r = 0.780) in ECRL." No such correlation is reported for the long or lateral triceps heads, biceps, brachialis or pronator teres. PCSA (physiological cross-sectional area, the total cross-section of the fibres) correlated with no bone length.
- **Why the triceps could not show it** *(computed here)*:
  - The humerus CV is 4.4 % (29.4–34.0 cm, a factor of 1.16).
  - The fascicle CVs are 30 % (lateral) and 17 % (long).
  - If fibre length were exactly proportional to humerus length, with the rest independent noise, the variance share humerus length could explain is at most (CV_h/CV_f)²: 0.02 for the lateral head and 0.07 for the long.
  - Detecting those correlations (α 0.05, power 0.8) needs about 360 and 107 arms.
  - So the spread in fascicle length between people is mostly not size.
- **Nelson 2016** said that Murray showed "a significant correlation between subject size and optimal fiber length". That holds only for brachioradialis and ECRL; Nelson's own subjects had no size measured.
- **Son, Ward and Lieber 2024** (`son2024`, full read of Methods, Results and Discussion): 34 formaldehyde-fixed legs (18 F, 16 M; 36–103 y, 70.0 ± 18.1; 169.1 ± 10.0 cm, 152–188; 78.5 ± 13.8 kg).
  - Every fibre was normalised to 2.7 µm by laser diffraction.
  - Muscle mass scaled with body mass^1.30 and PCSA with body mass^1.17.
  - Fibre length did not scale: exponent 0.13 (CI 0.04–0.21) against an isometric 0.33, mean r² 0.04 ± 0.05, no muscle significant.
  - Against femur length: exponent 0.23, r² 0.06 ± 0.06, none significant. Against tibia length: exponent 0.94 (CI 0.75–1.13), but no muscle significant. Against calcaneal length: none.
  - Fibre length differed between sexes in 13 of 28 muscles, by about 10 %; mass and PCSA by about 40 %.
  - A published correction exists (`son2024corr`, PMC12587041); its content could not be retrieved this round.
- **Ward 2009** (`ward2009`, full). This is the older half of Son's data set: 21 legs, 83 ± 9 y, 168.4 ± 9.3 cm, 82.7 ± 15.3 kg; femur 43.4 ± 2.7 cm and tibia 37.0 ± 2.2 cm measured. It states that small earlier samples preclude "understanding issues of scaling effects", and it does not test scaling itself.
- **Holzbaur 2007 volumes** (`holzbaur2007vol`, full; registry CSVs). These are 10 living adults, 1.58–1.88 m.
  - Radius length explained 48 % of the variance in muscle *(belly)* length on average.
  - Muscle volume followed total volume (85 %), and in the 5 men stature (r² 0.77).
  - Fibre length was not measured. Belly length follows the bones, but fibre length need not: Son found no fibre–bone relation **(judgement: what fills the belly as it lengthens is a longer aponeurosis and more pennate packing, not longer fibres)**.

### 2.2 Across studies

Across the triceps studies, size cannot be tested. Only two give a height: Ruggiero's single 104-year-old and Akima's 20-year-olds. Their fibre lengths differ by method and age far more than any size effect could explain. Murray's specimens span 1.52–1.93 m, yet his fascicle spread is 30 %.

### 2.3 What this means

Size is not a usable predictor of a single person's fibre length, in the leg (n = 34, direct test) or in the elbow muscles (n = 10, underpowered but consistent). Animals scale fibres with limb length across species (Alexander 1981, as quoted by Son), but within one species they do not. A person-specific fibre length needs imaging of that person (EFOV ultrasound or DTI), not a size formula **(judgement)**.

**Consequence for the model's scaling rule.** `book/src/arm/scaling.md` multiplies every optimal fibre length and tendon slack length by the stature ratio λ, "so that fibre and tendon keep their share of the path". Son's data argue against the fibre half of that rule. Scaling the fibres keeps the fibre's share of the path constant. Holding them fixed would make taller people's fibres work over a wider normalised range.

- For the atlas man, λ = 1, so nothing changes.
- For the Holzbaur subjects (λ 0.92–1.09, *computed here*), the difference is up to 9 % in normalised fibre length.

This is the owner's decision; it is not changed here.

## 3. Same-study ratios between heads, and the medial head they imply

### 3.1 The ratios

All values *computed here* from the printed values.

| Study (n) | medial / lateral | medial / long | lateral / long | medial / √(lateral·long) |
|---|---|---|---|---|
| Fridén 2001 (10) | 0.97 | 0.76 | 0.78 | 0.86 |
| Li & Tong 2016, healthy (5) | 0.80 | 0.96 | 1.20 | 0.87 |
| Ruggiero 2016 (1) | 0.68 | 0.62 | 0.90 | 0.65 |
| Akima, at rest, 90° (13–17) | — | 1.00 (0.95 at 60°, 1.00 at 120°) | — | — |
| Murray 2000 (8–9) | — | — | 0.73 | — |
| *not used:* Li & Tong, stroke (5) | 0.85 | 1.04 | 1.22 | — |
| *not used:* Langenderfer, as quoted (2) | 1.41 | 0.82 | 0.59 | — |
| *not used:* An 1981 (4), Amis 1979 (1), as quoted, not normalised | — | — | 0.82, 0.92 | — |

**Composites** (n-weighted geometric means; SD is between studies, unweighted, of ln ratio):

| Ratio | Composite | SD | Without Ruggiero |
|---|---|---|---|
| medial / lateral | 0.89 | 0.18 | 0.91 |
| medial / long | 0.89 | 0.23 | 0.90 |
| medial / geometric mean | 0.85 | 0.17 | — |

**Why ratios and not absolute values.** Within one study both heads share the donor, the fixation, the dissector and the method. A bias that scales all lengths of a study cancels:

- Fridén's lateral head is 66.5 mm against Murray's 93;
- Ruggiero's 104-year-old has short fibres throughout.

It cancels only if the heads were at similar sarcomere lengths, or were normalised. Ruggiero normalised each head. Fridén's normalisation is unknown. The in-vivo studies measure each head at its own operating length in one posture, so their ratios mix fibre length with where each head sits on its range **(judgement)**.

### 3.2 Applying them to the model's convention

The reference values are Murray's, renormalised to 2.7 µm: lateral 89.7 mm, long 122.5 mm, geometric mean 104.8 mm. Each range below is the composite ratio times exp(±SD).

| Route | Medial head *(derived)* | Range |
|---|---|---|
| via lateral | **80 mm** | 67–96 |
| via the geometric mean of lateral and long | **89 mm** | 75–105 |
| via long | 109 mm | 87–136 |

The three centres span 28 mm. The spread comes from Murray's lateral/long ratio, 0.73, which is the lowest of the five studies. That makes his long head long relative to his lateral. The geometric-mean route averages over the problem. The long-head route takes the whole of it, so it is given the least weight **(judgement)**.

### 3.3 Size normalisation of the ratio method

- To scale Murray's values to the model's subject by humerus length, multiply by 0.967: 80 → 77 mm and 89 → 86 mm *(computed here)*.
- Under Son's finding, no such scaling is warranted. Either way the effect is 3 %, a sixth of the between-study SD.
- The model's subject (1.72 m) lies inside Murray's 1.52–1.93 m range. No extrapolation is involved.

## 4. Direct medial-head measurements, searched again

### 4.1 New: Akima's resting fascicle lengths

- **Source.** The KAKENHI 17H02142 final report (Akima H, Nagoya University; dated 21 May 2021; in Japanese; read in full). Fig. 2 plots the fascicle lengths of the medial and long heads at rest and at 50 and 75 % MVC (maximal voluntary contraction), at 60°, 90° and 120° of elbow extension (180° = straight).
- **Subjects.** The report's methods: 17 young adults, 20.1 ± 1.5 y, 165.3 ± 9.9 cm, 58.4 ± 11.3 kg, sex split not given; panoramic B-mode, three fascicles per head per trial, three trials. The published paper (`akima2020`, J Electromyogr Kinesiol 54:102452) says 13 in its abstract; the paper itself was not read.
- **Resting medial head** (read from figure; the error bars of about ±0.3 cm are not stated as SD or SE):
  - 8.7 cm at 120° of flexion;
  - 8.2 cm at 90°;
  - 7.6 cm at 60°.
- **Long head at the same angles:** 8.7, 8.2 and 8.0 cm.
- **During contraction** the medial head did not shorten significantly. The long head did, at 60° and 90° of extension.

**What it shows.**

- In young adults at 90° the resting medial head is as long as the long head's sampled fascicles.
- It agrees with Li & Tong's 88 mm (also at 90°, but during maximal contraction).
- Two independent in-vivo studies thus put the medial head at 82–88 mm at 90°.

**From a resting length to an optimal length** (*derived*). This needs the sarcomere length at some angle. Murray assumed 2.1 µm, 0.75 of optimal, in the triceps at 10° of flexion. That assumption rests on the extended specimens' measurements. Carry the 82 mm at 90° back to 10° (1.396 rad) along a slope s, then divide by 0.75:

- with Akima's own passive slope, 11 mm over 60°, so s = 10.5 mm/rad: L_opt ≈ **90 mm**;
- with a rigid-tendon slope, s = 20 mm × cos 9° = 19.8 mm/rad: L_opt ≈ **73 mm**.

The truth lies between: the measured passive slope is half the muscle–tendon unit's because the aponeurosis and the slack take up part of the motion **(judgement)**.

**Limits.** These are mid-belly fascicles, the medial head's superficial distal region where it reaches the skin. Their sarcomere length is unknown. The figure was read by eye.

### 4.2 Other searches (failures to find)

**Searches run:**

1. English: medial head fascicle or fibre length, cadaver, ultrasound or DTI, with laser diffraction or sarcomere;
2. Chinese: 肱三头肌 内侧头 肌纤维长度 / 肌束长度;
3. Japanese: 上腕三頭筋 内側頭 筋束長 / 筋線維長;
4. Europe PMC full-text search for triceps "medial head" with fascicle or fibre length;
5. Langenderfer 2004's table under several phrasings.

**Results:**

- No sarcomere-normalised medial-head value beyond Ruggiero's was found.
- No DTI value was found.
- No Chinese or Japanese cadaver value was found.
- Fridén 2001's full text was not obtainable: closed, not open access, and the Lieber lab site did not answer.
- `lim2001` (long head only: 108 mm superficial, 82 mm deep; abstract) is a lead that shows a head's deep fibres can be about a quarter (24 %) shorter than its superficial ones *(computed here)*. Regional differences of that size are why "the medial head's fibre length" is itself a simplification **(judgement)**.

## 5. Composite and recommendation

| Evidence | Medial head (mm, model convention) | Weight |
|---|---|---|
| Ratio via lateral (3 studies) | 80 (67–96) | high: the lateral head is the medial head's neighbour in structure |
| Ratio via the geometric mean | 89 (75–105) | high |
| Ratio via long | 109 (87–136) | low: inherits Murray's low lateral/long |
| In vivo at rest, 90°, back-calculated (Akima) | 73–90 | moderate: one assumption about sarcomere length near extension |
| Direct, Fridén (absolute) | 64.5 | low as an absolute: the same study's lateral head is 26 % below Murray's *(computed here)* |
| Direct, Ruggiero (absolute) | 32 | very low: one donor of 104 y |
| Operating-range floor (R14a 2.4) | ≥ 45 (0.5–1.6 of L_opt); ≥ 83 if held within 0.7–1.3 | bound only |

**Best-informed value: 85 mm (range 70–100 mm), *derived*,** for the main body of the medial head at 2.7 µm, for any adult. There is no size term.

- 85 mm uses 60 % of its length over the 51 mm muscle–tendon change of 0–145° (R14a 2.4) *(computed here)*.
- R14a's distal deep layer stays at about 50 mm.
- At fixed volume, PCSA changes by 114/85 = 1.34 from the current value, and by 75/85 = 0.88 from R14a's proposal *(computed here)*.

**How this differs from R14a's 75 mm.** R14a scaled all four ratios to Murray's lateral head at "96 mm at 2.7 µm". That figure is the renormalisation done the wrong way: 93 × 2.8/2.7 = 96.4 instead of 93 × 2.7/2.8 = 89.7. R14a's own method on the right base gives 61–87 mm *(computed here)*. This round adds the geometric-mean route and the in-vivo route, which pull the centre up. The ranges overlap, and neither value is a measurement.

**What would replace this derivation:**

1. Langenderfer 2004's table (three heads, two donors, sarcomere lengths);
2. Fridén 2001's full text;
3. a sarcomere-normalised dissection of the medial head by region. None exists; Son 2024's protocol applied to the arm would do it.

## 6. Proposed CSV rows

Proposed file `reference/measurements/k_multi_triceps_r14a2.csv`, in R10a's long format. Not written.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
triceps medial head resting fascicle length at 90 deg flexion,living,82,mm,3,"error bar, type not stated",17,"17 young adults (report methods; paper abstract says 13), 20.1 +/- 1.5 y, 165.3 +/- 9.9 cm, 58.4 +/- 11.3 kg; EFOV B-mode; at rest; elbow 90 deg extension (180 = straight)","KAKENHI 17H02142 final report Fig. 2",read from figure,120 deg flexion 87; 60 deg flexion 76 mm; long head 87/82/80 at the same angles; not normalised,akima2020
triceps medial head fascicle length at 75 % MVC 90 deg,living,76,mm,3,"error bar, type not stated",17,as above,"KAKENHI 17H02142 Fig. 2",read from figure,not significantly shorter than rest at any angle; long head 72 mm,akima2020
triceps lateral head distal fascicle length non-paretic arm (passive),living,62,mm,,derived from printed difference,11,"11 chronic stroke (53.7 +/- 13.3 y); EFOV 45 mm probe; 25/55/80 deg flexion mean","Results",full,computed here from 0.98 cm = 15.9 %; distal half of the lateral head only,nelson2018
triceps long head fibre length,cadaveric,108,mm,,none,12,12 fresh-frozen limbs; dissection,Abstract,abstract,superficial surface 108; deep surface 82 mm; normalisation not stated,lim2001
fibre length vs body mass scaling exponent (28 leg muscles),cadaveric,0.13,1,0.04 to 0.21,95% CI,34,"34 formaldehyde-fixed legs (18 F, 16 M; 36-103 y; 152-188 cm; 58-105 kg); laser diffraction; normalised to 2.7 um","Results, Fig. 6",full,mean r2 0.04 +/- 0.05; no muscle significant; isometric would be 0.33,son2024
fibre length vs femur length scaling exponent (13 thigh muscles),cadaveric,0.23,1,0.01 to 0.44,95% CI,21-23 per muscle,as above,"Results, Fig. 7",full,mean r2 0.06 +/- 0.06; none significant; tibia 0.94 (0.75-1.13) none significant,son2024
humerus length CV across Murray specimens (computed),cadaveric,4.4,%,,CV,10,10 unembalmed arms,Table 1,full,computed here; lateral fascicle CV 30 %; long 17 %; r2 ceiling 0.02 and 0.07 under isometric scaling,murray2000
triceps medial/lateral fibre length ratio (composite),composite,0.89,1,0.18,SD of ln between studies,3 studies,"friden2001deltoid (10), li2016tong (5), ruggiero2016 (1); n-weighted geometric mean",this report 3.1,derived,without ruggiero 0.91,friden2001deltoid; li2016tong; ruggiero2016
triceps medial/long fibre length ratio (composite),composite,0.89,1,0.23,SD of ln between studies,4 studies,as above plus akima2020 (rest; 90 deg),this report 3.1,derived,without ruggiero 0.90,friden2001deltoid; li2016tong; ruggiero2016; akima2020
triceps medial head optimal fibre length (derived),composite,85,mm,70 to 100,range,,"ratio routes on murray2000 renormalised to 2.7 um (80; 89; 109) and in-vivo back-calculation (73-90); not a measurement",this report 5,derived,replaces r14a composite 75 mm; no body-size term,murray2000; friden2001deltoid; li2016tong; ruggiero2016; akima2020
```

### Proposed subject records (for `reference/measurements/subjects/`)

```toml
[akima2020]
source = "akima2020"
tables = ["k_multi_triceps_r14a2"]
provenance = "primary"
read = "KAKENHI final report full (figure read by eye); paper abstract"
n_subjects = "17 (report methods) or 13 (paper abstract)"
subject_type = ["living"]
age_y = { mean = 20.1, sd = 1.5 }
height_m = { mean = 1.653, sd = 0.099 }
body_mass_kg = { mean = 58.4, sd = 11.3 }
sex = "men and women; split not given in the parts read"
method_class = ["in vivo imaging"]
method_detail = "EFOV B-mode ultrasound, long and medial heads, rest and 50/75 % MVC at 60/90/120 deg extension (180 = straight)"
basis = "KAKENHI 17H02142 final report (2021-05-21) sections 3-4, Fig. 2; Europe PMC abstract PMID 32738563"

[son2024]
source = "son2024"
tables = ["k_multi_triceps_r14a2"]
provenance = "primary"
read = "full (Methods, Results, Discussion; PMC11698033)"
n_specimens = 34
subject_type = ["cadaveric formaldehyde-fixed"]
sex = { female = 18, male = 16, unit = "legs" }
age_y = { mean = 70.0, sd = 18.1, min = 36, max = 103 }
height_m = { mean = 1.691, sd = 0.100, min = 1.52, max = 1.88 }
body_mass_kg = { mean = 78.5, sd = 13.8, min = 58, max = 105 }
method_class = ["cadaver dissection measurement"]
method_detail = "28 muscles, 3 regions each; laser diffraction; Lf normalised to 2.7 um; allometric RMA regressions on body mass, femur, tibia and calcaneus length"
basis = "Materials and Methods; Results; Figs 6-8"
```

## 7. Book, labs and Lean

### Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| "Size does not set fibre length" (an aside in `arm/scaling.md`) | Within a species, fibre length does not follow body or bone size. Mass and PCSA do. A variable with 4 % spread cannot explain one with 30 %. | `arm/scaling.md` (λ, μ, r²); `muscle/anatomy.md` (F0 = σV/l0) |
| "Borrowing a number through a ratio" (extends R14a's "Estimating a number nobody measured well") | Same-study ratios cancel method bias. The reference you multiply by carries its own bias (Murray's lateral/long). Ranges come from the spread between studies, not within them. | R14a's proposed section; the data-appendix conventions |

### Proposed labs

| Lab | What the reader does | What it shows | Compute (WASM) |
|---|---|---|---|
| Ratio routes | Picks which studies to include, which reference head (lateral, long, geometric mean), and whether to scale by humerus length | The three routes and how far each moves; humerus scaling moves the answer by 3 % | a few dozen numbers; instantaneous |
| Can you see size in ten arms? | Draws 10 "specimens" with humerus CV 4.4 % and fibre CV 30 %, fibre ∝ humerus plus noise, and computes r and p; repeats | How rarely a real proportional effect is detected at n = 10, and how wide r is | 10–1,000 random draws; instantaneous |

### Proposed Lean statements

What can honestly be proved:

1. **Variance ceiling.** If ln L_f = ln H + ε with ε independent of H, then the coefficient of determination of ln L_f on ln H is Var(ln H)/(Var(ln H) + Var ε) ≤ Var(ln H)/Var(ln L_f). An algebraic identity on variances.
2. **Ratio invariance.** If every length in a study is multiplied by the same factor k > 0, every same-study ratio is unchanged. Trivial, but it is the whole justification of section 3.
3. **Renormalisation direction.** L_opt(s₂) = L_opt(s₁) · s₂/s₁ for optimal sarcomere lengths s₁ and s₂, so a smaller convention gives a shorter optimal length. This is the slip in R14a.

What must be tested instead:

- that the curl with 85 mm (and 70 and 100 mm) meets R14a's pass mark;
- that the scaled model's strength comparison (`arm/scaling.md`) changes as expected if fibre lengths are not scaled with stature.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Langenderfer J et al. (2004). Clin Biomech 19(7):664–670 | 10.1016/j.clinbiomech.2004.04.009 | Three triceps heads with laser-diffraction sarcomere lengths in two donors: a fourth set of same-study ratios, and whether 14.5 cm is a fibre length | library or interlibrary loan; R.E. Hughes, Univ. Michigan |
| Fridén J, Lieber RL (2001). J Hand Surg Am 26(1):147–155 | 10.1053/jhsu.2001.20161 | Whether the 64.5/66.5/85.3 mm are normalised; sarcomere lengths; SD or SEM; donor sex, age and size | library; R.L. Lieber (Shirley Ryan AbilityLab) |
| Akima H et al. (2020). J Electromyogr Kinesiol 54:102452 | 10.1016/j.jelekin.2020.102452 | Printed medial and long head fascicle lengths (not read by eye), n, sex, SD or SE, the sampled region | library; H. Akima (Nagoya University) |
| Son J, Ward SR, Lieber RL (2025). Correction to Son 2024. J Exp Biol 228:jeb251322 | 10.1242/jeb.251322; PMC12587041 | What was corrected (the page did not load past a browser check) | open; the owner can open it in a browser |
| Son 2024 supplementary Table S1 and per-specimen data | 10.1242/jeb.246567 (supplement jexbio-227-246567-s1.pdf) | Per-specimen fibre lengths with height and bone lengths, to refit with height | open supplement; per-specimen data from the authors |
| Lim AY et al. (2001). Plast Reconstr Surg 107(6):1746–1752 | 10.1097/00006534-200106000-00016 | Long head superficial and deep fibre lengths, normalisation, donors | library |
| Murray WM per-specimen fascicle lengths (data request) | `murray2000` | Per-specimen lateral and long head lengths beside Table 1's bone lengths, so the within-study test can be redone for the triceps | W.M. Murray (Northwestern / Shirley Ryan AbilityLab) |

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `son2024` (new) | Son J, Ward SR, Lieber RL (2024). Scaling relationships between human leg muscle architectural properties and body size. Journal of Experimental Biology 227(6):jeb246567 | 10.1242/jeb.246567; PMC11698033 | open access via PMC; the licence line was not read | full (Methods, Results, Discussion; figures' legends) |
| `son2024corr` (new) | Son J, Ward SR, Lieber RL (2025). Correction: Scaling relationships between human leg muscle architectural properties and body size. Journal of Experimental Biology 228:jeb251322 | 10.1242/jeb.251322; PMC12587041 | not read | not read (blocked) |
| `akima2021kaken` (new) | Akima H (2021). ヒト骨格筋の深層筋と表層筋における機能的役割の解明 (Evaluation of function of deep and superficial muscles in humans). KAKENHI 17H02142 final research report, Nagoya University | https://kaken.nii.ac.jp/file/KAKENHI-PROJECT-17H02142/17H02142seika.pdf | public report; no licence stated | full (Japanese; Fig. 2 read by eye) |
| `akima2020` (R13a) | Akima H, Maeda H, Koike T, Ishida K, Ando R (2020). Comparison of fascicle behaviors between superficial and deeper muscles of triceps brachii during isometric contractions. J Electromyogr Kinesiol 54:102452 | 10.1016/j.jelekin.2020.102452 | publisher | abstract |
| `akima2021emg` (new; lead) | Akima H, Maeda H, Koike T, Ishida K (2021). Effect of elbow joint angles on electromyographic activity versus force relationships of synergistic muscles of the triceps brachii. PLoS ONE 16(6):e0252644 | 10.1371/journal.pone.0252644; PMC8174684 | CC BY | abstract (7 M, 10 F; no fascicle lengths) |
| `nelson2018` (new) | Nelson CM, Murray WM, Dewald JPA (2018). Motor impairment-related alterations in biceps and triceps brachii fascicle lengths in chronic hemiparetic stroke. Neurorehabil Neural Repair 32(9):799–809 | 10.1177/1545968318792618; PMC6296776 | author manuscript (PMC) | full (Methods, Results, Table 1) |
| `lim2001` (new) | Lim AY, Pereira BP, Kumar VP (2001). The long head of the triceps brachii as a free functioning muscle transfer. Plastic and Reconstructive Surgery 107(6):1746–1752 | 10.1097/00006534-200106000-00016 | publisher | abstract |
| `nelson2016` | registry | registry | registry | full (Methods, Results, Discussion; via NCBI E-utilities) |
| `murray2000` | registry | registry | registry | full (Methods, Results, Discussion re-read this round) |
| `ward2009` | registry | registry | registry | full (Methods; no scaling test) |
| `holzbaur2007vol`, `holzbaur2005`, `ruggiero2016`, `murray2002` | registry | registry | registry | as in registry (CSVs) |
| `friden2001deltoid`, `langenderfer2004` | registry | registry | registry | abstract; values as quoted (Langenderfer) |
| `li2016tong`, `chianca2023` | as proposed in R14a | R14a | CC BY | as in R14a |
| `amis1979`, `an1981` | registry | registry | registry | values as quoted by `murray2000` |
