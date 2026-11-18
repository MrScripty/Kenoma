# R14g2: fibre directions, resting pressure and prestress of the arm's fascia; septum widths; the lacertus's share

Research round R14, topic g2: a follow-up to R14g (`r14g-membranes.md`). Written on 2026-11-17 by one delegated research task (base commit `5f0b1479`).

**Why this was asked.** R14g left five gaps:

- It used thigh fascia's layer angle to put the arm fascia's fibres at ±37° to the limb axis. It said that choice changes the computed prestrain tenfold.
- It had only a children's resting compartment pressure (10–13 mmHg, `tharakan2016`).
- No prestrain of any deep fascia had been measured.
- The septa's widths (bone to fascia) were unknown.
- The lacertus's share of biceps force was only a derived upper bound, because `ocran2025` is closed.

**What was done.**
- No code, book, plan, issue, ledger, specification or registry file was changed. No cargo was run.
- "Computed here" arithmetic was done in two short Python scripts in the session scratch directory:
  - `r14/prestrain.py`: hoop strain of a fascia sleeve under pressure, for four fibre layouts;
  - `r14/septum_width.py`: septum widths from atlas cross-sections, reading `models/atlas/bodyparts3d/original/release4.0_isa_obj99` without changing it.
- Searches: Europe PMC (REST, title and abstract queries), web search, the Padua repository, and PMC.

**Labels** (as in R14g and R10a):

| Label | Meaning |
|---|---|
| `full` | the methods and the parts the numbers come from were read |
| `abstract` | only the abstract was read; its numbers are leads, not model inputs |
| `record` | only a bibliographic record or search summary was seen; nothing is taken from it except that the work exists |
| "as quoted" | a number read in one paper and attributed by it to another |
| "computed here" | this round's arithmetic |
| "derived" | a value no source gives, built from measured values and stated assumptions |
| **(judgement)** | a reading of the evidence that no single source states |

Registry ids are in `code font`. New sources have proposed ids, listed in the Sources table.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| summary 2, ±37° hoop strain over the circumferential family's | 1.5–3.5 times | 1.4–2.7 times at 6–12 mmHg with the same C₄ | `tools/research/r14/r14g_prestrain.py` |
| §2.2 table, biceps pressure per % MVC | 3–5 mmHg per % | 3–5 at 10 % MVC, 2.1 at 20 % MVC | `tools/research/r14/r14g_arithmetic.py` |

## Summary

1. **The arm fascia's fibre angles have still not been measured.** No human study gives collagen bundle angles in the brachial or antebrachial fascia relative to the limb axis. That includes polarised light, SHG (second-harmonic generation, a microscope method that sees collagen directly), micro-CT and dissection. Checked across six query families.
   - What exists is qualitative, plus angles from other limbs:
     - **Arm and forearm, 20 limbs** (`stecco2006`, full): many layers of wavy collagen bundles. The bundles are parallel within a layer, and the direction changes from layer to layer, "like plywood". Total thickness 100–200 µm. No angles were given.
     - **Elbow, 9 limbs** (`macchi2014`, full): one lamina runs **longitudinally**, crossing the elbow into the forearm and fanning out over the antebrachial fascia. A second lamina runs **circumferentially**. A circumferential bundle continues over the whole proximal flexor compartment.
     - **Crural fascia** (lower leg): three sub-layers, with adjacent layers at about **78°** (`benetazzo2011`, abstract). It is stiffer proximodistally than across (`stecco2014`, abstract).
     - **Fascia lata** (thigh): layers at 60–86° to each other (`bonaldi2023`).
   - **Recommendation (judgement):**
     - Keep a ±37–39° pair over the mid-arm and mid-forearm.
     - Use a longitudinal family plus a circumferential family over the distal arm, elbow and proximal forearm, following `macchi2014`.
     - The ±37° pair is self-consistent. With fibres only, it gives an along/across stiffness ratio of cot⁴37° = 3.1 (computed here). That is inside the measured 2–8.
2. **The choice matters less than R14g said.** R14g's tenfold difference used linear moduli. In the toe region (the soft start of the curve while wavy collagen straightens), a ±37° pair needs only **1.5–3.5 times the hoop strain** of a circumferential family carrying half the fibres (computed here, section 2.1).
   - At 8 mmHg the hoop strain is 1.1–2.4 % for ±37° and 0.4–1.5 % for the circumferential family.
   - At 100 mmHg, ±37° gives 8–10 %, which is near fascia's failure strains. A circumferential family gives about 3 %. Measured bulging under contraction could therefore tell the two apart.
3. **Adult resting pressure: about 8 mmHg** (composite, range 2–15) **(judgement)**.
   - Dorsal forearm: 6 mmHg (range 2–11), 11 volunteers, wick catheter (a fluid catheter with fibres at its tip) (`rydholm1983`, abstract).
   - Climbers' deep flexors: "below 15" is physiological (`schoeffl2004`, abstract).
   - 41 asymptomatic people: flexors 1–19, extensors 2–27, with a significant sex difference (`ardolino2011`, conference abstract).
   - Biceps at rest: 12.2 ± 10.4 mmHg, 7 subjects (`blangsted2005`, abstract).
   - Adults measure slightly lower than children's 10–13 mmHg.
4. **During contraction, pressure rises in proportion to force.**
   - Biceps: 30–49 mmHg at 10 % of maximal voluntary contraction (MVC) and 42 mmHg at 20 % (`blangsted2005`, `vedsted2006`).
   - Supraspinatus: 287 mmHg at MVC (`jarvholm1988b`).
   - Vastus medialis: up to 570 mmHg, rising with depth below the fascia (`sejersted1984`).
   - In dog muscle, cutting the fascia halved the pressure (15 → 6 mmHg twitch, 84 → 41 tetanus) and lowered force by 10–16 % (`garfin1981`, abstract). So the fascia carries about half of the compartment's pressure load.
5. **Prestrain of deep fascia: not measured in any human limb.** No study measuring retraction after an incision was found.
   - `sednieva2020` (full) measured in-situ strains of thigh fascia of 2–15 % during passive knee motion. It names measuring prestrain as future work.
   - The prestrain therefore stays derived (section 2.1).
6. **Septum widths: not measured.** Derived from the atlas (section 3, computed here):
   - **medial:** 18–25 mm from 20 % to 80 % of humeral length, 12 mm at 85 %, 0 at the epicondyle;
   - **lateral:** 0 proximally (under the deltoid), 13–20 mm at 50–70 %, and 2–6 mm distally.
   - A reproducible procedure is given, with Visible Korean cryosections and MULTIS MRI as checks.
7. **The lacertus's share of force has still not been measured directly.**
   - A new derivation from `landa2009`'s paired stiffnesses gives a lacertus path of **2.6 N/mm**, or 6.1 N/mm secant (stiffness from the origin to the measured point), *including* the forearm fascia in series.
   - Against an intact tendon (about 418 N/mm), that is a **0.6–1.4 % share**, well under R14g's 5 % central value.
   - The lacertus works mainly by changing the line of pull and the lever arms: −28 % flexion and −50 % supination lever arm when cut (`snoeck2021`), and up to 50 % change beyond 80° (`miller2025`).
   - Clinically, flexion strength after repair was 99 % of the other side with an intact lacertus and 88 % with a torn one (`midtgaard2020`, abstract).

