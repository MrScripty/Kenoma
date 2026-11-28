# R18d: the wrist and the forearm-rotation joints

Collected on 2026-11-18 for research round R18 (base `feature/accurate-arm-baseline` at 307b154a). It extends `r3-joint-ligament-cartilage.md` (R3), `r10a-connective-tissue.md` (R10a, sections 5 and 8), `r16-pb-footprints-annular.md` (R16) and the rows already in `reference/joints/*.csv` and `reference/measurements/k_multi_interosseous_membrane_r10a.csv`, and does not repeat them: a value those hold is cited by registry id, not copied again. No code, spec, register, book, plan, issue, ledger or registry file was changed. No cargo was run.

Every "computed here" number comes from one of two scripts (standard library, `python3 -I`, run from the repository root):

- `tools/research/r18d/r18d_wrist_moment_arms.py`: the model's wrist moment arms against wrist angle, from `models/arm/arm.json` (sha256 checked). Expected `22 of 22 values match the report`.
- `tools/research/r18d/r18d_arithmetic.py`: the arithmetic on printed numbers. Expected `49 of 49 values match the report`.

**Labels**, as in R10a and R16:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the abstract (or a catalogue copy of it) was read. Its numbers are leads, not model inputs.
- "As quoted": read in one paper and attributed by it to another.
- "Computed here": this report's arithmetic, in the scripts above.
- **Derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

## Summary

1. **The failing wrist strength test is very likely caused by missing retinacula, not by the rigid hand** **(judgement, strongly supported; to be confirmed by running the model)**.
   - A retinaculum is a band of fascia that holds tendons against the bones at the wrist, like a pulley.
   - In the model each wrist tendon wraps on a cylinder on one side only. When the wrist extends, the extensor tendons run straight and lift away from the joint ("bowstring"). The moment arm of ECRB then rises from 11.0 mm (wrist straight) to 16.1 mm at 45° of extension, and ECRL's from 9.8 to 15.3 mm: a factor of 1.46–1.57 (computed here).
   - The test's extension moment rises by 11.5 / 7.4 = 1.55 over the same change.
   - Measured moment arms stay nearly constant ("consistent throughout a full range", `horii1993`, abstract), and so does ECRB's in the Gonzalez 1997 OpenSim wrist (+2 %, computed here).
   - **Derived:** held at their straight-wrist values, the radial extensors would give 7.3–7.9 N·m at 45°, +0.1 to +0.4 SD from the measured mean, inside the test's 1 SD.
   - The flexors bowstring in flexion in the same way (FCR +36 % at 40°), so the flexion checks need re-baselining with the same change (section 7).
2. **Keep the hand rigid; add a proximal-row body driven as a fixed fraction of the wrist angle only if joint loads are wanted** (section 8).
   - The distal carpal row moves as one within about 3° (`akhbari2019`, 120 wrists). The capitate and third metacarpal turn about one nearly fixed axis direction (`rainbow2012`).
   - The midcarpal joint takes 30–63 % of flexion–extension and 60–86 % of deviation (computed from four studies).
   - Full carpal models reach only 5–11° accuracy on carpal rotation, and their ligament stiffnesses are model inputs, not measurements (`andreassen2026`).
3. **DRUJ and TFCC** (the joint between the lower ends of radius and ulna, and the fibrocartilage pad and ligaments that bind them).
   - Footprints and disc size are now measured (`yi2026`: deep footprint 43 mm², disc 0.60 mm thick).
   - The ligament limbs' lengths through rotation are measured in vivo (`crowe2020`). These lengths settle the old disagreement over which limb is taut when: the whole dorsal ligament is taut in pronation and the palmar one in supination; the limbs follow their insertion geometry.
   - DRUJ transverse stiffness is about 18–24 N/mm in `lamas2023`'s osteotomised control, every soft tissue intact, loaded across the joint (computed from Table 1). It is a lower bound for an intact forearm (corrected in joint round 15 from joint round 14's reading).
   - No tensile test of the native ligaments could be read.
4. **Interosseous membrane (IOM; the sheet joining radius and ulna).**
   - Its central band changes length only 1–2 % through rotation in vivo (`shiode2024`). It is a load path for axial force, used mainly when the radius rides up (varus, or no radial-head contact), not a rotation restraint.
   - **Derived** rod law: toe to about 1 mm, then 34–44 N/mm, ultimate about 188 N. This is consistent with both failure studies' elongation.
5. **PRUJ.** Still no tensile test of the annular ligament. `vannitamby2025` (full) gives a muscle-loaded subluxation test for the seated elbow (radial head offset 5 % intact, 78 % with the restraints cut).
6. **Passive stiffness** (resistance with the muscles relaxed), in living adults: 0.55–1.7 N·m/rad at the wrist and 0.19–0.24 N·m/rad for forearm rotation (`formica2012`, full). Cadaver end-range values are 15 times higher (`crisco2011`).

Open questions for the owner: whether to adopt the two-sided retinaculum wrap (and re-baseline the flexion checks with it); whether to add the proximal-row body; and whether the Brown carpal database's "MIT Use Agreement" is acceptable (its text was not read).

## 1. The distal radioulnar joint (DRUJ) and the triangular fibrocartilage complex (TFCC)

### 1.1 Anatomy

- **Bones.** The ulnar head turns in the sigmoid notch of the radius. The two surfaces are not congruent. By 4-D CT in 38 normal wrists (mean age 38 y, 15–61; the sex counts conflict within the paper), the ulnar head's radius of curvature is 8.3 mm (6.45–11) and the notch's 17.1 mm (10.5–29.2). The mean ratio is 0.51 (0.2–0.8); the ratio of the means is 0.49 (computed here). Notch shapes: C 52.6 %, ski-slope 23.7 %, flat 15.8 %, S 7.9 %. Tolat coronal types: 1, 39.5 %; 2, 57.9 %; 3, 2.6 % (`li2026druj`, full). Because the radii differ, rotation is part sliding and part rolling, and the true contact is small (`tolat1996`, abstract).
- **The TFCC.** This is the soft-tissue complex at the ulnar side of the wrist: the articular disc, the dorsal and palmar radioulnar ligaments (RULs) at its edges, the ulnocarpal ligaments, the floor of the ECU subsheath and the meniscus homologue.
  - Each RUL has a superficial limb that inserts round the styloid base and a deep limb (the "ligamentum subcruentum") that inserts on the fovea (`ishii1998`, abstract, 27 embalmed; `nakamura2001`, abstract, histology).
  - The deep, fan-shaped "triangular ligament" rises vertically from the fovea and twists in rotation (`nakamura1996`, abstract).
  - In 12 formalin-fixed wrists the two limbs could not be separated by dissection. Their fibre direction changes from proximal to distal, and they "sterically intersect" (`horiuchi2020`, full, CC BY).
  - The ulnolunate and ulnotriquetral ligaments arise from the palmar TFCC, not from the ulna (`nakamura2001`). The ECU subsheath floor arises from the dorsal fovea.
- **Footprints on the ulna and disc dimensions.** These come from 11 fresh-frozen limbs (5 M, 3 F donors, 69 y), by 3-D scanning and super-resolved 3 T MRI (`yi2026`, full, CC BY 4.0):

| Measure | Value |
|---|---|
| Deep (foveal) footprint | 13.40 ± 2.31 mm dorsovolar × 3.98 ± 1.06 mm radioulnar; area 43.39 ± 13.49 mm² (64 % ribbon-shaped) |
| Superficial (styloid) footprint | area 20.11 ± 10.49 mm² |
| Disc | centre thickness 0.60 ± 0.16 mm; 11.37 × 7.68 mm; area 69.6 ± 17.6 mm² |
| Sigmoid notch | dorsovolar length 17.47 ± 1.67 mm; area 63.1 ± 8.6 mm² |
| Ulnar head | 16.12 ± 2.65 × 10.49 ± 1.67 mm |
| Earlier deep footprint areas (as quoted by `yi2026`) | 29.67 (Shin 2017, n 13), 31.5 (Maniglio 2020, n 21), 34 (Okuda 2021, n 26), 26.3 mm² (Zhao 2024, n 25) |

- **Disc thickness in vivo.** The median is 0.97 mm at the thinnest point, by 3 T MRI in 84 asymptomatic adults (42 M, 42 F, 21–79 y). It falls 0.162 mm per +1 mm of ulnar variance, the length of the ulna relative to the radius (`zhan2025`, full). The 3.5 mm "thickness" of the compression specimens in `yamazaki2020tfcc` is the bulk specimen, not the disc centre.
- **What slides and what is bound.** The ulnar head and the sigmoid notch are cartilage on cartilage. Cartilage on the sigmoid notch is 0.64 ± 0.13 mm (`miyamura2020`, abstract; section 4.4). The disc's proximal face slides on the ulnar head. The RULs are bound to the radius margins and to the fovea and styloid.

### 1.2 Which limb is taut when

| Source (read) | Subjects | Finding |
|---|---|---|
| `crowe2020` (full, PMC7655646) | 7 adults (6 M, 1 F, 24–38 y), 14 wrists; MRI models matched to biplane fluoroscopy at 10 positions; straight-line lengths between insertion centroids | Volar superficial / deep RUL: 17.17 / 15.79 mm in full supination (83°), 11.90 / 10.28 mm in full pronation (−63°). Dorsal superficial / deep: 9.78 / 10.93 mm in supination, 14.80 / 12.97 mm in pronation. A 5-lb load lengthened the volar limbs about 0.5 mm. "No evidence of reciprocal loading of superficial/deep ligament bundles" |
| `xu2009druj` (abstract) | 6 wrists, CT at 7 positions | Opposite pattern: in pronation the dorsal superficial and palmar deep limbs tighten; in supination the palmar superficial and dorsal deep |
| `nakamura2000tfcc` (abstract) | 15 fresh | Fibres nearest the foveal centre, where the rotation axis passes, are nearly isometric; fibres farther out stretch, the dorsal ones toward pronation and the palmar ones toward supination |
| `stuart2000`, `kihara1995` (abstracts) | 16 and 7 cadavers | Palmar RUL limits dorsal translation of the ulna, dorsal RUL palmar translation; IOM secondary; articular contact gives about 20 % of the constraint; ulnocarpal ligaments and ECU subsheath negligible |
| `schuind1991` (abstract, already registered) | — | Palmar RUL taut in supination, dorsal in pronation |

