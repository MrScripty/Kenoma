# GPU5: the blocks between bodies on the device, one covering pattern a step, a looser tolerance measured

Lane GPU5, 2026-12-02 to 2026-12-03, on branch `worktree-agent-a7328b7053543f6a4` from `feature/accurate-arm-baseline` at `75b7220c` (SOLVE1 and R55a merged; the model of tissue round 23: ten bodies, 8,472 nodes, the forearm free in the tissue skeleton). The owner's direction (2026-12-01): "port contact to gpu and cut the iterations"; the goal a CUDA solver about ten times the CPU's speed with the same or better results. The brief's five tasks: the blocks between bodies kept on the device; one covering pattern a step from the device contact's candidates; a pair of curls at `force-tolerance=0.1` measured against the CPU's own spread and the measured checks, not adopted; the old default's stall at t = 0.70 s; an honest speed figure against 10×.

**Labels.** *Measured* numbers come from this lane's runs (logs, state dumps and recordings in the worktree's `target/gpu5/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build, test or run at a time, each capped (`timeout`) and watched through its own step log. The machine was shared with another repository's builds and other lanes' runs (load 8–35 on 24 threads), and it was suspended from 15:56 on 2026-12-02 to 10:51 on 2026-12-03 (the journal's `PM: suspend entry` and `exit`); costs are compared by counts and per-phase times, wall times only between runs made one after the other.

## Summary

- **Task 1, the blocks between bodies on the device, done and on by default.** The contact's blocks outside the reduced pattern stay on the GPU where they are formed. The host's terms' own blocks outside it (25 thousand an assembly on this base) go up once and are merged with them there in the host's order of addition. The factorisation's gather and the product with a vector read them on the device.
  - **Byte for byte:** the setup and 12 steps write the base GPU path's 28 state files byte for byte, and a new test checks the products, the shifted products and the factorisation's solution against the host's bit for bit.
  - **Per Newton iteration of the 12 steps:** copies back fell from 18.7 to 14.6 MB and up from 24.9 to 24.3 MB, and the gathers copy no value outside the fixed pattern (328 thousand before). The host's work on these blocks fell by about 3.5 ms: under 1 % of an iteration.
  - `KENOMA_CUDA_OUTSIDE=host` restores GPU4's path.
- **Task 2, one covering pattern a step, built as two options, off by default.**
  - **Candidates:** the device contact flags the items within 1 mm of pressing, and a pattern lays out their blocks (`KENOMA_CUDA_COVER=on`).
  - **Sharing:** a pattern serves every solver of the same held coordinates, including the bound nodes' predictor (`KENOMA_CUDA_SHARE=on`).
  - **Measured together** on the setup and 12 steps: 103 layouts instead of 318, and 189 device analyses instead of 524; in the 12 steps 2.1 layouts a time step instead of 10.5. Analyses and factorisations took 38 instead of 50 ms an iteration (factor entries +3 %).
  - **Answers:** the run takes another path. After 12 steps it lies 0.0012° and 0.018 N·m from the CPU, where the base GPU path lies 0.0002° and 0.013 N·m. The whole-curl comparison was not run, so both options stay off, at the lead's ruling.
- **Task 3, the looser tolerance: not run.** The owner's change of plan (hand back before the machine goes offline) left no time for the five curls: the CPU default, its perturbed twin, and the tolerance-0.1 curls on CPU and GPU. They are listed for a later round (section 3). The default is unchanged.
- **Task 4, the stall at t = 0.70 s: sleep, not a fault.**
  - The journal shows two suspends: 10:22–10:47 on 2026-12-02, and 15:56 on 2026-12-02 to 10:51 on 2026-12-03.
  - OM11's 19-hour CPU "stall" and this lane's own run that seemed to hang are the second suspend. The setting that run used later ran to the end.
  - SOLVE1's 86-minute GPU stall overlaps the first suspend: likely, not proven, and left open.
  - No budget was added to the solver (a wall-time cap would trip on a suspend).
- **Task 5, against 10×:**
  - **Measured per Newton iteration of the 12 steps:** 386–409 ms on the GPU (365 ms with both options) against 587 ms on the CPU, 1.4–1.6×. On the curl, SOLVE1 and GPU4 measured 1.5–1.8×.
  - **Where the time goes:** in a GPU iteration the host's own terms take 130–165 ms, above all `SharedInterface`, the sliding interfaces at 97 % of the terms' thread time in the first balance. The device's brick responses take 70–80 ms, the factorisations 33–40 ms.
  - **Utilisation:** during the partial GPU curl (both options on, section 5.3) the process kept the GPU's multiprocessors busy 7–26 % of the time (`nvidia-smi pmon`), with the main host thread at about 43 % of wall time and one worker at 24 %.
  - **Verdict:** the 10× is not reached, and nothing on the device can reach it while the host's serial terms take a third of each iteration. **The next target is `SharedInterface` and the rest of the host's serial work.**

## 1. The blocks between bodies on the device (task 1)

### 1.1 What crossed, and why

GPU4 left the contact's blocks outside the reduced pattern (the couplings between bodies, 86–96 thousand an assembly on its base) to come back to the host's map of extra blocks, and every factorisation (and the shift base of every iteration) to copy them up again for its gather. On this base the host's own terms add more outside blocks: profiling the setup and 12 steps showed **25 thousand blocks an assembly left outside the reduced pattern by the host's terms** (after their spreading over the tied nodes' masters), beside **53 thousand from the contact on the device**. The gathers copied up 328 thousand values an iteration (2.6 MB, with their places 3.9 MB).

### 1.2 What was built

- **The contact's outside blocks stay where they are formed, merged with the host's.** After the host spreads its terms' blocks, the host's blocks outside the reduced pattern (with their sums as the host's map holds them) go up once, and one kernel (`merge_outside`, `kernels/outside.cu`) forms each block of the union as the host's map would: the host's sum alone, `0 + contact` (so a zero of either sign is the host's `+0`), or `host + contact`, in that order. The union's places stay on the host (`BlockMatrix`'s new `Outside`: places, the device's values, a host copy made only when something reads them, and a plan for products); the host's map is emptied. `biomech_cuda::DeviceOutside`, `OutsidePlan`, `OutsidePlaces`, `OutsideMerge`, `Gather`, `Bricks::contact_blocks_kept`.
- **The factorisation reads them on the device.** A covering pattern turns the union's places into the places of their nine entries in its values once per set of blocks (kept on the device, `SparseCholesky::outside_places`), and each gather scatters the kept values there (`scatter_outside`) after the pattern's own: no value outside the fixed pattern is copied up at a gather.
- **The product with a vector adds them on the device** (`outside_product`), each block's product formed column by column and added to its row's sum after the pattern's, as `BlockMatrix::multiply` adds them. Anything that adds to a block outside the pattern on the host first takes the kept blocks back into the host's map (`take_outside`), the same sums.
- `KENOMA_CUDA_OUTSIDE=host` keeps GPU4's path. The CPU path is untouched (section 6).

### 1.3 Equivalence

- **The setup and 12 steps on the GPU write the base GPU path's 28 state files byte for byte** (the base's binary against this lane's, with the covering candidates off so that the patterns are the base's): the kept blocks, their merge with the host's, their scatter into the factorisation's values and their products are the host's values bit for bit.
- `crates/biomech/tests/tissue_cuda_outside.rs` (new): two bodies, one with tied nodes, held apart against planes of each other's triangles, assembled on the GPU (4,504 blocks between the bodies kept there): the product with a vector, the products after shifting the diagonal, and the factorisation's solution equal the host's with the same matrix copied back, bit for bit.

### 1.4 Bytes and time

The setup and 12 steps, GPU, base binary against this lane's (candidates off, the same path), the 12 steps' phase per Newton iteration:

| | Base (GPU4's path) | Blocks kept on the device |
|---|---|---|
| Copied up per iteration | 24.9 MB | 24.3 MB |
| Copied back per iteration | 18.7 MB | 14.6 MB |
| Values outside the fixed pattern copied up for gathers | 328 thousand an iteration | 0 |
| Gathers' host time | 2.3 ms | 0.5 ms |
| Spreading the host's outside blocks and adding the contact's | 15.1 ms | 12.5 ms |
| Contact blocks (kernel, merge or copy) | 4.3 ms | 5.5 ms |
| Iteration (load 9–13 against 12–19) | 386 ms | 387 ms |

**Reading.** The blocks' round trip is gone (about 4 MB back an iteration and 2.6 MB of gather values up), and the host's work on them fell by about 3.5 ms an iteration, under 1 % of an iteration: the copies were never the cost, as GPU3 found for the matrix. What still comes back (12–15 MB an iteration) is what each evaluation returns for the host's remaining laws: each brick's volume ratios and fibre stretches and the Prony bricks' energies and forces, at every line-search trial.

## 2. One covering pattern a step (task 2)

### 2.1 Why the patterns were remade

A covering pattern (GPU1) is laid out from the blocks a matrix has outside the fixed pattern; a matrix with a block it lacks needs a new layout and analysis. Contact presses new points every few iterations, so on the base the setup and 12 steps laid out 318 patterns and analysed 524 on the device, about 9 a time step in the 12 steps. Of the 318, 78 began without a pattern to lend, about one a carried search: the bound nodes' predictor (`economy::bound_predictor`, the default since SOLVE1) analyses afresh each time (judgement from the counts).

### 2.2 What was built

- **Candidates from the device contact.** The obstacle and plane kernels also flag each item that would press were its gap `KENOMA_CUDA_COVER` smaller (default 1 mm; `off` restores GPU4's patterns). At a system's first stiffness the host lists the blocks outside the reduced pattern every flagged item and every tether would make (`HostContacts::candidate_keys`, the plan's own lists), adds the places the stiffness fills, and every matrix the system assembles carries them (`BlockMatrix::set_cover`); a new covering pattern lays them out with the matrix's own.
- **Patterns shared between solvers.** A pattern made for the same held coordinates by another solver serves when it covers the matrix, with no analysis (`gpu::shared`, the newest four kept; `KENOMA_CUDA_SHARE=off` restores per-search patterns): the predictor's solver finds its group's search's pattern, and a step's later searches the earlier ones'.
- Counters: layouts made with candidates, their outside blocks, the factor's entries, patterns served by another solver.

### 2.3 Measured on the setup and 12 steps (GPU)

| | Base patterns | Candidates (1 mm) | **Candidates and sharing (default)** |
|---|---|---|---|
| Layouts (whole run) | 318 | 146 | **103** |
| Analyses on the device | 524 | 240 | **189** |
| Of the 12 steps: layouts, a step | 126, 10.5 | 44, 3.7 | **25, 2.1** |
| Patterns served by another solver | | | 45 |
| Factor entries per pattern | 3.17 M | 3.36 M (+6 %) | 3.26 M (+3 %) |
| Factorisation on the device, each | 16.6 ms | 18.8 ms | 14.9 ms |
| 12 steps, per iteration: layouts + analyses + factorisations | 49.8 ms | 51.8 ms | **38.2 ms** |
| 12 steps: iterations, ms each (load) | 1,199, 409 (19–20) | 917, 353 (13–19) | 851, 365 (9–11) |

The three runs take different paths (a pattern with more explicit zeros changes the factor's rounding), so the iteration counts are the paths', not the patterns'. **Reading:** the candidates alone cut the analyses by half but grew the factor (+6 % entries) about as much as they saved; with sharing the step's searches and the predictor use one pattern, **about two layouts a time step**, and the linear algebra's share of a step's iteration fell from about 50 to 38 ms (about 3 % of an iteration). The brief's "once a step" is reached to within a factor of two; the rest are steps whose contact moves beyond 1 mm of where it was **(judgement: a larger margin would grow the factor more than it saves)**.

### 2.4 Answers and defaults

The three GPU runs end the 12 steps at:

| | Elbow angle | Joint moment |
|---|---|---|
| CPU | 18.913908° | 4.037928 N·m |
| GPU, base patterns | 18.913680° | 4.025203 N·m |
| GPU, candidates | 18.913045° | 4.028725 N·m |
| GPU, candidates and sharing | 18.915091° | 4.019663 N·m |

Each GPU run differs from the CPU by the back end's rounding, as GPU1–GPU4 found; the options' paths are as far from the base GPU path as that is from the CPU's, within a factor of six. A partial default curl with both options (stopped at the owner's change of plan, section 5.3) reached t = 0.465 s with every contact check inside its limit: at most 0.40 mm into bone, 0.63 mm between kept pairs, against 1 mm each. That is not the whole-curl comparison with the CPU's spread that a path change is judged by ([When two runs disagree](../../../../book/src/solving/two-runs.md)). **Both options are therefore off by default** (`KENOMA_CUDA_COVER=on`, `KENOMA_CUDA_SHARE=on`), at the lead's ruling. Taking them on is a whole GPU curl against the CPU's default and perturbed curls.

## 3. A looser force tolerance, measured (task 3)

**Not run.** The owner moved the hand-back forward: the machine goes offline, and the next target is already known (section 5). The five curls the measurement needs are left for a later round, with their commands (`target/gpu5/scripts/queue-curls.sh` in this worktree; `tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=ledger` plus the item, `TISSUE_VERBOSE=1`, one at a time, each capped):

| Run | Back end | `TISSUE_PATH` items | What it is for |
|---|---|---|---|
| CPU default | `KENOMA_SOLVER=cpu` | `ledger` | the reference on this base (the committed recording is the old default's) |
| CPU perturbed | cpu | `ledger,lm=100.001` | the CPU's own run-to-run spread |
| CPU at 0.1 N | cpu | `ledger,force-tolerance=0.1` | the looser tolerance on the reference back end |
| GPU at 0.1 N | `KENOMA_SOLVER=cuda` | `ledger,force-tolerance=0.1` | the same on the GPU |
| GPU default | cuda | `ledger` | the GPU's place in the spread |

Then the curl's own checks (claim, contacts, work balance, ledger) and the checks that read the recording, each recording put in the committed one's place: `passive_range`, `bone_strain` `the_recorded_tissue_curl` and `the_budget_rides_in_the_recordings_header`, `nerves` `the_nerves_on_the_committed_motions` and `the_bed_moves_with_the_tissue_on_the_recorded_curl` (`target/gpu5/scripts/verdicts.sh`). The default stays 10 mN; SOLVE1's expectation was at most the 7 % of iterations below 0.1 N plus part of those between 0.1 and 1 N (37 % of iterations start below 1 N).

## 4. The stall at t = 0.70 s (task 4)

- **Not a solver fault: the machine was asleep.** The owner confirmed that the computer was put to sleep deliberately; the journal shows suspends from 10:22:34 to 10:47:24 on 2026-12-02 and from 15:56:02 on 2026-12-02 to 10:51:29 on 2026-12-03. OM11's 19-hour CPU "stall" lies in the second; this lane's own run that seemed to hang at its first balance (shared patterns on, candidates off) began four seconds before it, and the same setting ran to the end at the next attempt (section 2.3).
- **SOLVE1's 86 minutes on the GPU (old default, t = 0.70 s):** SOLVE1's report was committed at 12:51 on 2026-12-02 and its last curls ran that morning, so its window holds the 25-minute suspend at 10:22–10:47; the run's start was not logged, and 86 minutes is longer than 25, so the overlap is likely but not proven. A CUDA context does not survive a suspend reliably (the process resumes with its device lost or stalled), which would also explain "one host thread busy, the GPU at 15 %" **(judgement)**. Left as an open item.
- **Reproduction stopped.** The old default's GPU curl under `gdb` (as `gdb`'s child, since `ptrace_scope` is 1) with a watchdog on its step log reached t = 0.35 s without a slow step before the coordinator withdrew the task; it was stopped by its recorded PID. No per-step budget was added to the solver: a wall-time cap would trip on a suspend (the coordinator's ruling).
- **What a stall costs if one happens (for the record):** a step that no search can balance is retried at three levels, each bounded: the carried halves and quarters (`max_halvings` 4, up to 31 searches of up to 400 iterations), the contact updates (up to 10 solves) and the elbow's halved parts (`max_halvings` 3, up to 15 parts). Their product reaches about 10⁵–10⁶ iterations, hours of a machine; not changed here.

## 5. Speed against the 10× (task 5)

### 5.1 Counts and times per Newton iteration (the 12 steps, 45 W)

The setup and 12 steps (`solver_cost.rs`, `TISSUE_PATH=near`); the 12 steps' phase, per Newton iteration, each back end's own path:

| | CPU (base) | GPU base (GPU4's path) | **GPU, this lane's default** | GPU, both options |
|---|---|---|---|---|
| Iterations, ms each (load) | 1,110, **587** (9–12) | 1,199, **386** (10–13) | 1,199, 387–409 (13–20) | 851, 365 (9–11) |
| Assembly, each | 213 ms | 160 ms | 172–187 ms | 166 ms |
| Line-search trial, each | 36.5 ms | 17.3 ms | 16.4–17.4 ms | 15.8 ms |
| Factorisations, an iteration | 81 ms (2.19 of 37 ms) | 40 ms (2.19 of 18 ms) | 37–40 ms | 33 ms |
| Analyses + layouts, an iteration | | 14 ms | 11–12 ms | 5.2 ms |
| Host's terms (`SharedInterface` foremost) | | 132 ms | 147–164 ms | 136 ms |
| Device brick and Prony responses | | 80 ms | 77 ms | 68 ms |
| Contact stages (host's share, waits included) | | 22 ms | 21–22 ms | 19 ms |
| Spreading, sorting, contact blocks | | 24 ms | 23–26 ms | 21 ms |
| Copied up / back | | 24.9 / 18.7 MB | 24.3 / 14.6 MB | 22.8 / 12.7 MB |

(The two "this lane's default" columns are the same arithmetic, run at loads 13–20 and 18–20; the base and default paths are byte for byte the same.)

### 5.2 Where the time is

- **The host's terms** (`KENOMA_CUDA_TERM_PROFILE=1`, first balance): `SharedInterface` (the sliding and bonded interfaces between muscles, whose closest points are found at every evaluation) took 25.5 s of the 26.3 s of host terms, 6,777 evaluations, 27.8 million blocks; the sheets 0.6 s, ties, tendon lines and weight under 0.1 s each. This is now **a third of a GPU iteration** (130–165 ms of 365–410), more than everything on the device together.
- **The device's own work** (bricks, Prony laws, assembly, reduction, contact kernels): about 90 ms an iteration.
- **The factorisations:** 33–40 ms an iteration (2.2 of 15–19 ms each, cuDSS).
- **Copies:** a few milliseconds; task 1 removed the largest that was left besides the per-evaluation results of the host's laws.

### 5.3 The default curl, partial, and the GPU's utilisation

The GPU default curl with both options (this lane's binary at `95f5e6f0`, `TISSUE_PATH=ledger`, load 14–48) was stopped at the owner's change of plan after 33 minutes, at t = 0.465 s of the curl (93 of its 340 steps, 3,446 Newton iterations; the first balance 70 s, the turning 131 s). Every contact reading was inside its limit; its claim, work and ledger were not reached. While it ran, `nvidia-smi pmon` showed the process using the GPU's multiprocessors **7–26 %** of the time; the lead saw 1–3 % at another moment. `top` showed the main thread with 14 of the run's 33 minutes of CPU and one Rayon worker with 8, the others 1.3–1.7 each. The device waits for the host.

### 5.4 Against 10×

| | Per iteration | Against the CPU |
|---|---|---|
| CPU (12 steps, this base) | 587 ms | 1× |
| GPU, this lane's default (12 steps) | 386–409 ms | 1.4–1.5× |
| GPU, both options (12 steps) | 365 ms | 1.6× |
| GPU4's curl (its base) | 193 ms against 351 | 1.8× |
| 10× | about 59 ms | |

**(judgement)** Ten times needs an iteration of about 60 ms. The host's terms alone take twice that, and the device's work alone (about 90 ms) is above it. So the 10× needs, in order:

1. `SharedInterface`'s laws and closest points on the device. They are 97 % of the host terms' thread time; the tethered law is already there (GPU4).
2. The host's other serial work: the plan of the pressing items, the spreading and sorting of the host's blocks, the volume and Prony fibre laws still on the host, and the per-evaluation copies those need.
3. Then fewer iterations (SOLVE1's 0.74 is in), and the brick kernels' 70–80 ms.

Nothing in this lane's brief moved more than a few per cent of an iteration.

## 6. Tests and checks

Final code (merged with `feature/accurate-arm-baseline` at `a630a095`, which changed no file), the `measure` profile, cargo `-j 2`; the checks the lead named for the early hand-back.

- **CPU path byte for byte:** the setup and 12 steps on the CPU (`solver_cost.rs`, `SOLVER_DUMP`, `KENOMA_SOLVER=cpu`, the binary built with `cuda`), the base's binary against the final one: **28 of 28 state files byte for byte** (also with the binary of `85cf2f8d`).
- **GPU path with this lane's default:** the setup and 12 steps write the base GPU path's 28 state files byte for byte (the binaries of `88bbbd61` and `85cf2f8d` with the candidates off, the final default).
- **CUDA tests** (with the device): `biomech_cuda` (`--features cuda`: 1 + 6 passed); `biomech` `tests/tissue_cuda_bricks.rs` 5, `tests/tissue_cuda_contact.rs` 2, `tests/tissue_cuda_outside.rs` 1 (new), and the `direct::` and `sparse::` unit tests 10, all passed.
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without features, clean; `biomech`, `biomech_cuda`, `biomech_arm` with `biomech/parallel,biomech/cuda,biomech_cuda/cuda`, clean. `cargo check -p biomech --target wasm32-unknown-unknown`: clean. rustfmt on the lane's files.
- `python3 tools/book/sources.py check`: 2,677 sources ok. `arm_builder --check` passes; `./book/build.sh` built (its warning the base's: the search index's size).
- **Not run:** the workspace tests, with or without `cuda` (no time before the hand-back; no measured test reads this lane's code on the CPU path, which is byte for byte unchanged); `labcheck` (no laboratory touched); the five curls of section 3; the whole GPU curl (stopped at t = 0.465 s, section 5.3).

## 7. For the owner

- **Finding: the next target is the host's serial work, `SharedInterface` first.** It is a third of every GPU iteration on this base. While it runs, the GPU is busy a quarter of the time at most.
- **Not run, for a later round:** the five curls of section 3 (the looser-tolerance pair and the CPU's spread on this base), and the whole-curl check that would let the two covering options (section 2.4) be switched on.
- **Open:** whether SOLVE1's 86-minute GPU stall was the 10:22–10:47 suspend, likely but not proven. Separately, a CUDA process is not expected to survive a suspend; a long GPU run should be restarted after one.
- No genuine owner question from this lane.

## Sources

No new source. Cited: `cudss-1.0`, `cudarc-0.19`, `nvrtc-13.2` (registered); rounds GPU1–GPU4, SOLVE1 and P20's reports.
