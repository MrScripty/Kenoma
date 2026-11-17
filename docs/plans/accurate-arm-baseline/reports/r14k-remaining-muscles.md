# R14k: what it takes to model the arm's other 36 muscles in 3-D

Research round R14k, 2026-11-17, base commit `5f0b1479`. The 3-D tissue model has nine muscle bodies: biceps (two heads), brachialis, brachioradialis, pronator teres (humeral head), ECRL and the three heads of triceps. `models/arm/arm.json` has 45 line muscles. This round asks what is needed for the other 36, group by group:
- 3-D geometry under a licence the project can use;
- architecture (fibre length, pennation, PCSA, sarcomere length, compartments, internal tendons and aponeuroses);
- attachment footprints;
- fixes for the single-line paths that issue I24 lists, and for I23 (latissimus is not from the atlas).

It ranks the groups and proposes build rounds. Nothing was built. No code, spec, book, plan, issue, ledger or registry file was changed, and no cargo was run.

**How to read the labels** (as in `r10a-connective-tissue.md`):
- `full`: the methods and the parts the numbers come from were read.
- `abstract`: only the abstract or a landing page was read. Its numbers are leads, not inputs (I41).
- `registry`: known only from this project's registry or an earlier report, not re-read here.
- **Computed here**: this round's arithmetic. A pure-numpy script in the session scratch directory (`r14/r14k/atlas_shape.py`, output `census.csv`) was run on the raw BodyParts3D release-4.0 OBJ files in `models/atlas/bodyparts3d/original/release4.0_isa_obj99/`.
- **(judgement)**: a reading of the evidence that no single source states.
- **(derived)**: a value that no source measures and that this report proposes to obtain from simulation plus known values.

Earlier reports cover several of the 36 and are not repeated:
- R10b: footprints, junctions and fibre maps of the elbow and forearm muscles, and the cuff origin meshes;
- R12d: parametric shapes and remeshing;
- R13a: brachialis and the triceps medial head;
- R6: the shoulder girdle.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §1 table, smallest sliver share (supinator) | 0.25 (so 25–57 %) | 0.24 (0.2447; so 24–57 %) | `tools/research/r14/r14k_atlas_census.py` |

## Summary

1. **Geometry exists for 35 of the 36.** BodyParts3D 4.0 (CC BY 4.0) has a surface for every one except latissimus dorsi (I23). It even has separate files for the second heads that the line model splits: ECU (FJ1472, FJ1517), FDS (FJ1475, FJ1499), FCU (FJ1473, FJ1518) and pronator teres ulnar (FJ1516). A remesh of these surfaces stays CC BY 4.0, which is usable with attribution. For latissimus there is **no openly licensed surface without share-alike**:
   - release 3.0 of the atlas, Z-Anatomy and Open3DModel are all share-alike;
   - Visible Korean states no licence;
   - so latissimus has to be **built from measurements**, which makes the shape ours.
2. **Some atlas surfaces are far from measured volumes** (computed here, against `holzbaur2007vol`, 10 young adults):
   - subscapularis 46.5 against 164.5 ± 63.9 cm³ (0.28 of the mean);
   - FPL 5.4 against 17.1 cm³ (0.32);
   - pronator teres 17.1 against 38.4 cm³;
   - FDP 54.0 against 91.6 cm³;
   - pectoralis major 469 against 290 cm³ (1.6 times).

   The atlas subscapularis also covers only 25 cm² of the scapula, where the CC BY `vanbeesel2025` mesh of an 81-year-old man covers 104.5 cm². The atlas subscapularis should be replaced, not remeshed **(judgement)**.
3. **Many of the 36 are thinner than the lattice** (computed here). "Belly" means the slices with at least a quarter of the largest cross-section.
   - On 8 mm cells, 23 of the 35 surfaces are thinner than 16 mm (two cells) over the whole belly. These are every forearm surface except the main FDS part and FDP, plus subscapularis, the clavicular and abdominal parts of pectoralis, and coracobrachialis.
   - 15 are thinner than 8 mm over more than half of it:
     - forearm: PT ulnar, PQ, anconeus, ECU (both heads), FCR, PL, FDS radial part, FPL, EDM, EI, EPL, EPB;
     - shoulder: subscapularis, the abdominal part of pectoralis.
   - For the thin sheets (subscapularis, PQ, supinator, pectoralis abdominal part), twice the volume over the area gives 3.3–4.9 mm.

   These bodies need the local refinement of R12a, or a shell or sheet element, before their 3-D form means more than their line.
4. **Size.** The 36 touch about 7,800 cells of 8 mm, plus about 700–1,500 for latissimus **(judgement)**. The nine bodies now touch 3,119, so the full arm would be about 3.7–4.0 times today's model (computed here).
5. **Architecture data is good for the cuff and latissimus, middling for the forearm, and weak for deltoid and pectoralis.**
   - Cuff: two cadaver series with sarcomere lengths (`ward2006cuff`, `mathewson2014`) and DTI (`zhang2024`, `zhang2025-cuffatlas`). DTI (diffusion tensor imaging) is MRI that traces the direction of muscle fibres.
   - Latissimus: 8 cadavers with regional PCSA, read in full (`gerling2013`). PCSA (physiological cross-sectional area) is the area across the fibres, which sets the force.
   - Forearm: two single-donor series in full (`mirakhorlo2016`, `ruggiero2016`), plus ultrasound in living adults for five muscles (`benoit2025`). The classic Lieber 1990/1992 and Jacobson 1992 series are closed and not read.
   - Shoulder: the classic Langenderfer 2004 series was read as an abstract only.
   - Deltoid and pectoralis: internal tendons are described (seven deltoid segments, `sakoma2011`; pectoralis fanning, `fung2009`) but not measured as sheets.
6. **The I24 path errors have specific, testable fixes** (section 5).
   - ECU and APL/EPB: anchor the tendon on the carpus as well as at the retinaculum.
   - FCR: a holding point or radius cylinder in the proximal forearm, fitted to `ettema1998`.
   - Supinator and APL: their missing second origins added as second paths.
   - Ulnar deviation: most of the excess is the atlas FCU and ECU forces, 3.6 and 2.2 times Holzbaur's model. These fixes are line-model work and do not wait for 3-D. Some of the errors (I29c, the extensors bending the elbow) go away only when 3-D bodies lie on the capitellum and radial head.

