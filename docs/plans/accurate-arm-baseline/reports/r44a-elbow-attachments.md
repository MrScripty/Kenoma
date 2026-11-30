# R44a: measured attachment sites of the muscles that cross the elbow, placed on the mean bones

Written on 2026-11-30 by research lane R44a, on branch `worktree-agent-a890a52bbf5951a26` (fast-forwarded to `feature/accurate-arm-baseline` at `e54ce7e2`). This is a low-resource lane. No cargo build or tissue run was made, and nothing in the model, the builder or the book was changed. One research helper read the epicondyle-origin literature (marked "R44a helper").

**Labels.**
- **Computed here** marks this lane's scripts in `tools/research/r44a/`, which read only committed files. Their outputs are in `tools/research/r44a/out/`. Run them with `.tools/seg-env/bin/python -I <script> <worktree root>`, in this order: `attachments.py`, `levers.py`, `bernholt_points.py`.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.
- **abstract** marks a value read only in an abstract. It is a lead, not a target (registry README).

## Summary

1. **The 104° biceps peak does not come from where the biceps attaches.**
   - The stage-3 map carries the biceps insertion to 33.8 mm distal to the radial head's top centre. That matches the measured tuberosity centre, 34 ± 2.4 mm (`hilgersom2021`, in vivo CT, full).
   - The carried insertion lies 134° from the radial styloid about the radius. The measured footprint centre lies at 140–150° (`forthman2008`, `hutchinson2008`, abstracts).
   - A straight line from the carried bicipital-groove point to the carried insertion peaks at **92°** on the mean bones (atlas 87°). Murray measured 80–93°.
   - Moving the insertion over the whole measured window (30–38 mm, 100–165°) moves that peak only between 87° and 101°.
   - So the variant's 104° is set by the path: the wrapping surfaces, whose radii the builder takes from the warped atlas muscle surface (`muscles.rs`, module doc). The insertion is not the cause. This is the build lane's first item (section 4).
2. **The atlas radius's tuberosity points the wrong way; the mean radius's does not.**
   - On the atlas radius, the tuberosity's apex is turned 66° from the radial styloid. On the mean radius it is turned 148° (rule in `attachments.py`).
   - The measured turn is 158 ± 14° (`weinberg2016`, 600 radii), 136° (`daneshvar2020`, 98 CT forearms) and 123 ± 10° (`mazzocca2007`, 178 radii), all abstracts. Pooled by number it is 148.6°.
   - So the atlas apex is about 80° (6 SD) off, and the mean bone agrees with the measurements.
   - The surface map does not keep the insertion on the same side of the tuberosity. On the atlas the insertion lies 34° ulnar of its apex; carried to the mean, it lies 14° anterior of the mean's apex.
   - This also bears on the variant's forearm-rotation lever failure (biceps −12.4 mm at 30°, measured −6.6 to −8.7).
3. **The measured footprints place cleanly on the mean humerus.**
   - `bernholt2020`'s extreme footprint points and `frangiamore2018`'s footprint centres, placed in this lane's humeral frame on the mean bone, land 0.5–2.6 mm from its surface.
   - The two exceptions are the distal ends of ECRB and EDC, which lie 6–10 mm off the bone. Bernholt describes exactly that: those ends lie on the capsule over the radiocapitellar joint. So both papers' frames and ours agree, and their values can be used directly.
4. **The atlas-carried origins of the lateral extensors are 10–19 mm too posterior.**
   - Against Bernholt's footprint midpoints (constructed: the midpoint of the two extreme points, since the paper gives no centroid), the carried origins of ECRB, ED, EDM and ECU lie 9–19 mm posterior. ECRB and ECU are also 8–18 mm proximal (ECRB's extent includes its capsular part).
   - ECRL fits proximally (19.9 against 20.5 mm) but is 8 mm posterior. Anconeus is 9 mm proximal.
   - On the medial side, the common flexor's carried origins average within 3 mm of Frangiamore's centre.
   - The pronator teres origin (a `from_axis` point) is 11 mm anterior and 9 mm lateral of Frangiamore's centre. From the measured centre a straight line gives 17.2 mm, against Murray's 17 ± 3 mm. The carried point gives 15.1 mm.
5. **Insertions on the ulna.**
   - The carried brachialis point lies 15.7 mm distal to the coronoid tip along the ulna. The measured footprint runs from 11.1 mm (pooled) to about 41 mm, so its centre is about 26 mm.
   - The point fits Murray's lever (its Ds is 25.6 mm, against the 25.5 mm his regression implies) but not the footprint. For the line model the point must stand for the line of action, not the footprint centre (section 2.2).
   - Triceps: the carried long and lateral heads lie 13.6 and 16.5 mm from the olecranon tip. The measured tendon footprint is centred about 20 mm from it.
6. **Still unmeasured:**
   - the origins of brachialis and of the lateral and medial triceps heads (only Gray and one abstract);
   - the start of the brachioradialis origin relative to the epicondyle;
   - every insertion along the radius shaft (pronator teres, supinator);
   - the supinator's humeral part;
   - separate FCU, PL and FDS humeral centres;
   - per-sex values for nearly everything. Only `kamineni2015-brachialis`, `wegmann2022` and the FPL-head prevalence are split by sex.

## 1. What was measured on the stage-3 outputs

**Inputs.**
- `models/arm/arm.json`: the atlas line model's attachment points.
- `models/imaging/multis-invitro/shape/stage3/<bone>_atlas_map.ply`: each atlas vertex as drawn, and where it lies on the placed mean bone.
- `atlas_map.json`: landmarks on both, and the capitellum and trochlea centres.

**Carrying** (constructed). Each attachment is carried by the 1/d²-weighted displacement of its 8 nearest drawn vertices. Each lies 0.3–2.5 mm from the drawn bone, except via points on the radius at the wrist, which are not bone attachments and are not used. The builder re-finds a contact centre on the carried surface; for a point on the bone the two agree to the map's local non-rigidity (judgement).

