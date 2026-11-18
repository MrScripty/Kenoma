# R13a: brachialis and the medial head of triceps near the elbow — attachments and fibre architecture

Research round of 2026-11-17. Tissue round 10 (`tissue-round10-fibre-fields.md`, Owner's decisions 2 and 4) found that binding brachialis and the medial head of triceps down to about 2.5 cm above the joint, as Gray describes, gives fibres a few centimetres long that cross the joint. The model cannot then reach the measured fibre lengths (86 and 114 mm), and the curl fails. It also found that brachialis pennation is right at rest and too small when active, and that the biceps widens where the data say it narrows. This round asks what the literature says about those attachments and fibres, and what the model should change.

Nothing was built. No code, spec, register, chapter, plan, issue, ledger or data file was changed. No cargo was run. Proposed CSV rows and subject records are in sections 6 and 7 and were not written to `reference/`.

**How to read the labels** (as in `r10a-connective-tissue.md`):

- `full`: the methods and the parts the numbers come from were read. `abstract`: only the abstract was read, and its numbers are leads, not inputs (issue I41).
- "As quoted": a number read in one paper and attributed by it to another.
- "Computed here": this project's arithmetic.
- **(judgement)**: a reading of the evidence that no single source states.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §2.1, triceps lateral head fascicle renormalised to 2.7 µm | 9.6 cm | 9.0 cm (9.3 × 2.7/2.8; the inverse ratio was used) | `tools/research/r13/r13a_arithmetic.py` |

## Summary

1. **The 114 mm "medial head" fibre length is not a measurement of the medial head.** Murray 2000 (re-read in full this round, Methods p. 943) studied "triceps brachii (TRI, long and lateral heads)". Its lateral-head PCSA "includes the combined masses of the medial and lateral heads". Holzbaur 2005 gives TRImed the same architecture as TRIlat (11.4 cm, 9°). The tissue arm fits the medial head's conduction ratio to that number. The only direct value read is from one cadaver: 32 ± 15 mm optimal fascicle length (`ruggiero2016`, full, 104-year-old woman). Fitting the medial head to 114 mm has no data behind it.
2. **The deepest, most distal part of the medial head is a separate, short, loosely joined layer.** This is the articularis cubiti (subanconeus):
   - It was found in 20 of 20 embalmed limbs and on 20 of 20 MRIs. It is 54 ± 7 mm long, 38 ± 7 mm wide and 6 ± 2 mm thick in cadavers, and 45 ± 12 mm long on MRI (`benes2024`, full).
   - It arises from the posterior humerus just above the olecranon fossa and inserts directly on the top of the olecranon. It reaches the posterior capsule only through winding bands of connective tissue.
   - It separates from the medial head by blunt dissection.
   - Tubbs 2006 (full, 18 elbows) found deep medial-head fibres reaching the capsule in every elbow, most of them near the ulnar groove. There they compressed the capsule rather than retracting it.
   - Together with the bonded deep muscular insertion (`wegmann2022`: 138 ± 30 mm², 5.5 mm high), this is the tissue the model binds "within 2.5 cm of the joint". Its fibres are about 5 cm long, not 11.
3. **Brachialis has two heads with different fibre geometry, and its fibres run between two aponeuroses.**
   - Superficial head: lateral, with longitudinal fibres that arise higher on the humerus and lie loosely on the bone. It ends in a round tendon on the ulnar tuberosity.
   - Deep head: medial, from the middle and distal thirds, with fibres "firmly adherent" to bone. Its fibres run parallel at first, then fan obliquely into an aponeurosis on the coronoid.
   - The heads are loosely joined proximally and blended distally (`mistry2021`, full, 82 limbs; `leonello2007`, abstract, 11 limbs).
   - In vivo, brachialis fascicles are tracked between a deep and a superficial aponeurosis. They take 65 % (IQR 49–90 %) of the passive change in muscle–tendon length, and they are not slack (`thom2017`, full, 15 adults).
   - Deep fibres reach the anterior capsule in 19 of 50 elbows (`kamineni2015-brachialis`, full). Sanal 2009 (abstract) found no direct capsular connection on histology.
4. **The measured fibre lengths do fit attachments near the joint, but not as fibres from those attachments to the far bone.**
   - With 9° pennation, an 86 mm fibre projects 85 mm along the muscle *(computed here)*. A fibre that starts 25 mm above the articular margin cannot reach that length before the coronoid.
   - So the distal fibres of both muscles are short. They end on an aponeurosis or tendon that runs up inside or over the muscle, or directly on the olecranon or coronoid. The published means (10 fascicles per muscle in Murray) average over them.
   - No source read gives fascicle lengths by region for either muscle. That gap is the main open question.
5. **The pennation failure is not an attachment problem.** Herbert and Gandevia (1995, full) tested the constant-thickness planar model themselves: 30 % fibre shortening adds only about 4°, a quarter of what they saw. They measured the muscle thickening as it contracted. Reproducing 22–30° needs transverse mechanics (thickening, aponeurosis width strain, the fascial sleeve), not new origins. No new source on the biceps narrowing was found (section 4).

**Recommendation (ranked by evidence, section 5):**

1. Drop the 114 mm target for the medial head, and treat its value as unmeasured.
2. Make the distal deep medial head (articularis cubiti) its own short-fibred compartment. Bond it to bone only over the deep olecranon insertion, tie it loosely to the capsule, and let it slide under the medial head.
3. Give each region of a body its own resting fibre length, but only where the fibres end on a tendon or aponeurosis they really reach.
4. Split brachialis into superficial and deep heads, each with its own aponeurosis.
5. Leave pennation to a separate transverse-mechanics round.

## 1. Where the two muscles attach near the elbow, and how firmly

### 1.1 Brachialis

| Quantity | Value | n, subjects, method | Source (depth) |
|---|---|---|---|
| Heads | two in every limb: superficial (SH) lateral, deep (DH) medial | 82 limbs, 41 formalin-fixed cadavers, 60–90 y; dissection | `mistry2021` (full) |
| SH origin | anterior border and anterolateral shaft, around the deltoid tuberosity, lateral intermuscular septum | same | same |
| DH origin | anteromedial surface of the middle and distal thirds of the humerus | same | same |
| Origin fibre type | fleshy in 75 of 82 (91.7 %); SH tendinous in 7 (8.5 %) | same | same |
| Attachment firmness | SH fibres parallel, "loosely adherent to the bone in the proximal part"; DH fibres "firmly adherent to the underlying bone"; the heads loosely adherent to each other proximally, fibres blended distally to variable extents; in 3 limbs (3.6 %) the SH with a tendinous origin "could be easily lifted from the bone till their insertion" | same | same |
| DH insertion | fans out in the cubital fossa, then converges into an aponeurosis on the coronoid and the area below it, sometimes onto the upper ulnar tuberosity | same | same |
| SH insertion | round tendon on the ulnar tuberosity, distal to the DH in 81 of 82 (98.8 %); in 1 into the radial tuberosity with the biceps | same | same |
| Lower limit of the origin | "to within about 2.5 cm of the articular margin" | textbook | `gray1918` (full, pp. 444–445) |
| Deep fibres on the anterior capsule | 19 of 50 elbows | 50 formalin elbows, 28 donors, 81 y | `kamineni2015-brachialis` (full) |
| Deep-head fibres to the capsule ("articularis cubiti") | reported | 11 limbs | `leonello2007`, as quoted by `mistry2021` |
| Direct capsular connection on histology | none; every part of the attachment has a tendinous layer | 13 cadaveric elbows, MRI and histology | `sanal2009` (abstract) |
| Ulnar footprint | 33.3 ± 3.7 mm long, 9.6 ± 2.3 mm wide, 224 ± 67 mm² | 23 elbows | `kamineni2015-brachialis` (full; R7) |
| Coronoid tip to the bony footprint; to the capsule's insertion | 11 mm; 6.4 mm | 20 | `cage1995` (abstract; R7) |

- **Disagreement on the heads.** Ilayperuma 2019 (abstract, 240 limbs) sends the superficial head to the coronoid and the deep head to the tuberosity. Leonello, Sanal, Tagliafico and Mistry (82 limbs, full) say the reverse. The majority view is used here **(judgement)**.
- **Disagreement on the capsule.** Two sources describe fibres reaching the anterior capsule (Kamineni 19 of 50; Leonello). One histological study found no direct connection (Sanal). The posterior case (section 1.2) suggests the reconciliation: muscle tied to the capsule through loose connective tissue, not inserted into it **(judgement)**.
- **No source gives the distal origin limit in millimetres.** The atlas body reaches 12 mm below EM (R10b). Gray's 2.5 cm is the only figure.

### 1.2 Triceps, medial head, and the articularis cubiti

| Quantity | Value | n, subjects, method | Source (depth) |
|---|---|---|---|
| Deep muscle layer under the medial head | present in 20 of 20 limbs; "loosely connected with the triceps brachii muscle, specifically below the medial head"; "easily separated by blunt dissection" | 20 non-paired embalmed limbs (7 R, 13 L), elderly, sex and age not known; digital calliper 0.1 mm | `benes2024` (full) |
| Its origin and insertion | posterior humeral shaft "above the olecranon fossa"; inserts on the capsule "just above the superior margin of the olecranon and mainly on the superior portion of the olecranon" | same | same |
| Its size, cadaver | length 54 ± 7 mm (41–64), width 38 ± 7 mm (24–50), thickness 6 ± 2 mm (4–8) | same | same |
| Its size, MRI | length 45 ± 12 mm (31–60), width 36 ± 9 mm (24–47) | 20 elbows of living patients without trauma (14 M, 6 F; 35 ± 14 y, 15–66); 3 T, PD-FS, T1 | same |
| Capsular slips | in 13 of 20 (65 %): 23 ± 3 mm long (17–29), 18 ± 3 mm wide; on histology pure connective tissue | same | same |
| Connection to the capsule | fibres run parallel to the capsule "without direct contact"; joined by "winding bands of connective tissue", attached just below the posterior fat pad, with a vascular bundle between | 7 samples, H&E | same |
| Effect of pulling on it | a slight pull on the capsule above the olecranon; with more force, a tendency to extend the forearm | dissection | same |
| Deep medial-head fibres into the posterior capsule | all 18 elbows: 2–3 small attachments in 7, 4–6 in 4, more than 6 in 7; most near the ulnar groove, in 3 also near the fat pad; no separate belly | 18 formalin-fixed elbows of 9 cadavers (5 F, 4 M; 62–85 y, mean 75) | `tubbs2006subanc` (full) |
| Effect of pulling on it | "little if any retraction of the capsule" (adherent to bone); compression of the capsule instead | same | same |
| Deep (muscular) olecranon insertion of the medial head | 138 ± 30 mm², 5.5 ± 1.3 mm high, between capsule and tendon | 82 embalmed elbows | `wegmann2022` (full; R7) |
| Deep insertion with a "millimetric tendon"; cleavage plane to the superficial insertion in every specimen; medial-head fibres meet the central tendon at about 90° | qualitative | 10 fresh-frozen limbs | `barco2017` (full; R10a) |
| Medial and lateral heads end as muscle on bone under a superficial aponeurosis; never distal to the olecranon's bare area | footprint medial part 274 mm² | 22 soft-preserved arms | `kamineni2024` (full; R7) |
| Medial aponeurosis from the olecranon tip | 150 ± 17 mm; the deep medial head "muscular almost to the bone" | 54 formalin arms, elbow 90° | `wahlers2026` (full; R7) |
| A small bundle deep to the triceps, continuous with anconeus, inserting by a short aponeurosis just proximal to the triceps | 7.6 ± 0.9 mm wide at the tip; 4.1–6.0 mm thick in vivo | 10 cadaveric and 10 living elbows | `yamamoto2026` (full; R7) |
| Medial head from the whole medial septum | qualitative | 11 limbs | R10a, `k_multi_deep_fascia_septa_r10a.csv` |
| Lower limit of the humeral origin | "within about 2.5 cm of the trochlea" | textbook | `gray1918` |

- **Benes and Tubbs disagree on whether this is a separate muscle, not on what is there.** Both find short muscle fibres under the medial head, reaching the posterior capsule in every specimen. Benes calls the layer a distinct muscle, separable by blunt dissection and seen on MRI. Tubbs calls the fibres deep fibres of the medial head with no belly of their own. For a model the difference is only one of naming **(judgement)**: in both accounts there is a thin layer of short fibres, about 5 cm long. It is bonded to the top of the olecranon and loosely tied to the capsule, and its join to the medial head above it is loose.
- **Yamamoto's bundle is probably a different structure.** It is lateral and continuous with anconeus. Benes's layer is medial-central, under the medial head. Neither paper cross-references the other **(judgement)**.

### 1.3 Firmness, summarised (judgement, from the rows above)

| Interface | Evidence | State in the model |
|---|---|---|
| Brachialis DH fleshy origin on the distal humerus | "firmly adherent" (`mistry2021`) | bonded |
| Brachialis SH proximal origin | "loosely adherent" (`mistry2021`) | bonded over a narrower strip, or bonded with a compliant layer (the evidence is qualitative) |
| Brachialis SH–DH interface | loose proximally, blended distally | sliding proximally, tied distally |
| Brachialis deep fibres to the anterior capsule | 19/50; histology says not direct | not bonded to bone; at most a soft tie to the capsule |
| Medial head on the posterior shaft | fleshy origin (Gray) | bonded down to the top of the olecranon fossa |
| Articularis cubiti layer to the medial head | loose, blunt-dissectible | sliding |
| Articularis cubiti to the capsule | winding connective bands, no direct contact | soft tie (slack-capable) or none |
| Articularis cubiti and deep medial head on the olecranon | bonded muscular insertion, 138 mm², 5.5 mm high | bonded over that strip only |

## 2. Fibre lengths, paths and pennation

### 2.1 What the fibre-length targets rest on

| Muscle | Value | What it is | Source (depth) |
|---|---|---|---|
| Brachialis | 9.9 ± 1.6 cm | mean of 10 fascicles per muscle, normalised to 2.8 µm; 9 specimens. Where in the muscle the fascicles were taken is not stated in the Methods read | `murray2000` (full) |
| Brachialis | 8.6 cm | model input, "renormalised to 2.7 µm". It is not 9.9 × 2.7/2.8 = 9.5 cm *(computed here)*; it equals the lower end of Murray's range (8.6–12.2) | `holzbaur2005` (full) |
| Brachialis | 4.5 ± 3.4 cm optimal (5.8 ± 1.8 measured, sarcomere length 3.52 µm) | 1 embalmed woman, 104 y | `ruggiero2016` (full) |
| Brachialis | 12.3 cm; 9.0 cm | Amis (n = 1); An (n = 4), as quoted | `murray2000` Table 3 |
| Triceps lateral head | 9.3 ± 2.8 cm | Murray; medial head not studied | `murray2000` (full) |
| Triceps medial head | 11.4 cm | model input, identical to TRIlat | `holzbaur2005` |
| Triceps medial head | 3.2 ± 1.5 cm optimal (2.5 ± 1.0 measured, 2.10 µm) | 1 embalmed woman, 104 y | `ruggiero2016` (full) |
| Triceps medial head | not read | Langenderfer 2004 (cadavers, tabulated), An 1981, Amis 1979 are reported to have it | `langenderfer2004` (abstract), `an1981` and `amis1979` (not read) |
| Articularis cubiti | at most 45–54 mm (muscle length) | 20 cadavers, 20 MRI | `benes2024` (full) |

- **So the 86 mm target is a single choice from a range, and the 114 mm target is not measured** for the head it is applied to.
- **Holzbaur's 11.4 cm for both heads does not match Murray's lateral head either** (9.3 cm at 2.8 µm, 9.6 at 2.7 µm, *computed here*). Where Holzbaur's triceps numbers come from was not traced this round.
- **Ruggiero's lengths are short across the board** (biceps long head 4.4 cm, against Murray's 13.6 combined). One very old embalmed specimen; a lower bound, not a target **(judgement)**.

