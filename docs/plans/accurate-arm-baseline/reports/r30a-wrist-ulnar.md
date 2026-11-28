# R30a: flexor carpi ulnaris's levers and fibres, extensor carpi ulnaris across forearm rotation, and the ulnar deviation norms

Written 2026-11-28 by research lane R30a on `worktree-agent-ab42d86f988145c82`, from `feature/accurate-arm-baseline` (carpus round 4, R29a and joint round 19 merged). This is a research-only lane: no cargo build, no Rust binary and no workspace test was run, at the owner's request to keep the machine's load low. Every model number quoted here comes from an earlier report, which is named beside it.

**The brief.**
- The ulnar-deviation strength test fails at −1.13 SD. Carpus round 4 showed that ECU's lever is a smaller part of the gap than R26b thought; FCU's levers and fibres remain.
- The new test `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` fails: the model's ECU lever falls 2.9 mm from supination to pronation, where `loren1996` has it rise 7.2 mm.
- The FCR/PL fibre-range check fails (FCR 0.381, PL 0.372).
- Carpus round 5 follows joint round 20, which re-seats the carpal bones, the pisiform among them.

**Help.** One research helper read the ECU, DRUJ and strength literature (sections 2 and 4); its readings are marked "(helper)". I re-read Delp's Methods page myself (section 4.1).

**Labels.**
- **Measured** marks a source's number.
- **Derived** marks a number computed here from measured ones by a stated rule: `tools/research/r30a/r30a_wrist_ulnar.py`, run with `python3 -I` from the repository root, prints each one and checks it against this report (44 of 44).
- **Judged** marks a reading that no source states.
- **Model (report)** marks a model value quoted from the named report.

**Pooling rule** (R26a's, judged). Like-for-like series are weighted by specimens. Series printed as mean ± SEM are turned into SDs by SEM × √n. Two spreads are given:
- the **within-series SD**, from the series' own SDs;
- the **total SD** over every specimen, which also counts the spread of the series' means.

**Terms.**
- *Moment arm* (lever): the perpendicular distance from a joint's axis to a tendon's line of pull. Measured *by tendon excursion*, it is the tendon's travel per radian of joint rotation.
- *Optimal fibre length*: fibre length at the sarcomere length of greatest force (2.7 µm in the model). A cadaver fibre is scaled to it by its measured sarcomere length (*normalised*).
- *DRUJ*: the distal radio-ulnar joint, where the radius's sigmoid notch turns on the ulnar head.
- *Pisohamate (PH) and pisometacarpal (PM) ligaments*: FCU's continuation beyond the pisiform, to the hook of the hamate and the base of the fifth metacarpal.

## Summary

| Question | Finding |
|---|---|
| 4. Ulnar deviation norms | **The current target is not like for like.** `delp1996` defines its own neutral forearm (0°) as **the palm parallel to the ground** and ran its deviation trials there. It ran its flexion–extension trials at "90° of supination" from that position (p. 1371; read here from the page image). The model's deviation test is run with the forearm thumb-up. Delp's 0° is most probably palm down, about 90° pronated from thumb-up (judged). Delp also measured only three wrist angles: neutral and each subject's limits. Its 9.5 N·m "peak" is the mean of each subject's greatest of those three, not a peak over a sweep. A like-for-like replacement is proposed (section 4.3). It is stricter, not looser: the model's moment at the neutral wrist is 5.25 N·m (R26b) against Delp's 9.1. |
| 1. FCU levers | **Measured:** `loren1996` (5 arms, forearm turned three ways), `garland2018` (10), `friden2004` (10, flexion only), with `brand1993` and `horii1993` from figures. **Pooled (derived):** deviation, mean over the test's sweep, **13.2 mm** (total SD 4.7; model 11.0, −0.5 SD); deviation at the neutral wrist 18.5 mm (model 13.9 mm, R26b); flexion **11.6 mm** (2.5; model 14.1, +1.0 SD). `loren1996`'s deviation lever peaks in radial deviation and falls through zero at **21.4° ulnar** (derived from its fit). The model's lever is flatter: lower at the neutral wrist, higher at 20° ulnar (14.0 mm against Loren's 5.4). |
| 1. FCU fibres | **`friden2004` is now read in full:** 10 cadavers, fibres normalised to 2.7 µm, FCU 63.1 ± 4.0 mm (SEM). With `loren1996`'s own architecture (5 arms) it joins R26a's series. **Pooled over 32 specimens: 54.05 mm** (derived; within SD 8.2, total 11.4), against the model's 51.0 mm (+6.0 %, peak force ×0.944 at fixed volume). The intraoperative FCU sarcomere length at full wrist flexion, in 12 radial-palsy patients, is **2.41 ± 0.31 µm (SEM), 0.89 of optimal** (`lieber2002`, new, full). FCU has no elbow lever (`friden2004`: 0 ± 0 mm), so that is a like-for-like operating-length check. |
| 1. Pisiform | No measured pisiform motion is in hand in numbers. `moojen2001` (in vivo CT; abstract) shows the pisiform flexing against the triquetrum in radial deviation and moving away from it in flexion; the model has it ride rigidly on the triquetrum. `okeefe2013` (9 cadaver wrists; abstract) shows that excising it lets FCU retract and raises the force FCU needs: the pisiform lengthens FCU's lever. |
| 2. ECU by rotation | **Measured:** the tendon's place in its groove by rotation, in vivo: `lee2009ecu` (40 wrists, ultrasound): pronation −1.19 (SD 1.67), neutral −0.57 (1.72), supination +1.46 (2.03) mm from the groove's ulnar lip. That is a **2.65 mm** shift out of the groove from pronation to supination (derived). The DRUJ glide is measured as 2.2–3.9 mm (`li2026druj`, `matsuki2010`) and as 0.25 notch widths, about 4.4 mm (`wijffels2016`, full; derived mm). The line model has no glide: its forearm axis passes through the ulnar head's centre (`build-report.md`). **Judged:** that glide is mostly palmar–dorsal, so on its own it cannot close a 10.1 mm gap in a radioulnar lever. Section 2.4 lists what the model would need. `friden2024ext`'s values are probably Loren's (helper's inference; table not seen). |
| 3. FCR and PL | No fibre or sarcomere length across wrist angle with the forearm's rotation stated was found for either muscle. **New FCR series:** `friden2004` 62.6 ± 2.1 mm (n 10) and `loren1996` 64.6 mm (n 5, at 2.7 µm). Pooled with R26a's: **60.15 mm** (32 specimens; derived), against the model's 57.4. On R26b's half-width rule the least length becomes **0.409** (derived), inside the 0.40 limit. PL has no new series and still fails (0.372). |

