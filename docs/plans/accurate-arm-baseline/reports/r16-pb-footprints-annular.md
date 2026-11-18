# R16: the posterior bundle's footprints and length change, the annular ligament's compliance, and how the 90° valgus targets were measured

Collected on 2026-11-17 by one delegated literature task (research round R16, base `feature/accurate-arm-baseline` at 96e4e28d). It extends `r14l-elbow-ligaments.md` (R14l), `joint-round-seating-ligaments.md`, `joint-round2-pb-wrap.md` and `r15-radial-head-dish.md` (R15), and does not repeat them: a value those hold is cited by registry id, not copied again. No code, spec, register, book, plan, issue, ledger or registry file was changed. No cargo was run. Every "computed here" number comes from `tools/research/r16/r16_arithmetic.py` (`python3 -I`, standard library; expected `50 of 50 values match the report`).

**Labels**, as in R10a and R14l:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- "As quoted": read in one paper and attributed by it to another.
- "Computed here": this report's arithmetic, in the script above.
- **Derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

## Summary

1. **Morrey and An's "+9 mm from 60° to 120°" cannot come from footprints near the flexion axis, and every footprint measurement puts the posterior bundle's humeral origin near it.** The only lawful text is still the abstract (`morrey1985`; no open copy, Unpaywall 2026-11-17).
   - A fibre's length can change over a 60° arc by at most the smaller distance of its two ends from the flexion axis (computed here; the triangle inequality on the chord). So +9 mm needs both ends at least 9 mm from the axis. If 8 mm of it falls between 90° and 120°, as `camp2018`'s 0–90° data would force, they must be at least 15.5 mm away.
   - The measured origins say otherwise. In 56 fresh-frozen elbows the posterior bundle's origin centre lies 2.3 mm behind, 1.6 mm below and 3.4 mm deeper than the anterior bundle's (`saengsirinavin2022b`, full; computed here). The anterior bundle's origin lies on or near the axis (`ochi1999`, `armstrong2004`, abstracts). Fitting a chord to `camp2018`'s four mean lengths (full) gives +2.3 mm from 60° to 120° (computed here). The model's 2.2–3.7 mm sits on that.
   - **Recommendation: do not move the footprints to chase +9 mm.** Treat `morrey1985` as an unverified lead until its methods are read. Use `camp2018` (0–90°, full) and the fitted extrapolation (derived) as the length targets. Morrey's 24.2 mm bundle length (as quoted) against 12.6–18.0 mm elsewhere suggests his end points were not the footprint centroids **(judgement)**.
2. **There is still no measured failure strain for the posterior bundle.** `smith2019` holds it (closed). The derived 9.4 % (range 9–13 %) of R14l stands, labelled derived.
3. **The 0.9–1.3 N·m/° target is a different quantity from what the model measures.** Both cadaver papers fitted the slope of the linear part of the curve, after the slack had been taken up (`roth2021`, `solitro2021`, both full, methods read today). The model divides 2 N·m by the angle reached from rest, which is a secant (the average stiffness from zero load) and includes the slack.
   - Read the cadaver data in the same way and they give 0.38 and 0.66 N·m/° (`roth2021`, at the 5° end of the cycle). `solitro2021`'s data give at most 0.41 N·m/° at 2 N·m, because its cut state had a 3.69° neutral zone (the free play before the joint resists). `anand2015` gives 0.76 and `callaway1997` about 0.29 (abstracts). All computed here.
   - The model's 0.30–0.41 N·m/° (seated, with any posterior-bundle variant) therefore lies inside the like-for-like range of 0.29–0.76 N·m/°. **The posterior-bundle test (b) has been failing against a tangent target.** Section 3 gives each rig's preparation, so that the model's test can be built the same way.
4. **The proximal radioulnar joint (the pivot joint between the radial head and the ulna) is measurably compliant.** Intact, 40 N moves the radial head 1.5 / 0.7 / 1.6 mm (anterior / lateral / posterior; `biewener2019`, full). That is a secant of 25–57 N/mm (computed here). `hayami2017`, `edwards2018` and `mingo2025` (full) give 19–52 N/mm.
   - In vivo, the radial head's centre moves 1.96 ± 0.24 mm on the ulna from supination to pronation (`baeyens2006`, abstract, n = 3). In cadavers it travels 2.1 mm front to back and 1.6 mm side to side (`galik2007`, abstract). `geyer2025` (full; R15) gives 1.7 mm against the capitellum.
   - The head is oval, 23.95 × 21.86 mm in vivo (`deschrijver2019`, full). An oval head turned through the forearm's 157° arc moves its centre 1.05 mm against the notch (computed here). So about half the measured travel is shape, not ligament stretch **(judgement)**.
   - No tensile test, stiffness, failure value or strain-through-rotation measurement of the annular ligament itself was found. The models' 28.5 and 57 N/mm trace to Regan 1991, as R14l found.
   - **Derived:** to give the joint its measured 25–57 N/mm on its own, the ring (51.6 mm long, about 9.5 mm²) needs a modulus of about 34–77 MPa.

## 1. The posterior bundle: footprints, length change, material

