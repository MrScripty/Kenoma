# Shoulder round 5: the middle serratus on its measured origin, infraspinatus on its measured footprint (lane E)

Written 2026-11-19 on `worktree-agent-a3a35328ae9dfa7d4`, base `feature/accurate-arm-baseline` at 09df3058 (shoulder round 4), merged with 787ed9e4 (joint round 10) before the checks. It follows `shoulder-round4.md`, `shoulder-round3.md`, `r21a-serratus-fibres.md`, `r21b-cuff-meshes.md` and `r18c-shoulder-joints.md`. One helper agent did the literature search for items 2, 3 and 4. Its findings are cited below by source.

*Plain words.* **Optimal fibre length**: the fibre length at which a muscle pulls hardest; "0.96 of optimal" is 96 % of it. **Footprint**: the area on bone where a tendon attaches. **Capsule band**: the strip of bone between the joint cartilage and the cuff's footprint, where the joint capsule attaches. **Moment arm** (leverage): how far a muscle's line passes from a joint's axis; its sign says which way it turns the joint. **Kinematic rhythm**: the rule that turns the shoulder blade by a fixed share of the arm's elevation.

## Summary

| Item | Result |
|---|---|
| 1. Upper and middle serratus origins | **Built, from `kleinbreteler1996` via `veeger2024-4tu`, with round 4's landmark map.** The middle part now sits at the **measured 1.09** of optimal at the side (was 0.95). Its tendon is 7.0 mm, against Klein Breteler's 0–11 mm, and its fibres run 0.90–1.09 over the ranges. The upper part's origin is mapped too, but its path at the side is 54.8 mm, and the measured 0.89 needs about 72 mm. The cadaver's own straight span is shorter than its fibres, so a line cannot carry it. The upper part keeps the middle-of-range rule: **0.70** at the side (was 0.73). |
| 2. Infraspinatus footprint | **Built.** It is sized to the shoulder-weighted mean of five series, **24.6 × 12.8 mm** (n 144). The area that results, 255 mm², checks against the four area series (mean 242 mm², n 118). It is placed on the greater tuberosity's facets, **5.2 mm** from the cartilage at the front and **8.9 mm** at the back (`momma2018`: 5.2 and 8.3). Its parts' bands are cut along the footprint's length, front first, because the upper fibres reach the highest impression (`mochizuki2008`). Both tendons are positive (9.3 and 34.3 mm). Moment arms barely move: the wrong signs are still 2 (girdle fixed) and 3 (girdle moving), and the upper part's abduction leverage at 28° is 9.4 mm fixed (was 8.6) and **2.7 mm moving (was 8.0)**, against 13.4 measured. |
| 3. Lesser-tubercle wrap for subscapularis | **Tried, not built.** A cylinder about the humerus's long axis under the footprint, added after the head's sphere, never engages: the shaft cylinder ends below the sphere. Raised to the head's centre, it fails ("a path point lies inside the wrapping obstacle"), because the sphere's lower half lies inside it. Alone, without the sphere, the lines pass up to 17.6 mm into the head. The lines still pass up to **11.3 mm** into the humerus. The deep points are where the lines wrap under the head's sphere through the solid neck. The fix needs one obstacle that joins the head's sphere to the metaphysis's cylinder (section 3). |
| 4. Shoulder strength | **Causes found and measured; nothing changed** (no measured basis for a change was found). Holzbaur, fixed girdle: abduction **0.51**, adduction **1.20**. Moving girdle: 0.60 and 1.21. Hughes, moving girdle: mean 1.12, abduction at 60° **0.99**, adduction at 60° 1.26. The causes, in order of size: (a) at 60° of abduction Holzbaur's men are **1.6 times** as strong as Hughes's, and the model matches Hughes's; (b) the long head of triceps, driven as a prime mover, gives 15.7 N·m of the fixed girdle's 88.6 N·m of adduction (activation not measured); (c) the front and rear deltoid have 7.6 and 0 mm of abduction leverage at 60°; (d) with the girdle moving, the kinematic rhythm credits the shoulder blade's own muscles with 22 N·m of abduction. No shoulder co-contraction data was found. |
| 5. Re-check and default | **The default stays `Girdle::Fixed`.** Unchanged: 3 wrong Ackland signs moving (2 fixed); the rest posture (clavicle retraction −1.44 SD) and the interim 0.20 tilt; supraspinatus 0.42–1.47 moving and **0.38 fixed** (fails). The moving-girdle whole-arm task passes; its passive release is **3.29 J** (round 4: 3.13). The fixed-girdle whole-arm numbers are re-measured. Section 5 lists what blocks the change. |

