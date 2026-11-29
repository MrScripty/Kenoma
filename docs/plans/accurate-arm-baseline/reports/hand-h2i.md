# Hand round H2i: where the model lays crisco2015's thumb CMC axes on its bones

Lane H, round H2i, 2026-11-29. Base: `feature/accurate-arm-baseline` at `dc2af0ef` (equal to GitHub's main after the 2026-11-29 rewrite), fast-forwarded; the base merged again at the end (`3f0952a4`: carpus round 5, R42a, R43a, Q1, book W6; no model or builder change). Inputs: `hand-h2h.md`, `hand-h2g.md`, `hand-h2e.md`, `r41a-hand-sizes.md`, `crisco2015` and `halilaj2013` (read in full this round), `hollister1992` (abstract), the three CT hands of `andreassen2026data` (git-ignored, `local/research-data/andreassen2026/`).

**Labels.** *Measured*: printed by this round's runs (`cargo test --profile measure -p biomech_arm --test hand_h2 --test hand_h2_grip -- --nocapture`, and `tools/research/h2i/h2i_cmc_axes.py`). *Derived*: computed from sourced values plus a stated assumption. *Judgement*: no source gives it. **Timing:** the CPU limit was 45 W; no wall time is compared. No helper was used.

**Terms.** The thumb's **CMC** (carpometacarpal, or trapeziometacarpal, joint) is the saddle between the **trapezium** (a wrist bone) and the thumb's **first metacarpal** (MC1). **FE** is flexion–extension, **AA** abduction–adduction. A **registration** here is the rotation, translation and single scale that lay one bone's surface best onto another's (least squares, iterated over nearest points: ICP).

## Summary

| Step | Outcome |
|---|---|
| 1. Crisco's definition | **Reconstructed** from the paper and its frame paper, both read in full. The frame is fixed in the trapezium only (`halilaj2013`: origin at the saddle point, Z along the trapezium's ulnar–radial principal direction of curvature, X volar). FE: 63 (13)° radial of dorsal, elevated 21 (13)° proximally, piercing the X–Y plane 2.1 (1.6) mm dorsal and 3.1 (1.9) mm proximal of the origin, "located in the trapezium". AA: 4 (11)° ulnar of volar, elevated 25 (14)° distally, piercing the Y–Z plane 9.2 (2.0) mm distal and 0.6 (1.5) mm ulnar, "located in the metacarpal" (`crisco2015`). `hollister1992` (abstract) names the same two bones. The CT frame `digit_joints.py` builds matches Halilaj's definition. |
| 1. The model's axes, before | **Directions right, place wrong.** Crisco's frame was carried from each CT trapezium onto the model's own (seated) trapezium. In those frames the model's FE axis had azimuth 65.5–70.5° and elevation 20.0–22.0°, inside Crisco's spread. But it pierced X–Y at **x +6.0 to +6.9 mm (volar) and y −0.3 to −1.2 mm (distal)**: 8.1 mm from the carried axis, 5 SD volar of Crisco's x. It missed the trapezium (0.95 mm outside) and ran 4.0 mm through MC1's base. The AA axis (at the CMC's zero) had the right direction, but it pierced Y–Z at z +2.8 to +4.4 mm (Crisco −0.6 (1.5)) and missed MC1 (1.2 mm outside). |
| 1. Why | Since hand H2c the trapezium-fixed frame was laid from the CT's **second metacarpal** onto the atlas's, scaled by the third metacarpal. The atlas trapezium, seated by the carpus rounds, does not sit on the atlas's second metacarpal as the CT trapezia sit on theirs. So the frame landed 8 mm off the bone it belongs to. Its direction survived (5°); its place did not. |
| 2. Fix (derived) | **Built.** Crisco's frame and axes are laid on each CT trapezium exactly as before, then carried onto the atlas trapezium by registering each CT bone onto it (RMS 1.57–1.59 mm, scale 0.93–1.03; the three hands' frames agree to 0.3–0.9 mm and 2–5°). The default is their mean with the sexes weighted equally (the owner's rule of 2026-11-29). It is stored in `models/ct/andreassen2026/thumb_cmc_on_atlas_trapezium.json` and read through `[hand.thumb] cmc_axes`, and it follows the trapezium's carpal seat. The FE axis now lies inside the trapezium for 13.75 mm and the AA axis inside MC1 for 9.25 mm. In each carried frame FE pierces at x −1.8 to −2.2 mm, y +2.9 to +3.1 mm, and AA at y −8.2 to −9.3 mm, z +0.2 to −1.3 mm. The axes are 54.0° and 9.7 mm apart (Crisco 56 (19)°, 9.2 (2.5) mm). The conjunct rotation is 0.358 and 0.422 per unit (Crisco 0.358, 0.423). |
| 2. The APB "abduction −15.8 mm" | **Not an axis error.** It came from the line H2g laid across the axial rotation. That line's proximal point is the donor's origin *as seen from the donor's metacarpal*, and in the model's hand it lies 52–79° round MC1's long axis from the muscle's own origin (the range covers both postures). About the model's own line (origin on the hand to the same metacarpal point) APB flexes and abducts, about the old axes (+20.0 / +1.8 mm) and the new (+26.8 / +3.4 mm). The laid line is right only for the axial lever, which is what H2g built it for. |
| 3. Levers | Re-derived with H2h's unchanged transform (`h2h_cmc_levers.py`, iterated to a fixed point, 0 differences). APB +15.56 / +14.84 mm (was +8.42 / +10.56), FPL +5.93 / −6.73 (was −0.85 / −10.27), OP +9.80 / +1.45 (was +2.80 / −2.88). T-M1 still passes, by construction. Not tuned. |
| 3. Tests | **T-M1 passes. The other thumb tests still fail, but every thumb strength moved towards measurement.** Pinches without restraint: 0.00 / 0.00 / 0.00 → 0.54 / 1.10 / 0.69 kg. With the CMC free the pads now meet, and the CMC deflects 0–1.2 of Cooney's SD (was 3–5). T-P3: 1 → 3 of 10 cells within 1 SD. T-P4: 5,514 → 9,392 N² (−1.95 → −1.45 SD). T-P5: 2,227 → 3,638 N² (−1.89 → −1.58 SD). `valerio2024`: +2.5 to +10.0 → +2.7 to +10.4 SD (this test measures the cadaver law, not the axes). |
| 3. Why they still fail | (1) The thumb MCP's sideways balance is 3.6× short in the tip pinch; its axis is judged, square to the flexion axis. (2) CMC flexion is still 1.6–2.0× short (was 4.8×). (3) The index binds the tip and key pinches: its extensors are at their ceiling, as in T-F2. This is unchanged and not the thumb's doing. (4) The CMC's cadaver restraint is 2–6× softer than living thumbs. |
| 4. The H2 grasp curl | **No re-run needed for this change.** Its start binds on the ring and little fingers' FDS, and the handle has no thumb contact. |
| Default | **H1 stays the default.** No H1 number moved. No test was loosened. |

## 1. Crisco's CMC axes as the papers define them

### 1.1 The definition (read in full this round)

- **The frame** (`crisco2015`, Methods):
  - "the principal directions of curvature for the articular surfaces of each trapezium were used to construct bone-fixed coordinate systems";
  - "the positive x-axis was volar, the positive y-axis was proximal, and the positive z-axis was radial";
  - "the inflection point of the saddle-shaped surface defined the origin";
  - "The X-Z plane was referred to as the trapezial articular plane."
  - No metacarpal frame is used. MC1's motion is given as helical axes relative to the trapezium, from CT at the extremes of motion.
- **The frame's construction** (`halilaj2013`, section 2.2; 24 healthy dominant hands, 12 M, 12 F):
  - a fifth-order polynomial is fitted to each traced articular surface, and its saddle point is the origin;
  - the mean principal directions within 3 mm of it are "i for the ulnar-radial axis and k for the dorsal-volar axis";
  - Z_TPM = i_TPM "running in a ulnar-to-radial direction", Y_TPM = Z_TPM × k_TPM "distal-to-proximal", X_TPM = Y_TPM × Z_TPM "dorsal-to-volar";
  - FE is "rotation about the trapezial-fixed Z_TPM", an axis that "pierces the TPM";
  - repeatability 0.7 (0.7)° and 0.2 (0.1) mm; between subjects 3.1 (2.7)° and 0.9 (0.5) mm.
- **The axes** (`crisco2015`, Results; 44 adults, 20 M, 24 F, 18–75 y):

| Axis | Orientation | Place | Bone |
|---|---|---|---|
| FE | 63 (SD 13)° radial of the dorsal (−X) axis, elevated 21 (13)° proximally out of X–Z | pierces X–Y 3.1 (1.9) mm proximal and 2.1 (1.6) mm dorsal of the origin | "located in the trapezium" |
| AA | 4 (11)° from volar (+X) towards ulnar, elevated 25 (14)° distally | pierces Y–Z 9.2 (2.0) mm distal and 0.6 (1.5) mm ulnar | "located in the metacarpal" |
| Between | 124 (19)° (56° as lines), 9.2 mm at their closest | | |

- **`hollister1992`** (abstract, seven cadaver thumbs, an axis finder): "The flexion-extension axis is located in the trapezium and the abduction-adduction axis is in the first metacarpal. These axes are fixed, are not perpendicular to each other or to the bones, and do not intersect."
  - No numbers; used as a check of which bone each axis pierces.
  - No other measured CMC axis is in the registry.

### 1.2 The CT frame is built as defined

- **The construction.** `digit_joints.py` lays y against the trapezium patch's outward normal, z along the saddle's concave direction, and x = y × z turned volar.
- **It matches Halilaj's definition.** On the CT trapezium the concave direction is the one that runs ulnar–radial in the thumb's own terms. The FE axis lies along it, through the centre of the convex arc, inside the trapezium. That is Halilaj's i_TPM.
- **The axes' angle checks out.** The azimuths and elevations in `CRISCO` give 126° between the axes, against the paper's 124°; reversing one elevation would give 106°.
- **So the frame stands.** It is the frame H2e corrected.

## 2. Where the model laid the axes, and the fix

### 2.1 The check (`tools/research/h2i/h2i_cmc_axes.py`)

1. The atlas bones are the ones the builder uses: the trapezium FJ3388 at its adopted carpal pose (`carpus_seating_jr15.json`) and MC1 FJ3350 moved with the capitate. Both are in the world frame as `atlas.rs` gives it.
2. Does each axis pierce its bone? The line is sampled every 0.25 mm over ±25 mm, and each sample is tested for lying inside the closed surface.
3. Crisco's frame and axes are laid on each CT trapezium as `digit_joints.py` lays them. They are then carried onto the atlas trapezium by a least-squares similarity of the CT bone onto it:
   - the closed form of `umeyama1991`'s problem, solved by unit quaternions;
   - iterated over nearest neighbours, as in `besl1992icp`;
   - started from the four proper alignments of the principal axes, and the best kept.

   The model's axes are then read in Crisco's own terms in each carried frame.

| Registration | P1 (F 39 y) | P2 (M 38 y) | P3 (F 29 y) |
|---|---|---|---|
| RMS, mm (the other three starts) | 1.57 (1.74–1.82) | 1.59 (1.72–1.89) | 1.58 (1.74–1.90) |
| Scale | 1.031 | 0.926 | 0.963 |
| Weight in the default (the sexes equal) | 0.25 | 0.50 | 0.25 |

The three carried frames agree with one another to 1.7–4.9° (FE) and 0.08–0.58 mm (FE lines), with the origins 0.26–0.92 mm apart. The registration's own spread is a fraction of Crisco's.

### 2.2 Before and after (measured)

| | Crisco 2015 | Model before (H2c–H2h) | Model now |
|---|---|---|---|
| FE azimuth / elevation, deg (P1, P2, P3) | 63 (13) / 21 (13) | 67.3, 70.5, 65.5 / 22.0, 20.0, 21.5 | 61.7, 65.1, 60.0 / 21.6, 20.3, 21.4 |
| FE pierces X–Y: x / y, mm | −2.1 (1.6) / +3.1 (1.9) | +6.80, +6.00, +6.86 / −0.25, −1.19, −1.07 | −1.89, −2.18, −1.77 / +3.10, +2.95, +2.94 |
| AA at the zero: azimuth / elevation, deg | 4 (11) / 25 (14) | 9.7, 12.2, 7.3 / 17.2, 22.6, 20.2 | 3.4, 6.0, 1.0 / 21.2, 27.1, 24.4 |
| AA pierces Y–Z: y / z, mm | −9.2 (2.0) / −0.6 (1.5) | −8.52, −9.87, −9.19 / +4.39, +2.78, +4.03 | −8.16, −9.28, −8.64 / +0.16, −1.25, −0.08 |
| FE inside the trapezium (seated) | yes | no: 0.95 mm outside | 13.75 mm (3.4 mm deep) |
| FE inside MC1's base (atlas posture) | no | 4.0 mm | 6.75 mm (see 2.4) |
| AA inside MC1 | yes | no: 1.20 mm outside | 9.25 mm (3.8 mm deep) |
| Axes apart, as lines / at their closest | 56 (19)°, 9.2 (2.5) mm | 54.1°, 10.6 mm | 54.0°, 9.7 mm |
| Conjunct rotation per unit FE / AA | 0.358 / 0.423 | 0.363 / 0.425 | 0.358 / 0.422 |

**Reading.**
- **Before, the place was beyond the spread.** The FE axis lay 8.1 mm from where Crisco puts it on this trapezium: 8.5 mm volar (5 SD) and 4 mm distal (2 SD). The AA axis lay 4.7 mm off (z: 3 SD). So the placement was fixed.
- **The directions were already within Crisco's SD.**

### 2.3 The fix (derived; builder and table)

- **The table.** `h2i_cmc_axes.py --write` writes `models/ct/andreassen2026/thumb_cmc_on_atlas_trapezium.json`.
  - It holds, per CT hand and as their mean, the trapezial frame, the FE axis and the AA axis at the neutral, in the atlas trapezium file's own millimetres.
  - Each hand's sex and age are kept. The mean weights the sexes equally (P2, the man, 0.5; P1 and P3 0.25 each).
  - `--check` compares the file with a fresh run; it matches.
- **The builder** (`CmcOnTrapezium` in `crates/arm_builder/src/hand.rs`, `[hand.thumb] cmc_axes`) lays the frame and both axes through the trapezium's carpal seat and the atlas's world transform.
  - If a carpus round re-seats the trapezium, the axes move with it.
  - The second-metacarpal path is kept only to report the old placement (build note: 5.1° and 8.1 mm).
- **What follows from the frame is unchanged in method.** The CMC's zero is still the ISB neutral (MC1's frame on the trapezium's). The atlas posture is now at CMC flexion 12.8°, abduction −12.3° and rotation −4.1° (was 7.7°, −11.0°, −9.9°).

### 2.4 MC1's base on the trapezium (for the carpus lane)

- **The two bones overlap.** At the posture the atlas draws, 20 of MC1's 93 base vertices lie inside the **seated** trapezium, up to 3.37 mm deep. As drawn, the two bones are 1.85 mm apart.
- **The cause.** Carpus round 1 and joint round 15 re-posed the trapezium (7.0 mm, 23.2°), while MC1 moves only with the capitate. That is also why the FE axis, now inside the trapezium, crosses MC1's base at the atlas posture.
- **Through the range.** Turning about the new axes, the overlap stays 2.7–4.1 mm deep over ±30° of FE and AA (1.2 mm at +30° of abduction). About the old axes it ranged from 0 to 5.15 mm.
- **What to do.** The H2 CMC has no bone contact, so no test reads this. But MC1 should be seated on the trapezium where the carpus seat puts it. That is a question for the carpus lane.

## 3. The H2h evidence: abductor pollicis brevis's "adducting" line

H2h found that the donor's lines, taken about the model's axes without pulleys, gave APB an adducting lever (−15.8 mm), and it suspected an axis error like H2e's.

- **The line H2h used** is the segment H2g laid across the CMC's axial rotation. Its proximal point is the donor's origin expressed in the donor's MC1 frame (`h2g_thenar_map.py`, `proximal`) and laid at the model's CMC zero. So the line's lever about the long axis is the donor's, whatever the posture.
- **The muscle's real origin in the model** is the path's first point: the same donor origin, mapped by the hand's bones.

| Muscle | Laid point vs own origin round MC1's long axis, deg (old / new posture) | Lever, laid line: old axes; new axes (FE / AA, mm) | Lever, own line: old axes; new axes | Smutz's sign |
|---|---|---|---|---|
| Abductor pollicis brevis | +73.2 / +67.4 | −1.5 / −14.9; +5.1 / −13.2 | +20.0 / +1.8; +26.8 / +3.4 | + / + |
| Opponens pollicis | +79.0 / +73.3 | −0.5 / −6.4; +6.0 / −5.1 | +10.8 / −1.7; +17.5 / +1.3 | + / + |
| FPB superficial | +65.1 / +59.2 | −1.5 / −18.7; +4.2 / −18.0 | +22.5 / −4.7; +28.5 / −3.9 | + / + |
| FPB deep | +76.3 / +70.5 | −4.6 / −19.3; +0.6 / −18.3 | +13.8 / −8.1; +19.4 / −6.5 | + / + |
| Adductor, oblique | +72.6 / +66.8 | −9.8 / −27.2; −4.4 / −25.8 | +9.2 / −14.6; +14.6 / −12.6 | + / − |
| Adductor, transverse | +57.4 / +51.5 | −13.1 / −32.8; −8.0 / −33.0 | +11.9 / −21.9; +16.8 / −20.9 | + / − |
| FPL | +68.1 / +63.2 | −0.1 / −17.6; +4.6 / −16.0 | +1.8 / −9.8; +5.6 / −7.5 | + / ~0 |

(At the atlas posture of each model.)

**Reading.**
- **The laid line's posture is the donor's.** The laid point sits 52–79° round the long axis from the real origin: the donor's thumb was in another CMC posture relative to her hand. So the laid line's FE and AA levers say nothing about the axes. APB's "adduction" is that turn.
- **The muscles' own lines behave.** About them, APB, opponens and FPB flex in every case, and APB abducts.
- **H2g's pulleys stay.** The straight lines' abduction levers for FPB and opponens stay small or negative, where Smutz measured +10.5 and +4.8 mm. That is H2g's reason to keep the pulleys, and it stands.
- **The laid line also enters H2h's transform**, as the force direction F in the offset term (c − p) × F.
  - With the axes placed right, the offsets shrink: c is 4.1 mm from the FE axis and 5.8 mm from the AA axis (was 9.7 and 7.3). So F matters less.
  - Section 6 gives the variant with the own line.

## 4. The levers, re-derived (not tuned)

- **How.** H2h's transform was rerun on the corrected axes with a new option, `h2h_cmc_levers.py --write models/arm/spec.toml`, then the model was rebuilt. This was repeated to 0 differences at 0.05 mm, because EPL, EPB and APL follow their own pulleys.
- **What changed.** Only the axes; neither the method nor any other input.

| Muscle | Smutz F / A | H2h (old axes) | **H2i (new axes)** |
|---|---|---|---|
| FPL | +14.30 / +0.20 | −0.85 / −10.27 | **+5.93 / −6.73** |
| EPL | −8.07 / −9.50 | −17.49 / −9.50 | **−13.14 / −5.75** |
| EPB | −13.00 / +3.20 | −6.16 / +3.49 | **−3.48 / +5.96** |
| APL | −7.17 / +10.50 | −3.57 / +3.82 | **+2.30 / +8.54** |
| AdP oblique | +32.00 / −18.80 | −8.76 / −32.17 | **−1.69 / −28.13** |
| AdP transverse | +32.00 / −18.80 | −7.96 / −29.50 | **−1.24 / −25.37** |
| OP | +12.90 / +4.80 | +2.80 / −2.88 | **+9.80 / +1.45** |
| APB | +3.93 / +16.50 | +8.42 / +10.56 | **+15.56 / +14.84** |
| FPB superficial | +13.50 / +10.50 | +9.52 / +4.43 | **+16.32 / +8.52** |
| FPB deep | +13.50 / +10.50 | +8.16 / +2.02 | **+15.12 / +5.87** |

All values in mm, about the model's Crisco FE / AA axes at the CMC's zero.

- **T-M1** projects them back onto Smutz's axes and passes (every muscle within 0.01 mm).
- **The thenar muscles and FPL now all flex about Crisco's axis.** The adductor's flexion is small because its moment lies mostly along the abduction axis.
- **R41a's sizes** were already applied in H2h (APB 1.03, FPB 0.99, OP 1.63, ADM 1.40, FDM 0.78 cm²; AdP 4.00 cm²). Nothing to change.

## 5. Every thumb test, before and after (measured)

"Before" is the base at `dc2af0ef`, run this round. Some numbers moved in the merges since H2h's report: the free tip pinch went from 0.53 to 0.62 kg, and T-P4 from 5,403 to 5,514 N². "After" is the final model, with the base merged.

| Test | Measured | Before | After | Verdict |
|---|---|---|---|---|
| T-M1, `moment_arms_by_excursion_lie_within_the_measured_spread` | Smutz within 2 SD | passes | passes | pass |
| CMC axes apart (`hand_h2.rs`) | 56 (19)°, 9.2 (2.5) mm | 54.1°, 10.6 mm | 54.0°, 9.7 mm | pass |
| Conjunct rotation per unit FE / AA | 0.358 / 0.423 | 0.363 / 0.425 | 0.358 / 0.422 | pass |
| Thenar pronation (H2g) | donor's band | inside | inside | pass |
| Tip pinch, CMC free | 5.80 (2.16) kg | 0.62 kg, pads 14.2 mm apart | **0.96 kg** (−2.24 SD), pads meet, index contact 91° from its pole | fail |
| Palmar pinch, CMC free | 7.50 (2.29) kg | 1.87 kg, pads 16.4 mm apart | **0.74 kg** (−2.95 SD) | fail |
| Key pinch, CMC free | 8.45 (2.35) kg | 0.91 kg, pads 43.9 mm apart | **0.69 kg** (−3.30 SD) | fail |
| Pinches, no restraint (H2g's LP) | | 0.00 / 0.00 / 0.00 kg | 0.54 / 1.10 / 0.69 kg | reported |
| The CMC's deflection in the free pinches, flexion | Cooney SD 13° | −41.0, −58.6, −53.6° (−3.2 to −4.5 SD) | −3.9, −15.6, 0.0° (−0.3 to −1.2 SD) | reported |
| T-P3, `valerocuevas2003` Table 3, 10 cells within 1 SD | key 11–65 N, opposition 11.5–56 N | 1 of 10 | **3 of 10** | fail |
| T-P4, `li2004block`, area | 20,628 (7,747) N² | 5,514 (−1.95 SD) | **9,392 (−1.45 SD)** | fail |
| T-P4 by direction: flexion / abduction / extension / adduction | figure only | 61.9 / 37.9 / 31.6 / 11.8 N | 66.7 / 69.8 / 41.6 / 43.0 N | printed |
| T-P5, area after the median block | 10,700 (4,474) N² | 2,227 (−1.89 SD), 40.4 % kept | **3,638 (−1.58 SD), 38.7 % kept** (51.9) | fail |
| T-P5 falls: flexion / abduction / extension / adduction | 33.5 / 41.2 / 21.2 / 17.3 % | 45.0 / 54.2 / −0.9 / 28.0 | 15.5 / 74.7 / −6.1 / 47.1 | printed |
| `valerio2024`: flexion / abduction / adduction / extension | 0.10 / 0.20 / 0.12 / 0.24 rad | 0.373 / 0.429 / 0.622 / 0.440 (+9.1, +2.5, +10.0, +3.3 SD) | 0.393 / 0.444 / 0.642 / 0.466 (+9.8, +2.7, +10.4, +3.8 SD) | fail |
| `li2003thumbmotor` IP report, CMC free: F / E / Ab / Ad | 104.8 / 26.0 / 59.9 / 48.4 N | 2.3 / 16.6 / 31.6 / 3.8 | 17.4 / 18.8 / 34.8 / 12.5 | reported |
| T-F2, index fingertip (not the thumb) | | palmar 37.3, medial 2.2, dorsal 4.1 N | unchanged | fail |

**The APB direction.** About the model's axes, APB's prescribed levers are +15.56 mm of flexion and +14.84 mm of abduction. Its own anatomical line gives +26.8 / +3.4 mm. It abducts in both.

**T-P3 by cell** (N, CMC free; SD distance in brackets):

| Posture | Dorsal | Palmar | Distal | Medial | Lateral |
|---|---|---|---|---|---|
| Key, before | 3.9 (−3.21) | 4.0 (−2.35) | 31.4 (−1.21) | 1.2 (−2.57) | 5.7 (−2.88) |
| Key, after | 15.3 (+1.97) | 23.3 (−1.40) | **50.7 (−0.51)** | 10.2 (−1.42) | 14.2 (−1.11) |
| Opposition, before | 8.4 (−1.13) | 15.0 (−1.20) | **29.6 (−0.78)** | 0.9 (−2.87) | 6.0 (−1.42) |
| Opposition, after | 16.0 (+1.66) | **28.9 (−0.70)** | **22.5 (−0.98)** | 7.4 (−1.92) | 8.6 (−1.30) |

Bold cells lie within 1 SD. The dorsal cells now overshoot.

**`valerio2024` moved slightly away.** The laws are unchanged. The FE axis now lies about 41 mm from the MCP (was 39.2), so the same load at the head asks a larger moment of the same cadaver law.

## 6. Why the tests still fail, with the axes placed right

From the by-coordinate diagnostics (the tip pinch at its norm's 56.9 N; the other pinches alike):

1. **The thumb MCP's sideways balance.** It asks +3.10 N·m, and the muscles give +0.85 (3.6× short; before, 3.0×).
   - The MCP's abduction axis is a judgement: square to the flexion axis (`thumb.md`).
   - Its measured place (`hollister1995`, abstract only) is H2h's item 2.
   - In the tip and palmar pinches the posture search ends at that coordinate's chosen ±10° limit.
2. **CMC flexion.** It asks +4.96 N·m, and the muscles give +2.97 (1.7× short; before +0.99, 4.8×). The palmar pinch is 2.0× short and the key pinch 1.6×.
3. **The index binds the tip and key pinches.**
   - Holding any index coordinate raises the tip pinch from 5.3 to 7.2–9.7 N; holding a thumb coordinate changes nothing.
   - The index's extensor digitorum (33 of 33 N) and extensor indicis (35 of 35 N) are at their ceilings, and its MCP deviation sits at its chosen ±20° limit.
   - This is T-F2's medial and dorsal shortfall, which belongs to the forearm-extensor lane (R26b).
4. **The CMC's restraint** (`kalshoven2024`'s cadaver law) is 2.7–10.4 SD softer than `valerio2024`'s living thumbs (H2h's item 3).

None of these is an axis placement. No lever was changed to pass.

**A variant, not adopted.** H2h's transform can take its force direction from the muscle's own origin (`h2h_cmc_levers.py --own-line`; section 3).
- About the new axes it gives APB +17.86 / +11.09, OP +12.87 / −3.65, FPB +18.99 / +4.40 and +17.52 / +2.29, AdP +0.82 / −31.46 and +1.93 / −29.48, and FPL +7.05 / −8.98 mm. EPL, EPB and APL are unchanged.
- No lever changes by more than 5.1 mm.
- Its thumb tests were not run.
- Which line belongs in the transform is a real question for the lead. The laid segment is the force the model's path applies across the axial rotation. The own line is the muscle's anatomical line in the model's posture, which is what Smutz's levers described.

## 7. The H2 grasp curl

**Not re-run, and it does not need re-running for this change.**
- The curl stops at t = 0 on the ring and little fingers' FDS, DI1, DI2 and the lumbricals (H2h).
- The H2 handle has no thumb contact (`hand_h2_curl.rs`, `crates/biomech_arm/src/hand/handle.rs`).
- The CMC axes and thumb levers change only the thumb's own balance against gravity, which did not bind.
- Re-run it when the finger lane changes the FDS slips.

## 8. For the owner, the lead and other lanes

- **Lead (a real question):** which line should H2h's transform take for F (section 6): the laid segment (as now) or the muscle's own origin? With the axes placed right, the difference is at most 5.1 mm per lever.
- **Carpus lane:** the seated trapezium overlaps MC1's base by up to 3.4 mm at the atlas posture (section 2.4). The CMC frame now rides on the trapezium's seat, so a re-seat moves it with the bone. MC1 should be seated with it.
- **The sex rule (owner, 2026-11-29):** this round's table weights the sexes equally. The CT digit table it builds on (`digit_joints_h2.json`, R22c's method: link lengths, joint axes, the old in-second frame) still takes the plain mean of the three hands (2 F, 1 M). That table is for whoever owns `digit_joints.py`.
- **Next for the thumb:** the MCP's sideways axis (item 1), the CMC's living restraint (item 4), the index's extensors (R26b).

