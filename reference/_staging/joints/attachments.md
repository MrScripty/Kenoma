# Ligament and capsule attachments for the arm joints

Staging notes, collected 2026-11-13. Each description is written in my own words from a source fetched and read in
this session. The locator in brackets gives the `source_id` (see `sources.toml`) and where in that source the
statement is. Read level:

- **FULL** – read in the body text or a table of that source.
- **ABSTRACT** – read only in the indexed abstract; the paper's tables were not seen.
- **SECONDARY** – read in the cited source, which attributes it to a different paper that was not read.
- **NOT READ** – I found no readable source. These are marked so nobody mistakes a gap for a fact.

Numbers are means unless stated. Lines marked *(my arithmetic)* are derived by me from the quoted numbers and are
not in any source. All numeric rows are also in `ligaments.csv`.

## How to use this on a bone mesh

Landmarks you need to pick on the BodyParts3D surfaces before placing anything:

| Bone | Landmark | Used for |
|---|---|---|
| Humerus | apex (most medial point) of the medial epicondyle | MCL anterior and posterior bundle origins |
| Humerus | most lateral point of the lateral epicondyle | LUCL / RCL origin, transepicondylar line |
| Humerus | medial articular margin of the trochlea | check on MCL origin (13.9 mm away) |
| Humerus | geometric centre of the capitellum (sphere fit) | LUCL isometric point, flexion axis |
| Humerus | centre of the trochlear groove arc (circle fit) | flexion axis |
| Humerus | coronoid fossa and radial fossa | anterior capsule arches |
| Ulna | apex of the sublime tubercle (medial coronoid) | MCL anterior bundle insertion |
| Ulna | medial ridge running distally from the sublime tubercle | distal taper of the anterior bundle |
| Ulna | medial articular margin of the trochlear notch | checks (2.8 mm, 5.9 mm) |
| Ulna | apex of the supinator crest | LUCL and annular ligament insertion |
| Ulna | tip of the coronoid process | anterior capsule |
| Ulna | apex of the interosseous crest; ulnar head | interosseous membrane bands |
| Radius | tip of the radial styloid; apex of the interosseous crest | interosseous membrane bands |

The transepicondylar line (TEL) joins the two epicondyle points. Its mean length in the capsule study was 66.8 mm
(male 70.9, female 61.9) [kamineni2015, Table 2, FULL]. Scale absolute millimetre offsets by the ratio of the
mesh's TEL to that value if the mesh is much larger or smaller than the study population; this scaling rule is my
suggestion, not a published one.

---

## Elbow

### Medial (ulnar) collateral ligament – anterior bundle (AB)

**Humeral origin.** On the anterior-inferior face of the medial epicondyle, not on its tip. Sources agree that the
origin sits behind the flexion axis, which is why the bundle changes length with flexion
[morrey1985, Abstract, ABSTRACT; fuss1991, Abstract, ABSTRACT; labott2018, "Origin", SECONDARY].

- Centre of the footprint: 8.5 mm distal and 7.8 mm lateral (anterior) to the medial epicondyle (95% CI 6.9–10.0
  and 6.6–9.1 mm, n = 10) [frangiamore2018, Abstract, ABSTRACT]. That is 11.5 mm in a straight line *(my
  arithmetic)*, matching the independently measured 11.7 ± 1.4 mm from the apex of the medial epicondyle
  [camp2018, Results para 2, FULL] and close to 13.4 mm from the centre of the epicondyle (Dugas, quoted in
  labott2018, SECONDARY).
- The centre is 13.9 ± 1.7 mm from the trochlear articular margin [camp2018, Results para 2, FULL].
- Footprint shape and size: roughly round (Dugas, quoted in labott2018, SECONDARY). Area 32.3 ± 6.8 mm²
  (range 24.8–44.1) [camp2018, Table 1, FULL]; 45.5 mm² [dugas2007, Abstract, ABSTRACT]; 17.0 mm² (Frangiamore,
  quoted in labott2018, SECONDARY). Equivalent circle diameters are 6.4, 7.6 and 4.7 mm *(my arithmetic)*. One
  outlier reports 216 ± 138 mm² (Capo, quoted in camp2018, SECONDARY); the other three studies do not support it.

**Ulnar insertion.** Begins at the sublime tubercle on the medial side of the coronoid and runs distally along the
medial ulnar ridge as a long, narrowing strip. It is not a spot on the tubercle.

