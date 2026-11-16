# R10b — The shape, attachments and internal architecture of the arm's muscles and tendons

Research round, 2026-11-16. It answers the owner's request for more sources on "more kinds of tissue and details about the shape and attachment areas of these tissues", for building the arm's muscles and tendons as deformable bodies. It bears on issues I38 and I43–I45. Fascia, septa, aponeuroses as sheets, the interosseous membrane, bursae, fat pads, vessels, nerves and skin belong to the parallel round R10a and are not covered here. Nothing was built and no model value was changed.

**Marks used below.** *(inference)* marks a conclusion drawn here, not printed by a source. *(our arithmetic)* marks a number computed here. "Abstract" means only the abstract was read.

## Summary

- **What was gathered.**
  - 107 new sources in `reference/sources/arm-muscle-geometry.toml`: 58 read in full, 44 from the abstract only, and 5 records of a data set's terms.
  - Four tables:
    - `i_multi_arm_muscle_footprints_r10b.csv`: 106 rows of attachment footprints, shoulder to wrist.
    - `d_multi_muscle_tendon_junctions_r10b.csv`: 98 rows on muscle–tendon junctions, internal and free tendons, and the heads of the biceps.
    - `f_multi_muscle_shape_r10b.csv`: 34 rows on shape along the muscle and with contraction.
    - `b_multi_fibre_arrangement_r10b.csv`: 95 rows on regional, three-dimensional fibre arrangement.
  - 88 subject records in `reference/measurements/subjects/arm-muscle-geometry.toml`.
  - Three earlier records (lin2025, zhang2024, wu2024) now also cover the new tables.
- **The biceps' heads.**
  - In the atlas, the short head's surface lies against the long head's for 184 mm, from 14 to 198 mm above the elbow. The tissue arm ties them only over the short head's last 3.9 cm², where its surface ends.
  - The anatomy is different. The usual biceps has two bellies that join at mid-arm (59 % of 100 limbs, `szewczyk2022`). They share a 64 mm internal tendon, 12 mm wide, that runs up into the belly above the muscle–tendon junction (`walton2015`). That internal tendon continues into a 63 mm free tendon of about 6 × 3 mm, which turns 90° so that the short head's fibres reach the distal part of the tuberosity.
  - The atlas draws that free tendon with 1.4 to 2.3 times the measured cross-section *(our arithmetic)*.
- **Brachioradialis and ECRL origins.**
  - The atlas's ECRL origin matches the one measurement (`bernholt2020`) within 3.5 mm and 2 % of area.
  - Brachioradialis has still not been measured directly. The best full-text evidence puts the top of its bony origin at about 69 mm above the lateral epicondyle. The tissue arm binds it up to 96 mm, the atlas's contact, and that upper part is where I44 counts most of its folds (finding `brachioradialis-origin-upper-end`).
  - `tirrell2013` adds that brachioradialis keeps more than 80 % of its elbow torque with its distal tendon cut up to 7 cm from the styloid, because its pull also reaches the radius through fascia.
- **Shape and fibre directions.** No open study measures muscle curvature or cross-section near the origins of brachioradialis or ECRL at several elbow angles. No DTI of the elbow muscles (biceps, brachialis, brachioradialis, triceps) gives numbers in its text or tables: joshi2024 tracked the biceps, but prints its results in figures only.
  - **Thickness.** In living arms the biceps-plus-brachialis layer is 22–24 mm thick in a mixed group, and 23–28 mm for the biceps alone in young men. In the atlas pose the same layer is 32–34 mm over the distal half of the arm.
  - **Change with contraction.** When the biceps contracts its belly thickens and narrows (`akagi2011`, abstract), and its core expands 0.34 in the sagittal plane while it shortens 0.23 (`zhong2008`).
  - **Regional fibre maps** exist for anconeus, FDS, FDP, supraspinatus, deltoid and pectoralis major.
- **Data sets.**
  - Openly downloadable, and useful, under CC BY:
    - the rotator-cuff and teres major meshes, with their origin areas, of one 81-year-old man (`vanbeesel2025`);
    - the Stuttgart five-muscle upper-arm finite-element meshes (`kneifl2023-darus`);
    - the Multis tissue-thickness data (`neumann2018`, `schimmoeller2020`), which has no individual muscles;
    - TotalSegmentator, whose open labels have no arm muscles.
  - Available only on request: the largest arm-muscle segmentation (88 young men, `fukuda2024`), the UNSW cuff DTI cohort and all the fibre-bundle digitisations.
- **What to add first.** ECRB and supinator are the bed under brachioradialis and ECRL, which is where I38 and I44 arise. Next come the medial flexor–pronator group, which also receives the bicipital aponeurosis (I45), then anconeus and coracobrachialis. The staged proposal (section 7) puts rebinding the existing bodies to the measured footprints first, because it adds no bodies.

## 1. What was searched and how deep

- **How the search was run.** Four literature passes ran in parallel: upper-arm and shoulder footprints, elbow and forearm footprints and junctions, shape and junctions, and fibre maps and data sets. Every source was fetched from Europe PMC, PMC, a publisher's open page or an author's page. No shadow library and no OpenStax text was used.
- **Checks against the source text.** Six key numbers were re-checked against the raw full text before use:
  - walton2015: internal tendon 63.8 mm;
  - szewczyk2022: two bellies joining at mid-arm in 59 %, and the belly lengths;
  - nasu2019: long-head origin 31.2 mm wide;
  - krogh2017: common extensor tendon 4.87 mm;
  - mcgee2026: Table 1. Table 1 prints the distal part's fibre length as 18.6 mm, and its Discussion as 18.8 mm.
- **Summary reads.** A few sources came through a page summary with verbatim quotes, not raw XML:
  - recorded as full: tirrell2013, benes2022, zhong2008, sakoma2011;
  - recorded as abstract: joshi2024, kerkhof2018.
