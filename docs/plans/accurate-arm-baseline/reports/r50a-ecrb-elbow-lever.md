# R50a: ECRB's elbow lever, settled from the evidence like for like

Written on 2026-11-30 by research lane R50a, on branch `worktree-agent-ad8d487471ab38029`, fast-forwarded to `feature/accurate-arm-baseline` at `eaf54155`.

This was a low-resource lane: no cargo, build, test or tissue run, and no model file, test or chapter was changed. The lane had one research helper for the secondary sources (section 1.3).

The arithmetic is in `tools/research/r50a/levers.py`, run with `.tools/seg-env/bin/python -I tools/research/r50a/levers.py`; it reads no files. Downloads went into fresh `/tmp` directories, were read with `pdftotext` and `python3 -I`, and were then deleted. Nothing downloaded is committed.

**Labels.**
- **Measured** marks a published value.
- **Derived** marks arithmetic done here from published or model values.
- **Judged** marks a reading that no measurement decides.
- **Model** marks the line model's own output, read from `models/arm/build-report.md` or from earlier reports.

**Terms.**
- The **elbow lever** (moment arm) is how far the muscle's line passes from the elbow's axis. Positive means it bends (flexes) the elbow.
- **Excursion** is the change in the muscle's length as the joint turns. The lever is that change per radian, so it does not depend on where anyone thinks the axis is.
- A **tendon of origin** is a tendon by which a muscle arises from bone.
- **Bernholt's footprint** is ECRB's attachment area on the humerus as measured by `bernholt2020`: from the lateral epicondyle (EL) down 20.7 mm onto the joint capsule.

## Summary

1. **The evidence does not conflict on sign, like for like.**
   - Every direct excursion measurement gives ECRB a flexion lever in the elbow's mid-range:
     - `ettema1998`: all three arms, 0.7 to 19.7 mm at 60–110°;
     - `amis1979` and `an1981`, as `lieber1997acta` quotes them: "a small flexor moment arm" (no number seen).
   - The one in-vivo indirect study agrees on sign. In `seo2018` (20 men), ECRB is stiffer with the elbow straight than at 90° in all four forearm and wrist postures, so it is longer straight. A muscle that shortens as the elbow bends is a flexor over that range.
   - `lieber1997acta` does not decide the sign. Its two patient groups change by −0.17 and +0.21 µm from 0° to about 95°, a pooled mean near zero (derived from its Fig. 2). Its 30° steps swing by up to 0.6 µm, which no lever can produce; the authors put the origin "almost exactly on the elbow joint axis".
   - **`gray1918` does not say that ECRB extends the elbow.**
     - The muscle's own Actions paragraph (p. 456) gives ECRB no elbow action. It gives ECU and extensor digitorum an extending action, and ECRL a possible bending one.
     - The p. 323 sentence the test cites groups "the Extensors of the wrist" as assisting extension. That group includes ECRL, which Gray himself (p. 456) and every measurement (`murray2000`, `ettema1998`) make a flexor.
   - **No measurement shows ECRB extending the elbow.**
2. **Two quoted readings were wrong.**
   - Stage 4b and Q2 read Lieber as "ECRB lengthening from 3.34 to 3.81 µm through 90° of flexion". In fact 3.34 → 3.81 is one 30° step between pooled "relative positions" (C → D). Those positions mix two patient groups shifted by 30°. The pooled curve ends at 3.45 µm against 3.49 µm straight.
   - The Gray test asks ECRB for something Gray does not say of it (item 1).
3. **Why the line and the tissue body disagree: the origin point alone (derived).**
   - A string from a point h mm proximal and a mm anterior of the axis has lever `h sin θ + a cos θ`. The model's axis lies 5.0 mm distal and 5.7 mm anterior of EL (derived from tissue round 20's fit).
   - Bernholt's footprint midpoint, the line's origin since stage 4b, gives +6.1, −1.5, −5.3 and −7.1 mm at 0, 60, 90 and 110°. The line model prints +4.9, −2.2, −5.3 and −6.6.
   - Bernholt's proximal end, the tissue body's tendon of origin, gives +4.3, +5.1 and +4.9 mm at 60, 85 and 110°. The body measured +4.2, +4.9 and +4.7.
   - Neither the wraps nor the tissue mechanics decide it: the line has no elbow wrap, and the body's contact with the radius takes only −0.14 N·m.
   - The midpoint was constructed (Bernholt prints no centroid). It averages in the capsular part of the footprint, which lies across the radiocapitellar joint and is not fixed to the humerus.
