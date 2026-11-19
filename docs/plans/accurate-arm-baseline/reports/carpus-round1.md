# Carpus round 1: the open 4-D CT data, the re-seated atlas carpus and the two-row wrist

Lane K, 2026-11-18. Base `feature/accurate-arm-baseline` at `7f60d8cf`. Source round: R19a (`reports/r19a-carpal-kinematics.md`), with R18d (`r18d-wrist-druj.md`) and the line-model wrist–hand round (`line-model-round-wrist-hand.md`). The owner approved the four items on 2026-11-18, with the rule that all eight carpal bones belong in the model and the simulation, and that the simplified model is a stepping stone to the accurate one.

**Labels**, as in R19a: "measured" (a source's number), "computed here" (this round's scripts), **derived** (from sourced values plus a stated rule), **(judgement)** (a reading no source states).

## Summary

| Item | What was done | Default | Key result |
|---|---|---|---|
| 1. Commit the open data | The CC BY 4.0 Andreassen 2026 subset R19a selected (41 transform CSVs, 30 smoothed meshes: eight carpals, radius and ulna of three participants; 6.5 MB) in `models/ct/andreassen2026/`, organised as BodyParts3D is: `original/`, `sources/` (the record's README, the CC BY 4.0 legal code), `LICENSE-AND-ATTRIBUTION.md`, `manifest.json` (sha256 per file) | — | R19a's scripts read the committed copy when given no directory: 322 of 322 and 452 of 452 values still match |
| 2. Re-seat the atlas carpus | `tools/research/carpus1/carpus_reseat.py` → `models/atlas/bodyparts3d/carpus_seating.json` | data for drawing and for stage 2; the line model's hand is not moved | All 17 neighbouring joint spaces inside the CT range, none before. Radiolunate 4.81 → 1.51 mm (CT 0.78–1.55); intercarpal 0.2–2.1 mm; scaphoid turned 44°; no overlap. **Finding: the atlas hand itself sits 4.3 mm ulnar, 2.4 mm dorsal and 1.8 mm proximal on its radius**, so the seated distal row no longer meets the metacarpals as drawn |
| 3. Two-row model | `biomech_arm::carpus`: a `proximal_row` body driven by the pooled coupling (row FE = 0.61·FE − 0.70·RUD, row RUD = 0.32·RUD) about the radiocarpal centre; no new degree of freedom | **on** (the default) | Coupling, shares and centres meet R19a's and R18d's targets. Every tendon path, moment arm and wrist strength is the rigid wrist's **bit for bit**. The series form (the hand hung from the row) is built and **off**: three tendons pass inside their wrap cylinders |
| 4. Plan for stage 2 | Section 4: the eight-bone carpus with ligaments and cartilage contact | — | Data in hand, data missing, validation T-C1 to T-C11 |

Commits: `2667dc18` (item 1), `f17a763d` (item 2), `7d35a2dc` (item 3), then the records.

## 1. The committed data

- **What:** every file the two R19a analysis scripts read: the 41 kinematics CSVs and the smoothed static-CT meshes of the scaphoid, lunate, triquetrum, pisiform, trapezium, trapezoid, capitate, hamate, radius and ulna of participants 1 (F, 39 y), 2 (M, 38 y) and 3 (F, 29 y). 71 files, 6,553,058 bytes. The metacarpal and phalanx meshes, raw ASCII meshes, videos and MATLAB files stay in the git-ignored download (`r19a_fetch.py`).
- **Licence:** CC BY 4.0, from the README's "Licensing" section (kept verbatim as `sources/README.txt`) and the Zenodo metadata. The attribution and the two works the authors ask to be cited are in `LICENSE-AND-ATTRIBUTION.md`; registry ids `andreassen2026data` and `andreassen2026`. The sister model and code records are CC BY-NC and are not used.
- **Unmodified:** the files are byte for byte as extracted. Their sha256 are recorded twice, in `manifest.json` and in `tools/research/r19a/r19a_inputs.py`; `python3 -I tools/research/carpus1/andreassen_manifest.py` checks both (`71 of 71 files match`). The known data error (participant 3's trapezium and trapezoid files carry each other's names) is left as published and corrected by the reader.
- **Scripts:** `r19a_lib.data_dir_from` returns the committed copy when no directory is given; `_checked` reads `extracted/` (a download) or `original/` (the commit). Re-run on the committed copy: `r19a_carpal_kinematics.py` 322 of 322, `r19a_atlas_carpus.py` 452 of 452.

## 2. The re-seated atlas carpus

### 2.1 Method (computed here; `carpus_reseat.py`, about five minutes)

1. **Frame transfer** (R19a section 5.2): each participant's distal radius registered to the atlas radius by a similarity fit (scale 1.04, 0.96, 0.97).
2. **Per-bone registration** (R19a 5.1): each participant's carpal, scaled to the atlas bone's volume, registered rigidly onto the atlas bone. Composing the two gives, per participant, where each atlas bone would sit if it were that participant's bone on the atlas radius.
3. **The atlas hand's posture.** The participants' static wrists differ from the atlas hand by FE −3.5 / −5.3 / +4.8° and RUD +13.0 / +7.0 / −10.4°. Each participant's carpus is first moved to the atlas posture by the measured two-row kinematics: the proximal row by the pooled coupling about the radiocarpal centre (2 mm distal to the capitate's proximal pole), the distal row with the capitate about the capitate head (4.5 mm distal). The row turned −11.2 / −8.1 / +10.2° in FE.
4. **Target** for each atlas bone: the mean over the three participants (positions averaged, attitudes by the normalised mean quaternion).
5. **Re-seat**, in R19a 5.5's order:
   - a. the whole carpus translated as one body by the mean centroid offset (a translation only, so that the capitate keeps the hand's attitude);
   - b. a bone whose attitude error exceeds 10° in the mean, with every participant's error at least half of it in the same direction, is turned about its centroid to the target;
   - c. joint spaces: each pair of bones closer than 5 mm in all three participants has a window [smallest, largest] of the three static gaps; the carpals are translated (radius and ulna fixed) by an iterative relaxation along the pairs' closest-point directions until every gap is inside its window. Gaps are signed (the deepest vertex inside a neighbour, by the generalised winding number, counts as negative). They are not scaled for the atlas's 5 % smaller carpus, because cartilage thickness does not scale with bone size **(judgement)**.

The rules (10°, 5 mm, the window, the aim a quarter into the window) are stated in the script so that another rule can be tried and compared.

### 2.2 Result (computed here)

**Joint spaces, mm** (closest surface distance; CT window = smallest to largest of P1–P3 static, vertex to vertex):

| Pair | Atlas | Re-seated | CT window |
|---|---|---|---|
| Radius–lunate | **4.81** | 1.51 | 0.78–1.55 |
| Radius–scaphoid | 0.52 | 0.64 | 0.62–0.91 |
| Ulna–lunate | 1.47 | 3.14 | 2.04–4.71 |
| Scaphoid–lunate | −0.05 | 2.09 | 0.61–2.11 |
| Lunate–triquetrum | −0.01 | 0.77 | 0.52–0.78 |
| Scaphoid–capitate | **−0.68** | 0.38 | 0.36–0.55 |
| Lunate–capitate | 0.16 | 0.73 | 0.52–0.77 |
| Lunate–hamate | 0.67 | 1.08 | 0.70–3.86 |
| Scaphoid–trapezium | 0.12 | 0.41 | 0.41–0.75 |
| Scaphoid–trapezoid | 1.68 | 0.24 | 0.22–0.53 |
| Triquetrum–pisiform | −0.02 | 0.62 | 0.60–0.86 |
| Triquetrum–hamate | −0.02 | 0.40 | 0.40–0.44 |
| Triquetrum–capitate | 6.05 | 4.69 | 2.09–6.96 |
| Pisiform–hamate | 3.44 | 5.41 | 3.83–6.12 |
| Trapezium–trapezoid | 0.04 | 0.20 | 0.12–0.20 |
| Trapezoid–capitate | −0.18 | 0.44 | 0.07–0.45 |
| Capitate–hamate | 0.16 | 0.08 | 0.07–0.29 |

- Negative atlas values are overlaps (the atlas scaphoid lies 0.68 mm inside the capitate). After re-seating no vertex of any of the ten bones lies inside another (deepest overlap 0.00 mm).
- Most re-seated gaps sit at the edge of their window: the relaxation stops as soon as a gap is inside. A rule aiming at the window's middle is a change of one line.

**How far each bone moved** (centroid, in the radius frame: + ulnar, + volar, + distal; mm) and the attitude error that decided re-posing (target against atlas, FE / RUD / twist, mean of three participants; deg):

| Bone | Moved (x, y, z) | Turned | Attitude error | Re-posed | Left from target (x, y, z) |
|---|---|---|---|---|---|
| Scaphoid | −6.4, +3.5, +3.3 | 43.8° | +25.7, +24.6, −25.5 | yes | 0.0, −1.1, +0.2 |
| Lunate | −8.1, +2.9, −0.3 | 0 | +8.1, −1.8, −2.7 | no | +1.0, +0.1, +1.3 |
| Triquetrum | −6.1, +2.3, −1.6 | 0 | −8.6, +9.1, −1.8 (12.7°; P3 disagrees) | no | +1.4, +2.0, +1.4 |
| Pisiform | −6.1, +3.9, −0.7 | 21.7° | +5.8, −20.2, −5.4 | yes | +1.4, +2.3, +3.2 |
| Trapezium | −7.0, +2.9, +1.4 | 23.2° | −22.5, −4.9, −3.0 | yes | −1.9, −1.2, −1.8 |
| Trapezoid | −5.7, +3.4, −1.2 | 20.7° | −20.4, +0.6, −3.3 | yes | −0.6, +1.3, +0.1 |
| Capitate | −4.3, +2.4, +1.8 | 0 | 0 (by construction) | no | −0.6, 0.0, +0.8 |
| Hamate | −4.0, +2.4, +1.3 | 14.4° | −13.3, −4.9, +2.5 | yes | +0.8, −2.2, −0.1 |

- **R19a's diagnosis holds and is sharpened.** The carpus moved 6.1 mm radially and 2.8 mm volarly as one body (R19a: 6–9 mm and about 3 mm). The scaphoid needed 26° of flexion, as R19a found (19–32°), and also 25° of ulnar deviation and 25° of twist, so its whole turn is 44°.
- **Re-posed distal-row bones.** The trapezium, trapezoid and hamate are 14–23° off their measured attitude relative to the capitate. That is above the distal row's within-row scatter in 4-D CT (2.8–3.6° RMS, R19a 3.4), so the atlas's distal row is itself assembled unlike the three wrists. Part of it may be registration ambiguity of rounded bones (judgement); all three participants agree in direction.

### 2.3 Finding: the atlas hand sits off its radius

The seated capitate is 4.3 mm radial, 2.4 mm volar and 1.8 mm distal of the atlas capitate. The capitate is rigid with the metacarpals (`rainbow2012`: the third metacarpal follows it within 1–4°), so this is where the **hand** should sit on the radius, by the mean of three wrists.

- **Carpometacarpal joints.** With the metacarpals where the atlas draws them, the seated distal row overlaps them: trapezium–Mc1 −4.23 mm, capitate–Mc3 −1.07, hamate–Mc4 −1.35 (atlas: −1.07, 0.04, 0.57). Moved with the capitate, the metacarpals meet it again (capitate–Mc3 0.04 mm, trapezoid–Mc2 3.11, hamate–Mc4 −0.19, trapezium–Mc1 −2.06; the atlas trapezium already overlaps Mc1 by 1.07 mm). The participants' metacarpals are not in the committed subset, so these joints have no CT window here.
- **Holding the hand as drawn does not work.** A second run held the capitate (and with it the hand) and re-seated only the other seven bones. It ended with 8 of 17 joint spaces outside their windows (for example radiolunate 1.72 mm and lunate–capitate −0.03 mm). It is recorded as `hand_fixed_rejected` in the seating file.
- **Not applied to the line model.** Moving the hand 5.2 mm moves the wrist's joint centre and every hand-side tendon point. The wrist's moment arms (10 of 12 within 2 SD of `garland2018`) and strength are validated with the hand where it is. This is an owner decision (section 6). Its effect on moment arms has not been computed this round.

`carpus_seating.json` holds: the adopted seating (`adopted`, every bone's rotation and translation in atlas millimetres, the gaps, the hand's translation, the carpometacarpal gaps both ways), the rejected run, the radius frame's axes in the atlas, and the line model's joint centres (`line_model`, on the capitate as the hand carries it). The builder copies the adopted poses, in the world frame, into `arm.json`'s `carpus.seated`, for drawing and for stage 2. Nothing draws them yet.

## 3. The two-row wrist in the line model

### 3.1 What was built

- **Definition:** an optional `carpus` section in `arm.json` (`biomech_arm::carpus::CarpusDefinition`). It holds:
  - the coupling and its measured spans;
  - the hand's two axes and reference angles;
  - the radiocarpal and midcarpal centres;
  - the row's four meshes (FJ3383 scaphoid, FJ3374 lunate, FJ3390 triquetrum, FJ3382 pisiform), drawn with the row and no longer with the hand;
  - the seated bones and the provenance.

  The builder writes it from `[carpus]` in `spec.toml` (seven register entries added) and `carpus_seating.json`.
- **Assembly:** two driven turns (`biomech::drive`, a new `LinearDrive`: constant gradient, no curvature) about the hand's flexion axis and then its deviation axis, through the radiocarpal centre, carry the `proximal_row` body. Its angles from the hand's coordinates are:

  | Row angle | Per wrist flexion | Per ulnar deviation | Source |
  |---|---|---|---|
  | Flexion | 0.61 | −0.70 | R19a 3.1, pooled; `andreassen2026data` |
  | Ulnar deviation | 0 (−0.03 measured) | 0.32 | as above |

  The row is massless: its bones, about 4 cm³, stay in de Leva's hand mass **(judgement: under 2 % of the hand)**. No degree of freedom is added: the arm still has its free coordinates and only them (tested).
- **Centres:**
  - **Radiocarpal:** 1.9 mm distal to the capitate's proximal pole (2 mm × 0.95; R19a measured the scaphoid's and lunate's axes 1.6–3.6 mm from the pole).
  - **Hand:** keeps the builder's wrist centre, the capitate head. It lies 3.8 mm distal to the pole (1.4 mm radial, 0.8 mm volar), where the hand's measured flexion axes cross: 4.0–4.7 mm × 0.95 = 3.8–4.5 mm distal, with 1.5–2.1 mm median scatter.
  - The two centres are 2.5 mm apart.
- **How the hand is joined.** Two forms were built:
  - **Beside the hand (default).** The hand keeps turning on the radius about the capitate head. The row's turns hang from the radius after every other link, so no other link changes. This is what R19a measured: the hand's axes against the radius cross near one point in the capitate head (section 3.5 there), and the row turns about its own centre. The midcarpal joint is the row's motion relative to the hand. **What it leaves out:** the hand's load path through the row (the hand's joint force reaches the radius directly); stage 2's cartilage contact supplies it.
  - **In series** (`ArmDefinition::with_series_wrist`, off). The hand hangs from the row: two driven turns at the midcarpal centre undo the row's turn, then the hand's two free turns follow. The hand's orientation is still exactly its coordinates', and its centre travels with the row by up to 2.4 mm over the poses tested. The wrist's wrap cylinders centred on the hand's joint are carried by the row.
- **Toggles:** `with_rigid_wrist()` removes the section (the model before this round); `with_series_wrist()` turns on the series form; `with_row_coupling(..)` replaces the coefficients for sensitivity runs over the measured spans.

### 3.2 Validation (`crates/biomech_arm/tests/carpus.rs`, 5 tests; 2 unit tests in `carpus.rs`)

| Target | Source | Model | Verdict |
|---|---|---|---|
| Row FE per wrist FE (T-C1/T-C2, row = mean of scaphoid and lunate) | R19a 0.61 (lunate 0.45, scaphoid 0.77) | 0.610 of flexion and of extension | met (by construction; the row's rotation equals the coupling to 1e-12 at 20 poses) |
| Row FE per ulnar deviation; row RUD per RUD | R19a −0.70; 0.32 | −0.70; 0.32: a 0.77° turn per degree of ulnar deviation | met |
| Row share of flexion / extension (T-W3) | 0.46–0.70 / 0.37–0.75 (`wolfe2000`, `rainbow2012`, `stoesser2016`; R18d) | 0.61 / 0.61 | inside |
| Midcarpal share of deviation | 60–86 % (`kaufmann2005`) | 68 % | inside |
| Extreme-pose ratios (T-C11) | scaphoid 70–74 %, lunate 42–46 % (`rainbow2012`) | row 61 % | between the two bones, as a mean must be |
| Radiocarpal axes near the capitate's pole (T-C5) | 1.6–3.6 mm (R19a, `rainbow2012`) | 1.9 mm | inside |
| Hand axis in the capitate head | 4.0–4.7 mm distal to the pole, × 0.95 (R19a 3.5) | 3.8 mm distal | at the edge |
| Expected error against bones | 2.3–3.2° FE, 1.4–2.1° RUD per bone; ~6° RMS scaphoid against lunate (R19a 4.1) | the pooled fit's residuals: the coupling is that fit | as R19a |
| No new freedom; tendon paths kept | owner's approval | same coordinates; every muscle's length and moment arms at 20 poses × 45 muscles equal to the rigid wrist's **bit for bit**; mass matrix equal | met |

**Moment arms and wrist strength, before and after** (`atlas_forearm.rs`, unscaled, `delp1996`): unchanged, because the paths are the same to the bit.

| Direction | Before (rigid) | After (two-row) | Measured mean (SD) |
|---|---|---|---|
| Flexion, peak | 19.3 N·m at −50° | 19.3 at −50° | 12.2 (3.7) |
| Flexion at 40° | 15.7 | 15.7 | 12.2 (3.7) |
| Extension, peak | 7.6 at −45° | 7.6 at −45° | 7.1 (2.1) |
| Radial deviation | 11.8 | 11.8 | 11.0 (2.0) |
| Ulnar deviation | 17.9 (+3.8 SD) | 17.9 (+3.8 SD) | 9.5 (2.2) |

`wrist_strength_compared_with_measurements` still fails on ulnar deviation, as at the base. This round neither causes nor fixes it; the cause is FCU (line-model round wrist-hand). **Made the default:** it validates against R19a's targets and does not change wrist strength. The rule was to make it the default only if it did not make strength worse.

### 3.3 Why the series form is off (computed here)

- **Paths that fail.** With the hand hung from the row, three tendons' hand points pass inside their wrist cylinders somewhere in the range: FCU and both parts of FDS. The test checks this list.
  - Each cylinder's radius is the atlas tendon's closest approach to the wrist axis, set when the hand turned about that axis. FCU's pisiform point lies only 0.65 mm outside its cylinder at the reference pose.
  - Once the hand turns about a centre the cylinder does not share, the point dips inside: by 0.5–0.6 mm with the cylinders on the radius (FDS, FDP, FCU), and by 1.5 mm for FCU with them on the row (a script check, not committed).
- **What it needs.** The series form needs the wrist wraps re-derived for two joints. That belongs to the muscle owner's lane (Lane W this round).
- **Its centre is consistent too.** For parallel axes, turning 0.61 about the radiocarpal centre and 0.39 about the midcarpal centre is a turn about a point between them, to first order. So the series form can also match R19a's nearly fixed hand axis, if its midcarpal centre is placed about 1.5 mm further distal (R19a measured the midcarpal axes 5.4–8.2 mm from the pole) **(judgement)**.
- **FCU stays on the hand.** Inserting FCU on the pisiform, which rides with the row, was tried on paper. Through the coupling its ulnar-deviation moment arm would become about −0.70 × 15 + 0.32 × 19 ≈ −4 mm, that is, a *radial* deviator. In life the pisohamate and pisometacarpal ligaments carry its pull to the hamate and the fifth metacarpal. So FCU keeps its hand insertion, as R18d section 4.1 describes **(derived from the model's FCU moment arms)**.

### 3.4 What changes elsewhere

- **Drives on the default skeleton.** Every arm built from `arm.json` now has driven joints (before, only with `Girdle::Rhythm`). The tests that hold a weight, the tissue arm and the labs run through the drive code paths. The row is massless and its gradients touch only the two wrist coordinates, so their results should not move. The workspace run (section 5) is the check.
- **Bodies.** The arm has one more body, `proximal_row`. The hand draws 23 meshes instead of 27. Its link index and every other link index are unchanged.
- **Muscles.** The muscle entries in `arm.json` are untouched (Lane W's). The builder adds the `carpus` section after the muscles are built, so their slack lengths are calibrated as before.

## 4. Plan for stage 2: the eight-bone carpus with ligaments and cartilage contact

**Goal.** Eight carpal bodies, each with its own pose, held by tension-only ligaments and cartilage contact, moved first by the measured hand pose and later by the muscles. Each step is a toggle and becomes the default once it validates.

### 4.1 Steps

1. **Geometry.**
   - Use the re-seated atlas bones (`carpus_seating.json`, adopted) or, better, the CT meshes. The ligament footprints are finer than the atlas's 110–335-vertex meshes resolve (R19a 5.1).
   - Decide first whether the hand moves to its seated place (section 2.3).
   - Add the participants' metacarpals (in the local download) to give the carpometacarpal joints CT windows.
2. **Kinematics-driven check.** Drive the eight bodies by the measured hand pose with the two-row coupling, extended per bone. This needs:
   - the scaphoid's and lunate's own coefficients (T-C1, T-C2);
   - the triquetrum, hamate and pisiform from the Brown database (T-C10).

   It sets the reference against which the mechanical model is judged. No new data needed beyond Brown.
3. **Contact.**
   - Cartilage layers on each articular surface, with a contact law: the calibrated pressure–overclosure law of `andreassen2026`, or Mooney–Rivlin C10 4.1 / C01 0.41 MPa borrowed from other joints (`marques2021`).
   - The project's existing contact machinery (the elbow's cartilage layers, `cartilage_layers.rs`) is the pattern to follow.
4. **Ligaments.**
   - About 11–20 tension-only lines (R18d section 6): SLIL, LTIL, the dorsal and volar extrinsics, the RSC membrane.
   - Toe strain 0.03, stiffness 10–150 N/mm. These are model inputs, not measurements (`andreassen2026` calibrated them per subject).
5. **Validation, driven by the measured hand pose:** T-C1 to T-C11 bone by bone (table below). Then with muscles: the wrist's moment arms and strength as now.
6. **Loads.** FCU through the pisiform and its ligaments to the hamate and Mc5; the ulnar share of axial load (T-F7, about 18 %, `palmer1984` as quoted).

### 4.2 Validation targets (R19a section 4.2)

| Id | Target | Value | Source | Data in hand? |
|---|---|---|---|---|
| T-C1 | Scaphoid FE and RUD per wrist FE and RUD | 0.77, −0.71; −0.06, 0.37 (RMS 2.3 / 1.4°) | R19a (2 participants) | yes (committed) |
| T-C2 | Lunate, the same | 0.45, −0.68; 0.00, 0.27 (RMS 3.2 / 2.1°) | R19a | yes |
| T-C3 | Trapezium and trapezoid against capitate | within 2.8–3.6° RMS | R19a; `akhbari2019` (~3°) | yes |
| T-C4 | Scapholunate relative rotation | 5.7° RMS, up to 16° | R19a; `stoesser2016` | yes |
| T-C5 | Radiocarpal helical axes | within 1.6–3.6 mm of the capitate's proximal pole | R19a; `rainbow2012` | yes |
| T-C6 | Midcarpal axis obliquity | 44–68° from the FE axis | R19a | yes |
| T-C7 | Radiolunate patch, radial → ulnar deviation | ×2.0 to ×3.0 | R19a | yes (bone to bone only) |
| T-C8 | Patch-centre travel | 1.7–3.5 mm | R19a; `rainbow2012` | yes |
| T-C9 | Scaphoid in loaded grip | about 7° more extended than unloaded coupling predicts | R19a (1 participant) | yes |
| T-C10 | Population spread of every carpal bone, incl. triquetrum, hamate, pisiform | RMSE 2.7–6.0° (FE), 2.2–5.0° (RUD) | `akhbari2019` | **no**: Brown database (SimTK login; the owner is obtaining it) |
| T-C11 | Extreme-pose ratios | scaphoid 70–74 %, lunate 42–46 % of the capitate | `rainbow2012` | yes (published numbers) |

### 4.3 What is missing

| Need | Status | Where it could come from |
|---|---|---|
| Triquetrum, hamate and pisiform kinematics; the population spread; flexion against extension coefficients | not in the open 4-D CT set | Brown carpal database (`akhbari2019`; 120 wrists, MIT): **Access needed**, the owner is getting a SimTK account |
| Where the hand sits on the radius | three wrists say 5.2 mm from the atlas (section 2.3) | owner decision; Brown's 120 neutral poses would give the population range |
| Carpometacarpal joint spaces | not in the committed subset | the participants' metacarpal meshes, already in the local download (CC BY; small to add) |
| Carpal ligament stiffness and slack length | model inputs only (10–150 N/mm); SLIL and LTIL failure loads by abstract | R18d section 6; a tensile-test search (library) |
| Ligament footprints on the bones | none in an open text | Berger 2001; Berger and Landsmeer 1990 (**Access needed**, R18d) |
| Ligament and cartilage geometry | open FEBio meshes of radius, scaphoid, lunate, capitate with cartilage and ligaments | `marques2021` (Zenodo 5607291, CC BY 4.0, 488 MB), not yet downloaded |
| Carpal cartilage thickness | never measured; bone gaps 0.55–1.05 mm bound the summed layers | library search (R18d 4.4); `miyamura2020` gives the radius side, 0.70–0.75 mm |
| Cartilage contact law for the carpus | borrowed constants or a calibrated law | `andreassen2026`; `marques2021` |
| Wrist wraps for two joints in series | the series form needs them (section 3.3) | the muscle lane's builder |

## 5. Tests and checks

- New: `crates/biomech_arm/tests/carpus.rs` (5 tests, all pass) and two unit tests in `crates/biomech_arm/src/carpus.rs` (pass).
- `atlas_forearm.rs`: 11 pass. `wrist_strength_compared_with_measurements` fails on ulnar deviation (+3.8 SD), as at the base.
- Scripts:
  - `carpus_reseat.py`: run from scratch, it reproduces the committed `carpus_seating.json`;
  - `andreassen_manifest.py`: 71 of 71 files match;
  - `r19a_carpal_kinematics.py` 322 of 322 and `r19a_atlas_carpus.py` 452 of 452 on the committed copy.
- `arm_builder` rebuilt: only `arm.json` changed, by the added `carpus` section; `arm_builder --check` passes.
- `sources.py check` passes.
- `cargo clippy -p biomech_arm -p arm_builder --all-targets`: clean.
- **Workspace tests** (measure profile): 1,189 pass and 9 fail, the base's nine. They are wrist strength (ulnar deviation), the supraspinatus fibre range, the atlas 2 kg curl (stray 0.22°, as at the base), the two real-elbow tests (fibre work 8.686 against the quoted 8.667 J) and four chapter worked-example tests in `biomech_labs`.
  - The first run found eight more failures caused by this round, now fixed:
    - `every_arm_lab_draws_each_bone_of_the_model_file_once`: the row is now listed just after the radius, so the meshes keep the model file's order;
    - seven `kenoma_desktop` replay tests: recordings made before this round build arms without the row. The new `Arm::carrier` places the row's bones with the hand there, used by the labs' bone placement and the replay.
  - The affected targets were re-run and pass (`biomech_labs --test arm` 21, `kenoma_desktop --test replay` 7, `carpus` 5).
- **Other checks:** `cargo clippy --workspace --all-targets` is clean; `./book/build.sh` (WASM) built; labcheck: 100 laboratories, 0 failed.

## 6. For the owner

1. **Move the hand to its seated place?**
   - Three wrists put the atlas hand 4.3 mm ulnar, 2.4 mm dorsal and 1.8 mm proximal on its radius.
   - Moving it would make the carpus, its joint spaces and the carpometacarpal joints consistent. It also moves the wrist's joint centre and every hand-side tendon point, so the wrist's validated moment arms and strength have to be re-checked.
   - It is a joint change for the muscle lane and this one. A decision is better made with the Brown database's population range.
2. **The series form.** Keep the default beside the hand (it matches the measured nearly fixed hand axis) until stage 2's contact supplies the load path? Or have the wrist wraps re-derived for two joints and make the series form the default?
3. **One pooled flexion coefficient** is used, as instructed, until the Brown database arrives.
4. **The re-posing rule** (10°, consistent in direction) re-posed five bones, including three of the distal row. Accept it, or limit re-posing to the proximal row?

## Sources

Every value cites a registered id except these:

| Proposed id | Citation | DOI / URL | Licence | Read | Used for |
|---|---|---|---|---|---|
| `brinkhorst2020` (proposed by R19a) | Brinkhorst M, Foumani M, van Rosmalen J, Selles R, Hovius S, Strackee S, Streekstra G (2021). Quantifying in vivo scaphoid, lunate, and capitate kinematics using four-dimensional computed tomography. Skeletal Radiol 50(2):351–359 | 10.1007/s00256-020-03543-4 | CC BY 4.0 | full (R19a) | the sign of the row's extension in ulnar deviation, named in the register entry `spec.toml:carpus.fe_per_rud` |
| `marques2021data` (proposed by R19a) | Marqués R et al. (2021). Proximal carpal row FEM model in FEBio. Zenodo record 5607291 | zenodo.org/records/5607291 | CC BY 4.0 | record only | stage 2 plan |
