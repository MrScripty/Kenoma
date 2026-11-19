# R21a: the serratus anterior's fibre lengths

Written 2026-11-19 on `feature/accurate-arm-baseline` at d8021c61, for the lead of round 21. It follows `shoulder-round3.md` (sections 4 and 6), which left the lower serratus at **1.59** of its optimal fibre length at rest. Every number marked *computed here* comes from `tools/research/r21/r21a_serratus_fibres.py` (76 of 76 values match).

## Summary

- **The measured source is open after all.** Klein Breteler's cadaver (`kleinbreteler1999`, paywalled; cite through the CC0 deposit `veeger2024-4tu` as `kleinbreteler1996`) is published in full as a CC0 deposit on 4TU.ResearchData (Veeger and van der Helm 2024). It holds her 1996 research report, with every serratus part's sarcomere lengths, fibre bundle lengths, tendon length and muscle length (Table C2), and the Delft model's parameter file for the same body. The deposit also holds the VU study of seven cadavers (`veeger1991`). DAS3's serratus fibres are this cadaver's, to the digit (*computed here*).
- **Measured lower serratus** (parts 1–3 of 12, ribs to the inferior angle; one embalmed man of 56): optimal fibre length **16.43 cm** (PCSA-weighted), tendon 0.7–2.5 cm, muscle length **16.5–18.1 cm**. With the arm 6° from the side, its sarcomeres put the fibres at **0.95–0.97** of optimal. The model has 6.26 cm and 1.59.
- **The atlas path is too short, not the fibres too long.** The model's lower line is 105 mm at rest; Klein Breteler's three lower parts are 15.4–16.0 cm straight and 16.5–17.2 cm wrapped round her thorax ellipsoid. In six VU cadavers the two lowest elements are 149–227 mm straight (mean 173). The model's rib attachment sits only **2.8 cm below** the scapular one, against 8.9 cm in Klein Breteler's lowest part, and 13° further back (*computed here*).
- **No tendon slack rescues the atlas path.** Its 83 mm excursion is 1.33 times the bounded fibre. To put the bounded fibre at 0.96 at rest needs a 47.7 mm tendon, which is 22 mm longer than the shortest path. The measured 16.43 cm fibre on the atlas path would sit at 0.33–0.72, all on the ascending limb.
- **Recommendation.** Use the measured fibres unbounded: lower **16.43 cm**, middle **11.02 cm** (parts 4–9), upper **8.47 cm** (parts 10–12). The middle and upper fit their atlas paths as they are (0.90–1.01 and 0.71–1.12). The lower needs its rib attachment moved forward and down, so that the path at rest is about **157 mm**: 52 mm longer than now, with a 7 mm tendon. Then it runs 0.52–0.98 over the model's ranges (*computed here*, rigid tendon, the model's pennation).
- **Open questions for the owner.**
  - Moving the lower origin is a change to the atlas-derived path. Where to put it: from the Klein Breteler or VU attachments, or from the atlas surface's lowest digitations?
  - The deposit's licence is CC0, but one of the VU pages inside it still carries a 1999 "non-commercial use only" notice. Section 5 has the detail.
  - Embalmed sarcomere lengths, from one 56-year-old man, are the only measured operating length. No ultrasound or MRI serratus fascicle study was found.

*Plain words.* **Optimal fibre length**: the fibre length at which a muscle pulls hardest. **Sarcomere**: the repeating contractile unit; its measured length over 2.7 µm (the optimum) gives how stretched a fibre was. **Tendon slack length**: the tendon's unloaded length; path length less fibre length less slack is what the fibres must absorb. **Excursion**: how much the muscle-tendon path shortens or lengthens over a motion.

## 1. What the model does now

**The rule** (`crates/arm_builder/src/girdle_muscles.rs`, `fibre_share_of_path`). Each serratus part starts from DAS3's fibre length (`chadwick2014`, force-weighted over its elements).

- The builder measures the part's atlas path over the shoulder's ranges with the girdle moving, and takes the middle of that range.
- If DAS3's fibre is longer than a share of that middle, the fibre takes the share instead. The share is DAS3's own fibre share of the muscle-tendon length (`L0/(L0+Ls)`).
- The tendon slack is then set so that the fibres are at 1.0 of optimal at the middle, with pennation 16.8° (`ruggiero2016`) and never under 1 mm.

The rule bounds all three parts:

| Part | Path over the ranges (mm) | Middle (mm) | Share | DAS3 fibre (cm) | Model fibre (cm) | Fibre at the ends (of optimal) |
|---|---|---|---|---|---|---|
| superior | 55.9–92.3 | 74.1 | 0.971 | 9.45 (serr_ant12 alone) | **7.19** | 0.76–1.24 |
| middle | 95.1–107.8 | 101.5 | 0.93 | 10.4 (serr_ant_4–11) | **9.43** | 0.94–1.06 |
| inferior | 25.6–108.6 | 67.1 | 0.933 | 16.4 (serr_ant_1–3) | **6.26** | 0.41–1.65 |

The fibre-at-the-ends column is *computed here* with the rigid-tendon geometry of `biomech::muscle::unit`: fibre = hypot(path − slack, L0 sin α₀) / L0.

- **The lower part.** Its 1.59 at rest means a path of **105.0 mm** at rest (*computed here*). Its excursion is 83 mm, **1.33 times** its fibre.
- **A provenance slip.** The superior part's note says "serr_ant_10 to _12" but uses serr_ant12 alone (9.45 cm). The force-weighted mean of 10–12 is 8.47 cm. The middle's "serr_ant_4 to _11" includes 10 and 11 as well, so two elements are counted in both parts (*computed here*).

## 2. Measured fibre lengths, sarcomeres and muscle lengths

### 2.1 Klein Breteler's cadaver (l1091r), read in full

