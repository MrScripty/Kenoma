# Nerves round 2 (lane N): a bed that holds each nerve

2026-11-27, on `worktree-agent-a647a850f726482ba` (base `fbfb9b67`; `feature/accurate-arm-baseline` merged at `248d9ec8` before hand-back, and the nerve values below re-measured on the merged tree). Source: `reports/r23a-nerve-tethering.md` (R23a) and its 1-D model `tools/research/r23a/nerve_bed.py`; `reports/nerves-round1.md`. One helper agent registered R23a's sources. `arm_volume` is not touched: putting these lines into the volume's filler waits for the forearm lane.

## Summary

| Item | Result |
|---|---|
| Bed | **Built** (`biomech_arm::nerves::bed`). Every line with a cross-section has a distributed grip. The shear per metre of nerve is elastic up to a limit *f*, reached at 5 mm of slip (judged, from R18g's SSCT), and then slides. The slip is remembered, so a motion is followed in steps of at most 1° (`NerveMotion`). |
| Conditions | **Living, the default:** *f* = 0.05 N/m, derived by fitting `tomazin2026` and `dilley2003`. **Cadaver:** *f* = 18.7 N/m, the mean of `kleinrensink1995`'s two gradients, used only against cadaver studies. With *f* = 0 the model is round 1 again (checked). |
| R23a reproduced | The Rust solver, given R23a's 1-D geometry, reproduces its 24 printed values within **0.004** (mm, %, N) on R23a's inputs. After the merge it is within 0.011, because the hand round moved the fingertip ends. |
| Validation | **All nine of round 1's tests pass**, now with like-for-like targets (section 3). The median elbow target is replaced by `dilley2003`'s forearm strain for 40° of wrist extension: 1.03 % against 1.1 ± 0.2 (SEM). `mihata2025` gives 7.22 % (9.3 ± 2.6) and `novak2012` 7.12 and 1.16 mm (7 ± 3 and 2 ± 2), both in the cadaver bed. |
| Radial division | 13.2 mm above the flexion axis (−13.22 mm): the subject-weighted mean of `qawasmi2025pin`, `theeuwes2017` and `caetano2020rb`. `nerves.json` was rebuilt with the generator, and `--check` passes. |
| Musculocutaneous | Cross-section 3.81 mm² from `bae2021`: the subject-weighted mean of its men and women, 107 adults, at the axilla. It now reports tension: 0.070 N in situ. |
| Sources | 30 of R23a's new ids registered (`reference/sources/nerves-r23a.toml`), each checked against Crossref (section 6). |
| Tunnel pressures | R23a's tables kept as data in `models/arm/nerves/tunnel-pressures.toml`. The generator checks their form. No pressure is computed. |
| Committed motions | The largest nerve moment is **0.18 %** of the gravity moment. No threshold is passed: the largest local strain is the ulnar nerve's +2.90 % beyond in situ, against 6 %. |

## 1. What was built

- **`crates/biomech_arm/src/nerves/bed.rs`** (new):
  - `Bed` (limit and slip), `BedPoint` (a node: its reference arc, its arc now, its excursion), `Layout` (nodes and elements of every line) and `Memory` (each node's excursion and plastic slip).
  - `BedLine`: one line in one dimension, which is R23a's model on the same solver.
  - How each line is solved:
    - It is cut into elements of at most 1 mm between its stations, so every station is a node.
    - The unknown is the excursion ξ at each node, as in round 1. An element's material length is its bed length plus the difference of its nodes' excursions. Its strain and tension follow from R18a's law.
    - Each node balances the tensions on either side against the bed shear over the length of nerve it carries.
    - Newton's method is used. The tangent matrix is tree-shaped, so it is eliminated from the leaves inwards without fill.
    - The radial division is one node shared by the trunk and both branches. The anterior interosseous nerve follows the median's excursion at its fork and is solved after it, so it does not hold the median back (round 1's passenger).
- **`nerves.rs`**:
  - `NerveFile.bed` and `BedCondition`.
  - `NerveSet::in_condition`, `with_bed` and `bed_for`.
  - `NerveSet::motion()` returns a `NerveMotion`; `move_to(arm, q)` follows the motion.
  - `NerveSet::state(arm, q)` is kept and means moving straight from the reference pose.
  - New `LineState` fields:
    - `peak_strain_beyond_in_situ`, which the thresholds are now checked against;
    - `reference_length` and `profile`;
    - `excursion_at`, `strain_between` and `strain_between_stations`.
  - `tension` is the largest along the line.
  - `moments` sums, over the spans, each span's mean tension times the change of the span's length. With *f* = 0 this is exactly round 1's value.
  - Round 1's division bisection and the passenger arithmetic are gone: the tree solve replaces them.
- **Lines the bed does not grip:** the anterior interosseous and axillary nerves have no registered cross-section, so a bed force cannot be balanced against a tension for them. They stay frictionless, as in round 1.
- **`nerve-spec.toml` and `nerves.json`:**
  - a `[bed]` section: the default condition, the slip, and each condition's value, window, kind, sources and note;
  - Caetano's term in the radial pool, with every series' subject metadata;
  - the musculocutaneous area.
- **`tools/meshes/nerves_from_annotations.py`** writes the bed and the new pool, and checks `tunnel-pressures.toml`.
- **`tools/research/r23a/`** is left as R23a's record, pinned by sha256 to its inputs. Before the merge, with only `nerves.json` repinned (the radial lines moved), the scripts matched 60 of 60 and 41 of 41 values. After the merge, the hand round's `arm.json` moves the fingertip ends, and 18 of the 60 shift by up to 0.03. The Rust test now carries the reproduction.

## 2. R23a's 1-D results in Rust

Test `the_bed_reproduces_r23a_s_one_dimensional_results`. It uses R23a's geometry: straight distances between the stations, the bed lengthening by radius × turn on the span either side of each held cylinder, and 40 steps per move.

| Value | Rust | R23a |
|---|---|---|
| frictionless: median palm / upper arm / strain, 90° → 0° | 3.999 mm / 5.563 / 2.213 % | 4.00 / 5.56 / 2.21 |
| frictionless: ulnar Struthers–tunnel 0° → 90°; at the tunnel / 3 cm / 14 cm, 0° → 140° | 2.070 %; 12.311 / 11.417 / 8.138 mm | 2.07; 12.31 / 11.42 / 8.14 |
| frictionless: median forearm strain, wrist 40° extension | 1.021 % | 1.02 |
| living: median palm / upper arm / strain / largest tension | 3.822 / 5.179 / 2.213 / 0.171 N | 3.82 / 5.18 / 2.21 / 0.17 |
| living: wrist forearm strain; ulnar Struthers–tunnel; 3 cm / 14 cm | 1.091; 2.187; 11.316 / 7.980 | 1.09; 2.19; 11.32 / 7.98 |
| cadaver: ulnar Struthers–tunnel; tunnel / 3 cm / 14 cm; tension at 140° | 7.294; 10.046 / 7.219 / 1.191; 2.447 N | 7.29; 10.05 / 7.22 / 1.19; 2.45 |
| cadaver: median palm; tension change at PP; at the elbow 0° → 140° | 0.019; 0.282 N; −1.873 | 0.02; 0.28; −1.87 |

**Largest difference: 0.004** on R23a's inputs (the table), and **0.011** after the merge. In the arm, on the real 3-D paths, the values move by up to 0.1 (section 3). The step size does not matter: quarter-degree steps change the cadaver ulnar results by under 0.001 (`the_motion_step_is_fine_enough`).

## 3. Validation on the arm

Each motion is followed from the reference pose through the paper's start to its end. The bed condition is the subjects' condition.

| Target | Bed | Model | Measured | Result |
|---|---|---|---|---|
| Median excursion, distal forearm, elbow 90° → 0° (`tomazin2026`, full, 20 living) | living | 3.81 mm | 3.8 ± 1.2 | pass |
| Median excursion, upper arm, same motion (`dilley2003`, abstract, living) | living | 5.17 mm | ≤ 10.4 | pass |
| **Replacement:** median forearm strain, wrist 0° → 40° extension (`dilley2003`) | living | **+1.03 %** (frictionless +0.96) | +1.1, SEM 0.2 | pass |
| Ulnar Struthers → tunnel strain, elbow 0° → 90° (`mihata2025`, full, 7 fresh-frozen) | cadaver | **+7.22 %** | +9.3 ± 2.6 | pass |
| Ulnar excursion 3 cm / 14 cm above, elbow 0° → 140° (`novak2012`, abstract, 11 fresh) | cadaver | **7.12 / 1.16 mm** (9.93 at the tunnel) | 7 ± 3 / 2 ± 2 | pass |
| In situ strain, landmarks (radial division now −13.22 mm, within 0.05 of R23a's −13.2), musculocutaneous tension, round 1 frictionless reproduced (3.99 / 5.56 mm, 2.21 / 2.05 %) | — | — | — | pass |
| Committed motions: moment ≤ 3 % of gravity's | living | largest 0.18 % | — | pass |

**The replaced target.** Round 1 compared the whole line's strain for elbow motion with `dilley2003`'s 1.0–1.1 %. Those figures are forearm strains for wrist extension and for shoulder abduction, so the comparison was unlike. The new test measures the model as Dilley's group measures nerves (`julius2004`). It takes the difference between the excursions at two forearm sites, the FDS arch and the palmar branch's origin, 140.1 mm apart, over their distance, for 40° of wrist extension at the reference elbow. The band is ± SEM until the full text gives n. That is stricter than ± SD. The whole-line strain change for the elbow is still printed: +2.21 %, with no measurement to compare.

**`mihata2025` and the shoulder (judgement).** I re-read the methods (PMC12151652). The specimens were "upper extremities from the scapula to the fingers", with the scapula screwed to a plate at 60° of abduction. So their ulnar nerves had no spinal root to pull against. The model's line is tied at C8. Abducting the model's shoulder 60° lengthens only the spans across the shoulder, and raises the ulnar tension from 0.11 to 3.07 N before the elbow moves. The specimen could not be loaded that way. With that pre-tension the segment strains +5.87 %, which would fail. The elbow's bed is the same at any shoulder angle, because its stations are on the humerus and ulna. So the asserted run keeps the shoulder at rest, and the 60° value is printed beside it. The test comment explains this. R23a's 1-D model has no shoulder, and its 7.29 % agrees with the 7.22 % here.

**Reported without a band** (cadaver studies in the cadaver bed):

| Comparison | Model | Measured | Reading |
|---|---|---|---|
| ulnar at the tunnel, 10° → 90° (`wright2001`) | 5.51 mm (frictionless 6.96) | 5.1 | agrees |
| ulnar 2 cm above, 0° → 120° (`nagashima2021`, abstract) | 6.49 mm | 10.5 | low |
| ulnar 15 mm gauge 2 cm above, 0° → 125°, ULNT3 posture (`nagashima2022`) | +5.21 % (R23a at rest: 9.24) | +13.2 | low. As with Mihata, the shoulder at 90° pre-tensions the root-tied line; whether Nagashima's specimens kept their plexus is not checked |
| ulnar segment, wrist 60° flexion → 60° extension at 90° (`mihata2025`) | +0.09 % | +2.8 | low: in the cadaver bed the wrist's pull dies out before the elbow |
| **median at the elbow, 0° → 140° (`wright1996`)** | **−1.88 mm** (frictionless −13.10) | 12.3 in flexion | **conflict**, printed as a reference. In flexion the median's bed in front of the elbow shortens, and a held, tension-only line goes slack there instead of sliding. Wright dissected the nerve to mark it; how much of the bed survived is not in the abstract |
| median at the wrist, 60° extension → 65° flexion (`wright1996`) | −4.69 mm against the radius (frictionless −19.01) | 19.6 | the size matches only frictionless; the marked, dissected nerves had open beds |
| ulnar at the wrist, same motion (`wright2001`) | −5.66 mm (frictionless −23.48) | 13.6 | as above |
| radial at the elbow, 10° → 90° (`wright2005`) | −0.06 mm at the septum (frictionless −9.41) | 8.8 | as above |
| median tension change at PP, 90° → 0° (`kleinrensink1995`) | +0.28 N | 8.44 (embalmed) | the toe law carries a tenth of the embalmed tension; only the gradient was taken |
| ulnar at the FCU heads, 0° → 90°, living (`dilley2007`) | 6.75 mm | 0.7 ± 0.2 | the living nerve straightens; the model has no waviness |

The Wright series' excursions (wrist and radial) match the frictionless line far better than the cadaver bed. Their nerves were exposed and marked, which opens the bed. This is the main open question for the cadaver condition (section 5).

## 4. The committed motions (living bed)

The motions are the recorded tissue curl (35 frames), the line curl (20° → 110°) and the three wrist motions. Each is followed frame by frame from the reference pose.

| Motion | Largest local strain beyond in situ | Largest moment | Excursions (mm) |
|---|---|---|---|
| tissue curl, recorded | ulnar +2.17 %; median −0.14 % | 0.14 % of gravity's (ulnar) | cubital 7.81, Struthers 6.84, pronator 7.50, FDS arch 6.77, carpal tunnel 2.69, Frohse 2.20 |
| line curl | the same to 0.02 | 0.14 % | the same to 0.01 |
| wrist extension ↔ flexion | ulnar +2.86 / +2.90 % | 0.18 % (ulnar) | carpal tunnel 2.6–2.9, FDS arch 8.2–8.7, cubital 9.0–9.2 |
| wrist deviation | ulnar +2.15 % | 0.14 % | Guyon 10.45, carpal tunnel 5.79, cubital 3.60 |

- **Thresholds:** no line passes any.
- **Slack:** the anterior interosseous nerve goes slack in the curls and in wrist flexion, as in round 1.
- **Tensions:** the musculocutaneous nerve's is 0.070 N and does not change, because these motions do not move the shoulder.
- **Living bed against round 1:** the curls' excursions are within 0.2 mm of round 1's (carpal tunnel 2.69 against 2.9; Frohse 2.20 against about 2, where the division has moved). The living bed hardly holds the nerve: that was the purpose of fitting it. Round 1's wrist-motion excursions were printed in another form, and are not compared here.

## 5. Limits and questions

- **Two beds.** One value cannot fit both the living excursions and the cadaver strain profiles (R23a 3.2). The cadaver bed is itself in conflict with the Wright series. Should the cadaver condition be split, with one bed for intact specimens (`mihata2025`, `novak2012`) and none, or frictionless, for specimens exposed and marked along the nerve (`wright1996`, `wright2001`, `wright2005`)? That is a real modelling choice. The Wright full texts would show how much of the bed was opened (Access needed in R23a).
- **The shoulder.** The root tie makes shoulder abduction load the whole nerve: 3.07 N at 60° in the cadaver bed. In the living bed the same pose gives smaller tensions, but nothing measured checks the shoulder's effect on the nerves. The plexus's own bed and slack (R18a 4.4) are not modelled.
- **No waviness:** the living ulnar nerve is not reproduced (`dilley2007`).
- **A uniform bed:** the same *f* for every nerve and every region, and δ = 5 mm judged. R23a 3.4 showed that the bed must act along the upper arm too, for the ulnar nerve.
- **Ungripped lines:** the anterior interosseous and axillary nerves need a measured cross-section before the bed can grip them.
- **Volume:** the corrected lines are still not in `arm_volume`'s filler minimum. That waits for the forearm lane.

## 6. Sources

Registry ids used: `tomazin2026`, `dilley2003`, `julius2004`, `kleinrensink1995`, `mihata2025`, `novak2012`, `nagashima2022`, `wright1996`, `wright2001`, `wright2005`, `dilley2007`, `qawasmi2025pin`, `theeuwes2017`, `bae2021`, `filius2017`, `yoshii2008`, `smit2004`, and the round 1 ids. Ids in `tunnel-pressures.toml`: `gelberman1981`, `weiss1995`, `gelberman1998`, `lundborg1982`, `archambault2023`, and the new ids below.

Two existing entries were raised to `full`: `kleinrensink1995`, and `phillips2004` (read in the Smit thesis). `mihata2025`'s notes now give its specimen preparation, from the methods re-read this round.

**New** (in `reference/sources/nerves-r23a.toml`, all checked against Crossref on 2026-11-27):

| Id | DOI | Read | Crossref correction |
|---|---|---|---|
| smit2004 | 10.3171/jns.2004.101.4.0648 | full (thesis) | subtitle added |
| miyatake2026 | 10.1186/s13018-026-06816-1 | full | issue, article number, authors, subtitle |
| foran2018 | 10.1177/1753193417734433 | full | — |
| foran2016 | 10.1016/j.jhsa.2016.07.095 | abstract | — |
| nagashima2021 | 10.3390/app11146487 | abstract | — |
| lee2023fcu | 10.3340/jkns.2022.0128 | abstract | 66(1):90–94; CC BY-NC 3.0 |
| felder2019 | 10.1177/1558944718771390 | abstract | 14(6):776–781 |
| bekler2009 | 10.1007/s11999-008-0535-6 | abstract | 467(1):235–238 |
| wilgis1986 | 10.1016/S0749-0712(21)00622-3 | not read | DOI found; first author Wilgis EFS |
| caetano2020rb | 10.1055/s-0040-1713403 | full | Portuguese title added; CC BY-NC-ND 4.0 |
| nair2020 | 10.1016/j.jtumed.2020.07.009 | full | issue 5 |
| prasartritha1993 | 10.1016/0363-5023(93)90253-Y | abstract | "(PIN)" in the title |
| abrams1992 | 10.1016/S0363-5023(09)91056-5 | abstract | — |
| ozkan1999 | 10.1016/S1058-2746(99)90100-3 | abstract | Özkan M, Gül Ö, Bacakoğlu, Mağden |
| benham2012 | 10.1016/j.math.2011.07.009 | abstract | — |
| rempel1997, keir1998pinch, keir1998finger, rempel1998rot, werner1997, keir2007 | as R23a | abstract | — |
| rempel2008 | 10.1002/jor.20599 | full | — |
| luchetti1989 | 10.3109/17453678909149305 | abstract | all six authors |
| okutsu1989 | 10.2106/00004623-198971050-00006 | not read (secondary) | — |
| werner1985 | 10.3109/17453678508994358 | full | DOI found |
| iba2006 | 10.1016/j.jhsa.2006.01.009 | abstract | all six authors |
| pechan1975 | 10.1016/0021-9290(75)90045-7 | not read (snippet) | Juliš; subtitle |
| macnicol1982 | 10.1016/S0072-968X(82)80030-2 | abstract | Crossref numbers the volume "os-14" |
| werner1980 | 10.1007/BF00432870 | abstract | — |
| szabo1984 | 10.3928/0147-7447-19840901-11 | abstract | — |

## 7. Checks

- Nerve tests: 13 of 13 integration tests and 5 of 5 unit tests pass, before and after the merge.
- Workspace tests, run before the merge: **20 failing**, all in files this round does not touch:
  - `atlas_forearm` 4, `atlas_shoulder` 1 (`shoulder_fibre_lengths_over_the_ranges_of_motion`);
  - the `biomech_labs` chapter-number and worked-example checks: `arm_catchup` 3, `arm_part` 9, `interfaces_remesh` 1, `joints` 2.
  - These are the base's known disagreements and chapter numbers, which wait for the book pass. Round 1 listed the same files, plus `tissue_muscles`, which passes now.
- Clippy (workspace, all targets): clean. Rustfmt is clean on the changed files.
- `arm_builder --check`: ok (before the merge). `nerves_from_annotations.py --check`: ok, with `nerves.json` rebuilt on the merged `arm.json` (the carpal radius is 12.34 mm against 12.36).
- R23a scripts: 60 of 60 and 41 of 41 before the merge; after it they are left pinned to R23a's inputs (section 1).
- `sources.py check`: ok, 2,082 sources (2,115 after the merge).
- Book: built. Labcheck: 109 checked, 0 failed.

## 8. Book-pass items

Listed in `book-pass-numbers.md`, "From nerves round 2".
