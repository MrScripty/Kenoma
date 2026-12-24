# Issue I54: the long head of biceps led over the head of the humerus

Written on 2026-12-23, on `feature/accurate-arm-baseline` above `fd9bb18e`.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here on measured values.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter or test quotes; not compared with any measurement.

**Runs.** Release profile, cargo `-j 2`, `nice -n 10`, one build at a time. No wall times are compared: another repository was building on the machine. The whole workspace was not run (section 5).

## Summary

1. **The path is corrected.** The long head's line ran below and in front of the humeral head. It now runs over the top and enters the groove from above. Three checks that were not used to place it fail on the old path and pass on the new.
2. **A second fault behind it is corrected.** The tendons of both biceps heads were set as if the shoulder blade stood still while the arm was raised 85°. In the living people measured it had turned.
3. **One verdict against measurement changed, for the worse and for a good reason.** The relaxed elbow's stiffness test used another posture than the studies. In theirs it fails, with the old path as well as the new. This is new issue I55, with its cause found: the fixed shoulder blade over-stretches the long head of triceps.
4. **Some measured readings moved inside their verdicts, both ways** (section 3). The bending curve against `pinter2010` fits worse than before.

## 1. The path

- **The fault.** The line went from the scapula to one held point at the humeral neck, round a sphere on the head's centre, by the shortest way. That way passes below the head. In the atlas pose the abduction lever was −18.7 mm.
- **The rule** (`crates/arm_builder/src/bicipital_groove.rs`). Go down the humerus in steps of 0.25 mm. At each level the groove's depth is how far its floor lies below the line across its two lips. The groove begins at the first level at least 2.2 mm deep: the mean depth of measured grooves, 3.8 mm, less two standard deviations of 0.8 mm (`radosevic2025`, measured on 53 male and 32 female bones; taking two standard deviations is judged). Pooled with `rajani2013`'s 101 bones the threshold is again 2.2 mm (derived). The tendon is held there.
- **The result.** The groove begins 10.7 mm above the head's centre. Its lips are 11.6 mm apart (9.2 mm measured on average, the sexes weighted equally).

| Check (`tests/biceps_long_head.rs`) | Measured | Old path | New path |
|---|---|---|---|
| Flexor and abductor; turns the flexed arm in and the abducted arm out | five signs, `itoi2008` (abstract; 10 shoulders) | fails | passes: flexion +7.2 mm, abduction +13.1 mm, rotation +19.5 and −7.1 mm |
| Slides in the groove, side to 30° extension | −9.4 (3.9) mm, `lamplot2020` | fails | −3.8 mm, +1.4 SD |
| side to 45° flexion | 6.9 (2.5) mm | | +4.8 mm, −0.8 SD |
| side to 90° flexion | 8.5 (3.6) mm | | +6.6 mm, −0.5 SD |
| Every part on the head lies above its centre | anatomy | fails | passes, +10.7 mm at the lowest |

The deepest point in bone falls from 11.5 mm (in the humerus) to 4.1 mm (in the radius), which removes the long head's part of issue I22.

**Not settled.** The path inside the joint is about 41 mm by hand, against 25.3 mm (17.2 to 35.5) measured (`neviaser2018`, abstract). Where that study's two ends lie on the model is not known.

## 2. The tendons' lengths

`adkins2021pnas` measured the fibres at 1.307 of optimal length with the arm raised 85° in living people. The model with its girdle fixed gave all 85° to the glenohumeral joint. On the corrected path that made the long head's fibres 0.07 of their optimal length longer at the side than in the model whose girdle moves. One tendon cannot have two lengths.

`living_poses` (`crates/arm_builder/src/girdle.rs`) now sets the length with the girdle moving, and gives the fixed girdle the length that makes the fibres equal at the side. The entry asks for it with `girdle_moves = true`; only the biceps's entry has it.

| | Slack, fixed girdle: before → now | Fibres at 90° of elbow bend, arm at the side |
|---|---|---|
| Long head | 208.4 → 216.9 mm | 0.912 → 1.057 of optimal |
| Short head | 178.1 → 182.3 mm | 0.85 → 0.82 (rounded readings) |

