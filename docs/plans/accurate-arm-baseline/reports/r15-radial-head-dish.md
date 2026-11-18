# R15: the radial head's dish and its orientation, and the humeroulnar incongruity, for the seated elbow

Research round R15. Written on 2026-11-17 by one delegated research task, following the R14 common brief. It answers the joint round's open owner decisions 2 and 3 (`joint-round-seating-ligaments.md` section 8):

- the constructed 16° tilt of the rebuilt dish's axis;
- the radial share of axial load, 0–33 % in the model against 50–60 % measured, because the congruent notch carries the load.

It builds on, and does not repeat:
- `r14m-joint-geometry.md` sections 1–5 (cartilage, joint space, load share, forearm axis);
- `joint-round-seating-ligaments.md`, `models/arm/elbow-seated-report.md`;
- `models/arm/cartilage-build-report.md`;
- `reference/measurements/i_elbow_joint_space_and_load_share.csv`.

**What was done.**
- No code, book, plan, issue, ledger, specification or registry file was changed, and no cargo was run.
- Two scripts were written, `tools/research/r15/r15_dish_axis.py` and `r15_incongruity.py`, with a `README.md`. Every "computed here" number below comes from them. They use the standard library only and run in about 3 s together, and both pass (23 of 23 and 6 of 6 values match).
- Eckstein 1993 and Eckstein 1994 were read in full, from author copies in the Munich university repository (Open Access LMU). Eckstein 1995a (Part I, the 25/500 N flexion series) is still abstract only.

**Labels** follow `r10a-connective-tissue.md`:
- `full`: the methods and the parts the numbers come from were read. `abstract`: the numbers are leads, not inputs.
- "Computed here": our arithmetic, in the scripts named.
- **(judgement)**: our reading of the evidence, which no single source states.
- **Derived**: a value obtained from simulation or arithmetic on measured values, labelled as such.

Frame: the builder's world frame (x anterior, y superior, z lateral for the right arm). The atlas forearm is supinated, so "anterior" on the radius is its palmar side and "posterior" its dorsal side.

## Summary

1. **The 16° is not an anatomical constant, and no published angle can replace it.**
   - **Where it comes from.** For a dish whose deepest point lies on the forearm axis, centring it on the capitellum needs sin(tilt) = d / 11.83 mm, where d is the capitellum centre's distance from the forearm axis. In the seated atlas d = 3.26 mm (2.09 mm posterior, 2.50 mm lateral), which gives 16.0° (computed here).
   - **How sensitive it is.** The rebuilt dish (12.3 mm) and the capitellum's cartilage (11.42 mm) are nearly the same size: concentric, their centres are only 0.47 mm apart. So the bearing point is very sensitive to the axis. An axis 1° off moves the bearing point 23.5° from the dish's middle, and 2° off puts it on the rim (40.7° against a rim at 39.7°) (computed here). Published angles scatter by more than that, for example ±2.2° (SD) for the neck alone. A tilt taken from the literature would put the bearing point on the rim.
2. **The fitted tilt is steeper than the published anatomy, in the right direction.**
   - **Neck axis.** The atlas neck axis lies 8.3° from the forearm axis, its proximal end tilted dorsally (computed here). Measured: 5.1 ± 2.2° in the same sense (`velasquezgarcia2026`, abstract, n = 20).
   - **Neck-shaft angle.** 15.7° in the atlas (computed here). Measured: 11.4–13.3° (`captier2002`, n = 96) and 12.2° (`koslowsky2007neck`, n = 40), both abstracts.
   - **Dish on the neck.** The fitted dish is tilted 15.2° on the atlas neck, towards lateral and slightly dorsal (computed here). Published tilts of the head on the neck:
     - 9.8° from two planes, 9.5° and 2.5° (`swieszkowski2001`, abstract, n = 17; combined here);
     - 6.6° (`luenam2021`, full, n = 8) and 4.2° (`kadel2020`, full, n = 44) from the medial rim standing above the lateral one, computed here.
   - **Composite.** The best published composite (5.1° neck + 9.5° lateral + 2.5° dorsal) is 12.1° from the forearm axis and 3.9° from the fitted axis, so it rim-loads (58°).
   - **(judgement)** The direction matches anatomy: the dish faces lateral and dorsal of the neck. The excess of about 4–5° comes from the atlas: its neck is tilted more than the published mean, and its capitellum centre lies 3.6 mm lateral of its neck line.
3. **Rotation is the larger problem.**
   - **Off-centre in rotation.** The fitted dish is centred only in the atlas's supinated pose. Turning the forearm about its axis carries the dish's sphere centre round a 3.39 mm circle. At ±10° of rotation the bearing point is 49.4° from the dish's middle (on the rim), and from ±20° onward 65–74° (computed here).
   - **Measured.** In vivo the radial head moves on the capitellum with rotation. The sagittal offset of the proximal radius's axis from the capitellum centre is 2.4 mm (IQR 1.5–3.2) in extension and supination and 0.7 mm (0.3–1.4) in extension and pronation (`geyer2025`, full, unloaded MRI, 40 elbows). Contact area and force are larger in pronation (`smithson2021`, `hwang2018`, `morrey1988`).
   - **What follows.** A radius that only turns about a fixed axis cannot reproduce this. The radius needs a small, sourced translational compliance at the proximal radioulnar joint, or the forearm axis must pass through the capitellum centre. Recommendation 2.
4. **The humeroulnar incongruity is now measured, not a lead.**
   - **Joint space at 10 N** (Eckstein 1993, full; 15 formalin-fixed elbows, 60–93 y, 90° flexion):
     - under 0.3 mm at the front and back of the notch;
     - about 1.0 mm in the centre of its depth (0.5 mm with continuous cartilage);
     - 2.3 mm at the medial edge and 2.6 mm at the lateral edge (up to 2.7 mm).
   - **At 640 N** the two contact areas merge in the centre.
   - **Contact against load** (Eckstein 1994, full; 16 elbows): about 10 % of the notch is in contact at 10 N, against 73 % (divided cartilage) and 64 % (continuous cartilage) at 1280 N. At 80 N the contacts are bicentric, at 30–80° and 130–170° of the notch's arc.
5. **The model's own cartilage reproduces this when given the measured gap.** Laid on the seated notch's foundation (12.86 MPa over 1.87 mm), Eckstein's gap map gives (derived; computed here):
   - 13.7 % contact at 10 N and 65.3 % at 1280 N;
   - the centre first touching at about 1070 N;
   - 3.86 MPa peak at 640 N, against 1.80 MPa for the same notch made congruent.

   So incongruity can go in with no new material constant. Recommendation 3 gives the surface.
