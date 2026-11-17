# R14m: joint geometry of the elbow, the forearm joints and the shoulder girdle

Research round R14, topic m. Written on 2026-11-17 by one delegated research task, for issues I16 (the atlas forearm bones are not seated on the humerus; owner: "The joint surfaces should match real anatomy") and I21 (the shoulder rhythm, approved for later).

**What was done.**
- Nothing in the repository was built or changed except this file. No code, book, plan, issue, ledger, specification or registry file was edited. No cargo was run.
- It builds on, and does not repeat:
  - `r3-joint-ligament-cartilage.md` and `reference/_staging/joints/` (cartilage thickness, flexion axis, radii, load sharing);
  - `r6-shoulder-girdle.md` (Ludewig, Kolz, Holzbaur rhythm in ISB terms, Seth);
  - `r8-elbow-ligaments-3d.md` and `reference/measurements/i_elbow_*.csv` (cartilage, joint space, load share);
  - `models/arm/elbow-report.md`, `cartilage-build-report.md`, `ligament-solid-report.md`, `p10-shared-interfaces.md`.
- Three new pieces of analysis, all **computed here** in a few lines of Python (numpy) in the session's scratch directory, from files read in place:
  1. The atlas notch and radial head against the fitted humeral surfaces (`models/arm/elbow.json`, atlas meshes FJ3391 ulna and FJ3349 radius), section 1.3.
  2. The atlas flexion axis and carrying angle against measured ones (`landmarks.json`, `elbow.json`), section 1.5.
  3. The Kolz 2021 open data set (CC BY 4.0, Zenodo 10.5281/zenodo.4289456). Its 2.3 MB of pose and landmark files were read out of the 151 MB archive by HTTP range requests, without the CT meshes. The result is a per-degree scapular rhythm for 20 people, section 3.2.

**Labels.** As in `r10a-connective-tissue.md`: `full` (methods and the parts the numbers come from were read), `abstract` (leads, not model inputs), "as quoted", "computed here", **(judgement)**. Existing registry ids are in `code font`. New sources carry a proposed id and are listed in the Sources table.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §3.2, upward rotation + GH elevation against humeral elevation | within 1° in every bin | within 2.1° (largest at 80°) | `tools/research/r14/r14m_kolz_rhythm.py` |
| §3.2, end-to-end upward-rotation slope | −8 → 42° over 14 → 160° (0.34 °/°) | −8.1 → 46.8° over 16.2 → 160.6° (0.38 °/°) | `tools/research/r14/r14m_kolz_rhythm.py` |
| §1.3, seated-notch turn and shift (7.6°, 2.0 mm) | a single answer | not unique: rotation about the trochlear axis is free (7.7°, 2.0 mm in the port; 6.2°, 2.4 mm without it); mean 2.87 and RMS 0.56 mm are unique and reproduce | `tools/research/r14/r14m_notch_dish.py` |
| summary 2, dish "5 to 8 mm from the capitellum's bone" | from bone | measured to the 11.42 mm cartilage sphere, as §1.3 says | `tools/research/r14/r14m_notch_dish.py` |

## Summary

1. **The atlas ulna is displaced, not misshapen.**
   - Its trochlear notch is 1 mm from the trochlea's bone at the olecranon end and 5 mm at the coronoid end. That is a rigid tilt of the whole ulna.
   - A rigid move of 2.0 to 2.5 mm and 6 to 8° makes the space nearly uniform: 2.9 to 3.5 mm from bone, misfit 0.5 to 0.6 mm (computed here, and in `elbow-report.md`).
   - Less the 1.87 mm of published cartilage, a seated atlas notch leaves 1.0 to 1.7 mm between the cartilage surfaces. Cadaver casts at 10 to 25 N find 0 mm at the front and back of the notch, 0.3 to 2.8 mm in its depth, and up to 3 mm at its medial and lateral edges (`eckstein1993`, `eckstein1995a`, abstracts).
   - The real joint is *deliberately incongruent*: the notch is deeper than the trochlea, so contact is at two places, front and back ("bicentric"). The atlas mesh is too coarse (about 2 mm between vertices, 0.5 mm of noise) to show that incongruity. It must be added from measurement, or left out and said so.
   - The present construction (notch and dish built as mates of the humerus) makes the joint congruent everywhere. That explains, by our reading, M-B's peak pressures at a third of `kahmann2023`'s **(judgement)**.
2. **The atlas radial head is both displaced and too flat.**
   - Its dish lies 5 to 8 mm from the capitellum's bone, where the measured cartilage is 1.85 mm and the measured gap 0.2 mm (`lee2016mra`).
   - The dish's own sphere has a radius of about 19 mm. Measured, it is about 12 mm at the cartilage surface (`griswold2023`, n = 83), against a capitellum of 11 to 12 mm (computed here from 16 vertices; rough).
   - Seating the atlas radial head as it is would load its rim only.
3. **Seating the forearm bones moves the radius on the ulna as well.** About 4 to 5 mm of the radial head's gap remains after the ulna is seated. Closing it shortens the radius against the ulna at the wrist too, so ulnar variance (the length of the ulna's head beside the radius at the wrist) must be checked in the same step. Measured: −1.0 mm relaxed (`li2026druj`, abstract).
4. **The atlas elbow has almost no carrying angle.** The carrying angle is the outward angle of the extended forearm against the upper arm.
   - Atlas, frontal plane: 1.3 to 1.6°. Measured: 11 to 13° in men and 15 to 17° in women (`vanroy2005`, `paraskevas2004`, `yilmaz2005`, `zampagni2008`; abstracts).
   - The atlas flexion axis is 90.1° to the humeral shaft. `bottlang2000` measured 86.1 ± 2.5° (full).
   - This is a finding about the atlas humerus and ulna. Seating will not fix it.
5. **The scapular rhythm in the Kolz data** (computed here, lab frame taken as the trunk):
   - **Scapular upward rotation:** 0.38 ± 0.05° per degree of arm elevation, linear from 20° to 160° (fit RMS 3.3°). It is not flat at the side.
   - **Protraction and tilt:** almost constant in the scapular plane (+3° and +2 to +5°).
   - **Glenohumeral joint:** behaves as a ball joint to within 0.4 to 1.1 mm, so the humeral head does not shift measurably on the glenoid.
   - **Composite upward rotation:** 0.32 °/° (range 0.28 to 0.40) **(judgement)**. The lab-frame value is an upper estimate.
6. **Clavicle rhythm.** A fully printed linear set from skin markers (`robertlachaine2013`, full ISB abstract) gives:
   - retraction 0.15 °/°;
   - elevation 0.06 to 0.11 °/°;
   - posterior tilt of the scapula 0.13 °/°.

   Any regression rhythm misses individual angles by 6 to 21° RMS (`xu2016`, now read in full).

## 1. Elbow: congruence, cartilage, joint space, contact and axis

### 1.1 Cartilage thickness, the composite for seating

The tables `i_elbow_cartilage.csv`, `i_elbow_cartilage_thickness_in_vivo.csv` and `_staging/joints/cartilage.csv` already hold the measurements. The composite below is what a seating step should use.