**Open questions for the owner** are in section 8.

## 0. Starting point

- R14g sections 1.1–1.3, 2.3, 2.4 and 3.2 hold the fascia thickness map, the analogue moduli, and the derived lacertus bound and prestrain. Not repeated here.
- R10a section 3 and `k_multi_deep_fascia_septa_r10a.csv` hold the septa's anatomy.
- R10a holds `drees2025`'s cadaver compartment fill.

## 1. Fibre directions in the arm's deep fascia

### 1.1 What was found

| Site | Finding | Subjects, method | Read | Source |
|---|---|---|---|---|
| Anterior brachial and antebrachial fascia, middle thirds | "numerous layers of undulating collagen fibre bundles"; parallel within a layer, "adjacent layers show different orientations"; a thin layer of adipocytes between layers; "like plywood"; mean thickness 100–200 µm; some layers bound directly to epimysium without fat; elastic fibres in an irregular mesh. **No angles** | 20 limbs (12 R, 8 L) from 13 subjects (10 M, 3 F), mean 79.9 y; not embalmed or frozen; four 1 × 1.5 cm samples per limb; formalin, paraffin, 10 µm sections; H&E, azan-Mallory, Weigert, silver, anti-S100 | full (scanned PDF read page by page) | `stecco2006` |
| Antebrachial fascia and flexor retinaculum | Many layers of collagen bundles with differing orientation between layers. The retinaculum has thicker bundles and almost no elastic fibres | 20 upper limbs post mortem | record (repository abstract) | `stecco2008af` |
| Elbow and proximal forearm, over the ulnar nerve | Lamina 1 runs "with a longitudinal course in a latero-medial direction", bridging the elbow into the antebrachial fascia, with some fibres to the olecranon and medial epicondyle. In the proximal forearm, "the longitudinal component … demonstrated a fan shape". Lamina 2 runs "circumferentially", between the medial septum and triceps, and is poorly represented at the elbow. Another "bundle of circumferential fibres was present throughout the flexor compartment". During flexion, the longitudinal component moved medially. No angles | dissection of 9 unembalmed cadavers (4 M, 5 F, 45–72 y); histotopography of 9 formalin-fixed cadavers; ultrasound of 18 limbs | full | `macchi2014` |
| Limb deep fascia, general | 2–3 layers about 1 mm in total; parallel within a layer, differing between layers | 72 specimens | abstract | `stecco2008hist` |
| Lacertus fibrosus | main group distal-medial, second group longitudinal | 30 limbs | abstract | `stecco2007ins` (R14g) |
| Crural fascia (analogue) | three sub-layers, mean 115 µm, separated by 43 µm of loose tissue; collagen under 20 % of the volume; "angle between the fibers of adjacent layers is about 78°" | serial sections, 3-D reconstruction | abstract | `benetazzo2011` |
| Crural fascia (analogue) | stiffer along the proximal–distal axis than along the medial–lateral axis; the anterior compartment stiffer than the posterior | one frozen adult donor, uniaxial at 120 %/s | abstract | `stecco2014` |
| Fascia lata (analogue) | two layers at 60–86° to each other; one always stiffer | 4 donors | (R14g) | `bonaldi2023` |
| Collagen bundle patterns of the antebrachial fascia and lacertus | the title promises exactly this; the content was not seen | dissection, 1953 | record | `congdon1953` |
| SHG, polarised light or micro-CT of arm fascia | **none found** | — | — | — |

**Thickness discrepancy.**
- Histology gives 100–200 µm (`stecco2006`). Ultrasound gives 0.60–0.81 mm (`pirri2021`).
- Fixation and paraffin shrink tissue, and ultrasound includes the loose sub-layers. Both readings may be right for what each measures.
- The model uses stiffness per width, E·t, calibrated in R14g section 2.2. So t₀ matters only for the bending term and for converting to stress **(judgement)**.

### 1.2 What the layouts imply (computed here)

For two equal fibre families at ±θ to the axis, at small strain and with fibres only, the along/across stiffness ratio is cot⁴θ:

| θ | 30° | 35° | 37° | 39° | 40° | 45° |
|---|---|---|---|---|---|---|
| along/across | 9.0 | 4.2 | 3.1 | 2.3 | 2.0 | 1.0 |

- Measured along/across ratios:
  - fascia lata: 3–8 or more (`szotek2024`, `bonaldi2023`);
  - sheep deep fascia: 6.1 uniaxial and 2.1 equibiaxial (`aparicigil2025`);
  - crural: "stiffer" along, magnitude not in the abstract.
- A ±37–39° pair matches the layer angles of 74–78° and the stiffer longitudinal direction. A ±30° pair would match the stiffest fascia lata ratios.
- The matrix adds equally to both directions, so it lowers the ratio a little.

### 1.3 Recommendation (judgement)

| Region | Families | Basis |
|---|---|---|
| Arm, proximal two-thirds; forearm, middle and distal thirds | ±38° to the limb axis, weight 0.5 each. The stiffer family is not identified, so give them equal stiffness | layer angle 74–78° (`benetazzo2011`, `bonaldi2023`); cot⁴ ratio of 2.6–3.1 against measured 2–8 |
| Distal arm, elbow, proximal forearm (about 6 cm either side of the epicondyles) | one longitudinal family (0.6) and one circumferential family (0.4); add the lacertus fan over the proximal flexors (R14g table 3.2) | `macchi2014` (two laminae, longitudinal and circumferential); `stecco2007ins` |
| Over the retinacula (wrist) | circumferential, dominant | `stecco2008af` (thicker bundles in the retinaculum); anatomy |

Blend linearly between regions over about 2 cm. The weights are constructed. What `macchi2014` supports is the existence of the two directions, not their proportions.

## 2. Resting and active compartment pressure, adults

### 2.1 Measurements