### 2.2 In vivo: lengths, length changes, pennation

| Quantity | Value | n, subjects, method | Source (depth) |
|---|---|---|---|
| Brachialis fascicles between a deep and a superficial aponeurosis; whole fascicles tracked in a 110 mm field of view | qualitative; implies resting fascicle ≲ 110 mm in that region **(judgement)** | 15 adults (7 M, 8 F; 32 ± 9 y; 1.69 ± 0.09 m; 67 ± 15 kg); two 46 mm probes in series at mid-belly; passive elbow rotation at 5°/s | `thom2017` (full) |
| Fascicle share of passive muscle–tendon lengthening, brachialis | 0.65 (IQR 0.49–0.90) | same; MTU length from Pigeon 1996 moment arms | same |
| Brachialis slack | not slack over the observed range; withdraws the 1995 claim | same | same |
| Ratio printed for brachialis in five fixed cadavers ("Δl fs / Δl mtus") | 1.34 (gastrocnemius 0.1, tibialis anterior 0.22) | 5 fixed cadavers; the column label is garbled in the XML. It is read here as fascicle to tendon slack length, unconfirmed | same, Table 1 |
| Brachialis pennation, relaxed | 9.0 ± 2.0° (6.5–12.9), independent of elbow angle | 8 adults, static ultrasound | `herbert1995` (full; in data) |
| Brachialis pennation, MVC at 90° | 24.7 ± 2.4° (22–30); small effect near full extension | same | same |
| Planar constant-thickness model | 30 % fibre shortening adds about 4°; the observed rise needs 61 % shortening; the muscle thickened | same, authors' own analysis | same |
| Brachialis pennation rise at MVC | about 50 % (from 2.02 ± 0.53, inference in R7) | 7 men | `shi2008` (full; R7) |
| Triceps medial head pennation | 9–26° (long head 15–53°); correlates with thickness (r = 0.833) | 32 men, untrained to bodybuilders; static ultrasound | `kawakami1993` (abstract) |
| Medial head fascicles under isometric extension | no significant shortening at 50 and 75 % MVC at any of 60, 90, 120° (long head shortened); no pennation change in either; long-head pennation greater | 13 men and women; extended-field-of-view ultrasound | `akima2020` (abstract) |
| Lateral head fascicle length change with extension, distal half | −15.3 ± 1.9 mm (SE); longest subject mean 75.3 mm | 11 adults | `nelson2016` (full; in data) |
| Pennation at the distal attachment, 3-D digitised cadaver muscle labelled "BR" | 3.1 ± 2.2° (0.1–10.8), 182 fascicles; classed "non-pennate" and "fusiform" | Agur laboratory digitisation; author-posted preprint | `lee2015-pa` (preprint read in full) |