4. **Recommendation.**
   - Give ECRB's line its humeral point at Bernholt's measured proximal footprint point, the point the tissue body's tendon of origin already uses.
   - Labels: the point is **measured**; taking it as the line's effective origin is **judged**; the levers that follow are **derived** until a confirming run.
   - Expected levers (derived): −0.2 mm at 0°, +4.3 at 60°, +5.1 at 85°, +4.9 at 110°. All are inside Ettema's three arms, so line and body would agree.
   - Add the line test `the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do`, beside the body's test.
   - Remove ECRB from the Gray test, keeping ECU and ED, which Gray does name.
   - Print a Lieber comparison without asserting it.
   - Holzbaur's wrist-extension check was judged a fault pass "on the Lieber reading". It should be re-judged after the confirming run, not on that reading (section 4.3).
5. **No owner question on sign.** One judgement is the lead's: which footprint point stands for the line of action. The evidence favours the proximal end (section 4.1). Lieber's patients' mean (net length change near zero) leans slightly to the midpoint, but it is not like for like (section 2.2).

## 1. Every measurement found

### 1.1 Direct and indirect measurements

| Source | n, sex, age | Method | Forearm | Wrist | Elbow range | ECRB at the elbow | Read |
|---|---|---|---|---|---|---|---|
| `ettema1998` | 3 embalmed arms; sex and age not reported | Muscles replaced by elastic strings from screws at the marked attachment sites; the wrist strings end on the radius at the carpal grooves. Length measured by tape (0.25–0.5 mm reading error) every 5° of elbow and 10° of forearm. Lever = slope of a cubic fit. Axis-free | −30 to +30° about mid-prone; truncated fit (forearm effect averaged) | hand plated to the radius, neutral | 60–110° flexion (printed as included angles 120/95/70) | **flexion** in all 3 arms at all 3 angles: 60° 0.7 / 13.9 / 2.4, 85° 1.3 / 17.0 / 11.3, 110° 3.4 / 15.8 / 19.7 mm; all significant (asterisks). ECRB/biceps lever ratio 0.18 (0.08–0.28, Table 3) | full (re-read here) |
| `lieber1997acta` | 13 patients with chronic lateral epicondylitis (tennis elbow) in surgery; 8 M, 5 F; median 53 ± 8 y | Intraoperative laser diffraction, distal ECRB, under regional anaesthesia, before Garden lengthening; ±0.05 µm accuracy. Angles "estimated with a goniometer" | pronated | "neutral", stated as "not carefully checked" | 0, 30, 60 and about 95° (Fig. 2) | Sarcomere length, not a lever. Two groups (min at 30° and at 60°) pooled by a 30° shift into positions A–E: 3.49, 3.68, 3.34, 3.81, 3.45 µm. Authors: origin "almost exactly on the elbow joint axis… the effective origin… slides back and forth across this axis"; cites Amis and An for "a small flexor moment arm" | full (re-read here, with Fig. 2 and 3) |
| `seo2018` | 20 healthy men, 28.75 ± 3.74 y | Shear-wave elastography along ECRB fascicles 2 in. (51 mm) distal to the lateral epicondyle; supine | pronated or supinated | flexed or extended | 90° and fully extended | Indirect: shear modulus (kPa) higher straight than at 90° in every posture: pronated + wrist flexed 87.64 ± 32.85 against 40.49 ± 20.70; supinated + flexed 44.96 against 39.46; pronated + extended 21.76 against 16.54; supinated + extended 16.90 against 13.82. Sign of length change only; no lever | full (R38a; helper re-read) |
| `shirato2017` | 8 fresh-frozen arms; sex and age not in abstract | Strain at ECRB's tendon origin under wrist and finger traction, 7 elbow angles | pronated | traction | 7 angles from 0° | Indirect: wrist traction raised origin strain significantly only at 0, 15 and 30° (max 5.30 ± 1.73 % at 15°), so the origin is under most strain near extension. No lever | abstract |
| `an1981` | cadavers (number not seen) | Muscle centroids from serial sections (abstract) | – | – | – | "A small flexor moment arm" (quoted by `lieber1997acta`); no number seen. A 12–15 mm flexion arm at full extension is quoted by a thesis (tissue round 20, unverified) | abstract; secondary |
| `amis1979` | 1 embalmed cadaver (`murray2000` Table 3; Chadwick 1999 thesis) | geometry | – | – | – | "A small flexor moment arm" (quoted by `lieber1997acta`) | abstract; secondary |