**Computed here** (`crowe2020`): relative to its longest length, the superficial volar limb is 33 % shorter in full pronation and the deep volar limb 35 % shorter. The superficial dorsal limb is 36 % shorter in full supination and the deep dorsal limb 19 % shorter.

**Reconciliation (judgement).** For the whole ligaments the evidence agrees: the dorsal RUL is taut in pronation and the palmar RUL in supination (`crowe2020`, `stuart2000`, `kihara1995`, `schuind1991`). Whether the superficial and deep limbs behave reciprocally depends on where each insertion sits relative to the rotation axis through the fovea (`nakamura2000tfcc`). That is a question of geometry, which a model with measured footprints answers by itself. **Model each limb as a rod between the `yi2026` footprint centres (or the `hamze2020forearm` meshes) and check its length change against `crowe2020`.**

### 1.3 Kinematics

| Quantity | Value | Source (read) |
|---|---|---|
| Ulnar head centre against the notch midpoint (volar +) | pronation −2.8 mm (−7.9 to +1.9), neutral −1.1, supination −0.6 mm | `li2026druj` (full; 38 wrists, 4-D CT) |
| Dorsal translation of the ulna from supination to pronation | 3.9 ± 1.5 mm; arc 157°; axis through the radial head centre and 1.9 ± 0.7 mm behind the ulnar head centroid | `matsuki2010` (registered; abstract; 5 M, 10 forearms) |
| Ulnar-head contact centre over ±50° | range 15.2 % of notch width (IQR 11.6–22.8); 3-D ulnar variance range 1.1 mm (0.7–1.5) | `teule2026` (full, CC BY; 29 wrists, 31 ± 10 y, 58 % F) |
| Radius translation along the ulna through rotation | 1.8 ± 0.8 mm; most proximal at full pronation, most distal at about 60 % of the arc from pronation (not monotonic) | `shiode2024` (full, CC BY; 10 men, 20 limbs, biplane fluoroscopy and CT) |
| Same, and along the rotation axis | 2.6 ± 0.8 mm along the ulna, 0.6 ± 0.9 mm along the axis; the radius also turns 7.2° about its own long axis | `oonk2023` (abstract) |

### 1.4 Mechanics

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Tensile modulus of the TFCC parts (volar, ulnar, dorsal, foveal) | 7.0 ± 2.4, 8.7 ± 2.3, 5.4 ± 1.7, 6.1 ± 3.3 MPa; lengths 16.6, 15.2, 16.0, 8.5 mm; areas 8.1, 7.6, 8.8, 13.3 mm² | 12 limbs of 6 fresh-frozen donors (3 M, 3 F, 78 y); forceps grip, 5 mm/min, no preconditioning, failure not measured | `yamazaki2020tfcc` (full) |
| Disc in compression | E 8.1 ± 1.2 MPa | as above, 2 mm/min | as above |
| DRUJ displacement under transverse load, radius osteotomised, intact soft tissue | 1.41 ± 0.79 mm at 25 N, 2.60 ± 1.26 at 50 N, 3.47 ± 1.78 at 75 N, 4.17 ± 0.83 at 100 N | 12 fresh-frozen (6 M, 6 F, 74 y); neutral rotation; load radioulnar, across the joint, not dorsal–palmar (joint round 14) | `lamas2023` (full, Table 1) |
| Same after cutting the central band (G1); plus distal membranous IOM and DOB (G2); plus the TFCC (G3) | at 75 N: 6.20, 7.56, 9.60 mm | as above | as above |
| Ulnar share of axial wrist load | 18.4 % intact; 41.9 % with the ulna 2.5 mm longer; 4.3 % with it 2.5 mm shorter; 6.2 % with the disc removed; peak ulnolunate pressure 1.4 → 3.3 N/mm² with lengthening | cadaver | `werner1986` (abstract; restates `palmer1984`) |
| Ulnar share with dorsal tilt of the radius | 21 % at 10° palmar tilt → 67 % at 45° dorsal tilt | cadaver | `short1987` (abstract) |
| DRUJ compressive reaction at rest | 7.5 N | 8 cadavers | `canham2015` (abstract) |
| Dorsopalmar laxity, in vivo | 4.1 ± 1.08 mm relaxed, 1.2 ± 0.54 mm with FCU and ECU active (−70 %) | 40 healthy adults (19 M, 21 F, 34 ± 8 y), ultrasound, **30° pronation with 5 kg on the hand**, not neutral (joint round 14, full) | `weber2023` (full) |

**Computed here.**
- The `lamas2023` control's secant stiffness rises from 17.7 N/mm at 25 N to 24.0 N/mm at 100 N, a stiffening spring. With the TFCC, central band, distal membrane and DOB all cut it is 7.8 N/mm at 75 N.
- The `yamazaki2020tfcc` moduli give the volar and dorsal limbs EA/L = 3.4 and 3.0 N/mm, against 11–13 N/mm in `terzini2017`'s springs. Grip slip, an area estimated from the circumference, and elderly donors probably make these a lower bound **(judgement)**.
- Ulnar load share changes by 9.4 percentage points per mm of ulnar lengthening and by 5.6 per mm of shortening.
- `lamas2023`'s text means (for example G1 4.3/5.9/7.9 mm) do not match its own Table 1, and its 70/20/10 % split (already in `ligaments.csv`) is not explained. **Use Table 1 and not the split.**

**No tensile or failure test of the native radioulnar ligaments that could be read was found** (Chidgey 1991, Adams & Holley 1993, Ward 2000: Access needed).

### 1.5 Does it matter for an arm moved by its muscles?

- **Forearm rotation.** The DRUJ ligaments restrain translation, not rotation (`stuart2000`, `gofton2004`). In the line model the radius turns about a fixed hinge (`arm.json`, `forearm_pronation`), so the DRUJ is implicit and nothing is lost for muscle moments **(judgement)**. The 2–4 mm dorsopalmar travel of the ulnar head and the 1.8–2.6 mm axial shift are small next to the forearm muscles' moment arms (around 10 mm or more). A hinge misplaces a muscle's line by at most a few millimetres.
- **Wrist load paths.** The TFCC carries about 18 % of the axial load. This matters once the wrist joint carries force in the 3-D model.
- **Model representation.**
  - Line model: keep the hinge. Add the four RUL limbs as tension-only rods as a check output, with lengths against `crowe2020` and no force in the dynamics.
  - 3-D model: two contact pairs (ulnar head on notch, and ulnar head on disc) with the disc as a thin membrane or a solid. The four limbs are rods from the `yi2026` centres, stiffness 11–24 N/mm per joint (`terzini2017`, `lamas2023` control), with a toe region.
  - Geometry: `hamze2020forearm` (CC BY 4.0, Zenodo 3728255) has the disc, both RULs as two limbs each, and radius and ulna cartilage as meshes. It is the best source to commit.

## 2. The interosseous membrane (IOM): mechanics

What R3 and R10a recorded (geometry, Carrillo whole-band tests, load-transfer abstracts) is not repeated. New items:

### 2.1 Tension and length through rotation and load

| Source (read) | Subjects | Result |
|---|---|---|
| `shiode2024` (full, CC BY) | 10 healthy men (36.9 y), 20 limbs, in vivo | Length change over the active arc, as % of length: proximal central band 2 ± 0.4, distal central band 1–2, proximal oblique cord 3, DOB 4–5. The radius–ulna distance at the central band varies 17 ± 5 %, greatest at 52–53 % of the arc from pronation. Attachments (% of bone length from distal): proximal CB radius 64 / ulna 44; distal CB 53 / 29; DOB ulna 15 / radius 9.9 |
| `shepard2001jor` (abstract, registered) | 20 fresh-frozen; 134 N at the wrist | Valgus elbow: IOM transfers 4.4 % of wrist force. Varus with a 2 mm radiocapitellar gap: 51 %. The gap closes at 89 N intact, 71 N after partial section, 25 N after total section of the IOM |
| `markolf2000` (abstract, registered) | cadaver | Varus: the radius moves 1.1 mm proximally before the radial head meets the capitellum at 89 N; IOM 54 %, distal ulna 19 %. Valgus: 93 % straight through the radius. Same at 133.5 and 222.5 N |
| `malone2015`, `lanting2013`, `gabriel2004` (abstracts, registered) | cadavers | Disagree on the rotation of peak tension: mid-rotation, neutral, or supination respectively |
| `rougereau2022` (abstract) | 15 adults, 30 forearms, shear-wave elastography | Central band 4.4 m/s at 90° pronation and at 90° supination, minimum 3.5 m/s at neutral to 30° |

**Computed here.** Taking ρ = 1000 kg/m³, the shear moduli are 19.4 and 12.2 kPa. These say how taut the band is in vivo, not what its tensile stiffness is.

**Composite (judgement).**
- The central band is close to isometric in rotation (1–2 %). It is loaded mainly by axial force once the radius moves proximally, which happens in varus or when the radial head lacks contact.
- It is a **load path, not a rotation restraint**. That agrees with R10a: in the model it is a check of radius–ulna load sharing (I16, I39), and adding it will not raise the radial-head share.

### 2.2 A nonlinear rod law for the central band (derived)

