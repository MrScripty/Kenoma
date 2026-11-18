# R18g: tendon sheaths, paratenon and how tendons glide

Research round R18, topic g. Written on 2026-11-18 by one delegated research task, with three research helpers working in parallel (sheath anatomy; gliding resistance and lubrication; paratenon, pulleys and the elbow tendons). The base is `feature/accurate-arm-baseline` at `307b154a`.

**Why this was asked.** The owner wants every tissue of the arm backed by research. Sheaths are what let tendons cross the wrist and the shoulder. They hold each tendon's path against the bone, and they keep the friction that path costs low. Earlier rounds covered nearby tissues. This round covers the sheaths themselves:

| Earlier work | What it covered |
|---|---|
| R14e | The elbow bursae and synovial fluid |
| R14i | Sliding between muscles, and the carpal-tunnel subsynovial tissue as an analogue |
| R10a §8 | The retinacula |
| R12b §2 | Tendons as rods |
| R14k | The ECU sheath as a holding point of the line model |

**What was done.**
- Nothing in code, the book, the plan, issues, the ledger or the registry was changed. No cargo was run.
- Abstracts were read through NCBI E-utilities and Europe PMC. Full texts were read through NCBI efetch (PMC XML), journal pages and author copies.
- Three files went into the session scratch directory and nowhere else: the Lin 2019 author manuscript, the Wang 2018 open PDF and the Sueda 2008 author PDF.
- Every "computed here" or *derived* number comes from `tools/research/r18g/` (two scripts, 48 + 14 checks, all passing).

**Labels.** As in `r10a-connective-tissue.md`, R14e and R14i:

| Label | Meaning |
|---|---|
| `full` | The methods, and the parts the numbers come from, were read. |
| `partial` | The named sections were read. |
| `abstract` | Only the abstract was read. Its numbers are leads, not model inputs. |
| `record` | Only the bibliographic record was checked. |
| "as quoted" | A number read in one paper and attributed by it to another. |
| "computed here" | This round's arithmetic, in the scripts. |
| **(judgement)** | A reading of the evidence that no single source states. |
| *derived* | A value no source gives, made from measured values and a stated physical argument. |

Registry ids are in `code font`. Ids proposed by R14e or R14i and not yet registered are marked "(R14e)" or "(R14i)". New ids are listed in the Sources table.

## Summary

Terms used below, each in one sentence:
- A **synovial sheath** is a closed double-walled sleeve of synovium around a tendon, holding a film of joint-like fluid.
- **Paratenon** is the loose, layered tissue that wraps a tendon which has no such sheath.
- The **SSCT** (subsynovial connective tissue) is the layered tissue that ties the flexor tendons to their sheath in the carpal tunnel.
- **Gliding resistance** is the extra force needed to pull a tendon through its pulley.
- **μ** is the friction coefficient: friction force divided by the force pressing the surfaces together.
- The **capstan relation** says that a rope over a curved surface changes tension by the factor e^(μθ) over a wrap angle θ.
- **Bowstringing** is a tendon lifting off the bone in a straight chord when its retinaculum is cut.

1. **The elbow has no synovial tendon sheath.**
   - The distal biceps and triceps tendons have paratenon only. Peritendinous injections stayed around the distal biceps tendon in 18 of 18 elbows (`sellon2014`, abstract).
   - The arm's sheaths are at the wrist (six dorsal compartments, the radial and ulnar bursae and FCR's tunnel) and at the shoulder (the long head of biceps in its groove).
   - So **for the present 9-muscle elbow simulation, sheaths add nothing new**. R14e's laws for the bursae and R14i's for loose tissue already cover the elbow's gliding surfaces. Sheaths matter once the wrist or the shoulder moves.
2. **A sheath's main job is the path, not low friction.** Each retinaculum holds its tendons near the bone:
   - Cutting the transverse carpal ligament adds 20–25 % to flexor excursion (5.4–5.5 mm of bowstringing; `kline1992`, abstract), from about 20–30° of wrist flexion on (`kiritsis1995`).
   - Removing the extensor retinaculum lets EDC bowstring by about 61 mm, with an 80° extensor lag (`brody2015`, abstract).
   - Releasing compartments 2–5 cuts ECRB force by more than 30 % in a wrist simulator (`shah2020`, full).
   - Releasing the first compartment raises APL and EPB excursion by 29–30 % (`gupta2021`, full; computed here).
   - The line model already represents this with holding points and wrapping surfaces, which are frictionless pulleys.
3. **Friction is small, and measured mostly in the finger.**
   - Human FDP in the A2 pulley has a mean gliding resistance of 0.19–0.29 N under 4.9 N (fresh-frozen donors aged about 70–81; `moriya2010`, `moriya2012`, full).
   - Inverted through the capstan relation over the rig's 50° arc (computed here), that is **μ = 0.044–0.061**. Amadio's review gives 0.02–0.03 (`amadio2013`, full). Canine FDP gives 0.014–0.016 (`sun2008` full; `uchiyama2008` (R14e)).
   - Extrasynovial tendons glide about twice as hard: human palmaris longus 0.52 N, μ ≈ 0.12 (computed here).
   - At the wrist, extensor tendons under the retinaculum have 0.09–0.21 N of gliding resistance, rising to 0.33–0.51 N at 60° of wrist flexion (`kutsumi2004`, `kutsumi2005`, `tanaka2006edm`, abstracts).
   - The long head of biceps in its groove has 0.28–0.41 N under 4.9 N (`heers2003`, abstract). That is an apparent μ of about 0.08–0.11 if its arc is the model's 42.9° (derived, lead only).
   - Over the wraps the model has, friction changes tendon tension by about **1–5 % at μ = 0.016–0.06** (computed here). It is a second-order correction.
4. **The carpal tunnel is different: the SSCT, not friction, dominates.**
   - Pulling FDS3 through its full excursion against intact SSCT took 780 mN (slow) to 1387 mN (fast). With the SSCT cut it took 73–266 mN, and the pure contact friction was about 50 mN (`filius2017`, full).
   - The SSCT stretches while the tendon slips 22–25 mm past it (`yoshii2008`, full: tendon 30.7–36.3 mm, SSCT 6.7–11.9 mm).
   - As an interface law (derived): **τ_max ≈ 2–7 kPa** and **k_t ≈ 3.5 × 10⁵ – 1.1 × 10⁶ Pa/m**. That is ten times R14i's 300 Pa limit for loose tissue between muscles.
5. **Lubrication is boundary lubrication by lubricin and hyaluronan on the surfaces, not a fluid film.**
   - Gliding resistance does not depend on speed (`moriya2011`; `lin2019`, full).
   - Removing lubricin by trypsin had the largest effect (`sun2008`, full). Lubricin-knockout mice glide 1.56 times harder (`hayashi2013`, full; computed here).
   - Hyaluronan plus lipid lowers μ to 0.012 on a tribometer (`lin2019`).
   - No viscosity, and no fluid volume, has been measured for any human tendon sheath.
   - Healthy sheaths can show fluid: the long-head sheath in 41.4 % of 304 shoulders, 2.1 ± 0.8 mm thick (`wang2018qims` (R14e), full).
6. **Paratenon is a thin closed sleeve** (Achilles 0.39 mm by ultrasound and 0.54 mm in cadavers, `guenoun2024`; 0.85 mm by MRI, `stecco2014para`; abstracts).
   - Its one upper-limb measurement: FDS in zone V slips 27–40 % of its own displacement relative to its paratenon (`kociolek2016`, abstract). That is about 4–6 mm over a full excursion (derived).
   - Its shear stiffness has never been measured.
