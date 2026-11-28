# Hand round H2f: the other intrinsics' in vivo size, the grip in measured finger shares, the thumb's axial levers

Lane H, round H2f, 2026-11-28. Base: `feature/accurate-arm-baseline` at `c263d35b`, which has R26a's forearm fibre lengths. Inputs: `hand-h2e.md`, `hand-h2d.md`, `hand-h2c.md`, `r22c-hand-h2.md` and `r26a-forearm-fibre-lengths.md`.

The lead's decisions, under the owner's rules:
1. **Scale the other interossei and the lumbricals.** Use the first dorsal interosseous's measured ratio of in vivo to cadaver size (1.57), labelled derived. First check that the ratio holds for other muscles where both sizes exist. `sars2018` and `tracy2015` stay tests.
2. **Steer the grip by measured finger shares.** Each finger presses with its measured share of a cylinder power grip, not to an equal depth. Then run the dynamic 8.5 kg curl on H2.
3. **Look at the thumb's levers for the pinches.**
   - Check the thenar muscles' attachments and paths.
   - Compute their levers about the corrected axial axis from geometry, and compare them with any measured moment arms.
   - Check the CMC's passive restraint, then re-run the pinches.
4. **Make H2 the default** only if every measured hand test passes and the curl runs.

**Labels.**
- **Measured:** numbers printed by this round's runs.
  - Hand tests: `cargo test --profile measure -p biomech_arm --test hand_h2 --test hand_h2_grip -- --nocapture`.
  - The curl: `--test hand_h2_curl -- --ignored --nocapture`.
- **Computed here:** this round's arithmetic. The size ratios come from `tools/research/h2f/h2f_size_ratios.py`, run with `python3 -I` from the repository root.
- **Derived:** computed from sourced values plus a stated assumption.
- **Judgement:** no source gives the value.
- New registry ids are in `reference/sources/hand-h2f.toml` (table at the end).

One helper read the literature. It was told not to fork, and it did not. The numbers used here were re-read in the texts it saved: `kong2005grip`'s Table 4 and the titles and authors of `lee2016apb`, `yi2021thenar` and `wu2009thumb`.

**Timing.** The CPU power limit was 45 W, raised from 30 W on 2026-11-28. No wall time is compared in this report.

## Summary