**The twitch.** By its own rule the deactivation time was fitted again to `arney2025`'s 66.1 ms: 0.0589 s, taken as 0.059 s (0.063 before).

## 3. Measured readings

| Comparison | Before | Now | Verdict |
|---|---|---|---|
| `freylaw2012`, bending at 15 / 40 / 65 / 90 / 110° (SD) | −2.43, −1.51, −0.14, +0.54, −0.10 | −2.54, −1.53, −0.04, +0.84, +0.32 | fails at 15°, as before |
| `pinter2010`, bending, furthest point | +2.77 SD at 81° | −3.34 SD at 104° (+3.24 at 81°) | fails, as before; **worse** |
| `pinter2010`, straightening, furthest point | +3.46 SD at 20° | +3.44 SD | fails, as before |
| `holzbaur2007mom`, elbow bending, mean of five men | 0.90 | 0.94 | passes its window |
| Same men, raising sideways / pulling down, fixed girdle | 0.69 / 1.08 | 0.70 / 1.08 | as before |
| Four studies pooled, moving girdle, glenohumeral | 0.72 / 1.18 | 0.75 / 1.17 | passes, as before |
| `chen1986`, pushed 5 / 10 / 15° beyond straight | 0.69, 1.04, 2.26 N·m | 2.13, 3.55, 5.43 N·m (3.66, 7.08, 12.16 measured) | passes, closer |

## 4. The relaxed elbow (issue I55)

`wiegner1986` and `howell1993` swung the forearm in the horizontal plane. `real_elbow_round19` swung it in an upright one. `HORIZONTAL` is the studies' posture: shoulder flexed 90°, abducted 60°, turned 90° (the plane is judged; 0° and 90° of abduction were read too and no plane passes both tests).

| | Rest (73 ± 10° measured) | Stiffness (1.06 ± 0.34 N·m/rad) |
|---|---|---|
| Model before I54, in the studies' posture | 18.8° | 2.63 |
| Model now | 16.5° (−5.7 SD) | 2.61 (+4.6 SD) |

**The cause** (a survey on hinges, no ligaments), elbow at 73°:

| Girdle | Relaxed long head of triceps | Its moment | All muscles |
|---|---|---|---|
| Fixed | 1.47 of optimal | −8.29 N·m | −8.27 N·m |
| Moving | 1.31 | −0.39 N·m | −0.38 N·m |

With the moving girdle the muscles alone balance near 53°, at about 1.1 N·m/rad (derived, by interpolation). The triceps was not refitted. The moving girdle as the default is the correction to try.

## 5. Tests

- **`biomech_arm`, compared by name with the model before.** Four new checks pass. One test goes from pass to fail: the stiffness of section 4. No other verdict changed.
- **Two tests changed in design.** `tendons_reckoned_at_slack_length…` shows that a deliberately wrong controller misses its target. It now misses within 0.1 s (the forearm 21° off), so the test reads that and no longer waits for an end the run does not reach. `shoulder_muscles_act_as_anatomy_says` counts the new held point.
- **Model-own quotes re-pinned**, each with its earlier value in a comment: `biomech_labs` (`arm`, `arm_catchup`, `arm_part`, `joints`) and the two held-kilogram runs of `atlas_shoulder`. The chapters that repeat them follow.
- **Failures left in `biomech_labs`:** four, all standing before this round.
- **Checks at the end:** the builder's `--check` and `--volume --check`, the source check, clippy over the workspace and the book build pass. `kenoma_desktop`, `arm_builder` and `biomech_labs` together: 520 pass, 4 fail (the four above).
- **The browser check of the laboratories** reports 85 of 113 as failed, all for one reason outside this round: the installed Chrome refuses an `unload` handler in mdBook's own script. No laboratory reports another error.
- **Not run:** the whole workspace, the staged variants with mean bones, and the tissue curl.

## 6. Open

- **The recording.** `models/arm/recordings/elbow-curl.kenrun` was made on the old path. It is not re-recorded; the owner decides when.
- `tissue-volume-report.md` was out of date before this round: it did not carry T30's final defaults. Its rebuild therefore changes every muscle's row, not only the biceps's.
- `itoi2008` and `neviaser2018` were read as abstracts.
