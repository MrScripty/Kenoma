# R18c: the joints of the shoulder girdle

Research round R18, topic c, written 2026-11-18 for the owner's goal of a complete, research-backed arm. It covers four things:

- the glenohumeral joint: its cartilage, labrum, capsule and ligaments;
- the acromioclavicular and sternoclavicular joints;
- the coracoacromial arch and the subacromial space;
- the scapulothoracic gliding plane.

It also covers what the present model lacks at the shoulder. Base: `feature/accurate-arm-baseline` at 307b154a, read-only. No code, spec, registry, book, plan, issue or ledger file was changed, no cargo was run, and nothing was committed.

The round extends earlier reports and does not repeat them:

- **R3** (`r3-joint-ligament-cartilage.md`, with rows in `reference/joints/*.csv`): shoulder cartilage thickness and moduli, abstract-level IGHL, SGHL and CHL tensile data, labrum moduli, and the Menze 2025 ligament model.
- **R6** (`r6-shoulder-girdle.md`): the rhythm, the Holzbaur couplings and the Seth model.
- **R14m** (`r14m-joint-geometry.md`, section 3): the composite rhythm, the Kolz data set and the girdle's needs list.
- **R14e**: the subacromial bursa as an analogue.
- **The `atlas_shoulder.rs` test notes** (`models/arm/build-report.md`).

A value that any of these already holds is cited by id, not copied again.

**Labels** (as in R10a):

- `full`: the methods and the passages the number comes from were read.
- `abstract`: only the indexed abstract was read; the number is a lead, not a model input.
- `secondary`: read in one paper and attributed by it to another.
- **computed here**: produced by a script in `tools/research/r18c/`.
- **derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

**How the reading was done.** The literature was read by three delegated searches, which used PMC, Europe PMC abstracts and open publisher pages. I checked their numbers for internal consistency but did not re-read every paper. Each row carries the read depth the search reported. Numbers the searches flagged as unverified are marked so.

## Summary

1. **The model has no shoulder joints yet.** The shoulder is a ball joint at the centre of the humeral head. The scapula and clavicle are fixed to the thorax as geometry (`spec.toml`: `scapula = { body = "thorax" }`). There is no cartilage, capsule, ligament, labrum, acromion contact or scapulothoracic surface at the shoulder. Every item in this report is new to the model.

2. **The atlas girdle is not in a standing resting posture (computed here).** In the atlas's own ISB thorax frame (ISB is the International Society of Biomechanics convention for joint axes), the atlas scapula has:
   - 15.5° of protraction (internal rotation), against 41.1° measured with bone pins (`ludewig2009`) and 39° by fluoroscopy (Kolz data, r14m);
   - 17.1° of upward rotation, against 5.4° (pins) and −8° (fluoroscopy);
   - 14.4° of anterior tilt, against 13.5°, which agrees.
   
   So the atlas scapula sits about 24° more retracted and 12–25° more upwardly rotated than people standing with the arm at the side. The clavicle is 16.6° elevated, against 5.9° (pins).
   
   R6 chose to treat the atlas pose as the rhythm's value at 11° of elevation. That choice inherits these offsets, which matter to every muscle that crosses from the scapula. **The rhythm's starting pose needs a decision before I21 is built.**

3. **The atlas glenohumeral geometry is plausible but small (computed here):**
   - The glenoid is 32.8 mm high and 26.0 mm wide, about 1.8 and 0.9 SD below Iannotti's 140 shoulders (39 ± 3.5, 29 ± 3.2; abstract).
   - Retroversion is 6.9° and superior inclination 4.2°.
   - The bony glenoid radius is 26.5 mm, against a head radius of 22.9 mm.
   - The bone-to-bone space is 2.0 mm at its least and 3.4 mm median to the head sphere (2.3 mm to the head mesh). That roughly fits the 2.9–3.7 mm of combined cartilage measured, so cartilage can be added with little reshaping.

4. **Glenohumeral ligaments.** These are new to the project's records:
   - full-text footprints and band dimensions of the inferior glenohumeral ligament (`nourissat2024`, CC BY);
   - capsule attachment widths (`momma2018`, CC BY);
   - Veronda–Westmann hyperelastic coefficients for the axillary pouch, posterior capsule and anterior band (`voycheck2010`, `rainis2012`, full);
   - in vivo ligament elongation over postures (`massimini2012`, CC BY);
   - finite-element evidence that the capsule must be modelled as a sheet, not as discrete bands (`moore2010`, already registered, full).
   
   One derived check: the Menze model's per-strain stiffnesses are consistent with Boardman's measured SGHL and CHL stiffness only if those ligaments are about 30 mm long, which is anatomically right (computed here). An approximate stiffness for each band is derived in section 2.4.

5. **The acromioclavicular and sternoclavicular joints:**
   - footprint areas for the coracoclavicular, coracoacromial and sternoclavicular ligaments, read in full (`chahla2018`, `leejt2014`);
   - stiffness and failure of the coracoclavicular complex (`harris2000`, `costic2003`, `costic2004`, abstracts);
   - the only moduli by strain rate for the AC, CC and SC ligaments (`koh2005`, full, an elderly sample);
   - restraint shares by direction (`fukuda1986`, `debski2001`, `klimkiewicz1999`, abstracts).
   
   No toe-region strain was found for any girdle ligament.

6. **The subacromial space.**
   - The atlas acromiohumeral distance is 6.0 mm bone to bone. Radiographs give 9–10 mm (`petersson1984`) and 3-D MRI gives 7.0 ± 1.6 mm at 30° abduction (`graichen1999`).
   - The atlas acromion is short: acromion index 0.56 against 0.64 normal (`nyffeler2006`, secondary), and critical shoulder angle 28.3° against 33.1° in controls (`moor2013`, abstract).
   - In vivo the space closes to 1.8–2.6 mm at 80–100° of elevation (`giphart2012`, abstract).
   
   An acromion contact is therefore needed for any motion above about 60° **(judgement)**.

7. **The scapulothoracic plane.**
   - No stiffness or friction has been measured. Every model treats it as a frictionless constraint: an ellipsoid, or two points held on one.
   - The atlas places AI and TS 8.9 and 12.7 mm from the ribs (computed here). AI is the inferior angle of the scapula; TS is the point where the scapular spine meets the medial border.

8. **Glenohumeral translation in vivo is small and should be predicted, not imposed.**
   - Superior–inferior: 1–3 mm. Anterior–posterior: 2–6 mm (`giphart2013`, `massimini2012`, `sahara2007gh`, `graichen2000b`).
   - A ball joint, as now, is within that band. R14m found the Kolz data fit a ball joint to 0.4–1.1 mm.
   - A contact-based joint (cartilage plus capsule plus labrum) is the honest later step. Its validation targets are these translations.

**Recommendation.**

Build the shoulder in three stages:

1. **Kinematic girdle (I21).** Add the composite rhythm of r14m, starting from a corrected resting pose, with SC, AC and GH centres and the ISB landmarks picked in section 1. Add an acromion and coracoid wrapping or contact surface for the muscle lines. Add passive end-range torques from the capsule, derived from the ligaments of section 2, in place of the present stop-free joint.
2. **Ligament lines for the girdle.** Add the conoid and trapezoid lines, which keep the AC joint and clavicle axial rotation honest, and the SC posterior capsule. In the 1-D model, represent the glenohumeral capsule by six wrapping lines (SGHL, MGHL, AB- and PB-IGHL, CHL, posterior capsule), set slack from the strains of `menze2025`.
3. **3-D glenohumeral joint.** Cartilage layers, labrum and a capsule membrane in the tissue simulation, validated against in vivo translation and contact.

The scapulothoracic plane stays a kinematic constraint until the scapula is moved by its own muscles.

**Questions for the owner:**

- Should the girdle start from the atlas pose (simplest, but about 24° too retracted) or be re-posed to a measured resting posture?
- Is the Koh 2005 ISB abstract, an elderly sample, acceptable as the source of AC, CC and SC moduli until a full paper is found?
- Several key tables are paywalled; see "Access needed".

## 1. The atlas shoulder, measured (computed here)

Script: `tools/research/r18c/r18c_atlas_shoulder.py`, 40 of 40 values reproduced.

- **Meshes:** BodyParts3D 4.0, CC BY 4.0: scapula FJ3384, humerus FJ3368, clavicle FJ3362, ribs 2–8, and the thorax landmark bones.
- **Head:** the humeral head centre and radius are the builder's sphere fit (`landmarks.json`).
- **Distances:** bone to bone, because the atlas has no shoulder cartilage.

### 1.1 Glenoid and head

| Quantity | Atlas | Measured | Source |
|---|---|---|---|
| Head radius (sphere fit) | 22.9 mm | 24 ± 2.1 (19–28) coronal | `iannotti1992` (abstract), z = −0.5 |
| Glenoid height (long axis of the bony patch) | 32.8 mm (31.4–34.4 over thresholds) | 39 ± 3.5 (30–48); women 32.6 (secondary) | `iannotti1992` (abstract), z = −1.8; `churchill2001` (abstract/secondary) |
| Glenoid width | 26.0 mm (24.1–26.6) | 29 ± 3.2 (21–35), lower half | `iannotti1992`, z = −0.9 |
| Width / height | 0.80 | 0.74 (29/39) | — |
| Bony glenoid radius | 26.5 mm (26.1–29.3) | conformity head/glenoid 0.72 coronal, 0.63 sagittal (93 cadavers, radiographs) | `mcpherson1997` (abstract). Atlas conformity 0.86 is more congruent than average; 16 % of McPherson's were above 0.9 |
| Version (normal against the Friedman line) | 6.9° retroversion | 1.23° mean retroversion; white men 2.87° | `churchill2001` (abstract), 344 scapulae aged 20–30 |
| Inclination | 4.2° superior | about 4° (secondary; sign differs between reports) | `churchill2001` via secondary, unverified |
| Bone gap to head sphere, over the glenoid patch | min 2.0, median 3.4, 90th percentile 4.4 mm | combined cartilage 3.73 mm (sections, elderly); 2.9 mm (MRI centre, young) | `carlson2023`, `schleich2017` (both full, via R3) |
| Bone gap to the head mesh | min 0.9, median 2.3 mm | — | the mesh is coarser than the sphere fit (rms 0.57 mm) |

