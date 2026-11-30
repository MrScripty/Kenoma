# R48a: can the MULTIS ultrasound cines separate the arm's two fat layers? A pilot

Data lane R48a. Written on 2026-11-30 from `feature/accurate-arm-baseline` (fast-forwarded before work). **Low-resource lane: no cargo, build, test or tissue run.** Nothing in the model, tests or book was changed.

**Why this was asked.** R47a (`r47a-skin-tension-fat-layers.md` section 2) found no measurement of the superficial and deep fat layers' thickness on the arm. Its two-layer design for ST4 rests on one derived number: about 0.13 of the forearm's fat moves with the skin (`yamada2024`, at the cephalic vein). R47a proposed reading the MULTIS ultrasound cines, which no round had opened, to see whether the membranous layer between the two layers is visible. The owner approved a pilot of about 200 MB on 2026-11-30.

**What was done.**
- Chose 12 trials on 8 MULTIS subjects (4 men, 4 women): the central anterior and posterior upper arm and forearm (R25b's indentation trials) and two sites near the elbow (distal anterior upper arm, proximal anterior forearm; unloaded trials).
- Fetched the first 15 MB of each cine and the trials' metadata into a new, empty, git-ignored directory. **Downloaded in total: 180.64 MB** (180.57 MB by the fetch script, plus a 64 KB header probe). Every cine was checked to be DICOM, every other file to be text.
- Read each cine with a small standard-library DICOM reader (no code from the files is run). Two readers then read the fat band at two frames per trial, and at the peak-force frame of each indentation trial:
  - **reader A**, a script tracing echogenic lines along depth profiles;
  - **reader B**, a visual reading of unmarked crops, done blind to reader A.
- Scripts: `tools/research/r48a/` (README there). Derived numbers only: `out/r48a_layers.csv` (per trial, with sex, age and BMI), `out/r48a_auto.csv`, `out/r48a_reader_b.csv` and `out/r48a_summary.txt`. **No video, frame or image is committed.**

**Labels** (as R47a):
- **measured**: read from a source or from data;
- **lead**: from a partial reading, or too few subjects to be a target;
- **derived**: arithmetic or a model on measured values;
- **judged**: a reading no source states.

**Jargon.**
- *SAT and DAT*: superficial and deep adipose (fat) tissue.
- *Membranous layer*: the superficial fascia, a thin fibrous sheet between SAT and DAT.
- *Deep fascia*: the sheet wrapping the muscles; the fat's lower boundary.
- *Echogenic line*: a bright line in the image, where tissue reflects strongly (a fibrous sheet).
- *Septa*: fibrous strands that divide the fat into lobules (*retinacula cutis*). They show as short oblique or arched lines, not as one sheet.
- *Cine*: a recorded ultrasound loop of about 300 frames.
- *SAT share*: SAT thickness over the whole fat thickness.

## Summary

1. **An echogenic line inside the fat is visible in 7 of 12 trials, but it is unambiguous in only 4.** The two readers agree on every trial's class (12 of 12):
   - **single line** in 4 trials: anterior upper arm (F), distal anterior upper arm (M), proximal anterior forearm (F), and central anterior forearm (M, a weak broad band);
   - **two or three lines** in 3 trials: anterior upper arm (M), and the posterior upper arm in both sexes. `pirri2022` describes the membranous layer as doubled over the posterior arm;
   - **no line** in 5 trials, 4 of them on the forearm: both posterior forearms, one central anterior forearm (F), one proximal anterior forearm (M), and one distal anterior upper arm (F). There the septa run from the skin to the deep fascia, and no sheet lies between.
2. **Where a line is seen, its depth is repeatable.**
   - Two frames, reader A: median difference 0.07 mm, at most 0.13 mm.
   - Reader A against reader B: median 0.19 mm, at most 0.47 mm (1.20 mm for the one weak band).
   - For scale, MULTIS's own repeated readings of one forearm trial differ by up to 1.50 mm in total fat thickness (measured, from their XMLs).
3. **Which line is the membranous layer cannot be decided from the images where there are several.** No image criterion picks one, so two rules are reported (judged):
   - rule S takes the shallowest line;
   - rule B takes the brightest line.
4. **SAT shares (reader A; derived; one subject per sex at most):**
   - single-line trials: 0.57 (anterior upper arm, F), 0.67 (distal anterior upper arm, M), 0.61 (proximal anterior forearm, F), 0.83 (central anterior forearm, M, weak);
   - anterior upper arm with the sexes weighted equally: 0.41 (rule S) or 0.66 (rule B);
   - posterior upper arm with the sexes weighted equally: 0.33 (rule S; men 0.32, women 0.34) or 0.57 (rule B).
5. **`yamada2024`'s derived 0.13 on the forearm is not reproduced.**
   - The forearm lines lie at 0.61 and 0.83 of the fat.
   - No continuous line lies near 0.6 mm below the skin in any forearm frame. A line there would have been found: the search starts 0.4 mm below the skin.
   - Yamada's slip plane is measured at a vein, where the membranous layer splits round it (`abuhijleh2006`). It need not be a sheet that is visible away from veins (judged).
6. **A lead under the probe.** In three of the four upper-arm indentation trials, the fat below the shallowest line took 0.80–1.09 of the fat's thinning at peak force. The fourth reads 1.80 on a 0.40 mm thinning, within the reading error. The deep fat seems to carry most of the compression, consistent with DAT being the looser layer (`fede2025`). This is two subjects, and SAT is taken as MULTIS's fat thickness less DAT, so it is a lead only.
7. **Recommendation (for the owner): do not fetch the full ~9.5 GB.**
   - The cines carry an offset table for their frames. Any single frame can therefore be fetched by a byte range of about 0.1 MB.
   - All about 380 central indentation trials at three frames each (two at rest, one at peak) come to about 0.12 GB. The whole loading ramps come to about 1.1–1.9 GB. The unloaded near-elbow sites for every subject add about 0.04–0.1 GB (estimates, section 5).
   - Even the full set would not settle which of several lines is the membranous layer. That needs an anatomical reference (section 6).

## 1. What was fetched

### 1.1 The trials (subject metadata from MULTIS's configuration files, as `r25b_subjects.csv`)

| Subject | Sex | Age (y) | BMI | Site | Trial | Probe | Image scale (mm/px) |
|---|---|---|---|---|---|---|---|
| MULTIS062-1 | M | 24 | 24.0 | UA_AC: central anterior upper arm | 003, indentation | 14L5 | 0.060 |
| MULTIS093-1 | F | 26 | 23.4 | UA_AC | 003, indentation | 14L5 | 0.052 |
| MULTIS029-1 | M | 31 | 23.8 | LA_AC: central anterior forearm | 015, indentation | 14L5 | 0.045 |
| MULTIS061-1 | F | 25 | 25.5 | LA_AC | 013, indentation | 14L5 | 0.037 |
| MULTIS036-1 | M | 35 | 26.1 | UA_AD: distal anterior upper arm (near the elbow) | 004, unloaded | 14L5 | 0.067 |
| MULTIS087-1 | F | 24 | 22.8 | UA_AD | 004, unloaded | 14L5 | 0.067 |
| MULTIS101-1 | M | 35 | 25.8 | LA_AP: proximal anterior forearm (near the elbow) | 013, unloaded | 14L5 | 0.052 |
| MULTIS057-1 | F | 26 | 24.5 | LA_AP | 011, unloaded | 14L5 | 0.052 |
| MULTIS062-1 | M | 24 | 24.0 | UA_PC: central posterior upper arm | 046, indentation | 9L4 | 0.067 |
| MULTIS093-1 | F | 26 | 23.4 | UA_PC | 044, indentation | 9L4 | 0.067 |
| MULTIS029-1 | M | 31 | 23.8 | LA_PC: central posterior forearm | 032, indentation | 14L5 | 0.037 |
| MULTIS061-1 | F | 25 | 25.5 | LA_PC | 029, indentation | 14L5 | 0.037 |

- **Why these trials.** Adults of normal BMI (22.8–26.1), aged 24–35, with fat 3–11 mm at the probe, which gives room for two layers. Each site has one man and one woman.
- **The four central sites** are R25b's indentation trials, so the compression of each layer can be read.
- **The near-elbow sites** have only unloaded trials, which MULTIS calls anatomical.
- **"About 8 videos" became 12 part-cines.** Reading 15 MB of each (half the file) left room for the posterior sites. That matters because the full set R47a priced includes them, and the posterior upper arm uses the coarser 9L4 probe.

### 1.2 The files

- **Format.** Siemens S3000 cines: JPEG-baseline multi-frame DICOM (transfer syntax 1.2.840.10008.1.2.4.50), 768 × 1024 RGB, 301–396 frames.
  - The image's scale is in the DICOM header (0.037–0.067 mm per pixel, depending on the depth setting).
  - The 14L5 probe runs at 5.7 MHz and the 9L4 at 3.8 MHz (header values).
- **What was downloaded.**
  - The first 15 MB of each cine (142–179 frames). This covers every frame MULTIS analysed in the indentation trials (frames 39–112).
  - Each trial's manual thickness XMLs and State.cfg.
  - Directory listings, to find the files.
- **Downloaded in total: 180.64 MB.** `manifest.tsv` lists the bytes read and their sha256.
- **Type check** (`file`): 12 DICOM, 30 text. The DICOM reader parses the header as data, and Pillow decodes each JPEG frame. All of it ran isolated (`python3 -I`, or seg-env's Python with `-I`), with paths passed as arguments.
- **Licence:** `multis-simtk`, CC BY 4.0. The cines stay in `local/` anyway: the owner's rule keeps scans out of git.

## 2. How the frames were read

| Step | What | Label |
|---|---|---|
| Frames | Indentation trials: MULTIS's first and third analysed frames (0.4–1.4 N, the least load) and its peak-force frame. Unloaded trials: two of MULTIS's analysed frames. For MULTIS057-1, whose analysed frames lie past the downloaded part, frames 100 and 140 with the mean of MULTIS's three readings | — |
| Boundaries | MULTIS's own readers' skin and fat thickness at that frame (`neumann2018`, the XMLs) | measured |
| Deep fascia line | The continuous line nearest MULTIS's fat bottom, within 1.5 mm. Depths are measured from it, so DAT = fascia line − membranous line and SAT = MULTIS fat − DAT. This removes the surface registration's error: the probe's near-field lines put the detected surface 0.57 mm (median, at most 1.01) from where the fascia places it | derived |
| Reader A (`layers.py`) | 24 column blocks across the image. Six brightest connected paths are traced along depth (dynamic programming; slope ≤ 0.25 mm per block). A line is *continuous* if it sits on a local maximum 1.5 robust SDs above the fat's median in ≥ 60 % of the blocks. A candidate lies ≥ 0.4 mm below the skin and ≥ 0.6 mm above the fascia line | derived |
| Reader B | The fat band, stretched three times in depth, with a millimetre scale and MULTIS's boundaries only: no reader-A marks. Lines spanning most of the width and parallel to the skin were listed. Septa (arched, zigzag or oblique) were not counted | judged |
| Naming the layer | Rule S: the shallowest candidate. Rule B: the brightest | judged |

## 3. Results

### 3.1 Visibility (rest frame; `r48a_summary.txt` 1)

| Site | Man | Woman |
|---|---|---|
| UA_AC (central anterior upper arm) | 2 lines (B: 2) | 1 line (B: 1) |
| UA_AD (distal anterior upper arm) | 1 line (B: 1) | none (B: none) |
| UA_PC (central posterior upper arm, 9L4) | 3 lines (B: 3) | 2 lines (B: 2) |
| LA_AC (central anterior forearm) | 1 weak broad band (B: weak) | none (B: none) |
| LA_AP (proximal anterior forearm) | none (B: none; the one bright line is the deep fascia) | 1 line (B: 1) |
| LA_PC (central posterior forearm) | none (B: none) | none (B: none) |

- **Upper arm:** a line was seen in 5 of 6 trials.
- **Forearm:** a line was seen in 2 of 6 trials.
- **The posterior upper arm** showed two or three parallel lines in both sexes, with the first at the same SAT (3.52 mm in the man, 3.55 mm in the woman). This matches `pirri2022`'s doubled membranous layer there.
- **The posterior forearm** showed none in both sexes: large lobules, with septa running down to a thick fascia band. `pirri2022` reports the membranous layer merging with the deep fascia toward the wrist. The two are consistent, but a pilot cannot tell "no DAT" (thinner than about 0.6 mm) from "no echogenic sheet".
- **The 9L4 probe's images were readable.** The posterior upper arm's lines are among the clearest.

### 3.2 Repeatability (`r48a_summary.txt` 2, 3, 8)

| Comparison | Result |
|---|---|
| Two frames at rest, reader A (11 lines) | DAT differs by a median of 0.07 mm, at most 0.13 mm. The candidate count changed in 1 of 12 trials (UA_AC, F: a second line appeared at the septa's level) |
| Reader A against reader B (11 lines) | median 0.19 mm, at most 0.47 mm; 1.20 mm for the weak band (the fascia is not distinct there) |
| Class agreement | 12 of 12 |
| MULTIS's own repeated readings (three readings, two reader ids) | fat thickness range at most 1.50 mm (LA_AC, F), 0.37 mm (LA_PC, F), 0.13 mm (UA_AD, F) |

**Reading:**
- A line, once seen, is measured to about 0.1–0.5 mm, smaller than MULTIS's own between-reading spread in total fat.
- The uncertainty that matters is which line it is, not where it is.

### 3.3 SAT and DAT per trial (reader A, mean of the two rest frames; `r48a_layers.csv`; derived)

| Subject | Sex | Site | Fat (MULTIS, mm) | Lines' DAT (mm) | Rule S: SAT / DAT (share) | Rule B: SAT / DAT (share) |
|---|---|---|---|---|---|---|
| MULTIS062-1 | M | UA_AC | 4.39 | 3.35, 1.11 | 1.06 / 3.33 (0.24) | 3.30 / 1.10 (0.75) |
| MULTIS093-1 | F | UA_AC | 6.25 | 2.67 | 3.58 / 2.67 (0.57) | same |
| MULTIS036-1 | M | UA_AD | 4.27 | 1.38 | 2.85 / 1.42 (0.67) | same |
| MULTIS087-1 | F | UA_AD | 3.47 | — | — | — |
| MULTIS062-1 | M | UA_PC | 11.16 | 7.71, 3.97, 2.29 | 3.52 / 7.64 (0.32) | 8.92 / 2.24 (0.80) |
| MULTIS093-1 | F | UA_PC | 10.56 | 7.04, 2.63 | 3.55 / 7.00 (0.34) | same |
| MULTIS029-1 | M | LA_AC | 6.56 | 1.10 (weak) | 5.43 / 1.12 (0.83) | same |
| MULTIS061-1 | F | LA_AC | 6.29 | — | — | — |
| MULTIS101-1 | M | LA_AP | 4.08 | — | — | — |
| MULTIS057-1 | F | LA_AP | 5.66 | 2.25 | 3.45 / 2.21 (0.61) | same |
| MULTIS029-1 | M | LA_PC | 3.56 | — | — | — |
| MULTIS061-1 | F | LA_PC | 3.14 | — | — | — |

Per site, with the sexes weighted equally (a mean of one man and one woman; only where both have a line; `r48a_summary.txt` 5):

| Site | Rule S | Rule B |
|---|---|---|
| UA_AC | 0.41 (M 0.24, F 0.57) | 0.66 (M 0.75, F 0.57) |
| UA_PC | 0.33 (M 0.32, F 0.34) | 0.57 (M 0.80, F 0.34) |
| other sites | one sex at most: UA_AD M 0.67; LA_AP F 0.61; LA_AC M 0.83 (weak); LA_PC none | same |

These are leads, not site values: one subject per sex.

### 3.4 Against `yamada2024`'s ~0.13 on the forearm (`r48a_summary.txt` 6)

- **What the forearm images show.**
  - Of the six forearm trials, two show a line: at shares of 0.61 (LA_AP, F) and 0.83 (LA_AC, M, weak).
  - At 0.13 of these forearms' mean fat (4.88 mm), the layer would lie about 0.63 mm below the skin. No continuous line lies there in any forearm frame, and reader B saw none either.
- **The two do not contradict each other (judged).**
  - R47a derived 0.13 from where the cephalic vein's top lies and moves with the skin. The vein runs inside the membranous layer, which splits round it (`abuhijleh2006`). Yamada measured a slip at the vein's level.
  - Away from veins, the pilot sees either no sheet (4 forearm trials) or one deep in the fat (2).
  - The superficial fat over a vein can be thin while the sheet away from it lies deeper, or is not echogenic.
- **What it means for ST4.** The SAT share for the forearm is not settled. The evidence brackets it from 0.13 (at a vein, `yamada2024`, men) to about 0.6 (the pilot's lines, one subject per sex).

### 3.5 Under the probe (indentation trials, rest against peak force; `r48a_summary.txt` 7; lead)

| Trial | Force (N) | MULTIS fat (mm) | DAT below the shallowest line (mm) | Share of the fat's thinning below that line |
|---|---|---|---|---|
| UA_AC, M | 1.41 → 8.77 | 4.41 → 4.01 | 3.35 → 2.63 | 1.80 (0.40 mm thinning; within error) |
| UA_AC, F | 0.74 → 6.00 | 6.26 → 4.72 | 2.67 → 1.44 | 0.80 |
| UA_PC, M | 0.37 → 10.11 | 11.21 → 9.36 | 7.71 → 6.10 | 0.87 |
| UA_PC, F | 0.40 → 8.25 | 10.61 → 9.50 | 7.04 → 5.83 | 1.09 |
| LA_AC, M (weak band) | 1.14 → 5.24 | 6.56 → 6.20 | 1.10 → 1.06 | 0.11 |

- On the upper arm the fat below the first sheet takes most of the thinning.
- This suggests that a two-layer ST4 model would put most of the fat's compliance in DAT (lead; two subjects; SAT carries MULTIS's reading error).
- The lines can be tracked under load, so a per-layer compliance (T-F3 per layer) is feasible where a line is seen.

## 4. What this changes in R47a's two-layer design (section 2.4)

| Item | R47a | After R48a | Label |
|---|---|---|---|
| Superficial share, forearm | 0.13 (0.05–0.45) | bracket **0.13–0.6**: 0.13 at a vein (`yamada2024`); 0.61 and 0.83 where a sheet is seen away from veins (2 of 6 trials); no sheet in 4 of 6 | derived (pilot) / judged |
| Superficial share, upper arm | as the forearm | **0.57–0.67** where one line is seen (UA_AC F, UA_AD M); 0.24 or 0.75 in UA_AC M (two lines). The posterior arm has a first sheet at **0.32–0.34** (both sexes) and one or two more below | derived (pilot; one subject per sex) |
| Posterior forearm | — | no sheet resolvable between the skin's septa and the fascia (both sexes): one fat layer, or DAT < 0.6 mm | judged |
| DAT stiffness | as SAT; 0.5× as a sensitivity | lead that DAT carries 0.8–1.1 of the fat's thinning on the upper arm (3 of 4 trials): keep the 0.5× sensitivity, and consider softer | lead |

No model value is changed by this lane. ST4 should run its two-layer step at the two ends of the bracket and report T-F7 under each.

## 5. Recommendation: the full set (for the owner)

**Do not fetch the full ~9.5 GB.** The pilot shows that whole cines are not needed:
- The cines carry a filled DICOM offset table (`dicom_lite.py`, checked on three files). The header and any one frame can therefore be fetched by byte ranges: about 4 KB plus about 0.1 MB per frame (estimate, from 15 MB holding 142–179 frames).
- **Option 1 (about 0.12 GB):** two rest frames and the peak frame of all about 380 central indentation trials (95 subjects × 4 sites). This gives line visibility, SAT and DAT under both rules by site and sex for the whole cohort, and the rest-to-peak thinning of each layer.
- **Option 2 (about 1.1–1.9 GB):** the same with each trial's whole analysed loading ramp (MULTIS analysed 28–50 frames). This gives a per-layer compliance regression, as R25b did for the whole fat.
- **Option 3 (about 0.04–0.1 GB, can be combined with either):** two frames of the unloaded trials near the elbow for every subject: UA_AD and LA_AP, and up to four of their medial, lateral and posterior neighbours.
- All three exceed the approved 200 MB, so they need the owner's approval. Each is under 20 % of the 9.5 GB.

**Is any cohort read worth it?** Yes for option 1 (judged). It costs little, and it would:
- turn "one subject per sex" into about 47 per sex;
- measure how often a sheet is visible at each site;
- fix the first sheet's depth on the posterior arm, the site with the thickest fat.

It will **not** decide which of several lines is the membranous layer (section 6). The two rules would then bracket ST4's share by site and sex.

Option 2 is worth it only if ST4 adopts a two-layer fat model and fits each layer's stiffness.

## 6. What is missing, said plainly

- **The identity of the layer.** Where two or three lines exist, nothing in a grey-scale image says which is the membranous layer. Ways to settle it:
  - follow a superficial vein into the sheet that splits round it (`abuhijleh2006`). That needs a cross-section or a sweep, which MULTIS did not record;
  - compare with a dissection or MRI of the same site.
- **Absence against thinness.** Where no line is seen (5 of 12), the pilot cannot tell an absent DAT from a sheet that is not echogenic.
- **Sample size.** One subject per sex per site; 8 subjects, all of normal BMI. Not a site value.
- **Registration.** Depths are taken from the deep fascia line. Where the fascia is not distinct (LA_AC, M), the readers differ by 1.2 mm.
- **Frames outside the download.** One unloaded trial (MULTIS057-1) was read at frames MULTIS did not analyse, with the mean of MULTIS's readings. The probe rests on the skin there, so the layers change little (judged).
- **Reader B is one judged reading by this lane.** No independent human reader.

## Data requests

`data-requests.md` 1.R47a's MULTIS row is updated with the pilot's outcome and the three frame-selective options (section 5). **Nothing beyond the pilot was fetched.**

## Sources

No new sources. Used:

| Id | Use |
|---|---|
| `multis-simtk` | the cines, configuration and thickness XMLs (CC BY 4.0); notes updated with this fetch |
| `neumann2018` | MULTIS's in vivo protocol and its readers' thicknesses |
| `yamada2024` | the forearm slip plane at the cephalic vein (R47a's derived 0.13) |
| `pirri2022` | the membranous layer at the arm's sites, doubled over the posterior arm, merging toward the wrist |
| `abuhijleh2006` | the arm's membranous layer splits round the superficial veins |
| `fede2025` | DAT is the looser layer |

## Checks

- `python3 -I tools/research/r48a/summary.py ...` reproduces every number above (`out/r48a_summary.txt`).
- `python3 tools/book/sources.py check`: passes.
- No cargo, book or lab check was run (no code, chapter or lab was touched).
