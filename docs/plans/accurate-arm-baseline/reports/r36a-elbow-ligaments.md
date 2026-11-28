# R36a: the elbow's ligaments and capsule, open sources since the data rounds (gaps 1, 3, 4, 8, 11, 13, 14 and 19)

Collected on 2026-11-28 by research lane R36a, on `feature/accurate-arm-baseline` at `66e76ca0` merged forward. One research helper searched the footprints, the annular ligament and the capsule; the lane searched the tensile tests, in situ strain and constitutive fits, and re-read the tables its numbers come from.

It extends R3, R8, R14l, R16, R17 and R18h, and the notes of data rounds 2 and 3 in `models/arm/register/gaps.toml`. It does not repeat them. These were known closed and were not searched again: Regan 1991, `jackson2016`, `kamineni2004`, `takigawa2005` and `armstrong2004`. Stanescu's thesis is blocked.

**What changed.**

- No model value, spec, code or test was changed, and no cargo was run.
- Added:
  - `reference/sources/r36a.toml` (16 sources);
  - this report;
  - `tools/research/r36a/r36a_arithmetic.py`. It reproduces every "computed here" number (65 of 65 match): `python3 -I tools/research/r36a/r36a_arithmetic.py`.
- Two registry entries were raised from abstract to full in place: `reynolds2024` (elbow-ligaments-3d.toml) and `frangiamore2018` (joints.toml).
- The `dependence` and `wanted` notes of gap rows 1, 3, 4, 8, 11, 13, 14 and 19 now say what this round found. The rows' parameters, ranks and evidence are unchanged.
- Data requests are added to `data-requests.md` (sections 1.R36a and 2).
- The full book build and labcheck were not run.

**Labels**, as in R14l:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- `not read`: only a search-engine summary or a record was seen.
- **Computed here**: this report's arithmetic, in the script above.
- **Derived**: a value no source gives, from sourced values plus a stated assumption.
- **Like for like**: the same quantity, defined and measured the same way, as the model's.

**Pooling.** Like-for-like groups are pooled by the subject-weighted mean. The pooled SD keeps the spread between groups:

SD² = [Σ(nᵢ − 1)sᵢ² + Σnᵢ(mᵢ − M)²] / (N − 1).

A 95 % CI of a mean of 10 is turned into an SD as half-width × √10 / 2.262.

## Summary

1. **The posterior bundle's ulnar footprint is now measured in a full text.** `frangiamore2018` was read in full from the author's own posting. It gives 10 fresh-frozen male elbows of 54 y.
   - The centre lies 24.7 mm (95 % CI 22.8–26.6) from the sublime tubercle, 15.2 (11.4–18.9) from the olecranon tip and 6.4 (4.1–8.8) from the joint line.
   - The area is 18.5 (13.6–23.4) mm².
   - The model's insertion was chosen to match `camp2018`'s lengths. It sits 22.7 mm from the tubercle and 11.8 mm from the olecranon tip, which is −0.76 and −0.65 SD from these values (computed here).
   - The placement passes. Gap 11 can become a check against a measurement instead of a choice.
