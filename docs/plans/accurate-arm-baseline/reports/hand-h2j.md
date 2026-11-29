# Hand round H2j: the thumb levers' own line, the CT table's sex weights, the thumb MCP's sideways axis, the CMC's flexion shortfall

Lane H, round H2j, 2026-11-29. Base: `feature/accurate-arm-baseline` at `7a2f491c` (H2i merged), fast-forwarded; the base had no newer commit at the end. Inputs: `hand-h2i.md`, `hand-h2h.md` and `hand-h2g.md` (read in full), `tools/research/h2h/h2h_cmc_levers.py`, `tools/research/hand2/digit_joints.py`, and one research helper's reading of the thumb MCP axis literature (section 3).

**Labels.** *Measured*: printed by this round's runs (`cargo test --profile measure -p biomech_arm --test hand_h2 --test hand_h2_grip -- --nocapture`), or by the stated script. *Derived*: computed from sourced values plus a stated assumption. *Judgement*: no source gives it. **Timing:** the CPU limit was 45 W; no wall time is compared.

**Terms.** **CMC**: the thumb's carpometacarpal (trapeziometacarpal) joint. **MCP**: the thumb's knuckle (metacarpophalangeal joint). **FE / AA**: flexion–extension and abduction–adduction. **F**: in H2h's lever transform, the unit direction of a muscle's pull across the CMC; a lever about an axis through p along u is u · (m + (c − p) × F), so F matters wherever an axis misses the centre c.

## Summary

| Task | Outcome |
|---|---|
| 1. `--own-line` as the default | **Adopted, with the explanation the lead asked for.** H2h's transform now takes F for the thenar heads and FPL from the muscle's own origin on the model's hand. The levers changed by at most 5.1 mm and were rebuilt to a fixed point. **T-M1 as written broke:** FPL's sign (abduction −0.51 mm against Smutz's +0.2) and, behind it, opponens and APB flexion at +2.35 and +2.16 SD. **Why:** T-M1 is the transform run backwards, and it still used the old line for F. Run backwards with the old line, the new levers cannot give Smutz's numbers back. Inverted with the same line, T-M1 passes and every muscle returns to Smutz within 0.01 mm. So the break was an inconsistency between the test and the transform, not a measured miss. T-M1 now takes the same line (`MEASURED_LINE` in `hand_h2.rs`). |
| 1. The thumb tests, before → own line | Pinches with the CMC free: 0.96 / 0.74 / 0.69 → 0.92 / 1.33 / 0.69 kg (all fail). Without restraint: 0.54 / 1.10 / 0.69 → 0.54 / 0.45 / 0.00 kg. CMC flexion capacity in the tip pinch: +2.97 → +3.69 N·m (asked +4.96). T-P3: 3 → 2 of 10 cells within 1 SD. T-P4: −1.45 → −1.49 SD. T-P5: −1.58 → −1.47 SD. `valerio2024` unchanged. Mixed, all within the tests' noise except the CMC's flexion, which gained a quarter. |
| 2. The CT digit table (`digit_joints.py`) | **The sexes are now weighted equally**: P2 (M) 0.5, P1 and P3 (F) 0.25 each; before, it was the plain mean of 2 F and 1 M. Each hand's sex and age stay in the table, and the weights are recorded in it. The mean moved by at most 1.0 mm and 2.3°, and the CT-to-atlas scale went from 1.0685 to 1.0745. Rebuilt: arm.json (its `hand` key only); H2g's thenar map checked (0 differences); H2h's levers re-derived to a fixed point (2 rounds). |
| 2. The thumb tests, own line → sex weights | Free pinches 0.92 / 1.33 / 0.69 → **0.54 / 0.51 / 0.72 kg**. T-P3 2 of 10. T-P4 9,728 N² (−1.41 SD). T-P5 4,337 N² (−1.42 SD). `valerio2024` +2.7 to +10.3 SD. T-M1 passes. T-F2 is the same to 0.4 N. The free palmar pinch's 1.33 kg came with the CMC abducted −30.7° from the posture (−3.07 of Cooney's SD), so it was not a valid pinch. The free pinches move by tenths of a kilogram with sub-millimetre geometry changes (section 4). |
| 3. The thumb MCP's sideways axis | **A measured axis exists but cannot be laid yet.** `hollister1995` (cadaver axis finder): the AA axis is "related to the proximal phalanx passing between the sesamoids", and "Neither axis is perpendicular to the phalanges". Its numbers survive only second-hand: `santos2006dh` Table I gives α 80 (9)°, β 74 (8)°, t/T 0.45 (0.08), l/L 0.83 (0.13), and `bullock2012assumptions` gives 84.8 (12.2)° between the two axes. The 2-D projections in which α and β are measured, and the ends from which the fractions are measured, are defined only in Hollister's closed full text. No in-vivo or CT measurement of this axis was found. **Not laid; a data request.** Derived bound: an axis tilted and offset by the measured amounts would change the tip pinch's sideways demand (3.08 N·m) by at most about 30%; the shortfall is 3.8×. So the axis is not what holds the pinch back. |
| 4. CMC flexion short (now 1.2–1.4×) | **Most likely measured cause: the adductor pollicis's lever about Crisco's flexion axis.** Crisco's FE axis lies 80% along Smutz's abduction direction (u_FE · e_A = 0.80). So the adductor's CMC flexion about it is set mostly by Smutz's adductor abduction lever, −18.8 (SD 15.4) mm, n 7; one SD moves it by 12.3 mm. The transform gives the adductor +2.1 / +3.2 mm (oblique / transverse). The donor's measured straight line (`mirakhorlo2016data`, n 1) gives +13.9 / +15.9 mm. At the adductor's 4.0 cm² that difference would be about +2.8 N·m, more than the 0.8–1.8 N·m shortfall. Not fixed; Smutz's per-specimen values are a data request. |
| Added (lead, from passive round M2) | **The grasp extensors' full-turn wrap, fixed** (section 6). The builder centred each knuckle pulley's turn window on the hand's and fingers' lines (about 180° at the open hand). The wrap measures the turn between the tendon's own end points, only 41–68° for the extensors, so at grasp 0–4° extensor digitorum (and indicis at 0–0.2°) wound a full turn more (+46 mm). The window is now centred on the end points' own turns; only `least_turn` moves in arm.json. The new continuity test failed before (a 46.46 mm jump) and passes. **Tenodesis now passes** (resting grasp 0.0 → 85.0° from wrist 60° flexed to 60° extended). The real elbow's grasped curl changed only its adaptive step count (2,215 → 2,200), which was re-pinned. |
| Default | **H1 stays the default.** No H1 number moved, and no test was loosened. |