| Decision | Outcome |
|---|---|
| 0. R26a's fibre lengths, re-run first | **T-F2 palmar 42.7 → 38.8 N** (+3.6 → +2.7 SD). The index's FDP slip 114 → 104 N.<br>**Grip:** 377 → 344 N at the best wrist (−0.19 → −0.44 SD); straight 324 → 301 N; 40° of flexion 23 % weaker (was 27 %, measured about 27 %).<br>**Unchanged:** Kursa's press, the other T-F2 directions, both abduction tests, the pinches (0 kg), the finger shares of the maximal grip (27/44/24/5 %). |
| 1. Other interossei and lumbricals | **Scaled by 2.36 / 1.50 = 1.573 (derived).** For example, PI1 0.75 → 1.18 cm²; lumbrical 1 0.11 → 0.173 cm².<br>**The ratio holds:**<br>– the forearm set's in vivo MRI volumes over the cadaver series' are 1.93 summed and 1.29–3.45 by muscle (n 16; computed here);<br>– the thenar group's in vivo MRI cross-section over the cadaver PCSA is about 1.5.<br>1.57 lies inside that spread and is the intrinsic group's own ratio, so it is used.<br>**Effects:**<br>– T-F2 distal 19.7 → 31.1 N (+0.8 SD, passes);<br>– medial unchanged at 2.2 N (−2.7 SD): PI1 is not at its ceiling; the index's extensors are;<br>– abduction 21.6 N (−1.48 SD) and 23.5 N (−1.38 SD): both still fail. |
| 2. Grip in measured finger shares | **Built.** `kong2005grip` (24 adults; 45 and 50 mm cylinders) interpolated to 48 mm gives 26.3 / 36.8 / 23.8 / 13.1 %. These shares are in `[hand.grip_shares]`, and `FingerGrip` presses each finger with its share.<br>– Within a finger, the joints close by least change from the posture (judgement).<br>– H2d's straight-line steering missed by a fifth at 155 N (123.6 N). The steering is now solved exactly every 10 N and interpolated between. New test: 155.0 N, each finger within 0.5 points. It passes.<br>– Pressing each phalanx in Kong's pooled phalanx shares was tried. The middle finger's distal pad cannot press its share beyond about 45 N.<br>**The 8.5 kg curl on H2 still stops at t = 0.**<br>– 9 muscles are at their ceiling (10 in H2e): FDS ring and little (both parts), DI1, DI2, lumbricals 1, 2 and 4, and flexor digiti minimi.<br>– The largest shortfalls are at the little finger's DIP and the middle finger's PIP. |
| 3. Thumb axial levers, pinches | **No measured lever about the CMC's axial rotation exists in open text.**<br>– `smutz1998` measured FE and AA only. `wu2009thumb`'s 3-D points give opposite signs for two pronators.<br>– `an1979` and Cooney & Chao 1977 could give them, but both are closed.<br>**The thenar muscles are present.** Their FE and AA moment arms are measured (`smutz1998`, T-M1 passes). Their origins are chosen, not measured, and no measured insertion footprints were found.<br>**The levers from the path geometry** (CMC zero; internal rotation positive): opponens −7.2, APB −5.9, FPB −7.2, AdP +0.8, FPL −7.0 mm.<br>– These are by-products of the pulley construction. They vary with posture (opponens 0.0 at the atlas posture).<br>– The anatomy texts give OP, APB and FPB as pronators, so the signs are doubtful.<br>**The passive restraint is as measured:** `kalshoven2024`'s IR 49.0 (18.8)° and ER 34.2 (8.1)° at 1 N·m, 0.07 and 0.09 N·m/°.<br>**Pinches:** still 0.0 / 0.0 / 0.0 kg.<br>– With the rotation held, the best case is 17.1 N tip (1.7 kg, −1.9 SD), 0.6 N palmar and 1.4 N key.<br>– With the rotation and one more joint held: 36.5 N tip (IP), 24.6 N palmar (CMC flexion) and 7.2 N key.<br>– **A lever about the rotation alone cannot bring the pinches within 1 SD.** |
| 4. Default | **H1 stays the default.** H2 fails:<br>– T-F2 palmar, medial and dorsal;<br>– both abduction tests;<br>– the pinches;<br>– the curl.<br>No H1 grasp, grip-law or curl number moves (the H1 tests are in section 5). |

## 0. R26a's forearm fibre lengths, re-run first (measured)

R26a lengthened FDS (+11.9 %) and FDP (+7.3 %) and shortened FCR, among seven changes. The hand tests were run on the merged base before anything else in this round.

| Test | H2e | Base with R26a | Measured |
|---|---|---|---|
| T-F1 Kursa's press, FDP / FDS per N | 1.98 / 1.57 | 1.98 / 1.57 (passes) | 2.4 (0.7) / 1.5 (1.0) |
| T-F2 palmar | 42.7 N (+3.6 SD) | **38.8 N (+2.7 SD)**; FDP index 104 N, FDS index 88 + 32 N | 27.9 (4.1) |
| T-F2 distal / medial / lateral / dorsal | 19.7 / 2.2 / 11.5 / 4.1 | the same | 24.3 / 22.9 / 14.7 / 7.5 |
| Abduction, `sars2018` / `tracy2015` | 21.5 / 23.3 N | the same | 37.5 (10.7) / 41.0 (12.7) |
| T-G1 grip, best wrist | 377 N (−0.19 SD) | **344 N at 80° of extension (−0.44 SD)**, passes | 402.1 (131.4) |
| Grip, straight wrist / 40° of flexion | 324 N / 27 % weaker | **301 N / 265 N, 23 % weaker** | about 27 % (R22c) |
| T-G2 finger shares at maximal grip | 27/44/24/5 % | the same | 25/35/26/15 (`talsania1998`) |
| The law's 8.5 kg squeeze / the fingers' strength | 155 / 324 N | 155 / **301 N** | — |
| Pinches | 0.0 kg (tip with the rotation held 16.7 N) | 0.0 kg (17.1 N) | 5.80, 7.50, 8.45 kg |

