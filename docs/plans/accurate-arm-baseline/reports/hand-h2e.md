# Hand round H2e: the thumb CMC's frame, the pinches from measured postures, the interossei's in vivo size, friction at the contacts

Lane H, round H2e, 2026-11-28. Base: `feature/accurate-arm-baseline` at `20fe934c` (H2d merged), merged forward to `f532fc30` before the checks. Inputs: `hand-h2d.md`, `hand-h2c.md`, `hand-h2b.md`, `r22c-hand-h2.md`.

The lead's decisions, under the owner's rules:
1. **Thumb first.** Check the CMC's coordinate directions and frame against `crisco2015`'s and the ISB's definitions. Then re-pose the pinches from measured postures (`cooney1981` and others) and run their targets. If adductor pollicis's path enters a pulley at the range ends, fix the path geometry.
2. **Interossei.** Their capacity is not set from `sars2018`. Use in vivo measured sizes with the model's specific tension, like for like with the forearm set. Keep `sars2018` as the test, and add an independent in vivo abduction study as a second test.
3. **The 8.5 kg curl on H2.** Add the measured friction (μ 0.45) to the dynamic contacts. Check the handle's angle against `shimawaki2019`. Find why 12 muscles hit their ceiling at t = 0, then run the curl.
4. **Re-run every measured hand test.** Make H2 the default only if it meets them all and runs the curl. The forearm muscles' parameters are not changed (R26a's lane).

**Labels.**
- **Measured:** numbers printed by this round's runs. The hand tests: `cargo test --profile measure -p biomech_arm --test hand_h2 --test hand_h2_grip -- --nocapture`. The curl: `--test hand_h2_curl -- --ignored --nocapture`.
- **Computed here:** this round's arithmetic, stated where it is used.
- **Derived:** computed from sourced values plus a stated assumption.
- **Judgement:** no source gives the value.
- New registry ids are in `reference/sources/hand-h2e.toml` (table at the end).

One helper searched the literature for in vivo sizes of the intrinsic muscles and for abduction strength. It was told not to fork, and it did not. The numbers used here were re-read in the full texts (`nishikawa2024`, `tracy2015`).

## Summary

