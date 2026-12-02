# SOLVE1: fewer Newton iterations for the tissue curl

Lane SOLVE1, 2026-12-01 to 2026-12-02, on branch `worktree-agent-ae338faf4a6431f8e` from `feature/accurate-arm-baseline` at `95611bac` (GPU3 merged). The owner's direction (2026-12-01): "port contact to gpu and cut the itterations". Lane GPU4 ports the contact terms to the GPU; this lane cuts the iterations and factorisations of the tissue's searches, on both back ends, without changing the converged answer's tolerances. This lane owns the Newton search, the direct solve and the line search; it did not touch the contact terms or the device code.

**Labels.** *Measured* numbers come from this lane's runs (logs, near-balance CSVs and recordings in the worktree's `target/solve1/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit (unchanged through the lane); NVIDIA GeForce RTX 5090 Laptop GPU, CUDA 13.2 libraries in the main checkout's `.tools/cuda-13.2`. Every tissue run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile with `biomech/parallel,biomech/cuda`, cargo `-j 2`, one build, test or run at a time. The machine was shared with another repository's Rust builds and with lane GPU4 on the GPU (load average 3–33 on 24 threads); costs are compared by counts, wall times only with their loads.

## Summary

- **Where the iterations go** (the default 2 kg curl on this base, GPU, with `near,switching` records; section 1). 17,378 Newton iterations on the GPU and 19,602 on the CPU (the brief's "about 19,600"), with 2.2 factorisations an iteration.
  - **63 % of the time steps cannot start their first search** (245 of 386): the extrapolated guess turns a brick inside out, four times in five a partly filled surface brick (fill under 0.1). For 173 of them the step then succeeds from its start shape as cheaply as an ordinary step (median 21 against 19 iterations).
  - **72 steps of the fast part of the curl, whose bones move 2.3–4.2 mm in 5 ms, take 55 % of all iterations** (9,573; median 94–121 each): moving the bound nodes alone shears the bricks beside them inside out again, and the move is searched in halves and quarters from forces up to 10¹¹ N.
  - **16 % of the iterations make no progress** (2,803 with a line-search length under 0.01, the force left as it was), and they use 55 % of the line-search trials (33,364 of 60,181; 3.5 trials an iteration over all).
  - Shifts: 57 % of the shifted factorisations fail (20,450 of 36,028), and each of the 2,194 positive-stiffness steps follows four failed ones. Pressure updates: 31 searches, 2 % of the iterations. Contact switched over the step before 35 % of the iterations. Analyses: 1,854 a curl on the GPU's counter (5,155 on the CPU's).
  - **The tolerance:** 37 % of the iterations are below 1 N, 7.4 % below 0.1 N; the energy test stops 394 searches at a median 50 mN. Section 5 proposes a measurement, not a change.
- **Built and measured one at a time** (section 2; each off by default, the default path unchanged bit for bit: the setup and 12 steps write the base's 28 state files byte for byte on the CPU):
  - **`predict-carry` (round P19's tangent prediction for the carried moves) made the default.** CPU curl: **14,505 against 19,602 iterations (0.74), assemblies 0.76, factorisations 0.74, line-search trials 0.78, analyses 0.79.** GPU: four runs with it took 12,756–13,942 Newton iterations against the base's 17,378. The large-move steps fall from 72 to 23 and from 9,573 to 1,877 iterations.
  - `lm-retry=H` (new): a poor step is not halved fifteen times; the iteration is made again with the shift raised sixteenfold. Trials −26 %, iterations unchanged (13,106), factorisations +8 %. Off.
  - `carry-loose=F` (new): the intermediate shapes of a carried move searched only to F newtons. No gain distinguishable from the run-to-run scatter (13,942). Off.
  - `reuse=N` (round P3's chord steps), now testing its contraction on the forces the line search already evaluated and assembling, not ending the search, when a chord step finds nothing: 5,220 chord steps added, no assembly or factorisation saved. Off.
  - New counters in the work line: line-search trials rejected because a brick turned inside out, searches that failed at their start, attempts made again.
- **The answer held** (section 3): PENDING
- **Speed** (section 4): PENDING
- **For the owner** (section 5): PENDING

## 1. Where the iterations go

The default curl (`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,switching,ledger`, `NEAR_BALANCE_CSV`) on the GPU with the base's binary (`gpu-base`); the CPU base run (`cpu-base`, `TISSUE_PATH=ledger`) for the CPU's counts. `near` and `switching` change no result (P16, P7); `profile.py` in `target/solve1/` reads the CSV.

| Default curl, base | CPU (`cpu-base`) | GPU (`gpu-base`) |
|---|---|---|
| Newton iterations | 19,602 | 17,378 |
| Assemblies of the stiffness | 20,657 | 18,320 |
| Factorisations (per iteration) | 42,782 (2.18) | 38,222 (2.20) |
| Shifted factorisations tried / failed | 40,355 / 22,760 | 36,028 / 20,450 |
| Positive-stiffness steps (each after four failed shifts) | 2,427 | 2,194 |
| Line-search trials (per iteration) | 63,251 (3.2) | 60,181 (3.5) |
| Analyses (the GPU: layouts; analyses on the device) | 5,155 | 1,854 (1,970; 3,428) |
| Curl's steps, wall time (load) | 9,342 s, 477 ms an iteration (13–17) | 4,894 s, 282 ms (9–17; with the records) |

### 1.1 By search (the GPU run's records)

A time step is one *solve*: its first search, then, when that fails, the bound nodes carried again from the step's start shape (`coupled.rs` `carry`: the whole move, depth 0; then halves, depth 1; quarters, depth 2), and the searches after contact-pressure updates.

| Origin | Searches | Iterations | Share | Median | Ends |
|---|---|---|---|---|---|
| A step's first search | 386 | 3,258 | 18.7 % | 0 | 245 failed at the start, 105 energy test, 36 balanced |
| Carried, depth 0 | 245 | 4,307 | 24.8 % | 16 | 72 failed at the start |
| Carried, depth 1 | 144 | 5,381 | 31.0 % | 21 | 67 failed at the start |
| Carried, depth 2 | 136 | 4,121 | 23.7 % | 23 | all converged |
| After pressure updates | 31 | 311 | 1.8 % | 7 | all converged |

| Solves by their deepest halving | Solves | Iterations | Median a solve | Median bound move |
|---|---|---|---|---|
| None (the first search converged) | 141 | 3,395 | 19 | 0.26 mm |
| Depth 0 converged (the whole move from the start shape) | 173 | 4,410 | 21 | 0.13–0.18 mm |
| Depth 1 | 26 | 3,220 | 94 | 2.79 mm |
| Depth 2 | 46 | 6,353 | 121 | 3.70 mm |

**Why first searches fail at their start.** A temporary trace (removed before the commit) printed each failed start's inverted brick: over a curl with `predict-carry`, 266 failed starts, 215 of them (81 %) at bricks a muscle fills by less than a tenth (78 below 0.01), most often biceps long's bricks 352 and 65, brachioradialis's 254 and biceps short's 255, the volume ratio at the failing point a few hundredths negative. The extrapolated guess (each free node moved on as in the last step) tips these nearly unresisted bricks over. **(judgement)** This is the model's partly filled surface cubes, whose energy barely resists a change of their own volume; a modelling question for the tissue lanes, not changed here. For 173 of the 245 failures it costs nothing: the depth-0 search from the start shape takes as many iterations as an ordinary step.

**Where the cost is.** The 72 steps that need halves or quarters are the fast part of the curl (median bound moves 2.8 and 3.7 mm, up to 4.2 mm in 5 ms): moving the bound nodes alone shears the bricks beside them inside out, the halves start at up to 10¹¹ N, and those solves take 9,573 iterations, **55 % of the curl's**, at a median 94–121 each. This is P19's finding on an earlier model (53 %), now with the fascia's and the filler's bound and sliding nodes.

### 1.2 By iteration

- **Steps that do nothing:** 2,803 iterations (16 %) accept a line-search length under 0.01 after 10–19 trials and leave the force where it was (median ratio 0.9999); they use 33,364 of the 60,181 trials. 1,534 of them are below 1 N; 2,074 are shifted steps and 729 positive-stiffness steps.
- **Inversion is seldom why** (the new counter, on the later runs): 13–20 % of the trials are rejected because a brick turned inside out (6,307 of 46,929 with `predict-carry`); the rest are rejected by the potential.
- **Contact:** a contact point switched over the step before in 6,159 iterations (35 %).
- **Shifts:** the Levenberg–Marquardt shift (`lm=100`: `σ = 100 N/m × force / first force`, raised fourfold until the matrix factorises, each iteration starting from a quarter of the last raise) fails 57 % of its tries; 2.2 factorisations an iteration.
- **Pressure updates** restart 31 searches, 2 % of the iterations.
- **Re-analyses:** the CPU analyses the pattern again whenever the contact blocks change (5,155 a curl, about one in four iterations); the GPU keeps covering patterns (1,970 layouts). GPU3 tried a superset anticipating each new block's neighbours and got no fewer patterns (254 against 245), because the new contact blocks are not neighbours of the old ones. That lesson stands: a superset would have to come from the step's contact candidates, which are GPU4's terms. Not attempted here.

### 1.3 The tolerance in force

The search stops at 10 mN on every free coordinate (`SolveSettings::default`), or by the energy test (`estop=1e-6`) once no node carries more than 1 % of the smallest active muscle pull (`balance-cap=0.01`). Of the base run's iterations 37 % start below 1 N and 7.4 % below 0.1 N; the energy test ends 394 searches at a median 50 mN (90th percentile 134 mN, largest 221 mN). P20 measured that the default stops about 1 × 10⁻³° from the fully converged path after 12 steps, against a run-to-run spread of 0.4–0.9° over the curl. Section 5 proposes a measurement; nothing was loosened.

## 2. The measures, one at a time

Each built as an item of `TISSUE_PATH`, off unless named; with every new item off the CPU's setup and 12 steps (`solver_cost.rs`) write the base's 28 state files byte for byte (the base binary against the final binary with `-predict-carry`). GPU curls with `near,switching,ledger`, one at a time:

| Run | Items beyond the default | Newton iterations | Assemblies | Factorisations | Trials (inside out) | Analyses | Curl's steps (load) |
|---|---|---|---|---|---|---|---|
| `gpu-base` | — | 17,378 | 18,320 | 38,222 | 60,181 | 1,854 | 4,894 s (9–17) |
| `gpu-pc` (A) | `predict-carry` | **12,803** | 13,807 | 27,444 | 46,929 (6,307) | 1,910 | 2,978 s (10–25) |
| `gpu-pc-retry` (B) | A + `lm-retry=5` | 13,106 | 14,321 | 29,676 | **34,693** (6,825) | 2,494 | 3,554 s (14–24) |
| `gpu-pc-loose` (C) | A + `carry-loose=1` | 13,942 | 15,024 | 31,065 | 49,729 (9,723) | 2,184 | 3,800 s (13–14) |
| `gpu-pc-reuse` (D) | A + `reuse=2` | 12,756 (+5,220 chord steps) | 13,704 | 27,348 | 59,006 (9,557) | 2,406 | 3,782 s (15) |

Every run met the claim, every contact check (deepest 0.40 mm into bone, 0.40–0.62 mm between kept pairs, 0.38–0.40 mm between surfaces), the work balance (unaccounted +0.0001 J) and closed its ledger (residual −0.03 to −0.81 J).

### 2.1 `predict-carry`: adopted

Round P19's tangent prediction (`economy::bound_predictor`): each carried search starts from `x + δ`, `δ = −(K + σI)⁻¹(r + KΔ)` with `K` the exact stiffness at the step's start shape, `r` its free forces, `Δ` the bound nodes' move and `σ` zero or the smallest of 1, 4, 16, … N/m that factorises. Measured here: the solves needing halves fall from 72 to 23 and their iterations from 9,573 to 1,877 (`gpu-pc`); depth-0 carries take a median 27 iterations (207 solves) against 21 before. Over the four GPU runs that use it 12,756–13,942 Newton iterations (mean 13,152, 0.76 of the base's); on the CPU 14,505 against 19,602 (0.74). The counts' run-to-run scatter is about ±10 % (P20: 10,267–12,439 over four default runs; here the CPU's perturbed default took 17,782 against 19,602).

### 2.2 `lm-retry=H`: built, measured, off

`EconomyOptions::retry` (`newton.rs`): with the `lm` continuation, a step of a new factor is tried at no more than `H` lengths (1, ½, …); when none is accepted the iteration is made again at the same shape, without a new assembly, with the shift raised `RETRY_GROWTH` = 16-fold (up to `RETRIES` = 3 times; the last with the full 40 halvings). The energy test is not taken on a retried attempt (its shortened step's promise does not stand for the Newton decrement). Measured (B): line-search trials −26 % against A, 2,369 attempts made again, ordinary solves' median 13 against 21 iterations, but Newton iterations 13,106 (A 12,803), factorisations +8 %, assemblies +4 %. At the CPU's prices (on these runs a trial 21–29 ms, a factorisation 40–50 ms, an assembly 123–155 ms) that nets about 1 %. **Off** (judgement: no gain the scatter could not explain).

### 2.3 `carry-loose=F`: built, measured, off

`EconomyOptions::carry_loose` (`coupled.rs` `carry`): the intermediate shapes of a carried move (the halves and quarters that only lead to the next search) stop at `F` newtons; the move's last search goes to the tolerance. In the base run the intermediate searches held 6,827 iterations, 2,055 below 1 N; with `predict-carry` few are left to cut (1,877 iterations in all carried searches below depth 0). C took 13,942 iterations, inside A's scatter. **Off.**

### 2.4 `reuse=N` (round P3's chord steps): improved, measured, off

The chord test now reads the forces the line search already evaluated at the accepted shape (P3 evaluated them again), and a chord step whose line search finds nothing assembles and goes on instead of ending the search (P3 ended it, which sent the step to the halvings). D: 5,220 chord steps, but 13,704 assemblies and 27,348 factorisations, as A: the chord steps were added, not substituted (judgement: a chord step after a step that halved the force seldom halves it again here, P3's finding). **Off.**

### 2.5 Not tried

- **A cheaper shift search** (fewer failed first tries): P19's `hold-shift` measured more iterations for fewer factorisations; at 17–20 ms a GPU factorisation and 2.2 an iteration the stake is about 15 % of an iteration's time, and a middle rule could not be told from the scatter in one run.
- **Adaptive time steps:** P3's `step_control` made the curl 1.17× slower; the base step (5 ms) is the dynamics' and the recording's frame grid.
- **A superset pattern per step:** needs the contact candidates (GPU4's lane), section 1.2.

PENDING-3
