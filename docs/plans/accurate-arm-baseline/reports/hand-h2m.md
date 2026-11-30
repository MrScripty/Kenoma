# Hand round H2m: the bent-wrist grip, like for like; what gives way in the thumb's pinches

Lane H, round H2m, 2026-11-29. Base: `feature/accurate-arm-baseline` at `0620e5af` (H2l merged), fast-forwarded. Inputs: `hand-h2l.md`, `hand-h2k.md`, `hand-h2j.md` and `quotes-q1.md`, read in full, and the roadmap. One research helper read the grip and thumb-restraint literature (section 1.2 and 2.3). H2m re-read two of its sources itself: `mogk2003`'s methods and Table 2, and `kalshoven2024`'s supplement tables. Nothing the helper downloaded is committed.

**Labels.** *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, the scripts named). *Derived*: computed from measured numbers by a stated rule. *Judged*: no source gives it. **Timing:** the CPU limit was 45 W throughout. No solver cost or wall time is compared.

**Terms.**
- The **lab's grip** is the grasp laboratory's curve: the largest closing moment at the lumped knuckle over the squeeze's lever, with the wrist's own balance left out. That is as if a splint held the wrist.
- The **held-wrist grip** is the same with the muscles' moments about wrist flexion and deviation balanced, so the wrist is held by the muscles alone. That is how a person holds a dynamometer, whose squeeze is internal to the hand.
- A **collapse motion** is a virtual motion of the pinch's ten balanced coordinates along which no muscle with any capacity lengthens, while the pinch's push does positive work. It is a Farkas certificate. If one exists, no muscle can resist that motion, so no pinch can be held whatever the activations.

## Summary