| Surface | Composite mean (mm) | Range across sources (mm) | Basis and why |
|---|---|---|---|
| Trochlea | 0.96 | 0.56–1.26 | `miyamura2019` laser 0.96 ± 0.16 (n = 20, elderly, embalmed; full). Zones: anterior 0.87, inferior 1.08, posterior 0.79. `misir2021` MRI 0.51–0.72 (n = 180, 18–79 y, 1.5 T with 2 mm slices; it reads thinner). `miyake2026`: whole humerus 1.15 by MRI, 1.25 by laser (n = 7). The laser value is the best resolved; MRI at 1.5 T under-reads thin layers **(judgement)** |
| Capitellum | 1.08 | 0.5–1.4 | `miyamura2019` 1.08 ± 0.14 (inferior 1.23, posterior 0.67). `giannicola2017` MRI 1.4 (abstract). `misir2021` 0.5–0.6 |
| Groove between them | 1.27 | 1.04–1.61 | `miyamura2019`, thickest region |
| Trochlear notch, coronoid part | 1.04 | ±0.51 SD | `miyamura2019` |
| Trochlear notch, olecranon part | 0.78 | ±0.30 SD | `miyamura2019` |
| Notch "bare area" (the transverse ridge) | 0.27 | ±0.14 SD | `miyamura2019`. 60 % of ulnae have the ridge separating two facets, 28 % partial, 12 % none (`totlis2019`, n = 273 dry ulnae, abstract). Thicker and continuous in women |
| Radial head dish | 0.77 (0.73 deepest to 0.86 at 75 %) | 0.45–1.06 | `miyamura2019`. `miyake2026` 1.03–1.15 for the whole head |
| Radial head rim | 1.10 | 0.74–1.73 | `miyamura2019`; rim regions 0.76–1.73 (CT, n = 27, abstract) |
| Radial head side (proximal radioulnar joint), proximal to distal | 1.02, 0.71, 0.52, 0.42, 0.28 | 0.14–1.32 | `miyamura2019`. `giannicola2016` in vivo MRI: 1.7 at the articular side of the largest diameter and 0.8 at the ends of the smallest (n = 78, 21–32 y; abstract) |
| Radial notch of the ulna | 0.92 | ±0.67 SD | `miyamura2019` |
| **Combined humeroulnar** | **1.87** | 1.3–2.3 | 0.96 + 0.91 (mean of the two notch parts). As built |
| **Combined humeroradial** | **1.85** | 1.3–2.5 | 1.08 + 0.77. As built |

- **Who is measured.** Every regional map is of old donors: `miyamura2019` used embalmed elbows from people over 80. Young, healthy in-vivo thickness is measured only by MRI, which does not resolve 1 mm well.
- **Personalisation (later).** Use `misir2021`'s age and sex data, which are in its full text and not yet tabulated here. This is a lead for the data round.
- **A map, not a constant.** A thickness map for the layers, rather than one value per surface, can be built from these zones. The values interpolate over the zones `miyamura2019` defines (anterior, inferior and posterior thirds of each surface) **(judgement)**.

### 1.2 Joint space and congruence: what the real elbow looks like

| Quantity | Value | Conditions | Source (read) |
|---|---|---|---|
| Humeroulnar joint space at 10 N | Front and back of the notch: narrow (cast thickness near 0). Centre of the notch: 0.5–1 mm. Medial and lateral edges of the depth: up to 3 mm | 15 cadaver elbows, 60–93 y, polyether casts at 10, 40, 160 and 640 N, 50 points per notch | `eckstein1993` (abstract) |
| Same, at 640 N | Incongruity "disappeared almost completely" | as above | `eckstein1993` (abstract) |
| Continuous cartilage against a divided notch | Continuous surfaces are less incongruent | as above | `eckstein1993` (abstract) |
| Humeroulnar joint space at 25 N | Contact front and back; 0.3–2.8 mm in the depth of the notch | 6 fresh cadavers, 30/60/90/120°, simulated resisted extension | `eckstein1995a` (abstract) |
| Same, at 500 N | Space "considerably reduced"; contact areas spread into the depth | as above | `eckstein1995a` (abstract) |
| Contact areas with flexion | Dorsal area smaller at 30°, ventral smaller at 120°; their ratio falls from 30° to 120° (p < 0.01) | as above | `eckstein1995a` (abstract) |
| Pressure pattern at 90° | > 2 MPa front and back; < 0.5 MPa in the depth (Fuji film and 2-D FE) | cadaver; resisted extension | `merz1997` (abstract) |
| Congruent against incongruent model | Congruent: centre loaded and peak stress higher. Incongruent: contact starts at the margins and moves centrally with load | axisymmetric FE, 6 specimens | `eckstein1995` (Part II; abstract) |
| Minimum joint space, humeroulnar, in vivo | 1.31 ± 1.28 mm | 11 patients, MR arthrography with 5–7 kg traction, extended | `lee2016mra` (full) |
| Minimum joint space, radiocapitellar, in vivo | 0.23 ± 0.32 mm | as above (under traction) | `lee2016mra` (full) |
| Humeroulnar contact location in vivo | Only on the medial facet of the notch, at all 6 flexion angles | 3 elbows of healthy volunteers, MRI, markerless registration | `goto2004` (abstract) |
| Radiocapitellar contact location in vivo | Central depression of the dish; at 135° the anterior rim | as above | `goto2004` (abstract) |

**What this means for seating (judgement, from the rows above).**
- The ulna is seated when the coronoid and olecranon parts of the notch touch the trochlea's cartilage under a small load (10–25 N), with a residual space of about 0.5–1 mm in the centre of the notch and up to about 3 mm at its edges.
- The radius is seated when its dish cartilage touches the capitellum's, within about 0.3 mm, with the forearm in neutral rotation.
- Both statements rest on abstracts. The full Eckstein maps are on the access list.

### 1.3 The atlas notch and radial head, measured against the fitted humerus (computed here)

**Method.**
- Atlas vertices were converted to the world frame as the builder does (`crates/arm_builder/src/atlas.rs`: `to_world_axes`, mm → m).
- Notch points were selected with the builder's own rule (`measure_notch` in `crates/arm_builder/src/elbow.rs`): within the trochlea's span, closer than 6.5 mm, and facing it (cosine > 0.3). That gave 77 vertices; the builder welds duplicates and counts 59.
- The space is radial distance from the fitted axis minus the trochlear profile radius, so it is measured from bone.
- The angle about the axis is measured from the builder's `zero_direction`. Negative angles are posterior (the olecranon end), positive anterior (the coronoid end).

| Angle about the axis | −100 to −60° | −60 to −20° | −20 to 20° | 20 to 60° | 60 to 100° |
|---|---|---|---|---|---|
| Space from trochlear bone, atlas pose (mm) | 1.0–1.3 | 1.3–1.4 | 2.9–4.0 | 4.7–4.9 | 5.2–5.4 |
| After the best rigid move (mm, deviation from the mean 2.87) | −0.1 to +0.3 | −0.5 to −0.4 | +0.2 to +0.3 | −0.2 to +0.1 | −0.3 to +0.3 |