### 1.1 Footprints: what is measured

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Humeral footprint | 25.9 ± 10.0 mm² (14.6–42.0); ulnar 15.8 ± 6.0 mm² (6.9–25.9); bundle surface 116.6 ± 28.4 mm² | 10 fresh-frozen, 58.5 ± 5.4 y (50–65), sex not given; FARO arm outlines, CT (0.6 mm) registered by ICP | `camp2018` (full; already in R14l) |
| Centroid against the surgeon's visual centre | humeral 0.9 ± 0.5 mm, ulnar 1.0 ± 0.4 mm (the anterior bundle's ulnar centroid differs by 7.6 ± 2.4 mm) | as above | `camp2018` (full, Table 2) |
| Footprint positions against landmarks | in the paper's Fig. 3 only; not printed | as above | `camp2018` (full) |
| Humeral 18.7 ± 3.5, ulnar 10.8 ± 2.3 mm² | – | 56 embalmed, 82 ± 11 y; MicroScribe | `ikezu2020` (full; R14l) |
| **Origin centre from the medial epicondyle's apex** | PB 0.65 ± 1.91 mm anterior, 6.34 ± 2.54 mm inferior, 7.58 ± 2.06 mm deep; AB 2.97 ± 2.21 anterior, 4.73 ± 1.60 inferior, 4.23 ± 1.13 deep | 56 fresh-frozen Thai elbows (23 M, 33 F; age not given); vernier calliper, 90° flexion, sagittal and coronal planes | `saengsirinavin2022b` (full, new) |
| Origin footprint | 4.46 ± 0.99 × 6.83 ± 1.51 mm; as an ellipse 23.9 mm² (computed here) | as above | `saengsirinavin2022b` |
| Insertion footprint | 4.49 ± 1.03 × 8.23 ± 1.78 mm; as an ellipse 29.0 mm² (computed here); "insertion depth from medial epicondyle" 18.10 ± 2.76 mm (axis of that distance not defined) | as above | `saengsirinavin2022b` |
| Length; width | 18.01 ± 3.67 mm; 6.49 ± 1.69 mm | as above | `saengsirinavin2022b` |
| Transverse bundle | origin 4.39 × 7.91 mm, insertion 4.29 × 4.57 mm (the text prints 7.57); length 18.04 ± 3.52, width 7.59 ± 1.77 mm | as above | `saengsirinavin2022b` |
| Shape | triangular, apex on the back of the epicondyle, base along the olecranon's medial margin; fan-shaped capsular thickening | – | `gray1918`, `ikezu2020` (R14l) |
| Flexion axis against the medial epicondyle | trochlear circle centre 14.1 ± 4 mm anterior, 12.1 ± 5.3 distal and 12.3 ± 3.4 lateral of the epicondyle point (three surgeon-picked points averaged) | 15 fresh-frozen (8 M, 7 F, 50–75 y); CT, circle fitted to 20 trochlear-groove points | `gan2024` (full, new) |

**Combining landmarks across studies fails (computed here).** Using `gan2024`'s axis with `saengsirinavin2022b`'s offsets puts the anterior bundle's origin 13.3 mm from the axis and the posterior bundle's 14.6 mm. That contradicts every kinematic study: the anterior bundle's deep fibres are near-isometric because their origin lies on the axis (`ochi1999`, `armstrong2004`, `kholinne2018`). The two "epicondyle points" are defined differently (an apex measured with a calliper, against an average of three points picked on CT). **Only offsets within one study can be used** **(judgement)**. The usable one is the posterior bundle's origin relative to the anterior bundle's: 2.32 mm posterior, 1.61 mm inferior, 3.35 mm deeper (lateral), which is 2.8 mm in the sagittal plane (computed here).

### 1.2 What the model needs, placed (constructed from the above)

- **Humeral origin centre.** Place it relative to the model's own anterior bundle origin, not relative to an epicondyle point: 2.3 mm posterior, 1.6 mm inferior, 3.4 mm lateral (deeper), all ± about 2 mm (SDs of 1.6–2.5 mm). Check that it then lies 2–5 mm from the fitted flexion axis. The atlas-built apex at 4.1 mm (`joint-round2-pb-wrap.md`) is already inside that band.
- **Humeral footprint.** An ellipse of about 4.5 × 6.8 mm (24 mm², against 18.7–25.9 mm² measured), long axis roughly proximo-distal **(judgement**: the axis direction is not printed).
- **Ulnar footprint.** Along the medial olecranon margin, 4.5 × 8.2 mm (29 mm² as an ellipse; 10.8–15.8 mm² by outline in `ikezu2020` and `camp2018`). The fan base's 7–9 mm spread (R14l) matches the 8.2 mm footprint length.
- **Length check.** The centroid-to-centroid distance should be 15–16.4 mm over 0–90° and nearly constant (`camp2018`).

### 1.3 Length change over flexion

| Study | Measure | 0→60° | 60→90° | 60→120° | Read |
|---|---|---|---|---|---|
| `camp2018` | centroid distance, CT + digitiser, 10 fresh-frozen | 16.4 → 15.0 mm | 15.0 → 16.0 | not measured | full |
| `camp2018` fitted (computed here; chord model L² = c − B cos(θ − φ), residual 0.15 mm) | – | – | – | **+2.3 mm** (17.4 mm at 120°, 18.5 mm at 140°, shortest at 51°) | derived |
| `morrey1985` | "three-dimensional distance between origin and insertion", 10 fresh | – | – | **about +9 mm** | abstract |
| `sasashige1994` | 5 humeral × 3 ulnar point pairs, 15 elbows | posterior margin of the AOL lengthens up to 120°; "the location of the humeral attachment site affected the lengths" | – | – | abstract |
| `armstrong2004` | hundreds of point pairs, electromagnetic tracking, 12 elbows | smallest change of any pair 2.8 ± 1.2 mm (0.7–5.2); most isometric points near the axis | – | – | abstract |
| `jackson2016` | anterior bundle's posterior band strain | rises linearly with flexion | – | – | abstract |
| model, wrapped fan | 5 sub-bands | – | 0.5–1.6 mm | 2.2–3.7 mm | `joint-round2-pb-wrap.md` |