6. **The radial share is not only a contact question.**
   - **Alignment.** In cadavers the share depends on varus–valgus alignment. A varus-aligned forearm has no radiocapitellar contact until a gap of about 1.1–2.0 mm closes (`markolf1998`, `shepard2001jbjs`, `markolf2000`, abstracts).
   - **Low loads.** Contact is incomplete below about 400 N (`kahmann2023`, full).
   - **The model's test** holds every turn, valgus included. Recommendation 4 makes the test match the experiments before its band is judged.

## 1. Radial head geometry (finding 1)

### 1.1 Size and shape of the head

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Maximum / minimum diameter | 23.95 ± 1.73 / 21.86 ± 1.85 mm; difference 2.08 ± 0.82 | 27 healthy volunteers (24 M, 3 F; 27.7 ± 9.3 y), CT, left side | `deschrijver2019` (full) |
| Diameter, coronal / sagittal (with cartilage) | 21.85 ± 0.99 / 22.39 ± 1.52 mm | 8 elbows of 7 formalin cadavers (4 M, 3 F; 83 y, 79–94), CT arthrography | `luenam2021` (full; Table 1) |
| Maximum diameter; height | 23.36 ± 1.14; 10.14 ± 1.38 mm | 17 proximal radii, fresh male cadavers (50 y, 40–70), coordinate measuring machine | `swieszkowski2001` (abstract) |
| Diameter at the fovea, AP / radioulnar; at the widest part | 19.0 ± 1.58 / 18.62 ± 1.78; 23.15 ± 1.94 / 22.44 ± 1.73 mm | 30 cadaveric elbows, CT 3-D | `puchwein2013` (abstract) |
| Maximum diameter, by 3 mm slices | largest at the 6 mm slice, 24.13 mm (21.2–27.3) | 18 pairs, formalin, Optosil imprints | `koslowsky2007head` (abstract) |
| Head offset from the neck axis | 4.2 ± 2.5 mm | 28 cadaveric limbs + 40 radiographs | `king2001` (abstract) |
| Shift of the head on the neck | 1.71 ± 0.35 mm | as `swieszkowski2001` | `swieszkowski2001` (abstract) |
| Atlas (seated), side-wall circle | radius 10.29–10.75 mm at 2–6 mm below the tip (diameter 20.6–21.5) | BodyParts3D 4.0, one model | computed here (`r15_dish_axis.py`) |

The atlas head (about 21 mm across) is at the small end of the measured range (22–24 mm).

### 1.2 The dish: depth and curvature

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Dish (articular disc) depth, with cartilage | 2.03 ± 0.20 mm (1.71–2.38) | `luenam2021` as above, CT arthrography | `luenam2021` (full) |
| Same, bone only (CT) | 1.63 ± 0.19 mm | same specimens | `luenam2021` (full) |
| Depth of the concave surface | 1.92 ± 0.32 mm | `swieszkowski2001` | (abstract) |
| Fovea depth | 1.85 ± 0.38 mm | 68 dried radii, calipers | `ampadiotaki2026` (abstract) |
| Fossa depth | 1.5 ± 0.4 mm | 40 radii, CT, reverse engineering | `mahaisavariya2004` (abstract) |
| Superior facet depth | 1.9 ± 0.4 mm (printed "0.19 mm", Table 1 in cm) | 44 dry radii (abstract: 68), Nepal | `kadel2020` (full) |
| Radius of curvature, with cartilage | median 12.3 mm (IQR 1.6); capitellum 11.9 | 83 elbows, MRI | `griswold2023` (full; registry) |
| Largest radius of the concave surface | 20.27 ± 4.61 mm | `swieszkowski2001` | (abstract) |
| Implant depth that minimises peak stress | 1.8 ± 0.3 mm (FE, 13 humeri) | finite element, native humeri | `irish2015` (abstract) |
| Cartilage, dish and rim | 0.77 mm in the dish, 1.10 mm on its rim circumference (thickest) | 20 elderly elbows, laser scan | `miyamura2019` (full; registry) |

Comment:
- **Depth.** The seated dish is 2.84 mm deep, the atlas dish's depth measured from the head's highest point. Measured with cartilage: 2.03 ± 0.20 mm. A 12.3 mm sphere 2.03 mm deep has a rim radius of 6.77 mm and a half-angle of 33.4°, against 7.87 mm and 39.7° as built (computed here).
- **(judgement)** Measuring from the highest point of a tilted rim overstates the depth. Luenam measures from the line joining the medial and lateral rims.
- **Curvature.** Swieszkowski's 20.3 mm "maximum radius" against Griswold's 12.3 mm suggests that the dish is not spherical: it is flatter in one direction. That agrees with the head being elliptical.

### 1.3 Orientation: neck, head and dish

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Neck axis to forearm rotation axis (3-D) | 5.1 ± 2.2° (95 % CI 4.1–6.2), pointing palmar distally | 20 patients' healthy forearms, CT, neutral rotation | `velasquezgarcia2026` (abstract) |
| Same, 2-D AP / lateral views | 4.5 ± 2.3° / −0.1 ± 2.5° | as above | `velasquezgarcia2026` (abstract) |
| Neck-shaft angle | 166.75 ± 3° (circular heads), 168.62 ± 3.2° (elliptical), i.e. 11.4–13.3° off straight | 96 radii | `captier2002` (abstract) |
| Same | 167.8° (160.5–178), at 58.6° supination | 40 macerated radii, image intensifier | `koslowsky2007neck` (abstract) |
| Inclinations of the head on its neck | 2.50 ± 0.41° and 9.50 ± 0.52° (planes not given in the abstract); combined 9.8° if the planes are perpendicular (computed here) | `swieszkowski2001` | (abstract) |
| Rim heights above the head-neck junction line | medial 10.98 ± 1.23, lateral 8.46 ± 0.90 mm: a 6.6° tilt of the rim line (computed here) | `luenam2021` | (full) |
| Same, dry bones | medial 9.1 ± 1.3, lateral 7.6 ± 0.9 mm: 4.2° (computed here) | `kadel2020` | (full) |

**Atlas, seated (computed here, `r15_dish_axis.py`).** Slices are cut perpendicular to the seated forearm axis, with circles fitted to the points where mesh edges cross each slice. The windows are chosen from the printed slice radii: neck 14–22 mm and shaft 40–100 mm below the radius's proximal tip.

