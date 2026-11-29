# R14e: the bursae and synovial spaces of the elbow, measured, and how the model should treat them

Research round R14, topic e. Written on 2026-11-17 by one delegated research task. Base commit `5f0b1479`.

**Why this was asked.** R13c (`r13c-tissue-interfaces.md`, section 7, rows 9, 10 and 18) gave the three elbow bursae a law it called "sliding with bounded separation" (SB). It set the cap on the gap at about 1 mm for the triceps subtendinous bursa and about 2 mm for the bicipitoradial bursa. Both caps were marked as assumed, because no values were found. The owner wants measurements, not assumptions.

**What was done.**
- Nothing was built. No code, book, plan, issue, ledger, specification or registry file was changed. No cargo was run.
- Abstracts were read through NCBI E-utilities. Full texts were read on PMC, Europe PMC, the publisher's site or the Internet Archive. Two PDFs went into the session scratch directory and nowhere else: the Acta Orthopaedica scan of `chen1987` and the QIMS article `wang2018qims`.
- Arithmetic marked "computed here" was done in a few lines of Python in the scratch directory.
- This report builds on:
  - R10a section 7 (bursae and fat pads);
  - R13c sections 1, 2.2, 4.2 and 7;
  - P10 (`p10-shared-interfaces.md`: the interface laws that now exist in `crates/biomech/src/tissue/interface.rs`);
  - R3 and R8 (cartilage contact and joint friction).

  It does not repeat them.

**Labels.** As in `r10a-connective-tissue.md` and R13c:

| Label | Meaning |
|---|---|
| `full` | The methods and the parts the numbers come from were read. |
| `partial` | The named sections or tables were read. |
| `abstract` | Only the abstract was read. Its numbers are leads, not model inputs. |
| `record` | Only the bibliographic record was checked. Nothing is taken from it except that the work exists. |
| "As quoted" | A number read in one paper and attributed by it to another. |
| "Computed here" | This round's arithmetic. |
| **(judgement)** | A reading of the evidence that no single source states. |
| *derived* | A value no source gives, obtained from measured values plus a stated physical argument. It is to be checked by simulation or measurement. |

Existing registry ids are in `code font`. New sources carry a proposed id and are listed in the Sources table at the end.

## Summary

1. **In a healthy elbow the walls of every bursa lie against each other.** Not one healthy-adult measurement gives an elbow bursa a fluid gap that can be seen:
   - The subcutaneous olecranon bursa and the bicipitoradial bursa cannot be seen on high-resolution ultrasound when normal (`draghi2007us`, full; `ivanoski2019`, `tamborrini2020`, full).
   - Cadaveric olecranon bursae held no free fluid (`canoso1983`, abstract).
   - The one synovial space whose fluid film has been measured in its own right is the rabbit knee, with a mean film of 30 µm (`knox1988`, abstract).
   - The 4 ml and 1.8 × 2.5 cm of the bicipitoradial bursa (`skaf1999`) describe a bursa *distended by injection until it leaked*. They are a rupture capacity, not a resting gap. Spread over its own footprint, 4 ml is a lens about 11 mm thick (computed here). Read as a rest gap, R13c's 1–2 mm caps would have the bursa held open at a tenth to a fifth of its bursting volume.
2. **Healthy separation (derived): under about 0.1–0.2 mm.** Three things bound it:
   - the ultrasound detection limit (axial resolution 0.28 mm on the probe of `kim2016sasd`);
   - the rabbit's 30 µm film;
   - the fluid that is present: no free fluid in the olecranon bursa; a 21 µg hyaluronan wash, computed here from `canoso1983`'s 53 nmol of hexosamine.

   Elsewhere in the body, a visible healthy bursa has 0.6–0.7 mm between its walls: the subacromial bursa, 0.67 ± 0.32 mm (`daghir2012`, 23 volunteers) and 0.7 ± 0.2 mm (`kim2016sasd`, 100 adults). That is an upper analogue only. No elbow bursa is visible when normal.
3. **The walls cannot be pulled apart on the timescale of a movement** (computed here; Reynolds squeeze-film).
   - Opening a 10–30 µm film between two 10 mm-radius walls at 1 mm/s needs 18–470 N, even at the thinnest viscosity measured for synovial fluid (0.01 Pa·s). That is far more than the 31 N that ambient pressure can supply before the fluid cavitates (forms a vapour or gas bubble).
   - Synovial spaces sit below atmospheric pressure: −2.8 cmH₂O in the rabbit elbow (`knox1988`). So the normal law is effectively **non-separating** (tied normal), with a tensile limit set by cavitation, not by a gap cap.
4. **The walls slide with low friction, and in the arm's motions the friction is negligible.**
   - The nearest tissue measurements:
     - synovium on glass, 0.042 ± 0.024 (human knee synovium, 5 male donors aged about 29) (`gangi2024`, partial);
     - tendon in its pulley, 0.016 ± 0.005 (canine) (`uchiyama2008`, partial);
     - cartilage on cartilage, 0.001–0.006 (`jones2015`, via R3).
   - At the only measured pressure under an elbow tendon (23.3 ± 53.5 kPa, biceps tendon at the radial tuberosity, 60° pronation and 90° flexion, `rausch2020press`, abstract), μ = 0.04 gives under 1 kPa of shear (computed here).
5. **Recommendation (section 6).** Drop SB for the healthy arm. All three bursae map onto laws that P10 has already built:
   - **Subcutaneous olecranon bursa** (skin over the olecranon) and **subtendinous triceps bursa:** sliding with a tied normal and no friction (`Sliding(Tangential::Free)`). Brackets: Coulomb with μ = 0.04, and a tensile cutoff of about 100 kPa.
   - **Bicipitoradial bursa:** keep unilateral contact between the biceps tendon and the radius and ulna, frictionless. The space the tendon leaves as it unwinds is filled by the soft tissue around it, through R13c's filler, not by fluid. The measured radioulnar clearance and tendon pressure are its validation marks.
   - **Joint cavity:** cartilage stays unilateral and frictionless (R3, R8). The capsule's fluid (normally ≤ 1–3 ml) and its compliance matter only for distraction and effusion, which a curl does not test.
   - **SB itself** becomes a pathology option: a volume-constrained gap for a bursitis or an effusion, parameterised by the measured capacities.
6. **Not found, said plainly.**
   - **The subtendinous triceps bursa has no measurement of any kind.** `gray1918` does not describe it. R13c cited `gray1918` for it, but the pages read now (444–445 on the triceps, 214 on the olecranon) mention only the subcutaneous bursa. Only secondary sources (radiology teaching pages) name the subtendinous and intratendinous bursae.
   - Nothing was found on any bursa's friction, wall thickness at rest, resting fluid volume in a living adult, or fluid viscosity.
   - Nothing was found on elbow-specific synovial fluid rheology.

## 0. Starting point

| What R13c or P10 holds | Status after this round |
|---|---|
| SB law, cap ≈ 1 mm (triceps subtendinous), ≈ 2 mm (bicipitoradial), none for skin over the olecranon (R13c table 7, rows 9, 10 and 18) | Caps were assumed. Measurements bound the healthy gap below 0.1–0.2 mm (section 2), and the squeeze-film argument makes the normal effectively bilateral (section 4). |
| Bicipitoradial bursa: 4 ml, 1.8 × 2.5 cm (`skaf1999`); 2.4–3.9 cm (`draghi2012`); extends 3–5 cm along the tendon (`bhatia2021`); tendon fills 85 % of the radioulnar space in pronation (`seiler1995`) | Extended with healthy in-vivo kinematics of the space (`matsuki2020`), cadaveric and MRI radioulnar distances (`rausch2020rud`, `boyle2022`, `bhatia2017`) and tendon pressure (`rausch2020press`). |
| Olecranon bursa absent before 7 years and larger with age (`chen1987`, abstract) | `chen1987` now read in full: injection volumes by age group (section 1.1). |
| P10: `Sliding(Tangential::Free)`, `Sliding(Tangential::Saturating)`, `Bonded`; works on blocks; fails on atlas surfaces because of rest gaps | Every bursa recommendation below uses only these laws, or the existing unilateral contact. P10's gap problem applies equally here. |