- **The `lee2015-pa` row is probably not brachialis.** The preprint lists "brachialis (BR)", but calls BR fusiform and pairs it with ECRL. That describes brachioradialis, and the Agur group digitises brachioradialis. Do not use it for brachialis **(judgement)**. *Owner, 2026-11-17: confirmed; the registry note now labels the row brachioradialis.*
- **No DTI study gives numbers for brachialis or the medial head.** R10b found none, and this round's searches found only biceps tractography (fascicle lengths in figures) and the Agur cadaver digitisations, which do not include either muscle.

### 2.3 Fascicle paths and compartments

- **Brachialis.**
  - Two compartments: SH (lateral, larger, longitudinal fibres, round tendon) and DH (medial, fan-shaped, oblique fibres, aponeurosis to the coronoid). Sources: `leonello2007`, `mistry2021`, `tagliafico2013` (two distinct tendons on MRI in 25 of 30 volunteers).
  - Innervation splits too. The radial nerve supplies the inferolateral DH fibres in every limb (`leonello2007`; `mistry2021`, all 82). Leonello says these run "in a direction similar to the anconeus", forming a sling round the elbow. That is a third, small region whose fibres are not aligned with the muscle's line.
  - Ultrasound shows a deep aponeurosis as well as the superficial one (`thom2017`, Figure 1 and Methods). The deep fibres therefore do not all arise from bare bone along their whole run **(judgement)**.