| Quantity | Atlas | Published |
|---|---|---|
| Capitellum centre off the forearm axis | 3.26 mm (2.09 posterior, 2.50 lateral) | not measured directly. The forearm and flexion axes pass about 4 mm apart (`veeger1997`, 1 specimen, abstract), and the capitellum centre lies on the flexion axis, so the forearm axis misses it by at least that |
| Fitted dish axis to forearm axis | 16.0° (10.4° posterior, 12.4° lateral) | see the composite below |
| Neck axis to forearm axis | 8.3° (7.8° posterior, 2.8° medial); 8.1–9.2° over three windows | 5.1 ± 2.2°, palmar distally = dorsal proximally |
| Neck-shaft angle | 15.7° (164.3° as printed in the papers) | 11.4–13.3° (`captier2002`); 12.2° (`koslowsky2007neck`) |
| Dish axis to neck axis | 15.2° (14.2–15.7° over the windows) | 9.8° (`swieszkowski2001`); 4.2–6.6° (rim-line proxies) |
| Neck line at the capitellum's depth | 0.41 mm posterior and 3.59 mm medial of the capitellum centre | sagittal offset of the proximal radius's axis: 2.4 mm (IQR 1.5–3.2) posterior (`geyer2025`) or 0.7 ± 1.2 mm (`vieider2026`, same method and group, unexplained difference) in extension–supination |

Notes:
- **Direction.** The sign of the published head-on-neck tilt is inferred **(judgement)**: the medial (ulnar) rim stands higher, so the dish faces lateral. That is the direction the fitted tilt has.
- **Comparison.** On the published angles alone the dish would be 9.8–12.2° off the forearm axis. The atlas needs 16.0°, because its capitellum centre is 3.26 mm off the forearm axis.
- **Why the radius sits medial (judgement).** The native head bears on the lateral ridge of the trochlea and the groove between it and the capitellum as well as on the capitellum (`bachman2015`, abstract). That is anatomical evidence that the radial neck line passes medial of the capitellum centre. No study read gives the size of that offset in the coronal plane.

## 2. Replacing the constructed tilt (computed here)

**The sensitivity.** The fitted dish sits concentric with the capitellum, 0.47 mm apart (12.3 against 11.42 mm plus 0.41 mm clearance). The dish was rotated about its deepest point and the bearing point recomputed. The bearing angle is measured from the dish's middle; the rim is at 39.7°.

| Axis error | 0° | 1° | 2° | 3° | 5° | 8° | 16° (forearm axis) |
|---|---|---|---|---|---|---|---|
| Bearing angle | 0.0° | 23.5° | 40.7° | 51.7° | 63.3° | 70.3° | 74.1° |

**Candidates from published angles.** Components on the forearm axis:

| Candidate | From forearm axis | From fitted axis | Bearing |
|---|---|---|---|
| Forearm axis (no tilt) | 0.0° | 16.0° | 74.1° |
| Published neck (5.1° dorsal) | 5.1° | 13.3° | 73.8° |
| Published neck + head 9.5° lateral, 2.5° dorsal | 12.1° | 3.9° | 58.3° |
| Published neck + head 9.5° lateral, 2.5° palmar | 9.8° | 8.1° | 70.5° |
| Atlas neck + head 9.5° lateral, 2.5° dorsal | 12.2° | 5.5° | 65.0° |

**Forearm rotation** about the seated axis, with the radius moving in no other way:

| Turn from the seated pose | ±5° | ±10° | ±20° | ±45° | ±90° |
|---|---|---|---|---|---|
| Bearing angle | 30.8° | 49.4° | 65.0° | 73.5° | 73.1° |
| Sideways offset of the centres | 0.28 mm | 0.57 mm | 1.13 mm | 2.48 mm | 4.52 mm |

**Tilt a centred dish needs**, against the capitellum centre's distance d from the forearm axis: sin(tilt) = d / 11.83 mm.

| d | 0.5 mm | 1.0 mm | 2.0 mm | 2.4 mm | 3.26 mm | 4.0 mm |
|---|---|---|---|---|---|---|
| Tilt | 2.4° | 4.9° | 9.7° | 11.7° | 16.0° | 19.8° |

**What this means (judgement).**
- **No sourced constant can do the job.** The dish's orientation cannot be a sourced constant that keeps bearing central. The sources scatter (SD 2.2° on the neck alone) by more than the 2° that sends the bearing point to the rim.
- **Relabel the 16°.** The fitted 16° is a seating rule, as the ulna's seating is: "the dish faces the capitellum's centre in the seated pose". The specification should call it *derived* (a fit to the bones), not *constructed*. It should carry the published comparison as a check: neck 8.3° against 5.1 ± 2.2°, and dish on neck 15.2° against 4–10°. Both exceed the published values, in the right direction.
- **The deeper fault is rotation.** A rigid dish centred in supination rim-loads after 10° of pronation. In vivo the head moves on the capitellum by about 1.7 mm in the sagittal plane from supination to pronation (`geyer2025`: 2.4 against 0.7 mm, medians). The joint is also most congruent in pronation, not supination. The atlas pose, and with it the seat, is fitted in the least congruent position.

## 3. How the dish meets the capitellum through flexion and rotation (finding 2)

| Observation | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Contact location in vivo | central depression of the dish at all angles; at 135° the anterior rim | 3 healthy elbows, MRI in 6 flexion positions | `goto2004` (abstract; R14m) |
| Sagittal offset, axis of the proximal radius to capitellum centre (+ = radius dorsal) | extension/supination 2.4 (1.5–3.2); extension/pronation 0.7 (0.3–1.4); 30°/supination 2.5 (1.8–3.3); 30°/pronation 0.9 (0.1–1.4) mm, medians (IQR) | 20 healthy adults (10 M, 10 F; 28.5 y, IQR 27–31), 40 elbows, 3-D MRI, goniometer-held positions, unloaded | `geyer2025` (full; Table 1, normal group) |
| Same measure ("posterior radial head translation") | 0.7 ± 1.2 mm, extension/supination | 40 healthy control elbows (50 % M; 31.3 ± 7.0 y), MRI | `vieider2026` (full) |
| Radiocapitellar congruence with rotation and flexion | increases in pronation (p < .001); no change between 0° and 30° | as `geyer2025` | `geyer2025` (full) |
| Radiocapitellar contact area with rotation | 81.6 ± 9.7 mm² pronation against 67.5 ± 6.8 supination (SE) | 8 cadavers, 100 N, Tekscan | `smithson2021` (full; registry) |
| Same | area larger and pressure lower in pronation; force unchanged | 10 cadavers, 160 N, cyclic rotation | `hwang2018` (abstract; registry) |
| Contact area, tendon-loaded | 39–60 mm² over 0/45/90° × pronation/neutral/supination | 10 limbs, 72 y | `jo2021` (full; registry) |
| Native contact pattern | native head bears on the capitellum, the lateral trochlear ridge and the groove between | 10 cadavers, thin-film sensors, neutral, extension | `bachman2015` (abstract) |
| Contact location by casting | no difference between native and implants (numbers not in abstract) | 8 cadavers, 90°, pronation/neutral/supination, tendon-loaded | `shannon2015` (abstract) |
| Inter-surface distance maps through rotation | more congruent in active than passive rotation | 7 cadavers, CT registration | `lalone2017` (abstract) |
| Ulna and radius in rotation | ulna translates 3.9 ± 1.5 mm dorsally; axis through the radial head, between its kinematic centre and the proximal radioulnar joint | in vivo | `matsuki2010`, `tay2010` (abstracts; registry) |