## 1. Anatomy, per space

### 1.1 Subcutaneous olecranon bursa

| Item | Finding | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Location | "Its posterior surface [of the olecranon] … is triangular, smooth, subcutaneous, and covered by a bursa" (p. 214) | textbook | full (p. 214) | `gray1918` |
| Walls | Deep wall over the olecranon's posterior triangle and the triceps insertion; superficial wall the subcutaneous tissue under the skin, joined to the skin by thin, filmy retinacula (via R9b) | — | — | `gray1918`; `francalancia2026` |
| What slides on what | Skin and the superficial fat over the olecranon. Skin over the elbow axis moves 19, 34, 51 and 79 mm at a quarter, half, three-quarters and full flexion (40 adults, radiographic markers) | via R9b | full | `choi2023` |
| Development | None under 7 years. A minute, one-sided bursa in 4 of 6 children aged 7–10. Present in every elbow from age 10 | 63 cadavers (stillbirths and traffic deaths, no elbow trauma), both elbows, methylene blue injected with Hamilton syringes, each volume measured three times, error ±1 % | full | `chen1987` |
| Capacity by injection (mean, right/left) | 7–10 y: 0.5 / 0.1 µl; 10–15 y: 9.8 / 1.0 µl (range 3–580 µl); 15–20 y: 99.7 / 82.0 µl (range 3–450 µl); **50–80 y: 3540 / 2920 µl (range 663–9500 µl)**. The right side was larger in every group above 10 years, and the difference grew with age | same (n per group: 30, 17, 6, 5, 5, 24) | full (Table 1 and text) | `chen1987` |
| Free fluid at rest | none in 4 cadaveric olecranon bursae, against viscous fluid always present in the deep retrocalcaneal bursa | unfixed cadavers "without apparent joint disease"; n, age and sex not in the abstract | abstract | `canoso1983` |
| Hyaluronan | Washings held 35–72 nmol hexosamine (mean 53), against 142–591 nmol (mean 281) in the retrocalcaneal bursa. Surface about 3 times the retrocalcaneal bursa's (plaster casts). The authors: "other factors may be more important in reducing friction within superficial bursae" | same | abstract | `canoso1983` |
| HA mass | 53 nmol × 401 g/mol (sodium hyaluronate disaccharide, one hexosamine each) ≈ **21 µg per bursa** (14–29 µg) | computed here | — | — |
| Visibility | "Normally not visible on ultrasound"; seen only when distended by an effusion or with a thickened wall | reviews | full | `draghi2007us`, `ivanoski2019` |
| Pathology | Bursitis: anechoic effusion with a thickened wall. In 34 patients with swelling over the olecranon, 20 had increased fluid; the other side served as control | patients | full; abstract | `draghi2007us`; `blankstein2006` |
| MRI of bursitis | 35 patients (14 septic, 21 not). Size, lobulation and septation were evaluated, but no size is printed in the abstract. Septic and aseptic overlap | patients | abstract | `floemer2004` |

**Reading (judgement).**
- The bursa is an *acquired* space. It forms in childhood under pressure and friction, and grows with use and age. In young adults it holds about 0.1 ml at bursting. In older adults it holds 0.7–9.5 ml.
- At rest it holds no free fluid. Its walls are collapsed against each other with a hyaluronan coating of about 20 µg in all.
- So for any adult the body model represents, **the capacity is a pathology bound, not a rest gap**.

### 1.2 Bicipitoradial bursa (and the interosseous cubital bursa)

| Item | Finding | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Location | "inserted into the rough posterior portion of the tuberosity of the radius, a bursa being interposed between the tendon and the front part of the tuberosity" (p. 443); the tuberosity's "anterior, smooth portion, on which a bursa is interposed between the tendon and the bone" (p. 219) | textbook | full (pp. 219, 443) | `gray1918` |
| Envelope | Envelops the tendon. The dorsoradial surface of the tendon is always inside the bursa; the volar-ulnar surface is always outside it, with proximal and distal fat pads. The sac is attached to the dorsoradial (13 of 20) or volar (7 of 20) aspect of the tuberosity and extends 3–5 cm proximally. A transverse radioulnar band slings the tendon in rotation | 20 fresh-frozen limbs, endoscopy and dissection | abstract | `bhatia2021` |
| Distended size and capacity | 4 ml before extravasation; 1.8 × 2.5 cm; septated in 2 of 8; no communication with the joint | 8 cadaveric elbows, gadolinium, iodine and gelatin injection | abstract | `skaf1999` |
| Distended thickness | 4 ml over an ellipse of 1.8 × 2.5 cm (3.5 cm²) is a mean thickness of 11 mm | computed here | — | — |
| Size range | 2.4–3.9 cm; may communicate with the interosseous bursa | pictorial essay | abstract | `draghi2012` |
| Visibility | "Normally not visible by high-resolution musculoskeletal ultrasound, unless it is filled with some amount of synovial fluid"; the tendon "winds around the radius and compresses the bursa" in pronation, while the tuberosity moves from medial to posterior | review | full | `tamborrini2020` |
| Tendon thickness | 2.9–6.1 mm at insertion; length 92 mm | 11 fresh-frozen elbows | abstract | `bhatia2017` |
| Radioulnar space, cadaver | At the tuberosity: 8.8 ± 4.0 mm in neutral, 7.8 ± 3.9 mm in pronation. The central zone is narrowest in pronation. The space's *volume* did not fall significantly | 166 silicone imprints, 84 specimens | abstract | `rausch2020rud` |
| Radioulnar space, cadaver | Fell significantly from supination to pronation at all three tuberosity levels, most at the lowest (45 %). Adequate for the native tendon, inadequate if the tendon thickens by 2–3 mm | 11 elbows | abstract | `bhatia2017` |
| Radioulnar space, CT | Halved at the tuberosity from full supination to full pronation; the tendon fills 85 % of the space in full pronation (sections) | cadaver sections; CT | abstract | `seiler1995` |
| Radioulnar space, living | **Closest tuberosity–ulna distance falls with pronation to a minimum of 4.6 ± 1.3 mm at 90° of radial rotation, then rises towards full pronation**. Clearance between the space and the tendon "very small (< 1 mm)" | 5 healthy men, 10 forearms, 34–46 y (mean 37), fluoroscopy with CT-model registration, active rotation | abstract | `matsuki2020` |
| Radioulnar space, MRI | Normal elbows: radioulnar space 10.0 mm, tuberosity–ulna space 9.1 mm, tuberosity thickness 3.7 mm. With partial tears: 8.2, 7.2 and 5.5 mm | 30 normal and 26 torn elbows, 3 T, retrospective | abstract | `boyle2022` |
| Pressure on the tendon | Highest at 60° pronation with 90° flexion: 23.3 ± 53.5 kPa (intact tendon). It rises after repair | 12 frozen arms (5 F, 6 M donors), pressure film between tuberosity and ulna, 60° supination to 60° pronation at 0°, 45° and 90° flexion | abstract | `rausch2020press` |
| Interosseous (cubital) bursa | Mentioned in reviews as small, inconstant and lying between the radius and ulna near the bicipitoradial bursa. No primary measurement was found | — | abstract | `draghi2012` |

