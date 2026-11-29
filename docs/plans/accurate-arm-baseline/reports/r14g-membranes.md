# R14g: the membranes of the arm as mechanical sheets

Research round R14, topic g. Written on 2026-11-17 by one delegated research task (base commit `5f0b1479`). The topic covers these sheets:

- the brachial and antebrachial deep fascia;
- the medial and lateral intermuscular septa;
- the bicipital aponeurosis (lacertus fibrosus);
- the aponeuroses of biceps, brachialis and triceps;
- the forearm interosseous membrane (IOM).

For each sheet it collects geometry, fibre directions, stiffness, failure, prestrain, viscoelasticity, how the sheet is joined to its neighbours and the force it carries. It then recommends a material law and parameters for the planned membrane element, with validation tests.

Nothing was built. No code, book, plan, issue, ledger, specification or registry file was changed. No cargo was run. Arithmetic marked "computed here" was done in a few lines of Python in the session's scratch directory.

**What this report does not repeat.** R10a (`r10a-connective-tissue.md`) inventoried these tissues and holds most of the anatomy. R12b (`r12b-membranes-tendons-contact.md`) chose the element: a triangle membrane with a light hinge bending term. R13c (`r13c-tissue-interfaces.md`) and P10 (`p10-shared-interfaces.md`) cover how sheets are joined to and slide on muscle. Their numbers are cited by section, not re-entered. What this report adds:

- three sources read in full: `szotek2024`, the largest human fascia tensile series (36 men, 504 strips); `bonaldi2024rev`, a review of human fascia lata mechanics; and `dones2015`, the only measured length of the lateral septum;
- two leads on the lacertus's layers and fibre groups (`eames2007`, and `stecco2007ins`, which is already registered);
- five derivations (section 2):
  - the IOM's whole-band effective modulus, which explains the 70-fold spread between published finite-element models;
  - the fascia's membrane stiffness per width from two independent series;
  - an upper bound on the lacertus's share of biceps force;
  - a fascia prestrain from Laplace's law and compartment pressure;
  - bending-stiffness bounds for the hinge term;
- a parameter table per sheet for one membrane law (section 3);
- the tests that would validate it (section 4).

**Labels.** As in R10a:

| Label | Meaning |
|---|---|
| `full` | the methods and the parts the numbers come from were read |
| `abstract` | only the abstract was read; its numbers are leads, not model inputs |
| `record` | only a bibliographic record or search summary was seen; nothing is taken from it except that the work exists |
| "as quoted" | a number read in one paper and attributed by it to another |
| "computed here" | this round's arithmetic |
| "derived" | a value no source gives, built from measured values and stated assumptions; it can be replaced by a measurement |
| **(judgement)** | a reading of the evidence that no single source states |

Existing registry ids are in `code font`. New sources carry a proposed id and are listed in the Sources table.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §2.2, bonaldi2023 E·t upper end | 131 N/mm | 130 N/mm (130.5; rounding) | `tools/research/r14/r14g_arithmetic.py` |

## Summary

1. **No tensile test of any arm membrane except the IOM has been published in a form we can read.**
   - The bicipital aponeurosis's only test (`ocran2025`, 8 donors, biaxial) has its moduli in a closed full text.
   - The brachial and antebrachial fascia and the septa have no mechanical test at all (searched again this round; none found).
   - Every fascia and aponeurosis constant below is therefore an analogue: human fascia lata, human calf aponeurosis, or porcine triceps aponeurosis. The IOM is the exception, with human bone–ligament–bone tests.
2. **Fascia lata now has a larger human sample.** `szotek2024` (full): 36 men aged 18–69, fresh and unfrozen, 504 strips.
   - Linear modulus 63–83 MPa along the collagen bundles and 8–20 MPa across them.
   - Strength 6–11 MPa along and 2–5 MPa across.
   - Thickness 0.58 ± 0.13 mm.
   - Together with `bonaldi2023` (102 MPa mean of 4 donors) and `otsuka2018` (72–276 MPa, abstract), the best-informed composite along the fibres is **about 80 MPa (range 56–192)**, and **about 8 MPa across** (range 3–42) **(judgement)**.
   - As a sheet 0.6–0.8 mm thick that is 48–64 N/mm along and 5–6 N/mm across (computed here). That is within R10a's 40–150 N/mm, at its lower end.
3. **The IOM's two kinds of modulus differ by a factor of about 45, and this explains the published models' 70-fold spread** (computed here).
   - Fibre bundles cut from the central band give 515–608 MPa (`stabile2004`, `pfaeffle1996`, abstracts).
   - The whole band tested between its bones gives 43.5 N/mm over 136 mm² (`carrillo2020`, full). Over its fibre length of about 42 mm that is an effective modulus of 13.4 MPa, and a secant modulus at failure of 31 MPa.
   - The finite-element models used 13.4 MPa (`liang2025`) and 950 MPa (`shang2026`). Each copied one of the two measurements, and they measure different things.
   - A membrane IOM should be calibrated to the whole-band stiffness, because that test includes the attachments the model has.
4. **The lacertus is a two-group fabric, not a strap.**
   - It has a main group of fibres running distally and medially and a second group running longitudinally (`stecco2007ins`, abstract).
   - It has three layers that encircle the ulnar flexors (`eames2007`, abstract, 17 elbows).
   - Its share of biceps force has never been measured. An upper bound, derived as two parallel springs from the same junction with no slack, is **1.5–20 %**, with 5 % at central values. A compliant forearm fascia in series lowers it.
   - Its failure load is probably 20–180 N (derived from fascia strength). That agrees in order with the 92 N it adds to a biceps repair (`landa2009`).
5. **Prestrain: not measured in any arm membrane.**
   - Derived from Laplace's law, T = p·r (the hoop tension in a sleeve equals pressure times radius): a resting compartment pressure of 10–13 mmHg (`tharakan2016`, children, abstract) in a 40 mm sleeve needs a hoop tension of 0.05–0.07 N/mm. That is a hoop stress of about 0.1 MPa and a strain of 0.1–1.2 %, depending on whether the fibres run round the arm or along it.
   - Stecco's resting-tension hypothesis (`stecco2007ins`) has no number behind it.
6. **Viscoelasticity: measured only in slow tests.** Viscoelasticity means that stress depends on the rate and history of stretching, not only on the stretch.
   - Fascia relaxes to 55–57 % of its peak stress at 60 s and 42–44 % at 300 s, with Prony terms of 5–10 s and 58–200 s (`bonaldi2023`). A Prony series is a sum of decaying exponentials, each with its own time constant.
   - The review `bonaldi2024rev` finds about 60 % relaxation in all fascia lata studies.
   - Aponeurosis: Prony 0.42, 0.13 and 0.10 at 0.55, 8.9 and 100 s (`grega2020`, porcine).
   - These matter for a curl held for seconds. They do not matter in the 5–30 Hz band of R13b.