**Reading (judgement).**
- **Flexion** does not change the radiocapitellar fit, either in vivo (`geyer2025`) or in the model. The capitellum is a sphere on the flexion axis, so a dish centred on it stays centred through flexion.
- **Rotation** does change the fit. The head moves dorsally in supination by about 1.7 mm, and contact grows in pronation.
- **The model** has the radius turning rigidly about an axis 3.26 mm from the capitellum centre. It therefore reproduces neither the measured translation nor a centred contact.
- **No contact maps.** No full-text, per-region contact map of the native dish over rotation was found. `shannon2015` and `lalone2017` hold them; see the access list.

## 4. The humeroulnar incongruity (finding 3)

### 4.1 Measurements

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Joint space at 10 N, divided cartilage (group a, 8 specimens) | front and back < 0.3 mm everywhere; depth of the notch 1.0 mm centre, 2.3 medial, 2.6 lateral | 15 specimens (8 F, 7 M; 60–93, mean 78 y), formalin 3.7 % for 6 months, radius and soft tissues removed, 90° flexion, load through the notch's centre; polyether casts at 10/40/160/640 N; 50 points, ten 0.3 mm classes | `eckstein1993` (full) |
| Same at 640 N, group a | contact merged in the centre; space left 1.4 mm medially, 0.9 laterally; reduction 1 mm medially and centrally, 1.7 mm laterally | as above | `eckstein1993` (full) |
| Group b (medial division only, 4) | lateral depth < 0.3 mm (≤ 0.4), up to 3 mm laterally; 640 N: up to 2.3 mm left medially | as above | `eckstein1993` (full) |
| Group c (continuous cartilage, 3) | depth 0.5 mm centre, 1 mm laterally, 2.7 mm medially; 640 N: medial 1.7 mm remains | as above | `eckstein1993` (full) |
| Reproducibility | 82.7 % of 250 points in the same class over six casts; 8.9 % differ by more than 0.3 mm | one specimen, 40 N | `eckstein1993` (full) |
| Contact area against load | about 10 % of the notch at 10 N to 73 % at 1280 N (group A, divided); 9 % to 64 % (group B, continuous) | 16 right elbows (8 M, 8 F; 78.3 y, 60–90), formalin, 90°, 10–1280 N in 8 steps, polyether casts, aluminium foil, image analysis | `eckstein1994` (full) |
| Contact location, group A | at 80 N most often in segments 30–80° and 130–170° (0° = coronoid tip, 180° = olecranon tip); at 1280 N from 20° to 180° in every specimen | as above | `eckstein1994` (full) |
| Contact location, group B | at 80 N continuous between 50° and 130°, 30–150° at 1280 N | as above | `eckstein1994` (full) |
| One notch, 20 N | total surface 1090 ± 24.6 mm²; contact 159 ± 9.5 mm² (14.6 %); CV < 6 % | six casts of one ulna | `eckstein1994` (full; Table I) |
| Subchondral density | bicentric, centre up to 200–300 HU below the two maxima | CT osteoabsorptiometry | `eckstein1994`, `eckstein1993` (full) |
| Load and flexion (25 / 500 N, 30–120°) | 0.3–2.8 mm in the depth at 25 N; reduced at 500 N; dorsal area smallest at 30°, ventral at 120° | 6 fresh specimens | `eckstein1995a` (abstract; R14m) |
| Finite element against experiment | rim > 2 MPa, depth < 0.5 MPa at 90° | 2-D FE and Fuji film | `merz1997` (abstract; registry) |
| In vivo "ulnohumeral incongruence" (MRI, unloaded, healthy) | sagittal 1.3–1.5 mm, coronal 0.9, axial 0.6–0.9 mm (medians) | `geyer2025` (normal group) | `geyer2025` (full) |
| Same | 2.2 ± 0.7 mm (mean of four measurements) | 40 control elbows | `vieider2026` (full) |

Caveats:
- **Specimens.** Both Eckstein series used formalin-fixed specimens from older donors, with the cast held for about 10 minutes, so the load was creeping. Eckstein argues that shrinkage and youth would make the true incongruity larger, not smaller.
- **Load case.** The load was set to pass through the notch's centre at 90° flexion with the radius removed. It is a notch-only test, not a whole-elbow one.
- **MRI measures.** The in vivo MRI "incongruence" values are distances between circles drawn on the images (`geyer2025` method, after Hackl). They are not Eckstein's cast thickness and cannot be used as the gap.

### 4.2 A notch with the measured gap on the model's foundation (derived; computed here, `r15_incongruity.py`)

**Gap (constructed shape, measured magnitudes):**

g(θ, s) = min(0.3 ((θ − 55°)/25°)², 0.3 ((θ − 150°)/20°)², 1.0 mm) · (1 + 1.45 (2s/w)²)

- θ is the angle along the notch, from 0° at the coronoid tip to 180° at the olecranon tip.
- s is the position across the notch, of width w.
- The gap is zero at the middles of the 80 N contact sectors and 0.3 mm at their edges. It is capped at the centre's 1.0 mm, and the edges reach 2.45 mm, the mean of 2.3 and 2.6.

**Geometry and mechanics:**
- A 180° arc of radius 11 mm (chosen), 20.5 mm wide, which is the notch face of `cartilage-build-report.md` (710 mm²).
- The foundation's confined modulus is 12.86 MPa over 1.87 mm. The load is along the bisector, and the tangential force is balanced.

| Load | Approach | Contact | θ span | Centre touches | Peak / centre pressure |
|---|---|---|---|---|---|
| 10 N | 46 µm | 13.7 % (98 mm²) | 47–156° | no | 0.23 / 0 MPa |
| 80 N | 183 µm | 27.1 % (193 mm²) | 41–160° | no | 0.94 / 0 |
| 160 N | 288 µm | 34.0 % | 38–163° | no | 1.50 / 0 |
| 640 N | 705 µm | 52.2 % (370 mm²) | 31–167° | no | 3.86 / 0 |
| 1280 N | 1100 µm | 65.3 % (464 mm²) | 26–169° | yes (from about 1070 N) | 6.25 / 0.80 |
| Same notch congruent, 640 N | 262 µm | 100 % | — | yes | 1.80 / 1.77 |