- **Atlas pose.**
  - The space rises steadily from the olecranon end to the coronoid end.
  - Some olecranon-end points (0.13 mm minimum) lie inside where the cartilage would be. So the atlas ulna is tilted on the trochlea, not uniformly too far away.
- **After seating.** The best rigid move is 2.0 mm and 7.6° here (the builder: 2.5 mm and 6.2°). It leaves a uniform 2.87 mm with 0.56 mm RMS (builder: 3.54 mm, 0.48 mm).
  - The residual shows no front-and-back pattern: it is mesh noise at the 0.5 mm level.
  - Across the notch (medial to lateral) it varies by ±0.2 mm, also without pattern.
- **Reading (judgement).**
  - The atlas notch, seated, is about 1.0 to 1.7 mm deeper than the trochlea plus cartilage, spread uniformly. That is the size of the central space Eckstein measured at low load.
  - The atlas does not show where the space lies, front, back or centre, because its vertices are about 2 mm apart and 0.5 mm noisy.
  - The surface taken from the atlas notch is therefore usable after smoothing. Its incongruity pattern must come from measurement, or be stated as absent.
- **Radial head.**
  - 16 vertices of the proximal face within the dish's half-angle (60.8°) face the capitellum. They lie 4.1 to 8.3 mm (mean 5.8) from the capitellum's *cartilage* sphere (11.42 mm radius).
  - A sphere fitted to them has a radius of 19.3 mm (RMS 0.33 mm), against 10.3 mm for the capitellum's bone.
  - The measured articular radius of curvature is 12.3 mm (IQR 1.6) for the dish and 11.9 mm for the capitellum, by MRI (`griswold2023`, n = 83, full), and 11.6 ± 1.4 mm for the capitellum by CT (`sabo2011`, n = 50, abstract).
  - **So the atlas dish is too flat by about 6 mm of radius.** Caveat: 16 points, possibly including part of the rim. A builder-side fit on all dish triangles should confirm it before anything is decided.
  - A rigid move could not be fitted for the dish: the problem is degenerate with 16 nearly co-spherical points, and the fit ran away. That failure is reported as a failure.

### 1.4 Contact area and its change with flexion and forearm rotation

| Joint and condition | Contact area | Pressure | n, method | Source (read) |
|---|---|---|---|---|
| Radiocapitellar, 100 N, 0–90° (averaged) | 76.0 ± 9.7 mm² (SE) | — | 8 cadavers, 53 ± 15 y, Tekscan | `smithson2021` (full) |
| Ulnotrochlear, same | 77.0 ± 11.8 mm² (SE) | — | as above | `smithson2021` (full) |
| Radiocapitellar share of axial force | 57.8 ± 4.6 % (SE) | — | as above | `smithson2021` (full) |
| Radial share up to 1000 N | 57.2 ± 18.2 % | peak pressures in paper figures | 8 elbows, 78 y | `kahmann2023` (full) |
| Radiocapitellar, 0/45/90° × neutral/40° pronation/40° supination, tendon-loaded | 39–60 mm² | mean 354–1052 kPa, peak 549–2468 kPa | 10 limbs, 72 y | `jo2021` (full) |
| Radiocapitellar, 50–200 N | 29.7–83.3 mm² | 1.34–3.84 MPa | cadaver, Fuji film | `kimmiller2016` (abstract) |
| Radiocapitellar with rotation, 160 N | Area larger and pressure lower in pronation; force no different (P = .35) | — | 10 cadavers | `hwang2018` (abstract) |
| Radiocapitellar force, 100 N | 38.4–74.9 N, peak at 30° flexion, higher in pronation | — | 6 elbows, 78 y | `asik2022` (full) |
| Humeroulnar, 25/500 N, 30–120° | bicentric; see 1.2 | > 2 MPa rim, < 0.5 MPa centre (90°) | 6 cadavers | `eckstein1995a`, `merz1997` (abstracts) |

**Tests these allow.**
- Contact area at 100 N on each joint, 0–90°: 76 ± 27 mm² radiocapitellar and 77 ± 33 mm² ulnotrochlear. The SDs are computed here as SE × √8.
- Radial share 50 to 60 % at 100 to 1000 N.
- Bicentric humeroulnar contact at 25 N, and a centre pressure below a quarter of the rim pressure at 90°. This last test applies only if incongruity is modelled.
- Contact on the medial facet of the notch at all angles (`goto2004`, n = 3; a qualitative lead).

### 1.5 The flexion axis: where it is, how it moves, and the atlas against it

| Quantity | Measured | Atlas (computed here) | Source (read) |
|---|---|---|---|
| Axis to humeral long axis, frontal plane | 86.1 ± 2.5° (n = 7 cadavers); quoted 80 ± 3°, 84.3 ± 1.7° | 90.1° | `bottlang2000` (full) |
| Axis to ulnar long axis, frontal plane | 85.4 ± 3.8° | 88.5° (trochlea centre to ulnar styloid) | `bottlang2000` (full) |
| Axis to the epicondylar line | 3.9° (1 cadaver); mean axis −3.8 ± 3.8° coronal and −0.6 ± 3.1° transverse to the medial-lateral axis (in vivo, n = 10); per subject −9.0 to +1.8° | 3.5° frontal, 0.8° transverse | `nikooyan2011`; `zou2022` (full) |
| Where it pierces the trochlea | within −1.9 to +2.3 mm of the trochlear centre, per subject | on the fitted axis by construction | `zou2022` (full) |
| Wander over the arc | 2.6 ± 0.6° and 5.7 ± 2.2° in orientation, 2.0 and 1.4 mm in translation (passive); dynamic axis range 6.7 ± 2.5° coronal and 9.9 ± 4.1° transverse (active, in vivo) | none (fixed hinge plus contact) | `bottlang2000`, `zou2022` (full) |
| Carrying angle, extended | 11.6 ± 3.2° men, 16.7 ± 2.6° women; 11.0 ± 4.3 and 15.1 ± 5.0 (n = 600 students); 11.25 ± 3.73 (n = 1275); 12.7 ± 3.8 | 1.3° (humeral head–epicondyles line against epicondyles–wrist midpoint line) and 1.6° (ulna) | `vanroy2005`, `paraskevas2004`, `yilmaz2005`, `zampagni2008` (abstracts) |
| Carrying angle at full flexion | 1.8 ± 2.9° varus men, 1.6 ± 2.3° varus women | — | `vanroy2005` (abstract) |
| Transepicondylar width | 66.8 ± 5.9 mm (men 70.9, women 61.9; elderly cadavers) | 63.8 mm | `_staging/joints/joint_geometry.csv` |

**Reading (judgement).**
- With the ulna seated rigidly on the atlas trochlea, the carrying angle is set by the trochlea's axis against the humeral shaft (atlas 90.1°) and by the notch against the ulnar shaft (atlas 88.5°).
- Both are at the perpendicular end of the measured ranges. That puts the atlas carrying angle about 3 SD below the mean of men.
- `elbow-report.md` says seating changes it by about 4°. That would still leave it at about 5°, which is low.
- The cause is the atlas bones' shape. A record of this belongs in the book's real-elbow chapter, and it is a candidate for a later geometry correction. It is not a seating question.