| Task | Outcome |
|---|---|
| 1. Which muscles make the grip's loss | **Traced (measured).** From 80° of extension to 40° of flexion, the lab's grip falls 405.8 → 331.6 N (74.2 N). FDP gives 33.5 N of that, FDS (humero-ulnar) 31.1 N and FDS (radial) 8.9 N: their fibres shorten from 0.98–1.03 to 0.72–0.78 of optimal. The finger extensors' resting pull gives 0.7 N. The lumped interossei do not cross the wrist and give 68.6 N at every angle. The wrist's balance is left out. |
| 1. Why M1 moved it 20 → 18 % | **The passive curve alone, on both ends** (measured, pre-M1 arm.json against now). No finger muscle's slack length changed. The curve M1 replaced gave the flexors 0.15 N·m of passive pull at 80° of extension (+5.9 N), and the stretched extensors 0.19 N·m more resistance at 40° of flexion (−5.6 N). `persad2021`'s curve gives neither. H2l's A2 hold changed only H2's paths, not H1's. |
| 1. Like for like? | **No. The target was a misreading** (helper; `mcfarland2023` re-read by the helper in full). McFarland's "~27 %" is O'Driscoll's wrist at **15° of extension** against the self-selected 35°. O'Driscoll tested no flexed wrist (`odriscoll1992grip`, abstract), and the 402.1 N are men's and women's together, not men's. **Replaced by like-for-like tests** (no window loosened; both fail): the lab's braced curve against `bhardwaj2011`, splinted, 46.3 % lost at 30° (model 6.2 %); a new held-wrist test against `mogk2003`, 43.6 % lost at 45° with the sexes weighted equally (model 13.4 %). Living hands lose about three times more than the model. No measured anatomy explains the rest yet (section 1.4). |
| 2. Which balance gives way without the CMC's restraint | **Traced (derived, `tools/research/h2m/pinch_collapse.py`).** No activation limit binds. There is a collapse motion in every failing pinch: the CMC flexes (+0.42 to +0.66) while the thumb's MCP adducts (−1) and extends (−0.19 to −0.62). Along it APB, FPB deep, FPL, EPL, APL and every index muscle keep their length, and OP, both adductor heads, EPB and FPB superficial shorten. The only MCP abductors (APB 10.4 mm, FPB 8.5 mm) flex the CMC about twice as much (18.0, 19.4 mm). The CMC's extensors (EPL −12.4, EPB −1.6 mm) adduct or extend the MCP. Unbalancing CMC flexion or MCP abduction alone gives the pinch back (4.6 / 9.0 / 7.0 N on H2l's model). |
| 2. What the restraint is doing | **Every pinch rests on the CMC's flexion stop.** The posture search ends at the end of the CMC's flexion range in all three pinches: 31.95° on H2l's halved ranges (key 30.2°), 35.47° now. There the cadaver law pushes back about 1 N·m. With every muscle unbounded the restraint would still have to carry 0.011–0.037 N·m per newton of pinch: 2.1 N·m for a tip pinch of the norm's 56.9 N, against the 1 N·m `kalshoven2024` turned its joints to. Living pinches sit inside the range (`cooney1981`: tip 28 (13)°). So the model's pinches lean on a stop that living pinches do not reach: a posture fault, not a pass. |
| 2. Does the evidence support the restraint? | **The ends, yes; the use, no.** `kalshoven2024` (10 cadavers, 5 M, 5 F) measures 1 N·m at each direction's end, but only one specimen's toe region is drawn (about 0.003 N·m/° over the first 15°). The model's 0.3 N·m walls and its linear inner part are judged. In vivo (`valerio2024`, 8 adults, 4 M, 4 F) the joint is 3 to 13 SD stiffer than the model near neutral. The only in-vivo passive moment–angle study (`domalain2010thumb`, 9 subjects) is abstract-only, and says passive moment can exceed 60 % of the net moment in a pulp pinch. Data request. |
| 2. Anatomy fixed | **The CMC's range and stiffness in each direction, measured** (`kalshoven2024` supplement, Appendix Tables 1 and 2, sexes weighted equally). Flexion 35.47° at 0.115 N·m/°, extension 32.45° at 0.105, abduction 28.74° at 0.13, adduction 43.16° at 0.14. These replace the halved totals (±31.95°, ±33.65°, 0.125, a judged split). Pinches 0.47 / 0.48 / 0.71 → **0.57 / 0.85 / 0.71 kg**; the palmar one holds only with the CMC's abduction yielding 31.7° (3.2 Cooney SD). Unrestrained 0 / 0 / 0 → 0.15 / 0 / 0 kg. T-P4 −1.70 → −1.65 SD, T-P5 −1.69 → −1.68 SD, T-P3 1 of 10, `valerio2024` +3.0 to +13.3 SD. All still fail; none loosened. |
| 2. The MCP sideways axis, and T-F2 | **The MCP's sideways balance is half the collapse.** Its adduction is the collapse motion's largest component. The tip pinch asks +3.03 N·m there, and the muscles give +0.61 (5.0×; H2l 4.3×). H2j's bound still holds: a measured axis would change the demand by at most a third. **New (measured):** in the pinch postures FPB's fibres sit at 0.22–0.64 of optimal (capacity 0.2–16 of 26–33 N) and APB's at 0.67–0.76. That comes from the chosen middle-of-range rule. At optimal length the sideways capacity would be about 1.2 N·m, still 2.5× short. **The index:** once the CMC stop holds, the pinch is capped by the index's extensors at their ceilings (ED index 31–33 N, EI 34 N; tip and key), which is T-F2's shortfall. |
| Default | **H1 stays the default.** arm.json's `hand` key is the only model change. Nothing H1 computes moved. |

## 1. The grip with the wrist bent

### 1.1 Per-muscle contributions (measured, scratch diagnostic on the lab's own `strength`)

Lab's posture (elbow 90°, grasp at the handle's closure, activation 0.96, tendons in balance). Squeeze lever 33.87 mm. Moments about the grasp coordinate, N·m (grip N = moment / lever):

| Muscle | Lever (mm) | 80° ext.: fibres, moment | 0°: fibres, moment | 40° flex.: fibres, moment | Change −80 → +40 (grip N) |
|---|---|---|---|---|---|
| FDP | +11.5 | 0.983, +6.097 | 0.849, +5.414 | 0.779, +4.961 | **−33.5** |
| FDS (humero-ulnar) | +12.4 | 0.987, +3.951 | 0.812, +3.354 | 0.723, +2.897 | **−31.1** |
| FDS (radial) | +12.4 | 1.027, +1.394 | 0.848, +1.232 | 0.757, +1.093 | **−8.9** |
| Interossei (lumped) | +6.6 | 0.894, +2.323 | same | same | 0 |
| ED, EDM, EI (at rest) | −7.4 | 0.92 / 1.02 / 0.84 (rest), −0.021 | 1.17 / 1.20 / 1.14, −0.023 | 1.28 / 1.28 / 1.28, −0.045 | **−0.7** |
| **Grip** | | **405.8 N** | **363.2 N** | **331.6 N** | **−74.2** |