**The cam bound (computed here).** One end turns about the axis on a circle of radius r, so the fibre's length can change by at most 2 r sin(Δθ/2), which is r for a 60° arc. It holds for either end, so the smaller distance governs.

- Morrey's +9 mm over 60–120° needs both ends at least 9.0 mm from the axis.
- `camp2018` measured only +1.0 mm from 60° to 90°. If Morrey is right, the other 8 mm must fall in 90–120°, which needs both ends at least 15.5 mm from the axis. The humeral origin cannot be that far: section 1.1 puts it about 3 mm from the anterior bundle's origin, which lies near the axis.
- The `camp2018` fit itself implies √(dD) ≈ 7.6 mm, where d and D are the two ends' distances from the axis, so the nearer end lies within 7.6 mm of it. It is consistent with the model's 4.1 mm.

**Reading (judgement).** Morrey's +9 mm and his 24.2 mm bundle length (as quoted by `ikezu2020`) belong together: both fit end points far from the footprint centroids, perhaps the posterior edge of the fan towards the olecranon tip. They do not describe the centroid chord that the model and `camp2018` use. The model's 60–120° change is consistent with every full-text source. **The I18 strain failure is not a footprint error.**

What would change this: the full text of `morrey1985` (method, end points, n per angle), or `camp2018`'s Fig. 3 landmark distances (open as an image; not digitised here).

### 1.4 Failure, stiffness and recruitment (what is new beyond R14l)

| Quantity | Value | Source (read) |
|---|---|---|
| Failure load | 158.9 ± 40.1 N (Regan, as quoted; R14l) | `vantrigt2021` |
| Failure strain | **not measured anywhere readable**. `smith2019` has failure stress and strain for PB tissue strips (closed). `jackson2016` (abstract) reports that the two bands of the anterior bundle fail at similar strain, so insertion geometry, not tissue, sets their function. That supports R14l's ratio argument only for the anterior bundle | `smith2019`, `jackson2016` (abstracts) |
| Tissue modulus | toe 0.65, linear 1.96 MPa (medians); means 1.5 ± 2.9 and 5.6 ± 10.4 MPa; 37.7 ± 15.1 % stress relaxation (`smith2019` as tabulated by `huang2023`; already in the CSVs) | `smith2019`, `huang2023` |
| Structural stiffness | 52.2 N/mm (models, traced to Regan; R14l) | `miguel2017` |
| Recruitment | taut only in flexion (`regan1991`); the bundle prevents dislocation once the AB is cut. After the AB cut the joint gaps 4.2 ± 0.6 mm at 30°, 2.6 ± 0.3 mm at 60° and 0.9 ± 0.6 mm (not significant) at 90° under external rotation and valgus, and every specimen dislocates once the PB is also cut (`shukla2016`, n = 5) | abstracts |
| Role under varus | isolated PB cut, pronation: +3.5° (30 %) varus–valgus laxity, +1.0° internal rotation; none in supination (`pollock2009`, n = 11); PB strain gauge, 3 N·m varus at 30°: 172 ± 111 µm/m, AB relaxed (`babasiz2026`, n = 9) | abstracts |
| Model caution | a subject-specific multibody model reached 26–52 % PB strain at 65–140 N (`rahman2018mcl`, full, CC BY, n = 2): straight springs from estimated zero-load lengths. It is a warning, not a value | full |

## 2. The annular ligament

### 2.1 Dimensions (mostly already registered)

| Quantity | Value | Source (read) |
|---|---|---|
| Width, anterior | 9.5 ± 1.4 mm (19 elbows) | `barnes2018` (abstract) |
| Thickness | excised 2.1 ± 0.4 mm (6 M, 81–91 y); MRI 1.0 mm (median) | `potau2026` (full); `husarik2010` (abstract) |
| Arc | the notch covers 81.25 ± 11.04°, so the ring covers about 279° | `traverso2026` (full) |
| Ring length | 51.6 mm on a 21.2 mm head (computed here) | `wegmann2015` diameter (abstract) |
| Head shape in vivo | long axis 23.95 ± 1.73, short 21.86 ± 1.85, difference 2.08 ± 0.82 mm (27 volunteers, 24 M, 27.7 y, CT) | `deschrijver2019` (full, new) |
| Head shape, dried bone | AP minus transverse diameter 1–1.5 mm | `martin1958` (full) |
| Strata and taut parts | three layers; posterior part (deep band) tense in pronation, anterior part in supination, neither in mid-rotation | `martin1958` (full) |
| Neighbours | quadrate ligament 11 × 8 × 1 mm, most taut at 95° supination and 30° pronation | `tubbs2006` (full) |

### 2.2 Stiffness and laxity: measured at the joint, not the ligament

