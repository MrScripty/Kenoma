# R48b: the arm's two fat layers across the MULTIS cohort (rest and peak ultrasound frames)

Data lane R48b. Written on 2026-11-30 from `feature/accurate-arm-baseline` (fast-forwarded before work). **Low-resource lane: no cargo, build, test or tissue run.** Nothing in the model, tests or book was changed.

**Why this was asked.** R48a's pilot (`r48a-multis-fat-layers-pilot.md`) found the membranous layer visible in 7 of 12 trials, but it read only one subject per sex per site. The owner approved (2026-11-30) fetching the rest and peak frames of the whole in vivo cohort, about 0.12 GB, by HTTP byte range, with a hard cap of about 0.15 GB counting everything, and no loading ramps or whole videos.

**What was done.**
- Fetched three frames (two at rest and the peak-force frame) of every central arm indentation trial: 378 trials on 95 subjects (47 men, 48 women). One trial has no cine in the archive (MULTIS051-1, posterior upper arm).
- **Downloaded in total: 107.46 MB** (107,458,386 bytes; `tools/research/r48b/manifest.tsv`). This counts the directory listings (1.95 MB), the 8 KiB headers (3.10 MB) and the frames (102.42 MB). Outside the manifest: two transient HTTP 403 refusals (2 × 282 bytes) and a 200-byte range probe. That is 72 % of the cap.
- File types were checked with `file`: 1,134 JPEG frames, 378 DICOM headers, 95 HTML listings.
- Ran R48a's automatic reader (**reader A**, `layers.py`, unchanged) on all 1,134 frames.
- Because reader A did not hold up on the cohort (section 2), added two blind visual readings:
  - **reader B**: this lane, on 80 random trials, 10 per site and sex;
  - **reader C**: an independent helper agent with the same written protocol, on 40 of B's trials, blind to A and B.
- Scripts: `tools/research/r48b/` (README there). Derived numbers only: `out/r48b_trials.csv` (per trial, with sex, age and BMI), `out/r48b_site.csv`, `out/r48b_auto.csv`, `out/r48b_reader_b.csv`, `out/r48b_reader_c.csv` and `out/r48b_summary.txt`. **No frame, image or DICOM is committed.** The frames are in git-ignored `local/research-data/r48a/frames-cohort/`, a new, empty directory. The `frames/` directory the brief named already held R48a's PNGs, so it was not used.

**Labels:**
- **measured**: read from a source or from data;
- **derived**: arithmetic on measured values;
- **judged**: a reading no source states, including the visual readings;
- **lead**: too noisy or too few to be a target.

**Jargon** (as R48a):
- *SAT and DAT*: the superficial and deep fat.
- *Membranous layer*: the superficial fascia, the sheet between them.
- *Septa*: fibrous strands dividing the fat into lobules. They show as arched, zigzag or oblique short lines.
- *SAT share*: SAT thickness divided by the whole fat thickness.
- *Cohen's kappa*: agreement between two readers beyond chance. 0 means chance and 1 means perfect.

## Summary

1. **The automatic reader does not transfer from the pilot to the cohort.** On 80 random trials, reader A agrees with the visual reading on the class in 0.54 of trials (kappa 0.20). Only 11 of the 23 trials A calls unambiguous show one line to reader B. A misses 16 of B's 29 single lines.
   - The two visual readers agree with each other in 35 of 40 trials (kappa 0.80), and their depths differ by a median of 0.20 mm.
   - R48a's 12-of-12 agreement held on hand-picked trials (BMI 23–26, fat 3–11 mm). The cohort spans BMI 17–45 and fat 0.6–40 mm, and includes tilted, curved-skin and low-contrast images.
   - A's errors:
     - it takes the lower border of the dermis or a vein's wall for a sheet;
     - it treats the laminated fat of the posterior arm, which has many lines, as having none (its contrast threshold is relative to a band full of lines);
     - it mislabels a sloping fascia.
   - **So the cohort-wide counts below are reader A's (derived, biased), and the visual sample is the better estimate (judged, n 10 per site and sex).**