## 1. Upper and middle serratus origins (`tools/research/shoulder5/serratus_origins.py`, 17 of 17 values match)

**Method.** This is round 4's map: a similarity fit of the seven landmarks that Klein Breteler's Delft parameter file `l1091_2024.dsp` holds (IJ, SC, AC, GH, AA, TS, AI; scale 0.902, RMS 11.8 mm). It is applied to the PCSA-weighted centre of each division's rib nodes. Cited as `kleinbreteler1996` through the CC0 deposit `veeger2024-4tu` (doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1). The archive is read in memory and never extracted.

| | Middle (parts 4–9) | Upper (parts 10–12) |
|---|---|---|
| Rib nodes (dsp) | 138, 141, 144, 147, 150, 153 | 156, 159, 162 |
| Cadaver: straight span, rib centre to scapular centre | 12.51 cm | 6.43 cm |
| Mapped origin, world (mm) | (118.3, 1287.2, 106.6) | (88.2, 1328.8, 88.3) |
| Elliptic radius on the gliding surface; bearing from forward | 0.96; 72° | 0.97; 84° |
| Atlas origin it replaces, distance (from the provenance) | 36.6 mm | 11.9 mm |
| Moved out onto the gliding surface by the builder's rule | 8.2 mm | 6.6 mm |
| Mapped scapular end, from the model's insertion | 26.7 mm | 13.8 mm |
| Straight to the model's insertion, atlas pose | 114.1 mm | 58.7 mm |

**Result** (build report; girdle moving, rigid tendon):

| Part | Path over the ranges (mm) | At the side (mm) | Tendon (mm) | Fibres over the ranges | At the side | Measured at the side | Deepest inside the ribs |
|---|---|---|---|---|---|---|---|
| middle, round 4 | 95.1–107.8 | 100.2 | 1.0 | 0.90–1.01 | 0.95 | 1.09 | 5.5 mm |
| **middle, now** (`[operating.serratus_middle]`, measured) | 101.0–123.2 | **122.8** | **7.0** | **0.90–1.09** | **1.09** | 1.09 (0.90–1.23) | 6.8 mm |
| upper, round 4 | 55.9–92.3 | 57.8 | 1.0 | 0.71–1.12 | 0.73 | 0.89 | 3.1 mm |
| upper, now (middle of range) | 52.4–95.6 | 54.8 | 1.0 | 0.67–1.15 | **0.70** | 0.89 (0.81–1.03) | 3.5 mm |

- **The middle part works where it was measured.** Its tendon is 7.0 mm. Klein Breteler's tendon lengths for parts 4–9 are 0–11 mm (mean 5.3; muscle length less fibre). New test: `the_middle_serratus_works_where_klein_breteler_measured_it` holds 1.08–1.10 at the side and a tendon of 0–11 mm.
- **The upper part cannot.** Set at 0.89 at the side, the builder refuses: "its path is 54.8 mm long at the side, too short for fibres at 0.89 of optimal length and the shortest tendon".
  - In the cadaver the straight span of parts 10–12 is 64.3 mm (58.0 mm mapped). That is already shorter than their fibres at her posture (0.89 × 8.47 = 7.5 cm). Her muscle length is 7.4 cm.
  - The upper digitations curve over the first ribs onto the costal surface of the superior angle, which a straight line plus the gliding surface's section cannot follow (judgement).
  - `[operating.serratus_superior]` (0.89) is recorded in `spec.toml` and the register, marked unused. The part keeps `operating = "middle"`, and `spec.toml` says why.