- **Triceps medial head.**
  - Its main mass ends on the deep surface of the common tendon. It reaches that surface through the medial aponeurosis (150 mm) and a millimetric deep tendon, meeting the central tendon at a steep angle (Barco: about 90°).
  - Its deepest distal part ends as muscle on the olecranon (138 mm²).
  - The articularis cubiti lies under it, about 5 cm long, inserting on the top of the olecranon and tied to the capsule.

## 3. Can 86–114 mm fibres sit on attachments near the joint?

**Yes, but only if those fibres do not run from the near-joint attachment to the far bone.** The arithmetic *(computed here)*:

- In a planar pennate muscle, a fibre of length L at pennation α spans L sin α across the muscle (thickness) and L cos α along it.
- Brachialis, 86 mm at 9°: thickness 13.5 mm, along 85 mm. Murray's mean, 99 mm: thickness 15.5 mm, along 98 mm.
- Measured brachialis thickness on its own: 5.7 ± 0.7 mm at 65 % and 11.1 ± 1.5 mm at 75 % of acromion–cubital-fossa distance (`attarieh2025`, young men). Sustained 20 % MVC: 27.7 ± 5.7 mm (`rudroff2008`, abstract, site not stated). A 13–16 mm deep layer between humerus and superficial aponeurosis is consistent with the distal arm.
- A fibre that ends on the superficial aponeurosis at 9° must begin about 85 mm proximal to where it ends.
- The fibres that start lowest (about 25 mm above the articular margin, Gray) end on the DH aponeurosis or SH tendon within about 30–60 mm. The coronoid tip lies close to the joint, and the bony footprint runs 11–37 mm below it (Cage). Those fibres must therefore be shorter than the mean, steeper, or both.

The same holds behind the joint, and there it is measured:

- The deepest distal medial-head fibres form a layer 45–54 mm long (Benes).
- The main medial head's distal fibres end on an aponeurosis that runs 150 mm up from the olecranon (Wahlers), not on the olecranon itself.

**What the literature supports (judgement):**

1. **Fibre length varies by region within each muscle.** It is shortest in the distal, near-joint fibres. The published means average 10 fascicles, and no regional values exist for these two muscles.
2. **Most distal fibres end on an internal tendon or aponeurosis that runs proximally into or over the belly**, not on the far bone. Only a thin deep layer inserts as muscle on bone near the tip: the medial head's deep insertion, the articularis cubiti, and the brachialis DH fibres into the coronoid aponeurosis.
3. **That near-joint layer is short (about 5 cm), and loosely coupled** to the capsule and to the muscle above it.