## 1. The force line in H2h's transform

### 1.1 What changed

- **The script** (`tools/research/h2h/h2h_cmc_levers.py`): `OWN_LINE` is now true. The thenar heads and FPL take F from the metacarpal point to the path's first point:
  - for the thenar heads, that point is the muscle's own origin on the hand, `mirakhorlo2016data`'s origin mapped by the hand's bones;
  - for FPL, it is its carpal via point.
- **Unchanged:**
  - the axial lever r_L still comes from H2g's laid segment, which was built for it;
  - EPL, EPB and APL keep their paths' segments.
- **The old line** is kept as `--laid-line`, for comparison only.

The levers, about the model's Crisco FE / AA axes at the CMC's zero (mm; the CT table before task 2):

| Muscle | Smutz F / A | Laid line (H2i) | **Own line (H2j)** |
|---|---|---|---|
| FPL | +14.30 / +0.20 | +5.93 / −6.73 | **+7.05 / −8.98** |
| AdP oblique | +32.00 / −18.80 | −1.69 / −28.13 | **+0.82 / −31.46** |
| AdP transverse | +32.00 / −18.80 | −1.24 / −25.37 | **+1.93 / −29.48** |
| OP | +12.90 / +4.80 | +9.80 / +1.45 | **+12.87 / −3.65** |
| APB | +3.93 / +16.50 | +15.56 / +14.84 | **+17.86 / +11.09** |
| FPB superficial | +13.50 / +10.50 | +16.32 / +8.52 | **+18.99 / +4.40** |
| FPB deep | +13.50 / +10.50 | +15.12 / +5.87 | **+17.52 / +2.29** |
| EPL, EPB, APL | | | unchanged (−13.17 / −5.75, −3.50 / +5.97, +2.30 / +8.54) |

The build reached its fixed point in one round.

### 1.2 T-M1, and why it broke

T-M1 (`moment_arms_by_excursion_lie_within_the_measured_spread`) projects the built model's levers back onto Smutz's orthogonal axes and compares them with Smutz within 2 SD, with his signs. That projection is the transform's inverse, and it needs the same F.