**Reading (judgement).**
- This bursa does not hold the tendon off the bone by a fluid layer. It lets the tendon *wind on and off* the radius as the forearm turns.
- In pronation the tendon is pressed between the tuberosity and the ulna, with under 1 mm to spare in living subjects (`matsuki2020`). In supination the wrap undoes.
- Where the tendon leaves the bone, the bursa's walls do not stand apart around fluid. The collapsed, partly folded sac goes with the tendon, and the fat pads and loose tissue that `bhatia2021` saw on the tendon's extrabursal side fill the space.
- So mechanically the pair is a **genuine unilateral contact**: tendon against tuberosity, ulna and supinator, wrapping and unwrapping. It is lubricated by the collapsed bursa, and the volume around it is filled by soft tissue.

### 1.3 Subtendinous (deep) and intratendinous olecranon bursae of triceps

| Item | Finding | Depth | Source |
|---|---|---|---|
| Classical description | **Not described** in `gray1918`. The triceps' insertion (pp. 444–445), the olecranon (p. 214) and the elbow's synovial membrane (p. 322) were read: only the subcutaneous bursa is named | full (those pages) | `gray1918` |
| Naming in radiology teaching | A subtendinous bursa between the olecranon's tip and the deep surface of the triceps tendon, and an intratendinous bursa inside the tendon near its insertion | record (non-peer-reviewed web pages; not citable as inputs) | — |
| Deep medial head | Inserts deeper than the long and lateral heads, mostly muscular, confluent with the common tendon at the olecranon; part of it inserts into the posterior capsule (articularis cubiti, "subanconeus", p. 445) | full (p. 445) | `gray1918`; `kato2025` (via R10a) |
| A "distal pre-tricipital space" filled with connective tissue on the medial side of the insertion | search summary only | record | (a cadaver study seen only in a search summary; not traced; listed under Access needed) |
| Dimensions, fluid, friction | **none found** | — | — |

**Reading (judgement).**
- The deep bursa, where present, lies over the few millimetres of olecranon tip proximal to the insertion, where the tendon bends over the bone in flexion.
- The tendon is anchored a few millimetres away, so slip at this bursa is bounded by the tendon's local strain and its bend over the tip: millimetres, not centimetres.
- Its existence, incidence and size are undocumented in anything this round could read.

### 1.4 The joint cavity and its synovial recesses

| Item | Finding | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Extent | The membrane "lines the coronoid, radial and olecranon fossae … forms a pouch between the radial notch, the deep surface of the annular ligament, and the circumference of the head of the radius"; a crescentic fold projects between radius and ulna (p. 322) | textbook | full | `gray1918` |
| Fat pads | Three, between capsule and membrane. The largest, over the olecranon fossa, "is pressed into the fossa by the Triceps brachii during the flexion"; the coronoid and radial pads are pressed into their fossae by brachialis during extension (p. 322) | textbook | full | `gray1918` |
| Fat-pad motion (in vivo) | The posterior pad moves into the fossa through the first half of *extension*, then proximally (40 adults) | US with particle image velocimetry | full (R10a) | `kato2025` |
| Recesses seen by ultrasound | Anterior (coronoid), radial (annular, under the annular ligament) and posterior (olecranon) recesses. Under normal conditions "no fluid is detectable within the [posterior] recess" | review | full | `draghi2007us` |
| Fluid redistribution with motion | After 1–15 ml injected: in flexion, fluid collects posteriorly first, then anteriorly as the volume grows. In extension the anterior pad is pressed into its fossa and the posterior pad is displaced superiorly by the olecranon. Ultrasound detects 1–3 ml posteriorly with the elbow flexed; MRI detects 1 ml in any position; a radiographic fat-pad sign needs 5–10 ml | 3 cadaveric elbows | abstract | `demaeseneer1998` |
| Healthy fluid | Fluid detected in **117 of 304 elbows (38.5 %, 95 % CI 33–44)**. Thickness where present **2.2 ± 0.8 mm**, 95 % upper limit **3.5 mm**. Radial, coronoid, annular and posterior recesses scanned, ventral in full extension and dorsal at 90° flexion. No side difference; women more often than men in upper-limb joints | 152 asymptomatic adults (71 M, 81 F; 48.0 ± 14.1 y, 20–75), 9–12 MHz | full (Tables 1, 2, S1) | `wang2018qims` |
| Plicae | Posterolateral plica in 59 of 60 (median 4.3 × 1.9 × 3.9 mm); posterior plica in 20 of 60 (1.8 × 1.4 mm) | 60 asymptomatic volunteers, 22–51 y, 1.5 T MRI | abstract | `husarik2010` |
| Capacity | 23 ± 4 ml; capsule ruptured at 80 ± 42 mmHg; lowest pressure at 80° flexion | 13 thawed fresh-frozen elbows | abstract | `odriscoll1990` |
| Capacity | Normal 14 ± 2 ml; stiff 6 ± 3 ml with 15 % of normal compliance; lowest pressure and greatest compliance at 70° | 10 normal and 8 stiff elbows of 11 patients | abstract | `gallay1993` |
| Capacity, living | 35.8 ml mean (40.5 ml at rupture) at 557.5 mmHg | 30 arthroscopy patients, mean 43.8 y | abstract | `vandenbroek2017` |
| Secant compliance | 23 ml over 80 mmHg (10.7 kPa) ≈ 2.2 ml/kPa; 14 ml ≈ 1.3 ml/kPa, if one assumes `gallay1993`'s normals ruptured at the same pressure | computed here (crude; the real curve is sigmoid, `knight1982`) | — | — |
| Resting pressure | Subatmospheric in every rabbit joint: −2.8 ± 0.4 cmH₂O (−275 Pa) in the elbow, −5.7 cmH₂O in the knee. Rabbit elbow fluid mass was not printed in the abstract (shoulder 43 mg, knee 24 mg, hip 6 mg). **Knee mean film 30 µm** | rabbits | abstract | `knox1988` |
| Pressure–volume shape | Sigmoid: steep below atmospheric, least steep at +5 cmH₂O, steepening above; flexion raises pressure at a given volume | rabbit knee, oil infusion | abstract | `knight1982` |
| Cartilage gap | Minimum joint-space width under arthrography: 0.23 ± 0.32 mm radiocapitellar, 1.31 ± 1.28 mm ulnohumeral; traction adds 0.63 and 0.17 mm | 11 patients | full (R8) | `lee2016mra` |

**Reading (judgement).**
- A healthy elbow holds well under the 1–3 ml that ultrasound can find. More than half of healthy adults show no fluid at all.
- Where fluid shows, it sits in the recesses at about 2 mm, not between the cartilage surfaces. These are separated by microns of film where they bear load (R3, R8).
- The recesses are folds of a capsule filled by fat pads, which move as the joint moves. They are not open spaces.

## 2. Wall separation in health: what the measurements bound

| Bound | Value | Basis | Depth |
|---|---|---|---|
| Below the ultrasound detection limit | under about 0.2–0.3 mm | Normal olecranon and bicipitoradial bursae are not visible (`draghi2007us`, `tamborrini2020`, `ivanoski2019`); axial resolution 0.28 mm for an 8–15 MHz probe (`kim2016sasd`). The high-frequency probes used for the elbow resolve about 0.1–0.2 mm **(judgement)** | full |
| Film in a synovial cavity | 30 µm mean | rabbit knee, fluid mass over area (`knox1988`) | abstract |
| Fluid available in the olecranon bursa | no free fluid; about 21 µg HA | `canoso1983`; computed here | abstract |
| Mean gap if a little fluid is present | V/A. For 0.01–0.1 ml over 6–12 cm²: 8–170 µm | computed here. **The area is assumed**: `canoso1983` says the olecranon bursa has 3 times the retrocalcaneal bursa's surface, and no absolute area was found | derived |
| Visible healthy bursa elsewhere (upper analogue) | 0.67 ± 0.32 mm (subacromial, short axis, 23 volunteers; 1.01 ± 0.48 mm in impingement); 0.7 ± 0.2 mm (100 adults, 21–69 y, coronal; walls and fluid not separated); fluid in 11.5 % of 304 subacromial bursae, 1.5 ± 1.0 mm where present | `daghir2012` (abstract); `kim2016sasd` (partial, Tables 2–4); `wang2018qims` (full) | mixed |
| Pathology (bursitis) | Distension towards the injection capacities: olecranon 0.1 ml (15–20 y) to 3.5 ml (50–80 y) mean; bicipitoradial 4 ml, a lens about 11 mm thick | `chen1987`, `skaf1999`; computed here | full; abstract |