## 1. Flexor carpi ulnaris (FCU)

### 1.1 Measured wrist levers (mm; flexion and ulnar deviation positive)

| Source | n, sex, age | Method, posture | Flexion | Deviation | Read |
|---|---|---|---|---|---|
| `loren1996` Table 2 and appendix | 5 fresh cadaver arms; sex and age not given | Tendon excursion under 500 g loads, elbow 90°; forearm pronated, neutral or supinated (angles not stated); wrist neutral = third metacarpal on the radius | Neutral forearm 14.0 − 0.028x (x = extension); peak 16.8 (SE 1.4) at 20° (SE 17) flexion. Pronated 16.0 − 9.2e-4x², supinated 13.0 − 0.055x | Neutral **23.0 − 0.24x − 4.0e-6x⁵** (x = ulnar); peak 27.5 (SE 2.1) at 9° (SE 2) radial. Pronated 19.0 − 9.4e-4x³; supinated 22.0 − 0.45x | full (here; laboratory copy through the Internet Archive) |
| `garland2018` Table 1 | 10 fresh-frozen, 8 F 2 M, 49.7 y | Tendon excursion on a simulator, forearm mid-prone; mean over each specimen's passive range | 11.3 (SD 2.1) | 11.7 (SD 4.2) | full |
| `garland2018` Table 1, MRI | the same | Shortest distance from the tendon line to the axis; forearm supinated; neutral wrist | 14.8 (4.3) | 19.8 (6.6) | full |
| `friden2004` Table 1 | 10 fresh cadavers; sex and age not given | Tendon excursion over a 1–2 rad arc, ruler and goniometer; forearm not stated | **10.6 (SEM 0.6)**; elbow 0.0 ± 0.0 | – | full (here; new) |
| `brand1993` via `gonzalez1997` Fig. 3 | 11 specimens | Neutral wrist | about 18.5 | about 16.5 | figure |
| `horii1993` via `garland2018` Fig. 2 | 7 fresh-frozen | Tendon excursion | – | about 14 | figure; abstract |

**Loren's curves read at the model's test points (derived).** The sweep is `atlas_forearm.rs`'s 15° radial to 25° ulnar, in 5° steps.

| Forearm | Deviation at 0° | At 20° ulnar | Sweep mean | Zero crossing |
|---|---|---|---|---|
| Pronated | 19.0 | 11.5 | 16.5 | 27.3° ulnar |
| Neutral | 23.0 | 5.4 | 16.0 | **21.4° ulnar** |
| Supinated | 22.0 | 13.0 | 19.8 | 48.9° ulnar |

**Pooled, like for like (derived; tendon excursion, forearm neutral):**
- **Deviation, mean over the sweep:** `garland2018` 11.7 (n 10) and `loren1996` 16.0 (n 5; SD judged as its peak SE × √5 = 4.7) give **13.15 mm**, total SD 4.70. The model gives 11.0 (carpus round 2): **−0.46 SD**.
- **Deviation at the neutral wrist:** `loren1996` 23.0 (5) and `brand1993` 16.5 (11; figure-read) give **18.5 mm**. The model gives 13.9 (R26b).
- **Flexion, mean over the range:** `garland2018` 11.3 (10), `friden2004` 10.6 (10) and `loren1996` 14.0 (5) give **11.56 mm**, total SD 2.51. The model gives 14.1 (carpus round 2): **+1.0 SD**.

