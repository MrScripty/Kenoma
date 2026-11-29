# R3 – Joint, ligament and cartilage data for a contact-driven arm model

Collected 2026-11-13. Data files are in `reference/_staging/joints/`.

## Summary

The elbow's medial ligaments and the forearm interosseous membrane can be placed on bone meshes from measured
footprints today. The elbow's ligament stiffness and its cartilage material properties cannot yet be taken from
a primary source: the two papers that hold them (Regan 1991, Schenck 1994) are paywalled and I read only their
abstracts. No openly licensed, verified mesh of an upper-limb ligament or of articular cartilage was found.

What was produced:

| File | Rows | Read in full text | Abstract only | Secondary |
|---|---|---|---|---|
| `ligaments.csv` | 167 | 76 | 58 | 33 |
| `cartilage.csv` | 38 | 27 (4 of them through the fetch tool's extractor) | 7 | 4 |
| `joint_geometry.csv` | 33 | 12 | 20 | 1 |
| `stability.csv` | 31 | 1 | 24 | 6 |
| `models.csv` | 63 | 49 | 10 | 4 |
| `attachments.md` | placement notes for each ligament, with gaps marked NOT READ | | | |
| `sources.toml` | 108 sources, 12 not-read primaries, 9 geometry sources | | | |

Of the 108 sources, 32 were read in full, 73 as abstract only, and 3 were not read. "Secondary" means the number
was read in one paper that attributes it to another paper I did not read; the row's `source_id` is the paper I
read and the note names the original.

Ligament rows by joint: elbow 104, forearm 43, shoulder 16, wrist 4. The shoulder and wrist are thin by design
(elbow first) and by access (their classic papers are paywalled).

## How the reading was done, and its limits

- Open-access papers were pulled as full text from Europe PMC or the PMC article page and converted to plain
  text; I read the passages and tables directly.
- Paywalled papers were read as index abstracts only. Their tables were not seen.
- Two papers (Jones 2015 friction, Schleich 2017 glenohumeral thickness) could only be reached through the
  web-fetch tool, which returns a model-written extraction and not the raw page. Their four rows are labelled
  `FULL (via fetch-tool extraction)` and should be checked against the PDFs before being cited.
- PMC began returning a browser check after about ten page requests, and PMC and one university repository
  refused PDF downloads. I did not work around those blocks. One early command that sent a browser-style
  user-agent string was denied by the permission system; I did not retry it that way. The effect is that the
  scanned-only papers (Fuss 1991, Wiegner and Watts 1986) and the two Virginia Commonwealth theses stayed at
  abstract level.
- No figure was digitised and no value was filled from memory. Lines marked "my arithmetic" in the files are
  derived from quoted numbers and are not in any source.

## What was obtained, by item

### 1. Ligaments

**Elbow, medial side.** Footprint areas, landmark distances and length at 0/30/60/90° of flexion for the
anterior bundle, posterior bundle and transverse ligament come from one full-text digitiser study (Camp 2018,
n = 10), with the anterior bundle cross-checked by two other studies at abstract or secondary level (Dugas 2007,
Frangiamore 2018). Cross-sectional area (39.1 mm²) and whole-joint valgus failure torque (45.0 N·m) and
rotational stiffness (2.72 N·m/deg) at 90° come from Beason 2025 (full text; n = 20, of which 18 gave a failure
torque).

**Elbow, lateral side.** LUCL origin and insertion centres and footprint areas from the Camp 2019 abstract. The
RCL and annular ligament footprints are in that paper's full text and were not read. Behaviour is consistent
across three abstracts: the RCL is isometric, the LUCL is slack in extension and tightens with flexion.

**Elbow ligament mechanics.** The only primary values read are the abstract's failure load for the anterior
bundle (260 N). Everything else is secondary or a model input:

| Quantity | Value | Where read |
|---|---|---|
| Anterior bundle failure load | 260.9 ± 71.3 N (n = 8) | Van Trigt 2021 quoting Regan; Regan abstract gives 260 N |
| Posterior bundle failure load | 158.9 ± 40.1 N | Van Trigt 2021 quoting Regan |
| Anterior bundle "stiffness" | 1528 N (unit as printed) | Van Trigt 2021 quoting Regan |
| Whole-ligament spring stiffness used in models | MCL anterior 72.3, MCL posterior 52.2, RCL 15.5, LUCL 57.0, annular 28.5 N/mm | Miguel-Andres 2017 (full text) |
| Per-bundle values in another model | 36.15, 26.0, 23.25, 57.0, 57.0 N/mm | Terzini 2017 Table I (full text) |
| Toe-region strain parameter | 0.03, linear beyond 6% strain | assumed in Rahman 2018 and Terzini 2017, taken from knee literature |
| Zero-load length rule | 80% of the largest origin–insertion distance over the passive range | Rahman 2018 |
| Elbow capsule properties | none published | stated in Rahman 2018 |

**Forearm.** The interosseous membrane is the best-covered structure: band attachment positions as a percentage
of bone length (Carrillo 2020 full text, n = 5; Noda 2009 abstract, n = 30), widths, thickness, cross-section,
whole-band stiffness, ultimate force and failure strain (Carrillo), tissue modulus and strength (Pfaeffle 1996
abstract), and footprint position relative to the interosseous crests (Jang 2021 full text). Distal radioulnar
ligaments: taut positions and slack fractions from the Schuind 1991 abstract only; no footprints.

**Shoulder.** Abstract-level tensile data for the inferior glenohumeral ligament (Bigliani 1992, Ticker 1996),
superior glenohumeral and coracohumeral ligaments (Boardman 1996), labrum (Smith 2008, Carey 2000), and the
humeral attachment pattern of the inferior complex (O'Brien 1990). One open full-text model (Menze 2025) gives
per-ligament stiffness and the posture and strain used to set each slack length. The middle glenohumeral
ligament has only that model value. No glenoid or humeral footprint coordinates were read.

**Wrist.** Tangent moduli for extrinsic ligaments (Savelberg 1992 abstract) and a table of model spring
stiffnesses with their bone-to-bone connections (Marqués 2021 full text, citing Bajuri 2013). No footprints and
nothing on the ulnocarpal ligaments.

### 2. Articular cartilage

- **Thickness, elbow.** Regional means for capitellum, trochlea, the groove between them, coronoid, olecranon,
  the bare area, the radial notch, and the radial head dish and rim (Miyamura 2019, full text, n = 20 elderly
  elbows, laser scan). Two MRI studies and one CT study agree on the pattern at abstract level.
- **Thickness, shoulder.** Humeral head and glenoid by region from cadaver sections (Carlson 2023, full text,
  n = 16) and in vivo MRI (Schleich 2017, n = 38).
- **Thickness, distal radius.** Nothing read.
- **Material properties.** Equilibrium aggregate modulus and permeability for human glenohumeral cartilage (Huang
  2005, full text): 0.12–0.18 MPa and about 1.1–1.4 × 10⁻¹⁴ m⁴/(N·s). For the elbow only the qualitative
  ordering from the Schenck 1994 abstract. No measured compressive Poisson's ratio was read for any upper-limb
  joint; the Poisson's ratio in Huang 2005 is a tensile one and must not be used in a contact law.
- **Friction.** Whole human shoulder joints: 0.0008–0.0024 in the first half hour, rising to at most about
  0.006 after 24 h (Jones 2015). Both multibody elbow models treat contact as frictionless.
- **Contact stiffness used in models.** Elastic foundation with E = 0.7 MPa, ν = 0.495 and 3.1–4.8 mm combined
  thickness (Rahman 2018); an optimised 40 N/mm per 3 × 3 mm element with exponent 3.05 (Rahman 2018); E = 4 MPa,
  ν = 0.45 for the knee (Bei and Fregly 2004); a pressure modulus of 9.3 × 10⁹ N/m³ for the glenohumeral joint
  (Menze 2025); linear-elastic 10–15 MPa with ν = 0.4 in finite-element elbow models.

### 3. Geometry and kinematics to test against

- **Flexion axis.** In vivo dual-fluoroscopy data with per-subject inclination to the epicondylar axis and
  intercept offsets from the trochlear centre (Zou 2022, full text, n = 10); abstracts from Bottlang 2000,
  Ericson 2003, London 1981 and a 4D-CT study (Liu 2022, full text, qualitative).
- **Carrying angle versus flexion.** Van Roy 2005 abstract (n = 20): 11.6° in men and 16.7° in women at
  extension, falling to 1.8° (men) and 1.6° (women) of varus at the end of flexion.
- **Forearm rotation axis.** Tay 2010 abstract (qualitative path from radial head to ulnar head) and Jang 2021
  (ulnar interosseous crest within 1.4° of the axis).
- **Radii and trochlea.** Capitellum radii (Sabo 2011 abstract, n = 50), radial head and capitellum radii by MRI
  (Griswold 2023, full text, n = 83), radial head non-circularity (King 2001 abstract), trochlear heights,
  depths and width (Zou 2022; Giannicola 2017 abstract).
- **Contact and load transfer.** Humeroradial contact stress and area under 50–200 N (Kim and Miller 2016
  abstract); radius/ulna load sharing under 134 N (Markolf 1998 abstract); a proximity-based in vivo
  ulnohumeral area (Numaguchi 2021, a proxy, not a pressure measurement). Morrey, An and Stormont 1988, Goel
  1982 and Eckstein 1995 gave only qualitative abstracts.
- **Passive torque.** Wiegner and Watts 1986 abstract: 0.40–1.8 N·m/rad, rest angle 107 ± 10°. Hayes and Hatze
  1977 has no indexed abstract and was not read.

### 4. Stability and laxity

Ligament and articular shares of valgus, varus and distraction restraint at extension and 90° (Morrey and An
1983 abstract, n = 4); valgus laxity under 2 N·m and after sectioning (Callaway 1997, Floris 1998, Søjbjerg
1987, Safran 2005, Morrey 1991 abstracts, plus the review tables in Labott 2018); varus and external-rotation
laxity after lateral sectioning (Olsen 1996, Seki 2002, Dunning 2001 abstracts); effect of radial head excision
(Hotchkiss and Weiland 1987 abstract).

### 5. Contact-and-ligament driven models

| Model | Read | Parameters obtained | Validated against |
|---|---|---|---|
| Rahman, Cil, Stylianou 2018 (MCL deficiency) | full | contact law and stiffness, damping, ligament law, muscle loads | earlier cadaver tests of the same two specimens; Armstrong 2000 for the sectioned case (30–35° internal rotation) |
| Rahman et al. 2018 (in vivo subject) | full | optimised contact parameters, zero-load rule, bundle counts | motion capture on one subject: flexion RMS 1.1–2.7°, varus–valgus RMS 2.6–2.9° with poor correlation |
| Rahman 2016 (Med Eng Phys) | abstract | none | two cadaver arms: worst RMS 2.7 mm and 9.7° |
| Terzini 2017 | full | bundle stiffness table, activation ranges, rigid contact parameters | medial joint gap in two cadaver studies, shown only as graphs |
| Miguel-Andres 2017 | full | ligament spring stiffness, bone and cartilage moduli | Goto contact patterns, cadaver surface stresses |
| Kim and Miller 2016 | abstract + review | cartilage and bone moduli (secondary) | Fuji film: 1.34–3.84 MPa and 29.7–83.3 mm² measured against 1.7–4.32 MPa and 39.3–77.9 mm² predicted |
| Willing 2013 | abstract + review | none numeric | one specimen: compression −4.9%, contact area +9.6% |
| Fisk and Wayne 2009; Fisk thesis 2007 | abstract | none | published range-of-motion limits and a coronoid-resection varus study |
| Spratley and Wayne 2011; Spratley thesis 2009 | abstract | none | Hull and Fern cadaver varus-resistance experiments |

The parameter tables of the two models named first in the brief (Fisk and Wayne, Spratley and Wayne) were not
read. Their theses are openly listed but the PDF links returned HTTP 403.

### 6. Geometry sources

| Source | Arm content | Licence | Verdict |
|---|---|---|---|
| Carrillo 2020 forearm set, Zenodo 3725911 (12.6 MB, STL) | 5 forearms: radius, ulna, whole interosseous membrane, band insertion points | record field says CC BY 4.0; the description text forbids redistribution and commercial use without written permission | Use privately as a reference. Do not commit the meshes until the authors confirm which terms apply |
| Wang 2026 elbow CT set, Zenodo 20305534 (15.5 GB) | 201 healthy elbows: CT, masks and STL of distal humerus and proximal ulna | CC BY 4.0 | Usable for shape variation and for testing humeroulnar contact across subjects. No ligaments, cartilage or radius meshes |
| Marqués 2021 FEBio carpal model, Zenodo 5607291 (488 MB) | radius, scaphoid, lunate, capitate with cartilage and ligaments | CC BY 4.0 | Usable as a wrist starting point; contents not inspected |
| BodyParts3D 4.3 | bones and an interosseous membrane sheet for each forearm | CC BY-SA 2.1 Japan | Its 3,210-element manifest has no upper-limb ligament, capsule, labrum or articular cartilage mesh |
| Z-Anatomy | Blender template built on BodyParts3D | CC BY-SA 4.0, with some bundled reference models under non-commercial terms | Opened 2026-11-14 (github.com/Z-Anatomy/The-blend, `Startup.blend`, Blender 3.5 format, read with a stand-alone parser; Blender not installed). It holds elbow meshes, but they are hand-modelled display sheets, not measured geometry. Ulnar collateral ligament: 14 vertices, 6 faces, 49 × 24 mm, one end nearer the radius than the ulna. Radial collateral: 9 vertices, 4 faces, 29 × 13 mm. Annular ligament: 30 vertices. Quadrate ligament and oblique cord: one quad each. Elbow capsule: 432 vertices. All are open surfaces given 0.5 mm thickness by Blender's Solidify modifier and smoothed by one level of subdivision. The measured thickness is 1–3.3 mm. Vertices sit a median of 2–6 mm from the nearest bone vertex. There are no bands of the ulnar collateral ligament, no lateral ulnar collateral ligament and no articular cartilage. No source is given for the shapes. Usable at most as a visual cross-check. Share-alike terms; the bones are a decimated BodyParts3D 3.0 |
| Open Anatomy Project | none (thorax, brain, liver, inner ear, head and neck, knee, abdomen) | not shown | Not usable |
| AnatomyTool Open3DModel | unknown | unknown | Site unreachable today (expired certificate) |
| SimTK search | unknown | – | Search page returned nothing readable |

Exact licence wording and download URLs are in `sources.toml` under `geometry_source`.

**Overall verdict.** No licensed ligament or cartilage geometry is ready to drop in. Ligaments should be built
as fibre bundles between the footprints in `attachments.md`. Cartilage should be built as a variable-thickness
layer on the bone surface from the regional thickness values. The interosseous membrane is the exception: the
BodyParts3D sheet is already available and the Carrillo set can be used to check it.

## Well supported versus single-study

Well supported (two or more independent studies agree):

- Centre of the anterior bundle's humeral origin: 8.5 mm distal and 7.8 mm lateral of the medial epicondyle,
  which is 11.5 mm in a straight line, against 11.7 mm and 13.4 mm measured independently.
- The anterior bundle's ulnar footprint is a long tapered strip of about 30 mm, not a spot on the sublime
  tubercle (three studies).
- Interosseous membrane central band attachment levels (51.7–65.1% of the radius and 32.9–46.4% of the ulna in
  one study; 53–64% and 29–44% in another).
- The pattern of elbow cartilage thickness: thickest along the groove between capitellum and trochlea and at
  the radial head rim, thinnest at the edges, almost none at the trochlear notch bare area.
- Humeral head cartilage thickest centrally, glenoid cartilage thinnest centrally.
- Capitellum radius of curvature about 11.6–11.9 mm (n = 50 and n = 83).
- The flexion axis is not fixed: it wanders by a few degrees and a few millimetres over the arc (four studies).
- The anterior bundle is the primary valgus restraint between about 20° and 120° (five studies).
- The RCL is near-isometric; the LUCL tightens with flexion (three studies).
- Joint friction is very low (measured 0.001–0.006).

Single-study or weak:

- Posterior bundle and transverse ligament footprints (Camp 2018, n = 10).
- LUCL footprint numbers (Camp 2019, abstract).
- Anterior capsule footprint (Kamineni 2015, n = 22, mean age 80).
- Whole-band interosseous tensile properties (Carrillo 2020, n = 5, wide scatter).
- Every elbow ligament failure load (Regan 1991, n = 8).
- Shares of restraint by structure (Morrey and An 1983, n = 4; the authors call it preliminary).
- Quadrate ligament and oblique cord dimensions (one abstract each).
- All shoulder ligament properties (one laboratory each).
- Passive elbow stiffness (one abstract).

## Disagreements between sources

| Topic | Values | Likely reason |
|---|---|---|
| Anterior bundle origin area | 17.0, 32.3, 45.5 and 216 mm² | different outlining methods; the 216 mm² figure is an outlier |
| Anterior bundle insertion area | 66.4 mm² against 127.8–187.6 mm² | whether the distal taper is counted |
| Anterior bundle length | 21–27 mm against 52–54 mm | centre-to-tubercle against origin-to-distal-tip |
| Native UCL stiffness | 42.81 against 21.0 N/mm | different flexion angle, rate and donors (both secondary) |
| Native UCL failure torque | 22.7 to 45.0 N·m | flexion angle, rate, donor age |
| Regan's anterior bundle stiffness | printed as "1528 N" | probably force per unit strain, not N/mm; must be checked in the paper |
| RCL stiffness in models | 15.5 N/mm against 2 × 23.25 = 46.5 N/mm | two models citing the same lineage disagree; the other four ligaments match |
| Posterior bundle length change | none from 0–90° against about 9 mm from 60–120° | compatible: it loads only beyond 90° |
| Carrying angle with flexion | constant against decreasing to varus | different angle definitions (An 1984) |
| Central band failure strain | 9.0% against 4.4% | isolated fibre bundle against whole band |
| Central band stiffness | tissue modulus 608 MPa against a whole-band value that implies roughly 14 MPa over its gross cross-section (my arithmetic, mixing two studies) | only part of the band carries load at once; do not compute stiffness as modulus × gross area ÷ length |
| Distal oblique bundle thickness | 0.83 mm against 2.2–7.0 mm | calipers against micro-CT of a folded specimen (n = 1) |
| Accessory band level | 37% / 23% against 49–56% / 29–38% of bone length | different bands counted as "the" accessory band |
| Glenoid cartilage thickness | 1.4–1.5 mm (MRI, young) against 2.14 mm (sections, elderly) | method and population |
| Humeral head cartilage | 0.89 mm against 1.44–1.59 mm | embalmed specimens in the thin result |
| Capitellar cartilage | 1.08 mm (laser) against 1.4 mm (MRI) | MRI read about 0.2 mm thicker than CT arthrography in its own validation; the laser specimens were elderly and embalmed |
| Cartilage stiffness | 0.12–0.18 MPa equilibrium, 1.3–2.0 MPa rapid indentation, 0.7–15 MPa in contact models | time scale: models need the short-time response |
| Rahman 2018 contact stiffness | 126 and 105 N/mm printed | recomputing the printed formula with the printed inputs gives 123–193 N/mm; not exactly reproducible |
| Morrey and An 1983 as quoted | 31% and 54%; "32% varus and 33% valgus" for the capsule | later papers paraphrase the abstract loosely; use the abstract's own numbers |

## What exists but could not be read

| Source | What it is reported to contain | Status |
|---|---|---|
| Regan et al. 1991 | stiffness, failure load, dimensions and taut arcs of each elbow collateral ligament | abstract only |
| Schenck et al. 1994 | aggregate modulus, Poisson's ratio, permeability and thickness of capitellar and radial head cartilage | abstract only |
| Camp et al. 2019 | RCL and annular ligament footprints and distances, LUCL isometry | abstract only |
| Morrey and An 1985 | widths, lengths and origin/insertion positions of the collateral ligaments | abstract only |
| Fuss 1991 | bundle-level anatomy and tension angles | abstract only; PMC holds scanned pages |
| Fisk and Wayne 2009; Spratley and Wayne 2011; both theses | ligament and contact parameter tables, validation numbers | abstract only; thesis PDFs blocked |
| Kim and Miller 2016; Willing 2013; Rahman 2016 | model parameters and validation tables | abstract only |
| Morrey, An and Stormont 1988 | radiocapitellar force magnitudes | abstract only |
| Hayes and Hatze 1977 | passive elbow torque versus angle | not read (no abstract) |
| Wiegner and Watts 1986 | passive stiffness detail | abstract only; PMC holds scanned pages |
| Reichel and Morales 2013 | positions of the six capsular bands | abstract only |
| Spinner and Kaplan 1970 | quadrate ligament footprints | read in full in R8. Martin 1958 (n = 30, full) found no distinct quadrate ligament; see R8 section 1.2 |
| Weiss and Gardiner 2001; Blankevoort 1991; Athanasiou 1991 | ligament and contact modelling parameters, knee cartilage properties | abstract only, no numbers |
| Soslowsky 1992 | glenohumeral radii and cartilage thickness | abstract only |
| Hollister 1994; Mow reviews; Eckstein contact-pressure paper | forearm axis, cartilage properties, humeroulnar contact | not located or not fetched |

## Points to check in the brief

- The brief says the atlas has no limb ligaments. That holds for the upper limb, with one exception already in
  the plan's ledger: BodyParts3D 4.3 lists an "Interosseous membrane of right forearm" mesh (FJ1476, 1,588
  faces).
- The elbow capsule has no published mechanical properties. A capsule in the model will have to be a declared
  assumption, tuned against the restraint shares in `stability.csv`.
- Zero-load lengths of elbow ligaments are not established. A 2021 review says they "are not known" for the
  elbow; one group estimated them for its own two specimens (Rahman 2016, abstract only) and otherwise models
  set them by rule.

## Suggested next steps

1. Get the full text of Regan 1991, Schenck 1994, Camp 2019 and Morrey and An 1985 through a library. These
   four close most of the elbow gaps.
2. Download the two theses and the Fuss 1991 scan by hand in a browser and add their tables.
3. Open Z-Anatomy in Blender once to settle whether it holds upper-limb ligament meshes.
4. Ask the Carrillo authors which licence governs the forearm set before any mesh from it enters the repository.
5. Check the rows that rest on the fetch tool's extraction or on a truncated abstract (Jones 2015, Schleich
   2017, Carey 2000, and the knee result quoted from Bei and Fregly 2004 Table 3) against the PDFs.
