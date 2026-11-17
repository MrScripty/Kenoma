# R14f: the tissues that fill the spaces between muscles, bones and skin in the upper arm and elbow

Research round R14, topic f. Written on 2026-11-17 by one delegated research task, at base commit `5f0b1479`.

**Why this was asked.** R13c section 6 recommended building one gap-free, overlap-free labelled volume of the arm, with every interface between two tissues a single shared surface. P10 then showed why it is needed: on the atlas's own surfaces the shared interfaces fail, because the atlas leaves gaps between muscles. The owner wrote: "the fillers between the muscles need to be the actual tissues that exist in real human anatomy… fat… membranes or other fibres". This round answers four questions:

1. Which real tissues fill those spaces, level by level, and how big are they?
2. What are their mechanical properties?
3. Which of them must be separate labels in the volume, and which can be lumped together?
4. Which data can the volume be built from (with licences), and how can each tissue be placed reproducibly?

**What was done.**
- Literature was searched through Europe PMC and the web, and read in full where it was open.
- One computation was run on the repository's own atlas meshes: the BodyParts3D release 4.0 right-arm muscles and bones were sliced at 14 levels, to measure the empty space a filler must occupy (section 1.2). The script, about 120 lines of pure Python, is in the session scratch directory and is not committed.
- Nothing else was built or changed. No code, book, plan, issue, ledger, specification or registry file was touched, and no cargo was run.
- This report extends R9 (`r9-fat.md`), R9b (`r9b-fat-layers.md`), R10a (`r10a-connective-tissue.md`), R13c (`r13c-tissue-interfaces.md`) and P10 (`p10-shared-interfaces.md`), and does not repeat their tables.

**Labels** (as in R10a and R13c):

| Label | Meaning |
|---|---|
| `full` | The methods and the parts the numbers come from were read. |
| `partial` | The named parts were read (for example the tables of an open full text). |
| `abstract` | Only the abstract was read. Its numbers are leads, not model inputs. |
| `record` | Only the bibliographic record or a search summary was checked. Nothing is taken from it except that the work exists. |
| "As quoted" | A number read in one paper and attributed by it to another. |
| "Computed here" | This round's arithmetic. |
| **(judgement)** | A reading of the evidence that no single source states. |
| **derived** | A value that no source gives, proposed to be obtained from simulation plus known values. |

Ids already in the registry are in `code font`. New sources carry a proposed id, listed in the Sources table at the end.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §1.3, atlas void against the real fillers | two to three times | 1.8–3.5 times | `tools/research/r14/r14f_arithmetic.py` |
| §1.3, muscle area at mid-arm | 37.8 cm² | 37.9 cm² (rounding) | `tools/research/r14/r14f_arithmetic.py` |

## Summary

1. **What really fills the spaces.** Inside the deep fascia of a healthy upper arm there is no void. Between and around the muscles there are four things:
   - thin sheets of loose areolar connective tissue (soft fibrous tissue holding water) on every muscle surface;
   - the two intermuscular septa;
   - the neurovascular bundles;
   - small amounts of intermuscular fat (fat beneath the deep fascia, between muscles): 2–5 % of the arm's fat (`gallagher2014`).

   Outside the fascia lie the subcutaneous fat and the skin. Large fat-filled spaces exist in only three places:
   - the axilla;
   - the cubital fossa (the hollow in front of the elbow);
   - the elbow's three fat pads, in the olecranon, coronoid and radial fossae.
2. **How much the atlas leaves empty (computed here).** The atlas surfaces were sliced, and the space inside the convex outline of the muscles and bones that they leave empty was measured:
   - 12–18 % along the mid-shaft of the humerus (7.3 cm² of 48 cm² at mid-arm);
   - 16 % just above the epicondyles;
   - 42 % at the elbow joint line;
   - 23–30 % in the proximal forearm;
   - 41 % at the axilla.

   At mid-arm the real tissues that would fill this space add up to only about 1.5–3 cm²: neurovascular bundles about 0.9 cm², septa about 0.4 cm², intermuscular fat 0.3–0.7 cm², and loose tissue. So more than half of the atlas's mid-arm gap is an artefact of its geometry, either of the convex outline or of muscles drawn apart, and no real tissue matches it. In the cubital fossa and at the fat pads the gap is real and should be filled with fat.
3. **Measured stiffness of the fillers.** Each value below is μ, the shear modulus (resistance to change of shape; muscle ground substance in the model is 5.2 kPa).

   | Filler | μ or modulus | Source |
   |---|---|---|
   | Subcutaneous and intermuscular fat, relaxed | about 0.4–0.5 kPa | R9b |
   | Loose areolar tissue | about 0.9 kPa (equilibrium) to 1.6 kPa (instantaneous) | rat, `iatridis2003` |
   | Nerve, squeezed sideways | Ogden μ 12.9 kPa (an Ogden law is a rubber-like law for large strain) | `main2011`, human cadaver |
   | Nerve, along its length | E about 9 MPa (E is the stretch modulus) | `stouthandel2020`, as quoted |
   | Brachial artery | Peterson modulus about 49 kPa (computed here from `bjarnegard2010`), i.e. a stiff, pressurised tube | `bjarnegard2010` |
   | Veins | collapse at near-zero pressure across the wall: a compressible space | — |
   | Knee fat pads (no elbow fat pad has been tested) | stiffer than subcutaneous fat; compression modulus 35–84 kPa at large strain in osteoarthritic tissue | `pettenuzzo2025` |
4. **Labels (judgement).** The volume needs these separate labels:
   - each muscle, bone and cartilage (as today);
   - deep fascia and septa, as sheets;
   - subcutaneous fat; skin;
   - a lumped **intermuscular filler** (loose tissue plus intermuscular fat, one material);
   - **neurovascular channels**, compressible;
   - the **elbow fat pads**, with the filler's law but their own label so their motion can be checked against `kato2025`.

   Lymphatics, periosteum, epimysium and the superficial fascia are lumped into their neighbours. Expected effect of the fillers on the curl's joint moments: well under 1 % (computed here). Their value is in removing voids, giving the shared surfaces something to bound, and providing interface tractions.
5. **Building it.** The atlas surfaces (CC BY 4.0) provide muscles and bones. Measured thickness tables (MULTIS, CC BY 4.0) provide fascia, fat and skin, placed by offsetting outward. BodyParts3D's own vessel meshes (CC BY 4.0, not yet downloaded) provide vessels. Measured landmark distances provide nerves. The atlas's leftover void provides the filler. Visible Human sections (NLM terms) and the 1911 public-domain Eycleshymer–Schoemaker atlas serve as cross-checks.

**Open questions for the owner:** see section 8.

## 1. Cross-sectional inventory by level

### 1.1 What occupies the space, level by level (anatomy)

Anatomy is from `gray1918` and the earlier rounds, with the measured sizes named. "Sub-F" means beneath the deep fascia.