The definitions differ between studies (`an1984`, abstract: three definitions give different angles). Before this is used as a test, the builder should compute the carrying angle exactly as `vanroy2005` or `zampagni2008` define it, from their full texts (access list).

## 2. Forearm rotation: the proximal and distal radioulnar joints and the axis

| Quantity | Value | n, method | Source (read) |
|---|---|---|---|
| Axis, proximal end | through the radial head, between its kinematic centre and the proximal radioulnar joint | 10 forearms of 5 volunteers, CT, helical axes | `tay2010` (abstract) |
| Axis, distal end | through the ulnar head, 1.9 ± 0.7 mm posterior to its geometric centroid | 10 forearms of 5 men, 37 y, fluoroscopy and 3D–2D registration | `matsuki2010` (abstract) |
| Ulna during rotation | translates 3.9 ± 1.5 mm dorsally; radial arc 157° | as above | `matsuki2010` (abstract) |
| Ulna rotation | within 6° | 20 volunteers, MRI | `nakamura1999` (abstract) |
| Axis fixed with elbow flexion | "constant and independent of elbow flexion" | cadaver, axis finder | `hollister1994` (abstract) |
| Angle between flexion and rotation axes; least distance | 94°, 4 mm (1 specimen); 96.3° (Delft) | cadaver | `veeger1997` (abstract), `nikooyan2011` (full) |
| Radial notch of the ulna | circle radius 17.48 ± 2.33 mm, arc 58.3 ± 6.7° | CT, 30 adults, 25–41 y | `zhang2024pruj` (full) |
| Radial head shape | ellipse 23.84 ± 1.73 by 20.69 ± 1.43 mm (diameters); maximum minus minimum diameter 1.7 ± 0.7 mm | CT; 28 cadavers + 40 radiographs | `zhang2024pruj` (full); `king2001` (abstract) |
| Sigmoid notch of the radius against the ulnar head (distal radioulnar joint) | radius of curvature 17.1 against 8.3 mm (printed "degrees"; read as mm **(judgement)**), ratio 0.51 | 38 wrists of 24 patients, 15–61 y, static and dynamic CT | `li2026druj` (abstract) |
| Same, cadaver | notch radius 4–7 mm larger than the head's; ulnar head inclined 20° to the ulnar axis | specimens | `afekenstam1992` (abstract) |
| Incongruity, distal radioulnar joint | "small area of true appositional contact"; rotation plus sliding; four notch shapes | 50 preserved wrists | `tolat1996` (abstract) |
| Ulnar head position in the notch | −2.8 mm (dorsal) in pronation, −1.1 neutral, −0.6 supination | dynamic CT | `li2026druj` (abstract) |
| Gap at the distal notch; ulnar variance | 1.3 mm relaxed, 2.0 with a clenched fist; −1.0 and −0.5 mm | as above | `li2026druj` (abstract) |
| Radioulnar load share at the wrist | radius 68 %, ulna 32 % distally; 51/49 % proximally (supination) | cadaver | `birkbeck1997` (abstract) |

**What a model of forearm rotation needs (judgement).**
- **Axis.** It should not be the line from the radial head centre to the ulnar styloid tip. The atlas gives 81° between that line and the flexion axis, against 94 to 96° measured. The styloid is not on the axis.
- **Builder step.** Fit a sphere to the ulnar head's articular surface, as the builder already does for the capitellum. Place the axis 1.9 mm dorsal of its centre at the distal end and through the radial head's fitted centre at the proximal end.
- **Then test:**
  - the angle to the flexion axis, 94–96°, and their least distance, about 4 mm;
  - the dorsal translation of the ulnar head in pronation, about 2 to 4 mm. This needs the distal joint as a contact pair, not a revolute joint.