Method choices:

- The glenoid is the connected patch of scapula vertices facing the head centre (normal within 40°) and lying less than 5 mm outside the head sphere.
- The sensitivity sweep covers 4–6 mm and 40–55°.
- Height and width are extents along and across the patch's principal axis.
- The atlas joint-gap table (`joint_gaps.json`) gives a 0.58 mm least distance for the whole humerus. That minimum lies off the articular patch.

**Reading.** With 1.6 + 2.1 mm of cartilage (Carlson), the layers would overlap the atlas space by about 0.4 mm at the median. With MRI-thickness cartilage (1.4 + 1.5 mm) they would leave 0.5 mm. Either way, cartilage of measured thickness fits with a sub-millimetre seat adjustment. The elbow, by contrast, needed whole bones moved (r14m) **(judgement)**.

The glenoid is small for a man, and the atlas donor is not documented in what we hold. Its retroversion is within the population range of about −10° to +10° (the range is not read in full).

### 1.2 Landmarks and resting girdle angles

Landmarks were picked by rule:

- **AI:** the lowest vertex.
- **TS:** the most medial vertex in the upper 45 % of the scapula. The medial border bends there.
- **AA:** the vertex above the head centre furthest in the lateral-posterior direction.
- **SC and AC:** the clavicle's most medial and most lateral vertices.

The atlas coordinates, in mm, are AI (−94.4, −5.3, 1184.0), TS (−57.1, −11.0, 1298.0) and AA (−161.8, −35.6, 1333.5).

Angles are given in two frames:

- **Atlas axes:** the thorax taken as upright, the model's convention.
- **The atlas's own ISB thorax frame:** IJ, PX, C7 and T8 by the builder's rule (`crates/arm_builder/src/borrowed.rs`). Its up axis leans 7.3° back.

| Angle (Y–X′–Z″) | Atlas axes | Atlas thorax frame | `ludewig2009` rest (pins, n = 12, mean ± SE) | Kolz data, first bin (r14m, n = 20, mean ± SD) |
|---|---|---|---|---|
| Scapular internal rotation (protraction) | 13.2° | 15.5° | 41.1 ± 2° | 39.0 ± 8.8° |
| Scapular upward rotation | 18.2° | 17.1° | 5.4 ± 1° | −8.3 ± 7.5° |
| Scapular tilt (− anterior) | −6.7° | −14.4° | −13.5 ± 2° | −11.9 ± 7.6° |
| Medial border TS–AI from vertical, frontal plane | 18.2° | — | — | — |
| Clavicle retraction | 23.0° | 21.2° | 19.2 ± 2° | — |
| Clavicle elevation | 13.2° | 16.6° | 5.9 ± 1° | — |
| Clavicle length (vertex extremes) | 151 mm | — | 149 ± 9.1 mm (120 dry bones, `rios2007`, abstract) | — |

**The differences in the atlas thorax frame:**

- Protraction is 23.5–25.6° too low.
- Upward rotation is 11.7–25.4° too high.
- Tilt agrees to 0.9°.
- Clavicle elevation is 10.7° too high (computed here, `r18c_arithmetic.py`).

These exceed the 6–11° individual error of any regression rhythm (`xu2016`). The likeliest cause is that the atlas was imaged lying down, with the shoulders drawn back and up **(judgement)**. BodyParts3D's source posture is not documented in the files we hold.

**Consequence for I21.** R6 and r14m apply the rhythm as rotations relative to the atlas pose, from e₀ = 11.1°. A rhythm started there carries a scapula that is 24° retracted and 12–25° upwardly rotated through the whole motion.

Two alternatives:

- **(a)** Re-pose the scapula and clavicle to Ludewig's Table I resting angles about the SC and AC centres before the rhythm is applied. The muscle attachments move with them, and the cuff's sarcomere-length calibration (`ward2006cuff`, arm at the side) is redone at the new pose.
- **(b)** Keep the atlas pose and state the offset.

Option (a) is the accurate one. It changes every scapular muscle path, so it is the owner's decision.

### 1.3 Arch and subacromial space

| Quantity | Atlas | Measured | Source |
|---|---|---|---|
| Acromiohumeral distance (AHD), bone to bone, at the atlas pose (arm about 11° abducted) | 6.0 mm | 9–10 mm, arm at the side (175 shoulders, AP radiograph); 3-D minimum 7.0 ± 1.6 mm at 30° abduction (12 volunteers, open MRI) | `petersson1984` (abstract); `graichen1999` (abstract) |
| Acromion index, 3-D along the glenoid normal | 0.56 | 0.64 normal; 0.73 cuff tear; 0.60 osteoarthritis | `nyffeler2006` (secondary only) |
| Critical shoulder angle (true-AP projection) | 28.3° | controls 33.1° (26.8–38.6); cuff tear 38.0°; osteoarthritis 28.1° (radiographs, about 100 per group) | `moor2013` (abstract) |
| Coracohumeral distance | 12.0 mm | 10.0 ± 1.3 mm (35 controls, axial MRI) | `richards2005` (abstract) |

**What the atlas acromion means.** The atlas acromion is short and sits low over the head:

- The AHD is 2–4 mm under the radiographic and MRI values.
- The acromion index and critical shoulder angle are at the osteoarthritis end of the range.

A model that lets the humeral head, or the supraspinatus line, rise towards it will meet it earlier than a typical shoulder would **(judgement)**.

The 3-D measures here are not identical to the radiographic definitions. The radiographs project onto a film plane; here the distances are taken along the glenoid normal. Treat the comparison as within a few degrees or hundredths.

### 1.4 Scapula on the rib cage

- AI lies 8.9 mm and TS 12.7 mm from the nearest rib surface (ribs 2–8). That space holds serratus anterior, subscapularis and the two constant bursae (section 4).
- No measured normal value was found to compare.

## 2. The glenohumeral joint

### 2.1 Cartilage

R3 holds the thickness and material rows:

| Measure | Value | Source |
|---|---|---|
| Thickness, cadaver sections | head 1.59, glenoid 2.14 mm; glenoid thin centrally, thick at the rim | `carlson2023` |
| Thickness, MRI | 1.3–1.5 mm, flat | `schleich2017` |
| Equilibrium aggregate modulus | 0.12–0.18 MPa | `huang2005` |
| Glenoid HA₀ | 0.32 MPa | `loy2018` |
| Instantaneous modulus under the labrum | 1.6–2.0 MPa | `carey2000` |
| Whole-joint friction | 0.0008–0.006 | `jones2015` |

New this round:

| Quantity | Value | Subjects / method | Source | Depth |
|---|---|---|---|---|
| Pattern | glenoid thickest inferiorly and anteriorly, thinnest centrally; head thickest centrally and superiorly | 9 specimens, CT | `zumstein2014` | abstract |
| Pattern | head thickest centrally, thinning to the edge | 16 heads, sections | `fox2008` | abstract |
| Cartilage-surface conformity | head and glenoid cartilage radii within 2 mm in 88 % of joints, within 3 mm in all; surfaces spherical to 1 % of the radius. The bony mismatch is made up by thicker glenoid cartilage at the rim | cadavers, stereophotogrammetry | `soslowsky1992` (registered, abstract) | abstract |
| MR accuracy | mean absolute error 0.27 mm (glenoid), 0.29 mm (head) | 17 cadaver shoulders | `yeh1998` | abstract |
| Contact area against elevation | rises to 5.07 cm² at 120°, falls to 2.59 cm² at 180°; on the head, moves from inferior to superocentral-posterior | cadavers, simulated muscles | `soslowsky1992b` | abstract |
| Peak pressure | 5.1 MPa at 90° abduction + 90° ER under one arm's weight; above 10 MPa under twice that; one or two peaks | 10 cadavers, pressure film | `conzen2000` | abstract |
| Joint force in vivo | under 100 % BW for most daily tasks; 2 kg lifted to head height 98.3 % BW (93–103.6); set down 131.5 % BW; up to 238 % BW in straight-arm elevation with weight; implant friction 0.1–0.2 | 1–6 patients with instrumented hemi-implants | `bergmann2007`, `westerhoff2009`, `bergmann2011` | abstract |

**Derived (computed here):**

- With 723 N, which is 98.3 % BW for a 75 kg person (a chosen mass), over 5.07 cm² of contact, the mean pressure is 1.4 MPa. That is consistent with Conzen's peaks of about 5 MPa.
- The equilibrium foundation modulus, HA/h, is 4.0 × 10⁷ N/m³.
- The pressure modulus used by `menze2025`, 9.3 × 10⁹ N/m³, implies an aggregate modulus of 34.7 MPa over 3.73 mm. That is an instantaneous, not an equilibrium, stiffness, and about 230 times Huang's equilibrium value.

A contact law should be chosen for the time scale of the motion. The elbow's p17 defaults already settled this question for that joint.

### 2.2 Labrum

