# GPU2: the tissue's assembly on the GPU

Lane GPU2, 2026-11-30, on branch `worktree-agent-a6cc758784f2e6cac`, started from GPU1's branch (`1bc71721`) and merged with `feature/accurate-arm-baseline` at `e319e91a` (GPU1 merged) and again before hand-back. The owner's request (2026-11-30): a CUDA solver that gives the CPU's results or better, an order of magnitude faster, API-compatible with the simulator and selectable in the GUI, optimised for the local Blackwell GPU. GPU1 put the factorisation on the GPU (1.8× an iteration on one balance, 1.04× on the curl); this lane moves the tissue's physics there, as GPU1's section 3.3 asked.

**Labels.** *Measured* numbers come from this lane's runs (logs in the worktree's `target/gpu2/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit (unchanged through the lane); NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), driver 595.84, CUDA 13.2 libraries in `.tools/cuda-13.2`. Every tissue run: `RAYON_NUM_THREADS=8`, `nice -n 10`, `measure` profile. The machine was shared with the other lanes throughout (load average 11–19 on 24 threads during the measurements below); each run's load is given with it.

## Summary

- **Built:** with `KENOMA_SOLVER=cuda`, a tissue system's bricks (the eight-node element with its ground substance, fibres and per-brick or per-aggregate volume law), the Prony laws' bricks, the exact and the positive stiffness, their assembly and the reduction to the tied nodes' unknowns (`Eᵀ K E`) now run on the GPU, in double precision, in this lane's own kernels (compiled at run time by NVRTC 13.2 to machine code for `sm_120`); the search's Levenberg–Marquardt tries shift the matrix kept on the device. The fibre laws, volume laws and the contact terms stay on the host (the fibre laws with the CPU's own code). The API, `KENOMA_SOLVER` and the desktop's Solver choice are unchanged; the feature stays off by default.
- **Equivalence:** one evaluation equals the CPU's to 10⁻¹⁶–10⁻¹⁴ of its largest entry (energy bit for bit); a run repeats bit for bit. The default curl on the GPU meets the claim and every contact check (0.40 / 0.53 / 0.53 mm), its work balance (+0.0001 J) and ledger (residual −0.151 J; CPU −0.128 J). It differs from the CPU default by 0.70°, 0.85 N·m, 43 N, 0.095 activation, against the CPU's own spread on this base (a 10⁻⁵ change of the shift) of 0.83°, 0.95 N·m, 37 N, 0.086: inside in angle, moment and end of hold, slightly over in pull and activation; inside on every measure against the CPU's perturbed run. The CPU default fails its kept-pair check (1.04 mm); its perturbed run and the GPU run pass. The CPU path is unchanged: 28 of 28 state files byte for byte, feature off and on.
- **Found and fixed:** GPU1's covering patterns were recognised by their number of blocks; a second system with as many blocks elsewhere could be factorised in the wrong layout (twice per curl an entry was laid out twice). Fixed and tested. The CPU's `DirectSolver::matches` has the same count-only test (reported; the CPU path is left as the reference).
- **Speed (45 W, CPU contended):** the default curl took **3,940 s against the CPU's 9,902 s (2.5×)**; **212 against 440 ms an iteration (2.1×)**: assembly 72 against 148 ms, trial 7.7 against 19.4 ms, factorisation 17 against 53 ms. On the merged base the setup and 12 steps take 341 against 682 s (2.0× an iteration). **The 10× asked is not reached.** What is left is spread over many pieces (factorisations 36 ms an iteration, covering patterns 14, contact terms on the host 20–27, fibre laws 4–5 an evaluation, transfers and the host's handling of them); none dominates.
- **Next (owner, 2026-12-01):** fewer transfers (about 20 MB each way per iteration now: the reduced matrix down, the triangle up again), the contact terms and fibre laws on the device, one covering pattern per step, a parallel eigendecomposition for the positive stiffness, batch runs (section 5).

## 1. What was built

### 1.1 Where the work goes

The CUDA back end now evaluates a tissue system on the GPU, not only factorises it. The seam is `System::evaluate_with` (`crates/biomech/src/tissue/system.rs`): with the CUDA back end selected and a system of at least 4,000 free coordinates (GPU1's threshold), an evaluation of the energy, forces and exact stiffness goes to `system_device.rs` (new, `cfg(feature = "cuda")`); the CPU path below it is untouched. Everything above the seam (the Newton search, the line search, the near-balance records, the ledger) sees the same `Evaluation` and the same `BlockMatrix` as before.

| Stage | Where | What |
|---|---|---|
| Deformation at every Gauss point | GPU, `brick_points` | `F`, `J`, the isochoric fibre stretch `λ̄`; inverted points flagged |
| Fibre laws | **host**, Rust | each point's `w(λ̄)`, `w′`, `w″` from the brick's own `FibreLaw` (belly, rate, tendon, …), over the step when the body has a fibre history, on the host's threads: the same code as the CPU's, on the same `λ̄` |
| Volume laws | host | each brick's `θ` from the device's `J`; each aggregate's `θ_A`, pressure and curvature exactly as `Solid::add_responses`; two numbers per brick for the device |
| Bricks | GPU, `brick_response` | each brick's energy, 24 forces, `∂θ`, and its 24 × 24 stiffness (ground substance, fibres, `α ∂θ ∂θᵀ + β ∂²θ`), times its fill weight, kept on the device |
| Prony laws of a step | GPU, `prony_response` | the matrix's equilibrium part (including the transversely isotropic part's stiffness by central differences, as the CPU forms it), the Green (or isochoric) branches with their history `H`, and the fibre branches' scaled law (host-evaluated at `λ̄`); added to the same blocks |
| Other terms (contact between bodies and with bone, ties, sheets, interfaces, weight, inertia, Voigt damping) | host | the CPU's own code, in groups of terms side by side (`TERM_GROUPS_PER_THREAD`), each group into forces and blocks of its own, summed in a fixed order |
| Assembly | GPU, `assemble_blocks`, `add_blocks` | every block of the matrix over all nodes as the sum of its brick blocks, the aggregates' `c g gᵀ` pairs, and the terms' blocks inside the pattern |
| Reduction `Eᵀ K E` | GPU, `reduce_blocks` | the CPU's `Reduction`'s parts, in its order, block by block |
| Back to the search | host | the reduced blocks copied into the search's matrix; the terms' blocks outside the pattern (contact, 60–100 thousand of them on the curl) spread over the unknowns in bands as `Reduction::reduce` spreads them; the forces' sum over the bricks in the CPU's order |
| Positive stiffness (the search's fallback) | GPU, `positive_part` | each brick's (and, apart, each Prony brick's) negative eigenvalues set to zero, as `positive_part` does on the CPU; the aggregates' curvature clamped |
| Levenberg–Marquardt tries | GPU, `shift_diagonal` | the unshifted matrix kept on the device once per iteration (`DirectSolver::shift_base`), each try's shift added there and factorised from it (`factorise_shifted`): no copy of the matrix per try |

What stays on the CPU, and why (judgement, each measured): the fibre laws (a dozen laws and their curves, numerical integrals of the active work; 24,000 points take 4 ms on 8 threads, and on the host they are exactly the CPU's); the contact terms (mesh and cube contact with point location and pull-back; about 30 ms of a CPU's assembly, now 15–20 ms on groups side by side); the bricks' own stiffnesses, kept on the CPU path for the positive stiffness, are not kept on the host: the positive stiffness (needed in about one iteration in six on the curl) is evaluated again on the device with each brick's negative curvature removed there (`positive_part`: one thread per brick, Jacobi rotations; about 0.1 s, the slowest kernel), and the path options that read the kept stiffnesses (partial clamping, blends, the diagnosis) have them evaluated on the CPU.

### 1.2 Kernels and the device

- **Compilation.** The kernels (`crates/biomech_cuda/src/gpu/kernels/bricks.cu`, `prony.cu`, 714 lines) are compiled once per process by **NVRTC 13.2** to **machine code for `sm_120`** (a cubin, not PTX) and loaded through cudarc (`gpu/nvrtc.rs`, `gpu/kernels.rs`). NVRTC is loaded by path from beside cuDSS: the system has an older NVRTC (12.0, `/lib/x86_64-linux-gnu/libnvrtc.so`) that cudarc's own loader finds first and that refuses compute capability 12.0 (measured: `invalid value for --gpu-architecture`); the 13.2 library lists 120 among its architectures. No toolkit is needed to build, as before. Source registered: `nvrtc-13.2`.
- **Precision.** Everything is in **double precision**, as on the CPU. The kernels are compiled **without contraction into fused multiply-adds** (`--fmad=false`) and form every sum in the CPU's order (nalgebra's 3 × 3 determinant and inverse, its column-by-column squared norm, the corners' and Gauss points' order), so the device's values agree with the CPU's to the last digit or two (section 2.1). A mixed-precision scheme was not tried: the brick kernels take 2–4 ms of a 150 ms iteration (section 3), so 32-bit arithmetic could save at most about 2 % while putting the stiffness the shift's yes/no rests on at 10⁻⁷ (GPU1 measured the factorisation side of the same question).
- **Layout.** One block of 64 threads per brick, thread `t` owning the 3 × 3 block between corners `t / 8` and `t % 8` (its nine sums in registers); per Gauss point the point's response is formed once in shared memory and the 81 entries of `∂P/∂F` by the block's threads; the assembly and reduction are gathers, one thread per entry of a block, each summing its parts in a fixed order: no atomics, so an evaluation repeats bit for bit (checked, section 2.2).
- **Blackwell.** The kernels are built for compute capability 12.0 and run as its native code. No Blackwell-specific instruction is used **(judgement)**: the work is 64-bit (no tensor-core path on this part) and latency-bound per brick (about 3,400 bricks of 64 threads); the device's own work per iteration (bricks, Prony, assembly, reduction, shift) is now about 15 ms of 150 (section 3), so no instruction-level feature would move the total measurably.

### 1.3 The search's linear algebra

- **Shifts on the device** (item 3 of the brief). Each Levenberg–Marquardt try used to copy the stiffness (3 ms), add the shift, gather the lower triangle (2 ms) and send it to the GPU (8 MB). Now the stiffness is gathered and kept on the device once per iteration and each try adds its shift there and factorises (`SparseCholesky::factorise_shifted`). The shifted values are the host's bit for bit (`size · weight` added to each free coordinate's diagonal entry, as `add_shift` adds it): `tests/cholesky.rs` compares the factors' solutions bit for bit and the verdicts on positive definiteness, and the setup and 12 steps of the curl wrote the same 28 state files byte for byte with and without it (section 2.2). On the CPU back end the tries are made as before.
- **Layouts sorted on several threads.** A covering pattern's layout (GPU1's `Layout::new`) sorted about a million entries on one thread (56 ms); it now sorts them on the host's threads (28 ms; the keys are distinct, so the layout is the same).
- **Fewer analyses** (item 4): **not done.** The curl's stiffness carries 60–100 thousand contact blocks outside its pattern, and a new one appears every four or five iterations, so the search needs a new covering pattern that often (on the 12 steps: 305 layouts and 517 device analyses for 3,519 factorisations). GPU1's covering keeps the last pattern's blocks; a pattern covering every block a step can need would have to be known before the search (the contact candidates of the whole step) and was not built. It is the largest remaining item of the linear algebra (section 5).

### 1.4 Supporting changes outside the new modules

All small and behaviour-free on the CPU path:

- `Solid::identity` (`solid.rs`): a number unique to a solid as it is now, renewed by each of its five mutators, so that the GPU's copy of the bricks (5 MB of reference geometry) is made once and shared by every system of the same bodies (a step's searches build a new `System` each; before, each paid about 120 ms to build and upload it).
- `EnergyTerm::viscoelastic` (`system.rs`, default `None`; `prony.rs` returns itself): how the device recognises the Prony term.
- Accessors: `Extension::targets`, `Extension::spread`, `BlockMatrix::row_pattern`, `BodyStep::parts`, `prony::Scaled` made visible within `tissue`; `Reduction::parts` for a test.
- `newton.rs`: the continuation loop asks the direct solver for a shift base and falls back to the old copy-and-shift when there is none (always on the CPU).
- `direct.rs`, `direct/gpu.rs`: `ShiftBase`, `shift_base`, `factorise_shifted`; the layout's parallel sort.
- `biomech_cuda`: `Bricks` (`gpu/bricks.rs`), the kernels, NVRTC, `ShiftBase` in `cholesky.rs`, `Values::double_mut` in `ffi.rs`; the stub gains the shift's entry points.
- `KENOMA_CUDA_ASSEMBLY=off` keeps the bricks on the CPU and only the factorisation on the GPU (GPU1's back end), for comparisons.

The unsafe code is in the kernel launches (`gpu/bricks.rs`, `gpu/kernels.rs`) and the NVRTC binding (`gpu/nvrtc.rs`), each module with its invariants and a `SAFETY:` proof at each operation; every index the kernels read is checked on the host before the first launch.

## 2. Equivalence

### 2.1 One evaluation, GPU against CPU

`crates/biomech/tests/tissue_cuda_bricks.rs` (new; runs with the `cuda` feature, prints and passes where there is no GPU; asserts that the evaluation was made on the GPU): a round bar on 2.5 mm cubes (6,225 unknowns, 2,342 tied nodes, aggregates, uneven Gauss-point shares, muscle and plain bricks, springs and a link outside the pattern), evaluated with energy, forces and reduced stiffness on each back end.

| Case | energy | forces (largest difference / largest force) | stiffness (largest difference / largest entry) |
|---|---|---|---|
| static fibre law | **0** (bit for bit) | 2.7 × 10⁻¹⁷ | 9.4 × 10⁻¹⁷ |
| rate law over a 5 ms step | **0** | 8.3 × 10⁻¹⁷ | 7.3 × 10⁻¹⁶ |
| + Prony laws, Green branches, transverse ratio 0.6, fibre branches | **0** | 8.0 × 10⁻¹⁷ | 1.5 × 10⁻¹⁵ |
| + Prony laws, isochoric branches | **0** | 8.3 × 10⁻¹⁷ | 1.3 × 10⁻¹⁴ |

The bounds asserted are 10⁻¹¹ (and 10⁻¹⁰ with the Prony matrix's central differences, whose step of 10⁻⁶ turns a rounding difference of the stress into one 10⁶ times larger in that part). An inverted brick is reported as the CPU reports it (the same element, the same `J`). The reduction's plan is the CPU's `Reduction` part for part, in its order and with its weights, bit for bit (unit test `the_reduction_plan_is_the_cpus_reduction`).

### 2.2 Determinism and the CPU path

- **The GPU path repeats, and its rearrangements are exact.** Builds of the GPU path that differ only by an exact rearrangement wrote the same 28 state files byte for byte for the setup and 12 steps: before and after the shared meshes and the parallel reduction plan, before and after the shift on the device, and before and after the banded spread of section 3.4. The device's sums are gathers in a fixed order, so a run repeats.
- **The CPU path is unchanged.** `solver_cost.rs` `measure_the_curl_setup_and_its_first_steps` (the first balance, the turning to 20°, 12 steps; `SOLVER_DUMP`, every node to all digits), the base's own binary (`1bc71721`; the merge of `e319e91a` changed no Rust source or model file) against this branch (`8692d419`): **28 of 28 files byte for byte** built without the `cuda` feature, and **28 of 28** built with it and `KENOMA_SOLVER=cpu`. The supporting changes of section 1.4 are therefore behaviour-free on the CPU, as designed.

### 2.3 The default curl

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`, one binary (`8692d419`, with `cuda`), `KENOMA_SOLVER=cpu` then `cuda`, recorded to `target/gpu2/curl-{cpu,gpu3}.kenrun`, on base `e319e91a`. The committed recording is stale on this base (GPU1, section 2.3; tissue round 22 is re-recording it), so the CPU run is the reference. The CPU's own spread is measured by a second CPU run with the shift changed by 10⁻⁵ (`lm=100.001`, P20's and GPU1's perturbation; physically nothing): it **meets the claim and passes its contact check** (end 0.10° off, stray 1.78°, contact 0.40 / 0.52 / 0.40 mm, work +0.0001 J unaccounted), where the default fails it at 1.04 mm. The kept-pair check sits at its margin on this base as on GPU1's.

