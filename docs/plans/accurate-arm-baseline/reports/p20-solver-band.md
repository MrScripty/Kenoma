# P20: the default curl's reproducibility band, and `predict-carry` judged against it (stopped early)

Round P20 (lane S), 2026-11-27 to 2026-11-28, on branch `worktree-agent-a9142827beaa8cf4e`. Started from `feature/accurate-arm-baseline` at `338f814d` (P19 merged). Merged `af85a62f` (forearm F0, tissue round 19) when the lead asked, and the latest base at the end. It follows P19 (`reports/p19-solver-cost.md`).

**Stopped early.** The lead stopped the round at about 14:30 MST on 2026-11-28: the owner needed the machine. The fifth default run (`n4`) was stopped at 0.79 s. The second `predict-carry` run and the whole-curl runs with tightened stops were not started. The workspace tests, clippy, the book build and labcheck were not run (section 7). **No default was changed:** the criterion's margin is not calibrated, and `predict-carry` has one run where two are needed.

**Labels.** *Measured* numbers come from this round's runs. The records are kept in the main checkout's `local/p20-records/` and are not committed: the recordings, the logs, the near-balance CSVs and the scripts `kenrun.py`, `band.py`, `solves.py`, `steps.py`, `curl.sh`, `s12.sh` and `queue*.sh`. **(judgement)** marks a reading that no single number states.

**Timing.** The owner raised the CPU power limit from 30 W to 45 W (about +1 GHz) at about 09:25 MST on 2026-11-28. Runs `d0`, `d1`, `d2`, `n0` and `pc1` and the three 12-step runs finished before that, at 30 W. `n1` straddled the change. `n2` and `n3` ran at 45 W. The machine was shared by about 11 lanes; the load average was 7–60. Cost is judged by counts. Wall times are given only for the record.

## Summary

- **Three defaults, not one.** P19 measured the curl without the fascia (`300a4d70`; 19 pairs kept apart). Tissue round 18 put the sleeve and septa in the default. The base this round started on (`338f814d`, the "old default" below) reproduces the committed recording frame for frame (`d0`). F0 then changed the default again (the forearm share rule). Its merged base (`af85a62f`, the "new default") does **not** reproduce the committed `elbow-curl.kenrun`: `n0` differs from it by up to 0.88°, 0.60 N·m and 52.6 N. The cause is that the Hand H2b merge (`b95738a1`, `06880493`, `6deb207b`: `arm.json`, `path.rs`, the handle) entered F0's branch after F0 recorded. **The committed recording is stale and should be re-recorded from the current base.**
- **The default's own reproducibility** (the whole 2 kg curl; only the Levenberg–Marquardt shift changed by 10⁻⁵ or 10⁻⁶ relative). This is the largest difference of each run from the reference run over the 35 frames:

  | Run | Model | Perturbation | Angle | Joint moment | Pull | Activation | Surface | End (1.70 s), angle |
  |---|---|---|---|---|---|---|---|---|
  | `d1` | old | `lm=100.001` | 0.216° | 0.252 N·m | 20.1 N | 0.023 | 14.6 mm | −0.045° |
  | `d2` | old | `lm=99.999` | **0.567°** | 0.689 N·m | 20.1 N | 0.060 | 13.5 mm | +0.036° |
  | `n1` | new | `lm=100.001` | 0.283° | **1.111 N·m** | **33.4 N** | 0.027 | 15.0 mm | +0.044° |
  | `n2` | new | `lm=99.999` | 0.197° | 0.242 N·m | 13.1 N | 0.015 | 15.1 mm | +0.036° |
  | `n3` | new | `lm=100.0001` | 0.443° | 0.446 N·m | 16.7 N | 0.054 | 21.4 mm | +0.110° |

  A ten-times smaller perturbation (`n3`, 10⁻⁶) moves the curl as far as 10⁻⁵ does. The spread is saturated: it does not scale with the size of the perturbation.
