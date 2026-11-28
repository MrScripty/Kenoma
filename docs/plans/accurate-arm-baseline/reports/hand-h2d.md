# Hand round H2d: the knuckle's sideways restraint, the thumb's third CMC freedom, the grip law on the phalanges

Lane H, round H2d, 2026-11-28. Base: `feature/accurate-arm-baseline` at `2dd045a1` (H2c merged), merged forward before the checks (joint round 16). Inputs: `hand-h2c.md`, `hand-h2b.md`, `hand-h2-build.md`, `r22c-hand-h2.md`.

The lead's decisions, under the owner's rule that anatomy is not optional and real structures are modelled with measured properties:
1. The finger MCP collateral ligaments, with measured geometry and stiffness, restraining the knuckle's deviation. Then re-run T-F2 like for like. If medial and lateral still fail, find what else is missing rather than loosening.
2. A third CMC freedom (axial rotation) with measured coupling and ranges, so the thumb can oppose. Pose the pinches from measured postures and run their targets.
3. The grip-law controller steering H2's phalanx contacts, so the dynamic 8.5 kg curl runs on H2; its numbers against H1's.
4. If H2 then meets every measured test and runs the curl, make it the default.

**Labels.**
- **Measured:** numbers printed by this round's runs (`cargo test --profile measure -p biomech_arm --test hand_h2 --test hand_h2_grip -- --nocapture`; the curl: `--test hand_h2_curl -- --ignored --nocapture`).
- **Computed here:** this round's arithmetic, stated where it is used.
- **Derived:** computed from sourced values plus a stated assumption.
- **Judgement:** no source gives the value.
- New registry ids are in `reference/sources/hand-h2d.toml` (table at the end).

One helper read the literature. It was told not to fork, and it did not. Its numbers were checked against the passages it quoted.

## Summary

| Decision | Outcome |
|---|---|
| 1. MCP collaterals, then T-F2 | **The collaterals are not built as lines: their stiffness is not in open text.**<br>– The decisive measurement, the knuckle's moment against sideways angle beyond its laxity at 0–90° of flexion, is `werner2003`'s (9 hands; closed). Data request.<br>– What is open says they cannot close T-F2's gap at the measured posture. Under 0.075 N·m the intact index knuckle deviates 40 (11)° straight and about 18 (11)° at 90° of flexion (`dy2013b`, 17 fingers). `werner2003` finds a lax region up to 0.5 N·m. T-F2's medial force needs about 1.1 N·m beyond what the muscles hold.<br>**What is missing, found like for like:** the index's abduction strength. `sars2018` (51 adults, CC BY) measured 43.0 (11.2) N in men and 32.0 (6.6) N in women at the PIP, with the finger straight. The model holds **14.1 N (−2.18 SD)**: 0.646 against 1.72 N·m about the knuckle. That posture has neither the 76 mm lever nor any part for the collaterals to play. The first dorsal interosseous is at capacity (90 N).<br>**T-F2 is unchanged:** palmar 42.7 N (+3.6 SD; the forearm-share round's flexor totals), distal 19.7 (passes), medial 2.2 (−2.7), lateral 7.9 (−1.4), dorsal 4.1 (−2.3). |
| 2. Third CMC freedom | **Built.**<br>– The metacarpal rotates about its long axis, internal rotation (pronation) positive. Its zero takes out the 7.9° that two axes left, so the CMC's zero is now the full ISB neutral (long axis and radial direction both to 0.00°).<br>– Range −34.2 to +49.0° and two-sided stiffness from `kalshoven2024`.<br>– The rest is coupled to flexion (0.358) and abduction (0.423), from `crisco2015`'s axis elevations.<br>**The pinches are still not reached.** The pads stay 23.3 (tip), 27.0 (palmar) and 24.7 mm (key) apart; H2c's were 29.4, 31.2 and 41.1. The nearest postures lie at the ends of the CMC's ranges, where adductor pollicis's path enters a pulley. At `cooney1981`'s measured tip-pinch CMC posture the pad is 42.6 mm off. **The binding limit is not the missing freedom** (section 2.3). |
| 3. Grip law on H2 | **Built:**<br>– `FingerGrip` steers the law's squeeze as equal pressing depths at the phalanx contacts;<br>– `held_in_hand` holds the object in the phalanges' handle;<br>– the contacts are damped as H1's are;<br>– `GripLaw::plan_on` plans on the fitted handle.<br>**H1's dynamic 8.5 kg curl runs:** strayed 0.023°, margin at least 1.80 (1.88–1.89 in the hold), squeeze 76.7–175.9 N against a plan of 71.8–158.6 N, FDS + FDP 143–627 N, 1,213 steps, 11 s.<br>**H2's does not start:** to hold the fingers on the handle at the start's 72 N, the controller puts 12 muscles at their ceiling, among them all four lumbricals and four interossei, and the integration stops at t = 0 (section 3). |
| 4. Default | **H1 stays the default.** H2 fails T-F2, the pinches, the new abduction test and the curl. Its numbers against H1's are in section 4. |