2. **The anterior bundle's footprints are not as `camp2018` gives them.** `frangiamore2018` also measured fresh-frozen digitiser footprints, and finds the anterior bundle's ulnar footprint at 66.4 mm² and its humeral one at 17.0 mm². The model uses `camp2018`'s 187.6 and 32.3 mm².
   - Pooled with `ikezu2020` and `camp2018` (64 elbows), the footprints are 94.6 ± 48.2 mm² (ulnar) and 24.8 ± 8.7 mm² (humeral). The model's values are +1.93 and +0.87 SD above them.
   - The reason finding `anterior-bundle-footprints` gave for taking `camp2018` (the only fresh-frozen series at the composite's age) no longer holds.
3. **The first in situ tissue modulus of the native anterior bundle has been read.** `reynolds2024` (full, now served by PMC) tested 11 fresh-frozen male arms of 46 ± 11 y, with marker strain under distraction to 100 N.
   - Its stress-over-strain is 98.9 ± 57.6 MPa (per-specimen mean over 30, 60 and 90°; computed here). That is 4.3 times `smith2019`'s strip modulus (23.2 ± 23.2 MPa) and a ninth of the model's calibrated fibre slope (924 MPa).
   - **Derived:** on the model body's section and length it gives 42.7 ± 24.9 N/mm. The model's 72.3 N/mm target sits 1.2 SD above that: inside the spread, so the target stands.
4. **The anterior bundle fails at about 8 % strain, and the knee analogue's toe uses three-quarters of that.**
   - Pooling `paletta2006` (as quoted, n = 10) with the new `jordan2021thesis` failure stretch (abstract, n = 11) gives 8.18 ± 3.16 %. The model's 8.7 % is +0.17 SD from it.
   - The bodies' fibres straighten only at λ* = 1.062, leaving about 2 % of linear strain before mean failure. The stiffness calibration window (7–10 %) reaches 0.58 SD past mean failure (computed here).
   - This is the clearest argument found for an elbow-specific toe (gap 8). The one constitutive fit of a native elbow ligament found is in the Jordan thesis, whose PDF is behind a browser check.
5. **A second full-text 3-D study of the lateral ligaments exists.** `tokunaga2017` reports 33 formalin-fixed elbows by CT.
   - The LUCL's humeral centre lies 0.84 mm from the capitellum's centre (SD about 2.3), where the model's on-axis origin is. This is now a measurement, not only the abstract of `graham2026`.
   - Its ulnar insertion is 9.0 ± 2.8 mm wide. Pooled with `noriego2023`, the width is 12.6 ± 6.5 mm (model 14.77, +0.34 SD).
6. **Nothing new and open measures the lateral ligaments' stiffness, in situ strain through flexion, the annular ligament's funnel, or the capsule's tension.** The leads are all closed:
   - `kwak2023`: band strains under valgus at 70°;
   - `hatta2020`: RCL strain at 0–90°;
   - `wigton2020`;
   - `kaltsas1983`: the only human elbow capsule tensile test besides Stanescu.
   - A browser can fetch two open items that refused this machine: the Jordan thesis and `jordan2019`.

## 1. Stiffness and failure of the ligaments (gap 1)

### 1.1 What was found

| Source (read) | Subjects | Method | Value | Like for like with |
|---|---|---|---|---|
| `reynolds2024` (full) | 11 fresh-frozen male arms, 46 ± 11 y (pairs) | Muscles removed, joint kept. Anterior bundle marked in three columns of optical markers. Distraction in 0.5 mm steps to 100 N after 3 preconditioning cycles. "Stiffness" = stress over mean marker strain (section measured, not printed) | 30°: 107.7 ± 74.9; 60°: 96.0 ± 48.6; 90°: 93.0 ± 55.5 MPa; per specimen 98.9 ± 57.6 MPa (Table 1; computed here) | A tissue modulus in situ under low load. Not the model's bundle stiffness (N/mm), and not its fibre slope at 7–10 % |
| `jordan2021thesis` (abstract; PDF blocked) | 11 of 22 cadaveric elbows; ages not in the abstract | Vertical elongation, then to failure | failure 595.25 ± 201.93 N; failure stretch 1.077 ± 0.019 | Failure load: like for like with Regan's bone–ligament–bone test (rate unknown). Failure stretch: like `paletta2006`'s strain at maximum moment |
| `jordan2022` (abstract; registered) | 11 pairs | As above; fatigue | 595.3 ± 201.9 N; middle-band stretch 1.066 → 1.076 near fatigue failure | The same tests as the thesis; not counted twice |
| `kwak2023` (abstract) | 10 elbows (7 M, 3 F), 61.7 ± 2.7 y | Valgus 1–10 N·m at 70°, band strains intact / stretched / rested | stretching added 2.8 ± 0.9 % (anterior band) and 3.1 ± 0.9 % (posterior band) at 10 N·m; intact strains not in the abstract | Would be a like-for-like in situ strain target (gap 3) |
| `huang2023` (full; registered), Table 1, quoting `smith2019` | 34 fresh elbows (16 M, 18 F), 67 ± 17 y | Sectioned strips | AB toe 3.6 ± 3.0, linear 23.2 ± 23.2 MPa; PB toe 1.5 ± 2.9, linear 5.6 ± 10.4 MPa; stress relaxation 34.5 / 37.7 % | Tissue strips (as registered) |

The lateral ligaments (RCL, LUCL, annular) have no new test. Searches of Europe PMC and the open web for tensile, failure and stiffness tests of native lateral ligaments, 2015–2026, found only:

- reconstruction studies, whose native controls are joint-level torques. One is the open LUCL repair study in JSES International 2020 (PMC7256890, CC BY-NC-ND). It tested 12 matched pairs, 55.4 ± 10.7 y, under rotation. Its intact stiffness appears only in a figure, so it was not registered.
- strain-gauge studies whose readings are bone or gauge strains of about 0.02 % (`babasiz2026`, as `ott2023`). They are not ligament strains.

### 1.2 Arithmetic (computed here)

- **Derived bundle stiffness from `reynolds2024`.** The model's anterior bundle has 1.9 mm × 4.8 mm = 9.12 mm² at mid-length, and 21.1 mm length (the length behind 72.3 N/mm). Then E A / L = 98.9 × 9.12 / 21.1 = **42.7 ± 24.9 N/mm**.
  - The target, 72.3 N/mm, is +1.2 SD from this.
  - `smith2019`'s mean strip modulus on the same section gives 10.0 N/mm.
  - The in situ test therefore sits between the strip tests and the joint-level estimates (61–127 N/mm, finding `ucl-joint-stiffness-age`). Younger donors and in situ tissue both raise it.
- **Failure strain of the anterior bundle.** Two groups are pooled, as strains of the native bundle measured by markers relative to the start of the test:
  - `paletta2006` (as quoted by `looney2026`): 0.087 ± 0.042, n = 10;
  - `jordan2021thesis`: 0.077 ± 0.019, n = 11.
  - Pooled, they give **0.0818 ± 0.0316** (n = 21). With `andrews2001` (abstract, strain gauge, 0.1196 ± 0.0651, n = 5) the pool is 0.0890 ± 0.0413.
  - The model's `elbow-spec.toml` `failure_strain.medial` 0.087 is +0.17 SD from the two-group pool.
- **Failure load of the anterior bundle.**
  - The groups are Regan (as quoted, 260.9 ± 71.3 N, n = 8, 6 F 2 M) and Jordan (595.3 ± 201.9 N, n = 11).
  - Jordan is 4.7 of Regan's SDs above Regan, or 1.66 of his own.
  - Pooled, they give 454.5 ± 231.1 N. The model uses no failure load, but R14l's derived posterior-bundle failure strain (9.4 %) rests on Regan's 260.9 N.
- **The model's fibre slope.** The model's anterior bundle has fibres of mean slope 412 MPa between 7 and 10 % strain, times its factor 2.2424, which gives 924 MPa (`ligament-build-report.md`). That is 9.3 times `reynolds2024`'s mean.
  - Not like for like: the model's value is the fibres' tangent in the linear region; Reynolds' is a stress over strain up to 100 N.
  - A like-for-like test is proposed in section 8.

### 1.3 Reading (judgement)

Three numbers now describe the native anterior bundle at three levels:

- 23 MPa in strips of older tissue (`smith2019`, 67 y);
- 99 MPa in situ under low load (`reynolds2024`, 46 y);
- about 60–130 N/mm at joint level (beason2025, roth2021, 33–41 y; register).

They are consistent with each other if the in situ modulus sits between strips and whole ligaments, and if age lowers all three. They do not decide whether 72.3 N/mm (Regan, second-hand) is right. They do keep it inside the measured spread.

## 2. In situ strain and zero-load length through flexion (gap 3)

No open source gives numbers. Leads, all closed (Unpaywall checked on 2026-11-28):

| Source | Subjects | What the full text would give |
|---|---|---|
| `kwak2023` (abstract) | 10 elbows, 61.7 y | Band strains (anterior band, posterior band, posterior bundle) under 1–10 N·m at 70° |
| `hatta2020` (abstract) | 8 cadavers | Intact RCL strain by DVRT at 0, 30, 60 and 90°, and in ±45° rotation. The only intact RCL strain series through flexion located |
| `wigton2020` (abstract) | 7 fresh-frozen elbows | Optical band lengths through flexion and extension under a valgus force |
| `lall2019` (abstract) | 10 elbows | Isometry of chords between tunnel positions in the footprints (a suture, low value) |
| `diefenbach2021` (abstract) | 20 living adults | UCL length by ultrasound, neutral against passive valgus |
| `matsuura2021` (registered; closed) | 10 elbows, 83.7 y | Band lengths every 15° with tensions |

## 3. Constitutive fits and the toe (gap 8)

- **No open constitutive fit of an elbow ligament was found.** The Jordan thesis fitted a transversely isotropic hyperelastic law to 11 native anterior bundles (abstract). Its PDF is public on Pitt's repository but behind a browser check (section 9).
- **The toe, compared with failure.** The bodies use the knee's λ* = 1.062 (`ellis2006`). The fibres therefore carry little stress until 6.2 % strain.
  - The pooled native failure strain is 8.18 ± 3.16 % (section 1.2), which leaves about 2.0 % of linear-region strain before mean failure.
  - The calibration window, 7–10 % (`ligament-spec.toml` `[calibration]`), ends 0.58 SD beyond mean failure.
  - The line model's toe of 3 % (`rahman2018mcl`, from knee literature) is closer to what the elbow data allow.
  - Caveat: the failure strains are measured from each test's start, not from a zero-load length, so the comparison holds only if those coincide (as R14l warned).
- **The matrix.** The model's 6 C1 = 2.7 MPa is −0.30 SD from `smith2019`'s mean anterior-bundle toe modulus (3.6 ± 3.0 MPa) and +0.41 SD from the posterior bundle's (1.5 ± 2.9). The round M-B value is consistent with the means as well as the medians.

## 4. Footprints (gaps 4, 11 and 19)

### 4.1 `frangiamore2018`, read in full

The source is 10 non-paired fresh-frozen male elbows, 54.1 y (42–64), Romer digitiser, humeral frame. Values are mean (95 % CI).

The PDF prints minus signs as "2": "–8.5 (210.0 to 26.9)" is −8.5 (−10.0 to −6.9). The elbow angle at digitising is not stated, so only the "Total" distances to ulnar landmarks do not depend on the frame.

| Quantity | frangiamore2018 | Model now | Against the model (computed here) |
|---|---|---|---|
| PB ulnar centre to sublime tubercle | 24.7 (22.8–26.6) mm | 22.7 mm (from `elbow-report.md` coordinates) | −0.76 SD |
| PB ulnar centre to olecranon tip | 15.2 (11.4–18.9) mm | 11.8 mm (`elbow-report.md`) | −0.65 SD |
| PB ulnar centre to joint line; to ulnar ridge; to coronoid; to AB ulnar centre | 6.4 (4.1–8.8); 25.9 (23.9–27.9); 31.8 (30.2–33.4); 26.2 (24.2–28.2) mm | not reported by the builder | (checks to add) |
| PB ulnar area | 18.5 (13.6–23.4) mm² | 10.8 mm² (`ikezu2020`) | pooled with ikezu2020 (28) and camp2018 (10): 13.4 ± 5.5 mm²; model −0.49 SD |
| PB humeral area | 17.6 (14.7–20.6) mm² | 18.7 mm² | pooled 20.0 ± 6.3 mm² |
| PB length, centre to centre | 15.0 (13.5–16.5) mm | camp2018 16.4 / 15.5 / 15.0 / 16.0 mm at 0–90° | agrees |
| AB humeral centre to medial epicondyle | 12.9 (11.4–14.5) mm (8.5 distal, 7.8 lateral, 5.5 anterior) | placed 11.2 mm (9.9 distal, 4.2 lateral), from camp2018 11.7 ± 1.4 | pooled 12.3 ± 1.9 mm; placed origin −0.78 SD total, lateral offset −2.06 SD, distal +0.65 SD |
| PB humeral centre relative to AB's | the mean components put it 3.8 mm away and 1.3 mm *proximal* (derived) | 5.2 mm away, 2.6 mm *distal* (`elbow-report.md`) | spacing agrees with camp2018 (5.4 ± 0.9; −0.22 SD); the direction disagrees, by 3.9 mm |
| AB ulnar area | 66.4 (54.0–78.7) mm² | 187.6 mm² (camp2018) | pooled (64 elbows) 94.6 ± 48.2; model +1.93 SD |
| AB humeral area | 17.0 (14.9–19.1) mm² | 32.3 mm² (camp2018) | pooled 24.8 ± 8.7; model +0.87 SD (+5.2 SD from Frangiamore alone) |
| AB length | 21.5 (20.0–23.0) mm | 21.1 mm (labott2018) | agrees |

Two cautions:

- Table 3 prints "PBUCL from centre of ABUCL 21.5 mm". That repeats the anterior bundle's length, and the mean components contradict it, so it is not used.
- `ikezu2020`'s compilation of this paper, which the register quotes as a candidate (ligament.toml, the posterior bundle's footprints), swaps its humeral and ulnar posterior-bundle areas.