**Recommendation.** Build rounds in this order (section 6):
- **M0:** line fixes (I24) and remeshing all 36 surfaces; no new bodies.
- **B1:** the lateral elbow bed: ECRB, supinator (both heads), anconeus, PT ulnar head. About 380 cells.
- **B2:** the medial flexor group: FCR, PL, FCU ×2, FDS ×2, and coracobrachialis. About 1,380 cells.
- **B3:** rotator cuff and teres major, with subscapularis taken from measurements. About 1,300 cells.
- **B4:** deltoid and pectoralis major with internal tendon sheets. About 3,200 cells.
- **B5:** latissimus built from measurements.
- **B6:** the thin deep forearm muscles, after local refinement. About 1,530 cells.

B3–B5 are worth building only once the 3-D model moves the shoulder. Today's 3-D runs drive only the elbow **(judgement)**.

## 1. The 36 muscles and their atlas surfaces (computed here)

Atlas volumes are the files' own (they include whatever tendon the atlas fuses in). Measured volumes are `holzbaur2007vol` Table 2 (mean (SD), 10 young adults, 5 women, MRI), summed per published muscle. The other columns are defined as follows:
- **"cells"**: the number of 8 mm cubes, aligned at the atlas origin, that contain any of the surface's 1 mm voxels.
- **"thick"**: the minor extent of the 2 mm slices square to the principal axis (4√λ_min of the slice), median and 10th percentile over the belly.
- **"<8"**: the share of belly slices thinner than 8 mm.
- **"2V/A"**: twice the volume over the surface area. It is the thickness of a thin sheet, and the radius of a cylinder.
- **"slivers"**: the share of triangles whose smallest angle is under 10°.
- **"max edge"**: the longest edge.

| Group | Line muscle(s) | Atlas file | Atlas vol. cm³ | Measured vol. cm³ | Cells | Thick med / p10 mm | <8 | 2V/A mm | Slivers | Max edge mm |
|---|---|---|---|---|---|---|---|---|---|---|
| Deltoid | clavicular | FJ1468 | 55.0 | 380.5 (157.7) all three | 288 | 14.0 / 12.4 | 0.01 | 7.5 | 0.30 | 35.8 |
| | acromial | FJ1467 | 93.2 | | 397 | 20.5 / 17.3 | 0 | 10.1 | 0.28 | 64.7 |
| | spinal | FJ1513 | 170.3 | | 626 | 25.7 / 15.8 | 0 | 13.1 | 0.34 | 58.1 |
| Cuff | supraspinatus | FJ1506 | 33.6 | 50.0 (20.4) | 183 | 14.3 / 7.6 | 0.12 | 7.4 | 0.27 | 42.7 |
| | infraspinatus | FJ1500 | 106.3 | 118.6 (46.7) | 437 | 19.7 / 15.1 | 0 | 11.3 | 0.28 | 68.9 |
| | teres minor | FJ1508 | 32.8 | 28.0 (13.9) | 172 | 16.8 / 11.7 | 0 | 8.1 | 0.32 | 39.5 |
| | subscapularis | FJ1504 | 46.5 | **164.5 (63.9)** | 320 | 8.0 / 5.3 | 0.51 | 4.9 | 0.33 | 57.7 |
| | teres major | FJ1507 | 37.4 | 32.7 (16.3) | 193 | 13.4 / 5.8 | 0.25 | 7.6 | 0.32 | 37.9 |
| Pectoralis major | clavicular | FJ1447 | 47.2 | 290.0 (169.0) all three | 271 | 11.9 / 7.9 | 0.11 | 6.8 | 0.29 | 31.5 |
| | sternocostal | FJ1464 | 397.1 | | 1,388 | 32.5 / 22.2 | 0 | 14.0 | 0.25 | 44.1 |
| | abdominal | FJ1446 | 25.1 | | 224 | 6.8 / 5.7 | 0.78 | 4.1 | 0.30 | 35.9 |
| | coracobrachialis | FJ1488 | 21.1 | 25.2 (16.6) | 142 | 10.7 / 8.6 | 0.06 | 6.1 | 0.46 | 69.8 |
| Latissimus | three bundles | **none** | — | 262.3 (147.2) | ≈700–1,500 (judgement) | — | — | — | — | — |
| Forearm rotators | pronator teres ulnar | FJ1516 | 4.9 | 38.4 (17.2) with humeral | 48 | 6.5 / 4.7 | 1.00 | 3.4 | 0.34 | 30.3 |
| | pronator quadratus | FJ1503 | 6.6 | 11.2 (5.8) | 65 | 6.5 / 4.1 | 0.77 | 3.3 | 0.30 | 27.1 |
| | supinator | FJ1505 | 11.3 | 19.7 (8.4) | 103 | 11.6 / 6.1 (wraps the radius) | 0.18 | 3.4 | 0.25 | 24.6 |
| | anconeus | FJ1485 | 7.5 | 10.8 (5.2) | 66 | 7.8 / 5.7 | 0.60 | 4.0 | 0.36 | 36.0 |
| Wrist extensors | ECRB | FJ1489 | 19.8 | 21.6 (9.1) | 165 | 9.5 / 6.6 | 0.32 | 4.6 | 0.54 | 38.2 |
| | ECU | FJ1472 | 10.3 | 17.0 (7.4) both | 131 | 7.3 / 4.5 | 0.61 | 2.5 | 0.42 | 60.7 |
| | ECU ulnar | FJ1517 | 6.3 | | 82 | 5.5 / 4.4 | 1.00 | 2.8 | 0.47 | 37.4 |
| Wrist flexors | FCR | FJ1496 | 22.0 | 34.8 (17.1) | 176 | 7.6 / 4.9 | 0.56 | 4.4 | 0.57 | 51.9 |
| | FCU humeral | FJ1473 | 26.1 | 37.1 (13.6) both | 194 | 9.4 / 7.5 | 0.16 | 4.9 | 0.46 | 34.1 |
| | FCU ulnar | FJ1518 | 20.3 | | 165 | 8.0 / 5.4 | 0.49 | 4.5 | 0.34 | 56.7 |
| | palmaris longus | FJ1502 | 15.7 | 10.0 (3.9) | 182 | 6.5 / 3.2 | 0.67 | 2.7 | 0.44 | 46.7 |
| Finger flexors | FDS | FJ1475 | 47.7 | 74.2 (27.4) both | 382 | 14.3 / 8.4 | 0.06 | 4.9 | 0.46 | 46.7 |
| | FDS radial | FJ1499 | 16.8 | | 141 | 7.7 / 6.6 | 0.59 | 4.5 | 0.47 | 50.6 |
| | FDP | FJ1497 | 54.0 | 91.6 (39.3) | 386 | 19.2 / 12.3 | 0 | 5.8 | 0.46 | 49.5 |
| | FPL | FJ1498 | 5.4 | **17.1 (6.3)** | 94 | 5.7 / 3.3 | 1.00 | 2.2 | 0.43 | 65.5 |
| Finger and thumb extensors | ED | FJ1492 | 29.1 | 28.6 (12.7) | 311 | 9.2 / 5.2 | 0.38 | 3.7 | 0.56 | 48.2 |
| | EDM | FJ1491 | 6.7 | 7.0 (3.4) | 124 | 5.1 / 3.3 | 1.00 | 2.4 | 0.51 | 48.4 |
| | EI | FJ1493 | 3.0 | 4.2 (1.6) | 68 | 6.7 / 4.3 | 0.74 | 2.1 | 0.55 | 37.2 |
| | EPL | FJ1495 | 5.0 | 6.6 (3.4) | 83 | 6.8 / 4.4 | 0.61 | 2.5 | 0.46 | 42.9 |
| | EPB | FJ1494 | 3.7 | 4.4 (2.2) | 61 | 6.3 / 4.1 | 1.00 | 2.6 | 0.42 | 26.9 |
| | APL | FJ1484 | 15.9 | 11.9 (5.7) | 128 | 11.4 / 7.7 | 0.12 | 5.3 | 0.44 | 29.5 |