**Not pooled:**
- `garland2018`'s MRI values: a geometric distance in the supinated forearm, not excursion.
- `brand1993` and `horii1993` in the sweep pools: read off figures to ±1 mm, and Brand's is a single wrist angle.
- `loren1996`'s pronated and supinated curves: other postures. They are kept as the rotation check.

**Reading (judged).**
- Pooled over the sweep, the model's FCU deviation lever is near the mean. What differs is its shape against the wrist's angle.
- `loren1996`, the only series read here that gives FCU's lever against deviation angle, has it largest in radial deviation and collapsing in ulnar deviation in all three rotations. `garland2018` gives only means over the range and calls the levers relatively constant.
- The model is 13.9 mm at the neutral wrist, 14.0 at 20° ulnar and −5 at 28° (R26b). Its collapse comes later and more abruptly than Loren's.
- This shape matters for strength. Delp measured ulnar deviation at the neutral wrist and at the limits (section 4), and the model is weakest exactly there: 5.25 N·m at the neutral wrist, its peak of 7.0 N·m at 20° ulnar.

### 1.2 Where the pisiform and its ligaments enter

- **Anatomy (measured, abstracts).**
  - FCU inserts on the pisiform. The pisiform is held by the PM, PH and ulnar pisotriquetral ligaments, which resist proximal, ulnar and radial forces respectively (`rayan2005`, 12 arms).
  - The PH ligament is shorter, wider and thicker than the PM ligament (`rayan2005`).
  - Where both ligaments leave the pisiform varies: both palmar-distal in 52.5 % of 80 wrists, PH from the radial side in 41.3 %, plus a PM–hamate slip in 6.2 % (`yamaguchi1998pt`).
  - The extensor retinaculum also inserts on the pisiform and FCU (`pevny1995`).
- **Its lever function (measured, abstract).** After pisiform excision, FCU retracts in every dart-throw motion and needs more force in the larger motions (`okeefe2013`, 9 cadaver wrists). In patients, flexion strength falls slightly after excision (`arner1984`). The pisiform acts as a fulcrum (`beckers1998`).
- **Its motion (measured, abstract).** In vivo CT (`moojen2001`; 11 wrists in deviation, 5 in flexion–extension):
  - in radial deviation the pisiform flexes while the triquetrum extends;
  - in ulnar deviation the triquetrum deviates and extends more;
  - in extension the pisiform slides distally over the triquetrum, pressed on it;
  - in flexion it moves away from the triquetrum and proximally.
- **The model** (`crates/arm_builder/src/pisiform.rs`):
  - FCU inserts on the pisiform, runs to its distal pole, and then along one straight segment to the midpoint of the hamate's hook and the fifth metacarpal's base (`ligament_end`).
  - The pisiform rides rigidly on the triquetrum with the proximal row. The sliding sensitivity rule moved it up to 18 mm and was not adopted (carpus round 2).
- **What matters for the lever (judged).**
  1. **The pisiform's palmar height above the deviation and flexion axes.** It sets the flexion lever (the model is +1.0 SD of the pooled value). Joint round 20's re-seat of the pisiform moves it directly.
  2. **The direction of the last span to `ligament_end`.** It sets how the lever changes in deviation: as the hand deviates ulnarly, the span from the pisiform's pole to the hamate and fifth metacarpal turns with the hand, and the line of pull swings towards the axis. The 41 % of wrists with a radial PH insertion would put the pole further radial.
  3. **The pisiform's own flexion in radial deviation** (`moojen2001`). It would raise the lever in radial deviation, where Loren's peak lies.

  Points 1–3 can be checked only by running the model after joint round 20, against Loren's neutral curve (section 5, item 3).

### 1.3 Fibre length, cross-section (PCSA) and pennation

| Series | n, donors | Fixation, normalisation | Optimal fibre length at 2.7 µm, mm | Pennation | Mass, PCSA | Read |
|---|---|---|---|---|---|---|
| `lieber1990` Table I | 5 cadavers; sex and age not given | Elbow 90°, wrist and forearm neutral, fingers free; 2.2 µm | 41.5 ± 2.3 (SEM) raw → **50.9** (SD 6.3) | 12.1 ± 0.6° | 15.4 ± 1.3 g; 342 ± 23 mm² at 2.2 µm | full (here; page image) |
| `loren1996` Table 2 | 5 fresh arms | Normalised to 2.5 µm | 41.9 ± 1.6 (SE) → **45.3** (SD 3.9) | – | P₀ 89.1 ± 8.4 N | full |
| `friden2004` text, Table 1 | 10 fresh cadavers; sex and age not given | 10 % formalin, flattened as in a supinated forearm and extended elbow; 2.7 µm; about 54 bundles a muscle in six regions | **63.1** ± 4.0 (SEM; SD 12.6) | measured, not tabulated | 25.9 ± 2.4 g | full (here; new) |
| `liu2014` Table 1 | 10 limbs of 5 donors (3 M 2 F; the study 26–49 y) | Formalin perfusion; 2.7 µm; two heads | humeral 53.9 (4.4), ulnar 44.7 (2.6) → **47.5** (SD 3.1, judged) | 13.5°, 16.75° | 10.82 + 20.68 g; 1.85 + 4.21 cm² | full (R26a) |
| `mirakhorlo2016` | 1, F 87 y | 2.7 µm | 72.8 | 10° | 13.3 g; 173 mm² | full |
| `ruggiero2016` | 1, F 104 y | Embalmed; 2.7 µm | 70.0 | 3.1° | 2.1 cm² | full |