**Reading:**
- The longer long-flexor fibres lower their capacity in these postures. Palmar and grip both fall.
- Grip stays within 1 SD. The flexed wrist's loss narrows from 27 % to 23 %.

## 1. The other interossei and the lumbricals

### 1.1 Is the first dorsal interosseous's ratio general? (computed here)

The FDI's ratio is `nishikawa2024`'s ultrasound mid-belly cross-section (27 young adults, mean 2.36 cm²) over `jacobson1992`'s cadaver PCSA (1.50 cm²): **1.573**.

**The forearm set, like for like in volume** (`h2f_size_ratios.py`):
- In vivo volumes: `holzbaur2007vol`, MRI, 10 young adults.
- Cadaver volumes: the series behind `holzbaur2005` Table 1 (Lieber 1990 and 1992). There, PCSA = volume / normalised fibre length, so volume = PCSA × L₀.

| Muscle | In vivo, cm³ (SD) | Cadaver, cm³ | Ratio |
|---|---|---|---|
| ECRL | 37.5 (19.0) | 17.82 | 2.10 |
| ECRB | 21.6 (9.1) | 12.98 | 1.66 |
| ECU | 17.0 (7.4) | 13.02 | 1.31 |
| FCR | 34.8 (17.1) | 10.08 | 3.45 |
| FCU | 37.1 (13.6) | 14.79 | 2.51 |
| PL | 10.0 (3.9) | 3.84 | 2.60 |
| PQ | 11.2 (5.8) | 4.76 | 2.35 |
| FDS | 74.2 (27.4) | 38.46 | 1.93 |
| FDP | 91.6 (39.3) | 51.07 | 1.79 |
| ED | 28.6 (12.7) | 15.55 | 1.84 |
| EDM | 7.0 (3.4) | 4.08 | 1.72 |
| EI | 4.2 (1.6) | 2.95 | 1.42 |
| EPL | 6.6 (3.4) | 4.86 | 1.36 |
| EPB | 4.4 (2.2) | 2.04 | 2.16 |
| FPL | 17.1 (6.3) | 9.35 | 1.83 |
| APL | 11.9 (5.7) | 9.23 | 1.29 |

- Mean 1.96 (SD 0.57), median 1.83, geometric mean 1.89, range 1.29–3.45.
- Summed: 414.8 / 214.9 = **1.93**.

**The hand's own muscles** (helper, full texts; not like for like):