7. **Recommendation (section 7).** Every sheath maps onto laws that already exist (P10's `interfaces=shared*`, ties and contact) plus one optional addition: friction.

   | Where | Law |
   |---|---|
   | Line model | Keep frictionless holding points. Add an optional capstan factor e^(μ\|θ\|) on each sheathed wrap: μ 0.03 for synovial sheaths (range 0.015–0.06), 0.1 for paratenon tendons on bone (0.06–0.12) |
   | 3-D, tendon in a synovial sheath | `shared-free`: tied normal, frictionless (S, T0) between the tendon and the retinaculum–bone tunnel |
   | 3-D, carpal-tunnel SSCT | `shared` with the saturating law at the SSCT constants above |
   | 3-D, paratenon tendons (distal biceps, triceps, wrist tendons outside their sheaths) | `shared` with R14i's loose-tissue law |
   | 3-D, retinaculum | A membrane bonded to bone along its septa (ties) |
   | Biceps tendon at the radial tuberosity | Unilateral contact, as R14e |

   A Coulomb tangential law, written as an incremental dissipation potential, is the one new law worth building, and only once the wrist or the shoulder is simulated.

## 0. Starting point

| What earlier rounds hold | Status after this round |
|---|---|
| R13c table 7: no sheath rows. Paratenon and the long-head sheath named only (R13c §1.1) | Rows proposed (section 7) |
| R14e: tendon–pulley μ 0.016 (canine), synovium on glass 0.042, cartilage 0.001–0.006; the biceps bursa as unilateral contact | Human FDP μ 0.044–0.061 from full texts (computed here); wrist, extrasynovial and long-head values added; the lubrication mechanism added |
| R14i: SSCT G 2.7 kPa, strength 23 kPa (abstract); damage from 60–90 % of excursion; loose tissue k_t 2 × 10⁶ Pa/m, τ_max 300 Pa | The SSCT as a whole-tendon interface from `filius2017` (full); tendon–SSCT slip by wrist angle (`yoshii2008`, full) |
| R10a §8: retinaculum layers, septum 1/2 failure 51 N, TCL thickness | Retinaculum dimensions, compartment geometry, ECU subsheath, EPL turn angle, long-head groove and sheath |
| R14k: the ECU sheath as one holding point on the ulnar head; APL and EPB placed by moment arm | ECU subsheath dimensions and travel (`shoap2024`); EPL turn 13.5–55° against the model's 26.2° (computed here) |
| `arm.json`: every wrist tendon holds at one point on the radius or ulna and wraps one shared cylinder (point 0.1204, 0.8007, 0.2557); the long head wraps a 22.9 mm humeral sphere and a cylinder | Turn angles at each holding point, computed here (section 5.4) |

## 1. Anatomy and geometry

### 1.1 The six dorsal compartments and the extensor retinaculum

The six compartments, from radial to ulnar:
1. APL and EPB
2. ECRL and ECRB
3. EPL
4. ED and EI
5. EDM
6. ECU

Their septa run from the retinaculum's supratendinous layer to the radius. An infratendinous layer lies only under compartments 4–6 (`taleisnik1984`, abstract). The retinaculum has three layers, the inner one hyaluronan-secreting (`klein1999`, abstract; R10a).

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Retinaculum proximal–distal width, wrist neutral | 13.56 mm (no SD in abstract); 8.68 mm dorsiflexed | 10 fresh cadaver limbs, MRI after ultrasound tenography | abstract | `massaki2013` |
| Retinaculum thickness | 1.67 mm neutral; 2.15 mm dorsiflexed | same | abstract | `massaki2013` |
| Radial extent | 23.9 ± 2.9 mm proximal and 5.8 ± 2.6 mm distal to the radial styloid; total 29.7 ± 3.8 mm | 12 preserved right wrists (3 M, 9 F), loupe dissection | abstract | `azad2022` |
| Ulnar extent | 2.4 ± 1.4 mm proximal and 17.9 ± 2.6 mm distal to the ulnar styloid; total 20.3 ± 2.9 mm | same | abstract | `azad2022` |
| First compartment: length; retinaculum thickness over it | 14.8 ± 3.2 mm (M 15.5, F 14.1); 0.49 ± 0.14 mm. Borders 19.7 ± 4.1 mm and 7.6 ± 1.8 mm proximal to the styloid tip | 87 limbs, 44 embalmed Thai cadavers (22 M, 22 F) | full | `pasiphol2024` (CC BY-NC) |
| First compartment width, proximal / distal | 9.11 ± 1.14 / 8.55 ± 1.12 mm | 87 fixed wrists (36 F, 51 M), Turkish | full | `coskun2023` (CC BY-NC) |
| First compartment cross-section at the styloid, controls | 17.2 ± 3.8 mm² | 47 controls (29 F, 18 M), 49 ± 15 y, MRI | abstract | `chang2017` |
| First-compartment septum | 60.8 % (`coskun2023`); 59.8 % (`pasiphol2024`); 77.5 % of 200 (`mahakkanukrauh2000`); 47 % of 66 (`gonzalez1995`); 12 of 24 (`sugiura2019`) | cadavers | full; abstract | as named |
| Septum 1/2 failure | 51.3 ± 15.3 N | 34 wrists | abstract | `iwamoto2006` (R10a) |
| EPL turn at Lister's tubercle | mean 46° (wrist extended, thumb abducted); 55° (radial deviation, abducted); 13.5° (ulnar deviation, adducted); 14° (ulnar deviation, opposed). No SD | 20 limbs, 10 Thiel-embalmed | full | `grechenig2025` (CC BY 4.0) |
| EPL glide distal to the retinaculum | +10.4 to +10.6 mm with opposition; −6.3 to −7.7 mm with thumb extension | same | full | `grechenig2025` |
| Lister's tubercle; EPL groove | height 3.3 mm (1.4–6.6), length 13.2 mm (5.6–18.6); groove depth 1.6 mm (0.6–3.2) | 30 forearms, CT 0.6 mm | abstract | `pichler2009` |
| ECU subsheath | width 8.9 ± 0.8 mm (proximal) and 9.0 ± 1.2 mm (distal); runs 10.2 ± 2.7 mm proximally from 0.5 mm above the styloid tip; ulnar groove depth 2.5 mm (1.59–3.56) | 12 fresh-frozen limbs | abstract | `shoap2024` |
| ECU travel, pronation to supination plus flexion | 3.32 ± 4.24 mm with the subsheath intact; 5.42 ± 5.0 mm cut | 9 limbs | abstract | `shoap2024` |
| ECU beyond the groove's border, healthy | prone 0 %, neutral 10.5 %, supine 39.5 %; moved medially from prone to supine in 76.3 % | 38 asymptomatic wrists, MRI | abstract | `petchprapa2016` |
| ECU groove | depth 2.2 mm, width 9.2 mm, radius of curvature 7.0 mm | 200 patients, CT | abstract | `kohyama2017` |

**Not found.** How far each dorsal sheath reaches beyond the retinaculum, in millimetres, from a primary study. Textbook statements exist but were not used. Normal fluid in the dorsal sheaths: "small amounts may be normal" (`timins1996`, abstract), but no thickness or prevalence was found.

### 1.2 The flexor sheaths in the carpal tunnel

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Radial bursa (FPL) and ulnar bursa (common flexor sheath) | FPL sheath continuous with the radial bursa in 10 of 10; little finger's sheath with the ulnar bursa in 8 of 10; the two bursae communicate in 10 of 10, an hourglass constricted in the tunnel; an intermediate bursa in 2 | 10 cadaver hands, tenography, MRI, dissection | abstract | `aguiar2006` |
| Visceral synovium and SSCT | Synovium a continuous membrane forming the bursa's dorsal wall; SSCT bundles parallel to the tendon, linked by finer fibres; in CTS the links are lost | SEM | abstract | `ettema2006sem` |
| SSCT thickness next to FDS3, healthy | 0.46–0.50 mm at three levels (CTS 0.60–0.63) | 34 healthy (17 M, 17 F; 34.3 y, 22–67), 15 MHz | full | `vandoesburg2012a` |
| Carpal tunnel at the pisiform, healthy | 157.1 ± 26.7 mm² | 38 volunteers (76 hands; 86.8 % F; 48.4 ± 9.2 y), 1.5 T | full | `huang2025ct` (CC BY 4.0) |
| Tunnel width, depth, length, area | 19.2 ± 1.7, 8.3 ± 0.9, 12.7 ± 2.5 mm; 134.9 ± 23.6 mm² | 10 cadavers, silicone casts | abstract | `pacek2010ct` |
| TCL compressive properties | thickness 1.9 ± 0.6 mm (centre); Ogden μ 96.7 ± 59.0 kPa, α 15.5–18.0 | 8 fresh-frozen (4 M, 4 F; 72 ± 13.7 y) | full | `main2012` |
| Flexor tendon transverse compression | Ogden μ 33.1 kPa (superficial), 35.5 kPa (deep) | 10 fresh-frozen forearms (5 M, 5 F; 30–65 y) | partial | `main2011` |
| Tendon bend through the tunnel | the bend angle is 50–65 % of the wrist angle (R² 0.81–0.96); smallest radius 82–127 mm (means) under a 10 N pinch | 3 healthy men, MRI | abstract | `keir1999` |
| FDP palmar shift with active finger force | 1.7 (0.6) mm active against 0.7 (0.6) mm passive; radius 191 mm in extension | 5 men, 21.8 ± 2.2 y, 3 T | full | `martin2013` |

**Tendon and SSCT motion** (`yoshii2008`, full; 10 fresh-frozen, 5 M and 5 F, 45–91 y, mean 78.3; all four FDS pulled 40 mm at 2 mm/s; Tables 1–2). The last column is computed here.

| Wrist | FDS3 (mm) | SSCT (mm) | Median nerve (mm) | Shear index, mean of ratios (%) | Tendon − SSCT slip (mm) |
|---|---|---|---|---|---|
| 60° extension | 36.3 ± 1.2 | 11.5 ± 2.3 | 8.3 ± 1.8 | 68.7 ± 6.3 | 24.8 |
| Neutral | 33.5 ± 1.3 | 11.9 ± 2.3 | 9.3 ± 2.5 | 64.9 ± 6.6 | 21.6 |
| 60° flexion | 30.7 ± 1.4 | 6.7 ± 2.0 | 5.8 ± 2.3 | 80.3 ± 7.1 | 24.0 |

The paper's shear index is the mean of the per-specimen ratios. The ratio of the means is 68.3, 64.5 and 78.2 % (computed here). The two agree within the spread.

**In living people:**
- From full extension to fingertips on the palm, FDS3 moves 15.6 (SD 5.2) mm and FDP3 28.2 (5.1) mm at the tunnel inlet. That is 14 controls (42 ± 12 y, 36 % M), 7–15 MHz (`filius2015`, full).
- The tendon–SSCT shear index is 22–39 % when gripping tubes (`yoshii2009us`, full; 10 volunteers, 6 M and 4 F, 33.6 y). It is 36.3 % in 22 healthy adults against 47.8 % in CTS (`vandoesburg2012b`, full).

### 1.3 The long head of biceps in the bicipital groove

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Sheath extent | Synovium lines zones 1–2 of the "bicipital tunnel": from the articular margin to the upper border of pectoralis major. Zone 3 (subpectoral) has more empty space; a bottleneck at the 2/3 junction | 12 cadaver shoulders, casting and histology | abstract | `taylor2015` |
| Sheath size | length 36.2 ± 8.4 mm, width 9.4 ± 1.2 mm; continuous with the joint capsule; the same in living subjects | 16 formalin and 1 Thiel shoulders; ultrasound of 28 shoulders (14 healthy) | abstract | `keigo2026` |
| Path lengths from the origin | intra-articular 25.3 mm (17.2–35.5); to the upper border of pectoralis major 84.6 mm (64.6–107.8) | 12 fresh cadavers | abstract | `neviaser2018` |
| Groove width, depth, length | 9.3 ± 1.6, 3.8 ± 0.8, 104.2 ± 13.9 mm; medial wall 53.6 ± 15.2°, opening 77.2 ± 22.4° | 85 dry humeri | full | `radosevic2025` (CC BY-NC-ND) |
| Same | width 8 ± 2 mm, depth 5–6 mm; medial wall angle 48.9 ± 10.3°, opening 82.2 ± 20.6° | 101 dry humeri | full | `rajani2013` (CC BY) |
| Same, review range | width 7.7–11.6, depth 3.7–6.0, length 81–87 mm; narrows about two-thirds of the way down | literature | abstract | `vandeurzen2021` |
| Transverse humeral ligament; tendon width | 20.9 ± 5.2 mm long; tendon 4.28 ± 1.31 (R) and 4.67 ± 1.43 mm (L) wide | 80 cadaver limbs (44 M, 36 F) | abstract | `khan2020thl` |
| Tendon cross-section, healthy cadavers | 63.9 ± 19.8 mm² (largest) | 14 fresh-frozen, 63.6 y | abstract | `ahmad2007` |
| Excursion over the shoulder's range | **24.4 ± 5.2 mm**; from neutral −9.4 ± 3.9 mm (30° extension) to +11.6 ± 5.7 mm (90° flexion + 45° abduction); elbow position had no effect (P > .41) | 10 fresh-frozen forequarters, fluoroscopy | full | `lamplot2020` (CC BY-NC-ND) |
| Excursion, scapular-plane abduction 0–90° | 19.4 ± 5.4 mm | potted humeri | abstract | `mcgahan2013` |
| Pulley force split | normal (stabilising) component 55.2 ± 9.6 % of the resultant in abduction, 39.1 ± 12.4 % in forward flexion; excursion about 12 mm | 8 fresh-frozen, biplane fluoroscopy | abstract | `braun2010` |
| Normal sheath fluid | in **41.4 %** of 304 shoulders (95 % CI 35.6–46.7); 2.1 ± 0.8 mm thick, upper limit 3.4 mm; women 2.2 ± 0.9 mm, men 1.8 ± 0.6 mm | 152 asymptomatic adults (71 M, 81 F; 48.0 ± 14.1 y), 9–12 MHz | full | `wang2018qims` (R14e) |
| Same, earlier | 12 of 151 asymptomatic shoulders (7.9 %) | ultrasound | abstract | `arslan1999` |
| Gliding surface | The pulley-facing side is fibrocartilage; the sliding zone is avascular | histology, arterial injection | abstract | `kolts1994` |

### 1.4 Paratenon

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Achilles paratenon thickness | 0.39 mm in vivo, 0.54 mm in cadavers (no SD in abstract) | 20 volunteers (40 legs); 8 cadavers; high-resolution ultrasound | abstract | `guenoun2024` |
| Same, MRI | healthy 0.85 mm, tendinopathy 1.34 mm; crural fascia 1.11 mm | 60 living subjects; 10 unembalmed legs for histology | abstract | `stecco2014para` |
| Structure | a fibrous layer continuous with the crural fascia, vascular and innervated; hyaluronan-secreting fasciacytes; no complete synovial lining | same | abstract | `stecco2014para` |
| A closed lumen | 5 ml of dye stayed inside the paratenon in 4 of 5 tendons | 3 cadavers | abstract | `ricci2024` |
| Microvacuolar gliding tissue | a polyhedral collagen network that slides without moving the skin; qualitative | 215 in-vivo dissections | abstract | `guimberteau2010jhse`; `guimberteau2025` |
| **FDS slip relative to its paratenon, zone V** | 27.2 % (95 % CI 24.8–29.5) of tendon displacement at 30° wrist extension to 39.9 % (37.3–42.4) at 30° flexion; finger task had no effect | 16 healthy (sex and age not in abstract); colour Doppler ultrasound | abstract | `kociolek2016` |
| Same, in mm | 4.2–6.2 mm for an in-vivo FDS3 excursion of 15.6 mm | computed here (*derived*) | — | — |
| Vincula (local tethers on the finger flexors) | failure 27 N; stiffness 6 N/mm | 12 fresh-frozen fingers | abstract | `stewart2007` |

**Not found.** Any shear modulus of paratenon, and any speckle-tracking of a tendon against its paratenon.

### 1.5 The elbow: distal biceps and triceps

These extend R14e §1.2–1.3 and R10b's footprints. Footprints and lacertus dimensions already registered (`athwal2007`, `eames2007`, `mazzocca2007`, `keener2010`, `balaban2023`, `snoeck2014`, `miller2025`) are not repeated.

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Distal biceps gliding surface | Two avascular fibrocartilage zones (type II collagen) where it wraps the radius; a reticular (type III collagen) gliding surface | 42 tendons, microscopy | abstract | `koch1995` |
| Distal biceps has paratenon, not a synovial sheath | peritendinous latex stayed around the tendon in 18 of 18 | 18 unembalmed elbows (11 M, 7 F; 53–100 y) | abstract | `sellon2014` |
| Wrap and supination moment arm | fully wrapped on the tuberosity at 60° pronation; supination arm 8.2 ± 1.7 (60° supination), 9.6 ± 1.8 (neutral), 5.5 ± 1.4 mm (60° pronation). The text and table disagree on where the minimum lies | 8 men, 61 ± 15 y, simulator at 90° flexion | full | `schmidt2019` (CC BY-NC-ND) |
| "Distal pre-tricipital space" | a virtual space on the medial side of the triceps insertion in **41 of 41** dissections, roofed by a thin strip of long-head tendon; raters could not agree on it on MRI (κ 0.138); no dimensions | 41 fixed elbows (33 M, 8 F); 21 MRIs | full | `akamatsu2020` (CC BY 4.0) |
| Triceps moment arm | 23.9 ± 1.4 mm at 30° flexion falling to 17.4 ± 1.3 mm at 110° (the tendon wraps the trochlea) | 18 subjects, MRI | abstract | `sugisaki2010` |

**Reading (judgement).**
- R14e found no measurement of a subtendinous triceps bursa. `akamatsu2020` now gives a constant medial potential space at the insertion. It is collapsed, like the bursae of R14e, and has no size.
- The triceps tendon's gliding surface over the olecranon is therefore a short, collapsed space beside a broad bonded footprint. That is R14e row 9, unchanged.
- No triceps excursion in millimetres, and no pressure of the tendon on the olecranon, was found.

### 1.6 Geometry sources

| Source | What it has | Licence (as read) | Use |
|---|---|---|---|
| BodyParts3D 4.0 (`bodyparts3d-licence`) | flexor retinaculum (`FJ1471`, in the repository); humerus with its groove; no extensor retinaculum, no sheaths, no bursae | CC BY 4.0 | build the TCL; read the groove from the humerus |
| Z-Anatomy | term lists include "Synovial sheath", "Retinaculum", "Intertubercular sulcus"; whether meshes exist was not checked | CC BY-SA 4.0 (share-alike) | not for committed geometry; a local reference only |
| Published measurements (1.1–1.3) | retinaculum extents, compartment widths, groove dimensions, sheath lengths | — | parametric build (section 7.3) |

No open segmentation of any tendon sheath or of the extensor retinaculum was found.

## 2. Gliding resistance and friction, measured

### 2.1 The method

- The Mayo rig: a dead weight F1 (4.9 N) on the distal tendon and an actuator pulling the proximal end at 2 mm/s. The cable angles are 30° and 20°, a "50° arc of contact", in saline (`moriya2012`, `sun2008`, full).
- The papers define the mean gliding resistance as MGR = (F2f − F2e)/2 over the flexion and extension strokes, and the peak gliding resistance (PGR) as the peak of F2f − F1 (`zhao2011`, `taguchi2009`, full).
- **Computed here.** With the capstan relation, F2f = F1 e^(μθ) and F2e = F1 e^(−μθ). So MGR = F1 sinh(μθ), and μ = asinh(MGR/F1)/θ. This is our derivation. The exact form of Uchiyama's correction (`uchiyama1995`, `uchiyama2008`) could not be read.
- The 50° is the cable's angle, not a measured arc on the pulley. The μ below are therefore approximate.

### 2.2 Values

| Pair | Gliding resistance | μ | Subjects, conditions | Depth | Source |
|---|---|---|---|---|---|
| Human FDP in A2 | MGR 0.19 ± 0.11 to 0.26 ± 0.08 N (6 groups) | 0.044–0.061 (computed here) | 60 FDP from 15 fresh-frozen cadavers (7 M, 8 F; 80.6 y, 61–97); 4.9 N, 50°, 2 mm/s, saline | full | `moriya2010` |
| Same | PGR 0.60–0.69 N | — | 36 fingers, 13 cadavers (6 M, 7 F; 70 y, 26–91) | full | `moriya2012` |
| Same, review | — | "around 0.02 to 0.03" | — | full | `amadio2013` |
| Human FDP, A1–A2, by finger ulnar deviation | 0.40 ± 0.13 (0°) rising to 1.02 ± 0.30 N (60°) | — | 32 fingers | abstract | `taguchi2006` |
| Human FDP: temperature, speed, load | higher at 4 °C than 36 °C; no speed effect (2–12 mm/s); proportional to load (2.45–14.7 N) | — | 40 FDP, 10 cadavers | abstract | `moriya2011` |
| Human FPL in A1 + oblique pulley | 0.22 ± 0.08 N | — | 10 thumbs | abstract | `kutsumi2006` |
| Human palmaris longus (extrasynovial) in A2 | 0.52 ± 0.22 N | 0.12 (computed here) | 14 digits, 14 cadavers | abstract; as quoted in `taguchi2009` | `uchiyama1997b` |
| Canine FDP | 0.057–0.063 N (6 groups, before treatment) | 0.014 (computed here); 0.016 ± 0.005 (`uchiyama2008`) | 42 tendons, 11 dogs | full | `sun2008` |
| Canine palmaris longus | 0.087 ± 0.021 N | 0.020 | 40 tendons | abstract | `tanaka2006pl` |
| Rabbit flexor | — | static 0.072 ± 0.023, kinetic 0.039 ± 0.014; independent of load | — | abstract | `moro-oka1999` |
| Chicken FDP in its sheath, tribometer | — | 0.04–0.05 in PBS (0.06–0.08 after 500 cycles); 0.012 with hyaluronan + lipid | up to 6 tendons per treatment | full | `lin2019` (CC BY-NC manuscript) |
| **Wrist:** EPL and EDC II under the extensor retinaculum | 0.16 ± 0.08 and 0.11 ± 0.06 N; EPL highest at 60° flexion | — | 15 cadavers, 7 wrist positions | abstract | `kutsumi2004` |
| APL, EPB in the first compartment | 0.15–0.21 N overall; EPB with a septum 0.51 N at 60° flexion; APL 0.33 N at 60° flexion | — | 15 wrists | abstract | `kutsumi2005` |
| EDM, EDC III | 0.13 ± 0.03 and 0.09 ± 0.03 N; higher in ulnar deviation and pronation | — | 8 cadavers | abstract | `tanaka2006edm` |
| ECU | fell after TFCC injury; no numbers | — | 6 wrists | abstract | `domire2009` |
| FDS3 in the carpal tunnel | rises with tunnel pressure, significant above 60 mmHg; values in a figure | — | 8 wrists (5 M, 3 F; 76 y) | full | `zhao2011` |
| FDS3, SSCT intact against cut | intact 780 (686–1149) mN slow, 1387 (1068–3050) mN fast; cut 73 and 266 mN; contact friction 48 ± 16 and 55 ± 16 mN; stiffness 136 and 213 mN/mm | — | 8 hands (4 pairs), 74 y (57–83); 0.49 N weight, 2 and 60 mm/s; excursion 18.4 mm | full | `filius2017` |
| FDS3 frictional work | +58 % from 50 to 150 mm/s; +93 % from 10 to 40 N in 30° wrist flexion | — | 8 arms | abstract | `kociolek2015` |
| **Shoulder:** long head in its groove | 0.41, 0.40, 0.36, 0.32, 0.28 N at 15–75° abduction under 4.9 N; zero or "negative" in adduction | apparent 0.076–0.11 if the arc is 42.9° (*derived*, lead) | 9 shoulders, 68 y (47–84) | abstract | `heers2003` |
| In vivo, climbers' fingers | friction = 9 % of eccentric PIP force | — | 51 hands, 26 men | abstract | `schweizer2003` |

### 2.3 Composite (judgement, with ranges)

| Pair | μ | Range | Why |
|---|---|---|---|
| Intrasynovial tendon in a healthy synovial sheath or pulley (human) | **0.03** | 0.015–0.06 | The human rig inversion (0.044–0.061) is an upper estimate, because the true arc on the pulley exceeds the 50° cable angle and MGR includes non-capstan terms. The review's 0.02–0.03 and the tribometer's 0.04–0.05 bracket it. The canine 0.014–0.016 is the floor. Cadaver tissue (donors 70–81) is if anything worse than young living tissue (`moriya2011`: colder is worse) |
| Extrasynovial (paratenon-covered) tendon on bone or a pulley | **0.1** | 0.06–0.12 | Human PL is 2.1 times FDP (computed here); the long head 0.08–0.11 (derived, lead) |
| Carpal tunnel flexors | not a μ: the SSCT law (2.4) plus μ 0.03 contact | — | `filius2017`: the SSCT carries about 90 % of the resistance at full excursion |

**Not a model input:** values after 500–1000 cycles in saline (wear of the cadaver surface, a 190–400 % rise). That is an artefact of the test, not of the living sheath (`taguchi2008`, `taguchi2009`).

### 2.4 The SSCT as an interface (*derived*; computed here)

The area is **assumed**: a 5 mm tendon's circumference over 12.7 mm (the tunnel length, `pacek2010ct`) to 25 mm (the SSCT beyond it), giving 199–393 mm².

| Quantity | From `filius2017` | Over 393 mm² | Over 199 mm² |
|---|---|---|---|
| Mean shear at full excursion, slow | 780 mN | 2.0 kPa | 3.9 kPa |
| Same, fast | 1387 mN | 3.5 kPa | 7.0 kPa |
| k_t (whole-tendon secant) | 136–213 mN/mm | 3.5–5.4 × 10⁵ Pa/m | 6.8 × 10⁵ – 1.1 × 10⁶ Pa/m |

Reading (judgement):
- The SSCT strength is 23 kPa (`osamura2007`, abstract). The mean shear at full excursion is a tenth to a third of that. This fits damage beginning at 60–90 % of excursion (`vanhees2012`, `filius2014`) only if the shear is concentrated, as it is near the SSCT's attachments.
- For the model: **τ_max ≈ 3 kPa (2–7), k_t ≈ 6 × 10⁵ Pa/m (3.5 × 10⁵ – 1.1 × 10⁶)**. Rate dependence: the fast-pull force is about 1.8 times the slow one.
- **This is ten times R14i's loose tissue** (τ_max 300 Pa), and k_t is lower than R14i's 2 × 10⁶. The SSCT is a thicker, tethered layer and must not share the default.

## 3. Synovial fluid and lubrication in sheaths

| Item | Finding | Depth | Source |
|---|---|---|---|
| Human sheath fluid | hyaluronate and proteins "similar to … normal joint fluid"; no numbers; volume not found | abstract | `hagberg1992` |
| Rabbit sheath | HA similar to normal human sheath and joint fluid; injected HA diluted towards about 10 mg/ml in 24 h | abstract | `hagberg1991` |
| Viscosity of sheath fluid | **not found**. The joint-fluid rheology of R14e (`rainer1985`, 6–60 Pa·s at zero shear) is the nearest | — | — |
| Lubricin's place | on the tendon surface and between fibre bundles, more where shear and compression are high; also on the A2 pulley (canine) | abstract | `sun2006lub` |
| Same, bovine | mainly on the surface of fibrocartilage zones; more with age | abstract | `rees2002` |
| Which surface layer lowers friction (canine FDP) | gliding resistance rose 0.064 → 0.075 (phospholipase C), 0.086 (lipid solvent), 0.098 N (solvent + trypsin); hyaluronidase not different from control | full | `sun2008` |
| Same, human | hyaluronidase raised gliding resistance | abstract | `uchiyama1997a` |
| Lubricin knockout (mouse) | 8.53 ± 2.80 (wild type), 9.39 ± 2.55 (heterozygous), 13.3 ± 3.73 mN (knockout); ratio 1.56 (computed here) | full | `hayashi2013` (CC BY 4.0) |
| Hyaluronan injected into the first compartment | friction 18.7 % below saline | abstract | `rotem2026` |
| Regime | no speed effect over 0.5–2 mm/s (`lin2019`) and 2–12 mm/s (`moriya2011`): boundary lubrication. Tribometer work on bovine tendon finds a fluid film at mid-substance and mixed or boundary lubrication at the fibrocartilage | full; abstract | `lin2019`; `theobald2012` |

**Reading (judgement).**
- A healthy sheath runs in boundary lubrication: molecular layers of lubricin, phospholipid and hyaluronan on the two surfaces.
- That is why μ does not depend on speed and is proportional to load (`moriya2011`). It is the Coulomb law, not a viscous law.
- R14e's squeeze-film argument for the bursae applies equally to the sheath's fluid space: the normal is effectively tied (bilateral) on movement timescales.
- A viscous term would be negligible, as R14e found. A 2 mm film of fluid in the long-head sheath sits in its recesses, not under the loaded contact.

## 4. How sheaths and retinacula constrain the path

| Structure | Function, measured | Source (depth) |
|---|---|---|
| TCL (flexor retinaculum) | excursion +25 % (FDP), +20 % (FDS) after release, = 5.4 ± 1.2 and 5.5 ± 1.3 mm of bowstringing; implied baseline excursion 21.6 and 27.5 mm (computed here) | `kline1992` (abstract) |
| TCL | excursion rises only after about 20–30° of wrist flexion; open +26/+18 %, endoscopic +21/+15 % | `kiritsis1995` (abstract) |
| TCL, in vivo | canal contents move palmar by 3.5 ± 1.9 mm after release; canal volume +24.2 ± 11.6 % | `richman1989` (abstract; 15 hands of 12 patients) |
| Extensor retinaculum | ECRB bowstringing 12 mm, lag 7° when fully removed; EDC 9 mm and 12° (proximal two-thirds removed), 14 mm and 18° (distal two-thirds), about 61 mm and 80° (all). The distal part matters most | `brody2015` (abstract; 6 cadavers) |
| Extensor retinaculum, simulator | Z-plasty release of compartments 2–5: ECRB force −30 % or more in extension and −20 % in ulnar deviation; FCR +15 % in radial deviation; repairing the transverse layer without the septa did not restore it | `shah2020` (full, CC BY 4.0; 9 fresh-frozen) |
| First compartment | APL 7.7 → 9.9 mm, EPB 7.3 → 9.48 mm after release (+29 %, +30 %, computed here); Z-plasty restores 8.0 and 7.84 mm | `gupta2021` (full, CC BY; 6 fresh-frozen) |
| Wrist moment arms | roughly constant through flexion–extension and deviation; ECU's flexion–extension excursion falls from 10 to 4 mm from neutral to pronation | `horii1993` (abstract) |
| Long-head pulley | normal component 39–55 % of the resultant (abduction against forward flexion) | `braun2010` (abstract) |

**Contact pressure on a pulley** (computed here; p = T/(R·w), a belt on a drum; the widths are **assumed**):

| Pulley | Tension | Radius | Width | Pressure | Shear at μ 0.03 |
|---|---|---|---|---|---|
| FDS on the TCL | 10–40 N (`kociolek2015`'s range) | 127–82 mm (`keir1999`) | 5 mm | 16–98 kPa | ≤ 2.9 kPa |
| Long head over the humeral head | per 100 N | 22.9 mm (the model's sphere) | 4.5 mm (`khan2020thl`) | 970 kPa (line load 4.4 N/mm) | 29 kPa |

No measured tendon-on-pulley pressure was found anywhere. `lin2019` states that none exists in vivo.

**How models do it** (`garner2000-obstacle-set`, `holzbaur2005`, `sueda2008`; R12b §2):
- *Obstacle sets* (spheres, cylinders) and *via points* are frictionless pulleys in the 1-D layer.
- Sueda's *sliding constraint* lets a tendon pass through a body-fixed point along its axis, with the two transverse directions held, by Lagrange multipliers. It is also frictionless (`sueda2008`, partial, §3.3–3.4).
- `glenday2021` (abstract) adds carpal-tunnel frictional work to a wrist model.
- No finite-element model of a tendon sliding in a sheath was found.

## 5. Does it matter, and when

### 5.1 By motion (judgement, quantified where possible)

| Motion | Sheath involved | What matters | Size |
|---|---|---|---|
| Elbow curl (today's 3-D sim) | none (the elbow has no synovial sheath) | paratenon around the distal biceps and triceps; the bursae (R14e) | covered by R14e and R14i |
| Elbow curl, line model | long-head sheath (the tendon spans the shoulder) | capstan loss at the humeral wrap | 2.3 % of tension at μ 0.03 (about 3 N of an assumed 130 N); 9.4 % at μ 0.12 (computed here) |
| Shoulder flexion and abduction | long-head sheath | path in the groove (24.4 mm excursion, `lamplot2020`); friction 0.28–0.41 N at 4.9 N | path essential; friction a few % |
| Wrist flexion and extension | all six dorsal compartments; the TCL and bursae | **path**: release changes excursion 20–30 % and force 20–30 %. Friction: e^(μθ) − 1 = 2.4–4.6 % at 85.6° for μ 0.016–0.03 | path first order; friction second order |
| Finger flexion (not modelled; the hand is one body) | radial and ulnar bursae, SSCT | SSCT about 0.8–1.4 N per tendon at full excursion | relevant only with moving fingers |
| Forearm rotation | ECU subsheath; biceps at the tuberosity | ECU held in its groove (3.3 mm of travel); the biceps wrap (R14e) | path |

### 5.2 Simplifications that are justified

- **The line model's frictionless pulleys are adequate for moments.** Friction changes tension by ≤ 5 % over the wraps the model has, at μ ≤ 0.03 (section 5.4). That is inside the scatter of moment-arm data (`gonzalez1997`, `garland2018`). Friction should be an option, used to check direction-dependent force (eccentric against concentric; `schweizer2003`'s 9 %).
- **The sheath's fluid needs no body.** It is a collapsed space under boundary lubrication (R14e §4.1; section 3).
- **The wrist tendons as rods, routed by sliding constraints** (R12b §2.4; Sueda), until the wrist tendons become 3-D bodies (R14k round B6).
- **The SSCT can be lumped** into one interface law per tendon. It is far thinner (0.5 mm) than any lattice cell.

### 5.3 What must not be simplified

- **The path through each retinaculum.** One holding point per compartment, carried by the right body, at the measured place. R14k already found that ECU's sign of action depends on where its sheath holds it.
- **The carpal-tunnel SSCT's tethering.** Once fingers move, it is ten times stiffer in shear than loose tissue (2.4).

### 5.4 Turn angles in the model (computed here, `r18g_model_turns.py`)

These are the angles between the incoming and outgoing segments at each holding point of `arm.json`, in its reference pose. They are lower bounds: the wrapping surfaces add their own turn, and wrist motion adds about the wrist angle times 0.5–0.65 for the flexors (`keir1999`) and up to the wrist angle for the extensors.

| Muscle | Turn (deg) | Measured comparison |
|---|---|---|
| biceps long head, humeral point | 42.9 | — |
| EPL, radial point (Lister's tubercle) | 26.2 | 13.5–55° by posture (`grechenig2025`) |
| ED, second point | 25.6 (85.6 with 60° added) | — |
| EPB / APL | 24.4 / 17.8 | — |
| FPL | 6.0, 28.8 | — |
| ECU | 15.6 | — |
| FDP / FDS / FCR | 6.4, 8.2 / 3.6, 4.1 / 9.9 | — |

Capstan change e^(μθ) − 1 (computed here):

| μ | 42.9° | 85.6° |
|---|---|---|
| 0.016 | 1.2 % | 2.4 % |
| 0.03 | 2.3 % | 4.6 % |
| 0.06 | 4.6 % | 9.4 % |
| 0.12 | 9.4 % | 19.6 % |

## 6. Validation targets

| Target | Mark | Source (depth) | Needs |
|---|---|---|---|
| Long-head excursion over the shoulder range | 24.4 ± 5.2 mm; −9.4 to +11.6 mm by posture; no elbow effect | `lamplot2020` (full) | line model, shoulder moving; a geometry check |
| EPL turn at Lister's tubercle | 13.5–55° by wrist and thumb posture | `grechenig2025` (full) | line model (thumb posture fixed in the one-piece hand: the wrist part only) |
| Flexor bend through the tunnel | bend angle 50–65 % of the wrist angle; radius ≥ 82 mm | `keir1999` (abstract) | line model with a wrist that moves |
| TCL as pulley | removing the flexor holding point adds 20–25 % to excursion from about 20–30° of flexion | `kline1992`, `kiritsis1995` (abstract) | a "release" switch on the holding point |
| Extensor retinaculum as pulley | ECRB force −20 to −30 % with compartments 2–5 released, in the simulator's loading | `shah2020` (full) | the same switch; a matched simulator case |
| ECU in its groove | travel ≤ about 3 mm intact; not beyond the border prone, 39.5 % beyond supine | `shoap2024`, `petchprapa2016` (abstract) | ECU's two holding points (R14k) |
| Tendon–SSCT slip | 21.6–24.8 mm of slip for 30.7–36.3 mm of FDS excursion; shear index 65–80 % by wrist angle (cadaver), 22–39 % in vivo | `yoshii2008`, `yoshii2009us`, `vandoesburg2012b` (full) | moving fingers; the SSCT law |
| FDS3 resistance in the tunnel | 0.78 N slow, 1.39 N fast at full excursion; about 50 mN contact friction with the SSCT cut | `filius2017` (full) | the SSCT law and μ |
| Friction share in vivo | eccentric − concentric force difference 9 % of PIP force; 14.5 % at the wrist | `schweizer2003` (abstract) | the capstan option, both directions |
| Normal-sheath appearance | long-head sheath fluid ≤ 3.4 mm; no other sheath distended | `wang2018qims` (full) | a volume-constrained gap option (R14e) only if pathology is ever modelled |

## 7. Proposed representation

### 7.1 How sheaths fit the contact and interface framework

| # | Pair | Law (R13c and P10 names) | Parameters (healthy) | Brackets | Basis |
|---|---|---|---|---|---|
| G1 | Tendon inside a synovial sheath (each dorsal compartment; FCR; the long head in its groove) against the retinaculum–bone tunnel | **S, T0** (`interfaces=shared-free`): tied normal, frictionless. The tied normal *is* the retinaculum's job: the tendon cannot lift off (no bowstringing) | g₀ = 0 (collapsed space); the penalty as P10 | (a) Coulomb μ 0.03 (0.015–0.06), new law (7.2); (b) "release": swap the interface for unilateral contact (C) or none, to reproduce the release experiments | sections 1–4 |
| G2 | Flexor tendons against each other and the tunnel walls, through the SSCT | **S, T1** (`interfaces=shared` with its own constants): saturating shear | k_t 6 × 10⁵ Pa/m (3.5 × 10⁵ – 1.1 × 10⁶); τ_max 3 kPa (2–7) (*derived*) | T1v (rate: ×1.8 fast against slow); plus μ 0.03 on the contact | 2.4 |
| G3 | Paratenon tendons (distal biceps along its free length; triceps tendon over the posterior arm; the wrist tendons proximal to the retinaculum) against neighbours | **S, T1** (`interfaces=shared`), R14i's loose-tissue law | k_t 2 × 10⁶ Pa/m, τ_max 300 Pa (R14i) | T0; Coulomb μ 0.1 where the tendon lies on bone | 1.4; R14i |
| G4 | Retinaculum (TCL; extensor retinaculum with septa) | membrane (R12b) **bonded** (ties, `tie.rs`) to bone along its attachments and septa | TCL: atlas `FJ1471`, thickness 1.5–2.5 mm, in-plane moduli as R10a, compressive Ogden μ 97 kPa (`main2012`); extensor retinaculum: parametric (7.3) | — | 1.1, 1.2 |
| G5 | Distal biceps tendon on the tuberosity, ulna and supinator | **C**, frictionless, as R14e row 10 | — | Coulomb μ 0.03–0.1 | R14e; 1.5 |
| G6 | Triceps tendon over the olecranon tip, and the pre-tricipital space | **S, T0** over the tip patch; bonded over the footprint (R14e row 9) | patch now anchored on `akamatsu2020`'s medial space | C | 1.5 |
| G7 | Sheath fluid | no body; R14e's volume-constrained gap is the pathology option (tenosynovitis) | healthy long-head fluid ≤ 3.4 mm | — | 1.3, 3 |

**In the 1-D layer** (`models/arm/arm.json`, the line paths):

| # | Item | Proposal |
|---|---|---|
| L1 | Holding points and wraps | keep them frictionless (they already are the sheaths' path constraint) |
| L2 | Optional capstan factor | Across each wrap or holding point tagged as sheathed, the tension on the side towards the muscle is T_m = T_b · exp(μ θ · sgn(v)), with θ the path's turn there and v the tendon's sliding speed. Regularise sgn(v) as v/√(v² + ε²) |
| L3 | Defaults for L2 | μ 0.03 for synovial sheaths; 0.1 for the long head (judgement between the synovial value and `heers2003`'s apparent value); off by default |
| L4 | Effect of L2 | Concentric and eccentric forces then differ, as `schweizer2003` measured. The moment changes by at most a few per cent (5.4) |

### 7.2 The one new law: Coulomb friction on a tied interface

The case for it:
- P10's laws are elastic. Friction is dissipative, so it cannot be an energy of the positions alone.
- The standard way to keep one minimisation per step is an incremental potential, lagged in the normal force as in IPC (R12b §3.4). For each point and step:
  - D = μ p̄ A f(|Δs|), with p̄ the normal pressure from the previous Newton iterate or step, Δs the tangential slip increment over the step, and f a smoothed absolute value (f(x) = √(x² + ε²) − ε).
  - It is convex in Δs, and its gradient is the regularised Coulomb traction.
- With the tied normal the pressure p is the penalty force k (g − g₀). It can be negative (suction). Friction should use max(p, 0) **(judgement)**.

When to build it:
- Only when the wrist or the shoulder is simulated in 3-D.
- In the elbow curl it changes nothing measurable: R14e §3 found under 0.1 N at the bicipitoradial bursa.

### 7.3 Build steps (proposed order)

1. **Now, line model only.** Tag each existing holding point and wrap that lies in a sheath:
   - the six compartments, the carpal tunnel and FCR's tunnel;
   - the long head's humeral sphere and cylinder.

   Add the L2 option (off by default). Test it: with μ = 0 every output is bit-exact; with μ = 0.03 concentric tension exceeds eccentric by e^(2μθ).
2. **With the wrist moving (line model).**
   - Place one holding point per compartment from the measured extents, not one shared cylinder. Take the retinaculum's span from 23.9 mm proximal to 5.8 mm distal to the radial styloid and from 2.4 mm proximal to 17.9 mm distal to the ulnar styloid (`azad2022`). Take the first compartment at 19.7–7.6 mm proximal to the styloid tip (`pasiphol2024`).
   - Check against `grechenig2025` (EPL), `keir1999` (flexor bend), `shoap2024` (ECU) and the release experiments (a switch that removes a holding point).
3. **Parametric retinacula (3-D geometry, when the wrist tendons become bodies).**
   - The TCL from the atlas `FJ1471`.
   - The extensor retinaculum as a 1.7 mm band (`massaki2013`, abstract; 0.49 mm over the first compartment, `pasiphol2024`), bonded to the radius by six septa at the compartment borders.
   - The sheath surface is the shared surface between the tendon and that band plus the bone groove. It is gap-free by construction: build the tendon from the tunnel, not the tunnel from the tendon. That avoids P10's rest-gap failure.
4. **Interfaces:** G1–G3 as in 7.1, using `interfaces=shared-free` and `interfaces=shared` with per-pair constants. **That needs per-pair law selection**, which P10's single global law does not yet have.
5. **Coulomb (7.2)**, only then.

## 8. Proposed measurement rows

For a new table `reference/measurements/k_multi_tendon_sheaths_gliding_r18g.csv`, with the header of `k_multi_bursae_fat_pads_retinacula_r10a.csv`. Columns: quantity, group, value, unit, spread, spread_type, n, condition, locator, read_depth, note, source_id. NC and NC-ND sources: derived values only, in our words.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
FDP mean gliding resistance in A2 (lowest of 6 groups),"FDP-A2 pulley, human cadaver",0.19,N,0.11,SD,10,"60 FDP from 15 fresh-frozen cadavers (7 M 8 F), 80.6 y (61-97); 4.9 N dead weight, 50 deg arc, 2 mm/s, saline, 1 cycle, before repair",Table 1,full,"groups 0.19-0.26 N; mu 0.044-0.061 computed here by asinh(MGR/F1)/theta",moriya2010
FDP mean gliding resistance in A2 (highest of 6 groups),"FDP-A2 pulley, human cadaver",0.26,N,0.08,SD,10,as above,Table 1,full,,moriya2010
FDP peak gliding resistance in A2,"FDP-A2 pulley, human cadaver",0.60-0.69,N,0.18-0.21,SD,36 fingers (13 cadavers),"13 fresh-frozen cadavers (6 M 7 F), 70 y (26-91); rig as above",Table 1,full,,moriya2012
tendon-pulley friction coefficient (review),"FDP-A2, human",0.02-0.03,1,,range,not stated,review of Uchiyama 1995/1997,Gliding resistance section,full,,amadio2013
canine FDP gliding resistance before treatment,"canine FDP-proximal pulley",0.059,N,0.0075,SD,7,"42 tendons, 11 dogs, frozen -20 C; 4.9 N, 50 deg, saline",Results,full,groups 0.057-0.063 N; mu 0.014 computed here,sun2008
canine FDP gliding resistance after solvent + trypsin,"canine FDP-proximal pulley",0.0978,N,0.0105,SD,7,as above,Results and Fig. 3,full,"control 0.0638; phospholipase C 0.0748; solvent 0.0862; hyaluronidase not different",sun2008
mouse deep digital flexor gliding resistance wild type,"mouse intrasynovial tendon",8.53,mN,2.80,SD,12,"18 mice 15-17 weeks; 5 g weight, 50 deg, 0.25 mm/s, 4 mm, saline, 3rd cycle",Results,full,"Prg4 -/- 13.3 +/- 3.73 mN (ratio 1.56); heterozygous 9.39 +/- 2.55",hayashi2013
chicken FDP friction coefficient in sheath (PBS),"chicken FDP-sheath, tribometer",0.04-0.05,1,,range,up to 6 per treatment,"applied normal load 0.4 and 0.8 N; 0.5-2 mm/s; no speed effect",Results,full,"0.06-0.08 after 500 cycles; HA + lipid 0.012",lin2019
FDS3 force to full excursion with SSCT intact (slow),"FDS3 in carpal tunnel, human cadaver",780,mN,686-1149,range (median),4,"8 hands (4 pairs; 2 male pairs), 74 y (57-83); 0.49 N distal weight; 2 mm/s; 20 C saline drip; excursion 18.4 mm (16.4-21.3)",Table 1,full,"60 mm/s 1387 (1068-3050) mN; SSCT divided 73 and 266 mN; stiffness 136 and 213 mN/mm",filius2017
FDS3 contact friction with SSCT divided,"FDS3 in carpal tunnel, human cadaver",48,mN,16,SD,4,as above at 2 mm/s,Table 2,full,55 +/- 16 mN at 60 mm/s,filius2017
tendon-SSCT slip at 60 deg wrist flexion,"FDS3 and SSCT, human cadaver",24.0,mm,,computed from means,10,"10 fresh-frozen (5 M 5 F), 45-91 y (78.3); all FDS pulled 40 mm at 2 mm/s; fluoroscopy",Tables 1-2,full,"computed here from 30.7 and 6.7 mm; shear index 80.3 +/- 7.1 % (mean of ratios)",yoshii2008
FDS3 and FDP3 excursion in vivo,"flexor tendons at carpal tunnel inlet, healthy",15.6,mm,5.2,SD,14,"14 controls, 42 +/- 12 y, 36 % M; 7-15 MHz; full extension to fingertips on palm",Tables 1-2,full,FDP3 28.2 +/- 5.1 mm,filius2015
SSCT thickness next to FDS3,"carpal tunnel SSCT, healthy",0.46-0.50,mm,,range of level means,34,"34 healthy (17 M 17 F), 34.3 y (22-67); 15 MHz longitudinal; three levels",Results,full,CTS 0.60-0.63 mm,vandoesburg2012a
"SSCT interface shear limit tau_max (derived)","carpal tunnel SSCT (model value)",3,kPa,2-7,range,not applicable,"from filius2017 forces over an assumed 199-393 mm2",this report 2.4,derived,model input,r18g
"SSCT interface stiffness k_t (derived)","carpal tunnel SSCT (model value)",6e5,Pa/m,3.5e5-1.1e6,range,not applicable,"from filius2017 stiffness over an assumed 199-393 mm2",this report 2.4,derived,model input,r18g
"friction coefficient, intrasynovial tendon in sheath (composite)","tendon-sheath, human (model value)",0.03,1,0.015-0.06,range,not applicable,"composite of moriya2010, amadio2013, lin2019, sun2008",this report 2.3,derived,model input,r18g
EPL gliding resistance under extensor retinaculum,"EPL third compartment, human cadaver",0.16,N,0.08,SD,15,7 wrist positions,Abstract,abstract,"EDC II 0.11 +/- 0.06 N; EPL highest at 60 deg flexion",kutsumi2004
LHB gliding resistance in groove at 15 deg abduction,"long head of biceps, human cadaver",0.41,N,,not in abstract,9,"9 shoulders, 68 y (47-84); 4.9 N load",Abstract,abstract,"0.28 N at 75 deg; zero or negative in adduction",heers2003
LHB excursion over shoulder range,"long head of biceps, human cadaver",24.4,mm,5.2,SD,10,"10 fresh-frozen forequarters, fluoroscopy, zone 3",Table 1,full,"-9.4 to +11.6 mm by posture; no elbow effect",lamplot2020
LHB sheath fluid detection rate,"long head of biceps sheath, healthy",41.4,%,35.6-46.7,95% CI,304 shoulders (152 subjects),"152 asymptomatic adults (71 M 81 F), 48.0 +/- 14.1 y; 9-12 MHz",Table S1,full,"thickness 2.1 +/- 0.8 mm, upper limit 3.4 mm; F 2.2, M 1.8 mm",wang2018qims
EPL angle at Lister's tubercle (largest),"EPL, human cadaver",55,deg,,no SD,20 limbs,"10 Thiel-embalmed cadavers; radial deviation with thumb abduction",Results,full,"46 deg wrist extended + abducted; 13.5 deg ulnar deviation + adducted",grechenig2025
extensor retinaculum extent proximal to radial styloid,"extensor retinaculum, human cadaver",23.9,mm,2.9,SD,12,"12 preserved right wrists (3 M 9 F)",Abstract,abstract,"distal 5.8 +/- 2.6; ulnar side 2.4 proximal, 17.9 distal to ulnar styloid",azad2022
first dorsal compartment length,"first extensor compartment, human cadaver",14.8,mm,3.2,SD,87,"44 embalmed Thai cadavers (22 M 22 F)",Results,full,"retinaculum 0.49 +/- 0.14 mm thick; septum in 59.8 %",pasiphol2024
ECU subsheath proximal extent,"ECU subsheath, human cadaver",10.2,mm,2.7,SD,12,fresh-frozen limbs,Abstract,abstract,"width 8.9-9.0 mm; ECU travel 3.32 +/- 4.24 mm intact, 5.42 cut",shoap2024
FDS relative motion to paratenon at 30 deg wrist flexion,"FDS zone V, healthy in vivo",39.9,% of tendon displacement,37.3-42.4,95% CI,16,colour Doppler ultrasound with motion capture,Abstract,abstract,27.2 % at 30 deg extension,kociolek2016
Achilles paratenon thickness in vivo,"Achilles paratenon, healthy",0.39,mm,,not in abstract,40 legs (20),high-resolution ultrasound,Abstract,abstract,0.54 mm in 8 cadavers,guenoun2024
TCL release bowstringing (FDP),"flexor tendons, human cadaver",5.4,mm,1.2,SD,not in abstract,fresh-frozen,Abstract,abstract,"excursion +25 % FDP, +20 % FDS (5.5 +/- 1.3 mm)",kline1992
ECRB force change after extensor retinaculum release (extension),"wrist simulator, human cadaver",-30,%,,more than,9,"9 fresh-frozen; Z-plasty of compartments 2-5; 50 deg flexion to 30 deg extension",Text and Fig. 1,full,-20 % in ulnar deviation; FCR +15 % in radial deviation,shah2020
```

Subject metadata for `subjects/connective-tissue.toml` (proposed, not written):
- `moriya2010`: 15 donors, 7 M and 8 F, 80.6 y.
- `moriya2012`: 13 donors, 6 M and 7 F, 70 y.
- `filius2017`: 4 pairs, 74 y.
- `yoshii2008`: 10 donors, 5 M and 5 F, 78.3 y.
- `filius2015`: 14 living adults, 42 y.
- `vandoesburg2012a`: 34 living adults, 17 M and 17 F.
- `lamplot2020`: 10 forequarters.
- `wang2018qims`: 152 living adults.
- `grechenig2025`: 10 Thiel-embalmed donors.
- `pasiphol2024`: 44 donors, 22 M and 22 F.
- `hayashi2013`: 18 mice.
- `sun2008`: 11 dogs.

## 9. Known, unknown, and access

| Known well enough to use | Known as a bound or lead | Unknown |
|---|---|---|
| Human FDP–pulley gliding resistance (cadaver); canine baselines; lubricant roles; carpal-tunnel tendon and SSCT motion; SSCT whole-tendon resistance; long-head excursion and normal sheath fluid; retinaculum function from release tests; EPL turn; groove dimensions | μ for human tissue (rig inversion, review); wrist extensor gliding values (abstracts); long-head friction (abstract); paratenon thickness and slip (abstracts); retinaculum extents (abstracts) | sheath extents beyond the retinacula in mm; sheath fluid volume and viscosity; any tendon–pulley contact pressure; paratenon shear stiffness; triceps excursion and olecranon pressure; distal biceps excursion in mm; dimensions of the pre-tricipital space |

## 10. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| A retinaculum is a pulley | A tendon held near the bone keeps a constant moment arm; release lets it bowstring, and excursion and force change by 20–30 % | moment arms; wrapping surfaces (line model chapters) |
| The capstan equation | Tension changes by e^(μθ) over a wrap; why a sheath's friction costs a few per cent and the direction of sliding matters | statics of a rope; friction |
| Measuring friction you cannot touch | The dead-weight rig, MGR = F1 sinh(μθ), and why the cable angle is not the arc | the capstan equation |
| Boundary lubrication | Lubricin, phospholipid and hyaluronan layers; speed independence; why the sheath does not float on fluid | R14e's squeeze film; viscosity |
| Tethered sliding: the carpal tunnel | A tendon slipping 20–25 mm past a layer that stretches only 7–12 mm; a saturating law ten times stiffer than loose tissue | R14i's bounded shear law |
| Friction as an incremental potential | Why dissipation needs a step-wise potential, lagged normal force, smoothed |Δs| | energy methods, the solver chapters |

## 11. Proposed labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| Capstan | sets μ, θ and the load; pulls the rope one way, then the other | concentric and eccentric tension differ by e^(2μθ); a few per cent at tissue μ | closed form |
| Reading the Mayo rig | is given F1, F2f and F2e from a "measurement"; recovers μ for a 50° and a true 70° arc | the sensitivity of μ to the assumed arc | closed form |
| Cut the retinaculum | a 2-D wrist with one extensor tendon and a holding point; removes the point, flexes the wrist | the moment arm grows and the tendon bowstrings; excursion changes by tens of per cent | a few hundred points |
| Tendon in a tethered sleeve | a 1-D tendon sliding in a sleeve tied at its ends by a saturating layer | slip against stretch, as `yoshii2008`; damage once past the layer's range | 1-D, about 200 cells |

## 12. Proposed Lean statements

| Statement | Can it be proved honestly? |
|---|---|
| For a rope on a fixed curve with Coulomb friction, dT/ds = μ κ T along the slip gives T(θ) = T₀ e^(μθ) | yes (a linear ODE; Mathlib) |
| For a dead-weight rig with F2f = F1 e^(μθ) and F2e = F1 e^(−μθ): (F2f − F2e)/2 = F1 sinh(μθ); asinh inverts it uniquely for μθ ≥ 0 | yes |
| The smoothed friction dissipation μ p A (√(Δs² + ε²) − ε) is convex in Δs and its gradient's magnitude is below μ p A | yes |
| With frictionless holding points the line model's tension is the same on both sides of each point (no dissipation) | yes, given the model's statics |
| That μ ≈ 0.03 for a human sheath, that the SSCT τ_max ≈ 3 kPa, or that the model reproduces `lamplot2020`'s excursion | no: measurements and simulations, tested in section 6 |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Uchiyama S et al. (1995) J Orthop Res 13:83–89; Uchiyama S et al. (1997a, b) JBJS Am 79:213–218, 219–224 | 10.1002/jor.1100130113; 10.2106/00004623-199702000-00009 | the exact corrected capstan formula; human FDP and PL μ; donor data; hyaluronidase effect | library (Wiley, JBJS) |
| Uchiyama S et al. (2008) J Biomech 41:1281 | PMC2390895 (blocked to the tool) | the bead-on-cable correction | read PMC in a browser |
| Kutsumi K et al. (2004) J Hand Surg Am 29:220; (2005) J Orthop Res 23:243; Tanaka T et al. (2006) J Orthop Res 24:757 | 10.1016/j.jhsa.2003.10.022; 10.1016/j.orthres.2004.06.014; 10.1002/jor.20109 | wrist extensor gliding resistance by position (tables) | library |
| Heers G et al. (2003) J Orthop Res 21:162 | 10.1016/S0736-0266(02)00103-1 | the long head's rig, arc and values | library |
| Zhao C et al. (2007) J Orthop Res 25:185; Morizaki Y et al. (2012) J Orthop Res 30:457; Kociolek AM et al. (2015) J Biomech 48:449 | as given | carpal-tunnel gliding resistance by wrist angle | library |
| Kline SC, Moore JR (1992) JBJS Am 74:1478; Kiritsis PG, Kline SC (1995) J Hand Surg Am 20:173; Brody MJ, Merrell GA (2015) J Hand Surg Am 40:2388 | as given | release curves against wrist angle (validation) | library |
| Iwamoto A et al. (2006) J Hand Surg Am 31:896; Taleisnik J et al. (1984) J Hand Surg Am 9:495; Massaki AN et al. (2013) Skeletal Radiol 42:1727; Aguiar RO et al. (2006) Skeletal Radiol 35:828 | as given | compartment and septum geometry; sheath and bursa extents (the main geometry gap) | library |
| Keir PJ, Wells RP (1999) Clin Biomech 14:635; Armstrong TJ, Chaffin DB (1979) J Biomech 12:567 | 10.1016/s0268-0033(99)00012-1; 10.1016/0021-9290(79)90045-9 (Deep Blue copy returned 403) | tendon bend radii and the pulley-belt force model | library; Deep Blue in a browser |
| Kociolek AM, Keir PJ (2016) J Orthop Res 34:1248 | 10.1002/jor.23133 | paratenon slip method, subjects' sex and age | library |
| Hagberg L et al. (1992) J Hand Surg Br 17:167 | 10.1016/0266-7681(92)90081-c | human sheath fluid HA and protein values | library |
| Guenoun D et al. (2024) Surg Radiol Anat 46:1379; Stecco C et al. (2014) Surg Radiol Anat 36:561 | as given | paratenon thickness SDs, probe, subjects | library |
| Akamatsu FE et al. (2020) | PMC7709896 (figures) | dimensions of the pre-tricipital space, if in the figures | read the figures in a browser |
| Shoap SC et al. (2024) Hand 19:400 | PMC11067848 (no body text) | ECU subsheath tables | library |

## Sources

Registry ids used: `uchiyama1995`, `osamura2007`, `filius2014`, `palmer1985`, `guimberteau2025`, `taleisnik1984`, `klein1999`, `iwamoto2006`, `pacek2010ct`, `garner2000-obstacle-set`, `holzbaur2005`, `sueda2008`, `horii1993`, `gonzalez1997`, `athwal2007`, `eames2007`, `mazzocca2007`, `keener2010`, `balaban2023`, `snoeck2014`, `miller2025`, `sugisaki2010`, `bodyparts3d-licence`. Ids proposed by R14e or R14i and still to be added: `uchiyama2008`, `wang2018qims`, `rainer1985` (R14e); `vanhees2012`, `yoshii2008` (R14i).

New sources. **F** full, **P** partial, **A** abstract, **R** record.

| Proposed id | Citation | DOI / URL | Licence | Read depth |
|---|---|---|---|---|
| `amadio2013` | Amadio PC (2013). Gliding resistance and modifications of gliding surface of tendon: clinical perspectives. Hand Clinics 29(2):159–166 | 10.1016/j.hcl.2013.02.001; PMC3662633 | NIH manuscript | F |
| `moriya2010` | Moriya T et al. (2010). Effect of core suture technique and type on the gliding resistance during cyclic motion following flexor tendon repair. J Orthop Res 28(11):1475–1481 | 10.1002/jor.21177; PMC3906802 | NIH manuscript | F |
| `moriya2012` | Moriya T et al. (2012). J Hand Surg Am 37(8):1634–1638 | 10.1016/j.jhsa.2012.05.018; PMC3898674 | NIH manuscript | F |
| `moriya2011` | Moriya T et al. (2011). The effect of temperature, velocity and load on gliding resistance. J Biomech 44:1414–1416 | 10.1016/j.jbiomech.2011.01.011 | closed | A |
| `silva2009` | Silva JM et al. (2009). J Hand Surg Am 34(1):87–92 | 10.1016/j.jhsa.2008.09.020; PMC2796445 | NIH manuscript | F (method; quotes Tanaka 2004) |
| `zhao2011` | Zhao C et al. (2011). Effect of carpal tunnel pressure on flexor tendon gliding resistance. J Orthop Res 29(1):58–61 | 10.1002/jor.21213; PMC2966530 | NIH manuscript | F |
| `filius2017` | Filius A et al. (2017). Delineation of the mechanisms of tendon gliding resistance within the carpal tunnel. Clin Biomech 41:48–53 | 10.1016/j.clinbiomech.2016.12.001; PMC5280089 | NIH manuscript | F |
| `sun2008` | Sun Y et al. (2008). Surface treatments and flexor tendon gliding resistance (canine). J Orthop Res 26(9):1225–1229 | 10.1002/jor.20624; PMC3898936 | NIH manuscript | F |
| `taguchi2009` | Taguchi M et al. (2009). Lubricin and HA surface modification of human extrasynovial tendon. J Hand Surg Am 34(7):1276–1281 | 10.1016/j.jhsa.2009.04.011; PMC2730995 | NIH manuscript | F |
| `taguchi2008` | Taguchi M et al. (2008). JBJS Am 90(1):129–135 | 10.2106/JBJS.G.00045 | closed | A |
| `taguchi2006` | Taguchi M et al. (2006). J Hand Surg Am 31(1):113–117 | 10.1016/j.jhsa.2005.09.002 | closed | A |
| `hayashi2013` | Hayashi M et al. (2013). The effect of lubricin on the gliding resistance of mouse intrasynovial tendon. PLoS One 8(12):e83836 | 10.1371/journal.pone.0083836; PMC3862798 | CC BY 4.0 | F |
| `lin2019` | Lin W, Mashiah R, Seror J, Kadar A, Dolkart O, Pritsch T, Goldberg R, Klein J (2019). Lipid–hyaluronan synergy strongly reduces intrasynovial tissue boundary friction. Acta Biomaterialia 83:314–321 | 10.1016/j.actbio.2018.11.015; weizmann.elsevierpure.com author manuscript | CC BY-NC (manuscript) | F |
| `uchiyama1997a` | Uchiyama S, Amadio PC, Ishikawa J, An KN (1997). Boundary lubrication between the tendon and the pulley in the finger. JBJS Am 79(2):213–218 | PubMed 9052542 | closed | A |
| `uchiyama1997b` | Uchiyama S, Amadio PC, Coert JH, Berglund LJ, An KN (1997). Gliding resistance of extrasynovial and intrasynovial tendons through the A2 pulley. JBJS Am 79(2):219–224 | 10.2106/00004623-199702000-00009 | closed | A (value as quoted by `taguchi2009`) |
| `tanaka2006pl` | Tanaka T et al. (2006). J Orthop Res 24(7):1555–1561 | 10.1002/jor.20205 | closed | A |
| `tanaka2006edm` | Tanaka T et al. (2006). EDM and EDC gliding resistance. J Orthop Res 24(4):757–762 | 10.1002/jor.20109 | closed | A |
| `kutsumi2004` | Kutsumi K et al. (2004). J Hand Surg Am 29(2):220–224 | 10.1016/j.jhsa.2003.10.022 | closed | A |
| `kutsumi2005` | Kutsumi K et al. (2005). Gliding resistance of APL and EPB in the first compartment. J Orthop Res 23(2):243–248 | 10.1016/j.orthres.2004.06.014 | closed | A |
| `kutsumi2006` | Kutsumi K et al. (2006). Plast Reconstr Surg 118(6):1423–1428 | 10.1097/01.prs.0000239595.97189.54 | closed | A |
| `domire2009` | Domire ZJ et al. (2009). Clin Biomech 24(10):807–811 | 10.1016/j.clinbiomech.2009.08.001 | closed | A |
| `zhao2007ct` | Zhao C et al. (2007). Gliding characteristics between flexor tendons and surrounding tissues in the carpal tunnel. J Orthop Res 25(2):185–190 | 10.1002/jor.20321 | closed | A |
| `kociolek2015` | Kociolek AM, Tat J, Keir PJ (2015). J Biomech 48(3):449–455 | 10.1016/j.jbiomech.2014.12.029 | closed | A |
| `kociolek2016` | Kociolek AM, Keir PJ (2016). Relative motion between FDS tendon and paratenon in zone V. J Orthop Res 34(7):1248–1255 | 10.1002/jor.23133 | closed | A |
| `moro-oka1999` | Moro-oka T et al. (1999). J Biomech 32(10):1131–1134 | — | closed | A |
| `schweizer2003` | Schweizer A et al. (2003). In vivo tendon–pulley friction in climbers. J Biomech 36(1):63–71 | 10.1016/s0021-9290(02)00242-7 | closed | A |
| `heers2003` | Heers G et al. (2003). Gliding properties of the long head of the biceps brachii. J Orthop Res 21(1):162–166 | 10.1016/S0736-0266(02)00103-1 | closed | A |
| `sun2006lub` | Sun Y et al. (2006). Lubricin in canine flexor tendon. J Orthop Res 24(9):1861–1868 | — | closed | A |
| `rees2002` | Rees SG et al. (2002). Matrix Biol 21(7):593–602 | 10.1016/s0945-053x(02)00056-2 | closed | A |
| `hagberg1992` | Hagberg L et al. (1992). J Hand Surg Br 17(2):167–171 | 10.1016/0266-7681(92)90081-c | closed | A |
| `hagberg1991` | Hagberg L et al. (1991). J Orthop Res 9(6):792–797 | — | closed | A |
| `theobald2012` | Theobald PS et al. (2012). J Biomech 45(11):1972–1978 | — | closed | A |
| `rotem2026` | Rotem G et al. (2026). Hyaluronic acid and friction in the first extensor compartment. J Wrist Surg 15:179–183 | 10.1055/a-2662-1374; PMC13002296 | Thieme | A |
| `yoshii2009us` | Yoshii Y et al. (2009). Speckle tracking of flexor tendon and SSCT. Ultrasound Med Biol 35(12):1973–1981 | 10.1016/j.ultrasmedbio.2009.07.004; PMC2789985 | NIH manuscript | F |
| `vandoesburg2012a` | van Doesburg MHM et al. (2012). SSCT thickness by sonography. J Ultrasound Med 31(1):31–36 | 10.7863/jum.2012.31.1.31; PMC3898668 | NIH manuscript | F |
| `vandoesburg2012b` | van Doesburg MHM, Yoshii Y et al. (2012). J Ultrasound Med 31(7):1091–1098 | 10.7863/jum.2012.31.7.1091; PMC3898937 | NIH manuscript | F |
| `filius2015` | Filius A, Thoreson AR et al. (2015). J Orthop Res 33(4):483–487 | 10.1002/jor.22804; PMC5168720 | NIH manuscript | F |
| `ettema2006sem` | Ettema AM et al. (2006). Plast Reconstr Surg 118(6):1413–1422 | 10.1097/01.prs.0000239593.55293.c7 | closed | A |
| `aguiar2006` | Aguiar RO et al. (2006). Radial and ulnar bursae of the wrist. Skeletal Radiol 35(11):828–832 | 10.1007/s00256-006-0143-z | closed | A |
| `huang2025ct` | Huang YT, Chen CJ, Wang YW, Horng YS (2025). Diagnostics 15(10):1205 | 10.3390/diagnostics15101205; PMC12110005 | CC BY 4.0 | F |
| `main2012` | Main EK et al. (2012). Compressive behaviour of the TCL. J Biomech 45(7):1180–1185 | 10.1016/j.jbiomech.2012.01.048; PMC3327765 | NIH manuscript | F |
| `main2011` | Main EK et al. (2011). J Biomech 44(5):863–868 | 10.1016/j.jbiomech.2010.12.005; PMC3048925 | NIH manuscript | P |
| `keir1999` | Keir PJ, Wells RP (1999). Flexor tendon geometry in the carpal tunnel. Clin Biomech 14(9):635–645 | 10.1016/s0268-0033(99)00012-1 | closed | A |
| `martin2013` | Martin JR et al. (2013). Clin Biomech 28(2):157–163 | 10.1016/j.clinbiomech.2012.11.004; PMC3609902 | NIH manuscript | F |
| `kline1992` | Kline SC, Moore JR (1992). The transverse carpal ligament: an important component of the digital flexor pulley. JBJS Am 74(10):1478–1485 | PubMed 1469007 | closed | A |
| `kiritsis1995` | Kiritsis PG, Kline SC (1995). J Hand Surg Am 20(2):173–180 | 10.1016/S0363-5023(05)80003-6 | closed | A |
| `richman1989` | Richman JA et al. (1989). J Hand Surg Am 14(5):852–857 | 10.1016/s0363-5023(89)80089-9 | closed | A |
| `brody2015` | Brody MJ, Merrell GA (2015). J Hand Surg Am 40(12):2388–2392 | 10.1016/j.jhsa.2015.07.033 | closed | A |
| `shah2020` | Shah DS et al. (2020). Extensor retinaculum excision and wrist tendon forces. J Hand Surg Eur 45(9):986–988 | 10.1177/1753193420928781; PMC7583437 | CC BY 4.0 | F |
| `gupta2021` | Gupta A et al. (2021). Ann Med Surg 70:102863 | 10.1016/j.amsu.2021.102863; PMC8455358 | CC BY | F |
| `massaki2013` | Massaki AN et al. (2013). Skeletal Radiol 42(12):1727–1737 | 10.1007/s00256-013-1739-8 | closed | A |
| `azad2022` | Azad A, Mathews SD, Lee SK, Posner MA (2022). Bull Hosp Jt Dis 80(2):168–170 | PubMed 35643478 | closed | A |
| `pasiphol2024` | Pasiphol K et al. (2024). Anat Cell Biol 57(2):246–255 | 10.5115/acb.24.011; PMC11184434 | CC BY-NC 4.0 | F |
| `coskun2023` | Coşkun O, Ok F et al. (2023). Anat Cell Biol 56(3):328–333 | 10.5115/acb.23.008; PMC10520861 | CC BY-NC 4.0 | F |
| `chang2017` | Chang CY et al. (2017). Skeletal Radiol 46(8):1047–1056 | 10.1007/s00256-017-2639-0 | closed | A |
| `mahakkanukrauh2000` | Mahakkanukrauh P, Mahakkanukrauh C (2000). Clin Anat 13(3):195–198 | PubMed 10797626 | closed | A |
| `gonzalez1995` | Gonzalez MH et al. (1995). J Hand Surg Am 20(4):657–660 | 10.1016/S0363-5023(05)80286-2 | closed | A |
| `sugiura2019` | Sugiura S et al. (2019). J Hand Surg Eur 44(8):805–809 | 10.1177/1753193419838204 | closed | A |
| `grechenig2025` | Grechenig P et al. (2025). Course of the EPL tendon. Wien Med Wochenschr 175:44–49 | 10.1007/s10354-024-01052-w; PMC11775041 | CC BY 4.0 | F |
| `pichler2009` | Pichler W et al. (2009). J Hand Surg Eur 34(5):598–602 | 10.1177/1753193409101471 | closed | A |
| `shoap2024` | Shoap SC et al. (2024). ECU groove morphology and tendon instability. Hand 19(3):400–406 | 10.1177/15589447221105539 | not stated | A |
| `petchprapa2016` | Petchprapa CN, Meraj S, Jain N (2016). Skeletal Radiol 45(6):805–812 | 10.1007/s00256-016-2352-4 | closed | A |
| `kohyama2017` | Kohyama S et al. (2017). J Hand Surg Asian Pac 22(3):281–285 | 10.1142/S0218810417500307 | closed | A |
| `timins1996` | Timins ME et al. (1996). Radiographics 16(5):987–995 | 10.1148/radiographics.16.5.8888385 | closed | A |
| `taylor2015` | Taylor SA et al. (2015). The bicipital tunnel. J Shoulder Elbow Surg 24(4):511–519 | 10.1016/j.jse.2014.09.026 | closed | A |
| `keigo2026` | Keigo S et al. (2026). Clin Anat 39:923–930 | 10.1002/ca.70069 | closed | A |
| `neviaser2018` | Neviaser AS et al. (2018). J Shoulder Elbow Surg 27(7):1172–1177 | 10.1016/j.jse.2018.01.007 | closed | A |
| `radosevic2025` | Radošević D et al. (2025). Colomb Med 56(3):e2016728 | 10.25100/cm.v56i3.6728; PMC13082209 | CC BY-NC-ND 4.0 | F |
| `rajani2013` | Rajani S, Man S (2013). ISRN Anat 2013:243780 | 10.5402/2013/243780; PMC4392950 | CC BY | F |
| `vandeurzen2021` | van Deurzen DFP et al. (2021). Clin Anat 34(2):199–208 | 10.1002/ca.23610 | closed | A |
| `khan2020thl` | Khan R, Satyapal KS, Naidoo N, Lazarus L (2020). Folia Morphol 79(2):359–365 | 10.5603/FM.a2019.0075 | closed | A |
| `ahmad2007` | Ahmad CS et al. (2007). Arthroscopy 23(5):537–541 | 10.1016/j.arthro.2006.12.030 | closed | A |
| `lamplot2020` | Lamplot JD et al. (2020). Physiologic LHB tendon excursion. Orthop J Sports Med 8(10):2325967120957417 | 10.1177/2325967120957417; PMC7557685 | CC BY-NC-ND 4.0 | F |
| `mcgahan2013` | McGahan PJ et al. (2013). J Shoulder Elbow Surg 22(5):658–665 | 10.1016/j.jse.2012.07.003 | closed | A |
| `braun2010` | Braun S et al. (2010). Am J Sports Med 38(5):1015–1024 | 10.1177/0363546509355142 | closed | A |
| `arslan1999` | Arslan G et al. (1999). J Clin Ultrasound 27(6):335–339 | PubMed 10395129 | closed | A |
| `kolts1994` | Kolts I et al. (1994). Ann Anat 176(1):75–80 | 10.1016/s0940-9602(11)80420-6 | closed | A |
| `guenoun2024` | Guenoun D et al. (2024). Surg Radiol Anat 46:1379–1386 | 10.1007/s00276-024-03415-9 | closed | A |
| `stecco2014para` | Stecco C et al. (2014). The paratendineous tissues. Surg Radiol Anat 36(6):561–572 | 10.1007/s00276-013-1244-8 | closed | A |
| `ricci2024` | Ricci V et al. (2024). Foot Ankle Surg 30(4):313–318 | 10.1016/j.fas.2024.01.005 | closed | A |
| `guimberteau2010jhse` | Guimberteau JC et al. (2010). The microvacuolar system. J Hand Surg Eur 35(8):614–622 | 10.1177/1753193410374412 | closed | A |
| `stewart2007` | Stewart DA et al. (2007). Vincula. J Hand Surg Am 32(8):1190–1194 | 10.1016/j.jhsa.2007.05.017 | closed | A |
| `koch1995` | Koch S, Tillmann B (1995). The distal tendon of the biceps brachii. Ann Anat 177(5):467–474 | 10.1016/S0940-9602(11)80155-X | closed | A |
| `sellon2014` | Sellon JL et al. (2014). J Ultrasound Med 33(8):1461–1474 | 10.7863/ultra.33.8.1461 | closed | A |
| `schmidt2019` | Schmidt CC et al. (2019). JSES Open Access 3(3):225–231 | 10.1016/j.jses.2019.06.001; PMC6835028 | CC BY-NC-ND 4.0 | F |
| `akamatsu2020` | Akamatsu FE et al. (2020). Is there something new regarding triceps insertion? Acta Cir Bras 35(10):e202001007 | 10.1590/s0102-865020200100000007; PMC7709896 | CC BY 4.0 | F |
| `glenday2021` | Glenday JD et al. (2021). Comput Methods Biomech Biomed Engin 24(9):973–984 | 10.1080/10255842.2020.1862094 | closed | A |