**Pooled (derived; `r30a_wrist_ulnar.py`):**

| Set | Specimens | Mean, mm | Within SD | Total SD |
|---|---|---|---|---|
| **Every series** | 32 | **54.05** | 8.2 | 11.4 |
| `loren1996` left out (in case it shares Lieber's laboratory's arms; not stated) | 27 | 55.68 | 8.8 | 11.6 |
| Multi-specimen series only | 30 | 52.89 | 8.2 | 10.8 |
| R26a's set (the model's basis) | 17 | 51.31 | 4.4 | 8.7 |

- **R26a's rule** (a second multi-specimen series must join Lieber's) is now met twice over, by `friden2004` (n 10) and `loren1996` (n 5).
- **Applying the 32-specimen mean** lengthens FCU from 51.0 to 54.05 mm (+6.0 %). At the measured volume its peak force falls ×0.944.
- **The series disagree.** `friden2004` explains why: FCU's proximal fibres are much longer than its distal ones, and the authors suggest earlier series sampled the distal muscle. A whole-muscle mean is therefore longer than a distal sample (judged).
- **Pennation** stays `holzbaur2005`'s 12° (Lieber 1990's 12.1°).
- **PCSA** is not an input: the model takes its force from the in vivo volume divided by the fibre length (forearm share round).

### 1.4 FCU's operating length (measured; not yet a test)