**Why round 10's own-lengths variant still failed (judgement, not measured).** The articularis cubiti inserts on the olecranon at roughly 15 mm from the flexion axis. Over 0–120° (2.1 rad) its length changes by about 15 × 2.1 ≈ 31 mm *(computed here; the radius is an estimate, not a measurement)*. On a 45–54 mm muscle that is a 57–69 % range, about ±30 % around the middle of the range.

That is within the sarcomere range (about 2.0–3.6 µm). But it lies well up the passive curve the model uses for whole-muscle fibres, which is fitted to whole-muscle data. Real fibres of this layer may be slack-tolerant: the capsular bands are "winding", and Tubbs found the capsule compressed, not pulled. Two things are not measured:

- the sarcomere length of the layer at any angle;
- the layer's passive stiffness.

A model that gives these fibres 114 mm, or their own path with the whole-muscle passive law, has no data on its side either way.

## 4. Biceps: widening where the data say it narrows

- No new source was found this round. The only width data remain `akagi2011` (abstract; thickness up, width down at every site, 11 young men, 30 % MVC) and `zhong2008` (full; the core thickens in-plane, the anterior surface shortens uniformly).
- A 2025 conference abstract (Sueltz et al., ICORR, 3-D ultrasound shape model of the biceps) was seen in search results and not read. Its abstract says active deformation shows mainly as cross-section size, passive as shape. It is a lead only and is not registered here.
- What could make a muscle narrow while it thickens **(judgement, from sources already registered)**:
  - transverse stiffness of the aponeurosis that is direction-dependent (`azizi2009biax`, full: transverse strain about 4 × longitudinal in active turkey muscle);
  - cutting the aponeurosis changes gearing at high force (`eng2018`, full);
  - the brachial fascia and neighbouring muscles as a sleeve (R10a);
  - a base material that is anisotropic (`ryan2020`, `rahemi2015`, both full).
- None is measured for the human biceps. Like brachialis pennation, this belongs to a transverse-mechanics round, not to attachments.

## 5. What the model should change, ranked by evidence

| Rank | Change | Evidence | Strength |
|---|---|---|---|
| 1 | **Stop fitting the medial head to 114 mm.** Record its optimal fibre length as unmeasured, with bounds: 32 ± 15 mm (one cadaver) to about 93–96 mm (the lateral head). Let the field's conduction ratio for the medial head be set by its own geometry (k = 1, or the brachialis value), not by this target | `murray2000` Methods (full); `holzbaur2005`; `ruggiero2016` | strong (it is a fact about the data, not anatomy) |
| 2 | **Split off the distal deep medial head (articularis cubiti) as its own compartment.** Origin: posterior humerus just above the olecranon fossa, about 50 × 37 × 6 mm. Insertion bonded only on the top of the olecranon (the 138 mm², 5.5 mm-high deep insertion, between capsule and tendon). A soft, slack-capable tie to the posterior capsule or none. Sliding (frictionless contact) against the medial head above it. Fibres parallel to its length, own resting length about the layer's length | `benes2024`, `tubbs2006subanc`, `wegmann2022`, `barco2017`, `madsen2006` (abstract) | strong for the structure (two full texts with MRI and histology, plus footprints); no data on its sarcomere length or passive stiffness |
| 3 | **Per-region resting fibre lengths only where fibres end on a real tendon.** Distal fibres that end on the medial aponeurosis (150 mm), on the brachialis DH aponeurosis or on the SH tendon get their own path length. No fibre runs from a near-joint origin across the joint to bone, except the articularis cubiti and the DH fibres into the coronoid aponeurosis | `wahlers2026`, `kamineni2024`, `mistry2021`, `leonello2007` (abstract), arithmetic of section 3 | moderate (anatomy full; regional fibre lengths unmeasured) |
| 4 | **Brachialis as two compartments.** SH lateral: longitudinal fibres, bonded to bone over a narrow strip proximally, ending in a round tendon distal on the ulnar tuberosity. DH medial: fan, bonded firmly over the distal anteromedial shaft, ending in a coronoid aponeurosis. SH–DH interface sliding proximally, tied distally. Optionally a third small inferolateral DH region | `mistry2021` (82 limbs), `leonello2007`, `tagliafico2013`, `sanal2009` | moderate (consistent descriptions; no measured head volumes or fibre lengths; one dissenting abstract) |
| 5 | **Anterior capsule: no bone binding of brachialis below Gray's 2.5 cm.** At most a soft tie to the capsule | `kamineni2015-brachialis` (19/50), `sanal2009` (no direct connection), `cage1995` | moderate; the dissent is on directness, not on whether |
| 6 | **Septal origins** (medial head along the whole medial septum) should end, like the bony ones, on fibres that reach the medial aponeurosis, not the olecranon | R10a rows (full); no fibre data | weak (anatomy qualitative) |
| 7 | **Active pennation and thickening; biceps width.** Not an attachment change: transverse mechanics. Targets: brachialis 9 → 22–30° (herbert1995), thickening (herbert1995 p. 530; `rudroff2008` abstract), biceps width falling (akagi2011, abstract) | section 2.2 and 4 | strong that attachments are not the cause; no human data on the mechanism |

**Cheapest test first (judgement).** Rank 1 changes one number in the spec. Rank 2 can first be tried without a new body: unbind the posterior humerus within about 50 mm of the olecranon tip (the layer's length) and let those cubes slide, keeping the 138 mm² olecranon bond. If the relaxed medial head then pulls at 90–110° about what it pulled with its old origin (13–16 N; its line muscle about 9 N at the curl's end), not the 217–256 N of round 10, the deep layer was the cause. A separate body with its own fibre law comes after.

### What to measure or read next