| Test | Intact radial-head movement | After annular section | Subjects | Source (read) | Secant, computed here |
|---|---|---|---|---|---|
| 40 N on the proximal radius, distal ulna clamped, stripped to PRUJ and forearm ligaments | anterior 1.5 ± 1.08, lateral 0.7 ± 1.28, posterior 1.6 ± 1.57 mm (ranges 0–2.7, 0–3.0, 0–3.9) | 1.8 / 4.1 / 13.9 mm | 8 fresh-frozen (5 F, 3 M; 81.6 ± 9.4 y) | `biewener2019` (full) | 27 / 57 / 25 N/mm |
| 20 N anterior, lateral, posterior at 90°, electromagnetic tracking; anterior capsule cut | 2–5 % of head diameter (≈ 0.42–1.06 mm) | lateral 46 ± 10 %, posterior 37 ± 17 % in neutral; dislocation in 3 of 5 | 5 fresh-frozen (3 M, 2 F; 63 y) | `hayami2017` (full) | 19–47 N/mm |
| 50 N posterior on the radial head, whole elbow, skin removed, supinated | 1.05, 1.12, 0.97, 1.47 mm at 0/30/60/90° | (LCL cut: 3.80–9.21 mm) | 8 fresh-frozen (54–79 y) | `edwards2018` (full) | 34–52 N/mm |
| Axial traction 1/2/3 kg; probe between the ligament and the head; 90° | neutral 0.2 / 0.5 / 1.2 mm; supination 0.2 / 0.7 / 1.4; pronation 0.1 / 0.5 / 1.1; 3 kg overall 1.23 mm (0.30–2.87) | – | 25 (12 M, 13 F; 87.4 y, 70–100); quadrate ligament and IOM removed | `mingo2025` (full) | 49 / 39 / 25 N/mm (softening) |
| Biceps pull to 150 N, 90°, neutral; radiocapitellar ratio | 5 ± 7 % of the capitellum's diameter (≈ 1.0–1.2 mm if 20–24 mm; constructed) | 78 ± 34 % with IOM, annular and quadrate cut | 8 fresh-frozen (73 ± 18 y) | `vannitamby2025` (full) | – |
| 30 N posterior at 0/45/90/120° | posterior translation falls with flexion; values not in the abstract | AL cut: unstable through the whole range | 6 fresh-frozen | `hackl2017` (abstract) | – |
| Active rotation (pronator teres, biceps), 90° | travel 2.1 mm anteroposterior, 1.6 mm mediolateral; axis 1.4 ± 1.9 mm medial of the capitellum centre | +24 % AP, +44 % ML; axis unchanged | 13 cadaver arms | `galik2007` (abstract, new) | – |

**Composite (judgement).** The intact proximal radioulnar joint behaves as a soft, nonlinear spring. Its secant is about 25 N/mm front to back and about 50 N/mm sideways, at 20–50 N (range 19–57). Below 10 N it is stiffer, about 50 N/mm (`mingo2025`, `hayami2017`).
- The spread comes from the preparations: Biewener stripped the joint, Mingo removed the quadrate ligament and the interosseous membrane (IOM), Edwards kept the whole elbow.
- These are joint values. They include the head's seating in the notch, the cartilage, the quadrate ligament and the IOM. None isolates the ring.
- Failure: one of Mingo's pilot specimens failed at 4 kg (about 39 N) of traction (87 y; lead only).

**Derived ring stiffness (computed here; constructed model).** Treat the ring as a sling wrapped half round the head with both ends fixed. Pushing the head by δ stretches the sling by about 2δ, and its two limbs each pull back, so the radial stiffness is about 4EA/L, where E is the modulus, A the cross-section and L the ring's length.
- To give 25–57 N/mm alone, with L = 51.6 mm and A = 9.5 mm², the ring needs E ≈ 34–77 MPa.
- The models' 28.5 N/mm, read as EA/L, gives 114 N/mm radially: two to four times the measured joint.
- Elbow ligament strips measured 2–14 MPa linear modulus (`smith2019`), and whole ligaments are about ten times stiffer than strips (R14l). So 34–77 MPa is plausible but not sourced **(judgement)**. Label it derived.

### 2.3 Translation in vivo and through rotation

| Measure | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Radial head centre on the ulna, supination → mid → pronation | 1.96 ± 0.24 mm, posterior → centred → anterior | 3 F, elbow extended, helical CT, active rotation | `baeyens2006` (abstract, new) |
| Sagittal offset against the capitellum centre | 2.4 (IQR 1.5–3.2) supination, 0.7 (0.3–1.4) pronation, unloaded | 20 healthy (10 M, 10 F; 28.5 y), MRI | `geyer2025` (full; R15) |
| Normal translation quoted | about 2 mm, sagittal only (Baeyens, Kim, as quoted); rotation axis about 4 mm from the head centre (Tay, as quoted) | – | `miyake2012cord` (full: Miyake J et al. 2012, chronic radial head dislocation; © ABJS, numbers only) |
| Rotation axis | passes through the radial head centre and 1.9 ± 0.7 mm dorsal of the ulnar head centroid; ulna translates 3.9 ± 1.5 mm | 5 M (10 forearms), fluoroscopy | `matsuki2010` (abstract; registry) |
| Cadaver, active | 2.1 mm AP, 1.6 mm ML | 13 | `galik2007` (abstract) |
| Ligament strain through rotation | **not measured.** Qualitative only: posterior part tense in pronation, anterior in supination (`martin1958`); largest lift-off in supination in 80 % of specimens (`mingo2025`) | – | full |

**The oval head accounts for about half of it (computed here).** For an elliptical head of semi-axes 11.98 and 10.93 mm turned through 157°, the distance from the centre to the notch's bottom changes by a − b = 1.05 mm. A ring held on a centred head would change its path by 1.03 mm, which is 2.0 % of 51.6 mm. The parametric-angle approximation used for the sector is good to about 0.1 mm.