- Length of the strip 29.7 ± 5.4 mm (range 22.7–40.4); area 187.6 ± 47.3 mm² [camp2018, Results para 1 and
  Table 1, FULL]. Dugas found 127.8 mm² [dugas2007, Abstract, ABSTRACT]; a tubercle-only reading gives 66.4 mm²
  (Frangiamore, quoted in labott2018, SECONDARY).
- The apex of the sublime tubercle is 5.9 ± 1.7 mm distal to the ulnar articular margin [camp2018, Results para 2,
  FULL]. The proximal edge of the footprint is 2.8 mm from that margin [dugas2007, Abstract, ABSTRACT].
- The area centroid of the strip lies 7.6 ± 2.4 mm distal to the tubercle apex (range 3.8–12.9)
  [camp2018, Table 2, FULL].
- The bundle is widest at the tubercle. Reported mid-substance widths are 4.0–7.6 mm (compiled in labott2018,
  Table 1, SECONDARY).

**Length and cross-section.** Straight-line distance from origin centre to tubercle apex: 20.3 mm at 0°, 21.3 at
30°, 22.3 at 60°, 22.6 at 90° of flexion. To the strip centroid: 27.2, 27.8, 29.1, 29.5 mm
[camp2018, Table 3, FULL]. Cross-sectional area 39.1 ± 11.2 mm² and mean length 21.8 ± 2.3 mm by ultrasound at
90° in 20 young male elbows [beason2025, Table 2, FULL].

**Taut and slack.** The bundle lengthens by about 2.2 mm from 0° to 90° [camp2018, Table 3, FULL]; an older
caliper study found a slight increase up to about 60° and little change after [morrey1985, Abstract, ABSTRACT].
It is described as taut through most of the arc [regan1991, Abstract, ABSTRACT]. Functionally it has an anterior
band and a posterior band that tighten reciprocally: the anterior band in extension, the posterior band in
flexion, with a central part that stays taut [callaway1997, Abstract, ABSTRACT; fuss1991, Abstract, ABSTRACT].
A model that tuned its bundles to Regan's data used 0–50° for the anterior part and 85–140° for the posterior
part in neutral loading [terzini2017, Table I, FULL – model targets, not measurements].

**Placement recipe (my synthesis of the numbers above, not a published procedure).** Put a disc of about 6.5 mm
diameter centred 8.5 mm distal and 7.8 mm anterior-lateral of the medial epicondyle apex. On the ulna, start a
strip 2.8 mm below the articular margin at the sublime tubercle and taper it over about 30 mm along the medial
ridge. Reported widths are 4.0–7.6 mm in mid-substance and 9.4 mm at the proximal insertion in one secondary
report, so a starting width of 5–9 mm at the tubercle is defensible. Use at least two fibres (anterior and
posterior band); three if you want the always-taut central fibre.

### Medial collateral ligament – posterior bundle (PB)

- **Origin.** From the posterior surface of the medial epicondyle [fuss1991, Abstract, ABSTRACT]. Its footprint
  centre is 5.4 ± 0.9 mm from the centre of the AB origin [camp2018, Results para 2, FULL – the sentence calls it
  the "PB insertion", which on the humerus can only be the PB footprint there]. Area 25.9 ± 10.0 mm²
  [camp2018, Table 1, FULL].
- **Insertion.** Area 15.8 ± 6.0 mm² [camp2018, Table 1, FULL]. **Location on the ulna: NOT READ.** The paper
  shows it only in figures. A source with a text description or coordinates is needed before placing it.
- **Length.** 16.4 mm at 0°, 15.5 at 30°, 15.0 at 60°, 16.0 at 90° [camp2018, Table 3, FULL] – no significant
  change up to 90°. An older study found it lengthens by about 9 mm between 60° and 120°
  [morrey1985, Abstract, ABSTRACT]. Taut only in flexion [regan1991, Abstract, ABSTRACT], maximal at full
  flexion [fuss1991, Abstract, ABSTRACT]. The two findings fit together: the bundle is slack through the
  mid-range and only loads beyond 90°.
- Fan-shaped [terzini2017, Introduction, FULL].

### Transverse ligament (Cooper's ligament)

Runs from ulna to ulna, so it cannot restrain the humerus directly. It inserts just behind the AB insertion and,
in every specimen, spreads onto the surface of the AB itself [camp2018, Results para 1 and Discussion, FULL].
Surface area 134.5 ± 31.2 mm²; origin footprint 21.2 ± 9.3 mm²; bony insertion 16.7 ± 7.2 mm², whose centre is
7.4 ± 1.5 mm from the sublime tubercle apex [camp2018, Table 1 and Results para 2, FULL].
**Location of the origin end: NOT READ** (figures only).

