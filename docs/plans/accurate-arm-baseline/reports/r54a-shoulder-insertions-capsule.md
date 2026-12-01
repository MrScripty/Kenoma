# R54a: measured shoulder attachment sites and the capsule's humeral attachments, in landmark terms

Written on 2026-12-01 by research lane R54a, on branch `worktree-agent-a27c16e1646e551f9`, fast-forwarded to `feature/accurate-arm-baseline` at `02100d52` (own-mesh stage 5 merged).

**What this lane did.**
- It is a research lane for own-mesh stage 5's blocker 8 (`ownmesh-stage5.md` section 4).
- No model code, spec, model file or chapter changed. No cargo build was run.
- Five Python scripts in `tools/research/r54a/` read committed files and git-ignored downloads. Their derived outputs are in `tools/research/r54a/out/`.
- The proposed-site table is `reports/r54a-proposed-sites.csv`, written by `compare.py`.
- No helper agent was used.

**Labels.**
- **Measured**: a value a source prints, in a frame like ours.
- **Derived**: our arithmetic on measured points or values, including centroids in our frames.
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **abstract**: read only in an abstract. It is a lead, not a target.

**Words.**
- **Footprint**: the area on bone where a tendon or ligament attaches.
- **Centroid**: its centre of area.
- **GH**: the centre of a sphere fitted to the humeral head.
- **EL, EM**: the lateral and medial epicondyles.
- **AA, TS, AI**: the scapula's acromial angle, the root of its spine, and its inferior angle (the ISB's landmarks).
- **Articular margin**: the edge of the head's cartilage (the anatomical neck).
- **Articular axis**: the direction from GH to the middle of the cartilage.
- **Clock**: a position round the head seen face-on, 12 o'clock superior and 3 o'clock anterior on a right shoulder, as `dekker2020` reads it.
- **z**: (model − measured mean) / the between-specimen SD.
- **sites.rs's frame**: superior from the epicondyles' midpoint to GH, lateral along EM→EL made square to it, anterior = superior × lateral. Offsets are counted from a landmark.

## Summary

1. **The best measured source is already on disk: the Delft shoulder deposit (`veeger2024-4tu`, CC0).**
   - Its VU study digitised every shoulder muscle's attachments beside the same landmarks the model uses: GH (a sphere fit), EL, EM, AA, TS and AI.
   - Six right shoulders have element data: 4 men and 2 women, 74–90 y, embalmed, palpator digitiser.
   - Klein Breteler's cadaver l1091r adds 1 man of 56 y (`kleinbreteler1996`).
   - Each muscle's attachment centroid can therefore be put in sites.rs's own frames, on both the atlas and the mean bones.
   - Section 2 gives every humeral insertion and scapular origin (n 6–7), with the sexes weighted equally.
2. **The shaft insertions are measured well enough to place.** These are the deltoid's three parts, pectoralis major, latissimus dorsi, teres major and coracobrachialis.
   - Against the deposit (proposed proximal offsets scaled by humeral length), the model is off by these amounts:
     - **the rear (spinal) deltoid inserts 30 mm too far distally** (z −3.8 on the atlas, −3.7 on the mean bones);
     - the middle deltoid inserts 11 mm too distally (z −1.9);
     - **teres major lies 14 mm too high and 7–9 mm too far back** (z +1.4/−1.7; on the mean bones −2.1 anteriorly);
     - latissimus dorsi lies 8 mm (atlas) and 12 mm (mean bones) too far medially (z −1.9, −2.8);
     - pectoralis major and coracobrachialis lie within 1.3 SD.
   - The deposit agrees with `moatshe2018` (full; 5 F, 5 M) on the deltoid's distances to latissimus (60.6 against 58.5 mm) and to teres major (44.2 against 49.4).
   - It puts pectoralis major's centroid lower than Moatshe does (34 against 18 mm from latissimus). Moatshe's footprint is 46 mm long; `bois2020` and `ganokroj2022` measure 69–81 mm. That length explains the gap (section 2.3).
3. **The deposit's cuff centroids are not like for like, so they are not proposed as sites.**
   - Its head spheres have radii of 22.7–31.0 mm (men 27.2, women 23.7), against 23.3 mm on CT (`zhang2023-humerus`). With an error of that size, a few millimetres of GH error moves a cuff site across the head.
   - Placed by sites.rs's rule, the supraspinatus and infraspinatus centroids land on the atlas's and the mean bone's **articular cartilage** (51–75° from the articular axis, inside the margin).
   - The cuff needs a frame of its own (point 5).