Inputs:
- `carrillo2020` (full, registered): whole band 43.53 ± 18.61 N/mm. The median of its five specimens is 34.02 N/mm (computed here); one specimen is 79.33. First-peak force 127.8 N, ultimate 187.9 N. Linear region between 1 % and 3 % crosshead strain. 25 preconditioning cycles to 1 %, 30 mm/min.
- `pfaeffle1996` (abstract, registered): elongation at failure 5.4 ± 1.5 mm at 9.0 ± 2.0 % strain, which implies a gauge length of about 60 mm (computed here). Energy to failure 0.15 J per mm of width.

Proposed law:
- Tension only. A quadratic toe up to about 1 mm of elongation, about 1.5–2 % of a 60 mm fibre, from Carrillo's linear region starting near 1 %.
- Then linear at 34–44 N/mm for the whole band. Damage starts at about 128 N and ultimate is about 188 N.
- Check: 187.9 / 43.53 = 4.3 mm of linear elongation (computed here), plus about 1 mm of toe. That is about 5.3 mm, against Pfaeffle's 5.4 ± 1.5 mm.

Per-width scaling does not agree. Pfaeffle's 13.1 N/mm per mm of width times `jang2021`'s 18.5 mm band width gives 242 N/mm and 1,047 N, 5.6 times Carrillo's band (computed here). Pfaeffle tested trimmed, gripped bundles from younger donors (45–70 y), and Carrillo's bone–ligament–bone specimens failed at the attachments. **Use Carrillo as the input and Pfaeffle as an upper bound (judgement).** No viscoelastic constant specific to the IOM was found. Borrow the ligament Prony set already used for the elbow ligaments and label it so.

**Representation.**
- Line and 3-D models: two to three tension-only rods (proximal and distal central band, plus the accessory band). Attach them at `carrillo2020`/`shiode2024` percentages on the atlas radius and ulna, or use `hamze2020forearm`'s band meshes (CC BY 4.0).
- Validation targets: Pfaeffle's 75 % / 92 % proximal-radius share with the band intact and cut (abstract); `markolf2000` and `shepard2001jor`'s varus/valgus split; and the 1–2 % length change of `shiode2024`.

## 3. The proximal radioulnar joint (PRUJ), beyond the annular ligament

R16 holds the PRUJ's compliance (19–57 N/mm), the radial head's travel and the absence of any tensile test of the annular ligament. New:

- **Still no tensile test of the annular ligament.** `regan1991` tested the collateral ligaments only, according to its abstract. `bozkurt2005` (abstract; 30 formalin cadavers) describes superior and inferior oblique bands fused with the supinator, with no dimensions in the abstract. The derived 34–77 MPa of R16 stands.
- **Restraint shared with the IOM.** Under pure transverse load the central band, the annular ligament and the proximal band contribute equally. During rotation only cutting the central band displaced the radial head significantly, more in supination (`anderson2015`, abstract, registered).
- **Simulator test of the restraint** (`vannitamby2025`, full, registered; 8 fresh-frozen arms, 73 ± 18 y; elbow 90°, neutral rotation; biceps:triceps 2:1 up to 150 N biceps). The radial head's offset is given as a percentage of capitellar diameter, anterior positive:
  - intact 5 ± 7 %;
  - 78 ± 34 % after cutting the central and proximal IOM and the annular and quadrate ligaments;
  - 6 ± 11 % after annular repair.

  This is a direct test for the seated elbow: with muscle loading and the restraints cut, the head subluxes forward.
- **Quadrate ligament.** Only `tubbs2006`'s transection result (already in `stability.csv`) was found; `spinner1970` has no indexed abstract.
- **Forearm rotation axis and range.**
  - The axis runs from the radial head (between its kinematic centre and the PRUJ) to the dorsal ulnar head and is "variable" (`tay2010`, abstract).
  - A fixed axis through the radial-head centre and the dorsal fovea, with about 0.6 mm of screw translation along it, fits the in vivo data. A circle fit misplaces the axis by 0.1–0.2 mm (`oonk2023`, abstract).
  - Active range in 10 men: pronation 68.8 ± 12.5°, supination 82.4 ± 14.2° (`shiode2024`).
- **Passive forearm stiffness** (muscles relaxed, 10 adults; `formica2012`, full): 0.240 ± 0.135 N·m/rad toward pronation and 0.186 ± 0.101 toward supination. A 45° turn therefore takes about 0.19 N·m (computed here, linearised).
  - The model's passive muscle torque about `forearm_pronation` can be checked against this directly (proposed test T-F1).
  - `hohenberger2023` (full, registered; 21 Thiel-embalmed limbs) gives only relative torques: 0.93–0.96 of intact after cutting the DOB.
  - No sectioning study measured which structure stops the end of the range.

## 4. The radiocarpal and midcarpal joints: carpal kinematics

### 4.1 Anatomy in brief

The wrist is two joints in series. The **radiocarpal joint** is between the distal radius (scaphoid and lunate fossae, separated by the interfossal ridge) plus the TFCC (section 1) and the proximal carpal row (scaphoid, lunate, triquetrum). The **midcarpal joint** is between the proximal row and the distal row (trapezium, trapezoid, capitate, hamate), whose bones move almost as one with the metacarpals. No tendon inserts on the proximal row except FCU on the pisiform (a sesamoid in its tendon), so the proximal row is an "intercalated segment": it moves only because the joint surfaces and ligaments push it (`crisco2011`, abstract: "with minimal tendinous insertions, the carpus is primarily a passive structure").

### 4.2 How motion divides between the two joints

| Measure | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Scaphoid / lunate rotation as % of capitate, active flexion | 73 / 46 % | 10 adults (5 M, 5 F), both wrists, CT in neutral, flexion and extension | `wolfe2000` (abstract) |
| Same, active extension | 99 / 68 %; both linear in capitate angle | as above | `wolfe2000` (abstract) |
| Same, extreme loaded flexion | 70 % (CI 66–73) / 46 % (43–49) | 12 young adults (6 M, 6 F; 25 ± 4 y), CT in neutral grip, extreme flexion (92 ± 8°), extreme extension pushing 98 N (78 ± 5°); markerless registration | `rainbow2012` (full, PMC3557539, Table 2) |
| Same, extreme loaded extension | 74 % (67–82) / 42 % (33–50) | as above | `rainbow2012` |
| Helical rotations behind those, mean (SD) | flexion: capitate 114.7 (15.7)°, scaphoid 79.8 (13.0)°, lunate 52.6 (10.1)°; extension: 49.5 (13.0), 37.1 (10.7), 21.0 (8.1)° | as above | `rainbow2012`, Table 2 |
| Third metacarpal against capitate | 1.0 ± 1° more in flexion, 4 ± 2° more in extension | as above | `rainbow2012` |
| Rotation axes | capitate and MC3 axes within about 1 % of the radius-based flexion axis; scaphoid and lunate axes pass near the proximal capitate surface; in flexion the lunate axis is 1.4 mm more proximal and 4.6 mm more volar than the scaphoid's | as above | `rainbow2012` |
| Scaphoid / lunate as % of wrist motion, cadaver simulator, ±35° | 95 ± 20 / 70 ± 12 % (flexion), 83 ± 19 / 37 ± 18 % (extension); scapholunate relative motion 25 and 46 % | 7 fresh-frozen limbs (5 M; 67 y, 37–91), 10 N tone on six wrist tendons, Optotrak | `stoesser2016` (full, PMC5397313) |
| Radial and ulnar deviation | midcarpal 60 % of radial and 86 % of ulnar deviation; the proximal row flexes in radial and extends in ulnar deviation | 8 fresh-frozen wrists, tendon-driven, CT | `kaufmann2005` (abstract) |
| Dart-thrower's path (radial extension to ulnar flexion) | scaphoid and lunate motion least along it (14 men, CT) | — | `crisco2005` (abstract, as summarised by `leventhal2010`) |
| Same, measured in a hammering task | path 41° from the sagittal plane (29–54°); radiocarpal 40 % (scaphoid) and 41 % (lunate) of wrist motion, so midcarpal about 60 %; scaphoid and lunate translate 0.5–0.6 mm | 13 adults (6 M, 7 F; 24.8 y), CT at five hammer positions | `leventhal2010` (full, PMC2901240) |
| Distal row | moves as one within about 3° | 90 healthy adults, 120 wrists, 1,215 positions (Brown carpal database) | `akhbari2019` (full, PMC7376386) |
| Regression of every carpal bone on capitate flexion and deviation | RMSE 2.7–6.0° (flexion), 2.2–5.0° (deviation), 1.0–2.5 mm (volar–dorsal translation), worst for pronation–supination of the bones (3.5–7.3°) | test set 20 subjects, 30 wrists, 259 positions | `akhbari2019`, Table 2 |