**Before M1** (`git show 25eee8250^1:models/arm/arm.json`, the same diagnostic): 411.7 → 327.8 N (20.4 %). At 80° of extension the old curve gave FDS, FDS radial and FDP 5.6, 2.6 and 9.0 N of passive fibre force at l ≈ 0.98–1.03 (+0.15 N·m). At 40° of flexion the extensors' resting pull was 22.5, 5.4 and 3.9 N (−0.235 N·m; now −0.045). Both terms vanish on `persad2021`'s curve, which gives almost no force below l ≈ 1.2. The finger muscles' slack lengths are identical in both files.

**Not the cause:** H2l's A2 hold (H2 paths only; H1's lumped grasp has fixed pulleys of 12.4 / 11.5 mm), and FDS/FDP's knuckle levers (constant).

### 1.2 What was measured (helper; `mogk2003` and the McFarland quote re-read)

| Source | Read | Subjects (sex) | Wrist held by | Loss in flexion |
|---|---|---|---|---|
| `odriscoll1992grip` | abstract | 20, both sexes, split not given | the subject, voluntary 10–15° moves from 35° extension | none tested in flexion. 15° extension or neutral deviation: grip "two thirds to three fourths of normal" |
| `mcfarland2023` | full (helper) | quotes O'Driscoll: "young and middle-aged males and females" | | the "~27 %" (107.9 of 402.1 N) is the posture "shifted in flexion" = **15° extension**, 5° ulnar |
| `mogk2003` | **full** | 5 M (23.0 y), 5 F (25.2 y) | the subject (hand and wrist unsupported; elbow 105°; 5.0 cm span) | men 393 (97) → 213 (69) N, 45.8 %; women 249 (30) → 146 (19) N, 41.4 %; **43.6 % with the sexes weighted equally** (derived) |
| `bhardwaj2011` | full (helper) | 100: 60 M, 40 F, not split by sex | a thermoplastic splint (Jamar, elbow 90°, forearm neutral) | 25.88 → 13.89 kg at 30°: **46.3 %** (right; left 46.2 %) |
| `caumes2019` | full (helper) | 8 M, 8 F, not split | the subject | about 33 % at +28° against "neutral" (about −16°) |
| `li2002wrist`, `lee2016wrist`, Pryce 1980 | abstracts / second-hand | | | peaks at 15–35° of extension; flexion values not accessible |

The measured peaks lie at 15–35° of extension. At 45–50° of extension the grip is 0–20 % below them. No study went past 50°.

### 1.3 The tests, like for like (measured; nothing loosened)

- **`biomech_labs::arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist`** (rewritten). The lab's curve is braced, so it is compared with the splinted study.
  - At the self-selected 35° of extension: 386 N, −0.12 SD of 402.1 (131.4) N. Passes. The 7° of ulnar deviation is left out (judged).
  - At 30° of flexion against neutral: 340.9 against 363.2 N, **6.2 %**, where `bhardwaj2011` measured 46.3 %, asked within 10 points (judged: no spread of the loss is printed). **Fails.**
  - Before, the test compared the strongest squeeze (at 80° of extension) with "20–30 % at 40°", built on the misreading. It failed at 18 %.
- **New: `biomech_arm::grasp::grip_with_the_wrist_held_by_its_own_muscles_against_mogk2003`.** An LP over every muscle crossing the wrist or the grasp, each at most its tendon force at 0.96, with wrist flexion and deviation balanced.
  - Neutral: **307 N, −0.14 SD** of the sexes' equal-weight mixture, 321 (102) N. Passes.
  - Strongest at **45° of extension** (322 N), in the measured band of 15–50° (judged band). Passes.
  - At 45° of flexion: **266 N, 13.4 %** less, against 43.6 % (window 10 points, judged). **Fails.**
  - What binds: ECRL, ECRB and ECU, extensor digitorum and EI are all at their ceilings, holding the wrist against the finger flexors. That is why the held-wrist grip peaks in extension, as living grips do.
