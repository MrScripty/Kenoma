# R1b — Measured muscle, tendon, strength and scaling data

Date: 2026-11-13. Staged data: `reference/_staging/muscle-tendon/` (59 CSV files, 1015 rows, plus `sources.toml` with 95 sources). Nothing here is promoted; the plan owner reviews and promotes.

## Summary

- **Collected:** 59 datasets from 32 sources read in full and 26 read as abstract only. A further 37 sources are recorded as existing but not read.
- **Best-covered:** elbow muscle moment arms and architecture (Murray 1995, 2000, 2002, all tables), upper-limb muscle volumes with strength in the same subjects (Holzbaur 2007), elbow torque against angle and speed (Frey-Law 2012), segment inertia (de Leva 1996).
- **Main gaps:**
  - No moment-arm-versus-angle *curve* is tabulated in any source read. Murray's curves are figures; only peaks, averages, ranges and peak angles are printed.
  - The primary cadaver architecture papers for the forearm, wrist and shoulder (Lieber 1990 and 1992, Jacobson 1992, Langenderfer 2004, An 1981) are paywalled. Their values are present only second-hand.
  - No pronation/supination strength data and no shoulder strength against angle.
  - No tabulated tendon stress–strain curve; Zajac 1989 and Wilkie 1949 were not read.
  - No tabulated biceps or brachialis thickness against elbow angle or load.
  - Segment length as a fraction of stature was not found in a printed source.
- **Two datasets carry a caveat that the plan owner must clear before use as a hard test:** Frey-Law 2012 (torque unit is not printed anywhere in the manuscript; N·m is assumed) and Ackland 2008 (read through a model-mediated fetch, not raw text).

## Rules followed

- Every number comes from a source fetched and read in this session. Nothing was taken from memory and no figure was digitised. Text labels printed inside a figure (a regression equation, an r² value) were read and are marked as such.
- Where a source could not be read, it is recorded in `sources.toml` as `NOT READ` with what it is reported to contain and who reports it.
- No repository, owner or personal detail was put in any query or URL.
- Three agents did the work in parallel: this one (items A, B, C) and two forks (D + E, F + G). Their outputs were merged here and spot-checked against the saved source text.

## How sources were read

| Route | Confidence | Used for |
|---|---|---|
| `curl` + `pdftotext -layout` on a born-digital PDF | highest | Murray 2000 and 2002, Holzbaur 2005 and 2007 (both), Pappas 2002, Ward 2006, Smart 2021, Thelen 2003, Millard 2013, Hallock 2018 and 2020 |
| NCBI BioC API (raw JSON text of PMC author manuscripts and open-access articles) | highest | Saul 2015, Frey-Law 2012, Vidt 2012, Decostre 2015, Nelson 2016 |
| `curl` + page images read by eye (scans with no text layer) | high, tables re-read on 200 dpi crops | Murray 1995, Buchanan 1995, Delp 1996 |
| OCR text layer plus page images | high | de Leva 1996, Clauser 1969 |
| WebFetch (a small model reads the page and answers narrow questions) | lower | Ackland 2008, Maganaris 1999, Magnusson 2001, Persad 2021 |
| PubMed or OpenAlex abstract text | abstract only | 26 sources, mostly in D, E and F |

Access notes:
- PMC and Europe PMC pages return a bot challenge to `curl`; no attempt was made to defeat it. The BioC API is the official programmatic route and covers author manuscripts and the open-access subset, but not older journal back-content (Journal of Physiology, Journal of Anatomy).
- DTIC returned HTTP 403 for every report tried; NASA NTRS worked.
- `READ FULL TEXT` in `sources.toml` means the full text was obtained and the parts holding data were read. Where only part was read, `read_via` says which pages.

## Verification

Every table transcribed from a PDF was read a second time against the extracted text after its CSV was generated. In addition:

- **Parsed by script, not retyped:** Holzbaur 2005 Table 1, Holzbaur 2007 Tables 1 and 2 (both papers), Saul 2015 Tables 1 and 3, Frey-Law 2012 Tables 4 and 5, Vidt 2012, Decostre 2015. Each script asserts the expected row count and joins to a hand-written row index.
- **Literal-string check:** a script searched the source text for every number in 13 of the A/B/C files (937 values). All were found except in `a_murray2002_scaling_relations.csv`, where the misses are the labels printed inside Murray 2002 Figs. 2 and 4 (read from the page image) and numbers in the running text that this PDF prints with a colon for the decimal point (read by eye).
- **Scans:** Murray 1995 Tables 1–4, Buchanan 1995 Table 1, and the Delp 1996 abstract and Table 1 were read at 100 dpi and re-read on 200–220 dpi crops. No corrections were needed.
- **Independent double transcription:** Vidt 2012 was transcribed separately by two agents; the three tables agree value for value (306 values). The duplicate files were removed.
- **Frey-Law 2012:** the raw BioC table agrees cell for cell with the model-mediated reads of the PMC page made beforehand (every cell read that way at least once, the isometric rows twice).
- **Fork outputs:** spot-checked here against the saved text for Pappas Table 2, de Leva Table 4, Ward 2006 Table 1, Smart 2021 Table 1 and Thelen 2003 Table 1; all matched.
- **One correction during the work:** minus signs for the triceps in Murray 2002 Table 3 are dropped by `pdftotext`; they were restored after reading the page image.

Extraction quirks worth knowing:
- Murray 2000's text layer has a broken font map: `}` is an en dash, `(` is `<`, `*` is an em dash meaning "not reported", and superscripts and prime marks are dropped (cm² prints as "cm").
- Murray 2002 and Millard 2013 print some decimal points as colons.

## File conventions