No MRI or CT measurement of ECRB's elbow lever, in vivo or in cadavers, was found (the helper's search and tissue round 20's). `murray1995`, `murray2000` and `murray2002` do not include ECRB (confirmed in full). `friden1994` and `ljung1999` have wrist and forearm angles only. `ljung1999` (full; 7 patients, elbow 20° flexed) found that forearm rotation does not change ECRB's sarcomere length (p > 0.7).

### 1.2 Model studies (model outputs, not measurements)

| Source | What it gives for ECRB at the elbow | Validated against measurement? |
|---|---|---|
| `holzbaur2005` (MoBL-ARMS) | +0.9 mm at 60°, −2.3 mm at 90° (computed from the model file by tissue round 20's helper): the same sign change as our midpoint line, from an origin near the epicondyle | No, not for ECRB's elbow lever (its text compares none) |
| `rankin2012` | polynomial fits to MoBL; ECRB's elbow lever depends on all four coordinates; fit error 0.02 mm RMS | No (fits of a model) |
| `ramsay2009` | a 16-muscle geometric model; about 11 mm at 90° as quoted second-hand (tissue round 20, unverified) | "against cadaver data", unseen |
| `gonzalez1996` | no ECRB (8 actuators) | – |
| `gonzalez1997` | wrist moment arms only | – |
| `lemay1996` | an elbow–forearm–wrist model; whether ECRB crosses the elbow was not confirmed | abstract |
| `pigeon1996` | compiled from `amis1979` and others, not new | – |

### 1.3 What the helper could not reach

The full texts of `an1981`, `amis1979`, `ramsay2009`, `lemay1996` and `veeger1997` (the attachment coordinates) are closed. They are listed as data requests (`data-requests.md` 1.R50a).

## 2. Do they really conflict?

### 2.1 Conditions compared

- **Forearm rotation does not separate them.**
  - Ettema's fit averages −30 to +30°.
  - Lieber's forearms were pronated, and `ljung1999` found pronation does not change ECRB's sarcomere length.
  - The model's lever barely changes with rotation. The midpoint line gives +4.9 / +5.6 / +4.8 mm straight and −5.3 / −4.7 / −5.1 mm at 90° in neutral, −75° and +60° (build report).
- **The wrist does not affect the elbow lever.** Ettema's hand was plated at neutral. Lieber's wrist was "roughly neutral" but unchecked, which moves sarcomere length (item 2.2) but not the elbow lever.
- **The axis definition does not matter.** Both Ettema and Lieber measure length against angle, which needs no axis. The model's lever is the same quantity. Ettema's angle convention is settled: the printed angles are included angles. Triceps' levers grow from 70 to 120 (towards extension), and biceps and brachioradialis peak at 95, so 70/95/120 are 110/85/60° of flexion, as tissue round 20 read them.
- **The part measured does matter.**
  - Ettema's single string per muscle ran from one screw.
  - Fitting `h sin θ + a cos θ` to each arm (derived; residuals ≤ 0.6 mm) puts the screws at:
    - arm 1: EL + 2.8 mm distal, 2.7 anterior, inside Bernholt's ECRB footprint near its proximal end;
    - arm 2: EL + 11.8 proximal, 4.9 anterior;
    - arm 3: EL + 8.6 proximal, 13.7 posterior.
  - Arms 2 and 3 therefore lie above the epicondyle, where `bernholt2020` measured ECRL's origin.
  - The mean fits EL + 5.8 proximal, 2.0 posterior, as tissue round 20 found.
  - So Ettema's range is wide partly because two arms' strings started above ECRB's measured footprint. All three still flex, and arm 1, the like-for-like one, flexes by 0.7–3.4 mm.
  - Lieber measured distal fibres. A fibre's sarcomere change follows the muscle's excursion only through its fibre length, and ECRB's compartments differ (`arm-muscle-geometry` notes).

### 2.2 Is Lieber like for like with a lever?

**Partly.**

- **Tendon compliance is not an issue here.** The arm was relaxed under anaesthesia, and the passive force at 3.3–3.8 µm stretches ECRB's tendon (2.0 % at P0, `loren1995`, 103 mm external) by about 0.1–0.2 mm. Derived, judged as a bound.
- **Conversion.** With the model's 60.5 mm optimal fibre at 2.7 µm, 1 mm of excursion moves the sarcomeres about 0.045 µm (derived).
  - The pooled curve's swings (−0.34, +0.47, −0.36 µm per 30°) correspond to 7–11 mm per 30°, levers of ±13–20 mm alternating every 30°. A tendon arising near the axis cannot do that; those swings are scatter or unchecked wrist angle.
  - The paper's printed wrist slope, 0.08 µm/°, is ten times `lieber1994`'s 7.6 nm/° and `cromie2013`'s 0.65 µm per 90°. With the right slope, the C → D swing equals about 60° of wrist rotation, so the authors' wrist explanation is weak.
- **Net change, from Fig. 2 and the pooled means (derived).**
  - Fig. 2 shows seven curves with the minimum at 30° and six with it at 60° (counted, judged).
  - Group means, solved from the figure and the pooled values:
    - minimum at 30°: 3.62, 3.33, 3.92, 3.45 µm at 0, 30, 60 and 95°;
    - minimum at 60°: 3.49, 3.75, 3.35, 3.68 µm.
  - The net changes from 0 to 95° are −0.17 and +0.21 µm. Weighted 7/6, the mean is ≈ 0.00 µm, equivalent to an average lever over 0–95° of about 0 ± 3 mm.
  - Individual curves end between about −0.6 and +0.8 µm from their start (figure reading, lines not all separable).
- **What it can and cannot exclude.**
  - It argues against a large flexion lever held from 0° to 95°. Ettema's mean (≈ 10 mm) held over that range would shorten the fibres about 0.7 µm.
  - It cannot fix the sign of a few-millimetre lever.
- **Population.** These are tennis-elbow patients. The authors suggest the condition "may result from the ECRB origin being too close to the elbow axis", which would make them atypical for a healthy average arm. Their wrist and angles were not controlled.

**Conclusion (judged):** Lieber is a valid bound on magnitude, a weak lean towards zero net excursion over 0–95°, and not evidence that ECRB extends the elbow.

### 2.3 What each candidate origin gives against each source (derived; `levers.py`)

| Line origin | Lever 0° / 60° / 85° / 110° (mm) | Net excursion 0→90° (mm; + lengthens) | Sarcomere change (µm) | Ettema (sign, inside 3 arms) | Lieber (group nets −0.17 / +0.21) | Seo (longer straight) |
|---|---|---|---|---|---|---|
| Bernholt's proximal end (tissue body) | −0.2 / 4.3 / 5.1 / 4.9 | −4.9 | −0.22 | flexes; inside at all three | just beyond the shortening group | yes |
| Bernholt's midpoint (line since stage 4b) | 6.1 / −1.5 / −4.7 / −7.1 (line model 4.9 / −2.2 / ≈−4.9 / −6.6) | −0.8 formula; +0.5 line model | −0.04 / +0.02 | **extends at all three; outside all three arms** | inside | no (equal length) |
| Bernholt's distal end (on the capsule) | 12.5 / −7.3 / −14.6 / −19.0 | +3.2 | +0.14 | extends | inside | no |
| Pre-stage-4b atlas origin (line model, reports) | – / +6.4 / +13.1 / +17.7 | about −12 (judged from the levers) | about −0.5 | inside | beyond both groups | yes |

## 3. Why the line model and tissue round 20's body disagree

The disagreement comes from the origin point alone. The formula above, with the model's own axis offset, reproduces both:

- the line model within 1.3 mm at 0, 60, 90 and 110°, from the midpoint;
- the body's +4.2 / +4.9 / +4.7 mm within 0.2 mm, from the proximal end.

The details:

- **The tendon of origin.**
  - Tissue round 20 cut the body at Bernholt's proximal point (−0.49 cm³ dropped) and pulled it by a 12.6–12.9 mm tendon from that point.
  - A tendon carries no couple, so its line of action passes through its attachment point. That makes the body's lever the lever of that point.
  - Round 19's bound origin worked as a clamp and extended the elbow (−10.7 mm at 60°). Its bound patch lay on the atlas surface behind and above EL, which is ECRL's footprint.
- **The path over the lateral epicondyle.**
  - The line runs straight from the footprint midpoint to the radius at the level of the ulnar head; there is no elbow wrap for ECRB (build report). ECRL has a 4.0 mm wrap.
  - From EL − 10.3 mm and +11.85 mm anterior, the midpoint lies 5.3 mm distal of the axis and 6.2 mm in front of it. So the line flexes the straight elbow and extends it beyond about 45°.
- **The wraps.** In the body, contact with the radius takes −0.14 to −0.15 N·m: a 2 mm effect at 70 N, not the sign. The line has no elbow surface.
- **Which point is right for a line (judged).**
  - ECRB arises by a tendon from a footprint 28 mm long that crosses the axis's level. Its distal 20.4 % lies on the capsule over the radiocapitellar joint, not on bone (`bernholt2020`; `cohen2008`: the bony origin 13 × 7 mm under the distal supracondylar ridge; `nimura2014`: purely tendinous; `gray1918`: from the epicondyle and the radial collateral ligament).
  - The capsule is not fixed to the humerus as the elbow turns, so averaging it into a humerus-fixed point is not supported by the anatomy.
  - The humerus-fixed (bony) part of the footprint starts at its proximal end.
  - `bunata2007` (abstract) has the tendon's undersurface rubbing on the lateral capitellar edge in extension, with ECRL pressing it onto the bone. Its path near the axis is therefore set by the capitellum, which no point model represents.
  - Within a few millimetres of the axis, the measured footprint cannot fix the sign by geometry alone. The sign must come from excursion measurements (section 1), and those say flexion.

## 4. Recommendation

### 4.1 What the line model should follow

- **Origin.** Bernholt's proximal footprint point, EL + 0.1 mm proximal, 5.5 anterior, 3.7 medial, placed by the builder's existing site rule (`sites.rs`), the same point as the tissue body's `origin_tendon`.
  - The point itself is **measured**: `bernholt2020`, 10 men, 42 y, fresh-frozen, Table 2. The female half is missing; record that, do not fill it.
  - Taking it as the line's effective origin is **judged**: it is the humerus-fixed part, and it agrees with the only direct excursion data.
- **Expected levers (derived; confirm with a run).** About −0.2 mm straight, +2.4 at 30°, +4.3 at 60°, +5.1 at 85–90°, +4.9 at 110°, in every rotation within about 1 mm.
- **Owner rule "fault passes don't count".** This is not a return to a fault pass:
  - the pre-4b atlas origin agreed with Ettema from the wrong place (ECRL's footprint, levers up to +19 mm);
  - the proposed origin agrees from ECRB's own measured footprint, with levers a third as large.
- **The alternatives, and why not:**
  - Keep the midpoint: it fails Ettema in all three arms at all three angles, on sign, and rests on a constructed point that includes the capsule.
  - A lever of zero (an origin on the axis): no measurement gives that, and it fails Ettema's sign.
- **Other common-extensor lines (ED, EDM, ECU).** Their midpoints lie 6.0–11.2 mm distal of EL, and they extend at 90° by −1.0 and −4.7 mm.
  - Gray (p. 456) does give ECU and ED an extending action, and Ettema measured ECU in flexion in all three arms (1.3–15.9 mm).
  - This report does not settle them. A like-for-like ECU test against Ettema is the next step (section 4.2, test 4).

### 4.2 Tests to add or change

1. **New, line model:** `the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do` (`atlas_forearm.rs`).
   - ECRB's elbow lever at 60, 85 and 110° of flexion, forearm 0° (mid-prone) and also the mean over −30, 0 and +30° (Ettema's truncated fit), wrist neutral, other joints zero.
   - Assert flexion and a value within the three arms' range at each angle (0.7–13.9, 1.3–17.0, 3.4–19.7 mm), from `a_ettema1998_table2_elbow_forearm_moment_arms.csv`.
   - This is the criterion the body's test already uses, so line and body are judged alike.
   - It fails today (−2.2, ≈−4.9, −6.6 mm) and should pass at the proximal point (derived).
   - Like for like: Ettema's strings are point-to-point lines, as the line model is.
2. **Changed:** `three_forearm_extensors_assist_elbow_extension_as_gray_says`. Drop ECRB, keep ECU and ED.
   - Gray's muscle-by-muscle Actions (p. 456) names ECU ("by its continued action it extends the elbow-joint") and extensor digitorum ("and finally the elbow"). It gives ECRB no elbow action.
   - Correct the page: p. 323 is the elbow joint's grouped sentence, and p. 456 is the muscles' Actions.
   - This replaces an unlike comparison with test 1. It does not loosen a measured check: Gray's statement was never about ECRB.
3. **New, printed comparison (no assertion):** `ecrb_sarcomere_change_with_elbow_beside_lieber_1997`.
   - Rigid tendon, forearm pronated (+60°), wrist neutral.
   - Print the model's ECRB sarcomere change from straight at 30, 60 and 95° (fibre change over the model's optimal fibre at 2.7 µm, cosine of pennation).
   - Print beside it Lieber's group means (section 2.2) and pooled positions.
   - Not asserted: tennis-elbow patients, unchecked wrist, pooled shifted groups, no spreads printed. If the per-patient data are obtained (data request), turn it into a band test on the patients' mean and SD.