| Study | Subjects | Measured | Cadaver (model's source) | Ratio |
|---|---|---|---|---|
| `yi2021thenar` (CC BY-NC) | 18 MRI patients without CTS (7 M, 11 F), 42.7 y | the whole thenar group's largest cross-section at the first CMC, 2.97 (0.49) cm² | APB + FPB (both) + OP PCSA, 1.98 cm² (`mirakhorlo2016`, one donor, 87 y) | **1.50** |
| `lee2016apb` (CC BY-NC) | 20 controls (10 M, 10 F), 52.7 y | APB 1.59 (0.22) cm² by ultrasound | 0.438 cm² | 3.6 (APB's fibres are long: its largest anatomical cross-section exceeds its PCSA) |
| `lee2016apb` | same | ADM 1.13 (0.28) cm² | 0.904 cm² | 1.25 |

**The conclusion.** The ratios do not disagree strongly with 1.57:
- it lies 0.7 SD below the forearm set's mean;
- the thenar group's 1.5 is close;
- the single-muscle values scatter as the anatomical and physiological cross-sections differ.

So the FDI's own ratio is used. It is the intrinsic group's own, and it comes from the same cadaver series (`jacobson1992`) as the sizes it scales. Like the FDI's own value, it rests on an anatomical cross-section taken as the physiological one, so it is a lower bound (judgement).

### 1.2 What was changed (`models/arm/spec.toml`; derived)

| Muscle | Cadaver, cm² | Now, cm² |
|---|---|---|
| First / second / third palmar interosseous | 0.75 / 0.65 / 0.61 | 1.18 / 1.02 / 0.96 |
| Second / third / fourth dorsal interosseous | 1.34 / 0.95 / 0.91 | 2.11 / 1.49 / 1.43 |
| Lumbricals 1–4 | 0.11 / 0.08 / 0.08 / 0.06 | 0.173 / 0.126 / 0.126 / 0.094 |

- The fibre lengths and moment arms are unchanged.
- Each entry's note states the derivation and keeps its earlier note.
- Abductor and flexor digiti minimi come from `mirakhorlo2016`, not from `jacobson1992`, and are outside the decision. They are unchanged.

### 1.3 Results (measured)

| Test | Before | Now | Measured |
|---|---|---|---|
| T-F2 palmar | 38.8 N (+2.7 SD) | 38.8 N (+2.7 SD), FDP index 108 N, lumbrical 1 10 N | 27.9 (4.1) |
| T-F2 distal | 19.7 N (−0.5 SD) | **31.1 N (+0.8 SD), passes**: PI1 71 N | 24.3 (8.3) |
| T-F2 medial | 2.2 N (−2.7 SD) | **2.2 N (−2.7 SD)** | 22.9 (7.8) |
| T-F2 lateral / dorsal | 11.5 / 4.1 N | the same | 14.7 (4.8) / 7.5 (1.5) |
| `sars2018` abduction | 21.5 N (−1.49 SD) | 21.6 N (−1.48 SD), fails | 37.5 (10.7) |
| `tracy2015` abduction | 23.3 N (−1.39 SD) | 23.5 N (−1.38 SD), fails | 41.0 (12.7) |
| T-G1 grip | 344 N | 344 N (the intrinsics are not used at maximal grip; blocking them costs 0 %) | 402.1 (131.4) |

**Why medial did not move:**
- PI1 holds 35 N of its now about 69 N in the medial pattern, so it is not the limit.
- The index's extensors (ED 35 N, EI 30 N) are at their ceiling in the paper's fully extended wrist. They must balance the PIP and DIP against the long flexors.
- So medial is now limited by the extensors' capacity with the wrist extended. Those are forearm muscle parameters (R26b's lane), not changed here.
- Kursa's T-F1 is unchanged and passes.

## 2. The grip in measured finger shares, and the curl

### 2.1 The measured shares

**`kong2005grip`** (read in full; closed, numbers cited):
- 24 healthy adults, 12 M and 12 F, 20–43 y (26.6 (4.24));
- maximal isometric grip, held 5 s, on aluminium cylinders 25–50 mm across;
- a glove with 16 FlexiForce sensors, one under each phalanx and each metacarpal head, reading force normal to the handle;
- thumb and palm not measured; no SDs of the shares.

| Cylinder | Index | Middle | Ring | Little | Total |
|---|---|---|---|---|---|
| 45 mm | 25.22 % | 38.51 % | 24.12 % | 12.15 % | 299.3 N |
| 50 mm | 27.05 % | 35.72 % | 23.56 % | 13.67 % | 247.7 N |
| **48 mm (derived, linear)** | **26.3 %** | **36.8 %** | **23.8 %** | **13.1 %** | |

**The phalanges, over all fingers** (same table): distal / middle / proximal / metacarpal head 45.95 / 23.42 / 19.28 / 11.35 % at 45 mm, and 50.22 / 21.08 / 16.51 / 12.20 % at 50 mm. Over the phalanges only, at 48 mm: 55 / 25 / 20 % (derived).

**Reported, not used:**
- `amis1987` (abstract): 30, 30, 22 and 18 % on 31–116 mm cylinders, 17 subjects.
- `radhakrishnan1993` (abstract): 31, 33, 22 and 14 % on 50–110 mm tubes, 20 subjects.
- `talsania1998` (abstract): 25, 35, 26 and 15 % on a dynamometer, 50 subjects.

Kong's is the only full-text table on cylinders that bracket 48 mm, so its mean is the default.

### 2.2 What was built

**The data path:**
- `[hand.grip_shares]` in the spec holds the measured shares.
- The builder interpolates them to the handle's diameter. Each `GripFinger` in `arm.json` then carries a `share`, and there is a provenance entry and a build-report line.
- The register has the parameter with its four candidates.

**`FingerGrip`** (`biomech_arm::hand::handle`):
- **The rule.** Each finger's summed normal force is its share of the squeeze.
  - Within a finger, its three joints close by least change from the pose before. This is the minimum-norm Newton step on the four finger totals (judgement).
  - With no shares in the definition, H2d's equal depths are kept.
- **The table.**
  - H2d's straight line through no depth and 1 mm gave 123.6 N when 155 N was asked (computed here, this round's test before the fix).
  - The steering is now solved exactly at squeezes 10 N apart, from 0 to 300 N, each solution starting from the last. The fingers can hold 301 N.
  - It is interpolated between by cubic Hermite, so the angles, rates and accelerations given to the controller are continuous.