| | CPU (reference) | GPU (final) |
|---|---|---|
| Claim (motion) | **MET**: peak 110.3°, end 0.18° off 110° | **MET**: peak 110.2°, end 0.13° off |
| Stray: lead-in; from the move's start | 1.50°; 2.04° | 1.48°; 1.69° |
| Contact (limit 1 mm each): into bone; between kept pairs; surfaces' overlap | 0.47; **1.04**; 0.52 mm — **the test fails** (a kept pair over 1 mm, as GPU1 found on the CPU at 1.30 mm) | 0.40; 0.53; 0.53 mm — the test passes |
| Work: tissue on the skeleton; line muscles; joint damping; skeleton gained (unaccounted) | 10.470; 0.651; 0.693; 10.429 J (+0.0001) | 10.505; 0.614; 0.696; 10.422 J (+0.0001) |
| Fibres delivered; passive and contact gained; fibres − (work + stored) | 15.128; 3.015; +1.643 J | 14.425; 2.604; +1.317 J |
| Energy ledger: muscles in; bones (bound); elastic change; numerical loss; **residual** | +15.103; −10.357; +2.728; +2.332 J; **−0.128 J** | +14.403; −10.363; +2.305; +2.376 J; **−0.151 J** |

Frame by frame (GPU − CPU; `tools/research/gpu1/compare_curls.py`):