### 4.2 Lateral footprints

| Source (read) | Subjects | Method | Values | Like for like |
|---|---|---|---|---|
| `tokunaga2017` (full) | 35 limbs (18 M, 17 F), 60–97 y, formalin then alcohol; LUCL in 33 | Wire outline, CT 0.5 mm at 45° flexion | Humeral centre 0.37 ± 2.33 mm posterior, 0.75 ± 2.21 mm distal of the capitellum's centre; humeral attachment width 2.61 ± 1.02 mm; ulnar insertion width 9.0 ± 2.8 mm, its proximal end 7.0 ± 3.0 mm below the radial head's articular border | Centre and width, yes; no areas |
| `kim2021ahm` (full, CC BY-NC) | 11 elbows of 6 donors, 76 y | Painted footprint, micro-CT 35 µm | MCL humeral 133.2 ± 25.8; AB ulnar 109.9 ± 24.8; PB ulnar 89.2 ± 19.6; LCL humeral 128.3 ± 23.2; LUCL ulnar 89.7 ± 19.6 mm² | No: whole painted attachments, about five times the digitiser outlines. An upper bracket |

**The LUCL's humeral origin.** `tokunaga2017` puts it 0.84 mm from the capitellum's centre. `bernholt2020` puts it 7.1 mm anterior and 9.8 mm distal of the lateral epicondyle, a different landmark. The two may agree if the capitellum's centre lies there relative to the epicondyle.