- `biomech_arm::grasp::grip_strength_compared_with_measurements` keeps its assertions; its comment now states the corrected source.

### 1.4 What would explain the rest (not fixed; no measured value to adopt)

- **The FDS/FDP operating range** is the chosen rule `[operating.middle]` (optimal at the middle of the path's range, labelled "chosen", `ward2009`'s lower-limb mean), not a measurement. No intraoperative or in-vivo FDS/FDP sarcomere length against wrist angle was found (helper). The data request is new measurement.
- **The finger extensors' passive resistance** in a flexed fist is the largest of 24 forearm muscles in cadavers (`keir1996passive`, abstract). On `persad2021`'s curve the model gives it 1 N. Data request (the per-muscle forces).
- **EMG points away from flexor insufficiency alone.** Flexor EMG stays high in flexion (`mogk2003`). `caumes2019` finds the finger flexor the least affected by wrist angle, and the wrist extensors significant; `goislard2023forcelength` blames the extensors' force-length. These are leads, not values.
- The lab now names its source's subjects correctly ("men and women", not "men"), in its constant, its citation and its plot label.

## 2. The thumb's pinches without the CMC's restraint

### 2.1 The collapse (derived from the model's own LPs; `pinch_collapse.py` with HiGHS)

`hand_h2_grip.rs`'s new ignored test `export_the_pinch_balances_for_the_collapse_analysis` writes each pinch's balance. It writes the rows, the goal, the capacities, the fibre lengths and the CMC laws, in the posture `pinch_between_the_thumb_and_the_index_against_the_norms` uses. The script finds the least-|dq| Farkas certificate. On H2l's model (halved ranges):

| Pinch | CMC flex | CMC abd | CMC rot | MCP flex | MCP abd | IP | Load's work per N | Muscles neutral | Muscles shortening (mm per unit) |
|---|---|---|---|---|---|---|---|---|---|
| tip | +0.424 | +0.143 | +0.145 | −0.189 | **−1** | −0.081 | +15.6 mm | APB, FPB deep, FPL, EPL, APL, all index muscles | OP 6.56, AdP 0.96 / 1.35, FPB sup 1.14, EPB 0.74 |
| palmar | +0.499 | +0.073 | +0.093 | −0.302 | **−1** | +0.023 | +10.0 mm | the same | OP 7.39, AdP 2.47 / 2.74, FPB sup 0.93, EPB 0.87 |
| key | +0.656 | −0.061 | +0.009 | −0.622 | **−1** | +0.400 | +7.0 mm | the same | OP 9.33, AdP 5.30 / 5.56, FPB sup 0.59, EPB 2.22 |

- **The limit is not activation.** The in-house simplex agrees: no load of 0.001 to 1 N is feasible (rows scaled to mm). The direction no muscle can resist is the CMC flexing while the MCP adducts.
- **The coupling that makes it** (moment arms, mm, CMC flex / CMC abd / MCP flex / MCP abd):

  | Muscle | CMC flex | CMC abd | MCP flex | MCP abd |
  |---|---|---|---|---|
  | APB | +18.0 | +12.9 | +0.7 | +10.4 |
  | FPB superficial | +19.4 | +6.2 | +5.3 | +8.5 |
  | FPB deep | +18.4 | +4.8 | +5.3 | +8.5 |
  | EPB | −1.6 | +7.8 | −8.6 | +1.8 |
  | EPL | −12.4 | −5.5 | −9.3 | −3.9 |
  | AdP oblique | +2.9 | −28.9 | +4.9 | −4.6 |

  - The pinch's push asks MCP abduction, and only APB and FPB give it.
  - APB and FPB also flex the CMC, by twice their abduction lever.
  - Nothing extends the CMC without also adducting or extending the MCP.