| Quantity | Value | Source | Depth |
|---|---|---|---|
| Socket depth with labrum | about 9 mm superoinferiorly, about 5 mm anteroposteriorly; the labrum supplies about 50 %. A Bankart lesion takes AP depth from 5.0 to 2.4 mm | `howell1989` (25 shoulders) | abstract |
| Labral height × thickness | superior 5.96 × 6.02 mm; anterior 3.63 × 3.94 mm | Alashkham 2019 via `almajed2021` | secondary |
| Stability ratio (tangential/compressive force) | labrum intact: inferior 59.8 ± 7.7 %, anterior 32.0 ± 4.4 %. Removal lowers it by 9.6 ± 1.7 % on average. Higher with the arm hanging than abducted | `halder2001` (10 cadavers, 20–60 N) | abstract |
| Stability ratio | up to 60 % of the compressive load; labrum removal −20 % | `lippitt1993` (10 cadavers, 50 and 100 N) | abstract |
| Effective depth | superior 4.8, inferior 4.9, anterior 2.2, posterior 2.1 mm | UW Matsen laboratory web page | not peer reviewed; lead only |
| Labral compressive modulus | 69.7 MPa (Smith, via review); rapid-indentation values of 0.11–0.41 MPa are in R3 (`carey2000`) | `almajed2021` | secondary. The two differ by about 200 times, by method; unresolved |
| FE sensitivity | a thinner labrum raises axillary-pouch strain by 10.5 %; a softer one by 15.5 % | `drury2010` | abstract |

### 2.3 Capsule and ligaments: anatomy and footprints

| Structure | Humeral attachment | Glenoid attachment | Dimensions | Source | Depth |
|---|---|---|---|---|---|
| SGHL | 9.5 ± 3.2 mm along the cartilage margin, 12:55–1:40 | 1.9 ± 1.2 mm medial to the labral rim, 12:30–12:45 | midpoint diameter 5.99 mm (5.25–6.91) | `dekker2020`; `dhanaraj2021` | abstract |
| MGHL | 16.4 ± 3.0 mm, 2:10–3:35 | confluent with the labrum, 1:50–2:35. Present in 84 %; cord-like in 9 % | — | `dekker2020`; Steinbeck, Ide via `almajed2021` | abstract / secondary |
| IGHL anterior band (AB) | 12.0 ± 3.0 mm, 4:05–5:10 | 3:30–4:05; bony footprint 48.4 ± 24.5 mm² | **length 47 ± 6 mm, width 14 ± 3, thickness 1.8 (1.4–2.0)** | `dekker2020` (abstract); `nourissat2024` (full, 12 shoulders, 8 M 4 F, 74 y) | full / abstract |
| IGHL posterior band (PB) | 12.0 ± 1.4 mm, 7:40–8:50 | 7:35–8:50 | **length 54 ± 7, width 16 ± 5, thickness about 1 mm**; distinct in 10 of 12 | as above | full / abstract |
| Axillary pouch | attachment width 17.3 ± 0.9 mm, the widest. The humeral insertion is collar-like or V-shaped (`obrien1990`, R3) | glenoid attachment 4.6–7.6 mm wide | thickness 1.95–2.08 mm | `momma2018` (full, 11 Japanese, 83 y); `voycheck2010` (full) | full |
| CHL | 10.0 ± 4.0 mm, 11:55–12:40, into the supraspinatus (11/26), the interval (11/26) or split | lateral base of the coracoid; origin 12.9 mm long | diameter 5.13 mm; MRI thickness 2.84 ± 0.67 mm; 59° to the glenoid face | `dekker2020`; `yang2009`; `dhanaraj2021`; `cho2020` | abstract |
| Capsule thickness by region | — | — | anterior 2.42, inferior 2.80, posterior 2.22 mm; 3.03 at the glenoid → 2.17 at the humerus (histology). Strips: posterior 1.0 ± 0.4, anterior 1.8 ± 0.3, superior 1.6 ± 0.4, inferior 1.5 ± 0.3 | `ciccone2000` (8 shoulders); `itoi1993caps` (12) | abstract |
| Capsular insertion plane | on a plane (± 1.4 mm) at 14.5 ± 3.6° to the articular margin | — | — | `amadi2008` (8) | abstract |
| Rotator interval | supraspinatus–subscapularis gap 21.6 mm at the rim (27.8 distended); 11.4 mm to the coracoid. Two layers medially, four laterally | — | — | `tetro2002`; `jost2000` | abstract |
| Joint volume | 36 ± 9 mL | — | — | `yamamoto2006` (7) | abstract |

Fibre architecture:

- The capsule's collagen is multiaxial: radial and circular posteriorly, crossed spirally anteroinferiorly (`gohlke1994`, abstract).
- Only 23–29 % of fibres lie within a 20° band of one direction (`debski2003`, abstract).

### 2.4 Mechanics

**Constitutive data (new).** These are Veronda–Westmann coefficients, W = C₁[e^{C₂(Ĩ₁−3)} − 1] − (C₁C₂/2)(Ĩ₂−3).

| Tissue | C₁ (MPa) | C₂ | Small-strain E = 3C₁C₂ (computed here) | Subjects | Source | Depth |
|---|---|---|---|---|---|---|
| Axillary pouch | 0.25 ± 0.28 (fit to each); 0.16 (averaged curve) | 7.97 ± 3.5; 9.3 | 4.5 MPa | 20 (10 F, 10 M), 53 ± 9 y; 10 mm/min to about 15 % | `voycheck2010` | full |
| Posterior capsule | 0.42 ± 0.24; 0.34 | 7.50 ± 2.9; 8.5 | 8.7 MPa | 18, as above | `voycheck2010` | full |
| IGHL anterior band | 0.71 ± 0.51; 0.36 | 3.2 ± 1.8; 4.6 | 5.0 MPa | 6 (4 M 2 F), 57 ± 8 y | `rainis2012` | full |
| Capsule regions, inverse FE (hypoelastic) | E 2.05–4.92 MPa, ν 0.4995 | — | — | 1 male, 45 y | `moore2010` (registered) | full |

In the coefficient tables, sex and region did not differ significantly. The between-specimen coefficient of variation of C₁ is 112 %.

The small-strain moduli of 4.5–8.7 MPa agree with Moore's inverse-FE values of 2–5 MPa. They are an order below the tangent moduli of 15–63 MPa in the linear region, which shows how strongly nonlinear the tissue is:

| Tissue | Tangent modulus | Source | Depth |
|---|---|---|---|
| Axillary pouch | 14.8 ± 13.1 MPa | `moore2004` | abstract |
| Posterior capsule | 31.5 ± 12.7 MPa | `moore2005` | abstract |
| IGHL superior band | 62.6 MPa | `ticker1996`, R3 | abstract |
| Anterior band at λ 1.2–1.3 | 39.1 ± 26.6 MPa | `rainis2012` | full |

Anisotropy, the ratio of longitudinal to transverse modulus:

| Tissue | Ratio | Source | Depth |
|---|---|---|---|
| Axillary pouch | 3.3 ± 2.8 | `moore2004` | abstract |
| Posterior capsule | 4.8 ± 4.2 | `moore2005` | abstract |

Viscoelastic data:

- **Strain rate:** failure stress is higher at about 10 %/s (`ticker1996`) than at slow rates (`bigliani1992`). That is a rate effect, but no rate law could be fitted.
- **Relaxation and creep:** no relaxation or creep constants were found for any glenohumeral ligament.
- **CC ligaments:** stress relaxation of 31–36 % was measured (`costic2003`, abstract), the only relaxation value for any girdle ligament.

**Failure.**

| Quantity | Value | Source | Depth |
|---|---|---|---|
| IGHL complex, apprehension position | ultimate 353 ± 32 N; glenoid failure stress 9.6 ± 2.1 MPa | `mcmahon1998` (11) | abstract |
| IGHL complex | yield 491 N, ultimate 585 N; strain at yield 13.0 ± 0.7 %, at failure 15.4 ± 1.2 %; permanent strain 2.4 ± 1.1 % | `mcmahon1999` (12) | abstract |
| IGHL complex, 90° abduction + ER | 712.9 ± 238.2 N; midsubstance strain at failure 7.23 ± 2.25 % | `stefko1997` (13) | abstract |
| Age | old specimens fail at 61 % of the young specimens' load and 46 % of their stress | `lee1999` (5 young, 7 old) | abstract |
| Non-recoverable strain after subluxation | 3–7 %, on the glenoid side | `malicky2002` | abstract |
| Insertion vs midsubstance | bone-to-bone failure strain 21–30 % against midsubstance 8–11 % (R3 rows) | `ticker1996`, `bigliani1992` | abstract |

**Structural stiffness (derived, computed here).**

| Band | Derivation | Stiffness (N/mm) | Measured comparison |
|---|---|---|---|
| SGHL | Boardman, measured | 17.4 | — |
| CHL | Boardman, measured | 36.7 | — |
| AB-IGHL | E·A/L = 62.6 MPa × 14 × 1.8 mm² / 47 mm | 33.6 | Rainis linear region of a 20 × 15 mm sample: 52.4 ± 30.0 |
| PB-IGHL | E·A/L = 40.0 × 16 × 1.0 / 54 | 11.8 | — |
| AB-IGHL, from Menze's per-strain value | 582 N / 47 mm | 12.4 | — |

- The Menze SGHL and CHL values, 550 and 1099 N per unit strain, match Boardman's stiffnesses if the ligaments are 31.6 and 29.9 mm long.
- The AB-IGHL estimates span 12–34 N/mm, a factor of 2.7 between Menze's model value and the E·A/L estimate. Use 12–34 N/mm as the band's range. **Derived.**

**Which posture tightens what.**

- **Cadaver taut angles:**
  - AB: 97 ± 9° of ER with the arm at the side, 81 ± 19° abducted.
  - PB: 64 ± 9° of IR, 87 ± 10° of abduction (`nourissat2024`, full).
- **In vivo elongation, relative to the length at 0°** (`massimini2012`, 5 men, dual fluoroscopy, full). These are relative changes, not strain:
  - AB-IGHL +106 % at 45° abduction and +175 % at 90° + maximum ER;
  - PB-IGHL +101 % at 90° + maximum IR;
  - MGHL +82 % at maximum ER;
  - SGHL shortens at 90° abduction.