So a rigid, centred, oval head would strain the ring by about 2 % through rotation. A head that translates by its 1–2 mm relieves that **(judgement)**. Whether the ring stretches or the head slides is exactly the compliance the model lacks.

**What the model needs (recommendation).**
- Give the radius a translational freedom at the PRUJ, resisted by a ring of 4EA/L ≈ 25–57 N/mm (derived).
- Build the head as measured: oval, 2 mm difference between the axes.
- Accept it if:
  - (i) the head travels 1.5–2.5 mm through full rotation, unloaded (`baeyens2006`, `galik2007`, `geyer2025`);
  - (ii) 40 N gives 1.5 / 0.7 / 1.6 mm (`biewener2019`), with the same stripped preparation;
  - (iii) cutting the ring gives 13.9 mm posteriorly under 40 N, and cutting the quadrate ligament as well gives more (`biewener2019`, `hayami2017`).

## 3. What restrains the elbow in the 90° valgus tests

| | `roth2021` (full) | `solitro2021` (full) |
|---|---|---|
| Specimens | 20 arms from 10 fresh-frozen cadavers, 5 F, 5 M, **41 ± 11 y (19–49)** | 12 fresh-frozen, **71.8 ± 19.8 y**, 11 M : 1 F |
| Cuts | humerus and forearm cut at mid-shaft | cut 15 cm above and below the olecranon tip |
| Skin, subcutaneous tissue | dissected medially | "all surrounding superficial soft tissues were removed" |
| Flexor–pronator | elevated off the anterior band (muscle-elevating approach); not stated as removed | "isolated and detached" |
| Capsule | **kept**, except a 2 cm capsulotomy over the ulnohumeral joint for a pressure sensor | ambiguous: "removed to clearly define the UCL complex, in addition to the joint capsule and lateral collateral ligament complex". Read as kept and defined by R14l and the registry; read as removed by another reading. The Discussion names only the flexor–pronator as lost **(judgement: probably kept)** |
| Lateral complex | **kept** ("not dissected") | as the capsule (ambiguous) |
| Posterior bundle | not mentioned: intact | not cut (only TL then AOL sectioned): intact |
| Transverse ligament | not mentioned: intact | cut 100 % before the AOL |
| Pressure sensor | Tekscan K-Scan in the ulnohumeral joint | none |
| Forearm | full supination, radius and ulna screwed together, fixed horizontally | on a stage free in the horizontal plane and free to turn about the radioulnar axis; "valgus constraints" on the forearm (Fig. 1) |
| Humerus | vertical, turned about its long axis by the actuator | turned by the actuator, "free to rotate around a medio-lateral axis" |
| Control | **displacement**: 0–5° valgus, 1°/s, 10 cycles, 10th reported | **load**: 10 sinusoidal cycles 0–5 N·m, then a ramp to 5 N·m |
| AB state | anterior band split, then released from the sublime tubercle | AOL cut 33 / 66 / 100 % at mid-substance |
| Stiffness definition | slope of the linear region of the loading curve | linear fit to the torque–rotation curve between 0.5 and 5 N·m |
| Results | intact 2.29 ± 0.57 and 2.16 ± 0.88; released 0.91 ± 0.34 and 1.24 ± 0.65 N·m/°; torque at 5°: 6.23 / 7.11 intact, 1.90 / 3.31 released | intact 1.52 ± 0.51; AOL 100 % 1.26 ± 0.32 N·m/°; neutral zone +3.69 ± 1.65° at 0.5 N·m |

**Like-for-like secants (computed here).**

| Source | State | Secant | How |
|---|---|---|---|
| `roth2021` | intact | 1.25, 1.42 N·m/° | torque at 5° / 5° |
| `roth2021` | AB released | **0.38, 0.66 N·m/°** | as above |
| `solitro2021` | AOL + TL cut | **≤ 0.41 N·m/°** at 2 N·m | θ(2 N·m) ≥ 3.69° + 1.5 N·m / 1.26 N·m/° = 4.88°, ignoring the intact state's own play at 0.5 N·m |
| `anand2015` (abstract) | AB transected, 2.5 N·m, 90° | 0.76 (intact 2.27) N·m/° | 2.5 / 3.3° |
| `callaway1997` (abstract) | AB cut, 2 N·m, 90° | ≈ 0.29 N·m/° | 2 / (3.6 + 3.2)°, the 3.6° a mean over angles |
| model, seated | AB cut, 2 N·m, from rest, loose coordinates free | 0.41 (single), 0.32 (fan), 0.30 (wrap) N·m/° | `joint-round-seating-ligaments.md`, `joint-round2-pb-wrap.md` |

**Reading (judgement).** C4 and the posterior-bundle test (b) compare a secant with a tangent. Like for like, the model sits inside the cadaver range of 0.29–0.76 N·m/°, near its lower end. R14l's derived 17–39 N/mm of missing medial stiffness (14–39 recomputed) came from that mismatch and should be withdrawn. The evidence that the secondary restraints at 90° are adequate is better than the bundle tests suggested. The tangent comparison is still open: the model has not been asked for its slope over 0.5–5 N·m.

**How to build the model's test so that it is comparable (recommendation).**