## 1. The collateral ligaments and T-F2

### 1.1 What is measured (helper; read depths in the source table)

| Quantity | Value | Subjects, method | Source |
|---|---|---|---|
| Index RCL attachments | metacarpal centre 5.4 (1.1) mm from the dorsal border, 8.0 (2.2) from the volar, 10.3 (3.2) from the articular surface; phalangeal 6.8 (1.4), 5.7 (0.9), 4.4 (0.8) mm | 17 fresh-frozen index fingers | `dy2013a` (abstract) |
| Length change with flexion | dorsal fibres +3–4 mm from 0 to 80°, middle +0.4–1.0, volar −1 to −2 | index cadavers | `minami1984` (abstract) |
| Same, in vivo | dorsal and middle parts lengthen to a maximum at 90°; the volar part peaks at 30° | 6 adults, CT | `sun2017` (abstract) |
| Sideways laxity | 0.075 N·m (5 N at 15 mm): 40 (11)° ulnar straight; about 18 (11)° at 90° of flexion (read from the figure) | 17 index fingers, first dorsal interosseous detached | `dy2013b` (full) |
| Same, in vivo | 24° in neutral, 15° at 90° of flexion | 100 subjects | `lutsky2014` (abstract) |
| Moment against angle | a lax region under 0.5 N·m that narrows with flexion (index, long), then early and late slopes that flexion does not change | 9 hands, all four fingers, 0–90° | `werner2003` (abstract; slopes in the closed text) |
| Tensile stiffness of a finger MCP collateral | **none found** | — | — |

### 1.2 Why the collaterals were not built as lines

- A line needs a stiffness. The only open stiffness of a finger collateral would be one derived from `dy2013b`'s single laxity point: about 0.24 N·m/rad at 90° of flexion (0.075 N·m over 18°, computed here).
- That point lies inside `werner2003`'s lax region, so it is the toe, not the slope that carries load.
- **Building the lines with it changes nothing in T-F2:**
  - T-F2's medial force of 22.9 N needs 1.73 N·m about the deviation axis, and the muscles hold 0.647 N·m (H2c).
  - With the toe stiffness, the remaining 1.08 N·m would take more than 4 rad of deviation (computed here).
  - With any stiffness, it would take the knuckle through its measured laxity: 15–24° in vivo, 18–40° in vitro. The paper's posture is ab/adduction neutral.