- **CHL strain** (strain gauge, 9 cadavers) is positive only with the arm adducted and externally rotated: 5.7–7.9 % from 40° ER to maximum. It is zero at 90° abduction and in flexion (`izumi2011`, abstract).
- **CHL sectioning** adds 32° of ER (`neer1992`, 63 shoulders, abstract).
- **In situ force** (robot with a universal force sensor):
  - The capsule carries no force in mid-range.
  - Under anterior load: SGHL + CHL 26 ± 16 N at 0°, AB-IGHL 30 ± 21 N at 90° (`debski1999`).
  - Capsule 39–40 N under 44 N of anterior load (`sekiya2012`).
  - At 10 mm of translation the force rises exponentially, to 172–239 N (`malicky1996`). All abstract.
- **Glenoid-side strain** is 1.5–4 times the humeral-side strain (`ellis2010`, full). Glenoid-side AB strain is 15–37 % from 20 to 50° ER at 60° abduction (`drury2011`, full).
- **A sheet, not bands.** A continuous capsule model matched measured strain within 5 %; a discrete-band model did not (17 % error, 437 % at one insertion; `moore2010`, full). This is the strongest modelling result of the section.

**Rotator interval.**

- Sectioning increases flexion, extension, ER and adduction and gives inferior and posterior instability; imbrication does the opposite (`harryman1992ri`).
- In ER, the CHL is the main restraint to inferior translation (`itoi1998`).
- No mm or degree values were in the abstracts.