**Best-informed composite (derived).**
- **Healthy rest gap g₀ ≈ 0.03 mm for every elbow bursa, range 0–0.2 mm.**
- R13c's assumed 1–2 mm caps exceed this upper bound by 5–10 times. They are close to the 0.7 mm of the subacromial bursa, the body's largest, which is visible when normal; the elbow bursae are not.
- The value is below the model's resolution: P10's overlap tolerance is 0.4 mm and its reach 2 mm. **For the model, the healthy bursa gap is zero.**

## 3. Fluid, viscosity, lubricin and friction

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| HA in normal synovial fluid | 2.66 ± 2.05 mg/ml (0.44–10.13) | 33 cadaveric donors (60 ± 14 y, 51.5 % F), knees, within 4 h of death; about 1 ml per knee | partial | `yamaura2026` |
| PRG4 (lubricin) | 251 ± 32 µg/ml (184–303) | same | partial | `yamaura2026` |
| HA molecular weight | 7.0 × 10⁶ in normal fluid (5 recently deceased people); 4.8–5.0 × 10⁶ in arthropathies | gel chromatography | abstract | `dahl1985` |
| Normal synovial fluid rheology | zero-shear viscosity **6–60 Pa·s**; strong shear thinning; shear modulus G 1–5 Pa; longest relaxation times 2–5 s, falling to 0.01–0.05 s at high rate; shear rate 10⁻³–10³ s⁻¹ | healthy donors (n not in the abstract) | abstract | `rainer1985` |
| Same group | about 40 Pa·s, relaxation 5–10 s | (search summary of the 1982 paper; not read) | record | `ribitsch1982` |
| Rheology deterioration in disease | η₀, G′ and the critical shear rate fall; HA backbone ≥ 10⁷ g/mol needed | review | abstract | `schurz1987` |
| Bursal fluid | no rheology found; olecranon HA content above | — | — | — |
| Synovium friction | **0.042 ± 0.024** (human), 0.032 ± 0.018 (bovine), equilibrium, on glass in PBS at 50 kPa, 1 mm/s, ±2.5 mm, 1 h. Proteoglycan depletion raised it to 0.14 ± 0.053 (human); IL-1 lowered it | human knee synovium, 5 male donors, 29.0 ± 4.9 y; juvenile bovine | partial (methods and results) | `gangi2024` |
| Tendon–pulley friction | 0.016 ± 0.005 (range 0.008–0.023) | canine FDP–A2 | partial | `uchiyama2008` |
| Tendon–pulley friction, human | method only in the abstract; force 0.02–0.3 N (as quoted by `uchiyama2008`) | 9 index digits | abstract | `uchiyama1995` |
| Cartilage, whole joint | 0.0008–0.006 | human shoulders | via R3 | `jones2015` |
| SF in a resin-on-steel tester | 0.63 static, 0.48 dynamic | `yamaura2026`'s device; not a tissue pair. **Not a model input** | partial | `yamaura2026` |

**Computed here.**