- **`contact_shares`:** the finger's share split equally among its touching phalanges.
  - `held_in_hand` now shares the object's finger half this way (judgement: the object bears where the fingers press). Before, it was shared equally among the 12.

**Pressing each phalanx in Kong's pooled phalanx shares was tried first.**
- It cannot be done at the curl's squeeze. The middle finger's distal pad would need 20 % of the squeeze.
- Its pad stops deepening beyond a squeeze of about 45 N: closing its DIP past about 80° turns the pad line past the handle (computed here).
- The pooled phalanx shares are therefore reported, not imposed.

**New test** `the_steering_presses_each_finger_in_its_measured_share` (closed for 155 N): **passes.**

| Finger | Share of the squeeze | Measured | Proximal / middle / distal, N |
|---|---|---|---|
| Index | 26.3 % | 26.3 | 9.7 / 15.5 / 15.6 |
| Middle | 36.8 % | 36.8 | 17.0 / 24.2 / 15.9 |
| Ring | 23.8 % | 23.8 | 8.8 / 15.8 / 12.3 |
| Little | 13.1 % | 13.1 | 4.7 / 7.8 / 7.7 |
| All | 155.0 N | 155 | proximal 26 %, middle 41 %, distal 33 % (Kong pooled: 20, 25, 55) |

The model's distal pads take less than measured. That is consistent with the fitted handle leaving the middle finger's distal pad 2.0 mm off in the measured posture (H2c).

### 2.3 The 8.5 kg curl on H2 (measured)

**The run stops at t = 0.**
- Nine muscles are at their ceiling to hold the start (H2e 10): FDS ring, FDS little (both parts), the first and second dorsal interossei, lumbricals 1, 2 and 4, and flexor digiti minimi.
- The integration's first derivative sees an activation of 1.0000001, which the muscle model rejects. As in H2d and H2e, the integration was not forced past it.

**New diagnosis in the test:** the controller's shortfall at the start, the part of the joint forces asked for that is beyond the muscles' strength.

| Coordinate | Short | Of |
|---|---|---|
| little DIP | −0.191 N·m | +0.102 |
| middle PIP | −0.134 | +0.650 |
| middle MCP | +0.099 | +2.096 |
| little MCP / PIP | +0.097 / +0.077 | +0.948 / +0.353 |
| thumb IP / CMC flexion | −0.059 / −0.046 | about 0 |
| others | under 0.03 | |

**Reading:**
- The fingers' remaining shortfalls are 5–20 % of what is asked, except at the little finger's DIP.
- At the DIP the long flexors, coupled across three joints, give more than is wanted once their other joints are held.
- The measured shares took the little finger from about 25 % of the squeeze to 13 %, but did not free the start.
- What still binds is the little and ring fingers' long-flexor slips (FDS ring and little at their ceiling). Their sizes are R26a's and R26b's lane.
- The thumb's small shortfalls come from its muscles' activation floor (0.01) about joints with nothing to hold (judgement).