- **Source.** `kleinbreteler1996`: Klein Breteler MD (1996), *Measuring muscle and joint geometry parameters for a shoulder model*, VU Amsterdam research report, 95 scanned pages. It is in the CC0 deposit `veeger2024-4tu` (Leiden.zip). Read in full where used: abstract, methods 2.1.3–2.2.1, Tables 2, 3, C1, C2 and Fig. D1.
- **Subject.** Right shoulder of one embalmed man of 56 (the report's abstract; `arm-model.toml` records 57 from the 2006 elbow paper).
- **Method.** Muscles were divided into 2–15 parts; serratus anterior into 12, numbered caudal to cranial (Table 3).
  - Three fibre bundles per part were measured with a ruler, and their sarcomere lengths by laser diffraction.
  - Optimal fibre length = mean bundle × 2.7 µm / mean sarcomere length.
  - Tendon length = measured muscle length − fibre length (it is not measured directly).
- **The posture.** The humerus is 6.4° from the anatomical position (Table 2, *computed here*), so the arm is at the side.
- **Checks.**
  - The Delft parameter file `l1091_2024.dsp` (same deposit) holds the same optimal lengths to within 0.005 cm for all 12 parts.
  - DAS3's 12 serratus elements equal the dsp's to the digit.
  - The dsp gives pennation 0 for every part (*computed here*).

| Part (Webb's division) | Parts | Optimal fibre (cm) | Bundles measured (cm) | Sarcomere (µm) | Fibre at the measured posture (of optimal) | Tendon (cm) | Muscle length measured (cm) |
|---|---|---|---|---|---|---|---|
| lower, ribs to inferior angle | 1–3 | **16.43** (16.22–16.67) | 14.4–17.1 | 2.57–2.63 | **0.96** (0.95–0.97) | 1.18 (0.7–2.5) | 17.1 (16.5–18.1) |
| middle, to the medial border | 4–9 | **11.02** (8.00–12.89) | 6.5–16.1 | 2.43–3.33 | 1.09 (0.90–1.23) | 0.53 (0–1.1) | 12.4 (7.9–15.7) |
| upper, to the superior angle | 10–12 | **8.47** (6.60–9.45) | 6.5–8.6 | 2.20–2.77 | 0.89 (0.81–1.03) | 0.16 (0–0.5) | 7.4 (7.3–7.5) |

- **How the table is made.** Values are PCSA-weighted with the dsp's PCSA (*computed here*); ranges are over parts.
- **Which parts are which.** The scapular ends in the dsp settle the grouping: parts 1–3 end at the inferior angle, 4–9 along the medial border and 10–12 at the superior angle. This matches `webb2018`'s three divisions (judgement).
- **Part 4** has one sarcomere reading of 3.9 µm, which raises its mean to 3.33.

### 2.2 Other sources

| Source | Subjects | What it gives | Read |
|---|---|---|---|
| `veeger1991` via `veeger2024-4tu` (VU study) | 7 cadavers: K1–K7, 5 M / 2 F, 70–90 y (mean 80.0), 164–182 cm | Serratus mass (left) 152–270 g, mean 198. Six origin-to-insertion lines per right shoulder (mm), K3 missing; no fibre lengths | full for these tables (*computed here*) |
| `webb2018` | 8 formalin-embalmed muscles | Three divisions; fascicle angle to the vertical 29°, 90° and 59°; PCSA 1.3, 2.2 and 3.0 cm² (upper, middle, lower). Fascicle lengths were measured but are not in the abstract | abstract (author copy on eprints.soton.ac.uk blocked to automated access) |
| `smith2003-serratus` | 13 sides of 8 cadavers (3 F, 5 M) | Upper serratus "length" 6.9 ± 1.2 cm (4.8–9.0); this is the muscle's length, not a fascicle's | abstract |
| `ruggiero2016` (registered CSV) | 1 embalmed woman, 104 y | Whole serratus: fascicle 3.5 cm, sarcomere 3.06 µm, optimal 3.1 cm | full (registered). An outlier against the others (judgement: fascicles not followed end to end) |
| `seth2019` model (CC BY) | from Klein Breteler | inferior 15.87, middle 15.38, superior 9.45 cm; slack 0, 1.2, 0 cm | full (model file) |
| `hamada2008`, `nasu2012` | 70 sides of 35 cadavers; 10 sides of 5 cadavers | Three parts, their innervation and direction; no lengths in the abstracts | abstract |
| Ultrasound or MRI fascicle length of serratus anterior | — | **none found** (Europe PMC and web searches) | — |

## 3. Is the atlas path too short?

Yes, by about half. All lengths below are *computed here*.

| Lower serratus | Straight (cm) | Path (cm) | Rib end below the scapular end (cm) | Bearings from forward, rib / scapula |
|---|---|---|---|---|
| Model (atlas), at rest | 11.1 | **10.5** (105.0 mm) | **2.8** | 93° / 138° |
| Klein Breteler part 1 | 15.8 | 16.5 wrapped (her model: 16.2; measured muscle 18.1) | 8.9 | 80° / 138° |
| Klein Breteler part 2 | 16.0 | 17.2 (17.0; 16.8) | 6.8 | — |
| Klein Breteler part 3 | 15.4 | 17.2 (17.0; 16.5) | 3.8 | — |
| VU, 6 cadavers, 2 lowest elements each | 14.9–22.7 (mean 17.3) | — | — | — |

- **Wrapped lengths** come from a taut string relaxed outside the dsp's thorax ellipsoid. They are within 0.3 cm of Klein Breteler's own modelled lengths, which checks the method.
- **Where the difference is.** The scapular end agrees in bearing (138°). The atlas rib end is higher (2.8 against 3.8–8.9 cm below) and further back (93° against 80°).
  - **Origin.** The model's origin is the area-centre of the atlas surface's contact with ribs 4–9, taken where each rib is furthest from the insertion and then pushed out to the gliding surface. That centre lies near the mid-axillary line at the level of the inferior angle.
  - **Measured.** The lower digitations of ribs 4–8/9 (`webb2018`) are lower and further forward (judgement, from the dsp and C1 coordinates).
- **Excursion.**
  - Klein Breteler's simulated abduction (Fig. D1, read by eye, ±1 cm) takes the lower parts from about 16 cm at the side to about 9.5–11 cm at 180°, about 6 cm.
  - The atlas excursion of 83 mm is larger. The model's posterior tilt of 0.20 °/° (round 3) brings the inferior angle round onto the origin; the path at the top of the range is 25.6 mm, shorter than any digitation.
  - With a 16.4 cm fibre, 83 mm is 51 % of L0. That is workable, but the rest length has to be right first.
- **Does a tendon change help?** No (*computed here*).
  - With the bounded 6.26 cm fibre at the measured 0.96 at rest, the slack must be 47.7 mm, and the shortest path is then 22.1 mm shorter than the tendon. The model would fail with `MuscleError::TooShort`.
  - With the measured 16.43 cm fibre and a 1 mm tendon on the atlas path, the fibres run 0.33–0.72 and sit at 0.70 at rest.

## 4. Proposal

| Part | Optimal fibre (cm) | Pennation | Tendon slack | Path needed | Fibre over the model's ranges |
|---|---|---|---|---|---|
| superior | **8.47** (parts 10–12, PCSA-weighted; was 7.19) | keep 16.8° or use 0 (dsp) | builder rule → 1 mm | atlas path as is (55.9–92.3 mm) | 0.71–1.12 |
| middle | **11.02** (parts 4–9; was 9.43) | as above | builder rule → 1 mm | atlas path as is (95.1–107.8 mm) | 0.90–1.01 |
| inferior | **16.43** (parts 1–3; was 6.26) | as above | 7 mm (measured 7–25) | **≈157 mm at rest** (164.7 with pennation 0; 182.7 with a 25 mm tendon) | 0.52–0.98 if the path keeps its 83 mm excursion, 0.96 at rest |

- **Drop the bound for serratus** (`fibre_share_of_path` unset). The middle and superior then fit as they are.
- **Re-place the lower origin** so that the path at rest is about 157 mm. Two routes, from the CC0 data:
  - the attachment coordinates of Klein Breteler's parts 1–3 (dsp nodes, or Table C1), mapped onto the atlas thorax by the thorax landmarks IJ, PX, C7 and T8;
  - or the atlas surface FJ1459's lowest, most anterior digitations (ribs 6–9) in place of the band centre.
- **Then check** that the slack the builder computes from the middle of the range puts the rest at 0.9–1.0. Hold it in a test against Klein Breteler's 0.95–0.97.
- **Whether the 83 mm excursion is right** depends on the posterior tilt adopted in round 3. With the origin moved, the shortest path will grow too, and the excursion should be re-measured against Fig. D1's about 6 cm (judgement).
- **Rigid tendon** is a fair approximation here: the measured tendons are 0–2.5 cm against 7–17 cm fibres.

## 5. Licence and data handling

- **The deposit.** 4TU.ResearchData, doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1. The record's licence field reads **"CC0"** (`https://creativecommons.org/publicdomain/zero/1.0/`), and its `.cff` export also says `license: CC0`. Published 2024-03-22. Authors: Veeger, DirkJan H.E.J.; van der Helm, Frans C.T.
- **Files.** VU.zip (180,589 B), Mayo.zip (84,087 B), Leiden.zip (7,288,710 B) and readme.pdf (164,166 B).
  - md5 sums match the record's.
  - sha256: Leiden.zip `7fe845849ba58b35dbcd947b0a4c087d7d5126c2855deacdb32813346f3bc292`; VU.zip `1aa082899316c78e353b3c8bb867f648196e567d054db997fa81d6ad66d31810`. Both are checked by the script.
- **Where they are.** Fetched into the git-ignored `local/research-data/delft-shoulder-4tu/`. The three Leiden files were extracted to `extracted/` there only to read the scanned PDF.
- **Conflict.** `VUstudy_intro.htm` inside VU.zip, last modified 2011, says: "These data have been made available for non-commercial use only. In any other case, previous contact with the authors is necessary." The 2024 deposit's CC0 is the later, explicit grant.
  - Under the project's licence policy, derived values may feed the model either way. Raw files stay in `local/` until the owner decides (judgement).
  - A one-line confirmation from Veeger (TU Delft) would settle it.
- **DAS3.** The values used are the dsp's (CC0), so the model no longer depends on das3.osim's own licence question for serratus.

## 6. Proposed CSV rows

A new file `reference/measurements/b_kleinbreteler1996_tablec2_serratus.csv` with the 12 part rows of Table C2, typed as in the script. The three grouped rows below are *computed here*.

```
muscle_as_printed,parts,optimal_fibre_length_cm,fibre_at_measured_posture,tendon_length_cm,muscle_length_cm,population,method,locator,source_id
serratus anterior (lower),1-3,16.43,0.96,1.18,17.1,"one embalmed male, 56 y, right side, arm at the side (humerus 6.4 deg from anatomical)","bundles by ruler (3 per part), sarcomere by laser diffraction, L0 = Lb x 2.7/Ls, tendon = muscle - fibre; PCSA-weighted over parts",Table C2 p81; Table 2 p24,kleinbreteler1996
serratus anterior (middle),4-9,11.02,1.09,0.53,12.4,(as above),(as above),Table C2 p81,kleinbreteler1996
serratus anterior (upper),10-12,8.47,0.89,0.16,7.4,(as above),(as above),Table C2 p81,kleinbreteler1996
serratus anterior mass (left),all,,,,,"7 cadavers K1-K7, 5 M 2 F, 70-90 y, 164-182 cm","dissection, mass by balance: 270,186,215,194,216,152,152 g (mean 198)",VUstudy_inertia.htm Muscle mass,veeger1991
```

## 7. Book, lab, Lean (brief)

- **Book.** A short section, "Where a muscle works on its length curve". It would show sarcomere length as the measured operating point, and why a fibre bounded by a short path ends on the descending limb at rest. Prerequisite: the force–length chapter.
- **Lab.** A slider for origin height and tendon slack, plotting the lower serratus's fibre length over elevation. Trivial compute.
- **Lean.** With a rigid tendon, fibre excursion equals path excursion times cos α. So a path excursion larger than L0 forces fibres outside [0.5, 1.5] somewhere. Provable as a one-line inequality; the numbers are tested, not proved.

## Sources

| Proposed id | Citation | URL / DOI | Licence | Read |
|---|---|---|---|---|
| `veeger2024-4tu` | Veeger DHEJ, van der Helm FCT (2024). Anatomical parameters for modeling of the human shoulder, anthropometric data collected in dissection studies. 4TU.ResearchData, version 1. | doi:10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1 | CC0 (record); see section 5 | full for the files used |
| `kleinbreteler1996` | Klein Breteler MD (1996). Measuring muscle and joint geometry parameters for a shoulder model. Research report, Faculty of Human Movement Sciences, Vrije Universiteit Amsterdam (supervisors Spoor, van der Helm, Huijing, Veeger). | in `veeger2024-4tu`, Leiden.zip | CC0 (deposit) | full where used |
| `kleinbreteler1999` (registered) | Klein Breteler MD, Spoor CW, Van der Helm FCT (1999). J Biomech 32:1191–1197. | 10.1016/S0021-9290(99)00122-0 | closed | abstract (the report above is its data) |
| `veeger1991` (registered) | Veeger HEJ et al. (1991). J Biomech 24:615–629. | 10.1016/0021-9290(91)90294-w | closed (data in `veeger2024-4tu`) | abstract; data tables full |
| `chadwick2014` (registered) | DAS3 | as registered | as registered | model file values |
| `seth2019` (registered) | Thoracoscapular model | as registered | CC BY 4.0 | model file values |
| `webb2018` (registered) | Webb AL et al. (2018). Anat Sci Int 93:98–107. | 10.1007/s12565-016-0379-1 | closed | abstract (Europe PMC) |
| `smith2003-serratus` | Smith R, Nyquist-Battie C, Clark M, Rains J (2003). Anatomical characteristics of the upper serratus anterior: cadaver dissection. J Orthop Sports Phys Ther 33(8):449–454. | 10.2519/jospt.2003.33.8.449 | closed | abstract |
| `hamada2008` | Hamada J, Igarashi E, Akita K, Mochizuki T (2008). A cadaveric study of the serratus anterior muscle and the long thoracic nerve. J Shoulder Elbow Surg 17:790–794. | 10.1016/j.jse.2008.02.009 | closed | abstract |
| `nasu2012` | Nasu H, Yamaguchi K, Nimura A, Akita K (2012). An anatomic study of structure and innervation of the serratus anterior muscle. Surg Radiol Anat 34:921–928. | 10.1007/s00276-012-0984-1 | closed | abstract |
| `ruggiero2016` (registered) | as registered | PMC5199092 | CC BY 4.0 | full (registered) |
| `vanderhelm1992` | van der Helm FCT, Veeger HEJ, Pronk GM, van der Woude LHV, Rozendal RH (1992). Geometry parameters for musculoskeletal modelling of the shoulder system. J Biomech 25:129–144. | 10.1016/0021-9290(92)90270-B | closed | not read (cited by the deposit) |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Webb et al. 2018 (author copy) | eprints.soton.ac.uk/401887 (bot wall) | fascicle lengths per division in 8 muscles: a second body for the 16.4 / 11.0 / 8.5 cm | manual download by the owner, or the authors (Webb, ANU) |
| Licence confirmation for the 4TU deposit | doi:10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f | whether the 2011 "non-commercial" page notice is void under the 2024 CC0 | DirkJan Veeger (TU Delft / VU Amsterdam) |
| Any in vivo serratus fascicle length (extended-field ultrasound or DTI) | none found | living operating length at rest and in elevation | a literature round, or a measurement request |