1. Regional fascicle lengths of brachialis (SH, DH, distal DH) and of the medial head (superficial, deep, septal), cadaver or ultrasound. None was found.
2. Langenderfer 2004's table (medial head and brachialis architecture, laser-diffraction sarcomere lengths, 120 per muscle). Paywalled; the most direct missing data.
3. The sarcomere length of the articularis cubiti at a known angle.
4. Kawakami 1993 and Akima 2020 full texts (medial head pennation and fascicle length in vivo).
5. Akagi 2011 full text (J-STAGE; per-site biceps width).

## 6. Proposed CSV rows

Proposed file `reference/measurements/k_multi_distal_attachments_r13a.csv`, in R10a's long format (`quantity, group, value, unit, spread, spread_type, n, condition, locator, read_depth, note, source_id`). Not written.

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
articularis cubiti (deep layer under the medial head) length,cadaveric,54,mm,7,SD,20,"20 non-paired embalmed limbs (7 R, 13 L), elderly, sex and age unknown; digital calliper 0.1 mm; joint position not stated","Results 3.1",full,range 41-64 mm; origin posterior humeral shaft above the olecranon fossa; insertion capsule above the olecranon and mainly the superior olecranon,benes2024
articularis cubiti width,cadaveric,38,mm,7,SD,20,as above,"Results 3.1",full,range 24-50 mm,benes2024
articularis cubiti thickness,cadaveric,6,mm,2,SD,20,as above,"Results 3.1",full,range 4-8 mm,benes2024
articularis cubiti length on MRI,living,45,mm,12,SD,20,"20 elbows without trauma (14 M, 6 F; 35.3 +/- 14.3 y, 15-66); 3 T PD-FS and T1-TSE","Results 3.3",full,range 31-60 mm; width 36 +/- 9 mm (24-47),benes2024
articularis cubiti capsular slips prevalence,cadaveric,65,%,,none,20,as for cadaveric rows,"Results 3.1",full,13 of 20; slips 23 +/- 3 mm long (17-29) and 18 +/- 3 mm wide (11-21); histology: connective tissue only,benes2024
articularis cubiti connection to the capsule,cadaveric,winding bands of connective tissue; muscle parallel to the capsule without direct contact; a vascular bundle between,qualitative,,not applicable,7,"7 of the 20 limbs, H&E, 4 um sections","Results 3.2",full,the bands attach just below the posterior intra-articular fat pad,benes2024
articularis cubiti coupling to the medial head,cadaveric,loosely connected; easily separated by blunt dissection,qualitative,,not applicable,20,as for cadaveric rows,"Results 3.1",full,,benes2024
deep medial-head fibres into the posterior capsule,cadaveric,present in all; 2-3 attachments in 7 sides; 4-6 in 4; more than 6 in 7,qualitative,,not applicable,18,"18 formalin-fixed elbows of 9 cadavers (5 F, 4 M; 62-85 y, mean 75)",Results,full,most near the groove for the ulnar nerve; in 3 also near the fat pad; no separate belly; arise from the part of the medial head with its own olecranon insertion,tubbs2006subanc
effect of pulling the deep medial-head fibres on the posterior capsule,cadaveric,little if any retraction; compression of the capsule,qualitative,,not applicable,18,as above,Results,full,capsule adherent to bone with little redundancy,tubbs2006subanc
brachialis heads,cadaveric,two heads in all (superficial lateral; deep medial),qualitative,,not applicable,82,"82 limbs of 41 formalin-fixed cadavers, 60-90 y; dissection, 2015-2019",Results (Origin),full,SH from anterior border and anterolateral shaft around the deltoid tuberosity and lateral septum; DH from anteromedial middle and distal thirds,mistry2021
brachialis origin fibre type,cadaveric,91.7,%,,none,82,as above,Results (Origin),full,fleshy in 75; SH tendinous in 7 (8.5 %); deltoid fibres merging in 1,mistry2021
brachialis fibre course and bone adherence by head,cadaveric,"SH fibres parallel, loosely adherent to bone proximally; DH fibres parallel then oblique into an aponeurosis, firmly adherent to bone; heads loosely joined proximally, blended distally",qualitative,,not applicable,82,as above,Results (Origin),full,in 3 (3.6 %) the tendinous SH lifted off the bone to its insertion,mistry2021
brachialis insertion by head,cadaveric,"DH fans in the cubital fossa and inserts by an aponeurosis on the coronoid and below, sometimes the upper ulnar tuberosity; SH round tendon on the ulnar tuberosity distal to DH",qualitative,,not applicable,82,as above,Results (Insertion),full,SH distal to DH in 81 (98.8 %); in 1 SH joined the biceps tendon to the radial tuberosity,mistry2021
brachialis radial-nerve supply to inferolateral fibres,cadaveric,100,%,,none,82,as above,Results (Nerve supply),full,agrees with leonello2007 (abstract),mistry2021
brachialis fascicle share of passive muscle-tendon lengthening,living,0.65,ratio,0.49 to 0.90,IQR,15,"15 adults (7 M, 8 F; 32 +/- 9 y; 1.69 +/- 0.09 m; 67 +/- 15 kg); two 46 mm linear probes in series at mid-belly; elbow rotated passively at 5 deg/s; MTU length from Pigeon 1996","Abstract; Results; Table 1",full,median; fascicles end on deep and superficial aponeuroses; not slack over the observed range (withdraws herbert1995's slack claim),thom2017
brachialis printed ratio for five fixed cadavers,cadaveric,1.34,ratio,,none,5,5 fixed cadavers,Table 1,full,column printed as 'delta l fs / delta l mtus' (garbled); read here as fascicle to tendon slack length; gastrocnemius 0.1 and tibialis anterior 0.22 on the same row,thom2017
triceps medial head pennation range,living,9 to 26,deg,,range,32,"32 men, untrained to bodybuilders; B-mode ultrasound",Abstract,abstract,long head 15-53 deg; medial head thickness-pennation r = 0.833,kawakami1993
triceps medial head fascicle shortening in isometric extension,living,none significant,qualitative,,not applicable,13,"13 men and women; 50 and 75 % MVC at 60, 90, 120 deg; extended-field-of-view ultrasound",Abstract,abstract,long head shortened at 60 deg (50 and 75 %) and at 90 deg (75 %); no pennation change in either head,akima2020
triceps heads studied in Murray 2000,cadaveric,long and lateral heads only,qualitative,,not applicable,10,10 unembalmed limbs of 9 cadavers,"Methods, p. 943",full,lateral-head PCSA uses combined medial and lateral masses; no medial-head fascicle length exists in this source,murray2000
```

### Proposed subject records (for `reference/measurements/subjects/`)

```toml
[benes2024]
source = "benes2024"
tables = ["k_multi_distal_attachments_r13a"]
provenance = "primary"
read = "full"
n_subjects = "20 cadaveric limbs (donors not counted); 20 living patients"
n_specimens = 40
subject_type = ["cadaveric embalmed", "living"]
age_y = { mean = 35.3, sd = 14.3, min = 15, max = 66, note = "MRI patients only; cadaver ages not known ('elderly')" }
height_m = "not reported"
body_mass_kg = "not reported"
bmi = "not reported"
body_fat_percent = "not reported"
sex = { male = 14, female = 6, unit = "subjects", note = "MRI patients; cadaver sex not known" }
side = "cadavers 7 right, 13 left; MRI 9 right, 11 left"
dominance = "not reported"
condition = "cadavers without discoloration, scars or deformity; MRI read as without trauma or degenerative disease"
preparation = "formaldehyde-embalmed, kept in ethanol; triceps cut about 10 cm above the olecranon and reflected"
method_class = ["cadaver dissection measurement", "histology", "in vivo imaging"]
method_detail = "digital calliper (0.1 mm) for length, width and thickness; H&E histology of 7 blocks; 3 T MRI (PD-FS, PDw-TSE, T1-TSE) measured in PACS"
basis = "Methods 2.1-2.3 (Europe PMC full text XML, PMC10734650)"

[tubbs2006subanc]
source = "tubbs2006subanc"
tables = ["k_multi_distal_attachments_r13a"]
provenance = "primary"
read = "full"
n_subjects = 9
n_specimens = 18
subject_type = ["cadaveric embalmed"]
age_y = { mean = 75, sd = "not reported", min = 62, max = 85 }
height_m = "not reported"
body_mass_kg = "not reported"
bmi = "not reported"
body_fat_percent = "not reported"
sex = { male = 4, female = 5, unit = "donors" }
side = "both sides of each donor"
dominance = "not reported"
condition = "no previous surgical incisions on the upper extremity"
preparation = "formalin-fixed; prone; triceps transected at mid-humerus and reflected; capsule distended with saline"
method_class = ["cadaver dissection measurement"]
method_detail = "dissection and counting of attachment sites; manual traction on the deep fibres"
basis = "Material and methods (publisher PDF)"

[mistry2021]
source = "mistry2021"
tables = ["k_multi_distal_attachments_r13a"]
provenance = "primary"
read = "full"
n_subjects = 41
n_specimens = 82
subject_type = ["cadaveric embalmed"]
age_y = { mean = "not reported", sd = "not reported", min = 60, max = 90 }
height_m = "not reported"
body_mass_kg = "not reported"
bmi = "not reported"
body_fat_percent = "not reported"
sex = "not reported"
side = "not reported"
dominance = "not reported"
condition = "excluded: deformity, congenital defects, upper-limb surgery"
preparation = "10 % formalin; routine first-year dissection"
method_class = ["cadaver dissection measurement"]
method_detail = "gross dissection of origin, insertion, innervation and slips; descriptive statistics only"
population = "Vadodara, India"
basis = "Materials and methods (publisher PDF)"

[thom2017]
source = "thom2017"
tables = ["k_multi_distal_attachments_r13a"]
provenance = "primary"
read = "full"
n_subjects = 15
n_specimens = "15 living arms; 5 fixed cadavers for the slack-length ratio"
subject_type = ["living", "cadaveric, preservation not reported"]
age_y = { mean = 32, sd = 9, min = "not reported", max = "not reported" }
height_m = { mean = 1.69, sd = 0.09, min = "not reported", max = "not reported" }
body_mass_kg = { mean = 67, sd = 15, min = "not reported", max = "not reported" }
bmi = "not reported"
body_fat_percent = "not reported"
sex = { male = 7, female = 8, unit = "subjects" }
side = "left"
dominance = "not reported"
condition = "healthy, recreationally active"
preparation = "not applicable"
method_class = ["in vivo imaging", "in vivo dynamometry"]
method_detail = "Cybex dynamometer rotating the elbow at 5 deg/s; two 46 mm linear probes in series over mid-belly; fascicles tracked by cross-correlation; MTU length from published moment arms"
basis = "Methods (Europe PMC full text XML, PMC5727281)"
```

Records for `kawakami1993` and `akima2020` would carry `read = "abstract"` and `"not read"` in every field the abstract does not give. `murray2000` already has a record; it would add the new table to its `tables`.

## 7. Book, labs and Lean

### Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| "Where a fibre ends" | A fibre's length is set by the two surfaces it runs between: bone, aponeurosis or tendon. A muscle's published "fibre length" is a mean over a few fascicles, and the near-joint fibres are the shortest. Planar pennate geometry: thickness = L sin α, along-axis = L cos α | the pennation and PCSA material of the muscle chapters; the line muscle's optimal fibre length |
| "Muscles that pull on capsules" | Articularis cubiti and the brachialis capsular fibres: short layers loosely tied to a joint capsule. Bonded versus tied versus sliding, and why the loose tie matters for joint motion | R7/R8 material on the capsule and footprints; contact |
| "What a data table really measured" | Tracing a model input to its source: the medial head's 114 mm comes from another head | the data appendix and sources conventions |

### Proposed labs

1. **Fibre length against attachment.** The reader drags the lowest origin of a planar pennate muscle (thickness t, aponeurosis length A, pennation α) toward the joint. The lab shows each fibre's length and its change of length from 0° to 120° for a given moment arm.
   - It shows that near-joint fibres must be short. Ending them on bone across the joint makes their strain range explode; ending them on an aponeurosis does not.
   - Compute: a few hundred line segments; trivial in WASM.
2. **Bonded, tied or sliding.** A 2-D strip of muscle (about 2,000 linear triangles) over a hinge, with its deep layer either bonded, tied by soft springs or sliding. The reader flexes the joint and reads the passive pull at the far tendon.
   - It shows the round-10 failure in miniature, and the fix of ranks 2 and 5.
   - Compute: about 2,000 elements, a Newton solve per frame, about 1 MB; fine in WASM at interactive rates.

### Proposed Lean statements

- **Can be proved.** For a straight fibre between two parallel planes at distance t, at angle α to them, L = t / sin α. For fixed t, the along-plane span L cos α = t cot α is decreasing in α on (0, π/2).
  - Corollary: under constant thickness, a fibre that shortens by a fraction s rotates to sin α' = sin α / (1 − s). That is Herbert and Gandevia's planar bound.
  - Lemma: with α = 9° and s = 0.3, α' < 13.1°, so a planar muscle cannot reach 22°. The numeric bound is checked with interval arithmetic.
- **Can be proved.** The length change of a fibre attached at radius r from a revolute axis, wrapping a circular arc, over Δθ is r Δθ. So its relative strain range is r Δθ / L.
- **Must be tested, not proved.**
  - That the real distal fibres are short: an empirical claim, checked against benes2024 and future regional data.
  - That splitting off the deep layer restores the curl: a simulation test, run as in round 10, with the relaxed medial head's pull at 90–110° compared with its line muscle.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `benes2024` (new) | Beneš M, Novotný T, Kachlík D, Uhlík J, Kunc V (2024). Does the articularis cubiti muscle really exist? Journal of Anatomy 244(1):96–106 | 10.1111/joa.13943; PMC10734650 | CC BY-NC-ND | full (Europe PMC XML: Methods, Results) |
| `tubbs2006subanc` (new; `tubbs2006` is taken by the quadrate-ligament paper) | Tubbs RS, Oakes WJ, Salter EG (2006). The subanconeus muscle. Folia Morphologica 65(1):22–25 | https://journals.viamedica.pl/folia_morphologica/article/view/16115 | not stated (publisher's free PDF) | full |
| `mistry2021` (new) | Mistry PN, Rajguru J, Dave MR (2021). An anatomical insight into the morphology of the brachialis muscle and its clinical implications. International Journal of Anatomy, Radiology and Surgery 10(2):AO16–AO20 | 10.7860/IJARS/2021/46128:2625 | open access (DOAJ); licence not checked | full |
| `thom2017` (new) | Thom JM, Diong J, Stubbs PW, Herbert RD (2017). Passive elongation of muscle fascicles in human muscles with short and long tendons. Physiological Reports 5(23):e13528 | 10.14814/phy2.13528; PMC5727281 | CC BY | full (Europe PMC XML) |
| `kawakami1993` (new) | Kawakami Y, Abe T, Fukunaga T (1993). Muscle-fiber pennation angles are greater in hypertrophied than in normal muscles. Journal of Applied Physiology 74(6):2740–2744 | 10.1152/jappl.1993.74.6.2740 | not stated | abstract |
| `akima2020` (new) | Akima H, Maeda H, Koike T, Ishida K, Ando R (2020). Comparison of fascicle behaviors between superficial and deeper muscles of triceps brachii during isometric contractions. Journal of Electromyography and Kinesiology 54:102452 | 10.1016/j.jelekin.2020.102452 | not stated | abstract |
| `murray2000` | Murray WM, Buchanan TS, Delp SL (2000). J Biomech 33(8):943–952 | registry | registry | full (Methods re-read this round) |
| `holzbaur2005` | registry | registry | registry | full (data file) |
| `ruggiero2016` | registry | registry | registry | full (data file) |
| `lee2015-pa` | Lee D, Li Z, Sohail QZ, Jackson K, Fiume E, Agur A (2015). CMBBE 18(13):1474–1484 | https://www.cs.toronto.edu/pub/reports/na/Lee.PA.2014.pdf (author-posted preprint, v4.1, Feb 2014) | author's copy | now full (preprint); the registry says abstract. Its "BR" is probably brachioradialis |
| `herbert1995`, `wegmann2022`, `barco2017`, `kamineni2024`, `kamineni2015-brachialis`, `wahlers2026`, `yamamoto2026`, `gray1918`, `nelson2016`, `attarieh2025`, `zhong2008`, `azizi2009biax`, `eng2018`, `ryan2020`, `rahemi2015` | registry | registry | registry | full (registry) |
| `leonello2007`, `sanal2009`, `ilayperuma2019`, `madsen2006`, `cage1995`, `rudroff2008`, `akagi2011`, `langenderfer2004` | registry | registry | registry | abstract (registry) |
| `shi2008`, `tagliafico2013` | registry | registry | registry | full (registry; values via R7) |
| `an1981`, `amis1979` | registry | registry | registry | not read |

Seen and not registered: Sueltz et al. 2025, ICORR abstract on biceps shape under ultrasound (https://hrelab.mech.utah.edu/publication/2025-icorr-sueltz-abstract/); Li and Tong 2005, IEEE EMBC, brachialis architecture against elbow angle (title only).