- Lines built with a chosen stiffness would be a fit, not a measurement. That is against the owner's rule.
- **What was built:** the definition can carry ligament bundles (`HandDefinition::ligaments`, assembled as `LigamentBundle` elements with the joints' moments). None is defined, so nothing changes. Once `werner2003`'s slopes are read, the collaterals are lines on `dy2013a`'s attachments, with the dorsal offset set by `minami1984`'s length change (derived).

### 1.3 What is missing: the index's sideways strength, like for like

- **The test** (`the_index_abducts_with_its_measured_strength`, new):
  - `sars2018`: maximal voluntary abduction of the straight index against a wedge over the PIP. 51 adults (25 F), 19–77 y, no effect of age. Right hand: men 43.0 (11.2) N, women 32.0 (6.6) N. Pooled with equal weights: 37.5 (10.7) N (derived).
  - The model: the index straight, the force at the PIP's centre square to the proximal phalanx, radially. The finger's muscles balance its four coordinates, each at most its capacity, as in T-F2.
- **Measured: 14.1 N (−2.18 SD; fails).**
  - That is 0.646 N·m about the knuckle over the 45.8 mm phalanx, against 1.72 N·m measured.
  - First dorsal interosseous at 90 N (its capacity); extensor digitorum 37 N, FDP 10 N, lumbrical 6 N.
- **Two other measurements agree that the model is weak:**
  - `li2003` (8 subjects, abstract): about 108 N of abduction at the middle of the proximal phalanx, roughly 2.5 N·m (derived);
  - `carter1990` (5 subjects, abstract): about 0.5–1.3 N·m (derived from 20 N·cm at 15–39 % of MVC).
- **This is T-F2's lateral shortfall without the lever.**
  - T-F2's lateral force needs 1.11 N·m about the deviation axis, and the model holds 0.678.
  - The measured abduction strength, 1.5–2.5 N·m, would cover it on the 75.7 mm lever. Medial (1.73 N·m) is about the adductors (the palmar interossei), which no open in vivo measurement was found for.
  - So the deviation axis and the collaterals are not the first cause. **The interossei's strength in vivo is.**
- **The model's first dorsal interosseous:**
  - `jacobson1992`'s PCSA at 58.7 N/cm² gives 90 N, on `an1983`'s 6.77 mm moment arm.
  - The cadaver cross-check `infantolino2010` (17 FDIs, mean age 67) gives 1.8 cm² (106 N) but a 2.1 mm moment arm, which would make it weaker still.
  - The gap is therefore not a slip of one cadaver value. No in vivo FDI volume or moment arm under load was found in open text. Data request (section 5).
- **Not acted on.** The test fails openly. Scaling the interossei to `sars2018` would fit the target with its own data.

### 1.4 T-F2 (measured; unchanged by this round)

| Direction | Measured | H2c | H2d | SD off |
|---|---|---|---|---|
| Palmar | 27.9 (4.1) | 37.5 | **42.7** | +3.6 |
| Distal | 24.3 (8.3) | 19.7 | **19.7** | −0.5 ✓ |
| Medial | 22.9 (7.8) | 2.1 | **2.2** | −2.7 |
| Lateral | 14.7 (4.8) | 8.0 | **7.9** | −1.4 |
| Dorsal | 7.5 (1.5) | 4.1 | **4.1** | −2.3 |

- **Palmar rose from 37.5 to 42.7 N between H2c and this base.** FDP's index slip now holds 114 N (was 95). That came with the forearm-share round's merge, not with this round; the same numbers print at the base.
- The tolerance is unchanged: each direction within 1 SD.

## 2. The thumb's third CMC freedom

### 2.1 What was built

- **The axis.** The first metacarpal's long axis (the atlas bone's principal axis of least inertia, through its centroid). It is carried by a second massless link (`thumb_cmc_abducted`) after the abduction axis.
  - This is the ISB's third axis of the first CMC, fixed in the metacarpal (`wu-isb-upper-limb-2005`).
  - Positive is internal rotation (pronation), as in opposition: the thumbnail, which faces radially at rest, turns towards the palm's side.
  - 22 digit coordinates (was 21).
- **The zero.** 7.9° of rotation takes out the turn H2c's two axes left. At the CMC's zero the metacarpal's long axis lies on the trapezium's to 0.00°, and its radial direction on the trapezium's to 0.00° (build report). The atlas's posture is at −7.9°.
- **The range.** −34.2 to +49.0°: `kalshoven2024`'s passive range at 1 N·m (10 cadavers), measured on each side, so not halved.
- **The passive law** (`PassiveLaw::TwoSided`, derived as H2c's FE and AA):
  - 0.3 N·m at walls 0.7 N·m short of 1 N·m on each side's own measured slope: internal 0.07 (0.03) N·m/°, so the wall is at 39.0°; external 0.09 (0.02) N·m/°, so the wall is at −26.42°;
  - linear inside: 0.00769 and 0.01136 N·m/°.
- **The coupling** (`JointMomentDefinition::coupled`, derived from `crisco2015`, 44 adults in vivo):
  - The law's rest follows 0.358° of internal rotation per degree of flexion (16° over 45°, through the FE axis's 21° elevation: sin 21°), and 0.423° per degree of abduction (18° external over 42° towards adduction: sin 25°).
  - The element puts −slope times its moment on each coupled coordinate, so it stays conservative. The unit test checks each law's moment against its energy.
  - `crisco2015` gives no SD of the coupled rotation itself. Its axis elevations are 21 (13)° and 25 (14)°.