7. **Recommended law (section 3): one law for every sheet, with sheet-specific parameters.**
   - Plane-stress incompressible membrane, λ₃ = 1/(λ₁λ₂). The sheet thins as it stretches so that its volume is kept.
   - A soft neo-Hookean matrix.
   - One or two tension-only fibre families. Each has an exponential toe joined smoothly to a linear region at λ*. The toe is the soft start of the stress–strain curve while the wavy collagen straightens.
   - An optional coupling term between the families (needed for the sheep biaxial data, `aparicigil2025`).
   - A two-term Prony series on the fibre stress, off by default.
   - A hinge bending term bounded by the matrix and fibre moduli.
   - It is the capsule's Weiss–Maker fabric (`ligament-spec.toml`) written for a membrane. The parameters are in table 3.2.
8. **Validation (section 4):**
   - nine analytic or single-sheet tests, run first: uniaxial, biaxial, wrinkling and Laplace;
   - five against human measurements:
     - the IOM whole-band test (`carrillo2020`) and hand-load transfer (`pfaeffle2005`);
     - the lacertus lever arms (`snoeck2021`, `miller2025`);
     - compartment pressure–volume (`drees2025`);
     - P10's sleeve.

   Where a test is also used to calibrate a parameter, the report says so. A calibrated test is not a validation.

## 0. Starting point

- **Element (R12b sections 1.3–1.8):** constant-strain membrane triangles of about 4 mm, with a hinge bending term for regularisation, on their own surface meshes. They are joined to the lattice bodies by ties (bonded) or by P10's interface laws (sliding).
- **Fabric law in the code:** the capsule is a tension-only two-family Weiss–Maker fabric on a soft matrix (C₁ 0.01 MPa, bulk 100 C₁), built as bricks (`models/arm/ligament-spec.toml`, `[capsule.fabric]`).
- **Interfaces:** R13c section 7 and P10. P10's sleeve-and-core prototype passed Laplace's law within 1.4 %.
- **Open register finding (R10a section 2):** `tissue-spec.toml` uses 50 kPa as the shear modulus of aponeurosis and fascia. The measured matrix values are 0.21–1.36 MPa (`bonaldi2023`) and 0.185 MPa (`grega2020`). This report gives the value to use instead (table 3.2). It does not change the spec.

## 1. The sheets

Each subsection gives only what is new or newly put together. "R10a §n" points to data already recorded.

### 1.1 Brachial and antebrachial deep fascia

**Geometry and thickness map.**

| Site | Thickness (mm) | Method, subjects | Source |
|---|---|---|---|
| Arm, anterior (two levels) | 0.60, 0.61 | ultrasound, 25 adults, both arms | `pirri2021` (R10a §2) |
| Arm, posterior | 0.80, 0.81 (p < 0.0001 against anterior) | as above | `pirri2021` |
| Forearm, four sites | 0.70–0.72 | as above | `pirri2021` |
| Arm and forearm, healthy women about 57 y | 0.65–0.81 | ultrasound | `pirri2024` (probably not independent of `pirri2021`) |
| Histology, limb fascia | about 1 mm in 2–3 layers | 72 specimens | `stecco2008hist` (abstract) |
| Fascia lata, for comparison | 0.58 ± 0.13 | micrometer, fresh, 36 men 18–69 y | `szotek2024` (full) |

- **Thickness map for the model (judgement):** anterior arm 0.60 mm, posterior arm 0.80 mm, forearm 0.71 mm. Interpolate linearly across the medial and lateral borders, where the septa join. No measurement of the medial or lateral arm, of the elbow region or of the distal forearm was found.
- **Extent and fixed lines:** R10a §2. It is bonded at the epicondyles, the olecranon, the subcutaneous border of the ulna and both styloids, continuous with the septa, and receives the expansions.

**Layers and fibre directions.**

- Human limb fascia has 2–3 sublayers of parallel collagen bundles. The direction changes from layer to layer, with loose tissue between them (`stecco2008hist`, abstract; `szotek2024`, full: "three main collagenous layers" in most fascia lata specimens, the bundles parallel within a layer and at an angle between adjacent layers).
- Fascia lata's two layers lie at 60–86° to each other, and one is always stiffer (`bonaldi2023`).
- No measurement of the bundle directions in the brachial or antebrachial fascia relative to the limb axis was found.
- **For the model (judgement):** two families at ±37° to the limb's long axis, half the 74° mean angle between layers. The stiffer family is the one nearer the long axis. The owner should treat the directions as constructed. A hoop-and-longitudinal pair is the alternative, and the prestrain derivation in section 2.4 shows how much the choice matters.

**Tensile stiffness (analogue, human fascia lata).**

| Quantity | Value | Subjects, method | Source |
|---|---|---|---|
| Linear modulus along the bundles | 63–83 MPa (group means by age) | 36 men 18–69 y in three age groups, fresh within 24 h, not frozen; 5 × 50 mm strips, 15 mm gauge, 3 preconditioning cycles to 10 %, 5 mm/min | `szotek2024` (full) |
| Linear modulus across | 8–20 MPa | as above | `szotek2024` |
| Stiffness of a 5 mm strip along; across | 9–12 N/mm; 1–2.5 N/mm | as above | `szotek2024` |
| Linear modulus, stiffer layer along; across | 102.2 MPa (55.7–191.9); 4.5–12.5 MPa | 4 fresh-frozen donors 54–89 y | `bonaldi2023` (R10a §2) |
| Longitudinal by thigh site; transverse | 71.6–275.9 MPa; 3.2–41.9 MPa | 12 cadavers 75–92 y | `otsuka2018` (abstract) |
| Range over every human fascia lata study reviewed | 1–500 MPa, one study about 1,500 MPa | review of uniaxial tests; the spread is put down to harvesting, storage, preconditioning and strain rate | `bonaldi2024rev` (full) |
| Coupling between directions | along/across ratio 6.1 uniaxial, 3.2 planar, 2.1 equibiaxial | sheep, 7 | `aparicigil2025` (R10a §2) |

- **Age:** in `szotek2024` every longitudinal parameter was lowest in the youngest group (under 21). In the under-20s the transverse–longitudinal difference was about 68 %; in the older groups the longitudinal modulus was more than eight times the transverse.
- **Sex:** women had more transverse fibres and more transverse stiffness at the medial thigh (`otsuka2018`, abstract). `szotek2024` tested men only.
- **Composite (judgement).** Along the fibres, 80 MPa. This weights `szotek2024`'s 36 fresh men and `bonaldi2023`'s 4 donors, and leaves out `otsuka2018`'s abstract-only elderly values from the centre while keeping them in the range. Across, 8 MPa. Range: 56–192 along, 3–42 across.
- **Strain rate.** `bonaldi2024rev` notes that a fourfold higher strain rate gave higher moduli between studies, and that 2 %/s minimised viscous effects (as quoted from Smeets et al. 2017). `szotek2024`'s 5 mm/min on 15 mm is about 0.56 %/s (computed here); `bonaldi2023` used 0.5 %/s. The two are comparable.