### Radial collateral ligament (RCL)

- **Origin.** Lateral epicondyle, at the point where the flexion axis leaves the bone, so its length does not
  change with flexion [morrey1985, Abstract, ABSTRACT; moritomo2007, Abstract, ABSTRACT].
- **Insertion.** Blends into the annular ligament; the lateral complex is described as the annular ligament plus
  the isometric RCL [hackl2016, Abstract, ABSTRACT].
- **Footprint sizes and distances: NOT READ.** They are in the full text of camp2019 (paywalled).

### Lateral ulnar collateral ligament (LUCL)

- **Origin.** Centre 10.7 mm distal to the lateral epicondyle and 8.2 mm from the capitellar articular margin;
  footprint 26.0 mm² (n = 10) [camp2019, Abstract, ABSTRACT]. Equivalent circle diameter 5.8 mm *(my
  arithmetic)*. In vivo, the humeral point that keeps the LUCL most nearly constant in length is 2 mm proximal to
  the centre of the capitellum [moritomo2007, Abstract, ABSTRACT].
- **Insertion.** On the supinator crest of the ulna [morrey1985, Abstract, ABSTRACT], centre 3.3 mm distal to
  the apex of the crest; footprint 22.9 mm² [camp2019, Abstract, ABSTRACT]. It inserts together with the annular
  ligament [hackl2016, Abstract, ABSTRACT] and its posterior fibres pass through the annular ligament on the way
  [olsen1996, Abstract, ABSTRACT].
- **Taut and slack.** Slack in extension, tightening as the elbow flexes; its path bends around the lateral
  condyle in flexion [moritomo2007; hackl2016; camp2019 – all ABSTRACT]. Model it with a wrapping surface on the
  lateral condyle, not a straight line.
- Surface area 229.3 mm² [camp2019, Abstract, ABSTRACT].

### Annular ligament

Encircles the radial head and is anchored to the ulna by two bands: a superior oblique band at its proximal ulnar
attachment and an inferior oblique band whose discrete fibres run onto the supinator crest. Its fibres are fused
with the supinator in every specimen [bozkurt2005, Abstract, ABSTRACT].
**Attachment positions on the margins of the radial notch, width and thickness: NOT READ** (camp2019 full text
has footprints).

### Quadrate ligament

A thickening of the capsule, separate from the annular ligament, that ties the neck of the radius to the ulna.
Length 11 mm, width 8 mm, thickness 1 mm (60 sides). Cutting it increased supination by 10–20° and pronation by
5–8° [tubbs2006, Abstract, ABSTRACT]. **Exact ulnar and radial footprints: NOT READ.**

### Oblique cord

Present on only 52.6% of sides. Mean length 3.4 cm; width 9 mm proximally, 7 mm in the middle, 4 mm distally.
It runs at about 45° to the long axis of the ulna, roughly perpendicular to the insertion of the biceps tendon
[tubbs2007, Abstract, ABSTRACT]. Its ulnar end is centred at 80% of ulnar length measured from the ulnar head,
its radial end at 79% of radial length from the tip of the radial styloid [noda2009, Abstract, ABSTRACT].
Slack in neutral and pronation, tightening with supination and with distal pull on the radius
[tubbs2007, Abstract, ABSTRACT]. Treat it as an optional structure.

### Joint capsule

- **Anterior capsule on the humerus (inner synovial line).** A double arch: one arch over the coronoid fossa, one
  over the radial fossa, dipping between them at the lateral edge of the trochlea. Measured from the medial
  epicondyle along the TEL: medial edge of the capsule at 23.2 mm (34.8% of TEL); apex of the coronoid-fossa arch
  at 31.3 mm (46.9%) and 11.6 mm proximal to the TEL; the dip at 40.5 mm (60.7%) and 3.6 mm proximal; apex of
  the radial-fossa arch at 44.9 mm (67.3%) and 13.5 mm proximal; lateral edge 6.5 mm (9.8%) medial of the
  lateral epicondyle [kamineni2015, Tables 3–5, FULL; n = 22, mean age 80]. The outer fibrous attachment never
  coincided with this line; it was not measured.
- **Anterior capsule on the ulna.** Does not reach the coronoid tip. Its proximal border is about 6 mm distal to
  the tip, and the attachment is a band 6 mm deep at the medial edge of the brachialis insertion and 12 mm deep
  at the lateral edge [nimura2024, coronoid section, SECONDARY].