- **The frame-by-frame envelope of the new default** (`n0`–`n3`; table in section 3). Before 0.45 s it is under 0.03° and 0.08 N·m. In the move it grows to 0.07° and 0.2 N·m. It is largest in the overshoot and settling, 1.0–1.7 s: up to 0.44° (1.35 s), 0.45 N·m, 23.5 N in a pull and 0.054 in an activation. At 0.85 s one run (`n1`) has a single-frame 1.1 N·m / 38 N spike. At the end it is 0.11° and 0.08 N·m, but 20.9 N in a pull.
- **The end state is reproducible in angle and moment, not in how the muscles share the load.** Over the hold's last 0.2 s the means of the four new runs agree to ±0.012° and ±0.07 N·m. The long head of biceps, though, ends at 34–38 N in the new runs and at 22, 40 and 27 N in the old ones. Brachialis takes up the difference (166–186 N), with the same joint moment. In `d1` this split starts at 0.85 s (88°), grows to +18 N and stays through the hold. The surfaces differ by medians under 1 mm and maxima of 3–15 mm. **(judgement)** This is a non-unique balance of how the load is shared between the long head of biceps and brachialis (their contact, and the long head under the fascia), not a stopping error.
- **Diagnosis (question 2), as far as it got.**
  - The paths separate from the start. The setup already differs by 3–4 mN·m at t = 0. The searches' patterns (whether a first search fails at its start and is carried again) differ from solve 3 onward, and in 139 of 345 solves (`d0` against `d1`).
  - The difference stays at the stopping level (0.01–0.07 N·m) until about 0.35 s. It grows in the fast part (0.6–1.0 s) and is largest in the settling. That is amplification of a small, ever-present difference through the move and the controller, plus the branch above. No single contact event starts it.
  - **Tightened stops, on the setup and 12 steps only** (this test builds no fascia). Asking 10× tighter (`force-tolerance=0.001,estop=1e-8,balance-cap=0.001`) lowers the searches' final unbalanced force from a median 52 mN to 1.7 mN. Asking 100× tighter lowers it to 0.076 mN. The cost is 261 → 415 → 426 iterations for the 12 steps, and the turning's cost hardly changes (1,004 → 1,086 → 1,061). Step 12's angle: default 19.203205°, 10× 19.204394°, 100× 19.204168°. So the default stops about 1 × 10⁻³° from the converged path after 12 steps, and the 10× stop about 2 × 10⁻⁴°.
  - **Not measured: whether the whole curl's spread shrinks under the tightened stops.** The pair of whole curls at 100× (`t100a`, `t100b`) was queued and not reached. The saturation under 10⁻⁶ and the persistent biceps–brachialis split point to a spread that would stay **(judgement, untested)**.
- **The criterion (question 3), built and not yet calibrated.** It is in `tools/research/p20/curl_band.py`, with the rule in that file's docstring:
  - (a) every frame within centre ± (1 + margin) × half-width of the default runs' envelope. The half-width is dilated over ±1 frame, because the settling's phase differs between runs. The band is never narrower than I46's tolerances (0.13°; 1.1 % of the peak moment; 4.6 N; 0.012 activation).
  - (b) the claim and the contact checks.
  - (c) the hold's last 0.2 s within twice the default runs' largest departure from their mean: **0.024° and 0.139 N·m** (from `n0`–`n3`).
  - The margin was to be derived by leave-one-out: the smallest margin under which each default run lies within the band of the others. **With four runs no margin up to 6 passes:** 125, 68, 39 and 23 frame-quantities are still outside at margins 0, 1, 3 and 6. Four runs under-state the default's spread, especially the long head's bimodal pull. The criterion cannot be applied until more default runs are measured.