## 3. The thumb's levers about the CMC's axial rotation

### 3.1 The thenar muscles in the model

Opponens pollicis, abductor pollicis brevis, flexor pollicis brevis and adductor pollicis are present (`[[hand.intrinsics]]`):

| | Source | Status |
|---|---|---|
| PCSA and fibre length | `valerocuevas2003`, `mirakhorlo2016` | cadaver values |
| CMC FE and AA moment arms | `smutz1998`, 7 hands, excursion | measured; T-M1 passes |
| MCP moment arms | `valerocuevas2003` | as tabulated there |
| Paths | origin 35–55 mm before the CMC along the digit; two CMC pulleys; MCP pulley | the origins are chosen (`origin_mm`, judgement); the insertions are "the proximal phalanx's base" (opponens: the metacarpal, 4 mm past the AA pulley) |

**Measured attachments.** None usable were found (helper). `williamshatala2016` (23 cadavers) gives the opponens enthesis's size only in figures and correlations, with no position along the bone. No footprint was found for APB, FPB or AdP.

### 3.2 The levers from geometry (measured, `hand_h2.rs`)

The lever is each muscle's excursion per radian about `thumb_cmc_rotation`, internal rotation (pronation) positive. It is now printed beside T-M1.

| Muscle | Atlas posture | CMC zero (ISB neutral) | Tip pinch |
|---|---|---|---|
| Opponens pollicis | −0.00 mm | −7.21 | −6.32 |
| Abductor pollicis brevis | −3.99 | −5.91 | −5.63 |
| Flexor pollicis brevis | −6.24 | −7.24 | −7.10 |
| Adductor pollicis | +1.82 | +0.81 | +0.98 |
| Flexor pollicis longus | −6.89 | −7.00 | −6.99 |
| Extensor pollicis brevis | +4.78 | +4.77 | +4.78 |
| Abductor pollicis longus | −0.00 | −12.24 | −10.97 |
| Extensor pollicis longus | −1.43 | −0.94 | −1.02 |

**Reading:**
- These levers are by-products of the construction. The segment from the AA pulley's far point (on the link before the rotation) to the next point on the metacarpal is offset by two measured moment arms in two different directions. The twist between those offsets gives the lever.
- They change with posture (opponens 0 → −7 mm, APL 0 → −12 mm).
- The anatomy texts name opponens, APB and FPB as pronators (opposition). The model's levers make them external rotators (judgement on the texts; no measured value).

### 3.3 Measured moment arms about the axial rotation (helper)

| Source | What it has |
|---|---|
| `smutz1998` | CMC FE and AA only, by excursion (abstract) |
| `wu2009thumb` (full) | a two-freedom CMC. Its Table 1 points are `an1979`'s, adjusted by hand to Smutz's. The helper's cross-products about the long axis gave FPB −11.8 and opponens +7.1 mm: opposite signs for two pronators. Not usable. |
| `wohlman2013` (full, through a summary) | two CMC freedoms; the intrinsics' paths fitted to endpoint forces |
| Kaufman 1999; Giurintano 1995; `valerocuevas2003` | EMG or two-axis models (abstracts) |
| `an1979` (10 specimens), Cooney & Chao 1977 (5 cadavers) | 3-D tendon locations from biplanar radiographs, from which the levers could be derived. **Closed; not read.** |
| Ou 1979 (LSU thesis) | CMC excursions of 6 forearms; axes unknown; the PDF refused automated fetch |

**No measured moment arm about the axial rotation was found.** So no lever was changed. Fitting one to the pinch would break the owner's rule. The data request is raised (section 6).

### 3.4 The CMC's passive restraint

- **`kalshoven2024`** (full, through the helper; 10 fresh-frozen forearms, 5 M and 5 F, 44.9 (14.7) y; a robot at 1°/s to 1 N·m):
  - internal rotation 49.0 (18.8)° and external 34.2 (8.1)°;
  - stiffness 0.07 (0.03) and 0.09 (0.02) N·m/° between 0.5 and 1 N·m.