The model's origin lies where the fitted axis leaves the bone, and `graham2026` (abstract) finds that axis through the capitellum's centre. The on-axis placement now rests on a full text. The distance from the atlas's lateral epicondyle to its capitellum centre should be printed by the builder to compare the two studies (section 8).

**The LUCL's ulnar insertion width.** `noriego2023` (54 fresh-frozen, 14.77 ± 7.15 mm) and `tokunaga2017` (33 embalmed, 9.0 ± 2.8 mm) pool to 12.58 ± 6.51 mm. The model's 14.77 is +0.34 SD from that.

## 5. The annular ligament and the radio-ulnar cartilage (gap 13)

Nothing open and new dimensions the ring's height or funnel. Leads:

- `gurbuz2007`: seen only as a search summary. Length 55.6 ± 9.4 mm and width 12.6 ± 5.3 mm in 20 elbows; "width" probably means height, against the model's 9.5 mm from the `barnes2018` abstract.
- `delgrande2015` (abstract): 3 T MRI of 21 pitchers, 23 y, ring thickness median 0.7 mm. It sits beside `husarik2010`'s 1.0 mm in 60 volunteers and the model's derived 1.0 mm.
- `kim2016jse`, as quoted by `baxi2025`: radial head cartilage 1.3 ± 0.4 mm, site unknown.