**Frames** (constructed, after the frames of the sources compared):
- **Humerus:**
  - superior: the head centre minus the epicondyles' midpoint;
  - lateral: the line from the medial to the lateral epicondyle, made square to it;
  - anterior: superior × lateral.
  - `bernholt2020` and `frangiamore2018` take the shaft axis from rings of points. Section 3's surface check shows the difference is small at these distances.
- **Ulna:** from the coronoid tip to the ulnar dome centre.
- **Radius:** from the head's top centre to the distal centre. Angles are taken about this axis from the radial styloid's direction.
  - In this frame anterior (with the forearm supinated) is −90°, medial (ulnar) is ±180° and posterior is +90°.
  - The measured "x° medial of anterior in supination" is −(90 + x)°.
- **Ds** is the shortest distance from the flexion axis (capitellum centre to trochlea centre), as in `murray2002`.

**Straight-line levers** (`levers.py`, constructed):
- the line runs from the last attachment above the elbow to the first one below it;
- the forearm turns about the flexion axis from the model's reference angle (12.0°), at the drawn forearm rotation (−7.6°);
- no wrapping surface is used.
- These isolate what the attachment sites alone do. They are not the builder's paths, and they are not valid near full extension, where the builder wraps the path.

**Tuberosity apex** (constructed):
- fit the shaft's line through the centroids of 2 mm slices taken 60–120 mm from the head;
- over 14–50 mm, take the vertex farthest from that line, square to the axis.
- (A slice's own centroid is pulled towards the tuberosity, so it is not used.)

## 2. Muscle by muscle

Each muscle gives: the measured values; the placement on the mean bones; the atlas-carried site against them; what remains unmeasured. "Carried" means the atlas site carried onto the mean bones. Distances are in mm.

### 2.1 Biceps brachii

**Measured.**

| Quantity | Value | n, sex, age, method | Source (read) |
|---|---|---|---|
| Tuberosity centre (volumetric) to the radial head's articular-surface centre | 34 ± 2.4 | 18 living controls, 16 M 2 F, 46 ± 10 y, CT 3D models | `hilgersom2021` (full) |
| Tuberosity volume, area, height | 541 ± 184 mm³, 365 ± 81 mm², 3.7 ± 1.1 | same | same |
| Footprint start, distal to the head's articular margin; length | 23; 21 (so it spans 23–44) | 15 fresh-frozen, sex not reported (NR) | `athwal2007` (abstract) |
| Footprint length × width | 20.5 ± 2.0 × 9.7 ± 1.3; 22 × 7; 18.7 × 3.7; 21 × 7 | 25 embalmed; 30 radii; 20; 15; all NR | `cho2011`, `forthman2008`, `hutchinson2008`, `athwal2007` (abstracts) |
| Footprint area: total; long head; short head | 156 ± 29; 71 ± 11 (posterosuperior); 88 ± 24 (anteroinferior) | 25 (12 bifid), NR | `cho2011` (abstract) |
| Long head and short head areas | 48 and 60; 59 ± 15 and 94 ± 44 | 15; 6, NR | `athwal2007`, `jarrett2012` (abstracts) |
| The short head's medial fibres become the most distal on the tuberosity (the tendon turns 90°) | 10 of 10 | 10 embalmed, 6 F 1 M 3 NR, 78 y, MicroScribe | `walton2015` (full) |
| Tuberosity axis; footprint midpoint (° of pronation from anterior); arc | 65 (15–120); 50 (−5 to 105); 59 (15–100) | 30 radii, CT and sections, NR | `forthman2008` (abstract) |
| Footprint centre in full supination | about 30° anterior to the coronal plane, on the posterior/ulnar aspect | 20, NR | `hutchinson2008` (abstract) |
| Tuberosity turned from the radial styloid | 158 ± 14°; 136°; 123 ± 10° | 600 radii; 98 CT forearms; 178 dry radii; all NR | `weinberg2016`, `daneshvar2020`, `mazzocca2007` (abstracts) |
| Footprint on the tuberosity | ribbon on its most ulnar aspect, 63 % of its length, 13 % of its width | 18, NR | `mazzocca2007` (abstract) |
| Origins | long head about 3 × 11 mm, supraglenoid tubercle and labrum; conjoint tendon 48.9 mm² (CI 35.6–62.2), centre 3.0 mm from the coracoid apex | 30 (11 M 4 F donors); 10 (5 F 5 M) | `nguyen2026-lhb` (summarised), `chahla2018` (full); already in `i_multi_arm_muscle_footprints_r10b.csv` |

**Placement on the mean bones** (constructed). Landmarks used: `radius_head_top_centre`, `radius_distal_centre` and `RS` (all in `atlas_map.json`), plus the tuberosity apex (rule in section 1).
- **Footprint centre:** 34 mm distal to `radius_head_top_centre` along the radius's axis. Take `radius_head_top_centre` as the articular-surface centre; Hilgersom's reference is that centre.
- **Angle:** 144° from RS towards anterior. That is the pooled 54° medial of anterior (Forthman 50°, n 30; Hutchinson 60°, n 20). The mean's apex is at 148°.
  - Forthman's relative reading, 15° anterior of the apex, gives 133°.
- **On the surface:** the outermost vertex in that direction.
- **Size:** 20.7 × 7.0 mm and 140 mm² (pooled by number, section 3), long along the radius.
- **Heads:** long head on the proximal (posterosuperior) half and short head on the distal (anteroinferior) half, the short head larger (`cho2011`, `jarrett2012`, `walton2015`).

**Carried against measured** (`attachments.json`).

| | Atlas | Carried to mean | Measured |
|---|---|---|---|
| Insertion, distal to the head's top centre | 32.7 | 33.8 | 34 ± 2.4 |
| Insertion angle from RS | 100° | 134° | about 140–150° (footprint centre) |
| Tuberosity apex angle from RS, and distance from the top | 66° at 35 | 148° at 33 | 148.6° pooled; centre 34 |
| Ds of the insertion | 48.2 | 48.0 | 47.4 implied by Murray's 47 ± 4 peak (regression) |
| Straight-line lever peak (forearm −7.6°) | 48.2 at 87° | 47.8 at 92° | 47 ± 4 at 88° (80–93°) |

Putting the insertion at measured places on the mean radius (`levers.json`) gives these straight-line peaks:
- at 34 mm: 48.0 mm at 93° (angle 135°) and 47.8 mm at 95° (angle 145°);
- over 30–38 mm and 100–165°: 43–52 mm at 87–101°.

**Unmeasured:**
- the footprint's position relative to the head in full text (Athwal, Forthman, Hutchinson, Jarrett and Mazzocca are closed);
- any per-sex footprint value;
- the turn of the tuberosity against the styloid with sex;
- the effect of the bicipital aponeurosis (already R7's open item).

### 2.2 Brachialis

**Measured.**

| Quantity | Value | n, sex, age, method | Source (read) |
|---|---|---|---|
| Ulnar footprint length (surface) | 33.3 ± 3.7; men 35.6 ± 2.8, women 31.2 ± 3.2 | 23 elbows (11 M, 12 F), 68–92 y, formalin, 3D digitiser | `kamineni2015-brachialis` (full) |
| Width; area | 9.6 ± 2.3; 224.5 ± 67.1 mm² | same | same |
| Insertion length | 27.9 ± 2.1; 26.3 | 11 fresh-frozen (about 7 F 4 M, not split); 20, NR | `cucchi2022` (full); `cage1995` (abstract) |
| Coronoid tip to the footprint's proximal edge | 11; 10.13 ± 1.6; 12.1 | 20; 8; 11; NR | `cage1995`, `ablove2006`, `weber2009` (abstracts) |
| Ulnar footprint area; centre from the ulnohumeral joint line (total) | 83.6 mm² (CI 64.1–103.1); 27.6 (25.8–29.3) | 10 male fresh-frozen, 54 y, Romer arm | `frangiamore2018` (full; R36a's local copy re-read) |
| Centre from the sublime tubercle's centre (total) | 24.5 (23.2–25.7) | same | same |
| Origin | lower half of the anterior humerus, to within 2.5 cm of the articular margin; superficial head higher and lateral, deep head medial on the middle and distal thirds | textbook; 82 limbs | `gray1918`; Mistry et al. 2021 (read in full by R13a, proposed there but never registered, and not in Crossref: a lead here) |
| Peak lever | 26 ± 3 at 88° (76–102°) | 10 cadavers | `murray2000`, `murray2002` |

The two areas differ by a factor of 2.7: 224.5 mm² from a 3D-digitised surface against 83.6 mm² from a planar projection of perimeter points. Both are recorded. The surface value is the one to bind over (judgement: a projected area underestimates a footprint curved round the tuberosity).

**Placement on the mean bones** (constructed). Landmarks: `coronoid_tip` and `ulnar_dome_centre`.
- **Footprint:** from 11.1 mm (pooled, n 39) to 11.1 + 30.1 = 41.2 mm distal to the coronoid tip along the ulna. The 30.1 mm length is pooled (section 3).
- **Position:** on the anterior surface and the ulnar tuberosity, mostly medial to the line from the olecranon tip to the coronoid tip (`kamineni2015-brachialis`). The centre is about 26 mm distal to the tip.
- **The line model's single point** is a separate choice. Moving the carried point from 12 to 28 mm distal raises the straight-line peak from 20.8 to 36.9 mm (Ds 20.9 to 37.1).
  - Murray's peak of 26 ± 3 mm implies a Ds of 25.5 mm (`murray2002`'s regression). That puts the line's point about 16 mm distal to the tip, which is where the carried point already is (15.7 mm, Ds 25.6).
  - Murray's Ds is the shortest distance to the attachment site, the footprint's nearest point, not its centre.
  - So keep the carried point for the line model, and bind the 3-D body over the measured footprint (judgement).

**Carried against measured.**

| | Atlas | Carried | Measured |
|---|---|---|---|
| Insertion, distal to the coronoid tip (along the ulna) | 18.2 | 15.7 | footprint 11.1–41.2, centre about 26 |
| Ds | 28.6 | 25.6 | 25.5 (Murray's regression, inverted) |
| Origin, proximal to EL; Ds | 86.3; 91.8 | 86.1; 94.7 | not measured (Gray: from about 25 to about 160 mm above the articular margin) |
| Straight-line peak | 28.2 at 109° | 25.1 at 117° | 26 ± 3 at 88° (76–102°) |

The straight line's late peak (105–124° wherever the insertion is put) is a path matter. The brachialis lies over the front of the joint, which the builder models as a layer on the `elbow_front` cylinder; it is not an attachment matter.

**Unmeasured:**
- the humeral origin's footprint (only Gray's 2.5 cm and Mistry 2021's thirds);
- each head's ulnar footprint;
- the footprint's angle about the ulna.

### 2.3 Triceps brachii (three heads)

**Measured** (olecranon). All from R7's rows unless a new source is named; the arithmetic is computed here.

| Quantity | Value | n, sex | Source (read) |
|---|---|---|---|
| Tip to the tendon footprint's start | 14.8; capsule 9.4 ± 1.6 plus bundle 7.6 ± 0.9 = 17.0; capsule height 7.4 plus deep insertion 5.5 = 12.9 | 36, NR (abstract); 10 Japanese, NR (full); 82 (20 M, 21 F donors) (full) | `keener2010`, `yamamoto2026`, `wegmann2022` |
| Superficial (long and lateral heads) insertion height; area | 12.0 ± 1.5; 218 ± 41 mm² | 82 | `wegmann2022` |
| Deep (medial head) insertion height; area | 5.5 ± 1.3; 138 ± 30 mm² (men 148.5 ± 32.7, women 128.1 ± 24.6, so 138.3 with the sexes equal) | 82 | `wegmann2022` |
| Footprint width (crescent); medial and lateral parts | 53.4 (38.2–70.3); 274 and 250 mm² | 22 (6 M 5 F donors) | `kamineni2024` (full) |
| Origins | long head: scapula, 31.2 ± 4.2 wide dorsally; lateral head: a band at the proximal spiral groove 15.4 (11–22) long; medial head: from teres major's insertion to 2.5 cm above the trochlea | 53 (11 M 25 F donors); 20; textbook | `nasu2019` (full), `jenkins2021` (abstract), `gray1918` |
| Peak lever | 23 ± 3 at 44° (31–62°) | 10 | `murray2000` |

**Placement on the mean bones** (constructed). Landmarks: `olecranon_tip` and `coronoid_tip` for the ulnar axis.
- **Long and lateral heads:** a superficial footprint from 13.8 mm (pooled start, n 128) to 26.0 mm from the tip, centre about 20 mm, on the posterior upper surface of the olecranon.
- **Medial head:** deep, between 7.4 and 12.9 mm, centre about 10 mm.
- **Medial and lateral muscular parts:** extend sideways to a total width of about 53 mm.

**Carried against measured.**

| | Atlas | Carried | Measured |
|---|---|---|---|
| Long head insertion from the tip (3D) | 13.8 | 13.6 | about 20 (superficial footprint centre) |
| Lateral head | 15.5 | 16.5 | about 20 |
| Medial head | 12.4 | 11.4 | about 10 (deep footprint centre) |
| Ds, long / lateral / medial | 22.2 / 21.7 / 18.9 | 27.6 / 24.3 / 24.2 | 22.3 (Murray's regression for 23 mm) |
| Straight-line lever at 44° | 18.1 / 16.0 / 14.5 | 25.7 / 21.6 / 22.0 | 23 ± 3 (peak at 44°) |

- On the mean bones the straight lines' levers rise to the measured size; the mean's olecranon is the donors' (stage 3: the atlas's is −3.9 SD). Yet the variant's extension strength falls to 0.82, so the cause again lies in the path (`elbow_back` surfaces), not the attachments (judgement).
- The long and lateral heads' carried point is about 6 mm nearer the tip than the measured tendon footprint.

**Unmeasured:**
- the humeral footprints of the lateral and medial heads (beyond Jenkins's band, abstract);
- the long head's insertion separately from the lateral head.

### 2.4 Brachioradialis

**Measured.**
- **Origin:** Gray's upper two-thirds of the lateral supracondylar ridge.
  - Above the ECRL, whose footprint reaches 45.2 mm proximal to the lateral epicondyle (`bernholt2020`, full, 10 M).
  - The ridge is 68.6 mm long (CI 58.7–78.6) (same).
  - The deltoid tuberosity lies 81.8 ± 14.9 mm from the origin (`park2019`, full, 17 arms, sex NR).
- **Insertion:** from 17 to 32 mm proximal to the radial styloid tip, 11 mm wide (`koh2006`, abstract, 18).

**Placement.**
- **Origin:** along the ridge from about 45 mm above `EL` to its top and the lateral intermuscular septum (judgement from the two sources).
- **The model's origin is a `from_axis` point** at 78.8 mm from the flexion axis, from Murray's regression (carpus round 3). Carried, it reads 70.6 mm proximal to EL, which is inside that span.
- **Insertion:** 17–32 mm from `RS` along the radius.

**Carried against measured.**
- The insertion lies 11.1 mm (3D) from RS against 17–32 mm. It is about 13 mm too distal, which has little effect at the elbow (judgement).
- Straight-line peak: 78.7 mm at 121° on the mean (atlas 78.2 at 115°). Murray measured 77 ± 7 at 108° (100–118°).

**Unmeasured:** the origin's extent in millimetres from the epicondyle; the insertion in full text.

### 2.5 Pronator teres (both heads)

**Measured.**

| Quantity | Value | n, sex | Source |
|---|---|---|---|
| Humeral footprint centre from the medial epicondyle (anterior, proximal, lateral) | 2.4, 9.4, 7.4 (total 12.7, CI 9.8–15.7); area 40.1 mm² (33.3–47.0) | 10 M, 54 y, Romer arm | `frangiamore2018` (full) |
| Humeral origin, from the epicondyle's posterior ridge | starts 4.6, spans 5.7 anteriorly | 6, NR | `dragisic2025` (abstract) |
| Humeral head also from the medial intermuscular septum | 72 %; 70.6 % (28.4 ± 11.4 mm wide) | 50; 68 | `olewnik2018`; Vymazalová 2015 (as `spec.toml` quotes it; not registered) |
| Ulnar head: centre from the sublime tubercle's centre (total) and from the coronoid process (total) | 20.4 (16.8–23.9), 14.5 distal; 29.3 (25.7–32.9) | 10 M | `frangiamore2018` |
| Ulnar head: area; present | 34.3 mm²; 92.3 % (48/52), 86 % (43/50) | 10 M; 52; 50 | `frangiamore2018`; `otoshi2014` (abstract); `olewnik2018` |
| Radial footprint area | 101.0 mm² (75.6–126.5) | 10 M | `frangiamore2018` |
| Peak lever | 17 ± 3 at 100° (94–113°); men 19 ± 1, women 15 ± 2 | 10 | `murray2000`, `murray2002` |

**Placement.**
- **Humeral:** `EM` + 9.4 superior + 2.4 anterior + 7.4 lateral, in section 1's frame. It lands 0.9 mm from the mean humerus.
- **Ulnar:** about 29 mm from the coronoid tip. Frangiamore's elbow angle is not stated, so only the total is usable.
- **Radial:** the middle of the lateral surface (Gray), over about 101 mm²; its position along the radius is unmeasured.

**Carried against measured.**
- **Humeral** (a `from_axis` point: Murray's regression, 16.1 mm from the axis): 7.7 superior, 13.3 anterior and 16.6 lateral, against 9.4, 2.4 and 7.4. That is 11 mm too anterior and 9 mm too lateral.
  - Straight-line peak from the carried point: 15.1 at 83°.
  - From Frangiamore's centre: 17.2 at 118° (Ds 19.8).
  - The measured origin gives the measured size; the peak angle is beyond Murray's 94–113° by 5° with a straight line (no wrap).
- **Ulnar head:** 15.7 mm (3D) from the coronoid tip against about 29. About 13 mm too near the tip, assuming Frangiamore's "coronoid process" point is the tip.
- **Radial insertion:** 113.3 mm from the head's top, 47 % of head-to-distal length. "Middle of the lateral surface"; no measurement to compare.

**Unmeasured:** the radial insertion's position and extent; the ulnar head's footprint in the ulna's own frame.

### 2.6 Supinator

**Measured.**
- **Ulnar origin:**
  - supinator crest 42.2 mm long (CI 35.7–48.8) (`bernholt2020`, 10 M), or 43.6 ± 13.3 mm (`anakwenze2014`, full, 10 clinical CTs, sex NR, 29 y);
  - supinator tubercle 26.8 mm (23.2–30.3) from the radiocapitellar joint line and 27.1 from the ulnohumeral line (`bernholt2020`);
  - tubercle present in 5 of 10, in the crest's distal half, 15.0 ± 2.4 mm from the radial head junction (`anakwenze2014`).
- **Radial insertion:**
  - the superficial and deep layers leave a bare area in 56 %, 36.7 ± 8.1 to 50.2 ± 10.5 mm distal to the radial head (`benes2026`, full, 100 limbs; 32 M 17 F of the 49 known).
  - The insertion's total extent is not measured.
- **Humeral part:** the capsule, annular ligament and supinator arise from the humerus as one sheet 10.7 mm wide (`nimura2014`, abstract).

**Placement.**
- **Ulnar origin:** along the crest from the radial notch's level for about 43 mm, centre about 21 mm along it. The tubercle is about 27 mm distal to the joint line.
- **Radial insertion:** round the lateral and posterior radius from the neck to about 50 mm, with the bare-area gap between the layers.

**Carried against measured.**
- Ulnar origin: 37.4 mm distal to the coronoid tip along the ulna (46.3 in 3D). That is consistent with the crest's middle (judgement; the crest's start is not given against the coronoid).
- Radial: 53.1 mm from the head's top, at the bare area's distal end.
- The model leaves out the humeral part (`spec.toml` note).

**Unmeasured:** every supinator footprint as an area or centre; the humeral part.

### 2.7 Anconeus

**Measured.**
- **Humeral footprint:** area 157.3 mm² (CI 93.5–221.1).
  - Most proximal point from the lateral epicondyle (anterior, proximal, medial): −10.7, −3.0, 22.4.
  - Most distal point: −2.9, −15.8, 14.5.
  - (`bernholt2020`, 10 M, full; the medial CIs look misprinted.)
- **Ulnar footprint:** area 388.6 mm².
  - Most proximal point from the supinator tubercle: −13.2, 17.7 proximal, −12.2 lateral (25.8 in 3D).
  - Most distal point: 41.8 mm in 3D, 40.3 distal (same).
- **Size:** superior border 25.1 ± 3.6 mm; epicondyle to ulna 80.5 ± 10.3 mm; ulnar insertion 73.2 ± 9.4 mm (`park2025-anconeus`, full, 30 elbows of 9 M 6 F, not split).
- **Extent:** lateral epicondyle to olecranon 49.8 ± 5.4 mm; olecranon to the muscle's tip 95.0 ± 9.0 mm (`greco2023`, 8 M).

**Placement.**
- Humeral: Bernholt's midpoint is 9.4 mm distal, 6.8 posterior and 18.4 medial of `EL`. The extreme points land 1.8–1.9 mm from the mean humerus.
- Ulnar: from about the supinator tubercle's level upwards to beside the olecranon, along about 73 mm.

**Carried against measured.**
- Humeral: −0.5 distal, 11.7 posterior and 16.7 medial. That is 9 mm proximal of the measured midpoint.
- Ulnar: 56.3 mm from the olecranon tip (3D), 30.8 mm distal to the coronoid tip. The fan's insertion line is 73 mm, so its middle would lie about 37–45 mm from the tip (judgement); the carried point is about 10–20 mm distal.

**Unmeasured:** the ulnar footprint's centre; the anconeus's deep part on the capsule (`mcgee2026`, no coordinates).

### 2.8 The lateral forearm extensors' humeral origins (ECRL, ECRB, ED, EDM, ECU)

**Measured** (`bernholt2020`, full, 10 male fresh-frozen arms, 42 y, Romer arm, elbow extended and supinated, mean and 95 % CI).

| | Area mm² | Most proximal point (ant, prox, med) | Most distal point (ant, prox, med) |
|---|---|---|---|
| ECRL | 451.2 (363.5–538.8) | −12.9, 45.2, 19.9 | 15.6, −4.2, 2.3 |
| ECRB | 237.2 (191.7–282.6); 20.4 % distal to the radiocapitellar line | 5.5, 0.1, 3.7 | 18.2, −20.7, 0.9 |
| EDC with EDM | 157.6 (113.6–201.6) | −1.4, 4.4, 4.8 | 7.7, −16.4, 0.1 |
| ECU | 32.5 (23.1–41.9) | 1.2, −8.5, 2.3 | 4.1, −13.8, 3.2 |

Other series:
- ECRB bony origin 13 ± 2 × 7 ± 2 mm under the distal supracondylar ridge (`cohen2008`, 20, abstract);
- ECRB 8.3 × 7.6 mm and EDC 5.1 × 7.3 mm (mean ± 2 SE; `kacena-merrell2026`, 6, abstract);
- ECRB purely tendinous, the others tendon and muscle (`nimura2014`, abstract);
- ECU from the posteroinferior epicondyle (`zoner2010`, abstract).

**Placement.**
- Each extreme point at `EL` + its components, in section 1's frame.
- The footprint between them is on the surface; the midpoint stands in for a centroid (constructed; Bernholt prints none).
- The extreme points land 0.5–2.6 mm from the mean humerus. The exceptions are the distal ends of ECRB (9.7 mm) and EDC (6.3 mm), which lie on the capsule as Bernholt describes.

**Carried against measured** (proximal, anterior, lateral from EL; measured = midpoint).

| | Atlas | Carried | Measured midpoint | Carried minus measured |
|---|---|---|---|---|
| ECRL | 24.5, −5.6, −5.4 | 19.9, −6.7, −10.1 | 20.5, 1.3, −11.1 | −0.6, **−8.0**, +1.0 |
| ECRB | 10.3, −6.4, −4.6 | 7.2, −7.5, −6.4 | −10.3, 11.9, −2.3 | **+17.5, −19.4**, −4.1 |
| ED | 1.2, −8.1, −9.0 | −1.5, −9.7, −9.3 | −6.0, 3.1, −2.4 (EDC+EDM) | +4.5, **−12.8**, −6.9 |
| EDM | −6.7, −5.7, −11.9 | −9.2, −6.2, −11.7 | same | −3.2, **−9.3**, −9.3 |
| ECU | −0.5, −9.7, −13.8 | −3.5, −10.2, −14.8 | −11.1, 2.6, −2.7 | **+7.6, −12.8, −12.1** |

The atlas's extensor origins sit on the back of the epicondyle, crowded towards the anconeus. The measured footprints run forward and down onto the epicondyle's anterior face and over the radiocapitellar capsule.
- ECRB's measured footprint runs 18 mm anterior to EL. Its carried point is 7.5 mm posterior.
- The variant fails `three_forearm_extensors_bend_the_elbow_at_a_right_angle` (ECRB at 90°: 14.5 mm). An origin moved 19 mm forward would change that lever's size and sign behaviour. This is not computed here: ECRB's first forearm point is at the wrist.

**Unmeasured:**
- centroids (only extremes and areas);
- EDM separately from EDC;
- any female specimen;
- `kacena-merrell2026`'s full text, which measured ECRL, ECU and anconeus too.

### 2.9 The medial forearm flexors' humeral origins (FCR, PL, FCU, FDS, FPL)

**Measured.**
- **Common flexor footprint** (FCR, FCU, FDS, with PL in the anterior common tendon), from the medial epicondyle: centre 4.4 anterior (CI 2.9–5.9), 1.5 distal (−3.7 to 0.7), 2.6 lateral (1.3–4.0); area 127.9 mm² (89.5–166.3) (`frangiamore2018`, 10 M).
  - Placed on the mean, it lands 0.8 mm from the bone.
- **Common tendon:** ACT and PCT share one humeral footprint of 106.4 ± 28.7 mm² (type I, 18 sides). ACT is 32.8 ± 3.6 mm long; PCT is 37.3 ± 4.3 mm. Separable in 18 of 34; all 7 female sides were type I. (`ikezu2020`, full, 34 sides of 23 donors, 27 M 7 F sides, 81 y.)
- **Order on the epicondyle**, from its posterior ridge, extending anteriorly: FCU 4.2 / 4.8, FCR 4.2 / 7.4, PT 4.6 / 5.7, MCL 10.4 / 5.2 mm (`dragisic2025`, 6, abstract).
- **Ulnar parts:** FDS ulnar 40.7 mm², 6.8 mm distal to the sublime tubercle; FCU ulnar 20.2 mm², 4.2 distal to the joint line (`frangiamore2018`).
- **FPL accessory head (Gantzer's muscle):**
  - prevalence 44.2 % (CI 34.7–54.0), men 41.1 % (256 limbs), women 24.1 % (146), so 32.6 % with the sexes equal (`roy2015`, full);
  - 48 % (44–52; `asghar2022`, full); 62.1 % (`mahakkanukrauh2004`, abstract, 78 M 42 F not split); 68 % (`caetano2015`, 38 M 2 F);
  - origin: medial epicondyle 37–44 %, coronoid 24–26 %, both 8–16 %, FDS 15 % (`asghar2022`, `roy2015`);
  - belly 72.7 ± 12.4 × 4.2 ± 1.7 mm (`roy2015`).

**Carried against measured** (from EM: proximal, anterior, lateral).

| | Atlas | Carried |
|---|---|---|
| FCR | 2.9, 7.5, 8.9 | 3.7, 9.2, 8.8 |
| PL | 1.9, 5.6, 3.3 | 2.5, 6.8, 2.9 |
| FCU (humeral) | −4.1, −2.5, 2.8 | −4.3, −2.3, 3.3 |
| FDS (humero-ulnar) | −6.3, 4.8, 6.4 | −6.0, 7.2, 6.3 |
| Mean of the four | −1.4, 3.9, 5.4 | −1.0, 5.2, 5.3 |
| Measured common centre | | −1.5, 4.4, 2.6 |

- The four carried origins straddle the measured common centre: their mean is within 0.5 mm proximally, 0.8 anteriorly and 2.7 laterally.
- Their order (FCU posterior, then FDS, PL and FCR anterior) agrees with Dragisic's.
- Recommendation: give FCR, PL and FDS the common footprint's anterior part (the ACT), and FCU its posterior part (the PCT) (judgement).
- **FPL:** the model's FPL arises on the radius only (`arm.json`), so it does not cross the elbow.
  - Gantzer's head is present in under half of limbs with the sexes weighted equally (32.6 %), and its usual origin is the medial epicondyle or the coronoid.
  - Leaving it out of the default is consistent with the owner's rule that the default is the measured distribution's average (judgement). It would be a variant.

**Unmeasured:**
- separate FCR, PL, FCU and FDS humeral centres (Dragisic's full text has heights and widths);
- any female humeral footprint;
- Gantzer's head's coordinates.

## 3. Pooled table for a build lane

**Pooling rule** (owner, 2026-11-29; constructed in detail):
- men and women weigh one half each;
- a series that does not report sex forms its own group;
- within a group, series weigh by n;
- groups present are averaged equally.
- Where only one series exists, its value is given. "Sex" gives each row's subjects.

Frames are section 1's. Landmark names are those in `atlas_map.json`. The builder's `landmarks.json` has `olecranon_tip`, the epicondyles and the radial head centre, but not `coronoid_tip`, `radius_head_top_centre`, `radius_distal_centre` or `ulnar_dome_centre`; those come from stage 3's measurement of the bones.

| Muscle, site | Placement on the mean bones | Size | Sex of the subjects | Basis (read) |
|---|---|---|---|---|
| Biceps, insertion centre | 34 mm distal to `radius_head_top_centre`; 144° from RS towards anterior (54° medial of anterior in supination) | 20.7 × 7.0 mm, 140 mm² | 16 M 2 F (distance); NR (angle, size) | `hilgersom2021` (full); `forthman2008`, `hutchinson2008`, `athwal2007`, `cho2011`, `jarrett2012` (abstracts) |
| Biceps, heads on it | long head proximal half (about 71 mm²), short head distal half (about 88 mm²) | | NR; 6 F 1 M 3 NR | `cho2011`, `jarrett2012` (abstracts); `walton2015` (full) |
| Radial tuberosity apex (check of the bone) | 148.6° from RS (pooled by number, n 906) | | NR | `weinberg2016`, `daneshvar2020`, `mazzocca2007`, `forthman2008` (abstracts) |
| Brachialis, ulnar footprint | from 11.1 to 41.2 mm distal to `coronoid_tip`, anterior, centre about 26 | 30.1 × 9.6 mm, 224.5 mm² (3D surface) | 11 M 12 F (length 33.4 with the sexes equal) and NR series (26.9) | `kamineni2015-brachialis`, `cucchi2022` (full); `cage1995`, `ablove2006`, `weber2009` (abstracts) |
| Brachialis, line point | keep about 16 mm distal to the tip (Ds 25.5) | | 10 cadavers (Murray) | `murray2002` regression (constructed use) |
| Triceps long and lateral, olecranon | posterior upper surface, 13.8 to 26.0 mm from `olecranon_tip`, centre about 20 | 218 mm²; height 12.2 | 20 M 21 F donors and NR series | `wegmann2022`, `yamamoto2026` (full); `keener2010` (abstract) |
| Triceps medial, olecranon (deep) | 7.4 to 12.9 mm from the tip, centre about 10 | 138.3 mm² (sexes equal) | 20 M 21 F donors | `wegmann2022` (full) |
| Pronator teres, humeral | `EM` + 9.4 superior, 2.4 anterior, 7.4 lateral | 40.1 mm² | 10 M | `frangiamore2018` (full) |
| Pronator teres, ulnar | about 29 mm from `coronoid_tip`, at the ulnar ridge | 34.3 mm² | 10 M | `frangiamore2018` (full) |
| Pronator teres, radial | middle of the lateral surface (unmeasured position) | 101.0 mm² | 10 M | `frangiamore2018`; `gray1918` |
| Common flexor (FCR, PL, FDS anterior; FCU posterior) | `EM` + 1.5 distal, 4.4 anterior, 2.6 lateral | 127.9 mm² (106.4 by `ikezu2020`) | 10 M; 27 M 7 F sides | `frangiamore2018`, `ikezu2020` (full) |
| ECRL | between `EL` + (45.2 proximal, 12.9 posterior, 19.9 medial) and (4.2 distal, 15.6 anterior, 2.3 medial) | 451.2 mm² | 10 M | `bernholt2020` (full) |
| ECRB | between (0.1 proximal, 5.5 anterior, 3.7 medial) and (20.7 distal, 18.2 anterior, 0.9 medial); the distal 20 % on the capsule | 237.2 mm² | 10 M | `bernholt2020` |
| ED and EDM | between (4.4 proximal, 1.4 posterior, 4.8 medial) and (16.4 distal, 7.7 anterior, 0.1 medial) | 157.6 mm² | 10 M | `bernholt2020` |
| ECU, humeral | between (8.5 distal, 1.2 anterior, 2.3 medial) and (13.8 distal, 4.1 anterior, 3.2 medial) | 32.5 mm² | 10 M | `bernholt2020` |
| Anconeus, humeral | between (3.0 distal, 10.7 posterior, 22.4 medial) and (15.8 distal, 2.9 posterior, 14.5 medial) | 157.3 mm² | 10 M | `bernholt2020` |
| Anconeus, ulnar | from about the supinator tubercle's level upwards to beside the olecranon (proximal point 17.7 above the tubercle) | 388.6 mm²; 73.2 mm long | 10 M; 9 M 6 F | `bernholt2020`, `park2025-anconeus` (full) |
| Supinator, ulnar | along the supinator crest, about 43 mm, from the radial notch's level | crest 42.2–43.6 mm | 10 M; NR | `bernholt2020`, `anakwenze2014` (full) |
| Supinator, radial | neck to about 50 mm distal to the head, layers split by the bare area at 36.7–50.2 mm in 56 % | not measured | 32 M 17 F and 51 NR | `benes2026` (full) |
| Brachioradialis, origin | lateral supracondylar ridge from about 45 mm above `EL` to its top (68.6 mm) and the septum | not measured | 10 M; NR | `bernholt2020`, `park2019` (full); `gray1918` |
| Brachioradialis, insertion | 17 to 32 mm proximal to `RS` | 11 mm wide | NR | `koh2006` (abstract) |
| FPL accessory head | not in the default (32.6 % with the sexes equal); if staged: medial epicondyle (37–44 %) or coronoid (24–26 %) | belly 72.7 × 4.2 mm | 256 M 146 F limbs | `roy2015`, `asghar2022` (full) |
| Biceps origins (scapula) | long head: supraglenoid tubercle and labrum, about 11 o'clock; short head: conjoint tendon centre 3.0 mm from the coracoid apex | about 3 × 11 mm; 48.9 mm² | 11 M 4 F; 5 F 5 M | already in `i_multi_arm_muscle_footprints_r10b.csv` |

A footprint spanning two extreme points lies on the bone's surface between them. A 3-D body binds over it. The line model takes its centre, except where section 2 says otherwise (brachialis).

## 4. What a build lane should do first (judgement, from sections 1–2)

1. **Biceps lever peak (104°):**
   - Compare the variant's `elbow_front` cylinder for `biceps_long` (radius, axis, sense) with the atlas build. Compare the radius `shaft` cylinder "about insertion, passes medial" too.
   - The straight lines say the attachments give 92° on their own. The builder sizes each joint surface from the warped atlas muscle surface's centreline, so the variant's surfaces carry the warp.
   - Then set the insertion at 34 mm and 135–145°. The straight lines then peak at 93–95°, at the window's edge. The forearm here is at −7.6° rotation, Murray's at neutral, so check in Murray's posture before judging.
2. **Lateral extensor origins:** move ECRB, ED, EDM and ECU (and ECRL by 8 mm anteriorly) onto Bernholt's footprints. They then lie 9–19 mm anterior and distal of where they are now. Re-run the variant's `three_forearm_extensors_bend_the_elbow_at_a_right_angle` and the extensor levers.
3. **Pronator teres humeral origin:** consider Frangiamore's centre in place of the `from_axis` point. It gives Murray's size (17.2 against 17 ± 3 mm) with the angle 5° late on a straight line. All 10 of Frangiamore's specimens were men; Murray's men read 19 ± 1 mm and women 15 ± 2.
4. **Triceps:** move the long and lateral heads' point to about 20 mm from the olecranon tip. Check the `elbow_back` surfaces as for the biceps, since the straight lines' levers rise on the mean bones while the variant's extension strength falls.
5. **Landmarks to add to the builder's set:** `coronoid_tip`, `radius_head_top_centre`, `radius_distal_centre`, `ulnar_dome_centre` (from `atlas_map.json`) and the tuberosity apex (rule in `attachments.py`). The sublime tubercle and supinator tubercle are not yet located on the mean ulna. Frangiamore's and Bernholt's ulnar values need them.
6. **Our own data:** MULTIS in vitro has 3 T MRI of the nine donors, and their sex is known. The distal biceps and triceps tendons and the common extensor and flexor origins are visible there. Segmenting their insertions would give per-donor, sexed footprints on the very bones the mean is built from (a proposed lane; nothing done here).

## 5. Sex

- **Split by sex:** the brachialis footprint length (`kamineni2015-brachialis`); the triceps deep insertion area (`wegmann2022`); the FPL head's prevalence (`roy2015`; `asghar2022`'s is called unreliable by its authors); Murray's pronator teres lever (men 19 ± 1, women 15 ± 2).
- **All male:** `bernholt2020`, `frangiamore2018` and `greco2023`. Their values stand for men only. With the sexes weighted equally the female half is missing; this is recorded, not filled.
- **Mixed and not split:** `hilgersom2021`'s controls (16 M 2 F) and `park2025-anconeus` (9 M 6 F).
- **Not reported:** the rest.

## 6. Checks run

- `python3 tools/book/sources.py check`: 2,518 sources ok on the lane's branch, 2,527 after merging the latest `feature/accurate-arm-baseline`.
- The three scripts run as stated (seg-env Python, `-I`). Their outputs are committed in `tools/research/r44a/out/`.
- No cargo, book, lab or proof check was needed: no Rust, chapter, lab or proof file was changed.

## Sources

New in `reference/sources/r44a.toml`:

| Id | Read | Used for |
|---|---|---|
| `hilgersom2021` | full (CC BY 4.0) | the tuberosity's distance from the radial head, in vivo |
| `weinberg2016` | abstract | the tuberosity against the styloid, 600 radii |
| `daneshvar2020` | abstract | the same, 98 CT forearms |
| `roy2015` | full (CC BY 4.0) | Gantzer's head, by sex |
| `asghar2022` | full (CC BY-NC 4.0; facts cited) | Gantzer's head, origins |
| `caetano2015` | full (CC BY-NC; facts cited) | Gantzer's head |
| `mahakkanukrauh2004` | abstract | Gantzer's head |
| `greco2023` | full, through a fetched summary | anconeus extent |

Re-read for values not taken before:
- `frangiamore2018` (R36a's local copy): muscle Tables 3–5.
- `bernholt2020` (R44a helper, Europe PMC): every extensor and the anconeus, Table 2.

Already registered and used: `walton2015`, `ikezu2020`, `anakwenze2014`, `mcgee2026`, `zoner2010`, `bunata2007`, and R7's, R10b's and R13a's sources named in section 2.