2. **Visibility by site** (reader B, sexes weighted equally):

   | Site | One line | Several lines | None |
   |---|---|---|---|
   | UA_AC (central anterior upper arm) | 0.45 | 0.05 | 0.50 |
   | UA_PC (central posterior upper arm) | 0.25 | **0.55** | 0.20 |
   | LA_AC (central anterior forearm) | 0.50 | 0.05 | 0.45 |
   | LA_PC (central posterior forearm) | 0.25 | 0.00 | **0.75** |

   - The sexes differ little: within 0.1 at every site except UA_PC, where several lines are seen in men 0.6 and women 0.5.
   - Reader A gives 0.15 several lines on UA_PC and 0.65 none on UA_PC.
3. **Several lines on the posterior upper arm match `pirri2022`'s doubled membranous layer.** Readers B and C both see two to four lines there in about half the subjects of each sex. On the other sites several lines are rare (0–0.05), apart from veins in long axis.
4. **Where one line is seen, the SAT share is about 0.5 at every site** (derived from the judged depth and MULTIS's measured fat; sexes weighted equally):

   | Site | Reader B | Reader A, cohort |
   |---|---|---|
   | UA_AC | 0.40 | 0.49 |
   | UA_PC | 0.51 | 0.52 |
   | LA_AC | 0.59 | 0.52 |
   | LA_PC | 0.42 | 0.48 |
   | all sites | **0.49** (men 0.44, women 0.53; n 13 and 16) | — |

   - The spread is wide: 0.15–0.83 in B, with per-site quartiles of 0.28–0.37 (lower) and 0.67–0.78 (upper) in A.
   - Where several lines are seen, the shallowest lies at 0.39 and the deepest at 0.73 (B, sexes equal).
   - R47a's derived 0.13 (`yamada2024`, at the cephalic vein) is seen in no trial away from a vein. The lowest single-line share was 0.15.
5. **Thicknesses where one line is seen** (B, sexes equal; n 4–5 per sex per site):

   | Site | SAT (mm) | DAT (mm) |
   |---|---|---|
   | UA_AC | 2.2 | 2.5 |
   | UA_PC | 5.9 | 5.8 |
   | LA_AC | 3.6 | 2.4 |
   | LA_PC | 1.3 | 2.0 |

   - Women's SAT is thicker than men's: 4.1 against 2.3 mm over all sites.
   - Their DAT differs less: 3.3 against 2.7 mm.
6. **How each layer thins from rest to peak force cannot be measured reliably with reader A.**
   - Where reader A tracks one line at rest and at peak (45 trials), the per-layer strains scatter and change sign.
   - In the 11 trials where A and B agree on the line, the DAT's share of the fat's thinning is 0.12–0.81 in the physically sensible cases (median about 0.2–0.3), with three cases out of range.
   - **R48a's lead that DAT carries 0.8–1.1 of the thinning is not confirmed.** By strain, the two layers thin comparably (lead).
7. **For ST4 (section 6):**
   - adopt a SAT share of **0.5** at all four central sites (derived), with **0.3–0.7** as the sensitivity range (derived);
   - keep 0.13 only as a vein-level lower bracket (judged);
   - keep DAT's stiffness equal to SAT's, with 0.5× as a sensitivity (judged);
   - treat the posterior forearm as mostly one fat layer (judged).
   - **Still needing an anatomical reference:**
     - which of several lines is the membranous layer on the posterior arm;
     - whether "none" means no sheet or a sheet that is not echogenic;
     - a per-layer compliance.

## 1. What was fetched and how

| Step | What | Notes |
|---|---|---|
| Trials | R25b's in vivo indentation trials at UA_AC, UA_PC, LA_AC and LA_PC (the trial the archive's `TA_inclusion.xml` names) | 379 trials, 95 subjects; the subjects' sex, age, BMI and activity come from `r25b_subjects.csv` (MULTIS's configuration files) |
| Frames | rest1 is MULTIS's first analysed frame; rest2 is its third (both at the least load); peak is the frame of the largest \|F − F0\| (R25b's force processing) | the same frames R48a read on the pilot trials |
| Boundaries | MULTIS's readers' skin and fat thickness at each frame (`neumann2018`; R25b's local XMLs, not fetched again) | measured |
| Listings | each subject's `Ultrasound/` index (95 pages) | finds the trial's cine |
| Header | bytes 0–8191 of each cine: the DICOM header and basic offset table (about 4.6 KB used) | the table locates every frame |
| Frames | one byte range per frame (the JPEG fragment and its 8-byte item tag; the tag and the JPEG start are checked; the tag is stripped on saving) | 61–121 kB per frame, median 90.7 kB |

- **Reproduces the pilot exactly.** On the 8 pilot trials the cohort selection shares, reader A returns the same frames, line counts and depths as R48a (`r48b_summary.txt` 9).
- **Cohort** (`r48b_summary.txt` 1): men aged 43 ± 16 (BMI 27.3 ± 4.8), women 39 ± 17 (BMI 27.3 ± 6.6). It is older and heavier than the pilot's eight subjects.

## 2. The readers and their agreement

**Classes** (judged rules, `summary.py`):
- *unambiguous*: one candidate line in both rest frames, within 0.5 mm;
- *multiple*: two or more lines in either rest frame, or one line that moves by more than 0.5 mm;
- *absent*: none in either frame, or in one frame only. "Too thin" marks fat under 1.0 mm, where the reader's margins leave no room for a line.

**Readers B and C** read the unmarked band crop of the rest1 frame. The crop is stretched three times in depth and shows a millimetre scale and MULTIS's skin and fat ticks, but no reader-A marks. Each reader:
- counts only lines that span most of the width and run roughly parallel to the skin or fascia;
- does not count septa, the deep fascia band at or near MULTIS's fat bottom, or the dermis's border.

B's sample is random: seeds 48, 4848 and 484848, 10 per site and sex, listed in `reader_b_sample.txt`. Two of its trials are pilot trials that this lane had seen before. C is an independent agent given only the protocol and the 40 images.

| Comparison | Agreement | Kappa | Notes |
|---|---|---|---|
| A against B (80 trials) | 43/80 (0.54) | 0.20 | A unambiguous: 11 B-single, 5 B-multiple, 7 B-none. A absent: 16 B-single, 6 B-multiple, 30 B-none |
| A against C (40) | 20/40 (0.50) | 0.16 | — |
| **B against C (40)** | **35/40 (0.88)** | **0.80** | the 5 disagreements: three partial lines C counted as weak and B did not (UA_AC, two LA_PC); one tilted vein-like wall C counted as a single line and B did not (LA_AC); one UA_PC trial B read as two lines and C as one (C excluded the deeper, scalloped line) |
| Line depth, B against C (11 lines both saw) | median 0.20 mm, mean 0.21 ± 0.18 | — | — |

**Reading:**
- Visual reading of the class is repeatable between two readers.
- The automatic reader is not a substitute for it on this cohort.
- R48a's pilot agreement (12/12) does not generalise.

The cohort-wide A counts (`r48b_summary.txt` 2) are kept as reader A's output, with this bias:

| Site | A: unambiguous / multiple / absent (sexes equal) | B |
|---|---|---|
| UA_AC | 0.29 / 0.06 / 0.65 | 0.45 / 0.05 / 0.50 |
| UA_PC | 0.20 / 0.15 / 0.65 | 0.25 / 0.55 / 0.20 |
| LA_AC | 0.25 / 0.13 / 0.62 | 0.50 / 0.05 / 0.45 |
| LA_PC | 0.10 / 0.01 / 0.89 | 0.25 / 0.00 / 0.75 |

A's deep-fascia line was found in 502 of 756 rest frames. Where it is missing, depths fall back on the surface registration, whose error R48a measured at about 0.6 mm.

## 3. Results

### 3.1 How often the line is unambiguous, multiple or absent, by site and sex

| Site | Sex | Reader B (n 10): single / multiple / none | Reader A (n 46–48): unambiguous / multiple / absent |
|---|---|---|---|
| UA_AC | M | 0.4 / 0.1 / 0.5 | 0.38 / 0.06 / 0.55 |
| UA_AC | F | 0.5 / 0.0 / 0.5 | 0.19 / 0.06 / 0.75 |
| UA_PC | M | 0.2 / 0.6 / 0.2 | 0.20 / 0.11 / 0.70 |
| UA_PC | F | 0.3 / 0.5 / 0.2 | 0.21 / 0.19 / 0.60 |
| LA_AC | M | 0.5 / 0.0 / 0.5 | 0.28 / 0.15 / 0.57 |
| LA_AC | F | 0.5 / 0.1 / 0.4 | 0.23 / 0.10 / 0.67 |
| LA_PC | M | 0.2 / 0.0 / 0.8 | 0.04 / 0.00 / 0.96 |
| LA_PC | F | 0.3 / 0.0 / 0.7 | 0.15 / 0.02 / 0.83 |

**What the "none" trials look like (B's and C's notes):**
- lobules capped by arched or zigzag septa down to the fascia;
- or thin fat (under about 1.5 mm);
- or a low-contrast, tilted or curved-skin image.

**Fat thickness by A's class** (`r48b_summary.txt` 3): several lines go with thicker fat. On UA_PC the median fat is 10.9 mm for several lines against 9.1 and 8.4 mm for one and none.

### 3.2 Against `pirri2022`

`pirri2022` (30 subjects, 6–15 MHz, minimal pressure) saw the superficial fascia at all eight upper-limb sites. They describe it as doubled in the posterior arm and merging with the deep fascia toward the wrist. They give no frequency.

**This cohort (judged):**
- **Posterior upper arm:** several lines in 0.55 of trials (men 0.6, women 0.5). C agrees on 5 of B's 6 multiple trials there in their shared sample. This is the only site where several lines are common, as Pirri describes.
- **Spacing there:** the first two lines lie a median 2.2 mm apart (reader A, 9 trials).
- **Posterior forearm:** no line in 0.75 of trials. This is consistent with the layer merging with the deep fascia distally. It is also consistent with a DAT thinner than the reader can resolve (about 0.6 mm), because the fat there is thin (median 2.7 mm).
- **Pirri sees the fascia everywhere; MULTIS shows a line in only half the trials elsewhere.** MULTIS's probe is a 5.7 MHz 14L5 or a 3.8 MHz 9L4 under preload, against Pirri's 6–15 MHz probe at minimal pressure. So "none" here is a detection limit, not evidence of absence (judged).

### 3.3 SAT, DAT and SAT share where one line is seen

**Reader B** (judged depth; MULTIS fat measured; SAT = line depth − MULTIS skin; share = SAT / fat; `r48b_summary.txt` 10). Values are the mean of the men's and the women's means:

| Site | SAT share M / F / sexes equal | SAT mm, sexes equal | DAT mm, sexes equal | n (M, F) |
|---|---|---|---|---|
| UA_AC | 0.33 / 0.47 / **0.40** | 2.21 | 2.54 | 4, 5 |
| UA_PC | 0.43 / 0.58 / **0.51** | 5.89 | 5.80 | 2, 3 |
| LA_AC | 0.50 / 0.68 / **0.59** | 3.61 | 2.35 | 5, 5 |
| LA_PC | 0.54 / 0.29 / **0.42** | 1.34 | 2.03 | 2, 3 |
| all | 0.44 / 0.53 / **0.49** | 3.18 | 2.98 | 13, 16 |

**Several lines** (B; shallowest and deepest line's share, sexes equal):
- all sites: 0.39 and 0.73;
- UA_PC: 0.37 and 0.72 (men 0.25 / 0.66, women 0.49 / 0.78).

**Reader A, cohort-wide, its unambiguous trials** (derived; about half of these are not single lines to B):

| Site | SAT share M / F / sexes equal | SAT mm, sexes equal | DAT mm, sexes equal | n (M, F) |
|---|---|---|---|---|
| UA_AC | 0.47 / 0.52 / 0.49 | 2.71 | 2.42 | 18, 9 |
| UA_PC | 0.60 / 0.44 / 0.52 | 4.95 | 4.29 | 9, 10 |
| LA_AC | 0.50 / 0.55 / 0.52 | 3.14 | 2.69 | 13, 11 |
| LA_PC | 0.40 / 0.55 / 0.48 | 1.74 | 1.49 | 2, 7 |

- Where A and B both see one line (11 trials), their shares differ by a median of about 0.07. One trial (MULTIS090-1, UA_PC) is off by 0.37, because A found a different line.
- In A's unambiguous trials, SAT tracks the total fat (r 0.79–0.95) more closely than DAT does (r 0.36–0.43). The share depends only weakly on the fat (r 0.15–0.28; 0.86 on LA_PC, n 9) and on BMI (r 0.11–0.29). A constant share is therefore a fair first model (derived; A's misreads dilute these).

The per-subject values, with sex, age and BMI, are in `out/r48b_trials.csv` (reader A, every trial) and `out/r48b_reader_b.csv` / `out/r48b_reader_c.csv` (the visual readings, joined to `r48b_trials.csv` by trial).

### 3.4 From rest to peak force (lead)

| Group | Result |
|---|---|
| A unambiguous at rest and one line at peak (UA_AC 17, UA_PC 11, LA_AC 14, LA_PC 3) | Mean SAT strains range from −0.95 to 0.13 by site and sex, against fat strains of 0.08–0.24. The mean is pulled by trials where the line jumps between frames. Median DAT share of the thinning (fat thins ≥ 0.3 mm), sexes equal: UA_AC 0.48, UA_PC 0.36, LA_AC 0.18 |
| A and B agree on one line (11 trials) | DAT share of the thinning: 0.17, 0.21, 0.31, 0.12 and 0.81 in the five physically sensible trials with ≥ 0.3 mm thinning. Three are out of range (the line jumps). The remaining trials thin by less than 0.3 mm |

**Reading (lead):**
- The cohort does not support R48a's pilot lead that DAT takes 0.8–1.1 of the fat's thinning.
- Where the line is tracked cleanly, SAT thins at least as much as DAT by strain.
- A per-layer compliance needs the visual reading on rest and peak frames of a subset, or the whole ramp (R48a's option 2). It cannot come from reader A.

## 4. What this changes in R48a's table (R47a section 2.4)

| Item | After R48a | After R48b | Label |
|---|---|---|---|
| SAT share, forearm | bracket 0.13–0.6 | **0.5 away from veins** (B: LA_AC 0.59, LA_PC 0.42; A 0.48–0.52), spread 0.25–0.82; 0.13 only at a vein (`yamada2024`) | derived; the vein bracket judged |
| SAT share, upper arm | 0.57–0.67 single; rule-dependent elsewhere | **0.5** (B: UA_AC 0.40, UA_PC 0.51; A 0.49–0.52). With several lines on UA_PC: 0.37 shallowest, 0.72 deepest | derived |
| Posterior forearm | no sheet in both pilot subjects | no visible line in 0.75 (B) to 0.89 (A) of trials; where seen, share 0.42 | judged |
| Posterior upper arm | two or three lines in both pilot subjects | several lines in 0.55 of trials, both sexes (`pirri2022`'s doubled layer) | judged |
| DAT stiffness | lead: DAT carries 0.8–1.1 of the thinning | **not confirmed**: comparable strains where tracked cleanly | lead |
| Reader A | 12/12 against B | 0.54 against B, 0.50 against C (kappa 0.16–0.20); B against C 0.88 (kappa 0.80) | measured (agreement) |

## 5. Owner-facing question: none

There is no new trade-off to decide. A visual reading of the peak frames (already downloaded, nothing to fetch) would give per-layer thinning on the trials with one line. It is listed below as an option for a later lane.

## 6. What ST4 could adopt, and what still needs an anatomical reference

| Value for ST4's two-layer fat | Proposed | Label | Basis |
|---|---|---|---|
| SAT share at UA_AC, UA_PC, LA_AC, LA_PC | **0.5**, one value at all four sites (site means 0.40–0.59 are within the reading spread) | derived | B's single lines, sexes equal 0.49 (n 29); A's cohort unambiguous trials 0.48–0.52 |
| Sensitivity range | **0.3–0.7** | derived | A's per-site quartiles 0.28–0.37 and 0.67–0.78; the multiple-line bracket 0.39–0.73 |
| Low bracket at a superficial vein | 0.13 | derived (R47a) / judged scope | `yamada2024`; never seen away from a vein |
| Sex difference | none in the share by default; women's SAT thicker in millimetres (4.1 against 2.3, from MULTIS's thicker fat) | derived | B, n 13 and 16 |
| Posterior forearm | one layer by default, or the 0.5 share where a sheet is modelled | judged | no visible line in 0.75–0.89 |
| Posterior upper arm | one membranous sheet at share 0.5; the second line as an optional interface | judged | several lines in 0.55; the shallowest 0.37 and the deepest 0.72 bracket it |
| DAT shear modulus | as SAT (R25b's 6.33 kPa), 0.5× as a sensitivity | judged | the pilot's softer-DAT lead not confirmed |
| Membranous layer's thickness | not measurable here | — | `pirri2022` gives 0.40–0.53 mm (measured) |

**Still needing an anatomical reference** (dissection, histology, or MRI of the same site):
- **Which line is the membranous layer where there are several** (posterior arm). Grey-scale images cannot tell. A sweep following a superficial vein into the splitting sheet (`abuhijleh2006`) or a matched MRI would.
- **Whether "none" is a missing sheet or one below the probe's resolution.** About half the anterior trials and three quarters of the posterior forearm trials show no line at MULTIS's 3.8–5.7 MHz, where `pirri2022` saw a sheet at every site at 6–15 MHz.
- **A per-layer stiffness or compliance.** This needs a visual reading of the peak frames (already local), or the loading ramps (not approved).
- **The share at veins against away from them.** This needs a cross-sectional sweep, which MULTIS did not record.

## Data requests

`data-requests.md`, row 1.R47a (MULTIS cine): R48b's outcome added. Option 1 is done (107.46 MB). Options 2 and 3 were not fetched. No new request is raised.

## Sources

No new sources. Used:

| Id | Use |
|---|---|
| `multis-simtk` | the cine frames, configuration and thickness XMLs (CC BY 4.0); notes updated with this fetch |
| `neumann2018` | MULTIS's in vivo protocol and its readers' skin and fat thicknesses |
| `pirri2022` | the superficial fascia at the arm's sites: doubled posterior, merging toward the wrist; 0.40–0.53 mm thick |
| `yamada2024` | the forearm's slip plane at the cephalic vein (R47a's 0.13) |
| `abuhijleh2006` | the membranous layer splits round the superficial veins |

## Checks

- `python3 -I tools/research/r48b/summary.py ...` reproduces every number above (`out/r48b_summary.txt`; command in the README).
- On the 8 shared pilot trials, reader A reproduces R48a's frames, counts and depths exactly.
- `python3 tools/book/sources.py check`: passes.
- No cargo, book or lab check was run: no code, chapter or lab was touched.