For comparison, the nine existing bodies touch 3,119 cells by the same count, and their belly thicknesses are 15.6–27.1 mm (median). The existing pronator teres (FJ1474) gives 7.5 mm and ECRL (FJ1490) 11.1 mm.

**Reading (judgement).**
- **Sizes.** The 36 are much smaller and thinner than the nine already built:
  - 23 of the 35 surfaces, nearly every forearm muscle and four shoulder ones, are thinner than two 8 mm cells across their whole belly;
  - their triangles are as poor as the nine's (25–57 % slivers, edges up to 70 mm; R12d section 1).
- **What matters on the lattice.**
  - A muscle less than one cell thick rides inside its cells. Its 3-D body then adds contact and volume, but not resolved bending or pennation (R12d section 5.3).
  - For the forearm, the 3-D form mostly gives the **bed and the contacts** that hold the neighbours in place: ECRB and supinator under brachioradialis and ECRL (R10b), and the flexor mass under pronator teres. The resolved shape of each thin muscle matters less.
- **Volumes against the cohort.** Where the atlas volume is far outside the measured mean ± 1 SD, PCSA scaled from the atlas carries the error into force. This is true of subscapularis and FPL; pronator teres is at −1.24 SD and FDP at −0.96 SD.
  - Peak force is already set from atlas volume over fibre length (`build-report.md`, "Muscle strength").
  - So these muscles are already mis-scaled in the line model, before any 3-D work.

## 2. Geometry sources and their licences

The owner's rule: shapes built from measurements are ours; a remesh of an atlas stays under the atlas's licence.

