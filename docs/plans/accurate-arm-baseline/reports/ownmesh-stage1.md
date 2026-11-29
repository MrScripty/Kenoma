# Own-mesh stage 1: the humerus, ulna and radius of nine MULTIS donors, segmented, meshed and measured

Written on 2026-11-28 by the own-mesh lane, stage 1 of R22a (`r22a-own-mesh-pipeline.md`), on branch `worktree-agent-a974b3690a7ea3b54` from `feature/accurate-arm-baseline` at `b0dba0d4`. Research pipeline only: no Rust, book or proof file was touched. One helper fetched the ISB paper; its text-extraction failed, and the definitions below were read from the PDF here.

**Labels.**
- **Computed here** marks `tools/research/ownmesh1/`. Every number below is in `tools/research/ownmesh1/out_tables.txt`, which `tables.py` (standard library) writes from the per-donor JSON in `out/`.
- **Constructed** marks a rule chosen here. **(judgement)** marks a reading of the evidence.
- **R24b** means the same rules applied to R24b's elbow and wrist slabs (`../r24b/out_elbow_wrist_ct.json`).

## Summary

1. **Data.** The whole-arm CT of all nine MULTIS in vitro donors (CC BY 4.0, `multis-simtk`, `schimmoeller2020`): 4 F, 5 M, 39–65 y (51.8 ± 8.9), right arms, elbow straight; 0.31–0.56 mm pixels, 0.6 mm slices, 690–870 mm long.
   - **Every scan holds the whole humerus, head included, and the whole hand.** R22a's note "the humerus is potted proximally, so there is no head" does not hold for these files. The fixture and its potting sit above the head and are dropped.
2. **Segmentation.** R24b's seeded watershed, run on the whole arm at once (`segment.py`, 1–3 min and 12 GB RAM per donor).
   - The humerus, ulna and radius are one piece each in all nine donors.
   - In the shaft, the cortex above 550 HU closes round the lumen in 95–100 % of axial slices.
   - The ends are closed by cortex (≥ 400 HU within one voxel) over 66–99 % of their surface.
   - Labels are in `local/research-data/ownmesh1/` (`.nii.gz`, 2 MB each).
3. **Hand bones: not resolved bone by bone.** At R24b's merge rule the carpal and carpometacarpal joints are bridged by bright voxels over more than 8 mm². No single merge level both separates the carpals and keeps the osteopenic epiphyses whole (section 2.3).
   - Each donor's labels hold 5–15 unnamed hand groups. The proximal carpal row is often separate. The distal row, metacarpals and fingers are mostly one group of 25–59 cm³.
   - Not meshed, not measured.
4. **Meshes.** Volume-keeping smoothing (Gaussian 0.5 mm, level 0.5), resampled to 1.3 mm edges, then marching cubes, in each CT's world frame (RAS mm).
   - 27 binary PLY files, 17.8 MB in all, committed in `models/imaging/multis-invitro/bones/` with MULTIS credited.
   - All 27 are closed and edge-manifold, one piece each, with mesh volume 98.4–99.7 % of the voxel volume. Four have one to three handles (section 3).
   - A rerun is byte-identical.