No radial-notch cartilage of younger specimens was found.

## 6. The capsule (gap 14)

| Source | Subjects | Value | Bearing |
|---|---|---|---|
| `kaltsas1983` (abstract) | human shoulder, elbow and hip capsules | Under force the elbow capsule stretched less than the shoulder's and broke at a lower force; no numbers | The only human elbow-capsule tensile test located besides `stanescu2004`. It suggests a capsule stiffer in strain and weaker than the shoulder analogue (`moore2010`) the model uses |
| `mcguigan2003` (abstract) | 11 fresh-frozen elbows | The flexion arc falls by 2.1° per mL of injected fluid, linearly up to 25 mL | Indirect evidence of slack against angle |
| `vandenbroek2017` (abstract) | 30 living patients, 43.8 y | Capacity 35.8 mL at 557.5 mmHg, maximum 40.5 mL | Volume only |
| `wang2025jham` (full; rabbit) | 6 control rabbits | Bone–capsule–bone 3.09 ± 0.09 MPa, thickness 0.35 mm | Analogue; the same order as the model's 2.97 MPa |
| `cohen2007` (registered, full) | 7 control elbows, 63 y | Anterior capsule 0.6 ± 0.2 mm by light microscopy | Against `fukai2022`'s 1.3 ± 0.4 mm by micro-CT, −1.75 SD. Already an owner item (joint round 19) |