1. **Solitro-type (load control, closest to the model).**
   - Bones cut 15 cm either side; flexor–pronator off.
   - Two runs, capsule and lateral complex on and off, to bracket the ambiguity.
   - Transverse ligament and AOL cut; posterior bundle intact.
   - Forearm free to translate in the plane normal to the humerus and to pronate and supinate; humerus free to flex.
   - Torque about the humeral long axis, 0 → 5 N·m.
   - Report: (a) the linear-fit slope over 0.5–5 N·m (target 1.26 ± 0.32); (b) the neutral-zone increase at 0.5 N·m over intact (3.69 ± 1.65°); (c) the secant at 2 N·m (≤ 0.41, derived).
   - Intact checks: slope 1.52 ± 0.51 N·m/°, and no slope change with the transverse ligament cut alone.
2. **Roth-type (displacement control).**
   - Forearm fully supinated and fixed; humerus turned 0 → 5° about its long axis; other freedoms held. Roth does not state them **(judgement)**.
   - Lateral complex and capsule on; flexor–pronator present but elevated off the anterior band.
   - Report the torque at 5° (intact 6.2–7.1 N·m, released 1.9–3.3 N·m) and the linear-region slope (2.2–2.3 and 0.9–1.2 N·m/°).
   - Roth's donors were 41 y; the model's tissue values come mostly from donors over 60 y **(judgement**: expect the model to fall lower).
3. **Keep the posterior-bundle tests (a), (c) and (d) on the bundle,** and drop (b) as a bundle-only criterion, as `joint-round2-pb-wrap.md` proposed. Replace C4 by tests 1 and 2.
4. Preconditioning: both rigs reported the last of 10 cycles. A model without viscoelasticity reproduces the conditioned state only if its zero-load lengths match conditioned tissue **(judgement)**.

## 4. Proposed measurement rows

Columns as R14l (`structure` first). For `reference/measurements/i_elbow_ligament_geometry.csv`, `i_elbow_ligament_validation.csv` and `i_multi_elbow_ligament_geometry_round3.csv`, or a new `i_multi_elbow_pb_annular_r16.csv`:

```csv
structure,quantity,value_printed,unit_printed,spread_printed,si_value,si_spread,si_unit,n,population,method,locator,source_id,read_depth,notes
MCL posterior bundle,origin centre from medial epicondyle apex: anterior; inferior; deep,0.65; 6.34; 7.58,mm,SD 1.91; 2.54; 2.06,0.00065; 0.00634; 0.00758,,m,56,"56 fresh-frozen Thai elbows (23 M, 33 F; age not given)","vernier calliper 0.01 mm, 90 deg flexion, sagittal and coronal planes",Results tables,saengsirinavin2022b,full,AB origin 2.97/4.73/4.23 mm in the same study; use offsets within the study only
MCL posterior bundle,origin footprint width x length; insertion footprint width x length,4.46 x 6.83; 4.49 x 8.23,mm,SD 0.99 x 1.51; 1.03 x 1.78,,,m,56,as above,as above,Results tables,saengsirinavin2022b,full,ellipse areas 23.9 and 29.0 mm2 computed here
MCL posterior bundle,length; width,18.01; 6.49,mm,SD 3.67; 1.69,0.01801; 0.00649,,m,56,as above,as above,Results tables,saengsirinavin2022b,full,
MCL transverse bundle,length; width,18.04; 7.59,mm,SD 3.52; 1.77,0.01804; 0.00759,,m,56,as above,as above,Table 3,saengsirinavin2022b,full,insertion length 4.57 (table) vs 7.57 (text)
MCL posterior bundle,centroid vs visual centre: humeral; ulnar,0.9; 1.0,mm,SD 0.5; 0.4,0.0009; 0.0010,,m,10,"10 fresh-frozen, 58.5 +/- 5.4 y (50-65), sex not given","FARO arm outlines, CT 0.6 mm, ICP registration",Table 2,camp2018,full,
MCL posterior bundle,length change 60 to 120 deg (centroid chord),2.3,mm,,0.0023,,m,10,as camp2018,"chord L^2 = c - B cos(theta - phi) fitted to camp2018 Table 3 means at 0-90 deg (residual 0.15 mm)",section 1.3,derived:r16,derived,extrapolated; 17.4 mm at 120 and 18.5 mm at 140 deg
elbow flexion axis,trochlear circle centre from medial epicondyle point: anterior; distal; lateral,14.1; 12.1; 12.3,mm,SD 4; 5.3; 3.4,0.0141; 0.0121; 0.0123,,m,15,"15 fresh-frozen (8 M, 7 F; 50-75 y), Caucasian","CT 0.6 mm, circle fitted to 20 trochlear groove points; epicondyle = mean of 3 surgeon points",Results,gan2024,full,epicondyle point not the calliper apex of saengsirinavin2022b
proximal radioulnar joint,"radial head movement under 40 N, intact: anterior; lateral; posterior (already in round3 CSV)",1.5; 0.7; 1.6,mm,SD 1.08; 1.28; 1.57,,,m,8,"8 fresh-frozen (5 F, 3 M; 81.6 y)","stripped to PRUJ and forearm ligaments, distal ulna clamped",Results A,biewener2019,full,secants 27/57/25 N/mm computed here
radial head,travel during forearm rotation: anteroposterior; mediolateral,2.1; 1.6,mm,,0.0021; 0.0016,,m,13,13 cadaveric arms,"active rotation by pronator teres and biceps, elbow 90 deg, video marker tracking",Abstract,galik2007,abstract,lead; +24 % and +44 % after annular transection; axis 1.4 +/- 1.9 mm medial of the capitellum centre
radial head,centre translation on the ulna supination to pronation,1.96,mm,SD 0.24,0.00196,0.00024,m,3,3 female volunteers,"helical CT in full supination, mid, full pronation; elbow extended",Abstract,baeyens2006,abstract,lead; posterior in supination to anterior in pronation
radial head,long axis; short axis; difference (in vivo),23.95; 21.86; 2.08,mm,SD 1.73; 1.85; 0.82,0.02395; 0.02186; 0.00208,,m,27,"27 healthy volunteers (24 M, 3 F; 27.7 +/- 9.3 y), left side","CT 0.45 x 0.45 x 0.6 mm, axial images",Table 1,deschrijver2019,full,
annular ligament,ring radial stiffness modulus needed to give the joint's 25-57 N/mm alone,34-77,MPa,,3.4e7-7.7e7,,Pa,,,"sling model k = 4EA/L, L 51.6 mm, A 9.5 mm2",section 2.2,derived:r16,derived,constructed model; joint values include notch seating and quadrate
medial valgus (90 deg),secant after AB release (torque at 5 deg / 5 deg),0.38; 0.66,N m/deg,,0.38; 0.66,,N m/deg,10 per group,"20 arms of 10 fresh-frozen (5 F, 5 M; 41 +/- 11 y)","displacement 0-5 deg, 1 deg/s, 10th cycle; forearm fixed supinated; lateral complex kept; 2 cm capsulotomy",Table 1,roth2021,full,computed here; tangent 0.91 and 1.24
medial valgus (90 deg),secant at 2 N m after AOL + TL cut (upper bound),0.41,N m/deg,,0.41,,N m/deg,12,"12 fresh-frozen, 71.8 +/- 19.8 y, 11 M 1 F","load 0.5-5 N m; NZ +3.69 deg; tangent 1.26",Results,solitro2021,full,derived bound computed here
medial valgus (90 deg),valgus angle intact; AB transected at 2.5 N m,1.1; 3.3,deg,,0.019; 0.058,,rad,9,9 cadaveric elbows,"camera motion analysis, 2.5 N m valgus",Abstract,anand2015,abstract,lead; same at 30 deg 1.0 and 1.7 deg
```