- One CSV per dataset, named `<item letter>_<source id>_<dataset>.csv`. The letter is the item it was collected for; a few files serve two items (noted below).
- Each quantity has three adjacent columns: `<name>_<SI unit>`, `<name>_orig`, `<name>_orig_unit`. Values were typed or parsed once in the original unit and converted with exact decimal arithmetic. Angles are converted to radians to five decimal places.
- Every row has `source_id`, which resolves in `sources.toml`. The compilation files (`d_multi_*`, `e_multi_*`, `b_specific_tension_used_by_models.csv`) hold several source ids.
- Text-value files (`*_text_values.csv`) hold numbers printed in running text; where the original units vary by row they use `value` and `unit` columns.
- Generators and downloads are in the session scratchpad (`r1b/gen`, `r1b/dl`, `r1b/txt`), not in the repository.

---

## A. Elbow, forearm and shoulder muscle moment arms

### Obtained (14 files, 227 rows)

| File | Rows | Content |
|---|---|---|
| `a_murray2000_table2_elbow_muscle_summary.csv` | 12 | Table 2 complete: peak and average moment arm, tendon length, optimal muscle length, optimal fascicle length, PCSA, pennation (mean, SD, n) for brachioradialis, biceps (long, short, combined), ECRL, brachialis, pronator teres, triceps (long, lateral, combined) |
| `a_murray2000_table1_specimens.csv` | 10 | Table 1: bone lengths, epicondylar width, arm circumference, carrying angle for the 10 specimens |
| `a_murray2000_text_values.csv` | 22 | Ranges, operating ranges on the force–length curve, correlations, assumed sarcomere lengths and density |
| `a_murray2002_table3_peak_moment_arms.csv` | 6 | Table 3: peak moment arm mean, SD, range, SD/mean, angle of peak and its range, six muscles |
| `a_murray2002_table2_moment_arm_vs_bone_dimension_correlations.csv` | 24 | Table 2: r, p and variation accounted for, six muscles × four bone dimensions |
| `a_murray2002_table1_bone_dimensions.csv` | 10 | Table 1: bone lengths, ulna anterior–posterior dimension, capitulum and trochlear groove radii |
| `a_murray2002_scaling_relations.csv` | 17 | The one printed regression equation and every printed r² against bone length |
| `a_murray2002_text_values.csv` | 11 | Sex difference in pronator teres, trial repeatability, protocol constants |
| `a_murray1995_table1_specimens.csv` | 6 | Table 1: dimensions of the two specimens and the model |
| `a_murray1995_table2_moment_arm_variation.csv` | 15 | Table 2: (max − min)/max of the flexion moment arm over 25–120°, five muscles × male, female, model |
| `a_murray1995_table3_biceps_supination_moment_arm.csv` | 6 | Table 3: peak biceps supination moment arm at 85° and 45° elbow flexion |
| `a_murray1995_table4_literature_peak_ranges.csv` | 5 | Table 4: range of peak moment arms and peak angles across seven earlier studies |
| `a_murray1995_text_values.csv` | 29 | Peak values and angles stated in the Results (the authors qualify these as "approximately"), forearm-position effects |
| `a_ackland2008_table1_shoulder_moment_arm_extrema.csv` | 54 | Table 1: maximum and minimum moment arm and the angles at which they occur, 18 shoulder muscle sub-regions × scaption, abduction, flexion |

What the three Murray papers give, in short:
- **Peak flexion moment arms** (10 specimens, neutral forearm): brachioradialis 7.7 ± 0.7 cm at 108°, biceps 4.7 ± 0.4 cm at 88°, ECRL 3.2 ± 0.5 cm at 106°, brachialis 2.6 ± 0.3 cm at 88°, pronator teres 1.7 ± 0.3 cm at 100°, triceps −2.3 ± 0.3 cm at 44°.
- **Average moment arms** over 20–120° (30–120° for triceps): 5.4, 3.7, 2.1, 2.1, 1.2 and 2.0 cm in the same order.
- **Scaling:** peak moment arm = 0.957 × Ds + 0.162 cm (r² = 0.97, 58 muscles pooled), where Ds is the shorter distance from the flexion axis to the muscle's origin or insertion. Radius length explains 58% (brachioradialis), 51% (biceps) and 88% (ECRL) of between-specimen variation. For bone lengths the paper prints r² only: **no slope or intercept is given**, so there is no ready-made "moment arm from bone length" equation.
- **Forearm position:** the biceps peak flexion moment arm rises 5–7 mm and moves 15–20° toward extension when the forearm is supinated; the biceps supination moment arm falls 34–48% when the elbow is extended from 85° to 45°.

### Exists but could not be read

- **An et al. 1981** (J Biomech 14:659), paywalled. Its moment arms and PCSA are present second-hand in Buchanan 1995 Table 1 and Murray 2000 Table 3.
- **Ettema et al. 1998** (23 muscle segments against elbow and forearm position), **Bremer et al. 2006** (forearm rotators), **Loren et al. 1996** (wrist motors): all closed access.
- **Amis et al. 1979:** not found.
- **Hik & Ackland 2019** (systematic review of shoulder moment arms): in PMC but not in the BioC collection; not read.
- **Gonzalez et al. 1997** (wrist model): the scan was downloaded but not read.
- **Murray's moment-arm-versus-angle curves** (Murray 2002 Fig. 5 for all 10 specimens; Murray 1995 Figs. 4–7): figures only. The 2002 paper points to the journal website for its muscle attachment-site data; that was not looked for, and whether it includes the curves is not known.

### Strongest for acceptance tests