4. **Next, not this lane:** an ECU line test against Ettema (1.3–15.9 mm flexion at 60–110°), as test 1, before ECU's origin is judged.

### 4.3 Checks that move, for the confirming run

- **Holzbaur's wrist extension (stage 4b: 0.43 of measured, judged that the base's pass was a fault pass).**
  - That judgement rested on "Lieber measured lengthening 3.34 → 3.81 µm through 90°", which is a misreading.
  - Lieber does argue against the base's large flexion levers (about −0.5 µm net shortening; section 2.3). So the old pass was still not like for like, but for a different reason (judged).
  - With the proximal point, ECRB shortens about 5 mm from straight to 90°.
  - Re-run the check and report it as it falls, with this reasoning instead of the old one.
- **Holzbaur's elbow extension (0.81) and the relaxed rest (51.2°).**
  - Elbow round E1 put about a quarter of the rest's change and +0.6 N·m of extension (ECRB, ECU, ED together) on ECRB now extending.
  - Both will move towards their pre-4b values for ECRB's part. Re-measure; do not re-pin before the run.
- **The muscle chapter and disagreements page** quote the Lieber misreading and Gray. Book-pass items are in `book-pass-numbers.md` "R50a".

## 5. Owner question

**None on sign.** Like for like, every direct measurement flexes, and no source shows ECRB extending the elbow.