4. **The capsule's humeral ends are placed by a rule that is not like for like.**
   - The builder puts them 75° from the direction **facing the glenoid at rest**. The measurements count from the **head's own articular margin** (`dekker2020`; `momma2018`; `zhang2023-humerus`). At rest these two directions differ by the head's inclination and retroversion.
   - Read against the head's own axis (constructed rule, section 3):
     - the superior glenohumeral and coracohumeral ends lie **12–19 mm inside the margin**, on the cartilage, on both bone sets;
     - the posterior capsule lies at the margin;
     - the anterior IGHL band lies **27–34 mm** past the margin, because its length is bisected to 47 mm. Measured, the inferior capsule reaches at most 20 mm (`sugalski2005`).
   - Measured, every band attaches from the margin outwards, 5.1–17.3 mm wide (`momma2018`, full).
5. **The proposal: a head frame (a new frame for sites.rs) for the cuff and the capsule; sites.rs's humeral frame, with length scaling, for the shaft insertions; the ISB scapular frame for the origins.**
   - Head frame: GH, the articular axis, the margin and a clock. Cuff and capsule sites are a clock and a distance beyond the margin (section 3.3).
     - Distances: from `momma2018`, `dugas2002` (now read in full), `mochizuki2008` and `gabardo2024`.
     - Cuff clocks: from van Beesel's human specimen (`vanbeesel2025`, one man), read in this frame.
     - Capsule clocks: `dekker2020`'s (abstract).
   - Two cuff findings stand however the frame is read:
     - **the model's teres minor sits at 10:50, against the measured 9:00.** It sits where infraspinatus does. The deposit agrees: 14 mm too far forward, z +2.7.
     - The upper subscapularis part ends 5–6 mm on the cartilage, at the limit of the rule's resolution (section 3.1).
6. **Scapular origins (the atlas scapula serves both bone sets):**
   - **supraspinatus's origin lies 30 mm lateral of the measured centroid and 13 mm low** (z +3.4, −2.6; n 6);
   - subscapularis's three parts average 26 mm above the measured centroid (z +3.8);
   - biceps short head lies 11 mm high (z +5.6, n 3 men, SD 1.9; weak);
   - the other nine origins lie within 1.8 SD.
   - These do not explain own-mesh stage 5's failures, which change only the humerus. They may bear on the long-standing supraspinatus fibre-length failure (row 19); that is judged, not run.
7. **Still unmeasured:** cuff footprint centroids relative to the head's centre and articular axis, on CT or MRI, by sex. Nothing found gives them. The best is one man (`vanbeesel2025`) and the deposit's 6 (2 women). The rest is in `data-requests.md` 1.R54a.

## 1. Sources