- **The model's** range and two-sided law are built from exactly these (H2d).
- **The sense matches:** Kalshoven's internal rotation is about the metacarpal's +Y, the same anatomical sense as the model's.
- **Registry correction:** the helper reads the volume as 168, where the registry has 166. Not changed here, to be checked against the record.
- **The pinch LPs leave the joints' passive moments out**, as T-F2 does. At the pinch postures the rotation is at −1.6° (tip), +14.5° (palmar) and +14.9° (key), well inside the walls. There the law gives at most 0.11 N·m, fixed by the posture, so it could not hold a pinch-dependent moment. Including it would not change the bound below.

### 3.5 The pinches re-run (measured)

| Pinch | Force | All free | Rotation held | Rotation and one more held (best) | Norm |
|---|---|---|---|---|---|
| Tip | 0.0 kg (−2.69 SD) | 0.0 N | 17.1 N | 36.5 N (the IP) | 5.80 (2.16) kg |
| Palmar | 0.0 kg (−3.27 SD) | 0.0 | 0.6 | 24.6 (CMC flexion) | 7.50 (2.29) |
| Key | 0.0 kg (−3.60 SD) | 0.0 | 1.4 | 7.2 (any CMC or thumb MCP coordinate) | 8.45 (2.35) |

**Even an unlimited lever about the rotation** gives at most 1.7 kg in the tip pinch (−1.9 SD), and far less in the other two. The thumb's CMC flexion, MCP and IP balances bind next, so the pinch gap is not the axial rotation's alone.

**The next measured inputs it needs:**
- the thenar muscles' 3-D paths (`an1979`'s or Cooney & Chao's tendon coordinates);
- the thumb MCP and IP moment arms of the intrinsics under load.

## 4. The default, and what moved

**H1 stays the default.** H2 fails:
- T-F2 palmar (+2.7 SD), medial (−2.7) and dorsal (−2.3);
- `sars2018` and `tracy2015`;
- the three pinches;
- the curl's start.

**What moves:**
- **H1:** nothing.
  - The grasp, grip-law and curl tests read the lumped grasp, which this round did not touch.
  - `FingerGrip` and `held_in_hand` are used only by H2.
  - The H1 curl in `hand_h2_curl.rs` runs after H2's, so it did not run this round. The workspace's `grasp.rs` gives H1's numbers (section 5).
- **H2, in `arm.json`:** only the `hand` key changes: the ten intrinsics' peak forces and the grip posture's shares.
- **H2's tests:**
  - T-F2 distal 31.1 N (passes, was 19.7);
  - the grip and the squeeze as section 0;
  - the steering's shares as measured;
  - the curl as before.

## 5. Checks

**Hand tests** (measure profile):

| File | Passed | Failed |
|---|---|---|
| `hand_h2` | 9 | 2: T-F2 and the abduction test, both measured misses, neither loosened |
| `hand_h2_grip` | 5, including the new share test | 1: the pinches |
| `hand_h2_curl` (ignored, long) | — | fails at t = 0 |

### 5.1 Workspace and tools

**Workspace tests** (`cargo test --workspace --profile measure --no-fail-fast`, on `c263d35b` plus this round): **1,408 passed, 33 failed, 115 ignored.**

**This round's three failures**, each a measured miss, none loosened. They have the same names as in H2e:
- T-F2, `the_index_fingertips_largest_forces_lie_within_the_measured_spread`: palmar, medial and dorsal;
- `the_index_abducts_with_its_measured_strength`;
- `pinch_between_the_thumb_and_the_index_against_the_norms`.

**The 30 others read no hand change.** They are the base's list (`hand-h2e.md` section 6, `r26a-forearm-fibre-lengths.md` section 7):
- wrist strength ×3 and fibre ranges ×2: FCR and PL, and the supraspinatus;
- `grasp.rs` ×2. These read H1, and their numbers are R26a's: 3.94 N per newton, and the welded hand 34.5–38.7 N;
- the real elbow ×2, the tissue muscle held at both ends, and the weight curl;
- `arm_catchup` ×3: beside-the-bodies, held tendons, bone bending;
- `arm_part` ×10: the anatomy tables ×2, stature, joint levers ×4, fit-to-person ×3;
- the interfaces-remesh laboratory;
- `joints` ×5: six freedoms, ligament bundles, the real elbow's flexion moment arms, opening under a moment, valgus stiffness.

