# SOLVE2: fewer failed factorisations, cheaper trials, and where an assembly's time goes

Lane SOLVE2, 2026-12-03, on branch `worktree-agent-a62a56034acef2e86` from `feature/accurate-arm-baseline` at `59b44582` (tissue round 25), merged with `309fad07` (GPU5 and book W10) during the lane. This lane owns the Newton code, the line search and the factorisation's positive-definiteness shifts; it did not touch `SharedInterface`, the GPU host path or `direct/gpu.rs`.

**Labels.** *Measured* numbers come from this lane's runs (logs and state files in the worktree's `target/solve2/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile with `biomech/parallel,biomech/cuda`, cargo `-j 2`, one build, test or run at a time. The machine was shared with another repository's builds and with lane GPU6 (load average 6–34 on 24 threads during the runs), so costs are compared by counts; wall times are quoted with that warning only.

The measurement throughout is `solver_cost.rs` `measure_the_curl_setup_and_its_first_steps` (the default curl's first balance, the turn to 20° and its first 12 steps of 5 ms) on the CPU, with `SOLVER_DUMP` writing the 28 state files of the setup and steps, compared byte for byte.

## Summary

- **Task 1, failed factorisations: a certified shift ladder (`shift-certify`), the same rung bit for bit.** The Levenberg–Marquardt search tries `K + σᵢI` for four rungs and takes the first that factorises, so the rung is fixed by the stiffness's lowest eigenvalue. Before factorising, the new search bounds that eigenvalue from above by the Rayleigh quotient of an approximate lowest mode (a few preconditioned LOBPCG steps from the last iteration's mode, the last iteration's factor as preconditioner) and skips every rung the bound proves cannot factorise. The rung taken is the plain search's, so the step is identical: **the setup and 12 steps write the base's 28 state files byte for byte.** Over the setup and 12 steps (CPU, the final form): **factorisations 3,474 against 4,562 (0.76), failed factorisations 1,163 against 2,251 (0.52)**; in the 12 curl steps alone 1,685 against 2,428 (0.69), failed 490 against 1,233 (0.40). Iterations, assemblies and line-search trials are unchanged, as they must be. The bound costs 3.2 solves and 4.3 products with the stiffness an iteration. **On the GPU the same: 28 of 28 of the GPU path's state files byte for byte, factorisations 3,392 against 4,537 (0.75), the device's factorisation time 46.7 against 66.3 s** (section 1.3). The time saved is a few per cent of an iteration on either back end; the option stays off, for the lead to switch (it changes no bit).
- **A first form that did not pay** (section 1.2): predicting the rung from the last iteration and ruling out rungs below a factorised one by Lanczos steps on its inverse made more factorisations than it saved (764 against 732 on the first balance), because the rung taken barely depends on the last iteration's (a trace of 353 iterations: the transitions between rungs are close to random). Replaced, not kept.
- **Task 2, trials without the stiffness.** Each line-search trial evaluated every Gauss point's 9 × 9 material stiffness and threw it away. The material laws now form it only when the stiffness is wanted (`isochoric_response_with`; the brick, the Prony matrix and the wedge); energy and forces are the same bit for bit (a new test, and the 28 state files).
- **Where an assembly's time goes** (new `KENOMA_TERM_PROFILE=1`, the CPU's first balance): **the 20 sliding interfaces (`SharedInterface`) take 41 % of the evaluation time, 4.65 ms each with the stiffness against 0.23 ms without**; the bricks 18 % (40 ms an assembly), the Prony matrix 12 % (28 ms). The interfaces are lane GPU6's (section 3, a finding for that lane).
- **Not done** (section 4): task 3 (the large-move steps and the failed starts at partly filled bricks) and task 4 (expression contraction and specialised material laws) — the machine's outage came first.

## 1. Failed factorisations (task 1)

### 1.1 The rung is fixed by the lowest eigenvalue

With `lm=100` each iteration factorises `K + σᵢI` for the rungs `σᵢ = 100 N/m × (|r|/|r₀|) × b × 4ⁱ`, `i = 0…3`, `b` a quarter of the last raise that worked (at least 1), and takes the first that factorises; when none does it falls back to the repaired stiffness. `K + σI` is positive definite exactly when `σ > −λ_min(K)` (on the free coordinates), so the rung is the smallest `σᵢ` above `−λ_min(K)`.

Base counts (CPU, setup and 12 steps):

| Phase | Iterations | Shifted tries (failed) | Positive steps | Factorisations |
|---|---|---|---|---|
| First balance | 361 | 724 (371) | 8 | 732 |
| Turn to 20° | 589 | 1,200 (647) | 53 | 1,402 |
| 12 steps | 1,110 | 2,267 (1,233) | 82 | 2,428 |

A trace of the first balance (a temporary print, removed) gave the rung taken in the 353 iterations that found one: rung 0 in 127, rung 1 in 131, rung 2 in 77, rung 3 in 18 (and 8 positive steps after four failures). Consecutive iterations' rungs are close to independent (for example after rung 0 the next was 0, 1, 2, 3 in 36, 43, 39 and 9 iterations): the force ratio that scales the shift and the lowest eigenvalue both move by factors of several between iterations.

### 1.2 First form: predict and certify from above (replaced)

The first form predicted the rung from the last iteration's bound, factorised there, and ruled out the rung below by Lanczos steps on the factor's inverse (the largest Ritz value `θ` of `A⁻¹` bounds `λ_min(K) ≤ 1/θ − σⱼ`). With rungs uncorrelated from one iteration to the next the predictions overshot as often as not; each overshoot cost a factorisation that a lower rung then superseded. First balance: 756 tries, 242 failed, 161 successes superseded, **764 factorisations against 732**, 1,602 solves for the bounds. The state files were the base's (the first balance's two, byte for byte), but the form was replaced.

### 1.3 The form kept: rule out from below before factorising

`shift_ladder.rs`. For any vector `x` on the free coordinates the Rayleigh quotient `ρ(x) = xᵀKx/xᵀx` is at least `λ_min(K)` (`golub-van-loan-2013`, the Courant–Fischer characterisation). So any rung with `σᵢ ≤ −ρ(x)` cannot factorise, whatever `x` is; a good `x` rules out more. Each iteration:

1. starts from the last iteration's approximate lowest mode (kept across iterations and searches; the first time a fixed pseudo-random vector);
2. takes up to four steps of LOBPCG with one vector (`knyazev-2001`): the residual `Kx − ρx` preconditioned by the last iteration's factor (a factor of a nearby shifted stiffness, kept by the search already), Rayleigh–Ritz on the iterate, that direction and the last step's; one product with `K` and one solve a step; stops when `ρ` moves by under 1 %;
3. skips every rung with `σᵢ + ρ ≤ −(10⁻³σᵢ + 10⁻¹⁰ max diag K)` — the margin well above the rounding a Cholesky factorisation's decision is subject to (about `n u ‖K‖`, 3 × 10⁻¹² of the largest diagonal for 25,000 unknowns), so that a rung skipped is one the factorisation would also have rejected;
4. tries the remaining rungs in order, as before.

The rung taken is therefore the plain search's, and with it the factor and the step: nothing downstream can tell the two apart. An iteration whose bound rules out all four rungs goes to the repaired stiffness without a factorisation, as the plain search does after four failed ones.

**The answer, held bit for bit.** With `shift-certify` the setup and 12 steps write **28 of 28 state files byte for byte** as the base's binary (runs `new2`, `new3`; the base binary built from `59b44582`, the new from this branch with GPU5 merged, whose CPU path GPU5 recorded as byte for byte unchanged).

**Counts** (CPU, `new2`: the first version of the bound, three products a step; `new3`: one product a step):

| Phase | Base: factorisations (failed) | `new2`: factorisations (failed), ruled out | `new3`: factorisations (failed), ruled out | Bound's solves, products (`new3`) |
|---|---|---|---|---|
| First balance | 732 (371) | 617 (256), 115 | 626 (265), 106 | 1,228, 1,594 |
| Turn to 20° | 1,402 (647) | 1,163 (408), 239 | 1,163 (408), 239 | 1,770, 2,428 |
| 12 steps | 2,428 (1,233) | 1,675 (480), 753 | 1,685 (490), 743 | 3,646, 4,839 |
| **All** | **4,562 (2,251)** | **3,455 (1,144)**, 1,107 | **3,474 (1,163)**, 1,088 | 6,644, 8,861 |

Iterations (2,060), assemblies, positive steps and line-search trials are the base's in every phase.

**Cost of the bound** (judgement from the counters): a CPU factorisation of this model takes 33–38 ms of factorisation time (base: 162 s for 4,562), a solve with a kept factor a few milliseconds, a product with the block matrix about 2–3 ms (one thread). The bound's 3 solves and 4 products an iteration cost roughly what one factorisation does; the curl's steps save 0.68 factorisations an iteration (753 / 1,110 plus fewer failures), the first balance 0.3. On the CPU the saving is therefore real but modest: **the 12 steps' factorisation time fell from 88.9 s to 63.4 s (`new2`) and 71.5 s (`new3`)**; the 12 steps took 587 s (`new2`) and 681 s (`new3`) against the base's 702 s, at loads of 7–34 that differed run to run (not comparable). On the GPU, where a factorisation is 17–20 ms and a solve 1.2 ms (GPU3), the ratio is more favourable.

**On the GPU** (`KENOMA_SOLVER=cuda`, the base binary against this branch's with `shift-certify`, one after the other): **28 of 28 state files byte for byte** (the GPU path's own states, which differ from the CPU's in the last places as before). Factorisations **3,392 against 4,537 (0.75)**, failed **1,136 against 2,281 (0.50)**; 12 steps 1,853 against 2,627 (0.71); iterations (2,023) and every other count the base's. The device's own clock: factorisations **46.7 s against 66.3 s**, the bound's solves 8.9 s against the base's 2.5 s (8,779 against 2,146 solves, 1.0 ms each), so about **13 s of device time saved over the setup and 12 steps, some 6 ms an iteration** of the 300–400 ms an iteration takes. The 12 steps took 413 s against 512 s, at different loads (the base's turn to 20° ran under a heavy load, 386 ms an assembly against 124 ms), so the wall times are not a measure.

**Reading (judgement).** The count falls by a quarter on both back ends, with the answer unchanged to the bit; the time saved is a few per cent of an iteration, because a factorisation is a fifth or less of an iteration on either back end and the bound costs a third to a half of what it saves. It is kept as an option (`shift-certify`), not made the default: making it the default changes no result and no test (the same bits), so the lead may switch it whenever a whole curl confirms the time on a quiet machine.

## 2. Trials without the material stiffness (task 2)

SOLVE1 found that 16 % of the iterations make no progress and use 55 % of the trials, each a full evaluation of energy and forces. Reading the evaluation: `isochoric_response` formed each Gauss point's 9 × 9 stiffness `∂P/∂F` (the two invariants' Hessians, an outer product and a fourfold loop each) even when the brick was asked for its energy and forces only, and the caller discarded it. It now takes `with_stiffness` (`isochoric_response_with`); the bricks (`element.rs`), the Prony matrix's branches (`prony.rs`, which already skipped its own anisotropic part) and the wedges (`prism.rs`) pass their own flag. The energy, stress, volume ratio and fibre stretch are computed by the same expressions in the same order: `the_response_without_stiffness_is_the_same_bit_for_bit` checks them bit for bit, and the 28 state files above were written with this change in.

On the first balance's profile a trial's bricks take 12.8 ms (forces only) against 39.8 ms for an assembly's (with the stiffness); the Prony matrix 5.5 against 27.9 ms. The base binary has no profile, so the saving of this change alone was not isolated; at the loads of these runs the line-search trials' time (14–26 s on the first balance) moved with the load more than with the change **(judgement: a modest saving on the trials only; it does nothing on the GPU, whose brick kernels already skip the stiffness)**.

Not done: sharing intermediates between a trial's forces and the next assembly (the accepted trial's energy and forces are computed again by the assembly), and an energy-only trial (most trials are rejected on the energy alone; the forces are needed only for the slope test near a balance). Both change no answer and are the natural next step; the profile below says the assembly, not the trial, is where most time goes on the CPU.

## 3. Where an evaluation's time goes (a finding for lane GPU6)

`KENOMA_TERM_PROFILE=1` (new; off by default; timing only) times each part of the CPU's evaluations. The first balance (363 assemblies, 478 full trials):

| Part | With the stiffness | Forces only | Share of the evaluation time |
|---|---|---|---|
| Sliding interfaces (`SharedInterface`, 20 a system) | 4.65 ms each, 93 ms an assembly | 0.23 ms each | **40.9 %** + 2.7 % |
| Bricks | 39.8 ms | 12.8 ms | 17.5 % + 7.4 % |
| Prony matrix (`Viscoelastic`) | 27.9 ms | 5.5 ms | 12.3 % + 3.2 % |
| Mesh contact (88 a system) | 0.13 ms each | 0.08 ms each | 4.9 % + 4.1 % |
| Obstacle contact (`Augmented`, 30 a system) | 0.17 ms each | 0.17 ms each | 2.3 % + 3.0 % |
| Clearing the matrix | 2.1 ms | — | 0.9 % |
| Others (sheets, ties, tendon lines, weight) | | | under 1 % |

**The sliding interfaces' stiffness is twenty times their forces' cost and two fifths of the CPU's evaluation time.** They are GPU6's (the brief: GPU6 owns `SharedInterface`); W10 and GPU5 measured them as about a third of a GPU iteration too. This is the largest single item an assembly holds, ahead of the bricks themselves.

## 4. Not done

- **Task 3** (the 72 large-move steps that take 55 % of the iterations; the failed starts at partly filled surface bricks): not attempted. A proposal for the next round: when the extrapolated start inverts a brick, shorten the extrapolation (the start `x₀ + α(x_extrap − x₀)`, `α` halved until no brick is inside out, a check of microseconds a brick) instead of discarding it; it changes the path, not the balance test, so it needs the curl's spread checks.
- **Task 4** (expression contraction, compile-time specialised laws): not attempted. The profile says the bricks are 25 % of the CPU's evaluation time and the interfaces 44 %.
- The GPU's whole curl and the CPU's whole curl with `shift-certify` were not run; it is off by default (`shift-certify` names it). **(judgement)** Because it takes the same rung and the same step bit for bit, the curl's checks cannot change; making it the default needs only the cost on the GPU confirmed.

## 5. Code

| Change | Where | Default |
|---|---|---|
| The certified shift ladder (`EconomyOptions::certify_shift`, item `shift-certify`) | `crates/biomech/src/tissue/shift_ladder.rs` (new), `newton.rs` (the continuation's tries; `Direct::factor_shifted`, `Direct::keep`; the lowest mode kept in `Factorisation`), `economy.rs`, `tests/common/solver.rs` | off |
| The material stiffness formed only when wanted | `material.rs` (`isochoric_response_with`, `isochoric_value`, `isochoric_hessian`), `element.rs`, `prony.rs`, `prism.rs` | always (same bits) |
| Counters: rungs ruled out, the bound's solves and products | `counters.rs`; the work line | counting only |
| The evaluation profile (`KENOMA_TERM_PROFILE=1`) | `counters.rs`, `system.rs` (`gather`), printed by `solver_cost.rs` | off |
| Tests | `shift_ladder.rs` (the ladder takes the plain search's rung with fewer tries on drifting matrices with held coordinates; the bound never falls below the lowest eigenvalue and comes within 10⁻³), `material.rs` (bit for bit without the stiffness) | |

## 6. Tests and checks

`measure` profile, cargo `-j 2`, `nice -n 10`.

- **The answer, byte for byte:** the setup and 12 steps with `shift-certify` against the base's binary: CPU 28 of 28 state files (`new2`, `new3`), GPU 28 of 28 (`gpu-new3` against `gpu-base`). These runs were made before merging `575df617` (own-mesh stage 11, which moves the biceps's and triceps long head's origins); the comparisons are of one model with and without this lane's code, so they stand on the merged model's code paths, but the counts would differ in detail on the new model.
- **Focused tests:** `shift_ladder` (2 new), `material` (1 new, 6 in all), `element`: pass.
- **Workspace, CPU** (`--features biomech/parallel`, before merging `575df617`): **1,613 passed, 83 failed, 159 ignored.** The 83 failures are in the 26 targets SOLVE1 listed on its base (`tissue_belly`, `biomech_arm` lib, `ackland_parts`, `atlas_arm`, `atlas_forearm`, `atlas_shoulder`, `carpus_round4–6`, `flexor_sharing`, `grasp`, `hand_h2`, `hand_h2_grip`, `joint_round20`, `nerves`, `real_elbow`, `real_elbow_round9`, `real_elbow_round19`, `real_elbow_seating`, `shoulder_capsule`, `shoulder_sites`, `soft_tissue_probe`, `tissue_muscles`, `biomech_labs` `arm_catchup`, `arm_part`, `joints`), the base's measured anatomy and strength checks; none reads the shift ladder (off) and the material change is bit for bit. No test pins a step or iteration count that this lane moved, so none was re-pinned.
- **Workspace, CUDA** (`--features biomech/parallel,biomech/cuda`, `KENOMA_SOLVER=cuda`, after merging `575df617`): **1,623 passed, 82 failed, 160 ignored**: the same failing targets as the CPU run, but for `atlas_shoulder` with 3 failures instead of 4, which is own-mesh stage 11's change to that file in the merge (it recorded 1,608 / 82 / 159 on its own base), not the back end.
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without features clean; `biomech`, `biomech_cuda`, `biomech_arm` with `biomech/parallel,biomech/cuda,biomech_cuda/cuda` clean. `cargo check -p biomech --target wasm32-unknown-unknown` clean (the ladder is native only). rustfmt on the changed files.
- `arm_builder --check` and `--volume --check` pass; `python3 tools/book/sources.py check`: 2,679 sources ok; `./book/build.sh` built (the base's warnings: the `mdbook-katex` version, the unclosed `<run>` in `appendix/sources.md`, the search index's size; the two new sources' anchors present); `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. No proofs touched.

## Sources

| Id | What it supports |
|---|---|
| `knyazev-2001` (new; abstract) | LOBPCG, the one-vector form used for the lowest mode |
| `golub-van-loan-2013` (new; registry only) | the Rayleigh quotient bounds the lowest eigenvalue from above (Courant–Fischer) |
| `nocedal-wright-2006` (registered) | the Levenberg–Marquardt shift as a trust region |