- **Lateral side.** The capsule attachment is narrow in front of the ECRB origin and wider distal to the ECRB and
  EDC origins; the lateral ligaments can be read as capsule merged with the supinator aponeurosis
  [nimura2024, lateral section, FULL – qualitative].
- **Bands.** Three bands in the anterior capsule and three in the posterior capsule [reichel2013, Abstract,
  ABSTRACT]. Their positions: NOT READ.
- **Posterior capsule attachment line: NOT READ.**
- **Mechanical properties: none found.** Model authors state that none are published [rahman2018msk, Discussion,
  FULL].

---

## Forearm

### Interosseous membrane – central band (CB)

Fibres run from the radius, proximally, to the ulna, distally.

- **Radial attachment.** Between 51.7% and 65.1% of radius length measured from the distal end
  [carrillo2020, Table 1, FULL; n = 5]. Agrees with 53% and 64% from the tip of the radial styloid
  [noda2009, Abstract, ABSTRACT; n = 30]. The proximal edge is 2.9 ± 1.1 mm proximal to the apex of the radial
  interosseous crest; the rest lies along the distal slope of the crest [jang2021, Results, FULL].
- **Ulnar attachment.** Between 32.9% and 46.4% of ulna length from the distal end [carrillo2020, Table 1, FULL];
  29% and 44% from the ulnar head [noda2009, Abstract, ABSTRACT]. The proximal edge is 14.7 ± 6.5 mm distal to
  the apex of the ulnar interosseous crest [jang2021, Results, FULL]. The ulnar footprint lies almost on the
  forearm rotation axis (crest to axis 1.4 ± 0.65°) [jang2021, Results, FULL].
- **Fibre direction.** 22.5° (proximal fibre) to 32.6° (distal fibre) to the long axis of the radius
  [carrillo2020, Table 1, FULL]; 21° to the long axis of the ulna [skahen1997, Abstract, ABSTRACT].
- **Size.** Width along the bone 33.9 mm on the radius and 36.4 mm on the ulna; mean thickness 3.5 mm;
  cross-section 136 mm² [carrillo2020, Tables 2–4, FULL]. Footprint lengths 27.6 mm (radius) and 32.8 mm (ulna),
  width across the fibres 18.5 mm, fibre length 41.7 mm at the proximal margin and 45.0 mm at the distal margin
  [jang2021, Results, FULL]. The two width figures measure different things (along the bone versus across the
  fibres).
- **Length change.** Essentially none with forearm rotation [jang2021, FULL; moritomo2009, Abstract, ABSTRACT].

### Interosseous membrane – other bands

- **Distal accessory band.** Radius 48.6–56.4%, ulna 28.5–37.5% of bone length from the distal end; fibre angle
  about 28°; width 19.6 mm (radius) and 24.5 mm (ulna) [carrillo2020, Tables 1–2, FULL]. Noda places its centres
  lower, at 37% (radius) and 23% (ulna) [noda2009, Abstract, ABSTRACT]; Carrillo notes the difference. One to
  five accessory bands per forearm [skahen1997, Abstract, ABSTRACT].
- **Dorsal oblique accessory cord.** Runs the other way, ulna to radius: ulna 63.1%, radius 61.3% of length from
  the distal end, angle −18.7°; about 9 mm wide [carrillo2020, Tables 1–2, FULL]. Noda: 64% and 62%
  [noda2009, Abstract, ABSTRACT]. Present in 4 of 5 [carrillo2020] and, as a "proximal interosseous band" on the
  dorsal surface, in 17 of 20 [skahen1997, Abstract, ABSTRACT]. Changes length substantially with rotation
  [moritomo2009, Abstract, ABSTRACT].
- **Distal oblique bundle.** Often absent: found in 1 of 5 [carrillo2020], 3 of 8 [angelis2019], 5 of 12
  [lamas2023], 53 of 185 (quoted in angelis2019, SECONDARY). Ulnar end centred at 15% of ulnar length, radial end
  at 10% of radial length, from the distal ends [noda2009, Abstract, ABSTRACT]; or 50.3 mm from the tip of the
  ulnar styloid and 34.0 mm from the tip of the radial styloid; length 25.4 mm, width 4.2 mm, thickness 0.83 mm
  [angelis2019, Results, FULL].
- **Membranous sheet.** BodyParts3D 4.3 already has an "Interosseous membrane of right forearm" mesh (FJ1476).
  Open STL models of five whole membranes with marked band insertions exist (Zenodo 10.5281/zenodo.3725911), but
  see the licence warning in `sources.toml`.

