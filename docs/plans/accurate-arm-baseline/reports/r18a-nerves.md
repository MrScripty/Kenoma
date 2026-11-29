# R18a: the nerves of the arm

Research round R18a, collected on 2026-11-18 by the lead and three delegated literature tasks. It covers the branches of the brachial plexus from the axilla to the hand:

- the musculocutaneous, median, ulnar, radial (with the posterior interosseous and superficial radial), axillary, and medial brachial and medial antebrachial cutaneous nerves;
- their courses, fixed points and tunnels;
- nerve mechanics, and how far the nerves slide and stretch with elbow and wrist motion;
- whether nerves matter mechanically in an arm moved by its muscles;
- neurovascular bundles as units in the filler;
- open geometry sources.

It extends earlier reports rather than repeating them:

- R10a section 9: nerve cross-sections, radial-nerve levels, septa.
- R13c: interfaces; `dilley2003`.
- R14f section 2 and the stiffness table: `main2011`, `stouthandel2020`, `barberio2019`, `orozco2021`, `paluch2018`; neurovascular channels as filler.
- R14i: sliding.

Values already held there are cited by id, not copied again. Ids that R14f proposed but the registry does not yet hold (for example `main2011`, `stouthandel2020`) are reused as proposed.

No code, spec, register, book, plan, issue, ledger or registry file was changed, and no cargo was run. Every "computed here" number comes from one of three scripts in `tools/research/r18a/` (`python3 -I`, standard library; see its README):

- `r18a_human_nerves_fetch.py`: 4 files fetched and checked;
- `r18a_human_nerves_atlas.py`: 24 of 24 values match;
- `r18a_arithmetic.py`: 70 of 70 values match.

**Labels**, as in R10a and R17:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract (or a search snippet, marked "snippet") was read. Its numbers are leads, not model inputs.
- `secondary`: read in full in another paper that quotes the original.
- "Computed here": this report's arithmetic, in the scripts above.
- **Derived**: a value no source gives, from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

## Summary

1. **Nerves do not move the arm and barely resist it. They have to follow it, and their strain is a useful output (judgement, quantified).**
   - In normal motion a nerve's tension is a few newtons at most. Examples:
     - The in situ ulnar constraint tension in the forearm is 0.54–4.28 N (`miller2025ulnar`, abstract).
     - The composite law gives 3.8 N at the end of the toe region for a median nerve of 8 mm² (computed here). The **toe region** is the soft first part of a stress–strain curve, where wavy fibres straighten.
   - On a 13–15 mm lever about the elbow (from open annotations, computed here), that is at most about 2.5 % of the 2.34 N·m gravity moment of the forearm and hand.
   - Even an extreme neurodynamic end position in embalmed arms (12.62 N in the ulnar nerve, `manvell2015`, abstract) gives about 7 %.
   - In living people, a **neurodynamic test** (an arm position that stretches a nerve) ends because the person feels symptoms and muscles guard, not because the nerve stops the joint. Range shifts by only about 2° with the other arm's position (`deoliveira2025`, abstract).
   - So nerves can be **kinematic passengers** with a strain readout. A **passenger** is a curve carried by the tissue, with no force back on it.
2. **Nerves slide more than they stretch. In the body most of the length change of the bed is taken up by slack.**
   - The **bed** is the tissue channel the nerve lies in. **Excursion** is the nerve's longitudinal sliding relative to that bed or to bone.
   - **Cadaver excursions at the elbow and wrist:**
     - median nerve 12.3 mm at the elbow over elbow motion and 19.6 mm at the wrist over wrist motion (`wright1996`);
     - ulnar nerve 5.1 mm at the elbow for 10–90° flexion (`wright2001`);
     - radial nerve 8.8 mm (`wright2005`).
     - All three are abstract reads.
   - **In vivo, by ultrasound:** median nerve 3.8 ± 1.2 mm in the distal forearm for 90° to full extension (`tomazin2026`, full), and up to 10.4 mm in the upper arm (`dilley2003`).
   - **A rigid pin-and-wrap estimate** treats the nerve as pinned at both ends and wrapped round the elbow at its measured distance from the axis. That would demand 24.1 mm (median) and 20.9 mm (ulnar) over 90° (computed here). The measured cadaver excursions are only 0.51 and 0.27 of these (computed here).
   - The rest is taken up by straightening of a wavy path (`dilley2007`, `julius2004` full) and by the nerve's elastic stretch.
3. **Strain is concentrated over the joint, and cadaver and living values differ by a factor of 3–5.**
   - **Ulnar nerve at the cubital tunnel,** from extension to full flexion:
     - 9.3 ± 1.0 % (`mihata2025`, full, 7 fresh arms, against excised length);
     - 13.2 % 2 cm above the epicondyle (`nagashima2022`, full);
     - ≥ 15 % (`wright2001`) and 23 % in the groove (`grewal2000`);
     - 28 % in the segment over the joint (`mahan2015`, abstract).
   - **Median nerve in vivo:** about 1 % per joint and about 3 % in full extension of the limb (`dilley2003`, abstract).
   - **Tethering** (the nerve stuck to its bed, as after scarring) moves strain to other segments and raises it by up to 69 % (`vinitpairot2019`, abstract).
4. **Constitutive law (composite; human data thin, shape from animal full reads).**
   - **In situ prestrain:** 0.08 (0.05–0.13). This is the strain the nerve already carries in the body, measured from its slack length.
   - **Toe:** an exponential toe to strain 0.18.
   - **Linear modulus E:** 15 MPa (7.5–35). E is the stretch stiffness.
   - **Failure:** strain 0.35 (0.20–0.59) and stress 4 MPa (1.3–30).
   - **Transverse:** first-order Ogden, μ 12.9 kPa, α 6.5 (`main2011`, now a full read).
   - **Relaxation:** a reduced relaxation function G(t) = 0.55 + 0.15 e^(−t/10 s) + 0.15 e^(−t/150 s) + 0.15 e^(−t/1500 s). It is derived to fit adult rabbit relaxation at 10 min and 1 h (`kwan1992`, full) with piglet time constants (`majmudar2021`, full). G(t) is the fraction of stress left at time t after a sudden stretch.
5. **Thresholds for a strain and pressure readout (mostly animal).** Strains are beyond in situ length.

   | Effect | Strain (beyond in situ) | Pressure | Sources |
   |---|---|---|---|
   | Reversible conduction loss in 1 h | about 6 % | — | `kwan1992` full, `wall1992` |
   | Blood flow about halved | about 8 % | 20–30 mmHg (venular flow, axonal transport) | `clark1992`, `lundborg1973` via `kwan1992`; `rydevik1981`, `dahlin1984` |
   | Near-block within 1 h | about 12 % | — | `kwan1992` full, `wall1992` |
   | Ischaemia | about 15 % | — | `kwan1992` full, `wall1992` |
   | Perineurial rupture | about 25 % | — | `kwan1992` full |
   | Human paraesthesia | — | 30 mmHg | `lundborg1982`, `gelberman1983` |
   | Human conduction block | — | 40–50 mmHg | `lundborg1982`, `gelberman1983` |

   Normal resting carpal tunnel pressure is about 2.5–8 mmHg, rising to about 30 mmHg at 90° of wrist flexion or extension (`gelberman1981`, `weiss1995`, abstracts).
6. **Geometry.**
   - BodyParts3D 4.0 has **no** upper-limb nerve; this was re-checked against its parts lists. The Human Reference Atlas 3-D organs have none either (API listing, 2026-11-18).
   - The one open, Apache-2.0 source is the SPARC/Auckland **AnatomicMaps `human-nerves`** set. It gives textbook-placed start, waypoint and end points for every arm nerve. Its points sit in the atlas's own frame (computed here):
     - a median 6.0 mm from the nearest bone surface;
     - the radial-groove and axillary points within 0.5 mm of the humerus;
     - the median nerve's brachial-artery point 1.5 mm from the artery mesh `FJ2271`.
   - It is coarse: 2–11 points per nerve. Two branch origins are about 25–50 mm too far distal against cadaver series (computed here). The two it gets right are the radial division and the superficial radial split.
   - **Recommendation:** build each nerve as a centreline from these points, corrected by the measured landmarks of section 1. Z-Anatomy (CC BY-SA) is for git-ignored cross-checks only.
7. **Model recommendation.**
   - Represent each nerve as a **tension-only line** (a cable that carries pull but not push). It slides through a chain of **fixed points**: the arcade of Struthers, the cubital tunnel, the FCU heads, the pronator heads, the FDS arch, the carpal tunnel, the spiral groove, the radial tunnel and the quadrangular space.
   - Each fixed point is a **sliding ring tied to the moving tissue**. The line has the composite toe-linear law and its in situ prestrain. Its strain, its excursion at each ring and the area of each tunnel are reported as outputs. It applies no force back to the tissue (it is one-way coupled).
   - The **neurovascular bundles** stay as R14f's compressible channels in the filler, with the nerve line inside.
   - A rod or solid nerve is only needed for compression studies, such as the carpal tunnel or the median nerve under the lacertus.

**Open questions for the owner.**

1. Should nerve strain and tunnel pressure be first-class outputs of the simulation (they need wrist and hand motion and the carpal tunnel, beyond the present elbow)?
2. Is a one-way-coupled nerve (it reads the motion but pushes nothing back) acceptable, given that the force is under 3 % of the gravity moment?
3. Access to the paywalled classics (`wright1996/2001/2005`, `topp2006`, `ma2013nerve`, `wall1992`) would replace most abstract-level excursion values with tables; see "Access needed".

## 1. Anatomy: courses, fixed points, tunnels

The frame of reference for building is the atlas's bones. Distances are from palpable landmarks:

- IEL: the inter-epicondylar line;
- ME / LE: the medial and lateral epicondyles;
- RCJ: the radiocapitellar joint line;
- RS / US: the radial and ulnar styloids.

"Bound" means the nerve moves with that tissue; "sliding" means it glides in loose tissue. Values already in R10a are cited, not repeated:

- the radial nerve's crossings of the humerus (`theeuwes2017`, `dasilva2025rn`, `fleming2004`, `tubbs2009`);
- the ulnar nerve and the medial septum (`won2011`);
- the arcade of Struthers (`patra2026`);
- ulnar entrapment points (`ferremartinez2023`);
- the lacertus pressure (`archambault2023`);
- the PIN and the supinator (`thomas2000`).