**Other checks:**
- `cargo clippy --profile measure -p biomech_arm -p arm_builder --all-targets -- -D warnings`: clean.
- rustfmt on the changed files.
- `arm_builder --check`: ok.
- `arm_builder --volume --check`: not run (nothing in the volume reads the hand's intrinsics or the grip).
- `python3 tools/book/sources.py check`: 2,194 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- Proofs: not touched.
- The build used the measure profile only (target 9.2 GB).

**After merging the working branch at `900cfe3b`** (the book lane's three chapters and their labs, the vessels chapter and own-mesh stage 1; no model change):
- the ledger and book-pass conflicts were append-only, and both sides were kept;
- `hand_h2` and `hand_h2_grip` were re-run: 9 + 5 passed, 2 + 1 failed, the same tests with the same numbers;
- `arm_builder --check` ok; `sources.py check` 2,196 ok; `./book/build.sh` built;
- labcheck and the whole workspace were not re-run after the merge. The merged labs are the book lane's, checked there.

## 6. For the owner and the data list

**Data requests** (added to `data-requests.md`):
- `an1979`'s and Cooney & Chao 1977's thumb tendon coordinates (closed). They are the open route to measured levers about the CMC's axial rotation.
- Ou 1979's LSU thesis (refused automated fetch).
- `kong2005grip`'s SDs of the shares, or any per-finger share with SDs on a 45–50 mm cylinder.
- The whole hand's metacarpal-head and palm shares on a cylinder.

**Real trade-offs:** none new. The pinch and the curl now fail on measured gaps outside this lane's parameters:
- the thumb's 3-D paths;
- the little and ring fingers' long-flexor slips (R26a and R26b);
- the index extensors' capacity in the extended wrist (R26b).

## Sources

New in `reference/sources/hand-h2f.toml`:

| Id | Citation | Read | Used for |
|---|---|---|---|
| `kong2005grip` | Kong & Lowe 2005, Int J Ind Ergon 35:495 | full (Table 4 re-read) | the grip shares |
| `radhakrishnan1993` | Radhakrishnan & Nagaravindra 1993, Med Biol Eng Comput 31:372 | abstract | reported |
| `lee2016apb` | Lee et al. 2016, Ann Rehabil Med 40:1048 (CC BY-NC; numbers cited) | helper, full | the ratio's check |
| `yi2021thenar` | Yi et al. 2021, Medicine 100:e27536 (CC BY-NC; numbers cited) | helper, full | the ratio's check |
| `williamshatala2016` | Williams-Hatala et al. 2016, Sci Rep 6:28353 (CC BY) | helper, full | attachments (none usable) |
| `wu2009thumb` | Wu et al. 2009, J Biomech 42:383 | helper, full | axial levers (not usable) |
| `wohlman2013` | Wohlman & Murray 2013, J Biomech 46:1014 | helper, through a summary | axial levers (none) |

**Registry ids used:** `nishikawa2024`, `jacobson1992`, `wang2014-lumbrical`, `holzbaur2007vol`, `holzbaur2005`, `mirakhorlo2016`, `valerocuevas1998`, `kursa2005`, `sars2018`, `tracy2015`, `shimawaki2019`, `amis1987`, `talsania1998`, `massywestropp2023`, `cooney1981`, `smutz1998`, `valerocuevas2003`, `an1979`, `kalshoven2024`, `crisco2015`, `odriscoll1992`, `mcfarland2023`.

**Registry corrections noted:**
- `kalshoven2024`: the volume may be 168, not 166 (helper), to be checked.
- `lee2016apb`, `yi2021thenar`: authors' initials to be completed from the records.