- **The mapped origin moved the upper part's operating point down** (0.73 to 0.70) and its excursion up (52.4–95.6 mm). It is kept because research beats the atlas.
- **The insertions are still the atlas's.** The middle part's mapped scapular end lies 26.7 mm from the model's insertion (heights 0.3–0.8 of the medial border). Mapping the insertions too was not asked; it is listed for the owner.

## 2. The infraspinatus footprint

### 2.1 What the studies measured (helper's search; read depth as stated)

| Source | Length (AP), mm | Width (ML), mm | Area, mm² | Subjects | Read |
|---|---|---|---|---|---|
| `mochizuki2008` | 32.7 | 10.2 | — | 26 of 113 shoulders, 64 cadavers | abstract |
| `curtis2006` | 29 (maximum) | 19 (maximum) | — | 20 fresh-frozen | abstract |
| Lumsdaine 2015 | 22.6 medial edge; 25.4 lateral edge | 12.0 (2.7) | 294.9 (74.1) | 43 shoulders, 27 Genelyn-embalmed donors, 74.9 y, 56 % men | abstract |
| Wegmann 2026 | 20.05 (4.61) | 13.81 (2.12) | 231.9 (54.4) | 28 shoulders, 14 formalin donors (8 M, 6 F), 77.2 y | full (CC BY-NC) |
| Dizon 2023 | 17.20 (3.20) | 10.72 (1.59) | 215.5 (46.4) | 27 formalin limbs | full (CC BY-NC-ND) |
| `dugas2002` | — | — | 176 (40) | 20 fresh-frozen, digitiser | abstract |

**Means weighted by shoulders** *(our arithmetic)*:

- length: (32.7·26 + 29·20 + 25.4·43 + 20.05·28 + 17.2·27)/144 = **24.6 mm**;
- width: likewise **12.8 mm**;
- area, from the four area series: **241.6 mm²** (n 118).

Two of these readings are judgement. Lumsdaine's lateral edge is taken as the length, and Wegmann's "height" and "width" are taken as AP and ML.

**Location.**

- No study puts the insertion on the head's cartilage. The capsule attaches between the cartilage and the cuff.
  - `momma2018` (full; 9 formalin shoulders): the capsule band is 5.2 (0.3) mm wide at the supraspinatus's posterior edge, where the infraspinatus begins, and 8.3 (0.5) mm at the infraspinatus–teres minor border.
  - `nimura2012` (abstract): 3.5 to 9.1 mm.
- The superior tendinous part curves forward to the anterolateral highest impression (`mochizuki2008`). The footprint covers the posterior superior facet and the whole middle facet (Minagawa 1998, Nozaki 2015; abstracts).

### 2.2 The placement (`tools/research/shoulder5/infraspinatus_footprint.py`, 13 of 13 values match; output `models/arm/footprints/infraspinatus-measured.json`)

1. **Start.** Van Beesel's patch as round 4 carried it onto the atlas humerus (`vanbeesel2025-cuff.json`, CC BY 4.0, attribution carried into the new file).
2. **Size.** Stretched in its own plane to 24.6 × 12.8 mm and projected back onto the bone, repeated until the size settles. Each cell's area follows the stretch.
3. **The cartilage.** The head's articular surface is the largest connected set of atlas vertices that lie within 1.5 mm of the builder's head sphere (22.9 mm) and face radially (240 vertices). Two smaller sets of 67 and 28 vertices are tubercle bone that touches the sphere.
4. **Turn and slide.** Each turn in the patch's plane, from −60° to +60° in 5° steps, is tried. At each turn the patch is slid over the bone, away from the nearest cartilage, until no point lies within 5.2 mm of it. The turn kept is the one whose ends come closest to 5.2 mm (front) and 8.3 mm (back): **+25°**, slid 10.75 mm.
5. **Resample** to 1.5 mm cells (156).

| | Round 4 (not used) | Now |
|---|---|---|
| Size (mm) | 31.0 × 14.0 | **24.5 × 12.7** |
| Area (mm²) | 392 | **255** (measured mean 242) |
| Nearest cartilage, front / back end (mm) | 0.3 (it lay on the margin) | **5.2 / 8.9** (measured 5.2 / 8.3) |
| Centre from the head centre (mm) | 18.4 | 19.6 |
| Centre moved | — | 8.9 mm |