| Decision | Outcome |
|---|---|
| 1. The thumb CMC's frame | **A real error, fixed.** The CT trapezial frame was turned 90° about its proximal axis.<br>– `digit_joints.py` laid x along the saddle's concave direction. `halilaj2013` (Z = the ulnar–radial curvature direction, flexion about Z) and the ISB (X perpendicular to the central ridge, Z nearly parallel to it) put z there.<br>– So `crisco2015`'s FE axis lay where its AA axis belongs. The model's "flexion" moved the metacarpal head palmarly and **radially**, and its "abduction" **dorsally** and radially.<br>**Corrected:**<br>– flexion moves the head palmarly and ulnarly (+29.8, −14.6 mm/rad);<br>– abduction moves it palmarly (+22.3);<br>– Crisco's axes lie 34° and 23–25° from the CT saddle's own (65° and 78–84° before);<br>– the axes are 54.1° and 10.6 mm apart (Crisco 56 (19)°, 9.2 (2.5) mm).<br>**Two further fixes:**<br>– the AA axis is laid where Crisco gives it, in the trapezial frame at the neutral;<br>– H2d's coupled rest of the axial rotation counted the conjunct rotation twice, and is removed. The axes carry 0.363 and 0.425 of internal rotation per unit (sin 21° = 0.358, sin 25° = 0.423). New test, passes. |
| 1. The pinches | **Posed from measured postures, and the pads now meet in all three.**<br>– The CMC starts at `cooney1981`'s measured tip-pinch and lateral-pinch postures.<br>– The thumb and index meet by least change from their measured postures.<br>**The pulley error is fixed:** the abduction pulley's far point rode on the metacarpal, which the axial rotation turned into the pulley (abductor pollicis brevis, extensor pollicis brevis, abductor pollicis longus).<br>**The forces fail:** tip 0.0, palmar 0.0, key 0.0 kg against 5.8, 7.5 and 8.45 kg.<br>– The binding coordinate is the CMC's axial rotation. Held, the tip pinch rises to 1.7 kg.<br>– No muscle has a measured lever about that rotation. |
| 2. The interossei | **In vivo size found and used for the first dorsal interosseous:** `nishikawa2024`, ultrasound, 13 M and 14 F, 22 y. Dominant hand 2.80 (0.97) cm² in men and 1.95 (0.40) in women; mean 2.36 cm², 139 N at 58.7 N/cm². Before: the cadaver 1.5 cm², 90 N.<br>**It is a lower bound:** this is the anatomical cross-section taken as the physiological one, which is the larger for a pennate muscle (derived).<br>**No in vivo size was found in open text** for the other interossei or the lumbricals; they are unchanged.<br>**Abduction (measured):**<br>– `sars2018`: 21.5 N, −1.49 SD (was 14.1, −2.18);<br>– new second test, `tracy2015` (27 young adults, CC BY): 23.3 N against 41.0 (12.7), −1.39 SD.<br>Both fail. **T-F2's lateral now passes:** 11.5 N, −0.7 SD. |
| 3. The curl on H2 | **Friction built:** `HandleContacts::with_friction`, μ 0.45. Each pad sticks where it lies at the start, on a tangential spring as stiff as the normal one (judgement), and slides at μN. New test, passes.<br>**Handle angle:** `shimawaki2019` gives no handle orientation, and no open measurement was found (data request). The 23.3° comes from the measured joint angles on the model's fingers.<br>**Why the start fails (computed):**<br>– the equal-depth steering gives every phalanx the same push, so the little finger takes 25 % of the squeeze where people give it about 15 % (T-G2);<br>– the object's half on the phalanges adds about 0.45 N·m at each knuckle;<br>– the little finger can hold only 0.33 of its load statically, the middle 0.66 and the ring 0.76.<br>**The curl still stops at t = 0**, with 10 muscles at their ceiling (12 before; the first dorsal interosseous no longer saturates). |
| 4. Default | **H1 stays the default.** H2 fails T-F2 (palmar, medial, dorsal), the pinches, both abduction tests and the curl. No H1 number moves. |

## 1. The thumb CMC

### 1.1 The definitions (read in full)

- **`crisco2015`:**
  - the frame: "+x volar, +y proximal, +z radial", origin at the saddle's inflection point, the X–Z plane the articular plane;
  - the FE axis: 63 (13)° radial of the dorsal (−X) axis, elevated 21 (13)° proximally, 3.1 mm proximal and 2.1 mm dorsal of the origin;
  - the AA axis: 4 (11)° ulnar of volar (+X), elevated 25 (14)° distally, crossing the Y–Z plane 9.2 mm distal;
  - "internal rotation and ulnar translation were coupled with flexion"; "the first metacarpal rotated externally with adduction".
- **`halilaj2013`** (the frame Crisco uses):
  - Z = i_TPM, "running in a ulnar-to-radial direction";
  - Y = Z × k, distal to proximal; X = Y × Z, dorsal to volar;
  - "joint flexion/extension is defined as rotation about the trapezial-fixed Z_TPM", and abduction about the metacarpal-fixed X_MC1.
- **`wu-isb-upper-limb-2005`**, §4.3.3 and §4.4.1 (read in the PDF):
  - the trapezium's frame is Cooney's: "The X axis runs in a dorsal-to-volar direction along a line perpendicular to the central ridge of the trapezium … The Z axis is perpendicular to the X and Y axes and nearly parallel to the central ridge";
  - e1 is the proximal segment's Z, with flexion positive; e3 is the distal segment's Y, with pronation positive.

### 1.2 What was wrong

- `digit_joints.py` built the CT trapezium's frame from R22c's saddle fit, with x "its concave (dorso-volar) direction turned volar". So x lay along the saddle's concave direction.
- **That direction is the ridge's.** A saddle's ridge runs along the direction in which it is concave, like a mountain pass.
  - The FE axis runs along it, through the centre of the convex arc, inside the trapezium, where Crisco places it.
  - Halilaj and the ISB put **z** there, not x.