| t (s) | 0.25 | 0.50 | 0.75 | 1.00 | 1.25 | 1.50 | 1.70 |
|---|---|---|---|---|---|---|---|
| angle (°) | −0.008 | −0.001 | −0.016 | +0.236 | +0.316 | −0.047 | −0.049 |
| joint moment (N·m) | +0.104 | +0.201 | +0.241 | −0.112 | +0.015 | +0.008 | −0.070 |
| largest pull difference (N), body | 2.3 BRA | 6.7 BRA | 7.1 TLat | 17.2 BL | 32.9 BL | 39.8 BL | 40.7 BL |
| largest activation difference | 0.004 | 0.009 | 0.012 | 0.046 | 0.088 | 0.072 | 0.069 |

Largest over the 35 frames, against the CPU run:

| | angle | joint moment | pull | activation | surface | end of the hold (mean from 1.5 s): angle; moment |
|---|---|---|---|---|---|---|
| **GPU (final)** | 0.699° | 0.853 N·m | 42.7 N | 0.095 | 22.2 mm | −0.033°; −0.007 N·m |
| GPU, first curl of the lane (positive stiffness on the CPU) | 0.492° | 1.663 N·m (one frame, 0.65 s) | 96.2 N (the same frame) | 0.046 | 18.3 mm | −0.072°; +0.001 N·m |
| GPU, second curl (before the layout fix) | 1.328° | 0.881 N·m | 82.7 N | 0.216 | 20.1 mm | +0.064°; −0.017 N·m |
| **CPU with `lm=100.001`** (the CPU's own spread) | **0.825°** | **0.946 N·m** | **36.9 N** | **0.086** | **21.8 mm** | **−0.117°; −0.123 N·m** |
| GPU (final) against the CPU's `lm=100.001` run | 0.788° | 0.535 N·m | 24.9 N | 0.075 | 13.2 mm | +0.084°; +0.116 N·m |
| *GPU1's measure of the CPU's spread, an older base* | *0.370°* | *0.847 N·m* | *27.5 N* | *0.060* | *30.1 mm* | *−0.055°; −0.024 N·m* |

**Reading (judgement).** One evaluation agrees with the CPU's to 10⁻¹⁶–10⁻¹⁴ (section 2.1), and the curl amplifies that into a different path to balances of the same test, exactly as a 10⁻⁵ change of the shift does on the CPU. The final GPU run is as far from the CPU default as the CPU's own perturbed run is: smaller in angle (0.70 against 0.83°) and moment (0.85 against 0.95 N·m) and far closer at the end of the hold (−0.033°, −0.007 N·m against −0.117°, −0.123 N·m); slightly larger in the largest pull (43 against 37 N, biceps long head in the hold), activation (0.095 against 0.086) and surface (22.2 against 21.8 mm). Against the perturbed CPU run every measure is inside the CPU's own spread. It meets the claim and every contact check, its work balances to 0.0001 J and its ledger closes as the CPU's do (residual −0.151 J against −0.128 J and the perturbed run's −0.139 J). With two CPU runs this is the scale of the CPU's spread, not a calibrated band (`curl_band.py` needs at least three for its leave-one-out margin; P20's item 1 still stands). **"Better" in the owner's sense is not shown**: the GPU run passes the kept-pair check where the CPU default fails it, but the CPU's perturbed run passes it too.

The **second GPU curl** (positive stiffness on the device, before the layout fix) differed by more than that scale: 1.33° and 0.216 of activation, with every flexor about a quarter less active and the triceps' passive pull lower through the hold (the same joint moment from less co-contraction; elastic energy stored 1.51 J against 2.73 J). It ran with the layout fault of section 1.3: its covering patterns were recognised by their number of blocks, and twice in that run a layout found an entry laid out twice ('could not be laid out'), which means other layouts may have been taken for the wrong pattern without any sign. **(judgement)** That fault, not the device's arithmetic, is the likely cause; the final run, with it fixed, is back inside the scale. The first GPU curl (positive stiffness still on the CPU, the same fault but one sign of it) was inside the scale but for one frame at 0.65 s (1.66 N·m, 96 N in brachialis).





## 3. Speed

**The 10× target is not reached.** Measured on the default curl the GPU back end now takes **3,940 s against the CPU's 9,902 s (2.5×)**; per Newton iteration of the curl's steps, which does not depend on how many iterations each run's path needed, **212 ms against 440 ms (2.1×)**. GPU1's back end was 1.04× on the curl.

### 3.1 The default curl

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`, one binary with `cuda` (commit `8692d419`), `KENOMA_SOLVER=cpu` then `cuda`, one run at a time, 45 W.

| | CPU | GPU | ratio |
|---|---|---|---|
| Load average while it ran (24 threads) | 17.3 at the start, 9.6 at the end | 8.7 at the start, 8.5 at the end | |
| **Whole run** | **9,902 s** | **3,940 s** | **2.51×** |
| First balance; turning to 20° | 219 s; 223 s | 67 s; 174 s | 3.3×; 1.3× |
| The 340 steps | 9,456 s (27.8 s a step) | 3,696 s (10.9 s a step) | 2.56× |
| Searches; iterations; positive steps | 1,473; 21,480; 2,815 | 1,245; 17,446; 2,905 | |
| **Time per iteration** (steps) | **440 ms** | **212 ms** | **2.08×** |
| Assemblies (exact stiffness): count, each | 22,953, 148 ms | 18,691, 72 ms | 2.05× |
| Line-search trials: count, each | 49,064, 19.4 ms | 43,961, 7.7 ms | 2.5× |
| Factorisations (failed shift tries): count, each | 45,938 (23,925), 53 ms | 40,118 (22,180), 17.1 ms | 3.1× |
| Patterns analysed | 7,368 | 2,449 layouts in 60 s; 4,149 device analyses in 119 s | |
| The GPU's own work | | bricks 71,341 evaluations (22,618 with the stiffness): Gauss points 12.7 s, bricks and Prony 704 s, assembly and reduction 65 s; host's share (fibre laws, sums, other terms) 1,513 s; set-ups 2,282 in 76 s | |

The CPU run's machine was busier at its start (load 17 against 9–10); GPU1 measured about ±10 % between identical runs on this machine, so the curl's ratio is uncertain by about that much. Its iterations differ because the two runs took different paths (section 2.3); the time per iteration is the like-for-like figure. Two earlier GPU curls of this lane, before the positive stiffness moved to the device and before the layout fix (section 1.3), took 4,576 s (load 16–17; 246 ms an iteration) and 4,047 s (load 10–12; 232 ms an iteration).

### 3.2 The curl's setup and 12 steps, at equal load

`solver_cost.rs` `measure_the_curl_setup_and_its_first_steps` (`TISSUE_PATH=near`), each alone, load 8–12 for the CPU's and this lane's runs: the CPU (the base's own binary), GPU1's back end (the base's binary with `cuda`, run at the lane's start, load 12–17) and this lane's.

| | CPU | GPU1's back end | **GPU (this lane)** |
|---|---|---|---|
| Whole run | 611.6 s | 561.9 s | **359.7 s** |
| First balance: time, iterations, per iteration | 194.0 s, 559, 347 ms | 172.7 s, 605, 285 ms | **69.1 s, 430, 161 ms** |
| Turning to 20° | 180.6 s, 507, 356 ms | 189.7 s, 611, 310 ms | 175.8 s, 1,011, **174 ms** |
| 12 steps | 235.0 s, 613, 383 ms | 196.3 s, 560, 351 ms | 112.4 s, 482, **233 ms** |
| Assembly, each (first / turning / steps) | 127 / 122 / 132 ms | 143 / 137 / 144 ms | **73 / 74 / 82 ms** |
| Line-search trial, each | 20.9 / 25.2 / 21.0 ms | 24.4 / 28.6 / 21.6 ms | **10.7 / 11.7 / 9.9 ms** |
| Factorisation, each | 56 / 45 / 47 ms | 22 / 22 / 20 ms | **17 / 18 / 17 ms** |

Per iteration this lane's back end is 2.2× the CPU on the first balance, 2.0× on the turning and 1.6× on the steps (whose time includes each step's own work outside the searches: building its terms and systems, the Prony branches, the ledger, the load). The turning here needed twice the CPU's iterations by its path, so the whole run is 1.7×.

### 3.3 Where an iteration's time goes now

From the instrumented runs of the lane (temporary timers, removed before the final runs; the first balance and the turning, load 13–17), per iteration of about 150–175 ms:

| Phase | ms | Note |
|---|---|---|
| Assembly of the exact stiffness | 63–88 | |
| — the other terms on the host (contact between bodies above all), in groups side by side | 20–27 | 83 pair contacts, 27 bone contacts, sheets, interfaces, Voigt; 0.4 ms each pair on one thread |
| — the Prony bricks (GPU, with the host's scaled fibre law) | 7 | |
| — the fibre laws and volume laws on the host | 4–5 | 24,000 points on 8 threads |
| — the bricks (GPU, with copies) | 4 | |
| — the terms' blocks sorted, slots and outside | 4.5 | |
| — assembly and reduction (GPU), the copy back (12.6 MB) | 3 + 2 | |
| — the terms' contact blocks spread over the unknowns, in bands | 20 | every band read every block; after the final curl, each band reads only its own (section 3.4) |
| — the Gauss points (GPU) and the plan, amortised | 3 | |
| Line-search trials, about 1.4 an iteration | 10–12 each | bricks 2, Prony 3, fibre laws 4, terms 3 |
| The shift base: gather and keep the matrix on the GPU, with new patterns' layouts and analyses | 19 | of which about 14 the covering patterns (a layout of 28 ms and two device analyses of 30 ms every four or five iterations) |
| Factorisations, about 1.9 an iteration | 18 each | cuDSS, failed tries included |
| The positive stiffness (about one iteration in six on the curl's steps) | | on the device since the second GPU curl; its per-brick eigendecomposition (one thread per brick, Jacobi) is about 0.1 s and the obvious next kernel to make parallel |
| Search bookkeeping (residuals, the near-balance record) | 2–3 | |

**Why not 10× (judgement from these numbers).** The work that moved to the GPU now takes about 15 ms of an iteration. What is left is spread over many pieces of a few to 20 ms each, none of them dominant: the factorisations (36 ms), the covering patterns (14 ms), the contact terms on the host (15–20 ms), the fibre laws (4 ms an evaluation), the copies and the host's handling of contact blocks (about 10 ms after section 3.4). An order of magnitude, 44 ms an iteration, would need all of section 5's items, including a faster factorisation than cuDSS gives on this matrix (18 ms for a 12,000-unknown factor with 60–100 thousand contact blocks).

### 3.4 After the final curl

After the final curl the spread of the contact blocks was banded (each band reads only its own rows' blocks; the same sums, byte for byte), and the feature branch was merged again (`2f1f765c`, with elbow rounds J24, J25 and E4 changing the model). The setup and 12 steps on the merged base, the base's own binary on the CPU against this branch on the GPU, one after the other. **The CPU was contended** by another repository's builds (load 15–40), so the wall times are rougher than section 3.2's; the counts are not affected.

| | CPU (base `2f1f765c`) | GPU (this branch) | per iteration |
|---|---|---|---|
| Whole run (load) | 682.1 s (16–19) | 340.7 s (18–30) | |
| First balance: time, iterations, each | 134.2 s, 374, 359 ms | 68.0 s, 423, 161 ms | 2.2× |
| Turning to 20° | 225.6 s, 578, 390 ms | 122.0 s, 604, 202 ms | 1.9× |
| 12 steps | 319.5 s, 620, 515 ms | 147.3 s, 569, 259 ms | 2.0× |
| Assembly, each (first / turning / steps) | 130 / 129 / 178 ms | 69 / 75 / 84 ms | |
| Line-search trial, each | 22.2 / 24.2 / 32.3 ms | 12.0 / 13.6 / 10.9 ms | |
| Factorisation, each | 55 / 47 / 66 ms | 18 / 18 / 18 ms | |
| Copied to and from the device, per iteration | | 19 + 19 MB (first balance), 21 + 21 MB (turning), 22 + 22 MB (steps) | |

## 4. Tests and checks

Merged base `2f1f765c` (joint round J25 and elbow round E4 with it), `measure` profile, `biomech/parallel`.

- **Workspace, no `cuda` feature:** **1,558 passed, 51 failed, 144 ignored.** Every failure is in a file this lane does not touch, on the CPU path this lane leaves bit for bit unchanged: the model's measured comparisons and chapter-number tests of the base (`atlas_forearm` ×10, `atlas_arm` ×4, `atlas_shoulder`, `hand_h2_grip` ×7, `hand_h2`, `flexor_sharing` ×4, `grasp` ×2, `carpus_round4–6` ×4, `joint_round20` ×2, `nerves` ×2, `real_elbow*` ×5, `soft_tissue_probe`, `tissue_belly` ×2, `biomech_labs` `arm_catchup`, `arm_part`, `joints` ×2, `biomech_arm` lib `tissue_fat_pads`, `kenoma_desktop` `headless::every_lab_renders_as_a_whole_window`). Before the last merge (base `e319e91a`) the same command gave 1,548 / 48 / 141, the difference being the merged elbow rounds' own tests (`atlas_forearm`'s four Ettema lines, `real_elbow_round9`).
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`:** **1,564 passed, 51 failed, 144 ignored — the same 51 tests**, and six more passes: the lane's GPU tests, which need the feature. Before the last merge this run showed two more failures than GPU1's back end, both fixed (commit `8b02d688`):
  - `tissue_interface::the_saturating_interface_carries_the_bounded_shear` asks a 1,770-node system with a 10⁹ Pa/m penalty for forces of 10⁻¹⁰ N. On the device's matrices (equal to the CPU's to 8 × 10⁻¹⁶ of the largest entry, the same pattern, the same forces bit for bit at its start; checked with a temporary print) its second search stalls at 5.8 × 10⁻⁹ N, as GPU1's two near-singular bodies stall near 10⁻⁸ N when forced onto cuDSS. **(judgement)** The forces' rounding at that penalty is of order `ε k |x|` ≈ 10⁻⁸ N, so 10⁻¹⁰ N is reached by the luck of the rounding; on the CPU's matrices it is reached. Not loosened: the device's assembly got its own size threshold, 8,000 free coordinates (`KENOMA_CUDA_ASSEMBLY_MIN_UNKNOWNS`; below it an assembly costs the CPU a few milliseconds, about what the device's copies and waits cost, and the arm's tissue has 14,500), which keeps this system on the CPU's assembly. With both thresholds forced to zero it still fails.
  - `tissue_extension::a_system_of_bodies_sums_each_body_as_the_body_alone_does_bit_for_bit` checks the CPU's own sums bit for bit; it now fixes the CPU on its thread (`backend::on_this_thread`), as GPU1 did for `direct.rs`'s test.
- **Forced onto the GPU** (`KENOMA_CUDA_MIN_UNKNOWNS=0 KENOMA_CUDA_ASSEMBLY_MIN_UNKNOWNS=0`), `tissue_extension` found that the path options that read the bricks' kept stiffnesses (partial clamping, blends, the diagnosis of a failure) failed on the GPU path, which keeps none; the bricks are now evaluated on the CPU for them (`System::stiffness_filtered`, `newton::examine_failure`; the CPU always keeps them, so nothing changes there). `tissue_extension` then passes 11 of 11. The whole workspace was not run forced (GPU1's three forced failures stand).
- **The lane's tests:** `biomech` `tests/tissue_cuda_bricks.rs` (4: bricks static and over a step, the Prony laws with Green and isochoric branches, an inverted brick; exact and positive stiffness; asserts the GPU did the evaluation), unit tests `the_reduction_plan_is_the_cpus_reduction` and `a_layout_covers_only_its_own_fixed_pattern`; `biomech_cuda` `tests/cholesky.rs` `a_shift_on_the_device_is_the_shift_on_the_host`. All pass on this machine; without a GPU they print why and pass.
- **CPU bit check after the merge:** the setup and 12 steps (`SOLVER_DUMP`), the merged base's own binary (`2f1f765c`, built from its archive) against this branch built without `cuda` and with it and `KENOMA_SOLVER=cpu`: **28 of 28 files byte for byte**, both.
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without the feature; `biomech`, `biomech_cuda`, `biomech_arm` with `biomech/cuda`, `biomech_cuda/cuda`, `biomech/parallel`: clean. `cargo check -p biomech --target wasm32-unknown-unknown`: clean. rustfmt clean on this lane's files (others' files in `arm_builder` and `biomech_arm/examples` are not).
- `arm_builder --check` passes; `python3 tools/book/sources.py check`: 2,633 sources ok; `./book/build.sh` built; `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. No proofs touched.


## 5. What is left

**The main next step (owner, 2026-12-01): fewer transfers, and the CPU's remaining work on the device.** The machine's CPU is shared and contended; the GPU path still moves the whole matrix through the host every iteration. Measured with the back end's byte counters (`biomech_cuda::transfer_bytes`, new; Nsight Systems on this machine, 2022.4, cannot import its own traces) on the setup and 12 steps of section 3.4: **about 19–22 MB to the device and as much back per Newton iteration** (the first balance 7.97 GB up and 8.16 GB down over 423 iterations, set-ups included; the 12 steps 12.7 GB each way over 569). An iteration's transfers take a few milliseconds at the bus's rate, but each stage also waits for its copies (six or seven synchronisations an evaluation), and the host must touch every byte. What each iteration moves, and what would remove it:

| Copy, per iteration | Size on the curl | How to remove it |
|---|---|---|
| The reduced stiffness back to the host | 12.6 MB | The search reads it only for the near-balance record's curvature (`K d · d`), the positive steps' conjugate-gradient improvement and the rare CPU fallbacks: a product with the device's matrix (and the record's one number back) would leave it on the device. |
| The gathered lower triangle up again for the factorisation (the shift base) | about 9 MB | Gather it on the device from the reduced blocks just formed there (the layout's source map uploaded once per layout); only the contact blocks outside the pattern come from the host. |
| The contact terms' blocks up (inside the pattern) and outside it (spread on the host, then up inside the 9 MB) | a few MB | The contact terms on the device (section 5, item 3). |
| Gauss points' `J` and `λ̄` down, the fibre laws' values up, the bricks' and Prony's energies and forces down | about 4.5 MB an evaluation, three evaluations an iteration | The fibre laws on the device (item 4); the forces summed on the device and only the residual's norms and the energy returned. |
| Right-hand side up and solution down per solve | 0.2 MB | Kept on the device with the residual (the search's line search and update on the device). |

With the state, the factor and the right-hand sides resident on the device across iterations and steps, an iteration would return only its convergence scalars (the largest force, the energy, the slope) and the recorded outputs.

The other items, in order of payoff on the curl **(judgement from the phase times of section 3)**:

1. **The factorisations themselves** (about 36 ms of an iteration: two tries, half of them failing, at 18 ms each in cuDSS). Fewer failed tries is a change of the search's path (P19's `hold-shift` measured it), not of the back end; a faster factorisation would need cuDSS's own options (its hybrid and multi-threaded modes were not tried) or a smaller pattern.
2. **Fewer covering patterns** (item 4 of the brief, about 15 ms an iteration): a new layout and two device analyses every four or five iterations, because the contact between bodies adds blocks outside the pattern as it moves. A pattern made once per step with every block the step's contact candidates could make (they are known before its searches) would remove most of them; it needs the candidates from `coupled.rs`'s pair terms and a bound on the fill it adds.
3. **The contact terms on the device** (15–20 ms an assembly on the host's threads, 3–5 ms a trial): mesh and cube contact with point location and pull-back. The largest port left, and the one most specific to the arm.
4. **The fibre laws on the device** (4 ms an evaluation on 8 threads): the belly law's curves and its active work by Gauss panels; the device would need them as code, and they would have to be checked against the CPU's at every point.
5. **A device-resident search**: the transfers above. Each saves a few ms of copying and the host's handling; together perhaps 10–20 ms an iteration, more under CPU contention.
6. **Batch throughput** (item 5): **not done.** Independent runs (bands, sweeps) could share the GPU: the device's work per iteration is about 15 ms of 150, so several runs side by side would each keep their own host threads and share the card. It needs nothing of the solver but a process per run and the card's memory (about 1.5 GB a run, measured peak 1.46 GB on the host).
7. **A calibrated band** of the default on one base (P20's item 1; GPU1's item 2): still needed before any path change, this back end's included, can be judged by `curl_band.py` rather than by the scale of the CPU's spread.


## Sources

Registered and used: `nvrtc-13.2` (new, `reference/sources/solving.toml`), `cudss-1.0`, `cudarc-0.19`, `faer-0.24`; GPU1's report and P19, P20's.