**Failure.**

| Quantity | Value | Source |
|---|---|---|
| Strength along; across | 6–11 MPa; 2–5 MPa (means by age group) | `szotek2024` |
| Strength, all directions | 0.5–12 MPa | `bonaldi2023` |
| Strain at break | 16.4 % (8.4–23.2) | `bonaldi2023` |
| Typical strength across the human literature | 4–11 MPa; outliers 26–97 MPa | `bonaldi2024rev` |
| Failure force of a 5 mm strip along; across | 19–23 N; 4.5–10 N | `szotek2024` |

**Viscoelasticity.**
- Two-term Prony fits per curve: τ₁ 5.4–10.0 s with γ₁ 0.24–0.43; τ₂ 58–200 s (one fit 616 s) with γ₂ 0.15–0.46. Direction made no significant difference (`bonaldi2023`).
- Across the reviewed studies, about 60 % stress relaxation over 100–300 s, independent of direction (`bonaldi2024rev`).
- Crural fascia: 40 % in 120 s (`stecco2014`, abstract).

**Prestrain.** None measured. See section 2.4.

**Attachment and sliding.** R13c §7 and P10. Muscles slide on the fascia's deep face, except where proximal forearm muscles arise from it (bonded). Fat slides on its outer face with sparse ties.

**Force through it.** Indirect only (R10a §2): `debruin2011`, `kreulen2003` and `gedailovich2023`.

### 1.2 Intermuscular septa of the arm

**Lateral septum.**
- **Length:** 14.5 cm (95 % CI 13.8–15.1) from brachioradialis to the middle deltoid in 17 of 19 limbs, and 10.7 cm (4.7–16.7) to the triceps in the other two (`dones2015`, full; 10 formalin-preserved middle-aged Filipino cadavers, 8 M and 2 F, 19 limbs; calliper, three trials).
- **Fibres:** linearly oriented relative to the lateral epicondyle in 68 of 72 histological images. The septum is dense on its distal side (16 of 18) and loose on its medial side (12 of 16) (`dones2015`; graded on a two-level rubric by two investigators, so qualitative).
- **Thickness:** 1.0 mm (`tubbs2009`, abstract; R10a §3).
- **Course and attachments:** R10a §3 (`wegiel2023`).

**Medial septum.** From the coracobrachialis insertion to the medial epicondyle. The medial head of triceps arises from its whole length (`ferremartinez2023`, R10a §3). No thickness, width or mechanics was found in this round's search. The arcade of Struthers sits on it 4.8 ± 1.3 cm above the epicondyle (`patra2026`, R10a).

**Width (bone to fascia) of either septum: not measured anywhere found.**
- **Derived route:** measure, at each level, the distance from the supracondylar ridge of the atlas humerus to the deep-fascia surface at the boundary between flexor and extensor bodies. Check it against MULTIS MRI sections (`schimmoeller2020`) at matched levels.
- This is the septum's "height" in the model. Expect roughly 5–25 mm, largest at mid-arm where the bellies are thickest **(judgement; to be measured)**.

**Material.** None measured. Use the fascia constants with the stiffer family running proximodistally, per `dones2015`'s linear fibres. R10a stage 1 (a rigid sheet carried by the humerus) remains the first step; the membrane law is the second.

**Force.** It carries the origin shear of brachialis, triceps, brachioradialis and ECRL. No measurement exists.

### 1.3 Bicipital aponeurosis (lacertus fibrosus)

New since R10a §4.1:

- **Fibre groups.** A main group runs downward and medially, and a second group runs longitudinally (`stecco2007ins`, abstract, 30 limbs).
- **Layers.** Three layers that completely encircle the ulnar forearm flexors; "may be important in stabilizing the tendons distally" (`eames2007`, abstract, 17 elbows by loupe dissection). One case report describes two layers (search summary only, not used).
- **Size.** Mean height 4.7 cm and base 1.9 cm (`stecco2009myo`, record via search summary; a lead). That agrees with `caetano2018`'s 4.5–6.2 cm length and `joshi2014`'s 15.7–17.6 mm width at its start.
- **Direction at its origin.** 21.2–21.8° to the tendon (`joshi2014`, R10a).

**For the model (judgement).**
- Family 1 runs from the junction of the short head distally and medially, fanning into the forearm fascia over pronator teres and FCR. Its direction at the origin is 21° to the tendon.
- Family 2 runs along the tendon, a fifth of the fibre content until measured.
- Thickness 0.85 ± 0.28 mm (`blasi2019`, abstract).

**Stiffness.** Not readable (`ocran2025` closed). The analogues are in table 3.2.

**Failure.** Not measured. Derived (section 2.3): 20–180 N.

**Force share.** Not measured. Derived upper bound (section 2.3): 1.5–20 %.

**Effect on leverage.** `snoeck2021` (full) and `miller2025` (abstract), R10a §4.1.

**Prestrain.** Not measured. `snoeck2021`'s 40 N biceps load already changed both lever arms when the lacertus was cut. So the sheet is taut at a low biceps force in the specimens' positions: little or no slack **(judgement)**.

### 1.4 Aponeuroses of biceps, brachialis and triceps

| Sheet | Geometry | Source |
|---|---|---|
| Biceps internal (distal) aponeurosis | 39.6 ± 10.0 mm wide, 0.75 ± 0.24 mm thick by dissection, 50 elbows; spans the distal third of the belly; fascicles insert at 12–21° | `blasi2019` (abstract); `pappas2002` (registry) |
| Biceps internal tendon | 63.8 ± 11.6 mm long, 12.0 ± 4.2 mm wide | `walton2015` (R10b) |
| Triceps superficial aponeurosis | reaches 15.25 ± 1.4 cm above the olecranon; tendon 25.9–39.3 mm wide at 0–6 cm; lateral expansion 25.4 × 79.6 mm | `barco2017` (R10a §4.2) |
| Triceps superficial aponeurosis, thickness | 0.9 ± 0.2 mm; intramuscular tendon 2.2 ± 0.4 mm (micro-CT, 6 elbows) | `yamamoto2025` (abstract) |
| Brachialis aponeurosis | **no measurement found** | — |

- **Fibres.** Collagen runs along the line of pull (proximodistal). An aponeurosis is 100–500 times stiffer along than across in uniaxial tests (`shan2019`) and about 10 times in equibiaxial tests (`grega2020`).
- **Transverse strain.** In vivo the transverse strain is several times the longitudinal: 8.5–13.9 % against 1.6 % (`hulm2024`, as quoted from Raiteri); about 4 times in the turkey (`azizi2009biax`). R10a §4.4.
- **Attachment.** Internal aponeuroses carry muscle fibres on one or both faces, so both faces are bonded to the lattice. Superficial aponeuroses carry fibres on their deep face and slide under the fascia on their outer face.