Running the script without `--write` reproduces the committed file byte for byte.

### 2.3 The parts on it

- **Bands along the length.** `insertion.footprint.bands_along_length = true` (new in `spec.rs`; `muscle_parts::along_length`). The parts' insertion bands are cut along the footprint's longest spread, front first. The superior part therefore ends on the front half, the highest impression's end, and the inferior part on the back half, the middle facet (`mochizuki2008`). Subscapularis is unchanged.
- **Build** (fixed girdle):

  | | Superior | Inferior |
  |---|---|---|
  | Band centre from the footprint's | 5.2 mm | 5.3 mm |
  | Path, atlas pose (mm) | 91.8 (was 98.5) | 119.3 (was 129.9) |
  | Tendon slack (mm) | **9.3** (was 15.5 on the atlas end) | **34.3** (was 43.7) |
  | Shoulder sphere radius (mm) | 20.5 (21.3) | 19.2 (22.0) |

  - Both tendons are positive. Round 4's failure came from the patch sitting on the head's margin, next to the origin's side.
  - No open source gives a measured infraspinatus tendon length. Blaker 2026 (full, CC BY) shows free cuff tendons under 15 mm only in a figure, and the 9.3 mm is under that.
- **Moment arms against `ackland2008`** (mm; at the angle of Ackland's largest; round 4 in brackets):

  | Part, motion | Fixed girdle | Moving girdle | Measured |
  |---|---|---|---|
  | infraspinatus superior, abduction at 28° | 9.4 (8.6) | **2.7 (8.0)** | 13.4 |
  | infraspinatus superior, flexion at 33° | 3.4 | 4.4 | 7.1 |
  | infraspinatus inferior, abduction at 75° | 4.9 (8.0) | −3.3 (−4.6), wrong sign | 10.9 |
  | infraspinatus inferior, flexion at 23° | 5.1 | 6.1 | −6.8 |

  - **Wrong signs:** 2 of 34 fixed and 3 of 34 moving, the same lists as round 4.
  - **More than 20 mm off:** 10 fixed and 13 moving, unchanged.
  - **The upper part's moving-girdle abduction leverage fell** from 8.0 to 2.7 mm. The footprint now lies lower and further out, and with the girdle at its rest posture the line passes nearer the joint centre. It is reported, not tuned.
- **Clearance.** The inferior part's deepest point in the humerus is 10.4 mm (was 10.6), where it wraps under the head's sphere. That is the same cause as subscapularis's (section 3).

## 3. A wrap over the lesser tubercle for subscapularis: tried, not built

**The anatomy** (helper's search):

- **The groove.** The bicipital groove is 9.9 mm wide and 4.3 mm deep, weighted by n (Song 2024, 3-D CT, n 111; Radošević 2025, n 85; Wafae 2010; Khan 2020; Baumann 2023). Its medial wall is at 55°.
- **The lesser tubercle.** It is about 4.3 mm high above the groove floor (taken from the groove's depth, judgement). Its apex is 24.4 (2.6) mm from the head's centre (Radošević 2025, 85 dry humeri).
- **The tendon.** It runs over the front of the head and the tubercle. Its uppermost fibres insert on the tubercle's upper margin and floor the groove (`gabardo2024`; Arai 2008, abstract).

**Where the lines go into the bone.**

- The middle part is 11.3 mm into the humerus at flexion 12°, rotation −92°. The inferior part is 11.3 mm in at flexion 91°, abduction 120°, rotation 8°.
- Both points are 17–26 mm from the insertion, where the line wraps the underside of the head's sphere (radius 20.1–20.9 mm). There the sphere lies inside the solid neck and metaphysis, and the bone stands 11 mm beyond it.
- The fault is the sphere below its equator, not a missing tubercle.

**What was tried** (`wraps` on the three parts; not committed):

| Wraps | Result |
|---|---|
| sphere, then the shaft cylinder under the insertion (`passes = anterior`, as the front deltoid's) | Builds. The cylinder (radius 13.4–20.2 mm) never engages, because the shaft cylinder ends below the sphere (cause 4: "the cylinder ends before the point"). Deepest 11.3 mm. |
| the same, with the cylinder reaching up to the head's centre | The build fails: "a path point lies inside the wrapping obstacle". The sphere's tangent point lies inside the cylinder. |
| the cylinder alone, up to the head's centre | Builds. The lines pass **17.6 mm** into the head above the cylinder. Worse. |

**What it needs.** One obstacle whose surface is the head's sphere above its equator and the metaphysis's cylinder below it, with the tubercle's prominence on the cylinder's front. This is a new `biomech::wrap` surface: the shortest path over a sphere joined to a cylinder. That is a change to a shared solver, outside this lane's files, so it is listed for the owner. The code added for the trial was removed.

## 4. Shoulder strength

### 4.1 Muscle by muscle at Holzbaur's 60° (new test `shoulder_strength_at_60_degrees_muscle_by_muscle`, atlas man unscaled, each muscle at 0.96)

| Muscle | Lever, fixed (mm) | Moment, fixed (N·m) | Lever, moving (mm) | Moment, moving (N·m) |
|---|---|---|---|---|
| deltoid acromial (middle) | 25.2 | 13.6 | 13.5 | 7.4 |
| supraspinatus | 17.5 | 7.3 | 7.7 | 3.8 |
| infraspinatus superior | 13.7 | 5.9 | 3.8 | 1.5 |
| biceps long | 10.2 | 3.4 | 4.3 | 1.4 |
| deltoid clavicular (front) | 7.6 | 1.8 | 8.1 | 2.1 |
| deltoid spinal (rear) | ~0 | <0.5 | −2.0 | −1.2 |
| trapezius (three parts), through the rhythm | — | — | 8.7–14.3 | 13.6 |
| serratus inferior, through the rhythm | — | — | 35.3 | 7.8 |
| **abduction, sum** | | **33.3** | | **38.2** |
| pectoralis major sternocostal | −32.2 | −26.4 | −30.3 | −24.8 |
| latissimus dorsi (three) | −14.8 to −46.3 | −19.1 | −15.2 to −57.0 | −21.6 |
| **triceps long** | −31.8 | **−15.7** | −23.4 | −10.3 |
| subscapularis (three) | −4.9 to −16.2 | −14.4 | −2.1 to −7.5 | −5.8 |
| teres major | −37.8 | −6.2 | −27.2 | −4.1 |
| **adduction, sum** | | **88.6** | | **89.2** |

### 4.2 The causes, weighed

1. **The two studies disagree with each other.**
   - At 60° of abduction, Hughes's young men raise the arm with 40 N·m and pull it down with 84 N·m (`hughes1999`, the test's table). Holzbaur's men, scaled to the atlas man's size, need about 65 N·m of abduction for the model's 33 to be 0.51 of it.
   - The model matches Hughes in abduction at 60° (0.99, girdle moving) and is half of Holzbaur.
   - Holzbaur 2007 tested 10 people (5 men, 5 women), seated with the trunk strapped, the elbow braced straight and the forearm neutral (full text). The plane of abduction is not stated.
   - Under the owner's rule that a default is the measured mean, the shoulder's strength check should weigh both studies by their subjects, not one five-man sample alone. This is a decision for the owner; no test was changed.
2. **Adduction is too high against both studies** (Holzbaur 1.20; Hughes at 60° 1.26 moving).
   - The single largest model-side term is **the long head of triceps**: 15.7 N·m of the fixed girdle's 88.6. `Protocol::Shoulder` drives every muscle that pulls the tested way at 0.96, so it counts the long head of triceps as a prime mover, with the elbow braced straight.
   - Without it, adduction would be 72.9 N·m, about 0.99 of Holzbaur (*our arithmetic*, unscaled).
   - No measurement of triceps or biceps activation in a maximal shoulder effort was found. R19c's elbow protocol gives the forearm muscles that cross the elbow a judged 0.3; a matching judged value for the arm's two-joint muscles in a shoulder test is the owner's decision. Not applied.
3. **The deltoid's leverage.**
   - The front part has 7.6 mm at 60°, where 20–30 mm was measured (rounds 2–3). The rear part has none.
   - The deltoid is three lines. In anatomy it is seven segments, set by its intramuscular tendons (`sakoma2011`, 60 shoulders; Wickham and Brown 1998).
   - The middle part is multipennate and carries 58 % of the deltoid's PCSA in the one donor measured (`ruggiero2016`). The model splits the force 239 / 540 / 585 N (front / middle / rear), so the middle part carries 40 %.
   - Either more deltoid lines or measured part shares would raise abduction. The shares rest on n = 1, so neither was built (Langenderfer 2004's tables are not open).
4. **The cuff's leverage.** With the girdle moving, supraspinatus (7.7 mm) and the upper infraspinatus (3.8 mm) lose most of their abduction leverage against the fixed girdle's (17.5 and 13.7 mm). That is the share of the rotation the scapula takes (section 4.3).
5. **The rhythm credits the girdle's muscles.**
   - With `Girdle::Rhythm` the shoulder blade is geared to the arm's elevation. The trapezius and lower serratus then add 21.4 N·m of abduction through the gearing, and the rhomboids, levator, upper serratus and pectoralis minor 10.1 N·m of adduction.
   - In a held-arm test the dynamometer measures the moment about the glenohumeral joint. The scapular muscles balance the scapula, not the arm.
   - So the moving-girdle comparison is like-for-like only for the glenohumeral muscles. A like-for-like moving-girdle test would take each glenohumeral muscle's leverage about the glenohumeral joint at the rhythm's posture. It is not built.
6. **Activation in their protocols.** Shoulder voluntary activation, where measured, is 0.99 (infraspinatus, 44 controls, Shah 2025, abstract) and 0.89 (upper trapezius, 8 subjects, Taylor 2009). Their mean, about 0.97, supports the 0.96 kept. No measured antagonist co-activation at maximal abduction or adduction was found in an open source. Kronberg 1990, Boettcher 2008 and Kelly 1996 hold such tables, but are closed. So the antagonists stay at rest.

### 4.3 The numbers now

| Comparison | Round 4 | Now | Test |
|---|---|---|---|
| Holzbaur, fixed: abduction / adduction | 0.52 / 1.20 | **0.51 / 1.20** | 0.4–0.6 / 0.8–1.1: adduction fails |
| Holzbaur, moving | 0.59 / 1.23 | **0.60 / 1.21** | 0.7–0.95 / 0.9–1.15: both fail |
| Hughes, moving, mean of 16 | 1.12 | **1.12** | 1.0–1.25, passes |
| Hughes abduction 30 / 60 / 90° | 0.95 / 0.97 / 1.22 | 0.96 / 0.99 / 1.25 | — |
| Hughes adduction 30 / 60 / 90° | 1.61 / 1.28 / 1.10 | 1.57 / 1.26 / 1.11 | — |
| Hughes rotation: internal at 15 / 90°, external at 15 / 90° | 0.92 / 0.61, 1.76 / 1.25 | 0.92 / 0.61, 1.72 / 1.21 | — |

Both Holzbaur tests compare with a measurement and are left failing, not loosened.

## 5. Re-check and the default

| Check | Now |
|---|---|
| Ackland wrong signs, fixed / moving | 2 / 3 (unchanged lists, `EXPECTED_WRONG_WAY`, `GIRDLE_WRONG_WAY`) |
| Rest posture and rhythm | unchanged (girdle code not touched): clavicle retraction −1.44 SD; tilt 0.20 interim; AI 1.6–17.8 mm, TS 6.4–8.0 mm off the gliding surface |
| Supraspinatus over the ranges | moving 0.42–1.47 (passes); fixed **0.38**–1.38 (fails, known) |
| Whole-arm task, moving girdle | passes; fibre work 9.06 J, gained 8.19 J, passively stretched fibres −3.29 J (round 4: −3.13); hardest-working: lower serratus 0.40, ascending trapezius 0.32 |
| Whole-arm task, fixed girdle (quoted values re-pinned) | see section 6 |

**`Girdle::Rhythm` stays off.** These block it:

1. **Strength against Holzbaur's men:** 0.60 / 1.21 moving, outside its bands (section 4). The comparison also credits the scapular muscles through the gearing (4.2, item 5).
2. **Ackland signs:** 3 wrong moving against 2 fixed. The upper infraspinatus's abduction leverage at 28° is 2.7 mm moving against 13.4 measured.
3. **The rest posture is a fit** (clavicle retraction −1.44 SD) and the 0.20 tilt is interim. A rhythm that holds AI and TS on the gliding surface is not built.
4. **The upper serratus** sits at 0.70 against 0.89 measured (section 1).
5. **The capsule's sheet factor** (5.02) is a calibration (owner-accepted).
6. **The tissue arm's scapula is not a body.** Flipping the default moves every shoulder number the chapters and labs quote.

## 6. Tests and checks

**New tests:**

- `the_middle_serratus_works_where_klein_breteler_measured_it`
- `shoulder_strength_at_60_degrees_muscle_by_muscle` (prints section 4.1)

**Changed:** the whole-arm quoted numbers (regression values the chapter quotes), all re-measured after the infraspinatus change:

| Run | Stray | End | Fibre work | Gained | Tendons | Activations: infraspinatus superior / middle deltoid / front deltoid |
|---|---|---|---|---|---|---|
| Grasp, rigid | 0.38° (0.37) | 0.01° | 9.46 J (9.67) | 8.59 J (8.81) | — | 0.47 / 0.49 / 0.61 |
| Grasp, stretching | 0.30° (0.32) | 0.04° (0.03) | 10.04 J (10.23) | 9.17 J (9.36) | 0.41 J | 0.46 / 0.49 / 0.61 |
| Welded, rigid | 0.31° (0.34) | 0.01° | 9.52 J (9.74) | 8.65 J (8.87) | — | 0.47 / 0.49 / 0.61 |
| Welded, stretching | 0.38° (0.37) | 0.03° | 10.15 J (10.34) | 9.28 J (9.47) | 0.45 J | 0.46 / 0.50 / 0.61 |

Round 4's values are in brackets.

**`atlas_shoulder.rs`:** 23 passed, 3 failed: the known supraspinatus fixed-girdle range (0.38), and the two Holzbaur tests (adduction 1.20 fixed; abduction 0.60 moving).

**Bit-exactness.** By design, not bit-exact:

- The serratus changes affect only `Girdle::Rhythm`.
- The infraspinatus change moves the fixed-girdle arm too.
- `tissue.json` is unchanged (751,861 bytes; `arm_builder --check` passes).

**Workspace (measure profile, after the merge):** 1,264 passed, 12 failed.

- The base's 7: three wrist-strength tests, supraspinatus with the fixed girdle, palmaris longus's reach, the triceps body, and the held ECRB tendon.
- Round 4's 2 Holzbaur model disagreements, still failing.
- 3 chapter-quote tests that wait for the book pass (round 4's and this round's items):
  - `joint_levers_steps…`: superior subscapularis 3.109 mm against 10.65;
  - `fit_to_person_shows…`: M1 raising sideways 0.45 against 0.43;
  - `fit_to_person_steps…`: shoulder ratios **0.42–0.69** against 0.44–0.71 (round 4 left them at 0.43–0.70).

**Other checks:** clippy (`arm_builder`, `biomech_arm`, all targets) clean; `arm_builder --check` passes after the merge; `sources.py check` passes (register entries for the middle and upper serratus); `./book/build.sh` built; labcheck 109 laboratories, 0 failed. The infraspinatus footprint is not in the register: its check accepts only numeric `spec.toml` parameters, and the footprint is a file. Its derivation is in section 2 and in the file's own `changes` field.

## 7. For the owner

1. **The shoulder strength check.** Holzbaur's five men are 1.6 times as strong as Hughes's young men in abduction at 60°, and the model matches Hughes's. Should the check weigh the two studies by their subjects (the owner's mean rule)?
2. **Two-joint muscles in a shoulder test.** The long head of triceps, driven at 0.96, makes up 18 % of the model's adduction. Should it have a judged activation, as the forearm muscles that cross the elbow have in the elbow test (0.3, R19c)? No measurement was found.
3. **A like-for-like moving-girdle strength test**, about the glenohumeral joint. Under the kinematic rhythm the scapular muscles add 21 N·m of abduction through the gearing.
4. **A head-and-metaphysis wrap surface** in `biomech::wrap` (a shared solver), for subscapularis and the lower infraspinatus.
5. **The upper serratus.** Its measured 0.89 cannot be held on a line. Options: keep the middle-of-range rule (now); also map its insertion; or wrap it over the first ribs.
6. **The deltoid's parts.** Seven segments (`sakoma2011`) or measured part shares. The part shares rest on one donor (`ruggiero2016`); Langenderfer 2004's tables would settle them.

## Sources

**Registry ids used:** `kleinbreteler1996`, `veeger2024-4tu`, `vanbeesel2025`, `mochizuki2008`, `curtis2006`, `dugas2002`, `momma2018`, `gabardo2024`, `ackland2008`, `holzbaur2007mom`, `hughes1999`, `sakoma2011`, `ruggiero2016`, `langenderfer2004`, `ward2006cuff`.

**New sources** (not in the registry; found by this round's helper):

| Proposed id | Citation | DOI | Licence | Read |
|---|---|---|---|---|
| `lumsdaine2015` | Lumsdaine W et al. (2015). Morphology of the humeral insertion of the supraspinatus and infraspinatus tendons. Clin Anat 28. | 10.1002/ca.22548 | closed | abstract |
| `wegmann2026` | Wegmann et al. (2026). Clin Shoulder Elb. | 10.5397/cise.2026.00073 (PMC13574836) | CC BY-NC | full |
| `dizon2023` | Dizon et al. (2023). Acta Med Philipp 57(10). | 10.47895/amp.v57i10.7144 (PMC11522340) | CC BY-NC-ND | full |
| `nimura2012` | Nimura A et al. (2012). J Shoulder Elbow Surg 21. | 10.1016/j.jse.2011.04.034 | closed | abstract |
| `minagawa1998` | Minagawa H et al. (1998). Arthroscopy 14. | 10.1016/s0749-8063(98)70147-1 | closed | abstract |
| `nozaki2015` | Nozaki T et al. (2015). J Shoulder Elbow Surg 24. | 10.1016/j.jse.2014.09.038 | closed | abstract |
| `song2024groove` | Song et al. (2024). Life 14:1529. | 10.3390/life14121529 (PMC11676633) | open (MDPI) | full |
| `radosevic2025` | Radošević et al. (2025). Colomb Med 56(3). | 10.25100/cm.v56i3.6728 (PMC13082209) | open | full |
| `arai2008` | Arai R et al. (2008). Arthroscopy 24. | 10.1016/j.arthro.2008.04.076 | closed | abstract |
| `blaker2026` | Blaker et al. (2026). Orthop J Sports Med. | 10.1177/23259671261425673 (PMC13051129) | CC BY 4.0 | full (tendon lengths in a figure only) |
| `shah2025` | Shah et al. (2025). J Shoulder Elbow Surg. | 10.1016/j.jse.2025.01.020 | closed | abstract |
| `taylor2009trap` | Taylor et al. (2009). J Electromyogr Kinesiol. | 10.1016/j.jelekin.2008.01.001 | closed | abstract |
| `wickham1998` | Wickham JB, Brown JMM (1998). Eur J Appl Physiol. | 10.1007/s004210050410 | closed | abstract |
| `kronberg1990` | Kronberg M et al. (1990). Clin Orthop 257. | 10.1097/00003086-199008000-00016 | closed | abstract (no numbers) |
| `boettcher2008` | Boettcher CE et al. (2008). J Orthop Res 26. | 10.1002/jor.20675 | closed | abstract |

The helper read these sources' text in the session's scratchpad; nothing from them is committed except the derived values above.
