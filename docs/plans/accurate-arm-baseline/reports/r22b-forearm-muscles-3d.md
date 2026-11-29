# R22b: preparing roadmap step 5, the forearm muscles as 3-D tissue bodies

Research round R22b, 2026-11-27, on `feature/accurate-arm-baseline` at `300a4d70`. Today the tissue arm has 9 elbow muscle bodies. The other 22 muscles that reach the forearm act beside them as line muscles: they pull on the bones but touch nothing (tissue round 15). Roadmap step 5 gives them bodies, group by group: the superficial flexors, the deep flexors, the extensors, then supinator and pronator quadratus. This round gathers what that step needs and proposes an order. Nothing was built. No code, model file, spec, book, registry, ledger or roadmap file was changed. Three scripts were written in `tools/research/r22b/`.

**Read for this round:**
- the roadmap;
- R14k (`r14k-remaining-muscles.md`) and P22;
- tissue rounds 13–17;
- line-model round 2 (wrist);
- R13c and R14i (interfaces and sliding), R14f, R14g and R14g2 (filler, fascia and pressure), R18d and R18g (wrist, IOM, sheaths), R10b and R12a.

New sources come from this round's own searches and from one research helper. The helper's values were read by the helper and not re-read here. Their read depth is given beside each.

**Labels.** These are the same as R14k's and R14i's:
- `full`: the methods and the parts the numbers come from were read.
- `abstract`: only the abstract was read. Its numbers are leads, not model inputs (I41).
- `record`: only a search summary or bibliographic record was seen.
- **computed here**: printed by this round's scripts (section 9).
- **(derived)**: a value no source measures, obtained from sourced values and a stated assumption.
- **(judgement)**: a reading no single source states.
- **est.**: a cost estimate from measured counts and an assumed scaling.

The atlas is BodyParts3D release 4.0 (CC BY 4.0). Its frame is x to the body's left, y posterior, z superior, in mm.

## Summary

1. **The 21 forearm surfaces are as large as the nine bodies together but far thinner** (computed here, `r22b_geometry.py`).
   - On 8 mm cubes they touch 3,155 cubes; the nine touch 3,119.
   - Every one of the 21 is under one 8 mm cube thick: 2V/A ranges from 2.12 mm (EI) to 5.81 mm (FDP). 2V/A is twice the volume over the area: the thickness of a thin sheet, or the radius of a round body.
   - 13 have a belly median thickness under 8 mm. 13 are under one 4 mm cube by 2V/A.
   - At their measured sizes, PL would be 1.9 mm by 2V/A, FPL 3.4, PQ 3.8 and supinator 4.0 mm.
   - So on today's lattice a forearm body is a **bed and a contact surface**, not a resolved solid (R14k's reading, now quantified per group). Three choices follow, each with its cost (section 7): bodies at 4–5 mm, sheet bodies, or local refinement.
2. **Internal architecture (section 2).**
   - **FDS:** three intramuscular aponeuroses and five bellies. Fibre bundles are 30.5 mm in the proximal belly and 72.8 mm in the middle finger's (`campisi2023`, 10 embalmed, 77 y).
   - **FDP:** one aponeurosis per digital belly. Belly 2 is independent. The aponeuroses of bellies 3–5 carry fibres on both faces in their upper third and fuse distally (`campisi2024`, 12 embalmed, 81 y).
   - **FCU:** a 12.2 cm internal tendon (`arnaout2022`, abstract). Its heads were dissected at 34 : 66 by mass where the atlas draws 56 : 44 (`liu2014`).
   - **Supinator:** two layers in 29 % (`thomas2000`), inserting separately in 56 % (`benes2026`).
   - **PQ:** two heads, each made of fascicles of differing direction (Sakamoto 2015, abstract).
   - **Anconeus:** three parts (`mcgee2026`).
   - No forearm DTI with numbers in text exists. The in-vivo per-compartment FDS architecture of Li 2025 (arXiv) is in a supplement not read.
3. **Attachments (section 3).**
   - The medial epicondyle origins begin 4.2–4.6 mm from its posterior ridge, with anterior extents FCU 4.8, FCR 7.4 and PT 5.7 mm (`dragisic2025`, abstract).
   - ECRB arises by a purely tendinous 237 mm² origin (`bernholt2020`).
   - The deep muscles arise partly from the interosseous membrane: 81 % of EPL's origin area, 62 % of APL's, and 31–47 % of FDP's, FPL's, EPB's and EI's (Schwarzkopf 2008, abstract, 11 cadavers).
   - Tendon transitions are measured only as overlap zones and a few musculotendinous junctions (MTJs, where the muscle fibres end on the tendon). The model has **no way to join a body to a tendon that runs on as a line** through the carpal tunnel or the extensor compartments. Every forearm muscle except PQ, supinator and anconeus needs one (judgement).
4. **Compartments and interfaces (section 4).**
   - Three compartments: volar (superficial, deep and the pronator quadratus space), dorsal (superficial and deep) and the mobile wad (BR, ECRL, ECRB). The three volar spaces communicate (Chan 1998, abstract; `drees2025`).
   - In the atlas pose the 21 surfaces have **85 neighbour pairs of at least 0.5 cm²** within a 4 mm gap: 50 against muscles, 35 against bone or the membrane. They share 526 cm² (computed here). FDS against FDP is the largest, 50.7 cm².
   - Slip between forearm bellies is unmeasured. Tendon-level slip is measured: FDP moves 11.2 mm relative to its surroundings in a 23.4 mm active excursion (Korstanje 2012, abstract). FDS compartments are coupled: non-instructed tendons move about 12 mm (van Beek 2018, abstract).
5. **Volumes (section 5; computed here, `r22b_shares.py`).** Applying P22's rule to the forearm set of 18 `holzbaur2007vol` rows means: each muscle takes its measured share of the set, and the set keeps the atlas total of 358.4 cm³.
   - Six atlas shares lie more than 2 SD off: PL +3.8, APL +3.2, EDC +3.0, FCU +2.8, FDP −2.5, FPL −2.1.
   - The factors run from 0.51 (PL) to 2.53 (FPL).
   - The line model uses the atlas volumes except FCU (34.6 cm³ pooled, an absolute rule). The share rule gives FCU 29.9 cm³.
   - The labelled volume's grow-only rule leaves PL (1.65), APL (1.40), FCU (1.29) and EDM above their measured shares, and FCR, FDP (0.75) and FPL (0.57) below. **The volume is not a substitute for the share rule.**
   - The atlas forearm set is 0.92 of the measured forearm-to-elbow-set ratio, so the set total is near its measured proportion.
6. **Validation targets (section 6).** These are measured shapes, deformation in motion and compartment pressure, listed with subjects.
   - Resting cross-sections and their fall at maximal grip in 41 young adults (Chen 2026 preprint, full).
   - ECRB fibre length 6.02 / 4.87 / 3.70 cm at 30° flexion, neutral and 30° extension (Llewellyn 2010, conference abstract).
   - ECRB shear-wave stiffness by posture, 19.6 → 87.6 kPa (Seo 2018, full).
   - FDP and FDS tendon excursions and slip (Korstanje 2010 and 2012, Wang 2022, van Beek 2018; abstracts).
   - Resting forearm pressure of about 8 mmHg (R14g2 composite), and post-exercise values in people without compartment syndrome (`sjocrona2024`, full).
   - No in-vivo per-muscle cross-section profile along the forearm was found. The MULTIS MRI already held locally could provide one by our own segmentation.
7. **Build order (section 7).**
   - **Stage F0, before any body:**
     - the forearm set at its measured shares in the line model (an owner decision);
     - per-body cube size;
     - a body-to-line-tendon joint;
     - a tie for origins on the membrane.
   - **Stage F1:** the superficial flexors (FCR, PL, FDS in two bodies, FCU in two, PT ulnar). They are the bed of PT and the forearm fascia that the lacertus needs.
   - **Stage F2:** FDP and FPL.
   - **Stage F3:** the extensors.
   - **Stage F4:** supinator and PQ, as sheets.
   - **Cost (est.):** with all 21 at 5 mm beside the nine at 8 mm, the cubes are 3.45 times today's. The 2 kg curl would take 1.5–2.7 h instead of 25 min, with 105 contact pairs instead of 20. At 4 mm it is 2.1–4.5 h. Resolving the thin muscles at 2 mm (about 9–37 h) is not practical without local refinement.

## 1. Starting point

**What exists.**
- **Bodies.** The tissue arm has nine bodies: biceps (two heads), brachialis, brachioradialis, pronator teres (humeral head), ECRL and the three heads of triceps. They sit on 8 mm cubes: 3,399 bricks and 6,351 nodes, about 9,300 free coordinates, 9,578 surface vertices and 20 contact pairs (P1). They are at the measured sizes of the elbow set (cleanup 2026-11-19). The brachialis is held at its enthesis (tissue round 17).
- **The 22 line muscles** (tissue round 15) pull on the bones. Together they give −0.27 to +1.19 N·m at the elbow over the 2 kg curl and +0.32 to +0.40 N·m of pronation.
  - The largest elbow contributions: ECRB +0.38, FCR +0.24, ED +0.20, FCU +0.18, FDS +0.14, ECU +0.11 and PL +0.11 N·m.
  - `tissue_arm::forearm_line_muscles` drops any muscle that has a body, so each group leaves the line set by itself.
