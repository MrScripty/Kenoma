# GPU2: the tissue's assembly on the GPU

Lane GPU2, 2026-11-30, on branch `worktree-agent-a6cc758784f2e6cac`, started from GPU1's branch (`1bc71721`) and merged with `feature/accurate-arm-baseline` at `e319e91a` (GPU1 merged) and again before hand-back. The owner's request (2026-11-30): a CUDA solver that gives the CPU's results or better, an order of magnitude faster, API-compatible with the simulator and selectable in the GUI, optimised for the local Blackwell GPU. GPU1 put the factorisation on the GPU (1.8× an iteration on one balance, 1.04× on the curl); this lane moves the tissue's physics there, as GPU1's section 3.3 asked.

**Labels.** *Measured* numbers come from this lane's runs (logs in the worktree's `target/gpu2/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit (unchanged through the lane); NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), driver 595.84, CUDA 13.2 libraries in `.tools/cuda-13.2`. Every tissue run: `RAYON_NUM_THREADS=8`, `nice -n 10`, `measure` profile. The machine was shared with the other lanes throughout (load average 11–19 on 24 threads during the measurements below); each run's load is given with it.

## Summary

SUMMARY-PLACEHOLDER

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
| Levenberg–Marquardt tries | GPU, `shift_diagonal` | the unshifted matrix kept on the device once per iteration (`DirectSolver::shift_base`), each try's shift added there and factorised from it (`factorise_shifted`): no copy of the matrix per try |

What stays on the CPU, and why (judgement, each measured): the fibre laws (a dozen laws and their curves, numerical integrals of the active work; 24,000 points take 4 ms on 8 threads, and on the host they are exactly the CPU's); the contact terms (mesh and cube contact with point location and pull-back; about 30 ms of a CPU's assembly, now 15–20 ms on groups side by side); the positive stiffness (an eigendecomposition per brick, needed in about one iteration in fifteen on the curl's steps; the search finds the bricks' stiffnesses not kept and evaluates that system on the CPU, as before).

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

- **The GPU path repeats.** Two builds that differ only in where the shift is added (host, device) wrote the same 28 state files byte for byte for the setup and 12 steps (`SOLVER_DUMP`), and so did two runs of one build: the device's sums are gathers in a fixed order.
- **The CPU path is unchanged.** CPU-PLACEHOLDER

### 2.3 The default curl

CURL-PLACEHOLDER

## 3. Speed

SPEED-PLACEHOLDER

## 4. Tests and checks

TESTS-PLACEHOLDER

## 5. What is left

LEFT-PLACEHOLDER

## Sources

Registered and used: `nvrtc-13.2` (new, `reference/sources/solving.toml`), `cudss-1.0`, `cudarc-0.19`, `faer-0.24`; GPU1's report and P19, P20's.