| Level (atlas z) | Outside the fascia | Inside the fascia, between muscles and bone | Neurovascular contents (measured size) |
|---|---|---|---|
| **Axilla / proximal arm** (about 10 % of humeral length) | skin 1.0–1.9 mm; subcutaneous fat thickest here: MULTIS proximal anterior 7.1 mm, posterior 8.8 mm (men; women 10.3 and 16.8) (`neumann2018`) | axillary fat pad with lymph nodes (not in the model's arm); coracobrachialis and the biceps short head enclosed in loose tissue | axillary artery and vein, brachial plexus cords; musculocutaneous nerve 3.78 ± 1.25 mm² at the axilla, under 40 y; men 4.18, women 3.48 (`bae2021`, full) |
| **Proximal humerus** (25 %) | deltoid covered by brachial fascia; fat over the deltoid 4.7–5.9 mm with skin (`kowatari2023`, R9b) | subdeltoid bursa (a gliding interface); loose tissue between deltoid, triceps and biceps; the medial septum begins at the coracobrachialis insertion (`ferremartinez2023`) | brachial artery and paired brachial veins, median and ulnar nerves medially; radial nerve and profunda brachii artery (2.3 ± 0.5 mm, `vandepol2016`) entering the spiral groove |
| **Mid-humerus** (50 %) | skin; fat about 3–9 mm by side in young lean men, lateral thickest (MULTIS, R9b); superficial fascia 0.40–0.53 mm within it (`pirri2022`); deep fascia 0.60 mm anterior, 0.80 mm posterior (`pirri2021`) | flexor and extensor compartments split by the medial and lateral septa (lateral about 1.0 mm thick, `tubbs2009` abstract); loose areolar plane between biceps and brachialis, carrying the musculocutaneous nerve; intermuscular fat 2–5 % of arm fat (`gallagher2014`) | medial bundle in the groove along the medial septum: brachial artery (4.10 mm, `maruhashi2017`; proximal 5.5 ± 0.2 mm in young adults, wall IMT 0.40 mm, `bjarnegard2010`); two brachial veins; median nerve 8.3 mm²; ulnar nerve leaving through the medial septum; basilic vein piercing the deep fascia. Radial nerve 5.1 mm² in the spiral groove against the periosteum (`fisse2021`, `chen2014radial`) |
| **Distal humerus** (75–90 %) | fat thins anteriorly and posteriorly, thickens medially (MULTIS); cephalic and basilic veins in the fat | brachialis and medial triceps arise from bone and both septa (bonded); the radial nerve runs between brachialis and brachioradialis (lateral septum pierced about 10 cm above the elbow, `fleming2004`, `pirri2026`); the arcade of Struthers in 80 % (`patra2026`) | ulnar nerve behind the medial septum (5.9–6.6 mm²); median nerve and brachial artery medial to the biceps tendon |
| **Elbow** (epicondyle line to joint line) | over the olecranon: the subcutaneous olecranon bursa and thin, filmy skin retinacula (`francalancia2026`, R9b); cubital fossa veins: median cubital 4.4 mm across, 3.0 mm deep (`mukai2020`) | **cubital fossa**: fat and loose tissue around the biceps tendon, brachial artery and median nerve, roofed by the bicipital aponeurosis (`konschake2017`). **Fat pads** in the olecranon, coronoid and radial fossae (`mercer2007`). Bone-to-capsule distance at the floor of the olecranon fossa 1.9 mm (0–3.9 mm; textbook, as found by search, not read). Olecranon fossa to posterior capsule edge 8.9 ± 1.1 mm in supination and 9.6 ± 1.1 mm in pronation at 90° flexion, with a small muscle bundle (articularis cubiti / anconeus complex) over the capsule and fat pad, separated from triceps by loose tissue (`yamamoto2026`, 10 elbows) | ulnar nerve in the cubital tunnel (5.9 mm²; healthy shear-wave stiffness 33 kPa, `paluch2018`); radial nerve dividing in front of the lateral epicondyle |
| **Proximal forearm** (15–30 % of forearm length) | fat 2–3.5 mm, thickest centrally over the flexors (MULTIS) | antebrachial fascia 0.70–0.72 mm, with muscles arising from its deep surface (bonded); septa between the superficial and deep layers; FCU–FDS septum 0.35 mm (`choi2018`); the interosseous membrane (`FJ1476`); bicipitoradial bursa (`skaf1999`) | radial and ulnar arteries; median nerve between the heads of pronator teres (6.4 mm² in the forearm); posterior interosseous nerve through supinator; lymphatic collectors in the subcutaneous fat (`granoff2022`, abstract: three forearm channels draining mainly to the medial upper-arm channel) |

**Lymphatics.** The superficial collectors run in the subcutaneous fat, mainly along the volar forearm and the medial arm (`granoff2022`, abstract; `lahtinen2022`, abstract). A search summary gives about 0.4 mm diameter for forearm collectors measured at surgery; that source was not identified, so the number is not used. Even ten collectors of 0.5 mm make about 2 mm² (computed here), well under 0.1 % of a section. **They need no volume of their own (judgement).**

**Periosteum.** It is a two-layer sheath: a cellular cambium on the bone and an outer fibrous layer. Its thickness has been measured only in femora and tibiae of aged donors (`moore2014`, abstract; the numbers are in the closed full text), and not at all in the humerus. Every adult value seen in searches is a fraction of a millimetre. The interfaces are what matter: the fleshy origins of brachialis, the triceps heads and brachioradialis attach through it (R13c section 1.1), and the radial nerve lies on it in the spiral groove. **Lump it into bone, as part of a bonded interface (judgement).**

### 1.2 How much space the atlas leaves empty (computed here)

**Method.** The release 4.0 OBJ files in `models/atlas/bodyparts3d/original/release4.0_isa_obj99/` were used: the right humerus, radius and ulna, and the 32 right-arm muscle files whose ranges cross the levels (the deltoid parts, coracobrachialis, biceps, brachialis, triceps, brachioradialis and the forearm muscles).
- Each was cut by horizontal planes (atlas z, superior; the arm hangs in the anatomical position).
- Each section was rasterised at 0.25 mm.
- At each level the following were measured:
  - the area of each structure;
  - the union;
  - the overlap (area claimed twice);
  - the convex hull of all section points.
- The "void in hull" is the hull minus the union.

The convex hull stands in for the space inside the deep fascia. It is an upper bound: the fascia does not bridge every concavity. The humeral head centre is at z = 1314.7 mm and the epicondyles at about 1052 mm (`landmarks.json`), so the humerus is about 263 mm long between them.

| z (mm) | Level | Hull (cm²) | Hull perimeter (cm) | Muscle (cm²) | Bone (cm²) | Overlap (cm²) | Void in hull (cm²) | Void share |
|---|---|---|---|---|---|---|---|---|
| 1280 | axilla, about 13 % | 77.0 | 32.7 | 40.3 | 4.9 | 0.03 | 31.7 | 41 % |
| 1249 | proximal, 25 % | 51.6 | 26.3 | 33.4 | 4.0 | 0.26 | 14.5 | 28 % |
| 1220 | 36 % | 41.5 | 23.9 | 30.8 | 3.9 | 0.62 | 7.5 | 18 % |
| 1183 | mid-humerus, 50 % | 48.3 | 25.8 | 38.1 | 3.2 | 0.27 | 7.3 | 15 % |
| 1150 | 63 % | 47.3 | 25.2 | 39.0 | 2.9 | 0.25 | 5.7 | 12 % |
| 1117 | distal, 75 % | 37.6 | 22.6 | 31.6 | 2.9 | 0.54 | 3.7 | 10 % |
| 1100 | 82 % | 32.2 | 20.7 | 25.8 | 3.0 | 0.46 | 3.9 | 12 % |
| 1078 | supracondylar, 90 % | 27.6 | 19.3 | 19.6 | 3.9 | 0.35 | 4.4 | 16 % |
| 1065 | 95 % | 26.3 | 19.1 | 17.2 | 5.5 | 0.52 | 4.2 | 16 % |
| 1052 | epicondyle line | 28.5 | 20.2 | 14.9 | 9.5 | 0.59 | 4.7 | 17 % |
| 1035 | about the joint line | 34.0 | 22.0 | 16.1 | 4.3 | 0.66 | 14.4 | **42 %** |
| 1020 | radial neck | 39.1 | 23.4 | 22.4 | 6.1 | 0.47 | 11.1 | 28 % |
| 1000 | proximal forearm, about 15 % | 42.8 | 24.3 | 26.2 | 4.2 | 0.38 | 12.8 | 30 % |
| 966 | about 30 % | 40.2 | 23.5 | 28.1 | 3.0 | 0.14 | 9.2 | 23 % |

At mid-humerus (z 1183) the individual areas are:

| Structure | Area (cm²) |
|---|---|
| Triceps, lateral head | 9.8 |
| Triceps, long head | 9.7 |
| Biceps, long head | 7.5 |
| Biceps, short head | 6.4 |
| Humerus | 3.2 |
| Triceps, medial head | 2.4 |
| Brachialis | 2.0 |
| Coracobrachialis | 0.4 |

**Readings (judgement).**
- **The overlaps are small:** 0.03–0.66 cm² per level, about 1–2 % of the section.
- **The voids are not small, and only some of them are real.**
  - At the joint line (42 %), in the proximal forearm (23–30 %) and at the axilla (41 %), the atlas leaves out tissues that really fill large spaces:
    - the cubital fossa's fat and loose tissue;
    - the fat pads;
    - the joint capsule;
    - the biceps tendon region;
    - the axillary fat.
  - Along the shaft (10–18 %) the void is larger than the real fillers (section 1.3). Part of it is the hull bridging concavities. Part is the atlas drawing neighbouring muscles apart (P10 found 9 of 20 muscle pairs more than 2 mm apart at rest).
- **The atlas arm is muscular.** The biceps' two heads total 13.9 cm² at mid-arm, about twice the 7.2 cm² peak of `kobayashi2026`'s 21 untrained young adults (both sexes). The humerus is 3.2 cm², an equivalent diameter of 20.3 mm. The hull perimeter of 25.8 cm, plus fascia, fat and skin, makes a mid-arm circumference of about 29–30 cm (computed in section 1.3). The atlas subject's body data are not recorded here. **Owner note:** a filler built in the atlas's void inherits the atlas subject, not the composite young man.

### 1.3 An area budget at mid-arm for the composite young man (computed here)

**Inputs:**
- The atlas hull at z 1183 (48.3 cm², equivalent radius 3.92 cm) as the space inside the fascia.
- Deep fascia 0.70 mm (mean of `pirri2021`'s 0.60 anterior and 0.80 posterior).
- Subcutaneous fat 5.5 mm, the 12-site mean of MULTIS young lean men (R9b).
- Skin 1.3 mm (MULTIS 1.0–1.9 mm by side).
- Concentric rings, an approximation.

| Tissue | Area (cm²) | Share of the 68.5 cm² section | Basis |
|---|---|---|---|
| Skin | 3.8 | 5.5 % | ring 1.3 mm |
| Subcutaneous fat (superficial and deep layers, with the superficial fascia inside it) | 14.7 | 21.5 % | ring 5.5 mm; MULTIS's own section share is 22 % (R9b): consistent |
| of which the superficial fascia | about 1.2 | 1.8 % | 0.4–0.53 mm × about 27 cm (`pirri2022`) |
| Deep (brachial) fascia | 1.7 | 2.5 % | ring 0.70 mm |
| Muscle (atlas) | 37.8 | 55 % | atlas union less overlap |
| Humerus with periosteum | 3.2 | 4.7 % | atlas |
| Neurovascular bundles | about 0.9 | 1.3 % | R10a's budget: artery 13, basilic vein 20, two brachial veins 40 (assumed), median 8, ulnar 7 mm². The brachial-vein figure is uncertain: a preprint gives a median brachial vein diameter of 2.8 mm, i.e. 6 mm² each (lead, not used) |
| Radial nerve and profunda vessels (spiral groove) | about 0.1 | 0.2 % | 5.1 mm² nerve (`chen2014radial`); profunda artery 4 mm² (`vandepol2016`) |
| Musculocutaneous nerve (biceps–brachialis plane) | 0.04 | 0.06 % | 3.8 mm² at the axilla (`bae2021`); no mid-arm value found |
| Intermuscular septa | about 0.4 | 0.6 % | 2 septa × 1.5–2.5 cm across the space × 1.0 mm (`tubbs2009`, abstract); widths assumed |
| Intermuscular fat | 0.3–0.7 | 0.4–1 % | 2–5 % of the arm's fat (`gallagher2014`, older adults with diabetes; no young lean value) |
| Loose areolar layers on the muscle surfaces | 0.3–1.8 | 0.5–2.6 % | interface length about 35 cm (fascia ring 24 cm, biceps–brachialis 4, septa 5, triceps planes 3; measured on the hull and estimated) × 0.1–0.5 mm (R13c: tens of µm to a millimetre; the 0.35 mm ultrasound "epimysial fascia" of `pirri2021crural` as the upper reference) |
| **Real fillers inside the fascia, total** | **about 2.1–3.9** | **3–6 %** | sum of the four rows above with the neurovascular bundles |
| **Atlas void inside the hull** | **7.3** | 10.6 % | section 1.2 |

**Conclusion (judgement).** At mid-arm the atlas void is about two to three times the measured real fillers. If the whole void is filled with "filler", the model will contain 4–5 cm² per section of a tissue that does not exist, about 10 % of the subfascial space. There are two ways to correct it:
- **(a)** let the muscles take part of the void when the label volume is built (grow each muscle label into the void up to a measured fraction, by the nearest-surface rule of R13c 6.4). This is the anatomical choice: in a living arm the muscle bellies touch through thin loose layers.
- **(b)** accept the filler and its small mechanical effect (section 3.3).

(a) is recommended along the shaft, and filling as fat is recommended at the elbow and axilla, where the void is real.

### 1.4 Variation with sex, age and BMI

The fat side is well measured (R9, R9b). The rest is sparse:

| Tissue | Sex | Age | BMI / size | Source |
|---|---|---|---|---|
| Subcutaneous fat | women 1.5–2.5× men in the upper arm, 1.2–2.2× in the forearm | no effect once sex and BMI are known | +0.535 mm per kg/m² (upper arm), +0.190 (forearm) | MULTIS regression (R9b) |
| Skin | men slightly thicker | over-40s 17–33 % thinner dermis | — | `wang2023skin` (R10a) |
| Deep fascia | pooled; not resolved | not measured | not measured | `pirri2021` |
| Intermuscular fat | — | rises with age and adiposity (whole body) | did not fall with weight loss (arm) | `gallagher2014`; arm values in young lean adults not found (`ruan2007` closed) |
| Nerve cross-sections | men larger; musculocutaneous 4.18 against 3.48 mm² | age effect at a few sites only (median at the wrist, ulnar at the elbow, radial at the antecubital fossa) | correlates with height, weight and BMI | `bae2021` (107 Asian adults, 24–75 y), `fisse2021` |
| Brachial artery | — | proximal diameter 5.5 → 6.9 mm, IMT 0.40 → 0.65 mm, distensibility 40.7 → 10.1 ×10⁻³/kPa from young to elderly; little change distally | — | `bjarnegard2010` (abstract, 60 healthy, 21–86 y) |
| Compliance of the brachial artery | higher in men | falls with age | — | `bjarnegard2003` (abstract, 136 healthy, 9–82 y) |
| Fat pads (elbow) | anterior fat pad on radiographs: no sex difference; adults differ from minors | — | — | `zou2014` (record only; Chinese, about 3.1–3.4 mm on lateral radiographs per a search summary; not used) |

## 2. Mechanical properties of the fillers

### 2.1 Table of measured values

μ is the shear modulus. For incompressible solids E = 3μ (computed here wherever converted).

| Filler | Mode | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|---|
| Subcutaneous fat | quasi-static, relaxed | μ 0.37–0.47 kPa; sensitivity range 0.1–3 kPa | human abdomen, 37 °C | full | `calvogallego2018`, `sommer2013fat` (R9b) |
| Subcutaneous fat | relaxation | Prony g about 0.6 at about 1 s and about 0.25 at about 50 s | human | full | `fontanella2022`, `calvogallego2018` (R9b) |
| Subcutaneous fat | in vivo, dynamic | \|G*\| 752 Pa at 50 Hz (buttock); μ 3.0 kPa at 90 Hz (thigh) | MRE | full | `hatt2023`, `chakouch2015` (R9b) |
| Superficial (membranous) fascia | tension | E 1.6–3.2 MPa (abdomen), 12.8–24.9 MPa (back); 37 % of stress kept at 300 s | human trunk | full (R9b) | `berardo2024` |
| Deep fascia | tension, along fibres | 56–192 MPa; matrix μ 0.21–1.36 MPa; HGO constants per donor | fascia lata, 4 donors 54–89 y; no arm test exists | full (R10a) | `bonaldi2023` |
| Loose areolar tissue | tension | E 2.75 kPa equilibrium, 4.77 kPa instantaneous; τ 3.8 s and 30 s; so μ 0.92–1.59 kPa (R13c, computed) | rat subcutis | abstract | `iatridis2003` |
| Loose areolar tissue, as an interface | lumped shear | 0.14–0.24 N/mm between rat muscles; saturating law k_t about 10⁶ Pa/m, τ_max about 300 Pa (R13c judgement) | rat | full | `bernabei2016` (R13c) |
| Intermuscular fat | any | **not measured anywhere found.** Use the subcutaneous values (judgement: same white adipose tissue, with fewer fibrous septa) | — | — | — |
| **Nerve, transverse compression** | compression across the nerve, under axial load; specimen-specific FE inverse fit, first-order Ogden | **median nerve μ = 12.9 kPa, α = 6.5**; flexor tendons μ 24.9–39.4 kPa, α 8.5–10.9; the nerve significantly more compliant than any tendon | 10 cadaver forearms (age, sex and preservation not in the abstract) | abstract | `main2011` |
| Nerve, longitudinal tension | linear-region Young's modulus | median nerve, fresh-frozen 9.20 ± 1.20 MPa, Thiel-embalmed 7.45 ± 3.40 MPa (not significantly different); 0.5 %/s | 9 donors (6 F, 3 M), 78 ± 17 y | as quoted in `orozco2021` (full, NSF accepted manuscript) | `stouthandel2020` |
| Nerve, longitudinal, dynamic | storage modulus 0.5–24 Hz | ulnar, proximal to the cubital tunnel 7.03–8.18 MPa, distal 8.85–10.19 MPa; loss modulus 0.46–0.81 MPa; stresses 0.05–0.27 MPa | 4 embalmed ulnar nerves | abstract | `barberio2019` |
| Nerve, failure | load, stress, strain | adult brachial plexus in vitro: failure force 69–807 N, stress 0.14–3.5 MPa, strain 19.6–58.8 % (review of 7 studies) | human cadaver | full (review) | `orozco2021` |
| Nerve, in situ vs in vitro | — | in vitro and in vivo properties of ulnar and median nerves differ, largely through in situ strain | 4 ulnar, 2 median; one in vivo ulnar | abstract (via `orozco2021`) | `ma2013nerve` |
| Nerve, in vivo shear-wave speed | longitudinal, along the nerve | median nerve, mid-forearm, relaxed posture: about 3.9 m/s (half of 7.85 ± 0.87 m/s when stretched); so μ = ρc² ≈ 15 kPa relaxed and about 62 kPa stretched (computed here, ρ 1000 kg/m³; along an anisotropic, tensioned structure, so not a transverse modulus) | 40 healthy, 31 ± 9 y, BMI 21.7; Aixplorer | full (CC BY) | `zhu2018swe` |
| Nerve, in vivo | longitudinal SWE "modulus" (machine E = 3ρc²) | ulnar nerve in healthy controls: mid-arm 33.18 ± 8.82 kPa, distal arm 33.32 ± 9.13, cubital tunnel 33.08 ± 10.13; so μ about 11 kPa (computed here); no difference between levels | 38 controls, 57 y, 35 F 3 M | full (CC BY) | `paluch2018` |
| Nerve sliding in its bed | excursion | median nerve up to 10.4 mm in 90° elbow extension | healthy, ultrasound | abstract | `dilley2003` (R13c proposed id) |
| Brachial artery, wall | distensibility (DC) and geometry | young: proximal diameter 5.5 ± 0.2 mm, IMT 0.40 ± 0.01 mm, DC 40.7 ± 2.2 ×10⁻³/kPa. So the Peterson modulus E_p = 2/DC ≈ 49 kPa, and with A/W ≈ 3.2 an incremental Young's modulus E_inc = 3(1 + A/W)/DC ≈ 0.31 MPa (computed here, Moens–Korteweg/Hughes form, assuming the wall is the IMT) | 60 healthy, 21–86 y, echo-tracking | abstract | `bjarnegard2010` |
| Brachial artery | incremental modulus against transmural pressure 0–100 mmHg; reproducible; smooth-muscle relaxation lowers E_inc | 8 healthy, 30 ± 3 y | abstract (curves only) | `bank1999` |
| Brachial artery with surrounding tissue | ultrasound strain 5 % (top) and 2 % (sides) at physiological pressure, 26 % and 18 % with external pressure equalised; models must include the surrounding tissue | 1 healthy subject | abstract (CC BY) | `park2010arterial` |
| Veins | compliant | basilic vein 5.1 ± 1.3 mm, +17 % under a cuff | full (R10a) | `mahler2011` |
| Fat pads (knee, as the analogue) | unconfined compression and shear | osteoarthritic infrapatellar fat pad final compression modulus 84.4 kPa, suprapatellar 35.5 kPa; equilibrium relative stiffness 0.13 and 0.11 | patients at knee replacement | abstract | `pettenuzzo2025` |
| Fat pads (knee) | indentation, visco-hyperelastic fit | osteoarthritic infrapatellar pad stiffer than subcutaneous, visceral and heel fat; not influenced by sex or BMI | patients | abstract | `fontanella2022ifp` |
| Heel fat pad | unconfined compression to 50 % | τ₁ 0.5 s; hyperelastic constants very small (C100 = C010 = 0.01 Pa, C200 = C020 = 0.1 Pa as printed); non-linear, viscoelastic | human | abstract | `milleryoung2002` |
| Periosteum | — | no human mechanical test found; thickness in aged femur and tibia (`moore2014`, abstract, numbers in full text) | — | abstract | `moore2014` |

### 2.2 Reading the numbers for a quasi-static arm (judgement)

- **Two classes by stiffness.**
  - **Soft fillers:** fat (μ about 0.5 kPa) and loose tissue (about 1 kPa) are 5–10 times softer than the model's muscle ground substance (5.23 kPa, `eby2015`).
  - **Stiff inclusions:** nerves across their axis (μ 12.9 kPa) are about 2.5 times stiffer than muscle ground substance. Along their axis they are a cable of E about 9 MPa that carries tension only when straightened.
  - A pressurised artery resists squeezing with a structural modulus of about 50 kPa (E_p). Squeezing it by 1 kPa more changes its diameter by about 2 % (ΔD/D = ΔP/E_p, computed here).
- **Volume.**
  - Fat, loose tissue and nerves can be treated as nearly incompressible (R9 section 2.2; less than 1 % fluid expressed in 50 % compression, `comley2012`).
  - **Veins cannot.** They empty when the pressure outside exceeds the venous pressure, of order 1 kPa (judgement; no arm-specific collapse pressure was found).
  - An artery can lose volume only by pushing blood along it, which is fast at the timescale of a curl. A near-incompressible label on a vessel region would therefore wrongly forbid neighbouring muscles from squeezing it.
  - The size is small: at mid-arm the veins are about 0.5–0.7 cm² of 48 cm² (about 1–1.5 %, computed from section 1.3).
- **Rate.** All fillers relax over seconds to minutes (fat: g about 0.6 at 1 s; loose tissue: τ 3.8 and 30 s). The relaxed values are right for the quasi-static solve, the instantaneous ones for P5's dynamic solve.
- **Fat pads.** The only tested fat pads are knee and heel pads, and the knee data are from osteoarthritic tissue. Those pads are fibro-adipose: stiffer than subcutaneous fat at large strain. `mercer2007` (abstract) also calls the elbow's folds fibroadipose. **An elbow fat pad should be given subcutaneous-fat constants for its small-strain response, with a sensitivity case at 10× (judgement).** No elbow fat-pad mechanics exist.

## 3. Which tissues need their own label, and which can be lumped

### 3.1 Criteria (judgement)

A tissue needs its own label in the volume when at least one of these holds:
1. **Its law differs from its neighbours'** by more than about 3× in stiffness, or in compressibility.
2. **An interface on it has a different law** (bonded against sliding against bursa).
3. **A measurement exists** that the model's output for that tissue could be checked against (thickness, sliding, motion).
4. **It is a likely future output** (nerve strain, vessel compression).

It can be lumped when it is under about one lattice cell thick, its law matches a neighbour's, and no output needs it.

### 3.2 Recommended labels

| # | Label | Tissues lumped in it | Law | Interfaces | Why separate | Expected effect on motion and stress |
|---|---|---|---|---|---|---|
| 1 | each muscle (as today) | epimysium, perimysium, intramuscular fat (R9 5.3), internal tendons and aponeuroses (R10b) | fibre-reinforced, as now | as R13c's table | the actuators | — |
| 2 | each bone | periosteum | rigid | bonded at fleshy origins; unilateral only at bursae and cartilage | rigid bodies | — |
| 3 | cartilage, capsule | as now (R8) | as now | contact | as now | — |
| 4 | **deep fascia** (brachial, antebrachial) | — | anisotropic membrane (R10a stage 3: fascia-lata HGO, analogue) | muscle against fascia sliding (R13c row 11); bonded at bone lines and expansions | 3–4 orders stiffer in its plane than its neighbours; it bounds the bellies | sets how far bellies bulge sideways (R10a: about 40–150 N/mm in-plane against 0.5 N/mm for a muscle body); the largest of the filler-layer effects on muscle shape |
| 5 | **intermuscular septa** (medial, lateral; forearm septa later) | — | sheet, effectively rigid along the ridge (R10a stage 1) | bonded to bone and to the fibres arising from them | origin surfaces | changes origin binding (I38, I44); probably more effect on line of pull than any filler |
| 6 | **subcutaneous fat** | superficial (SAT) and deep (DAT) layers, the superficial fascia, retinacula cutis, superficial veins and lymphatics | neo-Hookean, μ 0.5 kPa (R9b) | bonded to skin; sliding with a weak tether on the deep fascia (R13c row 16) | its thickness is measured by site; the outer shape of the arm | none on joint moments (R9: < 0.1 % expected); needed for external contact and the arm's surface |
| 7 | **skin** | epidermis, dermis | as R9 (optional) | bonded to fat; unilateral outside | outer boundary | none for the curl |
| 8 | **intermuscular filler** | loose areolar tissue, intermuscular fat, small vessels, lymphatics, the musculocutaneous nerve, the HA gliding layer | neo-Hookean, μ about 1 kPa (`iatridis2003`; fat 0.5 kPa as the low case), nearly incompressible | sliding (tied normal, saturating shear) against muscles where slip is large; bonded to the fascia and septa | it fills the residual space so the shared surfaces have no voids (R13c 6.4); it carries the interface tractions | small (section 3.3). Its volume should be the measured real filler, not the whole atlas void (section 1.3) |
| 9 | **neurovascular channel** (one per bundle: medial brachial bundle; radial nerve with profunda vessels in the spiral groove; median nerve with brachial artery in the cubital fossa; ulnar nerve at the medial epicondyle) | artery, veins, nerve, their sheath | **compressible** soft solid (bulk modulus about 10× μ rather than 2 × 10⁴ × μ) as a proxy for venous emptying, with μ about 1 kPa (**derived**: calibrate the bulk modulus so that the channel loses the venous share of its area, about 50–70 %, at about 1 kPa of external pressure) | sliding with the filler (nerve sliding up to 10 mm, `dilley2003`) | its law differs (criterion 1); nerves and vessels are future outputs (criterion 4); the bundle is measured (sizes, positions) | mechanically small (about 1 % of the section); allows the compartment to change volume by that much |
| 9a | nerve (optional, later) | — | transversely isotropic: μ_transverse 12.9 kPa (`main2011`), a tension-only axial fibre of E about 9 MPa (`stouthandel2020`) with slack equal to the in situ strain | sliding in its bed | needed only if nerve strain or compression becomes an output (for example the ulnar nerve in flexion, or the median nerve under the lacertus, `archambault2023` via R10a) | none on motion |
| 10 | **elbow fat pads** (posterior in the olecranon fossa, anterior over the coronoid and radial fossae) | fibro-adipose folds | fat law (μ 0.5 kPa) with a 10× sensitivity case | sliding against triceps, brachialis and capsule (R13c row 8) | a measured motion exists (`kato2025`: into the fossa, then proximally) to check the model's posterior elbow against (criterion 3); they fill a real void | none on moments; they keep triceps from collapsing into the fossa in extension |
| 11 | **cubital fossa fat** | fat, loose tissue, median cubital vessels' deep parts | fat law | sliding against the biceps tendon and brachialis; bonded to the aponeurosis | fills the largest real elbow void (42 % at the joint line, section 1.2) | none on moments; sets the shape the lacertus spans |
| — | bursae (subacromial/subdeltoid, olecranon, subtendinous triceps, bicipitoradial) | — | **not volumes**: interface law SB of R13c | — | — | as R13c |
| — | axillary fat | — | outside the model's arm today | — | — | — |

**Lumped and why (judgement):**
- **Lymphatics:** under 0.1 % of a section, and live inside the subcutaneous fat and the bundles.
- **Periosteum:** a fraction of a millimetre; the bond itself is its role.
- **Epimysium:** about 35 µm (`gao2008`); part of the muscle's surface.
- **Superficial fascia:** 0.4–0.5 mm inside the fat; worth a membrane only if skin sliding (`choi2023`, `kulesh2015`) becomes a target.
- **Intermuscular fat with loose areolar tissue:** both are soft; their difference (0.5 against 1 kPa) is within either's uncertainty; no arm measurement separates them.
- **Small vessels and the musculocutaneous nerve:** under 5 mm² each.

### 3.3 Expected effect of the fillers on the curl (computed here, crude)

**Upper bound on the passive moment from the filler.**
- Take the filler volume in the upper arm as the whole atlas void along the shaft: about 5–7 cm² over about 22 cm, so about 110–150 cm³.
- Assume it is bonded throughout and sheared at a mean γ = 0.5 over the curl.
- With μ = 1 kPa, its stored energy is W = ½ μ γ² V ≈ 0.5 × 1000 × 0.25 × 1.5 × 10⁻⁴ ≈ 0.019 J.
- Over 1.57 rad that is a mean moment of about 12 mN·m.
- That is 0.3 % of the 3.9 N·m held after 12 steps in P10, and 0.02 % of a maximal elbow flexion moment of order 70 N·m.
- At μ = 3 kPa it is 36 mN·m.

**Pressure on the muscles.** Even fully confined, a 1 kPa filler pushes back with stresses of order μγ, about 0.5 kPa. That is two orders of magnitude below the 13 kPa external pressures that lowered muscle force by about 5 % in R9 rank 6.

**The fat pads and the cubital fossa fat.** A pad of about 2–5 cm³ (**assumed; no volume measured**) at μ 0.5–5 kPa and strain 0.5 stores 0.1–3 mJ (computed here). That is negligible.

**The neurovascular channel's compressibility.** It lets the subfascial volume change by about 1 %. Muscle shortening with near-incompressible muscle changes local sections by tens of per cent, but the compartment total by little. **Effect on moments: negligible (judgement); on local stress near the bundle: moderate.** An incompressible channel would push back like the muscle, a compressible one would not.

**Therefore:** the fillers do not move the joint moments. They matter for three things:
1. removing the voids that broke P10's shared interfaces;
2. a correct load path from contracting muscle to the fascia sleeve (the sleeve, not the filler, sets the bulging);
3. local stresses and tractions on the shared surfaces, which P6/P10's double-sided display would show.

**The real risk is too much filler:** a 10 % section of a tissue that is not there, which becomes a wrongly soft region where the muscles should touch (section 1.3).

## 4. Data sources for building the volume, and their licences

| Source | What it gives | Licence or terms | Use here |
|---|---|---|---|
| BodyParts3D release 4.0 (`bodyparts3d-licence`, `bodyparts3d-2009`) | muscles, bones, IOM (`FJ1476`), flexor retinaculum, **arteries and veins of the arm (FJ2268–FJ2373, not downloaded)**, whole-body skin `FJ2810` (not downloaded); no fascia, septa, fat pads or arm nerves (R10a) | CC BY 4.0 (the files' headers still name CC BY-SA 2.1 JP; the live licence page says CC BY 4.0) | base labels; the vessels for the channels |
| MULTIS in vivo (`neumann2018`) | skin, fat and muscle thickness at 24 arm sites, 100 adults with demographics | CC BY 4.0 | offsets for fat and skin by site, and their personalisation |
| MULTIS in vitro (`schimmoeller2020`, `multis-simtk`) | CT and MRI of 9 cadaver arms with donor data, unsegmented | CC BY 4.0 | cross-sectional check of fascia, septa, bundles and fat pads, after in-house segmentation |
| SIO labels of the Visible Human Male (`hohne2025sio`) with `nlm-vhp-terms` | 1 mm labels: arm skin, lumped muscle, "unclassified tissue" (fat, fascia, vessels, nerves together); aligned colour sections | CC BY 4.0 plus "Courtesy of the U.S. National Library of Medicine" | the total "unclassified" area by level is the direct counterpart of this report's filler budget. Not computed this round (R9b processed thickness only) |
| NLM Visible Human cryosections (`nlm-vhp-terms`) | 1 mm (male) and 0.33 mm (female) colour sections in which fascia, septa, vessels and nerves are visible | NLM terms: no fee, credit required; not CC | tracing septa, bundles and fat pads; committing derived labels is the owner's decision (R10a) |
| Eycleshymer & Schoemaker 1911, *A cross-section anatomy* (`eycleshymer1911`) | 101 plates of drawn frozen sections, including the extremities | public domain in the US (published 1911); a HathiTrust facsimile exists (record only; not opened) | qualitative cross-check of what lies where at each level; no measurements |
| `gray1918` | the anatomy of the septa, bundles and fossae | public domain | placement rules |
| Measured landmark distances (registry) | radial nerve 6.7 ± 0.8 cm above the epicondyle on the lateral humerus (`dasilva2025rn`); turns 14.2 and 6.6 cm above the medial epicondyle (`theeuwes2017`); septal entry about a third of the epicondyle–acromion distance (`fleming2004`, abstract); median nerve at the brachial artery's depth, 7.6 mm from the median cubital vein (`mukai2020`); arcade of Struthers 4.8 cm from the medial epicondyle (`patra2026`) | as the papers | nerve paths |
| Nerve and vessel sizes (registry and new) | `fisse2021`, `bae2021`, `maruhashi2017`, `bjarnegard2010`, `vandepol2016`, `mukai2020`, `mahler2011` | various; `bae2021`, `paluch2018` and `zhu2018swe` open access | channel cross-sections |
| IT'IS Virtual Population (`itis-vip`), VOXEL-MAN (`hohne2008voxelman`), Visible Korean | named arm nerves and vessels, fat | no redistribution, or CC BY-NC-ND, or no licence | **not usable for committed data** (R10a); at most a private visual check |
| TotalSegmentator (`wasserthal2023`, via the `kneifl2023-darus` entry) | its "tissue_4_types" task segments intermuscular fat on CT | non-commercial licence for that task | could segment MULTIS CTs privately; masks not to be committed (registry note) |

### 4.1 A reproducible placement procedure (judgement; extends R13c 6.4)

Every step uses a measured value or a stated rule, so the volume can be rebuilt for another subject from the same inputs.

1. **Voxelise** the atlas muscles and bones at 0.5 mm into one label volume. Resolve overlaps (0.03–0.66 cm² per level, section 1.2) by the nearer surface (R13c).
2. **Close the false voids along the shaft.**
   - Dilate each muscle label into adjacent void, never into bone or another label, until the residual void inside the fascia envelope equals the real filler budget of section 1.3.
   - The target fraction is 3–6 % of the subfascial section at mid-arm, set per level from the same budget.
   - The dilation distance needed is itself a result worth reporting: it says how far the atlas muscles were drawn apart.
3. **The fascia envelope.**
   - Take the outer boundary of the muscle labels, smoothed by a closing of radius about 5 mm (**assumed**; tune so the envelope bridges the biceps–brachialis notch but not the gap between the compartments).
   - Thicken it inward to 0.60 mm anteriorly and 0.80 mm posteriorly in the arm, and 0.70 mm in the forearm (`pirri2021`).
   - Pin it to bone at the epicondyles, olecranon and ulnar border (`pirri2026`).
4. **The septa.**
   - Lateral: from the lateral supracondylar ridge and the crest of the greater tubercle down to the lateral epicondyle (`wegiel2023`).
   - Medial: from the coracobrachialis insertion to the medial epicondyle (`ferremartinez2023`).
   - Each is a 1.0 mm sheet (`tubbs2009`) from the ridge to the envelope along the boundary between the flexor and extensor labels.
5. **Subcutaneous fat and skin.** Offset outward from the envelope by MULTIS thickness, interpolated around the arm (4 sides) and along it (3 levels per segment), for the chosen sex and BMI (R9b regression). Check the section share against 22 % (upper arm) and 14 % (forearm) for young lean men.
6. **Neurovascular channels.**
   - Download the BodyParts3D vessel meshes (CC BY 4.0) for the brachial artery, brachial and basilic veins, and profunda.
   - Rescale their cross-sections to the measured diameters (`bjarnegard2010`, `maruhashi2017`, `mahler2011`).
   - Place the nerves by landmarks:
     - median nerve beside the brachial artery at its depth (`mukai2020`);
     - ulnar nerve behind the medial septum from mid-arm to the cubital tunnel;
     - radial nerve along the spiral groove with the measured turns (`theeuwes2017`, `dasilva2025rn`);
     - musculocutaneous nerve in the biceps–brachialis plane.
   - Give each nerve its measured area (`fisse2021`, `bae2021`).
   - Wrap each bundle in a 0.5 mm sheath of filler (**assumed**) and label it as the channel.
7. **Fat pads.**
   - Fill the olecranon, coronoid and radial fossae between bone and the capsule or muscle with fat.
   - Bound the posterior pad by the measured fossa-to-capsule distance, 8.9–9.6 mm at 90° flexion (`yamamoto2026`).
   - Pad volumes are not measured, so they become a **derived** output of this step, to be compared with any later MRI.
8. **Cubital fossa fat.** Fill the void at the joint line (section 1.2) outside the biceps tendon, brachialis and the channel, under the bicipital aponeurosis (R10a stage 2).
9. **Everything else inside the envelope** becomes the intermuscular filler. Report its area per level against section 1.3 as the build's acceptance check.
10. **Extract shared surfaces** (multi-label surface nets, R13c 6.4) and tag each with its R13c law.

**Checks against measurement:**
- section shares of fat and skin against MULTIS;
- the filler budget against section 1.3;
- nerve positions against the landmark distances;
- a qualitative comparison of the mid-arm, supracondylar and elbow sections with Visible Human cryosections and the Eycleshymer plates;
- once built, the total "unclassified" area of SIO by level, as an independent upper bound on fat plus fillers in one adult male.

## 5. Proposed CSV rows

**For a new table `reference/measurements/k_multi_filler_tissues_r14f.csv`** (12 columns, the long format of R9):

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"apparent transverse compressive Ogden shear modulus mu","median nerve, carpal tunnel, cadaver",12.9,kPa,,,10,"transverse compression under axial load; specimen-specific FE inverse fit, first-order Ogden","Abstract",abstract,"alpha 6.5; flexor tendons mu 24.9-39.4 kPa; subject age, sex and preservation not in the abstract",main2011
"apparent transverse compressive Ogden exponent alpha","median nerve, carpal tunnel, cadaver",6.5,1,,,10,"as above","Abstract",abstract,"",main2011
"longitudinal linear-region Young's modulus","median nerve, fresh-frozen",9.20,MPa,1.20,SD,9,"tensile to failure at 0.5 %/s; 9 donors (6 F, 3 M), 78 +/- 17 y","as quoted in orozco2021, section on fixation",abstract,"as quoted; Thiel-embalmed 7.45 +/- 3.40 MPa (n.s.)",stouthandel2020
"storage modulus, 0.5-24 Hz","ulnar nerve proximal to the cubital tunnel, embalmed",7.03-8.18,MPa,,range of medians,4,"DMA, stresses 0.05-0.27 MPa","Abstract",abstract,"distal sections 8.85-10.19 MPa; loss moduli 0.46-0.81 MPa",barberio2019
"shear-wave speed along the nerve, relaxed posture","median nerve, right mid-forearm, healthy",3.9,m/s,,,40,"Aixplorer SWE, longitudinal; 31 +/- 9 y, BMI 21.7","Discussion (7.85 +/- 0.87 m/s stretched, stated as 2-fold the relaxed)",full,"computed here: relaxed = half the stretched value; mu = rho c^2 = 15 kPa (rho 1000 kg/m3); a longitudinal measure in a tensioned anisotropic structure",zhu2018swe
"SWE elastic modulus (machine E = 3 rho c^2)","ulnar nerve, mid-arm, healthy controls",33.18,kPa,8.82,SD,38,"Aixplorer SWE, longitudinal; 57 y; 35 F 3 M","Table 2",full,"distal arm 33.32 (9.13), cubital tunnel 33.08 (10.13); no difference between levels; mu about 11 kPa (computed here)",paluch2018
"cross-sectional area","musculocutaneous nerve at the axilla, healthy under 40 y",3.78,mm2,1.25,SD,40,"high-resolution ultrasound, shoulder abducted 90 deg; Asian adults","Table 3",full,"men 4.18 (1.35), women 3.48 (1.13), all ages",bae2021
"brachial artery diameter, proximal site","young healthy adults",5.5,mm,0.2,SE?,60,"echo-tracking ultrasound; 60 healthy 21-86 y (30 M)","Abstract",abstract,"elderly 6.9 +/- 0.3 mm; spread type not stated in the abstract",bjarnegard2010
"brachial artery intima-media thickness, proximal","young healthy adults",0.40,mm,0.01,SE?,60,"as above","Abstract",abstract,"elderly 0.65 +/- 0.03",bjarnegard2010
"brachial artery distensibility coefficient, proximal","young healthy adults",40.7,1e-3/kPa,2.2,SE?,60,"as above","Abstract",abstract,"elderly 10.1 +/- 0.8; computed here: Peterson modulus 2/DC = 49 kPa; incremental E about 0.31 MPa with A/W 3.2",bjarnegard2010
"distance from the olecranon fossa to the posterior capsule edge","healthy elbows at 90 deg flexion, forearm supinated",8.9,mm,1.1,SD,10,"sagittal ultrasound at the olecranon tip; 5 volunteers","Table 2",full,"pronated 9.6 +/- 1.1 mm; bounds the posterior fat pad and capsule depth",yamamoto2026
"final compressive elastic modulus","infrapatellar fat pad, osteoarthritic knee",84.43,kPa,,,,"unconfined compression; tissue from knee replacement","Abstract",abstract,"suprapatellar pad 35.54 kPa; equilibrium relative stiffness 0.13 and 0.11; analogue for elbow fat pads",pettenuzzo2025
```

**For a new table `reference/measurements/g_multi_arm_atlas_void_r14f.csv`** (computed here from the atlas; one row per level shown, the rest as in section 1.2):

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"area inside the convex hull of muscle and bone sections not covered by any structure","BodyParts3D release 4.0 right arm, z 1183 mm (mid-humerus)",7.25,cm2,,,1,"horizontal section, 0.25 mm raster, 32 muscle files and humerus/radius/ulna","computed here (r14f section 1.2)",full,"hull 48.34 cm2; muscles 38.12; bone 3.24; overlap 0.27; void 15.0 %",bodyparts3d-licence
"same","z 1035 mm (about the elbow joint line)",14.44,cm2,,,1,"as above","computed here",full,"hull 34.01; void 42.5 %",bodyparts3d-licence
"same","z 1000 mm (proximal forearm, about 15 %)",12.77,cm2,,,1,"as above","computed here",full,"hull 42.75; void 29.9 %",bodyparts3d-licence
```

Subject records: the atlas subject's metadata are not recorded in this report. The rows from `bae2021` (107 Asian adults, 46 y, 24–75), `zhu2018swe` (40 healthy, 31 y), `paluch2018` (38 controls, 57 y) and `yamamoto2026` (5 volunteers) need entries in `subjects/connective-tissue.toml`.

## 6. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **What fills a limb** | A healthy limb has no voids. Every space is tissue: loose areolar tissue, fat, septa, bundles and fat pads, each of known size. The area budget of a section (section 1.3) as an exercise in conservation of area | `tissue/attachment.md`, the fat material of R9 if written; R13c's proposed "Joined, gliding or free to part" |
| **When an atlas has holes** | Measuring what a surface atlas leaves empty (slice, rasterise, hull); telling a real void (cubital fossa) from an artefact (muscles drawn apart); why a filler must be sized from anatomy, not from the hole | `tissue/bodies-from-surfaces.md` |
| **Soft, stiff and compressible inclusions** | Fat and loose tissue (μ 0.5–1 kPa) against nerve (12.9 kPa across) against a pressurised tube (E_p = 2/DC); why veins break the near-incompressibility assumption; ΔD/D = ΔP/E_p | `tissue/stored-energy.md`, `tissue/volume.md` (if present; otherwise the near-incompressibility chapter) |

## 7. Proposed labs (WASM-sized)

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| **slice-the-arm** | Drags a plane up and down the atlas arm | Each structure's section, the hull, the void and the overlap, with the numbers of section 1.2 live; toggle "real filler budget" to see how much of the void anatomy can account for | slicing about 35 small meshes (about 1,000 vertices each); a 0.5 mm raster of a 10 × 10 cm section is 40,000 cells; trivial |
| **area-budget** | Sets sex, BMI and level | The concentric budget of section 1.3 (skin, fat from the MULTIS regression, fascia, muscle, bone, bundles, septa, filler) as a stacked bar against the section | trivial |
| **squeeze-a-vein** | Raises the pressure round a 2-D bundle of artery, two veins and a nerve in a soft filler | Veins collapse near 1 kPa, the artery shrinks by about ΔP/E_p, and the nerve barely deforms; the same with an incompressible label shows why it is wrong | 2-D, about 2,000 unknowns |

## 8. Proposed Lean statements

**What can honestly be proved:**
1. **Area conservation in a section.** For a partition of a section into labelled regions, the sum of the region areas equals the section area. Overlap (the measure of points with two labels) is zero if and only if the labelling is a function. For a convex set H containing the union U of the labelled sets, |H \ U| = |H| − |U|. The "void" is well defined and non-negative.
2. **Concentric ring areas.** π(R² − (R − t)²) = t(2R − t) ≤ 2πRt. The thin-layer approximation "perimeter × thickness" is an upper bound, exact as t/R → 0.
3. **Peterson modulus from distensibility.** With DC := (ΔA/A)/ΔP and A = πD²/4, E_p := ΔP·D/ΔD satisfies E_p = 2/DC to first order in ΔD/D.
4. **The upper bound on the filler's moment.** For a filler of shear modulus μ and volume V, with shear strain bounded by γ_max over a rotation Δθ, the mean resisting moment from its stored energy is at most ½ μ γ_max² V / Δθ.

**What must be tested, not proved:**
- the atlas void numbers, which depend on the meshes and the raster;
- the dilation that closes false voids;
- every material value;
- the claim that the fillers move joint moments by under 1 %, which needs the built volume and the curl run with and without the filler and channel labels.

## 9. For the owner

1. **Size the filler from anatomy, not from the atlas's holes?** Along the humeral shaft the atlas void (10–18 %) is about two to three times the real fillers (3–6 %). The recommendation is to let the muscle labels grow into the false void until the measured budget remains.
2. **Neurovascular channels as compressible regions.** This is the one filler whose law must differ in kind: veins empty under pressure. Recommended as a label now; a full nerve law later only if nerve loads become an output.
3. **The atlas subject.** Its biceps section is about twice that of young untrained adults (`kobayashi2026`). A filler and fascia built around it inherit that build. The composite young man would need the muscles scaled first (R12d's parametric geometry).
4. **Visible Human derived labels.** Tracing the septa, bundles and fat pads on the cryosections is the best open route. Committing those traces needs the owner's decision under the NLM terms (unchanged from R10a).
5. **Download the BodyParts3D vessel meshes** (CC BY 4.0) for the channels.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Main EK et al. (2011), J Biomech 44:863 | 10.1016/j.jbiomech.2010.12.005 (PMC3048925 author manuscript behind a bot check) | subject data and spreads of the nerve's transverse Ogden constants | open by hand in a browser (PMC) |
| Stouthandel MEJ et al. (2020), Anat Sci Int 95:399 | 10.1007/s12565-020-00536-0 (not checked) | median nerve stress–strain curves, fresh against Thiel | library |
| Ma Z et al. (2013), J Biomed Mater Res A 101:2718 | 10.1002/jbm.a.34573 | in vitro and in vivo ulnar and median nerve constants, in situ strain | library |
| Barberio CG et al. (2019), Med Eng Phys | 10.1016/j.medengphy.2018.12.009 | ulnar nerve viscoelastic spectra | library, or the Birmingham repository |
| Moore SR, Milz S, Knothe Tate ML (2014), J Anat 224:142 | 10.1111/joa.12133 (PMC3969058; Europe PMC full text returned HTTP 500) | periosteal cambium and fibrous thickness | open by hand (PMC) |
| Bjarnegård N, Länne T (2010), J Appl Physiol 108:34 | 10.1152/japplphysiol.00479.2009 | brachial diameters, IMT and distensibility by site, age and sex in tables | library (APS returns 403 to tools) |
| Bank AJ et al. (1999), Circulation 100:41 | 10.1161/01.cir.100.1.41 | brachial E_inc against transmural pressure | AHA site by hand (often free after 12 months) |
| Ruan XY et al. (2007), J Appl Physiol 102:748 | 10.1152/japplphysiol.00304.2006 (PMC2758818) | upper-arm and forearm intermuscular fat areas from single slices | open by hand (PMC); already listed in R9b |
| Pettenuzzo S et al. (2025), Connect Tissue Res; Fontanella CG et al. (2022), J Biomech 131:110931 | 10.1080/03008207.2025.2502591; 10.1016/j.jbiomech.2021.110931 | fat-pad constitutive constants | the Padua repository (research.unipd.it), or the authors |
| Zou et al. (2014), CT Theory and Applications (in Chinese) | cttacn.org.cn (preview PDF) | anterior elbow fat-pad thickness by age and sex (radiographs) | by hand; a reader of Chinese |
| Cartwright MS et al. (2008), Muscle Nerve | 10.1002/mus.21009 (not checked) | musculocutaneous nerve area in the upper arm | library |
| Eycleshymer & Schoemaker (1911) | HathiTrust facsimile | drawn sections of the arm and elbow | open (public domain in the US); download by hand |

## Sources

Proposed registry ids for sources new this round. Ids already in the registry and used above are listed after the table.

| Proposed id | Citation | DOI / URL | Licence (if known) | Read depth |
|---|---|---|---|---|
| `main2011` | Main EK, Goetz JE, Rudert MJ, Goreham-Voss CM, Brown TD (2011). Apparent transverse compressive material properties of the digital flexor tendons and the median nerve in the carpal tunnel. Journal of Biomechanics 44(5):863–868 | 10.1016/j.jbiomech.2010.12.005; PMC3048925 | NIH author manuscript | abstract (Europe PMC) |
| `orozco2021` | Orozco V, Magee R, Balasubramanian S, Singh A (2021). A systematic review of the tensile biomechanical properties of the neonatal brachial plexus. Journal of Biomechanical Engineering (accepted manuscript BIO-20-1543) | https://par.nsf.gov/servlets/purl/10249417 | NSF public-access accepted manuscript | full (text read; sections on adult human nerves) |
| `stouthandel2020` | Stouthandel MEJ, Vanhove C, Devriendt W, De Bock S, Debbaut C, Vangestel C, Van Hoof T (2020). Biomechanical comparison of Thiel embalmed and fresh frozen nerve tissue. Anatomical Science International 95(3):399–407 | (DOI not checked) | closed | as quoted in `orozco2021` |
| `ma2013nerve` | Ma Z, Hu S, Tan JS, Myer C, Njus NM, Xia Z (2013). In vitro and in vivo mechanical properties of human ulnar and median nerves. Journal of Biomedical Materials Research Part A 101(9):2718–2725 | 10.1002/jbm.a.34573 | closed | abstract |
| `barberio2019` | Barberio CG, Chaudhry T, Power DM, Tan S, Lawless BM, Espino DM, Wilton JC (2019). Towards viscoelastic characterisation of the human ulnar nerve: an early assessment using embalmed cadavers. Medical Engineering & Physics | 10.1016/j.medengphy.2018.12.009 | closed | abstract |
| `kerns2019` | Kerns J, Piponov H, Helder C, Amirouche F, Solitro G, Gonzalez M (2019). Mechanical properties of the human tibial and peroneal nerves following stretch with histological correlations. Anatomical Record | 10.1002/ar.24250 | closed | abstract (lead only: stiffness 4.39 and 3.81 N/mm) |
| `topp2006` | Topp KS, Boyd BS (2006). Structure and biomechanics of peripheral nerves. Physical Therapy 86(1):92–109 | 10.1093/ptj/86.1.92 | — | abstract (lead) |
| `zhu2018swe` | Zhu B, Yan F, He Y, Wang L, Xiang X, Tang Y, Yang Y, Qiu L (2018). Evaluation of the healthy median nerve elasticity: feasibility and reliability of shear wave elastography. Medicine (Baltimore) 97:e12956 | 10.1097/md.0000000000012956; PMC6221628 | CC BY 4.0 | full (methods, results, discussion) |
| `paluch2018` | Paluch Ł, Noszczyk B, Nitek Ż, Walecki J, Osiak K, Pietruski P (2018). Shear-wave elastography: a new potential method to diagnose ulnar neuropathy at the elbow. European Radiology 28:4932–4939 | 10.1007/s00330-018-5517-9; PMC6223854 | open access (CC BY) | full (methods, Table 2, Table 3) |
| `bae2021` | Bae DW, An JY (2021). Cross-sectional area reference values for high-resolution ultrasonography of the upper extremity nerves in healthy Asian adults. Medicine (Baltimore) 100:e25812 | 10.1097/md.0000000000025812; PMC8104199 | open access (licence not checked) | partial (methods, Table 3) |
| `bjarnegard2010` | Bjarnegård N, Länne T (2010). Arterial properties along the upper arm in humans: age-related effects and the consequence of anatomical location. Journal of Applied Physiology 108(1):34–41 | 10.1152/japplphysiol.00479.2009 | closed | abstract |
| `bjarnegard2003` | Bjarnegård N, Rydén Ahlgren Å, Sandgren T, Sonesson B, Länne T (2003). Age affects proximal brachial artery stiffness; differential behavior within the length of the brachial artery? Ultrasound in Medicine & Biology 29(8):1115–1121 | 10.1016/s0301-5629(03)00052-8 | closed | abstract |
| `bank1999` | Bank AJ, Kaiser DR, Rajala S, Cheng A (1999). In vivo human brachial artery elastic mechanics: effects of smooth muscle relaxation. Circulation 100(1):41–47 | 10.1161/01.cir.100.1.41 | closed | abstract |
| `park2010arterial` | Park DW, Richards MS, Rubin JM, Hamilton J, Kruger GH, Weitzel WF (2010). Arterial elasticity imaging: comparison of finite-element analysis models with high-resolution ultrasound speckle tracking. Cardiovascular Ultrasound 8:22 | 10.1186/1476-7120-8-22; PMC2908573 | CC BY | abstract |
| `pettenuzzo2025` | Pettenuzzo S, Berardo A, Belluzzi E, Pozzuoli A, Ruggieri P, Carniel EL, Fontanella CG (2025). Mechanical insights into fat pads: a comparative study of infrapatellar and suprapatellar fat pads in osteoarthritis. Connective Tissue Research | 10.1080/03008207.2025.2502591 | closed | abstract |
| `fontanella2022ifp` | Fontanella CG, Belluzzi E, Pozzuoli A, Favero M, Ruggieri P, Macchi V, Carniel EL (2022). Mechanical behavior of infrapatellar fat pad of patients affected by osteoarthritis. Journal of Biomechanics 131:110931 | 10.1016/j.jbiomech.2021.110931 | closed | abstract |
| `milleryoung2002` | Miller-Young JE, Duncan NA, Baroud G (2002). Material properties of the human calcaneal fat pad in compression: experiment and theory. Journal of Biomechanics 35(12):1523–1531 | 10.1016/s0021-9290(02)00090-8 | closed | abstract |
| `moore2014` | Moore SR, Milz S, Knothe Tate ML (2014). Periosteal thickness and cellularity in mid-diaphyseal cross-sections from human femora and tibiae of aged donors. Journal of Anatomy 224(2):142–149 | 10.1111/joa.12133; PMC3969058 | — | abstract |
| `granoff2022` | Granoff MD, Pardo JA, Johnson AR, Fleishman A, Tillotson E, Thomson S, Lee BT, Singhal D (2022). Superficial and functional lymphatic anatomy of the upper extremity. Plastic and Reconstructive Surgery 150(6):1259–1268 | 10.1097/prs.0000000000009555; PMC9674086 | NIH author manuscript | abstract |
| `lahtinen2022` | Lahtinen O, Vanninen R, Rautiainen S (2022). Contrast-enhanced ultrasound: a new tool for imaging the superficial lymphatic vessels of the upper limb. European Radiology Experimental 6:18 | 10.1186/s41747-022-00270-4; PMC9001758 | CC BY 4.0 | abstract |
| `eycleshymer1911` | Eycleshymer AC, Schoemaker DM (1911). A cross-section anatomy. New York: D. Appleton. xvi + 373 pp., 101 plates | HathiTrust facsimile (catalogue record seen: heirs.lib.uiowa.edu record 2260) | public domain in the US | record |
| `zou2014` | Zou et al. (2014). Radiographic thickness of the anterior and posterior elbow fat pads in normal subjects (in Chinese). CT Theory and Applications | https://www.cttacn.org.cn/cn/article/pdf/preview/23385.pdf | — | record (search summary) |

**Registry ids used as registered** (no new reading unless stated):
- `yamamoto2026`: Table 2's fossa-to-capsule distances and the loose-tissue plane between the small muscle bundle and triceps read now.
- Used without new reading: `neumann2018`, `schimmoeller2020`, `multis-simtk`, `hohne2025sio`, `nlm-vhp-terms`, `vhp-nlm-terms`, `bodyparts3d-licence`, `bodyparts3d-2009`, `itis-vip`, `hohne2008voxelman`, `visible-korean-ajou`, `gray1918`, `pirri2021`, `pirri2022`, `pirri2026`, `pirri2021crural`, `tubbs2009`, `wegiel2023`, `ferremartinez2023`, `fleming2004`, `patra2026`, `choi2018`, `dasilva2025rn`, `theeuwes2017`, `fisse2021`, `chen2014radial`, `maruhashi2017`, `vandepol2016`, `mukai2020`, `mahler2011`, `kato2025`, `mercer2007`, `skaf1999`, `konschake2017`, `francalancia2026`, `kowatari2023`, `gallagher2014`, `ruan2007`, `kobayashi2026`, `calvogallego2018`, `sommer2013fat`, `fontanella2022`, `hatt2023`, `chakouch2015`, `berardo2024`, `bonaldi2023`, `iatridis2003` (R13c proposed), `bernabei2016`, `gao2008`, `eby2015`, `comley2012`, `wang2023skin`, `choi2023`, `kulesh2015`, `dilley2003` (R13c proposed), `archambault2023`, `pettenuzzo2023`, `wasserthal2023`, `kneifl2023-darus`.