| Source | Subjects | Posture | Sarcomere length | Of 2.7 µm |
|---|---|---|---|---|
| `lieber2002` (new, full) | 12 patients with radial nerve palsy, normally innervated FCU (ages and sexes not given) | Intraoperative laser diffraction, elbow about 20°, **wrist fully flexed**; forearm not stated | **2.41 ± 0.31 µm** (SEM; SD 1.07) | **0.89** |
| `lieber1997fcu` (abstract) | 5 of the same kind of patients | Elbow 20°, wrist flexed / extended | 2.84 / 4.16 µm (SEM 0.12 / 0.15) | 1.05 / 1.54 |
| `lieber2002` | 3 spastic patients | Slope against wrist angle | 0.017 ± 0.005 µm/° (Loren's model: 0.015) | – |

**Why it is like for like (judged):**
- FCU has no elbow lever (`friden2004`: 0.0 ± 0.0 mm in 10 cadavers), so the elbow's 20° does not move it.
- Its levers change little with forearm rotation (`loren1996`: "forearm rotation only significantly altered ECU moment arm").

**What it says.** At full wrist flexion FCU sits a little below optimal length (0.89), not far below it. A test of the model's FCU at full flexion against 0.89 would check the middle-of-range rule directly.

**The known conflict.** Placing FCU this long raises the passive wrist moment at full extension, the reason the spec gives for not using these data (`delp1996`: 1.2 N·m). R29a's passive-curve findings bear on that. It is an owner question, not a reason to drop the comparison.

## 2. Extensor carpi ulnaris (ECU) across forearm rotation

### 2.1 Measured levers by rotation (mm; deviation)

| Source | n | Pronated | Neutral | Supinated | Read |
|---|---|---|---|---|---|
| `loren1996` appendix (elbow 90°; rotation angles not stated) | 5 | 28.0 + 0.082x (sweep mean 28.4) | 28 | 21 | full |
| `horii1993` (excursion in deviation) | 7 | 17 mm | – | 14 mm | abstract |
| `garland2018` | 10 | – | 23.7 (3.3), mid-prone | 23.0 (3.1), MRI | full |
| `nichols2015` (figures) | 8 | – | about 17.5–19.5 | – | figures |
| `friden2024ext` | – | table said to give three rotations; its only moment-arm reference is `loren1996` | | | abstract and references (helper) |
| **Model** (carpus round 4) | | 16.5 at +77°, 17.1 at +60° | 19.6 | 19.4 at −85°, 20.3 at −60° | |

**Flexion (measured):** the extension lever is larger in supination in every source (`loren1996`: pronated 0.94, supinated 7.8; `garland2018`: MRI in supination about twice the excursion value; `horii1993`: excursion 10 → 4 mm, neutral to pronated).

### 2.2 Measured tendon position by rotation

| Source | Subjects, method | Finding | Read |
|---|---|---|---|
| `lee2009ecu` | 20 volunteers (13 F, 7 M), 40 wrists, 22.3 y; ultrasound; elbow flexed on a table; neutral = thumb up; pronation and supination at the subject's maximum (not measured) | Tendon's volar edge against the apex of the groove's ulnar border, mean over four wrist positions: **pronation −1.19 (SD 1.67), neutral −0.57 (1.72), supination +1.46 (2.03) mm**. Positive is beyond the apex (subluxing). Supination with ulnar deviation +1.95 (1.78). Fully in the groove in pronation; at most 50 % of the groove's width and 5 mm out. Effects additive. | full (helper) |
| `boutin2013` | 10 volunteers, real-time MRI | Subluxes in supination | full (carpus round 4) |
| `pratt2004` | 20 wrists, forearm neutral | Volar edge up to 40 % of the groove's width past the volar lip in flexion; dorsal edge 33 % past the dorsal lip in extension | abstract (helper) |
| `inoue2025ecu` | 8 cadaver arms; ultrasound probe fixed to the ulna; 3 rotations × 4 wrist positions | Moves ulnarly with supination, flexion and ulnar deviation. Cutting the subsheath's distal extension (zone II) increased subluxation **in pronation**. | abstract (helper) |
| `omokawa2021` | 50 + 13 cadaver wrists | Zone II, the subsheath's distal extension from the ulnar styloid to the dorsal radioulnar ligament, changes length most in pronation; zone III septa attach to the triquetrum on both sides | abstract |
| `campbell2013ecu` | review | "Exits the sixth compartment at about 30°" in supination: a diagram, not a measurement | full (helper) |

### 2.3 Measured DRUJ translation across rotation (in vivo unless stated)

| Source | n, method | Finding | Read |
|---|---|---|---|
| `li2026druj` | 38 wrists, 4-D CT | Ulnar head centre against the notch midpoint (volar +): pronation −2.8, neutral −1.1, supination −0.6 mm; 2.2 mm of travel | full (joint round 17) |
| `matsuki2010` | 10 forearms (5 M, 37 y), fluoroscopy | The ulna moves 3.9 ± 1.5 mm dorsally from supination to pronation. The axis passes 1.9 ± 0.7 mm dorsal of the head's centroid. | abstract |
| `olerud1988` | 10, MRI | 1.3–2.2 mm | full (joint round 17 helper) |
| `wijffels2016` (new) | 46 uninjured wrists (8 M, 38 F, 56.5 y), static CT at maximum pronation and supination | Head centre from the notch's volar edge: **0.58 (SD 0.09) of the notch's width pronated, 0.33 (0.12) supinated**. That is 0.25 widths, **about 4.4 mm** at `yi2026`'s 17.47 mm (derived). | full (helper) |
| `teule2026` | 29 wrists, dynamic CT, ±50° | Modified radioulnar line +11.9 % (supinated 50°) to −11.2 % (pronated 50°) of the notch's width. Epicentre 15.2 % range. | full (joint round 17; helper) |
| `shakoor2019` (new) | 10 wrists, 4-D CT | Modified radioulnar line pronation 0.09, supination −0.10 of the notch's width (medians) | abstract (helper) |
| `tay2007druj` (new) | 10 (5 F, 5 M), neutral forearm under maximal effort | Fovea moves 0.51 ± 1.79 mm dorsally with a pronation effort | abstract (helper) |

- **Measured:** every study has the ulnar head dorsal in the notch in pronation and volar in supination. The travel is 2.2–4.4 mm.
- **The model:**
  - **The line model** turns the radius about an axis through the ulnar head's centre (`build-report.md`: "forearm axis … from the head of the ulna"), so the radius does not glide on the head.
  - **The joint model** (`elbow-seated.json`, joint round 17) has an axis 0.65 mm dorsal of the centre and glides 2.49 mm. That is not the line model, whose muscle levers are tested.

### 2.4 What the line model needs to reproduce the trend like for like

**The size of the gap.** Model −2.9 mm from supination to pronation; `loren1996` +7.2 mm. The trend differs by **10.1 mm** (derived).

**Geometry (judged; from the frames in carpus round 4 section 3).**
- The held point on the ulna is 7.5 mm from the forearm axis, and the hand turns about 162° round it. In the hand's frame the point sweeps a half-circle: it is dorsal when the forearm is supinated, ulnar in neutral and palmar in pronation.
- The deviation lever depends on how far ulnar the path lies from the deviation axis. The flexion lever depends on how far dorsal it lies.
- So a point fixed to the ulna can give the measured fall of the extension lever into pronation, which the model does. It gives the ulnar offset a maximum near neutral, not a rise into pronation.
- `loren1996` has neutral equal to pronated (28 and 28.2) and only supinated low (21). The measured tendon therefore does not follow the ulna's half-circle. In pronation its path stays on the ulnar side of the carpus.

**What can hold it there (measured anatomy, judged role).**
1. **Zone II.** The subsheath's distal extension runs from the styloid to the dorsal radioulnar ligament (`omokawa2021`), and cutting it lets the tendon sublux in pronation (`inoue2025ecu`). The dorsal radioulnar ligament belongs to the TFCC, whose disc turns with the radius about the fovea. A hold there would follow the radius, not the ulna.
2. **Zone III.** The retinaculum's septa on the triquetrum, already modelled as the hold over the triquetrum.
3. **The tendon sliding in its groove** by 2.65 mm, from −1.19 mm in pronation to +1.46 mm in supination (`lee2009ecu`). It moves ulnar-volarly in supination, the opposite sense to the lever trend. So it is a test of a sliding hold, not the cause of the trend (judged).
4. **The DRUJ glide**, 2.2–4.4 mm, ulnar head dorsal in pronation. It moves the ulna-fixed point dorsally in the hand's frame in pronation, which shortens the span's palmar lean. That is mostly a palmar–dorsal shift, and the deviation lever is radioulnar, so on its own it cannot supply a 10 mm change (judged). It is still part of a like-for-like model and is measured.

**Proposed for round 5** (constructed rule; each part is measured; to be checked by running):
- (a) Give the line model's forearm axis the measured offset, so that the radius glides on the head (joint round 17's 0.65 mm dorsal, 0.5 mm radial axis, which matches `li2026druj`'s 2.2 mm).
- (b) Add a hold for ECU on the TFCC at zone II, carried by the radius, between the ulnar groove and the triquetrum.
- (c) Re-run the rotation test, Garland's twelve levers, and `lee2009ecu`'s displacement as a check on where the tendon lies against the groove's lip.

**What has to be measured first.** `loren1996` does not give its rotation angles. A like-for-like test should compare the model at the same angles if the full texts of `horii1993` or `friden2024ext` state them (data requests). Until then the present test's use of the model's limits and ±60° is judged.

## 3. FCR and PL: fibre or sarcomere length across wrist angle, with the forearm's rotation stated

**Searched:** in vivo ultrasound of FCR and PL fascicles or myotendinous junctions, intraoperative sarcomere lengths, and cadaver fixation postures.

**Found:**
- **None with the forearm's rotation stated and more than one wrist angle.**
  - `hauraix2018` does not state it (carpus round 4).
  - `caumes2019`, from the same group, gives no rotation for Hauraix's data either (full text, re-checked).
- **One posture each, sarcomere lengths not printed per muscle:** `lieber1990` (wrist and forearm neutral, elbow 90°) and `lieber1992` (forearm supinated, wrist neutral, elbow 90°).
- **`ljung1999`** (now read in full), an analogue with its own limits: intraoperative ECRB sarcomere length did not change with forearm supination (3.85 → 3.83 µm, n 10). ECRB arises near the forearm's rotation axis and FCR far from it (medial epicondyle), so the analogy does not settle FCR (judged).
- **PL:** only `fleeter1985`'s 2.4–2.7 µm (second-hand, posture not read).

**What does change: FCR's fibre length** (derived; R26a's rule). `friden2004` (n 10, 62.6 mm at 2.7 µm) and `loren1996` (n 5, 59.8 mm at 2.5 µm → 64.6) are normalised multi-specimen series that R26a did not have.

