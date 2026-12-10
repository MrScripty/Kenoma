# GPU7: the brick kernels shared out, the viscosity and the contact plan's changes on the device, `shift-certify` the default, and the whole curl judged

Lane GPU7, 2026-12-04 to 2026-12-09, on branch `worktree-agent-ab6f64094785cea78` from `feature/accurate-arm-baseline` at `c79b0204` (SOLVE2), with GPU6's head `3e46e769` merged first and the feature branch again at `0661fe2d` (GPU6 merged there). The owner's goal: a CUDA solver about ten times the CPU's speed, with the same results or better. The brief, in priority order: make `shift-certify` the default and judge a whole default curl on the GPU and the CPU on that base (re-recording the committed curl from the CPU run); the brick-response kernels (fusion, shared intermediates, contraction) to round-off; a measured 32-bit stiffness option, off; the contact plan kept and merged; the Voigt viscosity's blocks on the device; GPU5's covering options judged on the whole curl.

**Labels.** *Measured* numbers come from this lane's runs (logs, state dumps and recordings in the worktree's `target/gpu7/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build, test or run at a time (the CPU curl stopped with `SIGSTOP` by its recorded PID while a build or a short GPU run went, and continued after; `target/gpu7/curl-cpu.pauses`), each capped by `timeout`. The machine was shared with another repository's builds: load 6–14 on 24 threads on 4 December, **25–57 on 9 December**. The lane was paused by a usage limit from 4 to 9 December and the machine rebooted meanwhile (uptime from 5 December), which ended the first CPU curl after a few minutes of running; it was started again. Costs are compared by counts, the device's own kernel times (new clocks, section 2) and per-phase times; wall times only between runs made one after the other, with their loads.

**Summary.**

- **The whole default curl** (section 1), 9 December, final code, `shift-certify` now a default item. Both back ends meet the claim (end 0.01° and 0.05° off 110°) and every contact check, and close the work balance to 0.0002 J. The GPU curl lies 0.438°, 0.497 N·m, 36.8 N and 0.051 from the CPU's. That equals the CPU's own perturbed pair in angle and moment, and lies inside SOLVE1's CPU pairs in pull and activation. Only its largest surface difference, 28.1 mm, is above any CPU pair (23.5 mm). That is the loosely held short head of biceps during the move, back within 7 mm by the hold: path scatter, not a GPU defect, and it blocks nothing (judgement, section 1.1). There was no perturbed CPU run on this base. `elbow-curl.kenrun` is re-recorded from the CPU curl.
- **Speed** (section 8): the curl's steps took **2,257 s on the GPU against 9,711 s on the CPU (4.3×)**, 160 against 648 ms an iteration. **Ten times is not reached.** The card's kernels, cuDSS and the host's phases between them each take about a quarter of the GPU run.
- **Brick kernels** (sections 2–3): CUDA-event clocks on every kernel (`KENOMA_CUDA_KERNEL_PROFILE=1`). The brick and Prony kernels now share a brick's work among its threads, with the **same bits** (test `kernel_forms`). The positive part runs a block a brick with parallel-order Jacobi rotations (the same matrix to rounding). Per launch: 4.4×, 2.9× and 2.9×. The card's kernels went from 72 to 40 ms an iteration on the setup and 12 steps.
- **32-bit stiffness** (section 4): it halves the bricks' kernel, leaves the Prony laws unchanged and costs 4 % more iterations. **Leave it off** (`KENOMA_CUDA_BRICKS=single`).
- **Contact plan** (section 5): it is kept, and only the rows that the changed items reach are merged in. 2,996 merged plans were checked equal to plans made afresh; a merged plan takes 6.3 ms, against 41 ms for one made afresh.
- **Voigt viscosity on the device** (section 6): it agrees with the CPU to 2 × 10⁻¹⁶ (new test). The host's terms and sums fall from 11.3 to 5.65 ms an evaluation.
- **Covering options** (section 7): about 6 % of the run saved, less than the paths' scatter, and the hold ended 0.19° below the CPU's. **Leave them off.**

## 1. The whole default curl on both back ends, with `shift-certify` the default (task 1)

**Made the default.** `shift-certify` (SOLVE2: shifts that its Rayleigh-quotient bound proves too small are not tried) is now in the arm's default solver items (`biomech_arm/src/tissue_defaults.rs`, `DEFAULT_ITEMS`, with a test that it is resolved by default and dropped by `-shift-certify`). On the card it changed no bit of the setup and 12 steps (section 2's base against GPU6's figures); on the CPU it was already measured by SOLVE2 (0.76 of the factorisations, the same answer).

**Runs.** Both on the final code (`d65a3ea3`, the default curl `tissue_lift.rs measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`), each capped by `timeout`:

- the CPU curl, 9 December 11:13–14:53, load 6–19 (another repository's builds). It was stopped by its recorded PID three times during its first balance while this lane built and ran short GPU measurements (2,854 s in all, `curl-cpu.pauses`), never during the curl's steps;
- the GPU curl, 14:53–15:32, load 3–12. On the owner's instruction it was started without waiting for the CPU curl, which then had 2 of its 340 steps left (about 2 minutes of overlap; its timings are otherwise clean);
- the GPU curl with GPU5's covering options, after it (section 7).

| | T23's recording (CPU, 2 Dec) | **CPU, GPU7** | **GPU, GPU7** |
|---|---|---|---|
| Claim | MET: peak 110.0°, end 0.02° off | **MET**: peak 110.0°, end 0.01° off | **MET**: peak 110.0°, end 0.05° off |
| Stray: lead-in; from the move's start | 1.62°; 1.66° | 1.63°; 1.71° | 1.63°; 1.48° |
| Contact (1 mm each): into bone; kept pairs; surfaces | 0.40; 0.70; 0.65 mm | 0.40; 0.75; 0.82 mm | 0.40; 0.73; 0.81 mm |
| Work on the skeleton, unaccounted | −0.0001 J | −0.0002 J | −0.0002 J |
| Ledger residual | −0.389 J | −0.461 J | −0.607 J |
| Fibres delivered; fibres − (work + stored) | | 14.097; +1.245 J | 13.958; +1.350 J |
| Curl's iterations; factorisations | 24,403; | **14,984; 24,677** | **14,113; 24,055** |
| Curl's steps; whole run | 13,765 s; | 9,711 s; 13,244 s (10,390 s without the pauses) | **2,257 s; 2,367 s** |

**Against the CPU's spread.** Largest differences over the 35 recorded frames (`tools/research/gpu1/compare_curls.py`, `tools/research/p20/curl_band.py diff`):

| Pair | Angle | Joint moment | Pull | Activation | Surface | End of the hold (mean from 1.5 s) |
|---|---|---|---|---|---|---|
| **GPU against CPU** (this lane) | **0.438°** | **0.497 N·m** | **36.8 N** | **0.051** | 28.1 mm | +0.035°, +0.032 N·m |
| CPU (this lane) against T23's recording | 0.238° | 0.374 N·m | 44.9 N | 0.070 | 20.1 mm | +0.050°, −0.008 N·m |
| GPU against T23's recording | 0.397° | 0.568 N·m | 26.7 N | 0.059 | 29.0 mm | |
| The CPU's own spread, a perturbed shift against the default (GPU4, SOLVE1) | 0.438° | 0.496 N·m | 30.3 N | 0.047 | 12.4 mm | +0.012°, −0.031 N·m |
| The CPU against itself, other pairs of SOLVE1's runs | up to 1.16° | up to 1.36 N·m | up to 38.6 N | up to 0.107 | 9.8–23.5 mm | up to +0.096°, −0.048 N·m |

**Reading (judgement).** The GPU curl is as far from this lane's CPU curl as the CPU's perturbed run was from its default in angle and moment (equal to the third digit), a little beyond it in pull (36.8 against 30.3 N, inside SOLVE1's CPU pairs, up to 38.6 N) and activation (0.051 against 0.047, inside 0.107); the largest surface difference, 28.1 mm, is above any CPU pair measured before (23.5 mm), and the CPU's own run lies 20.1 mm from T23's. Both pass every check with the same margins; the work balance closes to 0.0002 J on both; the ledger's residual lies within the CPU's own range (−0.03 to −1.25 J, SOLVE1). There was no perturbed CPU run on this base (one would have cost another three hours of the machine); the spread is the earlier rounds'. **The GPU curl holds the claim and the checks as the CPU's does, within the CPU's measured run-to-run spread except the one surface figure** (1.1, next).

### 1.1 The one exception: where the surfaces differ by 28 mm

The largest distance between the same surface vertex of two recordings was located body by body and frame by frame (`target/gpu7/surface_where.py`, `body_trace.py`, from the `.kenrun` files; no new run). Largest per body, with the share of the body's vertices beyond 10 mm in that frame:

| Pair | First body | Second | Third |
|---|---|---|---|
| GPU against CPU | **short head of biceps 28.1 mm** (t 0.85 s; 385 of 1,192 vertices beyond 10 mm, median 7.0 mm) | brachioradialis 16.8 mm (0.55 s) | long head of biceps 9.4 mm |
| CPU against T23's recording (CPU; since T23 the biceps heads' and triceps long head's measured origins, and an older solver path) | ECRB 20.1 mm (0.90 s; 526 of 3,464, median 4.0) | brachioradialis 17.3 mm (0.50 s) | short head of biceps 13.1 mm (0.80 s, the same vertex region) |
| GPU with covering against CPU | brachioradialis 31.6 mm (0.70 s; 861 of 1,359, median 14.5) | triceps medial 14.3 mm | short head of biceps 13.1 mm |

The short head of biceps, largest and median distance per frame:

| t (s) | 0.60 | 0.70 | 0.80 | **0.85** | 0.90 | 1.00 | 1.10 | 1.20 | 1.25 | 1.35 | end (1.70) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| CPU against T23 | 7.0 / 2.0 | 6.0 / 2.0 | 13.1 / 4.5 | 10.8 / 2.8 | 10.7 / 2.8 | 7.6 / 1.9 | 7.4 / 1.5 | 8.5 / 1.7 | 8.4 / 1.8 | 8.9 / 1.7 | under 7.2 |
| GPU against CPU | 2.9 / 0.5 | 8.2 / 2.1 | 16.3 / 4.0 | **28.1 / 7.0** | 20.4 / 6.9 | 17.2 / 4.4 | 18.7 / 4.2 | 17.5 / 3.1 | 5.5 / 1.1 | 6.5 / 1.2 | under 7.2 |
| GPU with covering against CPU | 6.1 / 2.0 | 7.3 / 2.3 | 13.1 / 4.1 | 4.4 / 1.8 | 5.1 / 1.8 | 2.7 / 0.9 | 3.0 / 0.8 | 3.5 / 1.0 | 3.4 / 0.9 | 3.4 / 1.0 | |

**What it is.** It is not one vertex. During the fast part of the move (0.70–1.20 s, 64–108°; the elbow angles within 0.44° of each other, which moves the belly by under 2 mm) the whole short head of biceps lies up to 28 mm from the CPU's: a third of its surface more than 10 mm away, mostly its belly in the upper arm (y ≈ 1,170–1,190 mm). In the hold, from 1.25 s, it is back within a few millimetres, as are all ten bodies (under 7.2 mm at the end). This body is held more loosely than any other: one tethered point on the long head (0.1 cm²), none on brachialis, and otherwise only the sleeve of fascia. All three runs end with the same shortening (52.2–52.8 mm), the same tether slip (8.7–9.5 mm) and the same sleeve slip (68.4–69.5 mm). The CPU's run against T23's (a CPU run of the model before the measured shoulder origins, so not a pure CPU pair) shows the same kind of difference, on other loosely held bodies: ECRB and brachioradialis by 17–20 mm, with whole regions moved. The same vertex region of the short head of biceps differs by 13 mm there too. The second GPU run (covering on: the same kernels, another path) keeps the short head within 13 mm of the CPU's and moves brachioradialis 32 mm instead.

**Judgement.** This is **path scatter in loosely held bodies, not a defect of the GPU back end.** The evidence:

- every piece of the GPU's evaluation is tested against the CPU's to round-off (sections 3.5 and 6, GPU1–GPU6);
- another GPU run of the same code does not repeat it;
- the CPU's run against T23's moves other bodies by the same order, and SOLVE1's pure CPU pairs differed by up to 23.5 mm;
- the difference is transient and closes in the hold;
- every check and balance is the same.

It sets the GPU apart from the CPU only on a measure of which a handful of CPU pairs have been taken (9.8–23.5 mm, SOLVE1; 20.1 mm here). Those pairs say the bound is not yet known; P20's band does not include surfaces. **It blocks nothing.** No test or claim reads the surfaces' transient. The committed recording is the CPU's, and the curl's checks (penetration, overlap, work, ledger) pass on the GPU run. One GPU curl with a perturbed shift (about 40 minutes) would add a GPU pair. It would not settle the CPU's surface spread, which needs several CPU curls (about 3 hours each). Not run.

**Counts.** The two back ends now take nearly the same path's work: 14,113 against 14,984 iterations, 24,055 against 24,677 factorisations. T23's curl took 24,403 iterations; the tangent prediction (SOLVE1), the skipped shifts (SOLVE2, now the default) and SOLVE2's trials without the stiffness bring the CPU's to 0.61 of that (the model also changed since T23: the biceps heads' and triceps long head's measured origins, `5ccc78d7`, and pectoralis major's fans, `e16673d5`), and its steps' time to 0.71 (9,711 against 13,765 s, at a heavier load).

**Re-recorded.** `models/arm/recordings/elbow-curl.kenrun` is now the CPU curl's recording (35 frames, 3,212,313 bytes); the tests that read it are in section 9.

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

## 7. GPU5's covering options on the whole curl (task 6)

GPU5 built two options, off (GPU5, section 2): `KENOMA_CUDA_COVER=on` has the device contact flag the items within 1 mm of pressing and lays their blocks into the pattern, so an item that starts pressing needs no new layout or analysis; `KENOMA_CUDA_SHARE=on` lets a pattern made for the same held coordinates serve every solver, the predictor's included. The GPU curl was run again with both on, straight after the default one (16:13 end; load 5–7 rising to 20–23 in its last ten minutes, another repository's build).

| | GPU, default | **GPU, covering on** |
|---|---|---|
| Claim | MET: peak 110.0°, end 0.05° off | **MET**: peak 109.9°, end 0.10° off, still turning at 0.020 rad/s |
| Stray: lead-in; from the move's start | 1.63°; 1.48° | 1.64°; 1.62° |
| Contact: into bone; kept pairs; surfaces | 0.40; 0.73; 0.81 mm | 0.40; 0.73; 0.85 mm |
| Work unaccounted; ledger residual | −0.0002; −0.607 J | −0.0002; −0.421 J |
| Iterations; factorisations; failed shifts | 14,113; 24,055; 7,858 | 14,590; 24,193; 7,919 |
| Line-search trials | 46,499 | 59,289 |
| Layouts; analyses on the device | 2,372 in 82.7 s; 3,850 in 134.6 s | **555 in 26.3 s; 1,087 in 42.4 s** (covers made 427 in 13.6 s) |
| Factorisations' device time | 384.0 s | 356.0 s |
| All kernels | 566 s | 618 s |
| Curl's steps; whole run | 2,257 s; 2,367 s | 2,361 s; 2,469 s |
| Card busy (mean of 1 s samples) | 52 % | 46 % |

Largest differences over the frames, against the CPU curl: **0.464°, 0.327 N·m, 31.6 N, 0.053, surface 31.6 mm; end of the hold −0.190°, −0.046 N·m** (the default GPU curl: +0.035°, +0.032 N·m). Against the default GPU curl: 0.662°, 0.629 N·m, 53.1 N, 0.073; against T23's recording 0.615°, 0.333 N·m, 58.5 N, 0.103.

**Reading (judgement).** The covering does what it was built for: 0.23 of the layouts and 0.28 of the analyses, about 150 s of work saved over the run (6 %). This run's path then took 28 % more line-search trials, which cost more than that; one run each cannot say whether that is the covering or the path's scatter. Its transient is inside the CPU's measured pairs (angle, moment, pull and activation), but the hold ends 0.19° below the CPU's, beyond the end departures measured between CPU runs (up to 0.096°, SOLVE1), and the largest surface difference, 31.6 mm, is the largest yet. **Recommendation: leave both off.** The saving is smaller than one run's scatter, and the end of the hold is the one figure that moved beyond the CPU's own range. A decision to turn them on would want several runs each way.

## 8. The speed, against the CPU and the owner's ten times

**The whole curl** (section 1; the CPU at load 6–19, the GPU at 3–12, so the CPU's seconds are if anything high):

| | CPU | GPU | Ratio |
|---|---|---|---|
| The curl's 340 steps | 9,711 s | 2,257 s | **4.3×** |
| Per iteration of the steps | 648 ms (14,984) | 160 ms (14,113) | **4.05×** |
| First balance | about 240 s (3,094 s less the 2,854 s stopped) | 37 s | about 6.5× |
| Whole run | 10,390 s (without the pauses) | 2,367 s | 4.4× |

GPU6 measured the CPU's iteration at 587 ms on the 12 steps (GPU5's run) against 251 ms on the card (2.3×); on this lane's setup and 12 steps the card's iteration went from 207–219 ms (the base, load 6–14) to 164–177 ms (`prof-k2`, the brick kernels) and its kernels from 72 to 35–40 ms an iteration (`k2`, `k5`).

**Where the GPU curl's time goes** (whole run, 2,367 s; device clocks and host phases, `curl-gpu.log`):

| Part | Time | Share of the run |
|---|---|---|
| All kernels on the card (26; the device's own time) | 566 s | 24 % |
| — the brick family: fibre laws, Prony laws, positive part, brick responses and points, Voigt | 337 s | 14 % |
| — contact: blocks, forces, obstacles, tethers, planes, reductions | 210 s | 9 % |
| cuDSS: analyses 3,850; factorisations 25,591; solves 61,464 | 135; 384; 61 s | 25 % |
| Host: held planes; pressure updates | 109; 166 s | 12 % |
| Host: the work before the responses; the terms and sums; contact plans | 147; 96; 104 s | 15 % |
| Mean utilisation of the card (1 s samples) | 52 % | |

**Ten times: not reached (judgement on the measured parts).** The card is about four times the CPU over the whole curl, up from 2.3× per iteration in GPU6's 12 steps. Ten times would need an iteration of about 65 ms; the factorisations alone take about 26 ms an iteration (384 s over 14,113 iterations and the setup's), the kernels about 38 ms, and the host's phases that stand between them about 40 ms. None of the three is now dominant, so the next factor needs all three: fewer or cheaper factorisations (the shift ladder's failed tries are 7,858 of 20,651, 38 %); the contact plan kept on the device (section 5); and the host's planes and pressure updates, 12 % of the run, moved or overlapped.

## 9. Tests and checks

- **Workspace, no `cuda` feature** (`measure`, `biomech/parallel`, after the curl was re-recorded): **1,613 passed, 82 failed, 160 ignored**.
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`**: **1,624 passed, 82 failed, 160 ignored**. The 82 failures are the same tests by name in both runs (`target/gpu7/ws-off.failed`, `ws-cuda.failed`). They are the base's measured comparisons and chapter-number tests: GPU6 counted 82 with the feature after own-mesh stage 11. Among the tests that read the committed curl, those failing are the Naito and Grinspan ratio comparisons of the line model (`flexor_sharing`) and Mihata's ulnar comparisons (`nerves`, motions set on bones). Neither reads the recording. Every test that does read it passes: `passive_range`, `bone_strain`, `nerves`' committed motions and tissue bed, `curl_export`, `tissue_muscles`' recording check, `kenoma_desktop` `replay`. No window needed re-pinning, and no test was changed.
- **The lane's own tests** (feature on, on the card): `tissue_cuda_bricks.rs` 6 (with `kernel_forms` and the viscosity), `tissue_cuda_contact.rs` 2, `tissue_cuda_outside.rs` 1.
- **Byte for byte:** the setup and 12 steps with the merged plans' check, 28 of 28 state files (section 5); with `KENOMA_CUDA_VOIGT=off`, `prof-k2`'s path (section 6).
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without features is clean once `Voigt::point_rates`, used only by the CUDA back end, was put behind `cfg(feature = "cuda")` (it failed as dead code before). `biomech`, `biomech_cuda`, `biomech_arm` and `kenoma_desktop` with `biomech/cuda`, `biomech/parallel` and `kenoma_desktop/cuda` are clean too.
- **Other checks:** `cargo check -p biomech --target wasm32-unknown-unknown` is clean. `arm_builder --check` and `--volume --check` pass. `python3 tools/book/sources.py check` reports 2,679 sources ok. `./book/build.sh` built, with the base's three warnings: mdbook-katex's version note, an unclosed `<run>` in `appendix/sources.md`, and the search index's size. `node tools/labcheck/labcheck.mjs` checked 113 laboratories, 0 failed. The chapter quote test of `arm/nerves.md` (`biomech_labs` `arm_nerves`) passes after that chapter's edit. No proofs touched.
- **Not run:** a perturbed CPU curl on this base (section 1).

## 10. Sources

- `golub-van-loan-2013` (registry `reference/sources/solver-performance.toml`): the parallel (round-robin) ordering of Jacobi's method for the symmetric eigenproblem, used by `positive_part_shared` (section 3.3); its notes now name GPU7's use.
- The material laws, contact and viscosity on the card are the CPU's, cited where the CPU path is (`book/src/solving/back-ends.md`); this lane added no model value and no source.