1. **`a_murray2002_table3_peak_moment_arms.csv`** together with **`a_murray2000_table2_elbow_muscle_summary.csv`** — for claim A2. Primary measurements, 9–10 specimens per muscle spanning a 5′0″ female to a 6′4″ male, raw text verified twice, with SD and range for both the peak and the angle at which it occurs. A model can be tested on four things per muscle: peak within the measured range, peak angle within its range, average over 20–120° within mean ± SD, and the ordering of muscles.
2. **`a_murray2002_scaling_relations.csv`** (the Ds relation) — a check that needs no curve: the model's peak moment arm for each muscle should sit on the line against its own attachment geometry.
3. **`a_murray1995_table3_biceps_supination_moment_arm.csv`** and the forearm-position rows of `a_murray1995_text_values.csv` — the only data here that test coupling between elbow angle and forearm rotation. Two specimens only.

Claim A2 as worded ("moment arms fall within the measured ranges over 20–120°") can be tested on peaks, averages and peak angles, but **not point by point along the curve** with what was obtained.

### Disagreements

- **Brachioradialis.** Murray 2000: 7.7 ± 0.7 cm (range 7.0–9.0). Murray 1995's two specimens: about 6 cm, which the authors attribute to the wire lying on the bone. An 1981 as quoted by Buchanan: 4.2 cm at 100°. The 1995 literature range is 4.0–8.0 cm.
- **Pronator teres.** Murray 2000: 1.7 ± 0.3 cm (range 1.3–2.0). Murray 1995 male specimen: 1–3 cm. Buchanan's table lists 0.5 (Murray), 1.2 (Amis) and 1.6 cm (An).
- **Biceps.** 4.7 ± 0.4 cm at 88° (Murray 2000/2002) against about 4.0 cm at 90° (Murray 1995) and 3.4–3.8 cm in Buchanan's compilation.
- **Triceps peak angle.** 44° (range 31–62°) in Murray 2002; "first 40°" in Murray 1995; 0–40° in the 1995 literature table.
- **Inside Murray 2000:** ECRL PCSA lower bound is 0.8 cm² in the text and 0.7 cm² in Table 3; ECRL pennation is 1 ± 2° in Table 2 and 0 in Table 3.
- **Murray 1995 Table 1:** the footnotes defining radius length and ulna length appear to be swapped in the original.

---

## B. Muscle architecture

### Obtained (6 files, 196 rows; the Vidt volumes are in a G file)

| File | Rows | Content | Kind |
|---|---|---|---|
| `a_murray2000_table2_elbow_muscle_summary.csv` | 12 | Elbow muscle architecture (listed under A) | measured, cadaver |
| `b_murray2000_table3_published_architecture.csv` | 46 | Murray's comparison table: range in their study plus the values they quote from Amis, An, Brand, Lieber, Veeger and Wood | 8 rows primary, 38 second-hand |
| `b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv` | 33 | 32 upper-limb muscles: volume, volume fraction, PCSA, PCSA fraction, muscle length (mean ± SD, 10 young adults), and the total | measured, in vivo MRI |
| `b_holzbaur2005_table1_muscle_parameters.csv` | 50 | PCSA, peak force, optimal fibre length, tendon slack length, pennation, average moment arm for 50 compartments | **model inputs** |
| `b_saul2015_table3_muscle_parameters.csv` | 50 | Optimal fibre length, peak force, tendon slack length (OpenSim and SIMM), pennation for the same 50 compartments | **model inputs** |
| `b_buchanan1995_table1_compiled_pcsa_moment_arms.csv` | 11 | PCSA from Edgerton, Lieber, Amis, An and a weighted average; moment arms from Murray, Amis, An | second-hand compilation |
| `b_specific_tension_used_by_models.csv` | 6 | Specific tension used or derived by each paper | see below |
| `g_vidt2012_table3_older_adult_muscle_volumes.csv` | 23 | Muscle volumes in 18 older adults (cohort, men, women) | measured, in vivo MRI |

### Specific tension used to turn PCSA into force

| Paper | Value | Applied to | How PCSA was defined |
|---|---|---|---|
| Holzbaur et al. 2005 | 45 N/cm² | forearm and hand muscles | cadaver volume / fibre length renormalised to 2.7 µm sarcomeres |
| Holzbaur et al. 2005 | 140 N/cm² | elbow and shoulder muscles | same; the authors attribute the high value to atrophy in elderly cadavers |
| Saul et al. 2015 | 50.8 N/cm² | all 50 actuators | in-vivo MRI volume of 5 young men / model optimal fibre length; a best fit to the same men's measured joint moments |
| Buchanan 1995 | 99–148 N/cm² | elbow flexors | derived from measured moments and cadaver anatomy |
| Buchanan 1995 | 43–91 N/cm² | elbow extensors | same |
| Ward 2006, Loren 1995 | 22.5 N/cm² | forearm muscles | assumed constant (see `e_multi_specific_tension.csv`) |
| Murray et al. 2000 | none | — | reports PCSA × moment arm × cos(pennation) in cm³ |

Garner & Pandy 2003 was not read, so its value is not recorded.

The point that matters for the model: **specific tension is not a free-standing constant; it is paired with a PCSA definition.** 140 N/cm² goes with small cadaver PCSAs; 50.8 N/cm² goes with young-adult MRI volumes. Mixing a value from one paper with PCSAs from another will be wrong by a factor of two to three.

### Exists but could not be read

- **Lieber et al. 1990** and **Lieber et al. 1992** (forearm and wrist muscles), **Jacobson et al. 1992** (the source Holzbaur uses for EPB and APL), **Langenderfer et al. 2004** (every shoulder muscle in Holzbaur 2005), **An et al. 1981**: all closed access. Their values reach this dataset only through Holzbaur 2005 Table 1 (renormalised and, for the shoulder, redistributed between compartments) and through Murray 2000 Table 3.
- **Garner & Pandy 2001 and 2003:** closed access.
- **Lieber & Fridén 2000** (review): an unofficial copy was fetched; its text layer holds no tabulated architecture.
- The UCSD muscle laboratory publication page lists papers from 2002 only.