### 2.2 The pinches (measured)

- **The method is H2c's:** the index and the thumb's MCP and IP at the measured postures; the six thumb coordinates moved by least change until the pads meet. The pinch is the LP's largest force.
- **New:** the least-change search starts from every CMC posture on a grid over its ranges (10° steps in FE and AA, 15° in rotation). Before, it started from the neutral alone, where it stopped at a range's end. Among the starts that meet the pad, the posture nearest the measured one is kept; otherwise the nearest approach.

| Pinch | Pads apart, H2c | H2d | Nearest posture (CMC FE, AA, rotation) | Force |
|---|---|---|---|---|
| Tip | 29.4 mm | **23.3 mm** | −20.5°, −33.7°, −34.2° | not computed |
| Palmar | 31.2 | **27.0** | −20.0, −33.7, −34.2 | not computed |
| Key | 41.1 | **24.7** | −31.9, −13.6, +49.0 | not computed |

- In each nearest posture the CMC sits at the ends of its ranges, and adductor pollicis's path lies inside a pulley there, so the LP cannot be set up. The test now records that as a miss, not an error.
- **The norms are as H2c's:** `massywestropp2023`, pooled.
- **The test fails openly.**

### 2.3 Why the thumb still cannot reach (computed here; reported, not traced to the end)

- **At `cooney1981`'s measured absolute CMC postures** (19 adults, biplane radiographs; Table III, flexion, abduction, pronation), the model's thumb pad is far from the index's:
  - tip pinch (28.0°, −18.2°, 18.7°): 42.6 mm;
  - lateral pinch (20.5°, −23.2°, 13.6°): 34.1 mm.
  - Cooney's frame is not `halilaj2013`'s, so this is a reading, not a target.