1. **Viscous shear in a bursa film.**
   - At 0.06 m/s (R13c's curl slip rate) across a 10–30 µm film the shear rate is 2000–6000 s⁻¹. Healthy synovial fluid has thinned there to about 0.01–0.1 Pa·s (`rainer1985`'s curve at 10³ s⁻¹ **(judgement from the abstract's master-curve description)**).
   - τ = η v / h is then 20–600 Pa. Over a few cm² that is under 0.2 N.
   - Bursal fluid is probably thinner still, because the olecranon bursa holds little HA. So the viscous term is negligible against muscle forces, as R13c found for fascia.
2. **Friction shear.** At the biceps tendon's 23.3 kPa, μ = 0.016–0.042 gives 0.4–1.0 kPa. Over a contact of about 1 cm² (assumed) that is under 0.1 N, against a biceps of about 260 N (R13c).
3. **Composite friction coefficient (judgement).** For synovium-lined walls in boundary lubrication: **μ ≈ 0.03 (range 0.01–0.1)**. The lower end is the tendon pulley; the middle is synovium on glass; the upper end is synovium stripped of proteoglycan, standing in for inflamed or scarred walls.

## 4. How separation changes with motion and pressure

### 4.1 Squeeze film: why collapsed walls cannot open quickly (computed here)

For two parallel circular walls of radius R and gap h, with a viscous film between them and the fluid drawn in from the rim, Reynolds' equation gives the force needed to separate them at speed ḣ:

```text
F = 3 π η R⁴ ḣ / (2 h³)
```

| R | h | η | F at ḣ = 1 mm/s | Ambient pressure × area (largest suction before cavitation) |
|---|---|---|---|---|
| 10 mm | 10 µm | 0.01 Pa·s | 471 N | 31 N |
| 10 mm | 30 µm | 0.01 Pa·s | 17.45 N (printed 18 N until R25b's correction) | 31 N |
| 10 mm | 30 µm | 1 Pa·s | 1750 N | 31 N |
| 5 mm | 30 µm | 0.01 Pa·s | 1.1 N | 7.9 N |
| 10 mm | 100 µm | 0.01 Pa·s | 0.47 N | 31 N |

**Reading.**
- A closed bursa has no rim to draw fluid from: it can open in one place only by closing in another, which makes opening harder still.
- With films of tens of microns, the force to open quickly at the scale of a bursa exceeds what suction can hold before the fluid cavitates. Opening is therefore limited either by the film (slow) or by cavitation (a pathological "crack").
- Physiological pressure starts below atmospheric (`knox1988`, −275 Pa in the rabbit elbow).
- **So the healthy normal law is bilateral on movement timescales, with a tensile limit p_cav ≈ 100 kPa.** It is not a gap cap **(derived)**.

### 4.2 By space

| Space | Motion | What changes | Measured | Source |
|---|---|---|---|---|
| Olecranon (subcutaneous) | flexion | skin slides over the olecranon; walls stay in contact; skin is stretched and pressed on the bone at full flexion and in leaning | skin slip 19–79 mm (over the elbow axis) | `choi2023` |
| Bicipitoradial | pronation | tendon winds round the radius; space at the tuberosity halves (cadaver) or falls to 4.6 ± 1.3 mm at 90° radial rotation (living); tendon pressure rises to about 23 kPa at 60° pronation, 90° flexion | as listed | `seiler1995`, `matsuki2020`, `rausch2020press` |
| Bicipitoradial | supination | wrap undoes; tendon leaves the anterior radius; soft tissue fills in | qualitative | `tamborrini2020`, `bhatia2021` |
| Triceps subtendinous | flexion | tendon bends over the olecranon tip | none | — |
| Joint recesses | flexion | posterior recess and pad: fluid gathers posteriorly; lowest pressure at 70–80°; fluid goes anterior as the volume grows | as listed | `demaeseneer1998`, `odriscoll1990`, `gallay1993` |
| Joint recesses | extension | anterior pad pressed into its fossa; posterior pad displaced superiorly by the olecranon; posterior pad moves into the fossa, then proximally | as listed | `demaeseneer1998`, `kato2025` |

**A disagreement to note.**
- `gray1918` (p. 322) has the triceps pressing the posterior pad into the olecranon fossa during *flexion*.
- `demaeseneer1998` (cadavers) and `kato2025` (40 living adults) have the olecranon displacing it in *extension*, with the pad entering the fossa early in extension.
- The living-subject data should be preferred **(judgement)**.

## 5. Normal against pathological thresholds

| Space | Normal | Pathological | Source |
|---|---|---|---|
| Olecranon bursa | not visible; no free fluid | visible effusion with a thickened wall; volumes towards the 0.1–9.5 ml capacities | `draghi2007us`, `canoso1983`, `chen1987` |
| Bicipitoradial bursa | not visible | anechoic fluid around the tendon; up to 4 ml (cadaver capacity); 2.4–3.9 cm masses compressing the radial nerve | `tamborrini2020`, `skaf1999`, `draghi2012` |
| Bicipitoradial space | 10.0 mm (MRI), 4.6 ± 1.3 mm minimum in living pronation | 8.2 mm with partial tears; tendon thickening of 2–3 mm makes the space inadequate | `boyle2022`, `matsuki2020`, `bhatia2017` |
| Joint fluid | none in 61.5 % of adults; 2.2 ± 0.8 mm where present; upper limit 3.5 mm | above 3.5 mm in a recess; a radiographic fat-pad sign at 5–10 ml | `wang2018qims`, `demaeseneer1998` |
| Capsule | 14–36 ml to rupture | stiff elbow 6 ± 3 ml, with 15 % of normal compliance | `gallay1993`, `vandenbroek2017`, `odriscoll1990` |
| Subacromial bursa (analogue) | 0.6–0.7 mm | 1.0 mm in impingement | `daghir2012`, `kim2016sasd` |

## 6. Recommended mechanical representation

The laws are named as in R13c section 7: S = tied-normal sliding with tangential law T0 (frictionless) or T1 (saturating); C = unilateral contact; SB = bounded separation. P10's names are given where they exist.

| # (R13c) | Space and pair | Law | Normal | Tangential | Parameters (healthy) | Brackets | Basis |
|---|---|---|---|---|---|---|---|
| 18 | **Skin and subcutaneous tissue over the olecranon (subcutaneous bursa)** | **S, T0** (`Sliding(Tangential::Free)`) | tied: g = g₀ ≈ 0 (bilateral) | frictionless | g₀ = 0 (healthy gap ≤ 0.2 mm, section 2); slip up to tens of mm | (a) Coulomb μ = 0.03 (0.01–0.1), regularised; (b) tensile cutoff p_cav = 100 kPa; (c) for a child under 7, **bonded** (no bursa, `chen1987`) | sections 1.1, 2, 3, 4.1 |
| 9 | **Triceps tendon over the olecranon tip (subtendinous bursa)** | **S, T0** over the few mm proximal to the insertion; bonded over the footprint | tied, g₀ = 0 | frictionless | patch: the tendon's deep surface between the tip and the insertion **(judgement; no dimensions found)** | C (unilateral) instead of S, to test whether the tendon lifts off the tip in extension | section 1.3 |
| 10 | **Biceps tendon on the radial tuberosity, ulna and supinator (bicipitoradial bursa)** | **C**, frictionless (as today) | unilateral | frictionless | none beyond geometry; the filler body (R13c 6.4) around the tendon's extrabursal side fills the space left as it unwinds | Coulomb μ = 0.03 | section 1.2 |
| 20 | **Cartilage against cartilage (joint cavity)** | **C** as now (R3, R8) | unilateral | frictionless | μ 0.001–0.006 if friction is added (`jones2015`) | none for the curl | R3, R8 |
| — | **Joint recesses and fat pads** | filler or fat body (R9 constants) occupying the fossae; no fluid body | — | — | — | — | section 1.4 |
| new | **Pathology option: bursitis or effusion** | **SB as a volume-constrained gap** | unilateral (g ≥ 0) with ∫g dA = V_fluid | frictionless | V_fluid from 0.1 ml (young olecranon) to 3.5 ml (older olecranon) or 4 ml (bicipitoradial); joint 1–36 ml with capsule compliance 1.3–2.2 ml/kPa (secant) | — | sections 1, 5 |

**Why this is better founded than the 1–2 mm caps.**
- **Measured:** no gap is visible in health.
- **Physical:** the squeeze-film and cavitation argument.
- **Practical:** S, T0 already exists (P10), so the bursae need no new law and no active set. Only the biceps tendon keeps unilateral contact, and that contact is genuine.

**What the SB-as-volume law would be, if wanted later (judgement).**
- Energy: ½ k A (min(g, 0))² per point, plus a multiplier λ on ∑ g_i A_i − V.
- λ is then the bursa's fluid pressure: one scalar per bursa, compared directly with the measured intra-articular and intrabursal pressures.
- It is the classical treatment of a hydrostatic fluid-filled cavity, one degree of freedom per cavity.
- With V → 0 and the walls in contact it reduces to unilateral contact. With a cavitation cap on −λ it reproduces the bilateral S law up to the cap. So it brackets both.

**Parameters still unmeasured, and how to derive them (derived).**
- **The subtendinous bursa's patch.** Take it from the atlas: the triceps tendon's deep surface within 10 mm of the olecranon tip (a judgement placeholder). Check that the computed tendon slip over the tip at 0–140° stays within that patch.
- **The olecranon bursa's area.** Run the S, T0 skin model through full flexion. Take the area as the region of olecranon skin whose slip exceeds the slip of the surrounding skin by more than about 5 mm (where a gliding layer is needed). Compare it with `canoso1983`'s threefold ratio to the retrocalcaneal bursa.

## 7. Validation tests

| Test | Mark | Source | Notes |
|---|---|---|---|
| **No void at any bursa through the full arc** | largest gap at each S point under 0.2 mm (the healthy bound) for 0–140° flexion and full rotation | section 2 | needs the gap-free shared surfaces of R13c 6.4 (P10's failure was rest gaps) |
| **Biceps tendon clearance in pronation** | closest tuberosity–ulna distance about 4.6 ± 1.3 mm at 90° radial rotation, rising towards full pronation; tendon not penetrated, clearance under 1 mm | `matsuki2020` (abstract; full text needed for the curve) | needs the distal biceps tendon as its own body (R12b, R13a) |
| **Space halves from supination to pronation** | radioulnar distance at the tuberosity falls about 45–50 % | `seiler1995`, `bhatia2017` | geometry check of the bone model with rotation |
| **Pressure on the tendon** | peak about 23 kPa at 60° pronation and 90° flexion; similar at 0°, 45° and 90° flexion | `rausch2020press` (SD 53.5 kPa: order of magnitude only) | passive, cadaveric |
| **Skin slip over the olecranon** | 19, 34, 51 and 79 mm at a quarter to full flexion; compare S, T0 against bonded | `choi2023` | the subcutaneous bursa's job |
| **Joint fluid redistribution (if a fluid body is ever added)** | posterior first in flexion; anterior pad into its fossa in extension | `demaeseneer1998` | not needed for the curl |
| **Friction sensitivity** | joint moment and muscle forces change by < 1 % between T0 and μ = 0.1 | computed here, section 3 | if not, the model has an unexpected pressure concentration |

## 8. Proposed measurement rows

For a new table `reference/measurements/k_multi_elbow_bursae_synovial_r14e.csv` with the header of `k_multi_bursae_fat_pads_retinacula_r10a.csv`. Columns: quantity, group, value, unit, spread, spread_type, n, condition, locator, read_depth, note, source_id.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
olecranon bursa injection volume right 50-80 y,"olecranon bursa, human cadaver",3540,ul,663-9500,range (both sides pooled),24,"cadavers 50-80 y, sex not stated, stillbirths/traffic deaths without elbow trauma; methylene blue by Hamilton syringe, mean of 3 readings, error +/-1%",Table 1 and Results,full,"left 2920 ul; capacity under injection, not resting fluid",chen1987
olecranon bursa injection volume right 15-20 y,"olecranon bursa, human cadaver",99.7,ul,3-450,range,5,"cadavers 15-20 y, method as above",Table 1 and Results,full,left 82.0 ul,chen1987
olecranon bursa injection volume right 10-15 y,"olecranon bursa, human cadaver",9.8,ul,3-580,range,5,"cadavers 10-15 y, method as above",Table 1 and Results,full,left 1.0 ul,chen1987
olecranon bursa presence by age,"olecranon bursa, human cadaver",absent under 7 y; minute and unilateral in 4 of 6 at 7-10 y; present in all from 10 y,qualitative,,,63,"63 cadavers, both elbows",Results,full,right larger in all groups above 10 y,chen1987
olecranon bursa free fluid at rest,"olecranon bursa, human cadaver",none,qualitative,,,4,"unfixed cadavers without joint disease (age and sex not in the abstract)",Abstract,abstract,retrocalcaneal bursa always had viscous fluid,canoso1983
olecranon bursa hyaluronate in washings,"olecranon bursa, human cadaver",53,nmol hexosamine,35-72,range,4,as above,Abstract,abstract,about 21 ug HA computed at 401 g/mol per hexosamine; surface about 3x retrocalcaneal,canoso1983
elbow joint fluid detection rate,"elbow joint recesses (radial, coronoid, annular, posterior), healthy adults",38.5,%,33.0-44.0,95% CI,304 elbows (152 subjects),"152 asymptomatic adults (71 M, 81 F; 48.0 +/- 14.1 y, 20-75 y), Chinese; 9-12 MHz linear probe; ventral scans in full extension, dorsal at 90 deg flexion",Table S1,full,117 of 304 elbows,wang2018qims
elbow joint fluid thickness where present,"elbow joint recesses, healthy adults",2.2,mm,0.8,SD,117 elbows,as above,Table 2,full,95% upper limit (mean + 1.64 SD) 3.5 mm,wang2018qims
subacromial-subdeltoid bursa fluid thickness where present,"subacromial-subdeltoid bursa, healthy adults",1.5,mm,1.0,SD,35 bursae,as above,Table 2 and Table S1,full,detected in 11.5% (35 of 304); upper limit 3.1 mm; analogue only,wang2018qims
bicipitoradial space minimum distance in active pronation,"proximal radioulnar space at the bicipital tuberosity, healthy living",4.6,mm,1.3,SD,10 forearms,"5 healthy men, 34-46 y (mean 37); fluoroscopy with CT bone-model registration; active maximum supination to maximum pronation; minimum at 90 deg radial rotation",Abstract,abstract,clearance between space and distal biceps tendon < 1 mm,matsuki2020
radioulnar distance at the radial tuberosity in neutral rotation,"proximal forearm, cadaver",8.8,mm,4.0,SD,166 imprints (84 specimens),"silicone imprints in neutral and pronation, 3 mm slices",Abstract,abstract,7.8 +/- 3.9 mm in pronation; volume not reduced significantly,rausch2020rud
radioulnar space on MRI in normal elbows,"proximal forearm, living",10.0,mm,,,30,"30 elbows without pathology, 3 T MRI, retrospective",Abstract,abstract,8.2 mm in 26 elbows with partial distal biceps tears; tuberosity thickness 3.7 vs 5.5 mm,boyle2022
pressure on distal biceps tendon at the radial tuberosity,"distal biceps tendon, cadaver",23.3,kPa,53.5,SD,12 arms,"frozen arms from 5 F and 6 M donors; pressure transducer at the tuberosity; 60 deg pronation, 90 deg flexion (highest)",Abstract,abstract,intact tendon; similar across flexion angles,rausch2020press
distal biceps tendon thickness at insertion,"distal biceps tendon, cadaver",2.9-6.1,mm,,range,11,fresh-frozen elbows,Abstract,abstract,length 92 mm mean,bhatia2017
elbow joint capacity,"elbow joint, cadaver",23,ml,4,SD,13,thawed fresh-frozen elbows,Abstract,abstract,capsule rupture 80 +/- 42 mmHg; minimum pressure at 80 deg flexion,odriscoll1990
elbow joint capacity (normal side),"elbow joint, living patients",14,ml,2,SD,10,"normal elbows of 11 patients before contracture surgery",Abstract,abstract,stiff elbows 6 +/- 3 ml with 15% of normal compliance; minimum pressure at 70 deg,gallay1993
elbow joint capacity at arthroscopy,"elbow joint, living patients",35.8,ml,,,30,"arthroscopy patients, mean 43.8 y, mixed pathology",Abstract,abstract,maximal 40.5 ml at 557.5 mmHg,vandenbroek2017
elbow joint fluid detectable by ultrasound,"elbow joint, cadaver",1-3,ml,,range,3,"saline 1-15 ml injected; posterior, elbow flexed",Abstract,abstract,MRI detects 1 ml in any position; radiographic fat-pad sign at 5-10 ml,demaeseneer1998
synovial fluid pressure at rest,"elbow joint, rabbit",-2.8,cmH2O,0.4,SEM (as printed +/-),not in abstract,rabbits,Abstract,abstract,knee -5.7 cmH2O; knee mean film 30 um,knox1988
synovium friction coefficient (equilibrium),"knee synovium on glass, human",0.042,1,0.024,SD,8 explants (5 donors),"male cadaveric knees, 29.0 +/- 4.9 y; PBS bath; 50 kPa; 1 mm/s; +/-2.5 mm; 1 h; last 100 cycles",Results,partial,proteoglycan-depleted 0.14 +/- 0.053; IL-1beta 0.036 +/- 0.011,gangi2024
tendon-pulley friction coefficient,"canine FDP tendon in A2 pulley",0.016,1,0.005,SD,not read,in vitro canine,Abstract and Experiment 4,partial,range 0.008-0.023,uchiyama2008
synovial fluid zero-shear viscosity,"normal human synovial fluid",6-60,Pa s,,range,not in abstract,"healthy donors; shear rate 1e-3 to 1e3 1/s",Abstract,abstract,G 1-5 Pa; longest relaxation 2-5 s,rainer1985
synovial fluid hyaluronic acid,"normal human knee synovial fluid",2.66,mg/ml,2.05,SD,33 donors (40 samples),"cadavers 60 +/- 14 y, 51.5% F, within 4 h of death",Results,partial,PRG4 251 +/- 32 ug/ml; no age or sex effect,yamaura2026
```

## 9. Known, unknown and access

| Known well enough to use | Known only as a bound or analogue | Unknown |
|---|---|---|
| Healthy elbow bursae have no visible gap; olecranon bursa capacity by age; bicipitoradial distended capacity and extent; joint capacity, rupture pressure and resting position; healthy joint fluid prevalence and thickness; tendon clearance in pronation | rest gap (≤ 0.2 mm, film ~30 µm in the rabbit); friction (synovium on glass, canine tendon); viscosity (joint fluid, not bursal fluid); resting suction (rabbit) | anything on the subtendinous triceps bursa; any bursa's area at rest, wall thickness, resting fluid volume in a living adult, fluid rheology or friction; elbow fluid mass in a human |

## 10. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| A bursa is a collapsed sac | A synovial space is a potential space: its walls touch, and its capacity is a pathology bound, not a gap. Read the 4 ml correctly | the tissue-interface chapter (R13c "Joined, gliding or free to part") |
| Why wet surfaces stick: squeeze films and suction | Reynolds' squeeze-film force grows as R⁴/h³; a closed sac can open only by cavitation or slow inflow, so a sliding interface can be bilateral without any glue | viscosity (R13c section 2.2); pressure |
| Friction in boundary lubrication | Coulomb friction μp, with the measured μ for synovium, tendon and cartilage; why it is negligible at elbow pressures (μp ≪ muscle stress) | contact chapter |
| A tendon that winds on and off a bone | The biceps tendon's wrap round the radius as unilateral contact; clearance under 1 mm in pronation; why a bursa is where it is | moment arms; R12b tendon wrapping |
| Volume-constrained cavities | One pressure multiplier per cavity; joint effusion and bursitis as the same law; capsule compliance from pressure–volume curves | constraints and Lagrange multipliers (solver chapters) |

## 11. Proposed labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| Pulling two wet plates apart | Sets R, h, η and the pulling speed; watches force against gap, with a cavitation line at ambient pressure | Collapsed walls resist opening far more than suction can hold, so they behave as bilateral at speed | closed-form; a 1-D Reynolds solve of about 100 cells for non-parallel walls; trivial |
| Three ways to model a bursa | 2-D skin strip sliding over a curved olecranon through flexion with (a) unilateral contact, (b) a 2 mm cap, (c) tied normal; a void meter and a slip meter | (a) and (b) open voids the anatomy does not have; (c) slides without opening, as measured | 2-D strip of about 2,000 nodes, Newton; well within WASM |
| Biceps tendon round the radius | Rotates a 2-D cross-section of radius, ulna and tendon from supination to pronation; reads clearance and contact pressure | Clearance falls to under 1 mm; pressure in the tens of kPa; compared with `matsuki2020` and `rausch2020press` | 2-D, about 5,000 elements; small |
| Effusion in a capsule | Adds fluid to a 2-D capsule with a sigmoid pressure–volume law; watches the fat pads move and the pressure rise to rupture | The joint's resting position, the fat-pad sign at 5–10 ml, rupture at about 80 mmHg | lumped plus 2-D, trivial |

## 12. Proposed Lean statements

| Statement | Can it be proved honestly? |
|---|---|
| For a nonnegative gap field g with ∫_S g dA = V on the bursa S, the mean gap over any sub-region of area a is at most V/a. So a fixed fluid volume bounds every local separation | yes (a one-line integral inequality; finite-sum version for quadrature points) |
| For the axisymmetric Reynolds equation with p = 0 at r = R, the pressure is p(r) = 3ηḣ(R² − r²)/h³ (with sign by convention) and the force is 3πηR⁴ḣ/(2h³) | yes (polynomial ODE and integral; Mathlib calculus) |
| The regularised Coulomb traction τ = μ p v/√(|v|² + ε²) dissipates: τ·v ≥ 0 for p ≥ 0 | yes |
| The volume-constrained SB energy (penalty on min(g, 0)² plus a linear constraint) is convex in the gaps, so its minimiser is unique up to rigid sliding | yes for the finite-dimensional, linearised-gap form |
| That the healthy bursa gap is under 0.2 mm, that μ ≈ 0.03, or that the tendon clears the ulna by under 1 mm | no: these are measurements and must be tested (section 7) |
| That the S, T0 law gives the measured skin slip over the olecranon | no: simulation against `choi2023` |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| O'Driscoll SW, Morrey BF, An KN (1990). Intraarticular pressure and capacity of the elbow. Arthroscopy 6(2):100–103 | 10.1016/0749-8063(90)90007-z | the pressure–volume and pressure–angle curves (compliance; rest at 80°) | library (Elsevier) |
| Gallay SH, Richards RR, O'Driscoll SW (1993). Intraarticular capacity and compliance of stiff and normal elbows. Arthroscopy 9(1):9–13 | 10.1016/s0749-8063(05)80336-6 | normal capsular compliance values (slope of P–V) | library (Elsevier) |
| Matsuki K et al. (2020). Three-dimensional measurement of proximal radioulnar space during active forearm pronation. J Biomech 113:110120 | 10.1016/j.jbiomech.2020.110120 | the distance at each 30° of rotation (validation curve); the tendon-clearance method | library or the authors |
| Rausch V et al. (2020). Pressure distribution to the distal biceps tendon at the radial tuberosity. J Hand Surg Am 45(8):776.e1–e9 | 10.1016/j.jhsa.2020.01.006 | pressures, contact areas and forces by angle (validation table) | library (Elsevier) |
| Skaf AY et al. (1999). Bicipitoradial bursitis. Radiology 212(1):111–116 | 10.1148/radiology.212.1.r99jl49111 | axes of the 1.8 × 2.5 cm; volumes in supination against pronation; patients' bursa sizes | library (RSNA) |
| Floemer F et al. (2004). MRI characteristics of olecranon bursitis. AJR 183(1):29–34 | 10.2214/ajr.183.1.1830029 | pathological bursa sizes | AJR (often free after 12 months; check) |
| Rainer F, Ribitsch V (1985). Z Rheumatol 44(3):114–119; Ribitsch V, Rainer F, Schurz J (1982). Rheologica Acta 21:81–89 | PubMed 4060903; 10.1007/BF01520708 | full flow curves of healthy synovial fluid (viscosity against shear rate) | library (Springer) |
| Uchiyama S et al. (1995). Method for the measurement of friction between tendon and pulley. J Orthop Res 13(1):83–89; Schweizer A et al. (2003). J Biomech 36:63–71 | 10.1002/jor.1100130113; 10.1016/S0021-9290(02)00242-7 | human tendon–pulley friction coefficient | library (Wiley, Elsevier) |
| Canoso JJ, Stack MT, Brandt KD (1983). Ann Rheum Dis 42(2):171–175 | 10.1136/ard.42.2.171; PMC1001094 (scanned PDF) | absolute bursal areas from plaster casts; cadaver details | free on PMC as a scan; needs reading by a person or OCR |
| Knox P, Levick JR, McDonald JN (1988). Q J Exp Physiol 73(1):33–45 | 10.1113/expphysiol.1988.sp003121 | rabbit elbow fluid mass and its film thickness | library (Wiley) |
| The cadaver study of a "distal pre-tricipital space" on the medial triceps insertion (seen only as a search summary; not traced) | — | the only lead on a deep triceps bursa | lead to trace |
| Bhatia DN et al. (2017). J Hand Surg Am 42(1):e15–e23 | 10.1016/j.jhsa.2016.11.004 | radioulnar space by level and rotation (table) | library (Elsevier) |

## Sources

New sources this round. Ids already in the registry and used above: `gray1918` (pp. 214, 219, 322, 443–445 read again this round in the Internet Archive text), `chen1987` (now read **full**; the registry says abstract), `skaf1999`, `seiler1995` (abstract read again), `bhatia2021` (abstract read again), `draghi2012` (abstract read again), `tamborrini2020`, `ivanoski2019` (elbow paragraphs read again), `kato2025`, `choi2023`, `francalancia2026`, `lee2016mra`, `jones2015`.

| Proposed id | Citation | DOI / URL | Licence (if known) | Read depth |
|---|---|---|---|---|
| `canoso1983` | Canoso JJ, Stack MT, Brandt KD (1983). Hyaluronic acid content of deep and subcutaneous bursae of man. Annals of the Rheumatic Diseases 42(2):171–175 | 10.1136/ard.42.2.171; PMC1001094 | free on PMC (scan) | abstract |
| `draghi2007us` | Draghi F, Danesino GM, de Gautard R, Bianchi S (2007). Ultrasound of the elbow: examination techniques and US appearance of the normal and pathologic joint. Journal of Ultrasound 10(2):76–84 | 10.1016/j.jus.2007.04.005; PMC3478702 | © Elsevier Masson Italy; free on PMC | full (read through a page-summary tool) |
| `wang2018qims` | Wang L, Xiang X, Tang Y, Yang Y, Qiu L (2018). Sonographic appearance of fluid in peripheral joints and bursae of healthy asymptomatic Chinese population. Quantitative Imaging in Medicine and Surgery 8(8):781–787 | 10.21037/qims.2018.09.10 | CC BY-NC-ND 4.0 | full (text, Tables 1, 2, S1) |
| `knox1988` | Knox P, Levick JR, McDonald JN (1988). Synovial fluid — its mass, macromolecular content and pressure in major limb joints of the rabbit. Quarterly Journal of Experimental Physiology 73(1):33–45 | 10.1113/expphysiol.1988.sp003121 | closed | abstract |
| `knight1982` | Knight AD, Levick JR (1982). Pressure-volume relationships above and below atmospheric pressure in the synovial cavity of the rabbit knee. Journal of Physiology 328:403–420 | 10.1113/jphysiol.1982.sp014273 | free (J Physiol archive) | abstract |
| `odriscoll1990` | O'Driscoll SW, Morrey BF, An KN (1990). Intraarticular pressure and capacity of the elbow. Arthroscopy 6(2):100–103 | 10.1016/0749-8063(90)90007-z | closed | abstract |
| `gallay1993` | Gallay SH, Richards RR, O'Driscoll SW (1993). Intraarticular capacity and compliance of stiff and normal elbows. Arthroscopy 9(1):9–13 | 10.1016/s0749-8063(05)80336-6 | closed | abstract |
| `vandenbroek2017` | Van Den Broek M, Van Riet R (2017). Intra-articular capacity of the elbow joint. Clinical Anatomy 30(6):795–798 | 10.1002/ca.22915 | closed | abstract |
| `demaeseneer1998` | De Maeseneer M, Jacobson JA, Jaovisidha S, Lenchik L, Ryu KN, Trudell DR, Resnick D (1998). Elbow effusions: distribution of joint fluid with flexion and extension and imaging implications. Investigative Radiology 33(2):117–125 | 10.1097/00004424-199802000-00010 | closed | abstract |
| `husarik2010` | Husarik DB, Saupe N, Pfirrmann CWA, Jost B, Hodler J, Zanetti M (2010). Ligaments and plicae of the elbow: normal MR imaging variability in 60 asymptomatic subjects. Radiology 257(1):185–194 | 10.1148/radiol.10092163 | closed | abstract |
| `matsuki2020` | Matsuki K, Sugaya H, Takahashi N, Tokai M, Ueda Y, Hoshika S, Hamada H, Banks SA (2020). Three-dimensional measurement of proximal radioulnar space during active forearm pronation. Journal of Biomechanics 113:110120 | 10.1016/j.jbiomech.2020.110120 | closed | abstract |
| `rausch2020press` | Rausch V, Kahmann SL, Baltschun C, Staat M, Müller LP, Wegmann K (2020). Pressure distribution to the distal biceps tendon at the radial tuberosity: a biomechanical study. Journal of Hand Surgery (Am) 45(8):776.e1–776.e9 | 10.1016/j.jhsa.2020.01.006 | closed | abstract |
| `rausch2020rud` | Rausch V, Krieter JP, Leschinger T, Hackl M, Scaal M, Müller LP, Wegmann K (2020). The radioulnar distance at the level of the radial tuberosity. Clinical Anatomy 33(5):661–666 | 10.1002/ca.23483 | open access (© the authors; licence not checked) | abstract |
| `bhatia2017` | Bhatia DN, Kandhari V, DasGupta B (2017). Cadaveric study of insertional anatomy of distal biceps tendon and its relationship to the dynamic proximal radioulnar space. Journal of Hand Surgery (Am) 42(1):e15–e23 | 10.1016/j.jhsa.2016.11.004 | closed | abstract |
| `boyle2022` | Boyle AB, George CM, MacLean SBM (2022). Anatomic factors associated with partial distal biceps tendon tears: a comparative control study. Journal of Shoulder and Elbow Surgery 31(6):1224–1230 | 10.1016/j.jse.2022.01.149 | closed | abstract |
| `blankstein2006` | Blankstein A, Ganel A, Givon U, Mirovski Y, Chechick A (2006). Ultrasonographic findings in patients with olecranon bursitis. Ultraschall in der Medizin 27(6):568–571 | 10.1055/s-2006-926569 | closed | abstract |
| `floemer2004` | Floemer F, Morrison WB, Bongartz G, Ledermann HP (2004). MRI characteristics of olecranon bursitis. American Journal of Roentgenology 183(1):29–34 | 10.2214/ajr.183.1.1830029 | closed | abstract |
| `daghir2012` | Daghir AA, Sookur PA, Shah S, Watson M (2012). Dynamic ultrasound of the subacromial-subdeltoid bursa in patients with shoulder impingement: a comparison with normal volunteers. Skeletal Radiology 41(9):1047–1053 | 10.1007/s00256-011-1295-z | closed | abstract |
| `kim2016sasd` | Kim K, Kim HG, Song D, Yoon JY, Chung ME (2016). Ultrasound dimensions of the rotator cuff and other associated structures in Korean healthy adults. Journal of Korean Medical Science 31(9):1472–1478 | 10.3346/jkms.2016.31.9.1472; PMC4974191 | CC BY-NC 4.0 | partial (methods, Tables 2–4) |
| `smith2011synovium` | Smith MD (2011). The normal synovium. Open Rheumatology Journal 5:100–106 | 10.2174/1874312901105010100; PMC3263506 | CC BY-NC 3.0 | partial. Taken: 1–2 cell intima, no basement membrane, areolar subintima up to 5 mm, "superficial bursae may contain little or no hyaluronan-rich fluid". Its "20–40 mm" intima thickness is printed in mm and is presumably µm; not used |
| `yamaura2026` | Yamaura L, Corpuz JM, Mang J, Krawetz R (2026). Normal human synovial fluid exhibits stable hyaluronic acid and proteoglycan 4 levels across age and sex. Osteoarthritis and Cartilage Open 8(4):100864 | 10.1016/j.ocarto.2026.100864; PMC13562658 | CC BY-NC-ND 4.0 | partial (methods, results) |
| `dahl1985` | Dahl LB, Dahl IMS, Engström-Laurent A, Granath K (1985). Concentration and molecular weight of sodium hyaluronate in synovial fluid from patients with rheumatoid arthritis and other arthropathies. Annals of the Rheumatic Diseases 44(12):817–822 | 10.1136/ard.44.12.817; PMC1001790 | free on PMC | abstract |
| `rainer1985` | Rainer F, Ribitsch V (1985). Viskoelastische Eigenschaften normaler menschlicher Synovia und ihre Bedeutung für die Biomechanik. Zeitschrift für Rheumatologie 44(3):114–119 | PubMed 4060903 | closed | abstract (English) |
| `ribitsch1982` | Ribitsch V, Rainer F, Schurz J (1982). Rheologische Eigenschaften gesunder Synovialflüssigkeiten. Rheologica Acta 21:81–89 | 10.1007/BF01520708 | closed | record |
| `schurz1987` | Schurz J, Ribitsch V (1987). Rheology of synovial fluid. Biorheology 24(4):385–399 | 10.3233/bir-1987-24404 | closed | abstract |
| `gangi2024` | Gangi LR, Pagon AD, Pellicore MJ, Kroupa KR, Murphy LA, Ateshian GA, Hung CT (2024). Synovium friction properties are influenced by proteoglycan content. Journal of Biomechanics 174:112272 | 10.1016/j.jbiomech.2024.112272; PMC11825662 | NIH author manuscript (licence not stated) | partial (methods, results) |
| `uchiyama2008` | Uchiyama S, Amadio PC, Berglund LJ, An KN (2008). Analysis of the gliding pattern of the canine flexor digitorum profundus tendon through the A2 pulley. Journal of Biomechanics 41(6):1281–1288 | 10.1016/j.jbiomech.2008.01.011; PMC2390895 | NIH author manuscript | partial |
| `uchiyama1995` | Uchiyama S, Coert JH, Berglund L, Amadio PC, An KN (1995). Method for the measurement of friction between tendon and pulley. Journal of Orthopaedic Research 13(1):83–89 | 10.1002/jor.1100130113 | closed | abstract |