### 1.1 Musculocutaneous nerve

- **Origin:** lateral cord.
- **Entry into coracobrachialis:** 51.1 ± 14.4 mm (16.7–71.9) below the coracoid tip (`singh2020mcn`, full; 24 fresh-frozen shoulders, 8 M / 16 F, 64.8 ± 9.3 y; Tables 1–2).
  - That is 16.5 % of the atlas humerus length (computed here).
  - Proximal twigs were present in 70.8 %, the first at 33.5 ± 8.1 mm.
  - Other series give 49–62 mm (snippets), with arm length / 5 as a predictor.
  - **Bound:** pierces the muscle.
- **In the arm:** runs medial to lateral between biceps and brachialis (`zaottini2025`, full, qualitative). This is R13c's sliding plane with about 28 mm of slip in a 100° curl.
  - **Sliding (judgement):** the nerve lies in the loose areolar layer and is held at its motor branches.
- **Lateral antebrachial cutaneous exit:**
  - lateral to the biceps tendon in 100 %;
  - 24.5 ± 7.2 mm from the LE on the IEL;
  - two branches at the joint in 82.1 % (`qawasmi2025lacn`, abstract; 28 fresh arms).
  - It pierces the brachial fascia 3.2 cm above the LE (`rosen1998`, abstract).
  - Distances from the LE at the IEL disagree between studies (24.5–45 mm).

### 1.2 Median nerve

- **Origin:** lateral and medial roots, anterior to the third part of the axillary artery.
- **Arm:** runs with the brachial artery in the medial bicipital groove inside the bundle sheath (section 6).
  - No measured crossing level of nerve and artery was found in open literature; the textbook statement is lateral to medial.
- **Cubital fossa:** under the lacertus fibrosus, medial to the artery.
- **Pronator teres:** between the two heads in about 74 % (Olewnik via `podlasinska2025`, R10b).
  - From the IEL: covered by pronator from 26.5 mm, enters between the heads at 54.2 mm, exits 25.5 mm later (Korean J Anat 2007, snippet; authors unconfirmed).
- **FDS arch (sublimis bridge):**
  - The point of the arch on the nerve is 7.5 cm (6.4–8.2) from the ME.
  - The arch is 3–6 cm wide, fibrous in 64 % and muscular in 22 %.
  - It touches the nerve in every specimen, and in fresh specimens elbow and forearm motion did not change the relation (`caetano2018fds`, full; 50 arms, 21 M / 4 F, 28–77 y).
  - **Bound:** a fixed point.
- **Anterior interosseous nerve origin:** 41.6 mm (24–60) distal to the IEL (`ankolekar2021`, full, 44 formalin limbs) and 5.2 cm (1.5–7.5) (`caetano2018ain`, full, 50 limbs). The range of means is 41–54 mm.
- **Palmar cutaneous branch:** leaves 48.6 ± 18 mm proximal to the wrist crease, from the radial side, along the ulnar edge of the FCR sheath (`contimica2016`, full; 16 fresh-frozen arms). Snippets give 45–50 mm.
- **Carpal tunnel:**
  - Area 134.9 ± 23.6 mm², the same at every level in casts of 10 fresh hands (`pacek2010ct`, full). MRI gives 152 mm² at the hamate and 178 mm² at the pisiform.
  - Area changes with posture at the hamate level: 1.52 cm² neutral, 1.75 cm² at 45° extension, 1.36 cm² at 45° flexion, i.e. −10.5 % in flexion and +15.1 % in extension (`skie1990`, abstract, 14 volunteers; computed here).
  - The nerve moves sideways by 1.93 ± 1.48 mm with a fist and 1.37 ± 1.02 mm with index motion (`vandoesburg2012`, full; 29 healthy, 22–67 y).
  - **Flattening ratio** (width over thickness): 1.76 / 2.00 / 2.36 at the proximal / middle / distal levels in controls (`kotevoglu2005` via `li2023ct`, secondary).
  - **Contact:** the nerve is a fixed point in the tunnel's long direction only through the subsynovial tissue (R14i, `yoshii2009`).

### 1.3 Ulnar nerve

