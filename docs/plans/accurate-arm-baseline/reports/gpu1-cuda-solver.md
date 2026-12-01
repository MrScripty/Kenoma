# GPU1: a CUDA back end for the tissue solver

Lane GPU1, 2026-11-30, on branch `worktree-agent-a40fcc7445c712b0d` from `feature/accurate-arm-baseline` at `8260f8f1` (merged again at `7b39dec5` and before hand-back). The owner's request: a CUDA physics solver that gives the CPU's results or better, an order of magnitude faster, selectable in the GUI and API-compatible with the simulator, optimised for the local Blackwell GPU. This report is the design, the licences, the equivalence and speed measurements, and what is left.

**Labels.** *Measured* numbers come from this lane's runs (logs and recordings in the worktree's `target/gpu1/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's 45 W CPU limit (set 2026-11-28, unchanged); NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), driver 595.84 (CUDA 13.2). Every tissue run used `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile. The machine was shared with other lanes throughout (load average 12–27 on 24 threads), so **wall times vary by about ±10 % between identical runs** (three bit-identical CPU runs of the setup and 12 steps took 595, 617 and 680 s). Costs are compared by counts and by the time inside each phase; whole-run wall times are given with the load.

## Summary

- **Built:** an optional CUDA back end for the tissue solver. `biomech::tissue::backend` (`SolverBackend::{Cpu, Cuda}`, `KENOMA_SOLVER`, `select`) chooses where `DirectSolver` factorises; the new crate `biomech_cuda` (feature `cuda`, off by default) does it on the GPU with NVIDIA cuDSS in double precision, with the same positive-definiteness test the search's shifts rely on. The desktop's header has a Solver choice (GPU disabled with its reason when it cannot run). `tools/cuda/install.sh` installs the pinned CUDA 13.2 libraries into `.tools/` without sudo; nothing proprietary is in git; the build needs no toolkit.
- **CPU unchanged:** with the feature off, and with it on and the CPU selected, the setup and 12 steps write the base's 28 state files byte for byte (and 10 of 10 after the final merge).
- **Equivalence:** a solve agrees with the CPU's to 1–3 × 10⁻¹³. The default curl on the GPU **meets the claim and its contact checks** (end 0.15° off, stray 1.63°, contact 0.49 / 0.90 / 0.81 mm), its work balance (+0.0001 J unaccounted) and energy ledger (residual 0.020 J against the CPU's 0.185 J). It differs from the CPU run by up to 0.43°, 0.46 N·m, 21.6 N and 0.043 activation, and at the end of the hold by +0.007° and −0.052 N·m: the size of the CPU's own difference under a 10⁻⁵ change of the shift (0.37°, 0.85 N·m, 27.5 N, 0.060; end −0.055°, −0.024 N·m). P20's band is of an older model and fails the CPU run itself; a band of two CPU runs cannot be calibrated, and under it the GPU run and the CPU's perturbed run fail symmetrically. The CPU default itself fails the kept-pair check (1.30 mm) on this base; its perturbed run passes (0.83 mm).
- **Tests:** with the GPU selected (default threshold) the workspace gives the same 1,528 passes and 66 base failures as the CPU. With every tiny system forced onto the GPU, three more fail: two near-singular bodies whose searches must reach 2 × 10⁻¹¹ N stall near 10⁻⁸ N, and one test pins the CPU's own step counts.
- **Speed: the 10× target is not met.** The factorisation is faster on the GPU (a positive definite curl matrix alone: 11–13 ms against 120–150 ms; in the searches, failed tries and copies included: 18–24 ms against 48–81 ms on average; 64-bit measured at 1/61 of the 32-bit rate, and a single-precision factor gains only 1.3× with refinement to pay), so a Newton iteration takes about 260 ms against 460 ms at the same load (1.8×, one balance). On the default curl, under twice the CPU run's machine load, the steps took 8,616 s against 8,929 s (1.04×; about 1.17× at equal load, estimated). The tissue's physics (assembly of 120 energy terms and the line search, about two thirds of the CPU's time) still runs on the CPU in both back ends; section 3.3 lists what an order of magnitude needs.

## 1. What was built

### 1.1 The seam

The simulator's linear solves all go through one type, `biomech::tissue::direct::DirectSolver` (an analysis of a stiffness pattern, then numeric factorisations and solves). The back end is chosen there, so every caller — the Newton searches of `CoupledTissue`, `TissueElbow`, the ligament solids, the economy predictor, `direct::solve` — gets it without change.

| Item | Where | What |
|---|---|---|
| `SolverBackend::{Cpu, Cuda}`, `select`, `selected`, `available`, `cuda_status`, `cuda_work` | `crates/biomech/src/tissue/backend.rs` (new) | The process-wide choice. It starts from `KENOMA_SOLVER` (`cpu`, the default, or `cuda`); `select` changes it (the GUI). Asking for CUDA where it cannot run prints the reason once and stays on the CPU. Systems under `KENOMA_CUDA_MIN_UNKNOWNS` free coordinates (default 4,000, judgement: below it the GPU's fixed cost per call exceeds the CPU's whole work) stay on the CPU. |
| GPU dispatch | `direct.rs` (cfg `cuda`), `direct/gpu.rs` (new) | When CUDA is selected at an analysis, the pattern is analysed on the GPU and every factorisation and solve of it runs there; `Factor` gains a GPU variant. The CPU code path is not changed (section 2.1). |
| The order a search lends | `newton.rs` `Direct::analyse` (8 lines) | Passes the analysis being replaced to the new one (`DirectSolver::analyse_after`); the CPU ignores it. |
| `biomech_cuda` | `crates/biomech_cuda/` (new crate) | The GPU code, knowing nothing of the tissue: `device()`, `SparseCholesky` (analyse, factorise, `Factor::solve`), the cuDSS foreign functions (`src/gpu/ffi.rs`, the crate's only unsafe code). Without its `cuda` feature it is a stub whose every entry point returns `CudaError::NotBuilt`. |
| Features | `biomech/cuda`, `kenoma_desktop/cuda` (both off by default) | `biomech/cuda` enables `biomech_cuda/cuda`. The workspace, CI (`book.yml`), the WebAssembly build and `cargo test` without the feature build exactly as before. |
| GUI | `crates/kenoma_desktop/src/solver_choice.rs` (new), `workbench.rs` header | A "Solver" choice beside the theme: "CPU (faer)" and "GPU (CUDA, cuDSS)", the second disabled with the reason on hover when it cannot run. |
| Install | `tools/cuda/install.sh`, `tools/cuda/requirements-13.2.txt` | NVRTC, the CUDA runtime, cuBLAS and cuDSS for CUDA 13.2 from NVIDIA's PyPI wheels, each checked against its pinned SHA-256 (`uv pip --require-hashes`), into `<main checkout>/.tools/cuda-13.2/` (0.8 GB). No sudo, no driver change, no toolkit needed to build. |
| Tests on the GPU | `tools/cuda/test.sh` | The workspace's tests with `KENOMA_SOLVER=cuda KENOMA_CUDA_MIN_UNKNOWNS=0` (every system on the GPU, however small). |
| Measurements | `biomech_cuda/examples/cholesky_bench.rs`, `throughput.rs`; the work line of `solver_cost` and `tissue_lift` | CPU against GPU on saved curl matrices; the device's 32- and 64-bit rates; the GPU's host and device work per run. |

### 1.2 What runs on the GPU, and why only that

The phases of a Newton iteration were measured first (temporary timers, removed; the CPU's first balance of the curl, 625 iterations, 8 threads, load about 15):

| Phase, per Newton iteration | CPU back end (ms) | Share | GPU back end (ms) |
|---|---|---|---|
| Assembly of the stiffness and forces, about 1 an iteration: | 165–170 | 36 % | 129 |
| — the bricks (8 threads) | 39 | | same code |
| — contact between bodies (83 terms, one thread) | 45 | | same code |
| — the Prony matrix's viscoelastic term (one thread; finite-difference stiffness) | 30 | | same code |
| — reduction to the unknowns of the tied nodes (`Eᵀ K E`) | 40 | | same code |
| — contact with bones (27 terms), ties, weight, sheets, slides, pattern copy | 12 | | same code |
| Line-search trials, 1.9 an iteration, about 25 ms each (forces only: bricks 11, contacts 8, Prony 4, other 2) | 50 | 11 % | 38 |
| Factorisations, 2 an iteration (half fail: the shift's first try) | 160 | 34 % | 36 (device, with copies) |
| Analyses of new patterns (0.35 an iteration on the CPU, 0.14 on the GPU) | 17 | 4 % | 17 (host layouts 9, device 8) |
| Lower triangle / gather of the values, 2 an iteration | 15 | 3 % | 4 |
| Solves | 5 | 1 % | 1.4 |
| The rest (shift copies, residuals, the search's records) | 40 | 9 % | 35 |
| **Whole iteration** | **≈ 460** (296.6 s / 625) | | **≈ 260** (152.2 s / 586; load 12–13) |

The CPU column is the instrumented first balance (load about 15); the GPU column is the same balance on the GPU back end with its final code (`first-cuda4.log`), whose work line gives the device's share. The factorisation was the largest single phase and the one that is pure linear algebra; it went to the GPU. **Everything else in the table is the tissue's physics** — 120 energy terms of a dozen kinds (bricks with anisotropic, rate-dependent fibre laws and per-aggregate volume laws; mesh and signed-distance contact; Prony viscoelasticity with a finite-difference stiffness; ties, sheets, interfaces) — written for the CPU and shared by both back ends. Moving it is the work section 5 describes; it was not attempted in this lane (judgement: weeks of porting, each law to be re-verified bit-level against its CPU form, against at most a 2× gain while the linear algebra was the larger and the safer target).

### 1.3 The factorisation on the GPU

- **cuDSS 1.0, sparse Cholesky, double precision** (`CUDSS_MTYPE_SPD`, upper view of the CPU's lower triangle, 32-bit indices, deterministic mode). It reports a matrix that is not positive definite: `CUDSS_DATA_INFO` is the order of the first leading minor that is not positive. **Found and fixed during the lane:** the indicator stays set after a failure until it is reset, so without a reset every factorisation after the first failure reported failure (the search then took only positive steps). It is now reset before each factorisation; `tests/cholesky.rs` checks a failure followed by a success.
- **Why a direct solver, not a Krylov solve.** The search's Levenberg–Marquardt shift needs a yes/no on positive definiteness at every try (half the factorisations of the curl fail, P19), which a factorisation gives and an iterative solve does not; and P4/R12c found conjugate gradients need thousands of iterations on these systems (bulk modulus tens of thousands of times the shear modulus). The direct solve's accuracy is the CPU's: the residual of a step is 10⁻¹³ relative on both (section 2.2).
- **Kept factors.** The search keeps the last factor that worked while it tries the next (predictor, Newton–CG fallback). Each pattern therefore has slots, each a cuDSS factor; a factorisation goes into a slot no kept factor uses. All slots eliminate in one order (the first slot's, given to the others: 4 ms instead of 80 ms to analyse).
- **Lent orders.** Contact changes the stiffness's pattern every few iterations. cuDSS takes about 80 ms to choose an order (nested dissection) for the curl's 11,844 unknowns and about 4 ms to analyse in a given one, so a new pattern of a search borrows the last pattern's order while the factor it gives has at most 1.2 times the entries it had where the order was chosen.
- **Covering patterns.** A new pattern is analysed with the blocks outside the fixed pattern that it has and those the last one had (while that at most doubles them), and then serves every later matrix it covers, the missing entries as explicit zeros. On the curl's first balance this halves the analyses (173 → 83). Values are gathered straight from the block matrix into the pattern's order (in parallel; the extra blocks by a walk along two ordered lists): 2.1 ms against 7.5 ms for the CPU's lower triangle.
- **Precision (measured, not assumed).** The device's fused multiply-add rate: **46 TFLOP/s in 32 bits, 0.75 TFLOP/s in 64 bits (1/61)** (`examples/throughput.rs`). A single-precision cuDSS factor of saved curl matrices takes 8.5–9.8 ms against 11.3–12.6 ms in double, agreed on positive definiteness in all six matrices tried, and needed 3–5 steps of refinement in double (each a solve and a product) to reach the double factor's residual (2 × 10⁻⁵ → 5 × 10⁻¹³): no gain, and the shift's yes/no would rest on 32-bit pivots. **The back end factorises in double precision**, as the CPU.
- **Blackwell.** The work runs in NVIDIA's cuDSS (the CUDA 13 build, which runs natively on compute capability 12.0); no kernel of this lane's own is in the solver's path, so no Blackwell-specific instruction was written. The measured 64-bit rate (1/61 of 32-bit) is the consumer part's limit for double precision, but at this size the factorisation is not limited by it: the single-precision factor, with 61 times the arithmetic rate, is only 1.3 times faster (above), so the 11–13 ms of a 12,000-unknown factor with 3.3 M entries is mostly the cost of the factorisation's many small steps, not of its arithmetic **(judgement from the two timings)**.

### 1.4 Licences

| Component | Licence | How used |
|---|---|---|
| `cudarc` 0.19.10 | MIT OR Apache-2.0 | Rust dependency of `biomech_cuda` (feature `cuda`): the driver API, loaded at run time |
| `libloading` 0.8.9 | ISC | Rust dependency (feature `cuda`): loads cuDSS by path |
| NVIDIA cuDSS 1.0.0.35 | NVIDIA Software License Agreement (proprietary; `cudss-licence`) | Loaded at run time from `.tools/` (git-ignored); never in git |
| NVIDIA CUDA runtime 13.2.75, cuBLAS 13.4.0.1, NVRTC 13.2.78 | CUDA Toolkit EULA (proprietary) | cuDSS's dependencies, loaded at run time from `.tools/`; never in git |
| NVIDIA driver 595.84 (`libcuda.so`) | NVIDIA driver licence | The system's; loaded at run time |
| `faer` 0.24 | MIT | Unchanged: the CPU back end |

No GPL or share-alike component. The workspace stays Apache-2.0; the proprietary libraries are run-time dependencies the user installs (`tools/cuda/install.sh`), as the cuDSS licence permits.

## 2. Equivalence

### 2.1 The CPU path is unchanged, bit for bit

`solver_cost.rs` `measure_the_curl_setup_and_its_first_steps` (the first balance, the turning to 20°, 12 steps; `SOLVER_DUMP`, every node to all digits), `TISSUE_PATH=near`, against the base binary (`8260f8f1`, built apart from the source archive):

| Build | Files equal to the base's, byte for byte | Step 12 |
|---|---|---|
| this branch, no `cuda` feature | **28 of 28** | 18.956370°, 3.950783 N·m |
| this branch with `cuda`, `KENOMA_SOLVER=cpu` | **28 of 28** | 18.956370°, 3.950783 N·m |
| this branch with `cuda`, `KENOMA_SOLVER=cuda` | 0 of 28 (expected: section 2.2) | 18.952840°, 4.053843 N·m |

The first merge of the feature branch (`7b39dec5`) changed no Rust code. The last (`1bc71721`) brought tissue round 22's skin and layer code; the check was repeated on it (the setup, turning and 3 steps, the feature branch's own binary against this branch's with the CPU selected): **10 of 10 files byte for byte**. The GPU row above is from the lane's first GPU code (exact patterns, before section 1.3's covering patterns).

### 2.2 One linear solve

On matrices saved from the curl's first balance (11,844 unknowns, about 990,000 stored entries, `examples/cholesky_bench.rs`): the GPU's solution differs from the CPU's by 1.0–3.1 × 10⁻¹³ relative, and both leave residuals of 1.6–6.7 × 10⁻¹³ relative to the right-hand side; the two agree on positive definiteness for every matrix tried (four positive definite, two not, one negated). The GPU's factorisation repeats bit for bit, in one process and across processes (deterministic mode).

### 2.3 The default curl on each back end

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`, one binary (with `cuda`), `KENOMA_SOLVER=cpu` then `cuda`, recorded to `target/gpu1/curl-{cpu,cuda}.kenrun`. The base is this lane's (`8260f8f1` + docs-only merges).

**The committed recording is stale on this base.** The CPU run does not reproduce `models/arm/recordings/elbow-curl.kenrun` (S1's run of 2026-11-30): it differs by up to 0.32°, 0.40 N·m and 29.8 N. Between S1's recording and this base the hand rounds H2o–H2q, LG1's elbow ligament and the stage-3 bones changed `models/arm/` and `crates/biomech_arm` (25 files). The CPU run below is therefore the reference, not the recording.

| | CPU (reference) | GPU | GPU − CPU |
|---|---|---|---|
| Claim (motion) | **MET**: peak 110.5°, end 0.26° off 110° | **MET**: peak 110.2°, end 0.15° off | |
| Stray: lead-in; from the move's start | 1.59°; 1.90° | 1.60°; 1.63° | |
| Contact: into bone; between kept pairs; surfaces' overlap (limit 1 mm each) | 0.52; **1.30**; 0.49 mm — **the test fails** (kept pair over 1 mm) | 0.49; 0.90; 0.81 mm — the test passes | |
| Work: tissue on the skeleton; line muscles; joint damping; skeleton gained (unaccounted) | 10.213; 0.932; 0.707; 10.439 J (+0.0001) | 10.195; 0.931; 0.701; 10.426 J (+0.0001) | −0.018 J on the skeleton |
| Fibres delivered; passive and contact gained; fibres − (work + stored) | 14.341; 2.709; +1.419 J | 14.144; 2.547; +1.402 J | −0.197 J (1.4 %) |
| Energy ledger: muscles in; bones (bound); elastic change; numerical loss; **residual** | +14.308; −10.219; +2.330; +2.196 J; **−0.185 J** | +14.122; −10.187; +2.290; +1.717 J; **−0.020 J** | |
| Largest difference over the 35 frames: angle; joint moment; pull; activation; surface | | | 0.431°; 0.455 N·m; 21.6 N; 0.043; 20.0 mm |
| End of the hold (mean from 1.5 s): angle; joint moment | | | **+0.007°; −0.052 N·m** |

Frame by frame (GPU − CPU; `tools/research/gpu1/compare_curls.py`):

| t (s) | 0.25 | 0.50 | 0.75 | 1.00 | 1.25 | 1.50 | 1.70 |
|---|---|---|---|---|---|---|---|
| angle (°) | −0.002 | −0.126 | −0.195 | +0.032 | +0.431 | −0.098 | −0.103 |
| joint moment (N·m) | +0.071 | +0.372 | +0.237 | −0.155 | −0.455 | +0.045 | +0.146 |
| largest pull difference (N), body | 5.6 BA | 12.4 BA | 8.6 BA | 7.5 TLat | 10.4 BA | 11.7 TLat | 11.8 TLat |
| largest activation difference | 0.004 | 0.017 | 0.026 | 0.007 | 0.033 | 0.002 | 0.004 |

**Against the CPU's own reproducibility.**

- P20's band (`local/p20-records/band-new.json`, four default runs of `af85a62f`) is of an older model: it fails the CPU reference itself (334 frame-quantities outside at the largest margin, end moment +0.33 N·m off), the committed recording (315) and the GPU run (300) alike. It cannot judge this base. What P20 measured of the default's spread under a 10⁻⁵ or 10⁻⁶ change of one solver constant is the scale: **up to 0.57°, 1.1 N·m, 38 N and 0.060 activation**, and an end within 0.024° and 0.139 N·m. The GPU run's differences from the CPU (0.43°, 0.46 N·m, 21.6 N, 0.043) are inside that scale, and its end (+0.007°, −0.052 N·m) inside that end tolerance.
- **Like for like on this base: a second CPU run with the shift changed by 10⁻⁵** (`lm=100.001`, physically nothing; P20's perturbation). It differs from the CPU default by **0.37°, 0.85 N·m, 27.5 N, 0.060 activation and 30 mm of surface**, its end of the hold by −0.055° and −0.024 N·m. It meets the claim (end 0.20° off, stray 1.70°) **and its contact check** (0.40 / 0.83 / 0.39 mm): the CPU's own kept-pair depth is 0.83 mm in one run and 1.30 mm in the other. It took 16,522 iterations against the default's 20,941 (P20's spread of about a fifth). The GPU run's differences from the CPU default (0.43°, 0.46 N·m, 21.6 N, 0.043, 20 mm) are of the same size: larger in angle by 0.06°, smaller in moment, pull, activation and surface.

  | Largest difference from the CPU default | angle | joint moment | pull | activation | surface | end of the hold: angle; moment |
  |---|---|---|---|---|---|---|
  | CPU, `lm=100.001` | 0.370° | 0.847 N·m | 27.5 N | 0.060 | 30.1 mm | −0.055°; −0.024 N·m |
  | **GPU** | 0.431° | 0.455 N·m | 21.6 N | 0.043 | 20.0 mm | +0.007°; −0.052 N·m |

- **`curl_band.py` on these runs.** A band of the two CPU runs (`derive`) cannot be calibrated: leave-one-out needs at least three runs (with two, each run alone has no width, and 242 frame-quantities fall outside at every margin), so the margin stays at P20's largest, 6, and the end tolerance is twice the two runs' half-difference (0.055°, 0.024 N·m). Against it the GPU run has 4 frame-quantities outside (biceps pulls at 0.70–0.75 s and 1.30–1.55 s, by 0.02–2.0 N) and its end moment (−0.052 N·m) outside the 0.024 N·m tolerance, its end angle inside: **FAIL as the criterion stands.** The test is symmetric: a band of the CPU default and the GPU run fails the CPU's own perturbed run too (2 frame-quantities outside, its end angle −0.055° outside). **(judgement)** With two runs the criterion cannot tell a solver change from the default's own spread; on every measure available the GPU run is as far from the CPU default as a 10⁻⁵ change of one constant is, and no farther. A calibrated band (6–8 default runs on one base, P20's item 1) is needed before either verdict is final.

**Reading (judgement).** The GPU's steps agree with the CPU's to rounding (2.2), and the curl amplifies a rounding difference into a different path to balances of the same test, exactly as P19 and P20 found for a 10⁻⁵ change of the shift. The GPU run differs from the CPU run by less than the default's measured spread, meets the claim, and lands within the end tolerance. Its checks are met where the CPU run's are not (1.30 mm against 0.90 mm between kept pairs): the kept-pair margin is thin on this base on both back ends (the CPU's perturbed run reaches 0.83 mm, the default 1.30 mm; tissue round 21 found 0.68–1.00 mm across three CPU runs), so this is not a sign that the GPU is better, and it is not a pass the GPU earns: it is the run-to-run spread of a check sitting at its limit. Its smaller ledger residual (0.02 against 0.19 J) is likewise one run each. **"Better" in the owner's sense (a tighter residual or a smaller band at equal cost) is not shown.**

## 3. Speed

**The 10× target is not reached.** Measured on the default curl the GPU back end is **1.0–1.2× faster**, and on a single balance at the same load about 1.7× per iteration. The reason is in section 1.2's table: the factorisation that moved was a third of the CPU's time; the tissue's physics, two thirds, did not move.

### 3.1 The default curl

| | CPU | GPU |
|---|---|---|
| Whole run (wall); the 340 steps | 9,394 s; 8,929 s (26.3 s a step) | 9,077 s; 8,616 s (25.3 s a step) |
| Load average during the run (24 threads) | 6–20 | 13–36 |
| First balance; turning to 20° | 231 s; 230 s | 202 s; 253 s |
| Steps: searches; iterations; assemblies; line-search trials | 1,472; 20,941; 22,425; 49,441 | 1,328; 19,942; 21,270; 47,594 |
| Factorisations (failed shifted tries); time in them | 46,819 (25,278); 2,270 s (48.5 ms each) | 45,426 (25,007); 1,299 s (28.6 ms each, with the gather) |
| Analyses of patterns | 6,565 (CPU; time not counted) | 2,610 layouts (179 s on the host) + 4,468 device analyses (268 s) |
| Solves | (in the CPU's other time) | 22,637 in 40 s |
| Assemblies; trials (time) | 3,150 s; 928 s | 3,726 s; 1,173 s |
| Ratio of the steps' wall times | 1 | **1.04** |

The two runs were 2.5 hours each on a shared machine, the GPU's under about twice the load: its assemblies took 175 ms against the CPU's 140 ms although they are the same code, and its line-search trials 25 ms against 19 ms. At equal load (the CPU's per-assembly and per-trial times) the GPU run's steps would have taken about 8,616 − (3,726 − 21,270 × 0.140) − (1,173 − 47,594 × 0.0188) ≈ **7,600 s, 1.17×** the CPU's **(our arithmetic; an estimate, not a measurement)**. The linear algebra the GPU took over cost the CPU about 2,270 s of factorisation plus its analyses and lower triangles (not timed in this run; about 17 and 15 ms an iteration at the first balance, section 1.2, so roughly 650 s), and costs the GPU back end 1,299 + 179 + 268 + 40 ≈ 1,790 s: the curl's patterns change more than the first balance's (2,610 layouts for 1,328 searches, and four in ten device analyses choosing a fresh order), and its device factorisation took 24 ms rather than the 18 ms measured at lower load.

### 3.2 One balance, the same load

The first balance of the curl's setup (`solver_cost.rs`, `SOLVER_STOP=first`, loads 12–15): CPU 296.6 s for 625 iterations (475 ms an iteration); GPU 152.2 s for 586 iterations (260 ms an iteration), **1.8× per iteration**, 1.95× for the balance. The GPU's work line: layouts 83 in 5.2 s, gathers 1,149 in 2.4 s; on the device analyses 154 in 4.7 s, factorisations 1,149 in 21.1 s (18.4 ms), solves 586 in 0.8 s.

### 3.3 Why not 10×, and what would close the gap

At the first balance's costs (section 1.2) an iteration on the GPU back end is about 260 ms: 129 ms assembling the stiffness, 38 ms of line-search trials, 58 ms of linear algebra, 35 ms of the search's own bookkeeping. To reach 10× (about 46 ms an iteration against the CPU's 460) **every** one of these must move or shrink:

1. **The tissue's physics on the GPU** (about 170 ms an iteration now). Assemble the forces and stiffness of the bricks (the eight-node element with its fibre laws: the belly fibre on `persad2021`'s passive curve, its Prony scaling and the rate law over the step; the per-aggregate volume law), the 83 body-to-body contacts, the 27 bone contacts, the Prony viscoelastic term (now a finite-difference stiffness: an analytic one would help both back ends), ties, sheets and interfaces — straight into the device's matrix in the pattern cuDSS holds, so that the matrix never crosses the bus. Each law must be re-verified against its CPU form (energy, force and stiffness to rounding) before it is used. This is the bulk of the work (judgement: weeks), and it is where a GPU's 900 GB/s and many threads help; the 64-bit rate (0.75 TFLOP/s measured) is not the limit for element work of this size.
2. **The reduction to the tied nodes' unknowns** (`Eᵀ K E`, 40 ms on the CPU) as a device product with the fixed map `Extension::reduction` already computes.
3. **The search on the device**: the shifts of the Levenberg–Marquardt tries applied to the matrix there (now each try copies and re-sends the whole matrix), the residuals and the line search's trial evaluations, so that each iteration sends only a handful of numbers back to the host.
4. **Fewer pattern changes**: one analysis covering every contact block a step can need (contact candidates are known before the search) would remove the 450 s of analyses.

Items 2–4 alone would bring the GPU back end to perhaps 2× **(judgement)**; item 1 is what an order of magnitude needs.

## 4. Tests and checks

Merged base `1bc71721` (the feature branch at the hand-back, with tissue round 22's skin and layer code). `measure` profile, `biomech/parallel`.

- **CPU bit check after the merge:** the setup, turning and 3 steps (`SOLVER_DUMP`), the feature branch's own binary against this branch's with `cuda` and `KENOMA_SOLVER=cpu`: **10 of 10 files byte for byte.**
- **Workspace, no `cuda` feature:** **1,528 passed, 66 failed, 141 ignored.** Every failure is in a file this lane does not touch and on the CPU path this lane leaves bit for bit unchanged: the model's measured comparisons and chapter-number tests of the base (`atlas_forearm`, `atlas_shoulder`, `atlas_arm`, `real_elbow*`, `hand_h2*`, `grasp`, `carpus_round4–6`, `flexor_sharing`, `nerves`, `joint_round20`, `biomech_labs` `arm`/`arm_catchup`/`arm_part`/`joints`, `biomech` `tissue_belly` ×2 and `soft_tissue_probe`, `biomech_arm` lib `tissue_fat_pads`), and `kenoma_desktop` `headless::every_lab_renders_as_a_whole_window`, whose `shot.time > 0` fails for the `vein-tube-law` laboratory (vessels lane): it stays at t = 0 after 20 presses of Step (checked lab by lab with `kenoma --screenshot … --window --steps 20`), unrelated to the header's new control.
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`, default size threshold (4,000 unknowns):** **1,528 passed, 66 failed, 141 ignored — the same 66 tests**, so every test gives the same outcome with the GPU selected. At this threshold only the arm's tissue reaches the GPU; the laboratories' and unit tests' small systems stay on the CPU.
- **Workspace with every system on the GPU** (`tools/cuda/test.sh`, `KENOMA_CUDA_MIN_UNKNOWNS=0`): 1,525 passed, 69 failed — the same 66 and **three more, with the GPU selected below its size threshold**:
  - `tissue_dynamics::a_released_block_rings_at_its_lowest_mode_and_the_integrators_damp_it_as_known` and `tissue_thin_bodies::a_strip_thinner_than_its_cubes_is_too_stiff_and_finer_cubes_converge_on_beam_theory`: tiny, extremely ill-conditioned bodies (60 nodes; a strip 0.38 cubes across) whose searches must stop at 2 × 10⁻¹¹ N; on the GPU they stall at 5 × 10⁻⁹ – 1 × 10⁻⁸ N. Two steps of iterative refinement in double precision on the host did not cure it (tried and removed; cuDSS's own refinement is refused in its deterministic mode). **(judgement)** cuDSS's factor of these near-singular matrices, in its own order, is less accurate than faer's; the curl's 10 mN tolerance is nine orders of magnitude looser, and its systems are 200 times larger and better conditioned (section 2.2). Not loosened.
  - `biomech_labs::coupling::past_the_stiffness_limit_the_swing_doubles_and_turns_over_at_every_step` pins the CPU's own Newton step counts per search (expected 25, found 20 on the GPU): a count of one back end's path, which a different rounding changes. Not loosened.
  - The CPU-only bit-for-bit test of `direct.rs` now fixes the CPU back end on its thread (`backend::on_this_thread`) so that it checks what it says whatever `KENOMA_SOLVER` is.
- **The GPU's own tests:** `biomech_cuda` `tests/cholesky.rs` (4: known answers, a matrix that is not positive definite reported and the next one not, a kept factor surviving later factorisations, a given order used and checked) and `biomech` `direct::gpu` (a covering pattern solving two matrices as the CPU does): pass. On a machine without a GPU they print why and pass.
- **Clippy** (`-D warnings`, `--all-targets`): CI's packages and `biomech_cuda`, `kenoma_desktop` without the feature; `biomech`, `biomech_arm`, `kenoma_desktop`, `biomech_cuda` with `biomech/cuda`, `biomech/parallel`, `kenoma_desktop/cuda`: clean. `cargo check -p biomech --target wasm32-unknown-unknown`: clean. rustfmt clean on this lane's files.
- `arm_builder --check` and `--volume --check` pass; `python3 tools/book/sources.py check`: 2,587 sources ok; `./book/build.sh` built; `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. No proofs touched.
- **GUI:** `kenoma --screenshot tissue-wobble --window` with `KENOMA_SOLVER=cuda` shows "Solver: GPU (CUDA, cuDSS)" in the header; with cuDSS made unfindable (`KENOMA_CUDA_LIB=/nonexistent`) it shows "CPU (faer)" and the GPU entry is disabled with the reason on hover (`target/gpu1/shots/`, not committed).

## 5. What is left

1. **The order of magnitude** (section 3.3): the tissue's energy terms assembled on the device into the matrix cuDSS factorises, the reduction to the tied nodes' unknowns and the search's shifts and trials there too. The seam built here (`DirectSolver` choosing its back end, `biomech_cuda` holding the device and cuDSS) is where that work attaches; the next step would be a device-resident matrix in the covering pattern of section 1.3, filled first by the bricks (the most uniform term) with a check of every brick's energy, force and stiffness against the CPU's.
2. **A band for this base.** P20's band is of an older model and fails the CPU itself; the default needs several runs on one base (P20 asked for 6–8) before any path change, the GPU back end included, can be judged by `curl_band.py` rather than by the scale of P20's spread.
3. **The committed recording** (`elbow-curl.kenrun`) is stale on this base (section 2.3); tissue round 22 is re-recording it.
4. **The kept-pair contact check** fails on the CPU on this base (1.30 mm against the 1 mm limit, a run-to-run margin also seen in tissue round 21): for the tissue lane.
5. **Smaller GPU items**: pinned host memory for the copies (about 2 ms of a factorisation's 18–24 ms is the copy of 10 MB from pageable memory); the shift's second try built on the device from the first's matrix; one analysis per step covering every contact candidate.
6. **Not done**: a Krylov solve with a tolerance tied to the Newton tolerance (rejected in section 1.3: the shift needs the yes/no of a factorisation); kernels of this lane's own (none are in the solver's path, so no Blackwell-specific code was written).

## Sources

Registered and used: `cudss-1.0` (new, `reference/sources/solving.toml`: cuDSS 1.0.0.35's headers and measured behaviour), `cudarc-0.19` (read level raised from registry to the parts used, `solver-performance.toml`), `cudss-docs`, `cudss-licence` (R12c), `faer-0.24`, `nocedal-wright-2006` (the shifted Newton step), and P19, P20 and R12c's reports.
