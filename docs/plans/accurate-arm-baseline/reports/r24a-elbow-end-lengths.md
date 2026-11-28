# R24a: the elbow end and the ulna − radius length difference

Written on 2026-11-28 by research lane R24a (research and design only; no model code changed), on branch `worktree-agent-a1d8e5d5a14a63a5a` from `feature/accurate-arm-baseline`. Source: `joint-round15.md` sections 7.3 and 9 item 3. One research helper read the literature; its readings are marked "(helper)". Everything else was computed here.

**Labels.**
- **Computed here** marks `tools/research/r24a/`; every number this report quotes is re-derived by `check_elbow_end.py` (standard library, exit 1 on a mismatch; 72 of 72 match).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

## Summary

1. **The 13.7 mm is mostly an unlike comparison, caused by a shape error at the wrist end, not at the elbow.**
   - Martin's M1 for the ulna runs from the olecranon tip to the **styloid tip**.
   - In the three CT ulnae the model's wrist is pinned to (`andreassen2026`), the styloid tip stands **2.08 ± 0.82 mm** beyond the head's dome (1.30, 2.00 and 2.94 mm). `li2023ulna` (100 adults, CT) reads 4.4 mm from the dome by its own rule.
   - In the atlas ulna, the dome is the most distal point (0.00 mm). So the model's "M1" stops at the dome, about 2 mm short of where a real ulna's M1 ends.
   - **Measured like for like**, the model's difference is **15.8 mm**, not 13.7 mm.
2. **The target's spread was too small.**
   - `hong2021`'s own per-donor lengths (132 Korean donors, CT, CC BY S1 workbook) give the per-person SD of ulna − radius: **3.1–3.4 mm** (mean of the four side-and-sex groups: **3.17 mm**). Joint round 15 derived 2.4 mm.
   - In that SD, the model reads −1.09 SD as built and **−0.44 SD like for like**. It reads −0.11 SD if the radial styloid also took the CT wrists' mean.
3. **The elbow end, measured with one rule on MULTIS CT (3 donors, 55–65 y) and the atlas:**
   - The atlas's olecranon tip stands **22.9 mm** beyond the radial head's top along the ulna's axis. The donors read **29.1 ± 3.0 mm** (−2.1 SD).
   - The atlas's trochlear notch sits turned about 9° (olecranon tip) to 20° (coronoid tip) further towards anterior about the flexion axis.
   - Moving the olecranon to the donors' mean would overshoot the population difference: 22.0 mm, +1.5 SD.
   - On the atlas, the coronoid against the radial head moves by up to 1.2 mm across the four rules tried.
   - **(judgement)** Three elderly donors cannot outweigh four populations. The elbow end is not shown to be wrong.
4. **What should move.**
   - **Derived:** the ulna's styloid process should stand **2.1 mm** beyond its dome (the CT wrists' mean, the same rule as the variance). This is a shape change of the styloid only. The dome, the variance and the distal radio-ulnar joint stay as fitted.
   - **(judgement)** Nothing at the elbow should move yet.
   - The joint fit should gain these relations (section 4): the styloid's projection, the difference's measured SD, and the olecranon and coronoid relations under one stated rule.

## 1. What is measured

### 1.1 The lengths and their difference

