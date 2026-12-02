# Own-mesh stage 8: the shoulder's paths under the staged sites, the elbow's quotes, and the set's blockers 2a, 3, 4 and 6

Written on 2026-12-01 by the own-mesh lane, on branch `worktree-agent-a825d5a79774f4a33`, fast-forwarded to `feature/accurate-arm-baseline` at `c8d67ea4` (own-mesh stage 7 merged). Sections 1–6 were measured on that base. Before the final checks `4c902527` was merged (tissue round T24; defaults round D1, which turned on `[shaft_rims]` and the `capsule` stage; capsule round C1, the staged membrane); section 7 gives the checks on the merge.

**Build and timing.**
- Own `target/`, `measure` profile only; `nice -n 10`, cargo `-j 2`, `CARGO_INCREMENTAL=0`, 4 test threads.
- One build, test or run at a time (shared-machine rules of 2026-12-01). Power 45 W under contention, so no wall times are compared.
- No helper, no sub-agent, no nested worktree.

**This round stages; no default changed.** `arm_builder --check` and `--volume --check` pass: `arm.json`, `tissue.json` and the elbow's files are byte for byte the committed ones. Everything new is behind `[shoulder_sites]`, a variant, or `[bone_geometry] refit_head` (mean bones only). Nothing was flipped by this round (D1, merged at the end, flipped `capsule` and the rims).

**Labels.**
- **Measured**: a published measurement, with its registry id, or a reading on the MULTIS CT bones.
- **Derived**: arithmetic here on measured values (the deposit's element points in our frames; the donors' olecranon reach).
- **Constructed**: a rule chosen here.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter, lab or window pins; not compared with any measurement.

**Words.**
- **GH**: the centre of a sphere fitted to the humeral head. **AA, TS, AI**: the scapula's acromial angle, the root of its spine and its inferior angle.
- **Head frame**: own-mesh stage 7's frame on the humeral head (its sphere, the articular axis, the measured 76° margin, a clock: 12 superior, 3 anterior).
- **The deposit**: the Delft shoulder deposit `veeger2024-4tu` (CC0): the VU study's right shoulders (embalmed, 74–90 y, 4 M 2 F with element data) and Klein Breteler's l1091r (`kleinbreteler1996`, 1 M, 56 y). Each muscle is a set of **elements**, lines whose ends the dissectors spread over the attachment.
- **Stage**: one of `[shoulder_sites]`'s parts: `shaft`, `head`, `capsule`, `origins`, and, new here, `arm_origins`.
- **The set**: the variant `mean-bones` (the MULTIS mean humerus, ulna and radius).
- **Free line**: a path that runs straight or wraps a surface like a taut string; a **held** cord is kept on a surface (as a retinaculum holds a tendon).
- **Fault pass**: a measured check that passes only because of a modelling fault; it does not count (owner, 2026-11-29).

## Summary

1. **Teres minor's wrong sign is not a path fault (section 1.1).** Its measured insertion lies behind the head's centre, and the straight line to its measured origin clears the head. Every free line between the two ends raises the arm forward; wrapping the whole head gives +10.5 mm instead of +7.8 (Ackland −18.7) and leaves the muscle shorter than its fibres, so that rule was tried and taken out. The committed insertion's sign-only pass (−3.8 mm, the site 14 mm too far forward) is a **fault pass**. Ackland's extension needs a tendon held below the centre, which nothing measured describes (data request).
2. **The parts' spacing measured (section 2).** The deposit's own elements give each part of pectoralis major, latissimus, subscapularis and infraspinatus its own site. **The atlas's latissimus is untwisted**; the deposit's is twisted. On the shaft stage this clears Gray's latissimus check and brings teres major's flexion and latissimus inferior's abduction within 20 mm of Ackland. Pectoralis major's middle and inferior abduction cross the 20 mm line by about 1 mm; the default is already 9–17 mm too large there.
3. **The variant's head is re-fitted (1.2)** to 24.87 mm (24.35 carried); the joint centre (1.14 mm off) is kept, since moving it changes the elbow's seat. `mean-bones-shoulder` now also has the rims that `mean-bones` has.
4. **`Wrap(PointInside)` traced (1.4):** on the mean humerus, supraspinatus's measured insertion meets the acromial arch at 108° of abduction (4.41 mm from the arch's axis, radius 4.5): bone on bone at a corner of the test's grid, not a path fault.
5. **Task 2 (section 3): the biceps's and triceps's long head's origins are their own stage, `arm_origins`.** It holds every elbow quote and the weight curl's stop and changes no measured shoulder verdict; `origins` now changes no elbow quote. All the moved values are model-own; they are listed for re-pinning at the flip, not re-pinned now (the default is unchanged).
6. **Blocker 3 (5.2):** E4's reach on the nine donors' own olecranons is **33.4 mm at 30°** (sexes equal; men 34.2, women 32.6), above Murray's top of 28.0 for 9 of 9 (8 of 9 calibrated). The atlas's 26.3 lies below every donor: **the default's triceps pass is a fault pass**; the disagreement is the rule's against Murray, not the mean bones'.
7. **Blocker 2a (5.1):** not cleared. The window measured over flexion too does not remove the jump: the path code counts the turn from the rim point, which a window from the span's points does not see. Blockers 4 and 6 were not worked (5.3, 5.4).
8. **Stages (section 6):** `capsule` is on since defaults round D1; flip **`shaft`, `origins` and `head` together** next. Their remaining measured changes are fault passes removed or comparisons that cross the 20 mm line by about a millimetre. Together they keep pooled strength (1.20) and Holzbaur's windows, and move one chapter quote. Keep `arm_origins` staged.
9. **Workspace (section 4):** default 1,580 / 60 / 151; each stage and every combination run are in section 4.2.