- **`predict-carry` on the new default (one run, `pc1`):**

  | | `pc1` | Mean of `n0`–`n3` (range) | Ratio |
  |---|---|---|---|
  | Iterations | **7,206** | 11,137 (10,267–12,439) | **0.65** |
  | Assemblies | 8,010 | 11,893 | 0.67 |
  | Line-search trials | 12,773 | 23,717 | 0.54 |
  | Factorisations | 15,134 | 24,007 | 0.63 |
  | Steps' wall time (30 W, against `n0` at 30 W) | 3,510 s | `n0` 4,781 s | 0.73 |

  - `pc1` meets the claim (MET): it ends 0.08° from 110°, strays 0.96°, goes 0.40 mm into bone and 0.56 mm between paired muscles.
  - Its largest difference from `n0` is 0.198°, 0.174 N·m and 12.1 N. That is smaller than three of the four default perturbations.
  - Its end state is within (c) (+0.008°, +0.050 N·m).
  - Against the uncalibrated band it passes at margin 6 (no frame outside) and fails at margin 1 (26 frame-quantities outside: the long head's pull in 14 frames, 1.05–1.2 s, by up to 4.8 N; activations in 11; the angle at 0.90 s by 0.046°).
  - Leave-one-out against each three-run band, `pc1` is outside more often than the default run left out (margin 1: 31–70 against 4–48). **(judgement)** `predict-carry` is close to the default but not yet shown to be exchangeable with it. Its long head carries a little less in the settling.
  - **Not switched:** the criterion is uncalibrated and the second run was not made.
- **Why the default costs 1.4–1.7 times P19's iterations** (counts, the lead's question):
  - The rise came with the **fascia** (tissue round 18), not with F0. The old default takes 12,524 / 13,386 / 13,000 iterations (`d0`–`d2`, pre-F0) against P19's fascia-free 7,415. The new default takes 10,267–12,439. F0's own 12,763 lies in that range: the default varies by ±10 % under negligible perturbations.
  - With the fascia (`d0`), **207 of 345 first searches fail at their start**, against 65 without it (P19). The carried searches take **10,003 of the 12,524 iterations (80 %)**. The bound move of the failed solves has a median of 0.49 mm, where P19's failures needed 2–4 mm moves.
  - On the new default (`n0`), 80 of 344 first searches fail at their start, and the carried searches take 7,059 of 10,267 iterations (69 %): quarters start at a median 9 × 10⁹ N.
  - **(judgement, not diagnosed)** The fascia's membrane nodes bound to bone (81) and its sliding contacts make the start shape fragile under small moves. `TISSUE_PATH=why` on a fascia setup would locate the inverting element. `predict-carry` removes a third of the iterations.
- **`predict-start`** was not measured: it was not worth a curl before `predict-carry` is settled (P19: about as good in the turning, an extra assembly and factorisation every step).

## 1. What was built and committed

| Item | Where | What |
|---|---|---|
| `force-tolerance=F` | `crates/biomech_arm/tests/common/solver.rs` (`force_tolerance`), read by `tissue_lift.rs` and `solver_cost.rs` | The searches' force tolerance in newtons (default 10 mN, `SolveSettings::default`); also the floor of `balance-cap`. Measurement-side only: no default changes, and the defaults run bit for bit (`d0` = the committed recording frame for frame) |
| `curl_band.py` | `tools/research/p20/` | `derive` (the band of default runs, leave-one-out margin, end tolerance, JSON), `check` (the verdict on (a) and (c)), `diff` (largest differences). Standard library only; reads `.kenrun` |

No default was changed. `predict-carry` stays off.

## 2. Runs

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, measure profile, `TISSUE_VERBOSE=1 TISSUE_SWITCHING_EACH_FRAME=1`, items `near,switching` plus the perturbation. Threads: 8 for `d0`, 12 after it. One run at a time.