| Source | n, sex, age | Method; length definition | Radius (mm) | Ulna (mm) | Ulna − radius (mm) | Read |
|---|---|---|---|---|---|---|
| `hong2021` S1 (computed here, `hong2021_difference.py`) | 75 M / 57 F by the IDs (the text says 71 / 61), about 60 y, Korean cadavers | CT, 3-D models; along the bone's anatomical axis, from the most proximal to the most distal point (olecranon tip to styloid tip; head top to radial styloid tip) | right M 229.39 (11.06); right F 210.74 (10.79) | right M 246.04 (11.36); right F 228.02 (10.82) | **per donor: right M 16.65 (3.11), left M 16.75 (3.43), right F 17.27 (3.35), left F 16.90 (2.78)**; r(radius, ulna) 0.95–0.98; range 9.5 to 31.8 | full (data) |
| `duangto2020` (helper) | 228 dry skeletons, 26–91 y, Thai | Osteometric board. MaxU: olecranon's highest point to the styloid's lowest. MaxR: head's top to the styloid tip | left M 244.90, right M 246.35 | left M 262.18, right M 264.03 | difference of means 17.2–17.7, mean of four groups 17.45; no per-person SD | full |
| Duangto's Table 7 (helper, second-hand) | South African, German, Turkish, Korean, Colombian | dry bone, M1 | – | – | 16.6–19.0 (difference of means) | second-hand |
| Joint round 15's target | four population means (Edo, Korean, two Thai) | M1 | – | – | 17.2, SD 2.4 (derived) | as joint round 13 |
| **Model** (joint round 15's fit) | atlas, M 22 y | extent along each bone's principal axis; the ulna's most distal point is its **dome** | 237.5 | 255.1 − 3.86 | **13.74** | computed |

- **Definitions agree at the elbow end.** Every series measures the ulna from the olecranon's most proximal point and the radius from the head's most proximal point, as the model does. `hong2021` measures along the bone's axis and still reads 16.6–17.3 mm, so the board's free diagonal is not the cause (helper).
- **Physiological lengths.** Martin's M2 starts at the coronoid. `duangto2020`'s MaxU − PhyU is 47–50 mm. No study found measures the olecranon tip from the trochlear axis.
- **The SD.** No paper reports a per-person SD of the difference. `hong2021`'s workbook gives it directly: about **3.2 mm**. A radiographic sum of the distal parts (radial height 1.8, variance 1.6, styloid length 1.3–1.4 mm) gives about 2.7 mm before the elbow's own spread (helper's arithmetic). That agrees.

### 1.2 The wrist end

| Quantity | Measured | Atlas | Source |
|---|---|---|---|
| Ulnar styloid tip beyond the head's central dome, along the radius's shaft | 1.30, 2.00, 2.94 mm: **2.08 ± 0.82** (F 39 y, M 38 y, F 29 y; static CT) | **0.00** | `andreassen2026`, joint round 13's rule (`../jr13/out_forearm_lengths.txt`) |
| Ulnar styloid length from the ulnar carpal surface (the dome), parallel lines | 4.41–4.66 mm (100 Han Chinese, 50 M, 50 F, 20–50 y; CT 3-D, PA and AP views); SDs 0.45–0.80, which look small | – | `li2023ulna` (helper, full) |
| Ulnar styloid length from the groove's base | 5.45 (about 1.35) mm; M 5.89, F 5.13 (1,780 PA radiographs, clinic patients) | – | `bieckmann2025` (helper, full) |
| Ulnar styloid length, PA | 4.4 ± 1.2 mm (69 patients) | – | `vanderheijden2005` (abstract) |
| Radial styloid beyond the sigmoid notch's distal rim, along the shaft | 8.15, 6.56, 5.47: **6.73 ± 1.35** | 7.77 | `andreassen2026`, joint round 13's rule |
| Radial height (radiographic) | 13.41 ± 1.80 mm (466 adults) | – | `oulianski2026` (helper, full); a different rule, not used |

- The styloid lengths measured from the groove's base (Bieckmann) are not projections beyond the dome. Only Andreassen's rule is the model's own.

### 1.3 The elbow end: MULTIS CT and the atlas, one rule (computed here, `elbow_end_ct.py`)

**Data.**
- MULTIS in vitro donors 005 (M, 65 y, 162.6 cm), 006 (M, 55 y, 177.8 cm) and 007 (F, 55 y, 157.5 cm); CC BY 4.0, `multis-simtk`, `schimmoeller2020`.
- Fresh-frozen right arms, the elbow straight, CT 0.6 mm.
- The slabs were already on disk. Joint round 6's labels were checked here by eye on slices through each bone: the olecranon's and the radial head's cortex are labelled to their tips.

**Rule (constructed).**
- The flexion axis is a surface of revolution fitted to the humeral articular surface (joint round 6's fit).
- The forearm axis runs from the radial head's centre to the ulnar head's centre.
- The coronoid tip is the ulna point furthest round towards anterior within 6 mm of the notch floor's radius (joint round 6's bony notch end).
- Angles are measured about the flexion axis, from the forearm's distal direction, + anterior.

| Quantity | 005 | 006 | 007 | MULTIS mean ± SD | Atlas | Literature |
|---|---|---|---|---|---|---|
| Olecranon tip beyond the radial head's top, along the ulna's axis (mm) | 28.54 | 32.29 | 26.41 | **29.08 ± 2.98** | **22.86** | olecranon tip to "the proximal edge of the ulna" 24.7 ± 2.7, 40 elbows, CT (`puchwein2012`, abstract; definition unclear) |
| The same, along the forearm axis (mm) | 25.97 | 29.77 | 25.45 | 27.07 | 21.18 | – |
| Coronoid tip beyond the head's top, ulna's axis (mm; + distal) | −1.28 | −2.75 | +0.22 | −1.27 ± 1.49 | +1.07 | head's articular plane 0.8 mm proximal of the coronoid's central ridge (17 elbows, 3-D CT; `doornberg2006`, abstract); head's top level with the lesser sigmoid notch, −0.02 (−1.24 to +0.97), 8 arms (`vanriet2007`, abstract) |
| Coronoid by joint round 13's rule (forearm axis) | −0.77 | −2.35 | −2.17 | −1.76 ± 0.87 | +0.69 | joint round 15's frame: −0.03 |
| Notch arc, bony (°) | 171.7 | 174.5 | 189.8 | 178.7 ± 9.7 | 187.3 | 180 ± 15 (joint round 6, same donors); 182 (`giannicola2015`, MRI, 78 elbows, abstract) |
| Notch tip to tip (mm) | 27.7 | 28.5 | 21.8 | 26.0 ± 3.7 | 25.6 | – |
| Olecranon tip from the flexion axis (mm); its angle (°) | 14.3; −146.7 | 18.0; −140.5 | 14.1; −148.8 | 15.5 ± 2.2; −145.3 ± 4.3 | 16.6; −136.3 | – |
| Coronoid tip from the axis (mm); its angle (°) | 14.8; 21.6 | 15.2; 22.1 | 13.4; 18.6 | 14.5 ± 0.9; 20.8 ± 1.9 | 13.4; 41.0 | coronoid height 15.8 ± 2.0 mm (113 ulnae, `sircar2023`) |
| Radial head's top from the flexion axis (mm) | 16.4 | 16.5 | 12.0 | 15.0 ± 2.6 | 16.6 | capitellum radius 11.6 ± 1.4 (`sabo2011`), 10.7 ± 1.1 (`giannicola2022lc`), median 11.9 (`griswold2023`); model sphere 11.4 |
| Flexion axis level from the head's top (mm) | −13.7 | −15.6 | −11.2 | −13.5 ± 2.2 | −12.4 | – |
| Flexion axis to forearm axis (°) | 89.0 | 89.3 | 81.8 | 86.7 ± 4.3 | 79.8 | flexion axis 1 ± 1° from the C line (`desai2014`, abstract) |
| Trochlear groove's least radius (mm) | 9.3 | 10.5 | 7.8 | 9.2 ± 1.4 | 8.3 | groove diameter 16.9 (radius 8.45), MRI, 78 healthy, 21–32 y (`giannicola2017`, abstract) |
| Rotation proxy (°, 0 = supinated) | 20 | 52 | 65 | – | 18 | – |

**Reading.**
- **The atlas's olecranon projects 6.2 mm less** than the donors' mean (−2.1 SD of three). Its tip is about as far from the flexion axis (16.6 against 15.5 mm) but lies 9° further round posteriorly.
  - The atlas's coronoid lies 20° further round anteriorly, and its forearm axis is 7° further from square to the flexion axis.
  - So the atlas's notch is turned relative to its shaft, compared with these donors. The olecranon tip then stands less proximally.
  - **(judgement)** The donors are 55–65 y. Olecranon traction spurs, common at that age, lengthen the tip. Two forearms were pronated (proxy 52° and 65°). Pronation moves the radius proximally, which would shorten the reading, not lengthen it.
- **The coronoid against the radial head is rule-sensitive.** On the atlas, four rules give −0.03 to +1.15 mm (joint round 15's frame; joint round 13's rule; this rule along the ulna's axis and along the forearm axis).
  - The donors read 1.3–1.8 mm proximal of the head's top, where `doornberg2006` reads 0.8 mm distal. Doornberg measures to the head's articular plane, not its rim.
  - **(judgement)** The model must use Doornberg's definition before this relation can be weighed; the abstract does not give its SD.
- **The humeral end agrees.**
  - The trochlear groove's radius is 8.3 mm on the atlas, 8.45 by `giannicola2017` and 9.2 ± 1.4 on MULTIS.
  - The model's capitellum sphere is 11.4 mm, within 10.7–11.9 measured.
- **The MULTIS distal ends are not usable** (`elbow_end_ct.py` docstring).
  - In these donors the distal epiphyses fall under 300 HU and the radiocarpal joint bridges at the elbow's thresholds.
  - Seeds above 550 HU keep the carpus out, but they lose parts of the epiphyses (005, 006: radial styloid 1.4–3.6 mm beyond the rim).
  - So MULTIS gives no M1 lengths here. Their printed values are flagged `distal_usable: false`.

## 2. Definition mismatch or anatomical error?

(computed here, `check_elbow_end.py` sections 1, 2 and 4; z in `hong2021`'s per-person SD of 3.17 mm)

| Model reading | Difference (mm) | z |
|---|---|---|
| As built (joint round 15; joint round 15's SD 2.4) | 13.74 | −1.44 |
| As built, measured SD | 13.74 | −1.09 |
| **Ulna measured to a styloid tip 2.08 mm beyond the dome (CT wrists' mean)** | **15.82** | **−0.44** |
| The same with `li2023ulna`'s 4.44 mm | 18.18 | +0.31 |
| CT styloid, and the radial styloid at the CT wrists' mean (7.77 → 6.73) | 16.86 | −0.11 |
| CT styloid, and the olecranon moved to the MULTIS mean (+6.22 mm) | 22.04 | +1.53 |

**Verdict (judgement).**
- **Both.** The comparison is unlike because the model's ulna M1 ends at the dome, while every measured M1 ends at the styloid tip.
- The cause is a real shape error of the atlas's distal ulna. Its styloid does not project; BodyParts3D's coarse mesh, about 500 vertices per bone, rounds off thin processes.
- That one fact accounts for 2.1 of the 3.5 mm. In the measured spread, the rest (−0.44 SD) is not a misfit.
- The elbow end shows no error that the length relation supports: lengthening the olecranon as MULTIS suggests would put the difference at +1.5 SD.

## 3. Which bone and landmark should move, and by how much

1. **The ulnar styloid process: its tip 2.08 mm beyond the dome** (derived: the CT wrists' mean by the variance's own rule, n 3; `li2023ulna`'s 4.4 mm is a cross-check under another rule).
   - A local shape change of the styloid only: the points more than about 4 mm off the head's axis within its distal 8 mm, ramped. The dome, the variance, the seat and the joint spaces are unchanged.
   - Model M1 difference: 15.8 mm (−0.44 SD).
2. **The radial styloid: no change** (judgement).
   - 7.77 mm against 6.73 ± 1.35 is +0.8 SD of three wrists.
   - The carpus is seated on that surface.
3. **The olecranon: no change yet** (judgement).
   - The only like-for-like 3-D data are three elderly donors, and they conflict with four populations' length difference.
   - If young-adult 3-D data confirm a longer projection, the change is the olecranon's tip region moved proximally along the ulna's axis. A constructed illustration with both relations weighted gives **+3.95 mm**: difference +0.81 SD, olecranon −0.76 SD, misfit 4.55 → 1.24, an AIC gain of 1.31.
4. **The radial head and the coronoid: no change** (judgement). The relation is within its rule-sensitivity of every measurement; fix the rule first.

## 4. How the joint fit should add these relations (`tools/research/jr15/joint_fit.py`)

1. **`RELATIONS["difference"]`.**
   - Keep the mean, 17.2 (the four populations).
   - Set the SD to **3.17 mm**: measured, `hong2021`'s per-donor SD, mean of its four side-and-sex groups. It replaces the derived 2.4.
2. **The model's ulna M1 to the styloid tip.**
   - Add a scalar unknown `s`: the styloid tip's projection beyond the dome, applied by a ramp to the styloid's points only.
   - Model value: `difference = lengths0[1] − c + max(0, s − s0) − (lengths0[0] + L)`, where `s0` is the atlas's projection (0.00 mm, `../jr13/forearm_lengths.central_dome`). `ulna_m1` changes the same way.
3. **A new relation, "ulnar styloid beyond the dome".**
   - Mean 2.08 mm, SD max(0.82, `FLOOR_POS`); kind `styloid`, value `s`.
   - Read the CT wrists with the variance's own rule (each radius's distal-shaft axis, 0.5 mm samples), as `ct_relations.py` does for the variance.
4. **A reported relation, "radial styloid beyond the rim".** CT mean 6.73, SD 1.35; no unknown, because the carpus sits on it.
5. **Elbow-end relations, reported, not yet free.**
   - "Olecranon tip beyond the radial head's top, ulna's axis": 29.08 ± 2.98 mm (MULTIS, n 3, 55–65 y).
   - The notch arc: 180 ± 15° (joint round 6).
   - Compute both with `elbow_end_ct.measure`'s rule on the atlas, so that a later olecranon unknown `o` has its guards in place.
   - Free `o` only when young-adult 3-D data join (section 5).
6. **`head_coronoid`.**
   - Compute the model's value by `doornberg2006`'s definition: the plane of the head's articular rim against the tip of the coronoid's central ridge.
   - Keep the joint-centre frame, and record the rule. Until the full text gives Doornberg's SD, keep 0.74 mm (derived).

**Expected (derived).** With `s` free and the measured SD, the difference's residual goes from −1.44 to about −0.44 SD, and its share of the misfit falls by about 1.9. No other relation moves, because `s` touches nothing else.

## 5. Data and access (listed in `data-requests.md`, nothing sent)

- **Papers:**
  - `doornberg2006`: the SD and the exact planes.
  - `puchwein2012`: the olecranon tip's definition.
  - Rausch 2020 (Clin Anat, 10.1002/ca.23483; 84 cadavers): it may give both lengths and their correlation.
  - Wang 2023 (Surg Radiol Anat, 10.1007/s00276-022-03058-8; 156 limbs, CT): the proximal ulna.
- **Datasets** (over about 200 MB, so they need the owner):
  - **MULTIS donors 004 and 008–012**, elbow and wrist slabs by range request: about 160 MB a donor, about 1 GB in all; CC BY 4.0. It adds six donors aged 39–65 to the elbow-end table. Their distal ends need a better segmentation than this round's.
  - **New Mexico Decedent Image Database**: whole-body CT, registration and a data-use agreement; terabytes. It holds young adults' whole forearms, which would measure M1, the styloid and the olecranon together.
- **Study:** young-adult 3-D CT of whole forearms, measuring the olecranon's projection, the styloid's projection and M1 in the same people.

## 6. Checks

- `python3 -I tools/research/r24a/check_elbow_end.py`: 72 of 72 match (exit 0).
- `python3 -I tools/research/r24a/hong2021_difference.py <S1.xlsx>`: 7 of 7 match.
- `elbow_end_ct.py --write`: re-run, output identical.
- `python3 tools/book/sources.py check`: ok.
- No model code, test or book page was changed.

## Sources

| Id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| Registered | `hong2021` (note extended with the S1 data), `andreassen2026`, `andreassen2026data`, `multis-simtk`, `schimmoeller2020`, `bodyparts3d-2009`, `nagaoka2002`, `giannicola2015`, `giannicola2017`, `sabo2011`, `griswold2023`, `sircar2023`, `yang2024`, `kilgus2022` | as registry | as registry | as registry |
| `duangto2020` (new) | Duangto, Mahakkanukrauh 2020, Anat Cell Biol 53:36 | 10.5115/acb.19.179 | CC BY-NC 4.0 | full (helper) |
| `li2023ulna` (new) | Li, Li, Hou, Pan 2023, Front Surg 10:1120030 | 10.3389/fsurg.2023.1120030 | CC BY 4.0 | full (helper) |
| `bieckmann2025` (new) | Bieckmann, de Vries, van der Heijden 2025, PRS Glob Open 13:e7227 | 10.1097/GOX.0000000000007227 | CC BY-NC-ND 4.0 | full (helper) |
| `oulianski2026` (new) | Oulianski et al. 2026, Clin Med Insights Arthritis Musculoskelet Disord 19 | 10.1177/11795441261495952 | CC BY-NC 4.0 | full (helper) |
| `doornberg2006` (new) | Doornberg et al. 2006, J Hand Surg Am 31:53 | 10.1016/j.jhsa.2005.06.012 | closed | abstract |
| `vanriet2007` (new) | van Riet et al. 2007, JBJS Br 89-B:413 | 10.1302/0301-620X.89B3.18099 | closed | abstract |
| `puchwein2012` (new) | Puchwein et al. 2012, JSES 21:1018 | 10.1016/j.jse.2011.07.004 | closed | abstract |
| `desai2014` (new) | Desai et al. 2014, JSES 23:463 | 10.1016/j.jse.2013.11.026 | closed | abstract |
| `giannicola2022lc` (new) | Giannicola et al. 2022, Eur J Trauma Emerg Surg 49:143 | 10.1007/s00068-022-02053-3 | closed | abstract |
| `vanderheijden2005` (new) | van der Heijden, Groot, Schuurman 2005, J Hand Surg Am 30:954 | 10.1016/j.jhsa.2005.05.007 | closed | abstract |

Leads the helper read at abstract level and that are not registered: Wang 2023, Yong 2014, Beşer 2014 (registered as `beser2014`), Totlis 2014, Windisch 2007, Wegmann 2019, Koslowsky 2007 and Puchwein 2013. `suzuki1967edo`, `gocha2013` and `wu2022ru` (joint round 13's) remain unregistered; this round did not read them.