| Set | Specimens | FCR optimal fibre length, mm | Least length on R26b's half-width rule (derived) |
|---|---|---|---|
| R26a (the model) | 17 | 57.4 | 0.381 (measured by R26b) |
| + `friden2004` | 27 | 59.3 | 0.401 |
| + `friden2004` and `loren1996` | 32 | **60.15** | **0.409** |

- **The derivation:** the least length is 1 − (half of FCR's travel) / L₀, with the travel 35.5 mm taken from R26b's 0.381 at 57.4 mm, and the tendon slack re-derived by the unchanged middle rule.
- **Inside the limit, but only by running.** It must be confirmed by running the check after the change (a model run).
- **Peak force** ×0.954 at fixed volume.
- **PL still fails (0.372).** Data requests stand: Lieber 1992's PL is n 6; no second normalised multi-specimen series.

## 4. Ulnar deviation strength norms

### 4.1 Is the current target like for like? (`delp1996`, re-read)

**The test.** `wrist_strength_compared_with_measurements` compares the model's largest ulnar moment over its range, in 5° steps (7.0 N·m at 20° ulnar), with Delp's peak, 9.5 (SD 2.2). The posture is elbow 90°, forearm 0 (thumb up) and fingers free (`Protocol::Delp1996Deviation`).

**Delp's Methods (pp. 1371–1372, page images read here):**
- "During the flexion and extension trials, the subject's forearm was held in 90° of supination. Neutral pronation–supination (0°) corresponded to a position such that the volar surface of the hand was parallel to the ground with the shoulder and elbow flexed 90°."
- "During the radial and ulnar deviation trials, the subject's forearm was held in neutral pronation–supination. The fingers were left unconstrained. Maximum isometric moments were measured at the neutral position for radial–ulnar deviation and at the subject's limits of radial and ulnar deviation."
- The hand was cast at the distal metacarpals to a 6-axis load cell turning about an axis aligned with the capitate. The shoulder was abducted 90°, the elbow flexed 90°, and the trunk strapped.

**Reading (judged).**
- **Delp's deviation trials were made palm-horizontal**, not thumb-up. Palm down (about 90° pronated from thumb-up) is the likelier reading, because "90° of supination" from palm up is out of range; that would make the flexion–extension trials thumb-up.
- `peleg2025` reads Delp's forearm as "supinated". The helper read it as palm down, as I do.
- **Either way the present comparison is not like for like:** the model is thumb-up, Delp palm-horizontal. R26b's re-read had taken "neutral" in the usual sense.
- **Delp's peak** is the mean of each subject's greatest of three moments (neutral, full radial, full ulnar), not a sweep peak.
- **Table 1** gives the ulnar deviators 9.1 N·m at the neutral wrist (range 5.9–11.9), 6.1 at full radial deviation (29° on average), and 2.8 at full ulnar deviation (35°). The last row's printed range (2.3–7.3) has its mean below its least value. The text's "70 % less than at neutral" agrees with 2.8.

**Why it matters for the model (judged).** In pronation the model's ECU lever is at its lowest (16.5 mm, against `loren1996`'s 28.2). The like-for-like test therefore makes the ECU rotation trend (section 2) part of the ulnar strength failure.