## 5. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| The cam bound | A fibre's length change over an arc is bounded by the smaller distance of its ends from the axis; a reported length change therefore constrains where its ends can be | flexion axis; ligament as a chord |
| Secant and tangent stiffness | Two numbers both called "stiffness": average from zero against slope after the slack; why a slack-dominated joint fails a tangent target it meets as a secant | tension-only springs with slack; R14l's load and displacement control |
| Reading a rig | Which tissues were present, which freedoms were held, and what was controlled; the model's test must copy them before comparing | joint statics |
| The pivot that moves | The radial head translates 1–2 mm as it turns; half is its oval shape, the rest a compliant ring | forearm rotation axis; contact |

## 6. Proposed labs

| Lab | What the reader does | What it shows | Compute (WASM) |
|---|---|---|---|
| Cam bound | Drags a humeral and an ulnar attachment about a 2-D hinge, reads length change over a chosen arc against the bound min(d, D)·2 sin(Δθ/2) | Why +9 mm needs attachments ≥ 9 mm from the axis; how the camp2018 curve sits | closed form, 1 µs per frame |
| Secant or slope | A tension-only spring with a slack and a stiff bony stop; the reader sets slack and stiffness and reads secant at 2 N·m and slope over 0.5–5 N·m | The same joint passes one test and fails the other | 1-DOF, trivial |
| Oval head in a ring | Turns an elliptical head inside a notch and an elastic ring; toggles the head fixed or free to translate | 1 mm of centre travel from shape; the ring's 2 % strain when the head is held | 2-D, a few hundred segments, trivial |

## 7. Proposed Lean statements

What can honestly be proved:

1. **The cam bound.** For p fixed and q on a circle of radius r about an axis, |‖R(θ₁)q − p‖ − ‖R(θ₂)q − p‖| ≤ 2 r |sin((θ₁ − θ₂)/2)|, and the same with the roles of p and q exchanged. Hence a length change Δ over an arc Δθ forces both radii ≥ Δ / (2 sin(Δθ/2)).
2. **Secant below tangent after slack.** For a tension-only force law f(x) = k·max(0, x − s) with s > 0, the secant f(x)/x is strictly below k for every x > s.
3. **Support function of an ellipse.** max − min over φ of √(a² cos² φ + b² sin² φ) = a − b for a ≥ b.