The lead's judgement, flagged:

- the proximal footprint point as the line's effective origin;
- whether a near-zero net excursion (Lieber's patients' mean) should count against it. It sits about 0.2 µm on the shortening side, roughly two to three standard errors of the patients' mean as estimated from Fig. 2 (judged).

## Sources

**Used, already registered:**
- `ettema1998`, `lieber1997acta` (both re-read in full here, with figures), `gray1918` (full text, pp. 323, 455–456 re-read here);
- `bernholt2020`, `seo2018`, `shirato2017`, `an1981`, `amis1979`, `ramsay2009`, `holzbaur2005`, `murray1995`, `murray2000`, `murray2002`;
- `ljung1999`, `lieber1994`, `cromie2013`, `loren1995`, `cohen2008`, `nimura2014`, `bunata2007`, `veeger1997`, `pigeon1996`, `gonzalez1997`.

**New, in `reference/sources/r50a.toml`:**

| Id | Read | Used for |
|---|---|---|
| `gonzalez1996` | full (NASA CR-196160 preprint, helper) | its elbow model has no ECRB |
| `rankin2012` | full (helper) | MoBL's ECRB elbow lever is a fitted model output |
| `lemay1996` | abstract | a model lead; ECRB's elbow crossing not confirmed |
| `friden1994` | abstract | ECRB sarcomeres against the wrist only; no elbow data |