- **Discrepancies inside sources**, noted in the rows:
  - krogh2017 gives sex counts as 134/134 in the text and 132/132 in its table.
  - naredo2024's text value (3.5 cm) differs from its own table (3.3 cm, our arithmetic).
  - wu2024 calls deep-region sarcomeres "shorter" in its Results, but its numbers say longer.
  - zhou2022 and mcgee2026 disagree with themselves on age.
- **Licences.** Several articles are CC BY-NC-ND or CC BY-NC-SA. Only facts and numbers were taken from them; no file was committed.
- **The blaker2026 data set is CC BY-SA 4.0.** By the owner's decision (2026-11-16), per-tendon values computed from it are held only in the local, git-ignored `reference/sources/extra-citations`; committed text cites the article's printed means.

## 2. Per muscle: what is now known and what is missing

"New" means added in this round. Earlier rounds' rows (R7: `i_elbow_attachment_footprints.csv`, and data round 3) are cited where they complete the picture.

### Biceps brachii (tissue arm: two bodies)

| Part | Measurement | n, subjects | Source (read) |
|---|---|---|---|
| Long-head origin | Footprint at the labrum 3.09 ± 1.06 mm wide, 11.03 ± 1.64 mm long. On the supraglenoid tubercle in 60 % of shoulders, labrum only in 40 %. Centred at 11 o'clock in 57 % | 30 shoulders, 67 y | `nguyen2026-lhb` (full) |
| Long-head origin | Labral share about 50 % | 105 | `vangsness1994` (abstract) |
| Long-head origin | Labral type: entirely posterior in 28 % (cadavers) and 63 % (cadavers); in 3.4 % at arthroscopy of 669 patients | | `tuoheti2005` (abstract), `nguyen2026-lhb`, `lu2023-lhb` (full) |
| Short-head origin | Conjoint footprint with coracobrachialis on the coracoid 48.9 mm² (95 % CI 35.6–62.2), centre 3.0 mm from the apex | 10 fresh-frozen | `chahla2018` (full, author's copy) |
| Short-head origin | Short head's attachment on the coracoid 11.9 mm wide, 3.3 mm thick (women) | 145 embalmed limbs | `zielinska2022` (full) |
| Proximal tendons | Long head 133.5 mm (women) and 143.9 mm (men); short head about 80 mm | 100 limbs | `szewczyk2022` (full) |
| Proximal tendons | Long head's free tendon 89 mm (as the article prints) | 8 fresh-frozen | `blaker2026-data (local)` (full, our arithmetic) | *(Revised 2026-11-16: per-tendon values computed from blaker2026's CC BY-SA dataset were removed here and are held only in the local `extra-citations`, by the owner's decision; the article prints the elbow tendons' means, 83 mm and 17.39 mm², and the long head's 89 mm.)*
| Bellies | Long head 140.7 (women) and 166.4 mm (men); short head 153.3 and 176.7 mm. The sex differences are significant | 100 | `szewczyk2022` |
| How the heads join | Two heads in 64 % of limbs: in 59 % two bellies join at mid-arm, in 5 % a single belly joins near the groove. Three heads in 26 %, four in 6 %, five in 4 % | 100 | `szewczyk2022` |
| How the heads join | Accessory heads in 9.6 % (men 10.2 %, women 7.3 %), mostly humeral | meta-analysis, 10,603 limbs | `benes2022` (full) |
| How the heads join | "Separable until about 7.5 cm above the elbow" | | `gray1918` (R7) |
| Distal internal tendon | Deep aponeurosis 63.8 ± 11.6 mm long above the muscle–tendon junction, 12.0 ± 4.2 mm wide. A thick sagittal collagen band runs between the heads | 10 embalmed, 3-D digitised | `walton2015` (full) |
| Distal free tendon | 63.0 ± 9.4 mm long, 6.0 × 3.0 mm at mid-length, total tendon 126.7 mm. Bifid in 4 of 10. Turns 90° so that short-head fibres reach the distal tuberosity | 10 | `walton2015` |
| Distal free tendon | Free length and cross-section held locally; elbow tendons' printed means 83 mm and 17.39 mm² | 8 | `blaker2026-data (local)` (our arithmetic) | *(Revised 2026-11-16: per-tendon values computed from blaker2026's CC BY-SA dataset were removed here and are held only in the local `extra-citations`, by the owner's decision; the article prints the elbow tendons' means, 83 mm and 17.39 mm², and the long head's 89 mm.)*
| Distal free tendon | 69 mm by MRI in vivo | | `beeler2021` (R7) |
| Distal free tendon | About 23 mm² in young men | | `smart2021` (R7) |
| Distal free tendon | Bifid on 3 T MRI in 30 % | patients with partial tears | `boyle2023` (full) |
| Distal junction | 10.8 (women) and 12.9 mm (men) wide, about 3.1 mm thick | 100 | `szewczyk2022` |
| Insertion | Long head proximal 48 mm², short head distal 60 mm² | | `athwal2007` and others (R7, abstracts) |
| Shape | Thickness from the superficial to the deep aponeurosis 28.2, 24.5 and 23.5 mm at 55, 65 and 75 % of the acromion–cubital-fossa distance | 15 young men | `attarieh2025` (full) |
| Shape | Largest cross-section at 46 % of the muscle's length | 1 man | `hallock2018` (registered) |
| Change with contraction | Mid-sagittal principal strains on flexion: core −0.23 ± 0.07 and +0.34 ± 0.14; anterior surface −0.15 and +0.03 | 6, cine DENSE MRI | `zhong2008` (full) |
| Change with contraction | Thickness up, width down at every level at 30 % MVC | 11 | `akagi2011` (abstract) |
| Change with contraction | Cross-section rises around the belly and falls distally, levelling off above 60 % MVC | 14 | `akagi2015` (abstract) |
| Change with contraction | Thickness barely changes in passive motion | 10 | `jin2024` (full, figures only) |
| Fibres | DTI tractography of biceps and FCU at 1.5 T. Numbers are in figures only. Probabilistic tracking gives fascicles 25 % longer than deterministic | 10, 66 y | `joshi2024` (abstract) |

**Missing.**
- An open, numerical cross-section profile of the biceps along its length, at several elbow angles. `kobayashi2026` (MRI, every 1 % of length, biceps, brachialis and brachioradialis) is CC BY but its publisher returned HTTP 403.
- A measured length of the fusion of the two bellies in millimetres. Cucca 2010 (not registered), cited by walton2015 for "6/20 bellies separate down to the tendon", was not read.

### Brachialis

- **New in this round:**
  - Thickness from the superficial aponeurosis to the humerus, 5.7 ± 0.7 mm at 65 % and 11.1 ± 1.5 mm at 75 % of the acromion–cubital-fossa distance; not visible at 55 % (`attarieh2025`, 15 young men).
  - Biceps-plus-brachialis thickness 21.8–23.7 mm at 50–70 % of the acromion–epicondyle distance, thickest distally (`sato2021`, 12 mixed-sex adults).
- **Known before:**
  - the ulnar footprint, 33 × 10 mm, 224 mm² (kamineni2015-brachialis);
  - the two heads (leonello2007, tagliafico2013).
- **Missing:**
  - Any measured origin footprint: its proximal extent beside the deltoid insertion, its width, the two heads' origins. Leonello 2007 and Ilayperuma 2019 are closed.
  - The internal aponeurosis of the deep head.
  - Fibre directions in 3-D.

### Brachioradialis

- **Origin: not measured anywhere found.** The bounds are set out in section 3.2 and in finding `brachioradialis-origin-upper-end`.
- **Insertion and load path** (`tirrell2013`, full; 5 fresh-frozen arms, epicondyle to styloid 259 ± 5 mm):
  - With the insertion released 27, 46 and 52 mm from the styloid tip, the elbow kept 95, 90 and 86 % of its torque, and more than 80 % up to 7 cm.
  - Tendon stiffness stopped rising at 18 mm, which the authors read as the proximal end of the bony footprint.
  - Releasing the tendon from the tissue around it gains 22.2 mm of passive excursion (`friden2001-br`, abstract).
  - So the distal tendon is bound along its length by fascia, not only at its end. That is R10a's sheet, and the tissue arm binds only the far 15 mm *(inference)*.
- **Tendon:**
  - free length and cross-section held locally (elbow tendons' printed means 83 mm, 17.39 mm²) (`blaker2026-data (local)`, our arithmetic); *(Revised 2026-11-16: per-tendon values computed from blaker2026's CC BY-SA dataset were removed here and are held only in the local `extra-citations`, by the owner's decision; the article prints the elbow tendons' means, 83 mm and 17.39 mm², and the long head's 89 mm.)*
  - Murray 2000's 16.9 cm tendon length.
  - Both are well above the line muscle's 54.7 mm tendon slack length (finding `brachioradialis-tendon-length`).
- **Missing:**
  - the origin footprint;
  - the length of the internal tendon;
  - fibre directions near the origin;
  - shape across elbow angles. `kobayashi2026`'s MRI profile is blocked.

### Pronator teres

- **Medial epicondyle origin:** its anterior extent is 5.7 mm and it starts 4.6 mm from the posterior ridge (`dragisic2025`, abstract).
- **Ulnar head:** absent in about 14 % (`podlasinska2025`, a review of Olewnik's series); present in 86 % (olewnik2018, R7).
- **Missing:**
  - the size of the insertion on the radius;
  - where its belly turns into tendon;
  - any fibre map.

### Extensor carpi radialis longus

- **Origin** (bernholt2020, R7): 451 mm², from 4.2 mm below to 45.2 mm above the lateral epicondyle.
- **New:**
  - Free tendon length and cross-section held locally (wrist tendons' printed mean free length 123 mm) (`blaker2026-data (local)`). *(Revised 2026-11-16: per-tendon values computed from blaker2026's CC BY-SA dataset were removed here and are held only in the local `extra-citations`, by the owner's decision; the article prints the elbow tendons' means, 83 mm and 17.39 mm², and the long head's 89 mm.)*
  - Linking tendons between ECRL and ECRB in 27.6 % of 58 limbs (`stoyanov2026`, full).
  - The overlap zone, where belly and tendon run side by side and the tendon can be used for transfer, is only 0.1 cm for ECRL against 0.6 cm for ECRB (`sarosi2026`, abstract). So the ECRL's belly ends almost where its tendon starts *(inference)*.
- **Missing:**
  - the insertion footprint on the second metacarpal;
  - the musculotendinous junction measured from a landmark;
  - fibre directions.

### Triceps brachii

- **Long-head origin** (`nasu2019`, full; 53 embalmed shoulders):
  - 31.2 ± 4.2 mm wide on the dorsal and 24.0 ± 2.7 mm on the costal surface of the scapula, V-shaped;
  - it attaches through uncalcified fibrocartilage, fuses with the inferior capsule and partly with the posterior labrum.
  - Tendon 2.69 cm wide, with a capsular slip of 1.43 × 1.01 cm (`handling2010`, abstract).
- **Lateral head:** a band at its proximal attachment in the spiral groove, 1.54 × 0.8 cm, in 15 of 20 arms (`jenkins2021`, abstract).
- **Distal end:** it could not be isolated as a free tendon because muscle and tendon are joined along its whole length (`blaker2026`). This agrees with R7's finding that the medial and lateral heads insert as muscle under a superficial aponeurosis (kamineni2024).
- **Shape in living arms** (`wakahara2012`, `wakahara2013`, `maeo2023`; abstracts): only how cross-section and volume change with training by region.
- **Missing:**
  - the origin lengths of the lateral and medial heads along the humerus relative to the spiral groove;
  - the dimensions of the aponeurotic laminae;
  - DTI.

### Coracobrachialis (not in the tissue arm)

- **Heads:** two in 42.6 % (`szewczyk2021`, full, 101 limbs) and in 63 % (`nasr2024`, full, 100 limbs).
- **Origin:** head 1 is 7.15 mm (women) and 7.80 mm (men) wide.
- **Insertion:**
  - tendon about 40 mm;
  - a second slip joining the medial head of triceps in 39.6 % (szewczyk2021);
  - inserts on the middle of the anteromedial humerus in 96 % (nasr2024).
- **Missing:** the insertion as a fraction of humeral length.

### Anconeus (not in the tissue arm)

- **Footprint** (`park2025-anconeus`, full; 30 elbows):
  - ulnar insertion 7.32 ± 0.94 cm long;
  - borders 2.51 cm (epicondyle to the olecranon side) and 8.05 cm (epicondyle to the ulna);
  - sizes correlate with height.
- **Fibre map** (`mcgee2026`, full; 8 embalmed elbows, 179–750 digitised bundles each). There are three parts:
  - proximal: transverse bundles, no aponeurosis, 24.3 ± 6.4 mm, 26.6°;
  - distal: an aponeurosis from the epicondyle, on the surface above and inside the muscle below, with fibres on both faces; 18.6 ± 5.4 mm, 17.6°;
  - deep: from the capsule to the interosseous membrane and the ulna.
- **Pennation:** 21.0° by volumetric digitisation, against 71° by sampling four surface sites.
- **Register:** finding `anconeus-fibre-length-digitised`.

### Supinator (not in the tissue arm)

- **Insertion** (`benes2026`, full; 100 limbs): in 56 % the superficial and deep layers insert separately, leaving a bare area 13.7 × 5.1 mm that begins 36.7 mm distal to the radial head.
- **Layers:** one in 71 %, two in 29 % (`thomas2000`, abstract).
- **Thickness in vivo** (`park2023-supinator`, full; 62 arms): 0.9, 4.2, 5.6 and 5.4 mm at 1, 2, 3 and 4 cm distal to the radial head.
- **Missing:** the total insertion length and width.
- **Consequence:** the muscle is thinner than one 5 mm cube over its first 2 cm *(inference: it cannot be resolved on the tissue arm's lattice)*.

### ECRB and the common extensor origin (not in the tissue arm)

- **ECRB origin:**
  - 237 mm², the only humeral footprint that crosses the radiocapitellar joint line (bernholt2020, R7);
  - 13 ± 2 × 7 ± 2 mm under the distal supracondylar ridge (`cohen2008`, abstract);
  - 8.3 × 7.6 mm (`kacena-merrell2026`, abstract);
  - purely tendinous, over a capsule 3.3 mm wide (`nimura2014`, abstract).
- **EDC origin:** 5.1 × 7.3 mm, its distal edge touching the LCL (`kacena-merrell2026`).
- **Common extensor tendon thickness by ultrasound** (`krogh2017`, full; 264 adults aged 20–96):
  - 4.87 ± 0.78 mm at the plateau in the dominant arm; women 4.70, men 5.05;
  - rises with height (1.81 mm per m) and weight, not with age.
  - Healthy controls 4.34 ± 0.50 mm (`hung2025`, full).
- **ECRB free tendon:** held locally (wrist tendons' printed mean free length 123 mm) (`blaker2026-data (local)`). *(Revised 2026-11-16: per-tendon values computed from blaker2026's CC BY-SA dataset were removed here and are held only in the local `extra-citations`, by the owner's decision; the article prints the elbow tendons' means, 83 mm and 17.39 mm², and the long head's 89 mm.)*

### Common flexor–pronator origin, FCR, palmaris longus, FDS, FCU (not in the tissue arm)

- **Medial epicondyle** (`dragisic2025`, abstract): the origins begin 4.2–4.6 mm from the posterior ridge. Their anterior extents are FCU 4.8, FCR 7.4 and PT 5.7 mm; the MCL starts at 10.4 mm.
- **FCR:**
  - belly 12.4 cm, tendon 15.0 cm (`potu2016`, abstract);
  - trapezial insertion 11.75 mm long (`yeager2023`, full).
- **Palmaris longus** (`olewnik2017`, full): present in 92.5 %; belly 115.0 mm, tendon 155.9 mm, forearm 254.8 mm.
- **FDS** (`campisi2023`, full; 10 embalmed forearms):
  - three intramuscular aponeuroses;
  - per-belly fibre bundle lengths from 30.5 mm (proximal belly) to 72.8 mm (middle finger);
  - fibres from the epicondylar aponeurosis run vertically, those from the radial shaft obliquely.
- **FDP** (`campisi2024`, full): the aponeurosis faces by belly.
- **Overlap zones** (`arnaout2022`, abstract): FCR 3.5, FCU 12.2, FDS 2.7–5.9, FDP 7.6, FPL 6.5 cm.
- **Missing:** FCU's origin length along the ulna, and the footprints measured as areas.

### Shoulder muscles (line muscles in the model)

New footprints, recorded for later bodies:
- subscapularis: 37.3 × 16 mm, tendinous above and muscular below (`gabardo2024`, full);
- supraspinatus 1.55 cm² and infraspinatus 1.76 cm² (`dugas2002`, abstract);
- teres major 187 ± 89 mm² and latissimus 94 ± 37 mm² (`dancker2017`, full);
- pectoralis major 68.8 ± 4.4 mm wide, not correlated with height (`bois2020`, full); 81.4 mm long in men (`ganokroj2022`, full);
- deltoid insertion 39.5 ± 9.3 mm (`vohra2024`, full);
- deltoid origin on the clavicle, by sex (`herteleer2019`, full);
- cuff origin areas on the scapula of one 81-year-old man with open meshes (`vanbeesel2025`, full).

## 3. The atlas against the measurements

### 3.1 How the atlas was measured

- **Script.** The BodyParts3D release-4.0 surfaces the builder reads were measured here with the builder's own rule: contact within 2 mm (`contact_reach_mm`). The pure-Python scripts are kept outside the repository (scratch `atlas_measure.py`, `atlas_thickness.py`); no cargo was run.
- **Axes.**
  - Along the humerus, distances are taken on the axis from the midpoint of the epicondyles (EM) to the centre of the head, which is 266.9 mm long in the atlas.
  - "Above LE" is that axial distance from the lateral epicondyle.
  - Cross-sections are cut square to that axis.
- **Pose.** The atlas pose has 166° between the humeral and forearm axes, about 14° of flexion.
- **Status.** These are numbers of one atlas subject, computed here. None is a measurement.

### 3.2 Brachioradialis and ECRL origins

| | Atlas contact with the humerus | Measured |
|---|---|---|
| ECRL | 461 mm², from 4.3 mm below to 48.7 mm above LE | 451 mm² (95 % CI 364–539), from 4.2 mm below to 45.2 mm above LE (`bernholt2020`, 10 male arms) |
| ECRB | 303 mm², from 7.2 mm below to 24.9 mm above LE | 237 mm² (192–283) (`bernholt2020`); 13 × 7 mm (`cohen2008`) |
| Brachioradialis | 609 mm², from 5.7 mm below to 96.3 mm above LE. By 10 mm band above LE: 155 mm² at −10 to 0, 26 at 0–10, none at 10–40, then 83, 43, 101, 86, 57, 57 from 40 to 100 mm | Not measured directly. The lateral supracondylar ridge is 68.6 mm long (`bernholt2020`). Park's origin point lies 81.8 ± 14.9 mm below the deltoid tuberosity (`park2019`) |

- **ECRL.** The atlas surface agrees with the measurement within 3.5 mm at its upper end and 2 % in area. The ECRL binding is not the cause of I38, as the tissue report already says.
- **ECRB.** The atlas's ECRB contact is 28 % larger than the mean, just above the measurement's 95 % CI.
- **Brachioradialis.** In the atlas it lies on the humerus over the epicondyle too (155 mm² below 0 mm), where ECRL and ECRB arise. The builder's footprint (start 45.2 mm) already drops that part.
- **The upper end.**
  - On the atlas humerus the deltoid's contact ends 137–154 mm above LE across its three parts.
  - park2019's point was measured going distally from the tuberosity, so it is the origin's upper end. Placed on the atlas it falls 55–72 mm above LE *(our arithmetic; Park does not define which point of the tuberosity was used)*.
  - That agrees with the ridge's 68.6 mm. Gray 1918 puts the rest of the origin on the lateral intermuscular septum.
  - So about 200 mm² of the 410 mm² now bound, the bands from 70 to 100 mm, lies above any measured bony origin *(our arithmetic)*. It sits in the fifth of the muscle nearest its origin, where I44 counts 75 of brachioradialis' 137 folded edges.
- **Register:** finding `brachioradialis-origin-upper-end` proposes ending the bone binding at 68.6 mm. The part above would be bound to the septum once R10a's septum exists and left free until then.

### 3.3 The biceps' heads, fusion and distal tendon

- **Where the heads touch in the atlas.**
  - The short head's surface lies within 2 mm of the long head's from 14 to 198 mm above EM, over 5,123 mm².
  - The contact is spread along the whole length: 81–494 mm² in every 10 mm band.
  - The two surfaces are within 0.1 mm of each other in every 20 mm band from 0 to 180 mm, and separate above 200 mm.
- **Where the atlas ends the short head.**
  - Its surface ends 14 mm above EM.
  - The long head's surface carries the shared tendon on to the radius: contact 12.8–36.2 mm distal to the centre of the radial head, 258 mm².
  - The tissue arm ties the short head to the long head only over its last 3.9 cm² *(the far end of the contact)*. It lets the two bellies separate everywhere above.
- **Measured.**
  - The bellies usually join at mid-arm (59 %, `szewczyk2022`); Gray says they are separable to about 7.5 cm above the joint.
  - They share an internal tendon 63.8 mm long and 12 mm wide that runs up inside the belly above the muscle–tendon junction (`walton2015`).
  - A sagittal collagen band lies between the heads.
  - The tendon turns 90°, so the short head inserts distally (athwal2007: long head proximal 48 mm², short head distal 60 mm²).
  - Reading these together *(inference)*: the heads should be tied along roughly their lower half, through a shared internal tendon reaching about 64 mm above the junction, and not only at the short head's tip.
- **The atlas's free tendon is too thick.**
  - The long head's surface below EM has a cross-section of 33–50 mm² (−40 to 0 mm), about 10 × 5 mm.
  - Measured: the elbow tendons' printed mean 17.39 mm² ex vivo (`blaker2026-data (local)`), about 23 mm² in living young men (`smart2021`), 6.0 × 3.0 mm at mid-length (`walton2015`). *(Revised 2026-11-16: per-tendon values computed from blaker2026's CC BY-SA dataset were removed here and are held only in the local `extra-citations`, by the owner's decision; the article prints the elbow tendons' means, 83 mm and 17.39 mm², and the long head's 89 mm.)*
  - So the atlas's tendon is 1.4 to 2.3 times the measured cross-section *(our arithmetic: 33–50 mm² against smart2021's 23 mm²)*.
- **Largest cross-section.**
  - In the atlas the two heads together are largest at 120 mm above EM (1,421 mm²). That is about 47 % of the belly's length from its proximal end *(our arithmetic: belly 20–210 mm above EM)*.
  - `hallock2018` (one man) found 46 %.

### 3.4 Thickness in front of the humerus

- **Method.** An anterior ray was cast from the humeral axis, square to it.
- **Atlas.** At 80–120 mm above EM, the outer surface of the biceps lies 32–34 mm from the bone surface. Brachialis is 8–9 mm of that.
- **In living arms.**
  - Biceps plus brachialis 21.8–23.7 mm (`sato2021`, mixed sex, fascia to humerus).
  - Biceps alone 23.5–28.2 mm, with brachialis 5.7–11.1 mm under it (`attarieh2025`, young men).
  - 2.2–2.7 cm from the skin in trained women (`zabaleta-korta2023`).
- **Comparison.** The atlas's layer is at the men's value and about 40 % above the mixed group's *(our arithmetic; sites mapped as fractions of arm length, approximately)*.
- **The atlas subject's details are not recorded.**

### 3.5 Other attachments

| Muscle | Atlas | Measured | Agreement |
|---|---|---|---|
| Biceps short head and coracobrachialis on the coracoid | 50 mm² | conjoint 48.9 mm² (`chahla2018`) | close |
| Biceps long head on the scapula | 120 mm² | footprint 3.1 × 11.0 mm, about 34 mm² *(our arithmetic, as a rectangle)* (`nguyen2026-lhb`) | atlas about 3.5 times larger; its contact also takes in the tubercle region |
| Brachialis origin | 6,386 mm², from 12 mm below to 170 mm above EM | Gray: the lower half of the front of the humerus, embracing the deltoid insertion, to within about 2.5 cm of the articular margin | The atlas's lower 25 mm lies where Gray puts the capsule. The tissue arm already binds only 57 % of the contact |
| Triceps medial head origin | from 3 mm below to 207 mm above EM | Gray: to within about 2.5 cm of the trochlea | same pattern as brachialis |
| Coracobrachialis insertion | 747 mm², 118–162 mm above the medial epicondyle (44–61 % of the humeral length) | middle of the anteromedial surface in 96 % (`nasr2024`) | consistent |
| Anconeus on the ulna | 7.6 to 93.7 mm distal to the olecranon tip (86 mm) | ulnar insertion 73.2 ± 9.4 mm (`park2025-anconeus`) | atlas 1.4 SD long |
| Supinator on the radius | 2,542 mm², from 4 mm above to 99.6 mm distal to the radial head centre | bare area 36.7–50.4 mm distal in 56 % (`benes2026`); no total length measured | not testable |
| Pronator teres on the radius | contact 29–116 mm distal to the radial head (bound at its far end) | no insertion size found | not testable |

## 4. Fibre arrangement in three dimensions

- **DTI, rotator cuff.** Measured for the cuff only:
  - `zhang2024`, registered: within-muscle coefficient of variation 58 % in pennation and 26–40 % in fascicle length.
  - `zhang2025-cuffatlas`, full: a mixed-sex atlas would not register, so male and female atlases were built. They predict a subject's fibre directions to a median 13.8° (men) and 11.2° (women).
  - `marth2024`, full: supraspinatus at 3 T, 10 volunteers, 15.6° anterior and 10.7° posterior.
  - For the forearm, `joshi2025` (full) is the only DTI found, in FCR and FDP of children and young adults, and its numbers are in figures only.
  - None was found for biceps, brachialis, brachioradialis, triceps or deltoid. joshi2024 tracked the biceps but prints its numbers only in figures.
- **Dissection-based 3-D digitisation** (the Agur laboratory's MicroScribe series):
  - anconeus (`mcgee2026`);
  - FDS (`campisi2023`), with three aponeuroses and per-belly architecture;
  - FDP (`campisi2024`): bellies 3–5 have fibres on both aponeurosis faces in the upper third and on the deep face only below;
  - supraspinatus (`kim2015-ssp`, full: torn-tendon specimens, with pennation measured separately at the origin end and the tendon end of each bundle);
  - pectoralis major (`fung2009`, abstract): the sternal head is in 6–7 segments, the lowest folding into a trough. It is the clearest description of fibres fanning from a broad origin, but paywalled.
  - deltoid: seven intramuscular tendons define seven segments (`sakoma2011`, full).
- **What this means for broad origins *(inference)*.** In every digitised muscle with a broad origin (anconeus, FDS, supraspinatus, pectoralis major), the fibres leave that origin onto one or more internal aponeuroses. Their direction changes steadily across the origin, not abruptly. A deformable body whose fibre field runs parallel to the muscle's line right up to a broad bound origin, as ECRL's 10.8° mean angle suggests, has no such sheet to spread the load.
- **Not found:**
  - numerical fanning angles across an origin;
  - measured fascicle curvature (joshi2024 has it in figures only);
  - any published fibre point cloud. All are "on request".

## 5. Open three-dimensional data sets

| Data set | Source id | Access, licence | Subjects | What it would give this project |
|---|---|---|---|---|
| Hominoid shoulder muscle meshes | `vanbeesel2025` | open (Zenodo), CC BY 4.0 | 1 man, 81 y (and 8 apes) | OBJ meshes of the cuff and teres major and their scapular origin areas; the one open set with origin areas |
| Stuttgart upper-arm FE results | `kneifl2023-darus` | open (DaRUS), CC BY 4.0 (registry depth) | 1 (Visible Human Male geometry) | volumetric meshes with node connectivity for triceps, anconeus, biceps, brachialis and brachioradialis: a second, independent geometry of the same elbow muscles |
| Digital human forearm and hand | `kerkhof2018` | MorphoSource P419; licence not verified (fetch blocked) | 1 man, 60 y, fresh-frozen | 7 T MRI and CT, segmented forearm muscles, STL |
| Multis in vivo | `neumann2018` | open (SimTK), CC BY 4.0 with a use agreement | 100 (50 M, 50 F), age, height, mass, activity | skin, fat and muscle thickness at three levels and four sides; muscle as one layer |
| Multis cadaver limbs | `schimmoeller2020` | open (SimTK), CC BY 4.0 | 9 (4 F, 5 M), 52 y, BMI 23 | raw CT (0.6 mm) and 3 T MRI of whole limbs, unsegmented |
| Reaching ultrasound | `pallareslopez2026` | open (Figshare), CC BY 4.0 | 36, 26 y, height and mass | tracked points on the triceps–brachialis boundary during reaching: deformation over time |
| TotalSegmentator v3 | `totalsegmentator-v3` | open (Zenodo), CC BY 4.0 | 1,939 CT, 1,296 MR | no arm muscles in the open labels (humerus, scapula, clavicle). The licensed `thigh_shoulder_muscles` model segments deltoid, cuff, coracobrachialis and triceps |
| NICT upper-limb MRI | `fukuda2024` | on request | 88 men, 22.7 y, 172 cm, 64 kg | the largest arm-muscle segmentation: 22 elements, neck to wrist |
| BHaM | `diaz2026-bham` | volumes only on Kaggle | 15 (7 M, 8 F), 46 y | 17 forearm muscle volumes |
| UNSW cuff cohort | `zhang2025-cuffatlas` | on request | 20 (11 M, 9 F) | DTI fibre tracts and meshes of the cuff |
| Agur-lab digitisations | `mcgee2026`, `campisi2023`, `campisi2024` | on request | 8–12 embalmed | point clouds of every fibre bundle and aponeurosis |
| Visible Human | `vhp-nlm-terms` | open; NLM Terms and Conditions | 2 | images only; no segmentation from NLM |
| Visible Korean | `shin2012-vkh`, `visible-korean-ajou`, `park2018-vkphantom` | free, no explicit data licence; meshes inside a 3-D PDF | 1 man, 33 y, 1.64 m, 55 kg | 286 muscle surfaces |
| IT'IS Virtual Family 2.0 | `itis-vf2-licence` | free licence forbidding redistribution of models or derivatives | 4 | not usable in a repository |
| Z-Anatomy | `z-anatomy` | CC BY-SA 4.0: inspect only, never commit | derived from BodyParts3D | nothing new beyond the atlas in use |
| Delft Shoulder and Elbow Model | `dsem-simtk` | custom use agreement, not read | 1 cadaver | attachment data (kleinbreteler1999 registered) |
| MyoSuite models | `myo-sim` | Apache 2.0 | — | MuJoCo models; muscle representation not stated |
| Hand–forearm FE | `chen2026` (registered), `shang2026` | on request; not stated | 1 each | — |

OpenAnatomy has no upper-limb atlas. `kim2025-shoulderseg` (105 Dixon shoulder MRIs, abstract) is not released as far as was read.

## 6. Variation by age, sex and body size (for personalisation)

- **Sex, lengths.**
  - Biceps belly lengths are 15–18 % longer in men (szewczyk2022).
  - Short-head belly 166 mm in men against 159 mm in women (zielinska2022).
  - Coracoid-to-medial-epicondyle distance 302 mm in men against 276 mm in women (nasr2024).
  - Distal biceps junction 12.9 mm wide in men against 10.8 mm in women.
- **Sex, areas and atlases.**
  - Deltoid clavicular origin larger in men, e.g. 784 against 588 mm² on the left (herteleer2019).
  - Rotator-cuff fibre atlases had to be built separately by sex (zhang2025-cuffatlas).
- **Body size.**
  - Common extensor tendon thickness rises with height and weight, not with age, over 20–96 y (krogh2017).
  - Anconeus dimensions correlate with height (park2025-anconeus).
  - The posterior interosseous nerve crosses the supinator at a distance that scales with height (park2023-supinator).
  - The extensor indicis belly's midpoint is a constant fraction of forearm length across height groups (kim2020-ei).
  - Pectoralis major insertion width does not correlate with height (bois2020).
- **Age.** Elbow-flexor volume falls with age while thickness does not (akagi2010, abstract, 147 adults aged 19–77):

  MV (cm³) = 60.8 × MT (cm) + 6.48 × L (cm) − 0.709 × age (y) + 51.4 × sex − 187.4

  where MV is the muscle volume, MT the muscle thickness, L the upper-arm length, and sex is 1 for men and 0 for women.
- **Anatomical variants with population rates.**
  - Accessory biceps heads: 9.6 % (benes2022).
  - Palmaris longus absent: 7.5 % (olewnik2017).
  - Pronator teres ulnar head absent: about 14 %.
  - ECRL–ECRB linking tendons: 27.6 %.
  - Two-headed coracobrachialis: 43–63 %.
  - Bifid distal biceps tendon: 4 of 10 to 30 %.
  - Supinator bare area: 56 %.
- **Donors.** Most cadaver series are elderly (67–87 y) and embalmed. In vivo shape data come from young adults.

## 7. Which muscles to add first, and a staged proposal

### Why ECRB and supinator first

- **I38.** ECRL's and pronator teres's bodies pull behind the elbow axis, bending from their broad bound origins.
- **I44.** Brachioradialis and ECRL fold near their origins.
- **I43.** There is empty space around the bodies.
- **What fills that space.** All three issues lie on the lateral and anterior elbow. In the real arm, ECRB lies deep to ECRL and shares its region of the epicondyle. Supinator wraps the proximal radius under brachioradialis, ECRL and ECRB. Both are absent in the tissue arm.
- **What they would give.** Adding them gives the lateral bodies a bed to lie on instead of empty space. They have atlas surfaces (FJ1489, FJ1505) and measured attachments: ECRB's origin footprint (bernholt2020, cohen2008, kacena-merrell2026), the supinator's layers and bare area (benes2026), and its thickness (park2023-supinator).
- **Cost.** They are small: 19.8 and 11.3 cm³ in the atlas.

### Why the medial group second, and the rest after

- **Medial flexor–pronator group** (FCR, palmaris longus, FDS and FCU humeral heads): it is the bed of pronator teres. The bicipital aponeurosis attaches to its fascia (I45; caetano2018, joshi2014). Its origin order on the medial epicondyle is now known (dragisic2025).
- **Anconeus:** a three-part fibre map exists (mcgee2026).
- **Coracobrachialis:** it fills the medial upper arm beside the short head of the biceps.

### Stages

Bodies are counted at about 15–25 cubes per cm³ on the 5 mm lattice, from the tissue report's nine bodies (10,370 cubes, 690 cm³; small bodies need the most per cm³).

| Stage | What | Tests against measurement | Added cost *(our arithmetic, estimates)* |
|---|---|---|---|
| 0 | **Re-bind the existing bodies; no new bodies.** (a) Brachioradialis bound from 45.2 to 68.6 mm above LE, with the part above left free (finding `brachioradialis-origin-upper-end`). (b) Biceps: tie the short head to the long head over their lower half through a shared internal tendon about 64 mm long. Bring the short head's fibres to the distal part of the tuberosity footprint. Thin the free tendon to its measured size. (c) Brachialis and triceps medial head: drop the binding within about 25 mm of the articular margin (Gray), where the capsule lies | Brachioradialis folds in I44's fifth nearest the origin (target: no more than the atlas pose has). I38's moment signs. Biceps footprints: proximal 48 and distal 60 mm² (athwal2007). Free-tendon cross-section about 23 mm² (smart2021; blaker2026's printed elbow mean 17.39 mm²). Free-tendon length 63–69 mm (walton2015, beeler2021). Fusion over mid-arm to tendon (szewczyk2022). Biceps peak moment arm 47 ± 4 mm (murray2000) | None in cubes. A builder change and one rerun of the tissue tests | *(Revised 2026-11-16: per-tendon values computed from blaker2026's CC BY-SA dataset were removed here and are held only in the local `extra-citations`, by the owner's decision; the article prints the elbow tendons' means, 83 mm and 17.39 mm², and the long head's 89 mm.)*
| 1 | **ECRB and supinator** as bodies | ECRB origin 237 mm² crossing the joint line by 5.9 mm (bernholt2020). Supinator thickness 0.9–5.6 mm at 1–4 cm (park2023-supinator). The supinator is thinner than a 5 mm cube over its first 2 cm, so it needs a finer lattice locally or a shell. ECRL's moment sign (I38). Fold counts (I44) | About 700–800 cubes, +7–8 %; more if the supinator is refined |
| 2 | **Medial group:** FCR, palmaris longus, FDS (both heads), FCU (both heads); pronator teres's ulnar head | Origin order on the medial epicondyle (dragisic2025). FDS per-belly fibre directions from its aponeuroses (campisi2023). Palmaris longus belly 115 and tendon 156 mm (olewnik2017). The bicipital aponeurosis joining their fascia (with R10a). Pronator teres's moment sign (I38) | About 2,500–3,500 cubes, +25–35 % (149 cm³) |
| 3 | **Anconeus and coracobrachialis** | Anconeus parts and directions (mcgee2026). Ulnar insertion 73 ± 9 mm (park2025-anconeus). Coracobrachialis insertion at mid-shaft (nasr2024) and tendon about 40 mm (szewczyk2021) | About 500–650 cubes, +5–6 % |
| 4 | **Fibre fields from data, not from the line.** Fibres spread from each broad origin onto its internal tendon: brachialis's deep aponeurosis, triceps's laminae, the biceps's internal tendon (walton2015) | Directions against digitised maps where they exist (anconeus, FDS). Pennation of brachialis 9° relaxed, 22–30° at MVC (herbert1995). Thickening and narrowing under contraction (akagi2011, zhong2008) | Precomputation only |
| Throughout | **Shape checks.** Belly thickness in front of the humerus 22–28 mm relaxed (sato2021, attarieh2025), +10 % at MVC (shi2008). Largest biceps cross-section near 46 % of its length (hallock2018). Once obtained, kobayashi2026's MRI profiles | | |

**What decides each stage.**
- Stage 0 is cheap and directly tests the two suspected causes of I44: the over-long rigid origin, and the biceps tied only at a tip.
- Stage 1 tests the third suspected cause, the empty space (I43).
- Stages 2–3 follow from the same issues on the medial and posterior sides.
- Each stage should be judged on I38's moment signs and I44's fold counts before the next is begun.

## 8. Register changes (no model value changed)

- **`tissue.toml`, `footprints[brachioradialis].start`:**
  - candidates: bernholt2020's ridge length, tirrell2013's load path, and park2019 read against the atlas;
  - finding `brachioradialis-origin-upper-end`, with a proposal.
- **`arm.toml`:**
  - candidates for `muscles[anconeus].fibres.optimal_fibre_length_m` (mcgee2026), `muscles[flexor_digitorum_superficialis].fibres.optimal_fibre_length_m` (campisi2023) and `operating.brachioradialis.norm_fibre_length` (blaker2026's elbow mean free tendon, 83 mm);
  - findings `brachioradialis-tendon-length` (a free tendon of 100 mm against the model's 54.7 mm tendon slack length) and `anconeus-fibre-length-digitised`.
- **`gaps.toml`, rank 12:** updated with this round's result on the brachioradialis origin.

## 9. Gaps and leads

- **Open but blocked to our fetchers.** Worth a manual download by the owner:
  - `kobayashi2026` (10.1080/02640414.2026.2741751): MRI cross-section profiles every 1 % of length for biceps, brachialis and brachioradialis.
  - `maeo2023` (10.1080/17461391.2022.2100279): MRI volumes of the triceps heads.
  - `zhang2023-subscap` (10.1016/j.jbiomech.2023.111854).
  - `akagi2011` on J-STAGE.
  - `kerkhof2018`'s MorphoSource licence.
- **Paywalled, most valuable first:**
  - `arnaout2022` and `sarosi2026`: full overlap zones, i.e. the internal tendon lengths of every forearm muscle.
  - `kacena-merrell2026`: ECRL, ECU and anconeus origin sizes.
  - `dragisic2025`: medial origin heights and widths.
  - `cohen2008`, `bunata2007` and koh2006 (brachioradialis insertion).
  - `fung2009` (pectoralis fanning), `ravichandiran2009`, `ravichandiran2012`.
  - Cucca 2010 (biceps belly separation, 10.1007/s00276-009-0575-y).
  - Rohrich 1995 (brachioradialis).
  - Leonello 2007 and Ilayperuma 2019 (brachialis heads).
  - Wakahara 2012 and 2013, Akagi 2015.
- **Not found anywhere.** The atlas, and the bodies built from it, can only be judged against these once they are measured:
  - the brachioradialis origin footprint;
  - the brachialis origin footprint;
  - the triceps lateral and medial head origins along the humerus;
  - the pronator teres and ECRL insertion sizes;
  - FCU's ulnar origin length;
  - DTI of any elbow muscle with numbers in text or tables;
  - shape near the brachioradialis and ECRL origins at several elbow angles;
  - any published fibre point cloud.