What must be tested instead: the PB end points of `morrey1985`, the rigs' unstated constraints, the ring's modulus, and every derived value in section 4.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `saengsirinavin2022b` (new; `saengsirinavin2022` is the same group's LCL paper) | Saengsirinavin P, Ratanalekha R, Wechasil J, Jongthanakamol T, Sriratanavudhi C, et al. (2022). Anatomic study of the medial collateral ligament in Thai population: a cadaveric study of 56 elbows. Indian Journal of Orthopaedics 56(8):1417-1423. | 10.1007/s43465-022-00648-x; PMC9283635 | © Indian Orthopaedics Association (no open licence) | full |
| `gan2024` (new) | Gan JZW, Pareatumbee P, Yew A, Tan Z, Koh DTS, Howe TS, Koh SBJ, Morrey B, Ng YH (2024). Quantifying the positional deviation between the true flexion-extension and epicondylar axes of the elbow: a 3D computational study. Cureus 16(10):e70816. | 10.7759/cureus.70816; PMC11531660 | CC BY 4.0 | full |
| `deschrijver2019` (new) | Deschrijver M, Lamquet S, Planckaert G, Vermue H, De Wilde L, Van Tongel A (2019). Positioning of longest axis of the radial head in neutral forearm rotation. Shoulder & Elbow 12(5):362-367. | 10.1177/1758573219831285; PMC7545526 | © BESS (no open licence) | full |
| `galik2007` (new) | Galik K, Baratz ME, Butler AL, Dougherty J, Cohen MS, Miller MC (2007). The effect of the annular ligament on kinematics of the radial head. J Hand Surg Am 32(8):1218-1224. | 10.1016/j.jhsa.2007.06.008 | closed | abstract |
| `baeyens2006` (new) | Baeyens JP, Van Glabbeek F, Goossens M, Gielen J, Van Roy P, Clarys JP (2006). In vivo 3D arthrokinematics of the proximal and distal radioulnar joints during active pronation and supination. Clin Biomech 21 Suppl 1:S9-S12. | 10.1016/j.clinbiomech.2005.09.008 | closed | abstract |
| `anand2015` (new) | Anand P, Parks BG, Hassan SE, Osbahr DC (2015). Impact of ulnar collateral ligament tear on posteromedial elbow biomechanics. Orthopedics 38(7) (pages not printed in the record). | 10.3928/01477447-20150701-50 | closed | abstract |
| `hassan2015` (new) | Hassan SE, Parks BG, Douoguih WA, Osbahr DC (2015). Effect of distal ulnar collateral ligament tear pattern on contact forces and valgus stability in the posteromedial compartment of the elbow. Am J Sports Med 43(2):447-452. | 10.1177/0363546514557239 | closed | abstract (25 M, 54.9 y; contact and COP, no PB values) |
| `pollock2009` (new) | Pollock JW, Brownhill J, Ferreira LM, McDonald CP, Johnson JA, King GJ (2009). Effect of the posterior bundle of the medial collateral ligament on elbow stability. J Hand Surg Am 34(1):116-123. | 10.1016/j.jhsa.2008.09.016 | closed | abstract |
| `sasashige1994` (new) | Sasashige Y, Ochi M, Ikuta Y (1994). Optimal attachment site for reconstruction of the ulnar collateral ligament. A cadaver study. Arch Orthop Trauma Surg 113(5):265-270. | 10.1007/bf00443815 | closed | abstract |
| `hackl2017` (new) | Hackl M, Wegmann K, Ries C, Lappen S, Scaal M, Müller LP (2017). Annular ligament reconstruction with the superficial head of the brachialis: surgical technique and biomechanical evaluation. Surg Radiol Anat 39(6):585-591. | 10.1007/s00276-016-1774-y | closed | abstract |
| `miyake2012cord` (new) | Miyake J, Moritomo H, Kataoka T, Murase T, Sugamoto K (2012). In vivo three-dimensional motion analysis of chronic radial head dislocations. Clin Orthop Relat Res 470(10):2746-2755. | 10.1007/s11999-012-2325-4; PMC3441977 | © ABJS (no open licence) | full (only the quoted normal values used) |
| `geyer2025` (proposed in R15) | see R15 | 10.1177/03635465251330152 | CC BY 4.0 | full (R15) |
| Read again today, existing | `camp2018` (full, Tables 1–3), `roth2021` (full, methods), `solitro2021` (full, methods), `hayami2017` (full), `mingo2025` (full), `vannitamby2025` (full), `rahman2018mcl` (full), `kholinne2018` (full) | registry | as registry | full |
| Abstracts re-read, existing | `morrey1985`, `ochi1999`, `callaway1997`, `floris1998`, `shukla2016`, `babasiz2026`, `smith2019`, `jackson2016`, `frangiamore2018` | registry | as registry | abstract |
| Cited, existing | `ikezu2020`, `armstrong2004`, `biewener2019`, `edwards2018`, `martin1958`, `tubbs2006`, `traverso2026`, `barnes2018`, `potau2026`, `wegmann2015`, `matsuki2010`, `huang2023`, `vantrigt2021`, `miguel2017`, `terzini2017`, `regan1991`, `gray1918` | registry | as registry | as registry |

Downloaded XML of `roth2021` and `solitro2021` was kept in the session scratchpad only. Only numbers were taken from the non-open and NC-ND texts.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Morrey BF, An KN 1985, Clin Orthop 201:84-90 | 10.1097/00003086-198512000-00015 | End points, n and method of the +9 mm; the PB length and attachment positions; whether it measured footprint centroids | a library (closed; no open copy per Unpaywall). An academia.edu upload exists, uploader unverified, so it was not used |
| Smith MV et al. 2019, Am J Sports Med 47:151 | 10.1177/0363546518812416 | PB failure stress and strain (I18's missing value) | a library, or the Lake laboratory (Washington University) |
| Camp CL et al. 2018, Fig. 3 | PMC5888833 | PB and TL footprint distances to the epicondyle, joint line and olecranon (figure only) | the owner: digitise the open figure |
| Regan WD et al. 1991 | 10.1097/00003086-199110000-00023 | Whether the 28.5/57 N/mm annular and 52.2 N/mm PB springs come from it | a library (as R14l) |
| Galik K et al. 2007, J Hand Surg Am | 10.1016/j.jhsa.2007.06.008 | Radial head travel per specimen and per rotation angle, intact and cut | a library |
| Hackl M et al. 2017, Surg Radiol Anat | 10.1007/s00276-016-1774-y | Intact radial head posterior translation under 30 N at 0/45/90/120° | a library |
| Saengsirinavin P et al. 2022, supplementary material | 10.1007/s43465-022-00648-x | Per-specimen footprints, sex split | the authors |