## 7. Proposals for each gap row

| Rank | What changes in the evidence | Proposal for the composite (advice; no value changed) | Population |
|---|---|---|---|
| 1 | AB: an in situ tissue modulus (`reynolds2024`, full) and a second failure-load series (Jordan, abstract). Lateral: nothing | **Keep 72.3 N/mm.** Add `reynolds2024` to the register as a second, derived candidate (42.7 ± 24.9 N/mm on the model's section; the target +1.2 SD). Add the pooled failure load 454.5 ± 231.1 N as the AB's measured strength, labelled half abstract. Lateral values stay second-hand from Regan | 11 male arms of 46 y; with Regan's 8 (6 F) |
| 3 | Leads only (`kwak2023`, `hatta2020`, `wigton2020`) | Unchanged; request the three full texts | – |
| 4 | Second full-text lateral footprint study (`tokunaga2017`) | **Keep the lateral origins on the axis, now measured** (0.84 mm from the capitellum's centre). LUCL ulnar insertion width **12.6 mm** (pooled) in place of 14.77 mm. The crest window stays from the `camp2019` abstract; Tokunaga's proximal end (7.0 ± 3.0 mm below the radial head's border) is a check | 87 elbows (54 fresh-frozen, 74.6 y; 33 embalmed, 60–97 y) |
| 8 | The pooled failure strain against the knee toe; Jordan's fit exists but is blocked | **An elbow toe that leaves the fibres linear before about 8 % strain**: for example λ* at or below the line model's 3 % plus straightening. Set it only after the Jordan curves are read. Meanwhile, **move the calibration window below the pooled failure strain** (for example 4–7 %). Note: this is a modelling choice and would change every calibrated factor | 21 native AB (paletta2006, Jordan) |
| 11 | **Filled:** PB ulnar centre measured (`frangiamore2018`, full) | **Keep the placement** (−0.65 and −0.76 SD). Add the builder checks of section 8. PB ulnar footprint **13.4 mm²** (pooled) in place of 10.8. Check the PB origin's proximal–distal offset from the AB origin (model 2.6 mm distal, measured 1.3 mm proximal, derived) | 48 elbows (10 fresh-frozen male 54 y; 10 fresh-frozen 58.5 y; 28 embalmed 82 y) |
| 13 | Leads only | Unchanged | – |
| 14 | One closed human tensile lead (`kaltsas1983`); a rabbit analogue | Unchanged (2.97 MPa); request `kaltsas1983` and `reichel2013` | – |
| 19 | Second full-text AB origin (`frangiamore2018`) | AB origin **12.3 ± 1.9 mm** from the medial epicondyle (pooled) in place of 11.7 ± 1.4. Footprint areas **ulnar 94.6, humeral 24.8 mm²** (pooled, 64 elbows) in place of camp2018's 187.6 and 32.3. Or, if only the fresh-frozen digitiser series are kept, ulnar 127.0 mm² (camp2018 with frangiamore2018). Re-open finding `anterior-bundle-footprints` | 64 elbows (20 fresh-frozen, 54–58 y; 44 embalmed, 82 y) |

## 8. Ranked plan for an implementation round

The rounds below are ranked by what they would settle per unit of work. None needs new data.

1. **Builder checks for the posterior bundle.**
   - What: print the placed PB ulnar centre's distances to the sublime tubercle, the olecranon tip, the joint line and the ulnar ridge, and test them against `frangiamore2018`'s totals within their 95 % CIs. Print the PB origin's offsets from the medial epicondyle against its Table 3.
   - Cost: cheap; no parameter changes.
   - Turns gap 11 from "chosen" into "checked".
   - If the PB origin's 3.9 mm distal discrepancy is confirmed, re-place the origin and rerun the late-flexion tests: the posterior bundle's strain beyond 137° and the 90° valgus with the anterior bundle cut.
2. **The anterior bundle's footprints.** Take the pooled areas, ulnar 94.6 and humeral 24.8 mm², and recalibrate the body.
   - Expected change: the body's calibrated factor, its span, and `valgus_at_90_degrees_against_roth_huffman_and_solitro` and `valgus_laxity_against_flexion_against_liu` (`ligament_solids.rs`).
   - The line model's origin disc (`anterior_bundle_origin_area`) shrinks from 32.3 to 24.8 mm², which moves the two bands' origins towards each other.
3. **A like-for-like test against `reynolds2024`.**
   - What: pull the anterior-bundle body to 100 N at 30, 60 and 90°, with its footprints fixed on the bones as the specimens were. Read stress over mean surface strain in three columns, as Reynolds did. Compare with 107.7 ± 74.9, 96.0 ± 48.6 and 93.0 ± 55.5 MPa.
   - It tests the calibrated material at the loads the elbow sees in the model's laxity tests, which no current test does.
4. **The calibration window and the toe.**
   - First, report each body's peak fibre strain in the laxity tests against the pooled 8.18 % (a report, not a pass/fail test).
   - Then try a calibration window of 4–7 %. Keep it only if the laxity tests stay within their bounds.
   - Defer a new λ* until the Jordan thesis is read.
5. **The LUCL.** Set the ulnar insertion width to the pooled 12.6 mm. Have the builder print the atlas's lateral-epicondyle-to-capitellum-centre vector, to reconcile `bernholt2020` with `tokunaga2017`.
6. **The AB origin.** Use the pooled 12.3 ± 1.9 mm. Report the placed origin's lateral offset (4.2 mm) against `frangiamore2018`'s 7.8 mm. At −2.06 SD it is the one attachment outside two SDs. Frames differ (atlas against digitiser humeral frame), so check the frame before moving anything.
7. **The failure strain.** Replace 0.087 with the pooled 0.082. This changes the reporting limit of `real_elbow.rs` and the bodies by 0.5 %.

## 9. Data requests (listed in `data-requests.md`; nothing sent)

**Open but blocked to this machine (section 2).** The owner can open these in a browser:

- the Jordan 2021 PhD thesis (Pitt, d-scholarship 40311). It holds the per-specimen stress–strain curves, the cross-sections and the fitted constitutive coefficients. High priority.
- `jordan2019`: hybrid open access on Wiley, `pdfdirect/10.1002/jor.24344`. It holds the per-band force–elongation curves and slack at four angles. High priority.

**Library (section 1.R36a):**

- `kwak2023`: intact band strains;
- `hatta2020`: intact RCL strain;
- `wigton2020`;
- `kaltsas1983`: elbow capsule tensile;
- `reichel2013`: capsule distances in extension and flexion;
- `shimizu2020`: posterior oblique ligament dimensions;
- `husarik2010` and `delgrande2015`: ring thickness;
- `gurbuz2007`: the ring's width definition;
- `matsuura2021`, already listed.

## 10. Searched without result (so a later round need not repeat it)

- **Native lateral ligament tensile tests (RCL, LUCL, annular), 2015–2026.** Searched Europe PMC (title/abstract queries on elbow, collateral or annular, and tensile, modulus or failure) and the open web. Only reconstruction controls at joint level turned up.
- **Constitutive fits of elbow ligaments in FE models calibrated to experiments.** Only knee studies and the known Rahman thesis.
- **Data deposits.** Zenodo ("elbow ligament", "ulnar collateral ligament", "elbow capsule", "annular ligament") found nothing measured, only a CC BY code deposit of UCL fatigue modelling from published summaries. SimTK found no elbow ligament project.
- **Western University (HULC) theses.** Ferreira 2011 holds no MCL tension values (downloaded, read, deleted).
- **The helper's searches:**
  - PB ulnar footprint beyond frangiamore2018: Hoshika 2019, kholinne2018 (clock-face only), qawasmi2026;
  - LCL footprint and isometric point 2020–2026: only known papers;
  - annular funnel and ultrasound thickness;
  - radial notch cartilage;
  - capsule tensile theses: shoulder only;
  - contracture capsule tests: rabbit only;
  - capsule sectioning against torque: baboon only.
- **Side find for another lane:** Blaker et al. 2026 (OJSM, CC BY; PMC13051129) is an open data set of 31 upper-limb tendons from 8 donors aged 49–65. It includes distal biceps, distal triceps and brachioradialis, with failure load, UTS, failure strain and modulus. It is not registered here, because it holds no elbow ligament.

## Sources

| Id | Citation (short) | Read | Licence |
|---|---|---|---|
| `reynolds2024` (upgraded) | Reynolds et al. 2024, J Ultrasound 27:441 | full | Springer copyright; numbers only |
| `frangiamore2018` (upgraded) | Frangiamore et al. 2018, AJSM 46:687 | full (author's posting) | SAGE copyright; numbers only |
| `tokunaga2017` | Tokunaga et al. 2017, Okajimas Folia Anat Jpn 93:147 | full (Iwate repository) | none stated |
| `kim2021ahm` | Kim et al. 2021, Arch Hand Microsurg 26:152 | full | CC BY-NC 4.0 |
| `wang2025jham` | Wang et al. 2026, J Hand Microsurg 18:100356 (rabbit) | full | all rights reserved |
| `jordan2021thesis` | Jordan 2021, PhD, Pittsburgh | abstract | In Copyright |
| `kwak2023`, `wigton2020`, `hatta2020`, `lall2019`, `diefenbach2021`, `delgrande2015`, `kaltsas1983`, `mcguigan2003`, `vandenbroek2017` | see registry | abstract | closed |
| `gurbuz2007`, `kim2016jse` | see registry | not read | – |
| Existing, cited | `camp2018`, `ikezu2020`, `smith2019`, `huang2023`, `paletta2006`, `looney2026`, `andrews2001`, `regan1991`, `vantrigt2021`, `jordan2022`, `jordan2019`, `bernholt2020`, `noriego2023`, `graham2026`, `camp2019`, `kim2002`, `barnes2018`, `husarik2010`, `baxi2025`, `cohen2007`, `fukai2022`, `moore2010`, `stanescu2004`, `reichel2013`, `shimizu2020`, `matsuura2021`, `babasiz2026`, `ott2023`, `ellis2006`, `rahman2018mcl` | registry | as registry |

Local copies: `local/research-data/r36a/helper-r36a-lig/` holds the Frangiamore and Tokunaga PDFs (not committed). Other downloads were deleted.

## Access needed

| Item | Link | What it gives | Who |
|---|---|---|---|
| Jordan DB 2021 PhD thesis | https://d-scholarship.pitt.edu/40311/ (PDF behind a browser check) | AB stress–strain, failure stretch reference, cross-sections, constitutive coefficients | the owner, in a browser |
| `jordan2019` | https://onlinelibrary.wiley.com/doi/pdfdirect/10.1002/jor.24344 | Band force–elongation and slack at four angles | the owner, in a browser |
| `kwak2023`, `hatta2020`, `wigton2020`, `kaltsas1983`, `reichel2013`, `shimizu2020` | DOIs in the registry | Section 9 | library |