### Strongest for use as inputs

1. **Elbow muscles:** `a_murray2000_table2_elbow_muscle_summary.csv`. Measured, sarcomere-normalised, with tendon length, and from the same specimens as the moment arms.
2. **Relative muscle size across the whole limb:** `b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv`. Living young adults; volume fractions are stable across a threefold range of total volume (average SD 0.4% of total).
3. **A complete, internally consistent parameter set:** `b_saul2015_table3_muscle_parameters.csv`, treated as another model's inputs to compare against, not as measurement.

### Disagreements

- **PCSA, cadaver against living young adults.** Brachialis 5.4 cm² (Murray 2000) against 14.4 cm² (Holzbaur 2007); triceps 14.9 against 40.0; biceps 5.1 against 8.2; brachioradialis 1.2 against 3.9; pronator teres 2.8 against 6.5. The definitions differ as well as the subjects: Holzbaur 2007 does not normalise to sarcomere length and uses literature length ratios.
- **Peak force between the two model papers.** Biceps long head 624.3 N (2005) against 525.1 N (2015); brachialis 987.3 against 1177.4; ECRB 100.5 against 252.5; FCU 128.9 against 479.8. Elbow muscles change modestly; forearm muscles rise from twofold (ECU 93.2 to 192.9 N) to more than fivefold (FCR 74.0 to 407.9 N) because the 45 N/cm² cadaver-based values were replaced.
- **Tendon slack length** differs between the 2005 and 2015 tables for the muscles re-posed for grip (for example ECRL 22.4 against 24.4 cm) and between OpenSim and SIMM for four muscles.
- **Pennation, pectoralis major sternal head:** 25° in Holzbaur 2005, 26° in Saul 2015.
- **Brachialis pennation:** 0° in cadaver (Murray 2000) against 9° relaxed and about 25° at maximal effort in vivo (Herbert & Gandevia 1995, abstract).
- **Buchanan's weighted-average PCSA** for brachioradialis (2.0) and pronator teres (5.3) exceeds every individual study value in the same row; transcribed as printed.
- **Subject ages:** F3 and F4 are 30 and 24 in the Holzbaur volumes paper and 24 and 30 in the moments paper.
- **Vidt 2012 Table 3** footnotes label the wrist-flexor remainder "WE" and the wrist-extensor remainder "WF"; transcribed as printed and flagged.

---

## C. Joint strength

### Obtained (8 files, 262 rows; the Vidt moments are in a G file)

| File | Rows | Content |
|---|---|---|
| `c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv` | 120 | Elbow flexion and extension peak torque, mean ± SD, at 15, 40, 65, 90, 110° × 0, 60, 120, 180, 240, 300°/s, men (30) and women (24) |
| `c_freylaw2012_table1_subjects.csv` | 2 | Age, height, mass by sex |
| `c_holzbaur2007mom_table1_max_isometric_moments.csv` | 16 | Ten individual subjects with age, height, mass and maximum isometric shoulder abduction/adduction, elbow flexion/extension and wrist flexion/extension moments; group means ± SD |
| `c_holzbaur2007mom_text_values.csv` | 14 | Test postures, protocol, r² of moment against functional-group volume |
| `c_buchanan1995_text_values.csv` | 15 | Flexion/extension ratio, angle of peak moment, drop at 30°, specific tension ranges |
| `c_delp1996_wrist_isometric_moments.csv` | 13 | Peak wrist flexion, extension, radial and ulnar deviation moments (mean, SD, range, 10 men); Table 1 at three deviation angles; passive moments |
| `c_decostre2015_table1_wrist_torque_by_age_sex.csv` | 72 | Wrist flexion and extension torque, left and right, by sex and nine age bands from 5 to 79 years (345 subjects) |
| `c_vidt2012_text_values.csv` | 10 | Young-against-old differences |
| `g_vidt2012_table4_volume_fraction_and_joint_moment.csv` | 6 | Same six moments as Holzbaur, in 18 older adults |

Elbow isometric torque against angle (Frey-Law 2012, men / women; unit assumed N·m):

| Elbow angle | 15° | 40° | 65° | 90° | 110° |
|---|---|---|---|---|---|
| Flexion | 56.4 / 26.2 | 62.9 / 30.4 | 63.0 / 32.0 | 60.3 / 32.4 | 56.4 / 30.4 |
| Extension | 40.2 / 22.1 | 50.5 / 27.6 | 52.8 / 29.2 | 50.7 / 27.7 | 45.4 / 25.1 |

### Exists but could not be read

- **Amis et al. 1980**, **Winters & Kleweno 1993**, **Garner & Pandy 2001**: closed access.
- **Knapik et al. 1983**, **Kulig et al. 1984**: no open copy was looked for.
- **Kotte et al. 2018** (systematic review of normative isometric elbow strength, 1880 volunteers by a search summary): in PMC but not in the BioC collection; not read.
- **Buchanan 1995's measured moments:** published as a bar chart and curves only; not digitised.
- **Delp 1996 moment against wrist angle:** a figure only.
- **Forearm pronation/supination strength:** nothing obtained.
- **Shoulder strength against angle:** nothing obtained; Holzbaur and Vidt give one posture (60° abduction).

### Strongest for acceptance tests