## 9. Checks

**Hand tests** (measure profile, `hand_h2` and `hand_h2_grip`, after the final merge):
- **`hand_h2`:** 11 passed, 1 failed: T-F2, with unchanged numbers.
- **`hand_h2_grip`:** 6 passed, 5 failed: the pinches, T-P3, T-P4, T-P5 and `valerio2024`. All five are measured misses, none loosened, and the same five as before the round.

**Workspace tests** (`cargo test --workspace --profile measure --no-fail-fast`, after the final merge): **1,484 passed, 24 failed, 124 ignored.**
- **6 are the hand's**, all failing before this round too: the 5 above and T-F2.
- **18 come from the base.** arm.json differs from the base only in its `hand` key (the thumb's bodies, tendons and muscles), and none of these tests builds the H2 hand:
  - wrist strength ×3 (`wrist_strength_compared_with_measurements`, `…_each_man_of_holzbaur_2007`, `…_every_isometric_study_of_men`);
  - carpus round 5's three new measured tests (`wrist_deviation_moments_at_delp_1996_s_three_positions…`, `wrist_deviation_strength_compared_with_delp_1996…`, `wrist_flexion_moment_at_40_degrees…`);
  - fibre lengths ×2 (`fibre_lengths_stay_within_reach…`, `shoulder_fibre_lengths…`);
  - ECU's deviation arm (`ecu_deviation_moment_arm…loren_1996`);
  - `elbow_strength_compared_with_frey_law_2012`;
  - `grip_strength_against_measurement_and_the_flexed_wrist`;
  - `a_held_weight_needs_a_squeeze_the_finger_flexors_make` (H1);
  - `the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest`;
  - the bias-corrected CT windows ×2 (`the_carpal_spaces…`, `the_distal_radioulnar_space…`);
  - the ulnar strains ×2;
  - `every_lab_renders_as_a_whole_window` (headless desktop: `shot.time > 0.0`, environmental).
- **Before the final merge** the same run gave 1,468 passed and 32 failed. Q1's quote re-pins on the base then cleared 11 lab and chapter-quote failures, and carpus round 5 added its 3.

**Other checks:**
- `cargo clippy --profile measure -p arm_builder -p biomech_arm --all-targets -- -D warnings`: clean.
- rustfmt on `hand.rs`.
- `arm_builder --check`: passes (exit 0) after the final rebuild.
- `arm_builder --volume --check`: not run; the thumb is not in the volume.
- `python3 -I tools/research/h2i/h2i_cmc_axes.py --check`: the table matches.
- `python3 -I tools/research/h2h/h2h_cmc_levers.py --check models/arm/spec.toml`: 0 differences.
- `python3 tools/book/sources.py check`: ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- Proofs: not touched.

**Build:** the measure profile only. The book's WebAssembly tree under `target/` was removed after the last book build.

## Sources

**Used, already registered:**
- `crisco2015` (Methods and Results re-read; entry updated);
- `halilaj2013` (now read in full; entry raised from "registry");
- `hollister1992` (abstract re-read; entry updated);
- `andreassen2026data`, `smutz1998`, `valerocuevas2003`, `mirakhorlo2016data`, `kalshoven2024`, `valerio2024`, `li2004block`, `li2003thumbmotor`, `cooney1981`, `massywestropp2023`, `nataraj2015`, `umeyama1991`, `besl1992icp`, `wu-isb-upper-limb-2005`, `hollister1995`.

**New sources:** none.