5. **Frames.** ISB frames (`wu-isb-upper-limb-2005`) for every bone, with their landmarks: GH, EL, EM, RS, US, dome, coronoid and olecranon tips. A posture-free substitute is used where the ISB needs the forearm in neutral (section 4).
6. **Measurements, n 9** (mean ± SD; F; M; atlas z):
   - **Humerus H1:** 324.0 ± 33.6 mm (F 302.0; M 341.6); atlas 309.8 (−0.4).
   - **Head sphere radius:** 24.80 ± 2.37 mm; atlas 23.27 (−0.6).
   - **TEW:** 65.7 ± 6.9 mm; atlas 63.2 (−0.4); `murray2000` 62.0 ± 5.3.
   - **Ulna M1:** 266.3 ± 25.7 mm; **radius M1:** 248.9 ± 25.4 mm; the atlas is −0.4 on both.
   - **Ulna − radius:** 17.40 ± 2.48 mm; atlas 17.60.
   - **Elbow end:** olecranon projection 29.75 ± 1.72 mm (atlas −4.0 SD); span 27.40 ± 1.51 mm; coronoid −2.35 ± 0.92 mm; trochlear groove 9.88 ± 1.03 mm; capitellum 11.50 ± 1.30 mm.
   - **Distal end:** ulnar styloid 2.54 ± 1.79 mm (ulna's axis); variance −0.92 ± 2.90 mm; radial styloid 7.92 ± 1.79 mm.
7. **Against R24b.** Of the 144 donor readings in millimetres that both rounds made (16 quantities × 9 donors), 131 agree within 0.6 mm.
   - Of the other 13, eight are 005 and 006, where **R24b's wrist slabs cut the radial styloid off**, by 6 and 4 slices.
   - Four are the radial styloid beyond the rim: 004 −1.06, 008 +0.6, 009 +1.06 mm. Its rim moves with the radius's distal-shaft axis.
   - One is the rim-plane coronoid relation in 012 (+0.74).
   - Of the angles, the notch arc moves by up to 10.1° (006): R24b found that rule fragile too.
   - In those two donors the radius M1 rises by 3.3 and 2.0 mm. Over nine donors the length difference falls (18.05 → **17.40**) and the radial styloid beyond the rim rises (7.23 → **7.92**).
   - The joint fit's other MULTIS relations reproduce: styloid 2.54, span 27.41, olecranon 29.75, both coronoid relations, notch arc.
8. **For stage 2** (section 7): a genus-0 template fitted to each bone by our own non-rigid registration. The ISB frames serve as the rigid start and the landmarks as constraints. Then Procrustes and PCA. The meshes, frames and landmarks it needs are committed.

## 1. Data and environment

- **Inputs.** `local/research-data/multis-ct-full/<donor>/CMULTIS<donor>-1_WA_CT.nii`: 9 files, 6.0 GB, fetched and verified by the lead (`../r24b/manifest.json`; sha256 re-pinned in `ownmesh1/manifest.json`).
  - Terms as R24b section 1: CC BY 4.0, "for any purpose, even commercially", no added restriction. The credit asked is MULTIS on SimTK, A. Erdemir and colleagues, Cleveland Clinic Foundation.
  - The MRI series were not used in this stage.
- **Reading.** NIfTI int16, no scaling (`scl_slope` NaN; HU as stored, minimum −1024).
  - Volumes are read as (z, y, x) with z rising proximally, so R24b's slice numbers apply unchanged.
  - Affines are diagonal, `L, P, S` axis codes. Donors 011 and 012 carry only a qform.
- **Environment.** `.tools/seg-env` (SimpleITK, itk-elastix, scipy 1.18.1, scikit-image 0.26.0, nibabel 5.5.0, numpy 2.5.5), `python -I`. Nothing new was installed.
- **Cost.** At the 45 W CPU limit, under the session's other load:
  - the whole rebuild (`run.sh`: segmentation, checks, meshes, measures and images for nine donors, plus the atlas) took 30.7 min wall time and 11.9 GB peak RSS;
  - the atlas measure alone takes about 9 min.
- **Disk.** Labels, check images and sensitivity runs use about 0.1 GB in `local/research-data/ownmesh1/`. The repository disk had 26–34 GB free throughout.

## 2. Segmentation (`segment.py`)

### 2.1 The rule

R24b's rule (`../r24b/boneseg.py`, whose docstring explains why a threshold fails on these osteopenic ends), with these changes (constructed):

1. **The arm.** The 3-D piece above −500 HU, on a 2× subsampled grid, that holds the most soft tissue (−200 to 150 HU), dilated 4 voxels. It keeps the calibration phantom, the rods and the table out.
2. **Flood.** scikit-image's watershed on −HU from R24b's markers (bone above 550 HU, eroded once, pieces of 20 voxels or more), inside the voxels at or above 200 HU, 6-connected.
   - This is the continuous form of R24b's 20 HU-step flood.
   - The elbow and distal readings agree with R24b's to 0.0–0.6 mm where the bones are the same (section 5.2).
3. **Anchors.**
   - The humerus: the largest region 180 mm proximal of R24b's elbow-slab start.
   - The ulna and radius: the two largest regions midway between R24b's wrist and elbow slabs.
   - The ulna is the one reaching further proximally.
4. **Merge.** As R24b (MERGE 330 HU, strongest pass first, humerus and forearm never joined).
   - The radius and ulna are split slice by slice from their anchor slice, proximally and distally, by 2-D watersheds.
   - In 009 the two shafts never touched brightly enough to merge. The split then works on their two groups together.
5. **Holes.** R24b's slice fills, in three orientations, except for two parts that keep R24b's axial-only elbow rule: the humerus's distal half (so the olecranon fossa is not closed over the olecranon) and the ulna's proximal half (so the notch is not closed).
   - The whole radius is filled in all three orientations. With the axial fill alone its osteopenic head kept marrow tunnels.
   - Gaps of up to four slices along z are then closed. These were dark lines in the first check images, where one slice's ring was open.
6. **Leftovers.**
   - A group with no anchor that lies half or more inside a long bone's filled outline joins that bone. None did in the final run.
   - Groups whose centre lies more than 30 mm proximal of the forearm's distal end are dropped: the fixture and its potting over the head, 16–189 cm³, and skin markers.
   - The rest are the hand's groups, labels 10 and up.

### 2.2 Checks (`quality.py`; `ownmesh1_quality.csv`)

| Check | Humerus | Ulna | Radius |
|---|---|---|---|
| Pieces (6-connected), all nine | 1 | 1 | 1 |
| Volume, mean ± SD (cm³) | 197.4 ± 62.0 | 60.8 ± 18.9 | 53.5 ± 18.5 |
| Shaft slices (20–80 %) whose cortex above 550 HU closes round a lumen | 96.8–100 % | 95.5–100 % | 100 % |
| End surface with cortex ≥ 400 HU within one voxel, distal 15 % | 83–98 % | 68–97 % | 68–95 % |
| Same, proximal 15 % | 70–96 % | 69–99 % | 66–89 % |

- **Joints.** The brightest touching voxel pair between the humerus and the forearm bones is 256–755 HU.
  - Above MERGE (008: 755; 009: 571), the anchor groups, not the passes, keep the bones apart, as R24b found.
  - Radius–ulna contacts are 442–1104 HU. The split, not the pass, divides them.
- **By eye** (`checkimg.py`, local only): coronal and sagittal planes of the elbow, wrist, hand and humeral head, and label projections, for all nine donors.
  - The elbows and wrists are as R24b's.
  - Two flaws are not fixed:
    - **Humeral head pockets.** At the greater tuberosity of 009 some surface bone lies under 200 HU and is left out, as shallow pockets in the head's outline. Its proximal cover is the lowest, 70 %; 005's is next at 73 %, and its head was not inspected for the same flaw.
      - No bone voxel above 300 HU within 1 mm of any donor's head sphere is outside the humerus, so the fixture took no part of a head.
    - **Ring test.** The 400 HU ring test fails in 14 % of 007's radius slices. There the lumen holds trabecular bone above 400 HU, so the largest piece is no ring; at 550 HU all slices pass.
- **Reproducible.** Re-segmenting 004 from the CT gave identical voxels and an identical `.nii.gz`. Re-meshing it gave byte-identical PLY files.
  - The labels are pinned by the sha256 of their raw voxels (`seg.json`, `manifest.json`), because gzip headers can differ between nibabel versions.

### 2.3 The hand

- **What the CT shows.** The joints of the fingers, the radiocarpal joint and the proximal carpal row separate at R24b's rule (pass ≤ 330 HU). The distal carpal row and the carpometacarpal joints do not.
  - On 004 (`scratch` test, removed), 8 mm² or more of each such joint's contact lies above 400 HU.
  - Raising MERGE to 450–600 HU splits the carpus, but it also splits the metacarpal heads and the radius's distal epiphysis from their shafts. Their cortical links in these osteopenic bones are no brighter than the bridged joints.
  - The group count rises steadily from 5 (330 HU) to 89 (700 HU) with no plateau at the 27–30 bones a hand has.
- **Result.** 5–15 groups per donor, the largest 24.8–59.4 cm³, holding the distal row, the metacarpals and most phalanges.
- **(judgement)** At 0.6 mm slices on these 39–65-year-old specimens, the CT does not resolve the distal carpal row by intensity alone. Per-bone hand labels need seeds per bone (as `jr7`'s `mri_seeds.csv`) or a carpal shape model as a prior: the Brown carpal database is R22a's stage 1b.
- **Not meshed and not measured.** The anatomy-not-optional rule is unaffected: nothing in the model changes.

## 3. Meshes (`mesh.py`; `models/imaging/multis-invitro/bones/d<donor>_<bone>.ply`)

**Rule (constructed):**
1. The bone's label: the largest 26-connected piece, enclosed cavities filled (none were found).
2. Smoothing that keeps the volume: a Gaussian of σ = 0.5 mm on the 0/1 mask, surface at the 0.5 level.
3. **Decimation to a stated edge:** the field is resampled trilinearly onto an isotropic 1.3 mm grid and extracted by marching cubes (Lewiner). The largest surface piece is kept.
4. Vertices are in the CT's world frame (nibabel affine, RAS mm), float32. Triangles turn outward. A header comment credits MULTIS (CC BY 4.0) and names the rule.

**Size.** At 1.0 mm edges 9 × 2.9 MB (26 MB); at 1.2 mm 21.0 MB; at **1.3 mm, 17.8 MB** (the 20 MB limit); 0.6–1.4 MB per file.

**Checks** (`out/meshes.jsonl`):

| Quantity | Value |
|---|---|
| Closed, edge-manifold, one piece | 27 of 27 |
| Mesh volume / voxel volume | humerus 0.994–0.997, ulna 0.986–0.992, radius 0.984–0.993 |
| Edge length, mean (5th–95th percentile, mean over meshes) | 1.27 mm (0.26–1.89) |
| Triangles | 17,708–71,692 |
| Euler characteristic 2 (sphere) | 23 of 27. Not 2: 007 and 009 humerus 0, 010 humerus −2, 010 radius −4 (1–3 handles) |
| Surface pieces dropped | 008 ulna 11.1 mm³ (a thread cut by the blur); others ≤ 0.1 mm³ |

- **The handles.**
  - The voxel masks have small handles. In the humerus they sit 86–93 % of its length from the distal end and in the distal 3 % (computed here: Euler numbers of 20 mm windows). (judgement) Thin cortex perforated by vessels at the metaphyses.
  - Whether a mesh keeps one depends on how the 1.3 mm grid falls: re-cropping the same mask changed 009's humerus from 0 to 2.
  - A one-voxel closing does not remove them reliably.
  - (judgement) Repairing them is stage 2's work: a genus-0 template fit removes them by construction.
- **The 0.3–1.6 % volume loss** is (judgement) the smoothing's shrinkage at convex, thin features (the styloids, the radial head's rim). It is larger in the thinner bones.

## 4. Anatomical frames (`landmarks.py`; `out/d<donor>_measure.json`, `isb_frames`, `landmarks_world`)

Read in `wu-isb-upper-limb-2005` (pp. 983–990). For right arms: Y proximal, X anterior or volar, Z to the right, so X = Y × Z.

| Bone | Definition used | Source and deviation |
|---|---|---|
| Humerus | O = GH; Y from the midpoint of EL and EM to GH; X normal to the plane of EL, EM and GH, forward; Z = X × Y | ISB option 1 (2.3.4). Option 2 needs the forearm flexed 90° and pronated, which these straight arms are not. The ISB advises option 1 when the forearm is not available. |
| | **GH**: centre of a sphere fitted to the proximal 30 mm, refitted 8 times on points within 1.5 mm | "estimated by regression or motion recordings", with CT named as an alternative (2.2). Constructed. |
| | **EL, EM**: the two ends of the TEW diameter (section 5.1); lateral is the end nearer the radius | ISB: "most caudal point" on each epicondyle, undefined for a bone without posture. The prominences are used (constructed). |
| Radius | O midway between the distal end (centroid of the distal 6 mm) and the head's top (centroid of its proximal 3 mm), at the section centroid; Y from the distal point to O; Z square to Y in the plane of the radial styloid tip, the sigmoid notch's base (radius points within 3 mm of the ulna in the distal 25 mm) and O, towards the styloid; X = Y × Z | Wrist section 4.3.1. The ridge between the scaphoid and lunate fossae is stood for by the distal 6 mm's centroid (constructed). |
| Ulna | O midway between the dome's level and the coronoid tip's level, at the section centroid; Y from the dome's centre point (jr13 rule) to O; X from the olecranon tip towards the coronoid tip, square to Y (volar); Z = X × Y | Wrist section 4.3.2 for O and Y. The ISB's X_u is "parallel to X_r when the radius is in neutral forearm rotation", a posture these forearms (18–111° by R24b's proxy) do not have, so X is taken from the bone itself (constructed). |

- **Checks.** All pass on all nine donors and the atlas:
  - the humerus's X points away from the olecranon;
  - the humerus's and ulna's Z point towards the radial head;
  - the ulna's X goes the humerus's way, since the elbows are straight.
  - So no image is mirrored, and every arm is a right arm.
- **Not given.** The carpal and hand frames, since the bones are not separated, and the forearm frame (2.3.6), which can be built from the landmarks given (US, RS, EL, EM).

## 5. Measurements (`measure.py`; `ownmesh1_donors.csv`, `ownmesh1_summary.csv`)

### 5.1 Rules

- **Forearm and elbow end.** R24a's `elbow_end_ct.measure` and R24b's `extras` and `distal`, imported unchanged.
  - They run on the boundary voxels of each whole bone, in R24b's (z, y, x) mm frame.
  - The long axes come from the outlines in every 8th slice.
  - R24a's `near` (a Python grid search) is replaced by a k-d tree that keeps its exact squared-distance test. With it the atlas row reproduces R24b's to the last printed digit.
- **Humerus** (constructed):
  - **H1** both as the extent along the principal axis and as the largest chord from the proximal to the distal tenth (the osteometric board).
  - **Head:** as GH (section 4).
  - **TEW:** R22a's prototype rule. The distal shaft's axis through 2 mm section centroids 50–110 mm above the distal end; the largest distance between the distal 50 mm's points projected on its normal plane, plus a pixel.
- **The atlas row.** BodyParts3D 4.0 FJ3368, FJ3349 and FJ3391, seated as `models/arm/elbow-seated.json`, through R24b's `atlas_row` plus the same humerus rules.

### 5.2 Results (n 9: 4 F, 5 M, 39–65 y)

| Quantity (mm unless stated) | Mean ± SD | F (4) | M (5) | Atlas (z) | R24b slabs | Max per-donor change from R24b |
|---|---|---|---|---|---|---|
| Humerus H1, largest chord | **324.0 ± 33.6** | 302.0 | 341.6 | 309.8 (−0.4) | – | – |
| Humerus, extent on its axis | 323.5 ± 33.5 | 301.6 | 341.1 | 309.4 (−0.4) | – | – |
| Humeral head sphere radius | **24.80 ± 2.37** | 22.51 | 26.63 | 23.27 (−0.6) | – | – |
| Transepicondylar width | **65.7 ± 6.9** | 59.4 | 70.7 | 63.2 (−0.4) | – | 005–007 against R22a's prototype: +0.2, +0.4, +0.5 |
| Trochlear groove least radius | 9.88 ± 1.03 | 9.58 | 10.11 | 8.27 (−1.6) | 9.88 | 0.41 |
| Capitellum sphere radius | 11.50 ± 1.30 | 10.56 | 12.25 | 10.09 (−1.1) | 11.47 | 0.22 |
| Ulna M1 (extent) | **266.3 ± 25.7** | 250.5 | 278.9 | 255.1 (−0.4) | 266.4 | 0.6 |
| Radius M1 (extent) | **248.9 ± 25.4** | 232.7 | 261.8 | 237.5 (−0.4) | 248.3 | 3.3 (005) |
| Ulna M1 − radius M1 | **17.40 ± 2.48** | 17.81 | 17.07 | 17.60 (+0.1) | 18.05 | 3.86 (005) |
| Ulnar styloid beyond the dome, ulna's axis (jr13 rule) | 2.54 ± 1.79 | 1.51 | 3.36 | 0.44 (−1.2) | 2.55 | 0.56 |
| Same, neck rule | 1.90 ± 1.60 | 1.01 | 2.61 | 0.59 (−0.8) | 1.87 | 0.22 |
| Same, radius's distal-shaft axis | 2.74 ± 1.81 | 1.77 | 3.52 | 2.08 (−0.4) | 2.72 | 0.17 |
| Ulnar variance (jr13 rule) | −0.92 ± 2.90 | +0.06 | −1.70 | +2.76 (+1.3) | −1.13 | 0.65 |
| Radial styloid beyond the distal rim | **7.92 ± 1.79** | 6.38 | 9.16 | 7.71 (−0.1) | 7.23 | 4.63 (005) |
| Olecranon tip beyond the radial head's top, ulna's axis | 29.75 ± 1.72 | 29.02 | 30.34 | 22.86 (−4.0) | 29.78 | 0.53 |
| Coronoid tip beyond the head's top, ulna's axis (+ distal; "radial head height") | −2.35 ± 0.92 | −2.35 | −2.35 | +1.07 (+3.7) | −2.32 | 0.13 |
| Coronoid beyond the head's rim plane (Doornberg rule) | −2.30 ± 1.19 | −1.94 | −2.59 | −0.08 (+1.9) | −2.42 | 0.74 |
| Olecranon tip to coronoid tip, ulna's axis | 27.40 ± 1.51 | 26.67 | 27.99 | 23.93 (−2.3) | 27.46 | 0.58 |
| Trochlear notch arc (°) | 190.2 ± 7.8 | 193.8 | 187.3 | 187.7 (−0.3) | 189.6 | 10.1 (006) |
| Flexion axis to forearm axis (°) | 86.8 ± 2.7 | 87.4 | 86.4 | 80.0 (−2.5) | 87.0 | 1.8 |
| Rotation proxy (°) | 63 ± 33 | 63 | 63 | 18 | 63 | 2 |

Per-donor values are in `ownmesh1_donors.csv`.

**Readings:**

1. **The slab truncation (computed here).**
   - The radius's most distal slice lies below the first slice of R24b's wrist slab in 005 (234 against 240) and 006 (271 against 275). R24b used joint round 12's slabs for those two donors.
   - So R24b's radius lacked the styloid's last 3.6 and 2.4 mm.
   - Whole bones give, for 005 and 006:
     - radius M1 243.0 and 239.4 (R24b 239.6 and 237.4);
     - ulna − radius 18.01 and 20.15 (21.87 and 22.16);
     - radial styloid 9.57 and 8.24 (4.94 and 6.87).
   - Checked by eye: 005's radius ends in its styloid, and the scaphoid is a separate group.
   - The other donors' slabs reach past the radius. R24b's readings stand for them, to within the 0.0–1.1 mm that the change of segmentation moves them.
2. **The joint fit's relations** (`../jr15/joint_fit.py`, as committed):
   - **These reproduce:** `styloid` (2.54 against 2.55), `olecranon_span` (27.41 against 27.46), the olecranon projection (29.75 against 29.78), the coronoid relations (−2.35 against −2.32; rim plane −2.30 against −2.42), the notch arc (190.2 against 189.6).
   - `difference`: MULTIS now reads 17.40 ± 2.48 (R24b 18.05 ± 3.17). The target's mean, 17.2 from four populations, is unchanged. Its SD, 3.17, is `hong2021`'s per-donor SD of 132 donors. MULTIS's own SD no longer equals it. (judgement) Keep `hong2021`'s SD; n 9 is small.
   - **Reported, radial styloid beyond the rim:** 7.92 ± 1.79 (n 9) replaces R24b's 7.23 ± 1.60. Atlas 7.71: −0.1 SD.
   - **`head_coronoid`** (0.57 ± 0.74, `doornberg2006`, `vanriet2007`): MULTIS reads −2.35 (−3.9 target SDs), as R24b found. Unresolved until Doornberg's full text (R24b item 3).
   - `radius_m1` and `ulna_m1` are `hong2021`'s proportions times the atlas's stature: not comparable with these donors' mean.
3. **Lengths against stature (computed here).**
   - The donors' M1 exceed `hong2021`'s proportions of their recorded stature (radius 0.139, ulna 0.149) by +10.3 ± 10.1 mm (radius) and +10.6 ± 10.5 mm (ulna).
   - The spread, ±10 mm, is `hong2021`'s regression error. The mean, 4 % long, is not explained.
   - (judgement) Possible causes: recorded statures of cadaver donors, or population. Record it, change nothing.
4. **Lengths against bone round 2's ends picked by eye** (every 8th slice, 4.8 mm apart, along z): whole − bone2 is radius +7.0 ± 3.1, ulna +1.8 ± 2.4 mm.
   - Bone round 2's radius ends were coarse: its 20–80 % fractions sit up to 12 mm (about 5 % of the length) off. Its walls were not re-measured here.
5. **The atlas against nine donors.**
   - Humerus length, head, TEW and the forearm lengths all lie at −0.4 to −0.6 SD.
   - The elbow-end findings of R24b stand: the olecranon projection at −4.0, the coronoid at +3.7.
   - The trochlea (−1.6) and capitellum (−1.1) are small, as R24b found. No change is proposed here.
6. **Sex.** Men are longer in every length (humerus +40 mm, forearm bones +28–29 mm) and wider (TEW +11 mm, head +4.1 mm). The elbow-end relations differ by less than 1.3 mm. With n 4 and 5, no sex split is proposed.

### 5.3 Sensitivity to the watershed's floor

The floor (STOP 200 HU) was re-run at 150 and 250 HU on 004, 008 and 012. Their pixels are 0.31, 0.34 and 0.56 mm. Largest |change| over the three donors (`out_tables.txt`):

| Quantity | STOP 150 | STOP 250 |
|---|---|---|
| Humerus H1, head radius | 0.3, 0.2 mm | 0.3, 0.3 mm |
| TEW | **7.3 mm** (004) | 0.3 mm |
| Trochlea, capitellum radii | 0.4, 0.3 mm | 0.2, 0.5 mm |
| Ulna M1 | 0.6 mm | 0.2 mm |
| Radius M1; ulna − radius | **3.0; 2.3 mm** (012) | 0.5; 0.3 mm |
| Olecranon projection; coronoid at the head's top | **1.7; 2.4 mm** (012) | 0.3; 0.3 mm |
| Coronoid at the rim plane | **5.9 mm** (008) | 0.4 mm |
| Olecranon span | 0.6 mm | 0.1 mm |
| Ulnar styloid, ulna's axis (jr13; neck) | 0.3; 0.3 mm | **3.2; 1.4 mm** (004) |
| Variance | 0.2 mm | 1.3 mm (004) |
| Radial styloid beyond the rim | **6.7 mm** (008) | **2.6 mm** (004) |
| Notch arc | 1.6° | 1.1° |

- **At 150 HU the flood leaks**, one donor at a time, into soft tissue next to thin cortex.
  - 004: the lateral epicondyle's ridge; the TEW's lateral end moves from 20 to 38 mm above the distal end.
  - 012: the radial head, which grows 2.9 mm proximally and moves both head relations.
  - 008: the radius's rim.
  - So 150 HU is too low for this rule. It is not an error bar for 200.
- **At 250 HU every length, width and elbow relation moves about 0.5 mm or less** (capitellum 0.51). This is the partial-volume uncertainty of those measures.
- **The styloid and rim readings are not robust.** 004's 5 mm ulnar styloid moves the jr13 rule by 3.2 mm, as R24b found (its section 4: "the styloid rules are fragile").
  - (judgement) Their SDs over nine donors (1.6–1.8 mm) already carry this. The joint fit weighs them with those SDs.

## 6. What is committed

- `tools/research/ownmesh1/`: the scripts, `README.md`, `run.sh` (rebuilds everything), the tables (`ownmesh1_donors.csv`, `ownmesh1_summary.csv`, `ownmesh1_quality.csv`, `out_tables.txt`), and the per-donor JSON in `out/` (measures with frames and landmarks, quality, mesh checks).
- `tools/research/ownmesh1/manifest.json`: sha256 of the 9 CT inputs, the 9 label maps (file and raw voxels; local only), the 27 meshes and the 4 tables.
  - `manifest.py` without `--write` re-checks them. On a checkout without the data, it reports the local files as missing without failing.
- `models/imaging/multis-invitro/bones/`: the 27 meshes (17.8 MB). Derived from MULTIS (Cleveland Clinic Foundation, simtk.org/projects/multis), CC BY 4.0. The changes (segmented, smoothed, resampled) are named in each file's header and in the manifest's `credit`.
- **Local only** (`local/research-data/ownmesh1/`): labels, `seg.json`, check images, logs.

## 7. What stage 2 needs (correspondence and shape models without ShapeWorks)

ShapeWorks, 3D Slicer and the GPU tools are not installed, by the owner's choice. Stage 2 is to be our own Rust code.

1. **Inputs, ready:** 27 closed meshes at 1.3 mm edges, the ISB frames and 11 landmarks per arm, all in each CT's frame. All arms are right arms, so there is no mirroring.
2. **Topology.**
   - Four meshes carry handles.
   - Correspondence by fitting one genus-0 template per bone avoids repairing them. The template could be a smoothed medoid donor, or the atlas bone remeshed.
   - Fitting methods (not yet researched or registered): non-rigid ICP with a falling stiffness, or coherent point drift.
   - Needs: a k-d tree (`kiddo`), sparse least squares (`nalgebra-sparse` or `faer`) and a mesh Laplacian.
3. **Start and constraints.**
   - Rigid alignment by the ISB frames, then landmark constraints during the fit: GH, EL and EM; RS and US; the dome; the coronoid and olecranon tips.
   - The size is kept, and scale is factored out only for shape-only statistics (R22a 3.3).
4. **Statistics.**
   - Generalised Procrustes, then PCA. Compactness, generalisation (leave one out) and specificity justify the modes kept.
   - **With n 9, at most 2–3 modes** can be supported (judgement).
   - The data policy asks for the mean as the default. The modes and each donor's scores, height, sex and age are kept for later personalisation.
5. **Validation per donor.**
   - The fitted template must reproduce the measures of section 5.2 within their partial-volume sensitivity (section 5.3).
   - Surface distance to the donor's mesh: (judgement) RMS under half an edge.
6. **Posture.** The forearms lie at 18–111° of rotation. Per-bone shape models are unaffected. The joint relations that depend on rotation (the coronoid against the radial head, the variance) need the rotation recorded with each donor.
7. **More subjects.** n 9 cadavers aged 39–65 is the limit of this stage.
   - R22a's stage 1b sets (Brown carpal 120, Utah shoulder, Kolz 20, later Wang 2026) add bones and population.
   - The hand needs seeds or the Brown carpal model as a prior (section 2.3).
8. **Cortex and marrow.** Not separated here. R22a 3.2's FWHM rule (bone round 2) can label them on the same labels for `biomech::bone`.

## 8. Checks run

- `run.sh` rebuilt everything from the CT; the measures were re-run after a frame-check fix, then `tables.py --write` and `manifest.py --write`.
- `python3 -I tools/research/ownmesh1/manifest.py <research-data>`: 49 of 49 match (9 CT, 9 labels, 27 meshes, 4 tables).
- `python3 tools/book/sources.py check`: 2,152 sources ok; 2,189 after merging `feature/accurate-arm-baseline` at `c353515e`.
- No Rust, book, lab or proof file was touched, so the workspace tests, clippy, `arm_builder --check`, the book build, labcheck and the proofs were not run (the brief: no cargo builds; disk).

## Sources

| Id | Citation | Use |
|---|---|---|
| `multis-simtk`, `schimmoeller2020` | MULTIS in vitro (Cleveland Clinic Foundation), CC BY 4.0 | the CT (note extended) |
| `wu-isb-upper-limb-2005` | Wu et al. 2005, J Biomech 38:981 | frames (note extended: sections 2.2.1, 2.3.4–2.3.6, 3.3.3–3.3.4, 4.2–4.3.5 read) |
| `murray2000` | TEW, 7 cadaver arms | comparison |
| `hong2021` | M1 proportions of stature; per-donor SD | comparison |
| `doornberg2006`, `vanriet2007` | the coronoid against the radial head | comparison (unchanged) |
| `bodyparts3d-2009` | the atlas | comparison |

No new source was registered.
