# Elbow round E4: the triceps on the olecranon, Murray 2002 Fig. 5 digitised, the supinator's humeral part staged

Written on 2026-11-30 by elbow round E4, on branch `worktree-agent-a537aff42fe90627b`, fast-forwarded to `feature/accurate-arm-baseline` at `f6055a23` (E3 merged), and merged with it again at `07ee1887` (joint round J22). CPU limit 45 W; other lanes (GPU2, tissue round 22, ST5, J22) were running, so no wall times are quoted. Every build and run used the main checkout's shared `target/`, release profile, `nice -n 10`, `-j 4`, `CARGO_INCREMENTAL=0`. One research helper ("E4 helper") made the second, independent reading of Fig. 5 and read the supinator literature; it started a sub-agent of its own for the supinator search, against the brief's one-helper rule (recorded here; its findings are the helper's report, checked below).

**Labels.**
- **Measured** marks a value as a source prints it.
- **Derived** marks arithmetic on sourced or model values.
- **Constructed** marks a rule chosen here.
- **Judged** marks a reading that no measurement decides.
- Every other number is the model's own output, from a test's print or a probe (`tools/research/e4/out_*.txt`, `local/e4/`).

**Terms.** The *elbow lever* (moment arm) is how far a muscle's line passes from the elbow's flexion axis; negative straightens (extends) the elbow. A *support* of a shape in a direction is how far the shape reaches that way: a cord pressed onto a convex bone by a pull from the other side has the bone's support, square to the cord, as its lever.

## Summary

1. **Murray 2002 Fig. 5, digitised twice** (task 1). The triceps panel's ten curves (10 unembalmed arms of 9 donors, 5 arms male and 5 female; the triceps as one muscle, one wire from the lateral head's origin under 7.5 N; forearm in mid-rotation; 30–120°) were traced from the PDF's embedded 600 ppi figure by the lead (`tools/research/e4/track_fig5.py`) and, independently, by the helper (its own tracer and zoomed crops; `local/e4/helper/`).
   - **Agreement:** 96 paired values, mean difference +0.001 mm, mean |difference| 0.013 mm, largest 0.11 mm (C5 at 30°). The ten values at each angle, sorted, agree within 0.02 mm from 40° to 110° and within 0.11 mm at 30° and 120°. The two tracers continued two near-tangent meetings differently (C4/C7 from about 85°, C2/C8 at 90–97°, and the converging ends at 120°); the table takes the helper's continuation, which it checked on crops and which keeps each curve's slope continuous; the C2/C8 meeting is a genuine 50/50 (its alternative changes C2 and C8 by at most 0.7 mm at 100–120°).
   - **Checks against the paper's own Table 3** (derived): the ten read peaks average 2.30 cm (Table 3: 2.3), range 1.81–2.80 (1.8–2.8), SD 0.29 (0.3), at 43° (44°; range 31–60 against 31–62).
   - **Sex:** Fig. 5 does not label its curves. Fig. 4 plots each specimen's triceps peak against its humerus and ulna lengths, and Table 1 gives each specimen's lengths and sex; both readers read Fig. 4 independently (lead: `fig4_points.py`, ring matching; helper: its own), with every humerus-panel point within 0.02 cm of a Table 1 length. Matching peaks: C1 = M1, C2 = M10, C3 = F8, C4 = M5, C9 = M2 (probable), C10 = F4; C6 and C7 are F6 and F9 (both female); **C5 and C8 are F7 and M3, in unknown order** (one male, one female). With five arms of each sex, the plain mean of the ten weights the sexes equally, whichever way C5 and C8 go. (Fig. 4's ulna panel misplots one of F6/F9 at 26.2 cm; no peak is affected.)
   - **Committed:** `reference/measurements/a_murray2002_fig5_triceps_moment_arms.csv` (96 rows: curve, specimen, sex, angle, the mean of the two readings, each reading, method, locator), the subject record updated, the registry note of `murray2002` extended. The figure image and both readers' traces stay in `local/`.
2. **The olecranon surface** (task 2, `crates/arm_builder/src/olecranon.rs`). Each triceps head's humerus-fixed cylinder about the flexion axis (24.5, 22.8, 18.5 mm, constant by construction) is replaced by one cylinder per head **fixed to the ulna**, parallel to the axis, read off the model's own ulna:
   1. the ulna's surface within half the tendon proper's width (23.7 mm, `keener2010`) of the insertion's level along the axis, seen along the axis, and its convex outline;
   2. the outline's stretch from the olecranon's tip to the insertion;
   3. that stretch's support square to the humerus as the ulna turns through the elbow's range, or the back of the trochlea (the bone's reach, 12.5 mm, plus `miyamura2019`'s 0.79 mm of posterior cartilage) where that lies further, plus half the tendon's thickness at its insertion (6.8 mm, `keener2010`);
   4. the circle through the insertion whose support matches that best (least squares), set 0.1 mm inside the insertion (constructed) so the path's end lies outside it.
   Nothing is fitted to a lever. The circle misses the bone's support by at most 2.8–3.5 mm, near full extension.
3. **The line test against the ten arms passes** (`atlas_arm.rs`, `the_triceps_lines_turn_the_elbow_as_murrays_ten_arms_do`, new): each head inside the arms' range at every 10° from 30° to 120° where seven or more arms are plotted, peak (30–120°) within Table 3's 18–28 mm, its angle within 10° of 31–62° (the three-heads criterion, applied at every angle).

   | Head | 30° | 60° | 90° | 120° | peak |
   |---|---|---|---|---|---|
   | long | 24.7 | 22.6 | 19.7 | 16.7 | 24.7 at 30° |
   | lateral | 24.5 | 23.0 | 19.9 | 16.0 | 24.5 at 30° |
   | medial | 24.5 | 23.8 | 20.5 | 15.6 | 24.7 at 38° |
   | Murray's ten arms | 17.1–28.0 (7) | 18.0–25.6 | 15.0–20.5 | 10.7–19.0 (9) | 18–28 at 31–62° |

   The medial head touches the top of the range at 90° (20.5 mm). Before E4 the long and lateral heads lay above every arm at 90° and beyond, and this test would have failed.
4. **The tissue three-heads test** (`tissue_muscles.rs`, ignored; now also held to Fig. 5's curves at each of its angles) **failed on the solver**: after measuring 90°, relaxing the bodies did not settle (2.89 N left after 400 iterations), so 120° and the assertions were not reached (tissue round 21 passed it on the base; cause not traced). At 30–90° the whole muscle's body lever (23.7 → 15.5 mm) lies inside Fig. 5's ten arms and its peak meets Table 3; the long and lateral bodies follow the new lines within about 1 mm to 75°; the medial body lies 5–11 mm inside its line (section 4).
5. **What moved** (section 3): Holzbaur extension 0.81 → **0.70** (a model-own window, re-pinned 0.6–0.8); Frey-Law straightening now +0.42 SD at 15° to −1.04 SD at 110° (passes; bending unchanged, still failing at 15°, −2.42); Pinter's straightening shape **worse**, +4.02 SD at 20° (+3.07 before; fails before and after); the relaxed rest **50.2°, −2.28 SD** (51.4°, −2.16 before; fails before and after); stiffness 0.589 N·m/rad (passes). Nothing measured was loosened.
6. **The supinator's humeral part, staged** (task 3). `supinator_humeral` arises at the radial collateral ligament's measured humeral centre (`bernholt2020`, 10 men), along which the superficial supinator arises in 15 of 18 elbows (`calixto2015`, full; 83 % male); it takes a third of the supinator's volume (`ettema1998`'s own assumption; unmeasured). New staging machinery: `spec.toml` `staged`, built only by variants that name it (`variants.toml` `muscles`); variant `supinator-humeral`. Two ignored tests read the variant and **fail**: its supination lever 0.9–2.0 mm against Ettema's S-p strings' 2.4–9.6 mm, and its elbow lever 0.1 mm against 4.5–21.8 mm (the ligament's centre lies about 1 mm from the flexion axis). It stays staged.
7. **Workspace (after merging J22): 1,555 passed, 50 failed, 143 ignored**; the 50 are the base's, by name. Ten model-own pins the surface moved were re-pinned with comments naming E4 (section 6).
8. **Model files:** `arm.json`, `build-report.md`, `tissue-volume.json` (and its report) changed; **`tissue.json` changed in two rule strings only** (the long and medial heads' fibre lengths printed in their origin rules, 106.2 → 106.3 and 66.3 → 66.6 mm; no vertex, surface or number the solver reads); `tissue-forearm.json` unchanged. Tissue round 22 should take the new `tissue.json` (trivially) and `arm.json`. `arm_builder --check` and `--volume --check` pass (section 6).

## 1. Fig. 5: method and agreement

- **Calibration** (both readers independently, identical): y ticks 0, −1, −2, −3 cm at rows 2330.5, 2647.0, 2963.5, 3279.5 (316.4 px/cm); x ticks 20–140° at columns 316.0 … 1348.5 (8.60 px/°); residuals 0.006 mm and 0.06°. Lines are 4 px wide (0.13 mm, 0.5°). Every curve ends at column 1172 (119.5° on the tick scale; the helper notes the data may sit 0.5° left of the ticks, which changes no value by more than 0.08 mm).
- **Lead's tracer:** ten tracks seeded at 32.7° (ten separate runs), walked both ways, each predicting its row from a straight line through its last 30 columns, runs given nearest first (a single-width run takes one track; touching curves share); every inked run is explained by a track and every track is on ink (`coverage.py`).
- **Values at 30° and 120°** come from curves that start or end within 1° (straight extension over their last 2°); C2, C4 and C7 start after 31° and have no 30° value; C8 ends at 118.5° (the helper's continuation).
- Output: `tools/research/e4/out_fig5_agreement.txt`.

## 2. The olecranon surface

**Why not a circle fitted to the outline.** The model's ulna (the atlas's, 500 vertices) carries three or four outline vertices over the olecranon's corner. A least-squares circle through those points swung from 5.6 to 18 mm radius with a millimetre's change in which stretch was taken (prototypes `olecranon_proto.py`, `support_fit.py`). The support is the property a wrapped tendon feels, and it is well defined on any mesh.

**Why one surface for olecranon and trochlea.** With the humerus-fixed cylinder kept beside the ulna-fixed one, the paths failed from about 60° ("no path" in the build report): the path solver wraps obstacles in turn and needs each surface's ends outside the next, and these two overlap. Without any humeral surface the lines cut 6.2–6.8 mm into the trochlea at 145°. The trochlea is a circle about the flexion axis, so as the ulna turns it stays where it is, seen from the ulna: its support joins the olecranon's in one rule. At 145° the lateral and medial lines still pass 5.2 and 3.9 mm into the humerus (build report's clearance table): the circle undershoots the trochlea at the end of the range (judged acceptable: beyond Murray's 120°).

**The fit, per head** (build report): long, a circle of 12.3 mm about an axis 14.8 mm from the flexion axis (misfit ≤ 2.8 mm at 0°); lateral 11.3 mm about 15.6 mm (3.5 mm); medial 8.8 mm about 17.5 mm (3.4 mm). The bone's support plus half the tendon: 28.8, 26.3, 23.2, 18.6 and 10.7 mm at 0, 30, 60, 90 and 120° (the trochlea's 16.7 mm takes over from about 100°).

**The medial head (judged).** It inserts deep, under the superficial tendon (`wegmann2022`'s deep insertion), so its line of action probably lies nearer the bone than the superficial tendon's. The rule gives it the same tendon offset, so its lever, 18.5 mm before, is now the other heads' (24.5 mm at 30°); the tissue body's medial head reads 19.0 mm at 30° (section 4). Listed as the next question.

## 3. Checks that read the triceps, re-run

| Check | Before (E3) | E4 | Kind |
|---|---|---|---|
| Murray Table 3 peaks (`elbow_moment_arms_compared_with_murray_2002`) | triceps pass; fails on biceps 105° | triceps 24.5–24.7 pass; still fails on biceps | measured |
| Fig. 5 line test (new) | would fail (long 24.5 at 90°) | **passes** | measured |
| Holzbaur elbow extension | 0.81 in 0.7–0.9 | **0.70** (men 0.58, 0.73, 0.89, 0.53, 0.75); window re-pinned 0.6–0.8 | model-own window |
| Frey-Law straightening, 15 / 40 / 65 / 90 / 110° | +0.08 / −0.32 / −0.29 / −0.14 / −0.00 SD | +0.42 / +0.02 / −0.19 / −0.69 / −1.04 SD | measured; passes; the test fails on bending at 15° (−2.42, −2.39 before) |
| Pinter shape, extension | +3.07 SD at 20° | **+4.02 SD at 20°** | measured; fails before and after |
| Pinter shape, flexion | +2.48 SD at 81° | +2.13 SD at 81° | measured; fails before and after |
| Relaxed rest | 51.4°, −2.16 SD | **50.2°, −2.28 SD** (49.9°, −2.31 SD, after merging J23 and J24) | measured; fails before and after |
| Stiffness about rest | 0.564, −1.46 SD | 0.589, −1.39 SD (0.580 after J24) | measured; passes |

- **Holzbaur.** The window is a regression window on the model's value (its comments since 2026-11-19; E1, E2); re-pinning it with a comment naming E4 is not a loosening. The extension fell because the lever now falls with flexion as measured: at 90° the heads hold 19.7–20.5 mm against 24.5, 22.8 and 18.5 before.
- **Pinter's straightening shape** now falls further with the bend (the men's torque peaks near 50–60°). The lever is inside the ten arms at every angle, so the shape's failure lies in the fibres' operating lengths (passive round M2's reading; judged), not the lever.
- **The rest.** On the hinge in the test's posture the muscles' relaxed moments alone now cancel at 54.4° (53.8° before): the long head's relaxed pull at 60° fell from −0.168 to −0.151 N·m; the medial and lateral heads pull a little more beyond 70° (`tools/research/e4/out_relaxed_e4.txt`, `elbow_parts relaxed`). The test's elbow is the real one, and there the rest moved straighter by 1.2°. **Not traced (judged):** the ulna-fixed surface turns about an axis it is not centred on, so the real elbow's loose slides and tips change the triceps's length, where the cylinder about the axis was unchanged by them. The rest no longer waits on the lever's shape; the triceps's operating length (one standard error moves the rest 4°, passive round M1) and the loose motions are where it lies.

## 4. The tissue three-heads test

`tissue_muscles.rs`, `the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do` (ignored; release, `--features parallel`, 6 threads, 45 W with other lanes running; 7,508 s), on E4's model. The test now also asks the whole muscle's body lever to lie within Fig. 5's ten curves at each of its angles (each curve straight between its 10° readings; where seven or more arms are plotted), beside tissue round 21's Table 3 criterion.

| Elbow | Whole triceps, bodies | Line muscles | Long body / line | Lateral body / line | Medial body / line | Fig. 5's ten arms |
|---|---|---|---|---|---|---|
| 30° | 23.7 | 24.6 | 25.1 / 24.7 | 25.6 / 24.5 | 19.0 / 24.5 | 17.1–28.0 (7) |
| 44° | 23.0 | 24.2 | 24.1 / 23.9 | 25.2 / 24.1 | 17.8 / 24.6 | 17.8–27.3 |
| 60° | 21.1 | 23.1 | 22.4 / 22.7 | 23.4 / 23.0 | 15.4 / 23.8 | 18.0–25.6 |
| 75° | 18.9 | 21.7 | 20.7 / 21.3 | 21.2 / 21.7 | 12.3 / 22.4 | 16.8–23.2 |
| 90° | 15.5 | 20.0 | 21.7 / 19.8 | 14.5 / 19.9 | 11.1 / 20.5 | 15.0–20.5 |
| 120° | not reached | | | | | 10.7–19.0 (9) |

(mm, extension levers as magnitudes; the bodies half active.)

- **The run failed, on the solver, not on a measurement:** after measuring 90°, relaxing the three bodies did not reach equilibrium in 400 iterations (2.89 N left unbalanced), so 120° was not measured and the assertions were not reached. Tissue round 21 passed the same test on the base. What differs for the bodies: `tissue.json` only in two rule strings, but each body's tendon stiffness is scaled by its line muscle's tendon slack length (`tissue_arm.rs`, `tendon_strain`), and the medial head's slack rose 20.3 → 21.5 mm; whether that, or the run-to-run branch P20 measured, is the cause is **not traced**. The deciding run is the same test again, or with `TISSUE_ANGLES=120` alone (listed as next).
- **What it measured agrees with Fig. 5:** at 30, 44, 60, 75 and 90° the whole muscle's body lever lies inside the ten arms (15.5 mm at 90° near their least, 15.0); its peak, 23.7 mm at 30°, is inside Table 3's 18–28 mm and within 10° of 31–62° (round 21: 23.5 mm at 30°).
- **The long and lateral bodies follow the new lines within about 1 mm to 75°**, an independent check of the olecranon surface from the bodies' own contact with the bone (the bodies wrap the bone by contact; they do not read the line's cylinder). At 90° the lateral body drops to 14.5 mm against its line's 19.9.
- **The medial body does not:** 19.0 mm at 30° falling to 11.1 at 90°, 5–11 mm below its line. Its deep insertion and the muscle lying on the bone put its line of action nearer the axis than the superficial tendon's; the surface rule gives the medial line the superficial tendon's offset (section 2, judged). This is the next thing to look at.

## 5. The supinator's humeral part

- **Measured attachment** (E4 helper; `local/e4/helper/supinator.md`): no study gives the humeral part's coordinates or footprint. `calixto2015` (full, 18 fresh elbows, 83 % male, mean 36 y): the superficial head arises from the base of the lateral epicondyle along the lateral collateral ligament in 83 %, 2–4 mm anteroinferior to ECRB's origin, a band 2–4 mm wide; registered (`reference/sources/elbow-e4.toml`, CC BY-NC-ND: only derived values used). `kim2002` and `bozkurt2005` (registered) have its fibres arise from the LUCL and annular ligament. No study measures the split of the muscle between its parts; Ettema assumed a third (Table 3 note b). `berton2013` (abstract; 30 limbs) names distances of the superficial layer to the joint line and epicondyle that only its full text prints (data request).
- **Built, staged:** origin at `bernholt2020`'s RCL humeral centre (EL + 6.6 anterior, 5.6 distal, 1.6 medial; kind judged), insertion the atlas contact on the radius, the supinator's radius-shaft wrap, the supinator's fibres; variant `supinator-humeral` splits the volume one third / two thirds. 
- **Tests** (ignored, `KENOMA_VARIANT=supinator-humeral`): forearm (like for like on the forearm's axis): −2.0 / −1.6 / −0.9 mm at +30 / 0 / −30° of pronation against S-p's −9.6…−6.2 / −9.4…−3.2 / −8.7…−2.4: **fails**. Elbow (not wholly like for like: Ettema's string from the part's most proximal bundle): −0.1 mm against 4.5–21.8: **fails**. So the part stays staged. The ulnar line in the same variant turns the forearm by 4.9–6.6 mm. The humeral line's small lever comes from its origin near the forearm's axis (the radial head's centre lies just below the capitellum) and its insertion at the whole contact's centre on the radius (judged).
- **The brief's citation:** `ettema1998` is Human Movement Science 17(2):201–220 (the registry has it right; the brief's "J Biomech" was the lead's slip, caught by the helper).

## 6. Workspace run and checks

**Workspace** (`cargo test --release --workspace --no-fail-fast`, after merging J22 at `07ee1887`; 45 W, other lanes running): **1,555 passed, 50 failed, 143 ignored** (J22's base: 1,552 / 50 / 141). The difference: the new triceps line test and two unit tests of `olecranon.rs` pass; the two staged supinator tests are ignored. **The 50 failures are the base's 50, by name** (E3's list; section 6 of `elbow-e3.md`).

A first run on E4's model before the re-pins gave 1,544 / 60 / 143. The ten tests that went from passing to failing were all model-own values or constructions, each re-pinned with a comment naming E4 (`8e20e463`):

| Test | Before → E4 (model-own) |
|---|---|
| `atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007` | extension 0.81 → 0.70; regression window 0.7–0.9 → 0.6–0.8 |
| `atlas_shoulder::the_whole_arm_moves_a_held_kilogram_with_stretching_tendons` | medial head's fibres to 1.127 of optimal (limit 1.06 → 1.13); tendons' energy 0.44 → 0.43 J |
| `real_elbow::with_its_loose_coordinates_at_zero_the_real_elbow_is_the_hinged_arm` | the real elbow now moves no cylinder to the ulna (the triceps's are on it already); lengths and levers still match to 1e-12 |
| `biomech_labs::arm::elbow_strength_steps_read_as_the_chapter_says` | 69.95 → 70.60 N·m (+0.82 SD), 49.13 → 42.69 (−0.69), −0.03 → −0.04, 54.62 → 55.11, 65.98 → 66.54, 24.09 → 23.67 (−2.42), held back 4.71 → 5.13 |
| `…::weight_curl_gives_the_numbers_its_chapter_quotes` | 10.89 → 10.90 J, −0.35 → −0.34, 0.21 → 0.22, 3.32 → 3.33, 11.61 → 11.62, 0.49 → 0.50°, 0.57 → 0.58, 10.25 → 10.26, 0.20 → 0.21 s |
| `arm_part::joint_levers_reproduces_the_worked_example` | triceps long −24.54 mm, 570.3 N, −13.99 N·m → −19.70, 571.8, −11.27; negative side −41.20 → −35.99 N·m |
| `arm_part::fit_to_person_reproduces_the_worked_example` | 69.76 / 78.13 / 0.999 → 69.80 / 78.17 / 1.000; 40.11 / 44.98 / 0.722 → 35.10 / 39.36 / 0.632 |
| `arm_part::fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` | the chapter's straightening columns (men 0.63–0.98, mean 0.76; women 0.90–1.54) |
| `arm_part::fit_to_person_steps_read_as_the_chapter_says` | 79.64 → 79.68, 1.335 → 1.336, 1.095 → 1.096, 1.134 → 1.135, 1.003 → 1.004; straightening above the man's in none (M3 before) |
| `arm_part::the_tendons_and_forces_the_anatomy_chapter_singles_out` | the medial head's tendon 20.3 → 21.5 mm |

**Base failures with model-own quotes in front of their real check**, re-pinned so each fails only where it failed on the base: `real_elbow::the_real_elbow_curls_…` (0.020°, 10.854 / 10.908 J, 1,980 steps, 26.0 %, 438 / 414 / 42 N, 167 N, 22.3 / 8.5 times, 10.198 J, 18.1 mJ; still fails on `DEEPEST`, 26.0 % against 25 %) and `biomech_labs::joints::the_real_elbow_agrees_…` (holds 166.3 / 270.6 / 251.0 N, range 142.8–294.9 N, under 15.5 times the weight; still fails on the posterior bundle, 9.09 % against 8.2 %).

**Measured tests whose values moved, failing before and after:** the relaxed rest (51.4 → 50.2°), Pinter's extension shape (+3.07 → +4.02 SD) and flexion (+2.48 → +2.13), Frey-Law at 15° (−2.39 → −2.42). None was loosened.

**After merging J23 and J24** (`52327f36`): `arm_builder --check` and `--volume --check` pass; the real elbow's suites (`real_elbow`, rounds 3, 4, 9, 17, 19) and `biomech_labs::joints` were re-run: the same verdicts as J24's list (T4k fails on validity, J23's; the curl on 26.0 %; the LG1 three; the rest, now 49.9°, −2.31 SD; stiffness 0.580). The whole workspace was not run again; by addition 1,554 passed, 51 failed, 144 ignored.

**Other checks:**
- `cargo clippy --release -p arm_builder -p biomech_arm -p biomech_labs --all-targets -- -D warnings`: clean (one `expect` in the new unit test fixed). `rustfmt --check` on every changed Rust file: clean (by hand where the repository's files are not wholly formatted by this rustfmt).
- `arm_builder --check` and `arm_builder --volume --check`: pass, after merging J22.
- `python3 tools/book/sources.py check`: 2,625 sources ok.
- `./book/build.sh`: built (its usual warnings: the `<run>` tag in the sources page, the search index's size). `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- The tissue three-heads test: section 4 (solver stop). Proofs not touched.

## Sources

Used: `murray2002` (Fig. 4, Fig. 5, Table 1, Table 3, Methods, re-read in full), `murray2000`, `keener2010` (abstract), `miyamura2019`, `wegmann2022`, `bernholt2020`, `ettema1998` (Table 2, Table 3), `kim2002`, `bozkurt2005`, `holzbaur2005`, `holzbaur2007mom`, `freylaw2012`, `pinter2010`, `wiegner1986`, `sugisaki2010` (abstract).

New, in `reference/sources/elbow-e4.toml`:

| Id | Read | Used for |
|---|---|---|
| `calixto2015` | full (E4 helper; Spanish; CC BY-NC-ND) | where the supinator's humeral part arises: along the LCL at the epicondyle's base, 2–4 mm anteroinferior to ECRB's origin (18 elbows, 83 % male) |

Data requests: `data-requests.md` 1.E4 (listed, not sent).