- **The nearest postures go the other way from Cooney's.** They are at the model's CMC extension (−20°) and adduction (−33.7°), where Cooney measures flexion (+28°) in tip pinch.
- **H2c's build note** says the model's CMC "flexion" moves the metacarpal head proximally, palmarly and radially (−24.0, +17.0, +9.9 mm/rad in the hand's distal, palmar, radial axes), and its "abduction" dorsally and radially (−12.7, −18.6, +19.7).
  - Clinically, flexion carries the thumb ulnarly across the palm, and palmar abduction carries it palmarly.
- **Judgement, not settled here:** the sense of the CMC's FE and AA coordinates, or the thumb's placement, is the likelier cause than the missing freedom. The atlas draws the first metacarpal 17.6° from where the CT's would lie (H2c).
  - The muscles' CMC moment arms pass `smutz1998` by construction, in the coordinates' own sense. So if a sense is reversed, the muscles pull the thumb the reverse way physically, and T-M1 would not show it.
- **The next check:** the CMC's motion per coordinate in the trapezial frame against `crisco2015`'s description (flexion volar, abduction radial in `halilaj2013`'s frame). It needs the CT trapezium's frame laid on the hand, which `digit_joints.py` writes.

## 3. The grip law on the phalanges and the 8.5 kg curl

### 3.1 What was built (`biomech_arm::hand::handle`)

- **`FingerGrip`:**
  - It finds the flexion of each touching phalanx's own joint (MCP, PIP or DIP) at which every contact presses into the handle by the same depth, by Newton's method at 0 and 1 mm.
  - With the contacts' equal stiffness (the hand's 27 N/mm shared, H2b), the squeeze is the hand's stiffness times that depth.
  - `steer` sets the fingers' targets (angle, speed, acceleration) from the plan's squeeze and its rates (`GripPlan::wanted_with_rates`), as `GripPlan::steer` sets H1's grasp angle.
- **`held_in_hand`:**
  - the fingers at the measured grip posture on the fitted handle;
  - the object half at the palm's contact and half shared among the twelve phalanx contacts (as H1 carries it at its two contacts);
  - the contacts added to the model and counted by the controller.
- **`HandleContacts`** is now damped as H1's handle is: 135 N·s/m shared among the contacts, on the pad point's speed into the handle.
- **`GripLaw::plan_on` and `grasp::handle_load_on`:** the plan on the fitted handle's squeeze direction, with no wrap factor (the contacts are explicit).
- **`hand_h2_curl.rs`** (ignored, long): the curl of `grasp.rs` with 8.5 kg on either hand. The elbow goes 20 → 110° in 1 s and holds 0.5 s; the shoulder, the forearm's turn and the wrist are held; everything else is tracked.

### 3.2 Results (measured)

| | H1 (lumped grasp) | H2 (phalanges) |
|---|---|---|
| Coordinates, muscles | elbow, grasp | 23, 77 |
| Elbow strayed, ended | 0.023°, +0.0001° | — |
| Least margin (1 = slipping) | 1.80; in the hold 1.88–1.89 | — |
| Squeeze held / planned | 76.7–175.9 / 71.8–158.6 N | 72 N planned at the start |
| FDS + FDP | 142.7–626.7 N | — |
| Steps, time | 1,213, 11 s | stops at t = 0 |

**Why H2's curl does not start:**
- To hold the start the controller puts 12 muscles at their ceiling: FDS ring and little (both parts), the first and second dorsal and the second and third palmar interossei, all four lumbricals, and flexor digiti minimi.
- The first integration step then has an activation of 1.0000001. The muscle model rejects it.
- So the start is not held. The fingers cannot press the handle with equal depths at 72 N while the knuckles' deviation is balanced.
- **Reading (judgement):**
  - The handle lies 23° oblique to the knuckles, so each contact's normal has a sideways part at the MCP. Those parts must be held by the interossei, which section 1.3 measures at about 0.4 of their in vivo strength.
  - And the dynamic contacts push only along their normals. H2c's static grip used friction cones; without them it held 194 N, and that LP chose each contact's force freely, where the steering asks equal ones.
  - Unequal depths, following the measured finger shares (T-G2), and friction at the contacts in the dynamics are the next steps. The second needs a tangential contact law.
- The integration was not forced past t = 0 (for example by clamping activations). A start the muscles cannot hold is a result, not a numerical nuisance.

## 4. The default, and what moved

**H1 stays the default.** H2 fails:
- T-F2 (four directions);
- the pinches;
- the new abduction test;
- the dynamic curl.

`arm.json` changes only in its `hand` key: the CMC's third axis and link, its passive law with couplings, and the empty `ligaments` list (not written).

**What moves:**
- No H1 number moves. The grasp, grip-law and curl tests read `grasp`, which this round touched only by refactoring:
  - `handle_load` calls `handle_load_on` with the grasp's handle;
  - `GripLaw::plan` calls `plan_on` with it.
  The H1 8.5 kg curl above runs on the default.
- H2's numbers, with H1's for comparison:
  - grip 324 N with the wrist straight (H1 377 N at the base);
  - the 8.5 kg squeeze: 155 N asked, 324 N held;
  - abduction 14.1 N;
  - the pinches not reached;
  - the curl not started.

## 5. For the owner and the data list

**Data requests** (added to `data-requests.md`):
1. **`werner2003`'s full text:** the finger MCPs' varus and valgus moment against angle at 0–90° of flexion. These are the collaterals' slopes after the lax region, which the lines need.
2. **An in vivo measure of the interossei's strength or moment arms under load** (MRI or ultrasound FDI volume in young adults; moment arms under load). It would tell why the model abducts at 0.38 of `sars2018`.

**Real trade-offs:**
1. **The interossei's strength.** The measured sideways strength is about 2.7 times the cadaver-based model's.
   - Keep the cadaver PCSA (and fail `sars2018` and T-F2's sideways directions) until an in vivo volume is found?
   - Or take the in vivo abduction moment as the interossei's capacity (derived from `sars2018`, which would then no longer be a test)?
2. **The thumb CMC's sense.** Should the next hand round check the FE and AA coordinates' motion against `crisco2015`'s frame before anything else in the thumb? The pinches cannot be judged until it is settled.

## 6. Checks

- **Workspace tests** (measure profile, `--no-fail-fast`, after merging the working branch with joint round 16): **1,393 passed, 34 failed, 110 ignored.**
  - The run counted 35: this round's passive-law unit test failed because a wall lay on its sampling grid (a kink under central differences). It was fixed and re-run.
  - The 31 failures that are not this round's read no hand: wrist strength ×3, fibre ranges ×2, stature, fit-to-person ×3, joint levers ×4, the anatomy chapter's tables ×2, beside-the-bodies, held tendons, the laboratory's chapter, the real elbow ×3, valgus stiffness, opening under a moment, the weight curl, grip strength, the grasp chapter, bone bending, six freedoms, ligament bundles, a muscle held at both ends, and `grasp.rs` ×2 (H2c's list, plus the merged lanes').
- **This round's failures, each a measured miss, none loosened:**
  - `the_index_fingertips_largest_forces_lie_within_the_measured_spread` (T-F2): as before;
  - `pinch_between_the_thumb_and_the_index_against_the_norms`: as before (pads nearer);
  - `the_index_abducts_with_its_measured_strength`: new.
- **The curl test** is ignored by default (long) and fails when run: H2's start.
- **Other checks:**
  - `cargo clippy -p biomech_arm -p arm_builder --all-targets -D warnings`: clean;
  - `arm_builder --check` ok; `sources.py check` 2,151 sources ok; `./book/build.sh` built; labcheck 109 laboratories, 0 failed;
  - proofs: not touched.

## Sources

New in `reference/sources/hand-h2d.toml`:

| Id | Citation | Read | Used for |
|---|---|---|---|
| `sars2018` | Sars et al. 2018, Front Physiol 9:637 (CC BY) | full | the abduction test |
| `cooney1981` | Cooney et al. 1981, JBJS Am 63:1371 | full | the measured CMC postures (reported) |
| `crisco2015b` | Crisco et al. 2015, J Biomech Eng 137:101002 | full | the coupling's signs (corroboration) |
| `dy2013a` | Dy et al. 2013, J Hand Surg Am 38:124 | abstract | the RCL's attachments |
| `dy2013b` | Dy et al. 2013, J Hand Surg Am 38:1324 (PMC3755456) | full | the knuckle's sideways laxity |
| `werner2003` | Werner et al. 2003, J Hand Surg Am 28:1044 | abstract | the moment–angle slopes (data request) |
| `lutsky2014` | Lutsky et al. 2014, J Hand Surg Am 39:1088 | abstract | in vivo laxity |
| `minami1985` | Minami et al. 1985, J Hand Surg Am 10:255 | abstract | the restraints' roles |
| `carter1990` | Carter et al. 1990, J Neurophysiol 64:105 | abstract | abduction strength (corroboration) |
| `li2003` | Li et al. 2003, Clin Biomech 18:908 | abstract | abduction strength (corroboration) |
| `infantolino2010` | Infantolino & Challis 2010, J Anat 216:463 | full | FDI PCSA and moment arm (cross-check) |
| `sun2017` | Sun et al. 2017, J Hand Surg Eur 42:610 | abstract | collateral length change in vivo |

**Registry ids used:** `valerocuevas1998`, `an1983`, `jacobson1992`, `kalshoven2024`, `crisco2015`, `halilaj2013`, `wu-isb-upper-limb-2005`, `minami1984`, `massywestropp2023`, `chao1989`, `valerocuevas2003`, `nataraj2015`, `smutz1998`, `dong2013`, `shimawaki2019`.

**Corrections the helper found** (not yet applied to the registry):
- `kataoka2011`: pages 1318–1325 (PMID 21792498);
- `crisco2015`: the coupled rotation comes from the axis elevations, with no SD of its own, and the external rotation goes with adduction.

**Leads not registered:**
- `goto2014` (n 1, 4D-CT circumduction);
- `goubier2009` (200 hands, axial rotation 21°);
- `chang2008`;
- `li2007` (flexion–pronation coupling, abstract);
- `walker2025` (CMC ligament stiffness, CC BY);
- `kawanishi2018`;
- `inaba2024`;
- `tanaka2024`;
- `bouredoucen2026` (review).