1. **`c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv`** — for claim A3. It is the only tabulated torque-against-angle dataset obtained: five angles, both directions, both sexes, SD, 54 subjects, and the isokinetic rows give a torque–velocity test for later stages. **Two conditions on its use.** The torque unit is not printed anywhere in the manuscript text or tables; the values are consistent with N·m and that is assumed. The male and female rows are told apart by shading that the text does not preserve; the assignment is confirmed by the paper's statement that men were −3% to 115% stronger across the grid, which the row ratios reproduce exactly. The owner should confirm the unit against the published PDF before this becomes a hard gate.
2. **`c_holzbaur2007mom_table1_max_isometric_moments.csv`** with **`b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv`** — strength and muscle volume in the same ten people. This is the right test of the full chain (volume → PCSA → force → torque) at one posture, and of scaling (milestone M6): the model scaled to each subject should reproduce that subject's torque.
3. **`c_buchanan1995_text_values.csv`** — shape constraints that do not depend on absolute strength: flexion/extension ratio 1.45 (SE 0.18) at 90°; torque at 30° about half the peak.

### Disagreements

- **Angle of peak extension torque.** Buchanan 1995: 120° (five men, pooled polynomial fit; 108° for a typical subject). Frey-Law 2012: the largest tabulated value is at 65° for both sexes. Postures differ (Frey-Law: shoulder flexed about 25°, forearm supinated; Buchanan: forearm neutral).
- **Angle of peak flexion torque.** Buchanan: 90–97°. Frey-Law: 65° in men (63.0, with 62.9 at 40°), 90° in women.
- **Drop toward extension.** Buchanan: about 50% at 30°. Frey-Law men: 56.4 at 15° against a peak of 63.0, a drop of about a tenth.
- **Elbow strength at 90°, men.** Flexion 79.5 ± 8.1 N·m and extension 60.5 ± 6.2 (Holzbaur, n = 5); 60.3 ± 12.6 and 50.7 ± 11.6 (Frey-Law, n = 30); 53.5 ± 25.9 and 46.2 ± 14.9 (Vidt, older men). Women agree closely across the three (flexion 31.9, 32.4, 33.7).
- **Wrist strength, men.** Flexion 12.2 ± 3.7 N·m (Delp, peak over angle), 14.2–14.5 (Decostre, age 20–29), 25.6 ± 7 (Holzbaur). Extension 7.1 ± 2.1, 10.7–11.4, 14.0 ± 3.4. Postures and grip conditions differ.
- **Inside Delp 1996:** peak ulnar deviation moment is 9.5 N·m in the abstract and 9.1 N·m at neutral in Table 1 (not necessarily the same quantity); the Table 1 entry "2.8 (2.3–7.3)" has a mean almost at the bottom of its range.

---

## D. Tendon material behaviour

### Obtained (5 files, 63 rows)

| File | Rows | Content | How read |
|---|---|---|---|
| `d_ward2006_table1_digital_flexor_tendons.csv` | 8 | Human FDP and FDS tendons, digits 2–5: tendon length, tendon-to-fibre length ratio, tendon area, stress and strain at predicted peak muscle force, with muscle mass, fibre length and PCSA (mean ± SE, 5 specimens each) | raw PDF text |
| `d_smart2021_table1_distal_biceps_tendon.csv` | 3 | Distal biceps tendon in vivo: stiffness, moment arm, area, MVC force for young men, old men, young women | raw PDF text |
| `d_smart2021_text_elongation_force.csv` | 15 | Distal biceps tendon elongation at stated force levels up to 80% MVC | raw PDF text |
| `d_multi_tendon_properties.csv` | 29 | One row per source, tendon and load condition: force, elongation, strain, stress, stiffness, Young's modulus, hysteresis, area, rest length; 14 sources | 3 raw PDF, 2 WebFetch, 9 abstract |
| `d_multi_tendon_failure.csv` | 8 | Failure load, ultimate stress and strain: long head of biceps tendon, distal biceps, distal triceps, general mammalian tendon | 2 raw PDF, 4 abstract |

### Exists but could not be read

- **Zajac 1989:** no open copy found.
- **Loren & Lieber 1995:** abstract only (FCU 3.68%, ECRL 1.78% strain at peak force); the other three wrist tendons and the curves are paywalled.
- **Maganaris & Paul 2002, Magnusson 2003, Ker 1981, Bennett 1986, McGough 1996, Smart 2018 (two papers), Idler 2006, Petre 2011:** abstract only. The Smart 2018 papers are reported to hold distal biceps tendon strain and stress at each force level, the missing piece for an arm-specific stress–strain test.
- **Ker, Alexander & Bennett 1988, Proske & Morgan 1987:** not read.
- **Maganaris & Paul 1999 and Magnusson 2001** were read only through WebFetch quotes; their tables and figures were not seen.
- **No tabulated stress–strain or force–elongation points** were obtained from any source. Every curve is known by its end points only.
- Nothing was found on triceps tendon stiffness or strain in vivo.

### Strongest for acceptance tests

1. **Strain at predicted peak muscle force in human forearm tendons** (`d_ward2006_table1_digital_flexor_tendons.csv` plus the two Loren 1995 rows) — for claim A4. Upper-limb tendons, verified raw table. Digital flexors 0.83–1.53%; wrist movers 1.78–3.68%. Caveat: peak force is PCSA × 22.5 N/cm², so the strain inherits that assumption.
2. **In-vivo strain and modulus at maximal isometric force** (Maganaris 1999 and 2002, Magnusson 2001 rows of `d_multi_tendon_properties.csv`): strain 2.5% (tibialis anterior), 4.9% (gastrocnemius), 4.4–5.6% (triceps surae aponeurosis and tendon); modulus 1.05–1.47 GPa. Lower-limb tendons; two of three read through WebFetch.
3. **Distal biceps tendon stiffness and elongation** (`d_smart2021_*`). The only arm-specific in-vivo tendon data, raw text, CC BY. Young men: 170 ± 133 N/mm, 15.5 ± 4.4 mm at 80% MVC. The spread is large, so it suits a plausibility band, not a tight tolerance.

### Disagreements

