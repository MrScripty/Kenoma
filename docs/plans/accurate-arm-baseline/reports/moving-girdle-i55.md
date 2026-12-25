# Issue I55: the shoulder blade and collar bone move by default

Written on 2026-12-23, on `feature/accurate-arm-baseline` above `276b705a`.

**Labels.**
- **Measured**: a published measurement, with its registry id.
- **Derived**: arithmetic here on measured values.
- **Judged**: a reading that no number states.
- **Model-own**: a value the model computes and a chapter or test quotes; not compared with any measurement.

**Runs.** Release profile, cargo `-j 2`, `nice -n 10`, one build at a time. No wall times are compared.

## Summary

1. **The moving girdle is the default.** An arm whose shoulder is free is assembled with `Girdle::Rhythm`. The line model now has 38 muscles on 58 paths: the six muscles of the shoulder blade, on ten paths, act by default.
2. **One failed check against measurement now passes.** The relaxed elbow's stiffness is 0.819 N·m/rad against 1.06 ± 0.34 (it was 2.61). Nothing was tuned for it.
3. **Two readings are worse, and are kept.** Straightening against `pinter2010` is furthest off at +3.94 SD (+3.44 before). Shoulder strength in the fit-to-person laboratory, now read as a dynamometer reads it, is 0.60 of five men's in raising the arm sideways (0.75 before).
4. **No check against measurement newly fails.**

## 1. The rule

- `Girdle::of(&definition)` gives `Rhythm` when the definition has a girdle and the shoulder's flexion is free, and `Fixed` otherwise. A sub-arm whose shoulder is held therefore keeps the atlas's blade.
- `Arm::assemble` and `Arm::atlas` use the rule. `Arm::assemble_as_drawn` and `Arm::atlas_as_drawn` put every bone where the atlas draws it.
- **Work on the atlas's shapes uses the drawn arm**: the builders of the generated models, the binding of tissue and nerves, the dissection view's shapes, the recorded runs.
- **Two comparisons hold the blade because the specimens' was held**: `ackland2008`'s moment arms, and the ulnar nerve in `mihata2025`'s arms, whose shoulder blades were screwed to a plate and whose 60° of abduction is glenohumeral.

## 2. What moved against measurement

| Comparison | Measured | Blade still | Blade moving |
|---|---|---|---|
| Relaxed elbow, stiffness | 1.06 ± 0.34 N·m/rad (`wiegner1986`, `howell1993`) | 2.61, fails | 0.819, passes |
| Relaxed elbow, rest | 73 ± 10° (`wiegner1986`) | 16.5°, fails | 50.0°, fails (−2.3 SD) |
| Bending curve, worst of 20 points | within 2 SD (`pinter2010`) | −3.34 SD, fails | +2.01 SD, fails by 0.01 |
| Straightening curve, worst of 20 points | within 2 SD (`pinter2010`) | +3.44 SD, fails | +3.94 SD, fails |
| Bending at 15°, like for like | 56.4 ± 13.5 N·m (`freylaw2012`) | −2.54 SD, fails | −2.55 SD, fails |
| Raising the arm sideways, five men | 1 (`holzbaur2007mom`) | 0.75 | 0.60 at the ball joint |
| Pulling the arm down, five men | 1 (`holzbaur2007mom`) | 1.30 | 1.33 at the ball joint |

The last two rows are the laboratory's simple rule (0.96 for the muscles that pull the tested way, the rest relaxed). Driven as the men drove their muscles they are 0.57 and 1.11.

**Straightening past a right angle.** At 116°, with the arm 44° forward, the model gives 19.8 N·m where it gave 27.2; with the arm nearest the side, 19.7 where it gave 24.5. The over-stretched long head of triceps had been adding its passive pull. This cause is judged from the size of the drop; the muscle's share was not separated.

## 3. The 21 laboratory failures (I58)

Six were real faults:

1. The collar bone and shoulder blade were listed twice, in the trunk's meshes and as bodies, so the whole-arm laboratory could not open.
2. The rib cage's surface, round which serratus anterior bends, was not drawn.
3. The laboratories read their muscles from the file and missed the ten paths the girdle adds.
4. A label said the shoulder blade was "fixed to the trunk".
5. The comparison of line muscles with solid muscles set a moving shoulder beside a held one.
6. The fit-to-person laboratory took the shoulder's strength about the arm's coordinate. The blade follows that coordinate, so muscles that only turn the blade were credited with raising the arm. It now takes the moment at the ball joint, as the check of [the girdle chapter](../../../../book/src/arm/shoulder-girdle.md) does.

The others compared a laboratory with a number a chapter quotes. Each was read again from the model, with the old value kept in a comment.

A seventh fault was found by `arm_builder --check`: the tissue report assembled an arm with only some of its muscles, and the girdle asked for points of a muscle that was not there. The report compares shapes in the atlas's pose, so it now uses the drawn arm.

## 4. Checks

- `biomech_arm`, without the capsule survey tests (`southgate`, `membrane`): 310 pass, 71 fail and 125 are ignored, against 309, 72 and 125 before. No test newly fails.
- `biomech_labs`: four fail, all against measurement and all before this change (grip strength; Murray's count of nine peaks; the real elbow's side stiffness and its comparison with the arm's tests).
- `kenoma_desktop`: all 167 pass. `arm_builder`: 31 pass. `arm_builder --check`, `--volume --check` and `arm_volume --check` reproduce the committed models; only one paragraph of the build report was reworded.
- The dissection view now fits a posed arm when structures were peeled off first (their old shapes had stretched the view).
- Clippy on the five crates, all targets: no warnings.

**Not run:** the whole workspace, the capsule survey tests and the ignored long runs. The recorded curl holds the shoulder, so its blade is still; it is on the biceps path from before I54.

## 5. What stays open

- The relaxed elbow rests 23° straighter than living elbows (I55 stays open for this).
- Triceps straightens too strongly near the straight arm and too weakly bent.
- The shoulder raises the arm sideways with three fifths of five men's strength.
- One rhythm serves every direction of raising the arm, and the blade does not slide freely under its muscles.
- No measured volumes were set beside the shoulder blade's six muscles.