**Against Eckstein:**
- Contact is about 10 % at 10 N and 64–73 % at 1280 N. The centre is separate at 80 N and merged by 640 N (1993) or 1280 N (1994). The model's 1070 N sits between those two.
- Peak against centre pressure has the bicentric pattern of `merz1997`.

**(judgement)** The agreement is closer than the method deserves. It rests on a 2-D strip and a gap shape we drew, and Eckstein's specimens were fixed. But it shows that the model's present cartilage stiffness and the measured incongruity are consistent. The incongruity therefore needs no stiffer or softer cartilage to behave as measured.

## 5. Load sharing between the two joints (finding 4)

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Radiocapitellar share | 57.8 ± 4.6 % (SE); no significant effect of 0–90° flexion or ±45° rotation | 8 fresh-frozen limbs (4 M, 4 F; 53 ± 15 y), 100 N through the hand (wrist at 90°), Tekscan in both joints | `smithson2021` (full; registry) |
| Same, up to 1000 N | 57.2 ± 18.2 % at 1000 N; contact incomplete below about 400 N; two specimens without radiocapitellar contact up to 300 and 400 N | 8 elbows (4 donors, 78 y), Tekscan, FE | `kahmann2023` (full; registry) |
| Radiocapitellar force of 100 N | 38.4–74.9 N; most at 30°; more in pronation | 6 elbows, 78 y, load cell | `asik2022` (full; registry) |
| Force transmission through the head | greatest at 0–30°, falling with flexion; greater in pronation | 3 specimens, simulated active motion | `morrey1988` (abstract; registry) |
| Force with rotation | no difference (P = .35); area larger in pronation | 10 limbs, 160 N | `hwang2018` (abstract; registry) |
| Share, intact, supinated | 48.9–53.8 % over intact and partial-resection states | 10 specimens, 100 N, 0/45/90° | `france2024` (abstract; in the CSV) |
| Valgus alignment against varus | valgus: head in contact from the start, radius carries most of the wrist force (proximal ulna 11.8 %). Varus: no radiocapitellar contact; proximal ulna 93 % | 10 forearms, 134 N at the metacarpals | `markolf1998` (abstract; registry) |
| Initial gap, varus | 1.97–2.0 mm, closed by 89 N; 1.1 mm proximal shift to contact | 20 forearms | `shepard2001jbjs`, `shepard2001jor`, `markolf2000` (abstracts; CSV) |
| Classical pressure study | not read; the source later studies compare against | cadaver | `halls1964` (not read; DOI 10.1002/ar.1091500305) |

**Reading (judgement).**
1. **Mean share.** Measured means agree on about 50–60 %, but between specimens the share runs 39–75 %. Below about 400 N, contact can be absent in individual specimens.
2. **Alignment sets the share.** Coronal alignment decides whether the radial head touches at all. A 1–2 mm gap closes after about 90 N in varus alignment.
   - The model's share test holds every turn, valgus included.
   - The model's forearm is one rigid body with the radius locked to the ulna, so the share is purely a matter of geometry and stiffness.
   - In the cadaver tests the forearm was loaded through the hand, with valgus free, and the radius free to shift on the ulna (interosseous membrane, proximal and distal radioulnar joints).
3. **What incongruity will do.** It makes the ulnohumeral joint softer at low load: 193 mm² at 80 N on 710 mm², against the whole face for a congruent notch.
   - Under axial load in extension the reaction falls on the coronoid sector, about 30° of the arc, which Eckstein's maps show in contact at 80 N.
   - **(judgement)** So incongruity will raise the radial share less than its effect on the notch's area suggests. The size of that rise can be found only by running the model. That is test T4.

## 6. Recommendations: values and tests

### 6.1 Values

| Item | Value | Label |
|---|---|---|
| Dish curvature | 12.3 mm (keep) | `griswold2023`, full |
| Dish depth | 2.0 mm at the cartilage (1.7–2.4), measured from the line of the medial and lateral rims; with a 12.3 mm sphere, rim radius 6.77 mm, half-angle 33.4° | `luenam2021`, full; computed here |
| Dish axis | fitted to face the capitellum centre at the seat (as now). Relabel *derived*, not *constructed*; print against: neck 5.1 ± 2.2° on the forearm axis, head on neck 4–10° | `velasquezgarcia2026`, `swieszkowski2001` (abstracts), `luenam2021`, `kadel2020` (full) |
| Seat pose for the dish | **(judgement)** fit it at neutral rotation, not the atlas's supination: in vivo the joint is most congruent in pronation | `geyer2025` (full) |
| Radial head play | **derived target**: about 1.7 mm of sagittal travel of the head on the capitellum from supination to pronation, and a proximal shift of about 1.1 mm under axial load before radiocapitellar contact (varus case) | `geyer2025` (full); `markolf2000` (abstract, lead) |
| Notch incongruity | the g(θ, s) of section 4.2 on the notch's mate surface: 0 at the contact-sector middles (θ ≈ 55° and 150° of the coronoid–olecranon arc), 0.3 mm at their edges, 1.0 mm (0.5 with continuous cartilage) in the depth, 2.3–2.7 mm at its medial and lateral edges | `eckstein1993`, `eckstein1994` (full); shape constructed |

### 6.2 Tests

- **T1. Dish bearing at the seat.**
  - Unloaded, then at 100 N axial: the bearing point of the capitellum within 20° of the dish's middle.
  - The dish axis reported on the neck axis and on the forearm axis.
  - Band for information: 9.8–12.2° from the forearm axis (published composite); the atlas is expected above it.
- **T2. Rotation sweep** at 30° and 90° flexion, with 100 N at pronation, neutral and supination:
  - bearing point, radiocapitellar area and force;
  - expected: area larger in pronation (81.6 against 67.5 mm², `smithson2021`), force not significantly different (`hwang2018`);
  - the present rigid radius is expected to fail (rim loading beyond ±10°).
- **T3. Notch incongruity** (only with the incongruity on). Eckstein's own test: 90° flexion, radius removed, load through the notch's centre.
  - Contact fraction 5–20 % at 10 N.
  - Bicentric at 80 N, with nothing in contact between 90° and 120° of the arc.
  - Contact areas merged at some load between 160 and 1280 N.
  - Contact fraction 55–80 % at 1280 N.
  - Centre pressure below a quarter of peak at 160–640 N (`merz1997`, lead).