## 1. The head stage: the cuff over the humeral head

### 1.1 Teres minor's sign is not a path fault

OM7 put teres minor's wrong-signed flexion lever (+8.0 mm with the girdle moving, +5.8 fixed, against Ackland's −18.7 at 2.5°) on its sphere: the measured insertion lies 3.2 mm inside the head's sphere, the builder shrinks the sphere to 17.8 mm to keep the end outside, "so its line cuts through the head". The lead asked for the cuff to wrap the head on a sphere from the head frame. Read with a new probe (`crates/biomech_arm/examples/cuff_probe.rs`: a muscle's path points about the head in the humerus's rest frame, and its three shoulder levers):

- **The line clears the head.** On `shoulder-sites` the insertion lies (−16.5, −4.2, +6.3) mm from the joint's centre (behind it, 4 mm below, 6 mm lateral; world axes x forward, y up, z lateral), 18.1 mm out. The muscle's measured origin lies (−42.9, −55.5, −39.0) mm. The straight line between them runs away from the head (it never comes nearer the centre than the insertion itself), and the path has no wrapped part: the shrunk sphere is not touched at 2.5°.
- **Wrapping the whole head makes it worse.** With the sphere at the full head (22.93 mm) and the insertion moved out along its ray to 1 mm outside it, as stage 7 moves the capsule's ends (`local/om8/full_head.py`, a scratch copy of the variant), teres minor's flexion lever is +10.5 mm (+7.8 with the shrunk sphere). Built into the builder, the same rule leaves teres minor's path shorter than its optimal fibre length (tendon slack −1.0 mm): moving the insertion out brings it towards the origin. The rule was taken out again.
- **Every free line flexes the arm here.** A pull downwards from a point behind the joint's centre turns the arm forward. Seen from the side, the insertion lies 14° below straight back from the centre and the origin 54° below it; the flexion moment of any line between them is positive, wrapped or not (the moment of a taut string about the centre is that of its last straight piece, and every such piece runs from the head's back towards a point lower still). Only a line held below the centre extends the arm.
- **Not the humerus's rotation.** From −60° to +40° of the shoulder's rotation the measured insertion's flexion lever stays +1.5 to +9.6 mm (the committed insertion's runs from +10.6 to −15.5).
- **Ackland's rig** (read in full, PMC2644775): "No internal/external rotation of the humerus was applied"; zero flexion is set by the epicondyles and the humerus's long axis; the Discussion states that "in flexion, the teres minor and inferior infraspinatus had mainly extensor moment arms", with no reason given. The model's inferior infraspinatus, on its measured footprint, also flexes at the side (+8.4 mm).
- **Judged:** with both of its ends measured (the insertion by `vanbeesel2025`'s clock and the momma2018/dugas2002 distance, and agreeing with the deposit, z +2.7 for the committed one; the origin by the deposit), teres minor can extend the arm at the side only if its tendon runs below the joint's centre, held to the posterior-inferior head (the cuff blends with the capsule there). No registered measurement gives that course (data request 1.OM8). The head stage's teres minor result is therefore an honest disagreement of a free-line model with Ackland, not a wrap fault.
- **The default's pass was a fault pass.** The committed insertion sits at 10.8 h, where infraspinatus inserts (14 mm too far forward against the deposit, z +2.7; 1.8 clock hours against van Beesel); from there teres minor extends the arm by 3.8 mm against the measured 18.7, the sign right and the size 15 mm short. Measured anatomy removes the misplacement and the pass with it.
- At 18° of abduction (Ackland's smallest teres minor lever, −3.3 mm) the measured insertion comes nearer: −8.5 fixed and −8.1 moving, against −13.0 and −18.3 on the default.

### 1.2 The variant's head sphere, re-fitted

- `[bone_geometry] refit_head` (new; variant flag `refit_head`, set on `mean-bones-shoulder`): on the mean bones the builder fits the head's sphere by the head frame's own rule (own-mesh stage 1's fit, R54a section 3.1) and takes its radius, **24.87 mm**, in place of the atlas's 22.93 mm carried by the map's local scale (**24.35 mm**). Every shoulder wrap, the capsule's ends and the head frame's sites then use it.
- **The joint centre is kept.** The fitted sphere's centre lies **1.14 mm** from the carried joint centre. Moving the centre moves the humerus's long axis, and the builder then refuses the mean bones' elbow fits (they are stamped with the seat they were fitted on: `elbow-druj.json was fitted on another seat`). Re-centring needs those fits run again (`tools/research/ownmesh6/refits.sh`); it is left for the set's switch-over (judged: 1.1 mm is a fifth of the deposit's own head-centre scatter).
- **`mean-bones-shoulder` also gets `shaft_rims`**, which `mean-bones` has and stage 7's entry left off, so the variant is now `mean-bones` with the sites and nothing else.

### 1.3 Supraspinatus's fibres

- With the girdle moving, supraspinatus's shortest fibre length is 0.39 of optimal with the head stage (0.42 on the default), at 75° of flexion, 108° of abduction and −62° of rotation. The fixed-girdle check fails on the default already (0.38; 0.35 with the head stage).
- The band (shortest above 0.4, longest below 1.7) is not cited at the tests (`atlas_shoulder.rs`); it is the working range of the fibres' force–length law, not a measurement (judged, so classed here as a validity bound, not a measured check). The head stage's measured insertion lies on the greater tubercle 26.2 mm from the centre (24.3 committed), so the tendon's lever and its excursion grow and the fibres shorten more in abduction. No path fault was found.

### 1.4 `Wrap(PointInside)` on the mean bones, traced

- A second probe (`crates/biomech_arm/examples/girdle_grid_probe.rs`) runs `shoulder_fibre_lengths_with_the_moving_girdle`'s grid on any arm file and reports every pose where a path cannot be found, with the points' distances from each wrap.
- On `mean-bones-shoulder`, two poses fail, both supraspinatus: flexion −19°, abduction 108°, rotation −92°, and flexion 75°, abduction 108°, rotation −2°. Its insertion (on the mean humerus's greater tubercle, 27.98 mm from the head's centre) comes **4.41 mm from the axis of the acromial arch's cylinder (radius 4.5 mm)**: the bone point is inside the arch, which the wrap refuses. The head's sphere (24.87 mm) is not the obstacle.
- No pose fails on `mean-bones`, `shoulder-sites` or the default. So the stop is the measured supraspinatus insertion on the larger mean humerus meeting the acromion at a corner of the grid: bone on bone (judged: a subacromial impingement posture, which a living shoulder would not reach without the scapula moving further). Nothing in the path rule is wrong; the model has no bony limit to the glenohumeral range (data request 1.OM8).

## 2. The parts' own measured sites (shaft and origins stages)

Stage 7 moved the parts of pectoralis major, latissimus dorsi, subscapularis and infraspinatus together onto the whole muscle's measured centroid and kept the atlas's spacing between them (`group`). The deposit itself spreads each muscle's elements over its attachment, so the parts' spacing can be read from it.

- **Rule** (`tools/research/ownmesh8/delft_parts.py`, R54a's parsers and frames unchanged): in each specimen the muscle's elements are ordered by the height of their origins (the ISB scapula frame's up axis from AA) and split into thirds (halves for infraspinatus), as the model's parts are the upper, middle and lower parts of each origin. Each part's attachment centroid is read as an offset from the whole muscle's, and the sexes are weighted equally (4–5 M, 2 F; derived offsets, constructed split). The deposit is read from the main checkout's git-ignored `local/r54a-delft/`; only the derived offsets are committed (`out_delft_parts.json`).

| Part (attachment; axes) | Deposit offset (SD between specimens) | Atlas offset (stage 7's spacing) |
|---|---|---|
| pectoralis major clavicular (insertion; proximal share, anterior mm, lateral mm) | −0.037, −0.5, −0.3 (0.034, 0.5, 1.2) | −0.053, +1.1, +4.7 |
| sternocostal | −0.040, −0.0, −0.4 (0.033, 0.7, 1.4) | −0.002, +0.5, +0.0 |
| abdominal | **+0.076**, +0.5, +0.8 (0.047, 1.2, 2.3) | +0.056, −1.6, −4.7 |
| latissimus superior | **−0.033**, −1.3, −0.8 (0.058, 2.4, 1.1) | **+0.062**, +4.5, −4.1 |
| middle | +0.007, +0.3, +0.1 (0.005, 0.2, 0.1) | −0.015, −0.7, +1.7 |
| inferior | **+0.013**, +0.6, +0.4 (0.047, 2.0, 0.9) | **−0.047**, −3.8, +2.4 |
| subscapularis superior (origin; forward mm, up mm, lateral share) | +2.9, **+32.6**, −0.008 (2.8, 7.4, 0.049) | +10.2, +25.1, +0.144 |
| middle | +1.3, −2.8, +0.044 (1.5, 4.6, 0.051) | −2.8, +1.8, −0.020 |
| inferior | −4.3, −29.6, −0.044 (2.6, 5.1, 0.054) | −7.4, −26.9, −0.123 |
| infraspinatus superior (origin) | +0.5, +16.5, +0.061 (2.3, 6.2, 0.053) | +1.9, +24.8, +0.114 |
| inferior | −0.6, −18.2, −0.075 (2.3, 4.0, 0.054) | −1.9, −24.8, −0.114 |

- **Latissimus's tendon is twisted in the deposit and untwisted in the atlas.** The deposit's lowest-arising fibres insert 0.013 of the humerus's length above the whole centroid and its highest-arising 0.033 below it; the atlas puts its inferior part 0.047 below and its superior 0.062 above. On the atlas humerus (with the whole centroid's own move) the inferior part's insertion now lies 36.4 mm below the joint's centre (47.1 committed) and the superior part's 48.6 mm (18.1 committed); teres major's lies at 56.9 mm (`levels.py`). The specimens scatter (SD 0.05–0.06 of the length), so the twist is a mean, not a rule for each shoulder.
- Pectoralis major's order is the atlas's (the abdominal part highest, as in a bilaminar insertion; `ganokroj2022`), the abdominal part 5 mm higher; the atlas's 9 mm spread across the bone is not in the deposit (1 mm).
- Subscapularis's superior part arises 7.5 mm higher above the whole centroid than in the atlas, and 7 mm less far forward.
- **Built** (`tools/research/ownmesh8/part_sites.py`, writing `spec.toml`): each part's staged site is the whole muscle's centroid (stage 7's, R54a) plus the part's offset, `group` removed, the note recording the rule, n and sex. The parts' mean stays at the whole centroid, so the deposit tests (which read the mean of the parts) are unchanged in kind.

## 3. The elbow's quotes and the weight curl: the stage `arm_origins`

- **Split** (`sites::STAGES`, `spec.toml`): the origins of the biceps's two heads and the triceps's long head, the two-joint muscles, are their own stage `arm_origins`; `origins` keeps the twelve muscles that cross only the shoulder. Variants `shoulder-origins` and `shoulder-arm-origins`; `shoulder-sites` and `mean-bones-shoulder` turn on all five stages.
- **Under `origins` alone no elbow quote changes, and neither does the weight curl** (section 4). Every one of OM7's eleven elbow quotes, and the curl's stop, belongs to `arm_origins`.
- **Under `arm_origins` no measured shoulder verdict changes**: both of Ackland's comparisons keep the default's lists; the biceps short head's origin moves from z +5.6 to +4.5 against the deposit (still outside 2 SD: the atlas coracoid has no bone where the three men's centroid lies, 1.OM7).

The tests that move under `arm_origins`, by kind:

| Test | On `shoulder-arm-origins` (pinned value) | Kind |
|---|---|---|
| `arm.rs` `elbow_strength_steps_read_as_the_chapter_says` | 16 % (17 %) | model-own quote |
| `arm.rs` `weight_curl_gives_the_numbers_its_chapter_quotes` | the worked example stops at 0.02 s, 7.1 N·m short | model-own quote (the lab's chosen weight and move) |
| `arm.rs` `whole_arm_worked_example_and_steps_read_as_the_chapter_says` | (follows the curl) | model-own quote |
| `arm_catchup.rs` `beside_the_bodies_reproduces_the_worked_example` | bending moment ≠ 57.2 N·m | model-own quote |
| `arm_part.rs` `fit_to_person_reproduces_the_worked_example` | elbow bending at the model's size 67.00 (69.80) N·m | model-own quote |
| `arm_part.rs` `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` | M1 raising sideways 0.54 (0.57) | model-own quote (the persons' measurements themselves are unchanged) |
| `arm_part.rs` `fit_to_person_steps_read_as_the_chapter_says` | (0.53, 0.86) against (0.55, 0.90) | model-own quote |
| `arm_part.rs` `joint_levers_reproduces_the_worked_example` | biceps long force 340.1 (355.1) N | model-own quote |
| `arm_part.rs` `joint_levers_steps_read_as_the_chapter_says` | biceps short lever −8.511 (−8.534) mm | model-own quote |
| `arm_part.rs` `joint_levers_lays_its_chart_out_for_a_phone` | the chart's label "46.7 mm, 16.58 N·m" moves | model-own quote |
| `arm_part.rs` `joint_levers_compares_elbow_peaks_with_murray_2002` | the same label (it already fails on the default: 8 of the 9 peaks inside Murray's range, pinned 9) | a measured comparison with a pinned count; its label is a quote |
| `joints.rs` `flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives` | the real elbow's quoted flexion levers move with the biceps's moved origins | model-own quote |
| `atlas_shoulder.rs` the three held-kilogram runs | fibre work 11.54 (11.41) J; stray 0.160 (0.2); ended 1.48° | model-own windows |

- **Not re-pinned now.** Every value above is pinned on the default, which this round does not change; re-pinned now they would fail there. The values to re-pin when `arm_origins` is flipped are in the table and in `book-pass-numbers.md` "OM8", each to go in with a comment naming this round.
- **The weight curl** is the one that needs more than a re-pin: on the moved biceps origins the elbow's flexors are 4 % weaker at the model's size (69.8 → 67.0 N·m) and the lab's worked example cannot hold its weight at its start (20° of flexion, palm up). The weight and the move are the lab's own choices (model-own), so at the flip the chapter's worked example takes either a lighter weight or new quotes (a book-pass decision). Nothing measured is involved.

## 4. Each stage, re-tested

**Runs** (`tools/research/ownmesh8/runs.sh`): on each state in turn, `atlas_shoulder` and `shoulder_sites` with their output, the shoulder's and the elbow's lab tests, then the whole workspace (measure profile, 4 test threads), the variant's files (its `landmarks.json` included, as `j28/runs.sh` copies it) over the committed ones and restored from git afterwards. Logs in `local/om8/runs/` (not committed); `counts.py` (totals, and the tests whose outcome differs, by `ownmesh3/compare_tests.py`'s reading) and `panics.py` (each failing test's own panic message: with four threads the printed lists interleave, so a list is read from its test's panic, not from the print).

### 4.1 The measured shoulder checks, stage by stage (atlas bones)

Ackland's two comparisons pin two lists each: the comparisons of the wrong sign (measured 10 mm or more) and those more than 20 mm off. A change of either list fails the test.

| Check | `head` | `origins` | `shaft` | `arm_origins` | all five (`shoulder-sites`) |
|---|---|---|---|---|---|
| Ackland, fixed girdle | **wrong sign: teres minor** (+5.8 against −18.7 mm) | **wrong sign: subscapularis superior** (−1.5 against +35.3; default +2.1) | **20 mm list gains pectoralis major middle abduction** (−54.0 against −32.9; default −42.4) | unchanged | wrong sign: teres minor, subscapularis superior |
| Ackland, moving girdle | **wrong sign: teres minor** (+8.0) | 20 mm list **loses** deltoid middle abduction (11.2 against 29.1; default 7.4) | 20 mm list **loses teres major flexion** (−36.8 against −54.4; default −29.6) **and gains pectoralis major inferior abduction** (−54.4 against −33.6; default −51.0); latissimus inferior abduction −47.3 against −38.1 (OM7 −59.5) | unchanged | wrong sign: teres minor, subscapularis superior |
| Gray, `shoulder_muscles_act_as_anatomy_says` | pass | pass | **pass** (OM7: latissimus middle turned the arm outward at 40° out) | pass | pass |
| Fibre lengths, moving girdle (band 0.4–1.7, the law's working range, section 1.3) | **supraspinatus 0.39** (default 0.42) | pass | pass | pass | subscapularis superior below 0.4 |
| Pooled strength (adduction, 1 ± 0.23) | 1.10 | 1.04 | 1.20 | 1.13 | **1.23, fails** (default 1.09; glenohumeral) |
| Deposit's shaft insertions; Moatshe's distances | fail (default) | fail | **pass; pass** | fail | pass; pass |
| Deposit's origins | fail | fail only on the biceps short head (in `arm_origins`) | fail | biceps short head z +4.5 (default +5.6) | biceps short head z +4.5 |
| Nourissat's inferior bands | (capsule stage) | | | | pass |

- The fixed-girdle fibre-length check fails on the default (supraspinatus 0.38): 0.35 with `head`, 0.39 with `origins`, 0.36 with all.
- Holzbaur's model-own windows: `shaft` 1.12 (each man, 0.8–1.1); all five 1.12 and 1.17 (girdle, 0.9–1.15).

### 4.2 The workspace

| State | Passed / failed / ignored | Newly fail against the default | Newly pass |
|---|---|---|---|
| Default | 1,580 / 60 / 151 | – | – |
| `shoulder-head` | 1,572 / 68 / 151 | 8: Ackland ×2 (measured), the moving-girdle fibre band (validity), 2 held-kilogram windows (model-own), 3 shoulder quotes (`arm_part.rs`) | 0 |
| `shoulder-origins` | 1,572 / 68 / 151 | 8: Ackland ×2 (measured; the moving list's change is a gain), 3 held-kilogram windows, 3 shoulder quotes | 0 |
| `shoulder-arm-origins` | 1,567 / 73 / 151 | 14: no measured check; 3 held-kilogram windows; 11 elbow and lab quotes (section 3) | 1 (`tissue_muscles`, not counted: OM7's judgement) |
| `shoulder-shaft` | 1,574 / 66 / 151 | 8: Ackland ×2 (measured), Holzbaur's per-man window, 2 held-kilogram windows, 3 shoulder quotes | **2 measured**: the deposit's shaft insertions, Moatshe's distances |
| `shoulder-sites` (all five) | 1,563 / 77 / 151 | 20: 4 measured (Ackland ×2, the moving-girdle band, pooled strength 1.23), 5 model-own windows, 11 quotes | 3 (2 measured, as `shaft`; `tissue_muscles`) |
| `mean-bones` | 1,512 / 128 / 151 | 72 | 4 (as OM6) |
| `mean-bones-shoulder`, against `mean-bones` | 1,512 / 128 / 151 | 5: Ackland moving (measured), pooled strength 1.30 (measured), the anterior inferior band −2.2 SD (measured), Holzbaur's girdle window, a lab layout (`elbow_strength_labels_stay_apart…`) | 5: the deposit's shaft insertions and Moatshe (measured), the lab's capsule silent in mid-range, the held kilogram with the moving girdle (model-own), `tissue_muscles` |

- **The default's 60:** the base's 59 (OM7 after its merge) and `kenoma_desktop` `headless::every_lab_renders_as_a_whole_window`, which fails in every state here and alone (section 7: a lab's simulated time did not advance in its window shot). No file it reads changed this round, so it is a failure of the base on this machine, not traced.
- **On the set** (`mean-bones-shoulder`): the moving-girdle fibre test still stops on `Wrap(PointInside)`, traced in section 1.4; the capsule's check at the atlas's strain-free reference reads 4.15 N·m (OM7 0.47; the re-fitted head's larger radius puts the capsule's ends 0.5 mm further out; OM7 judged the test's atlas poses not valid on a variant); infraspinatus superior's abduction at 28° with the girdle moving turns to −0.1 mm (13.4 measured; `mean-bones` 2.7), with the deposit's narrower spacing of its origin.

## 5. OM6's blockers 2a, 3, 4 and 6 on the set

### 5.1 Blocker 2a: the biceps's second jump (not cleared; cause narrowed)

- **Tried and withdrawn:** the builder measures the turn of the biceps about the radius's shaft over forearm rotation alone, although the span's first point lies on the humerus, which elbow flexion also turns about the radius. Measured over flexion and rotation together, the mean bones' window for the long head widens from 89°–255° to 72°–292° (counted from 2° instead of −8°), but OM6's grid (`examples/path_jumps.rs grid`) shows the same jumps, up to 10.40 mm at +80° of pronation and 54.9° of flexion. The change was reverted.
- **Why it did not help** (OM6's `out_rim_probe_mean_80.txt`): at the jump the path comes over the shaft's rim (in at 19.84 mm along the shaft), with the elbow's wrap off. The turn the path code counts runs from the rim point, not from the span's point 221 mm away, so no window measured from the span's points sees it. A window for a cord that comes over an end has to be measured from the rim point the rule finds, that is, from the solved path (next round; judged).
- The default with the rim rule (`shaft-rims`) still has no jump on the grid.

### 5.2 Blocker 3: the triceps on the donors' olecranons (the default's pass is a fault pass)

- **Read** (`tools/research/ownmesh8/olecranon_donors.py`; `out_olecranon_donors.txt`): E4's quantity, the olecranon's reach behind the flexion axis, square to the humerus, plus half the tendon's thickness (`keener2010`, 6.8 mm), on each donor's own ulna and humerus in their CT frame, with J26's flexion axis, stage 1's landmarks and R44a's insertion rule (19.9 mm from the tip). Steps 1–3 of `olecranon.rs`, reimplemented; on the committed model it gives 28.8 / 26.3 / 23.3 / 18.8 mm at 0 / 30 / 60 / 90°, against the builder's printed 28.8 / 26.3 / 23.2 / 18.6 (the trochlea's floor differs at 120°: 15.5 against 16.7).
- **Each donor's flexion in its scan** is read from the humerus's and the ulna's diaphyses projected square to the axis (constructed). The same reading on the committed model gives 17.7° against its reference 12.0°, so every donor was also read with 5.7° less flexion (the calibrated rows).

| Flexion | Donors, sexes equal (men / women) | Range (calibrated) | Murray's ten arms (`murray2002` Fig. 5, 5 M 5 F) | Donors above Murray's top | Atlas olecranon (default) | Mean olecranon (OM6) |
|---|---|---|---|---|---|---|
| 0° | 33.0 (34.6 / 31.5) | 27.6–37.2 (27.9–37.7) | – | – | 28.8 | 33.9 |
| 30° | **33.4** (34.2 / 32.6) | 28.0–36.4 (27.7–35.6) | 17.1–28.0 | **9 of 9** (8 calibrated) | **26.3** | 33.7 |
| 60° | 27.6 (27.1 / 28.0) | 24.3–31.0 (23.1–29.3) | 18.0–25.6 | 6 of 9 (6) | 23.2 | 27.4 |
| 90° | 19.6 (19.4 / 19.7) | 17.9–20.8 (17.2–19.1) | 15.0–20.5 | 1 of 9 (0) | 18.6 | 19.9 |
| 120° | 16.5 (17.5 / 15.5) | 14.0–18.2 | 10.7–19.0 | 0 | 16.7 | 16.6 |

(5 M, 4 F; 39–65 y; each donor's sex and age in the output.)

- **The mean olecranon is the donors' olecranon:** 33.4 against the mean shape's 33.7 mm at 30°.
- **The default's pass is a fault pass.** At 30° the atlas olecranon gives 26.3 mm, below every one of the nine donors (lowest 27.7–28.0), because the atlas olecranon is 3.9 SD short (stage 3). On any donor's olecranon E4's rule gives a lever above Murray's arms at 30°, and on two-thirds of them at 60°. So `atlas_arm::the_triceps_lines…` passes on the default only through the atlas's short olecranon: by the owner's rule it does not count, and it is an honest failure of the rule against Murray once the measured olecranon is used.
- **Where the disagreement lies (judged):** in the rule or in the comparison, not in the bones. The rule puts the tendon's line half its thickness at the insertion (6.8 mm, `keener2010`, abstract) beyond the olecranon's furthest point; a thinner tendon over the tip, or a lever measured on the same arms as their olecranons, would decide it (data request 1.OM8, which keeps 1.OM6's). Nothing was tuned.

### 5.3 Blocker 4: APL and ECU (not worked)

- OM6's tracing stands: both tendons follow the same measured rules on both bone sets; the three failing levers come from the atlas carpus and hand carried onto the mean radius. No measured rule of the paths is wrong to correct, and a carpus measured on the mean radius is the carpus lane's (judged).

### 5.4 Blocker 6: the MCL's anterior bundle (not worked)

- Already placed by LG1's measured attachments on the set; its cut gain at 120° (0.46° against more than 0.5°; Callaway 3.0°) and the contact check (62 of 65) are the ligament lane's question, and `callaway1997`'s spread is still unread (1.OM6).

## 6. Which stages to flip (after T24 merges)

The four stages that cross only the shoulder were also run together on the atlas bones (variant `shoulder-only-sites`; the shoulder's tests and labs only, `tools/research/ownmesh7/shoulder.sh`, not the whole workspace):

| Check | Default | `shoulder-only-sites` |
|---|---|---|
| Ackland, wrong sign (fixed / moving) | subscapularis middle, inferior / the same and infraspinatus inferior abduction | **+ subscapularis superior, + teres minor** (both) |
| Ackland, 20 mm list, fixed | 10 items | + teres minor flexion, + pectoralis major middle abduction |
| Ackland, 20 mm list, moving | 13 items | − deltoid middle abduction, − teres major flexion, + teres minor flexion, + pectoralis major inferior abduction |
| Gray | pass | pass |
| Fibre band, moving girdle | pass | subscapularis superior 0.39 (supraspinatus 0.41 passes) |
| Pooled strength (adduction, glenohumeral) | 1.09 | **1.20, passes** |
| Holzbaur's model-own windows | pass | **pass** |
| Deposit's shaft insertions; Moatshe | fail; fail | **pass; pass** |
| Deposit's origins | 4 outside 2 SD | only the biceps short head (in `arm_origins`) |
| Inferior bands (Nourissat) | fitted | pass |
| Chapter quotes moved | – | one: deltoid acromial's lever at the side, 25.51 against 24.13 mm |
| Model-own windows moved | – | the two held-kilogram runs |

- **`capsule`:** flipped by defaults round D1 (merged before this round's final checks; section 7).
- **`shaft`, `origins` and `head`: flip together.**
  - Each measured change they bring is one of the following:
    - a fault pass removed: teres minor's sign, 1.1; subscapularis superior's sign, whose committed origin lies 3.8 SD from the deposit's, with +2.1 against +35.3 mm;
    - a comparison crossing the 20 mm line by about a millimetre, from a default already 9–17 mm too large: pectoralis major's abduction;
    - a gain: the deposit, Moatshe, deltoid middle, teres major, latissimus's rotation.
  - Together they keep pooled strength and Holzbaur's windows.
  - Teres minor's flexion enters the 20 mm lists with its sign.
  - Subscapularis superior falls to 0.39 of optimal at one corner of the moving-girdle grid. That band is the force–length law's working range, not a measurement (1.3).
  - At the flip, Ackland's pinned lists take the new entries with a comment naming this report. They pin the model's own disagreements with a measurement; the comparison itself is unchanged.
  - Run the whole workspace on `shoulder-only-sites` first: this round ran its shoulder tests and labs only.
- **Each stage alone** (section 4) is worse than the three together: `head` alone fails supraspinatus's band (0.39), which the measured origin restores (0.41); `shaft` alone fails Holzbaur's per-man window (1.12).
- **`arm_origins`: keep staged.** It brings no measured gain on the atlas: the biceps short head comes nearer but still lies 4.5 SD off, as the atlas coracoid has no bone at the three men's centroid (1.OM7). It holds all eleven elbow quotes and stops the weight curl's worked example. The biceps heads' sites rest on three men and no women. Flip it with the set's switch-over, or once the coracoid is measured.
- **On the set** (`mean-bones-shoulder`): not to be flipped with the set yet. Pooled adduction 1.30 and the anterior inferior band (−2.2 SD) fail, the moving-girdle fibre test stops at the tubercle meeting the arch, and infraspinatus superior's abduction turns.
- **Owner question:** none that is a genuine trade-off. The flips follow the fault-pass rule; whether to construct a held course for teres minor without a measurement is not proposed (research first, 1.OM8).

## 7. Checks

| Check | Result |
|---|---|
| `arm_builder --check`, `--volume --check` | pass; pass (the default files byte for byte) |
| The variants `shoulder-sites`, `shoulder-head`, `shoulder-origins`, `shoulder-arm-origins`, `shoulder-shaft`, `shoulder-only-sites`, `mean-bones`, `mean-bones-shoulder`, `shaft-rims` build; `collect_fits.py --check` | pass; pass |
| clippy, `arm_builder` and `biomech_arm`, all targets, `-D warnings` (before the runs) | clean |
| clippy, the workspace, all targets, `-D warnings` | clean |
| rustfmt on the changed files | clean (the base's hunks in `muscles.rs` and `elbow/seating.rs` left as they were) |
| Workspace on each state | section 4.2 |
| `headless::every_lab_renders_as_a_whole_window` alone | **FAIL** at `shot.time > 0.0` (`headless.rs:125`; a lab's time did not advance in its window shot; the lab is not named), after 370 s. Not in this round's write set: the desktop crate, the labs' code and the default model files are unchanged. Not traced |
| `python3 tools/book/sources.py check` | 2,651 sources ok |
| `./book/build.sh` | built (its usual warnings: an HTML tag in the sources page, the search index's size) |
| `node tools/labcheck/labcheck.mjs` | 113 laboratories, 0 failed |
| Proofs | not touched |

**After merging `4c902527`** (T24, D1, C1; conflicts in `variants.rs`, `variants.toml`, `spec.toml`'s comment, `arm/anatomy.md` and the four plan documents, both sides kept) at `91e70f6b`:
- `arm_builder --check` and `--volume --check` pass; `shoulder-only-sites`, `shoulder-sites`, `mean-bones` and `mean-bones-shoulder` build; `collect_fits.py --check` passes; the book builds; labcheck 113, 0 failed; `sources.py check` 2,654 ok.
- **Workspace, default: 1,586 / 62 / 155.** Against this round's default before the merge, every difference is the merged rounds': D1's biceps continuity test passes; C1's tests are new (4 unit tests and one membrane test pass; `the_capsule_lines_rotation_range_against_southgate_2009`, `the_capsule_membrane_is_silent_at_rest_and_in_mid_range` and `…_membrane_rotation_range_against_southgate_2009` fail, C1's own; 4 ignored). D1 itself recorded its base at 1,582 / 60, so the headless window test failed there too.
- **`shoulder-only-sites` on the merged base** (its shoulder tests and labs): the same as before the merge. Ackland's lists are the same; pooled adduction is 1.20; Holzbaur's windows pass; supraspinatus is at 0.41 and subscapularis superior at 0.39; one quote moves (deltoid acromial 25.51 mm).
- The single-stage and set runs of section 4 were not repeated on the merge. D1's `capsule` and rims are now in every state, so a stage's counts against the new default will differ by those two (D1: no verdict change on the default).

## 8. Data requests (`data-requests.md` 1.OM8; listed, never sent)

- The course of teres minor's and the lower infraspinatus's tendons over the posterior-inferior head and capsule at the side, and whether they are held there (sharpens 1.OM7's).
- Measured humeral rotation levers of the cuff, with sex.
- The twist of latissimus's and pectoralis major's insertions by fibre origin, with sex.
- The greater tubercle's clearance under the acromion at the ends of the range, by sex.
- `keener2010` in full, and the triceps tendon's thickness over the olecranon's tip (kept from 1.OM6).

## Sources

No new registry entries. Used, as registered: `veeger2024-4tu`, `kleinbreteler1996`, `vanbeesel2025`, `momma2018`, `dugas2002`, `gabardo2024`, `zhang2023-humerus`, `moatshe2018`, `ganokroj2022`, `dancker2017`, `ackland2008` (read in full for its rig, PMC2644775), `holzbaur2007mom`, `gray1918`, `nourissat2024`, `murray2002`, `keener2010` (abstract), `miyamura2019`, `multis-simtk`, `callaway1997`.