- **Strain at peak force** spans 0.83% to 8.0%: cadaver forearm tendons 0.8–3.7%; in-vivo lower-limb tendon with aponeurosis 2.5–5.6%; free Achilles tendon 8.0% against 1.4% for its aponeurosis (Magnusson 2003). Thelen 2003 assumes 4%; Murray 2000 quotes 1.78% for ECRL.
- **Young's modulus:** 1.5–1.65 GPa in excised animal tendon, 0.79–1.47 GPa in vivo, 0.42 GPa for the long head of biceps between 3% and 6% strain.
- **Hysteresis:** 18–19% in vivo against 6–11% in excised tendon.
- **Distal biceps stiffness:** 56–267 N/mm in vivo across groups against 30 N/mm for the cadaveric tendon–bone unit; two in-vivo studies of young men differ (170 ± 133 against 267 ± 79 N/mm).
- **Distal biceps failure load:** 204 ± 77 N (pulled from the tuberosity) against more than 580 N (clamp grip, 3 tendons).

---

## E. Muscle contraction data

### Obtained (6 files, 46 rows)

| File | Rows | Content | How read |
|---|---|---|---|
| `e_thelen2003_model_parameters.csv` | 2 | Thelen's Hill-model constants, young and old: time constants, maximum shortening velocity, passive strain at peak force, tendon strain at peak force, shape factors | raw PDF text |
| `e_thelen2003_table3_twitch_times.csv` | 12 | Twitch contraction and half-relaxation times, human ankle muscles: 8 measured rows quoted from earlier studies, 4 simulated | raw PDF text |
| `e_multi_activation_time_constants.csv` | 7 | Activation and deactivation time constants: Thelen 2003, Millard 2013, De Groote 2016 | raw PDF text |
| `e_multi_force_velocity_parameters.csv` | 7 | Maximum shortening velocity and shape factors: Thelen, Millard (fit to rat soleus), Hauraix 2015 (human in vivo), Bottinelli 1996 | 2 raw PDF, 2 abstract |
| `e_multi_specific_tension.csv` | 14 | Specific tension: elbow (Buchanan 1995), soleus and tibialis anterior (Maganaris 2001), quadriceps (O'Brien 2010), and the 22.5 N/cm² constant of Ward 2006 and Loren 1995 | 1 scan, 1 raw PDF, 3 abstract |
| `e_persad2021_gracilis_passive.csv` | 4 | Human gracilis passive tension, stress and sarcomere length at four joint configurations, in vivo | abstract plus WebFetch |

Each row carries `measured_or_assumed`. Everything from Thelen 2003, the Millard 2013 defaults and De Groote 2016 is a modelling assumption. The isokinetic rows of the Frey-Law file (item C) are the only measured human torque–velocity data obtained.

### Exists but could not be read

- **Wilkie 1949/1950** (human elbow-flexor force–velocity): PMC holds scanned pages that could not be fetched. This is the main gap for item E.
- **Bottinelli 1996:** the per-fibre-type velocity table is in a scan that could not be fetched.
- **de Koning 1985, Kojima 1991, Kawakami 1994, Fukunaga 1996, Edgerton 1990, Winters & Stark 1988:** abstracts hold no usable values.
- **Zajac 1989, Winters & Stark 1985, Winters 1995, Ralston 1949, Hasson & Caldwell 2012, Camilleri & Hull 2005, Close 1972:** not read.
- **Winters 2011 and Ward 2020** (rabbit passive tension): downloaded and skimmed; nothing extracted.
- **No measured human activation or deactivation time constant** and **no human Hill curvature constant** were obtained.

### Strongest for acceptance tests

1. **Specific tension of elbow flexors and extensors** (Buchanan 1995 rows): 99–148 and 43–91 N/cm². Arm-specific and derived from measured moments. Ranges only; per-dataset values are in a figure.
2. **Human whole-muscle passive stress** (`e_persad2021_gracilis_passive.csv`): 1.6 kPa at 15% fibre strain rising to 27.8 kPa at 59%. Two end points; partly model-mediated.
3. **Twitch times** (`e_thelen2003_table3_twitch_times.csv`): contraction time 55–146 ms in young adults, for checking activation dynamics. Ankle muscles, second-hand.

### Disagreements

- **Time constants:** Thelen prints 15 ms and 50 ms; Millard states defaults of 10 ms and 40 ms and attributes them to Thelen; De Groote uses 15 ms and 60 ms. All assumed. Millard's fit to rat soleus gives 22.8–37.8 ms for activation.
- **Maximum shortening velocity:** 10 fibre lengths/s assumed (Thelen); 5.3–5.5 fitted for rat soleus with an elastic tendon and 9.9 with a rigid one (Millard).
- **Specific tension** spans almost an order of magnitude: 15–15.5 N/cm² (Maganaris 2001), 22.5 (assumed by Ward and Loren), 45 and 140 (Holzbaur 2005), 50.8 (Saul 2015), 54–60 (O'Brien 2010), 43–148 (Buchanan 1995). Buchanan finds flexors higher than extensors; the Kawakami 1994 abstract says they are similar.
- **Passive force:** Thelen assumes passive force equals peak isometric force at 60% fibre strain; Persad measured 27.8 kPa at 59% strain, below every specific tension recorded here. The generic passive curve is much stiffer than this one human measurement. Saul 2015 starts passive force at 1.15 optimal fibre lengths.
- **Persad 2021 modulus** is printed as 44.8–125.7 MPa beside stresses of tens of kPa; recorded as printed and flagged.

---

## F. In-vivo arm muscle shape during contraction

### Obtained (8 files, 24 rows)

| File | Rows | Content |
|---|---|---|
| `f_pappas2002_biceps_shortening.csv` | 7 | Biceps tissue shortening between elbow extension (7 ± 5°) and flexion (86 ± 5°), cine phase-contrast MRI, 12 subjects: centreline at 20% and 50% of muscle length from the distal tendon at 5% and 15% MVC (mean ± SD); anterior-boundary average; passive average |
| `f_pappas2002_subjects_architecture.csv` | 1 | Subjects, upper-arm length and girth, distal aponeurosis length (7 ± 1 cm), long-head muscle length (20 ± 2 cm), aponeurosis span (34 ± 4%) |
| `f_nelson2016_fascicle_length_vs_elbow.csv` | 4 | Passive fascicle length change with elbow extension: biceps long head +2.50 cm, triceps lateral head −1.53 cm; 11 subjects |
| `f_herbert1995_brachialis_pennation.csv` | 2 | Brachialis pennation 9.0 ± 2.0° relaxed, 24.7 ± 2.4° at MVC at 90° (abstract) |
| `f_rudroff2008_elbow_flexor_thickness_fatigue.csv` | 2 | Brachialis thickness 27.7 → 30.9 mm, brachioradialis 22.8 → 25.5 mm over a sustained 20% MVC contraction (abstract) |
| `f_hodges2003_ultrasound_sensitivity.csv` | 2 | Thickness change detectable from 4% MVC (biceps) and 5% (brachialis); little change above 30% MVC (abstract) |
| `f_hallock2018_biceps_csa_deformation.csv` | 1 | One subject: biceps area change under load up to 5.9 cm² (54% of unloaded) |
| `f_hallock2020_brachioradialis_force_correlation.csv` | 5 | One subject: correlation of brachioradialis area, thickness and aspect ratio with elbow force |

### Exists but could not be read

- **Hodges et al. 2003, full text** (paywalled): by its abstract, biceps and brachialis thickness, pennation and fascicle length from 0 to 100% MVC. This is the dataset item F asked for.
- **Herbert & Gandevia 1995, full text:** on PMC as a page scan that could not be retrieved.
- **Asakawa et al. 2002** (J Mech Med Biol; aponeurosis and fascicle angles of biceps): closed access.
- **Fukunaga et al. 2001:** closed access.
- **OpenArm 1.0 / 2.0** (CC BY 4.0): volumetric ultrasound of the arm at several elbow angles and loads with biceps segmentations. Not downloaded; no numbers are printed, so thickness or area against angle would have to be computed from the volumes.
- Kubo, Akagi, Miyatani, Kawakami and Ichinose were not attempted.

### Strongest for acceptance tests

1. **`f_pappas2002_biceps_shortening.csv`** — for claims A7 and A8. The only dataset with group statistics, a defined motion and two loads. A 3D biceps with an internal aponeurosis should reproduce about 21% uniform shortening along the anterior boundary against 7% (5% MVC) or 4% (15% MVC) near the distal aponeurosis and 26–28% at mid-belly. Only two positions along the muscle are tabulated.
2. **`f_nelson2016_fascicle_length_vs_elbow.csv`** — fibre excursion with elbow angle for a flexor and an extensor in living subjects.
3. **`f_herbert1995_brachialis_pennation.csv`** — a large architectural change with effort; abstract only.

For claim A8 as worded ("muscle thickness follows the trend of the in-vivo recording") only trend statements exist in readable form. If A8 needs a curve, the OpenArm volumes are the realistic route.

### Disagreements

- **Brachialis pennation:** 9° relaxed and 25° at MVC in vivo against 0° in cadaver.
- **Biceps fascicle fraction:** Pappas's aponeurosis span implies centreline fascicles of 66% of muscle length; Murray 2000 implies 59%.
- **Inside Pappas 2002:** Methods give height 160–188 cm; Table 1 gives 181.9 ± 11.6 cm.

---

## G. Body-segment and muscle-size scaling

### Obtained (12 files, 197 rows)

| File | Rows | Content |
|---|---|---|
| `g_deleva1996_table4_arm_segments.csv` | 14 | Upper arm, forearm, hand, both sexes, joint-centre endpoints and three alternative endpoint sets: segment length, mass / body mass, CM position / segment length, three radii of gyration / segment length |
| `g_deleva1996_tables1_2_arm_landmarks.csv` | 18 | Zatsiorsky's segment lengths and joint-centre offsets from bony landmarks |
| `g_clauser1969_arm_segment_ratios.csv` | 14 | 13 male cadavers: segment weight / body weight and CM ratios for total arm, upper arm, forearm + hand, forearm, hand (range, mean, SE, SD, CV) |
| `g_clauser1969_tables24_25_cadaver_study_comparison.csv` | 45 | Arm rows of Clauser's comparison of cadaver studies, including Dempster raw and adjusted |
| `g_duarte_winter_dempster_arm_segments.csv` | 5 | The Dempster-via-Winter table from a CC BY repository (a secondary transcription, not the book) |
| `g_holzbaur2007vol_table1_subjects.csv` | 16 | Ten young adults: age, height, mass, humerus, radius and ulna length, arm length, arm and forearm circumference |
| `g_holzbaur2007vol_text_scaling_values.csv` | 20 | Volume shares by joint and action, strength of volume-fraction scaling, r² against height and mass |
| `g_vidt2012_table1_older_adult_subjects.csv` | 21 | 18 older adults individually with means |
| `g_vidt2012_table3_older_adult_muscle_volumes.csv` | 23 | Muscle volumes, cohort, men, women |
| `g_vidt2012_table4_volume_fraction_and_joint_moment.csv` | 6 | Volume fractions and joint moments (also item C) |
| `g_saul2015_table1_model_segment_inertia.csv` | 7 | Mass, CM and inertia tensor of each model body for a nominal 1.77 m, 75 kg male (model inputs) |
| `g_decostre2015_wrist_torque_regressions.csv` | 8 | Ln(wrist torque) on height (children) and on height, age, sex (adults) |

How muscle size scales, from what was read:
- **Within young adults, individual muscle volume scales with total upper-limb muscle volume, not with body size.** Mean volume fraction × total volume explains 85% of variation in individual muscle volume on average.
- **Total volume against body size is weak.** In the five men r² = 0.77 with height (p = 0.05) and 0.40 with mass (p = 0.25); the five women show almost no relation. **No regression equation of volume on height or mass is printed.**
- **Strength follows volume:** functional-group volume explains 68–95% of variation in joint moment in young adults and 40.6% on average in older adults.
- **Moment arms** scale with attachment distance (Murray 2002) and, for three muscles, with radius length; no equation in bone length is printed.

### Exists but could not be read

- **Dempster 1955:** DTIC and the University of Michigan repository refused the download. Present only second-hand.
- **Winter 2009** (textbook table and the segment-length-over-stature diagram after Drillis & Contini): not fetched. **Segment length as a fraction of stature therefore comes from no printed source here**; the only values are a division of de Leva's mean lengths by mean stature, in a column labelled as derived.
- **Chandler et al. 1975:** DTIC refused. **Dumas et al. 2007:** closed access.
- **NASA Anthropometric Source Book, Volume 1:** openly downloadable but 485 MB; not downloaded. Probably the most useful free compilation still unread.
- **Clauser 1969 regression equations:** in the downloaded report but not transcribed, because the dot-matrix digits are too easy to misread.

### Strongest for use

1. **`g_deleva1996_table4_arm_segments.csv`** as the segment-inertia input. The only set referenced to joint centres, both sexes, all three radii of gyration, confirmed by three independent reads. Limitation: young, athletic subjects.
2. **`g_clauser1969_arm_segment_ratios.csv`** as the cross-check with spread (for example upper arm 2.63 ± 0.22% of body weight, range 2.2–3.1%).
3. **Holzbaur 2007 volume fractions** (`b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv`) as the muscle-size scaling rule: scale every muscle by one total-volume ratio.

### Disagreements

- **Mass fractions agree** across Dempster, Clauser and de Leva (upper arm 2.6–2.8%, forearm 1.4–1.6%, hand 0.6–0.65%).
- **CM fractions do not, because endpoints differ.** Upper arm CM from the proximal end: 43.6% (Dempster), 51.3% (Clauser), 57.7% (de Leva, joint centres). A CM fraction must only be used with its own endpoints.
- **The two second-hand copies of Dempster disagree** on the hand CM (49.4% in Clauser's table, 0.506 in the Winter table) and on forearm + hand (67.7% against 0.682). The original was not read.
- **Radii of gyration** differ in the same way (upper arm, transverse, about the CM: 0.322 Winter/Dempster against 0.269 de Leva).
- **Printed errors:** de Leva's caption gives female stature as "173.5 m"; Clauser's Table 25 prints the forearm CM ratio as "3.90" where its own Table 21 gives 38.96.
- **Age breaks simple scaling.** Vidt: total upper-limb muscle volume is 16.5% lower in older adults at similar body mass. A volume rule from young adults holds for young adults only.
- **Total muscle volume:** 2554 ± 1167 cm³ (10 young adults) against 2134 ± 615 cm³ (18 older adults). Holzbaur notes the Visible Human volumes used by Garner & Pandy are almost 2.5 times their young-adult mean.

---

## Recommended acceptance datasets by claim

| Claim | Dataset | Why | Condition |
|---|---|---|---|
| A2 moment arms | `a_murray2002_table3_peak_moment_arms.csv`, `a_murray2000_table2_elbow_muscle_summary.csv` | Primary, 9–10 specimens, SD and range for peak and peak angle, verified twice against raw text | Tests peaks, averages and peak angles, not the whole curve |
| A3 elbow torque against angle | `c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv` | Only tabulated torque–angle set; 54 subjects with SD | Confirm the unit (N·m assumed) against the published PDF |
| A3 absolute strength and scaling | `c_holzbaur2007mom_table1_max_isometric_moments.csv` with `b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv` | Strength and muscle volume in the same individuals | One posture per joint |
| A4 tendon strain | `d_ward2006_table1_digital_flexor_tendons.csv`, in-vivo rows of `d_multi_tendon_properties.csv` | Upper-limb tendons from a verified table; in-vivo values bound the range | Published range is wide (0.8–5.6%, 8% for free Achilles tendon) |
| A7, A8 3D muscle | `f_pappas2002_biceps_shortening.csv` | Group statistics for non-uniform shortening | Strain, not thickness; A8 as worded has no tabulated curve |
| M6 scaling | `g_deleva1996_table4_arm_segments.csv`, Holzbaur volume fractions | Joint-centre-referenced inertia; one-ratio muscle scaling | No printed volume-on-height equation |

## Open points for the plan owner

1. **Claim A2 wording.** With no tabulated curves, either test peaks, averages and peak angles, or obtain curve data another way: check what Murray 2002's journal-website supplement holds, or get subscription copies of An 1981 and Ettema 1998.
2. **Frey-Law unit.** One look at the published PDF settles it.
3. **Ackland 2008.** Check the 54 values against the PDF before using them; rows 13–18 had a single pass.
4. **Paywalled primaries.** Lieber 1990 and 1992, Jacobson 1992 and Langenderfer 2004 would replace second-hand forearm and shoulder architecture with measured values and SDs. Garner & Pandy 2001 would add strength against angle for the shoulder and forearm.
5. **Specific tension.** Choose it together with the PCSA source; this is the largest single source of disagreement in the data.
6. **Claim A8.** Decide whether a trend statement is enough or whether to derive thickness curves from the OpenArm volumes.
