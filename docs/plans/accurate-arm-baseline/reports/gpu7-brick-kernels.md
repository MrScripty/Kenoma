# GPU7: the brick kernels shared out, the viscosity and the contact plan's changes on the device, `shift-certify` the default, and the whole curl judged

Lane GPU7, 2026-12-04 to 2026-12-09, on branch `worktree-agent-ab6f64094785cea78` from `feature/accurate-arm-baseline` at `c79b0204` (SOLVE2), with GPU6's head `3e46e769` merged first and the feature branch again at `0661fe2d` (GPU6 merged there). The owner's goal: a CUDA solver about ten times the CPU's speed, with the same results or better. The brief, in priority order: make `shift-certify` the default and judge a whole default curl on the GPU and the CPU on that base (re-recording the committed curl from the CPU run); the brick-response kernels (fusion, shared intermediates, contraction) to round-off; a measured 32-bit stiffness option, off; the contact plan kept and merged; the Voigt viscosity's blocks on the device; GPU5's covering options judged on the whole curl.

**Labels.** *Measured* numbers come from this lane's runs (logs, state dumps and recordings in the worktree's `target/gpu7/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build, test or run at a time (the CPU curl stopped with `SIGSTOP` by its recorded PID while a build or a short GPU run went, and continued after; `target/gpu7/curl-cpu.pauses`), each capped by `timeout`. The machine was shared with another repository's builds: load 6–14 on 24 threads on 4 December, **25–57 on 9 December**. The lane was paused by a usage limit from 4 to 9 December and the machine rebooted meanwhile (uptime from 5 December), which ended the first CPU curl after a few minutes of running; it was started again. Costs are compared by counts, the device's own kernel times (new clocks, section 2) and per-phase times; wall times only between runs made one after the other, with their loads.

PENDING-SUMMARY

## 2. Where the device's time goes: clocks on every kernel

GPU6 timed a stage on the host, from its launch to the end of its copy back; since GPU6 the host makes the contact plan between the two, so "the brick responses, about 59 ms an iteration" held the plan's time too. New, changing no result: **`KENOMA_CUDA_KERNEL_PROFILE=1`** records a CUDA event on the stream before and after every kernel launch of the back end (`biomech_cuda/src/gpu/clock.rs`; 30 launch sites in `bricks.rs`, `contact.rs`, `resident.rs`, `outside.rs`), reads them in batches of 512 after the stream has passed them (no wait of its own), and prints each kernel's launches and device seconds after the work line (`device kernels (own time): …`). The factorisations already had the device's own clock (cuDSS's calls are timed on their stream).

The base (GPU6's code with `shift-certify`, section 1), setup and 12 steps (`solver_cost.rs`, `TISSUE_PATH=near`), 4 December, load 6–14 (`target/gpu7/prof-base.log`):

| Kernel | Launches | Device time | Each |
|---|---|---|---|
| `prony_response` (the Prony laws of the matrix and tendon fibres) | 7,520 | 43.8 s | 5.82 ms |
| `brick_response` | 7,521 | 23.0 s | 3.05 ms |
| `positive_part` (each brick's negative curvature removed, for the positive stiffness) | 342 | 22.9 s | 66.8 ms |
| `fibre_laws` | 7,521 | 14.2 s | 1.89 ms |
| `contact_blocks` | 2,151 | 9.1 s | 4.2 ms |
| `contact_forces` | 7,521 | 8.8 s | 1.17 ms |
| the other 19 kernels | | 14.8 s | |
| **All kernels** | | **136.6 s** (72 ms an iteration) | |
| cuDSS: analyses; factorisations; solves | 485; 3,209; 7,818 | 19.6; 51.7; 8.4 s | |

The run: 1,886 Newton iterations (first balance 355, turning 669, steps 862) in 390.1 s, 207 ms an iteration (219 ms in the 12 steps); step 12 at 18.908115°, 4.026036 N·m, **GPU6's own figures on the merged base to every printed digit** (GPU6, section 4.1): `shift-certify` changed no bit on the GPU path either. Host phases: contact plans 42.7 s, the host's terms and sums 35.9 s, the host's work before the responses 17.8 s, held planes and pressure updates 30.3 s.

**Reading.** The brick family (`prony_response`, `brick_response`, `positive_part`, `fibre_laws`) was 103.8 s of device time, 55 ms an iteration. The Prony kernel, not the bricks', was the largest, and the positive part, called only for the 171 positive stiffnesses, cost 134 ms each time. Launches were not the cost: 14,000 launches over a run are 70 ms of launch overhead at most.

## 3. The brick kernels (task 2)

Three new kernels, each chosen by `KENOMA_CUDA_BRICKS` (`reference`: the kernels before this lane; unset: the new ones; `single`: section 4), and the Prony laws launched earlier. The CPU path is untouched.

### 3.1 `brick_response_shared`: the same values, the work shared

`brick_response` (GPU2) gives each brick a block of 64 threads, one per pair of corners. For each of the 8 Gauss points in turn, thread 0 alone formed the point's response (`respond_at`: a 3 × 3 inverse, a power, the stresses) while 63 threads waited; then each of the 64 threads contracted the 81 entries of `∂P/∂F` with its corner's gradient, a sum of 27 products that the 8 threads of a row each made again. The new kernel (`kernels/bricks.cu`, `brick_response_body<double>`):

- makes the 8 points' responses at once, one point a thread;
- forms the 81 entries of all 8 points' `∂P/∂F` in one pass (648 entries over 64 threads);
- makes each row's contraction (`ag[a][i][col] = Σ_j A[3i+j][col] g_a[j]`, 27 sums for each of 8 corners) once, shared by the row's 8 threads through shared memory, double-buffered by point so that one barrier a point suffices.

Every value is formed by the same expression in the same order as before (the sums over the points in turn, each sum of three products left to right, `--fmad=false` as before), only by another thread. So the energy, forces, volume derivative and blocks are **the reference kernel's, bit for bit**.

### 3.2 `prony_response_shared`: every point's laws side by side

The Prony kernel did, per point and in thread 0, the matrix's neo-Hookean response, its transversely isotropic part, its Green branches' stress and energy and then the fibre branches' response, with the anisotropic stress's nine central differences (two evaluations each, with a 3 × 3 inverse and a power) in threads 1–9 and the Green branches' nine unit stresses in 10–18 beside it. The new kernel (`kernels/prony.cu`):

- forms the 8 points' deformation gradients at once;
- makes the 8 points' matrix responses (threads 0–7) and fibre responses (8–15) at once, and the 72 differences and 72 unit stresses of all 8 points on the other 48 threads;
- then, point by point, both parts' 162 stiffness entries in one pass and both parts' row contractions shared as in 3.1.

The forces and energy are summed by corner over the points in turn, the matrix before the fibres at each, as before: **bit for bit**. The kernel holds 27 KB of shared memory a brick (the 16 points' responses, the 144 differences and unit stresses).

### 3.3 `positive_part_shared`: a block a brick, the matrix in shared memory

`positive_part` gave each brick one thread holding three 24 × 24 matrices (13.8 KB) in its own memory, which spills to the device's memory: a Cholesky test and, for a brick that is not positive definite, cyclic Jacobi rotations, 276 a sweep, one after another. The new kernel gives each brick 32 threads with the matrix and the factor (then the rotations) in shared memory, rows padded to 25 against bank conflicts:

- the Cholesky test is the old one bit for bit (each column's pivot made by every thread alike, the entries below it one row a thread); a brick that passes it is left as before;
- a brick that fails it is rotated in the **parallel (round-robin) ordering** of Jacobi's method (Brent and Luk; `golub-van-loan-2013`, the parallel Jacobi ordering of its section on Jacobi methods): twelve disjoint pairs of rows and columns at once, every pair once in the 23 rounds of a sweep, against 276 rotations one after another. The result is the same matrix `V max(Λ, 0) Vᵀ` to rounding, not bit for bit (a first version that kept the cyclic order bit for bit, with each rotation's updates shared out, was no faster: 65 ms against 67 ms a call, `prof-k1`).

### 3.4 The Prony laws launched before the contact plan

The Prony kernel was launched after the bricks' responses had come back to the host, and waited for. Its inputs (the scaled fibre laws of the Prony term's tendon branches, made on the host from the points' fibre stretches) are known before the bricks' responses are launched, so the host now makes them first, launches the bricks, their positive part when wanted, and the Prony laws in that order on the one stream (`Bricks::launch_prony`, `fetch_prony`), makes the contact plan while the device works, and fetches both. The order on the stream is the old one, so nothing changes but the waiting.

### 3.5 Tests

- **`kernel_forms`** (new, in `tests/tissue_cuda_bricks.rs`, run by all four of its comparisons: springs, the time step, both Prony branch strains, the arm's belly and tendon laws): the reference and shared forms on the same system give **energy, every force and every stiffness entry bit for bit** with the exact curvature, the same forces and a positive stiffness within 8.7 × 10⁻¹⁶–4.3 × 10⁻¹⁵ of the largest entry (asserted below 10⁻¹², the test's bound for two eigendecompositions). The form is set per thread (`biomech_cuda::set_brick_form`), so the file's tests may run side by side.
- The existing comparisons with the CPU pass unchanged on the new default: energy equal, forces within 8.3 × 10⁻¹⁶, stiffness within 1.4 × 10⁻¹⁵ (Prony, isochoric 1.3 × 10⁻¹⁴), positive stiffness within 1.3 × 10⁻¹⁴ of the largest entry; no bound was changed.
- **The setup and 12 steps:** with the shared brick and Prony kernels and the cyclic positive part, the run wrote step 12 at the base's 18.908115°, 4.026036 N·m with the base's every count (`prof-k1`); with the round-robin positive part the path moves by rounding at the first positive stiffness (section 3.6).

### 3.6 Measured

Setup and 12 steps, one after the other on 4 December (load 6–14): the base, and the shared kernels with the round-robin positive part and the early Prony launch (`prof-k2`).

| Kernel (device's own time) | Base | **Shared** | Each, base → shared |
|---|---|---|---|
| Prony laws | 43.8 s (7,520) | **10.5 s** (7,975) | 5.82 → **1.32 ms** (4.4×) |
| Bricks | 23.0 s (7,521) | **8.3 s** (7,976) | 3.05 → **1.04 ms** (2.9×) |
| Positive part | 22.9 s (342) | **7.8 s** (338) | 66.8 → **23.1 ms** (2.9×) |
| All kernels | 136.6 s | **70.0 s** | 72 → **40 ms an iteration** |

| The run | Base | **Shared** |
|---|---|---|
| Iterations: first balance, turning, steps | 355, 669, 862 | 331, 472, 963 |
| First balance; turning; 12 steps | 53.7; 142.2; 188.5 s | 43.0; 75.4; 170.1 s |
| Per iteration: the run; the 12 steps | 207; 219 ms | **164; 177 ms (0.79; 0.81)** |
| Step 12 | 18.908115°, 4.026036 N·m | 18.909958°, 4.028519 N·m |
| GPU busy (1 s samples) | 61 % | 48 % |

The brick family's device time fell from 55 to 18 ms an iteration. The card is busier less of the time because its share of an iteration shrank; the host's share did not.

## 4. The stiffness in 32 bits: measured, not adopted (task 3)

`KENOMA_CUDA_BRICKS=single` (off) forms the bricks' and the Prony laws' **stiffness** in 32 bits: the entries of `∂P/∂F` (from the points' 64-bit responses; the Prony matrix's differenced and Green parts in 64 bits, then rounded), the row contractions and the sums over the points; the volume law's part and the blocks are added in 64 bits. The energies, forces and volume derivatives are the shared form's 64-bit values (`brick_response_body<float>`, `prony_response_body<float>`, `stiffness_entry_single`). The residual and the energy the line search reads are unchanged, so the balance each search reaches passes the same test; only the Newton step is from a matrix accurate to about 10⁻⁷.

- **Test** (`kernel_forms`): forces and energy bit for bit; stiffness within 1.2 × 10⁻⁸–9.7 × 10⁻⁸ of the largest entry, positive 1.1 × 10⁻⁸–9.2 × 10⁻⁸ (asserted below 10⁻⁵).
- **Measured**, setup and 12 steps on 9 December, the 64-bit default (`k3`) and `single` one after the other (load 15–20, then 13–20):

| | 64-bit stiffness (default) | 32-bit stiffness |
|---|---|---|
| Iterations: first balance, turning, steps | 331, 472, 963 (1,766) | 357, 547, 934 (**1,838, +4 %**) |
| Factorisations (first balance, turning, steps) | 547, 971, 1,585 (3,103) | 597, 1,132, 1,449 (3,178) |
| Bricks' kernel, each | 1.18 ms | **0.70 ms** |
| Prony kernel, each | 1.45 ms | 1.48 ms |
| All kernels | 76.1 s | 62.4 s |
| Step 12 | 18.909958°, 4.028519 N·m | 18.906213°, 4.039523 N·m |

**Reading.** Halving the bricks' kernel saves about 0.5 ms an evaluation; the Prony kernel does not gain, because its time is in its 64-bit point responses and differences, not its contraction; and the 4 % more iterations cost more than either saves (an iteration is about 160–240 ms). Step 12 lies 0.0077° and 0.0016 N·m from the CPU's (18.913908°, 4.037928 N·m, GPU6) where the default's lies 0.0040° and 0.0094 N·m: both within the GPU's scatter. **Recommendation: leave it off** (it is kept, off, for the lead). A 32-bit stiffness would pay only where the contraction dominates, which on this model it no longer does.

## 5. The contact plan: kept, and only the changes merged in (task 4)

`HostContacts::plan` lists every pressing contact item with the nodes it reaches, by force row and by block row, each block row's columns with their places in the reduced pattern, and the blocks outside it. With GPU6's interfaces on the device about 6,900 items press an evaluation, nearly all of them always (the tethers), and the plan was made afresh whenever any item started or stopped pressing.

**Built** (`device_contact.rs`, `HostContacts::merged`, `merge_rows`): the last plan (for a stiffness, the last plan made with its columns) is kept; a plan of other pressing items is made from it. The items that started or stopped pressing are found by merging the two increasing item lists; every row none of them reaches keeps its entries, with their items renumbered (and, for a block row, its columns and slots); only the rows they reach are made again, each from the kept entries and the started items' entries in item order; the places outside the pattern are listed afresh in order. The result is the plan made afresh, field for field. `KENOMA_CUDA_PLAN=full` makes every plan afresh as before; **`check`** makes both and returns an error if they differ in any field. Plans are now held in an `Arc`, so a plan used again is not copied (it was cloned at every evaluation).

**Checked:** the setup and 12 steps with `KENOMA_CUDA_PLAN=check`: **2,996 merged plans, every one equal to the plan made afresh**, and the 28 state files byte for byte those of the run before the change (`k3-check` against `prof-k2`).

**Measured** (per-path timers, printed after the work line): in the setup and 12 steps 175 plans are made afresh (each search's first) and 2,583–2,996 merged; 3,555–4,805 evaluations use the last plan again. On 9 December under load 25–50 (`k5`): **a merged plan 6.3 ms, a plan made afresh 41 ms** in the same run; the plan phase 24.5 s against the base's 42.7 s on 4 December (load 6–14), with 6,313 against 7,521 evaluations. Under that load the remaining cost is the plan's linear passes (copying the kept items' lists, renumbering every row, copying the kept rows' columns): it is now proportional to the plan's size, not its making **(judgement: a plan kept on the device, with only the changed rows sent, would remove the rest)**.

## 6. The Voigt viscosity on the device (task 5)

The tendon matrix's Kelvin–Voigt viscosity in a time step (`viscosity::Voigt`, the default `damping=tendon` with `voigt-rate=backward`) was evaluated on the host in its group of terms, and its 24 × 24 blocks, which lie in the bricks' pattern, went through the host's block maps: 39 million new blocks and 18.6 s of thread time over the setup and 12 steps (`prof-k2`).

**Built:**
- `kernels/voigt.cu` `voigt_response`: one block of 64 threads a brick; the 8 points' lagged metric (`A = sym(Cₙ⁻¹)`, `Jₙ`), the potential's `Z = ½ (FᵀF − Cₙ) + b/k`, energy, stress `S` and forces `F S G_a` at once; then point by point the material stiffness `2c [Σ Y_i ∘ Y_jᵀ − tr Y_i tr Y_j / 3]` (24 `Y`s a point, one a thread) and, with the exact curvature and `geometric_stiffness`, the geometric part `(G_aᵀ S G_b) I`; its blocks added to the bricks' after the Prony laws' on the same stream, as the Prony laws' are. A start shape inverted at a point is flagged, and the host then evaluates the CPU's term for the error it reports.
- Host: `EnergyTerm::voigt` (new hook, default `None`), `Voigt::point_rates` (each point's `k` and `b/k` from the rate rule, as `brick_response` forms them), `system_device.rs` `voigt_plan`, `voigt_sums` (the energies and forces added in the term's place, brick by brick); `Bricks::set_voigt`, `launch_voigt`, `fetch_voigt`. `KENOMA_CUDA_VOIGT=off` keeps it on the host.
- The sums: per brick the CPU's operations; nalgebra's own orders inside 3 × 3 products are not repeated, and the blocks are summed with the bricks' rather than in the host's group, so the term agrees with the CPU to rounding, not bit for bit.

**Test** (`the_gpu_evaluates_the_viscosity_as_the_cpu_does`, new): a bar with three viscosities and undamped bricks, the backward rate and the Newmark rule from carried strain rates, with and without the geometric part, exact and positive: energy equal, forces within 1.1 × 10⁻¹⁶, stiffness within 1.9 × 10⁻¹⁶ (exact) and 1.8 × 10⁻¹⁵ (positive) of the largest entry (asserted below 10⁻¹¹ and 10⁻¹²); and the work line's count shows each evaluation was made on the device.

**Measured**, setup and 12 steps on 9 December, the same binary with `KENOMA_CUDA_VOIGT=off` and on, one after the other (loads 30–57 and 23–34): the host's terms and sums **11.3 → 5.65 ms an evaluation** (90.2 s over 7,976 evaluations against 35.7 s over 6,313); the Voigt kernel 1.04 s over 5,551 launches (0.19 ms each) where the host's thread time was 55.5 s at that load. With `off`, the run is `prof-k2`'s bit for bit (step 12 at 18.909958°, 4.028519 N·m): nothing else moved. With it on the path moves by rounding (18.907173°, 4.032849 N·m; 1,572 iterations against 1,766).

PENDING-CURL