| Levers / F in T-M1's projection | Outcome (computed by a scratch script, then measured) |
|---|---|
| Laid / laid (H2i) | passes, every muscle on Smutz to 0.01 mm |
| Own / laid (**the test unchanged**) | **fails**: FPL abduction −0.51 mm (sign against Smutz's +0.2); OP flexion +21.98 (+2.35 SD); APB flexion +10.64 (+2.16 SD); the rest within 1 SD. Measured: the test panics at FPL's sign. |
| Laid / own | would fail: OP +3.82 (−2.35 SD), APB −2.78 (sign) |
| **Own / own (H2j)** | **passes**, every muscle on Smutz to 0.01 mm |

**Reading.** The failure is symmetric: whichever line the forward transform uses, inverting with the other misses by the same amount. So it measures nothing about the muscles. It is the size of the difference between the two lines' offset terms, (c − p) × (F_own − F_laid). With F matched, T-M1 is again what it was in H2h and H2i: a check that the built model carries Smutz's levers through this transform, by construction. This changes how the test is computed to match the transform; the measured target and its window are unchanged, so nothing was loosened.

**Why the own line.** The laid segment's proximal point is the donor's origin seen from the donor's metacarpal. Because the donor's CMC posture differed from the model's, it lies 51–79° round the long axis from the muscle's own origin (H2i section 3). The own line is the muscle's pull in the model's own hand. That is the lead's reason, and the numbers here do not contradict it.

**Under the owner's rule that a pass resting on a modelling fault is not a pass** (2026-11-29): with the laid line T-M1 passed by construction on a line in the donor's posture, not the model's. The own line removes that fault, and T-M1 still passes, by the same construction. T-M1 is therefore a check of the transform's bookkeeping, not an independent test of the levers. The honest misses are the thumb-strength tests in 1.3 and 2.

### 1.3 The thumb tests, before and after (measured)

"Before" is the base at `7a2f491c` run this round (H2i's final numbers to the digit). "Own line" is commit `31b790be`.

| Test | Measured | Before | Own line | Verdict |
|---|---|---|---|---|
| T-M1 | Smutz within 2 SD | passes | passes (after 1.2) | pass |
| Thenar pronation, CMC axes, conjunct rotation | | pass | pass, unchanged | pass |
| Tip pinch, CMC free | 5.80 (2.16) kg | 0.96 kg (−2.24 SD) | 0.92 kg (−2.27) | fail |
| Palmar pinch, CMC free | 7.50 (2.29) kg | 0.74 (−2.95) | 1.33 (−2.69), the CMC abducted −30.7° (−3.07 SD of Cooney) | fail |
| Key pinch, CMC free | 8.45 (2.35) kg | 0.69 (−3.30) | 0.69 (−3.30) | fail |
| Pinches, no restraint | | 0.54 / 1.10 / 0.69 kg | 0.54 / 0.45 / 0.00 | reported |
| CMC flexion the muscles can give: tip / palmar / key (asked) | | +2.97 / +3.06 / +3.26 N·m (+4.96 / +6.04 / +5.16) | **+3.69 / +3.82 / +4.07** | printed |
| MCP abduction they can give, tip (asked +3.10) | | +0.85 N·m | +0.83 | printed |
| T-P3 cells within 1 SD | 10 | 3 | 2 (key distal, key medial) | fail |
| T-P4 area | 20,628 (7,747) N² | 9,392 (−1.45 SD) | 9,048 (−1.49) | fail |
| T-P5 area after the block | 10,700 (4,474) N² | 3,638 (−1.58), 38.7 % kept | 4,139 (−1.47), 45.7 % (paper 51.9) | fail |
| `valerio2024` | 0.10–0.24 rad | +2.71 to +10.44 SD | unchanged | fail |
| `li2003thumbmotor` IP, CMC free: F / E / Ab / Ad | 104.8 / 26.0 / 59.9 / 48.4 N | 17.4 / 18.8 / 34.8 / 12.5 | 14.4 / 18.0 / 30.2 / 11.3 | reported |
| T-F2 (the index) | | palmar +2.3, medial −2.7, dorsal −2.3 SD | unchanged | fail |

## 2. The CT digit table and the sex rule

- **Changed:** `tools/research/hand2/digit_joints.py`:
  - `sex_weights` gives each hand 1 / (2 n_sex), the same rule as `h2i_cmc_axes.py`;
  - `mean_of` and `mean_axis` take the weights, and a direction is the normalised weighted mean of the unit vectors.
- **The table** (`models/ct/andreassen2026/digit_joints_h2.json`):
  - its `default` text now states the rule;
  - a new `weights` entry records the weights;
  - `participants` keeps each hand's sex, age, side and method, as before.
- **What moved in the mean** (measured, old against new):
  - largest point shifts: the saddle's FE point 1.02 mm, the index metacarpal 0.64 mm, the thumb's links 0.29–0.45 mm;
  - largest turns: the saddle's axes and the trapezial frame 1.7–2.3°, the thumb MCP axis 0.6°, the IP axis 1.4°;
  - bone volumes: within 3.4%;
  - the third metacarpal shortened from 57.8 to 57.5 mm, so the CT scale rose from 1.0685 to 1.0745.
- **The chain rebuilt:**
  1. arm.json, of which only the `hand` key changed;
  2. `build-report.md`;
  3. `h2g_thenar_map.py --check`: 0 differences;
  4. `h2h_cmc_levers.py --write`, iterated: 18 differences → 3 → 0.
- **Not affected:** `thumb_cmc_on_atlas_trapezium.json` (H2i) already weighted the sexes equally and does not read this mean.
- **A detail found:** the `in_second` block's `aa_axis_at_neutral` and `aa_point_at_neutral` end in "neutral", not "axis", so the mean averages that direction without renormalising it. This is unchanged, and harmless: since H2i the builder takes that axis from the trapezium table and uses the `in_second` block only for its build note.

| Test | Own line | **Own line + sex weights (final)** |
|---|---|---|
| Joint centres = the CT mean after scaling | passes | passes (links now 46.06, 24.56 mm for the index) |
| T-M1 | passes | passes |
| Tip / palmar / key, CMC free | 0.92 / 1.33 / 0.69 kg | **0.54 (−2.44 SD) / 0.51 (−3.05) / 0.72 (−3.29)** |
| CMC deflection, palmar | flexion −2.9°, abduction −30.7° | flexion −22.9° (−1.76 SD), abduction +19.5° (+1.95) |
| No restraint | 0.54 / 0.45 / 0.00 | 0.53 / 0.42 / 0.00 |
| CMC flexion given: tip / palmar / key (asked) | +3.69 / +3.82 / +4.07 | **+3.98 / +4.12 / +4.40** (+4.92 / +5.89 / +5.16): **1.24 / 1.43 / 1.17× short** |
| MCP abduction given (asked) | +0.83 (+3.10) | +0.80 (+3.08): 3.8× short; palmar 3.6×, key 2.5× |
| T-P3 cells within 1 SD | 2 | 2 (key distal −0.55, key medial −0.56) |
| T-P4 | 9,048 (−1.49) | **9,728 (−1.41)**; flexion 67.6, abduction 71.5, extension 65.4, adduction 34.8 N |
| T-P5 | 4,139 (−1.47) | **4,337 (−1.42)**, 44.6 % kept |
| `valerio2024` F / Ab / Ad / E | 0.393 / 0.444 / 0.642 / 0.466 rad | 0.391 / 0.440 / 0.637 / 0.463 (+9.70, +2.67, +10.34, +3.72 SD) |
| IP report F / E / Ab / Ad | 14.4 / 18.0 / 30.2 / 11.3 N | 15.3 / 18.2 / 29.8 / 11.3 |
| T-F2 | palmar 37.3, medial 2.2, dorsal 4.1 N | 37.7, 2.2, 4.1 N (unchanged to 0.4 N) |
| Index abduction | 21.8 N (−0.36 SD), passes | 21.7 N (−0.37 SD), passes |

**T-P3 by cell, final** (N, CMC free; SD distance):

| Posture | Dorsal | Palmar | Distal | Medial | Lateral |
|---|---|---|---|---|---|
| Key | 15.3 (+1.96) | 17.9 (−1.67) | **49.5 (−0.55)** | **17.0 (−0.56)** | 11.6 (−1.64) |
| Opposition | 15.3 (+1.40) | 19.0 (−1.06) | 21.7 (−1.01) | 10.5 (−1.48) | 11.3 (−1.18) |

## 3. The thumb MCP's sideways axis

### 3.1 What has been measured (helper, checked where marked)

| Source | Read | Subjects, method | What it gives |
|---|---|---|---|
| `hollister1995` | abstract (Europe PMC); full text closed | cadaver thumbs, mechanical axis finder; n, sex and age not in the abstract | "The metacarpophalangeal joint has 2 fixed axes: a fixed flexion-extension axis just distal and volar to the epicondyles, and an abduction-adduction axis related to the proximal phalanx passing between the sesamoids. Neither axis is perpendicular to the phalanges." |
| `santos2006dh` | full (author copy); Table I re-read by H2j from the page | a Monte Carlo study (3550 simulated thumbs), sampling Hollister's means ± SD; its own bone sizes from 11 cadaver thumbs (7 F, 2 M donors, 79 (6.5) y) | Hollister's MCP AA: α 80.0 (9.0)°, β 74.0 (8.0)°, t/T 0.45 (0.08), l/L 0.83 (0.13); MCP FE: α 101.0 (6.0)°, t/T 0.57 (0.17), l/L 0.87 (0.05). The angles are "the reported 2-D anatomical projections", not defined in this paper. It places both axes in the metacarpal head (its own choice), while noting that the AA axis was described as moving with the proximal phalanx. Its derived (not measured) distance between the axes is about 0–12 mm. |
| `bullock2012assumptions` | full (author copy, helper) | a review | "The angle between the abduction-adduction axis and flexion-extension axis is reported as 84.8 ± 12.2°", and the axes lie at 87 (5)% and 83 (13)% of the metacarpal's length (both from Hollister) |
| `giurintano1995` | abstract | Hollister's five-link model | "The axes of the hinges are not orthogonal to one another, in the long axis of the bones or to the anatomic planes"; its parameter table is closed |
| `valerocuevas2003` | full (helper) | 7 in vivo (5 F, 2 M) | assumes intersecting, perpendicular MCP axes (the model's present assumption) and concludes that such a description gives unrealistic forces |
| `stillfried2014mri` | full text (helper), figures not viewed | 1 living hand (F, 29 y), 50 MRI postures | fits the MCP as a universal joint (intersecting axes); no axis angles in the text |
| `sircar2024` | abstract (helper) | 28 cadaver thumbs, radiographs | the flexion axis only (29–40% of height, 86–96% of length) |

No in-vivo, CT or 4-D CT measurement of the thumb MCP's sideways axis was found. The helper searched Chang and Pollard, Cheze, Cerveri, Kuo, Crisco and Halilaj, and the 4-D CT studies of 2016–2024; each covers the CMC, or the MCP's flexion and range only.

### 3.2 Why it is not laid

To lay the axis as H2i laid the CMC's, its direction and place on the bones are needed. The accessible texts give two angles, but not the views they are measured in. They give two fractions, but not the ends they are measured from. Laying it would mean choosing those (judgement), and the result would be a judged axis with measured-looking numbers. The full text of `hollister1995` (or `giurintano1995`'s table) settles it: data requests added in `data-requests.md` section 1.H2j. What is measured and not in doubt is recorded in the registry and the book: the axis rides on the proximal phalanx, it is about 85 (12)° to the flexion axis, and the two axes do not intersect.

### 3.3 Would it matter? (derived bound)

- **Why only the load's moment changes.** The muscles' MCP abduction levers are pulleys prescribed about the joint's axis (`valerocuevas2003`'s values; T-M1). Moving the axis therefore changes only the load's moment about it, not the muscles' capacity.
- **What the tip pinch asks** (at its norm's 56.9 N, measured):
  - +3.08 N·m about the sideways axis;
  - +0.25 N·m about the flexion axis.
- **The axial component**, along the phalanx, is not printed. The pad lies within about 10 mm of the phalanx's line, so it is at most about 0.57 N·m (judgement on the 10 mm).
- **Tilt.** Tilting the axis by up to 16° (90 − 74, Santos's β) changes the demand by at most 3.08 (1 − cos 16°) + (0.57 + 0.25) sin 16° ≈ 0.35 N·m.
- **Offset.** Offsetting it by 4 mm (Santos's derived mean) adds at most 0.004 × 56.9 ≈ 0.23 N·m; 12 mm would add 0.68 N·m.
- **Together:** at most 0.6–1.0 N·m, 20–33% of 3.08 N·m. The muscles give +0.80 against the +3.08 asked, a factor of 3.8.
- **Conclusion:** a measured axis would sharpen the pinch's geometry but cannot close the shortfall. The shortfall lies in the muscles' sideways capacity at the MCP: in the tip pinch's posture the largest abductor, APB, gives +0.50 N·m and the adductor's oblique head −0.71 N·m (measured, H2i's diagnostics).

## 4. The CMC's flexion shortfall: its most likely measured cause

**Where it stands** (final, measured): the muscles give +3.98, +4.12 and +4.40 N·m of CMC flexion where the tip, palmar and key pinches at their norms ask +4.92, +5.89 and +5.16 N·m: 1.24, 1.43 and 1.17× short (H2i: 1.7, 2.0 and 1.6×). The leading contributors in the tip pinch are FPL (+1.10 N·m at its ceiling in this direction), APB (+0.85) and, against flexion, EPL (−0.84).

**The decomposition** (derived; `u` the model's axes at the CMC's zero, `e` Smutz's):
- u_FE · e_F = +0.484
- u_FE · e_A = +0.798
- u_FE · e_L = +0.358

So Crisco's flexion axis lies mostly along Smutz's *abduction* direction. Each muscle's flexion lever about it is mostly its Smutz abduction lever.

| Muscle | Transform FE / AA (mm) | Own straight line FE / AA | FE per SD of Smutz's F / of Smutz's A |
|---|---|---|---|
| AdP oblique | +2.14 / −30.76 | **+13.91** / −11.84 | +5.1 / **+12.3** |
| AdP transverse | +3.24 / −28.78 | **+15.85** / −20.69 | +5.1 / **+12.3** |
| OP | +13.18 / −3.13 | +16.90 / +1.38 | +1.9 / +4.0 |
| APB | +17.67 / +11.53 | +25.71 / +4.34 | +1.5 / +5.5 |
| FPB superficial / deep | +19.19 / +5.06; +17.72 / +2.94 | +27.28 / −3.22; +18.72 / −5.72 | +3.7 / +5.5 |
| FPL | +7.42 / −8.46 | +5.48 / −6.82 | +1.9 / +3.9 |

("Own straight line": the lever of the muscle's straight line from the metacarpal point to its origin, about the model's axes. This is pure geometry from `mirakhorlo2016data`'s one donor, with no pulley.)

**Reading.**
- **The adductor is where the transform and the donor's measured line part.** The adductor is the thumb's largest muscle: 4.0 cm², 235 N at 58.7 N/cm². Its CMC flexion about the model's axis is +2–3 mm through Smutz's numbers and +14–16 mm along the donor's measured line.
- **That gap is larger than the shortfall.** At the adductor's strength, the difference is about +2.8 N·m of flexion, against shortfalls of 0.8–1.8 N·m.
- **It is set by the least certain number.** Through the transform, the adductor's FE lever is set by Smutz's adductor abduction lever, −18.8 mm with an SD of 15.4 mm (n 7). One SD less adduction gives +12.3 mm more flexion, which is what the donor's line gives.
- **So the most likely measured cause is that one value.** It is the adductor pollicis's CMC abduction lever in `smutz1998`, whose spread is as large as its mean, and which dominates the flexion about Crisco's axis because that axis lies 37° from Smutz's abduction axis.
- **Two judgements feed it, and each is smaller:**
  - the transform's centre c: ±5 mm moves the adductor's FE lever by about ±2 mm;
  - the posture at which `valerocuevas2003` tabulates Smutz's means (its key-pinch posture) against the model's CMC zero, where they are laid.
- **What would settle it:**
  - Smutz's per-specimen adductor levers and their posture (a data request);
  - or a measurement of the adductor's excursion about the CMC's own (helical) flexion axis.
- **Not fixed:**
  - choosing a value inside Smutz's SD to pass the pinches would be tuning;
  - switching the CMC levers to the straight lines would discard Smutz's 7 specimens for one donor (H2g's reason to keep the pulleys, which stands: the straight lines' APB and FPB abduction levers fall short of Smutz's).

## 5. Default, curl, other lanes

- **H1 stays the default.** H2 still fails T-F2, the pinches, T-P3, T-P4, T-P5 and `valerio2024`.
- **The H2 curl was not re-run.** It binds on the ring and little fingers' FDS (H2h, H2i). This round moved only the thumb's CMC levers, and the CT mean by under 1 mm. The finger links changed by up to 0.6 mm, so a re-run belongs with the finger lane's next FDS change.
- **The carpus lane:** nothing of carpal seating was touched. The CMC frame (H2i) follows the trapezium's seat as before.

## 6. The lead's added item: the grasp extensors' full-turn wrap (from passive round M2)

**The finding** (`passive-m2.md` section 4.3): at grasp 0°, extensor indicis was 46 mm longer than at 5°. That is one full turn round its 7.4 mm knuckle pulley, and it made the tenodesis test throw.

**The cause** (measured; `crates/arm_builder/src/grasp.rs`):
- **How the wrap picks its turn.** `biomech::wrap` takes a held cylinder's turn from the path's point before it to the point after it, in its sense, within one full turn starting at `least_turn`.
- **How the builder centred that window.** It centred it on the turns the grasp's range gives (mid − π). But it measured those turns from the hand's line to the fingers' line through the tendon's side, which is about 180° at the open hand.
- **What the wrap actually measures.** The turn between the tendon's own end points (its held point on the hand and its end on the fingers) is much smaller for the extensors, whose points lie near the knuckle:

| Tendon | Turn between its end points: grasp 0° / 15.6° (drawn) / 90° | Old window start | New window start |
|---|---|---|---|
| Extensor digitorum | 40.9° / 56.5° / 130.9° | +45° (so 0–4° wound a full turn more) | −90.2° |
| Extensor indicis | 44.8° / 60.4° / 134.8° | +45° (0–0.2°) | −94.1° |
| Extensor digiti minimi | 68.4° / 84.0° / 158.4° | +45° | −66.6° |
| FDS (both parts) | 144.8° / 129.2° / 54.8° | −45° | −80.2° |
| FDP | 149.3° / 133.7° / 59.3° | −45° | −75.7° |

So extensor digitorum fell below its window's start at grasp 0–4°, and extensor indicis at 0–0.2°.

**The fix** (no tuning):
- The builder now centres each knuckle pulley's window on the turn between that tendon's own end points over the grasp's range. This covers the six long tendons and the lumped intrinsic.
- It refuses a range that would turn a tendon a full turn.
- Every tendon's turn now sits 135–180° inside its window, at every grasp angle.
- In arm.json only the seven `least_turn` values changed. No path length at the drawn angle changed, so no slack length moved.

**The regression test** (new, `the_long_finger_tendons_paths_are_continuous_over_the_grasps_range` in `crates/biomech_arm/tests/grasp.rs`):
- It steps each long finger tendon over the grasp's whole range in quarter degrees, at wrist 60°, 30°, 0°, −30° and −60°.
- At every step, the path may change by no more than twice its moment arm times the step, and the moment arm must stay the pulley's to 0.1 mm.
- **Before the fix it failed:** "extensor_digitorum, wrist 60°: the path jumps 46.46 mm between grasp 4.00° and 4.25°".
- **After the fix it passes:** the largest step is 0.054 mm per 0.25° (FDS, 12.4 mm lever).

**Tenodesis, re-run** (`the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest`): **passes** (it failed since passive round M1).

| Wrist (flexion +) | Passive closing moment at 15.8° (N·m) | Resting grasp angle |
|---|---|---|
| 60° | −0.017 | 0.0° |
| 30° | −0.002 | 11.5° |
| 0° | +0.002 | 28.3° |
| −30° | +0.005 | 53.7° |
| −60° | +0.013 | 85.0° |

- **Flags still printed** (`persad2021`'s measured range is l ≤ 1.344), all with the tendon in balance. With the wrist flexed 60° and the fingers closed:
  - extensor indicis l 1.388 (0.11 F0);
  - extensor digitorum 1.372 (0.08 F0);
  - extensor digiti minimi 1.356 (0.06 F0).

  And palmaris longus 1.363 at wrist −80°, grasp 61°, in the grip strength test.
- **M2's survey, wrist 60° flexed:** extensor indicis l at grasp 0° / 5° / 15.8° / 90° is now 1.218 / 1.229 / 1.253 / 1.415. Before, 2.005 at 0°.
- **What the test checks.** It asserts the tenodesis direction and order only (monotone in the wrist angle). Its numbers are not compared with a measurement: `knutson2000` (abstract) gives the direction, and its curves are a data request (R43a).

**The book:**
- `arm/grasp.md`, `joints/passive-elbow.md` and `accuracy/disagreements.md` now say the tenodesis test passes and why it failed.
- The failure counts in `disagreements.md` are left for the book pass, since M2's own additions are not yet counted there either.

## 7. Checks

**Merges:** the base was merged after the hand work (`144a4b51`: passive round M2 and carpus round 6). The ledger conflict was append-only, and both sides were kept. The hand tests re-run after the merge gave the same numbers as section 2. The base was merged once more at the end (`928aeb40`: book lane W7, chapters only). Its conflicts in `arm/thumb.md`, `arm/grasp.md`, `joints/passive-elbow.md`, `accuracy/disagreements.md` and the ledger were resolved by keeping W7's text with this round's numbers and the tenodesis fix; `disagreements.md`'s counts now read 28 failures, 27 against measurement. `sources.py check` (2,471), the book and labcheck (112, 0 failed) were re-run after it; nothing a test reads changed.

**Hand tests** (measure profile, final):
- `hand_h2`: 11 passed, 1 failed: T-F2, with unchanged numbers.
- `hand_h2_grip`: 6 passed, 5 failed: the pinches, T-P3, T-P4, T-P5 and `valerio2024`. These are the same five as before the round. All are measured misses, and none was loosened.
- `grasp`: 9 passed, 1 failed, 1 ignored.
  - The new continuity test passes.
  - Tenodesis passes.
  - The failure is the base's `a_held_weight_needs_a_squeeze_the_finger_flexors_make`.

**Workspace tests** (`cargo test --workspace --profile measure --no-fail-fast`):
- **Before the base merge:** 1,484 passed, 24 failed, 124 ignored. That is H2i's list exactly: the hand's 6, which failed before too, and the base's 18.
- **After the merge and the wrap fix:** 1,490 passed, 29 failed, 125 ignored. Against H2i's 24:
  - **gone:** tenodesis, fixed here;
  - **new from the base, 5:**
    - passive round M2's two `pinter2010` shape tests;
    - carpus round 6's three measured misses: `pisiform_turns_compared_with_moojen_2001_in_living_wrists`, `the_pisohamate_span_keeps_its_length_as_in_the_brown_database` and `fcu_deviation_lever_changes_sign_where_loren_1996_measured`;
  - **new from this round, 1:** `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up`.
    - Its pinned adaptive step count went from 2,215 to 2,200. Every other quoted number matched to its digits.
    - Isolated by swapping arm.json keys: with the base's `grasp` key it gives 2,215, with this round's 2,200, so the cause is the windows' rounding.
    - Re-pinned with a comment, and the chapter table updated (`joints/real-elbow.md`). It now passes.
- **So the final count is 28 failures.** None is new from this round, and none was loosened.
- **The 28:**
  - the hand's 6 (T-F2 and the five thumb tests);
  - the held-weight squeeze;
  - wrist strength ×3;
  - carpus round 5's 3 and round 6's 3;
  - ECU's deviation arm;
  - fibre lengths ×2;
  - Frey-Law;
  - Pinter ×2;
  - grip with the wrist bent;
  - the CT windows ×2;
  - the ulnar strains ×2;
  - `every_lab_renders_as_a_whole_window` (headless; environmental).

**Other checks:**
- `cargo clippy --profile measure -p arm_builder -p biomech_arm --all-targets -- -D warnings`: clean, before and after the wrap fix.
- rustfmt on the changed Rust files.
- `arm_builder --check`: passes (exit 0), before and after the merge and the wrap fix.
- `arm_builder --volume --check`: not run; nothing the volume reads changed.
- Data checks: `h2h_cmc_levers.py --check` and `h2g_thenar_map.py --check` give 0 differences; `h2i_cmc_axes.py --check` and `digit_joints.py` match.
- `python3 tools/book/sources.py check`: 2,471 sources ok (after the merge).
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed, before and after the merge.
- Proofs: not touched.

**Build:** the measure profile only.

## Sources

**New** (`reference/sources/hand-h2j.toml`):
- `santos2006dh`;
- `giurintano1995`;
- `bullock2012assumptions`;
- `stillfried2014mri`.

**Updated:** `hollister1995`, with the abstract's MCP sentence and the second-hand numbers.

**Used, already registered:**
- `smutz1998`, `valerocuevas2003`, `crisco2015`, `halilaj2013`;
- `mirakhorlo2016data`, `andreassen2026data`, `kalshoven2024`, `valerio2024`;
- `li2004block`, `li2003thumbmotor`, `cooney1981`, `massywestropp2023`, `sircar2024`, `hollister1992`.

**Helper.** One research helper read the MCP axis literature. Its downloads stayed in its scratch directory and nothing of them is committed. Table I of `santos2006dh` was re-read by H2j from the page image.
