# SOLVE4: a predicted shape mended where it turns inside out

24 December 2026, `feature/accurate-arm-baseline`, on HEAD `276b705a` with the uncommitted work of the day. Off by default.

## The finding

When a time step moves the bones, the solver predicts the muscles' new shape from the stiffness (`predict-carry`, rounds P19 and SOLVE1). If that shape turns even one cube inside out it is shortened to a half and a quarter for the whole arm, then dropped. The bones' move is then cut in half and tried again, up to four times.

In the move from 12° to 90° this happened at almost every step: 74 of 78 first searches failed at their start, 74 of 74 retries of the whole move failed too, and the 78 steps took 492 searches. It is not caused by finer cubes: they behave the same (75 of 78). SOLVE1 found that four in five of the cubes that turn hold less than a tenth of a cube of tissue.

## The change

`mend-start` (`EconomyOptions::mend_start`, `economy.rs` `mend`): only the cubes that turned are changed. Their free corners are moved by the cube's mean move, each corner weighted by the tissue it holds, so a nearly empty cube follows its well-held corners. This is repeated for up to 12 rounds. Only the start of a search changes; every search still ends at the same balance test.

## What it does

The arm moved to 90° and held (12 settling steps of 0.05 s), variant `biceps-free-tendon`, on the GPU, one run each. Counts are for the 78-step move.

| | Searches | Iterations | Factorisations | Failed at their start | All bodies' moment, settled |
|---|---|---|---|---|---|
| 8 mm cubes | 492 | 4,012 | 8,971 | 243 | 13.296 N·m |
| 8 mm, `mend-start` | 175 | 3,310 (0.83) | 6,638 (0.74) | 86 | 13.284 N·m |
| 8 mm, `mend-start,predict-start` | 169 | 3,261 (0.81) | 6,558 (0.73) | 81 | 13.254 N·m |
| Brachialis on 6 mm | 532 | 4,923 | 10,659 | 263 | did not settle |
| Brachialis on 6 mm, `mend-start` | 164 | 3,661 (0.74) | 7,099 (0.67) | 80 | 14.175 N·m |
| Brachialis on 4 mm | – | – | – | – | did not balance during the move |
| Brachialis on 4 mm, `mend-start` | 204 | 5,841 | 10,861 | 96 | 15.517 N·m |

The same move to 110° (98 steps):

| | Searches | Iterations | Factorisations | Failed at their start | All bodies' moment, settled |
|---|---|---|---|---|---|
| 8 mm cubes | 663 | 6,232 | 13,216 | 327 | 8.900 N·m |
| 8 mm, `mend-start` | 224 | 4,819 (0.77) | 9,270 (0.70) | 105 | 8.839 N·m |
| 8 mm, not mended, `lm=100.001` | – | – | – | – | 8.764 N·m |

- **The answer at 8 mm:** at 90° the total agrees within 0.1 %, and each of biceps's, brachialis's and brachioradialis's moments within 0.5 %. At 110° the total agrees within 0.7 % and brachialis's and brachioradialis's within 0.2 %, but the long head of biceps differs by 2.3 % (3.35 against 3.43 N·m). That is within the scatter between paths: the unmended search with its shift changed by one part in 10⁵, physically nothing, gives 8.764 N·m in all (1.5 % from its own twin) and 3.32 for the long head (3.1 %).
- **The 6 and 4 mm arms now settle** with the steps that failed before.
- **Settling steps matter by about 2 %:** the 6 mm arm gave 14.50 N·m with 60 steps of 0.01 s without mending, and 14.18 with 12 of 0.05 s with it. Two things differ between those runs, so the cause is not separated.
- `predict-start` adds nothing worth having.
- **No time is claimed.** Other projects held the machine's load at 25 to 80 during the runs, and work of fixed size took up to five times as long as in the base run.

The whole-arm holds in `biceps-tendon-i51.md` that read brachialis's shape also ran with `mend-start`.

## What is left

- Mending succeeded for 77 of 127 predicted shapes tried at 8 mm and 90° (50 were not mended; a shape is tried at full, half and quarter length). Cubes with bound or tied corners cannot be carried freely; which ones fail was not looked at.
- About 40 iterations a step remain, over a third of them below 1 N. That is the creep SOLVE3 traced to the internal tendon, not a question of the start.
- **Before it becomes a default:** the CPU, and a timing on a quiet machine.

## Checks

- New unit test `a_brick_a_prediction_turns_inside_out_is_carried_whole`; `tissue::economy` 4 of 4 pass, `tissue_extension` 11 of 11.
- New counters in the work line: predictions mended and not mended.