- **Unbalancing one coordinate:**
  - Leaving CMC flexion unbalanced gives 4.65 / 8.95 / 7.01 N.
  - Leaving MCP abduction unbalanced gives 4.65 / 11.0 / 7.01 N.
  - Leaving MCP flexion unbalanced gives 2.65 / 4.33 / 4.42 N.
  - The rest give 0. This is H2l's observation, now explained.
- **The least passive CMC flexion moment per newton of pinch**, every muscle unbounded: −0.037 (tip), −0.020 (palmar) and −0.011 N·m (key), an extending moment. At the norms (56.9 / 73.5 / 82.9 N) that is 2.1 / 1.5 / 0.9 N·m.

### 2.2 Where the posture puts the CMC

| Pinch | CMC flexion (range end) | Its passive moment | Thumb MCP abd. (range ±10°) | Index MCP dev. (range ±20°) |
|---|---|---|---|---|
| H2l tip / palmar / key | 31.9 / 31.9 / 30.2° (31.95°) | −1.086 / −1.086 / −0.850 N·m | 10.0 / 10.0 / 6.3° | 17.0 / 20.0 / 14.1° |
| H2m tip / palmar / key | 35.5 / 35.5 / 35.5° (35.47°) | −1.063 / −1.063 / −1.063 N·m | 10.0 / 10.0 / 0.6° | 20.0 / 20.0 / 11.6° |

- **The posture search clamps to the ranges, and the pads meet only at the ends.** At Cooney's postures the pulps are 55.9 mm (tip) and 32.6 mm (key) from touching.
- **With the CMC's moment fixed at the posture's** (H2l), the pinches were 4.65 / 9.09 / 7.01 N.
  - The muscles then at their ceilings were ED index 32 N, EI 34 N and FPB deep (tip); ED index 33 N, FPB superficial 10 N, FPB deep and APB 45 N (palmar); and ED index 31 N, EI 34 N, FPB superficial 19 N and FPB deep (key).
  - So once the stop has removed the collapse, **the index's extensors cap the pinch** (T-F2's shortfall) in the tip and key pinches.

### 2.3 The restraint's evidence (helper; the supplement re-read by H2m)

| Source | Read | Subjects | What it says |
|---|---|---|---|
| `kalshoven2024`, supplement Appendix Tables 1–4 | **full (H2m)** | 10 fresh-frozen, 5 M and 5 F (42 (13.4) and 47.8 (16.8) y, helper) | **Range at 1 N·m, women / men (deg):** AB 32.94 / 24.54, AD 40.50 / 45.82, EX 36.18 / 28.72, FL 31.92 / 39.01.<br>**K (N·m/°):** AB 0.13 / 0.13, AD 0.15 / 0.13, EX 0.09 / 0.12, FL 0.11 / 0.12.<br>The per-direction sums (FL+EX 67.9°, AD+AB 71.9°) exceed the main text's 63.9 and 67.3°: the marginal means differ from the per-specimen sums (some directions are missing). The per-direction means are used.<br>MC2–5 and the first web space were removed, so the ranges may be larger than in an intact hand. Compression was 2 N, at 1°/s. |
| `kalshoven2024` Fig. 3 | figure (helper) | one specimen, abduction | 0.02–0.05 N·m over the first 15°, 0.1 at about 17°, 0.5 at 21°, 1 at 24° |
| `valerio2024` (registered) | full | 8 in vivo, 4 M, 4 F | 0.10–0.24 rad at 5–11 N. Inferred: about 0.03–0.04 N·m/° near rest (lever about 45 mm), about ten times the cadaver toe |
| `domalain2010thumb` | abstract | 9 in vivo, muscles silent | exponential moment–angle fits; passive moment can exceed 60 % of the net moment in pulp pinch (data request) |
| `harvey2006thumb` | abstract | 20 hands | passive abduction 56° at about 0.9 N·m, probably the web-space angle (not comparable) |
| `cooney1981` (registered) | | 19 in vivo (9 M, 10 F) | tip pinch CMC flexion 28.0 (13)°, key 20.5 (10)°: inside the passive range |

**Reading.**
- The cadaver restraint is measured where the model's pinches use it, at the end of the range.
- The model reaches that end only because the pads meet nowhere else.
- People pinch with the CMC well inside its range.
- In the living joint the inner range is much stiffer (Valerio), and Domalain says the passive moment matters in pinch. Neither gives a number the model can take.
- The model's inner range is judged: 0.3 N·m at walls 0.7 N·m short of the ends, linear inside.