**Negative pressure (the joint's suction).**

| Quantity | Value | Source | Depth |
|---|---|---|---|
| Intra-articular pressure | −71 ± 19, −221 ± 70 and −366 ± 73 cmH₂O at 0, 0.5 and 1 kg of inferior load | `yamamoto2006` | abstract |
| After venting | every head dislocated inferiorly | `yamamoto2006` | abstract |
| Force to translate, lost on venting | 43–57 % | `gibb1991` | abstract |
| Extra superior translation after venting | 2.1–2.8 mm | `hurschler2000` | abstract |

**Derived (computed here):**

- Resting suction over the glenoid ellipse (888 mm²) is 6.2 N.
- The pressure change between 0 and 1 kg implies an effective area of 339 mm² carrying the 9.8 N.

**Passive torque.** No capsule-only torque–angle curve was found.

- Moore 2010: 3 N·m gave 52° of ER at 60° abduction in one cadaver (full).
- `mccully2005` defines end range in vivo by a 4 N·m threshold.

### 2.5 Translation in vivo (validation targets)

| Study | Subjects | Method | Result | Depth |
|---|---|---|---|---|
| `giphart2013` | 8 men 29 ± 6 y (scaption, flexion); 5 (abduction) | biplane fluoroscopy + CT; bias ± precision ≤ 0.3 ± 0.5 mm | head 4–5 mm posterior and 1–2 mm superior of the glenoid centre over 20–150°. Individual AP excursion: abduction 5.1 ± 1.1, flexion 3.6 ± 1.1, scaption 2.4 ± 0.6 mm. SI slope in abduction −2.1 ± 1.8 mm per 90° | full (minus signs lost in the PDF; checked against the text) |
| `massimini2012` | 5 men, 26 ± 4 y | dual fluoroscopy + MRI, static poses | from 0°: 45° abduction +4.8 ± 4.4 mm anterior, +1.6 ± 1.4 superior. Range over poses AP 6.0 ± 4.2, SI 2.5 ± 2.3 mm | full |
| `matsuki2012` | 12 men, 32 y | single-plane fluoroscopy, 3D–2D | 2.1 mm superior to 105°, then 0.9 mm inferior | abstract |
| `sahara2007gh` | 14 shoulders | open MRI, seated | SI +1.9 → +0.8 mm; AP +2.4 at 90°, then −1.4 by 150° | abstract |
| `graichen2000b` | 15 | open MRI, passive and active | passive SI +1.58 → +0.36 mm (30–150°); more centred when the muscles are active | abstract |
| `kelkar2001` | 9 cadavers | stereophotogrammetry | SI range 2.0 ± 0.7 mm; cartilage-surface centres translate less than bony centres | abstract |
| `harryman1992` | 8 men, 25–45 y | bone-pinned tracker, clinical tests | drawer 7.8 ± 4.0 mm anterior, 7.9 ± 5.6 posterior; sulcus 10.6 ± 3.8 inferior | abstract |

**Kolz 2021.** The paper reports no translations (full), but the open data hold the bone poses. R14m found the head moves about a fixed centre within 0.4–1.1 mm RMS (root mean square).

**Composite (judgement).** In active elevation, the head centre moves within about 1–3 mm SI and 2–6 mm AP of the glenoid centre:

- slightly superior early, slightly inferior high;
- anterior to about 90°, then posterior.

Passive laxity under clinical loads is 8–11 mm.

## 3. Acromioclavicular and sternoclavicular joints

### 3.1 AC joint

**Footprints and geometry.**

| Quantity | Value | Subjects | Source | Depth |
|---|---|---|---|---|
| Trapezoid / conoid clavicular footprint area | 60.6 [43.8–77.5] / 47.5 [37.5–57.5] mm² | 10 fresh-frozen, 52 (33–64) y; 3-D coordinate device | `chahla2018` | full |
| Trapezoid / conoid coracoid footprint area | 44.3 / 37.0 mm² | as above | `chahla2018` | full |
| Lateral-most CC insertion to the AC joint | 15.7 [13.1–18.3] mm | as above | `chahla2018` | full |
| Span of the CC footprints on the clavicle | 25.6 mm, 18.2 % of clavicle length | as above | `chahla2018` | full |
| Lateral clavicle edge to the conoid tuberosity's medial edge | men 47.2 ± 4.6, women 42.8 ± 5.6 mm (ratio 0.31) | 120 dry bones | `rios2007` | abstract |
| Lateral clavicle edge to the trapezoid centre | 25.4 ± 3.7, 22.9 ± 3.7 mm (ratio 0.17) | as above | `rios2007` | abstract |
| Trapezoid extent from the AC joint | 0.9–2.9 cm | 36 shoulders | `boehm2003` | abstract |
| Conoid extent from the AC joint | 2.6–4.7 cm | 36 shoulders | `boehm2003` | abstract |
| Ligament length | trapezoid 9.6 ± 4.4 mm, conoid 11.2 ± 4.1 | 11 | `costic2003` | abstract |
| Cross-sectional area | trapezoid 103 ± 43 mm², conoid 69 ± 51 | 11 | `costic2003` | abstract |
| AC capsule insertion | 2.8 mm from the acromial edge, 3.5 mm from the clavicular edge; width 1.6–2.9 mm | 28 | `stine2009` | abstract |
| AC joint inclination | axial 51°, coronal 12° | 28 | `stine2009` | abstract |
| AC footprint areas in an FE model | superoposterior bundle 125.9 / 154.8 mm²; anteroinferior bundle 28.9 / 18.2 mm² | 1 CT | `velasquez2022` (CC BY) | full |
| AC joint space in vivo | 1.6 ± 0.9 mm | 12, upright 4-D CT | `yoshida2023` (r14m) | abstract |

**Mechanics.**

| Specimen | Result | Source | Depth |
|---|---|---|---|
| Intact CC complex | ultimate 500 ± 134 N, stiffness 103 ± 30 N/mm, elongation to failure 7.7 ± 1.9 mm; 25 mm/min | `harris2000` | abstract |
| Intact CC complex | 560 ± 206 N, 60.8 ± 12.2 N/mm (after cycling) | `costic2004` | abstract |
| Trapezoid vs conoid alone | stiffness 83 ± 40 vs 70 ± 23 N/mm; ultimate 312 vs 266 N; elongation at failure 5.8 vs 6.1 mm; stress relaxation 36 vs 31 % | `costic2003` | abstract |
| Native AC complex, coronal tension | 815 N | `grutter2005` (6) | abstract |
| AC, CC and SC by strain rate | see the table below | `koh2005` (ISB abstract with table; 83 specimens from 33 shoulders, 47–95 y) | full |

Koh 2005, at 0.1 %/s and at 15,000–40,000 %/s:

| Ligament | 0.1 %/s | 15,000–40,000 %/s |
|---|---|---|
| AC | E 6.3 ± 1.2 MPa; failure 464 ± 101 N at 80 ± 17 % | E 9.6–10.6 MPa; 696–849 N |
| CC | E 3.4 ± 1.8 MPa; 155 ± 80 N at 79 ± 39 % | E 9.0–10.0 MPa |
| SC | E 6.2 ± 0.6 MPa; 334 ± 144 N at 39 ± 10 %, mostly bone failure | E 10.2–12.7 MPa |

Hyperelastic AC and CC parameters in an FE model: Arruda–Boyce μ 0.982 MPa, λm 6.999, D 0.211 MPa⁻¹ (`velasquez2022`, full, quoting Correia).

**Derived (computed here):**

- Costic's apparent moduli, k·L/A, are 7.7 MPa (trapezoid) and 11.4 MPa (conoid). These are near Koh's.
- Trapezoid and conoid in parallel give 153 N/mm, against 103 N/mm measured for the intact complex.
- Koh's quasi-static CC failure load is 0.31 of Harris's: an elderly sample, a different fixation and nominal strain. Treat Koh's absolute loads as a lower bound **(judgement)**.

**Restraint by direction** (all abstracts):

- **`fukuda1986`** (12 cadavers, sequential sectioning):
  - The AC ligaments are primary at small displacements and for posterior displacement and posterior axial rotation.
  - The conoid is primary for superior and anterior displacement and rotation at large displacement.
  - The trapezoid is primary for compression.
  - Percentage tables were not read; the commonly quoted shares are unverified.
- **`klimkiewicz1999`:** the superior AC ligament supplies 56 ± 23 % (SEM) of posterior restraint and the posterior ligament 25 ± 16 %.
- **`debski2000`, `debski2001`:** under 70 N the clavicle translates 5.1 anteriorly, 5.6 posteriorly and 4.2 mm superiorly. The conoid carries 49 ± 22 N under superior load. Cutting the capsule adds 6.4 mm anterior and 3.6 mm posterior translation.
- **`oki2012`:** the conoid controls scapular posterior tilt and the trapezoid scapular external rotation; cutting both delays clavicular posterior rotation.

**AC motion in vivo:**

| Study | Method | Result | Depth |
|---|---|---|---|
| `teece2008` | 30 healthy, electromagnetic sensors | 0–90° scapular-plane abduction: AC internal rotation +4.3°, upward rotation +14.6°, posterior tilt +6.7° | full by the search (registered as abstract) |
| `sahara2006` | 14 shoulders, open MRI | translation ≤ 1.9 mm; about 35° rotation about a screw axis through the CC insertions | abstract |
| `sahara2007ac` | as above | scapula relative to clavicle: 15.6° protraction, 21.5° upward rotation, 22.2° posterior tilt over full abduction | abstract |

### 3.2 SC joint

| Quantity | Value | Source | Depth |
|---|---|---|---|
| Anterior SC ligament footprint | manubrium 85.3 mm², clavicle 64.7 mm² | `leejt2014` (11 fresh-frozen, 4 M 7 F, 53 y) | full |
| Posterior SC ligament footprint (a capsular thickening) | 102.7 / 90.9 mm² | `leejt2014` | full |
| Costoclavicular ligament footprint | rib 160.8 / clavicle 182.8 mm² | `leejt2014` | full |
| Interclavicular ligament footprint | clavicle 37.5 mm² | `leejt2014` | full |
| Disc | diameter 18 mm, thickness 5.4 mm; complete in 10 of 11 | `leejt2014` | full |
| Disc completeness | incomplete in 56 % | `vantongel2012` (25 joints) | abstract |
| Costoclavicular ligament size | 1–2 cm long, 1.2 cm wide, 3.4 mm thick; taut in abduction | `tubbs2009cc` (17 sides) | abstract |
| Interclavicular ligament size | 2.1 cm × 0.72 × 0.36 cm; taut on shoulder depression | `tubbs2007` | abstract |
| Restraint | the posterior capsule is the main restraint to both anterior and posterior translation; the costoclavicular and interclavicular ligaments add little | `spencer2002` (24) | abstract |
| Dislocation force | posterior dislocation needs 50 % more force than anterior | `dennis2000` | abstract |
| Motion in vivo | 30.6° retraction, 7.3° elevation, 33.2° posterior axial rotation over full abduction (clavicle relative to lung) | `sahara2007ac` | abstract |
| Joint space in vivo | 2.2 ± 1.1 mm | `yoshida2023` (r14m) | abstract |

The bone-pin SC angles are in R6 (`ludewig2009`).

The atlas SC joint interpenetrates (R6). A 2.2 mm space and the 5.4 mm disc would have to be made by moving the clavicle. That move ties into the re-posing decision of section 1.2.

## 4. Coracoacromial arch, subacromial space, scapulothoracic plane

### 4.1 Coracoacromial ligament (CAL)

| Quantity | Value | Subjects | Source | Depth |
|---|---|---|---|---|
| Dimensions | lateral border 34.9 ± 4.6 mm, medial 33.6 ± 5.3; coracoid width 29.8 ± 9.5, acromial width 12.6 ± 4.0 (corrected 25 December 2026: the abstract prints the two the wrong way round, and this row had copied it; Table 1 and the discussion agree on this reading); acromial thickness 0.9–1.3 mm | 60 shoulders, 81 y | `demir2019` (open access) | full |
| Length | 27 ± 5 mm | 15 pairs | `vonschroeder2001` | abstract |
| Shape types | Y 41 %, V 11 %, broad, quadrangular, multiple | 80 shoulders | `kesmezacar2008` | abstract |
| Footprints | acromion 77 mm²; coracoid anterior bundle 54.4, posterior 30.6 mm² | — | `chahla2018` | full |
| In situ load | 18.3 ± 9.8 N | 16 | `soslowsky1996` | abstract |
| Material properties | no numbers in the abstracts read: lower in cuff-tear shoulders; stiffer in the young | — | `soslowsky1994`, `fremerey2000` | abstract |
| Subacromial force | peak 37.8 ± 33.2 N under the acromion; 3.0 N under the CAL; 6.9 N under the coracoid; rises at end-range elevation | 10, dynamic simulator | `wuelker1995` | abstract (German); wording inconsistent |
| Acromion | 48 × 22 mm, 9 mm thick; flat 23 %, curved 63 %, hooked 14 % | 15 pairs | `vonschroeder2001` | abstract |

**CAL stiffness and failure were not read in any source.** That is a gap (Access needed).

### 4.2 Subacromial space against motion (validation targets)

| Quantity | Value | Subjects | Source | Depth |
|---|---|---|---|---|
| 3-D minimum AHD | 7.0 ± 1.6 mm at 30° → 3.9 ± 1.8 at 120° abduction | 12, open MRI | `graichen1999` | abstract |
| AHD at 90° by rotation | internal rotation 7.6, neutral 5.4, external rotation 4.4 mm | as above | `graichen1999` | abstract |
| Muscle effect | adductor co-activation raises AHD by 32–138 % against abductors alone | 12 | `hinterwimmer2003`, `graichen2005` | abstract |
| Minimum distance | 2.6 ± 0.8 mm in scaption at 83°; 1.8 ± 1.2 mm in flexion at 97°. The closest point moves from the articular surface (<35°) to the supraspinatus footprint (to about 70°) to the shaft | 8 healthy men | `giphart2012` | abstract |
| Space width (asymptomatic side) | 6.0 mm at 20°, least 1.2 mm at 60° | 11 | `bey2007` | full |
| Cuff contact with the arch | in 45 % of participants, most often at 60°; cuff 5.3–5.6 mm thick | 40 | `lawrence2019` | full |
| Bursa | 0.67 mm | — | `daghir2012` (R14e) | — |

### 4.3 Scapulothoracic plane

**Anatomy.** There are two constant bursae:

- infraserratus, between serratus anterior and the chest wall;
- supraserratus, between subscapularis and serratus.

They come from `williams1999` (4 cadavers), seen as a snippet only. No dimensions were found.

The surfaces that slide are:

- serratus anterior on the rib cage;
- subscapularis on serratus.

Both are bursa- or loose-tissue-lined **(judgement, from the bursa anatomy)**.

**Models:**

| Model | Representation | Source | Depth |
|---|---|---|---|
| Seth 2016 | four degrees of freedom on a thoracic ellipsoid fitted per subject. Radii are not printed; the distributed thoracoscapular model uses 83.0, 200.0, 83.0 mm (R6), the generic example 70, 150, 70 mm. RMS error 1.1–1.9 mm against bone pins | `seth2016` | full |
| Delft model; Garner & Pandy | one or two scapular points held on an ellipsoid; constant conoid length | `vanderhelm1994`, `garner1999` | secondary only |

**Mechanics.** No interface stiffness, friction or normative winging distance was found. Models treat the plane as a frictionless kinematic constraint. Representing it more simply than a sliding contact is justified for an arm moved by its muscles, because no data exist to set a contact law **(judgement)**.

**Kinematics.**

| Quantity | Value | Source | Depth |
|---|---|---|---|
| Rest angles | as R6 | `ludewig2009` | full |
| Dominant side | 10° more downwardly rotated at rest | `matsuki2011` | abstract |
| Resting levels | superior angle T3–T4, inferior angle T7–T10 | a review | snippet; unverified |
| Scapulothoracic translation in mm | no healthy normative data found | — | — |

### 4.4 The scapulohumeral rhythm already used

- The model uses none yet (I21, approved, not built).
- The coefficients to use are r14m's composite (section 3.3 there). The upward-rotation slope is 0.32, a GH:ST ratio of 2.1 (computed here).
- `teece2008` and `sahara2007ac` add AC-level checks: AC upward rotation +14.6° and posterior tilt +6.7° from rest to 90°.
- What changes this round is the starting pose (section 1.2).

## 5. What matters mechanically, and simpler representations

| Tissue | Matters for | How much (quantified where possible) | Representation |
|---|---|---|---|
| GH cartilage | contact location and pressure; small translations | 3–4 mm of combined thickness; joint force up to 1–2.4 BW | Ball joint now. Later, elastic-foundation contact (1-D) or solid layers (3-D) |
| Labrum | stability ratio, socket depth | adds about 10 % to the stability ratio and about 50 % of depth | Not needed for the muscle-driven 1-D arm. In 3-D, a ring solid or a deeper glenoid rim |
| Capsule and GH ligaments | end-range torque, translation limits, ER and IR limits | silent in mid-range (in situ force 0); 26–71 N anterior at end range; CHL sectioning +32° ER | 1-D: wrapping lines with slack set from posture. 3-D: a membrane sheet (`moore2010`: bands fail) |
| CHL and rotator interval | ER of the adducted arm; inferior translation | +32° ER when cut | A line, CHL |
| Negative pressure | inferior stability of the hanging arm | about 6 N at rest; carries 1 kg | Not represented (judgement): its effect is inside the ball joint's constraint |
| AC capsule and CC ligaments | scapula on clavicle; clavicle axial rotation | CC complex 103 N/mm, 500 N; the conoid holds the 31° clavicle rotation | Kinematic rhythm first. Later, conoid and trapezoid lines, or the Delft constant-conoid-length constraint |
| SC ligaments and disc | clavicle on the sternum | posterior capsule primary | Kinematic joint (2–3 DOF) |
| CAL and acromion | supraspinatus and deltoid paths above 60°; head rise | AHD 7 → 2 mm with elevation | A wrapping or contact surface for muscle lines; rigid in 3-D (CAL thickness about 1 mm) |
| Scapulothoracic plane | scapula on the ribs | no data | Kinematic: rhythm now; ellipsoid constraint later |

## 6. Proposed model representation and build steps

1. **Landmarks.**
   - Commit AI, TS, AA, SC, AC, the coracoid tip and the glenoid centre as atlas landmarks. Pick them by the rules of section 1, then check them by eye.
   - Compute the SC and AC centres as the centroids of each joint's closest-point patch, as in R6.
2. **Resting pose (owner's decision, section 1.2).** If chosen, rotate the clavicle about SC and the scapula about AC to Ludewig's Table I angles. Then recheck:
   - the AC and SC gaps, against 1.6 and 2.2 mm;
   - the cuff sarcomere lengths.
3. **Rhythm (I21)** with r14m's composite coefficients from the new pose.
4. **Arch.** Add a wrapping surface (an ellipsoid fitted to the acromion underside and CAL span) for the supraspinatus, deltoid and long-head-of-biceps lines. Test the AHD over elevation against `graichen1999` and `giphart2012`.
5. **Passive GH restraint (1-D).**
   - Six lines (SGHL, MGHL, AB-IGHL, PB-IGHL, CHL, posterior capsule) wrapping a 22.9 mm head sphere.
   - Footprints at the clock positions of `dekker2020` and `nourissat2024`.
   - Stiffness: SGHL 17.4 and CHL 36.7 N/mm (Boardman); AB 12–34 and PB about 12 N/mm (derived).
   - Slack from Menze's reference strain at each band's taut posture.
   - Check the taut angles against `nourissat2024` (AB at 97° ER adducted; PB at 64° IR) and the ER gain against `neer1992`.
6. **3-D glenohumeral joint (tissue simulation).**
   - Cartilage: 1.6 mm on the head and 2.1 mm on the glenoid, thicker at the glenoid rim. Use the elbow's cartilage law and its p17 contact defaults.
   - Labrum: a ring of about 4 × 4 mm anteriorly and 6 × 6 mm superiorly, tied to the rim.
   - Capsule: a Veronda–Westmann membrane (`voycheck2010` coefficients) from the labrum to the humeral margin, 1.0–2.8 mm thick by region, with fibre anisotropy 3–5.
   - Validate against Giphart's translations and Soslowsky's contact areas.
7. **Girdle ligaments (later).** Conoid and trapezoid lines at the `chahla2018` footprints, at 60–100 N/mm, with Koh's failure strains as limits.

## 7. Validation targets (summary)

- **GH translation:** within 1–3 mm SI and 2–6 mm AP over 20–150° (`giphart2013`, `massimini2012`).
- **Contact:**
  - area 5.07 cm² at 120° and 2.59 cm² at 180° (`soslowsky1992b`);
  - peak pressure about 5 MPa at 90/90 (`conzen2000`).
- **Joint force:** about 1 BW lifting 2 kg to head height (`westerhoff2009`).
- **AHD:** 7.0 mm at 30°, 3.9 mm at 120°, ordered IR > neutral > ER at 90° (`graichen1999`); minimum about 2 mm near 90° (`giphart2012`).
- **Ligament behaviour:**
  - taut angles (`nourissat2024`);
  - CHL strain only in adduction with ER (`izumi2011`);
  - +32° ER without the CHL (`neer1992`);
  - capsule strain field 14 ± 16 % at 60° abduction, 52° ER, 25 N (`moore2010`).
- **AC and SC:**
  - AC rotations to 90° (`teece2008`);
  - clavicle translation under 70 N: 5.1 mm anterior, 5.6 posterior, 4.2 superior (`debski2000`);
  - CC complex 103 N/mm (`harris2000`).
- **Girdle at rest:** Ludewig Table I.

## Proposed measurement rows

These rows are proposed for `reference/joints/ligaments.csv`, `cartilage.csv`, `joint_geometry.csv` and a new `reference/measurements/i_shoulder_joints_r18c.csv`. The columns are quantity, structure, value, unit, spread, n, subjects, method, source, depth, note.

```csv
quantity,structure,value,unit,spread,n,subjects,method,source,depth,note
length; width; thickness,IGHL anterior band,47; 14; 1.8,mm,SD 6; 3; range 1.4-2.0,12,8 M 4 F; 74 (64-78) y; fresh-frozen,dissection and calliper,nourissat2024,full,CC BY 4.0
length; width; thickness,IGHL posterior band,54; 16; ~1,mm,SD 7; 5; range 0.2-1,12,as above,as above,nourissat2024,full,distinct in 10 of 12
taut angle,IGHL AB (ER adducted; ER abducted); PB (IR; abduction),97; 81; 64; 87,deg,SD 9; 19; 9; 10,12,as above,goniometer at tautness,nourissat2024,full,
humeral attachment width,axillary pouch,17.3,mm,SD 0.9,9,Japanese; 83 (59-98) y; formalin,calliper,momma2018,full,widest region; CC BY 4.0
Veronda-Westmann C1; C2,axillary pouch,0.25; 7.97,MPa; -,SD 0.28; 3.5,20,10 F 10 M; 53 +/- 9 y,uniaxial to ~15 % at 10 mm/min,voycheck2010,full,averaged-curve fit 0.16; 9.3
Veronda-Westmann C1; C2,posterior capsule,0.42; 7.50,MPa; -,SD 0.24; 2.9,18,as above,as above,voycheck2010,full,averaged-curve fit 0.34; 8.5
Veronda-Westmann C1; C2,IGHL anterior band,0.71; 3.2,MPa; -,SD 0.51; 1.8,6,4 M 2 F; 57 +/- 8 y,uniaxial 10 mm/min,rainis2012,full,toe 5.7 N/mm; linear 52.4 N/mm (sample 20x15 mm)
elongation relative to 0 deg,AB-IGHL at 90 abd + max ER,174.6,%,SD 80.5,5,men 26 +/- 4 y,dual fluoroscopy + MRI,massimini2012,full,relative length change not strain; CC BY 2.0
GH translation AP excursion (abd; flexion; scaption),humeral head on glenoid,5.1; 3.6; 2.4,mm,SD 1.1; 1.1; 0.6,8 (5 abd),men 29 +/- 6 y,biplane fluoroscopy + CT,giphart2013,full,
stiffness; ultimate load; elongation at failure,coracoclavicular complex,103; 500; 7.7,N/mm; N; mm,SD 30; 134; 1.9,7 intact,fresh-frozen,uniaxial 25 mm/min,harris2000,abstract,
Young's modulus; failure load; failure strain at 0.1 %/s,AC; CC; SC ligaments,6.3; 3.4; 6.2 / 464; 155; 334 / 80; 79; 39,MPa / N / %,see report,83 specimens / 33 shoulders,47-95 y; 13 M 10 F,BLB tension,koh2005,full,elderly; nominal strain; SC mostly bone failure
footprint area clavicle; coracoid,trapezoid; conoid,60.6; 44.3 / 47.5; 37.0,mm^2,95 % CI in report,10,52 (33-64) y,3-D coordinate device,chahla2018,full,
footprint area manubrium; clavicle,anterior SC; posterior SC; costoclavicular (rib),85.3; 64.7 / 102.7; 90.9 / 160.8; 182.8,mm^2,range in report,11,4 M 7 F; 53 y,3-D coordinate device,leejt2014,full,
minimum acromiohumeral distance at 30; 120 deg abduction,subacromial space,7.0; 3.9,mm,SD 1.6; 1.8,12,healthy volunteers,open MRI,graichen1999,abstract,
glenoid height; width; bony radius,atlas FJ3384,32.8; 26.0; 26.5,mm,threshold range 31.4-34.4; 24.1-26.6; 26.1-29.3,1,BodyParts3D 4.0 male,computed here r18c_atlas_shoulder.py,bodyparts3d,computed,
scapular protraction; upward rotation; tilt at rest (atlas thorax frame),atlas FJ3384,15.5; 17.1; -14.4,deg,,1,as above,computed here,bodyparts3d,computed,against ludewig2009 41.1; 5.4; -13.5
acromiohumeral distance; acromion index; critical shoulder angle,atlas,6.0; 0.56; 28.3,mm; -; deg,,1,as above,computed here,bodyparts3d,computed,
```

## Proposed book sections

1. **"The shoulder is three joints and a sliding plane."**
   - Principle: a closed chain of thorax, clavicle, scapula and humerus, with a kinematic rhythm as the simplest constraint consistent with data.
   - Prerequisites: R6/R14m rhythm material and the rotations chapter.
2. **"A ball in a shallow saucer."**
   - Principle: GH stability from concavity compression (the stability ratio), the labrum's depth and suction; why a ball joint is a good first model (translation of 1–3 mm).
   - Prerequisites: contact chapter and cartilage (elbow).
3. **"Ligaments that only work at the ends."**
   - Principle: slack, toe region and recruitment by posture; a sheet against bands (Moore 2010); deriving a band's stiffness from E·A/L and checking it against two sources.
   - Prerequisites: elbow ligaments chapter.
4. **"How the atlas was posed."**
   - Principle: a reference posture carries hidden offsets; measuring a mesh's ISB angles; why the starting pose matters for every muscle.
   - Prerequisites: ISB frames.

## Proposed labs

1. **Atlas shoulder measurer.** The reader moves the thresholds of the glenoid patch and the landmark rules and watches the glenoid size, version and resting angles change, against Iannotti's and Ludewig's bands. Compute: about 13 k scapula vertices; under 1 s in WASM.
2. **Stability ratio.** A ball pressed into a spherical cup of chosen depth: the reader varies the depth (labrum on or off) and the compressive load, and reads the tangential force at dislodgement, against Halder's 32 % (anterior) and 60 % (inferior). Compute: analytic.
3. **Ligament recruitment.** Six capsule lines on a sphere: the reader rotates the humerus and sees which line tightens and the passive torque, against Nourissat's taut angles. Compute: trivial.
4. **Subacromial space.** Rhythm on or off: the minimum AHD against elevation, against Graichen's curve. Compute: one distance query per frame.

## Proposed Lean statements

- **Can be proved:**
  - For a ball of radius r in a spherical cup of depth d with cup radius ≥ r, the frictionless dislodging force ratio is tan of the rim angle, sqrt(d(2r − d))/(r − d). That gives the stability-ratio relation for the lab; the values themselves are tested.
  - For a line ligament with slack length L₀ and linear stiffness k, the torque is zero for every posture with path length ≤ L₀. That is "silent in mid-range".
  - The Veronda–Westmann small-strain modulus: for incompressible W as above, the shear modulus is C₁C₂, so E = 3C₁C₂.
  - Rhythm ratio: (1 − k)/k (already proposed in r14m).
- **Must be tested, not proved:**
  - whether the atlas landmark rules find the anatomical points;
  - the AHD and translation curves;
  - the taut angles;
  - every comparison with measurement.

## Sources

Existing registry ids used: `ludewig2009`, `kolz2021`, `kolz2021data` (proposed in r14m), `seth2016`, `seth2019`, `wu-isb-upper-limb-2005`, `xu2016`, `carlson2023`, `schleich2017`, `huang2005`, `loy2018`, `carey2000`, `jones2015`, `menze2025`, `bigliani1992`, `ticker1996`, `boardman1996`, `obrien1990`, `smith2008`, `soslowsky1992`, `soslowsky1994`, `moore2010`, `iannotti1992`, `teece2008`, `mcclure2001`, `ward2006cuff`, `daghir2012`, `yoshida2023` (proposed in r14m), `bodyparts3d`.

Proposed new ids. Read depth is as reported by the delegated searches. Licence is "not stated" unless given.

| Proposed id | Citation | DOI / URL | Licence | Depth |
|---|---|---|---|---|
| `nourissat2024` | Nourissat G et al. (2024) J Exp Orthop 11:e12014 (IGHL bands) | 10.1002/jeo2.12014 | CC BY 4.0 | full |
| `momma2018` | Momma D et al. (2018) J Exp Orthop 5:16 (capsule attachment) | 10.1186/s40634-018-0134-8 | CC BY 4.0 | full |
| `massimini2012` | Massimini DF et al. (2012) J Orthop Surg Res 7:29 | 10.1186/1749-799X-7-29 | CC BY 2.0 | full |
| `voycheck2010` | Voycheck CA et al. (2010) J Appl Physiol 108:1711 | 10.1152/japplphysiol.01175.2009 | © APS (PMC) | full |
| `rainis2012` | Rainis CA et al. (2012) Med Biol Eng Comput 50:1299 | 10.1007/s11517-012-0961-1 | author manuscript | full |
| `drury2011` | Drury NJ et al. (2011) J Biomech 44:607 | 10.1016/j.jbiomech.2010.11.018 | PMC | full |
| `ellis2010` | Ellis BJ et al. (2010) Comput Methods Biomech Biomed Eng 13:413 | 10.1080/10255840903317378 | PMC | full |
| `almajed2021` | Almajed YA et al. (2021) J Anat 240:761 (review) | 10.1111/joa.13582 | © Anat Soc | full (secondary values) |
| `dekker2020` | Dekker TJ et al. (2020) Am J Sports Med 48:1837 | 10.1177/0363546520917665 | closed | abstract |
| `ciccone2000` | Ciccone WJ et al. (2000) Arthroscopy 16:457 | 10.1053/jars.2000.7807 | closed | abstract |
| `itoi1993caps` | Itoi E et al. (1993) Tohoku J Exp Med 171:203 | 10.1620/tjem.171.203 | free scan | abstract |
| `amadi2008` | Amadi HO et al. (2008) J Anat 212:863 | 10.1111/j.1469-7580.2008.00903.x | closed | abstract |
| `gohlke1994` | Gohlke F et al. (1994) J Shoulder Elbow Surg 3:111 | 10.1016/s1058-2746(09)80090-6 | closed | abstract |
| `debski2003` | Debski RE et al. (2003) J Shoulder Elbow Surg (fibre orientation) | 10.1016/s1058-2746(02)00044-7 | closed | abstract |
| `moore2004` | Moore SM et al. (2004) J Biomech Eng 126 | 10.1115/1.1695574 | closed | abstract |
| `moore2005` | Moore SM et al. (2005) J Biomech 38 | 10.1016/j.jbiomech.2004.06.005 | closed | abstract |
| `mcmahon1998` | McMahon PJ et al. (1998) J Shoulder Elbow Surg | 10.1016/s1058-2746(98)90196-3 | closed | abstract |
| `mcmahon1999` | McMahon PJ et al. (1999) J Bone Joint Surg Br 81:529 | 10.1302/0301-620x.81b3.9153 | closed | abstract |
| `stefko1997` | Stefko JM et al. (1997) J Shoulder Elbow Surg 6:473 | 10.1016/s1058-2746(97)70055-7 | closed | abstract |
| `lee1999` | Lee TQ et al. (1999) Clin Biomech 14:471 | 10.1016/s0268-0033(99)00007-8 | closed | abstract |
| `malicky1996`, `malicky2002` | Malicky DM et al. J Orthop Res 14:282; J Shoulder Elbow Surg 11:529 | 10.1067/mse.2002.127093 | closed | abstract |
| `debski1999` | Debski RE et al. (1999) J Orthop Res 17:769 | 10.1002/jor.1100170523 | closed | abstract |
| `sekiya2012` | Sekiya JK et al. (2012) Am J Sports Med 40:388 | 10.1177/0363546511425018 | closed | abstract |
| `izumi2011` | Izumi T et al. (2011) Sports Med Arthrosc Rehabil Ther Technol 3:2 | 10.1186/1758-2555-3-2 | open (not read in full) | abstract |
| `neer1992` | Neer CS et al. (1992) Clin Orthop 280:182 | 10.1097/00003086-199207000-00023 | closed | abstract |
| `jost2000` | Jost B et al. (2000) J Shoulder Elbow Surg 9:336 | 10.1067/mse.2000.106746 | closed | abstract |
| `harryman1992ri` | Harryman DT et al. (1992) J Bone Joint Surg Am 74:53 | 10.2106/00004623-199274010-00008 | closed | abstract |
| `itoi1998` | Itoi E et al. (1998) Mayo Clin Proc 73:508 | 10.4065/73.6.508 | closed | abstract |
| `yang2009` | Yang HF et al. (2009) J Shoulder Elbow Surg 18:305 | 10.1016/j.jse.2008.07.012 | closed | abstract |
| `tetro2002` | Tetro AM et al. (2002) Arthroscopy 18:145 | 10.1053/jars.2002.30438 | closed | abstract |
| `dhanaraj2021` | Dhanaraj D et al. (2021) Arthrosc Sports Med Rehabil 3:e645 | 10.1016/j.asmr.2020.12.011 | CC BY-NC-ND | abstract |
| `cho2020` | Cho HR et al. (2020) (CHL MRI), PMC7167408 | PMC7167408 | CC BY-NC | abstract |
| `howell1989` | Howell SM, Galinat BJ (1989) Clin Orthop 243:122 | PMID 2721051 | closed | abstract |
| `lippitt1993` | Lippitt SB et al. (1993) J Shoulder Elbow Surg 2:27 | 10.1016/S1058-2746(09)80134-1 | closed | abstract |
| `halder2001` | Halder AM et al. (2001) J Bone Joint Surg Am 83:1062 | 10.2106/00004623-200107000-00013 | closed | abstract |
| `drury2010` | Drury NJ et al. (2010) J Biomech Eng 132:121003 | 10.1115/1.4002622 | closed | abstract |
| `gibb1991` | Gibb TD et al. (1991) Clin Orthop 268:120 | PMID 2060199 | closed | abstract |
| `yamamoto2006` | Yamamoto N et al. (2006) Am J Sports Med 34:939 | 10.1177/0363546505283834 | closed | abstract |
| `hurschler2000` | Hurschler C et al. (2000) Clin Biomech 15:306 | 10.1016/s0268-0033(99)00088-1 | closed | abstract |
| `mccully2005` | McCully SP et al. (2005) J Shoulder Elbow Surg | (not retrieved) | — | partial |
| `giphart2013` | Giphart JE et al. (2013) J Bone Joint Surg Am 95:238 | 10.2106/JBJS.J.01875 | author copy | full |
| `giphart2012` | Giphart JE, van der Meijden OA, Millett PJ (2012) J Shoulder Elbow Surg 21:1593 | 10.1016/j.jse.2011.11.023 | closed | abstract |
| `matsuki2012` | Matsuki K et al. (2012) J Orthop Sports Phys Ther 42:96 | 10.2519/jospt.2012.3584 | closed | abstract |
| `matsuki2011` | Matsuki K et al. (2011) J Shoulder Elbow Surg 20:659 | 10.1016/j.jse.2010.09.012 | closed | abstract |
| `sahara2007gh` | Sahara W et al. (2007) Clin Biomech 22:304 | 10.1016/j.clinbiomech.2006.04.012 | closed | abstract |
| `graichen2000b` | Graichen H et al. (2000) J Biomech 33:609 | 10.1016/s0021-9290(99)00209-2 | closed | abstract |
| `kelkar2001` | Kelkar R et al. (2001) J Shoulder Elbow Surg 10:73 | 10.1067/mse.2001.111959 | closed | abstract |
| `harryman1992` | Harryman DT et al. (1992) J Shoulder Elbow Surg 1:66 | 10.1016/S1058-2746(09)80123-7 | closed | abstract |
| `zumstein2014` | Zumstein V et al. (2014) Surg Radiol Anat 36:327 | 10.1007/s00276-013-1221-2 | closed | abstract |
| `fox2008` | Fox JA et al. (2008) Orthopedics 31:216 | 10.3928/01477447-20080301-11 | closed | abstract |
| `yeh1998` | Yeh LR et al. (1998) Skeletal Radiol 27:500 | 10.1007/s002560050427 | closed | abstract |
| `soslowsky1992b` | Soslowsky LJ et al. (1992) J Orthop Res 10:524 | 10.1002/jor.1100100407 | closed | abstract |
| `conzen2000` | Conzen A, Eckstein F (2000) J Shoulder Elbow Surg 9:196 | — | closed | abstract |
| `mcpherson1997` | McPherson EJ et al. (1997) J Shoulder Elbow Surg 6:105 | 10.1016/s1058-2746(97)90030-6 | closed | abstract |
| `churchill2001` | Churchill RS et al. (2001) J Shoulder Elbow Surg 10:327 | 10.1067/mse.2001.115269 | closed | abstract |
| `hertel2002` | Hertel R et al. (2002) J Shoulder Elbow Surg 11:331 | 10.1067/mse.2002.124429 | closed | abstract |
| `bergmann2007` | Bergmann G et al. (2007) J Biomech 40:2139 | 10.1016/j.jbiomech.2006.10.037 | closed | abstract |
| `westerhoff2009` | Westerhoff P et al. (2009) J Biomech 42:1840 | 10.1016/j.jbiomech.2009.05.035 | closed | abstract |
| `bergmann2011` | Bergmann G et al. (2011) J Biomech 44:1543 | 10.1016/j.jbiomech.2011.02.142 | closed | abstract |
| `harris2000` | Harris RI et al. (2000) Am J Sports Med 28:103 | 10.1177/03635465000280010201 | closed | abstract |
| `costic2003` | Costic RS et al. (2003) Scand J Med Sci Sports 13:305 | 10.1034/j.1600-0838.2003.00335.x | closed | abstract |
| `costic2004` | Costic RS et al. (2004) Am J Sports Med 32:1929 | 10.1177/0363546504264637 | closed | abstract |
| `koh2005` | Koh S-W, Cavanaugh JM, Leach JP, Rouhana SW (2005) Mechanical properties of the shoulder ligaments under quasi-static and dynamic loading. ISB XX / ASB 29, abstract 0186 | https://media.isbweb.org/images/conf/2005/abstracts/0186.pdf | not stated | full (2-page abstract) |
| `velasquez2022` | Velasquez Garcia A et al. (2022) J Orthop Surg Res 17:73 | 10.1186/s13018-022-02966-0 | CC BY 4.0 | full |
| `fukuda1986` | Fukuda K et al. (1986) J Bone Joint Surg Am 68:434 | PMID 3949839 | closed | abstract |
| `debski2000` | Debski RE et al. (2000) Ann Biomed Eng 28:612 | 10.1114/1.1304848 | closed | abstract |
| `debski2001` | Debski RE et al. (2001) J Bone Joint Surg Am 83:1344 | 10.2106/00004623-200109000-00009 | closed | abstract |
| `klimkiewicz1999` | Klimkiewicz JJ et al. (1999) J Shoulder Elbow Surg 8:119 | 10.1016/s1058-2746(99)90003-4 | closed | abstract |
| `oki2012` | Oki S et al. (2012) Am J Sports Med 40:2617 | 10.1177/0363546512458571 | closed | abstract |
| `grutter2005` | Grutter PW, Petersen SA (2005) Am J Sports Med 33:1723 | 10.1177/0363546505275646 | closed | abstract |
| `rios2007` | Rios CG, Arciero RA, Mazzocca AD (2007) Am J Sports Med 35:811 | 10.1177/0363546506297536 | closed | abstract |
| `boehm2003` | Boehm TD et al. (2003) Acta Orthop Scand 74:718 | 10.1080/00016470310018261 | closed | abstract |
| `stine2009` | Stine IA, Vangsness CT (2009) Arthroscopy 25:968 | 10.1016/j.arthro.2009.04.072 | closed | abstract |
| `chahla2018` | Chahla J et al. (2018) Arthroscopy 34:1403 | 10.1016/j.arthro.2017.11.033 (author copy) | closed | full |
| `sahara2006` | Sahara W et al. (2006) J Orthop Res 24:1823 | 10.1002/jor.20208 | closed | abstract |
| `sahara2007ac` | Sahara W et al. (2007) J Orthop Res 25:1243 | 10.1002/jor.20407 | closed | abstract |
| `leejt2014` | Lee JT et al. (2014) J Bone Joint Surg Am 96:e166 | 10.2106/JBJS.M.01451 (author copy) | closed | full |
| `tubbs2009cc` | Tubbs RS et al. (2009) Rom J Morphol Embryol 50:475 | PMID 19690777 | open | abstract |
| `tubbs2007` | Tubbs RS et al. (2007) Surg Radiol Anat 29:357 | 10.1007/s00276-007-0219-z | closed | abstract |
| `vantongel2012` | van Tongel A et al. (2012) Clin Anat 25:903 | 10.1002/ca.22021 | closed | abstract |
| `spencer2002` | Spencer EE et al. (2002) J Shoulder Elbow Surg 11:43 | 10.1067/mse.2002.119394 | closed | abstract |
| `dennis2000` | Dennis MG et al. (2000) Bull Hosp Jt Dis 59:153 | PMID 11126718 | closed | abstract |
| `demir2019` | Demir M, Güneri B (2019) Biomed Res Int 2019:3024769 | 10.1155/2019/3024769 | open access | abstract |
| `vonschroeder2001` | von Schroeder HP et al. (2001) Clin Orthop 383:131 | 10.1097/00003086-200102000-00015 | closed | abstract |
| `kesmezacar2008` | Kesmezacar H et al. (2008) J Shoulder Elbow Surg 17:182 | 10.1016/j.jse.2007.05.015 | closed | abstract |
| `soslowsky1996` | Soslowsky LJ et al. (1996) Clin Orthop 330:40 | 10.1097/00003086-199609000-00006 | closed | abstract |
| `fremerey2000` | Fremerey R et al. (2000) Knee Surg Sports Traumatol Arthrosc 8:309 | 10.1007/s001670000135 | closed | abstract |
| `wuelker1995` | Wuelker N et al. (1995) Z Orthop Ihre Grenzgeb 133:61 | 10.1055/s-2008-1039460 | closed | abstract |
| `moor2013` | Moor BK et al. (2013) Bone Joint J 95-B:935 | 10.1302/0301-620X.95B7.31028 | closed | abstract |
| `nyffeler2006` | Nyffeler RW et al. (2006) J Bone Joint Surg Am 88:800 | (DOI not retrieved) | closed | secondary |
| `petersson1984` | Petersson CJ, Redlund-Johnell I (1984) Acta Orthop Scand 55:57 | 10.3109/17453678408992312 | closed | abstract |
| `graichen1999` | Graichen H et al. (1999) Surg Radiol Anat 21:59 | 10.1007/BF01635055 | closed | abstract |
| `hinterwimmer2003` | Hinterwimmer S et al. (2003) Med Sci Sports Exerc 35:2055 | 10.1249/01.MSS.0000099089.49700.53 | closed | abstract |
| `graichen2005` | Graichen H et al. (2005) J Biomech 38:755 | 10.1016/j.jbiomech.2004.05.020 | closed | abstract |
| `bey2007` | Bey MJ et al. (2007) Clin Biomech 22:767 | 10.1016/j.clinbiomech.2007.04.006 (PMC2033432) | NIH manuscript | full |
| `lawrence2019` | Lawrence RL, Braman JP, Ludewig PM (2019) J Orthop Sports Phys Ther 49:180 | 10.2519/jospt.2019.8590 (PMC7112160) | NIH manuscript | full |
| `richards2005` | Richards DP, Burkhart SS, Campbell SE (2005) Arthroscopy 21:1223 | 10.1016/j.arthro.2005.06.015 | closed | abstract |
| `williams1999` | Williams GR et al. (1999) Clin Orthop 359:237 | — | closed | snippet |
| `vanderhelm1994`, `garner1999` | van der Helm FCT (1994) J Biomech 27:551; Garner BA, Pandy MG (1999) CMBBE 2:107 | — | closed | secondary |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Fremerey 2000; Soslowsky 1994 | 10.1007/s001670000135; PMID 8020201 | CAL stiffness, failure load, modulus and CSA (none read) | library |
| Fukuda 1986 (full) | PMID 3949839 | AC and CC restraint shares by displacement size | library (JBJS) |
| Koh et al. 2004, Stapp Car Crash J (SAE 2004-22-0006) | SAE | full AC, CC and SC stress–strain curves, CSA, toe region | library or SAE |
| Lippitt 1993; Halder 2001 (full) | as above | stability ratio in each direction | library |
| Bergmann 2011; OrthoLoad database | 10.1016/j.jbiomech.2011.02.142; orthoload.com | GH force against angle with and without weight | OrthoLoad (free registration) |
| Churchill 2001; Iannotti 1992 (full) | as above | glenoid size, version and inclination by sex | library |
| Debski 1999 J Orthop Res (full); Urayama 2001 | as above | in situ force and strain per ligament per angle | library |
| Rainis 2009 J Biomech Eng | 10.1115/1.3005169 | axillary-pouch shear coefficients | library |
| Amadi 2012; Amadi 2006 thesis | Imperial Spiral; EThOS | GH ligament attachment coordinates | open repositories, a person in a browser |
| Itoi 1993 Tohoku J Exp Med | J-STAGE scan | regional capsule moduli and failure (scan needs OCR) | OCR locally |
| Graichen 1999, 2000; Sahara 2007 (full) | as above | per-angle AHD and translation tables | library |
| Williams 1999; van der Helm 1994; Garner & Pandy 1999 | as above | scapulothoracic bursa anatomy; ellipsoid radii and the conoid constraint | library |
| BodyParts3D source posture | DBCLS documentation | whether the atlas donor was imaged supine, the explanation of section 1.2 | DBCLS |

## Reproducibility

- `python3 -I tools/research/r18c/r18c_atlas_shoulder.py` reproduces every section 1 value: 40 of 40, about 4 s.
- `python3 -I tools/research/r18c/r18c_arithmetic.py` reproduces every derived value in sections 1.1–4: 36 of 36.
- Inputs and conventions are in `tools/research/r18c/README.md`.
- The literature numbers are not computed. They are cited with their read depth.
