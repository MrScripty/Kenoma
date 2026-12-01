# Own-mesh stage 7: the shoulder's measured attachment sites and the capsule's humeral ends, staged

Written on 2026-12-01 by the own-mesh lane, on branch `worktree-agent-a4821ae7cb0a86bf1`, fast-forwarded to `feature/accurate-arm-baseline` at `8120406a` (research lane R54a merged).

**Build and timing.**
- Own `target/`, `measure` profile only; `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads.
- One build, test or run at a time (shared-machine rules of 2026-12-01). Power 45 W under contention, so no wall times are compared.
- No helper was used. A detached worktree made for baseline runs was removed unused (its head, `8120406a`, is on this branch); the default with the toggle off builds the committed `arm.json` byte for byte, so the default serves as its own baseline.

**This round stages; no default changed.**
- Everything is behind `[shoulder_sites]` of `spec.toml`, off by default. `arm.json`, `tissue.json` and the elbow's files are unchanged; `build-report.md` gains two lines (the toggle's state, and the capsule lines' notes, which the builder had collected since shoulder round 1 but never printed).
- **Tissue round T24 had not been reported merged when this round ended, so nothing was flipped** (lead's instruction). Section 5 says which stage could be flipped, and why the others should not be.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here or in R54a on measured values (the deposit's centroids in our frames).
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter, lab or window pins; not compared with any measurement.

**Words.**
- **GH**: the centre of a sphere fitted to the humeral head. **EL, EM**: the lateral and medial epicondyles. **AA, TS, AI**: the scapula's acromial angle, the root of its spine and its inferior angle (the ISB's landmarks).
- **Articular margin**: the edge of the head's cartilage. **Articular axis**: the direction from GH to the middle of the cartilage.
- **Clock**: a position round the head seen face-on, 12 superior and 3 anterior on a right shoulder.
- **The deposit**: the Delft shoulder deposit `veeger2024-4tu` (CC0): the VU study's right shoulders (embalmed, 74–90 y) and Klein Breteler's l1091r (`kleinbreteler1996`, 1 man of 56 y).
- **Stage**: one of the toggle's four parts: `shaft`, `head`, `capsule`, `origins`.
- **The set**: the variant `mean-bones` (the MULTIS mean humerus, ulna and radius).

## Summary

1. **Built (section 1):** R54a's measured sites in `crates/arm_builder/src/sites.rs`, staged in four stages.
   - **Shaft:** the deltoid's three parts, pectoralis major, latissimus dorsi, teres major and coracobrachialis, in R44a's humeral frame from GH, the proximal offset a share of |GH − mid(EL, EM)|.
   - **Head:** a new head frame (the head's sphere, its articular axis, the measured 76° margin of `zhang2023-humerus`, a clock), fitted on whichever humerus the model is built on. Each cuff site is the outermost bone on a ray from the head's centre at its clock and its distance beyond the margin.
   - **Capsule:** the six capsule lines' humeral ends on the same frame (`dekker2020`'s clocks, half `momma2018`'s band widths beyond the margin), in place of 75° from the glenoid's facing direction. The inferior bands' lengths (`nourissat2024`, 47 and 54 mm) are now checks, not fitted.
   - **Origins:** twelve origins on the scapula and clavicle in the ISB frame from AA, the lateral offset a share of |AA − TS|.
   - A muscle drawn as parts (pectoralis major, latissimus, infraspinatus's and subscapularis's origins) moves its parts together onto the measured centroid and keeps the atlas's spacing (`group`; constructed).
2. **Every site lands where measured (section 2).** With every stage on, the shaft insertions sit within 0.0–0.9 SD of the deposit on both bone sets (before: the rear deltoid −3.8 SD, teres major −2.1 SD on the set); the deltoid's distances to latissimus and teres major meet `moatshe2018` (z −0.2 and −1.1; before +2.4 and +2.9); eleven of twelve origins lie within 1.2 SD (before: supraspinatus +3.4, subscapularis +3.8). The exception is the biceps short head, whose measured place (three men) lies 9.5 mm off the atlas coracoid (z +4.5; before +5.6).
3. **The head frame (section 2.1).** It re-fits its own sphere on each bone: 22.20 mm on the atlas, 24.87 on the mean humerus. **The variant does not re-fit the model's head sphere**: it carries the atlas's 22.9 mm by the map's local scale, to 24.3 mm (0.6 mm under the fitted mean head). The bone's own margin reads 82.1° (atlas) and 75.8° (mean), against the measured 76°.
4. **The measured shoulder tests, stage by stage (section 3).** On the atlas bones (the default's):
   - **`capsule`: no verdict changes.** The inferior bands measure 39.2 and 49.1 mm in their taut postures (−1.3 and −0.7 SD of `nourissat2024`), a new check that passes. The capsule's calibrated sheet factor rises from 5.02 to 12.10.
   - **`head`: two measured regressions.** Teres minor now flexes the arm where Ackland's eight shoulders extend it (+8.0 mm against −18.7 at 2.5°), and supraspinatus's fibres reach 0.39 of optimal with the girdle moving (band above 0.4). Cause: the measured insertion lies on the humeral neck, 3.2 mm inside the head's sphere, so its wrapping sphere shrinks to 17.8 mm and the line cuts through the head.
   - **`origins`: one measured regression.** Subscapularis's superior part turns from +2.1 to −2.7 mm of flexion leverage at 2.5° (measured +35.3): its origin moves 27 mm down with the muscle's measured centroid, onto the line its middle part already takes. The moving girdle's deltoid middle gains (11.2 against 7.4 mm, measured 29.1).
   - **`shaft`: three measured regressions.** With the girdle moving, pectoralis major's and latissimus's inferior parts move more than 20 mm off Ackland's abduction levers; latissimus's middle part stops turning the arm inward at 40° of outward rotation (Gray). The pooled strength check still passes (adduction 1.20 against 1 ± 0.23), but Holzbaur's model-own windows fail (1.11 against 0.8–1.1). Teres major's flexion lever comes within 20 mm.
   - **On the mean bones, all stages together:** the shaft and Moatshe checks pass and the capsule no longer pulls in mid-range (stage 5's row 20). Ackland's lists gain the same two wrong-signed levers as on the atlas (subscapularis superior, teres minor); pooled adduction strength rises to 1.30 (fails, 1 ± 0.23); the anterior inferior band measures 34.5 mm (−2.1 SD).
   - **The supraspinatus fibre-length failure (R54a's judgement):** its measured origin helps a little (0.38 → 0.39 of optimal at the shortest, girdle fixed; 0.42 → 0.44 moving), not enough to pass. The head stage makes it worse (0.35).
5. **Recommendation (section 5).** Flip the `capsule` stage once T24 has merged: it changes no measured verdict on the default, and it replaces a rule that is not like for like. Keep `head`, `origins` and `shaft` staged: each regresses a measured check, for the causes above.
6. **Workspace (sections 4 and 6).** `shoulder-capsule` changes no verdict over the whole workspace (after the merge: 1,577 / 59 / 151, as the default). Before the merge: default 1,572 / 59 / 151 (stage 5's base plus this round's six tests, three of which fail on the committed model); `shoulder-sites` 1,555 / 76 / 151: 20 newly fail (4 measured, 5 model-own windows, 11 quotes), 3 newly pass. The `origins` stage also moves the biceps's and triceps's scapular origins, so the elbow's quotes move and the weight-curl lab stops at its start (7.1 N·m short).

## 1. What was built

### 1.1 Code

| File | Change |
|---|---|
| `crates/arm_builder/src/spec.rs` | `[shoulder_sites]` (`on`: the stages built; `margin_deg`, its source and note); an attachment's `staged_site`, built only when its `stage` is on, in place of its `site`, footprint or atlas contact; site frames `head` and `scapula`; `from = "GH"` and `proximal_fraction` for the humeral frame; `group` |
| `crates/arm_builder/src/sites.rs` | `HeadFrame` (fit, rays, clock), `ScapulaFrame`, `target`, group shifts; the frame math's unit tests |
| `crates/arm_builder/src/surface.rs` | `Bone::outermost_on_ray` (Möller–Trumbore over the bone's triangles) |
| `crates/arm_builder/src/muscles.rs` | the stage-7 frames; the parts of a group measured ahead, so one shift moves them all; the atlas-end computation moved into `carried_ends` |
| `crates/arm_builder/src/girdle.rs` | the capsule's ends by the head frame under the `capsule` stage; the IGHL lengths then a check, written into each line's provenance; the ISB landmark rule shared (`isb_scapula_landmarks`); the capsule lines' notes printed |
| `crates/arm_builder/src/variants.rs` | a variant's `shoulder_sites` turns stages on |
| `models/arm/variants.toml` | `shoulder-sites` (atlas, all stages), `shoulder-capsule` (atlas, capsule only), `mean-bones-shoulder` (the set, all stages) |
| `crates/biomech_arm/tests/shoulder_sites.rs` | four measured tests (section 2) |
| `tools/research/ownmesh7/` | `runs.sh` (workspace on a state), `shoulder.sh` (the shoulder's tests and labs on a state), `ackland.sh` and `ackland_diff.py` (Ackland's lists per state), `ackland_lists.py`, `moved.py` (how far each site moved) |

### 1.2 The head frame (constructed; R54a section 3.1's rule)

- **Sphere:** fitted to the bone within 30 mm of its top along the humeral frame's superior axis, refitted 8 times on the bone within 1.5 mm of it (own-mesh stage 1's rule).
- **Articular axis:** of the directions within 60° of the inliers' mean, the one whose smallest margin over 12 sectors is largest. A sector's margin is the first 2.5° ring outwards in which less than half the bone lies within 1 mm of the sphere.
- **Read by area.** R54a read the vertices of stage 3's evenly remeshed bones. The atlas humerus's own triangles are uneven, and read by vertex count the rule found an axis pointing forward (0.66, 0.31, −0.69). The builder now weights each surface sample by the area it stands for, and reproduces R54a: centre within 0.1 mm, radius 22.20 against 22.15 mm, axis 8° from R54a's, mean margin 82.1° against 83.5°. On the mean humerus: 24.87 mm (R54a 24.86), axis 4° from R54a's, margin 75.8° (76.7°).
- **The margin the sites are placed from: 76.0°**, `zhang2023-humerus`'s half arc on CT (75.9° coronal, 76.0° transverse, 80 humeri, 42 M 38 F, sexes weighted equally). The bone's own margin is reported beside it as a check; R54a advises the measured 76° or the bone's mean, never a sector's (sectors scatter 10–15°).
- **A site:** the outermost bone on the ray from the sphere's centre, turned from the axis by the margin plus its distance over the sphere's radius, towards its clock.
- **A capsule end** is the same point, moved out along the ray, where it lies inside, to 1 mm outside the model's head sphere about the joint's centre (a path's end must lie outside the surface it wraps; constructed, as the committed rule's 1 mm). On the atlas the bone lies 1.0–4.5 mm inside that sphere at five of the six ends; on the set 1.2–7.8 mm.

### 1.3 The sites and their labels

The values and every source are in `spec.toml` (each `staged_site`'s `note`, `subjects` and `kind`) and in the register (`models/arm/register/arm.toml`, 40 entries).

| Stage | Sites | Label | Subjects (sex always) |
|---|---|---|---|
| shaft | deltoid ×3, pectoralis major (3 parts, one group), latissimus (3 parts, one group), teres major, coracobrachialis | derived (the deposit's centroids, R54a) | 6–7 right shoulders, 4–5 M and 2 F; sexes weighted equally; **the female means rest on the deposit's 2 women** |
| head | supraspinatus 0.19 h, 8.65 mm; infraspinatus superior 10.63 h and inferior 10.01 h, 11.85 mm; teres minor 8.99 h, 14.1 mm; subscapularis superior 2.40 h, 11.2 mm, middle 3.53 h, 13.4 mm, inferior 4.66 h, 23.9 mm | derived; the parts' spread over the footprint's clock span about its centroid constructed | clocks: 1 M, 81 y (`vanbeesel2025`); distances: `momma2018` (4 M 7 F, not split), `mochizuki2008` (abstract), `dugas2002` (sex not reported), `gabardo2024` (4 F 2 M; its per-level distances 3.2 / 5.4 / 15.9 mm set the three subscapularis parts) |
| capsule | SGHL 2.55, CHL 2.58, MGHL 3.95, IGHL anterior 7.0, posterior 6.45, posterior capsule 4.2 mm beyond the margin, at the spec's clocks | derived (half `momma2018`'s widths); clocks `dekker2020`, **abstract only**; the posterior capsule's 9.5 h judged | `momma2018` 4 M 7 F; `dekker2020` 10 shoulders, sex not in the abstract |
| origins | deltoid ×3, supraspinatus, infraspinatus (group), teres minor, subscapularis (group), teres major, coracobrachialis, biceps short and long, triceps long | derived (the deposit's centroids) | 6–7 shoulders (4–5 M, 2 F); the biceps heads 3 M, **no women: the female half missing, recorded, not filled** |

- **Abstract-only values:** `dekker2020`'s capsule clocks were already in the default; by the owner's rule they may stay as defaults once an independent measured check passes, and they are flagged on the gap list (`gaps.toml` rank 26). The independent check, `nourissat2024`'s band lengths, passes on the atlas and fails on the set's anterior band (section 3.3).
- `mochizuki2008` (abstract) enters the supraspinatus's and infraspinatus's distances; flagged on the same gap entry.

## 2. The sites against the measurements

### 2.1 Where each site moved (`moved.py`)

Distances from the atlas contact centre; "onto the bone" is how far the frame's place lay from the bone's surface.

| Site | Atlas: moved, onto the bone | Set: moved, onto the bone |
|---|---|---|
| deltoid spinal insertion | 30.3, 6.4 mm | 30.0, 2.1 |
| deltoid clavicular / acromial insertion | 16.7, 3.9 / 14.6, 6.8 | 16.2, 1.5 / 11.5, 0.8 |
| teres major insertion | 15.3, 2.2 | 17.3, 1.7 |
| pectoralis major parts | 11.3–11.6 (group 11 mm) | 11.7–13.9 |
| latissimus parts | 9.3–11.0 | 9.5–11.1 |
| coracobrachialis insertion | 2.1, 8.5 | 5.1, 1.8 |
| teres minor insertion | 22.4; 112.4° from the axis, 3.2 mm inside the head's sphere | 20.4; 108.5°, 3.7 mm inside |
| subscapularis insertions | 10.9 / 3.3 / 9.0 | 11.3 / 3.9 / 6.7 |
| infraspinatus insertions | 5.9 / 4.2 | 12.7 / 10.9 |
| supraspinatus insertion | 2.5; 98.3° from the axis | 3.1; 95.9° |
| supraspinatus origin | 25.4 | 25.7 |
| subscapularis origins (group 27 mm) | 30.1 / 27.8 / 28.0 | the same scapula |
| biceps short origin | 3.9, **9.5 onto the bone** | the same |
| triceps long origin | 10.4 | the same |

### 2.2 The new tests (`crates/biomech_arm/tests/shoulder_sites.rs`)

All weight the sexes equally as their sources do, record each source's sex, and hold a site within 2 SD.

| Test | Measurement | Default | `shoulder-sites` | `mean-bones` | `mean-bones-shoulder` |
|---|---|---|---|---|---|
| `shoulder_shaft_insertions_against_the_delft_deposit_r54a` | the deposit's 7 shaft centroids (n 6–7) | FAIL: rear deltoid −3.8 SD | pass (all within 0.9 SD) | FAIL: rear deltoid −3.7, teres major anterior −2.1 | pass (within 0.4) |
| `shoulder_insertion_distances_against_moatshe_2018` | deltoid–latissimus, deltoid–teres major, latissimus–teres major (`moatshe2018`, 10 shoulders, 5 F 5 M; SD from the 95 % CI with t₉) | FAIL: +2.4, +2.9 | pass (−0.2, −1.1, +0.6) | FAIL: +2.5, +3.0 | pass |
| `shoulder_origins_against_the_delft_deposit_r54a` | the deposit's 12 origin centroids | FAIL: supraspinatus up −2.6, lateral +3.4; subscapularis up +3.8; biceps short up +5.6 | FAIL: biceps short up +4.5 only | as the default | as `shoulder-sites` |
| `inferior_glenohumeral_band_lengths_against_nourissat_2024` | 47 ± 6 and 54 ± 7 mm (12 shoulders, 8 M 4 F, not split) | fitted, not a check (prints so) | pass: 39.2 (−1.3), 49.1 (−0.7) | fitted | **FAIL: 34.5 (−2.1)**, 55.1 (+0.2) |

- **Pectoralis major against Moatshe** is printed, not held: Moatshe's footprint is 46.0 mm long against 68.8 (`bois2020`) and 81.4 mm (`ganokroj2022`), so its centre lies higher than a footprint of measured length puts it (R54a section 2.3; judged). With the deposit's centroid the model reads deltoid–pectoralis 23.3 mm (Moatshe 43.5, −2.4 SD) and pectoralis–latissimus 33.7 (17.8, +2.0).
- **The biceps short head** cannot reach its measured place on the atlas coracoid: the deposit's three men put it 9.5 mm below AA, where the atlas scapula has no bone. Data request 1.OM7.
- **Telling the bones apart:** the tests read the landmarks' column by stage 4b's measured pronator teres origin, which lies within 1 mm of its site in its own column and about 10 mm from it in the other (an earlier rule by humerus length chose wrongly; replaced before any result here).

## 3. The measured shoulder tests, by stage

Runs: `tools/research/ownmesh7/shoulder.sh` (biomech_arm's `atlas_shoulder` and `shoulder_sites`; the shoulder labs `shoulder_girdle`, `joint_levers`, `whole_arm`) on the default, `shoulder-sites`, each stage alone on the atlas (scratch variants built from the same spec, not committed; `shoulder-capsule` is kept), `mean-bones` and `mean-bones-shoulder`. Ackland's lists: `ackland.sh`, one test at a time. Logs in `local/om7/` (not committed).

### 3.1 Verdict changes on the atlas bones (against the default)

| Test | capsule | head | origins | shaft | all (`shoulder-sites`) | Kind |
|---|---|---|---|---|---|---|
| `shoulder_moment_arms_compared_with_ackland_2008` | — | **FAIL**: teres minor flexion wrong way (+8.0 against −18.7 mm) and >20 mm off | **FAIL**: subscapularis superior flexion wrong way (−2.7 against +35.3) | — | FAIL (both) | measured (`ackland2008`) |
| `girdle_moment_arms_compared_with_ackland_2008` | — | **FAIL**: teres minor as above | changes only the 20 mm list: deltoid middle abduction now within (11.2 against 29.1; was 7.4) | **FAIL**: pectoralis major inferior (−59.3 against −33.6) and latissimus inferior abduction (−59.5 against −38.1) >20 mm off; teres major flexion now within | FAIL (all of these) | measured |
| `shoulder_fibre_lengths_with_the_moving_girdle` | — | **FAIL**: supraspinatus 0.39 (band > 0.4) | — | — | **FAIL**: subscapularis superior 0.38 | measured band (working range) |
| `shoulder_muscles_act_as_anatomy_says` | — | — | — | **FAIL**: latissimus middle at 40° outward rotation turns the arm outward (+1.9 mm) | FAIL | measured (Gray, qualitative) |
| `shoulder_strength_compared_with_each_man_of_holzbaur_2007` | — | — | — | FAIL: adduction 1.11 (window 0.8–1.1) | FAIL: 1.12 | model-own window (its comment: "a window on the model's value") |
| `girdle_shoulder_strength_compared_with_holzbaur_2007` | — | — | — | — | FAIL: 1.17 (0.9–1.15) | model-own window |
| the three held-kilogram runs and `tendons_reckoned_at_slack_length_…` | — | stray 0.237 / 0.222° (0.23, 0.2) | fibre work, stray, 0.21° end | activation 0.387 (0.38), fibre work 11.87 (11.92) | fibre work 11.53 (11.41); stray 0.207 (0.2), 3.46° | model-own |
| labs: `joint_levers_*` (3), `whole_arm_worked_example_*` | — | `joint_levers_steps` | all four | `joint_levers_steps` | all four | model-own quotes |
| `shoulder_shaft_insertions_…`, `…_moatshe_2018` (new) | — | — | — | pass | pass | measured |

- **`capsule`: no verdict changes** on the atlas. `the_capsule_restrains_only_the_ends_of_the_range` still passes: silent at rest and in mid-range, −0.00 N·m at the strain-free reference, 3 N·m at 54.7° by the recalibrated factor (5.02 → 12.10). Past the measured point the curve is steeper: 4.05 against 3.74 N·m at −20°, 14.8 against 8.3 at −50°. The anterior band stands at 17.9 % strain at `nourissat2024`'s fully-taut angles (−3.9 % before).
- **Pooled strength**, the like-for-like measured check (`shoulder_strength_against_every_study_pooled_by_subjects`): adduction 1.09 → 1.20 (shaft) → 1.23 (all), within one pooled SD (0.23); passes.
- **Supraspinatus's fibre-length failure** (`shoulder_fibre_lengths_over_the_ranges_of_motion`, fixed girdle; R54a judged the origin may bear on it): 0.38 default, 0.39 with the measured origin, 0.35 with the head's insertion, 0.36 with all. Not passed by any stage.

**Causes (judged from the readings above):**
- **Teres minor (head).** The measured insertion (8.99 h, 14.1 mm beyond the margin, 112° from the axis) lies on the neck, 3.2 mm inside the head's sphere (3.7 on the set). The builder keeps a wrapping sphere's ends outside it, so teres minor's sphere shrinks from 22.9 to 17.8 mm and its line passes through the head; at the side it then flexes the arm. The committed insertion sat at 10.8 h where infraspinatus does (deposit z +2.7), and from there it extended the arm with 3.8 mm (measured 18.7): its pass was on the sign only. A surface that lets a line end on the neck below the head is needed (the head-and-neck surface also keeps its sphere outside the ends, so it does not serve).
- **Subscapularis superior (origins).** The deposit's centroid puts the muscle's origin 26 mm lower than the atlas's (z +3.8); the three parts move together, and the superior part takes the line the middle part already had, which turns the arm the wrong way at the start of flexion (a known disagreement of the middle and inferior parts). Its committed lever, +2.1 mm against +35.3, passed on the sign only.
- **Pectoralis major and latissimus (shaft).** The measured centroids are lower (pectoralis) and more lateral (latissimus) than the atlas's; with the parts' atlas spacing kept, their inferior parts' adduction levers grow 9–13 mm, beyond Ackland's by more than 20 mm, and adduction strength by 0.11. Latissimus's middle part, 1.7 mm more lateral, passes the humerus's axis at 40° of outward rotation. Pectoralis major's and latissimus's footprints are 69–81 and 37 mm long (`bois2020`, `ganokroj2022`, `moatshe2018`); the parts' spacing along them is the atlas's (not measured), and is the next thing to measure.

### 3.2 On the mean bones (`mean-bones` → `mean-bones-shoulder`)

Stage 5's five shoulder failures on the set (its rows 16–20):

| Row | Check | `mean-bones` | `mean-bones-shoulder` |
|---|---|---|---|
| 16 | Ackland, fixed girdle: the pinned lists | the wrong-signed list is the default's; the 20 mm list loses pectoralis major superior abduction (now within) | the wrong-signed list gains subscapularis superior and teres minor flexion, the 20 mm list teres minor; pectoralis major superior abduction is beyond 20 mm again |
| 17 | Holzbaur adduction (model-own windows) | 1.11 | 1.21 (fixed), 1.24 (moving) |
| 18 | subacromial space at 120° | 7.9 mm | 7.9 mm (the test reads the atlas humerus's OBJ; not valid on a variant) |
| 19 | supraspinatus's fibres, moving girdle | fail (0.36) | **stops**: `Wrap(PointInside)`, a path point inside a wrapping surface in some posture of the moving girdle (not traced; no such stop on the atlas) |
| 20 | the capsule silent in mid-range | the posterior IGHL pulls 10.5 N | **silent**; fails instead at the strain-free reference, 0.47 N·m (the test's model poses are the atlas's: judged not valid on a variant) |

Newly failing on the set: `girdle_moment_arms_…` (as on the atlas), `girdle_shoulder_strength_…` (model-own), and **`shoulder_strength_against_every_study_pooled_by_subjects` (measured): adduction 1.30 against 1 ± 0.23** (1.18 on `mean-bones`). Newly passing: the shaft and Moatshe tests.

### 3.3 The capsule's ends and lengths

| Line | Committed (atlas): end, length in the first taut posture | `shoulder-capsule`: from the axis, length | `mean-bones-shoulder` |
|---|---|---|---|
| SGHL | 97° from the glenoid-facing centre, fitted to 31.6 mm (R18c, derived) | 82.6°, 44.0 mm | 81.9°, 46.7 |
| CHL | 95°, fitted to 29.9 mm | 82.7°, 46.8 | 81.9°, 57.6 |
| MGHL | 75° | 86.2°, 39.0 | 85.1°, 43.1 |
| IGHL anterior | 110°, fitted to 47 mm | 94.1°, **39.2** (47 ± 6, −1.3 SD) | 92.1°, **34.5 (−2.1 SD)** |
| IGHL posterior | 70°, fitted to 54 mm | 92.6°, **49.1** (54 ± 7, −0.7 SD) | 90.9°, **55.1 (+0.2)** |
| posterior capsule | 75° | 86.8°, 41.0 | 85.7°, 44.0 |

SGHL's and CHL's 31.6 and 29.9 mm were R18c's derived lengths (stiffness per strain over boardman1996's structural stiffness), not measurements; their lines carry structural stiffness in N/mm, which the length does not change.

## 4. The workspace

Runs: `tools/research/ownmesh7/runs.sh default` and `runs.sh shoulder-sites` (the variant's `arm.json` copied over the committed one and restored from git afterwards), measure profile, 4 test threads, one after the other. Logs in `local/om7/ws/` (not committed); compared with `tools/research/ownmesh3/compare_tests.py`.

| State | Passed | Failed | Ignored |
|---|---|---|---|
| Default (toggle off) | 1,572 | 59 | 151 |
| `shoulder-sites` (every stage on, atlas bones) | 1,555 | 76 | 151 |

- **The default against stage 5's base** (1,569 / 56 / 151 after its merge): `arm.json` is unchanged, so the only differences are this round's six new tests. The two frame unit tests and the capsule-length test pass; **the three deposit and Moatshe tests fail on the committed model**, recording its measured disagreements (rear deltoid −3.8 SD; the deltoid's distances +2.4 and +2.9 SD; four origins). These are new measured failures of the default, not regressions.
- **Default → `shoulder-sites`: 20 tests newly fail, 3 newly pass.**
  - Newly passing: `shoulder_shaft_insertions_against_the_delft_deposit_r54a`, `shoulder_insertion_distances_against_moatshe_2018` (measured); `tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone` (body over line 0.85 on the default; it compares the committed atlas tissue with the changed lines, so not counted; judged).
  - **Measured (4):** `shoulder_moment_arms_compared_with_ackland_2008`, `girdle_moment_arms_compared_with_ackland_2008`, `shoulder_fibre_lengths_with_the_moving_girdle`, `shoulder_muscles_act_as_anatomy_says` (section 3.1).
  - **Model-own windows (5):** `shoulder_strength_compared_with_each_man_of_holzbaur_2007`, `girdle_shoulder_strength_compared_with_holzbaur_2007`, `tendons_reckoned_at_slack_length_leave_the_held_arm_off_its_target`, `the_whole_arm_moves_a_held_kilogram_to_a_target_pose`, `…_with_stretching_tendons`.
  - **Lab and chapter quotes (11):** `arm.rs` `elbow_strength_steps_read_as_the_chapter_says` (16 against 17 %), `weight_curl_gives_the_numbers_its_chapter_quotes`, `whole_arm_worked_example_and_steps_read_as_the_chapter_says`; `arm_catchup` `beside_the_bodies_reproduces_the_worked_example` (57.2 N·m); `arm_part` `fit_to_person_*` ×3 (the elbow's bending 67.0 against 69.8 N·m; shoulder ratios 0.57 against 0.60), `joint_levers_*` ×3; `joints.rs` `flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives`.
  - **The weight curl stops at its start** (0.02 s, 7.1 N·m short), not only at the chapter's deliberately too-fast move. A targeted run per stage (`local/om7/quotes.sh`) puts every elbow quote, the curl and `beside_the_bodies` on the **`origins` stage**: it moves the biceps's two heads' and triceps long head's origins on the scapula (7.0, 3.9 and 10.4 mm), so their tendon slack lengths and the elbow's flexion strength change (69.8 → 67.0 N·m at the model's size). `fit_to_person`'s shoulder ratios move with `shaft` and `head` too. **The `capsule` stage changes none of these.**
- Counted: 4 measured + 5 model-own windows + 11 quotes = 20 newly failing; 2 measured gains + 1 not counted = 3 newly passing.
- `shoulder-capsule` alone, run through the whole workspace after the merge (section 6), changes no verdict.

## 5. Recommendation

- **Flip the `capsule` stage** when the lead reports T24 merged: no measured verdict changes on the default; the inferior bands' measured lengths become a passing check; the rule it replaces is not like for like (R54a section 3.2). Its cost: the calibrated sheet factor rises to 12.10, and the abstract-only clocks of `dekker2020` (already in the default) are now flagged on the gap list. On the set its anterior band falls to −2.1 SD; that is for the set's switch-over.
- **Keep `head` staged** until the cuff lines can end on the neck (teres minor, cause 3.1).
- **Keep `origins` staged**: subscapularis superior's sign (cause 3.1); the biceps short head cannot reach its measured place on the atlas coracoid; and its three two-joint origins (biceps heads, triceps long head) move the elbow's strength and quotes and stop the weight-curl lab at its start. Splitting those three into their own stage would let the shoulder-only origins be judged apart.
- **Keep `shaft` staged**: the inferior parts' abduction levers and latissimus's rotation (cause 3.1). The parts' spacing along the measured footprints is the next measurement.
- **The insertions' pass/fail here are not fault passes made honest** in the owner's sense for the head and origins stages: the committed teres minor and subscapularis superior passed Ackland on the sign alone (3.8 against 18.7 mm; 2.1 against 35.3), but those passes were not caused by the insertions being wrong in a way the measured sites correct; the measured sites expose a wrapping fault. Judged, so not acted on.
- **Owner question:** none that is a genuine trade-off now. The decision to flip the capsule stage rests with the lead under the T24 instruction.

## 6. Checks

Sections 1–4 were measured at `8120406a` plus this round's commits. `feature/accurate-arm-baseline` then moved to `95611bac` (soft-tissue round ST7, lane GPU3); it was merged (`f58526d5`; conflicts in the ledger and the book pass only, both sides kept) and the checks below run again on the merge.

| Check | Before the merge | After the merge |
|---|---|---|
| `arm_builder --check`, `--volume --check` | pass | pass |
| The variants `shoulder-sites`, `shoulder-capsule`, `mean-bones`, `mean-bones-shoulder` build; `collect_fits.py --check` | pass | pass |
| clippy (`-p arm_builder -p biomech_arm --all-targets -D warnings`) | clean | clean |
| rustfmt on the changed files (two base hunks of `muscles.rs` left as they were) | clean | — |
| Workspace, default | 1,572 / 59 / 151 | **1,577 / 59 / 151** (the merge's five new tests pass; no verdict of ours changed) |
| Workspace, `shoulder-sites` | 1,555 / 76 / 151 (section 4) | not re-run |
| Workspace, **`shoulder-capsule`** | — | **1,577 / 59 / 151: no test changes verdict against the default** |
| `sources.py check` | 2,648 ok | 2,651 ok |
| `./book/build.sh` | built | built |
| `node tools/labcheck/labcheck.mjs` | 113, 0 failed | 113, 0 failed |

- **The default's 59 failures:** stage 5's 56 (the base's) and this round's three new measured tests, which fail on the committed model (section 4).
- **The `capsule` stage over the whole workspace** (after the merge) changes no verdict: the evidence for section 5's recommendation.
- Proofs were not touched.

## 7. Data requests (`data-requests.md` 1.OM7; listed, never sent)

- Shoulder attachment centroids of women from bony landmarks (every female mean here rests on two women).
- The course of teres minor's and the inferior subscapularis's tendons to the neck (which surface the line should wrap).
- The coracoid's tip and the conjoint tendon's centre against AA, TS and AI on CT, by sex.
- `dekker2020` in full (kept from 1.R54a).

## Sources

No new registry entries. Used, as registered: `veeger2024-4tu`, `kleinbreteler1996`, `vanbeesel2025`, `moatshe2018`, `zhang2023-humerus`, `momma2018`, `dekker2020` (abstract), `dugas2002`, `gabardo2024`, `mochizuki2008` (abstract), `nourissat2024`, `bois2020`, `ganokroj2022`, `ackland2008`, `holzbaur2007mom`, `gray1918`, `moore2010`, `drury2011`, `boardman1996`.