### 1.5 Interosseous membrane

What exists is in `reference/joints/ligaments.csv` and `k_multi_interosseous_membrane_r10a.csv` (R10a §5): band attachments, widths, angles, thickness, whole-band stiffness and failure, tissue moduli, load transfer and strain with rotation. New here:

- **Thickness of the membranous part between the bands.** Not measured. The central band is "about 2 times the thickness of adjacent membrane" (`hotchkiss1989`, abstract). So the membranous part is about 1.7 mm (derived from `carrillo2020`'s 3.4–3.5 mm).
- **Leads:**
  - an ultrasound study of thickness and elasticity in 41 healthy adults, mean 28.1 y, 46 % men (`lecardonnel2022`, record; results not seen);
  - a comparison of the proximal, central and distal bands, in which the central band had the highest strength, ultimate load and modulus and the lowest ultimate strain (J Hand Surg Eur 2020, DOI 10.1177/1753193420939497, record; authors not retrieved).
- **Viscoelasticity:** none measured (searched; none found).
- **Effective modulus:** section 2.1.

## 2. Derivations (computed here)

### 2.1 The IOM's effective modulus, and why the models disagree

- **Whole central band** (`carrillo2020`, full; 5 fresh-frozen forearms, 3 M and 2 F, 50–76 y; bone–ligament–bone in bone cups):
  - stiffness k = 43.5 N/mm;
  - cross-section A = 136.2 mm²;
  - fibre length L ≈ 42 mm, from `jang2021`'s margins of 41.7–45.0 mm.
- E_eff = kL/A = 43.5 × 42 / 136.2 = **13.4 MPa**.
- Secant at failure: (187.9 N / 136.2 mm²) / 0.044 = **31 MPa**.
- Fibre-bundle tests: 608 ± 160 MPa (`pfaeffle1996`, 18 forearms 45–70 y, abstract) and 515 ± 277 MPa (`stabile2004`, 20 specimens, abstract).
- `liang2025`'s model used 13.4 MPa, the whole-band number to three figures. `shang2026`'s used 950 MPa, of the order of the fibre-bundle numbers.
- **Reading (judgement).** The 45-fold difference is between a structure and a tissue. In the whole band, three things lower the effective modulus:
  - fibres are recruited one after another;
  - the attachments are compliant;
  - the cross-section includes loose tissue that carries little load.
- A membrane IOM built with tissue moduli on the measured thickness would be about 45 times too stiff as a structure. Its fibre modulus should be calibrated so that the modelled band, attached to the model's bones, reproduces 43.5 N/mm. The tissue value is the upper bound to report.
- **Failure strain.** 4.4 % whole band against 9 % (`pfaeffle1996`) and 16 % (`stabile2004`) for bundles, for the same reason.

### 2.2 Fascia membrane stiffness per width, two series

- `szotek2024`: S = k·L₀/w₀ = (9–12 N/mm × 15 mm) / 5 mm = **27–36 N/mm** along, and 3–7.5 N/mm across. Divided by t = 0.58 mm, that is 47–62 MPa. This is below the authors' 63–83 MPa because they correct the area for thinning.
- `bonaldi2023`: E·t = 102 × 0.68 = **69 N/mm** (range 38–131).
- Arm fascia with the composite 80 MPa and the thicknesses of 1.1: **48 N/mm** (anterior arm), **64 N/mm** (posterior arm) and **57 N/mm** (forearm) along. Across, **5–6 N/mm**.

### 2.3 Lacertus: force share and failure (derived)

- **The two springs.**
  - Lacertus: k_L = E·A/L, with A = 9–15 mm² (R10a), L = 45–62 mm and E = 44–323 MPa (analogues, table 3.2). This gives 6.4–108 N/mm; central values (100 MPa, 12 mm², 53 mm) give 23 N/mm.
  - Distal biceps tendon: k_T = 1,200 MPa × 23 mm² / 66 mm ≈ 418 N/mm (`maganaris1999`'s modulus, `smart2021`'s area, R10b's length).
- **Upper bound on the share.** Treat both as parallel springs from the same musculotendinous junction, equally strained and with no slack. The share is k_L/(k_L + k_T) = **1.5–20 %**, or 5 % at central values.
- What lowers it:
  - the forearm fascia, in series with the lacertus;
  - any slack;
  - the lacertus's line not being parallel to the tendon.
- This is a bound, not an estimate.
- **Failure (derived).** Fascia strength 2–12 MPa × 9–15 mm² gives **18–180 N**. For comparison, repairing the lacertus raised a biceps repair's failure strength from 158 to 250 N (`landa2009`, abstract), which adds about 92 N. That agrees in order.
- **How to measure it with the model.** Run `snoeck2021`'s 40 N protocol and report the lacertus's resultant force against the biceps tendon's. That number is a model output, to be labelled derived. It is not a measurement.

### 2.4 Fascia prestrain from Laplace's law (derived)

- **Hoop tension.** T = p·r. Take p = 10–13 mmHg, a resting forearm compartment pressure in uninjured children (`tharakan2016`, abstract; no adult value read), and r = 40 mm (an arm of 28 cm circumference, less skin and fat). Then **T = 0.053–0.069 N/mm**: a hoop stress of 0.08–0.10 MPa in a 0.7 mm sheet.
- **Strain at the linear modulus:**
  - 0.1 % if a stiff family runs round the arm (80 MPa);
  - 1.2 % if only the across-fibre stiffness resists (8 MPa).
- In the toe region the tangent modulus is lower, so the strain is larger. With a toe ending at λ* ≈ 1.02–1.03, the prestrain lies inside the toe region in either case **(judgement)**.
- **For the model:** give the sleeve a reference state stretched by the amount that, with the muscles at rest in the atlas pose, yields a mean contact pressure of 10–13 mmHg. That is a calibration. Report it as derived, and replace it when an adult resting pressure is read.
- `stecco2007ins`'s "basal tension" from the expansions is consistent with this but unquantified.

### 2.5 Bending stiffness bounds for the hinge term

- **Lower bound, from the matrix:** D = (6C₁)·t³/12 = 1.8 MPa × 0.7³ / 12 = **0.05 N·mm**. The fibres buckle on the compressed side of a bend, so this is the bound a fibrous sheet approaches.
- **Upper bound, from the fibres:** D = 80 × 0.7³ / 12 = **2.3 N·mm**. R12b gave 2.9 N·mm with 102 MPa.
- A 30 mm belly is 35 N·mm (R12b). Either bound is small beside it.
- **Recommendation (judgement):** use the lower bound, as regularisation only. Run the upper bound as a sensitivity on the fold count of I44.

## 3. Recommended membrane law and parameters

### 3.1 The law

Per unit reference area, for a sheet of reference thickness t₀ on a triangle with in-plane right Cauchy–Green tensor C (2 × 2):

- **Plane-stress incompressibility:** J₂ = det C, λ₃² = 1/J₂, and I₁ = tr C + 1/J₂. `tepole2015`'s plane-stress route; R12b §1.2.
- **Matrix:** W_m = t₀ C₁ (I₁ − 3). This is a neo-Hookean ground substance. It also keeps a slack or compressed sheet determinate.
- **Fibre family a,** with unit in-plane reference direction **a**, stretch λ_a = √(**a**·C**a**) and weight w_a (the families' weights sum to 1). Its fibre stress (Cauchy-like, per thickness) is:
  - 0 for λ_a ≤ λ₀ (slack; λ₀ = 1 unless a prestrain is set);
  - C₃[exp(C₄(λ_a − λ₀)) − 1] in the toe, λ₀ < λ_a ≤ λ*;
  - C₅(λ_a − λ*) + σ* beyond λ*. C₃ and C₄ are chosen so that stress **and slope** are continuous at λ*: C₃C₄ exp(C₄(λ* − λ₀)) = C₅. That fixes C₃ for a given C₄ and λ*.
  - The energy W_f is the integral of that stress over λ_a, times t₀. It is the Weiss–Maker fibre term already in the code (`ligament-spec.toml`), with the slope matched as well.
- **Tension only:** W_f = 0 in compression. This is the tension-field relaxation of `steigmann1990` for the fibres, while the matrix stays.
- **Optional coupling:** W_c = t₀ γ ⟨λ_a − λ₀⟩² ⟨λ_b − λ₀⟩², where ⟨x⟩ = max(0, x). It stiffens a family when the other is stretched. Use it only when fitting to biaxial data (`aparicigil2025`: along/across 6.1 uniaxial against 2.1 equibiaxial). Default γ = 0.
- **Optional dispersion:** a 2-D von Mises dispersion κ_2D (`gasser2006`, record) folds into an effective I₄. `bonaldi2023` fitted κ 0.0004–0.188. Default: none; a family's direction scatter is folded into its toe.
- **Viscoelasticity (toggle, off):** quasi-linear viscoelastic on the fibre stress, S(t) = ∫ G(t − s) dS_e/ds ds, with G(t) = 1 − Σ gᵢ(1 − e^(−t/τᵢ)) (Prony). Simo's exponential update (R13b section 5) keeps each step a potential.
- **Bending (hinge):** E_b = Σ_edges D (θ − θ₀)² |e| / h_e (`grinspun2003`'s discrete shell form). D is from section 2.5.
- **Failure:** not modelled as damage. Each triangle reports its largest fibre stress and stretch, and flags any above the lower failure bounds of table 3.2. A flag is a finding, not a model change **(judgement)**.

This is one law for six sheets. Only the parameters, the directions and t₀ change. It reduces to the capsule's fabric when C₁ = 0.01 MPa and the toe is the Weiss–Maker one.

### 3.2 Parameters by sheet

All values are best-informed composites with their ranges. "Analogue" means another tissue. The toe constants (λ*, C₄) are fitted to the analogue's curve shape and carried over.

| Sheet | t₀ (mm) | Families: direction, weight | C₁ (MPa) | C₅ along (MPa) | Across (MPa, as the second family or the matrix) | λ* | Failure flag | Prony (on) | D (N·mm) | Basis |
|---|---|---|---|---|---|---|---|---|---|---|
| Brachial fascia, anterior; posterior | 0.60; 0.80 | ±37° to limb axis, 0.5 each (judgement) | 0.30 (0.107–0.681) | 80 (56–192) | 8 (3–42): emerges from the ±37° pair; check with test V3 | 1.025 (1.02–1.03) | stress 2 MPa, strain 8 % | γ 0.33 at 7.5 s, 0.30 at 120 s | 0.05 (to 2.3) | `szotek2024`, `bonaldi2023`, `otsuka2018` (analogue); `pirri2021` |
| Antebrachial fascia | 0.71 | as above | as above | as above | as above | as above | as above | as above | as above | as above |
| Lateral and medial septa | 1.0 (lateral); medial unmeasured, use 1.0 | one family proximodistal, 0.8; one across, 0.2 | 0.30 | 80 | 8 | 1.025 | as fascia | as fascia | 0.08 | `dones2015` (direction), `tubbs2009` (thickness), fascia analogue |
| Bicipital aponeurosis | 0.85 (0.57–1.13) | main: distal-medial from 21° to the tendon, 0.8; longitudinal, 0.2 | 0.185 | 100 (44–323) | 2.4 (0.4–4.4) | 1.023 | stress 2 MPa | g 0.42, 0.13, 0.10 at τ 0.55, 8.9, 100 s | 0.03 | `grega2020` (porcine), `shan2019` (human calf, embalmed); `ocran2025` would replace these |
| Triceps superficial aponeurosis and lateral expansion | 0.9 (0.7–1.1) | proximodistal, 1.0 | 0.185 | 44 (44–323) | 2.35 (second family) | 1.023 | as above | as above | 0.04 | `grega2020` (the closest: triceps, though porcine); `yamamoto2025`, `barco2017` |
| Biceps internal aponeurosis; brachialis aponeurosis | 0.75 (0.51–0.99); brachialis unmeasured, use 0.75 | proximodistal, 1.0 | 0.185 | 100 (44–323) | 1 (0.4–2.4): low, so the belly can widen (`hulm2024`, `azizi2009biax`) | 1.023 | as above | as above | 0.02 | `blasi2019`, `shan2019`, `grega2020` |
| IOM central band | 3.5 (`carrillo2020`) | along the band, 21–33° to the radius axis, 1.0 | 0.30 | **calibrated** to 43.5 N/mm whole-band; expected about 13–31 MPa; upper bound 608 | 1.8 (`stabile2004`, abstract) | 1.01–1.03 (`carrillo2020`'s linear region 1–3 %) | whole-band strain 4.4 % | none measured; fascia's as a sensitivity | 0.3 | `carrillo2020`, `pfaeffle1996`, `stabile2004`; section 2.1 |
| IOM accessory bands, DOAC, DOB | `carrillo2020` per band | per band angle | 0.30 | calibrated per band: 42.0, 77.2, 23.6 N/mm | 1.8 | as above | 2.3, 1.7, 1.4 % | none | per t | `ligaments.csv` |
| IOM membranous part | 1.7 (derived) | as the central band | 0.30 | 13 (the central band's effective value) | 1.8 | as above | as above | none | 0.05 | `hotchkiss1989` thickness ratio |

**Why these composites (judgement):**

- **Fascia, C₁ = 0.30 MPa.** This is the geometric mean of `bonaldi2023`'s per-donor 0.107–0.681. It replaces the spec's 50 kPa for fascia, in the register's own course.
- **Lacertus and internal aponeuroses, 100 MPa.** This lies between the porcine equibiaxial fit (44 MPa) and the embalmed elderly human uniaxial value (164–323 MPa). Biaxial fits run lower than uniaxial linear moduli, and embalming stiffens tissue. The geometric mean of 44 and 250 is 105.
- **Triceps, 44 MPa.** Here the triceps-specific porcine value is kept, as the same muscle.
- **IOM calibrated.** Section 2.1.
- **Fascia across, from the ±37° pair.** In a ±37° pair the across stiffness is not set directly: it comes out of the families' geometry and the matrix. Test V3 must check that the result falls in 3–42 MPa. If it does not, use one longitudinal family plus one hoop family with C₅ = 8 MPa.

### 3.3 What must be derived from simulation

| Unknown | How (derived) | Check |
|---|---|---|
| Fascia prestretch λ₀ | set so the resting sleeve gives a mean pressure of 10–13 mmHg on the bellies in the atlas pose (section 2.4) | adult resting pressure, when read |
| Lacertus slack λ₀ | take 1.00 at the atlas pose (judgement, from `snoeck2021`'s 40 N); sensitivity 0.98 and 1.02 | `snoeck2021`'s lever arms (V12) |
| Septum width | from atlas and MULTIS geometry (1.2) | MULTIS sections |
| IOM C₅ | calibrate the whole band in the model's bone cups to 43.5 N/mm | V10 |
| Lacertus share of biceps force | model output under `snoeck2021`'s protocol | bounded by section 2.3 (≤ 20 %) |

## 4. Validation tests

Pass marks are to be set before each run, as P10 did.

**Single-sheet and analytic tests (exact answers):**

| # | Test | Expected |
|---|---|---|
| V1 | Uniaxial stretch of a square, one family along the load, the other edges free | λ₃ = 1/(λ₁λ₂) to rounding; the force matches the 1-D integral of the fibre law plus the matrix's plane-stress term |
| V2 | Toe–linear transition | stress and slope continuous at λ* (by construction; check numerically) |
| V3 | Uniaxial stretch at 0° and 90° to the limb axis on the fascia ±37° pair | along/across ratio within the measured 3–25 (`szotek2024`, `bonaldi2023`); otherwise switch to the hoop-and-longitudinal pair |
| V4 | Equibiaxial against uniaxial, with γ > 0 | reproduce `aparicigil2025`'s 6.1 / 3.2 / 2.1 sequence (sheep: a check of the coupling term only) |
| V5 | Equibiaxial on the triceps aponeurosis parameters | stress ratio about 10 and strain ratio about 0.5 (`grega2020`) |
| V6 | In-plane compression | fibre stress exactly 0; the matrix keeps the stiffness matrix positive definite with the hinge term on |
| V7 | Stress relaxation with Prony on, 2 % steps held 300 s | 55–57 % at 60 s and 42–44 % at 300 s (`bonaldi2023`; calibration, since the Prony terms come from it) |
| V8 | Patch test: a sheet on two non-matching triangle meshes under uniform biaxial stress | uniform stress to rounding |
| V9 | Laplace sleeve over a pressurised cylinder (P10's sleeve with the membrane instead of the lattice sleeve) | T = p·r within P10's 1.4 % |

**Against human measurements:**

| # | Test | Measurement | Calibration or validation |
|---|---|---|---|
| V10 | IOM central band between its bones, along its fibres | 43.5 ± 18.6 N/mm, failure 188 N at 4.4 % (`carrillo2020`) | the stiffness is calibration; the failure strain and the force at the first peak (128 N) are checks |
| V11 | Hand load of 136 N through the forearm with the IOM present and then cut | proximal radius carries 75 ± 2 % intact and 92 ± 2 % cut (`pfaeffle2005`, abstract); transverse restraint at 5 mm separation 78 ± 14 N (`zhang2021`, full) | validation; needs I16 and a wrist load path (R10a stage 5) |
| V12 | Lacertus cut and intact under 40 N biceps load | flexion lever arm cut/intact 0.72 overall and 0.54 at 40–50 % of the arc; supination lever arm 17 → 8 mm; supination range +12° (`snoeck2021`) | validation if λ₀ is left at 1.00; calibration if λ₀ is fitted |
| V13 | The direction of the lacertus's effect on the flexion moment arm beyond 80° | reduced beyond 80° and raised below 40° (`miller2025`, abstract) | validation (direction only) |
| V14 | Compartment fill: inject volume inside the sleeve with the bones fixed | the last 38 ml gave about 2.0–2.3 ml/mmHg in the deep anterior forearm (`drees2025`, crude, R10a §3) | validation of the sleeve's girth stiffness, order of magnitude only |

## 5. What is unknown, plainly

- Any tensile, biaxial or viscoelastic test of the brachial or antebrachial fascia, the septa or the brachialis aponeurosis.
- The lacertus's moduli (closed), slack, share of biceps force and failure load.
- Bundle directions in the arm fascia relative to the limb axis.
- Septum width and medial septum thickness.
- Any prestrain or residual tension in any arm membrane.
- The IOM's viscoelasticity, and its membranous part's thickness and stiffness.
- Every human source is elderly or male-only: `szotek2024` men 18–69; `bonaldi2023` 54–89 y; `shan2019` 82 y; `carrillo2020` 50–76 y. Personalisation by sex and age has almost nothing to stand on. The one signal is `szotek2024`'s finding that the youngest group had the lowest longitudinal values.

## 6. Proposed CSV rows

For a new table `k_multi_membranes_r14g.csv` in the R9 long format (`quantity, group, value, unit, spread, spread_type, n, condition, locator, read_depth, note, source_id`). Subjects in each `condition`.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"Young's modulus, fascia lata along collagen bundles (age-group means)","deep fascia (fascia lata), human, ex vivo",63,MPa,63-83,range,36,"36 men 18-69 y in 3 age groups (<21, 40-50, >60), post mortem, fresh within 24 h, not frozen; 7 strips per direction per donor (504 total) 5 x 50 mm, gauge 15 mm; 3 preconditioning cycles to 10 %; 5 mm/min; saline, room temperature",Results 3.1; Fig. 3d,full,lowest in the youngest group; area corrected for elongation,szotek2024
"Young's modulus, fascia lata across collagen bundles","deep fascia (fascia lata), human, ex vivo",8,MPa,8-20,range,36,as above,Results 3.1; Fig. 3d,full,ratio along/across more than 8 in groups II-III; difference about 68 % under 20 y,szotek2024
"strip stiffness along; across (5 mm wide, 15 mm gauge)","deep fascia (fascia lata), human, ex vivo",9,N/mm,9-12; across 1-2.5,range,36,as above,Results 3.1; Fig. 3b,full,membrane stiffness per width 27-36 N/mm along and 3-7.5 across (computed here: k L0/w0),szotek2024
"failure stress along; across","deep fascia (fascia lata), human, ex vivo",6,MPa,6-11; across 2-5,range,36,as above,Results 3.1; Fig. 3c,full,,szotek2024
"failure force of a 5 mm strip along; across","deep fascia (fascia lata), human, ex vivo",19,N,19-23; across 4.5-10,range,36,as above,Results 3.1; Fig. 3a,full,,szotek2024
"thickness, fascia lata","deep fascia (fascia lata), human, ex vivo",0.58,mm,0.13,SD,36,as above; digital micrometer at several points,Results 3.1,full,three collagen layers in most specimens; adjacent layers at an angle,szotek2024
"Young's modulus range over reviewed human fascia lata tensile studies","deep fascia (fascia lata), human, ex vivo",1,MPa,1-500 (one study ~1500),range,not applicable,"review of uniaxial tests; heterogeneous donors, storage and strain rates",Section 3; Fig. 3,full,"UTS typically 4-11 MPa; stress relaxation about 60 % over 100-300 s, independent of direction",bonaldi2024rev
"length of the lateral intermuscular septum, brachioradialis to middle deltoid","intermuscular septum (lateral), human, cadaver",14.5,cm,13.8-15.1,95% CI,17,"10 formalin-preserved middle-aged Filipino cadavers (8 M, 2 F), 19 limbs; Vernier calliper, 3 trials",Results,full,"in the other 2 limbs the septum ran to triceps: 10.7 cm (4.7-16.7); fibres linear relative to the lateral epicondyle in 68/72 images; dense distally, loose medially",dones2015
"layers of the bicipital aponeurosis","bicipital aponeurosis, human, cadaver",3,layers,,not applicable,17,17 cadaver elbows dissected under loupe magnification,Abstract,abstract,completely encircles the ulnar forearm flexors; distal biceps tendon in two parts in 10/17,eames2007
"IOM central band effective tensile modulus from whole-band stiffness","interosseous membrane (central band), human, ex vivo",13.4,MPa,secant at failure 31,not applicable,5,"derived: carrillo2020's k 43.5 N/mm x fibre length 42 mm (jang2021 margins) / CSA 136.2 mm2; 5 fresh-frozen forearms 3 M 2 F 50-76 y",this report 2.1,derived,"compare fibre-bundle 515-608 MPa (stabile2004, pfaeffle1996, abstracts); explains liang2025 (13.4) against shang2026 (950)",carrillo2020
"bicipital aponeurosis share of biceps force, upper bound","bicipital aponeurosis, derived",5,% of biceps force,1.5-20,range,not applicable,"derived: two parallel springs, k_L = E A/L with E 44-323 MPa, A 9-15 mm2, L 45-62 mm, against the distal tendon 1200 MPa x 23 mm2 / 66 mm",this report 2.3,derived,upper bound: series fascia compliance and slack lower it,(derived)
"deep fascia resting hoop tension needed for compartment pressure","deep fascia (arm), derived",0.06,N/mm,0.053-0.069,range,not applicable,"derived: Laplace T = p r with p 10-13 mmHg (tharakan2016, children, abstract) and r 40 mm",this report 2.4,derived,hoop stress 0.08-0.10 MPa at t 0.7 mm; strain 0.1-1.2 % by fibre direction,(derived)
```

Subject records to add to `subjects/connective-tissue.toml`: `szotek2024` (36 M, 18–69 y, fresh post mortem, Poland), `dones2015` (10 cadavers, 8 M 2 F, middle-aged, formalin, Philippines) and `eames2007` (17 cadaver elbows, abstract).

## 7. Proposed book sections

| Title | Principle it teaches | Prerequisites already in the book |
|---|---|---|
| **Sheets with a grain** | A fibrous sheet's law: soft matrix, tension-only families, toe and linear region joined smoothly; plane-stress incompressibility λ₃ = 1/(λ₁λ₂) | `tissue/fibres.md`, `tissue/stored-energy.md`, the capsule in the ligament chapters; R12b's proposed "Sheets that only pull" |
| **A tissue's modulus is not a structure's** | Why the IOM measures 13 MPa as a band and 600 MPa as a strip: recruitment, attachment compliance and loose tissue; calibrate structures to structural tests | `tissue/fibres.md`; the ligament calibration in the ligament chapters |
| **Tension in a sleeve at rest** | Laplace's law gives the prestress a compartment needs; prestrain as a reference state; why it is derived, not measured | R12b's proposed sleeve section |
| **A second insertion** | The lacertus as a parallel path: share bounded by stiffness ratios; why cutting it moves the biceps' lever arms (`snoeck2021`) | `tissue/attachment.md`, the leverage chapters |
| **Slow give** | Quasi-linear viscoelasticity of fascia and aponeurosis over seconds to minutes, and why it is a separate band from R13b's damping | R13b's proposed damping sections |

## 8. Proposed labs (WASM-sized)

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| **fabric-strip** | Pull a single membrane square at an angle to two fibre families; drag the family angle, C₅, λ* and γ | The along/across ratio from family geometry; uniaxial against biaxial; the toe; compression stores only matrix energy | 2 to 200 triangles; instant |
| **band-or-strip** | Pull an IOM band between two bone blocks; toggle partial fibre recruitment (a spread of λ₀) and compliant attachments | Structural stiffness falls well below the tissue modulus; the 13 against 600 MPa gap | about 500 triangles |
| **lacertus-share** | A biceps line splits into a tendon and a sheet; drag the sheet's stiffness, slack and the compliance of the fascia it inserts into | The share against stiffness ratio; the ≤ 20 % bound; lever arm with and without the sheet | 1-D springs plus a 2-D sheet, under 300 unknowns |
| **prestressed-sleeve** | A 2-D ring membrane around a soft disc; drag the prestretch and fibre direction | Resting pressure from Laplace's law; hoop and longitudinal families give different prestrains for the same pressure | a 64-segment ring plus about 500 unknowns |
| **fascia-relaxation** | Step-stretch a strip and hold; switch the Prony terms on and off | Stress decay to about 44 % at 300 s; how a held curl's fascia force falls | analytic, instant |

## 9. Proposed Lean statements

**What can honestly be proved:**

1. **Plane-stress incompressibility.** For C a 2 × 2 symmetric positive-definite matrix, λ₃² = 1/det C makes det of the 3 × 3 block-diagonal extension 1. I₁ = tr C + 1/det C ≥ 3, with equality iff C = I. The second is AM–GM on the eigenvalues.
2. **The toe–linear fibre law is C¹.** With C₃C₄e^{C₄(λ*−λ₀)} = C₅ and σ* = C₃(e^{C₄(λ*−λ₀)} − 1), the piecewise stress is continuous with a continuous derivative at λ* and at λ₀ (where it is 0 with slope C₃C₄ on the right and 0 on the left: the slope jumps at λ₀; state this precondition honestly). It is monotone non-decreasing. Its energy is convex in λ for λ ≥ λ₀.
3. **Tension only.** W_f(λ) = 0 for λ ≤ λ₀ and W_f ≥ 0 everywhere.
4. **Parallel-spring share bound.** For two linear springs from one point, equally displaced, the share k₁/(k₁ + k₂) is increasing in k₁. Any series compliance added to spring 1, or any slack, lowers its share. This is the bound of section 2.3.
5. **Laplace's law, discrete.** Already proposed in R12b §8 (regular N-gon). Add: for a prestretch λ₀ < 1 in the reference length, the ring carries T = f(1/λ₀) at the reference radius, so the resting pressure is T/r.
6. **Prony relaxation.** G(t) = 1 − Σgᵢ(1 − e^{−t/τᵢ}) with gᵢ ≥ 0 and Σgᵢ < 1 is positive, decreasing and tends to 1 − Σgᵢ.

**What must be tested instead:** every parameter value and its fit to data; the ±37° pair's across-fibre stiffness (V3); patch-test behaviour on irregular meshes (V8); wrinkling regularisation and Newton convergence (V6); all comparisons with measurement (V10–V14).

## 10. Open questions for the owner

1. Fascia fibre directions: ±37° to the limb axis (from fascia lata layer angles) or hoop and longitudinal? Neither is measured in the arm; the choice changes prestrain tenfold (section 2.4).
2. Should the IOM be calibrated to the whole-band test (recommended) rather than built from tissue moduli?
3. Lacertus slack: leave at zero and keep `snoeck2021` as validation (recommended), or fit it and lose that check?
4. Is a derived fascia prestress, calibrated to a children's resting pressure, acceptable until an adult value is read?

## Sources

New sources (proposed ids). Registry sources used as registered are not repeated, except where the reading was extended.

| Proposed id | Citation | DOI / URL | Licence (if known) | Read depth |
|---|---|---|---|---|
| `szotek2024` | Szotek S, Dawidowicz J, Maksymowicz K (2024). Mechanical behaviour and structural characterization of human fascia lata. Acta of Bioengineering and Biomechanics 26(4) (pages 101–104 seen; full range not verified) | 10.37190/ABB-02532-2024-02; https://actabio.pwr.edu.pl/ | open access; licence not checked | full (methods, results, discussion) |
| `bonaldi2024rev` | Bonaldi L, Fontanella CG, Stecco C, Berardo A (2024). Design, implementation and effectiveness of human fascia lata biomechanics for tissue engineering. Journal of Biomechanics 176:112369 | 10.1016/j.jbiomech.2024.112369; https://www.research.unipd.it/bitstream/11577/3538743/1/2024_JBiomech.pdf | repository copy; licence not checked | full (summary tables and discussion searched) |
| `dones2015` | Dones VC III, Aguinaldo IP, Pulido TMM, Goite LM, Gabrieles MA, Estrella ME, Tan CD, Gargalicana JAD, Limjoco ADC, Sacdalan RJA (2015). Gross anatomical and histological orientation of the lateral intermuscular septum of the upper arm: a descriptive study. Anatomy (Turkish Society of Anatomy and Clinical Anatomy) 9(2):66–71 | 10.2399/ana.15.015; https://dergipark.org.tr/download/article-file/371080 | CC BY-NC-ND 3.0 (derived values only; no verbatim copy committed) | full |
| `eames2007` | Eames MHA, Bain GI, Fogg QA, van Riet RP (2007). Distal biceps tendon anatomy: a cadaveric study. Journal of Bone and Joint Surgery (Am) 89(5):1044–1049 | DOI not verified this round (PubMed 17473142); https://digital.library.adelaide.edu.au/items/9090a68f-54ce-42e8-98dc-526b7c90fb35 | closed (repository record) | abstract |
| `stecco2009myo` | Stecco A, Macchi V, Stecco C, Porzionato A, Day JA, Delmas V, De Caro R (2009). Anatomical study of myofascial continuity in the anterior region of the upper limb. Journal of Bodywork and Movement Therapies 13(1):53–62 | 10.1016/j.jbmt.2007.04.009 (not verified this round) | closed | record (search summary: lacertus height 4.7 cm, base 1.9 cm; pectoralis expansion 3.6 cm) |
| `lecardonnel2022` | Lecardonnel M, Salmon C, Merdy O, Sarzeaud J, Matthew (as printed in the record) (2022). Ultrasound of the forearm interosseous membrane and osteopathic fascial dysfunction (title as in record not confirmed). International Journal of Osteopathic Medicine 44:16–21 | https://eld.bl.uk/catalog/100158897734_0x000001 | not checked | record |
| (id when authors read) | Comparative mechanical properties of the proximal, central and distal bands of the forearm interosseous ligament. Journal of Hand Surgery (European Volume) 2020 | 10.1177/1753193420939497 | not checked | record |

Registry entries whose reading was extended this round: none were re-read in full. `stecco2007ins` was used for its fibre-group statement from the abstract (Padua repository record), which R10a did not record.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Ocran et al. 2025, biaxial bicipital aponeurosis (`ocran2025`) | 10.1016/j.jmbbm.2024.106876 | Longitudinal and transverse moduli of the lacertus, 8 human donors, 3 regions: replaces every analogue in its row of table 3.2 | corresponding author; library |
| Tubbs et al. 2009, lateral septum (`tubbs2009`) | 10.3171/2009.3.JNS09140 | Septum width, outline and thickness; fibres arising from it | library |
| Stecco et al. 2007, traction resistance of the expansions (`stecco2007ins`) | Morphologie (Scopus 2-s2.0-34848817770) | The only measured resistance of the fascial expansions: a basis for prestress | Padua group |
| Stecco et al. 2008, fascia histology (`stecco2008hist`) | registry | Layer angles and thicknesses of the brachial fascia | library |
| Otsuka et al. 2018 (`otsuka2018`) | 10.1016/j.jbiomech.2018.06.018 | Site and sex differences in fascia lata moduli (the only sex signal) | open access but blocked from this host: retry |
| Yamamoto et al. 2025 (`yamamoto2025`) | 10.1016/j.jse.2024.11.023 | Triceps aponeurosis thickness and layout, CC BY | blocked from this host: retry |
| Miller et al. 2025 (`miller2025`) | 10.1016/j.jbiomech.2025.112760 | Moment-arm numbers for V13 | blocked from this host: retry |
| Lecardonnel et al. 2022 | record above | In vivo IOM thickness and elasticity, 41 young adults | library |
| J Hand Surg Eur 2020, IOM bands | 10.1177/1753193420939497 | Band-by-band modulus, strength and strain | library |
| Pavan et al. 2015 (`pavan2015`) | 10.1007/s11517-015-1308-5 | Crural fascia constants along and across (the nearest limb deep fascia fitted to a model) | library |
| An adult resting forearm or arm compartment pressure (no source read) | — | Replaces the children's 10–13 mmHg in the prestress derivation | literature search, next round |