| Run | Model | Items beyond the default | Iterations | Assemblies | Trials | Factorisations | Steps (s), power | End off 110°; stray | Into bone; between pairs | Claim |
|---|---|---|---|---|---|---|---|---|---|---|
| `d0` | old (`338f814d`) | — | 12,524 | 13,510 | 26,186 | 27,164 | 8,381, 30 W | 0.13°; 1.05° | 0.68; 0.40 mm | MET |
| `d1` | old | `lm=100.001` | 13,386 | 14,405 | 28,784 | 29,326 | 5,162, 30 W | 0.09°; 0.88° | 0.64; 0.71 mm | MET |
| `d2` | old | `lm=99.999` | 13,000 | 13,935 | 28,287 | 27,894 | 6,582, 30 W | 0.17°; 1.47° | 0.53; 0.57 mm | MET |
| `n0` | new (`af85a62f`) | — | 10,267 | 10,955 | 22,372 | 22,355 | 4,781, 30 W | 0.06°; 1.11° | 0.40; 0.40 mm | MET |
| `pc1` | new | `predict-carry` | 7,206 | 8,010 | 12,773 | 15,134 | 3,510, 30 W | 0.08°; 0.96° | 0.40; 0.56 mm | MET |
| `n1` | new | `lm=100.001` | 11,188 | 11,966 | 24,243 | 24,245 | 6,327, 30→45 W | 0.10°; 1.25° | 0.40; 0.56 mm | MET |
| `n2` | new | `lm=99.999` | 10,655 | 11,394 | 22,898 | 23,136 | 5,263, 45 W | 0.10°; 1.23° | 0.40; 0.40 mm | MET |
| `n3` | new | `lm=100.0001` | 12,439 | 13,256 | 25,355 | 26,292 | 5,286, 45 W | 0.17°; 1.16° | 0.40; 0.48 mm | MET |
| `n4` | new | `estop=1.00001e-6` | stopped at 0.79 s (wind-down) | | | | | | | |

Not run: `pc2` (`predict-carry,lm=100.001`), `t100a` and `t100b` (`force-tolerance=0.0001,estop=1e-10,balance-cap=0.0001`, the second with `lm=100.001`), `predict-start`.

Setup and 12 steps (`solver_cost.rs`, no fascia): default (`near`), 10× and 100× tightened. Iterations for the first balance / turning / 12 steps: 196 / 1,004 / 261; 387 / 1,086 / 415; 477 / 1,061 / 426. Final unbalanced force of the 12 steps' solves, median (largest): 52 (137) mN; 1.7 (12.5) mN; 0.076 (6.3) mN.

## 3. The envelope of the new default, frame by frame

Width (largest minus smallest of `n0`–`n3`) of the angle, the joint moment, the widest pull and the widest activation:

| t (s) | 0.00 | 0.10 | 0.25 | 0.40 | 0.50 | 0.60 | 0.70 | 0.80 | 0.85 | 0.90 | 1.00 | 1.05 | 1.20 | 1.30 | 1.35 | 1.40 | 1.50 | 1.60 | 1.70 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| angle (°) | 0.000 | 0.006 | 0.009 | 0.012 | 0.033 | 0.062 | 0.069 | 0.053 | 0.029 | 0.089 | 0.192 | 0.283 | 0.248 | 0.276 | 0.443 | 0.335 | 0.123 | 0.016 | 0.110 |
| moment (N·m) | 0.006 | 0.076 | 0.019 | 0.025 | 0.041 | 0.125 | 0.196 | 0.100 | 1.145 | 0.278 | 0.111 | 0.447 | 0.335 | 0.139 | 0.341 | 0.222 | 0.336 | 0.103 | 0.081 |
| pull (N) | 0.2 | 5.2 | 0.8 | 0.8 | 5.0 | 5.6 | 4.2 | 5.0 | 38.0 | 4.2 | 10.4 | 13.5 | 13.1 | 19.6 | 23.5 | 22.6 | 15.9 | 18.5 | 20.9 |
| activation | 0.000 | 0.002 | 0.001 | 0.004 | 0.008 | 0.013 | 0.007 | 0.008 | 0.003 | 0.016 | 0.023 | 0.027 | 0.017 | 0.042 | 0.054 | 0.053 | 0.037 | 0.042 | 0.048 |