### 2.4 The change: each direction apart (measured; `spec.toml [hand.thumb]`, `[[hand.passive]]` cmc_flexion and cmc_abduction)

- **Ranges:** `cmc_flexion_deg = [−32.45, 35.47]` and `cmc_abduction_deg = [−43.16, 28.74]`, each the mean of the women's and the men's marginal means.
- **The laws:** `two_sided`, as the axial rotation already was. The walls lie 0.7 N·m short of each end (at 29.38 / −25.78° and 23.355 / −38.16°). The inner stiffness is 0.3 N·m over the wall angle (0.010211 / 0.011637 and 0.012845 / 0.007862 N·m/°). Beyond the walls the measured per-direction K applies (0.115 / 0.105 and 0.13 / 0.14).
- **The thenar slack lengths follow**, by their existing rule: optimal at the middle of the sweep coordinate's range. FPB's two heads and OP sweep CMC flexion; APB and both adductor heads sweep abduction (APL is a line muscle and does not change). Their middles moved with the asymmetric ranges.
- **Adopted under the fault-pass rule.** The halved split was judged; the supplement measures each direction.

| Test | Measured | H2l | **H2m** | Verdict |
|---|---|---|---|---|
| Tip pinch, CMC free | 5.80 (2.16) kg | 0.47 kg (−2.47) | **0.57 kg (−2.43)**, CMC −5.0° flexion and −11.5° abduction from the posture (−0.38, −1.15 Cooney SD) | fail |
| Palmar pinch | 7.50 (2.29) kg | 0.48 (−3.06) | **0.85 (−2.90)**, only with the abduction yielding −31.7° (−3.17 SD): not a valid posture | fail |
| Key pinch | 8.45 (2.35) kg | 0.71 (−3.29) | **0.71 (−3.29)**, at the flexion end | fail |
| Pinches, no restraint | | 0 / 0 / 0 kg | 0.15 / 0 / 0 kg | reported |
| T-P3 within 1 SD | 10 | 1 (key distal 48.7 N) | 1 (key distal 43.9 N, −0.76). Several cells stop at the 30-round deflection cap | fail |
| T-P4 | 20,628 (7,747) N² | 7,483 (−1.70) | **7,849 (−1.65)**; flexion 41.8, abduction 71.1, extension 61.9, adduction 31.2 N | fail |
| T-P5 | 10,700 (4,474) N² | 3,141 (−1.69), 42.0 % | **3,169 (−1.68), 40.4 %** | fail |
| `valerio2024` F / Ab / Ad / E | 0.10 / 0.20 / 0.12 / 0.24 rad | 0.427 / 0.501 / 0.702 / 0.501 | **0.439 / 0.469 / 0.784 / 0.515** (+11.3, +3.0, +13.3, +4.6 SD) | fail |
| IP report, CMC free: F / E / Ab / Ad | 104.8 / 26.0 / 59.9 / 48.4 N | 10.5 / 19.0 / 27.8 / 16.5 | 7.2 / 18.9 / 28.7 / 16.0 | reported |
| MCP abduction given, tip (asked) | | +0.68 (+2.91) | **+0.61 (+3.03)**, 5.0× short | printed |
| CMC flexion given, tip (asked) | | +4.14 (+4.89) | +3.52 (+5.01), 1.4× short | printed |
| T-M1, CMC axes, conjunct rotation, thenar pronation, continuity (3 tests) | | pass | pass | pass |
| T-F2 (index) | | fail | fail, unchanged | fail |

**The lesson for the next round.** The pinch tests now measure the posture search's end stops more than the muscles. A like-for-like pinch needs a posture in which the pads meet inside the measured ranges. That needs one study's whole-hand pinch posture in the model's frames (`nataraj2013a`'s CMC frame; BHaM), not least change from three studies.

## 3. For the owner and the lead