### 4.2 Other studies

| Study | Read | Men | Method, posture | Ulnar, N·m | Like for like with Delp? |
|---|---|---|---|---|---|
| `ladelfa2015` via `napper2023` | second-hand | 12, 23.8 y | Isometric, tri-axial load cell; pronated / supinated (angles not stated) | **5.86 (0.77) / 7.77 (2.02)** | Partly: rotation stated, grip and wrist angle not. Already in the across-studies test. |
| `plewa2016` via `napper2023` | abstract, second-hand | 14, 24.3 y | Instrumented handle, 18 postures; ulnar torque greatest with the wrist neutral | 7.52 (2.67), posture not given | No: posture unknown. The "9.30 (2.93)" seen in a search summary is not confirmed. |
| `peleg2025` | full | 20, 25.5 y | **Isokinetic** 90°/s, handle gripped, forearm thumb-up, axis at the radiocarpal joint | 26.5 (6.6) concentric | No: moving, gripping, a different axis |
| Vanswearingen 1983 (not registered) | abstract (helper) | 30 students, sexes not given | Cybex II | not reached | Possibly; full text needed |
| Ciriello 2002/2013 (not registered) | abstract (helper) | 16 male workers | Acceptable torques as 15–35 % of the maximum | maximum not in the abstract | No |

No open study uses Delp's set-up: a metacarpal cast, a capitate-aligned axis and the palm horizontal. `delp1996` stays the target and is read like for like (section 4.3). `ladelfa2015`'s pronated value is the closest posture, but its fixture differs and it is second-hand.

### 4.3 Proposed like-for-like replacement (never looser)

**The present test.** It compares a thumb-up sweep peak with Delp's palm-horizontal peak-of-three. Its window is kept (within 1 SD).

**What should replace it:**
1. **The forearm at Delp's 0°.** Run the model palm-down at the edge of its pronation range: the range ends at +76.9° (`cdc-normal-rom`), 13° short of 90°. That shortfall is judged, and it should be reported. A palm-up run is the sensitivity case.
2. **Delp's three wrist angles:** neutral, 29° radial and 35° ulnar (Table 1's mean limits). The model's peak is the greatest of the three, compared with 9.5 (2.2). The model at the neutral wrist is compared with Table 1's 9.1.
3. **Spread at the neutral wrist.** Table 1 prints none for it, so the peak's SD (2.2) is the judged spread. Thumb-up, the model gives 5.25 N·m, −1.75 SD (derived); pronated it has not been computed.
4. **Flexion and extension** stay thumb-up, which is Delp's "90° of supination".

## 5. Ranked plan for carpus round 5 (after joint round 20's re-seat)

1. **Make the ulnar strength test like for like** (section 4.3).
   - Change: the forearm at Delp's 0° (pronated, judged), Delp's three wrist angles, and the neutral-wrist value 9.1 beside the peak 9.5 (2.2).
   - Never loosen: if the model is weaker pronated, the test fails further, and that is the measured disagreement.
   - Also record the palm-up sensitivity.
   - *Measured targets; the forearm's angle is judged.*
2. **ECU's path across rotation** (section 2.4).
   - (a) Give the line model's forearm axis the measured DRUJ offset (joint round 17's axis; measured glide 2.2–4.4 mm).
   - (b) Add a zone II hold on the TFCC, carried by the radius (`omokawa2021`, `inoue2025ecu`; the hold's place is judged until Omokawa's full text gives millimetres).
   - (c) Check against `loren1996`'s three rotations, `horii1993`, Garland's twelve levers and `lee2009ecu`'s tendon positions.
   - Item 1 makes this part of the strength result. *Measured anatomy; the rule is constructed.*
