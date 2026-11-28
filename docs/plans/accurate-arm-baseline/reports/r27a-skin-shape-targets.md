# R27a: like-for-like targets for the skin, the subcutaneous fat and the arm's outer shape in motion

Research round R27a. Written on 2026-11-28 on branch `worktree-agent-ab0da5aa478263c0e`, from `feature/accurate-arm-baseline` (merged forward before writing). **Research only: no Rust, solver or volume code was changed.**

**Why this was asked.** R25a designed the skin membrane, the prism fat layer and the cubital fossa fat and fat pads (rounds ST2 and ST3). Its validation table (section 4) found **no measured target for the arm's outer shape or volume change during a curl**, and only leads for the elbow skin's strain map. The lead asked for like-for-like measurements of:
1. the arm's outer shape and volume during elbow flexion and contraction;
2. skin strain and sliding over the elbow and forearm, skin pre-stretch, tension-line directions and skin stiffness by site;
3. the subcutaneous fat sliding on the fascia, and its thickness change under contraction;
4. open datasets that hold such data.

**What was done.**
- Searched the literature and repositories for each topic. One helper (told not to fork) took topics 2 and 3; its key readings were checked here against the full texts (Obropta's thesis tables, Yamada's subjects and licence, Fujimoto's Cutometer table, Lakhani's axis convention).
- Read in full this round: `obropta2015thesis` (MIT thesis), `klepser2020` (4-D scan of a curl), `wang2016sms` (accepted manuscript), `akagi2011` (figure digitised), `yamada2024`, `fujimoto2023`, `lakhani2021`, `soedirdjo2016`, the OpenArm 2.0 preprint (`nozik2019`) and the OpenArm dissertation (`hallock2021thesis`).
- **Found on disk:** OpenArm 2.0's `demographics.csv` (CC BY) holds each subject's **mid-upper-arm and elbow tape circumference at full extension and at 90°**. It is the only same-subject girth-against-elbow-angle data found anywhere.
- **Computed** in `tools/research/r27a/` (all `python3 -I`; `r27a_checks.py` prints every computed value against the printed one and exits 1 on a mismatch; 64 values, all agree):
  - the OpenArm circumference changes;
  - a reproducible digitisation of `akagi2011` Fig. 3 (`akagi2011_fig3.py`, from the figure's own tick marks), which agrees with R14b's by-eye reading within 0.044 cm;
  - the upper-arm girth strain at maximal contraction derived from `wang2016sms` Table 5;
  - the paired biceps girths of `obropta2015thesis`.

**Labels.** As R25a and R25b:
- **measured**: from a source or data read in full;
- **lead**: abstract or partial reading only; not an acceptance target;
- **derived**: obtained by arithmetic or a model on measured values;
- **judged**: a reading of the evidence that no source states;
- **computed here**: this round's arithmetic, in `tools/research/r27a/`.

**Jargon used below.**
- *Girth*: the circumference of a limb, as a tape measures it, square to the limb's axis.
- *MVC*: maximal voluntary contraction; "30 % MVC" is a contraction producing 30 % of the person's maximal force.
- *Isometric*: the muscle contracts with the joint held still.
- *Green (Green–Lagrange) strain E*: a large-strain measure of stretch; a stretch ratio λ gives E = (λ² − 1)/2, so E = 0.5 is λ = 1.41 and E = −0.4 is λ = 0.45.
- *DIC (digital image correlation)*: cameras track a speckle pattern painted on the skin and compute its strain field.
- *Cutometer*: a suction probe that pulls skin into an opening and measures how far it rises (R0, in mm) and how much it recovers (R2, R5, R7 as ratios).
- *Kraissl and Langer lines*: surgical maps of skin tension directions (R14h section 3).

## Summary

1. **The arm's girth does change measurably with elbow angle and with contraction.** Four sources read in full give like-for-like numbers:
   - *Angle alone (OpenArm 2.0, 10 young adults, 6 M / 4 F, tape):* mid-upper-arm girth rises from extension to 90° by **+1.86 ± 0.95 cm (+6.6 ± 3.0 %)** in every subject (range +0.4 to +3.2 cm). Elbow girth rises by **+2.80 ± 0.73 cm (+11.0 ± 3.2 %)**. The muscle state at the tape is not stated (judged relaxed).
   - *30 % MVC isometric, supine, elbow 80° (`akagi2011`, MRI, 11 men):* the elbow flexors' depth above the humerus rises by **+1.02 to +1.36 cm (+34 to +41 %)** and their width falls by **0.60 to 1.37 cm (−9 to −21 %)**. The section area rises by 6.8–9.5 % at 0–3 cm distal of 60 % of the upper-arm length, and by only 0.8 % at 5 cm.
   - *Maximal isometric contraction (`wang2016sms`, 8 men, fabric strain belt at the largest girth):* girth strain of about **5 % near extension to 11 % at the most flexed position** (medians; derived from the published slopes). On their 29.3 cm arms that is about 3.2 cm.
   - *A 1 kg curl to 90° (`klepser2020`, 4-D photogrammetry, 6 men):* girths every 1 cm along the upper arm changed by **−1.3 to +2.8 cm** (mean +3.61 %), most near the elbow. Summary statistics only.
   - These rank above everything R25a had for T-A (section 1).
2. **The skin's strain map over the elbow is now read in full** (`obropta2015thesis`, the open MIT thesis):
   - principal Green strain at 90° on the lateral elbow, six subjects: minimum −0.34 to −0.49, maximum +0.36 to +0.60;
   - reference full extension, forearm supinated, upper arm on a rig.
   - R25a's lead T-S3 becomes an acceptance target. The thesis also lists each subject's relaxed and flexed biceps girth (+1.65 ± 1.17 cm).
3. **A direct test of the fat layer's sliding exists for the forearm** (`yamada2024`, 5 young men, ultrasound):
   - under ±7.5 mm of skin shear, a point about 2 mm deep moves 0.8–1.1 times the skin's displacement, and one about 4–5 mm deep moves 0.1–0.3 times;
   - the authors' bonded-layer FE model could not reproduce the slip at the deep face.
   - This independently checks R25a's fat–fascia interface law, which is otherwise fitted to `choi2023` alone.
4. **The forearm skin's stiff direction is in conflict.**
   - `lakhani2021` (full text, 12 men; suction with DIC) puts the largest modulus at 110.3 ± 10.4° from the limb axis, that is **about 70° from the axis**, on Kraissl's lines. The anisotropy ratio is 1.85 ± 0.31.
   - `khatyr2004` (abstract only, 63 people), which R25a used, puts it 5.3° from the axis.
   - By the owner's rule (a full text beats an abstract), the volar forearm's fibre direction should follow Kraissl's lines, not the limb axis, until Khatyr's full text is read (section 4.2).
5. **Fat thickness under contraction** (`soedirdjo2016`, thesis, 5 men; ultrasound over the biceps):
   - fat is 2–5 mm thick;
   - it is thinner at 100 % MVC than at rest at 105° of flexion, but unchanged at 45°;
   - it is thinner at 45° than at 105° at rest.
   - These are signs only (the numbers are in figures).
6. **Skin suction by site** (`fujimoto2023`, 10 men; Cutometer, 2 mm probe, 450 mbar): R0 0.421 ± 0.078 mm on the upper arm, 0.328 ± 0.048 mm on the proximal forearm.
7. **Volume.**
   - No measurement of whole-segment volume change in an elbow curl was found.
   - The forearm swells by about 3 % with blood after 30 s of 60 % MVC handgrip (`schnizer1979`, lead).
   - So R25a's T-A4 (under 0.5 % volume change) must stay a model-conservation check and never be compared with a plethysmograph.
8. **Datasets.**
   - No open pose-varying arm-scan or two-angle arm MRI dataset was found.
   - OpenArm 2.0's on-disk volumes (R25a's M5) remain the only outer-surface data in flexion and load.
   - OpenArm 1.0 (wrist weights at 0–90°, 3 subjects, not on disk, size unknown) is the nearest to a held-weight curl.
   - DFAUST and FAUST are research-only (the MPI licence) and do not control elbow angle or load.
   - ANSUR 1988 and II record only the flexed biceps girth, with no relaxed girth in the same people (checked in the 1988 file headers).
   - Nothing over 200 MB needs the owner unless OpenArm 1.0 turns out larger.