- **The evidence in the data (computed here, each CT hand):**

| Angle between | Old frame | Corrected |
|---|---|---|
| Crisco's FE axis and the CT saddle's own FE axis | 115° (65° unsigned) | **34°** in all three hands |
| Crisco's AA axis and the saddle's AA axis | 78–84° | **23–25°** |

  - What is left after the correction is what the axes' elevations (21°, 25°) and azimuths (27°, 4°) account for. The saddle's own axes lie in the articular plane.
- **In the hand** (the second metacarpal's frame):
  - the corrected trapezial +x points volar and ulnar, as the thumb's volar face does at rest;
  - +z points palmar and radial, as the thumb's radial border does.

### 1.3 The fix

- **`digit_joints.py`:** z lies along the concave direction, and x = y × z, turned volar.
  - FE is positive with the head moving to +x (the ISB's flexion, positive about +Z).
  - AA is positive with the head moving to +z (palmar abduction).
  - Before, the senses were set by the participant's +y and by "away from the index".
- **The builder:**
  - the metacarpal's own frame direction (its base's concave direction, Halilaj's X_MC1) is aligned with the trapezium's x;
  - the AA axis is the line Crisco gives in the trapezial frame, laid at the CMC's neutral (`aa_axis_at_neutral`, `aa_point_at_neutral`) and carried back to the atlas posture.
  - Before, the AA axis was laid through the CT scan's first metacarpal onto the atlas's, which the atlas draws 17.6° off, so its conjunct rotation came out 0.63.
- **The CMC's zero** is still the full ISB neutral (long axis and frame aligned to 0.00°). The atlas posture is at FE 7.7°, AA −11.0° and rotation −9.9° (was −8.6, −1.8, −8.0).
- **The coupling is removed** (spec, `cmc_rotation`).
  - H2d coupled the axial rotation's rest to FE (0.358) and AA (0.423). Those slopes are sin 21° and sin 25°, the rotation Crisco gives as the consequence of the axes' elevation.
  - The model turns about the elevated axes, so its FE and AA already carry that rotation. Coupling the rest as well counted it twice.

### 1.4 Checks (measured)

| Quantity | Old | New | Measured |
|---|---|---|---|
| Head motion per rad of FE (distal, palmar, radial), mm | −24.0, +17.0, +9.9 | **+7.7, +29.8, −14.6** | flexion palmar and ulnar (clinical) |
| Head motion per rad of AA, mm | −12.7, −18.6, +19.7 | **−8.3, +22.3, +4.2** | palmar abduction |
| Long axis per rad in the trapezial frame (volar, proximal, radial): FE / AA | — | **0.83, 0, 0.42 / 0.06, 0, 0.90** | +x / +z |
| Internal rotation per unit FE / AA | 0.36 / 0.63 (as laid), plus the coupling | **0.363 / 0.425** | 0.358 (0.139–0.559) / 0.423 (0.191–0.629) |
| Axes apart, at their closest | 63.9°, 8.1 mm | **54.1°, 10.6 mm** | 56 (19)°, 9.2 (2.5) mm |

- **New test:** `the_thumb_cmc_turns_internally_with_flexion_and_abduction_as_measured`. It passes.
- **T-M1 (`smutz1998`)** still passes: the CMC moment arms are built about each axis, in the coordinates' sense. Every muscle's prescribed lever now acts in the physically right direction.

### 1.5 The pinches

**The method** (`hand_h2_grip.rs`, `posed_pinch`):
- **Index:** at `chao1989`'s postures.
- **Thumb MCP and IP:** at `valerocuevas2003`'s and `nataraj2015`'s.
- **CMC:** at `cooney1981`'s measured absolute postures (Table III; 19 adults).
  - Tip pinch 28.0 (13), −18.2 (10), 18.7 (9)°; the palmar pinch takes it too (judgement: Cooney did not measure pad to pad).
  - Lateral (key) pinch 20.5 (10), −23.2 (5), 13.6 (9)°.
  - The pronation is entered less the conjunct rotation the axes carry.
  - The ISB frame is Cooney's, which Halilaj refines, so Cooney's angles are taken as the model's. Cooney rebuilt his trapezial frame from the third metacarpal with cadaver offsets, and finds axial rotation the least accurate.
- **Meeting:** the thumb's six and the index's four coordinates move by least change until the pads meet. Before, the thumb moved alone.
  - The postures come from different people and studies, so the two digits meet each other part way (judgement).
  - The search starts from the measured posture and from a grid about it.

**The pulley fix** (builder, the thumb's crossings):
- The abduction pulley's far point rode on the metacarpal. Hand H2d's axial rotation turns the metacarpal about another axis, which swung that point into the pulley. Abductor pollicis brevis failed in the tip pinch, and extensor pollicis brevis and abductor pollicis longus in the others; the earlier adductor pollicis failure was the same case.
- The point now rides on the link the abduction turns (`thumb_cmc_abducted`).
- A muscle that ends on the metacarpal (abductor pollicis longus, opponens) ends 4 mm further along the bone (judgement: the lead the other joints' points keep). So it still crosses the rotation.
- The attachments' measured places are not in the model. Their positions on the first metacarpal are a data item.

**Results (measured):**

| Pinch | Pads apart at the measured postures | After least change | Largest moves from the measured posture | Force | Norm (pooled) |
|---|---|---|---|---|---|
| Tip | 46.6 mm | met | CMC abduction +24.6° (2.5 Cooney SD), rotation −17.8°, index PIP +15.9° | **0.0 kg** (−2.69 SD) | 5.80 (2.16) |
| Palmar | 51.1 mm | met | CMC abduction +25.0°, index deviation +20° (its range end) | **0.0 kg** (−3.27) | 7.50 (2.29) |
| Key | 32.9 mm | met | CMC abduction +19.6°, index MCP +42.4° | **0.0 kg** (−3.60) | 8.45 (2.35) |

**What binds (computed here: the pinch with one coordinate held, the others balanced):**
- **Tip:** 16.7 N with the CMC's rotation held, 4.6 N with the thumb MCP held, 0 otherwise.
- **Palmar:** 0.5 N (rotation).
- **Key:** 1.3 N (rotation), 4.7 N (MCP), 2.4 N (IP).
- **Reading:** the CMC's axial rotation has no muscle with a real lever about it.
  - The pulleys prescribe FE and AA only (`smutz1998`). About the rotation, each muscle has whatever its line from the abducted link to the metacarpal gives.
  - The passive CMC restraint is left out, as in T-F2.
  - Even with the rotation held, the thumb's MCP and IP limit the pinch.
- **The test fails openly.** The next step needs measured moment arms of the thumb muscles about the CMC's axial rotation, or the attachments on the first metacarpal. None was read this round.

## 2. The interossei's strength

### 2.1 What exists in vivo (helper; re-read where used)

| Study | Subjects | Method | First dorsal interosseous | Read |
|---|---|---|---|---|
| `nishikawa2024` (CC BY) | 13 M, 14 F, 22 y | B-mode 7.5 MHz, transverse, midway between origin and insertion, square to the second metacarpal, hand open | dominant: M 2.80 (0.97), F 1.95 (0.40) cm²; non-dominant 2.34 (0.44), 1.79 (0.59) | full |
| `ro2025` (CC BY-NC; numbers cited) | 17 controls | transverse, largest cross-section | 2.78 cm², thickness 1.02 cm (no SD) | helper, full |
| `cleary2022` (CC BY) | healthy adults, 18–35 y (n not stated) | panoramic 12 MHz, mid-belly | 1.93 (0.35) cm², thickness 0.88 (0.09) cm | helper, full |
| `infantolino2014` | 4 | ultrasound and dynamometer: 86–102 N maximum, optimum lengths 41–53 mm | volume and fibre geometry in the closed text | abstract |
| `jenkins2013` | 11 controls | MRI volumes of the FDI and thenar muscles | in the closed text | abstract |

- **Not found in open text:** any in vivo volume, fibre length or pennation of the FDI.
- **Not found at all:** any in vivo size of the palmar interossei, the other dorsal interossei or the lumbricals. Jung 2011 (lumbrical CSA, 9 men) is an abstract without numbers. Hsu 2009 (an unpublished MA thesis) gives all the intrinsics together.

### 2.2 What was done

- **The first dorsal interosseous takes `nishikawa2024`'s mean,** 2.36 cm² (the 27's mean, dominant hand; computed here), at the model's 58.7 N/cm²: **139 N** (was 90 N from `jacobson1992`'s cadaver 1.5 cm²).
- **Like for like?** The forearm set's sizes are MRI volumes over fibre length (`holzbaur2007vol`, 10 living young adults). This is the anatomical cross-section at mid-belly taken as the physiological one.
  - For a pennate muscle the physiological cross-section is the larger, so this is a lower bound (derived; judgement on its direction).
  - The fibre length is unchanged (`jacobson1992`).
- **The other interossei and the lumbricals are unchanged.** No in vivo size exists for them in open text.
  - Scaling them by the FDI's in vivo-to-cadaver ratio (1.57) would be an assumption, not a measurement, so it was not done.
  - It is a question for the owner (section 5).
- **Not fitted to any test.** `sars2018` and `tracy2015` remain tests. `nishikawa2024`'s own MVC (men 47.7 (26.1), women 43.3 (22.9) N, point not given exactly) is reported, not tested.

### 2.3 Results (measured)

| Test | Measured | H2d | H2e |
|---|---|---|---|
| `sars2018`, the index straight, force at the PIP (51 adults; pooled) | 37.5 (10.7) N | 14.1 (−2.18 SD) | **21.5 N (−1.49 SD), fails**; 0.99 N·m against 1.72; FDI at 141 N (its capacity) |
| `tracy2015`, the index 5° abducted, force at the PIP (27 young adults; new) | 41.0 (12.7) N | — | **23.3 N (−1.39 SD), fails** |
| T-F2 lateral | 14.7 (4.8) N | 7.9 (−1.4) | **11.5 (−0.7), passes** |
| T-F2 medial | 22.9 (7.8) N | 2.2 (−2.7) | 2.2 (−2.7) |

- **Reported, not tested:** `mcgee2020`'s RIHM is a break test (men 21–29 y 74.3 (18.4) N), not an isometric maximum. `li2003` and `carter1990` (abstracts) as in H2d.
- **The FDI is still at capacity.** The remaining gap is about 0.7 N·m.
  - It is consistent with the cross-section being a lower bound for the physiological one, and with the moment arm. `an1983`'s 6.77 mm is cadaver; `infantolino2010` measured 2.1 mm.
  - No in vivo FDI moment arm under load was found.

## 3. The curl on H2

### 3.1 Friction (built)

- **`HandleContacts::with_friction(arm, q)`:**
  - each pad sticks to the handle where it lies in pose `q`;
  - a tangential spring and damper, as stiff as the normal ones (27 N/mm and 135 N·s/m shared; judgement: no measured tangential stiffness of the finger pads on a handle was read), holds it there up to μ 0.45 times its normal force;
  - beyond that it slides at μN (Coulomb).
  - The stuck point does not follow a slide: the law has no memory, which is adequate for a held grip's small slides.
- **`HeldInHand::with_friction_at`** sticks the pads at the start of a movement. Judgement: the pads have settled as the grip formed.
  - Sticking them where they first touch, and then closing by the steering's joint turns, drags them tangentially. That raises the start's knuckle moments by about 0.6 N·m per finger (computed here).
- **The static grip LP** already used friction cones (H2c). The new element is used only in the dynamic curl.
- **New test:** `the_stuck_pads_resist_sliding_within_their_friction`. It passes. Deviated 1°, the stuck pads add −0.161 N·m against the slide, within μ times the 26.2 N normal force on the finger's lever.

### 3.2 The handle's angle

- **`shimawaki2019`** (full, re-read) does not give the cylinder's orientation; the jig only held the wrist and forearm.
- **No open measurement was found** of a power-grip handle's angle to the knuckles (one search).
- **The 23.3°** is the least-squares fit of a cylinder to the twelve pads in the measured posture on the model's fingers (RMS gap 1.46 mm, H2c). It follows from measured angles and CT lengths, so it is a derived value, not a check. Data request.

### 3.3 Why the start fails (computed here, a static probe, deleted)

**The method:** at the start pose (elbow 20°, the fingers closed for the plan's squeeze), the joint moments needed to hold still against gravity and the contacts. Then, per finger, the largest multiple of them the finger's muscles can hold (each at full capacity, rigid tendon).

| Case | Index | Middle | Ring | Little |
|---|---|---|---|---|
| 8.5 kg, 160 N squeeze, normal contacts | 1.10 | 0.66 | 0.76 | **0.33** |
| No object, 160 N squeeze | 1.62 | 1.07 | 1.72 | **0.46** |
| 8.5 kg, no squeeze | 1.90 | 1.83 | 1.31 | 1.22 |

(160 N is the law's worst-orientation squeeze; the run's t = 0 asks about 72 N.)

**The causes:**
1. **The steering gives every phalanx the same depth**, so each contact pushes about 13 N. The little finger gets the same share as the index.
   - People give the little finger about 15 % of a grip (T-G2: `talsania1998`, `amis1987`).
   - The model's little finger is also weak: it gives 5 % of the maximal grip (T-G2).
   - Even with no object the little finger cannot hold its share of the squeeze.
2. **The object's half on the phalanges** (0.35 kg each) adds about 0.45 N·m at every knuckle.
3. **The sideways parts of the contacts' normals** load the knuckles' deviation (index 0.57, middle 0.44 N·m).
   - The FDI's in vivo size relieves the index. The palmar interossei, unchanged, still saturate.

**The run (measured):**
- With friction, the curl still stops at t = 0.
- 10 muscles are at their ceiling: FDS ring and little (both parts), the second dorsal and the second and third palmar interossei, lumbricals 2–4 and flexor digiti minimi. In H2d it was 12, including the first dorsal interosseous and lumbrical 1.
- The integration was not forced past t = 0.

**What would let it start (not done; a design question, section 5):**
- Steer the depths so that the fingers push in the measured shares, not equally.
- Share the object's finger half the same way.
- Even then the little finger holds about 0.55 of its load at 160 N. Its long flexors' slips are the forearm-share round's, now R26a's, and are not changed here.

## 4. The default, and what moved

**H1 stays the default.** H2 fails:
- T-F2: palmar +3.6, medial −2.7 and dorsal −2.3 SD (lateral now passes);
- the pinches;
- both abduction tests;
- the curl.

**What moves:**
- **H1:** nothing. The grasp, grip-law and curl tests read the lumped grasp, which this round did not touch.
- **H2:**
  - `arm.json` changes only in its `hand` key: the CMC's axes and zero, the thumb's paths, the FDI's force, and the rotation law without its coupling;
  - the grip is unchanged: 377 N at the best wrist (−0.19 SD), 324 N straight, 27 % weaker at 40° of flexion;
  - the grip law asks 155 N and the fingers hold 324 N;
  - the shares are 27/44/24/5 %.
- **Hand tests:** 17 run (the curl when asked for); 13 pass, 4 fail (T-F2, the abduction test, the pinches, the curl). Section 6 gives them by file.

## 5. For the owner and the data list

**Real trade-offs:**
1. **The other interossei and the lumbricals have no in vivo size in open text.**
   - Keep their cadaver sizes, as now? Medial T-F2 and the curl's start stay limited by the palmar interossei.
   - Or scale them by the FDI's measured in vivo-to-cadaver ratio (1.57), labelled derived?
2. **The H2 curl's finger shares.**
   - Should the steering push each finger in the measured grip shares (`talsania1998`, `amis1987`, abstracts), with the object's finger half shared the same way?
   - Or keep equal depths, which the model cannot hold?

**Data requests** (added to `data-requests.md`):
- the thumb muscles' moment arms about the CMC's axial rotation, or the measured attachments on the first metacarpal (the pinches' binding coordinate);
- `infantolino2014` and `jenkins2013`'s full texts (in vivo FDI volume and fibre geometry);
- a measured power-grip handle angle to the knuckles or the metacarpals;
- a measured tangential stiffness of the finger pads.

## 6. Checks

- **Hand tests** (measure profile):
  - `hand_h2`: 9 passed, 2 failed (T-F2 and the abduction test; both measured misses, neither loosened);
  - `hand_h2_grip`: 4 passed, 1 failed (the pinches);
  - `hand_h2_curl` (ignored, long): fails at t = 0.
- **Workspace tests** (measure profile, `--no-fail-fast`, after merging the working branch to `f532fc30`): **1,397 passed, 32 failed, 110 ignored.**
  - **This round's failures, each a measured miss, none loosened:** T-F2 (`the_index_fingertips_largest_forces_lie_within_the_measured_spread`), `the_index_abducts_with_its_measured_strength` (now two studies), `pinch_between_the_thumb_and_the_index_against_the_norms`. The same three as H2d's.
  - **The 29 others read no hand change:**
    - wrist strength ×3, fibre ranges ×2, stature, fit-to-person ×3, joint levers ×4;
    - the anatomy chapter's tables ×2, beside-the-bodies, held tendons, the laboratory's chapter;
    - the real elbow ×2, valgus stiffness, opening under a moment, the weight curl;
    - bone bending, six freedoms, ligament bundles, a muscle held at both ends;
    - `grasp.rs` ×2, which reads H1, unchanged this round.
  - The base list was about 34. Grip strength and one real-elbow test no longer fail; that is other lanes' work, merged in.
- **The curl** (`hand_h2_curl.rs`, ignored by default): fails at t = 0 (section 3.3).
- **Other checks:**
  - `cargo clippy -p biomech_arm -p arm_builder --all-targets -D warnings`: clean;
  - `arm_builder --check`: ok after the last regeneration;
  - `python3 tools/book/sources.py check`: 2,158 sources ok;
  - `./book/build.sh`: built;
  - labcheck: 109 laboratories, 0 failed.
- **Proofs:** not touched.
- **Timing:** the CPU limit was raised from 30 W to 45 W on 2026-11-28. This round quotes no wall times.

## Sources

New in `reference/sources/hand-h2e.toml`:

| Id | Citation | Read | Used for |
|---|---|---|---|
| `nishikawa2024` | Nishikawa et al. 2024, Eur J Appl Physiol 124:1979 (CC BY) | full | the FDI's in vivo cross-section |
| `tracy2015` | Tracy et al. 2015, Front Aging Neurosci 7:229 (CC BY) | full | the second abduction test |
| `ro2025` | Ro et al. 2025, Muscle Nerve 71:564 (CC BY-NC; numbers cited) | helper, full | corroboration |
| `cleary2022` | Cleary et al. 2022, PLoS One 17:e0267641 (CC BY) | helper, full | corroboration |
| `mcgee2020` | McGee et al. 2020, J Hand Ther 33:402 | helper, full | reported (a break test) |
| `infantolino2014` | Infantolino & Challis 2014, Ann Biomed Eng 42:1331 | abstract | data request |
| `jenkins2013` | Jenkins et al. 2013, ALS FTD 14:414 | abstract | data request |

**Registry ids used:** `crisco2015`, `halilaj2013`, `wu-isb-upper-limb-2005`, `cooney1981`, `kalshoven2024`, `smutz1998`, `chao1989`, `valerocuevas2003`, `nataraj2015`, `massywestropp2023`, `sars2018`, `jacobson1992`, `an1983`, `infantolino2010`, `valerocuevas1998`, `shimawaki2019`, `dong2013`, `talsania1998`, `amis1987`, `holzbaur2007vol`.

**Registry corrections noted:**
- `halilaj2013`: its frame definitions were read this round (section 1.1, quoted); its entry still says `registry` and can be raised once the whole text is read.
- `ro2025`'s and `mcgee2020`'s author lists are to be completed from the records.