- **Incongruity.** The distal joint is strongly incongruent (head radius about half the notch's), so rotation is rolling plus sliding. A one-coordinate revolute joint is the honest first model. It should be labelled as an approximation, with these numbers as its stated errors.

## 3. The shoulder girdle: rhythm, clavicle, and what the model needs

### 3.1 Published regression rhythms now read

**`robertlachaine2013` (full, 2-page ISB abstract).**
- **Subjects and method.** 10 subjects (5 men, 5 women, 25 ± 3 y), skin markers, ISB angles.
- **Model form.** Angle = C + a·(plane of elevation) + b·(elevation) + c·(axial rotation), in degrees.
- **Coefficients b**, the slope per degree of humerothoracic elevation:

| Angle | Dynamic active | Dynamic passive | Static active | Static passive | RMSE (dynamic active) |
|---|---|---|---|---|---|
| SC retraction | 0.152 | 0.142 | 0.125 | 0.166 | 6.5° |
| SC elevation | 0.109 | 0.163 | 0.061 | 0.053 | 7.0° |
| SC axial rotation | 0.038 (r² 0.03) | −0.003 | 0.048 | 0.022 | 20.3° |
| ST protraction | 0.167 | 0.182 | 0.196 | 0.123 | 19.1° |
| ST lateral (upward) rotation | 0.337 | 0.429 | 0.337 | 0.399 | 14.5° |
| ST backward (posterior) tilt | 0.131 | 0.182 | 0.091 | 0.162 | 20.7° |

Constants and the plane and rotation coefficients are in the source table. They are to be copied into the proposed CSV from the PDF, not from this summary.

**`xu2016` (now read in full; the registry has it as abstract).**
- Six rhythms tested on 14 new people (6 F, 8 M, 28.4 ± 9.0 y) in 118 postures. The six are: Göteborg; Dutch (`degroot-brand-2001`) without and with the initial posture; Waterloo (`grewal-dickerson-2013`); Liberty Mutual (`xu2014`) without and with individual factors.
- RMSE, smallest to largest across the six:
  - scapular protraction 9.9–15.9°;
  - upward rotation 7.0–16.4°;
  - tilt 6.4–19.1°;
  - clavicle retraction 7.1–21.4°;
  - clavicle elevation 7.2–13.7°.
- "None ... provides consistently more accurate results." The Waterloo rhythm's predictions with the arm at the side are: scapular protraction 28.0°, upward rotation 1.0°, tilt 11.2°, clavicle retraction 13.3°, elevation 2.5°.
- The coefficients of the Dutch, Waterloo and Liberty Mutual rhythms are not printed in `xu2016`. They remain on the access list.

### 3.2 The Kolz 2021 data, re-analysed (computed here)

**Data and method.**
- 20 subjects: 10 under 35 (26 ± 3 y) and 10 over 45 (58 ± 7 y), 5 men and 5 women in each. Right shoulders, scapular-plane abduction, biplane fluoroscopy at 100 Hz.
- The files give the pose of each bone's anatomical frame in the biplane laboratory frame. A joint-centre fit confirms that the humeral frame's origin is the rotation centre (residual 0.4–1.1 mm per subject).
- Lab axes were identified from the data: +y up, +z forward, −x lateral.
- **Not in the data set:** the torso markers. The lab frame stands in for the thorax. This is an assumption: any trunk lean is counted as shoulder motion.
- **Angles.**
  - Humeral elevation is the angle between the humeral long axis and lab vertical.
  - Scapular angles are ISB Y–X′–Z″ of the scapula relative to the lab.
  - Glenohumeral elevation is the angle between the humeral and scapular long axes.
  - Only the raising phase was used.

| Humeral elevation (°) | 20 | 40 | 60 | 80 | 100 | 120 | 140 | 160 |
|---|---|---|---|---|---|---|---|---|
| n | 14 | 20 | 20 | 20 | 20 | 20 | 20 | 9 |
| Scapular upward rotation (°, mean ± SD) | −8.3 ± 7.5 | −0.2 ± 7.9 | 7.6 ± 7.9 | 14.9 ± 7.5 | 22.2 ± 6.8 | 29.6 ± 6.3 | 37.8 ± 5.9 | 45.5 ± 5.5 |
| Scapular protraction (internal rotation) | 39.0 ± 8.8 | 37.5 ± 8.9 | 37.6 ± 9.1 | 38.4 ± 9.3 | 39.3 ± 9.7 | 40.5 ± 9.8 | 41.0 ± 9.2 | 41.9 ± 9.7 |
| Scapular tilt (negative = anterior) | −11.9 ± 7.6 | −10.4 ± 6.5 | −9.9 ± 6.3 | −9.9 ± 6.5 | −9.7 ± 6.8 | −9.6 ± 7.5 | −9.1 ± 8.3 | −5.4 ± 10.3 |
| Glenohumeral elevation | 28.0 ± 7.2 | 38.9 ± 7.1 | 50.6 ± 6.7 | 63.0 ± 6.1 | 76.0 ± 5.8 | 88.8 ± 5.3 | 100.9 ± 5.0 | 113.5 ± 4.2 |

- **Slopes.** Per-subject linear slope of upward rotation over 30–150°: 0.378 ± 0.053 °/° (range 0.28–0.46; under 35: 0.362 ± 0.045; over 45: 0.393 ± 0.057). Glenohumeral slope 0.62 ± 0.06. Ratio 1.65:1.
- **Shape.** Over 20–60° the upward slope is the same, 0.383. A quadratic adds nothing (pooled RMS 3.31° for degree 1, 2 and 3). **The rhythm is linear from 20° and not flat at the arm's side** in this data. That answers R6's open question for the scapular plane, from 20° of elevation upward.
- **Consistency check.** Upward rotation plus glenohumeral elevation equals humeral elevation to within 1° in every bin.
- **Against Kolz's own thorax-referenced Table 1.**
  - Upward rotation: theirs −14 → 32° over 6 → 157° (0.30 °/°); ours −8 → 42° over 14 → 160° (0.34 °/° end to end, 0.38 by regression).
  - Protraction: 42 → 44° (theirs) against 39 → 42° (ours).
  - Tilt: −8 → −3° against −12 → −5°.
  - Ours is the steeper. The likely reason is backward trunk lean at high elevation, which the lab frame counts as scapular rotation **(judgement)**. Use 0.30–0.32 for the model and 0.38 as an upper bound.
- **Static pose, arm at the side and elbow at 90° (n = 20):**
  - humeral elevation 14.2 ± 6.5°, glenohumeral 17.2 ± 7.8°;
  - protraction 37.9 ± 11.3°, upward rotation −6.3 ± 9.5°, tilt −10.4 ± 7.4°;
  - older group 3° more anteriorly tilted (−13.3 against −7.5).
- **Glenohumeral centre path** in the lab frame, from 20° (n = 18, including any trunk motion): 8 ± 3 mm at 30°, 30 ± 7 at 60°, 48 ± 10 at 90°, 64 ± 14 at 120° and 80 ± 21 at 150°. It moves mostly up (39 mm at 90°), medially (21 mm) and backward (12 mm). The Holzbaur rhythm gives 39 mm at 90° and 70 mm at 150° (`r6-shoulder-girdle.md`).

### 3.3 Composite rhythm for the model (judgement)

| Coefficient, °/° of humerothoracic elevation | Composite | Range | Basis |
|---|---|---|---|
| Scapular upward rotation | 0.32 | 0.28–0.40 | `kolz2021` 0.30; `ludewig2009` 0.29–0.32 (from ratios 2.1–2.4); Holzbaur file 0.32; `robertlachaine2013` 0.34 active; Kolz data 0.38 (upper bound, lab frame) |
| Scapular protraction | 0.02 in the scapular plane; plane-dependent | −0.02 to 0.17 | Kolz: near constant; `robertlachaine2013` 0.17 (19° RMSE); `ludewig2009` ±7° between planes |
| Scapular posterior tilt | 0.10 | 0.03–0.20 | Kolz +5° over 150°; Kolz data +2 to +5°; `ludewig2009` +21°; `robertlachaine2013` 0.09–0.13; McClure +30° (abstract). The widest disagreement, method-dependent |
| Clavicle retraction | 0.15 | 0.12–0.24 | `robertlachaine2013` 0.13–0.15; `ludewig2009` +16° over the range; Holzbaur 0.24 (the outlier) |
| Clavicle elevation | 0.07 | 0.05–0.12 | `ludewig2009` +6°; `robertlachaine2013` 0.06–0.11; Holzbaur 0.12 |
| Clavicle posterior axial rotation | 0.25 (about 31° over 120°) | 0–0.3 | `ludewig2009` (bone pins, 31°); skin methods cannot see it (r² 0.03); Seth omits it |

- This composite has the same upward rotation as the Holzbaur rhythm (`r6-shoulder-girdle.md`'s first step).
- It halves the clavicle's retraction and elevation, where Holzbaur is two to three times the bone-pin changes.
- Every coefficient's range is wider than the error any rhythm can claim: ±6° or more for an individual (`xu2016`).

### 3.4 What a shoulder girdle model needs

| Item | Status | Source or route |
|---|---|---|
| Sternoclavicular and acromioclavicular centres on the atlas | missing (R6) | Locate on the atlas surfaces. Check the joint spaces against 2.2 ± 1.1 mm (SC) and 1.6 ± 0.9 mm (AC) in vivo (`yoshida2023`, 12 volunteers, upright 4D CT, abstract). The atlas has the SC interpenetrating and an AC least gap of 1.1 mm (R6) |
| ISB landmarks: AA, TS, AI, AC, SC, the coracoid | missing | Pick on the atlas scapula and clavicle; ISB `wu-isb-upper-limb-2005` |
| Glenohumeral centre | the head centre | Supported as a ball joint to 0.4–1.1 mm (Kolz data, computed here). `meskers1998` regression to check its place (2.3–3.0 mm RMS) |
| Rhythm coefficients | composite above | 3.3 |
| Coupling to plane of elevation | absent | Ludewig: scapular internal rotation ±7°, SC retraction up to 15° between planes. A plane-dependent rhythm needs the Dutch or Liberty Mutual coefficients (access list) |
| Extension and reaching behind | rule chosen in R6 | Kolz: about 10° downward rotation and 5° anterior tilt behind the back. Kolz IRaB/IRaM trials are in the data set, not analysed here |
| Clavicle axial rotation | absent | 31° (bone pins); needed for the conoid geometry and the deltoid's clavicular head |
| Girdle masses | model values only | `saul2015` 0.156 and 0.704 kg |
| Load dependence | absent | `degroot-brand-2001` (20 N) is the only loaded rhythm |

## 4. Recommendations

1. **I16, ulna.**
   - **(a) Shape.** Take the notch from the atlas, smoothed to the trochlea's profile family (the 0.5 mm noise removed).
   - **(b) Seat.** Seat the ulna rigidly so the notch's mean cartilage-to-cartilage space is about 0.5 mm, using the composite thickness. That is the centre of Eckstein's 10–25 N range; **derived**.
   - **(c) Incongruity.** Either add the measured front-and-back incongruity when Eckstein's maps are read, or state that the seated joint is congruent and expect peak pressure to be low.
   - Option (c) is the owner's choice. The data to do it properly are behind the access list.
2. **I16, radius.**
   - Do not seat the atlas dish as it is. Its curvature is wrong by about 6 mm of radius (to be confirmed by the builder).
   - Seat the radius proximally until its dish cartilage meets the capitellum's at neutral rotation. Rebuild the dish from the measured radius of curvature (12.3 mm at the cartilage, `griswold2023`), keeping the atlas head's rim and diameter.
   - Check ulnar variance at the wrist (−1.0 mm, `li2026druj`) in the same step.
3. **Forearm axis.** Through the fitted radial head centre and 1.9 mm dorsal of the fitted ulnar head centre. Test it at 94–96° to the flexion axis.
4. **Carrying angle.** Record the atlas value (about 1.5°) against 11–17° measured. A later geometry correction should reshape the atlas humerus and ulna.
5. **I21.** Build the rhythm with the composite coefficients in 3.3, not Holzbaur's clavicle slopes. Keep the upward rotation linear from the atlas pose (Kolz data: linear from 20°).
6. **Data.** Analyse the Kolz IRaB and IRaM trials, and ask the authors for the torso tracks, to make the rhythm thorax-referenced. The 2.3 MB of pose files fit the scratch area; the CT meshes (25–35 MB each) were not read.

## 5. Tests

| Test | Pass band | Source |
|---|---|---|
| Humeroulnar mean cartilage-to-cartilage space at 25 N, after seating | 0.3–2.8 mm in the depth, rim in contact | `eckstein1995a` (abstract; lead) |
| Radiocapitellar cartilage gap at neutral, unloaded | ≤ 0.55 mm (0.23 + 1 SD) | `lee2016mra` (full; under traction, so an upper bound) |
| Contact area at 100 N, 0–90° | radiocapitellar 76 ± 27, ulnotrochlear 77 ± 33 mm² | `smithson2021` (full) |
| Radial share 100–1000 N | 50–60 % mean; 39–75 % per specimen | `smithson2021`, `kahmann2023`, `asik2022` (full) |
| Radiocapitellar contact area over flexion and rotation (tendon-loaded) | 39–60 mm² | `jo2021` (full) |
| Bicentric humeroulnar contact at 25 N (only if incongruity is modelled) | contact patches at the coronoid and olecranon parts, none in the depth | `eckstein1995a` (abstract; lead) |
| Flexion axis to humeral long axis, frontal | 86.1 ± 2.5° (atlas 90.1: fails at 1.6 SD) | `bottlang2000` (full) |
| Carrying angle, extended (men) | 11.6 ± 3.2° (atlas about 1.5: fails) | `vanroy2005` (abstract; becomes a target when read in full) |
| Flexion axis to forearm axis | 94–96°; least distance about 4 mm | `veeger1997` (abstract), `nikooyan2011` (full) |
| Ulnar variance after seating | −1.0 ± (SD not in abstract) mm | `li2026druj` (abstract; lead) |
| Scapular upward rotation slope | 0.28–0.40 °/° | 3.3 |
| Scapula at rest, ISB | protraction 38 ± 11°, upward rotation −6 ± 10°, tilt −10 ± 7° (Kolz data) or `ludewig2009` Table I | computed here; `ludewig2009` (full) |
| Glenohumeral elevation at 157° of humerothoracic elevation | 102 ± 8° | `kolz2021` (full) |
| SC and AC joint space | 2.2 ± 1.1 and 1.6 ± 0.9 mm | `yoshida2023` (abstract; lead) |

## 6. Proposed CSV rows

For `reference/measurements/i_elbow_joint_space_and_load_share.csv` (same columns):

```csv
structure,quantity,value_printed,unit_printed,spread_printed,si_value,si_spread,si_unit,flexion_deg,n,population,method,locator,source_id,read_depth,notes
humeroulnar joint,joint space width in the depth of the trochlear notch at 10 N (centre; medial and lateral edges),0.5-1; up to 3,mm,,0.0005-0.001; 0.003,,m,not in abstract,15,cadaver elbows aged 60-93 y,polyether casts at 10/40/160/640 N; 50 points per notch,Abstract,eckstein1993,abstract,ventral and dorsal parts nearly in contact; incongruity almost gone at 640 N; continuous cartilage less incongruent than divided
humeroulnar joint,joint space width in the depth of the trochlear notch at 25 N,0.3-2.8,mm,between specimens,0.0003-0.0028,,m,30; 60; 90; 120,6,fresh cadaveric elbows,polyether casts; simulated resisted extension 25 and 500 N,Abstract,eckstein1995a,abstract,contact ventral and dorsal at all angles (bicentric); dorsal area smaller at 30 deg and ventral at 120 deg
humeroulnar joint,contact location in vivo,medial facet of the trochlear notch only,qualitative,,,,,6 angles 0-135,3,elbows of healthy volunteers,MRI in 6 flexion positions; markerless bone registration,Abstract,goto2004,abstract,radiocapitellar contact on the central depression except at 135 deg (anterior rim)
humeroulnar joint (atlas),space between atlas notch and fitted trochlear bone; atlas pose by angle from olecranon to coronoid end,1.0-1.3; 1.3-1.4; 2.9-4.0; 4.7-4.9; 5.2-5.4,mm,,,,m,atlas pose,1,BodyParts3D 4.0 (one male model),computed here: 77 notch vertices against the builder's fitted profile,r14m section 1.3,bodyparts3d-2009,full,after best rigid move (2.0 mm; 7.6 deg) uniform 2.87 mm RMS 0.56; no bicentric pattern resolvable
radial head (atlas),radius of a sphere fitted to the proximal dish,19.3,mm,RMS 0.33,0.0193,,m,atlas pose,1,BodyParts3D 4.0,computed here: 16 vertices within the dish half-angle,r14m section 1.3,bodyparts3d-2009,full,measured articular dish 12.3 mm (griswold2023); rough: few points and the rim may be included
```

For `reference/measurements/h_joint_axes_and_frames.csv`:

```csv
quantity,value_printed,unit_printed,spread_printed,si_value,si_spread,si_unit,n,population,method,locator,source_id,read_depth,notes
distal radioulnar joint: radius of curvature of the ulnar head; of the sigmoid notch,8.3; 17.1,mm (printed 'degrees'),,0.0083; 0.0171,,m,38 wrists of 24 patients (15 F 9 M; 38.0 y; 15-61),static and dynamic CT,Abstract,li2026druj,abstract,ratio 0.51; ulnar head dorsal of notch midpoint -2.8/-1.1/-0.6 mm in pronation/neutral/supination; ulnar variance -1.0 relaxed -0.5 clenched; distal notch gap 1.3/2.0 mm
distal radioulnar joint: sigmoid notch radius larger than the ulnar head's; ulnar head inclination,4-7; 20,mm; deg,,0.004-0.007; 0.349,,m; rad,not in abstract,anatomic specimens,specimen study,Abstract,afekenstam1992,abstract,rotation plus sliding
scapular upward rotation per degree of humeral elevation (scapular plane),0.378,deg/deg,SD 0.053; range 0.282-0.463,0.378,,rad/rad,20 (10 <35 y 5M5F; 10 >45 y 5M5F),healthy right shoulders,computed here from biplane fluoroscopy poses (lab frame as thorax),r14m section 3.2,kolz2021data,full,<35 y 0.362 +/- 0.045; >45 y 0.393 +/- 0.057; linear from 20 deg (RMS 3.3 deg); upper estimate (trunk lean not removed)
glenohumeral joint as a ball joint: RMS residual of the rotation-centre fit,0.37-1.10,mm,per subject,0.00037-0.0011,,m,20,as above,computed here: least-squares joint centre over each scapular-plane abduction trial,r14m section 3.2,kolz2021data,full,humeral frame origin coincides with the fitted centre within 0-6 mm
sternoclavicular and acromioclavicular joint distance in vivo,2.2; 1.6,mm,SD 1.1; 0.9,0.0022; 0.0016,0.0011; 0.0009,m,12 volunteers (bilateral),healthy,upright 4D CT during active elevation 10-140 deg,Abstract,yoshida2023,abstract,closest points on the anteroinferior medial and lateral clavicle
```

For `reference/measurements/h_shoulder_rhythm_models.csv`: the `robertlachaine2013` table rows, four conditions × six angles × (C, plane, elevation, rotation, adjusted r², RMSE). They are to be copied from the PDF (Table 1), with n = 10 (5 M, 5 F, 25 ± 3 y), skin markers and 18 cameras.

**Proposed subject records** (`reference/measurements/subjects/`):
- `kolz2021data`: 20 subjects, groups U35 and O45, sex, age, height, weight, BMI, armpit and hand thickness per subject (in `subject_demographics.csv` of the data set); right, dominant; biplane fluoroscopy; CT bone models.
- `robertlachaine2013`: 10, 5 M 5 F, 25 ± 3 y, 1.73 ± 0.10 m, 67.6 ± 10.6 kg.
- `xu2016`: 14, 6 F 8 M, 28.4 ± 9.0 y, 1.70 ± 0.09 m, 74.2 ± 20.3 kg, all right-handed; scapula locator.
- `eckstein1993`: 15 specimens, 60–93 y.
- `eckstein1995a`: 6 fresh specimens.
- `goto2004`: 3 volunteers.
- `li2026druj`: 24 patients (15 F, 9 M), 38.0 y.
- `yoshida2023`: 12 volunteers.

## 7. Book, labs and Lean

### Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| "Why the elbow does not fit" | Physiological incongruity: a socket deeper than its ball contacts at two places at low load and spreads to the centre as load rises. The result is lower peak stress and intermittent loading of the cartilage | the real-elbow chapter; the elastic foundation and cartilage layers |
| "Seating bones from an atlas" | An illustrated atlas is a shape, not a pose. Seating is a rigid fit that is judged against measured cartilage, joint space and contact. Separate what is displaced from what is misshapen | atlas chapter; least squares; the I16 history |
| "The forearm's axis is not a bone" | Rotation about a line through the radial head and the ulnar head, with an incongruent distal joint that rolls and slides | rigid-body rotation; the radioulnar joints as revolute joints |
| "How the shoulder blade follows the arm" | A rhythm as a function from humeral elevation to girdle angles; ISB Euler angles; how frame choice changes the numbers; why regressions carry 6–20° of individual error | rotations and Euler sequences; R6 |

### Proposed labs

1. **Ball in a deep socket.** A 2-D circle on an elastic foundation in a slightly smaller-radius arc. The reader raises the load from 10 to 640 N and sees the contact go from two rim patches to one central patch, with peak pressure plotted against the congruent case. Compute: 1-D foundation, a few hundred springs; trivial in WASM.
2. **Seat the atlas ulna.** The reader drags the ulna (6 rigid degrees of freedom, with sliders) against the trochlea, with the space coloured. Buttons show the atlas pose, the builder's best fit, and the cartilage surfaces. It shows the atlas tilt and what is left after seating. Compute: about 100 points against an axisymmetric profile; trivial.
3. **Scapular rhythm from real people.** The 20 Kolz trajectories (2.3 MB, CC BY 4.0; a reduced 200 kB extract would do). The reader picks a subject and sees the scapula's upward rotation against elevation, and their own regression line against the composite. Compute: trivial.

### Proposed Lean statements

- **Can be proved.** For a circle of radius r inside an arc of radius R < r, both centred on the arc's axis, the first contact as the circle approaches is at the two arc ends, not the centre. More generally, the gap function has its minimum on the boundary. This is the geometric statement of concave incongruity.
- **Can be proved.** For a rhythm linear in elevation, s(e) = s0 + k(e − e0), glenohumeral elevation equals e − s(e) in the plane. The ratio of glenohumeral to scapular increments is (1 − k)/k, so k = 1/3 gives 2:1.
- **Can be proved.** For a planar revolute joint and an offset contact pair, the rotation axis computed from three non-collinear tracked points is unique when the rotation angle is nonzero (helical axis existence).
- **Must be tested, not proved.**
  - That the seated atlas joints match measured space and contact (section 5).
  - That the Kolz-derived slope transfers to the thorax frame.
  - That the carrying angle of the seated atlas is low. All are empirical.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Eckstein F et al. (1993). Physiological incongruity of the humero-ulnar joint. Anat Embryol 188:449–455 | 10.1007/bf00190139 | 50-point joint-space maps at 10–640 N: the incongruity map to build into the notch | library (Springer) |
| Eckstein F et al. (1995). Morphomechanics of the humero-ulnar joint I. Anat Rec 243:318–326 | 10.1002/ar.1092430306 | space and contact area against load and flexion | library (Wiley) |
| Goto A et al. (2004). J Shoulder Elbow Surg 13:441–447 | 10.1016/j.jse.2004.01.022 | in vivo contact location maps over flexion | library (Elsevier) |
| de Groot JH, Brand R (2001). Clin Biomech 16:735–743 | 10.1016/S0268-0033(01)00065-1 | the Dutch rhythm coefficients (plane- and load-dependent) | library, or the authors (LUMC) |
| Ludewig PM et al. (2009) Appendix | PMC2657311 supplementary `supp_91_2_378__1.pdf` | per-angle bone-pin rhythm, three planes, with the clavicle | a person in a browser (PMC browser check blocks automated reads) |
| Xu X et al. (2014). J Biomech 47:1206–1210; Grewal TJ, Dickerson CR (2013). J Biomech 46:608–611 | 10.1016/j.jbiomech.2014.01.043; 10.1016/j.jbiomech.2012.09.028 | plane- and rotation-dependent rhythm coefficients | library |
| Kolz CW et al. 2021 torso tracks | authors (Henninger lab, University of Utah) | thorax-referenced rhythm from the open data | data request to the authors |
| Li E, Bain GI, MacLean SBM (2026). J Wrist Surg 15:161–167 | 10.1055/a-2506-6910 | distal radioulnar joint geometry with SDs | library (Thieme) |
| Tay SC et al. (2010); Matsuki K et al. (2010) | 10.1016/j.clinbiomech.2010.03.010; 10.1016/j.clinbiomech.2010.07.006 | forearm axis coordinates per subject | library (Elsevier) |
| Yoshida Y et al. (2023). J Biomech 111697 | 10.1016/j.jbiomech.2023.111697 | SC and AC rotations per degree, joint spaces | library |
| Van Roy P et al. (2005); Zampagni ML et al. (2008) | registry ids `vanroy2005`, `zampagni2008` | exact carrying-angle definitions, to make a target | library |
| Wang 2026 elbow CT set (CC BY 4.0, 15.5 GB) | Zenodo 20305534 | measured humeroulnar congruence in 201 elbows (no radius) | disk space (about 16 GB on the data drive) |

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `kolz2021data` (new) | Kolz CW, Sulkar HS (as listed on the Zenodo record), Aliaj K, Tashjian RZ, Chalmers PN, Qiu Y, Zhang Y, Foreman KB, Anderson AE, Henninger HB (2020). Age-related humerothoracic, scapulothoracic, and glenohumeral kinematics during elevation and rotation motions (data set), Zenodo | 10.5281/zenodo.4289456 | CC BY 4.0 | full (pose and landmark CSVs, README, demographics; STL meshes not read) |
| `robertlachaine2013` (new) | Robert-Lachaîne X, Allard P, Godbout V, Begon M (2013). Linear regression models of the 3D scapulo-humeral rhythm for active/passive and static/dynamic conditions. XXIV Congress of the International Society of Biomechanics, Natal | https://media.isbweb.org/images/conferences/isb-congresses/2013/oral/cb-shoulder1.08.pdf | not stated | full (2-page abstract) |
| `xu2016` (exists; upgrade abstract → full) | Xu X, Dickerson CR, Lin J-H, McGorry RW (2016). Evaluation of regression-based 3-D shoulder rhythms. J Electromyogr Kinesiol 29:28–33 | 10.1016/j.jelekin.2015.07.005; UWSpace author copy | CC BY-NC-ND 4.0 | full |
| `eckstein1993` (new) | Eckstein F, Löhe F, Schulte E, Müller-Gerbl M, Milz S, Putz R (1993). Physiological incongruity of the humero-ulnar joint: a functional principle of optimized stress distribution acting upon articulating surfaces? Anat Embryol 188:449–455 | 10.1007/bf00190139 | closed | abstract (truncated at 250 words) |
| `eckstein1995a` (new; `eckstein1995` is Part II) | Eckstein F, Löhe F, Hillebrand S, Bergmann M, Schulte E, Milz S, Putz R (1995). Morphomechanics of the humero-ulnar joint: I. Joint space width and contact areas as a function of load and flexion angle. Anat Rec 243:318–326 | 10.1002/ar.1092430306 | closed | abstract |
| `goto2004` (new) | Goto A, Moritomo H, Murase T, et al. (2004). In vivo elbow biomechanical analysis during flexion: three-dimensional motion analysis using magnetic resonance imaging. J Shoulder Elbow Surg 13:441–447 | 10.1016/j.jse.2004.01.022 | closed | abstract |
| `li2026druj` (new) | Li E, Bain GI, MacLean SBM (2026). Kinematics of the distal radioulnar joint: a dynamic CT analysis. J Wrist Surg 15:161–167 | 10.1055/a-2506-6910 | closed | abstract |
| `afekenstam1992` (new) | af Ekenstam F (1992). Anatomy of the distal radioulnar joint. Clin Orthop Relat Res (275):14–18 | PMID 1735203 | closed | abstract |
| `tolat1996` (new) | Tolat AR, Stanley JK, Trail IA (1996). A cadaveric study of the anatomy and stability of the distal radioulnar joint in the coronal and transverse planes. J Hand Surg Br 21:587–594 | 10.1016/s0266-7681(96)80136-7 | closed | abstract |
| `yoshida2023` (new; `yoshida2017` is taken) | Yoshida Y, Matsumura N, Yamada Y, et al. (2023). Dynamic evaluation of the sternoclavicular and acromioclavicular joints using an upright four-dimensional computed tomography. J Biomech 111697 | 10.1016/j.jbiomech.2023.111697 | closed | abstract |
| `totlis2019` (new) | Totlis T, Otountzidis N, Papadopoulos S, Piagkou M, Natsis K (2019). Ulnar trochlear notch articular surface has three morphological patterns. Surg Radiol Anat 41:1333–1336 | 10.1007/s00276-019-02310-y | closed | abstract |
| `goncalves2021` (new, optional) | Gonçalves G (2021). A three-dimensional regression model of the shoulder rhythm in a wide-ranging envelope of humeral postures. MSc extended abstract, Instituto Superior Técnico, Lisbon | https://fenix.tecnico.ulisboa.pt/downloadFile/281870113705781/ | not stated | partial (text read; coefficient tables are images, not read) |
| `miyamura2019`, `misir2021`, `miyake2026`, `lee2016mra`, `smithson2021`, `kahmann2023`, `jo2021`, `asik2022`, `zhang2024pruj`, `griswold2023`, `zou2022`, `bottlang2000`, `nikooyan2011`, `kolz2021`, `ludewig2009`, `seth2016`, `seth2019`, `holzbaur2005`, `saul2015`, `stanford-va-upper-limb-model`, `wu-isb-upper-limb-2005` | registry | registry | registry | full (registry) |
| `merz1997`, `eckstein1995`, `shiba1988`, `giannicola2016`, `giannicola2017`, `sabo2011`, `king2001`, `kimmiller2016`, `hwang2018`, `tay2010`, `matsuki2010`, `nakamura1999`, `hollister1994`, `veeger1997`, `vanroy2005`, `paraskevas2004`, `yilmaz2005`, `zampagni2008`, `an1984`, `birkbeck1997`, `meskers1998`, `degroot-brand-2001`, `xu2014`, `grewal-dickerson-2013`, `mcclure2001` | registry | registry | registry | abstract (registry) |
| `bodyparts3d-2009` | the atlas, release 4.0 meshes FJ3391 (ulna), FJ3349 (radius); landmarks and fits | registry | CC BY-SA 2.1 JP | full (meshes read in place, computed here) |

Seen and not registered: Wong et al. 2022 (4D CT review, Can J Surg); Naghdbishi et al. 2025 (radial head prosthesis FE, contact areas in flexion and rotation; CC BY-NC); Tan et al. 2024 (DRUJ FE, CC BY).