## 1. Ranked targets for ST2 and ST3

Acceptance targets come from sources read in full. "Window" is the measured spread, never loosened. **Model output** says what the model must compute for the comparison to be like for like.

| Rank | Id | Round | Model output | Measured target | Source (depth; subjects) | Like-for-like conditions and caveats |
|---|---|---|---|---|---|---|
| 1 | T-A5 | ST3 (ST2 for the elbow girth) | perimeter of the skin surface square to the humeral axis at mid-upper-arm and at the elbow, full extension and 90°, relaxed | mid upper arm +1.86 ± 0.95 cm (+6.6 ± 3.0 %), every subject positive (+0.4 to +3.2); elbow +2.80 ± 0.73 cm (+11.0 ± 3.2 %, +1.8 to +3.9) | `openarm_simtk` demographics (data, full; 10: 6 M, 4 F, 21.4 ± 2.5 y, BMI 22.5 ± 2.6; one 85-y woman apart: +1.7 cm) | Tape protocol, landmark and muscle state not described in the release, the preprint or the dissertation (judged relaxed, seated, shoulder 90° abducted as in the scans). Window: the measured range; the mean within 1 SD. Girth grows with strength (r = 0.68 with MVC): compare the composite against the mean |
| 2 | T-A6 | ST3 (needs ST1's interfaces) | elbow-flexor group outline (biceps + brachialis + brachioradialis) depth above the humerus and width, 0–5 cm distal of 60 % of the upper-arm length; and the skin's anterior surface over it | depth +1.02 to +1.36 cm (+34 to +41 %); width −0.60 to −1.37 cm (−9 to −21 %); area +6.8 to +9.5 % at 0–3 cm, +0.8 % at 5 cm | `akagi2011` (full, digitised here; 11 men, 22.8 ± 2.0 y, 172 ± 5 cm, 62.8 ± 5.9 kg) | Supine, elbow 80°, forearm neutral, hand fixed, isometric 30 % MVC, the arm's own weight acting front to back. Shared with R14b's muscle target. New for ST3: the skin must rise with the group: a half-ellipse outline gives a front arc **+1.15 cm** (derived), so the girth should gain about 1 cm (derived, not a pass mark) |
| 3 | T-S11 (was T-S3) | ST3 | principal Green strain on the lateral elbow skin, reference full extension, at 90° | min −0.34 to −0.49, max +0.36 to +0.60 per subject; subject A: E₁ ≈ 0.5, E₂ ≈ 0.3 at the olecranon, E₂ ≈ −0.4 in the cubital fossa | `obropta2015thesis` (full; 6, both sexes, 23.2 ± 2.8 y, with per-subject arm lengths and girths) | Supinated, upper arm on a rig, poses held every 15° from 0° (active hold). Covers about 40 % of the girth (lateral). Window: the six subjects' range. DIC error on a 3-D phantom 0.003–0.005 RMS |
| 4 | T-F7 | ST3 | in-plane displacement through the fat at about 2 mm and 4–5 mm depth as a fraction of the skin's, under an imposed skin shear | 0.8–1.1 near 2 mm and 0.1–0.3 below about 4 mm (BMI 17–22); BMI 26 (fat over 4 mm): 0.5 and 0.3–0.5 | `yamada2024` (full; 5 men, early 20s, BMI 17–26; CC BY-NC-ND, values as cited facts) | Volar forearm over the cephalic vein, supine, arm on a plate. 10 mm compression, then ±7.5 mm skin shear at 5 mm/s, referenced to bone. **Checks the fat–fascia law S T1 independently of `choi2023`'s fit** |
| 5 | T-S6 | ST3-forearm | skin, fascia and muscle displacement against ulna or radius at 70° pronation and supination, 8 levels × 12 positions | Tables 1 and 3 (means) | `kulesh2015` (full; 34 pairs of cadaver arms, 20–40 y) | As R25a. New: fascia and muscle are tabulated separately, so the fat layer's share of the slip can be checked |
| 6 | T-A7 | ST3 | girth at the largest upper-arm girth, relaxed against maximal isometric flexion, at several elbow angles | girth strain at MVC (median by printed position 0/30/45/60/90): 4.8, 5.3, 6.6, 7.0, 11.1 % (subject ranges 0.4–14.1 %) | `wang2016sms` (full, accepted manuscript CC BY-NC-ND; 8 men, 24–35 y, BMI 21.1–26.0, relaxed girth 29.3 cm) | **Derived** as 1/κ from Table 5's NT/LCS slopes (the intercept is not given). Seated on a Biodex at fixed angles. The angle labels differ between text (30–120°) and table (0–90°). Belt pressure up to 4.3 kPa. Use for the trend (girth gain rises with flexion), not as a pass window |
| 7 | T-A8 | ST3 | girth every 1 cm along the upper arm, the start against the end of a 1 kg curl | change −1.3 to +2.8 cm; mean +3.61 %; largest near the elbow | `klepser2020` (full; 6 men, German sizes 50/58, 25–55 y; CC BY-NC-ND) | Standing, shoulder flexed 90° (arms forward at shoulder level), fists down, 1 kg dumbbells, elbow 0 → 90°. Reference posture partly ambiguous (the standard relaxed scan or the stretched start). Envelope check only |
| 8 | T-A9 | ST3 | largest upper-arm girth, relaxed against maximally flexed biceps | +1.65 ± 1.17 cm (0 to +3.0), +5.8 % | `obropta2015thesis` Table 4.1 (full; 6) | ANSUR-numbered items (113 relaxed, 111 flexed); the posture of the flexed item is not described in the thesis |
| 9 | T-S12 | standalone (sub-millimetre) | suction dome height under a 2 mm opening at 450 mbar, skin on fat | R0 0.421 ± 0.078 mm upper arm (10 cm above the crease), 0.328 ± 0.048 mm forearm (5 cm below) | `fujimoto2023` (full, CC BY; 10 men, 33.7 ± 7.9 y, BMI 21.7 ± 2.0) | Supine, elbow straight, 3 s on and 3 s off. Needs a sub-millimetre mesh: a closed-form or local check on the skin law, not a whole-arm run |
| 10 | T-S13 | ST3 skin law | direction of the largest in-plane modulus on the volar forearm, and max/min linear modulus | 110.3 ± 10.4° from the limb axis (about 70° off the axis), Kraissl 112.1 ± 5.9°; ratio 1.85 ± 0.31; toe 0.52–0.59 MPa, linear 3.09–5.52 MPa (apparent) | `lakhani2021` (full, CC BY; 12 men, 26–31 y, BMI 20–27, skin 1.10–1.25 mm) | Elbow about 90°, forearm relaxed on a table, 30 mm suction with DIC, 17–26 kPa. Settles the fibre direction input (4.2) |
| 11 | T-F8 | ST3 | fat thickness over the biceps belly, rest against 100 % MVC at 105° and at 45° of flexion | signs: thinner at MVC than at rest at 105°; no change at 45°; at rest thinner at 45° than at 105°; 2–5 mm | `soedirdjo2016` (full, licence not stated; 5 men, 25 y) | Probe 1 cm below the deltoid insertion with a stand-off holder, forearm supinated. Signs only: the means are in figures. Probe pressure alone can thin fat 25–37 % (as quoted by the thesis) |

**Kept from R25a unchanged:** T-F1–T-F6, T-S1, T-S4, T-S5 (calibration), T-S7–T-S10, T-A1–T-A3. T-A3 (OpenArm's surface, M5) is still to be measured; it is the only like-for-like data for the anterior surface under load (T-A5 to T-A9 are girths).

**T-A4 stays a model check only.** A living forearm gains about 3 ml per 100 ml in 30 s of 60 % MVC handgrip (`schnizer1979`, lead), six times T-A4's 0.5 % window. That is blood and fluid, which the model does not hold, so a measured limb volume is never a target for T-A4.

**Order for ST3's gate** (judged): T-A5, T-S11, T-F7, T-S6, T-A6 decide. T-A7, T-A8, T-A9 and T-F8 are trend and sign checks. T-S12 and T-S13 check the skin law before it enters the arm.

## 2. The arm's outer shape and volume in motion

### 2.1 Girth against elbow angle: OpenArm 2.0 (measured)

- **Data.** `demographics.csv` of the OpenArm 2.0 release (CC BY 4.0, on disk since 2026-11-17). Its columns are:
  - per subject: age, sex, MVC, upper-arm and forearm length;
  - proximal upper-arm and wrist girth;
  - "elbow circumference" and "medial upper-arm circumference", each "full extension" and "90deg elbow flexion".
  - Copied as `tools/research/r27a/out/openarm2_circumferences.csv` by `openarm_circ.py`.
- **Subjects.** Ten young adults (6 M, 4 F; 21.4 ± 2.46 y, 66.9 ± 10.1 kg, 1.72 ± 0.09 m, BMI 22.5 ± 2.63; `nozik2019` preprint, read in full) and one woman of 85 (BMI 26.4).
- **Protocol.** Neither the readme, the preprint nor the dissertation (`hallock2021thesis`, chapter 7) says how the girths were taken. "Medial" is read as mid upper arm (judged). The scans themselves were seated, shoulder abducted 90°, forearm supinated, the distal humerus on a support.
- **Computed here** (young ten):

  | Girth | Extended (cm) | Change at 90° (cm) | Change (%) | Range (cm) |
  |---|---|---|---|---|
  | Mid upper arm | 27.33 ± 3.18 | +1.86 ± 0.95 | +6.6 ± 3.0 | +0.4 to +3.2 (all ten positive) |
  | Elbow | 25.68 ± 2.33 | +2.80 ± 0.73 | +11.0 ± 3.2 | +1.8 to +3.9 |

  The mid-arm change correlates with MVC (r = 0.68): stronger arms bulge more.
- **What the model must output.** The skin surface's perimeter in a plane square to the humerus at the mid-point of acromion to olecranon, and through the epicondyles for the elbow girth, at 0° and 90° with the muscles relaxed. At 90° the elbow tape crosses the olecranon and the folded cubital skin, so ST2's fossa fat and the skin's tension field both enter. A tape spans folds and hollows; the model's convex-hull perimeter is the closer match (judged).

### 2.2 The flexors' section under contraction: `akagi2011` (measured; digitised here)

- **Method.** 1.5 T MRI, 10 mm slices; supine, elbow 80°, forearm neutral, hand fixed to a torque meter. Rest, then 30 % MVC held for about 20 s. The flexor group's outline (biceps, brachialis and brachioradialis together) at 0–5 cm distal of 60 % of the acromion-to-epicondyle length.
- **Digitisation.**
  - `akagi2011_fig3.py` finds the axes, tick marks and markers of Fig. 3 at 300 dpi.
  - Reading error is about 1 px: 0.05 cm² for area, 0.011 cm for depth and 0.016 cm for width. Two overlapping area markers are flagged.
  - It agrees with R14b's by-eye table within 0.044 cm.

  | cm distal | Area rest → 30 % (cm²) | Depth rest → 30 % (cm) | Width rest → 30 % (cm) |
  |---|---|---|---|
  | 0 | 18.64 → 19.90 | 3.03 → 4.05 | 6.99 → 6.39 |
  | 1 | 19.27 → 20.84 | 3.04 → 4.24 | 7.11 → 6.34 |
  | 2 | 19.79 → 21.68 | 3.15 → 4.40 | 7.08 → 6.10 |
  | 3 | 20.32 → 21.89 | 3.28 → 4.64 | 6.96 → 5.81 |
  | 4 | 20.82 → 21.71 | 3.39 → 4.74 | 6.83 → 5.55 |
  | 5 | 20.66 → 20.82 | 3.45 → 4.76 | 6.64 → 5.27 |

- **For the outer shape (derived).** Treat the group as a half-ellipse of half-width w/2 standing a height t on the humerus. Its front arc grows from 10.26 to 11.41 cm at the reference site (+1.15 cm). The fat and skin above it carry that arc to the surface, so a girth gain of about 1 cm at 30 % MVC is expected. This is consistent with T-A7's 3 cm at maximal contraction and T-A9's 1.65 cm. It is an order-of-magnitude check, not a pass mark.

### 2.3 Girth at maximal contraction: `wang2016sms` (derived from measured)

- **Subjects and setup.** Eight men (24–35 y, 164–175.5 cm, 63–79.5 kg, BMI 21.1–26.0; relaxed girth at extension 27.5–33.0 cm).
- **Method.**
  - A fabric strain-sensor belt sat at the largest girth, placed with the elbow flexed. It pressed with up to 4.3 kPa.
  - The subject was seated on a Biodex in isometric mode and made maximal efforts, two trials per position.
  - Table 5 gives κ, the slope of normalised torque against limb girth strain over the loading phase. At full effort the girth strain is about 1/κ (derived; the intercept is not printed).
- **Computed here.** Median over subjects of the two trials' mean, by the table's position labels:

  | Position | 0 | 30 | 45 | 60 | 90 |
  |---|---|---|---|---|---|
  | Median girth strain (%) | 4.8 | 5.3 | 6.6 | 7.0 | 11.1 |
  | Range (%) | 0.4–9.6 | 3.0–9.2 | 1.8–13.6 | 2.8–13.5 | 3.8–14.1 |

- **Caveats.**
  - The text names the positions 30, 60, 75, 90 and 120°, and the table 0–90°, so the angles are uncertain.
  - The belt's own stretch and slip are in the measurement (error ±5 % of strain, relaxation 8 % in 5 s).
  - The trend (larger gain toward flexion) is robust across subjects; the values are derived. Rank 6.
- `wang2017scirep` (CC BY, full) extends the same device to isokinetic and isotonic flexion. Its calibration values per angle are only in a supplement, not read.

### 2.4 A curl in a 4-D scanner: `klepser2020` (measured, summary only)

- **Setup.**
  - The "little Alice" 38-camera photogrammetry rig (3 frames/s).
  - Six men (German sizes 50 and 58; 25–55 y), tight underwear, 2 cm landmark balls.
  - "Biceps curl": standing, arms forward at shoulder level, fists down, 1 kg dumbbells, elbow 0 → 90°.
- **Measurement.** Upper-arm girths every 1 cm from shoulder to elbow (up to 21 per arm), stretched against flexed.
- **Result.**
  - Girth changes from −1.3 to +2.8 cm, mean deviation 3.61 %. The largest changes were in the third nearest the elbow ("unexpected", the authors).
  - The authors judged 1 kg too light to change the muscle's form much.
- **Use.** No per-level table is printed, so this is an envelope: every model girth change along the arm in a 1 kg curl should lie within −1.3 to +2.8 cm, with the largest in the distal third.

### 2.5 Volume

- **Not found:** a whole upper-arm or forearm volume measurement (water displacement, perometer, 3-D scan) at two elbow angles or with and without a curl load.
- **Leads:**
  - `schnizer1979`: forearm +3 ml/100 ml after 30 s of 60 % MVC handgrip, intra- plus extravascular;
  - `nagami1987`: forearm girth by strain gauge rises about 20 ms after EMG onset with handgrip load, and rises during fatigue (free on J-STAGE in Japanese; numbers not read).
- **Consequence:** above.

### 2.6 Other shape leads (abstract only)

- `akagi2008`: upper-arm girth and flexor thickness at rest and at MVC in 26 men and 8 women, with MRI area. The paired girth change would be the best population target; closed, requested.
- `akagi2015` (registered): the flexor area at 8 levels from rest to 80 % MVC.
- `latella2019`: tensiomyography (the radial displacement of the skin over the biceps under an electrical twitch) is largest at 90°, about 17 mm, against 10° and 45°. A dynamic, probe-loaded measure, not quasi-static.

## 3. Skin strain and sliding

### 3.1 Elbow strain map: `obropta2015thesis` (measured)

- **The study.**
  - MIT S.M. thesis (hdl 1721.1/98588), read in full: the copy is MIT-copyrighted and kept local.
  - Six subjects (A–F; male and female; 23.2 ± 2.8 y).
  - Four-camera 3-D DIC (VIC-3D) over the **lateral** right elbow; tempera speckle; poses every 15° from 0° to about 135°; forearm supinated throughout; upper arm on a wall-mounted rig.
- **Table 6.1: principal strain range at 90°.**

  | Subject | A | B | C | D | E | F |
  |---|---|---|---|---|---|---|
  | E (min) | −0.41 | −0.43 | −0.34 | −0.44 | −0.42 | −0.49 |
  | E (max) | 0.46 | 0.36 | 0.49 | 0.60 | 0.42 | 0.46 |

- **Further findings.**
  - Subject A: E₁ ≈ 0.5, E₂ ≈ 0.3 near the olecranon; E₂ ≈ −0.4 in the cubital fossa.
  - Lines of non-extension change length about 5 %.
  - Subjects E and F have visibly different strain directions from A–D.
  - Pronation changes the elbow's strain but was not quantified.
- **Subject anthropometrics (Table 4.1).** Forearm length, upper-arm length, biceps girth relaxed and flexed, and forearm girth, so the model can be scaled per subject.
- **Like for like.** Strain from the model's skin surface at 90° relative to its 0° state, over the lateral patch, with the forearm supinated. Report the range of E₁ and E₂ over the patch.
  - Note the reference: R25a builds the skin's rest shape at mid-flexion with λ₀ → 1 over the olecranon. The comparison must use the model's 0° state as reference, not its rest shape.
- **This replaces the patent text** (`obropta2020patent`, read through a summarising fetch) as the source; the numbers agree.

### 3.2 Skin, fascia and muscle displacement in forearm rotation: `kulesh2015` (measured, registered)

Tables 1 and 3 give the displacement (mm, means) of ink marks on skin, then fascia, then muscle, relative to the ulna (Table 1) or the radius (Table 3):
- 8 levels × 12 clock positions;
- 70° pronation and supination;
- 34 matched pairs of cadaver arms (20–40 y), elbow straight.

**Skin moves more than fascia, and fascia more than muscle.** Relative to the radius, skin moves up to about 88 mm (level I, dorsal); relative to the ulna, 0 mm at the ulnar border proximally, up to about 58 mm distally. One cell (ulna, position 10, level V) is misprinted in the source ("15/128/"). The table rows' order (pronation then supination) is read from layout, not stated. **The tables should be transcribed in ST0** as a data file for T-S6.

### 3.3 Leads on strain and sliding

| Id | What it reports | Why it matters |
|---|---|---|
| `russell2009` | Circles drawn round the forearm at several levels deform into ellipses in pronation and supination; the lines of greatest tension rotate, most on the radial distal forearm (abstract; n and numbers not in it) | Circle-to-ellipse distortion is the local stretch tensor itself: the most like-for-like forearm rotation target not in hand (requested, high) |
| `wang2026jose` | Upper-body skin line strain by 3-D scan in 11 poses: over 30 % longitudinal at the elbow's most prominent point (abstract) | A second elbow-length strain; poses and n unknown |
| `itamura2009` | Elbow crease positions relative to bone landmarks in 50 people (static) | Places the crease ties of R25a 3.5 |
| `cutti2005`, `hamming2012`, `blache2017` | Upper-arm skin-marker artefact: markers capture 20–48 % of humeral axial rotation; about 5° in elevation, up to 30° at the end of rotation; 85 % of the artefact is rigid motion of the cluster | Like for like only if the model outputs a marker cluster's rotation relative to the humerus; angle-based |
| Kirk and Ibrahim 1966 (not registered) | Garment-design skin stretch at the elbow (classic; the DOI is unverified) | Old but widely used; not read |

## 4. Skin pre-stretch, tension lines and stiffness by site

### 4.1 Pre-stretch

No new arm measurement in full text. `diridollou2000` (abstract, 10 men, volar forearm) is still the only in vivo arm pre-stress (13.5 ± 5 kPa from a suction-membrane fit). `diridollou2000b` (abstract; 30 men and 30 women, volar forearm against forehead) has the same quantity by sex in its full text (requested). R25a's T-S7 stays a lead.

### 4.2 Tension-line direction on the forearm: a conflict (measured against lead)

- **The measured direction.** `lakhani2021` (full, CC BY; 12 men, 26–31 y, Indo-Aryan, BMI 20–27):
  - volar forearm, elbow about 90°, forearm relaxed on a table;
  - suction through a 30 mm opening to 17–26 kPa, stereo DIC, directional stress and strain every 1°.
- **Its axis convention, checked in the text:** X along the limb's long axis, pointing to the elbow.
- **Results:**
  - the largest linear modulus lies at 110.3 ± 10.4°, the subjects' Kraissl lines at 112.1 ± 5.9° (no difference);
  - so the stiff direction is about **70° from the limb axis**, nearly round the forearm;
  - the max/min ratio is 1.85 ± 0.31, against 1.93 by optical coherence elastography (`liang2010`, lead).
- **The conflict.** R25a's skin law takes the forearm's fibre direction along the limb axis from `khatyr2004`: 5.3° from the axis, E₁/E₂ ≈ 5.1, abstract only.
- **Recommendation (derived from the rule that a full text beats an abstract):**
  - set the volar forearm's default fibre direction on Kraissl's lines, about 70° from the axis (±10°);
  - set the anisotropy ratio at 1.85 (range 1.5–2.2);
  - keep Khatyr's direction as the alternative until its full text (already requested) shows the test's site and posture.
- **The contradiction may be real.** An extensometer pulls the skin; suction lifts it, and the pre-tension then dominates (Lakhani's own reading). It belongs in the book's "skin is anisotropic" section.
- **Other direction data.** `laiacona2019` (posterior upper arm; individual lines differ significantly from the maps) is a lead; requested.

### 4.3 Stiffness by site

| Source | Depth | Site | Quantity | Subjects |
|---|---|---|---|---|
| `fujimoto2023` | full, CC BY | upper arm 10 cm proximal and forearm 5 cm distal of the elbow crease, supine, elbow straight | Cutometer, 2 mm probe, 450 mbar 3 s on and 3 s off. R0 0.421 ± 0.078 and 0.328 ± 0.048 mm; R2 90.1 ± 4.1 and 88.5 ± 4.1 %; R5 103.0 ± 8.6 and 111.7 ± 8.3 %; R7 72.6 ± 6.4 and 75.7 ± 6.6 % (upper and lower arm, rater A) | 10 men, 33.7 ± 7.9 y, BMI 21.7 ± 2.0 |
| `lakhani2021` | full | volar forearm | apparent toe modulus 0.52–0.59 MPa, linear 3.09–5.52 MPa (suction DIC) | 12 men |
| `agache1980` | abstract (registered) | forearm | torsion E ≈ 0.42 MPa young, 0.85 MPa old | 138, 3–89 y |
| `cua1990` | abstract | 11 sites, 3 loads | Cutometer by site, age and sex | 33 |
| `ryu2008` | abstract | upper arm, face, back | Cutometer | 96 women |

Fujimoto's R0 is a skin-plus-fat response under a 2 mm opening. In the model it is a local check on the membrane law and the layer beneath (R25b's μ_fat), at sub-millimetre resolution; it is not a whole-arm run.

## 5. Fat sliding and fat thickness change

### 5.1 Slip through the fat under skin shear: `yamada2024` (measured)

- **Subjects and method.**
  - Five men in their early 20s, BMI 22, 19, 17, 26 and 22.
  - B-mode ultrasound (0.042 mm/px), short-axis view of the cephalic vein on the forearm, supine, arm on a plate.
  - A slide sheet applied 10 mm of compression, then ±7.5 mm of skin shear at 5 mm/s.
  - Points tracked relative to bone: near the skin, at the vein's top (about 2 mm deep) and at its bottom (about 4–5 mm).
- **Table 2 (as fractions of the skin's displacement).**
  - The vein's top moved 0.8–1.1 in four subjects.
  - The vein's bottom moved 0.1–0.3 in three, and about 0.7 in one.
  - In the BMI 26 subject (vein top at 4 mm), 0.5 and 0.3–0.5.
- **The authors' model.** A bonded neo-Hookean FE model (skin 80 kPa, subcutis 6 kPa, muscle 80 kPa, skin 1 mm) reproduced the top but not the slip below the vein without a sliding mechanism.
- **For ST3.** This is a sharp check of R25a's design: a prism fat layer bonded to the skin and sliding on the fascia through S T1. Once S T1's k_t and τ_max are fitted to `choi2023` (T-S5), T-F7 must pass without refitting.
  - The skin shear (±7.5 mm) is within the elbow's measured 19–79 mm slide.
  - A local model of the forearm's skin, fat and fascia under a sheet suffices; the whole arm is not needed.

### 5.2 Fat thickness with angle and contraction: `soedirdjo2016` (measured, signs only)

- **Study.** Thesis chapter IV A, Politecnico di Torino (licence not stated; read in full by the helper).
- **Subjects and method.**
  - Five sedentary men (median 25 y, 70 kg).
  - Ultrasound over the right biceps, 1 cm below the deltoid insertion, 0.5 cm lateral of the midline, with a silicone stand-off holder held by an elastic band.
  - Forearm supinated.
  - Rest and 100 % MVC at elbow internal angles 75° and 135° (flexion 105° and 45°).
- **Findings.**
  - Subcutaneous tissue 2–5 mm.
  - Significantly thinner at 45° than at 105° at rest.
  - Significantly thinner at MVC than at rest at 105°.
  - No change at 45°, and no angle effect at MVC.
- **Use.** Means are only in figures, so T-F8 checks signs. The thesis also quotes a study in which probe pressure alone thinned the layer by 25–37 %, which matters for any ultrasound thickness target, T-F1 included: MULTIS used a hand-held probe.

### 5.3 Analogues and gaps

- **`wilke2020`** (registered, full). On the thigh, under passive ankle motion, the superficial fascia moved 0.72 ± 0.81 mm against the muscle's 5.70 ± 2.43 mm (about 13 %). Same ordering as Yamada's deep fat, at another site; not an arm target.
- **`langevin2011`** (thoracolumbar shear strain, 121 people) is a method template only.
- **Not found:** any arm study measuring the fat's slip on the deep fascia in mm during elbow flexion or forearm rotation. `kulesh2015`'s fascia rows (cadaver, rotation) are the nearest.

## 6. Datasets

| Dataset | Licence | Size | What it holds for these targets | Status |
|---|---|---|---|---|
| OpenArm 2.0 demographics and volumes (`openarm_simtk`) | CC BY 4.0 | on disk (17 GB unpacked, Sub3–Sub11) | T-A5 girths (used here); the anterior surface at 0–90° and 0–50 % MVC (R25a's M5, still to process) | on disk |
| OpenArm 2.0 Sub1 and Sub2 (the missing part) | CC BY 4.0 | about 0.5 GB zipped (estimate, already listed) | the hand-cleaned set | listed (owner) |
| OpenArm 1.0 | CC BY 4.0 (SimTK, as 2.0; to confirm) | not stated; read before fetching | supine, shoulder abducted, wrist weights of 227, 727 and 954 g at 0–90°: the nearest to a held-weight curl; 3 subjects (1 annotated) | **new; to size first**; over 200 MB is the owner's |
| Dynamic FAUST / FAUST (MPI) | Perceiving Systems licence 1.0 (research only; registration) | not read | whole-body 4-D scans of 10 people in free motions; elbow angle and load not controlled; arms at a few mm resolution | low; non-commercial, so local only if ever fetched; not recommended |
| ANSUR 1988 (Penn State OpenLab copy) / ANSUR II (US Army) | US government; no terms stated on the OpenLab page | 1–2 MB (1988 CSVs); ANSUR II small | flexed biceps and forearm girth only, with no relaxed girth in the same people (1988 headers checked this round); no pose change | not useful for change; population scale only |
| Allen & Curless 2002 arm range scans (36 scans at 0, 60, 90, 130°) | not released as far as found | — | — | none |
| Open MRI of the arm at two elbow angles | none found | — | — | gap |

## 7. What is still missing, and what ST0 can do now

**Missing measurements:**
- the girth change in a **2 kg** curl with the same people relaxed and loaded at several angles (T-A7 and T-A8 come nearest);
- the forearm's girth with grip and with rotation;
- skin strain over the **anterior and posterior** elbow in full text (Obropta's patch is lateral);
- the fat's slip on the fascia in mm at the elbow;
- any arm volume change.

**Can be done before F0 lands** (research lanes, no solver code):
1. **M5** (R25a): the anterior skin surface in OpenArm 2.0's volumes against the humerus label, by angle and load, with the probe-pressure caveat. It gives the "bulge" as surface height over the humerus.
2. **Transcribe** `kulesh2015` Tables 1 and 3 into a data file (CC BY), with fascia and skin apart.
3. **Digitise** `obropta2015thesis`'s mean-subject maps only if a figure gives values. The thesis is copyright, so only derived numbers may be committed.
4. **Closed-form checks** for T-S12 (suction on a membrane over a soft layer) and T-F7 (a layered strip under skin shear with a frictional base), as R25a 7.7 planned for the skin law.
5. **Update the skin-law spec** for 4.2 (fibre direction on the volar forearm).

## 8. For the owner

- **OpenArm 1.0** (wrist weights, 3 subjects) would be the nearest data to a held-weight curl. Its size is unknown. Should a lane size it, and fetch it if it is under 200 MB?

No other decision is needed. The fibre-direction change in 4.2 follows the existing rule that a full text beats an abstract.

## Corrections

| Where | Printed | Now | Checked by |
|---|---|---|---|
| R25a T-S3, `obropta2020patent` | lead (patent text via a summarising fetch) | acceptance target T-S11 from the thesis read in full; the six subjects' values are identical | the thesis's Table 6.1, read here |
| R25a 3.7, skin fibre direction on the forearm | the limb axis (`khatyr2004`, abstract) | Kraissl's lines, about 70° from the axis, ratio 1.85 (`lakhani2021`, full); Khatyr kept as the alternative | `r27a_checks.py` G1 |
| Registry `akagi2011` | read: abstract (J-STAGE fetch failed) | read: full (R14b read it; digitised here) | registry note updated |
| `data-requests.md` section 1.3, "a same-subject relaxed-against-contracted girth study, still to be found" | not found | T-A5 (OpenArm, angle) and T-A6–T-A9 found; `akagi2008` requested for a population rest/MVC girth | this report |

## Sources

Registered by this round in `reference/sources/skin-shape-targets.toml`:

| Id | Citation | Read | Use here |
|---|---|---|---|
| `obropta2015thesis` | Obropta EW Jr (2015). On the deformation of human skin for mechanical counter pressure space suit development. S.M. thesis, MIT | full (local copy, MIT copyright) | T-S11, T-A9 |
| `klepser2020` | Klepser A, Morlock S (2020). 4D scanning – the dynamic view on body measurements. Commun Dev Assem Text Prod 1(1):30–38 | full (CC BY-NC-ND) | T-A8 |
| `wang2016sms` | Wang X, Tao X, So RCH, Shu L, Yang B, Li Y (2016). Smart Mater Struct 25:125022 | full (accepted manuscript, CC BY-NC-ND) | T-A7 |
| `wang2017scirep` | Wang X, Tao X, So RCH (2017). Sci Rep 7:8919 | full (CC BY) | context for T-A7 |
| `nozik2019` | Nozik Y, Hallock LA et al. (2019). OpenArm 2.0. EMBC 2019:982–988 | full (author preprint) | T-A5 subjects |
| `hallock2021thesis` | Hallock LA (2021). A systematic study of the muscle force–deformation relationship at the human elbow. PhD dissertation, UC Berkeley, EECS-2021-198 | chapter 7 in full | OpenArm protocols |
| `yamada2024` | Yamada et al. (2024). Mech Eng J 11(6):24-00191 | full (CC BY-NC-ND) | T-F7 |
| `lakhani2021` | Lakhani P, Dwivedi KK, Parashar A, Kumar N (2021). Front Bioeng Biotechnol 9:749492 | full (CC BY) | T-S13, 4.2 |
| `fujimoto2023` | Fujimoto Y et al. (2023). Ann Med 55:2279747 | full (CC BY) | T-S12 |
| `soedirdjo2016` | Soedirdjo SDH (2016). Analysis of sEMG on biceps brachii and brachioradialis in static conditions: effect of joint angle and contraction level. PhD thesis, Politecnico di Torino | full (licence not stated) | T-F8 |
| `latella2019` | Latella C et al. (2019). J Electromyogr Kinesiol 45:26–32 | abstract | lead (2.6) |
| `akagi2008` | Akagi R et al. (2008). J Strength Cond Res 22(1):82–87 | abstract | lead; requested |
| `nagami1987` | Nagami K (1987). Jpn J Phys Fitness Sports Med 36(5):243–251 | abstract | lead (2.5) |
| `russell2009` | Russell CJ et al. (2009). J Hand Surg Am 34(3):423–431 | abstract | lead; requested |
| `laiacona2019` | Laiacona D et al. (2019). Acta Biomater 88:141–148 | abstract | lead; requested |
| `diridollou2000b` | Diridollou S et al. (2000). Int J Cosmet Sci 22:421 | abstract | lead; requested |
| `cua1990` | Cua AB, Wilhelm KP, Maibach HI (1990). Arch Dermatol Res 282:283–288 | abstract | lead; requested |
| `ryu2008` | Ryu HS et al. (2008). Skin Res Technol 14(3):354–358 | abstract | lead; requested |
| `liang2010` | Liang X, Boppart SA (2010). IEEE Trans Biomed Eng 57:953 | abstract | lead (4.2) |
| `itamura2009` | Itamura JM et al. (2009). Surg Radiol Anat 31(1):55–58 | abstract | lead (3.3) |
| `wang2026jose` | Wang Y, Cui H, Liu Y, Wang L (2026). Int J Occup Saf Ergon 32(3):903–913 | abstract | lead (3.3) |
| `dfaust2017` | Bogo F, Romero J, Pons-Moll G, Black MJ (2017). Dynamic FAUST. CVPR | registry | dataset row |

Already registered and used: `openarm_simtk`, `akagi2011` (updated), `akagi2015`, `kulesh2015`, `choi2023`, `maiti2016`, `obropta2020patent`, `khatyr2004`, `diridollou2000`, `agache1980`, `cutti2005`, `hamming2012`, `blache2017`, `wilke2020`, `langevin2011`, `schnizer1979`, `neumann2018`, `flynn2011`.

Not registered (named only as context): Kirk & Ibrahim 1966 (DOI unverified), Allen & Curless 2002, ANSUR.