### Distal radioulnar ligaments (TFCC)

A palmar and a dorsal radioulnar ligament. The palmar ligament is taut in supination and the dorsal in pronation;
in full pronation the palmar ligament is 71% of its taut length, and in full supination the dorsal ligament is
90% of its taut length [schuind1991, Abstract, ABSTRACT]. **Footprints on the sigmoid notch margins and on the
ulnar fovea/styloid: NOT READ.** Note that the abstract does not separate superficial from deep fibres.

---

## Shoulder (glenohumeral)

### Inferior glenohumeral ligament complex (IGHL)

An anterior band, a posterior band and an axillary pouch between them. On the humerus it attaches in one of two
patterns: a collar just below the articular margin of the humeral head (6 of 11 shoulders), or a V with the two
bands next to the articular margin and the pouch attaching further down the neck (5 of 11)
[obrien1990, Abstract, ABSTRACT]. Length about 43.4 mm in all regions; thickness 2.23 mm (superior band),
1.94 mm (anterior pouch), 1.59 mm (posterior pouch), thicker near the glenoid (2.30 mm) than near the humerus
(1.61 mm) [ticker1996, Abstract, ABSTRACT]. **Glenoid attachment positions: NOT READ.**
One model sets slack length so that the anterior part is at 11% strain in 60° abduction with 50° external
rotation, the inferior part at 10% in 60° abduction with 80° internal rotation, and the posterior part at 10% in
60° scapular-plane abduction with 30° external rotation [menze2025, Table 1, FULL – model calibration].

### Superior and middle glenohumeral ligaments, coracohumeral ligament

Mid-portion cross-sections: SGHL 11.3 mm², CHL 53.7 mm² [boardman1996, Abstract, ABSTRACT]. Calibration postures
used in one model: SGHL 9% strain at 0° abduction with 20° external rotation; MGHL 7% at 0° abduction, neutral
rotation; CHL 5% at 0° abduction, neutral rotation [menze2025, Table 1, FULL]. **Origins and insertions: NOT
READ** (that model took them from a thesis I did not fetch).

### Coracoacromial ligament, capsule, labrum

The coracoacromial ligament has a lateral and a medial band [soslowsky1994, Abstract, ABSTRACT].
**Attachments of the coracoacromial ligament and of the capsule: NOT READ.** The labrum is covered only by
material properties (see `ligaments.csv`); its cross-section geometry was not read. It is reported to deepen the
socket by 50% (Howell and Galinat, quoted in menze2025, SECONDARY).

---

## Wrist

Only bone-to-bone connections were read, from a model table [marques2021, Table 1, FULL, itself citing Bajuri
2013]:

| Ligament | From | To |
|---|---|---|
| Radioscaphocapitate | radius | capitate |
| Long radiolunate | radius | lunate |
| Short radiolunate | radius | lunate in standard usage; the table prints "scaphoid" |
| Volar radioscapholunate | radius | scaphoid and lunate |
| Radial collateral carpal | radius | scaphoid |
| Dorsal intercarpal | capitate | lunate; scaphoid |
| Dorsal scapholunate | scaphoid | lunate |

The "standard usage" remark in the third row is my reading of the ligament's name, not something the source says.
Other named extrinsic ligaments with measured properties are the dorsal radiotriquetral and the palmar
radiocapitate [savelberg1992, Abstract, ABSTRACT]. **Footprints, dimensions and all ulnocarpal ligaments: NOT
READ.** A dissection series of 66 wrists reports large individual variation, especially in the ulnocarpal and
dorsal ligaments [feipel1997, Abstract, ABSTRACT]. An open FEBio model of the proximal carpal row with ligaments
and cartilage exists (Zenodo 10.5281/zenodo.5607291, CC BY 4.0).

---

## Attachment gaps, in priority order

1. Ulnar insertion of the MCL posterior bundle and both ends of the transverse ligament (text description or
   coordinates).
2. RCL and annular ligament footprints (camp2019 full text).
3. Posterior capsule line and outer fibrous capsule line on the humerus; capsule band positions (reichel2013 full
   text).
4. Quadrate ligament footprints (Spinner and Kaplan 1970; tubbs2006 full text).
5. Distal radioulnar ligament footprints.
6. Every glenohumeral ligament's glenoid and humeral footprint.
7. Wrist extrinsic ligament footprints, including all ulnocarpal ligaments.