| Site | Value (mmHg) | Subjects | Method, posture | Read | Source |
|---|---|---|---|---|---|
| Dorsal forearm, at rest | 6 (range 2–11); about 6 times that during exercise | 11 volunteers | wick catheter | abstract | `rydholm1983` |
| Deep flexors of the forearm | rest "< 15", stress "< 30" and recovery "< 15" at 15 min are physiological; 3 of 10 exceeded 30 in climbing, none exceeded 40 | 10 high-level climbers | slit catheter; climbing ergometer | abstract | `schoeffl2004` |
| Superficial flexor and extensor compartments | before exercise: flexor 1–19, extensor 2–27; after: 0–19 and 2–24; no difference before against after; **sex difference significant** (flexor p = 0.008, extensor p = 0.04) | 41 asymptomatic people; age and sex not in the abstract | Stryker needle monitor | abstract (conference) | `ardolino2011` |
| Flexor and extensor, 1 min after exhausting exercise, people *without* forearm compartment syndrome | flexor median 13 (IQR 9–17, range 2–23); extensor 10 (7–14, 3–23); mean + 2 SD = 23 and 20 | 65 patients (48 M, 17 F, median 34 y) | microcapillary infusion, needle with 4 side holes, 0.2 ml/h; seated or supine, forearm on a table, elbow slightly flexed, wrist neutral, soft supports | full | `sjocrona2024` |
| Flexor-pronator group, volunteers | 6 volunteers; numbers not in the abstract (cited elsewhere as the source of a normal 7.3–10, "as quoted") | — | — | abstract | `berlemann1998` |
| Biceps brachii at rest | 12.2 ± 10.4 | 7 subjects | the method is not stated in the abstract (the group's `sogaard2006` used a Millar tip transducer) | abstract | `blangsted2005` |
| Biceps during 10 % MVC for 10 min | fourfold rise from rest at onset, then constant (about 49) | as above | elbow flexion, static | abstract | `blangsted2005` |
| Biceps, intermittent static at 10 % and 20 % MVC | 29.5 and 42.0; dynamic concentric 2.3 and 10.9 | 8 subjects | elbow flexion | abstract | `vedsted2006` |
| Biceps against force and against a cuff | linear with %MVC and with external pressure up to 100 mmHg | 7 subjects | Millar tip transducer | abstract | `sogaard2006` |
| Biceps, fatigue | spectral recovery only below about 20 | 8 volunteers | infusion catheter | abstract | `korner1984` |
| Supraspinatus at MVC | 287 (SD 90); 42 mmHg at 16 % MVC already cuts blood flow | 6 healthy | microcapillary infusion | abstract | `jarvholm1988b` |
| Vastus medialis | linear with force up to MVC; highest 570; **linear with depth below the fascia** | 7 healthy men | catheter-tip transducer and slit catheters | abstract | `sejersted1984` |
| Children, deep volar forearm | 10–13 (mean 10.22, "as quoted" in a clinical source) | uninjured children | — | abstract | `tharakan2016` (R14g) |
| Leg, healthy runners at rest (cross-check) | 5.1 (CI 1.9–8.3) deep posterior | 9 healthy runners | transducer | abstract | `biedert1997` |
| Leg, joint position | pressure rises in all four compartments with passive ankle dorsiflexion; some compartments depend on knee angle | 6 healthy volunteers | slit catheters | abstract | `gershuni1984` |
| Dog tibialis cranialis, effect of fasciotomy | pressure 15 → 6 (twitch) and 84 → 41 (tetanus); force −16 % and −10 % | 13 dog hindlimbs | wick catheters | abstract | `garfin1981` |

**Ultrasound and elastography proxies.**
- Shear-wave elastography stiffness tracks pressure in the leg: 18 healthy volunteers (`yuri2022`, abstract), a turkey model (`toyoshima2020`, abstract) and tibial-plateau fractures (`zhang2025swe`, abstract).
- Pulsed phase-locked-loop ultrasound of fascial displacement tracks pressure (`wiemann2006`, abstract, thigh tourniquet).
- **No forearm or arm calibration was found.** These are routes for a future in-vivo check, not values.

**Posture.** No arm or forearm study of pressure against elbow or wrist position, or against limb height, was found.
- In the leg, passive stretch of a compartment's muscles raises its pressure (`gershuni1984`).
- The model should therefore expect resting pressure to depend on joint angle. The atlas pose is only one point.

### 2.2 Composite for the model (judgement)

| Quantity | Value | Range | Why |
|---|---|---|---|
| Resting subfascial pressure, forearm | **8 mmHg** | 2–15 | `rydholm1983` 6 (2–11), the thresholds of `schoeffl2004` and `ardolino2011`, and the `berlemann1998` "as quoted" 7.3–10. Adults are slightly below children's 10–13 |
| Resting, upper arm | **8 mmHg** (provisional) | 2–20 | one small study, 12.2 ± 10.4 (`blangsted2005`), method unconfirmed; no arm compartment value in the clinical literature beyond guide figures of 0–12 |
| Sex | men higher (`ardolino2011`; `sjocrona2024` as quoted from its refs 16, 20, 26) | — | no numbers read |
| During contraction, mid-belly | rises linearly with force: about 3–5 mmHg per % MVC at low force in biceps (computed here: 29.5–49 at 10 %, 42 at 20 %); hundreds of mmHg at MVC | — | `vedsted2006`, `blangsted2005`, `jarvholm1988b`, `sejersted1984` |
| During contraction, just beneath the fascia | **lower than mid-belly**, since pressure rises with depth (`sejersted1984`); about half is borne by the fascia (`garfin1981`, dog) | — | this, not the mid-belly value, is what loads the sleeve |

### 2.3 Fascia prestrain and active strain by fibre layout (derived; computed here)

**Assumptions:**
- Laplace's law, T = p·r, with r = 40 mm and t = 0.7 mm. The sleeve is held at its ends, so axial strain is 0.
- The R14g law: C₁ = 0.30 MPa, so the matrix modulus for hoop stretch with the axial direction held is 4μ = 2.4 MPa.
- Fibre C₅ = 80 MPa, λ* = 1.025, and toe C₄ of 50, 100 or 200. C₃ is set so that slope is continuous at λ*.
- `r14/prestrain.py`.

| p (mmHg) | T (N/mm) | ±37°, weight 0.5 each | circumferential family, weight 0.5 | circumferential family, weight 0.2 | R14g's linear 8 MPa |
|---|---|---|---|---|---|
| 6 | 0.032 | 0.8–1.8 % | 0.3–1.3 % | 0.6–1.5 % | 0.6 % |
| 8 | 0.043 | 1.1–2.4 % | 0.4–1.5 % | 0.8–1.8 % | 0.8 % |
| 12 | 0.064 | 1.6–3.4 % | 0.6–1.8 % | 1.1–2.2 % | 1.1 % |
| 40 | 0.21 | 4.4–6.9 % | 1.6–2.6 % | 2.6–3.4 % | 3.8 % |
| 100 | 0.53 | 8.3–10.4 % | 2.8–3.7 % | 5.1–5.9 % | 9.5 % |

(The range in each cell is C₄ = 50 to 200.)

**Reading (judgement):**
- At rest the layouts differ by a factor of 1.5–3.5, not ten. The toe region flattens the difference, because the across-fibre stiffness R14g used (8 MPa) and the toe tangent are similar in size.
- Under strong contraction they separate. A ±37° sleeve would stretch about 8–10 % in hoop at 100 mmHg subfascial pressure, close to fascia lata's failure strains of 8–23 %.
- That is a testable difference. Measured forearm girth change, or fascia displacement, during graded grip would discriminate. The lower-leg model `pavan2017` compared radial deformation with pressure, so the protocol exists.

## 3. Measured prestrain or residual tension of deep fascia

| Evidence | What it shows | Read | Source |
|---|---|---|---|
| In-situ strain of thigh fascia during passive knee motion (stereo digital image correlation; reference at a knee angle of 47°) | iliotibial tract tensile strain 2–15 % and compressive strain 4–13 %; mean major principal strain up to 10 % (lateral fascia) and 12 % (iliotibial tract); strain rate up to 11 %/s. "Assess pre-strain and study strain release" is listed as **future work** | full | `sednieva2020` (3 fresh cadavers, 92.3 ± 2.5 y, sex not stated, 4.7 d post mortem) |
| Fasciotomy in dog | fascia carries about half of the muscle pressure; force falls 10–16 % without it | abstract | `garfin1981` |
| Fasciotomy in human cadaver forearms after fill | pressure 108 → 4–5 mmHg | full (R10a) | `drees2025` |
| Open abdomen | the fascial edges retract after laparotomy; devices exist to stop it; **not quantified as strain** | abstract | `eickhoff2019` |
| Expansions tensing the fascia | "basal tension" hypothesis, unquantified | abstract | `stecco2007ins` |
| Retraction after incision, any human limb fascia | **none found** (searched: prestrain, prestress, residual strain or stress, retraction, basal or resting tension, in vivo strain, combined with fascia lata, iliotibial, crural, thoracolumbar and plantar) | — | — |

**Conclusion.** No measured prestrain exists for any human limb deep fascia. The R14g calibration route stays: set the reference state so the resting sleeve gives about 8 mmHg (section 2.2), and label it derived.

**A measurement that would settle it (proposal).**
- In fresh-frozen arms, draw a 5 mm dot grid on the exposed brachial fascia with the limb in the atlas pose.
- Record it by stereo digital image correlation, then cut a 2 × 2 cm window or a 3 cm longitudinal and a 3 cm transverse incision.
- The retraction of the grid near the cut, longitudinally and in hoop, is the in-situ strain released.
- Freezing and post-mortem loss of turgor (the resting fluid pressure that keeps tissue firm) both lower it, so it is a lower bound. Pressurising the compartment to 8 mmHg first (`drees2025`'s fill) would make it closer to life.

## 4. The septa: widths, thicknesses and attachments

### 4.1 Measurements

| Septum | Quantity | Value | Subjects | Read | Source |
|---|---|---|---|---|---|
| Lateral | thickness | 1.0 mm (mean) | 25 fixed cadavers, 50 sides | abstract | `tubbs2009` |
| Lateral | attachments | distally strong to the lateral epicondyle, confluent with the annular ligament and elbow capsule; superiorly confluent with the deep and posterior deltoid tendon; gives origin to brachioradialis, ECRL and in part ECRB; the radial nerve passes through a defect of mean diameter 1 cm | as above | abstract | `tubbs2009` |
| Lateral | length | 14.5 cm (95 % CI 13.8–15.1), brachioradialis to the middle deltoid | 19 limbs | full | `dones2015` (R14g) |
| Lateral | carries load | the whole septum harvested with the middle and posterior deltoid served as the tendon to triceps in 12 transfers, without grafts | 6 fresh cadavers and 12 patients | abstract | `bertelli2026` |
| Medial | course | coracobrachialis insertion to the medial epicondyle; the ulnar nerve pierces it in the middle third | 100 arms | abstract | `won2011` |
| Medial | thickening (arcade of Struthers) | from a thickened medial septum in 23.1 % of sides; arcade 4.3 cm long, ending 6.8 cm above the epicondyle | 15 cadavers, 30 sides | search summary (record) | Tubbs et al. 2011 (Surg Neurol Int), `tubbs2011arc` |
| Medial | thickness, width | **not measured**. Anatomy references state that it is thicker than the lateral septum, without a number | — | — | — |
| Either | width (bone to fascia) | **not measured** anywhere found | — | — | — |

### 4.2 Widths derived from the atlas (computed here)

**Method** (`r14/septum_width.py`):
- **Humerus axis:** the principal axis of the BodyParts3D humerus (FJ3368, 309 mm), oriented proximal to distal.
- **Medial–lateral direction:** the widest chord of the humerus section at 95 % of its length, which is the epicondylar axis (61.8 mm, a realistic value). The scapula's side is taken as medial.
- **Slices:** at each level, all arm muscle surfaces were cut:
  - anterior: biceps both heads, brachialis, coracobrachialis, brachioradialis, ECRL;
  - posterior: triceps three heads, anconeus.
- **Width:** the distance from the humerus section's most medial (or lateral) point, along the medial–lateral direction, to the convex hull of all muscle and bone sections. The hull stands in for the deep fascia. Fat and neurovascular bundles are ignored.

| Level (fraction of humeral length from proximal) | Medial width (mm) | Lateral width (mm) |
|---|---|---|
| 0.20 | 23.0 | 0 (deltoid region, deltoid not sliced) |
| 0.30 | 21.4 | 0.4 |
| 0.40 | 23.9 | 5.4 |
| 0.50 | 25.4 | 12.8 |
| 0.60 | 23.2 | 19.6 |
| 0.70 | 19.9 | 15.6 |
| 0.80 | 18.4 | 5.8 |
| 0.85 | 12.3 | 2.3 |
| 0.90 | 0 (epicondyle) | 6.1 |

**Reading (judgement):**
- **Medial septum:** about 20–25 mm wide through the mid-arm, tapering over the last 15 % to the epicondyle. Above about 40 % it is coracobrachialis's region; the septum starts at its insertion.
- **Lateral septum:** about 13–20 mm wide at mid-arm, near zero under the deltoid. It runs about 0.40 to 0.95 of the length, which is 170 mm. That is consistent with `dones2015`'s 145 mm.
- **Caveats:**
  - one atlas subject;
  - the convex hull overstates the width where the fascia dips between bellies;
  - the bone's extreme point is not exactly the supracondylar ridge.

**Reproducible procedure for the model (proposal):**
1. Mark the medial and lateral supracondylar ridges on the atlas humerus as polylines; that is the septum's bone line.
2. At 5 mm steps, slice the anterior and posterior muscle groups. Take the septum's midline as the medial axis of the gap between the two groups, from the ridge to the deep-fascia surface (the model's own fascia mesh, not a hull).
3. The septum sheet is the ruled surface through these midlines. Its width at each level is the length of the midline.
4. **Check A:** run the same slicing on MULTIS MRI of 9 donors (`schimmoeller2020`, 0.5 mm in-plane, 2 mm slices). The septa appear as dark lines between groups; the humeral ridge and fascia are visible. Scale by humeral length.
5. **Check B:** Visible Korean colour sections of the right upper limb (0.06 mm pixel; `visible-korean-ajou`, `kim2024us`). They give one high-resolution subject, for in-house reference only, with no reuse licence.
6. Report the widths as derived, per level, with the atlas and MRI difference as the uncertainty.

## 5. The bicipital aponeurosis: share of biceps force and tension

### 5.1 Measurements found

| Study | What it measured | Subjects | Read | Source |
|---|---|---|---|---|
| Biaxial tissue test | moduli greater along the fibres (numbers closed); samples about 7 × 7 mm from proximal, middle and distal parts; 10 preconditioning cycles at 9 %, then 1 %/s to 12 % | 8 fresh-frozen, 82 ± 12 y, 5 F | abstract | `ocran2025` |
| Repair with or without lacertus repair, pulled to failure | failure (at 15 mm) 250.2 against 158.2 N; stiffness 16.36 against 13.8 N/mm (n.s.) | 4 matched pairs, fresh-frozen | abstract | `landa2009` |
| Lacertus as a graft | stiffness 18.5 ± 3.5 against 21.3 ± 2.5 N/mm; failure 377 against 462 N | 16 matched pairs | abstract | `levasseur2022` |
| Lacertus tubularised as a graft | failure (3 mm displacement) 20.2 ± 5.5 N | 10 matched pairs | abstract | `murthi2017` |
| Lever arms cut against intact | flexion −28 %, supination −50 % (40 N load) | 7 fresh-frozen | full (R14g) | `snoeck2021` |
| Moment arms | intact lacertus raises the flexion moment arm below 40° and lowers it by up to more than 50 % beyond 80°; lowers supination at every angle; makes biceps a pronator at full extension | 10 fresh-frozen, simulator | abstract | `miller2025` |
| Median-nerve pressure under the lacertus during biceps-driven flexion | Pmax 669 mmHg intact against 77 mmHg released | 7 limbs, 4 fresh cadavers | abstract | `archambault2023` |
| Clinical strength after biceps repair | flexion median 99 % of the uninjured side with the lacertus intact, 88 % torn; supination 86 % against 67 % | 36 men, median 48 y | abstract | `midtgaard2020` |
| Morphology, MRI | thickness 0.7 mm (0.4–1.8), width 18 (6–34) mm, length 32 (18–50) mm | 279 patients | abstract | `balaban2023` |
| Deep layer | present in all | 50 cadavers | abstract | `snoeck2014` |

**No study measured the lacertus's force or its share of biceps force directly.** That was searched across all 84 Europe PMC records titled "lacertus" or "bicipital aponeurosis".

### 5.2 Derivations

**(a) The lacertus path's stiffness from `landa2009` (derived, crude).**
- The paired difference in construct stiffness is 16.36 − 13.8 = **2.6 N/mm**. The difference in force at 15 mm is 92 N, a secant of **6.1 N/mm**.
- This path is the lacertus plus the forearm fascia it inserts into, in series. It is what R14g's bound lacked.
- The difference is not significant, with n = 4 pairs. The repaired lacertus may be tighter or looser than native.
- **Share** at equal displacement against an intact distal tendon (k_T ≈ 418 N/mm, R14g section 2.3): 2.6/420.6 = **0.6 %**; 6.1/424 = **1.4 %**.
- In `landa2009`'s own construct, the tendon path was a bone-tunnel repair (13.8 N/mm), so there the lacertus carried about 16 % of stiffness. That is why lacertus repair helps a repaired tendon so much. A healthy tendon carries much more of the load.

**(b) Tension from the nerve pressure (derived, crude).**
- Laplace's law for a sheet curved over the neurovascular bundle: T = p·R. With p = 669 mmHg = 0.089 N/mm² and R = 2–6 mm, T = 0.18–0.54 N/mm. Over an 18 mm width that is **3–10 N**.
- The biceps load was not in the abstract, so this cannot be turned into a share.
- A point pressure sensor overstates the mean contact pressure, so this is an upper estimate of tension for that pressure.

**(c) What the share bound should now be (judgement).**
- **Composite:** about **1 % of biceps force** (range 0.5–5 %) at equal displacement in a healthy arm.
- 20 % remains the stiffness upper bound with no series fascia.
- The lacertus's mechanical importance is in the line of action and lever arms (`snoeck2021`, `miller2025`). Its small force acts at a large angle and far from the tendon. Validation should therefore stay with lever arms (R14g V12, V13), not force share.

## 6. Proposed CSV rows

**Table `k_multi_fascia_pressure_r14g2.csv`** (R9 long format):

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"layer arrangement, brachial and antebrachial fascia","deep fascia (arm, forearm), human, cadaver",multiple layers,qualitative,,not applicable,20,"20 limbs (12 R, 8 L) from 13 subjects (10 M, 3 F), mean 79.9 y; not embalmed or frozen; anterior middle thirds; formalin, paraffin, 10 um sections",Results p.107; Fig. 1,full,"bundles parallel within a layer, orientation differs between layers; adipocyte layer between; no angles",stecco2006
"thickness, brachial and antebrachial fascia (histology)","deep fascia (arm, forearm), human, cadaver",0.15,mm,0.10-0.20,range,20,as above,Results p.107,full,"histology after formalin/paraffin; ultrasound gives 0.60-0.81 mm (pirri2021)",stecco2006
"fibre laminae at the elbow","deep fascia (elbow), human, cadaver",2,laminae,,not applicable,9,"9 unembalmed cadavers (4 M, 5 F, 45-72 y), dissection",Results,full,"lamina 1 longitudinal, fanning on proximal antebrachial fascia; lamina 2 circumferential (medial septum to triceps); circumferential bundle over the whole flexor compartment",macchi2014
"angle between collagen sub-layers, crural fascia","deep fascia (crural), human, cadaver",78,deg,,not applicable,not reported,serial sections; 3-D reconstruction,Abstract,abstract,"three sub-layers 115 um, loose layers 43 um; collagen < 20 % volume",benetazzo2011
"resting intracompartmental pressure, dorsal forearm","forearm, human, in vivo",6,mmHg,2-11,range,11,"11 volunteers; wick catheter",Abstract,abstract,about six times rest during exercise,rydholm1983
"pre-exercise pressure, superficial flexor; extensor","forearm, human, in vivo",1,mmHg,flexor 1-19; extensor 2-27,range,41,"41 asymptomatic participants; Stryker monitor; age and sex not in abstract",Abstract,abstract,"no pre/post difference; significant sex difference",ardolino2011
"1-min post-exercise IMP, flexor; extensor, patients without CECS","forearm, human, in vivo",13,mmHg,"IQR 9-17, range 2-23; extensor 10 (7-14, 3-23)",IQR,50,"65 non-CECS patients (48 M, 17 F, median 34 y, 19-56); microcapillary infusion 0.2 ml/h; seated or supine, elbow slightly flexed, wrist neutral",Table/Results,full,"not healthy controls; post-exercise; mean+2SD 23 (flexor), 20 (extensor)",sjocrona2024
"resting IMP, biceps brachii","arm, human, in vivo",12.2,mmHg,10.4,SD,7,"7 subjects; static elbow flexion protocol; method not stated in abstract",Abstract,abstract,"fourfold rise at 10 % MVC, then constant over 10 min",blangsted2005
"IMP, biceps, intermittent static 10 %; 20 % MVC","arm, human, in vivo",29.5,mmHg,42.0 at 20 % MVC,not applicable,8,"8 subjects; 4 s on/4 s off elbow flexion",Abstract,abstract,"dynamic concentric 2.3 and 10.9",vedsted2006
"IMP at MVC, supraspinatus","shoulder, human, in vivo",287,mmHg,90,SD,6,"6 healthy; microcapillary infusion",Abstract,abstract,42 mmHg (16 % MVC) cut blood flow,jarvholm1988b
"maximum IMP, vastus medialis","thigh, human, in vivo",570,mmHg,,not applicable,7,"7 healthy men; catheter-tip and slit catheters",Abstract,abstract,"linear with force and with depth below the fascia",sejersted1984
"muscle pressure before; after fasciotomy (tetanus)","tibialis cranialis, dog, in situ",84,mmHg,17 (SE); after 41 +/- 8,SE,13,"13 dog hindlimbs; wick catheter; nerve stimulation",Abstract,abstract,"twitch 15 -> 6; force -16 % (twitch), -10 % (tetanus)",garfin1981
"in situ strain of thigh fascia during passive knee flexion","deep fascia (fascia lata, ITT), human, cadaver",12,% (max mean major principal),ITT 2-15 tension; 4-13 compression,range,3,"3 fresh cadavers 92.3 +/- 2.5 y; stereo DIC; reference knee 47 deg",Results,full,"prestrain not measured (listed as future work)",sednieva2020
"septum width, medial, mid-arm (bone to fascia)","intermuscular septum (medial), derived",23,mm,18-25 over 0.2-0.8 of humeral length,range,1,"derived: BodyParts3D 4.0 atlas sections; humerus 309 mm; width = humeral medial extreme to convex hull of arm muscles",this report 4.2,derived,"0 at the epicondyle; 12 mm at 0.85",(derived)
"septum width, lateral, mid-arm (bone to fascia)","intermuscular septum (lateral), derived",16,mm,13-20 over 0.5-0.7 of humeral length,range,1,as above,this report 4.2,derived,"near 0 under the deltoid; 2-6 mm distally",(derived)
"lacertus path stiffness incl. series fascia","bicipital aponeurosis, derived",2.6,N/mm,secant 6.1,not applicable,4,"derived from landa2009 paired repair stiffness 16.36 vs 13.8 N/mm (n.s.) and failure 250 vs 158 N at 15 mm; 4 fresh-frozen pairs",this report 5.2,derived,"share vs intact tendon 0.6-1.4 %",landa2009
"flexion strength after biceps repair, lacertus intact; torn","elbow, human, in vivo",99,% of uninjured side,torn 88,not applicable,36,"36 men, median 48 y, 71 months after repair",Abstract,abstract,"supination 86 % vs 67 %",midtgaard2020
"median nerve perineural pressure under the lacertus, intact; released","elbow, human, cadaver",669,mmHg,released 77,not applicable,7,"7 limbs from 4 fresh cadavers; automated biceps-driven flexion",Abstract,abstract,"crude Laplace tension 3-10 N (this report 5.2)",archambault2023
```

**Subject records to add** to `subjects/connective-tissue.toml`:
- `stecco2006`: 13 subjects, 10 M and 3 F, mean 79.9 y, Paris.
- `macchi2014`: 18 cadavers, 9 M and 9 F, 45–80 y.
- `sjocrona2024`: 99 patients, 80 M and 19 F, 19–56 y, Gothenburg.
- `sednieva2020`: 3 cadavers, 92 y.
- `rydholm1983`: 11 volunteers.
- `blangsted2005`: 7 subjects.
- `midtgaard2020`: 36 men.

## 7. Proposals

### 7.1 Book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **Plywood in a sleeve** | Layered fibre families; why the along/across ratio of a ±θ pair is cot⁴θ; regional layouts (crossing pair, longitudinal and hoop) | `tissue/fibres.md`; R14g's proposed "Sheets with a grain" |
| **The toe flattens the difference** | Why two fibre layouts that differ tenfold in linear stiffness differ only about 2–3 times in resting strain; nonlinearity changes design conclusions | `tissue/stored-energy.md`; R14g's "Tension in a sleeve at rest" |
| **Pressure inside a working muscle** | Intramuscular pressure is linear in force and in depth; the fascia carries about half of it; resting values near 8 mmHg; why a fasciotomy weakens muscle | Laplace's law (R12b proposal); muscle force chapters |
| **A sheet that steers, not one that carries** | The lacertus carries about 1 % of the force but changes the lever arms by 28–50 %, because force share and line of action are different questions | `tissue/attachment.md`; leverage chapters |

### 7.2 Labs (WASM-sized)

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| **sleeve-layouts** | Inflate a 2-D ring membrane from 0 to 100 mmHg; switch between a ±θ pair and hoop+longitudinal; drag θ, C₄ and the weights | The hoop strain and pressure curves of section 2.3; the layouts separate under contraction, not at rest | 64-segment ring; analytic per segment; instant |
| **cot-four** | Rotate a two-family patch and pull it | The along/across ratio as cot⁴θ, plus the matrix | 2 triangles; instant |
| **septum-slicer** | Scroll a cutting plane along the atlas humerus; the septum midline is drawn from ridge to fascia | The widths of section 4.2; how the procedure works | a few thousand triangles (existing lab meshes); light |
| **lacertus-share-2** | Springs: tendon k_T, lacertus k_L in series with fascia k_F; toggle a "repaired tendon" | 0.6 % share when healthy, about 16 % with a repaired tendon (`landa2009`) | 1-D; instant |

### 7.3 Lean statements

**Can be proved:**
1. For two linear fibre families at ±θ of equal stiffness k, with small strain and affine kinematics, the axial stiffness is 2k cos⁴θ and the transverse 2k sin⁴θ. Their ratio is cot⁴θ for θ in (0, π/2), and it is strictly decreasing in θ.
2. **Toe-region bound.** For the C¹ toe–linear law with C₃, C₄ > 0, the tangent stiffness at any strain below λ* is less than C₅. So the strain needed for a given stress in the toe is at least σ/C₅. This bounds the ratio of strains between two layouts by the ratio of their weights times trigonometric factors.
3. **Series path share.** With a series compliance added to the lacertus path, its share k_eff/(k_eff + k_T), where k_eff = (1/k_L + 1/k_F)⁻¹, is at most k_L/(k_L + k_T). This extends R14g's statement 4.
4. **Laplace for a membrane sheet over a cylinder** (contact pressure from tension): p = T/R for a circular arc in equilibrium. It is the dual of R12b's ring statement.

**Must be tested instead:** every value in sections 2–5. Also: the layout discrimination against measured girth change; the atlas-derived septum widths against MRI; and whether the model's sleeve reproduces `garfin1981`'s halving of pressure after a fasciotomy (a new validation test, V15, below).

**New validation tests proposed:**

| # | Test | Measurement | Type |
|---|---|---|---|
| V15 | Remove the fascia sleeve during a modelled contraction | pressure about halves, force falls about 10–16 % (`garfin1981`, dog) | validation (direction and order only; dog) |
| V16 | Resting subfascial pressure in the atlas pose | about 8 mmHg (2–15) | calibration of the prestrain λ₀ |
| V17 | Biceps at 10 % and 20 % MVC: mean pressure in the belly | about 30–50 and about 42 mmHg (`vedsted2006`, `blangsted2005`) | validation |

## 8. Answers and open questions for the owner

1. **Fibre directions.** Not measured in the arm. Recommended: a ±38° pair over the mid-segments, and longitudinal plus circumferential families around the elbow (`macchi2014`). Do you accept a regional layout, or prefer one layout everywhere for simplicity?
2. **Prestrain.** Not measured anywhere in human limb fascia. Calibrate to 8 mmHg resting pressure (derived). The layout changes the resting prestrain about 2–3 times, not 10. A girth-change test under contraction would discriminate the layouts. Should we look for, or commission, forearm girth or fascia-displacement data during graded grip?
3. **Resting pressure.** About 8 mmHg (range 2–15) for adult forearm and upper arm. Only one small upper-arm study exists. Accept it as provisional?
4. **Septum widths.** Derived from the atlas: medial 18–25 mm and lateral 13–20 mm at mid-arm. Should the MULTIS MRI check be done before the septum is built, or after?
5. **Lacertus.** Its force share is about 1 % (derived), not 5 %. Lever-arm validation (V12, V13) is what matters. Agree to drop force share as a target?

## Sources

New sources (proposed ids). Registry sources used as registered are not repeated; those whose reading was extended are marked.

| Proposed id | Citation | DOI / URL | Licence (if known) | Read depth |
|---|---|---|---|---|
| `stecco2006` | Stecco C, Porzionato A, Macchi V, Tiengo C, Parenti A, Aldegheri R, Delmas V, De Caro R (2006). Histological characteristics of the deep fascia of the upper limb. Italian Journal of Anatomy and Embryology 111(2):105–110 | https://www.research.unipd.it/handle/11577/2438601 (PDF: publisher's version, free access) | free access per repository; reuse licence not stated | full |
| `stecco2008af` | Stecco C, Porzionato A, Macchi V, Tiengo C, Sarasin G, Stecco A, Masiero S, De Caro R (2008). Histological study of the antebrachial fascia and flexor retinaculum carpi. Clinical Anatomy 21 | 10.1002/ca.20595 | closed | record (repository abstract) |
| `macchi2014` | Macchi V, Tiengo C, Porzionato A, Stecco C, Sarasin G, Tubbs S, Maffulli N, De Caro R (2014). The cubital tunnel: a radiologic and histotopographic study. Journal of Anatomy 225(2):262–269 | 10.1111/joa.12206; https://pmc.ncbi.nlm.nih.gov/articles/PMC4111932 | PMC copy; licence not checked | full (relevant sections, via PMC text) |
| `benetazzo2011` | Benetazzo L, Bizzego A, De Caro R, Frigo G, Guidolin D, Stecco C (2011). 3D reconstruction of the crural and thoracolumbar fasciae. Surgical and Radiologic Anatomy 33:855–862 | 10.1007/s00276-010-0757-7 | closed | abstract |
| `congdon1953` | Congdon ED, Fish HS (1953). The chief insertion of the bicipital aponeurosis is on the ulna; a study of collagenous bundle patterns of antebrachial fascia and bicipital aponeurosis. Anatomical Record 116:395–407 | 10.1002/ar.1091160402 | closed | record |
| `rydholm1983` | Rydholm U, Werner CO, Ohlin P (1983). Intracompartmental forearm pressure during rest and exercise. Clinical Orthopaedics and Related Research | 10.1097/00003086-198305000-00034 | closed | abstract |
| `berlemann1998` | Berlemann U, al-Momani Z, Hertel R (1998). Exercise-induced compartment syndrome in the flexor-pronator muscle group: a case report and pressure measurements in volunteers. American Journal of Sports Medicine 26(3):439–441 | 10.1177/03635465980260031701 | closed | abstract (no numbers) |
| `schoeffl2004` | Schoeffl V, Klee S, Strecker W (2004). Evaluation of physiological standard pressures of the forearm flexor muscles during sport specific ergometry in sport climbers. British Journal of Sports Medicine 38(4):422–425 | 10.1136/bjsm.2002.003996; PMC1724897 | free full text (PDF not reached) | abstract |
| `ardolino2011` | Ardolino A, Zeineh N, O'Connor D (2011). An experimental study into forearm compartmental pressures. Orthopaedic Proceedings 93-B(SUPP III):297 | 10.1302/0301-620X.93BSUPP_III.0930297b | not checked | abstract (conference; CI values as printed look inconsistent) |
| `sjocrona2024` | Sjöcrona L, Lindorsson SH, Rennerfelt K (2024). Chronic exertional compartment syndrome of the forearm diagnosed in a wider spectrum of patients… Journal of Experimental Orthopaedics 11(3):e70017 | 10.1002/jeo2.70017; PMC11408872 | open access (licence not checked) | full |
| `blangsted2005` | Blangsted AK, Vedsted P, Sjøgaard G, Søgaard K (2005). Intramuscular pressure and tissue oxygenation during low-force static contraction do not underlie muscle fatigue. Acta Physiologica Scandinavica 183:379–388 | 10.1111/j.1365-201x.2005.01411.x | closed | abstract |
| `vedsted2006` | Vedsted P, Blangsted AK, Søgaard K, Orizio C, Sjøgaard G (2006). Muscle tissue oxygenation, pressure, electrical, and mechanical responses during dynamic and static voluntary contractions. European Journal of Applied Physiology 96:165–177 | 10.1007/s00421-004-1216-0 | closed | abstract |
| `sogaard2006` | Søgaard K, Orizio C, Sjøgaard G (2006). Surface mechanomyogram amplitude is not attenuated by intramuscular pressure. European Journal of Applied Physiology 96:178–184 | 10.1007/s00421-004-1211-5 | closed | abstract |
| `korner1984` | Körner L, Parker P, Almström C, Herberts P, Kadefors R (1984). The relation between spectral changes of the myoelectric signal and the intramuscular pressure of human skeletal muscle. European Journal of Applied Physiology 52:202–206 | 10.1007/bf00433393 | closed | abstract |
| `jarvholm1988b` | Järvholm U, Styf J, Suurkula M, Herberts P (1988). Intramuscular pressure and muscle blood flow in supraspinatus. European Journal of Applied Physiology 58 | 10.1007/bf00417252 | closed | abstract |
| `sejersted1984` | Sejersted OM, Hargens AR, Kardel KR, Blom P, Jensen O, Hermansen L (1984). Intramuscular fluid pressure during isometric contraction of human skeletal muscle. Journal of Applied Physiology 56:287–295 | 10.1152/jappl.1984.56.2.287 | closed | abstract |
| `garfin1981` | Garfin SR, Tipton CM, Mubarak SJ, Woo SL, Hargens AR, Akeson WH (1981). Role of fascia in maintenance of muscle tension and pressure. Journal of Applied Physiology 51:317–320 | 10.1152/jappl.1981.51.2.317 | closed | abstract |
| `gershuni1984` | Gershuni DH, Yaru NC, Hargens AR, Lieber RL, O'Hara RC, Akeson WH (1984). Ankle and knee position as a factor modifying intracompartmental pressure in the human leg. Journal of Bone and Joint Surgery (Am) 66:1415–1420 | 10.2106/00004623-198466090-00015 | closed | abstract |
| `biedert1997` | Biedert RM, Marti B (1997). Intracompartmental pressure before and after fasciotomy in runners with chronic deep posterior compartment syndrome. International Journal of Sports Medicine 18(5):381–386 | 10.1055/s-2007-972650 | closed | abstract |
| `yuri2022` | Yuri T, Oyama S, Giambini H (2022). Intracompartmental pressure in lower leg muscles and tibial nerve in healthy volunteers correlate to the stiffness measured using shear wave elastography. Clinical Biomechanics | 10.1016/j.clinbiomech.2021.105539 | closed | abstract |
| `toyoshima2020` | Toyoshima Y, Webb J, Gregory A, Fatemi M, Alizad A, Zhao C (2020). Ultrasound shear wave elastography for measuring intracompartmental pressure of compartment syndrome using a turkey hind limb model. Journal of Biomechanics | 10.1016/j.jbiomech.2019.109427 | closed | abstract |
| `zhang2025swe` | Zhang H, Li L, Jia H, et al. (2025). Shear wave elastography for noninvasive assessment of intracompartmental pressure in tibial plateau fractures. Journal of Orthopaedic Surgery and Research | 10.1186/s13018-025-06241-w; PMC12398133 | open access | abstract |
| `wiemann2006` | Wiemann JM, Ueno T, Leek BT, Yost WT, Schwartz AK, Hargens AR (2006). Noninvasive measurements of intramuscular pressure using pulsed phase-locked loop ultrasound… Journal of Orthopaedic Trauma | 10.1097/00005131-200608000-00002 | closed | abstract |
| `sednieva2020` | Sednieva Y, Viste A, Naaim A, Bruyère-Garnier K, Gras L-L (2020). Strain assessment of deep fascia of the thigh during leg movement: an in situ study. Frontiers in Bioengineering and Biotechnology 8:750 (corrigendum 10.3389/fbioe.2021.732609 not reviewed) | 10.3389/fbioe.2020.00750 | CC BY (Frontiers; not checked) | full (first 100,000 characters) |
| `eickhoff2019` | Eickhoff R, Guschlbauer M, Maul AC, et al. (2019). A new device to prevent fascial retraction in the open abdomen: proof of concept in vivo. BMC Surgery | 10.1186/s12893-019-0543-3; PMC6615246 | CC BY | abstract |
| `bertelli2026` | Bertelli JA, Lanzarin LD, Cañizares D, Levaro F, Tahir M, Soldado F (2026). Transfer of middle and posterior deltoid extended by the lateral intermuscular septum for elbow extension reconstruction. Journal of Hand Surgery (Am) 51:183–191 | 10.1016/j.jhsa.2025.06.003 | closed | abstract |
| `tubbs2011arc` | Tubbs RS et al. (2011). The arcade of Struthers: an anatomical study with potential neurosurgical significance. Surgical Neurology International | https://surgicalneurologyint.com/surgicalint-articles/the-arcade-of-struthers-an-anatomical-study-with-potential-neurosurgical-significance (DOI not verified) | open (not checked) | record (search summary) |
| `midtgaard2020` | Midtgaard KS, Hallgren HB, Frånlund K, Gidmark F, Søreide E, Johansson T, Adolfsson L (2020). An intact lacertus fibrosus improves strength after reinsertion of the distal biceps tendon. Knee Surgery, Sports Traumatology, Arthroscopy 28:2279–2284 | 10.1007/s00167-019-05673-2 | closed | abstract |
| `levasseur2022` | LeVasseur MR, Cusano A, Mancini MR, et al. (2022). Augmentation of distal biceps tendon ruptures with the lacertus fibrosus: a biomechanical study in a tendon-deficient model. American Journal of Sports Medicine 50:725–730 | 10.1177/03635465211065450 | closed | abstract |
| `murthi2017` | Murthi AM, Ramirez MA, Parks BG, Carpenter SR (2017). Lacertus fibrosus versus Achilles allograft reconstruction for distal biceps tears: a biomechanical study. American Journal of Sports Medicine 45:3340–3344 | 10.1177/0363546517727511 | closed | abstract |

**Registry sources whose reading was extended this round:**
- `stecco2014`: abstract numbers (one frozen donor, 120 %/s; stiffer proximodistally; 40 % relaxation in 120 s).
- `tubbs2009`: attachments and the 1 cm radial-nerve defect, from the abstract.
- `ocran2025`: methods from the abstract (8 donors, 82 ± 12 y, 5 F, biaxial 7 × 7 mm, 1 %/s to 12 %).
- `balaban2023`, `landa2009`, `snoeck2014`, `archambault2023`, `miller2025`, `won2011`: abstracts used as registered.
- `aparicigil2025`: abstract numbers (uniaxial 3.96 against 0.6 MPa at λ 1.055; equibiaxial 3.16 against 1.2 MPa at λ 1.037).

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Congdon & Fish 1953 (`congdon1953`) | 10.1002/ar.1091160402 | Collagen bundle patterns of the antebrachial fascia and lacertus: possibly the only mapped fibre directions of the forearm fascia | library (Wiley backfile) |
| Ocran et al. 2025 (`ocran2025`) | 10.1016/j.jmbbm.2024.106876 | Lacertus moduli along and across, by region | corresponding author (Gordon K, Guelph); library |
| Stecco et al. 2008, antebrachial fascia (`stecco2008af`) | 10.1002/ca.20595 (the BACA Winter Meeting 2007 abstracts, Clin Anat 21:193–206; the item is a conference abstract, not a paper: checked 2026-11-18) | Layer counts and figures by forearm region | library |
| Stecco et al. 2014, crural fascia (`stecco2014`) | 10.1007/s00276-013-1152-y | Numerical along/across moduli for the only limb fascia tested both ways | library |
| Pavan et al. 2015 and 2017 (`pavan2015`, `pavan2017`) | 10.1007/s11517-015-1308-5; 10.1007/s11517-017-1615-0 | Fitted fibre-family angles and a compartment model with radial deformation (for V-tests) | library |
| Berlemann et al. 1998 (`berlemann1998`) | 10.1177/03635465980260031701 | Six volunteers' flexor-pronator pressures at rest and in exercise | library |
| Schoeffl et al. 2004 (`schoeffl2004`) | PMC1724897 (PDF) | Per-subject resting and exercise deep-flexor pressures, posture and catheter details | free PDF: retry from another host |
| Blangsted et al. 2005 (`blangsted2005`) | 10.1111/j.1365-201x.2005.01411.x | Resting biceps pressure method (catheter, depth, posture) | library |
| Tubbs et al. 2011, arcade of Struthers | surgicalneurologyint.com | Medial septum thickening dimensions | open: retry |
| Lindorsson 2022, Nilsson 2014, Rennerfelt 2016 (sex differences in IMP; refs 16, 20, 26 of `sjocrona2024`) | via `sjocrona2024` reference list | Sex-specific resting and exercise pressures | library |
| Kim, Hur & Park 2024 Visible Korean upper limb (`kim2024us`) | 10.1007/s00276-024-03410-0 | High-resolution sections for checking septum width | data: Ajou University (no reuse licence) |