- **The labelled volume** (P13, volume round 2) holds every forearm muscle as a label, grown into the forearm's gap by the `[[share]] forearm` rule. No default run reads it (`surfaces=atlas` is the default).

**What the elbow rounds taught that applies here** (judgement, from the reports):

| Lesson | Where | What it means for the forearm |
|---|---|---|
| Whole-cube binding binds beyond a footprint. Holding a tendon at its enthesis, the cube corners within half an edge of the footprint, restored the brachialis's lever. | tissue round 17 | Every distal tendon on a small bony insertion should be held at its enthesis from the start: PT ulnar, supinator, PQ, anconeus, and FCU on the pisiform. |
| Binding by area does not depend on the triangulation, but its curls were worse. | tissue rounds 13, 14, 17 | Keep the vertex rule with the enthesis. Test area binding per body on the broad origins: FDP and FPL on bone and the membrane. |
| A fleshy origin bound to its whole bony extent makes short, steep fibres that cannot pull (the brachialis origin down to Gray's limit, 0.17–0.25 of its line). | tissue round 16 | The broad origins of FDP, FPL, APL, EPL and supinator need an aponeurosis or per-region fibre lengths, not a bond to every cube over the bone. |
| Grown to measured size in place, the bodies crowded the front of the elbow and the curl stalled. | tissue round 14 | FPL grows 2.53 times, FDP 1.37, PQ 1.38 and supinator 1.40, all deep, against the bones and the membrane. Their growth needs the filler or the fascia, or the share growth moved to the volume's rules (P22 section 3.5, item 3). |
| A body that loses its anatomical tie slides away: the freed biceps tendon took a shorter path and lost most of its pull. | tissue round 16 | Tendons in sheaths and retinacula must be held in their tunnels (R18g's tied-normal interface), or carried as line segments. |
| A body under about one cube thick rides with its cubes. | R14k, R12a | Section 7. |
| The volume's surfaces have never completed a curl. | P22, tissue rounds 16–17 | Step 5 should start on the atlas surfaces, as the elbow did. |

## 2. Internal architecture by group

Optimal fibre length L₀ and pennation are the line model's (`arm.json`). Sources in the next column are read as labelled. A "belly" is a part of a muscle with its own fibres and tendon. An aponeurosis is a tendon sheet on or inside a muscle.

### 2.1 Superficial flexors: pronator teres ulnar head, FCR, palmaris longus, FDS, FCU

| Muscle | Model L₀, pennation | Architecture measured | Aponeuroses and fibre field | Bellies, heads, variants | Subjects |
|---|---|---|---|---|---|
| PT ulnar head | 4.9 cm, 10° | the PT row as a whole: L₀ 3.81 cm, 0° (`mirakhorlo2016`, full) | none measured | present in 86 % (`olewnik2018`, full); absent in about 14 % (`podlasinska2025`) | 50 limbs; one 87-y woman |
| FCR | 6.3 cm, 3° | 7.64 cm, 0° (`mirakhorlo2016`); belly 12.4 cm, tendon 15.0 cm (`potu2016`, abstract); DTI tractography in FCR and FDP, numbers in figures only (`joshi2025`, full) | a chevron-shaped MTJ (Panwar 2021, record: the tendon 42 % of forearm length, 11.7 ± 2.3 cm from the radial styloid, 5 fresh-frozen; not read); overlap zone 3.5 cm (`arnaout2022`, abstract) | — | — |
| Palmaris longus | 6.4 cm, 4° | 8.92 cm (`mirakhorlo2016`); belly 115.0 ± 21.6 mm, tendon 155.9 ± 29.4 mm, width at the MTJ 3.7 ± 1.6 mm (`olewnik2017`, full) | a fusiform belly ending in a long tendon onto the palmar aponeurosis (carpus round 3) | present in 92.5 %; bifid type II in 12.5 % (`olewnik2017`, 80 fixed limbs) | 80 limbs |
| FDS | 7.55 cm, 5.8° (both parts) | per-belly fibre bundles from 30.49 ± 6.45 mm (proximal belly) to 72.84 ± 16.26 mm (third digit); Table 2 gives fibre bundle length, volume, pennation and PCSA per belly (`campisi2023`, full; table values not taken, CC BY-NC-ND); `mirakhorlo2016` per digit: FDS II proximal 5.21 cm at 16°, distal 3.49 cm, III 6.50 cm at 15°, IV(+V) 5.00 cm | **three aponeuroses**: proximal, from the medial epicondyle down the lateral face of the proximal belly; median, deep to it, receiving the proximal belly and giving rise to bellies 2, 4 and 5; distal, central in belly 3, narrowing into its tendon just above the wrist. Fibres from the proximal aponeurosis run vertically, those from the radial shaft obliquely (`campisi2023`) | **five bellies** (proximal, 2–5); the radial head arises from the middle third of the radius (`campisi2023`). In vivo MRI with tractography splits FDS by finger: fibres longest for the middle finger, then ring, index, little; segmenting by compartment shortens fibre length by 27 % and raises PCSA by 29 % (Li 2025, arXiv, full but supplement not read) | 10 embalmed (5 M, 5 F), 77.1 ± 10.6 y; Li 2025: 10 healthy |
| FCU (two heads) | 5.1 cm, 12° | humeral head 5.39 (0.44), ulnar head 4.47 (0.26) cm normalised; pennation 13.5° and 16.75° (`liu2014`, full by the line-model round's helper); 7.28 cm (`mirakhorlo2016`); 63.1 (4.0) mm (`friden2004`, abstract) | **a long internal tendon**: overlap zone 12.2 cm (`arnaout2022`, abstract) | heads 34 : 66 by mass (10.82 and 20.68 g; `liu2014`, 10 fixed limbs of 5 donors, 3 M, 2 F); the atlas draws 56 : 44 (computed here) | — |

### 2.2 Deep flexors: FDP, FPL

| Muscle | Model L₀, pennation | Architecture measured | Aponeuroses and fibre field | Bellies, variants | Subjects |
|---|---|---|---|---|---|
| FDP | 7.86 cm, 7° | per digit: II 9.09 cm at 10°, III 5.94, IV(+V) 5.47 cm (`mirakhorlo2016`, one 87-y woman) | **one aponeurosis per digital belly.** Belly 2 has fibres on the deep face of its own aponeurosis only. For bellies 3–5 the upper third is intramuscular, with fibres on both faces, and the lower two-thirds carry fibres on the deep face only. Aponeuroses 3–5 fuse in the distal forearm, then separate into tendons (`campisi2024`, full; 12 embalmed, 8 M, 4 F, 81.3 ± 10.0 y; morphology in 7) | **four digital bellies.** Belly 2 lies deep to 3–5 and is independent. The finger compartments slip against each other on MR elastography (`hojo2024`, abstract; Mariappan 2010, abstract). Accessory FDP head in 17 % (95 % CI 13–21, 14 studies, 1,627 limbs; Asghar 2022, abstract) | as stated |
| FPL | 5.5 cm, 7° | 6.5 ± 0.8 cm in living adults by extended-field ultrasound (`benoit2025`, full; 18 adults, 22.7 y), against 5.90 cm at 20° in one 87-y woman (`mirakhorlo2016`). **The model's 5.5 cm is below the in-vivo mean (1.25 SD).** R14k took `benoit2025` as the composite for FPL; `arm.json` has not changed (finding for the owner) | unipennate on a radial-side tendon; overlap zone 6.5 cm (`arnaout2022`, abstract) | **accessory head (Gantzer's muscle) in 48 %** (95 % CI 44–52, 59 studies, 5,903 limbs; Asghar 2022, abstract); 44.2 % (Roy 2015, PeerJ, abstract); 20.3 % by imaging in 473 limbs (Torun 2022, record) | as stated |

### 2.3 Extensors: ECRB, ED, EDM, ECU, anconeus, APL, EPB, EPL, EI

| Muscle | Model L₀, pennation | Architecture measured | Aponeuroses, compartments | Subjects |
|---|---|---|---|---|
| ECRB | 5.9 cm, 9° | 3.51 cm at 12° (`mirakhorlo2016`). In vivo: fibre length 6.02 / 4.87 / 3.70 cm (± 0.09 / 0.04 / 0.04 SE) at 30° flexion, neutral and 30° extension; sarcomere length 3.34 µm in flexion and 2.96 µm in extension; pennation 7.7° (Llewellyn 2010, conference abstract); 2.93 ± 0.29 µm passive (`cromie2013`) | **2–4 neuromuscular compartments**, proximal to distal (`ravichandiran2012`, abstract, 7 embalmed, 75.7 y). The superficial part has the larger PCSA (`ravichandiran2009`, abstract). Linking tendons with ECRL in 27.6 % (`stoyanov2026`). Overlap zone 0.6 cm (`sarosi2026`, abstract, 9 soft-embalmed) | as stated |
| ED | 6.77 cm, 3° | in vivo: volume 28.3 (men) and 16.6 (women) cm³, CSA 2.54 and 1.84 cm², thickness 1.2 and 0.76 cm, pennation 6.5° and 5.5° (Brorsson 2008, full; 40 healthy, 20 M, 20 F, 35–73 y; the fibre lengths estimated from thickness and angle are crude) | four digital slips; ED III+IV 4.19 cm (`mirakhorlo2016`) | as stated |
| EDM | 6.8 cm, 3° | 4.35 cm (`mirakhorlo2016`) | its own (fifth) compartment (`taleisnik1984`, R18g) | — |
| ECU (two heads) | 4.1 cm, 4° | 4.18 cm in vivo (`benoit2025` per participant); men 47 (3) mm at the neutral wrist, 30.2 (2.4) mm extended 40° and ulnar-deviated 30° (`adkins2017`, full); radial part 3.56, ulnar part 4.35 cm (`liu2014`) | two neuromuscular compartments (`liu2014`); its own fascial sleeve (Ortiz-Miguel 2021, abstract); a subsheath at the ulnar groove (`shoap2024`, R18g) | — |
| Anconeus | 4.4 cm, 13° | proximal part 24.3 ± 6.4 mm, distal 18.6 ± 5.4 mm, deep 20.5 ± 5.4 mm; pennation 21.0° volumetric (`mcgee2026`, full; 8 embalmed) | three parts. The distal part has an aponeurosis from the epicondyle, on the surface above and inside the muscle below. The deep part runs from the capsule to the interosseous membrane and ulna | 8 embalmed |
| APL | 3.8 cm, 8° | 3.8 ± 0.4 cm in vivo (`benoit2025`); 5.01 cm (`mirakhorlo2016`) | first compartment, with a septum in 47–78 % (R18g) | 18 adults |
| EPB | 3.7 cm, 7° | 3.7 ± 0.5 cm (`benoit2025`) | first compartment | 18 adults |
| EPL | 5.4 cm, 6° | 4.7 ± 0.5 cm (`benoit2025`) | third compartment, turning at Lister's tubercle by about 46° (`grechenig2025`, R18g) | 18 adults |
| EI | 5.9 cm, 6° | 4.50 cm (`mirakhorlo2016`); belly midpoint 5.50 ± 0.46 cm proximal to the ulnar head, 22.2 % of forearm length (`kim2020-ei`, full, 80 living) | fourth compartment, with ED | 80 living |

### 2.4 Supinator and pronator quadratus

| Muscle | Model L₀, pennation | Architecture measured | Layers and fibre field | Subjects |
|---|---|---|---|---|
| Supinator | 3.3 cm, 0° | 2.66 cm at 40° (`mirakhorlo2016`). In-vivo thickness 0.9, 4.2, 5.6 and 5.4 mm at 1, 2, 3 and 4 cm distal to the radial head (`park2023-supinator`, full, 62 arms) | one layer in 71 %, two in 29 %: a superficial layer to the lateral epicondyle and a deep layer to the ulna below the radial notch (`thomas2000`, abstract, 31 specimens). The layers insert separately in 56 %, leaving a bare area 13.7 × 5.1 mm whose top lies 36.7 mm below the radial head (`benes2026`, full, 100 limbs). Capsule, annular ligament and supinator form one 10.7 mm sheet at the ECRB origin (`nimura2014`, abstract). It **wraps the radius**: a sheet bent round a bone | as stated |
| PQ | 2.8 cm, 10° | 2.99 cm (`mirakhorlo2016`); radial attachment length, median 44.56 mm (F, n 16) and 51.19 mm (M, n 28) (`zeybek2025`, full) | **two heads.** Each is made of fascicles that differ in shape and direction; the most distal runs toward the ulnar head. The nerve to the superficial head passes through the deep head (Sakamoto 2015, abstract, 46 forearms of 26 cadavers). The deep head is thicker. The muscle is about 5.5 × 5.0 × 1.0 cm (Indian J Plast Surg 2021, record; not read) | as stated |

**Reading (judgement).**
- For a body to have a fibre field, the forearm has digitised architecture only from embalmed, elderly donors: the Agur laboratory's FDS, FDP and anconeus, whose point clouds are "on request". In living adults it has fibre lengths for six muscles (`benoit2025`, `adkins2017`, Llewellyn 2010) and the FDS compartments (Li 2025).
- The fibre fields should therefore be built the way the elbow's were, along the line from origin to aponeurosis. They should be validated by fibre lengths and pennation, not by point-for-point directions.
- The multi-belly muscles (FDS, FDP, ED) matter for the hand, not the elbow: the elbow curl drives all of FDS as one. The grasp's open gap, FDP : FDS 0.98 against 1.6 (R18e), is a force-sharing question.
- So a first build can keep FDS as its two atlas parts and FDP as one body with its belly-2 aponeurosis. Split them by digit when the hand needs per-finger force (step 9).

## 3. Attachment footprints and tendon transitions

### 3.1 Origins

| Origin | Muscles | Measured | Atlas or model now | Source |
|---|---|---|---|---|
| Common flexor–pronator origin (medial epicondyle) | PT, FCR, PL, FDS (humeroulnar), FCU (humeral) | the origins begin 4.2–4.6 mm from the posterior ridge; anterior extents FCU 4.8, FCR 7.4, PT 5.7 mm; the MCL starts at 10.4 mm. Tendinous septa between PT and FDS and between FDS and FCU join the brachialis tendon and the deep FDS and FCU aponeuroses into one complex, with a capsule attachment 7 mm wide (`hoshika2019`, abstract, 23 embalmed elbows) | atlas contact 0.9–3.5 cm² each (R14k) | `dragisic2025` (abstract; widths paywalled) |
| Common extensor origin (lateral epicondyle) | ECRB, ED, EDM, ECU (humeral), and anconeus behind | ECRB 237 mm², the only origin crossing the radiocapitellar joint line (`bernholt2020`); 13 × 7 mm (`cohen2008`, abstract); 8.3 × 7.6 mm and ED 5.1 × 7.3 mm (`kacena-merrell2026`, abstract); the common tendon 4.87 ± 0.78 mm thick in 264 adults (`krogh2017`, full) | ECRB 3.0, ED 1.1 cm² (R14k) | as stated |
| Ulna (shaft, coronoid, olecranon, posterior border) | FDS (humeroulnar), FDP, FCU (ulnar head, by an aponeurosis from the posterior border shared with ECU), ECU (ulnar head), APL, EPL, EI, supinator (deep layer), anconeus, PQ | FDP's bellies by thirds of the ulna and membrane (`campisi2024`, Table 1); FCU–FDP aponeurosis from the antebrachial fascia to the coronoid tubercle and olecranon, its deep border crossing the ulnar nerve 58.3 ± 14.1 mm below the medial epicondyle (Won 2016, abstract, 50 limbs); anconeus insertion 7.32 ± 0.94 cm long (`park2025-anconeus`, full, 30 elbows) | atlas contact (section 4.3 lists the areas) | as stated |
| Radius | FDS radial head (middle third, anterior), FPL (anterior), APL, EPB, PT (insertion), supinator (insertion), PQ (insertion) | PQ along the radius 44.6 (F) and 51.2 (M) mm (`zeybek2025`); supinator bare area (`benes2026`) | atlas contact | as stated |
| **Interosseous membrane** | FDP, FPL, APL, EPB, EPL, EI, and the deep parts of supinator and anconeus | share of the origin area on the membrane: EPL 81 %, APL 62 %, FDP, FPL, EPB, EI 31–47 % each (11 cadavers; Schwarzkopf 2008, abstract; per-muscle values in the full text) | the membrane is a label (FJ1476), not a body. The model's forearm paths (`ForearmPaths`) carry its central band as rods. The atlas surfaces touch it over FDP 9.4, APL 5.3, EPB 3.9, PQ 2.9, EPL 2.7 and EI 1.1 cm² (computed here) | as stated |
| Antebrachial fascia (deep surface) | proximal FCR, PL, FDS, FCU, ECRB, ED, ECU | muscles arise from the fascia's deep surface proximally; distally it separates easily from muscle but is anchored to both styloids (Pirri 2026 review, full by the helper); 0.70–0.72 mm thick at four forearm sites, 25 healthy, 20–60 y (`pirri2021`, full) | the fascia is a label in the volume, not a body | as stated |

### 3.2 Tendon transitions

| Muscle | Measured transition | Source (depth) |
|---|---|---|
| FCR | overlap zone 3.5 cm; the tendon about 42 % of forearm length, the MTJ 11.7 ± 2.3 cm above the radial styloid | `arnaout2022` (abstract); Panwar 2021 (record) |
| FCU | overlap zone 12.2 cm | `arnaout2022` (abstract) |
| FDS | 2.7–5.9 cm by belly; belly 3's distal aponeurosis narrows into its tendon just above the wrist | `arnaout2022`; `campisi2023` |
| FDP | 7.6 cm; the aponeuroses of bellies 3–5 fuse, then separate into tendons | `arnaout2022`; `campisi2024` |
| FPL | 6.5 cm | `arnaout2022` |
| PL | belly 115.0, tendon 155.9 mm | `olewnik2017` (full) |
| ECRB | free tendon 114.4 mm, 18.1 mm²; overlap zone 0.6 cm | `blaker2026`; `sarosi2026` (abstract) |
| EI | MTJ 16.2 ± 11.1 mm from the distal edge of the extensor retinaculum (direction not stated), 29 fresh-frozen | `zhou2022` (full) |
| Tendon lengths, every muscle | `mirakhorlo2016` Table 2 (one 87-y woman): FDS 215–260, FDP 245–300, FPL 258, ECU 137, APL 156, EPL 202, PQ 7 mm | full |

**The model's gap (judgement).**
- A tissue body today ends at its bound footprint on a bone. ECRL inserts on the second metacarpal through the rigid hand.
- The forearm's long tendons leave the belly at the MTJ, then pass through the extensor compartments (R18g section 1.1) or the carpal tunnel (R18g 1.2) to the hand. The line model already holds them there with wraps and held points (line-model round wrist-hand, carpus round 3).
- A body that ran its tendon to the hand would need the retinacula and the tunnel as tied-normal interfaces (R18g section 7, roadmap step 6), which come after step 5.
- So step 5 needs a **hybrid**: the body ends at an embedded "tendon node" at its measured MTJ, and that node pulls along the line model's own path from there to the insertion. The line's tension is the body's pull, and the line's wraps carry the tendon through the wrist. This is a new coupling: an embedded point tied to a line path. Tissue round 17's "embedded-point-to-link tie" is its simpler cousin.
- PQ, supinator and anconeus need no hybrid. They insert in the forearm.

## 4. Fascial compartments, septa and what slides against what

### 4.1 Compartments

| Compartment | Contents | Boundaries | Source |
|---|---|---|---|
| Volar, superficial | PT, FCR, PL, FDS, FCU | antebrachial fascia outside; septa from it between the bellies; a ladder-like FCU–FDS aponeurosis with steps narrowing from superficial to deep (Won 2016, abstract); FCU–FDS septum 0.35 mm (`choi2018`, R14f); FCR and FCU each in their own fascial sleeve (Ortiz-Miguel 2021, abstract, 50 cryopreserved limbs) | as stated; `gray1918` |
| Volar, deep | FDP, FPL | the radius, ulna and membrane behind; the deep transverse septum of the forearm in front (`gray1918`; no thickness measured) | — |
| Pronator quadratus space | PQ | the distal deep volar compartment over PQ | Chan 1998 (abstract: three volar spaces, decompressed together in 20 of 21 patients and in every cadaver) |
| Dorsal, superficial | ED, EDM, ECU, (anconeus) | ECU, EDM and anconeus each in their own sleeve (Ortiz-Miguel 2021); the fascia anchored on the subcutaneous border of the ulna (R14g) | as stated |
| Dorsal, deep | supinator, APL, EPB, EPL, EI | radius, ulna and membrane | `gray1918` |
| Mobile wad | BR, ECRL, ECRB | its own pressure in cadaver tests (Haydar 2024, abstract, 8 limbs) | as stated |

**Do they communicate?**
- One incision along the ulna between FCU and ECU decompressed both the deep volar (to 7.1 ± 3.0 mmHg) and the dorsal compartment (9.4 ± 5.6 mmHg) in 10 fresh cadaver limbs filled above 30 mmHg (`drees2025`, abstract).
- The volar spaces decompress together (Chan 1998).
- Volar, dorsal and the mobile wad can be held at different pressures in cadavers (Haydar 2024).
- **Reading (judgement):** the three main compartments are separate pressure vessels. The volar subspaces are not separate, so the model need not seal them. Sealing is a question for compartment pressure (section 6.3), not for motion.

### 4.2 Interface laws for the forearm pairs (R13c section 7's laws)

The laws:
- **B**: bonded.
- **S T1**: sliding, non-separating, with the saturating shear law (R14i: k_t 2 × 10⁶ Pa/m, τ_max 300 Pa).
- **S T0**: frictionless sliding.
- **SB**: sliding with bounded separation (a bursa).

| Pair | Law (judgement unless sourced) | Why |
|---|---|---|
| Each body over its fleshy origin on bone, membrane or septum | B, over the measured or atlas footprint, with the enthesis rule at tendinous ends | `gray1918`; tissue round 17 |
| Superficial flexors where they arise together from the common origin and the intermuscular septa (PT, FCR, PL, FDS, FCU) | B over the proximal 2–4 cm (the shared tendinous septa, `hoshika2019`); S T1 below | they share an origin tendon and septa |
| FCU humeral against ulnar head; ECU heads; FDS humeroulnar against radial; PT humeral against ulnar | B where the heads fuse, S T1 elsewhere | as the biceps heads (R13c rows 1–2) |
| FDS over FDP (50.7 + 22.3 cm² in the atlas pose) | S T1 | the deep transverse septum and loose tissue; FDP's slip against its surroundings is 11.2 mm in a 23.4 mm active excursion at the wrist (Korstanje 2012, abstract) |
| FDS's digital compartments against each other; FDP's | B in the first build (one body each); S T1 once split | coupled motion: non-instructed FDS tendons move about 12 mm, about 9 mm with the other fingers held (van Beek 2018, abstract); MRE shows slip between FDP's finger compartments (`hojo2024`) |
| FPL beside FDP (5.0 cm²) | S T1 | force passed between them is at most 0.1 % of MVC (`diong2019`) |
| Superficial muscles against the antebrachial fascia | B proximally, where they arise from it; S T1 distally | Pirri 2026 review; R14g |
| FCU and ECU against the ulnar border (via their shared aponeurosis) | B | the fascia is anchored there (R14g; `drees2025`'s incision runs there) |
| ECRB under ECRL and BR (18.2 cm²); ECRB over supinator (9.7 cm²) | S T1 | the bed under the mobile wad (R10b, R14k B1) |
| Supinator round the radius (17.1 cm²) | B at its insertion; S T0 over the radial neck and the bare area | `benes2026`'s bare area |
| PQ on radius and ulna | B (its whole footprint is its attachment) | `zeybek2025` |
| Deep muscles against the membrane | B where they arise (section 3.1); S T1 elsewhere | Schwarzkopf 2008 |
| Tendons in the extensor compartments and the carpal tunnel | line segments in the hybrid (section 3.2); later R18g's tied-normal interface with the SSCT as a saturating tie | R18g section 7 |

### 4.3 Who touches whom in the atlas pose (computed here, `r22b_geometry.py`)

**How this was computed.**
- Every 1 mm voxel was given to one label, in this order: the ulna, radius and distal humerus first, then the membrane, then the muscles, the smaller muscle first where two overlap.
- Empty voxels within 2 mm of a label were given to the nearest one, so gaps of up to 4 mm count as contact.
- The four bodies that reach the forearm are included: BR, PT humeral, ECRL and brachialis.

**Result:** 85 pairs of at least 0.5 cm² involve one of the 21: 50 against muscles, 35 against bone or the membrane. They share 526 cm². The largest:

| Pair | cm² | Pair | cm² | Pair | cm² |
|---|---|---|---|---|---|
| FDP / FDS | 50.7 | FCU ulnar / ulna | 12.4 | FDP / IOM | 9.4 |
| ECU / ECU ulnar | 27.9 | ECU / EDM | 11.4 | PQ / radius | 9.1 |
| FDP / ulna | 23.0 | ECRB / ED | 11.3 | EPL / ulna | 8.2 |
| FDP / FDS radial | 22.3 | FCU humeral / FCU ulnar | 10.9 | anconeus / ulna | 8.2 |
| FCR / FDS | 22.2 | APL / radius | 10.9 | ECU ulnar / ulna | 8.2 |
| ECRB / ECRL (body) | 18.2 | FCU humeral / FDS | 10.4 | FDP / PQ | 7.2 |
| supinator / radius | 17.1 | FCR / PL | 10.1 | FDS radial / FPL | 7.0 |
| FPL / radius | 16.7 | ECRB / supinator | 9.7 | APL / IOM | 5.3 |
| FDS / PL | 15.0 | FDS / FDS radial | 9.3 | FDP / FPL | 5.0 |
| PT (body) / PT ulnar | 12.8 | | | | |

**Reading (judgement).** These are the atlas's contacts, not measured areas.
- The atlas leaves gaps wider than 4 mm in places, where the arm has filler: the volume's forearm gap is 6–25 % of a section.
- Where the measurements contradict the atlas, the measurements win. FDP arises from the upper three-quarters of the ulna's anterior and medial surfaces (`campisi2024`, `gray1918`), and the atlas's 23.0 cm² of FDP against the ulna is a minimum.
- The table is the contact list a build must expect: about five times today's 20 pairs (section 7).

## 5. Volumes and shares (computed here, `r22b_shares.py`)

### 5.1 The forearm set at its measured shares

**The rule** (P22 section 3.5; tissue round 14; shoulder round 3): each muscle takes its share of the set's measured mean volumes (`holzbaur2007vol` Table 2, MRI, 10 young adults, 5 F and 5 M, 28.6 y, 69.2 kg). The set keeps the atlas man's total, 358.4 cm³.
- The set is the 18 rows outside the elbow and shoulder sets, the same as the volume's `[[share]] forearm` group. Their measured mean volumes sum to 445.3 cm³.
- z is the atlas share's distance from the measured share, in units of the printed fraction's SD over the set's summed fractions (17.9 %). EPL's printed SD is 0.0, so it has no z.
- "Line model" is the volume `arm.json` uses (F·L₀ / 58.7 N/cm²). "Volume" is the labelled volume's final.
- The last column is the thickness each atlas part would have at its target size, scaling each section about its centre, so 2V/A scales by √factor (derived).

| Row | Group | Atlas cm³ | Atlas share | Measured share | z | Target cm³ | Factor | Line model cm³ | Volume cm³ | 2V/A at target, mm |
|---|---|---|---|---|---|---|---|---|---|---|
| FCR | superficial flexors | 22.0 | 6.1 % | 7.8 % | −1.5 | 28.0 | 1.28 | 22.0 | 27.1 | 5.0 |
| PL | superficial flexors | 15.7 | 4.4 % | 2.2 % | **+3.8** | 8.0 | 0.51 | 15.7 | 15.6 | 1.9 |
| FDS (two parts) | superficial flexors | 64.4 | 18.0 % | 16.7 % | +0.5 | 59.7 | 0.93 | 64.4 | 76.6 | 4.7 / 4.3 |
| FCU (two heads) | superficial flexors | 46.4 | 12.9 % | 8.3 % | **+2.8** | 29.9 | 0.64 | 34.6 | 45.2 | 3.9 / 3.6 |
| FDP | deep flexors | 54.0 | 15.1 % | 20.6 % | **−2.5** | 73.7 | 1.37 | 54.0 | 65.1 | 6.8 |
| FPL | deep flexors | 5.4 | 1.5 % | 3.8 % | **−2.1** | 13.8 | 2.53 | 5.4 | 9.2 | 3.4 |
| ECRL | a body already | 25.3 | 7.1 % | 8.4 % | −1.2 | 30.2 | 1.19 | 25.3 | 31.3 | 5.6 |
| ECRB | extensors | 19.8 | 5.5 % | 4.9 % | +0.6 | 17.4 | 0.88 | 19.8 | 22.4 | 4.3 |
| EDC | extensors | 29.1 | 8.1 % | 6.4 % | **+3.0** | 23.0 | 0.79 | 29.1 | 30.9 | 3.3 |
| EDM | extensors | 6.7 | 1.9 % | 1.6 % | +0.5 | 5.6 | 0.84 | 6.7 | 7.8 | 2.2 |
| ECU (two heads) | extensors | 16.6 | 4.6 % | 3.8 % | +1.5 | 13.7 | 0.82 | 16.6 | 17.6 | 2.3 / 2.6 |
| ANC | extensors | 7.5 | 2.1 % | 2.4 % | −0.6 | 8.7 | 1.16 | 7.5 | 10.6 | 4.3 |
| APL | extensors | 15.9 | 4.4 % | 2.7 % | **+3.2** | 9.6 | 0.60 | 15.9 | 15.8 | 4.1 |
| EPB | extensors | 3.7 | 1.0 % | 1.0 % | +0.1 | 3.5 | 0.96 | 3.7 | 4.6 | 2.5 |
| EPL | extensors | 5.0 | 1.4 % | 1.5 % | — | 5.3 | 1.06 | 5.0 | 6.8 | 2.6 |
| EIP | extensors | 3.0 | 0.8 % | 0.9 % | −0.2 | 3.4 | 1.12 | 3.0 | 4.5 | 2.2 |
| SUP | supinator and PQ | 11.3 | 3.2 % | 4.4 % | −1.1 | 15.9 | 1.40 | 11.3 | 20.3 | 4.0 |
| PQ | supinator and PQ | 6.6 | 1.8 % | 2.5 % | −1.2 | 9.0 | 1.38 | 6.6 | 9.7 | 3.8 |

### 5.2 Where the atlas and the volume disagree with measurement

- **The atlas.** Six shares lie beyond 2 SD:
  - too large: PL +3.8, APL +3.2, EDC +3.0, FCU +2.8;
  - too small: FDP −2.5, FPL −2.1.
  - The absolute volumes are all within 2 SD (largest |z| FPL −1.79) because Holzbaur's SDs mix women and men; that is why P22 used shares. Research beats the atlas here, by the owner's rule.
- **The set's total.**
  - The atlas forearm set is 0.535 of the atlas elbow set; the measured ratio is 0.584. So the atlas forearm is 0.92 of its measured proportion.
  - Against the measured set scaled to the atlas man's mass (k 0.939) it is 0.86.
  - Keeping the atlas total, as the elbow and shoulder sets do, is consistent. Scaling the forearm set to the elbow set's measured ratio would add 9 % (0.584 / 0.535 = 1.09; an owner decision).
- **The line model** uses the atlas volumes, except FCU, which takes the absolute pooled in-vivo 34.6 cm³ (carpus round 2) where the share rule gives 29.9. That is two rules for one set. With the share rule:
  - FCU's peak force falls a further 14 %, which helps ulnar deviation strength (line-model round 2);
  - FPL's rises 2.53 times;
  - PL's halves.
  - Wrist and grip strength tests would move. Those runs are for the implementing round.
- **The volume** (P13's grow-only rule into the gap) brings the set to 421.1 cm³, near the measured mean.
  - It moves shares the wrong way where the atlas is already large: PL 1.65, APL 1.40, FCU 1.29 and EDM over 1.15 of their measured shares.
  - It cannot reach FCR, FDP (0.75) or FPL (0.57).
  - P22 section 3.5 item 3 already asked for growth "by measured share, not by distance". This confirms that it should also shrink members above their share, as the elbow group's `basis = "atlas"` does.
- **Heads.**
  - The atlas splits FCU 56 : 44 (humeral : ulnar), where `liu2014` dissected 34 : 66 in 10 limbs.
  - FDS 74 : 26 (humeroulnar : radial) and ECU 62 : 38 have no measured split found.
  - Proposal: give FCU's heads `liu2014`'s split when it gets bodies. Today both heads take one factor (spec note); the change would be derived from a dissection of 5 donors.

## 6. Validation targets for 3-D forearm bodies

### 6.1 Shape

| Target | Value | Subjects, method | Read | Use |
|---|---|---|---|---|
| Volumes and shares | section 5 | `holzbaur2007vol` | full | the build's sizes; a test that each body's volume is its target within 2 % |
| Resting CSA at the proximal forearm, F / M (cm²) | FDS 2.73 ± 0.72 / 3.08 ± 1.12; FCR 2.38 ± 0.82 / 2.57 ± 0.61; FCU 1.29 ± 0.39 / 1.51 ± 0.44; FPL 1.57 ± 0.50 / 1.96 ± 0.61; PL 0.95 / 1.28 and FDP 1.09 / 1.69 (medians). Thickness FDS 1.06 / 1.28, FDP 1.51 / 1.70 cm | 41 healthy (21 F, 20 M), 22 y (18–32); transverse ultrasound, elbow 110°, at 30 % of forearm length from the olecranon (the probe level per muscle not clear) | full (helper); **preprint**, not peer-reviewed (Chen 2026, CC BY) | indicative only: the level and the plane are not like for like until the level is confirmed |
| Extensor digitorum CSA, thickness and volume | 2.54 / 1.84 cm², 1.2 / 0.76 cm, 28.3 / 16.6 cm³ (M / F) | 40 healthy (20 M, 20 F), 35–73 y, B-mode | full (helper; Brorsson 2008, CC BY) | ED's section |
| Forearm muscle thickness at 30 % from the radial styloid | anterior ulna site 4.19 ± 0.60 (M) and 3.03 ± 0.47 (F) cm | 60 healthy, 18–25 y, ultrasound | full (helper; Aruna 2023, CC BY-NC-SA: numbers only) | the flexor mass's depth over the ulna |
| Supinator thickness | 0.9, 4.2, 5.6, 5.4 mm at 1–4 cm | 62 arms | full (`park2023-supinator`) | the sheet's thickness |
| Muscle lengths | Holzbaur's per muscle (Table 2) | as above | full | each body's extent (P22's ≥ 10 % section rule; indicative, as P22 says) |
| **Cross-section profiles along the forearm** | **none found in vivo** | — | — | **segment the MULTIS MRI held locally** (`local/research-data/multis-mri/`, CC BY 4.0 with a use agreement; donors d005–d007 overview series): our own measurement, as bone round 2 did for the CT |

### 6.2 Deformation in motion

| Target | Value | Subjects, method | Read |
|---|---|---|---|
| ECRB fibre length with the wrist angle | 6.02 / 4.87 / 3.70 cm at 30° flexion, neutral and 30° extension; pennation 7.7° | 10 healthy; ultrasound plus microendoscopy | conference abstract (Llewellyn 2010) |
| ECRB sarcomere length with the wrist | 2.6 → 3.4 µm from full extension to full flexion (7.6 nm/°); ECRB 9.06 ± 1.06 against ECRL 4.69 ± 1.20 nm/° (SEM); ulnar deviation changes it, pronation does not | 5 and 7 patients in surgery, laser diffraction | `lieber1994` (registry), Lieber 1997, Ljung 1999 (abstracts) |
| ECU fascicle length with posture | 47 (3) mm neutral; 30.2 (2.4) mm extended 40°, ulnar 30° (men) | in vivo ultrasound | `adkins2017` (full) |
| CSA at maximal grip | falls: FDS 2.70 → 2.53, FDP 1.31 → 1.08, FCR 2.46 → 2.22, FPL 1.78 → 1.57 cm²; FCU thickness rises 0.867 → 0.986 cm | 41 healthy | Chen 2026 preprint |
| FDP tendon excursion at the wrist | 24.3 mm in an active fist; 14.0 and 13.6 mm passive (12.7 / 7.5 / 7.4 mm per 100° of joint motion) | 10 healthy, ultrasound tracking | Korstanje 2010 (abstract) |
| FDP slip against its surroundings | relative 11.2 of absolute 23.4 mm (active); 8.5 of 17.8 mm (passive) | 11 healthy | Korstanje 2012 (abstract) |
| FDP MTJ excursion | 21.82 ± 3.77 mm, active flexion of the middle finger | 20 healthy (12 M, 8 F), 22.6 y | Wang 2022 (abstract) |
| FDS compartments' coupling | instructed index, middle and ring 27, 21 and 17 mm; the others about 12 mm, and 9 mm when held | 9 healthy, 22–29 y, speckle tracking | van Beek 2018 (abstract) |
| FDS3 and FDP3 at the tunnel inlet; tendon–SSCT shear | 15.6 (5.2) and 28.2 (5.1) mm; shear index 22–39 % gripping | 14 and 10 healthy | `filius2015`, `yoshii2009us` (full; R18g) |
| ECRB passive shear-wave stiffness (E = 3ρV²) | 19.56 ± 7.67 kPa at rest (elbow 90°, all neutral); wrist flexed 39.5–45.0 kPa, and 87.64 ± 32.85 kPa with the elbow extended and the forearm pronated; extension 13.8–21.8 kPa | 20 healthy men | full (helper; Seo 2018, CC BY-NC) |
| FDS, FDP stiffness after work | FDS 22.3 → 41.0 kPa, FDP 27.1 → 48.0 kPa after 100 pitches | 14 healthy male pitchers | abstract (Mukohara 2024) |
| MR elastography of 13 forearm muscles with torque and posture | shear speed depends on role, torque and posture; the values are in the full text | small healthy group | abstract (Smith 2023) |
| Deep muscles' bed in rotation | interosseous distance largest from neutral to slight supination | 20 healthy, MRI | `nakamura1999` (registry) |
| Skin, fascia and muscle over the bones in pronation | skin > fascia > muscle; proximal dorsal skin 31, 62, 81 mm at 10, 30, 70° | 34 cadaver limb pairs | `kulesh2015` (full, R9b) |

**Reading (judgement).**
- The tests a body can pass first are its length changes against the line model, which agree with excursion measurements (`garland2018`, `gonzalez1997`), and ECRB's fibre length against the wrist angle.
- Passive stiffness by posture (Seo 2018) tests the passive law and the pre-stretch, like for like, if the model reads E over the same region.
- The FDS and FDP excursions test the hybrid tendon (section 3.2) once the wrist and fingers move.
- Cross-section change in grip needs the grasp to drive the flexors in the tissue arm, which it does through the line muscles today.

### 6.3 Compartment pressure

| Target | Value | Subjects, method | Read |
|---|---|---|---|
| Resting subfascial pressure | **8 mmHg** composite, range 2–15 (R14g2): dorsal forearm 6 (2–11) mmHg, 11 volunteers, wick catheter (Rydholm 1983); pre-exercise superficial flexor 1–19 and extensor 2–27 mmHg, 41 asymptomatic (Ardolino 2011) | as stated | abstracts (R14g2) |
| One minute after exhausting exercise, people without compartment syndrome | flexor median 13 mmHg (IQR 9–17, range 2–23), extensor 10 (7–14, 3–23); mean + 2 SD 23 and 20 | 65 patients (48 M, 17 F, median 34 y), microcapillary infusion | full (`sjocrona2024`, R14g2) |
| Climbing, healthy | deep flexor above 30 mmHg in only 3 of 10, never above 40; proposed normals: rest < 15, effort < 30, recovery < 15 mmHg | 10 high-level climbers, slit catheter | abstract (Schoeffl 2004) |
| Volar gradient | about 5 mmHg over 4 cm | 20 normal | abstract (Seiler 1993) |
| Patients with exertional syndrome (an upper bound, not a default) | deep flexor 11.7 mmHg at rest → 30.5 mmHg after a 2-min brake task | 10 racers | full (helper; O'Dowd 2021, CC BY) |
| Pressure with grip effort | graded handgrip in 24 healthy men (values in the full text, not read) | — | abstract (Roseguini 2011) |
| Fascia's share of the load | cutting the fascia halved compartment pressure in dog muscle (15 → 6 mmHg twitch, 84 → 41 tetanus) | dog | abstract (R14g2, Garfin 1981) |

**Reading (judgement).**
- Pressure is a validation target only once the forearm has a fascia sleeve and filler: V1's membrane body, roadmap step 2.
- Before then, the bodies' contact pressure against each other is not a compartment pressure.
- The first like-for-like test would be the resting sleeve's reference state set to give about 8 mmHg (R14g2's calibration route, derived). After that, the rise with grip compared with Schoeffl's and Sjöcrona's ranges.

## 7. A proposed build order, and what the solver needs

### 7.1 Resolution (computed here)

| Group | Surfaces | Cubes at 8 / 6 / 5 / 4 mm | Thinnest 2V/A at the atlas size |
|---|---|---|---|
| Superficial flexors | PT ulnar, FCR, PL, FDS ×2, FCU ×2 | 1,288 / 2,209 / 3,227 / 5,217 | PL 2.72 mm |
| Deep flexors | FDP, FPL | 480 / 826 / 1,191 / 1,893 | FPL 2.16 mm |
| Extensors | ECRB, ED, EDM, ECU ×2, anconeus, APL, EPB, EPL, EI | 1,219 / 2,010 / 2,802 / 4,299 | EI 2.12 mm |
| Supinator and PQ | supinator, PQ | 168 / 279 / 422 / 669 | PQ 3.26 mm |
| All 21 | | 3,155 / 5,324 / 7,642 / 12,078 (58,013 at 2 mm) | — |
| The nine bodies, for comparison | | 3,119 / 5,975 / 9,349 / 16,181 | — |

- 2V/A is under one cube for all 21 at 8 mm, for 19 at 5 mm (all but FDP and APL), and for 13 at 4 mm.
- A trilinear cube cannot bend or vary across a body that lies within one layer of cubes (R14k, R12a).
- So on 4–5 mm cubes the thin muscles still give volume, contact and their pull, but not resolved thickness. That is the "bed" role.

**Three ways forward** (judgement; R12a's options):
1. **Bodies on 4–5 mm cubes, each body with its own cube size.** Each body already builds its own `Lattice`; the spacing is set once for all in `TissueArmSettings::with_spacing`. Contact is between surfaces, not lattices. A spacing per body is a small change: a settings field and the contact's bucket size per body. The nine stay on 8 mm. Cost below.
2. **Sheet (membrane) bodies** for the wrapped sheets: supinator round the radius, PQ, and perhaps EDM, EI, EPL and EPB. V1 needs the same new body type for the fascia sleeve and septa (tissue rounds 16–17). A muscle sheet adds active fibres along the sheet to `membrane::SheetLaw`. Its thickness is the measured one (supinator 0.9–5.6 mm; PQ about 10 mm, deep head thicker). One body type would serve both steps.
3. **Octree refinement** to 4 mm, or 2 mm in thin parts (R12a option C, hanging-node ties). It is the general answer, but the largest new code. R12a's convergence study (section 8 there) should come first.

**Recommendation (judgement):** option 1 for FDS, FDP, FCR, FCU, ECRB, ED, APL and anconeus. Option 2 for supinator and PQ, built with V1's membrane body. The thinnest extensors (EDM, EI, EPL, EPB) and PL stay line muscles until a body type resolves them. That is staging, not omission: each ends on by default once validated (the owner's rule).

### 7.2 Contact

- Today: 20 contact pairs, kept apart against a 1 mm check.
- With the 21 forearm bodies: about **105 pairs** (85 more, section 4.3), 5.25 times today's.
- The 21 surfaces total 1,676 cm². Remeshed at 3 mm (R14k M0) that is about 21,500 surface vertices, 2.25 times the nine's 9,578; at 2 mm about 48,400.
- Contact terms are 4 % of a step today (P1). Most of the new pairs should be permanent tied-normal sliding interfaces (S T1), not unilateral contact, as R13c recommends. The atlas's gaps prevent that on the atlas surfaces (P10), so the first build uses contact.
- Per pair, the check must use a limit suited to the cube size: half a 5 mm cube for the bodies there, against today's 1 mm at 8 mm (judgement).

### 7.3 Cost (est., `r22b_costs.py`)

**Assumptions:**
- a step's cost scales with the bricks as nᵖ, p from 1 (P1's evaluation-bound profile) to 1.5 (once the factorisation dominates);
- bricks equal the cubes a body touches (the nine: P1's 3,399 bricks against 3,119 cubes, 1.09);
- the curl's iterations stay at the default's 8,043. More contact will raise them; that is not estimated.

| Forearm bodies at | Cubes over today's | Step cost | 2 kg curl (today 25 min) |
|---|---|---|---|
| 8 mm | 2.01 | ×2.0–2.9 | 0.8–1.2 h |
| 5 mm | 3.45 | ×3.5–6.4 | 1.5–2.7 h |
| 4 mm | 4.87 | ×4.9–10.8 | 2.1–4.5 h |
| 2 mm | 19.6 | ×19.6–86.8 | 8.3–36.6 h |

Each group added alone at 5 mm: superficial flexors ×2.03 cubes, deep flexors ×1.38, extensors ×1.90, supinator and PQ ×1.14.

### 7.4 What else the solver needs (by stage)

| Stage | What | New solver or builder feature | Tests (each against a measurement, or like for like) |
|---|---|---|---|
| **F0** (no bodies) | (a) the forearm set at its measured shares in the line model (section 5); (b) FPL's L₀ from `benoit2025` (6.5 cm); (c) FCU's head split from `liu2014`; (d) the volume's forearm group as `basis = "atlas"`, shrinking as well as growing | builder only; (a)–(c) are owner decisions | the wrist and grip strength suites re-run; nothing loosened |
| **F0** | per-body cube size; the hybrid body + tendon line (section 3.2); an origin tie to the membrane (blending the radius's and ulna's frames by the point's place across the membrane, derived, or carried by the membrane's rods); enthesis holds on every small insertion | `TissueArmSettings` per body; a new embedded-point-to-line coupling; a tie to two links | a body alone beside its line muscle: pull ratio 0.85–1.0 half active, as for the nine; the hybrid's tension equals the body's pull to rounding |
| **F1** | superficial flexors: FCR, FDS (two atlas parts), FCU (two heads, the internal tendon as an aponeurosis sheet 12.2 cm long), PT ulnar (tied to the humeral head), PL last (thin) | `internal_tendon.rs` aponeuroses; ties between heads | the 2 kg curl met with the contact checks; each body's elbow moment against its line muscle's over the curl; then the lacertus into the bed (I45) |
| **F2** | FDP (one body, belly 2's aponeurosis), FPL (grown 2.53 times, against the radius and membrane) | origin bonds by area on bone and membrane | volumes; FDP's excursion relative to FDS against Korstanje 2012 when the fingers move; FDS–FDP S T1 interface |
| **F3** | ECRB (the bed of ECRL and BR; I29c), ED, ECU (two heads), anconeus (three parts), APL; EDM, EI, EPL and EPB later | the hybrid through the extensor compartments | I29c's elbow moment signs; ECRB fibre length against the wrist angle (Llewellyn 2010); ECRB passive stiffness by posture (Seo 2018) |
| **F4** | supinator (two layers, round the radius) and PQ (two heads) as sheet bodies | V1's membrane body with active fibres | supinator thickness profile (`park2023-supinator`); forearm rotation moments against `ettema1998` once pronation is free |
| After F1–F4 | the fascia sleeve and filler (V1, step 3); compartment pressure | membrane body; filler solid | resting 8 mmHg calibration; the rise with grip against Schoeffl 2004 and `sjocrona2024` |

**Order.**
- The roadmap puts the superficial flexors first. R14k put the lateral bed first (ECRB, supinator, anconeus, PT ulnar, its B1), because I38, I43, I44 and I29c arise there.
- By the line muscles' elbow moments in the curl, the two groups weigh about the same: FCR, FDS, FCU and PL give about 0.66 N·m at most; ECRB, ED and ECU about 0.69 (tissue round 15).
- I propose the roadmap's order with one change: ECRB moves into F1 beside the superficial flexors, because it is the thickest extensor (2V/A 4.6 mm) and the bed of the two bodies already built (judgement; section 8, question 1).

## 8. For the owner

1. **Order.** Keep the roadmap's group order (superficial flexors, deep flexors, extensors, then supinator and PQ), or bring ECRB, the bed under ECRL and BR, forward into the first group? The first follows the roadmap. The second tests I29c (the extensors bending the elbow) earliest.
2. **Thin muscles.** Build PL, EDM, EI, EPL and EPB as bodies on 4 mm cubes now, where they stay under one cube thick, or keep them as line muscles until a sheet body or local refinement resolves them? The first gives contact sooner at 2.1–4.5 h a curl (est.). The second keeps the curl near 1.5–2.7 h.
3. **The forearm set's sizes.** Apply the share rule to the forearm set in the line model as well as to the future bodies, replacing FCU's absolute pooled 34.6 cm³ by its share, 29.9? And keep the atlas set's total (0.92 of its measured proportion to the elbow set), or scale it up 9 % to that proportion?

## 9. Scripts (computed here)

All are standard library, run from the repository root with `python3 -I`. Each prints its values beside the report's and exits 1 on a mismatch.

| Script | What | Result |
|---|---|---|
| `tools/research/r22b/r22b_geometry.py` (`--table` for every row) | atlas surfaces: volume, 2V/A, belly thickness, cubes at 8/6/5/4 mm; checked against R14k's census (8 mm cubes equal; slice thicknesses within 0.5 mm of R14k's numpy census, the largest difference 0.45 mm on ED's 10th percentile); who touches whom | 115 of 115 match; about 8 s |
| `tools/research/r22b/r22b_shares.py` | section 5: shares, factors, z, the line model's and the volume's volumes, head splits, thickness at target | 81 of 81 match |
| `tools/research/r22b/r22b_costs.py` | section 7: cubes at 2 mm, cost and curl estimates, surface vertices, contact pairs | 33 of 33 match |

They reuse `tools/research/r14/atlas_obj.py` (sha256-checked atlas reader) and `arith.py`. They read only committed files: the atlas OBJ files, `holzbaur2007vol` Table 2, `arm.json` and `volume-report.md`. No cargo was run, and nothing in the model changed, so the workspace checks were not run.

## Sources

**Registry ids used as they are:**
- **Architecture and volumes:** `holzbaur2007vol`, `holzbaur2005`, `mirakhorlo2016`, `ruggiero2016`, `benoit2025`, `adkins2017`, `liu2014`, `friden2004`, `smeulders2010`, `greybe2013`, `lieber1990`, `lieber1992`, `lieber1994`, `cromie2013`, `campisi2023`, `campisi2024`, `mcgee2026`, `joshi2025`, `ravichandiran2012`, `ravichandiran2009`, `arnaout2022`, `kerkhof2018`, `diaz2026-bham`, `vidt2012`, `murray2000`.
- **Footprints and transitions:** `dragisic2025`, `bernholt2020`, `cohen2008`, `kacena-merrell2026`, `nimura2014`, `krogh2017`, `hoshika2019`, `park2025-anconeus`, `benes2026`, `thomas2000`, `park2023-supinator`, `zeybek2025`, `olewnik2017`, `olewnik2018`, `podlasinska2025`, `potu2016`, `yeager2023`, `blaker2026`, `sarosi2026`, `zhou2022`, `kim2020-ei`, `stoyanov2026`, `gray1918`.
- **Interfaces, fascia, pressure:** `choi2018`, `pirri2021`, `drees2025`, `diong2019`, `debruin2011`, `kulesh2015`, `filius2015`, `yoshii2009us`, `taleisnik1984`, `grechenig2025`, `shoap2024`, `tharakan2016`, `macchi2014`.
- **Joints and moment arms:** `nakamura1999`, `noda2009`, `shiode2024`, `carrillo2020`, `garland2018`, `gonzalez1997`, `ettema1998`.
- **Atlas and data:** `bodyparts3d-2009`, `bodyparts3d-licence`, `schimmoeller2020`, `multis-simtk`.

**Ids that earlier reports proposed but are not yet in the registry:**
- from R14g2: `sjocrona2024`, `rydholm1983`, `ardolino2011`, `stecco2006`, `garfin1981`;
- from R14i: `hojo2024`, `yoshitake2018`.

They should be registered with this round's new sources.

**New this round** (proposed ids; "helper" means read by the round's research helper and not re-read):

| Proposed id | Citation | DOI / URL | Licence | Depth |
|---|---|---|---|---|
| `sakamoto2015-pq` | Sakamoto K et al. (2015). An anatomic study of the structure and innervation of the pronator quadratus muscle. Anat Sci Int 90:82–88 | 10.1007/s12565-014-0234-1 | closed | abstract |
| `schwarzkopf2008` | Schwarzkopf R, DeFrate LE, Li G, Herndon JH (2008). The quantification of the origin area of the deep forearm musculature on the interosseous ligament. Bull NYU Hosp Jt Dis 66(1):9–13 (PMID 18333822) | scholars.duke.edu/individual/pub768037 | closed | abstract |
| `asghar2022` | Asghar A et al. (2022). The prevalence and distribution of the variants of Gantzer's muscle: a meta-analysis of cadaveric studies. Anat Cell Biol 55(1) | synapse.koreamed.org/articles/1160463 | open (journal) | abstract (search summary) |
| `roy2015` | Roy J et al. (2015). Gantzer's muscle prevalence, meta-analysis. PeerJ 3:e1255 | peerj.com/articles/1255 | CC BY | abstract (search summary) |
| `panwar2021` | Panwar et al. (2021). FCR myotendinous junction for tendon harvest (title not verified) | — | — | record (search summary): not a model input |
| `chen2026-forearmus` | Chen Y, Li Q, Chen R, Tang J, Hou Y, Wang L (2026). Quantitative assessment of forearm muscle architecture using dynamic high-frequency ultrasound. Research Square preprint | 10.21203/rs.3.rs-9542439/v1 | CC BY | full (helper); preprint |
| `brorsson2008` | Brorsson S et al. (2008). Ultrasound evaluation of the forearm m. extensor digitorum communis in healthy subjects. BMC Med Imaging 8:6 | 10.1186/1471-2342-8-6 | CC BY | full (helper) |
| `aruna2023` | Aruna R et al. (2023). J Med Ultrasound 31:206 | 10.4103/jmu.jmu_28_22; PMC10668901 | CC BY-NC-SA (numbers only) | full (helper) |
| `abe2018-forearm` | Abe T, Nakatani M, Loenneke JP (2018). Clin Physiol Funct Imaging 38:652 | 10.1111/cpf.12462 | closed | abstract (helper) |
| `li2025-fdscompartments` | Li Y et al. (2025). Volumetric segmentation of muscle compartments using in vivo imaging … in human finger flexors. arXiv:2506.20206 | arxiv.org/abs/2506.20206 | arXiv | full (helper; supplement not read) |
| `lieber1997` | Lieber RL, Ljung BO, Fridén J (1997). J Exp Biol 200:19 | 10.1242/jeb.200.1.19 | free to read | abstract (helper) |
| `ljung1999` | Ljung BO, Fridén J, Lieber RL (1999). J Biomech 32:199 | 10.1016/S0021-9290(98)00152-3 | closed | abstract (helper) |
| `llewellyn2010` | Llewellyn M, Cromie M, Delp S, Gold G (2010). RSNA poster LL-PHS-WE2B | archive.rsna.org/2010/9007296.html | — | conference abstract (helper) |
| `korstanje2010` | Korstanje JW et al. (2010). J Hand Surg Am 35:559 | 10.1016/j.jhsa.2010.01.010 | closed | abstract (helper) |
| `korstanje2012` | Korstanje JW et al. (2012). J Bone Joint Surg Am 94:394 | PMC6882526 | author manuscript | abstract (helper) |
| `wang2022-fdpmtj` | Wang J et al. (2022). J Hand Ther 35:516 | 10.1016/j.jht.2021.01.006 | closed | abstract (helper) |
| `vanbeek2018` | van Beek N et al. (2018). J Biomech 67:62 | 10.1016/j.jbiomech.2017.11.023 | closed | abstract (helper) |
| `seo2018-ecrb` | Seo JB et al. (2018). Clin Orthop Surg 10:47 | PMC5851854 | CC BY-NC (numbers only) | full (helper) |
| `mukohara2024` | Mukohara S et al. (2024). Orthop J Sports Med 12 | PMC11603555 | CC BY-NC-ND | abstract (helper) |
| `smith2023-mre` | Smith DR … Sergi F (2023). IEEE Trans Biomed Eng 70:3206 | PMC10636590 | author manuscript | abstract (helper) |
| `mariappan2010` | Mariappan YK et al. (2010). J Magn Reson Imaging 31:1395 | PMC2911947 | — | abstract (helper) |
| `odowd2021` | O'Dowd DP … Maffulli N (2021). J Orthop Surg Res 16 | 10.1186/s13018-021-02765-z | CC BY | full (helper) |
| `schoeffl2004` | Schoeffl V, Klee S, Strecker W (2004). Br J Sports Med 38:422 | 10.1136/bjsm.2002.003996 | free PMC | abstract (helper) |
| `seiler1993` | Seiler JG 3rd et al. (1993). J Orthop Trauma 7:414 | 10.1097/00005131-199310000-00003 | closed | abstract (helper) |
| `roseguini2011` | Roseguini BT et al. (2011). Eur J Appl Physiol | 10.1007/s00421-010-1657-6 | — | abstract (helper) |
| `pirri2026-review` | Pirri C … Stecco C, Özçakar L (2026). J Ultrasound Med 45:2119 | PMC13578567 | CC BY | full (helper) |
| `ortizmiguel2021` | Ortiz-Miguel S et al. (2021). Surg Radiol Anat 43:1569 | 10.1007/s00276-021-02736-3 | closed | abstract (helper) |
| `chan1998` | Chan PS et al. (1998). J Hand Surg Am 23:1077 | 10.1016/S0363-5023(98)80019-1 | — | abstract (helper) |
| `haydar2024` | Haydar J et al. (2024). J Bone Joint Surg Am 106:2119 | — | closed | abstract (helper) |
| `won2016` | Won HS et al. (2016). Surg Radiol Anat 38:1183 | — | closed | abstract (helper) |

## Access needed

| Source | What it would give | Who to ask |
|---|---|---|
| `arnaout2022` full text | each forearm flexor's total and corrected overlap zones: the internal tendon lengths the bodies need | library |
| `lieber1990`, `lieber1992` | the forearm architecture composite (R14k) | library |
| Schwarzkopf 2008 full text | each deep muscle's origin area on bone and on the membrane | library |
| Sakamoto 2015 full text | PQ heads' fascicle directions and attachments | library |
| Campisi 2023 and 2024, McGee 2026 point clouds | fibre bundles and aponeurosis grids of FDS, FDP and anconeus ("on reasonable request") | the Agur laboratory, Toronto |
| Li 2025 supplementary Table 1 | in-vivo per-compartment FDS fibre length, pennation and PCSA | arXiv supplement or the authors |
| Roseguini 2011, Schoeffl 2004 (PMC PDFs), Seiler 1993 | forearm pressure with grip effort and at rest by site | PMC (blocked to our fetcher) or the library |
| Smith 2023, Hugues 2026 (J Biomech 198:113193) | shear-wave speed or modulus of 13 forearm muscles against torque and posture; FDS, FDP and EDC against fingertip force | the authors; library |
| Llewellyn 2010 and the Delp-laboratory microendoscopy papers | ECRB fibre and sarcomere length against wrist angle in living people (beyond a poster) | library |
| Abe 2015 and 2018 | normative forearm thickness (86 young adults) and MRI flexor and extensor CSA | library |
| Ortiz-Miguel 2021, Won 2016, Chan 1998, Haydar 2024 | septum and sleeve geometry; compartment communication | library |
| `kerkhof2018` (MorphoSource P419) | a segmented forearm (one 60-y man, 7 T MRI): its licence | MorphoSource or the authors |
| `diaz2026-bham` volume table on Kaggle | 17 forearm volumes, 15 adults: a second share set (as numbers) | check the Kaggle licence |
| **Our own:** segment the MULTIS overview MRI (donors d005–d007, held locally) | per-muscle cross-section profiles along the forearm, the target no paper gives | no request needed; a research round |

## Book, lab and Lean proposals

### Proposed book sections

| Title | Principle taught | Prerequisites in the book |
|---|---|---|
| "The forearm's crowded rooms" | Compartments, septa and the fascia as pressure vessels; which spaces communicate (Chan 1998, `drees2025`); what slides and what is bonded, pair by pair (section 4.2) | the interfaces chapter (R13c), the fascia sections |
| "Many bellies, one name" | FDS's five bellies and three aponeuroses, FDP's fused aponeuroses, FPL's accessory head: why a muscle's name is not a mechanical unit, and when the model may lump them | the fibre-field and aponeurosis sections of the tissue chapter |
| "Where a muscle becomes a line" | The MTJ and the overlap zone; why the belly is a body and the tendon a path through the retinacula; the hybrid coupling and its energy | the line-muscle and wrapping chapters; tissue round 15's chapter text |
| "Sharing out a forearm" | The share rule (size-free shares, the atlas total kept) applied to a third set; how a cohort's SD hides a share's error | the scaling chapter (`scaling-rule-change.md`) |

### Proposed labs (WASM-sized)

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| Forearm shares | moves each muscle's share or the set's total and sees the factors, z and the line model's peak forces (section 5's table) | why FPL grows 2.5 times and PL halves | 18 rows; trivial |
| Thin bodies on a lattice | slides the cube edge from 2 to 8 mm over the 21 surfaces' 2V/A and belly thickness | which forearm muscles a lattice resolves, and the cost in cubes (section 7.1) | 21 × 4 numbers plus cube counts; trivial |
| Who touches whom | picks a level of the forearm and sees the atlas section with each interface coloured by its law (B, S T1, S T0) | section 4.2–4.3 as a picture | a few precomputed sections; small |
| A pressure vessel | sets the fascia's thickness, stiffness and the compartment's radius and sees hoop tension T = p r from rest (8 mmHg) to effort | the fascia's role in pressure; why cutting it halves pressure | analytic; trivial |

### Proposed Lean statements

- **Can be proved: the share rule preserves the set's total and is size free.**
  - If each member takes sᵢ = m̄ᵢ / Σm̄ of the atlas total A, then Σ targets = A.
  - Multiplying every measured mean by one body-size factor leaves every target unchanged.
  - It is algebra on finite sums, provable in `proofs/Kenoma`.
- **Can be proved: a body within one layer of trilinear cubes has a displacement linear across its thickness.** Inside a cube, the trilinear interpolant is affine along each coordinate line. So no through-thickness bending or shear profile beyond linear can appear. This states R14k's "a body thinner than its cells moves with its cells" exactly.
- **Can be proved: 2V/A for a uniform slab tends to its thickness** as its lateral size grows (R14k proposed it; it applies to supinator and PQ here).
- **Must be tested, not proved:**
  - that a forearm body pulls 0.85–1.0 of its line muscle;
  - that the hybrid's line tension equals the body's pull;
  - the curl with the new contact;
  - every measured target of section 6.