- **T4. Radial share with free alignment.** As `contact_area_and_radial_share…`, but with valgus–varus free (or the measured 0–5° valgus prescribed and reported), at 0/30/60/90° and three rotations.
  - Band: 50–60 % in the mean; 39–75 % accepted per condition (`smithson2021`, `kahmann2023`, `asik2022`).
  - Report it with and without incongruity.
- **T5. Sagittal radiocapitellar offset** (only once the radius has play): unloaded, extension, 2.4 mm (IQR 1.5–3.2) in supination and 0.7 mm (0.3–1.4) in pronation (`geyer2025`), measured as the paper does it.
- **T6. Ulnohumeral contact area at 100 N,** with incongruity: 77 ± 33 mm² (`smithson2021`), already in the suite.

### 6.3 CSV rows proposed

For `reference/measurements/i_elbow_joint_space_and_load_share.csv` (same columns):

```
humeroulnar joint,joint space width at 10 N: ventral and dorsal parts; depth centre; depth medial edge; depth lateral edge (group a: divided cartilage),<0.3; 1.0; 2.3; 2.6,mm,group means,<0.0003; 0.0010; 0.0023; 0.0026,,m,90,8,"8 of 15 dissecting-room specimens (15: 8 F 7 M; 60-93 y, mean 78), formalin 3.7 % 6 months","polyether casts of the joint cavity, radius and soft tissues resected, load through the notch centre at 90 deg; thickness at 50 points, ten 0.3 mm classes",Results p.450-452; Fig. 3,eckstein1993,full,"640 N: contact merged centrally; 1.4 mm medial and 0.9 mm lateral remain; group c (continuous, n = 3): 0.5 centre, 1.0 lateral, 2.7 medial at 10 N"
humeroulnar joint,contact area as share of the notch at 10 N; at 1280 N (group A divided; group B continuous),10; 73 | 9; 64,%,group means read from text,0.10; 0.73 | 0.09; 0.64,,1,90,8 + 8,"16 right elbows (8 M 8 F; 78.3 y, 60-90), formalin","polyether casts at 10-1280 N, contact traced on foil, image analysis",Results p.649-650; Fig. 5,eckstein1994,full,"group A at 80 N contact in segments 30-80 and 130-170 deg (0 = coronoid tip, 180 = olecranon tip); 1280 N 20-180 deg; one notch at 20 N: surface 1090 +/- 24.6 mm2, contact 159 +/- 9.5 mm2"
radiocapitellar joint,"sagittal offset of the proximal radial axis from the capitellum centre, unloaded: extension-supination; extension-pronation; 30 deg-supination; 30 deg-pronation",2.4; 0.7; 2.5; 0.9,mm,"IQR 1.5-3.2; 0.3-1.4; 1.8-3.3; 0.1-1.4",0.0024; 0.0007; 0.0025; 0.0009,,m,0; 0; 30; 30,40 elbows,"20 healthy adults (10 M 10 F; median 28.5 y, IQR 27-31), Beighton < 5","3-D PD MRI, goniometer-held positions, two raters; method of Hackl et al.",Table 1 (normal group),geyer2025,full,"positive = radius dorsal of the capitellum centre; congruence increased in pronation (P < .001), not with flexion; ulnohumeral sagittal 1.3-1.5, coronal 0.9, axial 0.6-0.9 mm"
radiocapitellar joint,posterior radial head translation (capitellum centre to radial shaft axis); humeroulnar incongruence (mean of 4),0.7; 2.2,mm,SD 1.2; SD 0.7,0.0007; 0.0022,,m,0,40 elbows,"healthy controls (50 % M; 31.3 +/- 7.0 y)","MRI, extension and supination, 3 blinded raters",Table 1,vieider2026,full,"differs from geyer2025 (same group and method, 2.4 mm median) without explanation"
```

For a new `reference/measurements/i_elbow_radial_head_geometry.csv` (same columns):

```
radial head,neck axis to forearm rotation axis (3-D),5.1,deg,SD 2.2 (95 % CI 4.1-6.2),0.089,0.038,rad,,20,healthy forearms (patients),"CT 3-D bone models, neutral rotation",Abstract,velasquezgarcia2026,abstract,"palmar distally; 2-D AP 4.5 +/- 2.3, lateral -0.1 +/- 2.5"
radial head,neck-shaft angle (circular; elliptical heads),166.75; 168.62,deg,SD 3; SD 3.2,2.910; 2.943,,rad,,96,radii,27 measurements per radius,Abstract,captier2002,abstract,57 % elliptical (max - min > 1 mm)
radial head,neck-shaft angle,167.8,deg,range 160.5-178,2.929,,rad,,40,macerated proximal radii,"image intensifier at 58.6 deg supination",Abstract,koslowsky2007neck,abstract,neck length 13.3 mm (8-20)
radial head,inclinations of the head on its neck (two planes); shift of the head on its neck,2.50; 9.50; 1.71,deg; deg; mm,SD 0.41; 0.52; 0.35,0.0436; 0.1658; 0.00171,,rad; rad; m,,17,"proximal radii, fresh male cadavers (50 y, 40-70)",coordinate measuring machine + CAD,Abstract,swieszkowski2001,abstract,"max diameter 23.36 +/- 1.14, height 10.14 +/- 1.38, dish depth 1.92 +/- 0.32, largest concave radius 20.27 +/- 4.61 mm"
radial head,rim height above the head-neck junction: medial; lateral; dish depth (CT arthrography); dish depth (CT),10.98; 8.46; 2.03; 1.63,mm,SD 1.23; 0.90; 0.20; 0.19,0.01098; 0.00846; 0.00203; 0.00163,,m,,8,"8 elbows of 7 formalin cadavers (4 M 3 F; 83 y, 79-94)","CT arthrography (reference), CT and a cartilage-reproducing reconstruction",Table 1,luenam2021,full,rim-line tilt 6.6 deg (computed here); coronal / sagittal diameter 21.85 / 22.39 mm
radial head,height medial; lateral; superior facet depth,9.1; 7.6; 1.9,mm,SD 1.3; 0.9; 0.4,0.0091; 0.0076; 0.0019,,m,,44 (abstract 68),"Nepalese dry radii, sex and age not given",digital caliper,Table 1,kadel2020,full,"text prints depth 0.19 mm, table 0.19 cm; rim-line tilt 4.2 deg (computed here)"
radial head (atlas seated),neck axis to forearm axis; neck-shaft angle; dish axis to neck axis; capitellum centre off forearm axis,8.3; 15.7; 15.2; 3.26,deg; deg; deg; mm,windows 8.1-9.2; ; 14.2-15.7; ,0.145; 0.274; 0.266; 0.00326,,rad; rad; rad; m,0 (atlas supinated),1,BodyParts3D 4.0,"computed here, tools/research/r15/r15_dish_axis.py",r15 section 1.3,bodyparts3d-2009,full,"capitellum centre 2.09 mm posterior and 2.50 mm lateral of the forearm axis; 3.59 mm lateral of the neck line"
```