| Source (id) | n, sex, age | Method | Frame | What it gives | Like for like with sites.rs |
|---|---|---|---|---|---|
| VU study in `veeger2024-4tu` (`VUstudy_*.htm`) | 7 cadavers (5 M, 2 F), 70–90 y; right-shoulder element data for 6 (K1, K2, K6, K7 M; K4, K5 F); K3's are not in the files | Embalmed (the deposit's Mayo introduction: "embalmed specimen (Veeger et al, 1991)"); palpator digitiser, SD 0.96 mm a coordinate | Global (thorax at the jugular notch) with AC, AA, TS, AI, the GH rotation centre (a sphere fit, radius printed), EM, EL, olecranon | Each muscle element's origin and insertion point (6–15 elements a muscle) | **Yes** for the frame (the same landmarks). GH is a sphere fit, as in the model, but its radii (22.7–31.0 mm) exceed CT's, so the centre may sit deeper (judged near, not exact). EL and EM were palpated on the intact specimen. |
| Leiden cadaver l1091r (`kleinbreteler1996`, through `veeger2024-4tu`) | 1 M, 56 y | Embalmed; Delft shoulder model data file (`l1091_2024.dsp`, cm) | Thorax frame; nodes for the head centre, glenoid centre, AC, AA, TS, AI, EM, EL | Muscle element nodes; six glenohumeral ligament trusses (unlabelled in the file) | Yes (head-centre node, sphere radius 23.1 mm) |
| Mayo study in `veeger2024-4tu` (`Mayo_study_XYZ_1–4.htm`) | 4 fresh specimens, 48–81 y, sex not in the deposit | Electromagnetic digitiser, 6.4 mm RMS | Measurement frame with AC, AA, TS, AI, EL, EM; GH a **functional** rotation centre | Arm muscles only: biceps and triceps origins, coracobrachialis | Scapula yes; humerus no (functional GH; low accuracy); used as a check only |
| `moatshe2018` (new; full, author's copy) | 10 shoulders, 5 F 5 M, 52 y | Fresh-frozen; Romer arm | Centre-to-centre distances and distances to the bicipital groove's borders | Deltoid, pectoralis major, latissimus, teres major centroids relative to each other and the tuberosities' centres | Distances only. Our landmarks lack the tuberosities' centres and the groove, so they serve as a check (section 2.3). |
| `vanbeesel2025` (registered; Zenodo meshes, CC BY 4.0) | 1 M, 81 y | Dissection, footprints outlined, surface-scanned onto a CT humerus | Mesh of the whole humerus | Humeral footprints of supraspinatus, infraspinatus, teres minor, subscapularis, teres major | Yes in the head frame (section 3.2), n 1 |
| `zhang2023-humerus` (new; full, CC BY 4.0) | 80 humeri, 42 M 38 F, 46 y | CT | Head planes | Head arc angle and radius by sex | Gives the articular margin's angle from the axis, 75.9° coronal and 76.0° transverse (sexes equal) |
| `momma2018` (registered; full, CC BY 4.0) | Widths: 9 shoulders of 11 Japanese donors (4 M, 7 F), 83 y; not split by sex | Formalin; calliper | From the articular margin outwards | Capsule humeral attachment widths at six places (H1–H6), glenoid widths (G1–G5) | Yes (distance beyond the margin) |
| `dekker2020` (registered; abstract) | 10 shoulders; sex not in the abstract | Fresh-frozen; coordinate-measuring arm | Humeral clock face along the cartilage margin | SGHL 12:55–1:40, MGHL 2:10–3:35, AIGHL 4:05–5:10, PIGHL 7:40–8:50, CHL 11:55–12:40 (lengths along the margin 9.5–16.4 mm) | Clocks yes, if its 12 and 3 are ours (the clock's definition is not in the abstract: judged) |
| `dugas2002` (re-read in full; author's copy) | 20 limbs (10 pairs), 63 y, sex not reported | Fresh-frozen; Polhemus digitiser | Margin-referenced | Cuff sizes; the cuff's medial fibres lie within 1 mm of the margin over its anterior 2.1 cm, then up to 13.9 mm away at the inferior teres minor | Yes (distance from the margin) |
| `gabardo2024` (registered; full) | 12 shoulders, 6 Thiel donors (4 F, 2 M) | Calliper | Margin-referenced | Subscapularis 37.3 × 16 mm; 3.2 / 5.4 / 15.9 mm from the cartilage (superior / middle / inferior) | Yes |
| `mochizuki2008`, `curtis2006`, `nimura2012` (new), `sugalski2005` (new), `arai2008` (new) | 26 / 20 / – / 12 / 33 shoulders | Dissection | Margin, tuberosities, groove | Supraspinatus 6.9 × 12.6 mm, triangular, on the highest impression's front; infraspinatus 10.2 × 32.7 mm; capsule 3.5–9.1 mm wide under the cuff; inferior capsule up to 20 mm below the cartilage | Abstracts: leads |
| `naidoo2016` (new; full) | 80 shoulders, 40 donors (24 M, 16 F), 75 y | Calliper | Sizes only | The only per-sex cuff footprint sizes (e.g. teres minor 20.2 M, 17.3 F mm supero-inferior, p 0.016) | Sizes only, no positions |
| `bois2020`, `ganokroj2022`, `chahla2018`, `nasu2019` (registered) | 21; 8 M; 10; 53 | Dissection, Romer arm | Margins of neighbours | Pectoralis major 68.8–81.4 mm long; latissimus's top 9.4 mm above it; conjoint tendon centre 3.0 mm from the coracoid apex; triceps long head origin 31.2 × 24.0 mm | Checks and footprint extents |

Read depth and licences are in the registry (`reference/sources/r54a.toml`; `dugas2002` updated in `arm-muscle-geometry.toml`). The deposit's VU and Mayo pages carry a "non-commercial use only" line that conflicts with the deposit's CC0 record. That conflict is already an open question (`veeger2024-4tu`, data-requests). Only derived values are committed here.

## 2. The Delft deposit in sites.rs's frames (`delft_sites.py`, `compare.py`)

**Method** (constructed):
- **Centroid:** the mean of a muscle's element attachment points. The deposit spreads the elements over the attachment (its introduction, "Reconstruction of muscle geometry").
- **Deltoid parts:** split by where each element's origin lies in the ISB scapular frame:
  - medial of AC and in front of it: clavicular;
  - medial of AA and behind it: spinal;
  - otherwise acromial.
  - This gives the model's three parts; on the scapula they match the model's origins to z ≤ 1.2.
- **Pooling:** the sexes are weighted equally, as the mean of the men's mean and the women's mean. The band is the between-specimen SD.
- **Proximal offsets:** given in mm for the head region and as a fraction of |GH − mid(EL, EM)| for the shaft.
  - The donors' humeri are 269–309 mm long in this frame (mean 290). The atlas humerus is 266.4 mm and the mean humerus 274.5 mm.
  - So an offset 100 mm down the shaft carries an 8–9 % length difference.

### 2.1 Humeral insertions

From GH, in mm. "frac" is the proximal offset over the humerus's length. Model values are the atlas's; the mean bones' (R44a's carrying rule) are in `out/compare.json`.

| Insertion | n (M/F) | Proximal (SD) | frac (SD) | Anterior (SD) | Lateral (SD) | By sex, M / F (prox or frac; ant; lat) | Model, atlas: prox, ant, lat | z atlas / mean (prox, ant, lat) |
|---|---|---|---|---|---|---|---|---|
| Deltoid, clavicular | 6 (4/2) | −96.5 (19.2) | −0.336 (0.062) | 11.1 (6.9) | 12.3 (4.3) | −0.317 / −0.355; 15.0 / 7.2; 12.6 / 11.9 | −105.4, 12.7, 17.6 | −1.0 +0.2 +1.2 / −1.0 0.0 −0.3 |
| Deltoid, acromial | 7 (5/2) | −101.9 (6.8) | −0.354 (0.022) | 7.3 (7.2) | 11.8 (5.1) | −0.340 / −0.368; 10.0 / 4.7; 11.7 / 11.8 | −105.5, 9.0, 17.7 | −1.9 +0.2 +1.2 / −1.9 0.0 −0.2 |
| **Deltoid, spinal** | 7 (5/2) | −102.4 (5.8) | −0.356 (0.029) | −1.6 (5.8) | 12.8 (5.1) | −0.351 / −0.362; −0.3 / −3.0; 13.3 / 12.2 | **−124.3**, −0.9, 20.2 | **−3.8** +0.1 +1.5 / **−3.7** −0.1 +0.3 |
| Pectoralis major (whole) | 7 (5/2) | −76.9 (12.9) | −0.267 (0.045) | 14.6 (6.7) | 9.2 (5.5) | −0.237 / −0.298; 18.7 / 10.5; 7.0 / 11.3 | mean of 3 parts −60.2, 12.4, 7.2 | +0.9 −0.3 −0.4 / +0.9 −0.6 −1.3 |
| Latissimus dorsi | 7 (5/2) | −41.2 (9.3) | −0.144 (0.038) | 14.5 (5.2) | 1.7 (4.3) | −0.146 / −0.142; 17.3 / 11.7; −1.6 / 4.9 | mean of 3 parts −33.4, 7.4, −6.2 | +0.5 −1.4 −1.9 / +0.4 −1.4 **−2.8** |
| **Teres major** | 7 (5/2) | −60.2 (9.8) | −0.210 (0.038) | 8.0 (4.3) | −4.6 (4.9) | −0.210 / −0.210; 7.4 / 8.6; −5.4 / −3.8 | −42.2, 0.7, −5.2 | +1.4 −1.7 −0.1 / +1.3 **−2.1** −1.1 |
| Coracobrachialis | 7 (5/2) | −135.5 (14.0) | −0.471 (0.050) | 4.1 (3.6) | −8.5 (4.5) | −0.466 / −0.475; 5.4 / 2.9; −8.9 / −8.1 | −123.6, 1.3, 0.2 | +0.1 −0.8 +1.9 / +0.2 −1.6 −0.2 |
| Supraspinatus | 6 (4/2) | 23.4 (7.3) | | 2.2 (7.3) | 7.3 (11.9) | 25.7 / 21.0; 2.6 / 1.7; 2.9 / 11.6 | 13.0, 10.3, 18.9 | −1.4 +1.1 +1.0 / −1.5 +1.5 +1.1 |
| Infraspinatus | 6 (4/2) | 13.1 (5.2) | | −16.3 (5.5) | 9.7 (6.7) | 13.8 / 12.4; −16.2 / −16.4; 11.0 / 8.3 | 2 parts 4.9, −13.1, 14.6 | −1.6 +0.6 +0.7 / −1.6 +0.4 +0.8 |
| **Teres minor** | 7 (5/2) | −13.2 (5.9) | | −14.1 (5.4) | 11.2 (8.1) | −14.2 / −12.2; −10.9 / −17.4; 14.7 / 7.7 | −4.7, 0.3, 23.5 | +1.4 **+2.7** +1.5 / +1.3 **+2.5** +1.7 |
| Subscapularis | 6 (4/2) | −6.9 (7.5) | | 23.0 (7.2) | −1.5 (7.4) | −2.8 / −11.0; 25.7 / 20.2; −5.5 / 2.6 | 3 parts −5.1, 16.0, −7.7 | +0.2 −1.0 −0.8 / +0.1 −0.8 −1.2 |

- For the shaft rows, z compares the model's millimetres with the measured fraction times that bone's length.
- Carrying the atlas sites onto the mean bones moves them by at most 1 SD in this frame.
  - The largest moves are lateral: deltoid −6 to −7 mm, pectoralis major −5 mm, latissimus −3 to −5 mm. The mean bone's EM sits 11 mm from the atlas's (`atlas_map.json`), which turns the frame.
  - So the mean bones' shoulder failures do not come from carried shaft insertions alone. Section 3 finds the larger change on the head.

### 2.2 Scapular origins (the atlas scapula, both sets)

ISB frame from AA, in mm: forward, up, lateral (negative is medial, towards TS). The atlas scapula's |AA − TS| is 113.3 mm; the donors' are 117.5–140.0. "frac" is lateral / |AA − TS|.

| Origin | n | Forward (SD) | Up (SD) | Lateral (SD); frac | Model (atlas) | z (fwd, up, frac) |
|---|---|---|---|---|---|---|
| Deltoid, clavicular | 6 | 57.6 (5.8) | 29.0 (6.1) | −28.0 (4.1); −0.222 | 54.7, 29.5, −27.2 | −0.5 +0.1 −0.6 |
| Deltoid, acromial | 7 | 32.1 (11.3) | 14.8 (6.5) | 0.2 (7.1); 0.002 | 25.9, 11.0, 8.0 | −0.5 −0.6 +1.2 |
| Deltoid, spinal | 7 | −4.6 (4.7) | 4.5 (4.6) | −44.3 (9.8); −0.353 | −2.2, 0.9, −42.0 | +0.5 −0.8 −0.2 |
| **Supraspinatus** | 6 | 15.1 (6.5) | 20.8 (4.9) | −86.7 (12.3); −0.685 | 15.0, 8.1, **−56.2** | 0.0 **−2.6 +3.4** |
| Infraspinatus | 6 | 1.1 (2.8) | −38.6 (6.2) | −103.6 (9.2); −0.822 | 2 parts 4.2, −38.6, −84.5 | +1.1 0.0 +1.2 |
| Teres minor | 7 | 10.7 (3.5) | −58.0 (8.4) | −63.2 (11.0); −0.501 | 13.9, −58.1, −57.8 | +0.9 0.0 −0.2 |
| **Subscapularis** | 6 | 8.8 (4.0) | −43.4 (7.0) | −99.6 (15.5); −0.788 | 3 parts 15.1, **−17.0**, −85.9 | +1.6 **+3.8** +0.4 |
| Teres major | 7 | −0.8 (7.6) | −95.2 (9.3) | −104.5 (10.1); −0.834 | −0.1, −99.7, −99.7 | +0.1 −0.5 −0.5 |
| Coracobrachialis | 7 | 68.7 (7.0) | −7.8 (7.2) | −21.4 (6.1); −0.169 | 70.2, 0.1, −17.5 | +0.2 +1.1 +0.4 |
| Biceps, short head | 3 M | 73.1 (12.0) | −9.5 (1.9) | −15.5 (6.3); −0.119 | 68.7, 1.2, −10.7 | −0.4 **+5.6** +0.5 |
| Biceps, long head | 3 M | 41.3 (10.1) | −2.6 (4.2) | −16.1 (3.5); −0.123 | 39.7, 5.2, −16.2 | −0.2 +1.8 −1.1 |
| Triceps, long head | 7 | 23.5 (5.3) | −42.8 (5.2) | −36.0 (8.4); −0.285 | 27.9, −35.5, −25.6 | +0.8 +1.4 +1.1 |

- The Mayo specimens (3 with these rows; sex not reported; functional GH; 6.4 mm RMS) read close:
  - biceps long head 20.6, −10.6, −28.6;
  - short head 58.8, −12.4, −27.2;
  - coracobrachialis 58.4, −13.4, −26.7;
  - triceps long head 16.4, −55.0, −44.4.
- Kept as a check, not pooled.
- The fossa muscles' elements sample the medial 40–60 % of each fossa (`delft_sites.py` prints the element points). A fossa is a triangle whose base is the medial border, so its centroid of area lies about two-thirds of the way from the glenoid towards that border. A centroid near −87 to −104 mm is what an area centroid gives (judged). The model's supraspinatus origin at −56 mm is the atlas muscle's contact-area centre.

### 2.3 Check against `moatshe2018`

Centre-to-centre distances, mm. The deposit's are per specimen (n 7) from the centroids above; Moatshe's are means of 10.

| Pair | Deposit (SD) | `moatshe2018` |
|---|---|---|
| Deltoid – latissimus dorsi | 60.6 (13.8) | 58.5 |
| Deltoid – teres major | 44.2 (10.4) | 49.4 |
| Deltoid – pectoralis major | 28.5 (12.5) | 43.5 |
| Pectoralis major – latissimus | 34.4 (16.0) | 17.8 |
| Pectoralis major – teres major | 27.0 (11.5) | 16.4 |
| Latissimus – teres major | 23.1 (8.6) | 15.7 |

- The deltoid's distances agree.
- The pectoralis major rows differ by the footprint's length. Moatshe's pectoralis major runs 46.0 mm, against 68.8 (`bois2020`, 21) and 81.4 (`ganokroj2022`, 8 men).
  - `bois2020` has latissimus's top 9.4 mm above pectoralis major's top.
  - With a 70–80 mm footprint, pectoralis major's centroid falls about 26 mm below latissimus's (our arithmetic). That lies between the two readings.
- Latissimus – teres major, 23 against 16 mm, is within one deposit SD.
- The deposit's pectoralis major centroid is kept and labelled. Its band (SD 12.9 mm) covers Moatshe's.

## 3. The head: articular axis, capsule and cuff (`head_axis.py`, `vanbeesel_head.py`)

### 3.1 The rule, and what it reads on the two humeri

**Rule** (constructed):
- **Head sphere:** stage 1's rule (the proximal 30 mm, refitted on points within 1.5 mm).
- **Articular axis:** the direction from GH whose smallest margin, over 12 sectors about it, is largest.
- **Sector margin:** the first 2.5° ring, going outwards, where fewer than half the bone's points lie within 1 mm of the sphere.
- **Clock:** 12 o'clock is the humerus's superior axis projected onto the plane square to the articular axis; 3 o'clock is anterior.

| Bone | Sphere radius | Mean margin (sectors) | Neck-shaft angle | Axis from medial towards posterior |
|---|---|---|---|---|
| Atlas humerus | 22.2 mm | 83.5° (72–100) | 135.9° | 21.6° |
| Mean humerus | 24.9 mm | 76.7° (60–98) | 146.9° | 30.2° |
| van Beesel's humerus (3 scans of one bone) | 27.3–27.4 mm | 73.8–74.8° | 147.0–150.1° | — |

- **Checks.**
  - Measured: the head's half arc is 75.9 / 76.0° and the neck-shaft angle 137.7 ± 4.9° (`zhang2023-humerus`, 80 CT humeri, the sexes weighted equally).
  - The rule's margins lie within 8° of the measured half arc.
  - The atlas's neck-shaft angle agrees. The mean bone's and van Beesel's read 9–12° high (+2 SD). This may be the rule, or a smooth mean shape. It is not resolved here (judged).
- **Noise.** The sector margins scatter by ±10–15°, about ±5 mm at this radius. Differences under about 5 mm beyond the margin are not resolved. A builder should use the bone's mean margin, or the measured 76°, rather than a sector's.
- **The mean head is 2.7 mm larger in radius than the atlas's** by the same rule.
  - Anything placed at "the atlas sphere's radius + 1 mm" lies inside the mean head.
  - The carried capsule ends read 1–3 mm inside the mean bone's sphere, as do the carried infraspinatus points.
  - Whether the variant's build re-fits the sphere is for the build lane to check (not run here).

### 3.2 Where the model's cuff and capsule ends lie on the head

Distances are along the surface, (angle − that sector's margin) × radius, in mm.

| Site | Model, atlas: clock, beyond margin | Model, mean: clock, beyond margin | Measured or derived (section 3.3) |
|---|---|---|---|
| SGHL end | 1.82, **−14.3** | 1.96, **−14.0** | 1.29, +2.6 |
| CHL end | 0.72, **−11.7** | 0.96, **−19.1** | 0.29, +2.6 |
| MGHL end | 3.61, +3.0 | 3.51, +9.3 | 2.88, +4.0 |
| IGHL anterior band end | 3.84, **+27.1** | 3.37, **+34.4** | 4.62, +7.0 (bound +20, `sugalski2005`) |
| IGHL posterior band end | 8.47, +4.2 | 7.97, +5.2 | 8.25, +6.5 |
| Posterior capsule end | 9.36, −1.9 | 8.92, +0.6 | 9.5 (judged), +4.2 |
| Supraspinatus | 0.16, +10.2 | 0.11, +5.6 | 0.19, +8.7 |
| Infraspinatus, superior / inferior | 10.38, +0.1 / 9.47, +11.7 | 10.13, +9.0 / 9.20, +13.2 | 10.32, +11.9 |
| **Teres minor** | **10.82**, +17.5 | **10.65**, +29.0 | **8.99**, +14.1 (van Beesel +28.4) |
| Subscapularis, sup. / mid. / inf. | 2.65, **−4.7** / 3.44, +10.7 / 4.51, +18.1 | 2.61, −6.0 / 3.39, +16.4 / 4.22, +18.7 | 3.53, +13.4 |

- **The capsule's rule is the cause, not carrying.** The builder's `Glenoid::on_head` measures its 75° from `−normal`, the direction from the head towards the glenoid's centre at rest.
  - The head's articular axis points up and back from there, by its inclination and retroversion.
  - So the superior lines fall on the cartilage and the anterior-inferior band far down the neck.
  - The measured definitions all start at the articular margin (`dekker2020`: "along the intra-articular cartilage margin"; `momma2018`: widths from it).
  - The IGHL bands' ends are found by bisection to give `nourissat2024`'s lengths (47, 54 mm) in their taut postures. With measured ends, those lengths become checks.
- **Teres minor** sits a clock-hour and three-quarters too far round, towards infraspinatus, on both bones. The deposit's epicondylar-frame comparison says the same (anterior z +2.7).

### 3.3 Proposed head-frame sites (derived)

**Cuff.** The clock is the centroid of van Beesel's footprint (n 1). The distance is beyond the articular margin, along the bone.

| Insertion | Clock (vB span) | Distance beyond the margin | Arithmetic and band |
|---|---|---|---|
| Supraspinatus | 0.19 h | 8.7 mm (band 7.4–8.7) | the capsule band at its posterior edge, 5.2 (`momma2018` H6), + 6.9 / 2 (`mochizuki2008`, capsule excluded). `dugas2002`'s definition (capsule within 1 mm, 12.7 / 2 + 1) gives 7.4. van Beesel's centroid: 8.2. |
| Infraspinatus | 10.32 h (9.6–10.9) | 11.9 mm (7.0–11.9) | capsule 6.75 (mean of H6 5.2 and H5 8.3) + 10.2 / 2 (`mochizuki2008`). `dugas2002` 13.4 / 2 including the capsule gives 7.0. van Beesel: 0.8 (its patch reaches 5.8 mm onto the cap by this rule; disagreement recorded). |
| Teres minor | 8.99 h (8.0–9.7) | 14.1 mm (14–28) | capsule 8.4 (H4 8.5, H5 8.3) + 11.4 / 2 (`dugas2002`). `dugas2002`: largest margin-to-cuff gap 13.9 mm at the inferior teres minor. van Beesel: 28.4. |
| Subscapularis | 3.53 h (2.0–5.4) | 13.4 mm (12.8–13.4) | 5.4 from the cartilage at its middle + 16 / 2 its largest width (`gabardo2024`). van Beesel: 12.8. |

**Capsule humeral ends.** Each is the centre of its attachment band: clock from `dekker2020` (abstract), distance half `momma2018`'s band width there. The scapular ends stay on the glenoid rim at `dekker2020`'s glenoid clocks, as built. Momma's glenoid attachment widths are 4.6–7.6 mm.

| Line | Clock (span) | Distance beyond the margin | Band width used |
|---|---|---|---|
| SGHL | 1.29 h (0.92–1.67) | 2.55 mm | H1 5.1 |
| CHL | 0.29 h (11.92–0.67) | 2.58 mm | mean of H1 5.1 and H6 5.2 |
| MGHL | 2.88 h (2.17–3.58) | 3.95 mm | mean of H1 5.1 and H2 10.7 (judged: it spans the subscapularis's height) |
| IGHL anterior band | 4.62 h (4.08–5.17) | 7.0 mm | mean of H2 10.7 and H3 17.3 |
| IGHL posterior band | 8.25 h (7.67–8.83) | 6.45 mm | mean of H3 17.3 and H4 8.5 |
| Posterior capsule | 9.5 h (judged) | 4.2 mm | mean of H4 8.5 and H5 8.3 |

**Placement rule for a build** (constructed). On each humerus:
1. take GH, the articular axis and the margin by section 3.1's rule (or the measured 76°);
2. turn from the axis by margin + distance / radius, towards the clock;
3. take the outermost bone point along the ray from GH.

The ray-cast rule is the one `vanbeesel_head.py` uses for van Beesel's centroids. On the tuberosities the bone lies outside the sphere and the ray meets it there; on the neck the bone lies inside the sphere.

### 3.4 Klein Breteler's glenohumeral ligaments (check only)

- The six trusses of l1091r end on the humerus 21.3–35.6 mm from the head centre (sphere 23.1 mm): from 1.8 mm inside the sphere to 12.5 mm outside it, on the neck.
- They are unlabelled in the data file. Their labels are in the scanned report (95 image pages, not OCR'd here).

## 4. What a build lane needs (proposal; nothing built)

1. **A "head" frame in `sites.rs`.** It needs GH, the articular axis and margin, and the clock.
   - Two new landmarks on both bone sets in `atlas_map.json`: the articular axis and the mean margin, by section 3.1's rule.
   - Placement by section 3.3's ray rule.
   - It carries the four cuff insertions (subscapularis's three parts spread over its footprint's clock span 2.0–5.4 h, superior to inferior) and the six capsule ends.
   - The capsule's `on_head` would read its clock and margin from the humerus, not from the glenoid's facing direction.
   - The IGHL lengths (`nourissat2024`) become checks.
2. **A length-scaled option for humeral shaft sites.** `proximal_fraction` × |GH − mid(EL, EM)|, beside today's mm. It would carry the deltoid's three parts, pectoralis major, latissimus dorsi, teres major and coracobrachialis from `r54a-proposed-sites.csv`.
   - Pectoralis major's and latissimus's three model parts would keep their order along their footprints. Each footprint's length is measured (`ganokroj2022`, `bois2020`, `moatshe2018`).
   - The parts' spacing is the model's own unless a source splits them (`ganokroj2022` gives the two heads' lengths and overlap).
3. **The scapular origins in the ISB frame** (AA, TS, AI, as in the build report). The lateral offset would be scaled by |AA − TS|. Candidates are supraspinatus (30 mm medial), subscapularis (26 mm down, as a centroid of its three parts) and biceps short head. On the coracoid the conjoint tendon's centre is 3.0 mm from the apex (`chahla2018`); the apex would be a new landmark.
4. **Order:** capsule and cuff first (they are not like for like today), then the rear deltoid and teres major/minor, then the origins. Each is a measured change, adopted after a confirming run (owner rule on fault passes).

**What each own-mesh stage 5 failure may touch** (judged; none run):
- row 16, Ackland's flexion levers: the rear deltoid's insertion and teres major and minor;
- row 17, Holzbaur's adduction: teres major, latissimus, pectoralis major;
- row 18, the subacromial space at 120°: the supraspinatus and capsule ends with the mean head's larger radius;
- row 19, supraspinatus's fibre lengths: its origin;
- row 20, the posterior IGHL's mid-range pull: the capsule rule.

## 5. Not found, and why it matters

- **Cuff centroids relative to the head's centre and articular axis, by sex.** Only van Beesel's one man and the deposit's six specimens (2 women, a GH not like for like). The clocks of section 3.3 rest on one specimen.
- **Per-sex positions of any shoulder insertion.** The deposit's 2 women set every female mean. Moatshe's 5 + 5 are not split. `naidoo2016` splits sizes only.
- **`dekker2020`'s full text:** its clock definition, centres and spread.
- **The deposit's raw digitised points** (only elements are published), K3's elements, and the Mayo specimens' sexes.
- **The labels of Klein Breteler's six ligament trusses** (scanned report; a reading task, not a request).

Listed in `data-requests.md` 1.R54a, not sent.

## 6. Reproducibility and checks

- **Downloads.** All are git-ignored, read as text, and run with `python -I`.
  - The deposit's `VU.zip` and `Mayo.zip` were unpacked by hand into `local/r54a-delft/vu`, `local/r54a-delft/mayo`, and `leiden/l1091_2024.dsp` was copied there from `local/research-data/delft-shoulder-4tu/extracted/`.
  - van Beesel's archive is read in memory (sha256 checked).
  - The papers are in `local/r54a-dl/`.
- **Order** (the main checkout's `.tools/seg-env/bin/python -I`):
  1. `delft_sites.py <root> <main>/local/r54a-delft`;
  2. `vanbeesel_head.py <root> <main>/local/research-data/vanbeesel2025/MeshFiles.zip`;
  3. `head_axis.py <root>`;
  4. `compare.py <root>` (it reads `head_axis.json`; it is plain Python and also runs with `python3 -I`);
  5. `head_axis.py <root>` again: its placement check reads `compare.json`.
- A clean run in that order reproduces the committed outputs.
- **Checks.**
  - `python3 tools/book/sources.py check`: 2,648 ok.
  - No Rust, spec, model or book file changed, so no cargo build, workspace test, `arm_builder --check`, book build or labcheck was run.

**Registry ids used:** `veeger2024-4tu`, `kleinbreteler1996`, `vanbeesel2025`, `moatshe2018`, `zhang2023-humerus`, `momma2018`, `dekker2020`, `dugas2002`, `gabardo2024`, `mochizuki2008`, `curtis2006`, `nimura2012`, `sugalski2005`, `naidoo2016`, `bois2020`, `ganokroj2022`, `chahla2018`, `nasu2019`, `nourissat2024`.

**New registry entries** (`reference/sources/r54a.toml`): `moatshe2018`, `zhang2023-humerus`, `naidoo2016`, `nimura2012`, `sugalski2005`, `arai2008`. **Updated:** `dugas2002`, now read in full.

**Owner question:** none that is a genuine trade-off. The recommendations are:
- use the head frame for the cuff and capsule;
- use length-scaled shaft sites;
- weight the deposit's 2 women equally with its 4–5 men, as the owner's rule says, with their small number recorded.