The full table (35 frames) and the band are written by `curl_band.py derive` (`local/p20-records/band-new.json`). On the old default (`d0`–`d2`) the widths are similar: up to 0.59° (1.05 s), 0.77 N·m and 30.5 N (1.20 s).

## 4. Diagnosis records (old default, `d0` against `d1`)

- t = 0 (after the setup): moment −3.4 mN·m, surfaces 0.9 mm (biceps long) apart.
- 0–0.35 s: 0.001–0.02 N·m, under 0.03°.
- 0.35–0.85 s: up to 0.08° and 0.3 N·m. The pulls differ by under 5 N; the brachialis by up to 4.2 N.
- From 0.85 s (88°): the long head of biceps pulls +5 N, rising to +19 N by 1.35 s and staying. Brachialis is −8 to −11 N. The joint moment is equal within 0.15 N·m.
- At 1.70 s, surface medians per body are 0.2–1.0 mm and maxima 1–15 mm (pronator teres the largest).
- Per step, contact switching is 3–357 switches in both runs (340 steps), never zero in one run where the other switches (`TISSUE_SWITCHING_EACH_FRAME`). The counts show no step where contact switches in one run only; they cannot show which points switch, so a contact branch inside a step is not ruled out.

## 5. What remains, and how to resume

1. **Calibrate the band.** Finish `n4` (`TISSUE_PATH=near,switching,estop=1.00001e-6`) and add default runs until leave-one-out passes at some margin (judgement: 6–8 runs, for example `lm=100.00001`, `lm=99.9999`, `estop=0.99999e-6`), on one base. If no reasonable margin passes, the band should instead be judged on summary measures (largest difference from the reference per quantity and window), because the long head's pull is bimodal.
2. **`predict-carry`'s second run** (`predict-carry,lm=100.001`), then `curl_band.py check BAND.json curl-pc1.kenrun curl-pc2.kenrun`. If it passes, switch the default: add `predict-carry` to `biomech_arm::tissue_defaults::DEFAULT_ITEMS` (`-predict-carry` turns it off), re-record `elbow-curl.kenrun` and re-pin the model's own windows with comments.
3. **The tightened whole curls** (`t100a`, `t100b`), to settle question 2.
4. **Re-record `models/arm/recordings/elbow-curl.kenrun`** from the current base. It is stale since the Hand H2b merge.
5. The fascia's fragile starts: `TISSUE_PATH=why,near` on a fascia setup and the first 12 steps (needs `solver_cost.rs` to build the fascia as `tissue_lift.rs` does).
6. Runs: `local/p20-records/curl.sh` and `queue3.sh` (labels, items), with `RAYON_NUM_THREADS=12`; each curl took 1.3–2.4 h on the shared machine.

## 6. For the owner

- The I46 tolerance (0.13°, 4.6 N) is about a fifth of the default's own spread: 0.57°, 1.1 N·m and 38 N under a 10⁻⁵ or 10⁻⁶ change of one solver constant. The spread does not shrink with the perturbation. It includes a persistent 15–18 N difference in how the long head of biceps and brachialis share the load. Quoting a single run's muscle pulls to better than about ±10 N, or its settling angle to better than about ±0.3°, overstates what the model determines **(judgement)**.

## 7. Tests and checks

- **Not run (wind-down, the lead's instruction):** the workspace tests, clippy, `arm_builder --check`, `./book/build.sh`, labcheck.
- The changed Rust (`common/solver.rs`, `tissue_lift.rs`, `solver_cost.rs`) builds in the measure profile with `biomech/parallel` and is rustfmt-clean.
- The default run `d0` reproduced the committed recording frame for frame, so `near,switching` and the new item change no result.
- `curl_band.py` was exercised on the runs above.

## Sources

No new sources. Registered and relevant: `nocedal-wright-2006` (the stopping tests, chapter 3).