| Source | Muscles covered | Licence | Usable as geometry? | Read |
|---|---|---|---|---|
| BodyParts3D 4.0 (`bodyparts3d-licence`, `bodyparts3d-2009`) | 35 of 36 (no latissimus); also trapezius, serratus anterior, rhomboids, levator scapulae, pectoralis minor, subclavius, and the intrinsic hand muscles | CC BY 4.0 (the OBJ headers' older CC BY-SA 2.1 JP sentence is resolved in `LICENSE-AND-ATTRIBUTION.md`) | yes; remeshed or fitted surfaces stay CC BY 4.0 with attribution and change notice | full (registry) |
| BodyParts3D 4.0, bones not yet fetched | lumbar vertebrae, sacrum, pelvis (latissimus origin) | CC BY 4.0 | yes; the local copy has only C3–T12 and ribs 1–12 (manifest, computed here) | registry |
| `vanbeesel2025` (Zenodo) | supraspinatus, infraspinatus, teres minor, subscapularis, teres major, with origin areas; one 81-year-old man | CC BY 4.0 | **yes**: a second subject for the cuff, and the only open cuff with origin areas; the candidate replacement for the atlas subscapularis | full (R10b) |
| BodyParts3D 3.0 | latissimus dorsi among others | treated as CC BY-SA 2.1 JP (I48) | no (local comparison only) | registry |
| Z-Anatomy (`z-anatomy`), Open3DModel (`open3dmodel-anatomytool`) | latissimus (Open3DModel's axio-appendicular set lists it; web search this round) | CC BY-SA 4.0 / CC BY-SA | no; visual cross-check, git-ignored at most | abstract (search page) |
| Visible Korean (`shin2012-vkh`) | 286 muscle surfaces | no stated licence | no | registry |
| MULTIS cadaver limbs (`schimmoeller2020`, `multis-simtk`) | raw CT and 3 T MRI of 9 whole arms, unsegmented | CC BY 4.0 with a use agreement | **segmentations made here are measurements and ours** (judgement); the forearm muscles of 9 donors | registry |
| `fukuda2024` (NICT) | 22 upper-arm and shoulder elements, 88 men; no forearm muscle | data on request | terms to be agreed (`fukuda2024-data-request.md`) | full |
| TotalSegmentator (`totalsegmentator-v3`) | open labels have no arm muscle; the licensed `thigh_shoulder_muscles` task segments deltoid, cuff, coracobrachialis and triceps | open tasks CC BY 4.0; that task is free for non-commercial use under a separate licence | only as a tool run on images we may use, if its licence allows the output to be committed (not checked) | full (registry) |
| `kerkhof2018` (MorphoSource) | segmented forearm muscles of one 60-year-old man, 7 T MRI | not verified | not until verified | abstract |
| `diaz2026-bham` | 17 forearm muscle volumes, 15 adults | article CC BY-NC-ND; Kaggle licence not checked | volumes as numbers only | full (R10b) |
| Bern shoulder nnU-Net work (Diagnostics 13:1668, 2023) | humerus, scapula, rotator cuff muscles; 111 MRIs of 37 shoulders | article CC BY; data availability not checked | unknown | abstract (search summary) |
| `kneifl2023-darus` | elbow muscles only | CC BY 4.0, simulated | no (simulation comparisons only) | — |

**Latissimus (I23).** The I23 condition "a latissimus surface under a usable licence" will not be met by any atlas found **(judgement)**. Instead, build it from measurements as a sheet:
- **Origin line**, from `bogduk1998` (abstract) and `gerling2013` (full): the spinous processes of T7–T12, L1–L2 (and through the thoracolumbar fascia L3–S), the iliac crest, and ribs 10–12. The atlas already has T7–T12 and ribs 10–12. The lumbar vertebrae and pelvis need fetching from release 4.0.
- **Insertion**: the floor of the intertubercular groove:
  - tendon 56.2 ± 11.3 mm long (n 32) and 82 mm (range 71–112, n 12); width 48.4 ± 11.7 and 36 mm;
  - superior margin 9.4 ± 5.9 mm above that of pectoralis major (`bois2020`; rows already in `h_multi_sarcomere_and_latissimus_round3.csv` and the footprint table);
  - insertion footprint 94 ± 37 mm² (`dancker2017`);
  - conjoined with teres major along its lower border in 4 of 12.
- **Thickness**: from volume over area, i.e. Holzbaur's 262 cm³ over the sheet's area, or from MULTIS images (derived).
- **Shape**: a wrap over the atlas rib cage, which the line model already lacks (it does not use Seth 2019's ellipsoid).

Built this way, the shape is ours. It replaces the 13–27 mm misplacement of Seth 2019's bundles.

## 3. Architecture by group

Optimal fibre length (L₀) is normalised to 2.7 µm. "Model" is `arm.json` today (from the M-A round). Rows already committed are cited by table; new rows are proposed in section 7.

| Group | L₀ cm: model; other values (source) | Pennation | Sarcomere length in situ | Compartments, internal tendons | Read |
|---|---|---|---|---|---|
| Deltoid | 9.8 / 10.8 / 13.7 (Langenderfer via `holzbaur2005`); 9.7 / 9.2 / 8.4 (`ruggiero2016`, 104 y); posterior 12.3 raw (`friden2001deltoid`) | 22 / 15 / 18° (Langenderfer); 29.8 / 0 / 10° (Ruggiero) | not read for deltoid | **seven segments defined by seven intramuscular tendons** (`sakoma2011`, full); bipennate tendon blades interspersed with unipennate parts (`leijnse2008`, abstract) | mixed |
| Rotator cuff | SSP 4.50 / 5.65, ISP 6.57 / 7.60, TMin 6.09 / 7.25, SubSc 6.00 / 6.36 (`ward2006cuff` n 10, 89 y / `mathewson2014` n 12) | 5.1 / 1.4 / 0.6 / 0° (Ward); 8.0 / 11.8 / 6.8 / 13.3° (Mathewson) | 3.23 / 3.18 / 2.80 / 2.52 µm (Ward, arm at side) | SSP anterior and posterior regions with an intramuscular tendon (`kim2015-ssp`, full; `wu2024`, full); DTI pennation CV 58 % within muscle (`zhang2024`); sex-specific fibre atlases (`zhang2025-cuffatlas`) | full |
| Teres major | 10.9 model; 16.2 (Langenderfer); 3.6 (Ruggiero) | 16° / 0° | — | accessory head in 50 % (r10b table) | mixed |
| Pectoralis major | 14.4 / 13.8 / 13.8 (Langenderfer); 9.1 (Ruggiero) | 17 / 25 / 25°; 39.2° (Ruggiero) | — | sternal head in 6–7 segments, the lowest folding into a trough (`fung2009`, abstract); bilaminar tendon (footprint rows) | abstract |
| Coracobrachialis | 9.3 (Langenderfer); 8.8 (Ruggiero) | 27° / 0° | — | two heads in 42.6 % and 63 % (`szewczyk2021`, `nasr2024`) | full |
| **Latissimus** | 21.1 / 26.6 / 30.6 model (Seth); **26.6 ± 0.8 whole muscle (`gerling2013`, 8 cadavers)**; 6.7 (Ruggiero, a clear outlier) | 0° assumed (Gerling); 19–25° (Langenderfer) | 2.69 ± 0.06 µm in a neutral spine; thoracic 2.75, lumbar–pelvic–costal 2.63 µm | **two regions:** thoracic (T7–T12), PCSA 2.0 ± 0.2 cm² (36 %); lumbar–pelvic–costal, 3.6 ± 0.3 cm² (64 %), with longer fascicles; whole muscle 5.6 ± 0.5 cm² (SEM) | full |
| Pronators, supinator | PT 4.9 (Murray 2000); 3.8 (`mirakhorlo2016`); 3.4 (Ruggiero). PQ 2.8; 3.0; 2.3. SUP 3.3 (An 1981); 2.7; 2.3 | PT 10°, PQ 10°, SUP 0 / 40° (Mirakhorlo) | — | SUP superficial and deep layers, separate insertion in 56 % (`benes2026`); thickness 0.9–5.6 mm at 1–4 cm (`park2023-supinator`) | full |
| Anconeus | 4.4 model (`stevens2014` in vivo); proximal 24.3 / distal 18.6 mm digitised (`mcgee2026`); 2.1 (Ruggiero) | 21.0° volumetric (`mcgee2026`) | — | three parts; distal aponeurosis (`mcgee2026`) | full |
| Wrist extensors | ECRB 5.9 (Lieber 1990); 3.5 (Mirakhorlo); 6.3 (Ruggiero). ECU 4.1 model (`benoit2025` in vivo 4.18); 4.6; 2.3 | ECRB 9–12°, ECU 4–11° | ECRB 2.93 ± 0.29 µm passive (`cromie2013`); 2.6 µm with the wrist extended (`lieber1994`, abstract) | ECRB 2–4 neuromuscular compartments (`ravichandiran2012`, abstract); ECRL–ECRB linking tendons in 27.6 % (`stoyanov2026`) | mixed |
| Wrist flexors | FCR 6.3; 7.6 (Mirakhorlo); 6.8 (Ruggiero). FCU 5.1; 7.0 (Ruggiero). PL 6.4; 8.9; — | FCU 12°; FCR 3°; PL 4° | — | FCU overlap zone 12.2 cm (`arnaout2022`, abstract): a long internal tendon | mixed |
| Finger flexors | FDS 7.5, FDP 7.9 (Lieber 1992); per-belly FDS 30.5–72.8 mm (`campisi2023`) | 5–8° | — | **FDS three aponeuroses and per-belly bellies** (`campisi2023`); FDP aponeurosis faces by belly (`campisi2024`) | full |
| Thumb and finger extensors | APL 3.8 (`benoit2025`); EPB 3.7; EPL 4.71; FPL 6.51 (all `benoit2025`, 18 adults); ED, EDM, EI from Lieber 1992 | 3–8° | — | — | full (Benoit) |

**Where the sources disagree.**
- **Latissimus fibre length.** Gerling's 26.6 cm in 8 cadavers agrees with Langenderfer (23–28 cm) and with the model's Seth-derived 21–31 cm.
  - Ruggiero's 6.7 cm is from one 104-year-old donor and should be set aside.
  - **Best-informed composite (judgement):** the thoracic bundles about 24 cm, the lumbar–pelvic–costal about 28 cm. That respects Gerling's significant regional difference. The range is 23–29 cm.
- **Latissimus force.** Gerling's PCSA (5.6 cm²) is much smaller than Holzbaur's volume-derived 13.9 cm². With 50.8 N/cm² it would give 284 N, against the model's 502 N.
  - The 262 cm³ volume ÷ 26.6 cm = 9.9 cm² (computed here) sits between them.
  - Gerling's donors were older and fixed. Their mass of 170 g is 153 cm³ at 1.112 g/cm³, about 0.58 of Holzbaur's living volume (computed here).
  - So the model's volume-based rule stays, with the fibre length from Gerling **(judgement)**.
- **Cuff.** Ward (fresh-frozen, 89 y) and Mathewson (fixed) agree on L₀ within 1.2 cm. They differ on pennation (0–5° against 7–13°). The model already uses Ward's sarcomere lengths.
- **Forearm.** Single-donor values (Mirakhorlo, Ruggiero) scatter ±40 % around the Lieber means that Holzbaur compiled.
  - Until Lieber 1990/1992 are read, the Holzbaur-compiled values are the best composite for ED, EDM, EI, FDS and FDP, and `benoit2025` (living adults) for the five muscles it measured **(judgement)**.

**Not measured anywhere found:**
- the dimensions of the deltoid's or the pectoralis's internal tendon sheets;
- regional fibre lengths of deltoid or pectoralis;
- DTI of any forearm or shoulder muscle other than the cuff, with numbers in text or tables;
- teres major sarcomere length.

## 4. Attachment footprints

Already committed (R10b and R7; `i_multi_arm_muscle_footprints_r10b.csv`, `i_elbow_attachment_footprints.csv`):

| Muscle | Footprints known | Atlas contact (build report) | Gap |
|---|---|---|---|
| Deltoid | clavicular origin 732 ± 127 (M) and 657 ± 147 mm² (F) (`herteleer2019`); humeral insertion 39.5 ± 9.3 mm long (`vohra2024`); the AC capsule covered 91 % | origins 11.6 / 8.3 / 18.0 cm²; insertions 0.9 / 4.6 / 1.3 cm² | insertion area by part not measured |
| Supraspinatus, infraspinatus | insertion 1.55 cm² / 1.76 cm² (`dugas2002`, abstract); 23 × 16 and 29 × 19 mm (`curtis2006`); origin 65.7 cm² ISP (`vanbeesel2025`) | ISP origin 73.5 cm², insertion 4.7 cm² | |
| Subscapularis | insertion 37.3 × 16 mm (`gabardo2024`); origin **104.5 cm²** (`vanbeesel2025`) | origin **25.0 cm²** | atlas origin a quarter of the one open mesh |
| Teres minor, teres major | origins 9.1 cm² each (`vanbeesel2025`); TM insertion 187 ± 89 mm² (`dancker2017`) | origins 17.2 / 15.1 cm² | |
| Pectoralis major | clavicular origin 740 mm² (M); insertion 68.8 ± 4.4 mm wide (`bois2020`), 81.4 mm long (`ganokroj2022`) | insertions 2.3 / 3.6 / 3.8 cm² | sternocostal origin not measured |
| Coracobrachialis | conjoint 48.9 mm² (`chahla2018`); mid-humerus insertion in 96 % (`nasr2024`) | 2.7 / 7.5 cm² | |
| Latissimus | insertion 94 ± 37 mm², tendon 36–48 mm wide | none | origin line from `bogduk1998` (abstract only) |
| Supinator | bare area 13.7 × 5.1 mm, 36.7 mm distal to the radial head (`benes2026`) | ulnar 5.7, radial 25.4 cm²; **no humeral origin in the line model** (I24) | total insertion not measured |
| Anconeus | ulnar insertion 73.2 ± 9.4 mm (`park2025-anconeus`) | 10.3 cm² | |
| Medial epicondyle group | origin order and anterior extents FCU 4.8, FCR 7.4, PT 5.7 mm (`dragisic2025`, abstract) | 0.9–3.5 cm² each | widths and heights paywalled |
| ECRB, ED | 237 mm² (`bernholt2020`); 8.3 × 7.6 and 5.1 × 7.3 mm (`kacena-merrell2026`, abstract) | 3.0 / 1.1 cm² | |
| FCR insertion | trapezial part 11.75 mm (`yeager2023`) | 0.9 cm² | |
| PQ, FPL, FDP, APL, EPL, EPB, EI | **none measured found** | atlas only | — |

**Reading (judgement).**
- **Shoulder.** The shoulder muscles' footprints are well covered for building the 3-D bodies. Their origins are broad, so the line model's single attachment point loses most of that.
- **Deep forearm.** The deep forearm muscles have only the atlas's contact. For them the build can only check the atlas's footprint against Gray's descriptions, not against numbers.

## 5. Fixes for the I24 paths (line model, no new bodies)

Each fix is aimed at a measured number and leaves the moment arms that are now in range unchanged. "Fit" means a value set by matching the model to the measurement: it is **derived**, and its residual has to be reported.

| I24 item | Cause (build report) | Proposed fix | Target, and check |
|---|---|---|---|
| ECU flexes the wrist in neutral rotation (model +2.7 mm; measured −4.0 ± 0.9 mm, `garland2018`) | The sheath is held on the ulnar head. In neutral rotation the hand turns about that point, so the tendon falls in front of the flexion axis. | Add a second holding point on the carpus, at the dorsal groove beside the triquetrum and the fifth metacarpal base, carried by the hand. Keep the ulnar-head point. Set its dorsal offset from the atlas surface FJ1472 at the carpus. | flexion −4.0 ± 0.9 mm in neutral (garland2018); deviation arms within 2 SD; forearm-rotation arms unchanged |
| APL extends where it flexes (model −2.5 mm; measured +6.8 ± 1.9 mm); EPB likewise (model −7, figure +4 mm) | The atlas draws the first-compartment tendons 3 mm behind the flexion axis. | Place the first-compartment holding point by the measured moment arm rather than the atlas: a palmar offset of the point on the radial styloid (derived), fitted to garland2018. Check against `gonzalez1997`'s experimental wrist moment arms (committed `a_gonzalez1997_fig3`). | APL +6.8 ± 1.9 mm, EPB about +4 mm; both still abduct (deviation −20 to −25 mm) |
| FCR has no pronation leverage (0.1 against 5.1–6.6 mm, `ettema1998`) | The path runs straight from the medial epicondyle, close to the forearm's rotation axis. | One holding point on the radius at about mid-forearm (where the FCR belly lies on FDS and the radius side of the flexor mass), or a radius cylinder as pronator teres has. Fit its offset to ettema1998 at three rotations (derived). | pronation 5.1–6.6 mm; wrist flexion 13 mm and deviation −7 mm unchanged within garland2018's SD |
| Ulnar deviation strength 17.9 N·m against 9.5 ± 2.2 (`delp1996`) | FCU (both heads) 461.9 N and ECU 205.9 N against Holzbaur's 128.9 and 93.2 N. The atlas FCU volume is 46.4 cm³ against 37.1 measured, and its fibres take the shortest compiled value (5.1 cm) | (a) FCU L₀: Ruggiero's 7.0 cm cuts FCU force by 27 % (computed here: 5.1 / 7.0), but it is one donor, so a composite with Lieber is needed first. (b) Scale volume to the cohort, not the atlas, for muscles outside ±1 SD (FPL, PT, subscapularis, pectoralis); a policy choice for the owner. (c) The FCU internal tendon (12.2 cm overlap zone, `arnaout2022`) enters only in 3-D. | ulnar deviation within 2 SD of delp1996, and the other registered studies (`wrist-strength-across-studies`) |
| Fibres shortening to 0.20–0.34 of optimal length (now ECRL 0.30 and FCR just under 0.40; ECRB and PL fixed in M-A) | ECRL's elbow moment arm, which agrees with measurement, takes three quarters of its fibre length over the elbow's range. | Not a path error **(judgement)**. Test whether it is real: the in vivo ECRB sarcomere lengths (`cromie2013`, `lieber1994`) and the passive-insufficiency literature. Do not change it until a measurement says otherwise. Tendon compliance is already in the model. | a measured ECRL sarcomere or fascicle length with the elbow flexed and the wrist extended (not found) |
| Supinator's humeral origin missing | One path from the ulna | Add `supinator_humeral`, from the lateral epicondyle, the radial collateral and the annular ligament (Gray) to the radius. Share the volume by the split of the atlas FJ1505 contact between humerus and ulna (derived). | ettema1998 supination arms; the elbow moment, about zero |
| APL's ulnar origin missing | One path from the radius | Add `abductor_pollicis_longus_ulnar` from the posterior ulna and interosseous membrane. Share the volume by footprint area (derived). | garland2018 / gonzalez1997 unchanged; forearm-rotation arm small |
| I29c: ECRB, ECU and ED bend the elbow at 90° (15.8, 3.9, 6.7 mm) | Straight lines from the lateral epicondyle beside the elbow's axis | Not fixable with a cylinder (build report). It is fixed by 3-D bodies lying on the capitellum and the radial head (B1) or by a holding point on the radial head carried by the radius **(judgement)**. | Gray's "assist extension", with no measured moment arm found; a measurement is needed (access table) |

## 6. Order and build rounds

**Importance for motion (judgement).**
- In the whole-arm run the hardest-working muscles are shoulder muscles: infraspinatus 0.80 of full activation, deltoid middle and front 0.68 and 0.56, supraspinatus 0.46, upper pectoralis 0.44 (`build-report.md`). By the arm's motion the shoulder group comes first.
- But the 3-D model runs the elbow curl with the shoulder held. Until it moves the humerus against the scapula, shoulder bodies only fill space.
- So the order is set by what the 3-D runs drive:
  - first the bodies that change the elbow and forearm results (I38, I43, I44, I45);
  - then the shoulder, once a 3-D shoulder run exists;
  - the thin deep forearm muscles last.

**Data availability, by group.** Each group has three things to cover: geometry, architecture and footprints.
- Rotator cuff: all three good, with two subjects of open geometry.
- Latissimus: architecture and insertion good; geometry must be built.
- Lateral elbow group: good.
- Medial flexor group: architecture good; footprints partial.
- Deltoid and pectoralis: geometry good; internal architecture described only qualitatively.
- Thin deep forearm muscles: geometry only, and footprints missing.

| Round | What | Why now | Tests against measurement | 8 mm cells added (computed here) | Needs first |
|---|---|---|---|---|---|
| **M0** | I24 fixes (section 5); add the two missing origins; remesh all 36 atlas surfaces to 3 mm (2 mm at tendons) with the R12d pipeline; replace the subscapularis surface's volume and origin area by measurement (vanbeesel2025, holzbaur2007vol) | Cheap; corrects the line model now; the remeshed surfaces are needed by every later round | section 5's targets; volumes within 1 SD of the cohort or flagged | 0 | none |
| **B1** | ECRB, supinator (humeral and ulnar layers), anconeus (three parts, `mcgee2026`), pronator teres ulnar head | The bed under brachioradialis and ECRL, where I38, I43 and I44 arise (R10b stage 1); fixes I29c | ECRB origin 237 mm²; supinator thickness 0.9–5.6 mm; anconeus insertion 73 ± 9 mm and fascicles (stevens2014); I38 moment signs; I44 fold counts | 382 (+12 %) | local refinement for supinator (R12a step 10) |
| **B2** | FCR, PL, FCU (both heads), FDS (both parts, three aponeuroses), coracobrachialis | Bed of pronator teres; receives the bicipital aponeurosis (I45); medial upper arm beside the short head | medial origin order (dragisic2025); PL belly 115 and tendon 156 mm (olewnik2017); FDS per-belly directions (campisi2023); FCU internal tendon 12.2 cm; coracobrachialis tendon 40 mm | 1,382 (+44 %) | the bicipital aponeurosis sheet (R12 step 13) |
| **B3** | supraspinatus, infraspinatus, teres minor, subscapularis (built to measured volume and origin), teres major | The best-documented group; carries the arm in the whole-arm run | Ward's sarcomere lengths at the side; regional SSP pennation (kim2015-ssp, wu2024); DTI pennation spread (zhang2024); footprints | 1,305 (+42 %) | a 3-D shoulder run (scapula fixed, humerus moving) |
| **B4** | deltoid (three parts, with seven internal tendons per `sakoma2011`), pectoralis major (three parts, with its segments and folded lower lamina) | Largest moment producers; the line model gives the deltoid's rotation leverage "probably several times too large" | deltoid origin and insertion footprints; pectoralis insertion 68.8 × 81 mm; Ackland's moment arms; segment count | 3,194 (+102 %) | B3; internal-sheet fibre templates (R12d section 3) |
| **B5** | latissimus built from measurements: a sheet from the T7–S line, iliac crest and ribs 10–12 to the intertubercular groove, thoracic and lumbar–pelvic–costal regions | Closes I23 | Gerling's regional PCSA ratio 36 : 64 and L₀ 26.6 cm; tendon 56–82 mm; insertion 94 mm² | ≈700–1,500 (judgement) | lumbar vertebrae and pelvis from release 4.0; a rib-cage contact surface |
| **B6** | FDP, FPL, PQ, ED, EDM, EI, EPL, EPB, APL, ECU (both heads) | Mostly thinner than one cell; their 3-D form adds little until resolved | volumes; retinaculum passage; finger excursions (later) | 1,533 (+49 %) | local refinement or a shell element; extensor retinaculum sheet |

The full arm would be about 3,119 + 7,796 + about 1,000 ≈ 11,900 cells, about 3.8 times today (computed here, with the latissimus at its midpoint).
- **Solver cost (judgement).** The direct solver's fill grows faster than linearly with the unknowns, so the cost per Newton step would grow more than 3.8 times.
- **Measure, don't guess.** Each round should be costed by P1's counters after it is built.

**What decides each round (judgement).** As in R10b, judge each round on I38's moment signs, I44's fold counts and the curl's Newton count before starting the next one.

## 7. Proposed CSV rows

All rows follow the committed format (`quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id`).

**For `b_multi_fibre_arrangement_r10b.csv` or a new `b_gerling2013_latissimus_regions.csv`:**

```
latissimus dorsi PCSA thoracic region,anatomical position,2.0,cm2,0.2,SEM,8,"formaldehyde-fixed cadavers embalmed in approximate anatomical position; region above the T12-L1 junction; pennation assumed 0; density 1.112 g/cm3","Results; Table 1",full,"36 % of whole-muscle PCSA; P < 0.0001 against the LPC region",gerling2013
latissimus dorsi PCSA lumbar-pelvic-costal region,anatomical position,3.6,cm2,0.3,SEM,8,"as above; region below T12-L1 incl. ribs 10-12, lumbar, sacrum, ilium","Results; Table 1",full,"64 % of whole-muscle PCSA",gerling2013
latissimus dorsi whole-muscle PCSA,anatomical position,5.6,cm2,0.5,SEM,8,as above,Table 1,full,"mass 170.4 +/- 15.6 g",gerling2013
latissimus dorsi sarcomere length thoracic region,anatomical position,2.75,um,,none,8,as above,Discussion,full,"no regional difference (P = 0.81)",gerling2013
latissimus dorsi sarcomere length LPC region,anatomical position,2.63,um,,none,8,as above,Discussion,full,,gerling2013
latissimus dorsi raw fascicle length with arms abducted about 100 deg,stretched,32.2,cm,0.4,SEM,4,"cadavers embalmed with arms abducted about 100 deg","Table 2",full,"sarcomere 2.64 +/- 0.04 um; not normalised in the source",gerling2013
```

**For a new `f_r14k_atlas_muscle_shape_census.csv` (computed here; one row per atlas surface, 36 rows as in section 1):**

```
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
subscapularis atlas volume,atlas subject,46.49,cm3,,none,1,"BodyParts3D 4.0 FJ1504, raw surface, welded; 1 mm voxels by ray parity",r14k section 1,computed,"holzbaur2007vol 164.5 +/- 63.9 cm3",bodyparts3d-2009
subscapularis belly median thickness,atlas subject,7.99,mm,5.34,p10,1,"minor extent of 2 mm slices square to the principal axis, slices >= 25 % of max area",r14k section 1,computed,"51 % of belly slices thinner than 8 mm",bodyparts3d-2009
(... one row per quantity per file; the script and its output are kept in the session scratch directory)
```

**Subject record (proposed for `subjects/arm-muscle-geometry.toml`):**
- `gerling2013`: n 12 (9 M, 3 F); age reported three ways (63.0 ± 11.0, range 45–83, Methods; 68.0 ± 11.0, Table 1; 68.3, Discussion); formaldehyde-fixed; 8 embalmed in anatomical position, 4 with arms abducted about 100°; one latissimus per cadaver, side not stated in the part read; micro-dissection; laser diffraction (method as read).
- **Atlas subject (BodyParts3D 4.0).** The details are not recorded in the atlas's documentation. The build report scales it as a man of 1.72 m and 65 kg; that is the model's assumption, not a record.

## 8. Book, labs and Lean

### Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| "When a body is thinner than its cells" | A body less than one cell thick moves with its cells; its 3-D form adds contact and volume but not bending. Resolution has to be judged per muscle, from its thickness, as section 1's census does. | the lattice embedding chapter; R12a's local refinement once written |
| "Making a muscle from measurements" | A muscle sheet built from an origin line, an insertion footprint, a volume and a fibre length, illustrated with latissimus. Why a shape built from measurements carries no atlas licence, and what it can't know (thickness distribution). | parametric shapes (R12 "Shapes from numbers") |
| "One line, many fibres: when a path lies" | Why a single line from a broad or epicondylar origin gets the wrong sign: ECU at the sheath, APL behind the axis, FCR near the rotation axis, the extensors at the elbow. Each fix is a held point, fitted and labelled. | the line-muscle and wrapping-surface chapters (`whole-arm-1d.md`) |

### Proposed labs

| Lab | What the reader does | What it shows | WASM size |
|---|---|---|---|
| Thickness against cell size | slides the cell size from 2 to 10 mm over the 36 atlas surfaces' slice thicknesses (precomputed table) | which muscles are resolved at which size | a table of about 36 × 200 slices; trivial |
| Move the ECU sheath | drags the carpal holding point of ECU and watches its flexion moment arm through pronation and supination against Garland's value | how one held point decides the sign | line model, one muscle, about 50 poses; trivial |
| Latissimus from numbers | sets the origin line, insertion and volume, and sees the sheet and its two regions' PCSA share | building from data | a few thousand triangles; small |

### Proposed Lean statements

- **Can be proved.** For a path made of straight segments through fixed points, the moment arm about an axis is the axis-direction component of r × t̂ at the segment that crosses the joint. Its sign is fixed by which side of the axis the held point lies on. That is a statement about vectors, provable in `proofs/Kenoma`.
- **Can be proved.** For a slab of uniform thickness t, 2V/A → t as its lateral size grows. So the census's sheet-thickness proxy is exact in the limit for thin sheets. For a cylinder it gives the radius, half the thickness, so it understates the thickness of round muscles.
- **Must be tested, not proved.** Whether a fitted holding point reproduces measured moment arms; whether bodies thinner than a cell change I38 and I44; that the remesh keeps volume and footprints.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Lieber R. L., Fazeli B. M., Botte M. J. 1990, Architecture of selected wrist flexor and extensor muscles, J Hand Surg Am 15:244–250 (`lieber1990`) | 10.1016/0363-5023(90)90103-X | ECRB, ECU, FCR, FCU architecture (n 5 per muscle) behind Holzbaur's values | library / interlibrary loan |
| Lieber R. L. et al. 1992, Architecture of selected muscles of the arm and forearm, J Hand Surg Am 17:787–798 (`lieber1992`) | 10.1016/0363-5023(92)90444-T | 21 forearm muscles, 154 specimens: the main forearm composite | library |
| Jacobson M. D. et al. 1992, Architectural design of the human intrinsic hand muscles, J Hand Surg Am 17:804–809 (`jacobson1992`) | 10.1016/0363-5023(92)90446-V | APL, EPB values | library |
| Langenderfer J. et al. 2004, Clin Biomech 19:664–670 (`langenderfer2004`) | 10.1016/j.clinbiomech.2004.04.009 | shoulder architecture behind Holzbaur's deltoid, cuff, pectoralis and latissimus values | library |
| Bogduk N., Johnson G., Spalding D. 1998, Clin Biomech 13:377–385 (`bogduk1998`) | 10.1016/S0268-0033(98)00097-3 | latissimus fascicle-by-fascicle attachments and lengths: the origin line for B5 | library |
| Fung L. et al. 2009, Clin Anat 22:500–508 (`fung2009`) | 10.1002/ca.20784 | pectoralis segment architecture for B4 | library; or the Agur lab |
| Leijnse J. N. et al. 2008 (`leijnse2008`) | PMC2666142 (not fetchable to us) | deltoid internal tendon architecture | manual download by the owner |
| `dragisic2025`, `kacena-merrell2026` | (registry) | medial and lateral epicondyle footprints for B1 and B2 | library |
| Bern shoulder segmentation (Diagnostics 2023, 13:1668) | 10.3390/diagnostics13101668 | possible labelled cuff MRIs | the corresponding author (data availability) |
| `kerkhof2018` MorphoSource P419 | MorphoSource | licence of a segmented forearm | the MorphoSource page or the authors |
| `fukuda2024` | (registry) | 88 men's arm segmentations | already drafted (`fukuda2024-data-request.md`) |
| Any measured flexion moment arm of ECRB, ECU and ED at the elbow | — | settles I29c | (search not done this round) |

## Sources

Existing registry ids used as they are:
- **Architecture, volumes, moment arms:** `holzbaur2005`, `holzbaur2007vol`, `ward2006cuff`, `mathewson2014`, `gerling2013`, `ruggiero2016`, `mirakhorlo2016`, `benoit2025`, `garland2018`, `gonzalez1997`, `ettema1998`, `delp1996`, `cromie2013`, `lieber1994`, `stevens2014`.
- **Fibre maps, segments and compartments:** `campisi2023`, `campisi2024`, `mcgee2026`, `sakoma2011`, `leijnse2008`, `fung2009`, `kim2015-ssp`, `wu2024`, `zhang2024`, `zhang2025-cuffatlas`, `friden2001deltoid`, `ravichandiran2012`, `arnaout2022`.
- **Footprints and variants:** `vanbeesel2025`, `herteleer2019`, `vohra2024`, `dugas2002`, `curtis2006`, `gabardo2024`, `dancker2017`, `bois2020`, `ganokroj2022`, `chahla2018`, `szewczyk2021`, `nasr2024`, `benes2026`, `park2023-supinator`, `park2025-anconeus`, `dragisic2025`, `bernholt2020`, `kacena-merrell2026`, `yeager2023`, `olewnik2017`, `stoyanov2026`, `kwon2026`, `lin2025`, `bogduk1998`.
- **Models and geometry data sets:** `seth2019`, `bodyparts3d-2009`, `bodyparts3d-licence`, `z-anatomy`, `open3dmodel-anatomytool`, `shin2012-vkh`, `schimmoeller2020`, `multis-simtk`, `fukuda2024`, `totalsegmentator-v3`, `kerkhof2018`, `diaz2026-bham`, `kneifl2023-darus`.
- **Other:** `lieber1990`, `lieber1992`, `jacobson1992`, `langenderfer2004`, `gray1918`.

New this round:

| Proposed id | Full citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `bern2023-shoulderseg` | Deep-learning-based segmentation of the shoulder from MRI with inference accuracy prediction. Diagnostics 2023;13(10):1668 (authors not recorded in the summary read) | 10.3390/diagnostics13101668; https://boris.unibe.ch/182497/1/diagnostics-13-01668.pdf | CC BY (MDPI) | abstract (search summary); data availability not checked |

`gerling2013` (Gerling M. E., Brown S. H. M. 2013, Architectural analysis and predicted functional capability of the human latissimus dorsi muscle, J Anat 223(2):112–122, doi 10.1111/joa.12074, PMC3724205) was already in the registry. It was **read in full** this round. Its PMC page states copyright of the Anatomical Society and no open licence, so only numbers are taken from it.