## 7. Book, labs, proofs

### Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| "A socket deeper than its ball" | Concave incongruity: contact begins at the margins and spreads inward with load, lowering peak pressure (Eckstein's casts as the evidence; the foundation calculation as the explanation) | elastic foundation and the cartilage layers; contact pressure |
| "Two joints, one forearm" | Load sharing between the radiocapitellar and ulnohumeral joints is statically indeterminate: it is set by gaps, alignment and compliances, not by either joint alone; the varus case where the head does not touch | rigid bodies in contact; springs in parallel |
| "Why the dish cannot be fixed by an angle" | Near-congruent spheres: the bearing point's sensitivity to small misalignment (0.47 mm of separation turns 2° into the rim); why a real radius must move a little in its ring ligament | sphere contact; the seated elbow |

### Proposed labs

1. **Incongruity slider.**
   - The reader drags the central gap (0 to 1.5 mm) and the load (10 to 1280 N) on the notch arc of section 4.2, and sees the pressure along the arc, the contact fraction and the peak.
   - Eckstein's 10 % / 73 % points are marked.
   - Compute: 360 × 41 points, a 2-D Newton step, under 50 ms per frame in WASM.
2. **Dish and capitellum.**
   - Two spheres, 12.3 and 11.42 mm. The reader tilts the dish (0 to 20°) and turns the forearm (−90° to +90°), and the bearing point and the rim are drawn.
   - It shows the 2° sensitivity and the loss of centring in rotation.
   - Compute: closed-form geometry, trivial.
3. **Load share.**
   - A rigid forearm on two foundations (dish and notch), with sliders for valgus, initial radiocapitellar gap and incongruity.
   - Readout: radial share against load, with the 50–60 % band and Markolf's varus case.
   - Compute: a few hundred contact points, milliseconds.

### Proposed Lean statements

- **Can be proved.**
  - Concave incongruity: if g ≥ 0 on the arc, g = 0 at two points, and g > 0 between them, then for a small enough approach the contact set is two disjoint arcs. More precisely: for each approach δ below min g on the middle sub-arc, the middle point is not in contact. This is monotone in δ.
  - For nested spheres of radii R > r with centre offset e and lateral misalignment δ, the bearing angle is atan(δ/e) exactly, so it is unbounded in δ/e. This is the statement behind section 2.
  - For two linear springs in parallel with gaps g₁, g₂, the share of each against total load is piecewise linear and continuous. It is zero for the gapped spring until the load reaches k₁(g₂ − g₁) or the reverse. This is the Markolf varus case.
- **Must be tested, not proved.**
  - The contact fractions against Eckstein (T3), the share bands (T4), and the rotation sweep (T2, T5). These depend on measured geometry and the solver.

## Open questions for the owner