3. **FCU's deviation lever against wrist angle**, after joint round 20's pisiform seat.
   - Compare the model with `loren1996`'s neutral, pronated and supinated curves at the neutral wrist and at 20° ulnar, as well as the sweep mean (pooled 13.15, SD 4.70).
   - If the collapse is still late, test the pisiform's measured motion (`moojen2001`, once its numbers are read) and the PH insertion's variation (`yamaguchi1998pt`) before any other change.
   - FCU's flexion lever (pooled 11.56, SD 2.51; model +1.0 SD) is checked alongside. *Measured targets.*
4. **FCU and FCR optimal fibre lengths** by R26a's rule.
   - FCU 51.0 → **54.05 mm** (32 specimens). FCR 57.4 → **60.15 mm** (32 specimens).
   - The tendon slack lengths are re-derived; then re-run the fibre-range check (FCR expected about 0.409, derived), wrist strength, grip and Garland.
   - *Measured, pooled; the inclusion of `loren1996` is judged (no overlap of specimens is stated). The 27-specimen variant (55.68, 59.3) is the sensitivity.*
5. **A new FCU operating-length test:** the model's FCU at full wrist flexion against `lieber2002`'s 0.89 of optimal (2.41 ± 0.31 µm SEM, n 12), with the passive wrist moment at full extension reported beside it (1.2 N·m, `delp1996`).
   - If both cannot pass, report both. That is the owner's call, with R29a's passive curve.
   - *Measured.*
6. **PL:** no change. It waits for a second normalised series (data request).

**Not proposed:**
- moving ECU's held angle off `nemeth2015`'s measured 40°;
- fitting any hold to make a test pass;
- loosening any window.

## 6. Data requests (listed, not sent; `data-requests.md` section 1.R30a)

- **`moojen2001` full text:** the pisiform's translations and rotations against the triquetrum in deviation and flexion (11 + 5 living wrists).
- **`okeefe2013` full text:** FCU's tendon travel and force with and without the pisiform (9 wrists), giving the pisiform's share of FCU's lever.
- **`lieber1997fcu` full text:** the wrist angles of "flexed" and "extended", the forearm's rotation and the patients.
- **`horii1993`** (already listed), **`friden2024ext`**, **`inoue2025ecu`** and **`omokawa2021`** (already listed): ECU's levers or positions by rotation with angles stated; the TFCC hold's place in mm.
- **`ladelfa2015`** and **`plewa2016`** full texts: the wrist angle, grip and fixture of the pronated and supinated deviation moments.
- **Delp's group** (the authors): whether 0° was palm down or palm up in the deviation trials, and the SD at the neutral wrist.
- Already listed: `hauraix2018`'s forearm rotation; `nichols2015`'s appendix of curves.

## 7. Sources

**New** (`reference/sources/r30a.toml`):

| Id | Used for | Read |
|---|---|---|
| `lieber2002` | FCU sarcomere length at full flexion, 12 patients | full |
| `lee2009ecu` | ECU's place in the groove by rotation, 40 wrists | full (helper) |
| `wijffels2016` | DRUJ head position, pronated and supinated, 46 wrists | full (helper) |
| `campbell2013ecu` | the 30° exit angle is a diagram (not used) | full (helper) |
| `moojen2001`, `okeefe2013`, `rayan2005`, `pevny1995`, `yamaguchi1998pt`, `beckers1998`, `arner1984` | pisiform motion, ligaments, lever function | abstract |
| `pratt2004`, `inoue2025ecu`, `friden2024ext`, `shakoor2019`, `tay2007druj` | ECU position, DRUJ | abstract |

**Upgraded in the registry:**
- `friden2004`: abstract → full. FCU and FCR fibre lengths at 2.7 µm, levers, elbow 0 mm.
- `ljung1999`: abstract → full.
- `delp1996`: the forearm's posture in deviation (note).
- `lieber1992`: n per muscle from Table I (note), which answers R26a's request.

**Used as registered:** `loren1996`, `lieber1990` (Table I re-read), `garland2018`, `liu2014`, `mirakhorlo2016`, `ruggiero2016`, `brand1993`, `gonzalez1997`, `horii1993`, `nichols2015`, `boutin2013`, `omokawa2021`, `nemeth2015`, `li2026druj`, `matsuki2010`, `olerud1988`, `teule2026`, `yi2026`, `hauraix2018`, `caumes2019`, `lieber1997fcu`, `fleeter1985`, `ladelfa2015`, `plewa2016`, `napper2023`, `peleg2025`, `holzbaur2005`.

**Downloads** stay in `local/research-data/r30a/` and `r30a-helper/` (not committed). Page renders are in `local/research-data/r30a-render/`.

## 8. Checks

- `python3 -I tools/research/r30a/r30a_wrist_ulnar.py`: 44 of 44.
- `python3 tools/book/sources.py check`: 2,270 sources ok; 2,307 after merging the latest `feature/accurate-arm-baseline` (no spec, muscle-path or model file changed in that merge, so every model value quoted here stands).
- No model, spec, test, book, lab or proof file was changed. No cargo build or test was run (owner's request for this lane).