1. **The 27 % target was never a flexed wrist.** Like-for-like data say living hands lose 41–46 % at 30–45° of flexion. The model loses 6 % (braced) or 13 % (held by its muscles). Both are honest failures now. The old test was failing too (18 %), so no pass was lost. The strongest grip passes like for like.
2. **Grip with the wrist held by the muscles** is the like-for-like computation for an unsupported dynamometer. It puts the model's peak at 45° of extension, as measured. The lab still shows the braced curve. Whether the lab should show both is a question for the labs lane.
3. **The pinches rest on the CMC's flexion stop** because the pads meet only at the ranges' ends. Measured ranges per direction moved the stop by 3.5°. The pinches moved by tenths of a kilogram and still rest on it.
4. **FPB is nearly slack-short in every pinch** (0.22–0.64 of optimal) on the chosen middle-of-range rule. That is a lead for the thumb's sideways shortfall, and it needs a measured operating length (data request).

## 4. Checks

Measure profile only, 45 W.

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, the final model before the hand-back merge): **1,501 passed, 33 failed, 127 ignored.**
- **32 are H2l's base 32, unchanged in cause:** `atlas_arm` ×3 (Frey-Law; Pinter ×2); `atlas_forearm` ×7; `atlas_shoulder` ×1 (supraspinatus); `carpus_round4` (ECU); `carpus_round5` (FCU at 20°); `carpus_round6` ×2; `flexor_sharing` ×4 (LS1); `grasp` (the squeeze); `hand_h2` (T-F2); `hand_h2_grip` ×5 (the pinches, T-P3, T-P4, T-P5, `valerio2024`, with H2m's numbers); `joint_round20` ×2; `nerves` ×2; `biomech_labs::arm_catchup::grip_strength_against_measurement_and_the_flexed_wrist` (now like for like: 6.2 % against `bhardwaj2011`'s 46.3 %); `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental).
- **New, failing against measurement, 1:** `grasp::grip_with_the_wrist_held_by_its_own_muscles_against_mogk2003` (13.4 % against 43.6 %).
- **New, ignored, 1:** `hand_h2_grip::export_the_pinch_balances_for_the_collapse_analysis` (writes files).
- No chapter-number test moved (only arm.json's `hand` key changed), so nothing was re-pinned.

**Other checks:**
- `cargo clippy --profile measure -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean. rustfmt was run on the changed Rust files.
- `arm_builder --check`: passes. `--volume --check`: not run (the volume does not read the hand).
- Data: `pinch_collapse.py` was run on the exported balances (printed above). The script needs scipy (the project's seg-env).
- `python3 tools/book/sources.py check`: 2,501 sources ok (before and after the base merge).
- `./book/build.sh`: built (the usual mdbook-katex version warning). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed (before the base merge, which changed only tissue code and chapters).

**After merging the base** (`d7815bd4`: tissue round 21 and book lane W8; conflicts only in the append-only ledger and book-pass files, both sides kept): `arm_builder --check` passes; `hand_h2_grip`, `hand_h2`, `hand_h2k` and `grasp` re-run, 29 passed, 8 failed, 2 ignored, the same 8 as before the merge; `biomech_labs` 333 passed, 1 failed (the bent-wrist grip, as before), 5 ignored. The full workspace was not re-run after the merge.
- Proofs: not touched.

## Sources

**New** (`reference/sources/hand-h2m.toml`; citations checked against Crossref): `odriscoll1992grip`, `mogk2003`, `bhardwaj2011`, `li2002wrist`, `lee2016wrist`, `popp2023wrist`, `keir1996passive`, `domalain2010thumb`, `harvey2006thumb`.

**Used, already registered:** `mcfarland2023`, `caumes2019`, `kalshoven2024` (supplement), `valerio2024`, `cooney1981`, `persad2021`, `goislard2023forcelength`, `ward2009`, `massywestropp2023`, `valerocuevas2003`, `li2004block`, `li2003thumbmotor`, `nataraj2015`, `hollister1995`.

**Read by the helper, not registered (leads):** Kattel et al. 1996, Claudon 1998 and Duque et al. 1995 (all via `mogk2003` Table 2); Kursa et al. 2006 (`kursa2006niosh`, already registered, FDS force with the wrist flexed); Shrivastava et al. 2003 (CMC rotation stiffness, via `kalshoven2024`).