1. **Relabel the tilt?** Relabel the 16° as a *derived* seating rule with the published comparison printed. The alternative is to pursue a sourced constant, which section 2 shows cannot keep the bearing central.
2. **Seat pose.** Seat the dish at neutral rotation rather than the atlas's supination? This is a change to `elbow-seated.json`, for the next joint round.
3. **Radial head play.** Should the radius get a few millimetres of compliant play at the proximal radioulnar joint (annular ligament)? Without it, rotation rim-loads the dish. It is a new degree of freedom and needs the annular ligament's stiffness (R14l territory).
4. **Incongruity on by default.** Turn the measured incongruity on as a toggle, with T3 as its acceptance test?
5. **Share test.** Free the valgus coordinate in the share test, as the cadaver experiments did?

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `eckstein1993` (proposed in R14m; now full) | Eckstein F, Löhe F, Schulte E, Müller-Gerbl M, Milz S, Putz R (1993). Physiological incongruity of the humero-ulnar joint: a functional principle of optimized stress distribution acting upon articulating surfaces? Anat Embryol 188:449–455 | 10.1007/BF00190139; author copy https://epub.ub.uni-muenchen.de/7856/ | © Springer-Verlag 1993; open-access repository copy, no licence stated | full |
| `eckstein1994` (new) | Eckstein F, Löhe F, Müller-Gerbl M, Steinlechner M, Putz R (1994). Stress distribution in the trochlear notch: a model of bicentric load transmission through joints. J Bone Joint Surg Br 76-B(4):647–653 | https://epub.ub.uni-muenchen.de/7939/ (DOI not printed) | © British Editorial Society of Bone and Joint Surgery 1994; repository copy, no licence stated | full |
| `geyer2025` (new) | Geyer S, Hinz M, Kadantsev P, Lappen S, Winkler PW, Neumann J, Schwaiger BJ, Siebenlist S (2025). Joint position and general hypermobility affect elbow joint congruence on magnetic resonance imaging: a prospective cohort study. Am J Sports Med 53:1469–1476 | 10.1177/03635465251330152; PMC12044199 | CC BY 4.0 (PMC XML licence statement) | full |
| `vieider2026` (new) | Vieider RP, Siebenlist S, Marka AW, Muench LN, Lacheta L, Rudolph F, Geyer S, Kadantsev P (2026). Lateral radial head offset can be associated with chronic epicondylopathia humeri radialis: a new radiological parameter. Knee Surg Sports Traumatol Arthrosc 34:2545–2552 | 10.1002/ksa.70410; PMC13327416 | CC BY | full |
| `luenam2021` (new) | Luenam S, Bantuchai T, Kosiyatrakul A, Chanpoo M, Phakdeewisetkul K, et al. (2021). Precision of computed tomography and cartilage-reproducing image reconstruction method in generating digital model for potential use in 3D printing of patient-specific radial head prosthesis: a human cadaver study. 3D Print Med 7:3 | 10.1186/s41205-021-00093-w; PMC7842042 | CC BY 4.0 | full |
| `kadel2020` (new) | Kadel M, Thapa TP (2020). Study of the head of human dry radii in a medical college of Nepal: a descriptive cross-sectional study. JNMA J Nepal Med Assoc 58:141–143 | PMC7580317 | CC BY | full |
| `deschrijver2019` (new) | Deschrijver M, Lamquet S, Planckaert G, Vermue H, De Wilde L, Van Tongel A (2019/2020). Positioning of longest axis of the radial head in neutral forearm rotation. Shoulder Elbow 12(5):362–367 | 10.1177/1758573219831285; PMC7545526 | © BESS; no open licence | full |
| `velasquezgarcia2026` (new) | Velasquez Garcia AR, Wentworth AJ, Nishikawa H, O'Driscoll SW (2026). Three-dimensional orientation of the radial neck axis angulation: implications for radial head replacement. J Hand Surg Am 51:12.e1–12.e11 | 10.1016/j.jhsa.2025.03.023 | closed | abstract |
| `captier2002` (new) | Captier G, Canovas F, Mercier N, Thomas E, Bonnel F (2002). Biometry of the radial head: biomechanical implications in pronation and supination. Surg Radiol Anat 24:295–301 | 10.1007/s00276-002-0059-9 | closed | abstract |
| `koslowsky2007neck` (new) | Koslowsky TC, Beyer F, Germund I, Mader K, Jergas M, Koebke J (2007). Morphometric parameters of the radial neck: an anatomical study. Surg Radiol Anat 29:279–284 | 10.1007/s00276-007-0206-4 | closed | abstract |
| `koslowsky2007head` (new) | Koslowsky TC, Germund I, Beyer F, Mader K, Krieglstein CF, Koebke J (2007). Morphometric parameters of the radial head: an anatomical study. Surg Radiol Anat 29:225–230 | 10.1007/s00276-007-0197-1 | closed | abstract |
| `swieszkowski2001` (new) | Swieszkowski W, Skalski K, Pomianowski S, Kedzior K (2001). The anatomic features of the radial head and their implication for prosthesis design. Clin Biomech 16:880–887 | 10.1016/S0268-0033(01)00075-4 | closed | abstract |
| `puchwein2013` (new) | Puchwein P, Heidari N, Dorr K, Struger L, Pichler W (2013). Computer-aided analysis of radial head morphometry. Orthopedics 36:e51–e57 | 10.3928/01477447-20121217-18 | closed | abstract |
| `mahaisavariya2004` (new) | Mahaisavariya B, Saekee B, Sitthiseripratip K, Oris P, Tongdee T, Bohez EL, Vander Sloten J (2004). Morphology of the radial head: a reverse engineering based evaluation using three-dimensional anatomical data of radial bone. Proc Inst Mech Eng H 218:79–84 | 10.1243/095441104322807785 | closed | abstract |
| `ampadiotaki2026` (new) | Ampadiotaki MM, Antonopoulos I, Pechlivanidou E, et al. (2026). Anatomy and morphometrics of the radial head: an anthropometric study on dried cadaveric radiae. J Shoulder Elbow Surg 35:e110–e116 | 10.1016/j.jse.2025.03.026 | closed | abstract |
| `irish2015` (new) | Irish SE, Langohr GD, Willing R, King GJ, Johnson JA (2015). Implications of radial head hemiarthroplasty dish depth on radiocapitellar contact mechanics. J Hand Surg Am 40:723–729 | 10.1016/j.jhsa.2015.01.030 | closed | abstract |
| `bachman2015` (new) | Bachman DR, Thaveepunsan S, Park S, Fitzsimmons JS, An KN, O'Driscoll SW (2015). The effect of prosthetic radial head geometry on the distribution and magnitude of radiocapitellar joint contact pressures. J Hand Surg Am 40:281–288 | 10.1016/j.jhsa.2014.11.005 | closed | abstract |
| `shannon2015` (new) | Shannon HL, Deluce SR, Lalone EA, Willing R, King GJ, Johnson JA (2015). Effect of radial head implant shape on joint contact area and location during static loading. J Hand Surg Am 40:716–722 | 10.1016/j.jhsa.2014.12.017 | closed | abstract |
| `lalone2017` (new) | Lalone EA, Shannon HL, Deluce SR, Giles JW, King GJW, Johnson JA (2017). Effect of radial head implant shape on radiocapitellar joint congruency. J Hand Surg Am 42:476.e1–476.e11 | 10.1016/j.jhsa.2017.03.009 | closed | abstract |
| `vanriet2003` (new) | van Riet RP, Van Glabbeek F, Neale PG, Bortier H, An KN, O'Driscoll SW (2003). The noncircular shape of the radial head. J Hand Surg Am 28:972–978 | 10.1016/S0363-5023(03)00426-X | closed | abstract (no numbers used) |
| `halls1964` (new) | Halls AA, Travill A (1964). Transmission of pressures across the elbow joint. Anat Rec 150:243–247 | 10.1002/ar.1091500305 | closed | not read |
| `eckstein1995a`, `goto2004` (proposed in R14m) | as R14m | as R14m | closed | abstract |
| Existing, cited | `griswold2023`, `miyamura2019`, `smithson2021`, `kahmann2023`, `asik2022`, `jo2021`, `hwang2018`, `morrey1988`, `markolf1998`, `merz1997`, `eckstein1995`, `king2001`, `tay2010`, `matsuki2010`, `veeger1997`, `bodyparts3d-2009`; CSV-only: `shepard2001jbjs`, `shepard2001jor`, `markolf2000`, `france2024` | registry | as registry | as registry |

The open full texts and the two LMU PDFs were read in the session's scratchpad only and were not copied into the repository. Only numbers were taken from texts that are not open-licensed.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Eckstein F et al. 1995, Morphomechanics of the humero-ulnar joint I, Anat Rec 243:318–326 | 10.1002/ar.1092430306 | Incongruity and contact against flexion angle (30–120°) and load (25/500 N) in fresh specimens: the flexion dependence of the gap g(θ, s) | a library (Wiley) |
| Eckstein F et al. 1993b, Kontaktflächen des menschlichen Humeroulnargelenks …, Ann Anat | (in press in 1993; DOI not found) | Contact areas against load, German | a library |
| Swieszkowski W et al. 2001, Clin Biomech 16:880 | 10.1016/S0268-0033(01)00075-4 | The planes and signs of the 2.5° and 9.5° head inclinations and the 1.71 mm shift: the one direct measurement of dish orientation on the neck | a library (Elsevier) |
| Velasquez Garcia AR et al. 2026, J Hand Surg Am 51:12.e1 | 10.1016/j.jhsa.2025.03.023 | The neck-to-forearm-axis method, subject data and per-subject values | a library |
| King GJ et al. 2001, J Arthroplasty 16:112 | 10.1054/arth.2001.16499 | The direction and definition of the 4.2 mm head offset | a library |
| Shannon HL et al. 2015; Lalone EA et al. 2017 | 10.1016/j.jhsa.2014.12.017; 10.1016/j.jhsa.2017.03.009 | Native radiocapitellar contact location and inter-surface distance maps through rotation (the contact-location test T2) | a library, or the Johnson/King laboratory (Western University) |
| Goto A et al. 2004 | (R14m) | In vivo contact maps of both joints over flexion | a library |