- **Origin:** medial cord. Medial to the brachial artery, it pierces the medial septum in the middle third (`won2011`).
- **Arcade of Struthers:** present in 80 % (`patra2026`).
- **Cubital tunnel:** behind the ME, under the cubital tunnel retinaculum (Osborne's band proximally, the FCU aponeurosis distally).
  - **Retinaculum types** (`odriscoll1991`, snippet; 27 elbows): Ia lax in extension and taut in full flexion (17 of 27); Ib tight before full flexion; II replaced by anconeus epitrochlearis.
  - **Retinaculum length:** +45 % from full extension to full flexion. The proximal nerve elongates and the distal does not (`schuind1995`, abstract).
  - **Tunnel area:** falls 30 / 39 / 41 % at three levels from extension to 135°. Nerve area falls 33 / 50 / 34 %. Intraneural pressure exceeds extraneural at 90–130° (+45 % at 130°) (`gelberman1998`, abstract; 20 cadavers).
  - **In vivo**, extension to 90° (`duan2022`, full; 16 controls, 30 elbows, 60.7 ± 5.5 y): the nerve's area falls from 8.83 ± 3.03 to 7.76 ± 2.45 mm² (−12.1 %, computed here), and its thickness under the ligament from 2.55 to 2.06 mm (−19.2 %).
- **Subluxation over the ME in flexion, normal people:**
  - 16.2 % (`childress1975`, abstract);
  - 26–37 % hypermobile and 7 % dislocating in 400 elbows (`calfee2010`, full);
  - 5.7 % subluxation plus 5.7 % luxation by ultrasound (`vandenberg2013`, abstract).
  - So a model should let the cubital point move forward, not pin it (judgement).
- **Between the FCU heads:** `ferremartinez2023`.
- **Dorsal cutaneous branch:** leaves 5.1 ± 2.0 cm (1.5–8.7) proximal to the distal ulnar articular surface, and becomes subcutaneous 1.7 cm proximal (`root2013`, full; 28 fresh-frozen arms, 14 M / 14 F, 73 y). Other series give 57–87 mm.
- **Guyon's canal:** 4.50 ± 0.51 cm long (men) and 4.00 ± 0.21 cm (women). Bifurcation 2.3–2.6 cm distal to the proximal pisiform (`depukat2017`, full, Table 1; 50 fresh cadavers). Use Table 1; its Table 2 is internally inconsistent.

### 1.4 Radial nerve, posterior interosseous and superficial radial

- **Origin:** posterior cord. The spiral groove lies at 48 % (36–63 %) of humeral length below the greater tuberosity, and the nerve pierces the lateral septum at 38 % above the LE (`cox2010`, abstract; 34 limbs). See R10a for the other levels.
  - **Bound:** in the groove, under the lateral-head origin (R13c).
- **Between brachialis and brachioradialis:** sliding, in R13c's 58 mm slip plane.
- **Division into superficial radial and posterior interosseous nerves:** 5 ± 3 mm (95 % CI 2–8) proximal to the RCJ (`qawasmi2025pin`, full, Table 1; 29 fresh arms).
  - With a capitellum radius of 11.7 mm (R3), that is about 6.7 mm (3.7–9.7) distal to the flexion axis (computed here, derived). Prasartritha 1993's 13 mm puts it 1.3 mm proximal.
- **Radial tunnel:** from the division to the distal edge of the supinator.
  - **Arcade of Frohse:** 22 ± 1 mm (17–28) distal to the RCJ, always proximal to the radial tuberosity (`qawasmi2025pin`, full).
  - **Fibrous edges** (`caetano2020`, abstract; 30 limbs): ECRB edge 60 %, Frohse 73 %, distal supinator edge 23.5 %.
  - The PIN leaves the supinator 3.8 cm below its proximal edge (`thomas2000`).
  - **Bound:** at the Frohse arcade, and between the supinator heads with no bone contact.
- **Superficial radial nerve:** emerges between brachioradialis and ECRL 8.54 ± 1.32 cm (`samarakoon2011`, full, 25 embalmed) and 8.65 cm (`folberg2009`, full, 23 fresh) above the RS. That is 37.6 % of radius length (computed here).
  - It divides 5.57 ± 1.43 cm above the RS (`samarakoon2011`). Its first branch is 4.58 cm (`folberg2009`).
  - **Bound:** it pierces the deep fascia at the emergence.

### 1.5 Axillary, medial brachial and medial antebrachial cutaneous nerves

- **Axillary nerve:** leaves the posterior cord and passes through the quadrangular space (about 22 × 22 × 13 mm, snippet).
  - It runs round the surgical neck 6.0 ± 0.6 cm below the lateral acromion with the arm neutral, 1.5 cm closer in abduction (`gulihar2008`, full; 30 shoulders). Another series gives 5.32 ± 0.60 cm, 17.5 % of humerus length (`ikemoto2015`, full; 22 shoulders; computed here).
  - **Bound:** to the deep surface of the deltoid and the neck. It is the one nerve whose bed changes little with elbow motion.
- **Medial antebrachial cutaneous nerve:** runs with the basilic vein, superficial to the deep fascia at mid-arm (`zaottini2025`, full). It divides 8.40 ± 2.42 cm above the IEL (`kim2022macn`, full; 44 arms by ultrasound).
  - No primary measurement of where it pierces the fascia was found.
- **Medial brachial cutaneous nerve:** no quantitative data found.
- **Elbow cutaneous nerves:** the lateral antebrachial cutaneous nerve crosses the central-lateral quarter of the IEL, and the medial one the most medial quarter (`langenberg2023`, abstract; 10 fresh arms).

## 2. Geometry sources

| Source | Arm nerves? | Licence | Verdict |
|---|---|---|---|
| BodyParts3D 4.0 (`bodyparts3d-licence`) | none. Re-checked this round: `isa_parts_list_e.txt` and both element-parts lists name only cranial nerves | CC BY 4.0 | no nerve geometry; bones, vessels and muscles only |
| AnatomicMaps `human-nerves` (`anatomicmaps2024`) | start, waypoint and end points for C5–T1 roots, trunks, divisions and cords, and every arm nerve and branch named in this report (both sides): median 11 points, radial 8, ulnar 5, others 2–4 | Apache-2.0 (LICENSE at commit `4e64bd1b`) | **usable, commit outputs**. Fetched and hashed by `r18a_human_nerves_fetch.py` |
| Human Reference Atlas 3-D reference organs | none (vasculature, skin, spinal cord only; API list 2026-11-18) | CC BY 4.0 | not usable for nerves |
| SPARC/Auckland whole-body scaffold, Physiome exposure b03 (`nerve_centerlines.exf`) | nerve centrelines on a BodyParts3D 4.3i body; probably built from the same annotations | licence not stated on the page | lead; check before use |
| Z-Anatomy (`zanatomy-github`) | its app ships descriptions of the brachial plexus, axillary, median, ulnar, radial and musculocutaneous nerves and their branches. Meshes are in the Blender file (not opened) | CC BY-SA 4.0 | git-ignored visual cross-check only |
| IT'IS ViP (`itis-vip`) | median, ulnar, radial, axillary, plexus | proprietary | no |
| Visible Human sections (`nlm-vhp-terms`, `hohne2025sio`) | nerves visible in the cryosections, not labelled separately | NLM terms / CC BY 4.0 labels | possible tracing source later; large job |
| Chinese Visible Human brachial plexus model (2012) | plexus to the cords | not open | no |
| Peshin carpal tunnel CAD (`peshin2023data`) | median nerve in the tunnel, subsynovial tissue, 9 tendons | CC BY 4.0 | **usable** for a carpal tunnel sub-model |
| R18b's BodyParts3D vessels (`FJ2268` axillary, `FJ2271` brachial, `FJ2294` radial, `FJ2310` ulnar arteries) | no nerves, but they carry the nerves' companions | CC BY 4.0 | use as guides for the median and ulnar paths in the arm |

### 2.1 What the annotations are

`nerve_point_annotations.json` (2,980 annotations) holds MultiPoint features with names such as "Point on right ulnar nerve in relation to medial epicondyle of humerus (waypoint)". Each was placed by hand on a 3-D body, from the references in `M2.6_3D_whole-body.csv` (Gray's Anatomy, Last's Anatomy, Netter plates). They are textbook-placed, not segmented from any subject. As facts in an Apache-2.0 file they can be used and committed with attribution.

### 2.2 Do they sit in our atlas's frame? (computed here, `r18a_human_nerves_atlas.py`)

- **Distance to bone.** Of the 39 right-arm points, the median distance to the nearest atlas bone surface is 6.0 mm. 3 points lie up to 0.3 mm inside a bone: the AIN origin and the ulnar elbow point in the humerus, the SRN split in the radius.
- **Radial and axillary points.** The radial-groove, lateral-humerus and axillary-neck points lie 0.0–0.5 mm from the humerus.
- **Median nerve and artery.** The median nerve's "brachial artery" point is 1.5 mm from the brachial artery mesh `FJ2271`.
- **Ulnar elbow point.** It is 4.6 mm from the midpoint of the medial epicondyle and the olecranon tip, which is where the cubital groove is.
- **Conclusion.** The points are in the BodyParts3D 4.x frame and on the same body as our atlas, to within a few millimetres. No registration is needed.

### 2.3 Where they are coarse (computed here)

| Landmark | Annotation | Measured | Difference |
|---|---|---|---|
| Radial "lateral humerus" point above the LE | 72.6 mm (z) | crossing lateral to anterior 66.3 ± 19.6 mm above the ME (`theeuwes2017`); 6.7 ± 0.8 cm (`dasilva2025rn`) | agrees |
| Radial division vs the elbow axis | 5.4 mm distal | 6.7 mm distal (derived, 1.4) | 1.3 mm, agrees |
| SRN split above the mid-styloid point | 48.6 mm | 55.7 ± 14.3 mm above the RS (`samarakoon2011`) | 7.1 mm, agrees |
| Dorsal ulnar branch origin above the mid-styloid point | 26.8 mm | 51 ± 20 mm above the articular surface (`root2013`) | 24.2 mm too distal; probably the fascial exit (1.7 cm) |
| Median palmar branch origin | 0.5 mm distal to the mid-styloid point | 48.6 ± 18 mm above the crease (`contimica2016`) | 49.1 mm too distal; probably where the branch reaches the skin |
| AIN origin vs the elbow axis | 5.5 mm distal | 41–54 mm below the IEL (1.2) | about 35–50 mm too proximal; it sits at the pronator's humeral head rather than where the AIN leaves the nerve |

The polyline lengths through the points, ordered by height, are: median 551.8 mm (11 points), ulnar 513.8 mm (5), radial to the division 300.9 mm (8).

### 2.4 Build recipe

1. Take the annotation points as anchors.
2. Correct the AIN, palmar and dorsal-ulnar origins to section 1.
3. Add the measured fixed points: the Struthers arcade, the cubital tunnel entry and exit, the pronator heads, the FDS arch, the Frohse arcade, the supinator exit and the carpal tunnel.
4. Snap the median and ulnar arm segments to a 3–8 mm offset from the brachial artery (R10a: median nerve 7.6 mm from the median cubital vein, at the artery's depth).
5. Fit a centripetal Catmull-Rom spline (a smooth curve through the points that does not overshoot) and project out of the bones and muscles.
6. Sweep the R10a/`fisse2021` cross-sections along it.

The spline and projection are a geometry-builder task, not done here.

## 3. Mechanics

### 3.1 Longitudinal tension

| Source | Tissue, n, donor | Numbers | Depth |
|---|---|---|---|
| `stouthandel2020` | median at the wrist, 9 paired fresh / Thiel, 78 ± 17 y | E 9.20 ± 1.20 MPa fresh, 7.45 ± 3.40 MPa Thiel | secondary (`orozco2021`, R14f) |
| `kerns2019` | human tibial and peroneal, fresh cadaver | E 9.50 / 10.41 MPa, maximum stress 3.91 / 3.88 MPa; stiffness 4.39 / 3.81 N/mm | secondary (`doman2021`) / abstract |
| `perruisseaucarrier2024` | 8 cadaveric plexi, 47 segments, cyclic | E: roots 8.65, trunks 8.82, cords 22.44, peripheral nerves 26.43 MPa | abstract |
| `singh2025nerve` | infant sural, n 12, 4–6 months, fresh | E 32.09 ± 6.10 MPa (SEM; SD about 21, computed here); failure 10.45 MPa at 36.9 % | full, CC BY |
| `sunderland1961` | human trunks | strength 4.9–30.4 MPa; "elastic limit" 8–20 %; failure about 30 % | secondary (`kwan1992`) |
| `orozco2021` (Zapałowicz 2000) | 11 adult plexi | 388.5 N, 2.6 MPa, 38.6 % (19.6–58.8) | secondary (R14f) |
| `kwan1992` | rabbit tibial, n 9 | in situ strain 11.0 ± 1.5 %, in situ stress 0.05 ± 0.03 MPa; toe to about 15–20 %; failure 11.7 ± 0.7 MPa at 38.5 ± 2.0 %; the perineurium carries the load | full |
| `borschel2003` | rat sciatic | E 0.576 MPa, failure strain 0.48 | abstract (shows how much method matters) |

**Hyperelastic forms with published parameters** (all animal; no human longitudinal hyperelastic fit was found):

- **Yeoh-2** (`vasas2024`, full, CC BY; 7 rat sciatic nerves): W = α(I₁−3) + β(I₁−3)², with α 0.183 MPa and β 1.88 MPa. This gives E₀ = 1.10 MPa, and T = 0.063 / 0.174 / 0.376 / 0.709 MPa at stretch 1.05 / 1.10 / 1.15 / 1.20 (computed here). It is valid to λ 1.175.
- **Yeoh-3** (`giannessi2017`, full, CC BY): rabbit c₁ = c₂ = 0.2 MPa, c₃ = 43.7 MPa, giving 0.19 / 2.10 / 13.1 MPa at 1.10 / 1.20 / 1.30 (computed here). This is consistent with Kwan's failure at about 11.7 MPa near 38 %. The pig fit is toe-only (0.0067 MPa at 1.08).

**Composite toe-linear law (derived).**

- σ = A(e^(Bε) − 1) up to ε* = 0.18, then linear with slope E_lin. Strain ε is measured from slack length.
- A and B are fixed by σ(0.11) = 0.05 MPa (Kwan's in situ point) and by a slope at ε* equal to E_lin.
- For E_lin 15 MPa: A = 1.583 kPa, B = 31.67, and σ(ε*) = 0.47 MPa. For E_lin 25 MPa: A = 0.872 kPa, B = 36.96 (computed here).
- **Check against rabbit:** with E_lin 36 MPa and ε* 0.20 the curve reaches 7.7 MPa at 38.5 %, below the measured 11.7 MPa (computed here). So the rabbit's linear modulus is nearer 50 MPa, and the human 9–26 MPa values are lower than the rabbit's.

### 3.2 Viscoelasticity and rate

| Source | Species, n | Numbers | Depth |
|---|---|---|---|
| `kwan1992` (= `wall1991` data) | rabbit tibial, n 8, held 1 h at 6 / 9 / 12 % beyond in situ | peak 0.86 / 2.17 / 3.14 N; 64–74 % left at 10 min, 52–67 % at 1 h; less relaxation at higher strain | full |
| `majmudar2021` | neonatal piglet plexus (57) and tibial (27), 10 and 20 %, 90 or 300 s | two-term reduced relaxation, e.g. plexus at 10 %: G = 0.29 + 0.18e^(−t/8.85) + 0.47e^(−t/112.62). G(90 s) / G(300 s) = 0.50–0.68 / 0.32–0.44 across the four fits (computed here) | full (NSF manuscript) |
| `singh2018plexus` | neonatal piglet, 114 plexus and 22 tibial | E rises 1.84× (whole plexus) to 3.3× (terminal segments) from 0.01 to 10 mm/s (computed here); failure strain unchanged | full, CC BY |
| `kendall1979`, `driscoll2002`, `clark1992` | rat, in vivo | most relaxation within 20 min; 37–42 % in 1 h | abstract |

**Proposed relaxation (derived).**

- G(t) = 0.55 + 0.15e^(−t/10 s) + 0.15e^(−t/150 s) + 0.15e^(−t/1500 s).
- This gives G(600 s) = 0.653 and G(3600 s) = 0.564, inside the adult rabbit bands (computed here).
- Piglet tissue relaxes much more and is the wrong age to use directly.
- Over the seconds of an arm motion, only the 10 s and 150 s terms act. The nerve is then about 1.3–1.5× stiffer when loaded quickly than at equilibrium, which is unimportant for a passenger line (judgement).

### 3.3 Transverse properties, layers and prestrain

- **Transverse.** `main2011` (full this round, NIH manuscript): 10 fresh-frozen forearms, 30–65 y, 5 M / 5 F, under 5 N axial preload. First-order Ogden μ = 12.9 ± 4.8 kPa (6.4–23.8), α = 6.5 ± 4.9 (1.7–15.2).
  - Rabbit sciatic in situ: E 66.9 ± 8.0 kPa (`ju2006`, abstract).
  - Human shear modulus 12–19 kPa in vitro and 54 kPa in vivo (ulnar) (`ma2013nerve` via `doman2021`, secondary).
  - So the nerve is about 150–700 times stiffer along its length than across it (derived range).
- **Layers.** The perineurium carries the tension (`kwan1992` full). Joint segments are more compliant: in the rat median nerve, joint to non-joint stiffness is 0.5 ± 0.07 (`phillips2004`, abstract).
- **Prestrain.** Rabbit 11.0 ± 1.5 % (`kwan1992`, full). Fresh rat nerve retracts 12.7 % when cut, but only 5.3 % 60 min after death (`georgeu2005`, abstract), so cadaver reference lengths underestimate living prestrain.
  - No direct human value exists. The human ulnar nerve against its excised length runs from −4.6 % in extension to +4.7 % at 90° (`mihata2025`, full). That fits a small or zero prestrain in extension at that site.
  - The composite takes 0.08 (0.05–0.13) at neutral, varying by site and posture **(judgement)**.

### 3.4 Composite parameter set (human upper-limb nerve)

| Quantity | Default | Range | Basis |
|---|---|---|---|
| In situ prestrain at neutral | 0.08 | 0.05–0.13 (ulnar at the elbow −0.05 to +0.05 with angle) | `kwan1992`, `georgeu2005`, `mihata2025` |
| Toe end ε* | 0.18 | 0.15–0.20 | `kwan1992` |
| E_lin | 15 MPa | 7.5–35 | human values above |
| Failure strain / stress | 0.35 / 4 MPa | 0.20–0.59 / 1.3–30 | above |
| Transverse | Ogden μ 12.9 kPa, α 6.5 | μ 6.4–23.8 kPa | `main2011` |
| Relaxation | G(t) above | g∞ 0.3–0.67 | derived |
| Rate factor on E_lin | 1 (quasi-static) | 1.8–3.3 at about 10 mm/s | `singh2018plexus` |
| Density | 1000 kg/m³ (assumption, as R14f) | — | — |

## 4. Excursion and strain during motion (validation data)

### 4.1 Median nerve

| Source | Site | Motion | Excursion (mm) | Strain change | Subjects | Depth |
|---|---|---|---|---|---|---|
| `wright1996` | wrist | wrist 60° extension → 65° flexion | 19.6 (9.2 + 10.4) | not measurable (wrinkles) | 10 arms, 5 fresh-frozen | abstract |
| `wright1996` | wrist | fingers | 9.7 | 19.0 % | same | abstract |
| `wright1996` | elbow | elbow motion | 12.3 (in flexion) | not measurable | same | abstract |
| `wright1996` | elbow | wrist / fingers / shoulder | 5.6 / 3.4 / 9.1 | 14.8 / 10.3 / 13.3 % | same | abstract |
| `tomazin2026` | distal forearm | passive elbow 90° → full extension | 3.8 ± 1.2 (3.6 relative to deep tissue) | — | 20 healthy, 13 F, 31.9 y, bilateral, speckle tracking | full |
| `dilley2003` | upper arm | 90° elbow extension | up to 10.4 | +1.0–1.1 % per joint; 2.5–3.0 % total | living | abstract |
| `julius2004` | forearm / upper arm | shoulder protraction (38.3 mm) | 3.5 / 5.9 proximal | +0.7 % | 14 healthy, 25–38 y | full, CC BY |
| `coppieters2009` | upper arm | slider / tensioner exercises | 10.2 / 1.8 | — | 15 healthy | abstract |
| `byl2002` | carpal tunnel | ULNT1 | — | 7.6 % maximum, +3.5 % of it at elbow extension | 4 fresh cadavers | abstract |

### 4.2 Ulnar nerve

| Source | Site | Motion | Excursion (mm) | Strain | Subjects | Depth |
|---|---|---|---|---|---|---|
| `wright2001` | elbow | elbow 10° → 90° | 5.1 | ≥ 15 % | 10 arms, 5 fresh-frozen | abstract |
| `wright2001` | wrist | wrist 60° extension → 65° flexion | 13.6 | ≥ 15 % with extension and radial deviation | same | abstract |
| `mihata2025` | Struthers to cubital tunnel entry, 6 segments of about 1 cm | extension → 90° (shoulder 60° abduction, 40 N muscle loads) | segment length 57.3 → 62.8 | −4.6 → +4.7 % against excised length; change 9.3 ± 1.0 %; distal segment 14.1 % | 7 fresh-frozen, 2 F / 5 M, 66 y (± SEM) | full, CC BY-NC (numbers only) |
| `mihata2025` | same | wrist flexion → extension at 90° | 0.4–5.4 by segment | +2.8 % | same | full |
| `nagashima2022` | 2 cm above the ME | elbow 0° → 125° in ULNT3 | — | +13.2 %; varus 30°: 6.3 % | 6 fresh-frozen, 77 y | full, CC BY |
| `novak2012` | at the ME / 3 cm / 14 cm proximal | extension → full flexion | 0 / 7 ± 3 / 2 ± 2 | proximal slack taken up | 11 fresh | abstract |
| `toby1998` | 5 sites | to maximum flexion | — | 0–14 %, peak behind the ME | 20 unembalmed | abstract |
| `grewal2000`, `mahan2015` | groove / joint segment | flexion | 14 / 11.6 | 23 % / 28 ± 1 % | cadavers | abstract |
| `ochi2013` | elbow, in surgery | elbow flexion test | — | 18.9 ± 12.1 % (patients) | 20 patients | abstract |

The mihata2025 numbers check out: an excised length of 60.1 mm and a strain of 4.6 % at 90° from the means; the paper prints 4.7 % as a mean of ratios (computed here).

### 4.3 Radial, PIN, plexus, axillary, musculocutaneous

- **Radial nerve** (`wright2005`, abstract; 10 arms):
  - 8.8 mm and 28 % strain at the elbow for 10–90° flexion;
  - 4.3 mm at the wrist with deviation;
  - 14.2 mm combined at the elbow.
- **PIN** (`sangkamard2025`, abstract): retraction strain 3.9–4.5 %. This is surgical, not motion.
- **No excursion data** were found for the superficial radial nerve.
- **Plexus** (`vasilevskis2011`, abstract): strain 3–23 % over 0–180° abduction, and bundle pressure 13.6 / 53.7 / 73.4 / 89.0 mmHg at 90 / 120 / 150 / 180°.
- **Cords** (`kam2018`, abstract): 10 % strain corresponds to 15 N in the lateral cord, an effective EA of 150 N (computed here).
- **Musculocutaneous and axillary nerves:** no motion data. Only surgical lengthening values exist (`serranomateo2022`, abstract).

### 4.4 What the numbers mean for a model (judgement)

- **Wrinkling and bowing.** Nerves wrinkle in flexion (`wright1996`) and bow by about 0.5 mm over 26 mm before they move (`julius2004`: a delay of 23.7 % of the motion range).
  - So a model's nerve must be allowed to go slack. It must not resist compression, which means tension-only.
- **Sliders and tensioners.** A slider is a combined motion that lengthens the bed at one joint while shortening it at the next. Sliders give large excursion at little strain, and tensioners the reverse (`coppieters2008`).
  - Excursion and strain at each fixed point, over each joint, are therefore the two validation channels.
- **Cadaver against living.** Cadaver strains (Wright 10–19 %) are 3–5 times living ultrasound strains (Dilley about 3 %).
  - The model should be checked against both, labelled. The living values are the target for an intact arm.

## 5. Do nerves matter mechanically?

**Force bound (computed here, `r18a_arithmetic.py`):**

- **The arm's load.** Gravity moment of forearm and hand about the elbow with the forearm horizontal: 2.34 N·m (`models/arm/arm.json`, de Leva masses).
- **Lever arms** (distance of the annotated nerve point from the flexion axis):
  - median nerve at the pronator point: 15.3 mm, 12.2 mm of it anterior, so the nerve stretches in extension;
  - ulnar nerve behind the ME: 13.3 mm, 7.1 mm posterior, so it stretches in flexion.
- **Moments, against the 2.34 N·m:**

  | Load case | Force | Moment | Share of gravity moment |
  |---|---|---|---|
  | Median nerve at the end of the toe, composite law, 8 mm² | 3.8 N | 0.058 N·m | 2.5 % |
  | In situ ulnar constraint tension, upper value (`miller2025ulnar`) | 4.28 N | — | 2.4 % |
  | Extreme ULNT3 with horizontal abduction (`manvell2015`, embalmed) | 12.62 N | 0.168 N·m | 7.2 % |

- **Where the arm normally works.** The nerves stay in or below the toe, since living strains are about 3 % (`dilley2003`). There the force is nearer the in situ 0.4 N, and the moment is a fraction of a percent.
- **In vivo end range.** In living people the end of a nerve-tensioning position is set by symptoms and protective muscle activity (`deoliveira2025`, `bordachar2023`, abstracts). Median nerve stiffness by shear-wave rises by 53.7 % from neutral to ULNT1 with neck flexion (`lin2022swe`, abstract, CC BY), but the joint is not stopped by the nerve.
- **Coupling to neighbouring tissue.** A nerve stretch raises FCU tendon stiffness slightly (effect size d 0.49), through the neurovascular tract (`alvarezgonzalez2024`, abstract). In rat, at most 7.7 % of tendon force passes through the neurovascular and connective tracts (`bernabei2016`, R10a). Both effects are second order.

**Verdict (judgement).**

- For motion driven by muscles, nerves are passengers. They neither load the joints nor restrain range in a way the simulation must reproduce.
- What matters is:
  1. their **space**: about 0.9 cm² at mid-arm for the medial bundle (R10a), a channel 10.7 mm across if circular (computed here);
  2. their **path kinematics**: excursion and strain as outputs;
  3. **pressure in tunnels**: cubital and carpal, as outputs.
- **Simpler representations, justified:**
  - The **axillary nerve** can be a fixed curve on the humerus. Its bed barely changes with elbow motion, and its shoulder behaviour belongs to the shoulder round.
  - The **cutaneous nerves** (medial brachial, medial and lateral antebrachial, posterior cutaneous) can be omitted mechanically, kept only as surgical-landmark curves in the fat. They are under 2 mm across and lie superficial to the fascia, where they cannot affect the muscles.
  - The **musculocutaneous nerve** can be a passenger in the biceps–brachialis plane. It has no tunnel after coracobrachialis.

## 6. Neurovascular bundles as units in the filler

- **Sheath.** The axillary sheath continues as the medial bicipital neurovascular sheath around the brachial artery, its veins and the median nerve. The ulnar nerve leaves it at the medial septum (`won2011`).
  - Around each nerve is the **paraneurium** (also called mesoneurium or adventitia): loose areolar tissue that lets the nerve glide on its bed (`millesi1990`, `millesi1995`, abstracts).
  - No histological thickness or friction measurement was found **(failure)**.
- **Moving as a unit.** No study measured artery and median nerve motion together.
  - The median nerve lies 7.6 mm from the median cubital vein, at the artery's depth in 16 of 20 arms (R10a, `mukai2020`). The annotation point is 1.5 mm from the brachial artery surface (computed here).
  - **(judgement)** The bundle moves as one unit in the transverse plane. The nerve slides along its axis inside the sheath, since nerve excursion (10–12 mm) is not matched by any reported arterial excursion.
- **Stiffness of the tract.** Neurovascular tract stiffness in rat is 0.02–0.06 N/mm (`bernabei2016`). That is compliant beside 0.14–0.24 N/mm for the intermuscular connective tissue (R10a).
- **Bound points.**
  - The radial nerve in the spiral groove is bound under the lateral-head origin with the profunda vessels.
  - The ulnar nerve is bound at the cubital retinaculum and between the FCU heads.
  - The median nerve is bound at the FDS arch, which elbow and forearm motion do not change (`caetano2018fds`).
- **Representation.**
  - Keep R14f's **neurovascular channel** (label 9): a compressible soft solid in the filler, one per bundle.
  - Run the nerve line (section 8) along its centre. The line slides axially and moves with the channel transversely.
  - Tie the channel to the septum where the sources say it is bound: the medial septum for the ulnar nerve from the middle third distally, and the lateral septum crossing for the radial nerve.
  - Elsewhere leave the channel sliding in the filler as R14f proposes.

## 7. Validation targets

| Target | Value | Motion | Source (depth) |
|---|---|---|---|
| Median excursion, distal forearm, living | 3.8 ± 1.2 mm | elbow 90° → 0° | `tomazin2026` (full) |
| Median excursion, upper arm, living | ≤ 10.4 mm; strain +1 % per joint, about 3 % total | elbow extension; full limb extension | `dilley2003` (abstract) |
| Median proximal excursion, protraction | upper arm 5.9, forearm 3.5 mm; +0.7 % | shoulder protraction 38 mm | `julius2004` (full) |
| Ulnar cubital-segment lengthening | 5.5 mm (57.3 → 62.8); strain change 9.3 % | extension → 90° | `mihata2025` (full) |
| Ulnar strain 2 cm above the ME | +13.2 % | 0° → 125° | `nagashima2022` (full) |
| Ulnar point at the ME | moves with the forearm, about 0 mm; 7 mm 3 cm proximal | extension → flexion | `novak2012` (abstract) |
| Ulnar CSA and thickness under the ligament | −12.1 % and −19.2 % | extension → 90° | `duan2022` (full) |
| Cubital tunnel area | −30 to −41 % | extension → 135° | `gelberman1998` (abstract) |
| Carpal tunnel area at the hamate | −10.5 % flexion, +15.1 % extension | 45° wrist | `skie1990` (abstract) |
| Median transverse motion in the tunnel | 1.93 ± 1.48 mm | fist | `vandoesburg2012` (full) |
| Carpal tunnel pressure | 2.5 → 30–31 mmHg | neutral → 90° flexion or extension | `gelberman1981` (abstract) |
| Nerve tension at end range | ulnar 8.71–12.62 N | ULNT3 variants | `manvell2015` (abstract) |

## 8. Proposed model representation and build steps

1. **Nerve line.** One per nerve: musculocutaneous, median with AIN, ulnar, radial with PIN and SRN, and axillary.
   - It is a polyline with a tension-only toe-linear law (section 3.4).
   - Its rest length is set so that the strain at the reference pose equals the in situ prestrain.
   - The line passes through fixed points (section 1). Each is a **sliding ring** (the nerve may slide through it, with zero or Coulomb friction) or a **tie**.
   - It is **one-way coupled**: it reads ring positions from the tissue and bones and returns no force, as justified in section 5.
   - Outputs: strain per segment, excursion at each ring, and margin to the thresholds of the summary, point 5.
2. **Rings.** Each ring is an embedded point in the hex mesh, or on a bone, like the muscle via-points.
   - Cubital tunnel: the ME–olecranon midpoint on the humerus, with a forward escape allowed by a flag. About 16–37 % of normal people sublux.
   - Struthers: about 8 cm above the ME on the medial septum.
   - Pronator, FDS arch, Frohse arcade and supinator exit: at the distances of section 1 on the radius or ulna.
   - Carpal tunnel and Guyon's canal: on the hand body.
   - Spiral groove: on the humerus.
   - Quadrangular space: humerus and scapula.
3. **Neurovascular channels.** R14f label 9, with the nerve line at its centre. They are built from R18b's artery meshes, offset by 3–8 mm for the nerve.
4. **Tunnel areas as outputs.** For the cubital and carpal tunnels, compute the cross-section enclosed by the ring's neighbouring bone and tissue surfaces. These compare with section 7.
5. **Later, optional:** a solid median nerve in the Peshin carpal tunnel CAD (`peshin2023data`), with Main's Ogden law and contact, for pressure. It is two-way coupled only there.

Build steps:

1. Fetch the annotations (script in this round).
2. Write a builder that turns them plus the section 1 corrections into `models/arm/nerves.json`: rings, ties, rest lengths, cross-sections and sources.
3. Add the line and ring types to the tissue simulation as post-processed passengers. This needs no change to the solve.
4. Run the seated-elbow flexion and compare with `mihata2025`, `novak2012`, `tomazin2026` and `nagashima2022`.
5. Extend to the wrist when the wrist and hand are simulated.

## 9. Proposed CSV rows

Proposed file `reference/measurements/k_multi_nerves_r18a.csv`, with the columns of `k_multi_neurovascular_r10a.csv`. These are examples; the lead extends them from sections 1–4.

```
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"ulnar nerve cubital segment length, elbow extension","ulnar nerve, human, cadaveric fresh-frozen",57.3,mm,0.5,SEM,7,"2 F 5 M, 66.4 y; shoulder 60 deg scapular abduction; 40 N muscle loads; forearm supinated, wrist extended; 3-D digitiser",Table 3,full,"six ~1 cm segments, arcade of Struthers to cubital tunnel entrance",mihata2025
"ulnar nerve cubital segment length, 90 deg elbow flexion","ulnar nerve, human, cadaveric fresh-frozen",62.8,mm,0.7,SEM,7,as above,Table 3,full,,mihata2025
"ulnar nerve strain change, extension to 90 deg flexion","ulnar nerve, human, cadaveric fresh-frozen",9.3,%,1.0,SEM,7,as above,Table 5,full,"against excised length: -4.6 % ext, +4.7 % at 90 deg",mihata2025
"ulnar nerve strain 2 cm above medial epicondyle, elbow 0 to 125 deg","ulnar nerve, human, cadaveric fresh-frozen",13.2,%,,,6,"5 M 1 F, mean 77 y (61-95); ULNT3 position; coil strain gauge 15 mm",Results,full,control (no valgus/varus),nagashima2022
"median nerve longitudinal excursion, distal forearm, elbow 90 deg to full extension","median nerve, human, living",3.8,mm,1.2,SD,20,"13 F 7 M, 31.9 y; bilateral; ultrasound speckle tracking",Abstract; Results,full,3.6 +/- 1.2 mm relative to deep tissue,tomazin2026
"median nerve transverse displacement at wrist crease, fist","median nerve, human, living",1.93,mm,1.48,SD,29,"15 F 14 M, 35.5 y (22-67); ultrasound",Table 1,full,,vandoesburg2012
"ulnar nerve cross-sectional area at cubital tunnel, elbow extension","ulnar nerve, human, living",8.83,mm2,3.03,SD,30,"16 controls (7 F 9 M), 60.7 y, 30 elbows; ultrasound",Results,full,7.76 +/- 2.45 at 90 deg,duan2022
"radial nerve division proximal to radiocapitellar joint","radial nerve, human, cadaveric fresh",5,mm,3,SD,29,fresh arms; elbow position per paper,Table 1,full,95 % CI 2-8,qawasmi2025pin
"arcade of Frohse distal to radiocapitellar joint","radial nerve PIN, human, cadaveric fresh",22,mm,1,SD,29,as above,Table 1,full,range 17-28,qawasmi2025pin
"superficial radial nerve emergence above radial styloid","superficial radial nerve, human, cadaveric embalmed",85.4,mm,13.2,SD,25,Sri Lankan forearms,Results,full,range 51-111,samarakoon2011
"dorsal cutaneous ulnar branch origin proximal to distal ulnar articular surface","ulnar nerve, human, cadaveric fresh-frozen",51,mm,20,SD,28,"14 M 14 F, 73 y (52-92)",Results,full,range 15-87,root2013
"median palmar cutaneous branch origin proximal to wrist crease","median nerve, human, cadaveric fresh-frozen",48.6,mm,18,SD,16,fresh-frozen arms,Results; Table 1,full,,contimica2016
"anterior interosseous nerve origin distal to inter-epicondylar line","median nerve, human, cadaveric formalin",41.6,mm,,,44,"18 M 4 F",Results,full,range 24-60,ankolekar2021
"musculocutaneous nerve entry into coracobrachialis below coracoid tip","musculocutaneous nerve, human, cadaveric fresh-frozen",51.1,mm,14.4,SD,24,"8 M 16 F, 64.8 y",Table 1,full,range 16.7-71.9,singh2020mcn
"axillary nerve below lateral acromion, arm neutral","axillary nerve, human, cadaveric",60,mm,6,SD,30,"4 F 11 M",Results,full,1.5 cm closer in abduction,gulihar2008
"median nerve transverse compression, first-order Ogden mu","median nerve, human, cadaveric fresh-frozen",12.9,kPa,4.8,SD,10,"5 M 5 F, 30-65 y; 5 N axial preload; 37 C saline; FE inverse fit",Results,full,"alpha 6.5 +/- 4.9",main2011
"peripheral nerve in situ strain","tibial nerve, rabbit, in vitro",11.0,%,1.5,SD,9,"knee and ankle 90 deg; zero-load length after 5 min free hang",Results p. 268,full,in situ stress 0.05 +/- 0.03 MPa,kwan1992
"peripheral nerve failure strain","tibial nerve, rabbit, in vitro",38.5,%,2.0,SD,9,1 cm/min,Results,full,strength 11.7 +/- 0.7 MPa,kwan1992
```

## 10. Proposed book sections, labs and Lean statements

**Book sections:**

| Title | Principle taught | Prerequisites in the book |
|---|---|---|
| A cable that slides: nerves in a moving arm | a nerve's bed changes length across a joint, and slack, sliding and stretch share that change; strain concentrates where gliding is blocked | moment arms, line muscles, sliding interfaces (R14i chapters) |
| Toe regions and thresholds | a wavy-fibre toe makes small strains nearly free and large ones costly; conduction and blood flow fail at strains well below rupture | tendon toe region (R14d), viscoelasticity |
| Who carries the load? | comparing a tissue's force times lever arm with the joint's moments decides whether it must be simulated or only carried | joint moments, gravity |
| Tunnels | cross-sections that shrink with posture raise pressure on what passes through them | contact, pressure |

**Labs:**

1. **Pin, wrap or slide.** The reader flexes a 2-D elbow with a nerve pinned at two points, then adds a sliding ring and slack. The plot shows excursion and strain against the cadaver and living data of section 7. It is about 1 k segments, trivially WASM-sized.
2. **Slider against tensioner.** Elbow and wrist move together or in opposition; the plot shows strain against excursion (`coppieters2008`). Same size.
3. **How much does the nerve push back?** A slider for nerve strain; a readout of nerve moment against the gravity moment (section 5). Arithmetic only.
4. **Cubital tunnel.** The cross-section shrinks with flexion; nerve flattening and pressure are shown against the thresholds. It is a 2-D contact of a few hundred elements.

**Lean statements:**

- **Can prove.**
  - For a tension-only cable through frictionless rings, the cable length is the sum of the inter-ring distances. Its strain is the length over the rest length, minus one, clamped at zero, and is monotone in each inter-ring distance.
  - For a nerve wrapped at fixed radius r about an axis and pinned beyond, the length change is r·Δθ. So excursion over 90° is r·π/2, the bound used in section 4.
  - With a toe law σ = A(e^(Bε) − 1) and a linear continuation of equal slope, the stress is C¹ (continuous with a continuous slope) and strictly increasing.
- **Must be tested instead.** Everything quantitative about tissue: the share of the bed change taken by slack, excursion values, tunnel areas and thresholds.

## Sources

Registry ids already present: `fisse2021`, `chen2014radial`, `theeuwes2017`, `dasilva2025rn`, `fleming2004`, `tubbs2009`, `won2011`, `patra2026`, `ferremartinez2023`, `archambault2023`, `thomas2000`, `bernabei2016`, `peshin2023data`, `itis-vip`, `zanatomy-github`, `hohne2025sio`, `nlm-vhp-terms`, `bodyparts3d-licence`, `bodyparts3d-2009`, `deleva1996`. Ids proposed by R14f and reused here: `main2011`, `stouthandel2020`, `orozco2021`, `ma2013nerve`, `barberio2019`, `paluch2018`. From R13c: `dilley2003`, `yoshii2009`.

Proposed new ids:

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| anatomicmaps2024 | AnatomicMaps (University of Auckland, SPARC MAP-Core). human-nerves: nerve point annotations on a 3-D whole body, commit 4e64bd1b (2024-11-27) | https://github.com/AnatomicMaps/human-nerves | Apache-2.0 | full (data) |
| kwan1992 | Kwan MK, Wall EJ, Massie J, Garfin SR (1992). Strain, stress and stretch of peripheral nerve: rabbit experiments in vitro and in vivo. Acta Orthop Scand 63(3):267–272 | 10.3109/17453679209154780; https://actaorthop.org/actao/article/download/21989/25918/70418 | free access, licence not stated | full |
| main2011 (R14f) | Main EK, Goetz JE, Rudert MJ, Goreham-Voss CM, Brown TD (2011). Apparent transverse compressive material properties of the digital flexor tendons and the median nerve in the carpal tunnel. J Biomech 44(5):863–868 | 10.1016/j.jbiomech.2010.12.005; PMC3048925 | NIH manuscript | full (this round) |
| vasas2024 | Vasas NC, Forrest AM, Meyers NA, et al. (2024). A finite element model for biomechanical characterization of ex vivo peripheral nerve dysfunction during stretch. Physiol Rep 12:e70125 | 10.14814/phy2.70125; PMC11560341 | CC BY 4.0 | full |
| giannessi2017 | Giannessi E, Stornelli MR, Sergi PN (2017). A unified approach to model peripheral nerves across different animal species. PeerJ 5:e4005 | 10.7717/peerj.4005 | CC BY 4.0 | full |
| majmudar2021 | Majmudar T, Balasubramanian S, Magee R, Gonik B, Singh A (2021). In-vitro stress relaxation response of neonatal peripheral nerves. J Biomech 128:110702 | https://par.nsf.gov/servlets/purl/10337894 | NSF accepted manuscript | full |
| singh2018plexus | Singh A, Shaji S, Delivoria-Papadopoulos M, Balasubramanian S (2018). Biomechanical responses of neonatal brachial plexus to mechanical stretch. J Brachial Plex Peripher Nerve Inj 13(1):e8–e14 | 10.1055/s-0038-1669405; PMC6133693 | CC BY | full |
| singh2025nerve | Singh A, Kozin S, Balasubramanian S (2025). Biomechanical responses of peripheral nerves in human, pig and rat. Front Bioeng Biotechnol 13:1641386 | 10.3389/fbioe.2025.1641386; PMC12711755 | CC BY 4.0 | full |
| doman2021 | Doman EA (2021). Modelling the mechanical properties of peripheral nerves and experimental tissue-engineered conduit designs. PhD thesis, UCL | https://discovery.ucl.ac.uk/id/eprint/10131238/ | not checked | full (Tables 1.2–1.3) |
| kerns2019 | Kerns J, Piponov H, Helder C, et al. (2019). Mechanical properties of the human tibial and peroneal nerves following stretch with histological correlations. Anat Rec 302(11):2030–2039 | 10.1002/ar.24250 | closed | abstract |
| perruisseaucarrier2024 | Perruisseau-Carrier AC, Marco Y, Fleury V, et al. (2024). Biomechanical characterization of cadaveric brachial plexus regions using uniaxial tensile tests. Hand Surg Rehabil 43(4):101747 | 10.1016/j.hansur.2024.101747 | closed | abstract |
| sunderland1961 | Sunderland S, Bradley KC (1961). Stress-strain phenomena in human peripheral nerve trunks. Brain 84:102–119 | — | closed | secondary (`kwan1992`) |
| borschel2003 | Borschel GH, Kia KF, Kuzon WM, Dennis RG (2003). Mechanical properties of acellular peripheral nerve. J Surg Res 114(2):133–139 | 10.1016/s0022-4804(03)00255-5 | closed | abstract |
| wall1991 | Wall EJ, Kwan MK, Rydevik BL, Woo SL, Garfin SR (1991). Stress relaxation of a peripheral nerve. J Hand Surg Am 16(5):859–863 | 10.1016/s0363-5023(10)80149-2 | closed | abstract |
| wall1992 | Wall EJ, Massie JB, Kwan MK, et al. (1992). Experimental stretch neuropathy: changes in nerve conduction under tension. J Bone Joint Surg Br 74(1):126–129 | 10.1302/0301-620X.74B1.1732240 | closed | abstract |
| lundborg1973 | Lundborg G, Rydevik B (1973). Effects of stretching the tibial nerve of the rabbit. J Bone Joint Surg Br 55(2):390–401 | 10.1302/0301-620X.55B2.390 | closed | secondary (`kwan1992`) |
| clark1992 | Clark WL, Trumble TE, Swiontkowski MF, Tencer AF (1992). Nerve tension and blood flow in a rat model of immediate and delayed repairs. J Hand Surg Am 17(4):677–687 | 10.1016/0363-5023(92)90316-h | closed | abstract |
| ogata1986 | Ogata K, Naito M (1986). Blood flow of peripheral nerve: effects of dissection, stretching and compression. J Hand Surg Br 11(1):10–14 | 10.1016/0266-7681(86)90003-3 | closed | abstract |
| kendall1979 | Kendall JP, Stokes IA, O'Hara JP, Dickson RA (1979). Tension and creep phenomena in peripheral nerve. Acta Orthop Scand 50(6):721–725 | 10.3109/17453677908991301 | closed | abstract |
| driscoll2002 | Driscoll PJ, Glasby MA, Lawson GM (2002). An in vivo study of peripheral nerves in continuity. J Orthop Res 20(2):370–375 | 10.1016/S0736-0266(01)00104-8 | closed | abstract |
| phillips2004 | Phillips JB, Smit X, De Zoysa N, Afoke A, Brown RA (2004). Peripheral nerves in the rat exhibit localized heterogeneity of tensile properties during limb movement. J Physiol 557(3):879–887 | 10.1113/jphysiol.2004.061804; PMC1665165 | — | abstract |
| georgeu2005 | Georgeu GA, Walbeehm ET, Tillett R, et al. (2005). Investigating the mechanical shear-plane between core and sheath elements of peripheral nerves. Cell Tissue Res 320(2):229–234 | 10.1007/s00441-004-1031-2 | closed | abstract |
| ju2006 | Ju MS, Lin CC, Fan JL, Chen RJ (2006). Transverse elasticity and blood perfusion of sciatic nerves under in situ circular compression. J Biomech 39(1):97–102 | 10.1016/j.jbiomech.2004.10.026 | closed | abstract |
| rydevik1981 | Rydevik B, Lundborg G, Bagge U (1981). Effects of graded compression on intraneural blood flow. J Hand Surg Am 6(1):3–12 | 10.1016/s0363-5023(81)80003-2 | closed | abstract |
| dahlin1984 | Dahlin LB, Rydevik B, McLean WG, Sjöstrand J (1984). Changes in fast axonal transport during experimental nerve compression at low pressures. Exp Neurol 84(1):29–36 | 10.1016/0014-4886(84)90003-7 | closed | abstract |
| lundborg1982 | Lundborg G, Gelberman RH, Minteer-Convery M, Lee YF, Hargens AR (1982). Median nerve compression in the carpal tunnel. J Hand Surg Am 7(3):252–259 | 10.1016/s0363-5023(82)80175-5 | closed | abstract |
| gelberman1983 | Gelberman RH, Szabo RM, Williamson RV, et al. (1983). Tissue pressure threshold for peripheral nerve viability. Clin Orthop Relat Res (178):285–291 | — | closed | abstract |
| gelberman1981 | Gelberman RH, Hergenroeder PT, Hargens AR, Lundborg GN, Akeson WH (1981). The carpal tunnel syndrome: a study of carpal canal pressures. J Bone Joint Surg Am 63(3):380–383 | — | closed | abstract |
| weiss1995 | Weiss ND, Gordon L, Bloom T, So Y, Rempel DM (1995). Position of the wrist associated with the lowest carpal-tunnel pressure. J Bone Joint Surg Am 77(11):1695–1699 | 10.2106/00004623-199511000-00008 | closed | abstract |
| gelberman1998 | Gelberman RH, Yamaguchi K, Hollstien SB, et al. (1998). Changes in interstitial pressure and cross-sectional area of the cubital tunnel and of the ulnar nerve with flexion of the elbow. J Bone Joint Surg Am 80(4):492–501 | 10.2106/00004623-199804000-00005 | closed | abstract |
| millesi1990 | Millesi H, Zöch G, Rath T (1990). The gliding apparatus of peripheral nerve and its clinical significance. Ann Chir Main 9(2):87–97 | 10.1016/s0753-9053(05)80485-5 | closed | abstract |
| millesi1995 | Millesi H, Zöch G, Reihsner R (1995). Mechanical properties of peripheral nerves. Clin Orthop Relat Res (314):76–83 | — | closed | abstract |
| wright1996 | Wright TW, Glowczewskie F, Wheeler D, Miller G, Cowin D (1996). Excursion and strain of the median nerve. J Bone Joint Surg Am 78(12):1897–1903 | 10.2106/00004623-199612000-00013 | closed | abstract |
| wright2001 | Wright TW, Glowczewskie F, Cowin D, Wheeler DL (2001). Ulnar nerve excursion and strain at the elbow and wrist associated with upper extremity motion. J Hand Surg Am 26(4):655–662 | 10.1053/jhsu.2001.26140 | closed | abstract |
| wright2005 | Wright TW, et al. (2005). Radial nerve excursion and strain at the elbow and wrist associated with upper-extremity motion. J Hand Surg Am 30(5):990–996 | 10.1016/j.jhsa.2005.06.008 | closed | abstract |
| dilley2007 | Dilley A, Summerhayes C, Lynn B (2007). An in vivo investigation of ulnar nerve sliding during upper limb movements. Clin Biomech 22(7):774–779 | 10.1016/j.clinbiomech.2007.04.004 | closed | abstract |
| julius2004 | Julius A, Lees R, Dilley A, Lynn B (2004). Shoulder posture and median nerve sliding. BMC Musculoskelet Disord 5:23 | 10.1186/1471-2474-5-23; PMC503391 | CC BY 2.0 | full |
| tomazin2026 | Tomažin T, et al. (2026). Elbow motion induces greater median nerve excursion and lower shear strain than wrist or finger motion in healthy volunteers. Muscle Nerve 73(4):582–588 | 10.1002/mus.70136; PMC12969963 | CC BY-NC-ND 4.0 | full (main text) |
| coppieters2008 | Coppieters MW, Butler DS (2008). Do 'sliders' slide and 'tensioners' tension? Man Ther 13(3):213–221 | 10.1016/j.math.2006.12.008 | closed | abstract |
| coppieters2009 | Coppieters MW, Hough AD, Dilley A (2009). Different nerve-gliding exercises induce different magnitudes of median nerve longitudinal excursion. J Orthop Sports Phys Ther 39(3):164–171 | 10.2519/jospt.2009.2913 | closed | abstract |
| byl2002 | Byl C, Puttlitz C, Byl N, Lotz J, Topp K (2002). Strain in the median and ulnar nerves during upper-extremity positioning. J Hand Surg Am 27(6):1032–1040 | 10.1053/jhsu.2002.35886 | closed | abstract |
| kleinrensink1995 | Kleinrensink GJ, Stoeckart R, Vleeming A, Snijders CJ, Mulder PG (1995). Mechanical tension in the median nerve. The effects of joint positions. Clin Biomech 10(5):240–244 | 10.1016/0268-0033(95)99801-8 | closed | abstract |
| kleinrensink2000 | Kleinrensink GJ, et al. (2000). Upper limb tension tests as tools in the diagnosis of nerve and plexus lesions. Clin Biomech 15(1):9–14 | 10.1016/s0268-0033(99)00042-x | closed | abstract |
| manvell2015 | Manvell N, Manvell JJ, Snodgrass SJ, Reid SA (2015). Tension of the ulnar, median, and radial nerves during ulnar nerve neurodynamic testing: observational cadaveric study. Phys Ther 95(6):891–900 | 10.2522/ptj.20130536 | closed | abstract |
| mihata2025 | Mihata T, Akeda M, Künzler M, McGarry MH, Lee TQ (2025). Biomechanical analysis of ulnar nerve gliding and elongation. Clin Shoulder Elb 28(2):137–145 | 10.5397/cise.2024.00934; PMC12151652 | CC BY-NC 4.0 (numbers only) | full |
| nagashima2022 | Nagashima M, et al. (2022). A cadaveric study of ulnar nerve strain at the elbow associated with cubitus valgus/varus deformity. BMC Musculoskelet Disord 23:829 | 10.1186/s12891-022-05786-9; PMC9434914 | CC BY 4.0 | full |
| toby1998 | Toby EB, Hanesworth D (1998). Ulnar nerve strains at the elbow. J Hand Surg Am 23(6):992–997 | 10.1016/S0363-5023(98)80005-1 | closed | abstract |
| grewal2000 | Grewal R, et al. (2000). Ulnar nerve elongation and excursion in the cubital tunnel after decompression and anterior transposition. J Hand Surg Br 25(5):457–460 | 10.1054/jhsb.2000.0404 | closed | abstract |
| mahan2015 | Mahan MA, Vaz KM, Weingarten D, Brown JM, Shah SB (2015). Altered ulnar nerve kinematic behavior in a cadaver model of entrapment. Neurosurgery 76(6):747–755 | 10.1227/NEU.0000000000000705 | closed | abstract |
| novak2012 | Novak CB, Mehdian H, von Schroeder HP (2012). Laxity of the ulnar nerve during elbow flexion and extension. J Hand Surg Am 37(6):1163–1167 | 10.1016/j.jhsa.2012.03.016 | closed | abstract |
| vinitpairot2019 | Vinitpairot C, et al. (2019). J Hand Surg Asian Pac Vol 24(3):323–328 | 10.1142/S2424835519500413 | closed | abstract |
| ochi2013 | Ochi K, et al. (2013). J Hand Surg Eur 38(5):474–480 | 10.1177/1753193412465234 | closed | abstract |
| miller2025ulnar | Miller MC, et al. (2025). Quantification of in situ ulnar nerve strain and constraint tension in the forearm. Ann Biomed Eng 53(7):1732–1739 | 10.1007/s10439-025-03733-y | closed | abstract (snippet level) |
| vasilevskis2011 | Vasilevskis E, et al. (2011). Medicina (Kaunas) 47(10):566–572 | PubMed 22186121 | — | abstract |
| kam2018 | Kam AW, et al. (2018). J Shoulder Elbow Surg 27(5):912–922 | 10.1016/j.jse.2017.11.030 | closed | abstract |
| sangkamard2025 | Sangkamard K, et al. (2026). J Shoulder Elbow Surg 35(3):e505–e512 | 10.1016/j.jse.2025.06.028 | closed | abstract |
| serranomateo2022 | Serrano Mateo L, et al. (2022). Surg Radiol Anat 44(6):861–868 | 10.1007/s00276-022-02929-4 | closed | abstract |
| deoliveira2025 | de Oliveira Padilha DA, Damasceno LK, Baeske R (2025). Impact of contralateral limb positioning on upper limb neurodynamic test 1. Physiother Theory Pract 41(11):2242–2249 | 10.1080/09593985.2025.2508365 | closed | abstract |
| bordachar2023 | Bordachar D, Mendoza C, Lassaga I, Intelangelo L (2023). Muscle responses during radial nerve-biased upper limb neurodynamic test. J Man Manip Ther 31(2):105–112 | 10.1080/10669817.2022.2085849 | closed | abstract |
| lin2022swe | Lin M, Chen Y, Deng W, et al. (2022). Quantifying the elasticity properties of the median nerve during ULNT1. Appl Bionics Biomech 2022:3300835 | 10.1155/2022/3300835; PMC8958106 | CC BY | abstract |
| alvarezgonzalez2024 | Álvarez-González J, et al. (2024). Epimuscular myofascial force transmission between nerve and myotendinous unit. J Bodyw Mov Ther 40:1349–1355 | 10.1016/j.jbmt.2024.07.050 | closed | abstract |
| singh2020mcn | Singh H, Yang JS, Wiley T, et al. (2020). Relationship of the musculocutaneous nerve and its twigs to the coracoid process. Orthop J Sports Med 8(10):2325967120954417 | 10.1177/2325967120954417; PMC7557702 | CC BY-NC-ND 4.0 | full |
| rosen1998 | Rosen JE, Rokito AS, Khabie V, Zuckerman JD (1998). Examination of the lateral antebrachial cutaneous nerve. Am J Orthop 27(10):690–692 | PMID 9796711 | closed | abstract |
| qawasmi2025lacn | Qawasmi F, MacLeod J, AbuHamdia A, et al. (2025). Anatomy of the lateral antebrachial cutaneous nerve. J Hand Surg Am 50(7):882.e1–e5 | 10.1016/j.jhsa.2024.04.018 | closed | abstract |
| qawasmi2025pin | Qawasmi F, Goss M, Shweiki F, Grindle S, Yassin M (2025). Safe retractor placement in distal biceps repair: the posterior interosseous nerve. Surg Radiol Anat 47:223 | 10.1007/s00276-025-03728-3; PMC12500735 | CC BY 4.0 | full |
| cox2010 | Cox CL, Riherd D, Tubbs RS, et al. (2010). Predicting radial nerve location using palpable landmarks. Clin Anat 23(4):420–426 | 10.1002/ca.20951 | closed | abstract |
| samarakoon2011 | Samarakoon LB, Lakmal KC, Thillainathan S, et al. (2011). Anatomical relations of the superficial sensory branches of the radial nerve. Patient Saf Surg 5:28 | 10.1186/1754-9493-5-28; PMC3269985 | CC BY 2.0 | full |
| folberg2009 | Folberg CR, Ulson H, Scheidt RB (2009). The superficial branch of the radial nerve: a morphologic study. Rev Bras Ortop 44(1):69–74 | 10.1016/S2255-4971(15)30052-5; PMC4783591 | CC BY-NC-ND | full |
| caetano2020 | Caetano EB, et al. (2020). Radial tunnel anatomy. Rev Bras Ortop 55(1):27–32 | 10.1055/s-0039-1700821; PMC7048573 | — | abstract |
| ankolekar2021 | Ankolekar VH, Hosapatna M, Dsouza A (2021). Locating the anterior interosseous nerve. Ann Med Surg 71:102930 | 10.1016/j.amsu.2021.102930; PMC8521140 | CC BY | full |
| caetano2018ain | Caetano EB, Vieira LA, Sabongi Neto JJ, et al. (2018). Anterior interosseous nerve: anatomical study and clinical implications. Rev Bras Ortop 53(5):575–581 | 10.1016/j.rboe.2018.07.010; PMC6147764 | CC BY-NC-ND | full |
| caetano2018fds | Caetano EB, Sabongi JJ, Vieira LA, et al. (2018). Arcade of flexor digitorum superficialis. Acta Ortop Bras 26(1):36–40 | 10.1590/1413-785220182601174278; PMC6025501 | CC BY | full |
| contimica2016 | Conti Mica MA, Bindra R, Moran SL (2016). Anatomic considerations of the modified Henry approach. J Orthop 14(1):104–107 | 10.1016/j.jor.2016.10.015; PMC5096598 | all rights reserved (numbers only) | full |
| root2013 | Root CG, London DA, Strauss NL, Calfee RP (2013). A relationship of the dorsal cutaneous branch of the ulnar nerve to the ulnar styloid. J Hand Surg Am 38(6):1131–1136 | 10.1016/j.jhsa.2013.03.016; PMC3934360 | author manuscript | full |
| odriscoll1991 | O'Driscoll SW, Horii E, Carmichael SW, Morrey BF (1991). The cubital tunnel and ulnar neuropathy. J Bone Joint Surg Br 73(4):613–617 | — | closed | abstract (snippet) |
| schuind1995 | Schuind FA, Goldschmidt D, Bastin C, Burny F (1995). A biomechanical study of the ulnar nerve at the elbow. J Hand Surg Br 20(5):623–627 | 10.1016/s0266-7681(05)80124-x | closed | abstract |
| duan2022 | Duan XY, Xu B, Ma JX, et al. (2022). Ultrasound of the medial epicondyle–olecranon ligament and ulnar nerve. Orthop Surg 14(10):2682–2691 | 10.1111/os.13436; PMC9531097 | CC BY-NC-ND 4.0 | full |
| childress1975 | Childress HM (1975). Recurrent ulnar-nerve dislocation at the elbow. Clin Orthop Relat Res (108):168–173 | 10.1097/00003086-197505000-00027 | closed | abstract |
| calfee2010 | Calfee RP, Manske PR, Gelberman RH, et al. (2010). Clinical assessment of the ulnar nerve at the elbow. J Bone Joint Surg Am 92(17):2801–2808 | 10.2106/JBJS.J.00097; PMC2991068 | publisher copyright | full |
| vandenberg2013 | Van den Berg PJ, Pompe SM, Beekman R, Visser LH (2013). Sonographic incidence of ulnar nerve (sub)luxation. Muscle Nerve 47(6):849–855 | PMID 23625811 | closed | abstract |
| depukat2017 | Depukat P, Henry BM, Popieluszko P, et al. (2017). Anatomical variability and morphometry of the ulnar nerve in Guyon's canal. Arch Orthop Trauma Surg 137(2):277–283 | 10.1007/s00402-016-2616-4; PMC5250657 | CC BY 4.0 | full |
| gulihar2008 | Gulihar A, Balasubramanian S, Nixon M, Taylor GJS (2008). A safe deltoid split. Int J Shoulder Surg 2(3):52–55 | 10.4103/0973-6042.42577; PMC2840821 | CC BY | full |
| ikemoto2015 | Ikemoto RY, et al. (2015). Axillary nerve in the anterosuperior approach. Acta Ortop Bras 23(1):26–28 | 10.1590/1413-78522015230100960; PMC4544516 | CC BY-NC | full |
| kim2022macn | Kim JM, Kim B, Yoon JS (2022). High-risk zone for medial antebrachial cutaneous nerve injury. Ann Rehabil Med 46(4):185–191 | 10.5535/arm.22071; PMC9452293 | CC BY-NC 4.0 | full |
| zaottini2025 | Zaottini F, Picasso R, et al. (2025). Ultrasound of sensory nerves of the arm and forearm. J Ultrasound Med 44(12):2209–2228 | 10.1002/jum.70010; PMC12605829 | CC BY-NC-ND 4.0 | full (qualitative) |
| langenberg2023 | Langenberg LC, Poublon AR, Hofman L, Kleinrensink GJ, Eygendaal D (2023). Computer-assisted surgical anatomical mapping of the antebrachial cutaneous nerves. JB JS Open Access 8(2):e22.00048 | 10.2106/jbjs.oa.22.00048; PMC10184984 | CC BY-NC-ND | abstract |
| pacek2010ct | Pacek CA, Tang J, Goitz RJ, Kaufmann RA, Li ZM (2010). Morphological analysis of the carpal tunnel. Hand 5(1):77–81 | 10.1007/s11552-009-9220-9; PMC2820615 | — | full |
| skie1990 | Skie M, Zeiss J, Ebraheim NA, Jackson WT (1990). Carpal tunnel changes and median nerve compression during wrist flexion and extension seen by MRI. J Hand Surg Am 15(6):934–939 | 10.1016/0363-5023(90)90019-n | closed | abstract |
| vandoesburg2012 | van Doesburg MHM, Henderson J, Mink van der Molen AB, An KN, Amadio PC (2012). Transverse plane tendon and median nerve motion in the carpal tunnel. PLoS One 7(5):e37081 | 10.1371/journal.pone.0037081; PMC3350490 | CC BY | full |
| li2023ct | Li ZM, Jordan DB (2023). Carpal tunnel mechanics and its relevance to carpal tunnel syndrome. Hum Mov Sci 87:103044 | 10.1016/j.humov.2022.103044; PMC9839559 | author manuscript | full (secondary values) |
| podlasinska2025 | already in the registry (R10b) | — | — | — |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Topp KS, Boyd BS (2006). Phys Ther 86(1):92–109 | 10.1093/ptj/86.1.92 | the review tables of upper-limb excursion and strain | library (OUP) |
| Wright 1996, 2001, 2005 (J Bone Joint Surg Am; J Hand Surg Am) | see Sources | per-joint, per-angle excursion and strain with direction; how strain was referenced | library |
| Ma Z, et al. (2013). J Biomed Mater Res A 101(9):2718–2725 | 10.1002/jbm.a.34573 | the only human ulnar and median in vitro curves, in vivo ulnar data and FE viscoelastic parameters | library or authors |
| Wall 1992; Lundborg & Rydevik 1973 (J Bone Joint Surg Br) | see Sources | primary conduction and blood-flow strain thresholds | library |
| Kerns 2019; Stouthandel 2020; Perruisseau-Carrier 2024 | see Sources | human E, toe and failure with n and SD; cyclic hysteresis of the plexus | library |
| Gelberman 1998 (J Bone Joint Surg Am) | 10.2106/00004623-199804000-00005 | cubital tunnel pressure and area by angle in mmHg and mm² | library |
| Mahan 2015; Toby 1998 | see Sources | ulnar strain by segment and angle | library |
| Mihata 2025 per-specimen data | authors | subject-level validation data | authors (Mihata T) |
| Nagashima 2022 Figs 3–4 | open | strain per angle (digitisable) | none (digitise) |
| Tomažin 2026 supplement Table S3 | open | median excursion with wrist and finger motion | none |
| Botte 1990; Taleisnik 1973; Korean J Anat 2007 (pronator and FDS) | — | the dorsal ulnar landmark definition; palmar branch origin; pronator distances | library |
| Apfelberg & Larson 1973; Pechan & Julis 1975 | — | retinaculum elongation per degree; cubital intraneural pressure by angle | library |
| SPARC Physiome exposure b03 licence | https://models.cellml.org/e/b03 | whether `nerve_centerlines.exf` can be used | Auckland Bioengineering Institute |