**Computed here** (lunate taken as the proximal row's reference, because the scaphoid also turns against the lunate): the midcarpal joint takes 54 % of active flexion and 32 % of active extension in vivo (`wolfe2000`), 58 % of loaded extreme extension (`rainbow2012`), and 30 % (flexion) / 63 % (extension) in the cadaver simulator (`stoesser2016`). The in vivo and cadaver splits disagree on which joint dominates which direction; the cadaver rig drove six tendons at only 10 N, and `rainbow2012` showed that load moves extension into the midcarpal joint. **Composite (judgement):** for an arm moved by its muscles, a 50:50 split of flexion between the two joints (the split the Gonzalez 1997 OpenSim wrist uses, below) is within the measured range of 30–63 %; deviation goes mainly (60–86 %) through the midcarpal joint.

### 4.3 Is a single fixed centre adequate?

- The capitate and third metacarpal turn about axes within about 1 % (direction) of one radius-based flexion axis (`rainbow2012`). The hand therefore behaves as one rigid body turning about a nearly fixed direction; what moves is the **centre**, because the motion is shared between two joints in series.
- `rainbow2012`'s radioscaphoid contact centre moves 5.5 ± 1.0 mm radially and distally in flexion and 2.4 ± 1.0 mm dorsally in extension: the order of the centre's travel **(judgement)**. No study read gives the hand's instantaneous helical axis location against angle in mm; the Brown database (`akhbari2019`, `moore2007`) and the Mayo 4DCT data (`andreassen2026data`, CC BY 4.0) contain the raw transforms to compute it (proposed lab L4).
- The mechanical axes are oblique: the stiffness and range envelope is tilted 26.6 ± 4.4° from pure flexion–extension in 6 cadaver wrists (`crisco2011`, abstract) and the stiffness ellipse about 20° in 10 living adults (`formica2012`, full). The model's two-axis universal joint has its axes on the anatomical directions; the obliquity enters through ligament and passive-muscle stiffness, not the joint axes, so the universal joint can stay **(judgement)**.

### 4.4 Load transmission and cartilage

- **Load share.** With neutral ulnar variance, about 82 % of an axial wrist load crosses the radiocarpal joint and 18 % the ulnocarpal side; shortening the ulna 2.5 mm drops the ulnar share to about 4 %, lengthening it 2.5 mm raises it to about 42 % (`palmer1984`, as quoted by two later papers; the original was not read). A later cadaver study found no relation between ulnar variance and distal ulnar force (`harley2015`, abstract as summarised). Treat 82/18 as a lead.
- **Contact.** Radiocarpal contact area on the radius falls 40 % (lunate) and 66 % (scaphoid) from neutral to extreme flexion and rises 45 % and 13 % in extreme extension; midcarpal contact is larger in extension (`rainbow2012`, full; contact defined as bone surfaces within 2.5 mm, not cartilage).
- **Cartilage thickness, distal radius.** Scaphoid fossa 0.70 ± 0.18 mm, lunate fossa 0.75 ± 0.17, interfossal ridge 0.89 ± 0.23, sigmoid notch 0.64 ± 0.13 mm; under 1 mm everywhere; subchondral bone 2.18 / 1.94 / 1.54 / 1.63 mm (`miyamura2020`, abstract; 17 cadaver wrists, laser scan before and after dissolving the cartilage). The same group's elbow method is the one `cartilage.json` already uses (`miyamura2019`).
- **Cartilage material.** Nothing wrist-specific was found. The FE models use Mooney–Rivlin C10 = 4.1, C01 = 0.41 MPa or linear 11.6 MPa, ν 0.4, taken from other joints (`marques2021`, already registered; `andreassen2026` uses the same constants for its reference model and a calibrated pressure–overclosure law for the working one).
- **Carpal-bone cartilage** (scaphoid, lunate, capitate surfaces): no direct thickness measurement was found; `andreassen2026` morphs a published template to about 0.35 mm per surface. **Access needed** if the carpal bones are built (below).

## 5. Wrist ranges of motion and stability

### 5.1 Ranges

The model's ranges (flexion 87°, extension 79°, `moromizato2016`; radial 24°, ulnar 40°, `kitsoulis2010`) are already sourced; R18d adds the functional and loaded ranges that the carpal kinematics above were measured over:

| Quantity | Value | Source (read) |
|---|---|---|
| Extreme loaded flexion / extension in vivo | 92 ± 8° / 78 ± 5° (extension under 98 N palm push) | `rainbow2012` (full) |
| Largest passive range at ±2 N·m (cadaver) | 111.5 ± 10.2° in the direction of ulnar flexion, 30° from pure flexion; envelope ellipsoidal, tilted 26.6 ± 4.4° | `crisco2011` (abstract; 6 fresh-frozen wrists) |
| Functional range | already registered: `ryu1991`, `palmer1985` | — |
| Hammering arc | 70 ± 10°, centred 36 ± 8° extension and 14 ± 10° ulnar deviation | `leventhal2010` (full) |

### 5.2 Passive stiffness: what resists the wrist when the muscles are relaxed

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Toward flexion / extension (N·m/rad) | 0.554 ± 0.170 / 1.021 ± 0.379 (men 0.605 / 1.146, women 0.429 / 0.717) | 10 right-handed adults (7 M, 3 F; 30 y, 24–42), wrist robot, 0.1–0.2 rad/s, FE −0.8 to +0.6 rad, EMG 1.0 % MVC | `formica2012` (full, PMC3424077, Table 2) |
| Toward radial / ulnar deviation | 1.710 ± 0.573 / 1.245 ± 0.448 | ±0.3 rad | as above |
| Toward pronation / supination (forearm) | 0.240 ± 0.135 / 0.186 ± 0.101 | ±0.8 rad | as above |
| 2-D matrix (FE, RUD; symmetric part) | [1.28, −0.18; −0.18, 1.74] N·m/rad; eigenvalues 1.80 and 1.22; ellipse tilt 21–24° | as above | as above |
| Attribution | mid-range stiffness mainly muscle (`formica2012` discussion citing earlier work); near the limits mainly ligament (citing `crisco2011`) | — | `formica2012` (full; a statement, not a measurement) |
| Cadaver wrist (carpus and capsule, ±2 N·m) | stiffness 0.15 N·m/° (ulnar flexion, least) to 0.4 N·m/° (radial flexion, most) | 6 fresh-frozen wrists | `crisco2011` (abstract; preparation not read) |
| Passive moment at full extension, in vivo | 1.2 N·m; 0.5 N·m at 90° flexion | 10 men | `delp1996` (already in `c_delp1996_wrist_isometric_moments.csv`) |

**Computed here:** the cadaver carpus' end-range stiffness (8.6–22.9 N·m/rad) is at least 15.5 times the living wrist's mid-range stiffness toward flexion; the in vivo values are 0.018–0.030 N·m/° (extension, radial deviation); `delp1996`'s 1.2 N·m at 80° of extension is a secant of 0.86 N·m/rad. The model's passive wrist moment comes only from muscle passive force today (1.2 N·m at full extension, which the test checks). **(Judgement)** A joint-limit term (ligaments and capsule) is needed only within the last 10–20° of each range, and matters for the strength test only through passive moments at the extremes, where `delp1996` already shows them small (≤ 1.2 N·m).

### 5.3 Which ligaments limit the ends of the range

- In 12 young adults, CT-modelled fibres of the palmar radiocarpal ligaments (RSC, LRL, SRL) reach 95–100 % of their longest length in loaded extension; the dorsal radiocarpal ligament (DRC) does so in extreme flexion (distal fibre 99.7 ± 0.4 %); the DIC is near its longest in neutral grip and along the dart-thrower's path. Many fibres stay within 5 % of their longest length through mid-range: the authors conclude the ligaments are recruited in mid-range as well as limiting the ends (`rainbow2015`, full, PMC4844243).
- Over the whole in vivo range the DRC changes length by 5.1 ± 1.5 mm and the DIC scaphoid and trapezoid limbs by 2.7 ± 1.5 and 5.9 ± 2.5 mm; DRC lengthens from ulnar extension to radial flexion, DIC from radial to ulnar deviation (`rainbow2012dorsal`, abstract, n = 28 wrists).

## 6. The carpal ligaments

### 6.1 Intrinsic (between carpal bones)

| Ligament, region | Strength | Stiffness | Subjects | Source (read) |
|---|---|---|---|---|
| Scapholunate (SLIL) dorsal / palmar / proximal (membranous) | yield 260.3 ± 118.1 / 117.9 ± 21.3 / 62.7 ± 32.2 N | dorsal region gives the greatest constraint to differential translation; dorsal and palmar resist rotation | 24 cadaver wrists, bone–ligament–bone, servohydraulic with rotary actuator | `berger1999` (abstract) |
| SLIL whole | failure "as high as 350 N"; dorsal component 270 N (review) | — | review of the group's work | `werner2021` (abstract) |
| SLIL whole, samples | — | 65.5 ± 34.7 N/mm printed; the six printed values give 71.5 ± 39.0 (computed here); E 4.89 MPa | 6 samples | `marques2021` (full; already registered) |
| SLIL in models | — | dorsal 79, volar 33, proximal 25 N/mm (tension-only, 0.03 toe strain) | model inputs traced to Nikolopoulos 2011, a meta-analysis (Chang) and Bajuri 2013 | `andreassen2026` (full) |
| Lunotriquetral (LTIL) palmar / dorsal / proximal | 301 ± 36 / 121 ± 42 / 64 ± 14 N; cutting the dorsal region adds 15.3 ± 5.6° of rotation | — | 12 constraint + 12 failure specimens | `ritt1998` (abstract) |
| Load across the SL joint with the SLIL cut | 25 N (knuckle push-up), 45 N (extended push-up) at half body weight; about 110 N extrapolated to body weight | — | 6 fresh-frozen wrists | `scordino2016` (abstract) |
| Length change of SLIL regions | palmar +18.8 % at 28° extension, +13.0 % at 24° flexion; dorsal +12.4 / +5.7 %; membranous +40.9 / +35.7 % (relative to neutral; small lengths of 4–7 mm make these large) | 6 fresh-frozen arms (28–59 y), 3-D fibre paths | `patterson2013` (full, PMC3583201) |

**Computed here:** the three SLIL regions sum to 440.9 N, the dorsal 59 % of it; the three LTIL regions 486 N, the palmar 62 %. Intrinsic ligaments fail at greater stress and strain than extrinsic ones and are strongly rate-dependent between 1 and 100 mm/min (`nowalk1991`, abstract; already registered).

### 6.2 Extrinsic (radius or ulna to the carpus)

| Ligament | Course | Stiffness used in models (N/mm) | Measured | Source |
|---|---|---|---|---|
| Radioscaphocapitate (RSC), palmar | radial styloid to scaphoid waist and capitate | 10 (`andreassen2026`, a 2-D membrane); 10 (`marques2021`, from Bajuri) | tangent modulus ~83 MPa for the palmar radiocapitate (`savelberg1992`, abstract; already in `ligaments.csv`) | |
| Long radiolunate (LRL) | palmar radius to lunate | 75 | — | `andreassen2026`, `marques2021` |
| Short radiolunate (SRL) | palmar lunate fossa rim to lunate | 75 | — | as above |
| Dorsal radiocarpal (DRC = dorsal radiotriquetral) | dorsal radius (Lister's tubercle region) to dorsal triquetrum tubercle | 75 | tangent modulus ~93 MPa (`savelberg1992`, abstract) | `andreassen2026`; anatomy `viegas1999` (abstract) |
| Dorsal intercarpal (DIC) | triquetrum to lunate, dorsal scaphoid groove and trapezium; with the DRC forms a lateral "V" that acts as a variable-length dorsal radioscaphoid ligament | 150 (capitate–lunate, capitate–scaphoid, as printed in `marques2021`) | — | `viegas1999` (abstract) |
| Radial collateral | radial styloid to scaphoid | 10 | — | `andreassen2026` |
| Ulnolunate, ulnocapitate (from the TFCC's palmar edge) | see section 1 | 40, 75 | length change 0.7–5.2 mm through flexion–extension (as quoted by `patterson2013` from Moritomo 2008) | `andreassen2026` |
| Scaphocapitate | — | 40 | — | `andreassen2026` |

- **No primary tensile test of any extrinsic carpal ligament was read in full.** Every N/mm value above is a model input, and they trace to Bajuri 2013 and earlier (`marques2021`, `andreassen2026`); the measured tangent moduli (`savelberg1992`) and the failure tests (Mayfield 1976/1979, Logan 1986, `nowalk1991`) are known by abstract or citation only. The extrinsic ligaments' stiffness is therefore a **lead**, not an input, as R3 found.
- **Footprints.** `rainbow2015` and `rainbow2012dorsal` placed origins and insertions by hand on CT bone models from published anatomy, not from measured footprints. No measured footprint area or centre against landmarks was found for the carpal ligaments in any open text. Berger's anatomical descriptions (Berger 2001 review; Berger & Landsmeer 1990) are the usual source and are closed (**Access needed**).

## 7. The retinacula as pulleys, and the failing wrist strength test

### 7.1 What the retinacula do

- **Extensor retinaculum.** A band over the dorsal distal radius and ulna with septa to the radius forming six compartments (ECRL and ECRB in the second, ECU in the sixth); it stops the extensor tendons bowstringing (lifting away from the joint) when the wrist extends (`taleisnik1984`, `palmer1985`, abstracts; R10a). In 10 cadaver arms by MRI it is 13.56 mm wide and 1.67 mm thick in neutral, and 8.68 mm wide and 2.15 mm thick in dorsiflexion, where it shortens and thickens at the point where the fourth-compartment tendons bend round it (`massaki2013`, abstract): computed here, −36 % width and +29 % thickness. That is the retinaculum taking the tendons' bend in extension.
- **Flexor retinaculum (transverse carpal ligament, TCL).** Dimensions and moduli are in R10a. It holds FDS and FDP in the carpal tunnel. After it is cut, the finger flexors need significantly more excursion to close the fingers at 60° wrist flexion and at 30° extension, more as the wrist flexes (`netscher1997`, abstract; 8 fresh cadaver arms): the signature of a lost pulley, the tendon's moment arm about the wrist growing. Kline and Moore 1992 (JBJS 74:1478) is the classic statement and was not read (**Access needed**).
- **FCR** runs in its own fibro-osseous tunnel in the trapezium groove; **FCU** inserts on the pisiform; **PL** passes superficial to the TCL and is the one wrist tendon free to bowstring **(anatomy as described in `prantil2012` and `mhanna2016`, R10a)**.
- **Measured moment arms are nearly constant with angle.** "Calculated tendon moment arms were found to be consistent throughout a full range of flexion–extension wrist motion and radioulnar deviation" (`horii1993`, abstract; five prime wrist tendons, fresh cadavers, instantaneous moment arm from excursion). `loren1996` (abstract) found the extensors' torque profiles shaped "primarily by the moment arm–joint angle relations"; its curves were not read.

### 7.2 What the model does (computed here, `r18d_wrist_moment_arms.py`)

Each wrist-crossing muscle in `models/arm/arm.json` wraps on a cylinder fixed to the radius, centred on the wrist and along the flexion axis, with a fixed wrapping sense. The path winds onto the cylinder only on the convex side; on the concave side it runs straight from the last forearm point to the hand point. With no retinaculum in the model, **every extensor bowstrings in extension and every flexor bowstrings in flexion**:

| Muscle | Moment arm, wrist straight | at 45° extension | at 40° flexion | Gonzalez 1997 OpenSim model, 45° ext. / straight |
|---|---|---|---|---|
| ECRB | 11.0 mm | 16.1 mm (×1.46) | 10.2 (on cylinder) | 16.3 mm; ×1.02 |
| ECRL | 9.8 | 15.3 (×1.57) | 9.8 | ×1.10 |
| Extensor digitorum | 12.1 | 20.8 | 12.1 | — |
| FCR | 13.0 | 13.0 (on cylinder) | 17.7 (×1.36) | ×1.03 at 40° flexion |
| FDS / FDP | 12.1 / 9.0 | on cylinder | 14.0 / 11.5 | — |

(ECU and FCU cross from the ulna and depend on the forearm pose; they are left out.) The OpenSim wrist model (`gonzalez1997`, run by the R2 oracle pipeline; licence unclear, numbers only) leads each tendon through via points on the distal carpal row and splits flexion between two axes, and its ECRB moment arm changes by 2 % between straight and 45° of extension. That matches `horii1993`'s "consistent" moment arms; the Kenoma model's +46 % does not.

### 7.3 Bearing on `wrist_strength_compared_with_measurements`

The test fails on extension: the model's extension moment peaks at 11.5 N·m at 45° of extension (+2.1 SD against `delp1996`'s 7.1 ± 2.1 N·m), although it is 7.4 N·m with the wrist straight, and the measured moment was "relatively constant from 30° flexion to 70° extension".

- The radial wrist extensors' moment arms rise by a factor of 1.46–1.57 from straight to 45° of extension (above), almost exactly the test's 11.5 / 7.4 = 1.55. **The extension peak comes from bowstringing that the extensor retinaculum prevents in a real wrist (judgement, strongly supported).**
- **Derived:** if the radial extensors kept their straight-wrist moment arms (same forces, other extensors alike), the 45° moment would be 11.5 × (0.64 to 0.69) = 7.3–7.9 N·m, +0.1 to +0.4 SD from `delp1996`'s mean. The test's extension criterion (|deviation| < 1 SD) would then pass, and the "within 30 % of its peak from 30° flexion to 60° extension" check should still hold, since a constant moment arm flattens the curve. This must be confirmed by running the model with the change; it was not run here (no cargo).
- **The same fix moves the flexion numbers.** FCR (in its own tunnel) and FDS/FDP (under the TCL) bowstring in flexion by +36 % (FCR at 40°). The test's flexion check at 40° (within 1 SD of 12.2 N·m) currently passes with that bowstringing; holding the flexors would lower the 40° flexion moment, perhaps below the measured mean. FCU and PL may legitimately keep some bowstring (pisiform; superficial to the TCL). The flexion and extension checks should be re-baselined together after the retinacula are added **(judgement)**.
- **Not the carpal bones.** The capitate–metacarpal unit turns about one nearly fixed direction (`rainbow2012`), and the Gonzalez model's two-axis split changes ECRB's moment arm by only 2 % over 45°: replacing the rigid hand with carpal bones would not by itself remove the extension peak. The retinaculum constraint is the cause and the cheap fix **(judgement)**.
- Other contributors the test comment already names (fibre operating range, `lieber1998`: ECRB and ECRL work on the descending limb and generate most force with the wrist fully extended; co-contraction of antagonists during the measurement) remain open but are outside this round.

**Proposed representation of the retinacula (line model).** Make each wrist tendon's cylinder hold the tendon on both sides over the range where the retinaculum spans it: the extensors in the 2nd–6th compartments (ECRL, ECRB, EPL, ED, EI, EDM, ECU) under the extensor retinaculum; FCR in its tunnel; FDS, FDP and FPL under the TCL. FCU, PL and APL/EPB are left as they are, or given their own measured lift-off. In the model's wrap code this is a cylinder with a two-sided rule (the "held" variant in the script, whose ECRB arm is 9.8 mm at 45° of extension), or a via point fixed to the radius at the retinaculum plus a second, distal cylinder on the hand. Check against `horii1993` (constant) and the OpenSim sweep (±10 % over ±45°).

## 8. Replacing the rigid hand with carpal bones: what it would take, and which simplification is justified

### 8.1 What it would take

| Need | Available | Source |
|---|---|---|
| Carpal bone geometry | BodyParts3D 4.0 (CC BY 4.0, committed): the hand body already draws 27 atlas bone meshes (`arm.json`), which can be split into separate bodies; 120 CT wrists of healthy adults with kinematics in 1,215 positions (Brown carpal database; licence shown on SimTK as "MIT Use Agreement", full text not read); 3 Mayo participants with 4DCT bones and kinematics, **CC BY 4.0** (`andreassen2026data`, Zenodo 18353473) | `akhbari2019`, `moore2007`, `andreassen2026` |
| Carpal kinematic targets | the regressions and tables of section 4 | `akhbari2019`, `rainbow2012`, `wolfe2000` |
| Ligaments | ~11–20 tension-only lines per wrist, toe strain 0.03, stiffness 10–150 N/mm (model inputs, not measurements; section 6) | `andreassen2026` (calibrated per subject), `marques2021` |
| Cartilage contact | under 1 mm per surface on the radius; carpal surfaces about 0.35 mm templates; calibrated pressure–overclosure law | `miyamura2020`, `andreassen2026` |
| Effort | the Mayo model (radius, ulna, scaphoid, lunate, capitate; 11 ligaments + an RSC membrane; Abaqus explicit) takes about 45 s per simulation on 4 cores, 11 h to calibrate per subject; calibrated errors 5–6° in scaphoid and lunate rotation, and calibration did not help unseen resisted motions (worst 10.7° and 1.7 mm) | `andreassen2026` (full; models and code CC BY-NC 4.0, so numbers only) |

Model validation is weak everywhere: a population ligament set reproduces carpal rotations to 9.5–10.9° RMSE and a subject-calibrated one to about 5–6° (`andreassen2026`); the database regression does as well (2.7–6.0°) with no mechanics at all (`akhbari2019`).

### 8.2 Which simplification is justified for an arm moved by its muscles

1. **Keep the hand (metacarpals with the distal row) as one rigid body.** The distal row moves as one within about 3° (`akhbari2019`) and the third metacarpal follows the capitate within 1–4° (`rainbow2012`).
2. **Keep the two-angle (flexion, deviation) wrist but drive it as two joints in series**: a proximal-row body between radius and hand, its angle a fixed fraction of the wrist angle (about 0.5 for flexion; 0.14–0.40 for deviation, from midcarpal 60–86 %). This is what the Gonzalez 1997 OpenSim model does: its coupler constraints, read from the model file, give each of its two flexion axes and each of its two deviation axes half of the wrist angle, and it gives the proximal row and the TFCC something to load. It costs no new degrees of freedom. It matters for joint loads and for tendons that cross only one row (none of the prime wrist motors do; FCU acts through the pisiform) **(judgement)**.
3. **Add the retinacula as path constraints first** (section 7.3): this is the only wrist change that bears on the strength test.
4. **Do not build eight free carpal bones for the arm.** The carpal bones carry no muscle except through the pisiform; their motion follows from the hand's two angles to within the 3–6° the best mechanical models reach; and the mechanical models need ligament stiffnesses that are themselves unmeasured. A free carpus becomes worth it only for wrist injury questions (scapholunate instability, load through the scaphoid), which are not the arm's purpose **(judgement)**.
5. **Joint limits.** A passive limit term per direction near the end of range, sized to `crisco2011`'s cadaver stiffness (0.15–0.4 N·m/°) and the living wrist's 1.2 N·m at full extension; mid-range passive stiffness is the muscles' and must not be added twice.

## 9. Validation targets

| Id | Target | Value | Source |
|---|---|---|---|
| T-W1 | ECRB / ECRL moment arm, 45° extension against straight | within ±10 % (measured "consistent"; OpenSim +2 / +10 %) | `horii1993` (abstract); `gonzalez1997` model |
| T-W2 | Wrist extension moment against angle | near constant from 30° flexion to 70° extension; peak 7.1 ± 2.1 N·m | `delp1996` (existing test) |
| T-W3 | Proximal row rotation as fraction of the hand's, if the row is added | flexion 0.46–0.70, extension 0.37–0.75 (lunate–scaphoid) | `wolfe2000`, `rainbow2012`, `stoesser2016` |
| T-W4 | Passive wrist stiffness, muscles at rest | 0.55 (flexion), 1.02 (extension), 1.71 (radial), 1.25 (ulnar) N·m/rad near neutral; 1.2 N·m at full extension | `formica2012`, `delp1996` |
| T-F1 | Passive forearm stiffness | 0.24 (pronation), 0.19 (supination) N·m/rad | `formica2012` |
| T-F2 | RUL limb lengths through rotation (check output) | `crowe2020` Table E1 | `crowe2020` |
| T-F3 | DRUJ transverse load–displacement, 3-D model | 1.41 / 2.60 / 3.47 / 4.17 mm at 25–100 N | `lamas2023` |
| T-F4 | Central-band length change through rotation | 1–2 % | `shiode2024` |
| T-F5 | Share of a hand load reaching the proximal radius | 75 ± 2 % intact, 92 ± 2 % with the IOM cut | `pfaeffle2005` (abstract) |
| T-F6 | Radial head anterior offset under 2:1 biceps:triceps load | 5 ± 7 % of capitellar diameter intact | `vannitamby2025` |
| T-F7 | Ulnar share of axial wrist load | about 18 % (lead) | `werner1986`, `palmer1984` |

## 10. Proposed CSV rows

For a new `reference/joints/wrist_carpus.csv` (header as `ligaments.csv`). A selection; the lead can extend it from the tables above.

```
joint,structure,quantity,value,unit,spread_sd_or_range,original_value_and_unit,n,specimen_protocol,source_id,locator,read_level,note
wrist,scaphoid and lunate,rotation as % of capitate: extreme flexion (scaphoid; lunate),70; 46,%,CI 66-73; 43-49,70; 46 %,12,"6 M 6 F, 25 +/- 4 y; CT neutral, extreme flexion, extreme extension under 98 N",rainbow2012,Table 2,FULL,
wrist,scaphoid and lunate,rotation as % of capitate: extreme extension (scaphoid; lunate),74; 42,%,CI 67-82; 33-50,74; 42 %,12,as above,rainbow2012,Table 2,FULL,
wrist,scaphoid and lunate,rotation as % of capitate: active flexion; active extension (scaphoid/lunate),73/46; 99/68,%,,73/46; 99/68 %,10,"5 M 5 F, both wrists, CT",wolfe2000,Abstract,ABSTRACT,
wrist,midcarpal joint,share of radial; ulnar deviation,60; 86,%,,60; 86 %,8,fresh-frozen; tendon-driven; CT,kaufmann2005,Abstract,ABSTRACT,
wrist,distal carpal row,rigidity,within about 3 deg,deg,,,120 wrists,"90 healthy adults (43 M, 47 F); CT; 1215 positions",akhbari2019,Abstract; Discussion,FULL,
wrist,passive stiffness (muscles relaxed),toward flexion; extension; radial; ulnar,0.554; 1.021; 1.710; 1.245,N m/rad,SD 0.170; 0.379; 0.573; 0.448,,10,"7 M 3 F, 30 y; wrist robot 0.1-0.2 rad/s; EMG 1 % MVC",formica2012,Table 2,FULL,
forearm,passive stiffness (muscles relaxed),toward pronation; supination,0.240; 0.186,N m/rad,SD 0.135; 0.101,,10,as above,formica2012,Table 2,FULL,
wrist,scapholunate interosseous ligament,yield strength dorsal; palmar; proximal,260.3; 117.9; 62.7,N,SD 118.1; 21.3; 32.2,,24,bone-ligament-bone,berger1999,Abstract,ABSTRACT,
wrist,lunotriquetral interosseous ligament,failure palmar; dorsal; proximal,301; 121; 64,N,SD 36; 42; 14,,12,bone-ligament-bone,ritt1998,Abstract,ABSTRACT,
wrist,extensor retinaculum,width; thickness: neutral / dorsiflexion,13.56; 1.67 / 8.68; 2.15,mm,,,10,fresh cadaver arms; MRI after tenography,massaki2013,Abstract,ABSTRACT,
wrist,distal radius cartilage,thickness scaphoid fossa; lunate fossa; interfossal ridge; sigmoid notch,0.70; 0.75; 0.89; 0.64,mm,SD 0.18; 0.17; 0.23; 0.13,,17,cadaver; laser scan before/after dissolving cartilage,miyamura2020,Abstract,ABSTRACT,
forearm,DRUJ deep RUL (foveal) footprint,DV length; RU width; area,13.40; 3.98; 43.39,mm; mm; mm^2,SD 2.31; 1.06; 13.49,,11,"fresh-frozen (5 M, 3 F donors, 69 y); 3D scan and 3T MRI",yi2026,Table 1,FULL,
forearm,TFC disc,centre thickness,0.60,mm,SD 0.16,,11,as above,yi2026,Table 1,FULL,
forearm,DRUJ,ulnar head / sigmoid notch radius of curvature,8.3; 17.1,mm,6.45-11; 10.5-29.2,,38,4D CT normal wrists,li2026druj,Results,FULL,
forearm,radioulnar ligaments,straight-line length max supination; neutral; max pronation (sup. volar; deep volar; sup. dorsal; deep dorsal),"17.17, 17.03, 11.90; 15.79, 14.39, 10.28; 9.78, 14.99, 14.80; 10.93, 13.38, 12.97",mm,,,14 wrists,"7 adults (6 M, 1 F); MRI + biplane fluoroscopy",crowe2020,Table E1,FULL,
forearm,DRUJ,displacement under transverse load at 25; 50; 75; 100 N (control),1.41; 2.60; 3.47; 4.17,mm,SD 0.79; 1.26; 1.78; 0.83,,12,"6 M 6 F, 74 y; radius osteotomy; neutral",lamas2023,Table 1,FULL,supersedes the text values
forearm,TFCC parts,tensile modulus volar; ulnar; dorsal; foveal,7.0; 8.7; 5.4; 6.1,MPa,SD 2.4; 2.3; 1.7; 3.3,,12,"6 donors (3 M 3 F, 78 y); forceps grip 5 mm/min",yamazaki2020tfcc,Table 1,FULL,probably a lower bound
forearm,IOM central band,length change over active rotation (proximal; distal),2; 1-2,% of length,SD 0.4,,20 limbs,"10 healthy men, 36.9 y; biplane fluoroscopy",shiode2024,Results,FULL,
forearm,radius,axial translation along ulna through rotation,1.8,mm,SD 0.8,,20 limbs,as above,shiode2024,Results,FULL,not monotonic
elbow,radial head,radiocapitellar ratio under 2:1 biceps:triceps load: intact; restraints cut,5; 78,% of capitellar diameter,SD 7; 34,,8,fresh-frozen 73 y; 90 deg flexion,vannitamby2025,Results,FULL,
```

## 11. Proposed build steps

1. **Retinacula in the line model** (small; bears on the failing test). Add a two-sided rule to the wrist cylinders (or a via point at the retinaculum plus a hand-fixed cylinder) for the tendons under the extensor retinaculum, FCR and the carpal-tunnel tendons. Re-run `wrist_strength_compared_with_measurements` and the moment-arm test, and re-baseline flexion and extension together. Add T-W1.
2. **Passive joint limits.** One end-range term per direction for wrist and forearm, checked against T-W4 and T-F1, after confirming the muscles' own passive moments are not counted twice.
3. **Proximal-row body (optional).** Radius → proximal row → hand, with the row's angles fixed fractions of the wrist angles (flexion 0.5; deviation 0.14–0.40). It adds no degrees of freedom and gives the 3-D model somewhere to put radiocarpal and TFCC contact.
4. **Forearm ligaments as check outputs.** Four RUL limb rods and the IOM central-band rods (law of section 2.2) placed from `yi2026`, `shiode2024` and `carrillo2020` percentages, or `hamze2020forearm` meshes. Report T-F2 and T-F4.
5. **3-D model** (when the forearm and wrist bones are seated). DRUJ contact pairs plus a disc; the IOM as rods or a fibre-reinforced membrane (R14g); PRUJ already built (R16). Validate with T-F3, T-F5, T-F6.

## 12. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| Pulleys and bowstrings | A tendon's moment arm is set by what holds it, not just by the bones: a free cord across a bending joint lifts away and gains leverage. Retinacula keep the moment arm constant | moment arms, muscle paths and wrapping |
| Two joints that look like one | Motion shared between two joints in series; an intercalated segment moved only by its neighbours; why one fixed centre is a good first model | joint axes, rigid bodies |
| A pivot made of two joints and a sheet | Forearm rotation about an axis through two incongruent joints; ligaments that resist translation rather than rotation; the IOM as a load path | elbow joints and ligaments (R14l, R16) |
| Stiffness of relaxed limbs | Passive joint stiffness: muscles in mid-range, ligaments at the ends; anisotropy and the dart-thrower's direction | passive muscle force |

## 13. Proposed labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| L1 Bowstring | Drags the wrist angle with the retinaculum on or off; watches ECRB's path, moment arm and extension moment | the 1.46× rise and the strength-test peak, and how holding the tendon flattens it | one muscle path, trivially small |
| L2 Two-row wrist | Slides the radiocarpal/midcarpal split from 0 to 1 | the hand pose is unchanged; the proximal row's angle and the tendon lengths change slightly | three rigid bodies |
| L3 Radioulnar ligament lengths | Rotates the forearm; moves footprint centres | which RUL limb lengthens, and why it depends on distance from the foveal axis; compare with `crowe2020` | four line segments |
| L4 Where is the wrist centre? | Fits helical axes to CC BY 4DCT transforms (`andreassen2026data`) | the centre's travel in mm; how good a fixed centre is | a few hundred 4×4 matrices |

## 14. Proposed Lean statements

- **Provable.** For a straight segment between a point fixed on each of two bodies hinged about one axis, the moment arm is the distance from the axis to the line through the two points. It is bounded above by the smaller of the two points' distances from the axis; the segment cannot have more leverage than its nearer end. For a cord held on a cylinder of radius r about the axis, the moment arm is exactly r. Together these give the bound behind section 7: wrapping makes the moment arm constant, and bowstringing can only raise it up to that bound.
- **Provable.** With a proximal row turning by a fraction α of the hand's angle, a tendon fixed to radius and hand has the same total length change whatever α is, if both joints share one axis. Moment arms then depend on α only through the axes' offset.
- **Provable.** A tension-only rod with a quadratic toe and a linear branch joined with matching slope has continuous force and stiffness (the rod law of section 2.2).
- **Must be tested, not proved.** The derived 7.3–7.9 N·m extension moment, the carpal fractions, and every stiffness value.

## Sources

Proposed new registry ids, plus registered ids whose read depth this round changed. Registered sources used unchanged are cited by id in the text.

| Proposed id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| `rainbow2012` | Rainbow MJ, Kamal RN, Leventhal E, Akelman E, Moore DC, Wolfe SW, Crisco JJ (2013). In vivo kinematics of the scaphoid, lunate, capitate, and third metacarpal in extreme wrist flexion and extension. J Hand Surg Am 38(2):278–288 | 10.1016/j.jhsa.2012.10.035; PMC3557539 | NIH author manuscript | full |
| `stoesser2016` | Stoesser H, Padmore CE, Nishiwaki M, Gammon B, Langohr GDG, Johnson JA (2017). Biomechanical evaluation of carpal kinematics during simulated wrist motion. J Wrist Surg 6(2):113–119 | 10.1055/s-0036-1588025; PMC5397313 | publisher | full |
| `leventhal2010` | Leventhal EL, Moore DC, Akelman E, Wolfe SW, Crisco JJ (2010). Carpal and forearm kinematics during a simulated hammering task. J Hand Surg Am 35(7):1097–1104 | 10.1016/j.jhsa.2010.04.021; PMC2901240 | NIH author manuscript | full |
| `akhbari2019` | Akhbari B, Moore DC, Laidlaw DH, Weiss APC, Akelman E, Wolfe SW, Crisco JJ (2019). Predicting carpal bone kinematics using an expanded digital database of wrist carpal bone anatomy and kinematics. J Orthop Res 37(12):2661–2670 | 10.1002/jor.24435; PMC7376386; data simtk.org/projects/carpal-database | paper: author manuscript; data: "MIT Use Agreement" (text not read) | full |
| `moore2007` | Moore DC, Crisco JJ, Trafton TG, Leventhal EL (2007). A digital database of wrist bone anatomy and carpal kinematics. J Biomech 40:2537–2542 | 10.1016/j.jbiomech.2006.10.041 | closed | abstract (agent notes) |
| `wolfe2000` | Wolfe SW, Neu C, Crisco JJ (2000). In vivo scaphoid, lunate, and capitate kinematics in flexion and in extension. J Hand Surg Am 25(5):860–869 | PMID 11040301 | closed | abstract |
| `crisco2005` | Crisco JJ, Coburn JC, Moore DC, Akelman E, Weiss APC, Wolfe SW (2005). In vivo radiocarpal kinematics and the dart thrower's motion. J Bone Joint Surg Am 87(12):2729–2740 | PMID 16322624 | closed | abstract (search summary) |
| `kaufmann2005` | Kaufmann R, Pfaeffle J, Blankenhorn B, Stabile K, Robertson D, Goitz R (2005). Kinematics of the midcarpal and radiocarpal joints in radioulnar deviation: an in vitro study. J Hand Surg Am 30:937–942 | PMID 16182048 | closed | abstract |
| `werner2005dtm` | Werner FW, Short WH, Green JK (2005). Changes in patterns of scaphoid and lunate motion during functional arcs of wrist motion induced by ligament division. J Hand Surg Am 30(6):1156–1160 | 10.1016/j.jhsa.2005.08.005; PMC1986800 | author manuscript | full (not used for numbers in the text) |
| `andreassen2026` | Andreassen TE, Trentadue TP, Thoreson AR, An KN, Kakar S, Zhao KD (2026). Rapid personalized computational modeling of the wrist. Med Eng Phys 147 | 10.1088/1873-4030/ae8542; PMC13465003 | CC BY 4.0 | full |
| `andreassen2026data` | Same authors (2026). Rapid Personalized Computational Modeling of the Wrist – Data (bones and 4DCT kinematics, 3 participants) | 10.5281/zenodo.18166548 | **CC BY 4.0** (models 10.5281/zenodo.18166610 and code 10.5281/zenodo.18166628 are CC BY-NC 4.0: numbers only) | record read |
| `formica2012` | Formica D, Charles SK, Zollo L, Guglielmelli E, Hogan N, Krebs HI (2012). The passive stiffness of the wrist and forearm. J Neurophysiol 108(4):1158–1166 | 10.1152/jn.01014.2011; PMC3424077 | author manuscript | full |
| `crisco2011` (registered) | Crisco JJ et al. (2011). The mechanical axes of the wrist are oriented obliquely to the anatomical axes. J Bone Joint Surg Am 93:169–177 | 10.2106/JBJS.I.01222 | closed | abstract |
| `rainbow2015` | Rainbow MJ, Kamal RN, Moore DC, Akelman E, Wolfe SW, Crisco JJ (2015). Subject-specific carpal ligament elongation in extreme positions, grip, and the dart thrower's motion. J Biomech Eng 137:111006 | 10.1115/1.4031580; PMC4844243 | author manuscript | full |
| `rainbow2012dorsal` | Rainbow MJ, Crisco JJ, Moore DC, et al. (2012). Elongation of the dorsal carpal ligaments: a computational study of in vivo carpal kinematics. J Hand Surg Am 37:1393–1399 | 10.1016/j.jhsa.2012.04.025 | closed | abstract |
| `patterson2013` | Patterson RM, Yazaki N, Andersen CR, Viegas SF (2013). Prediction of ligament length and carpal diastasis during wrist flexion–extension and after simulated scapholunate instability. J Hand Surg Am 38(3):509–518 | 10.1016/j.jhsa.2012.12.001; PMC3583201 | author manuscript | full |
| `berger1999` | Berger RA, Imeada T, Berglund L, An KN (1999). Constraint and material properties of the subregions of the scapholunate interosseous ligament. J Hand Surg Am 24(5):953–962 | 10.1053/jhsu.1999.0953 | closed | abstract |
| `ritt1998` | Ritt MJ, Bishop AT, Berger RA, Linscheid RL, Berglund LJ, An KN (1998). Lunotriquetral ligament properties: a comparison of three anatomic subregions. J Hand Surg Am 23:425–431 | 10.1016/S0363-5023(05)80460-5 | closed | abstract (catalogue) |
| `werner2021` | Werner FW (2021). Design requirements for scapholunate interosseous ligament reconstruction. J Wrist Surg 10:484–491 | 10.1055/s-0041-1728802 | closed | abstract |
| `scordino2016` | Scordino L, Werner FW, Harley BJ (2016). Force in the scapholunate interosseous ligament during 2 simulated pushup positions. J Hand Surg Am 41:624–629 | 10.1016/j.jhsa.2016.02.010 | closed | abstract |
| `viegas1999` | Viegas SF, Yamaguchi S, Boyd NL, Patterson RM (1999). The dorsal ligaments of the wrist: anatomy, mechanical properties, and function. J Hand Surg Am 24(3):456–468 | PMID 10357522 | closed | abstract |
| `netscher1997` | Netscher D, Lee M, Thornby J, Polsen C (1997). The effect of division of the transverse carpal ligament on flexor tendon excursion. J Hand Surg Am 22:1016–1024 | 10.1016/s0363-5023(97)80041-x | closed | abstract |
| `massaki2013` | Massaki AN, Tan J, Huang BK, Chang EY, Trudell DJ, Resnick DL (2013). Extensor retinaculum of the wrist: gross anatomical correlation with MR imaging. Skeletal Radiol 42:1727–1737 | 10.1007/s00256-013-1739-8 | closed | abstract |
| `miyamura2020` | Miyamura S, Oka K, Lans J, et al. (2020). Cartilage and subchondral bone distributions of the distal radius. Osteoarthritis Cartilage 28:1572–1580 | 10.1016/j.joca.2020.08.008 | closed | abstract |
| `horii1993` (registered) | Horii E, An KN, Linscheid RL (1993). Excursion of prime wrist tendons. J Hand Surg Am 18:83–90 | 10.1016/0363-5023(93)90250-7 | closed | abstract |
| `palmer1984` | Palmer AK, Werner FW (1984). Biomechanics of the distal radioulnar joint. Clin Orthop 187:26–35 | 10.1097/00003086-198407000-00005 | closed | as quoted |
| `werner1986` | Werner FW, Glisson RR, Murphy DJ, Palmer AK (1986). Force transmission through the distal ulna. Handchir Mikrochir Plast Chir 18:304–308 | PMID 3770570 | closed | abstract |
| `short1987` | Short WH, Palmer AK, Werner FW, Murphy DJ (1987). A biomechanical study of distal radial fractures. J Hand Surg Am 12:529 | 10.1016/s0363-5023(87)80202-2 | closed | abstract |
| `harley2015` | Harley BJ et al. (2015). Ulnar variance and distal ulnar force (cadaver) | not resolved (bvsalud mdl-25459378) | closed | as summarised |
| `ishii1998` | Ishii S, Palmer AK, Werner FW, Short WH, Fortino MD (1998). An anatomic study of the ligamentous structure of the TFCC. J Hand Surg Am 23:977–985 | 10.1016/s0363-5023(98)80003-8 | closed | abstract |
| `nakamura1996` | Nakamura T et al. (1996). Functional anatomy of the triangular fibrocartilage complex. J Hand Surg Br 21:581–586 | 10.1016/s0266-7681(96)80135-5 | closed | abstract |
| `nakamura2000tfcc` | Nakamura T, Makita A (2000). The proximal ligamentous component of the TFCC. J Hand Surg Br 25:479–486 | 10.1054/jhsb.1999.0329 | closed | abstract |
| `nakamura2001` | Nakamura T, Takayama S, Horiuchi Y, Yabe Y (2001). Origins and insertions of the TFCC: a histological study. J Hand Surg Br 26:446–454 | 10.1054/jhsb.2001.0562 | closed | abstract |
| `horiuchi2020` | Horiuchi S et al. (2020). Anatomical relationship between the radioulnar ligaments and the ulnar styloid. J Anat 237:1032–1039 | 10.1111/joa.13275; PMC7704228 | CC BY | full |
| `yi2026` | Yi Z et al. (2026). AI-enhanced quantitative 3D analysis of distal radioulnar ligament insertion footprints. Orthop Surg 18:229–239 | 10.1111/os.70231; PMC12862424 | CC BY 4.0 | full |
| `zhan2025` | Zhan et al. (2025). TFC thickness by MRI in asymptomatic adults. J Orthop Surg Res 20:201 | 10.1186/s13018-025-05618-1 | CC BY-NC-ND | full |
| `li2026druj` | Li E, Bain GI, MacLean SBM (2026). Kinematics of the distal radioulnar joint: a dynamic CT analysis. J Wrist Surg 15:161–167 | 10.1055/a-2506-6910; PMC13002297 | publisher, all rights reserved | full |
| `tolat1996` | Tolat AR, Stanley JK, Trail IA (1996). A cadaveric study of the anatomy and stability of the DRUJ in the coronal and transverse planes. J Hand Surg Br 21:587–594 | 10.1016/s0266-7681(96)80136-7 | closed | abstract |
| `crowe2020` | Crowe MM et al. (2020). In vivo mechanical function of the distal radial ulnar ligaments during rotation of the wrist. J Hand Surg Am 45:1012–1021 | 10.1016/j.jhsa.2020.06.014; PMC7655646 | author manuscript | full |
| `xu2009druj` | Xu J, Tang JB (2009). In vivo changes in lengths of the ligaments stabilizing the DRUJ. J Hand Surg Am 34:40–45 | 10.1016/j.jhsa.2008.08.006 | closed | abstract |
| `stuart2000` | Stuart PR, Berger RA, Linscheid RL, An KN (2000). The dorsopalmar stability of the DRUJ. J Hand Surg Am 25:689–699 | 10.1053/jhsu.2000.9418 | closed | abstract |
| `kihara1995` | Kihara H et al. (1995). The stabilizing mechanism of the DRUJ during pronation and supination. J Hand Surg Am 20:930 | 10.1016/s0363-5023(05)80139-x | closed | abstract |
| `gofton2004` | Gofton WT et al. (2004). Soft-tissue stabilizers of the DRUJ: an in vitro kinematic study. J Hand Surg Am 29:423 | 10.1016/j.jhsa.2004.01.020 | closed | abstract |
| `teule2026` | Teule E, Wolters J, Verdonschot N, Hummelink S, van der Heijden B (2026). Dynamic CT-based assessment of ulnar-sided wrist kinematics. J Hand Surg Eur 51:488–498 | PMC12967434 | CC BY 4.0 | full |
| `oonk2023` | Oonk JGM et al. (2023). Forearm rotation axis by 4D CT. J Hand Surg Eur 48:466 | 10.1177/17531934221142520 | CC BY (Europe PMC flag) | abstract |
| `shiode2024` | Shiode R et al. (2024). In vivo kinematics of the interosseous membrane during forearm rotation. Sci Rep 14:5518 | 10.1038/s41598-024-55956-z | CC BY 4.0 | full |
| `yamazaki2020tfcc` | Yamazaki T, Matsuura Y, Suzuki T, Ohtori S (2020). Measurement of the material properties of the TFCC. J Hand Surg Glob Online 2:90–93 | 10.1016/j.jhsg.2020.01.002; PMC8991837 | CC BY-NC-ND | full |
| `canham2015` | Canham CD et al. (2015). DRUJ reaction force (cadaver). J Hand Surg Am 40:1138 | 10.1016/j.jhsa.2015.03.005 | closed | abstract |
| `weber2023` | Weber et al. (2023). Muscle activation and DRUJ translation by ultrasound. J Hand Surg Eur 48:762 | 10.1177/17531934231168299; PMC10466956 | CC BY-NC | abstract |
| `rougereau2022` | Rougereau G et al. (2022). Shear-wave elastography of the interosseous membrane. J Hand Surg Eur 47:1134 | 10.1177/17531934221114301 | closed | abstract |
| `lamas2023` (registered) | Table 1 now read (full) | 10.1016/j.jhsg.2023.06.003; PMC10721496 | CC BY-NC-ND | full |
| `vannitamby2025` (registered) | now read in full | 10.1016/j.jseint.2024.12.002; PMC11784446 | CC BY-NC-ND | full |

The forearm-joint sources marked full were read by a delegated sub-task of this round. Its notes, with every value and locator, are summarised here; titles of a few abstract-only sources are abbreviated where the notes gave only a journal locator.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Loren GJ et al. (1996). Human wrist motors. J Biomech 29:331–342 (`loren1996`) | 10.1016/0021-9290(95)00055-0 | measured extensor moment arm against wrist angle, for T-W1 | library |
| Kline SC, Moore JR (1992). The transverse carpal ligament: an important component of the digital flexor pulley system. JBJS Am 74:1478–1485 | — | flexor moment arms before and after TCL release | library |
| Ramsay JW et al. (2009). Muscle moment arm and normalized moment contributions as reference data for elbow and wrist models. J Biomech 42:463 (`ramsay2009`) | — | compiled wrist moment-arm curves | library |
| Brown carpal database use agreement | simtk.org/projects/carpal-database | its licence text (shown as "MIT Use Agreement") | SimTK login, or the Crisco lab |
| af Ekenstam F, Hagert CG (1985). Scand J Plast Reconstr Surg 19:17–25; Ward LD et al. (2000). J Hand Surg Am 25:341–351 | 10.1053/jhsu.2000.jhsu25a0341 | notch geometry; DRUJ sectioning force–translation | library |
| Stuart 2000, Kihara 1995, Gofton 2004, Haugstvedt 2006, Arimitsu 2011, Xu & Tang 2009 (DOIs above and in the notes) | — | DRUJ force–translation (N/mm) and limb lengths at 7 angles | library |
| Chidgey 1991; Adams & Holley 1993 (J Hand Surg Am 18:919) | — | TFCC disc properties and strain | library |
| yamazaki2024 (registered) | 10.1016/j.jbiomech.2024.112204 | IOM central and accessory band force–strain curves | library |
| Mayfield 1976 (Anat Rec 186:417), Logan 1986, Savelberg 1992 full text, Berger 2001 review | — | primary extrinsic ligament failure and stiffness; footprints | library |
| Crisco 2011 full text (`crisco2011`) | 10.2106/JBJS.I.01222 | neutral zones and stiffness by direction, specimen preparation | library (PMC copy blocked by captcha this session) |
| Malone 2015 a/b, Lanting 2013 | — | DRUJ/PRUJ contact and IOM tension in N through rotation | library |
