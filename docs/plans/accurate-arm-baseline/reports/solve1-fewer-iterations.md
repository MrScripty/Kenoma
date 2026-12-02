# SOLVE1: fewer Newton iterations for the tissue curl

Lane SOLVE1, 2026-12-01 to 2026-12-02, on branch `worktree-agent-ae338faf4a6431f8e` from `feature/accurate-arm-baseline` at `95611bac` (GPU3 merged), merged at the end with `60529a0a` (GPU4, ST8, own-mesh stage 9 and others) `134ba18b` (own-mesh stage 10, ST9, book W9) and `5a612ca8` (tissue round 23: the forearm free in the tissue skeleton, the curl re-recorded). Every curl of sections 1–4 is on `95611bac`'s model; section 4.3 repeats the GPU's pair on the merged base. The owner's direction (2026-12-01): "port contact to gpu and cut the itterations". Lane GPU4 ports the contact terms to the GPU; this lane cuts the iterations and factorisations of the tissue's searches, on both back ends, without changing the converged answer's tolerances. This lane owns the Newton search, the direct solve and the line search; it did not touch the contact terms or the device code.

**Labels.** *Measured* numbers come from this lane's runs (logs, near-balance CSVs and recordings in the worktree's `target/solve1/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit (unchanged through the lane); NVIDIA GeForce RTX 5090 Laptop GPU, CUDA 13.2 libraries in the main checkout's `.tools/cuda-13.2`. Every tissue run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile with `biomech/parallel,biomech/cuda`, cargo `-j 2`, one build, test or run at a time. The machine was shared with another repository's Rust builds and with lane GPU4 on the GPU (load average 3–33 on 24 threads); costs are compared by counts, wall times only with their loads.

## Summary

- **Where the iterations go** (the default 2 kg curl on this base, GPU, with `near,switching` records; section 1). 17,378 Newton iterations on the GPU and 19,602 on the CPU (the brief's "about 19,600"), with 2.2 factorisations an iteration.
  - **63 % of the time steps cannot start their first search** (245 of 386): the extrapolated guess turns a brick inside out, four times in five a partly filled surface brick (fill under 0.1). For 173 of them the step then succeeds from its start shape as cheaply as an ordinary step (median 21 against 19 iterations).
  - **72 steps of the fast part of the curl, whose bones move up to 4.2 mm in 5 ms (median 2.8–3.7 mm), take 55 % of all iterations** (9,573; median 94–121 each): moving the bound nodes alone shears the bricks beside them inside out again, and the move is searched in halves and quarters from forces up to 10¹¹ N.
  - **16 % of the iterations make no progress** (2,803 with a line-search length under 0.01, the force left as it was), and they use 55 % of the line-search trials (33,364 of 60,181; 3.5 trials an iteration over all).
  - Shifts: 57 % of the shifted factorisations fail (20,450 of 36,028), and each of the 2,194 positive-stiffness steps follows four failed ones. Pressure updates: 31 searches, 2 % of the iterations. Contact switched over the step before 35 % of the iterations. Analyses: 1,854 a curl on the GPU's counter (5,155 on the CPU's).
  - **The tolerance:** 37 % of the iterations are below 1 N, 7.4 % below 0.1 N; the energy test stops 394 searches at a median 50 mN. Section 5 proposes a measurement, not a change.
- **Built and measured one at a time** (section 2; with the new items off the old path is unchanged: the CPU's setup and 12 steps write the base's 28 state files byte for byte):
  - **`predict-carry` (round P19's tangent prediction for the carried moves) made the default.** Two CPU curls each way: **12,538 and 14,505 Newton iterations against 17,782 and 19,602 (0.71 and 0.74), assemblies 0.72 and 0.76, factorisations 0.70 and 0.74, line-search trials 0.68 and 0.78, analyses 0.80 and 0.79.** GPU: 12,803 against 17,378 (0.74; four runs with it took 12,756–13,942). The steps needing halves fall from 72 to 23 and their iterations from 9,573 to 1,877.
  - `lm-retry=H` (new): a poor step is not halved fifteen times; the iteration is made again with the shift raised sixteenfold. Trials −26 %, iterations unchanged (13,106), factorisations +8 %. Off.
  - `carry-loose=F` (new): the intermediate shapes of a carried move searched only to F newtons. No gain distinguishable from the run-to-run scatter (13,942). Off.
  - `reuse=N` (round P3's chord steps), now testing its contraction on the forces the line search already evaluated and assembling, not ending the search, when a chord step finds nothing: 5,220 chord steps added, no assembly or factorisation saved. Off.
  - New counters in the work line: line-search trials rejected because a brick turned inside out, searches that failed at their start, attempts made again.
- **The answer held** (section 3): all six runs of section 3 (two CPU and one GPU each way) meet the claim (end 0.0–0.12° off 110°), every contact check (into bone 0.39–0.40 mm, kept pairs 0.40–0.51 mm, surfaces 0.38–0.40 mm against 1 mm), the work balance (+0.0001 J unaccounted in each) and close the ledger (residual −0.03 to −0.55 J with `predict-carry`, −0.22 to −1.25 J without). Frame by frame, the old default's three runs lie 0.27–0.44° and 0.42–0.60 N·m apart; the new GPU run and the second new CPU run lie 0.27–0.55° and 0.29–0.63 N·m from them, inside that; **the first new CPU run lies 0.90–1.16° and 1.10–1.36 N·m from every other run** (in the settling, 1.0–1.25 s; its end and hold within 0.1°), outside the three-run spread in angle, moment and activation, within it in pull and surface. **(judgement)** One excursion among four runs with the new default, on the curl's known chaotic settling (P20) and below earlier bases' measured spreads (0.57° P20, 0.83° GPU2): adopted, with the excursion reported.
- **Speed** (section 4; counts first, the CPU contended): CPU curl's steps **5,712 against 8,070 s on average (0.71)**, 4,981–6,442 against 6,797–9,342 s, loads 7–17; GPU **2,776 against 3,440 s (0.81)**, 217 against 198 ms an iteration at load 11 against 8–11. On the merged base (ten bodies, GPU4's contact on the device) the new default took 15,464 iterations and 4,659 s on the GPU; the old default stalled at t = 0.70 s (86 minutes on one step, stopped; section 4.3). The 10× is not reached by this lane's measure alone: about 1.3–1.4× from the iterations.
- **For the owner** (section 5): one genuine question, whether to measure a looser model-own force tolerance (the 10 mN test controls the answer some 300–900 times more finely than the curl reproduces itself); a finding for the tissue lanes (the partly filled surface bricks behind most failed starts) and one for the GPU lanes (one covering pattern a step from the device contact's candidates).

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

## 3. Holding the answer

The default curl with `TISSUE_PATH=ledger` only (no records), recordings to `target/solve1/runs/curl-*.kenrun`, one run at a time at 45 W: the old default (the base's binary) and its perturbation `lm=100.001` (the CPU's own spread, as GPU1–GPU3 measured it), the new default (the final binary) and the same perturbation, on the CPU; the old and the new default on the GPU (whose path is deterministic: `gpu-new` repeats `gpu-pc` and `gpu-base-prod` repeats `gpu-base` frame for frame, so `near,switching` changed nothing there either). The committed `elbow-curl.kenrun` is stale on this base (P20, GPU1), so the CPU runs are the reference.

| | CPU old | CPU old, `lm=100.001` | **CPU new** | **CPU new, `lm=100.001`** | GPU old | **GPU new** |
|---|---|---|---|---|---|---|
| Claim | MET: peak 110.3°, end 0.08° off | MET: 110.2°, 0.09° | MET: 110.3°, 0.01° | MET: 110.1°, 0.12° | MET: 110.2°, 0.12° | MET: 110.2°, 0.10° |
| Stray: lead-in; from the move's start | 1.38°; 1.48° | 1.38°; 1.35° | 1.38°; 1.54° | 1.38°; 1.33° | 1.38°; 1.22° | 1.38°; 1.29° |
| Contact (1 mm each): into bone; kept pairs; surfaces | 0.39; 0.40; 0.39 mm | 0.39; 0.51; 0.38 | 0.40; 0.40; 0.38 | 0.40; 0.40; 0.40 | 0.40; 0.40; 0.40 | 0.40; 0.46; 0.38 |
| Work: tissue on the skeleton; line muscles; damping; skeleton gained (unaccounted) | 10.385; 0.732; 0.701; 10.416 J (+0.0001) | 10.401; 0.718; 0.701; 10.417 (+0.0001) | 10.346; 0.756; 0.697; 10.405 (+0.0001) | 10.382; 0.737; 0.699; 10.421 (+0.0001) | 10.413; 0.711; 0.702; 10.422 (+0.0001) | 10.419; 0.702; 0.703; 10.418 (+0.0001) |
| Fibres delivered; passive and contact gained; fibres − (work + stored) | 12.841; 1.908; +0.548 J | 12.901; 1.820; +0.681 | 13.349; 1.774; +1.229 | 13.096; 1.972; +0.742 | 12.990; 1.704; +0.873 | 12.835; 1.463; +0.953 |
| Ledger: muscles in; bones (bound); elastic; numerical; **residual** | +12.799; −10.699; +1.595; +1.416; **−1.25 J** | +12.859; −10.670; +1.506; +1.128; **−0.68** | +13.316; −10.668; +1.512; +1.583; **−0.31** | +13.059; −10.655; +1.695; +1.267; **−0.55** | +12.953; −10.696; +1.362; +0.754; **−0.22** | +12.800; −10.652; +1.201; +1.104; **−0.03** |

Largest differences over the 35 frames (`target/solve1/pairs.py`, after `tools/research/gpu1/compare_curls.py`):

| Pair | Angle | Joint moment | Pull | Activation |
|---|---|---|---|---|
| CPU old against CPU old `lm` (**the CPU's own spread**) | **0.438°** | **0.496 N·m** | **30.3 N** | **0.047** |
| CPU old against GPU old | 0.369° | 0.423 | 25.0 | 0.054 |
| CPU old `lm` against GPU old | 0.266° | 0.603 | 24.9 | 0.034 |
| CPU new `lm` against CPU old; CPU old `lm`; GPU old | 0.550°; 0.271°; 0.299° | 0.571; 0.628; 0.285 | 38.6; 32.1; 25.9 | 0.044; 0.036; 0.057 |
| GPU new against CPU old; CPU old `lm`; GPU old | 0.443°; 0.268°; 0.142° | 0.569; 0.546; 0.282 | 33.0; 23.2; 16.9 | 0.065; 0.039; 0.029 |
| **CPU new** against CPU old; CPU old `lm`; GPU old | **0.904°; 1.161°; 0.895°** | **1.102; 1.362; 1.271** | 29.7; 29.3; 31.7 | 0.080; 0.088; 0.098 |
| CPU new against CPU new `lm`; GPU new | 1.055°; 0.893° | 1.156; 1.416 | 27.7; 36.5 | 0.067; 0.107 |

The surfaces differ by at most 9.8–23.5 mm between any two of them (12.4 mm for the CPU's own pair). Against the CPU old run the end of the hold (mean from 1.5 s) lies at +0.012° and −0.031 N·m for its perturbed run, +0.036° and −0.002 N·m for the GPU old, +0.096° and −0.048 N·m for CPU new, +0.045° and −0.035 N·m for CPU new `lm`, +0.047° and −0.036 N·m for GPU new.

**Where the first new CPU run departs.** Its angle follows the CPU old run within 0.006° to 0.75 s, then lags by up to 0.43° at 1.00 s (pull on brachialis −25 N there) and overshoots to 110.08° at 1.20 s where every other run is at 108.8–109.2°; by 1.5 s it is back within 0.3° and it ends 0.01° from 110°.

**Reading (judgement).**
- On the brief's four measures the new default holds: every run meets the claim and every contact check, the work balance closes to +0.0001 J in each, and the ledger's residual (−0.03 to −0.55 J) lies inside the old default's (−0.22 to −1.25 J).
- Frame by frame, three of the four runs with `predict-carry` that took different paths (CPU `lm`, GPU, and the GPU's options in section 2, 0.39–0.47° from the CPU old run) lie inside the old default's three-run spread. The first CPU run is the only one outside it, by about twice in angle and moment, while it is as far from the second CPU run with the same default (1.06°) as from the old runs. That is the shape of a path that took another branch in the settling, which P20 found the default itself does (the long head of biceps and brachialis sharing the load two ways), not of a shift of the whole family. GPU2 measured 0.83° and P20 0.57° between perturbed default runs on earlier bases.
- **Adopted**, the excursion reported. With three old-default runs the band is not calibrated (P20's item 1 stands): a calibrated band would need 6–8 default runs, about 15 hours of the CPU at today's cost.

## 4. The gains

### 4.1 Counts per curl

| | CPU old | CPU old `lm` | CPU new | CPU new `lm` | New / old (CPU, pairwise) | GPU old | GPU new | New / old (GPU) |
|---|---|---|---|---|---|---|---|---|
| Newton iterations | 19,602 | 17,782 | 14,505 | 12,538 | 0.74, 0.71 | 17,378 | 12,803 | 0.74 |
| Assemblies | 20,657 | 18,800 | 15,654 | 13,626 | 0.76, 0.72 | 18,320 | 13,807 | 0.75 |
| Factorisations | 42,782 | 38,360 | 31,794 | 26,972 | 0.74, 0.70 | 38,222 | 27,444 | 0.72 |
| Line-search trials | 63,251 | 60,397 | 49,252 | 40,827 | 0.78, 0.68 | 60,181 | 46,929 | 0.78 |
| Analyses | 5,155 | 5,080 | 4,067 | 4,039 | 0.79, 0.80 | 1,854 | 1,910 | 1.03 |
| Searches failed at their start | — | — | 298 | 279 | | — | 258 | |

The first balance and the turning to 20° are cheaper too (CPU 166 + 441 s → 118 + 298 s; GPU 85 + 194 s → 64 + 177 s): the turning's carried moves are the predictor's case.

### 4.2 Wall time per run

| | CPU old | CPU old `lm` | CPU new | CPU new `lm` | GPU old | GPU new |
|---|---|---|---|---|---|---|
| Load (start, end) | 17, 13 | 11, 11 | 13, 11 | 7, 11 | 11, 8 | 11, 11 |
| The curl's 340 steps | 9,342 s | 6,797 s | 6,442 s | 4,981 s | 3,440 s | 2,776 s |
| Per Newton iteration | 477 ms | 382 ms | 444 ms | 397 ms | 198 ms | 217 ms |
| Whole run (with the setup) | 9,952 s | 7,163 s | 6,861 s | 5,365 s | 3,632 s | 2,957 s |

- **CPU:** 5,712 against 8,070 s for the curl's steps on average (0.71), 6,113 against 8,558 s for the whole run (0.71); the time per iteration moves with the load (382–477 ms), as GPU3 found, so the counts' 0.71–0.76 is the measure.
- **GPU:** 2,776 against 3,440 s (0.81), whole run 0.81. The time per iteration rose (217 against 198 ms) at a higher load; the predictor's own assembly and factorisations (about 1,000 of each) are not iterations, and the iterations left are on average the dearer ones (judgement).
- **Against the 10×:** this lane's measure gives 1.35–1.4× on the CPU (by counts) and 1.2–1.25× on the GPU's clock. GPU4's device contact took an iteration from 240 to 193 ms; the two together are section 4.3.

### 4.3 On the merged base (GPU4's contact on the device)

After merging `60529a0a` the default arm has ten bodies (extensor carpi radialis brevis added; 8,472 nodes, 4,699 cubes, 45 kept pairs, against 6,423, 3,419 and 36) and the forearm's own cross-fibre ratio (ST8), and the GPU evaluates the contact terms (GPU4). The new default on the GPU (`gpu-m-new`, ledger only, load 11–15): claim MET (peak 109.8°, end 0.16° off), contacts 0.40 / 0.69 / 0.69 mm (pass), work +0.0001 J unaccounted, ledger residual −1.05 J; **15,464 Newton iterations, 16,693 assemblies, 34,853 factorisations, 58,048 trials; the curl's steps 4,659 s, 301 ms an iteration; whole run 4,907 s.**

The old default on the same binary (`-predict-carry`, `gpu-m-old`) **stalled at t = 0.70 s**: no step ended for 86 minutes, one host thread busy throughout (the GPU at 15 %, the other threads waiting), and it was stopped (its PID, from `ps`). Up to t = 0.695 s its solves had reported 5,483 iterations against the new default's 4,889 (0.89; on the earlier base the same measure gave 0.93 at that time, the larger saving coming in the fast part after it). Where the thread was is not known (no debugger or profiler is allowed to attach on this machine). **(judgement)** It is most likely the old path's step on the new model rather than this lane's code (the new default passed the same step, and with `-predict-carry` this lane's binary repeated the base's states byte for byte on the earlier base, section 6), but it was not diagnosed and the merged base was not checked byte for byte; it is reported for the GPU and tissue lanes. So there is no like-for-like pair on the merged base, and the ratios of sections 4.1–4.2 are the measure.

**Against the 10× (judgement):** an iteration on the merged model costs 301 ms on the GPU at load 11–15 (GPU4 measured 193 ms on the earlier model at a lower load), and the curl now takes 15,464 of them; the 10× asked needs both fewer iterations and cheaper ones than either lane reached.

## 5. For the owner

- **Question (genuine trade-off): measure a looser force tolerance?** The search stops at 10 mN a coordinate (`SolveSettings::default`, model-own) or by the energy test near the balance. Over the curl 37 % of the iterations start below 1 N and 7.4 % below 0.1 N. P20 measured, over the setup and 12 steps, that the default stops about 1 × 10⁻³° from the converged path, while whole curls that differ only by a 10⁻⁵ change of one solver constant lie 0.27–0.90° apart (section 3; 0.57–0.83° on earlier bases): the tolerance controls the answer some 300–900 times more finely than the curl reproduces itself. A pair of curls at `force-tolerance=0.1` (with `balance-cap` at its floor) would show whether a tenfold looser test stays inside the spread on the four measures; it would save at most the 7 % of iterations below 0.1 N plus part of those between 0.1 and 1 N. Not done (the brief: tolerances are not loosened; this is a proposal).
- **Finding for the tissue lanes: partly filled surface bricks.** 81 % of the failed starts are at bricks a muscle fills by less than a tenth, whose own volume the energy barely resists; the extrapolated guess tips them inside out. A modelling remedy (a floor on such bricks' volume stiffness, or leaving out the emptiest) is the tissue lanes', not the solver's.
- **Finding for the GPU lanes: one covering pattern a step.** The CPU analyses the pattern 4,000–5,000 times a curl (about one in four iterations) and the GPU lays out about 1,900; the new contact blocks are not neighbours of the old (GPU3), so a pattern made once a step needs the step's contact candidates, which now live in GPU4's device contact.

## 6. Code

| Change | Where | Default |
|---|---|---|
| `predict-carry` in `DEFAULT_ITEMS` | `crates/biomech_arm/src/tissue_defaults.rs` (13 items; `-predict-carry` drops it; the test checks that it can be dropped) | **on** |
| Counters: trials rejected inside out, searches failed at their start, attempts made again | `crates/biomech/src/tissue/counters.rs`, `newton.rs`; the work line | counting only |
| `lm-retry=H` (`EconomyOptions::retry`, `RETRY_GROWTH` = 16, `RETRIES` = 3) | `economy.rs`, `newton.rs` (the search's loop counts its iterations itself so that an attempt made again is not one) | off |
| `carry-loose=F` (`EconomyOptions::carry_loose`) | `economy.rs`, `coupled.rs` `carry` (a `last` flag for the move's final search) | off |
| `reuse=N`: the chord test on the line search's own forces; a failed chord step assembles and goes on | `newton.rs` (`line_search` returns the accepted shape's evaluation) | off (its path changes only when named) |
| Items parsed for the measurements | `crates/biomech_arm/tests/common/solver.rs` | |

With `-predict-carry` the final binary writes the base's 28 state files of the setup and 12 steps byte for byte on the CPU (`solver_cost.rs`, `SOLVER_DUMP`). The temporary inversion trace used in section 1.1 was removed before the commit.

## 7. Tests and checks

On the merged branch, `measure` profile, cargo `-j 2`:

- **Workspace** (`--features biomech/parallel`, no `cuda`), after merging `60529a0a`: **1,590 passed, 65 failed, 158 ignored**, the counts ST9 recorded on that base (own-mesh stage 9: 1,588 / 65 / 158 before ST9's two new tests); after merging `134ba18b` (own-mesh stage 10, ST9, book W9) again: **1,609 passed, 83 failed, 158 ignored**, the 18 more failures own-mesh stage 10's new `ackland_parts` (its report: 1,605 / 83 / 158 on its base). The failing targets are the same measured anatomy and strength checks (`tissue_belly` ×2, `biomech_arm` lib `tissue_fat_pads`, `atlas_arm`, `atlas_forearm`, `atlas_shoulder`, `carpus_round4–6`, `flexor_sharing`, `grasp`, `hand_h2`, `hand_h2_grip`, `joint_round20`, `nerves`, `real_elbow`, `real_elbow_round9`, `real_elbow_round19`, `real_elbow_seating`, `shoulder_capsule`, `shoulder_sites`, `soft_tissue_probe`, `tissue_muscles`, `biomech_labs` `arm_catchup`, `arm_part`, `joints`, and since the second merge `ackland_parts`). None of them reads the default solver items: the new default reaches only the measurement runs that build their path from `tissue_defaults` (`tissue_lift`, `solver_cost`, `volume_moment`, `tissue_soft`, `transverse_shape`), whose non-ignored tests pass. `tissue_defaults`'s own test (dropping `predict-carry`) passes. No test pins an iteration or step count of the curl, so none was re-pinned. The workspace was not run before the merge (the before count is OM9's), nor with `cuda`.
- **The CPU path unchanged with the new items off:** the setup and 12 steps, the base's binary against the final one with `-predict-carry`: 28 of 28 state files byte for byte (before the merge).
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without features, clean after each merge; `biomech`, `biomech_cuda`, `biomech_arm` with `biomech/parallel,biomech/cuda,biomech_cuda/cuda`, clean. `cargo check -p biomech --target wasm32-unknown-unknown`: clean. rustfmt clean on the changed files.
- `arm_builder --check` and `--volume --check` pass; `python3 tools/book/sources.py check`: 2,658 sources ok; `./book/build.sh` built, after each merge (its warnings are the base's: the `mdbook-katex` version, the unclosed `<run>` in the generated `appendix/sources.md`, the search index's size); `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. No proofs touched.
- **After merging `5a612ca8` (tissue round 23)** last: clippy (workspace, `-D warnings`) clean and `tissue_defaults`'s test passes; the workspace was not run a third time (T23 recorded 1,591 / 65 / 158 on its base).
- **The recording:** tissue round 23 re-recorded `models/arm/recordings/elbow-curl.kenrun` on the old default, before this lane's merge; with `predict-carry` the default, the committed recording is of the old path (a different path to balances that pass the same test, section 3). This lane did not re-record it: re-recording moves the tests that read it, which is the lead's step.
- **Not run:** the workspace with `KENOMA_SOLVER=cuda`.

## Sources

No new source. Cited: `nocedal-wright-2006` (the Levenberg–Marquardt shift as a trust region, chapter 4; the line search, chapter 3), already registered; rounds P3, P16, P19, P20 and GPU1–GPU4's reports.
