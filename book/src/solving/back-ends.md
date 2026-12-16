# Two back ends: CPU and CUDA

**The question.** The desktop simulator can solve the arm's tissue on the computer's processor or, where an NVIDIA graphics card is present, partly on the card. What runs where, what travels between them, how alike are the two answers, and how is a run on the card judged when the two can never agree to the last digit?

A **back end** is the part of the program that does a solve's arithmetic ([Solving many equations at once](linear-systems.md#on-the-cpu-or-on-the-gpu)). The simulator has two. The **CPU back end** is the reference: every result in this book was first made with it. The **CUDA back end** runs much of the same arithmetic on the card, through NVIDIA's CUDA platform. In the language of graphics programming the card is the **device** and the processor with its memory is the **host**; a small program the card runs on thousands of threads at once is a **kernel**.

By the end you will be able to say which parts of a Newton iteration run on each, what crosses between them each iteration, which numbers the card reproduces to the last digit and which only to rounding (and why), how a whole run on the card is judged, how to switch the card on, and why it is not yet ten times faster.

The measurements are from lanes GPU1 to GPU9, 30 November to 12 December 2026 (`reports/gpu1-cuda-solver.md` to `reports/gpu9-transfers.md`), with the counts of the solver and tendon rounds SOLVE3, T26 and T27 that ran on both back ends (12–13 December). They were made on an Intel Core Ultra 9 275HX with 24 threads at 45 W, shared with other work, and an NVIDIA GeForce RTX 5090 Laptop GPU with 24 GB (GPU1, introduction).

## One seam, two places

The two back ends share everything above two functions. The Newton search, the line search, the stopping tests, the contact updates, the skeleton and the controller are one piece of code, and they see the same matrix type and the same evaluation whichever back end produced them.

- **The factorisation** (`direct.rs`, `DirectSolver`): faer on the CPU ([faer 0.24](../appendix/sources.md#faer-0.24)), cuDSS on the card ([cuDSS 1.0](../appendix/sources.md#cudss-1.0)). Both are sparse Cholesky in 64-bit numbers, and both report a matrix that is not positive definite, which the search's shifts depend on.
- **The evaluation** (`system.rs`, `System::evaluate_with`): the energy, the forces and the stiffness of a system of bodies. With the CUDA back end selected it goes to `system_device.rs`; below that seam the CPU code is untouched.

Small systems stay on the CPU, where the card's fixed cost per call would exceed the whole job. A system is factorised on the card from 4,000 free coordinates and assembled there from 8,000 (`KENOMA_CUDA_MIN_UNKNOWNS` and `KENOMA_CUDA_ASSEMBLY_MIN_UNKNOWNS`; both thresholds are **judged**, GPU1 and GPU2). The arm's tissue is above both; the laboratories' and the unit tests' small systems stay on the CPU in either case (GPU1, section 4).

## What runs where

As of 15 December 2026 (rounds GPU9, T27 and T30), with the CUDA back end selected, for the arm's tissue (round T30's anchor, which holds biceps's insertion over its footprint, is evaluated on the CPU under both back ends, as the ties are):

| Work | CPU back end | CUDA back end |
|---|---|---|
| Each sample point's deformation and fibre stretch | CPU, 8 threads | card |
| The arm's fibre laws (muscle bellies, tendons) | CPU | card (GPU3; the measured tendon law since T27); other fibre laws on the CPU |
| Volume laws, one per brick or aggregate | CPU | CPU, from one volume ratio a brick summed on the card (GPU9); the aggregates' vectors formed on the card (GPU9) |
| Each brick's energy, forces and 24 × 24 stiffness; the Prony laws | CPU | card (GPU2; work shared among a brick's threads since GPU7); their forces summed per node there (GPU9) |
| The Prony term's scaled fibre laws | CPU | CPU (on the card behind a switch, off; GPU9) |
| The Kelvin–Voigt viscosity of the tendon matrix in a time step | CPU | card (GPU7) |
| Contact with the bones; muscles held apart against planes; the filler's tethers | CPU | card, with a short list of pressing points made on the CPU (GPU4) |
| Interfaces on held pairings: the deep fascia's bonded and frictionless slides, the sliding pair laws | CPU | card (GPU6) |
| Interfaces whose closest point is searched in every evaluation (staged options only), sheets, ties, weight, inertia | CPU | CPU |
| Assembly and the reduction $E^\mathsf{T} K E$ | CPU | card (GPU2) |
| The matrix between uses; its shifts; its product with a vector | CPU | kept on the card (GPU3); blocks between bodies too (GPU5) |
| Analysis of each new pattern | CPU | layout on the CPU, analysis on the card |
| Factorisation and solve | faer | cuDSS |
| The search's logic, line-search decisions, contact updates, skeleton, controller | CPU | CPU |

## One Newton iteration on the card

What happens, in order, and what crosses the bus between host and device:

1. **Positions up.** The new shape goes to the card.
2. **Sample points.** A kernel works out each sample point's deformation, its volume ratio and its fibre stretch. The fibre laws are evaluated there too. The volume ratios come back, because the volume laws are still on the CPU; since GPU9 the card sums each brick's ratio, so one number a brick comes back instead of eight.
3. **Bricks.** A kernel gives each brick 64 threads, one for each pair of its eight corners, and forms its energy, forces and stiffness. Each corner's force is summed on the card; only one force per corner comes back. Since GPU9 the Prony laws' and the viscosity's forces are summed per node there as well, in the CPU's order, starting from the CPU's running total; three numbers a node come back instead of 24 a brick.
4. **Contact.** Kernels find each contact point's gap, pressure and energy, and send back one byte per point: does it press? The CPU lists the pressing points with the nodes each reaches, and the card sums their forces and blocks (GPU4). Since GPU6 the interfaces' points are among them, about 6,900 an evaluation, and the CPU makes the list while the card forms the bricks' responses.
5. **The CPU's terms.** Then the CPU evaluates the terms still on it, now chiefly the sheets, and sends their blocks up. (The Voigt viscosity joined the bricks on the card in GPU7.)
6. **Assembly and reduction.** Kernels add every block into the matrix and fold the tied nodes onto the nodes they follow. The matrix stays on the card.
7. **Shift and factorise.** The unshifted matrix is kept once; each try adds its shift there and cuDSS factorises. Only "did it factorise?" comes back.
8. **Solve.** The right-hand side goes up and the step comes back, about 0.2 MB (GPU2, section 5).
9. **Line search.** Each trial repeats steps 1 to 5 for forces only. The energies and forces come back so that the CPU can accept or reject the length.

Measured with the back end's byte counters on the curl's setup and first 12 steps, an iteration moved about 24.3 MB up and 14.6 MB back on GPU5's model, in the 12 steps (section 1.4). Averaged over the whole setup and 12 steps, GPU9 halved what comes back, from 15.1 to 7.4 MB an iteration (section 2). What still comes back is what the CPU still computes from: one volume ratio a brick for its volume laws and the fibre stretches for its Prony fibre branches, at every trial. Keeping the matrix on the card cut what came back from 21.1 to 6.6 MB an iteration (GPU3); contact on the card then sent the blocks between bodies back again, and GPU5 kept those on the card too. Neither change moved the time per iteration by more than about 1 %, and GPU9's halving of the bytes saved time only with the serial work around the copies ([Making the solver efficient](efficiency.md#keeping-the-data-on-the-card)): the bus is not the bottleneck.

## Determinism: the same run twice

Each back end repeats itself exactly. Run twice on the same machine, the same back end writes the same files to the last digit.

- **On the CPU**, threads each form their own part and the parts are added in a fixed order. Three CPU runs of the curl's setup and first 12 steps were identical (GPU1, introduction).
- **On the card**, nothing is added with atomic operations, whose order depends on which thread arrives first. Every sum is a gather, one thread per entry, adding its parts in a fixed order, and cuDSS runs in its deterministic mode (GPU1, section 1.3; GPU2, section 1.2). Builds of the GPU path that differed only by an exact rearrangement wrote the same 28 state files of the curl's first 12 steps (GPU2, section 2.2).

**The CPU path is unchanged by the CUDA code.** Every GPU lane built the simulator with and without the `cuda` feature, and with it but the CPU selected, and compared the curl's setup and first 12 steps with the base's own binary: 28 of 28 state files the same to the last byte (GPU1, section 2.1; GPU2, section 2.2; GPU3, section 4.2; GPU4, section 5; GPU5, section 6; GPU8, section 3).

## The two back ends against each other

The card was written to repeat the CPU's arithmetic: every sum in the CPU's order where the design allows, in 64-bit numbers, and compiled without **fused multiply-adds**, which would round a product and a sum once instead of twice (`--fmad=false`; [NVRTC 13.2](../appendix/sources.md#nvrtc-13.2)). Each piece was then compared with its CPU form, in tests that need the card and pass, saying why, on a machine without one.

| Piece | Agreement with the CPU | Why not exact, where it is not | Round, test |
|---|---|---|---|
| Shifting the matrix on the card | to the last digit | | GPU2, `a_shift_on_the_device_is_the_shift_on_the_host` |
| The matrix kept on the card: products, largest diagonal, shifts | to the last digit | | GPU3, `resident_operations` |
| Blocks between bodies kept on the card | to the last digit | | GPU5, `tissue_cuda_outside` |
| Contact with the bones; muscles against planes | to the last digit: energy, every force, every block | | GPU4, `tissue_cuda_contact` |
| The filler's tethers | forces within 1.0 × 10⁻¹⁶ of the largest, blocks within 1.6 × 10⁻¹⁶ | the card's `tanh`, `exp` and `log1p` | GPU4 |
| The arm's fibre laws | energy equal; forces within 6.9 × 10⁻¹⁶, stiffness within 3.6 × 10⁻¹⁶ of the largest | the card's `exp`, `sinh`, `log1p`, `hypot` | GPU3, `the_gpu_evaluates_the_belly_and_tendon_laws_as_the_cpu_does` |
| One evaluation of a muscle bar's bricks | energy equal; forces within 8.3 × 10⁻¹⁷, stiffness within 1.3 × 10⁻¹⁴ of the largest | the card's own fixed order of sums; the Prony stiffness's central differences multiply a rounding difference about 10⁶-fold | GPU2, `tissue_cuda_bricks` |
| Contact blocks spread over the free nodes | within 10⁻¹⁴, relative | each point's block is spread on its own, where the CPU spreads their sum | GPU4 |
| One linear solve, cuDSS against faer | 1.0 to 3.1 × 10⁻¹³, relative | each library eliminates in its own order | GPU1, section 2.2 |
| Interfaces on held pairings | to the last digit; the loose tissue's shear to a few parts in 10¹⁶ | | GPU6, section 2 |
| The tendons' Kelvin–Voigt viscosity | within 2 × 10⁻¹⁶ of the largest entry | | GPU7, section 6 |
| Node sums, volume ratios, the aggregates' vectors | to the last digit | | GPU9, `tissue_cuda_transfers` |
| The measured tendon law, in the toe and beyond, with its Prony branches | within 2.8 × 10⁻¹⁶, relative | the card's `expm1`, as for the other laws (**judgement**) | T27, `the_gpu_evaluates_the_toe_linear_tendon_law_as_the_cpu_does` |

The functions `tanh`, `exp`, `log1p` and their kin are worked out on the card by NVIDIA's own routines and on the CPU by the system's maths library. Each is accurate, but they may differ in the last binary digit, one **unit in the last place** (GPU3, section 1.2; GPU4, section 2.3). Every other operation of these kernels repeats the Rust's, in its order. So the laws that call such functions agree to that digit, and the rest to the digit.

Where agreement is not exact, the tests assert a bound well above what was found and well below anything that matters: 10⁻¹¹ of the largest entry for the bricks (10⁻¹⁰ with the Prony laws), 10⁻¹³ for the tethers, 10⁻¹² for the spread blocks.

## Judging a whole run

A difference of 10⁻¹⁶ in one evaluation does not stay that small over a curl. The searches stop at slightly different shapes, the paths part, and by the settling the two runs differ by tenths of a degree, exactly as two CPU runs do when one solver constant is changed by one part in 10⁵ ([When two runs disagree](two-runs.md)). So a run on the card is not judged frame by frame against the CPU's. It is judged against the CPU's own spread, measured on the same base: a second CPU run with the shift changed from 100 to 100.001 N/m, which is physically nothing.

Largest differences over the curl's 35 frames (elbow angle; joint moment; any muscle's pull; any activation):

| Round, base | The card against the CPU | The CPU against itself |
|---|---|---|
| GPU1, factorisation on the card | 0.43°; 0.46 N·m; 21.6 N; 0.043 | 0.37°; 0.85 N·m; 27.5 N; 0.060 |
| GPU2, assembly on the card | 0.70°; 0.85 N·m; 42.7 N; 0.095 | 0.83°; 0.95 N·m; 36.9 N; 0.086 |
| GPU3, matrix kept on the card | 0.61°; 0.60 N·m; 40.3 N; 0.037 | 0.41°; 0.64 N·m; 45.2 N; 0.047 |
| GPU4, contact on the card | 0.27°; 0.43 N·m; 30.6 N; 0.035 | 0.44°; 0.50 N·m; 30.3 N; 0.047 |
| SOLVE1, the new default | 0.89°; 1.42 N·m; 36.5 N; 0.107 | 1.06°; 1.16 N·m; 27.7 N; 0.067 |
| GPU7, `shift-certify` on, the brick kernels shared out | 0.438°; 0.497 N·m; 36.8 N; 0.051 | no perturbed run on this base; GPU4's and SOLVE1's 0.438°; 0.496 N·m; 30.3 N; 0.047 |

On every base the card's run differs from the CPU's by about as much as the CPU's two runs differ from each other: sometimes a little more on one measure, sometimes less. In SOLVE1's row both numbers are against the one new CPU run that left the others for a quarter of a second in the settling; against the old default's runs the card's new run lay 0.14 to 0.44° away (SOLVE1, section 3). Every card run met the curl's claim, closed its work balance to 0.0002 J or better and closed its energy ledger within the CPU runs' range. GPU7's is the last whole curl run on both back ends; the model has changed twice since (rounds T26 and T27), and each new recording was made on the CPU only. With two CPU runs a side the band is not calibrated, so "within the spread" is a **judgement**, not a pass.

**A contact check that failed on the card.** GPU3's two card runs pressed one kept pair of muscles 1.23 mm into each other, over the 1 mm limit, where both its CPU runs passed. GPU4 traced it (section 1): that check can be exceeded only when the contact pressure updates stall, and they stall on whichever path meets a point held between two faces of an edge. Over four bases the CPU failed it in 2 of 7 runs (1.30 and 1.04 mm) and the card in 2 of 7, and the same card arithmetic read 0.91 mm with the shift changed by 10⁻⁵. Nothing was loosened.

## Checking the card's work

The comparisons above test each piece once, on test shapes. Two further checks look at the card while it works on the arm (round V1).

**The CPU's audit of every accepted shape** (`KENOMA_CUDA_AUDIT=1`, off by default). A search accepts a shape in one of two ways: its largest unbalanced force on a free node is within the tolerance (10 mN on the arm), or, near a balance, its next Newton step promises less energy than the stop asks for while the force is under 1 N (the **energy stop**, [Steps near a saddle](saddles.md#what-the-arms-searches-do)). With the audit on, each shape the card accepts is evaluated once more by the CPU's own code, with the same time step's history, loads and held nodes, and the force part of the same test is made again in the CPU's arithmetic. Over the curl's setup and first 12 steps on the card, every one of the 43 accepted shapes passed: 18 balanced (largest 9.31 mN) and 25 energy stops (largest 0.598 N). The CPU's largest force and the card's differed by at most 8.1 × 10⁻¹⁵ N, the rounding of the sums. The audit took 1.6 s of the CPU in a run of 191.5 s (under 1 %), and the run's 28 state files were the same, byte for byte, as without it: it reads the shape and changes nothing. In two samples of the stretch where the curls part, the elbow brought to 87° and to 108° with the curl's activations at 0.85 and 1.10 s, all 448 accepted shapes passed, the two forces within 1.6 × 10⁻¹³ N.

This turns "the card's run lies within the CPU's spread", a judgement, into a test that each accepted shape would also have been accepted by the reference arithmetic. It does not test the energy part of an energy stop, which needs the step, nor the path between accepted shapes.

**A memory and race checker** (NVIDIA's Compute Sanitizer; [its documentation](../appendix/sources.md#nvidia-compute-sanitizer-2026)). The determinism tests cannot see a race between threads that happens to resolve the same way on every run, or a read past the end of an array that happens to find the right value. Compute Sanitizer instruments each kernel to catch both. Round V1 prepared the check: the kernels can be compiled with line information (`KENOMA_CUDA_LINEINFO=1`), a deliberately faulty kernel compiled the back end's own way serves as a positive control, and `tools/research/v1/sanitize.sh` runs the four tools over every kernel family's tests. The check has **not yet been run**. The sanitizer installed with the system is older than this card and cannot start; the current one, pinned to the CUDA 13.2 release, would not start from the checkout's folder (whose name holds a space), and running it from elsewhere awaits the owner's permission.

## Small and ill-conditioned systems

Forced onto the card below its thresholds (`KENOMA_CUDA_MIN_UNKNOWNS=0`), the workspace's tests gave three more failures than on the CPU (GPU1, section 4):

- **A tiny ringing block** must reach 2 × 10⁻¹¹ N and stalled near 10⁻⁸ N. Its matrices are not ill-conditioned (condition numbers 4 × 10³ to 7.6 × 10⁴; GPU3, section 3). The tolerance is an absolute force at the level of its forces' own rounding.
- **A strip thinner than its cubes** is genuinely ill-conditioned: condition numbers 4.0 × 10⁷ to 2.8 × 10¹⁰ (GPU3, section 3).
- **One test pins the CPU's own count** of Newton steps, a property of one back end's path.

A fourth, a 1,770-node interface asked for forces of 10⁻¹⁰ N under a penalty of 10⁹ Pa/m, stalled at 5.8 × 10⁻⁹ N with the card's assembly; the assembly's own threshold keeps it on the CPU (GPU2, section 4). None of these tests was loosened. The arm's tolerance, 10 mN, is nine orders of magnitude looser, and its matrices are larger and better conditioned (**judgement**, GPU1).

## Switching it on

- **Building.** The CUDA back end is behind the feature `cuda` of the crates `biomech` and `kenoma_desktop`, off by default. Without it the crate `biomech_cuda` is a stub whose every function reports that it was not built, and the workspace, the continuous-integration build and the WebAssembly build of the laboratories compile exactly as before. The build needs no CUDA toolkit: the libraries are loaded when the program runs ([cudarc 0.19](../appendix/sources.md#cudarc-0.19)).
- **Installing the libraries.** `tools/cuda/install.sh` fetches the pinned CUDA 13.2 libraries (the runtime, cuBLAS, NVRTC and cuDSS) from NVIDIA's own Python packages, checks each against its recorded checksum, and puts them in the checkout's git-ignored `.tools/`, about 0.8 GB, without administrator rights (GPU1, section 1.1). They are NVIDIA's proprietary libraries. They are never copied into the repository, which stays under its own open licence.
- **Choosing it.** `KENOMA_SOLVER=cuda` chooses the card for a run without a window; `cpu` is the default. The desktop application's header has a **Solver** choice beside the theme: "CPU (faer)" or "GPU (CUDA, cuDSS)". Where the card or the libraries are missing the GPU entry is greyed out, with the reason shown on hover. Asking for CUDA where it cannot run prints the reason once and stays on the CPU (GPU1, sections 1.1 and 4).
- **The kernels.** The card's own kernels are compiled once per run by NVRTC 13.2 into machine code for this card's generation (compute capability 12.0), in 64-bit numbers (GPU2, section 1.2).
- **Switches for comparison.** Each round that moved work to the card left a switch that restores the path before it. They are read once, when the program starts, and matter only with the card chosen.

  | Switch | What it restores or adds | Default | Round |
  |---|---|---|---|
  | `KENOMA_CUDA_MIN_UNKNOWNS`, `KENOMA_CUDA_ASSEMBLY_MIN_UNKNOWNS` | the smallest systems factorised and assembled on the card | 4,000 and 8,000 free coordinates | GPU1, GPU2 |
  | `KENOMA_CUDA_ASSEMBLY=off` | assembly on the CPU | on the card | GPU2 |
  | `KENOMA_CUDA_RESIDENT=off`, `KENOMA_CUDA_FIBRES=off` | the matrix copied back; the fibre laws on the CPU | on the card | GPU3 |
  | `KENOMA_CUDA_CONTACT=off` | contact on the CPU | on the card | GPU4 |
  | `KENOMA_CUDA_OUTSIDE=host` | the blocks between bodies copied back | kept on the card | GPU5 |
  | `KENOMA_CUDA_SLIDES=off` | the interfaces on held pairings on the CPU | on the card | GPU6 |
  | `KENOMA_CUDA_VOIGT=off`; `KENOMA_CUDA_PLAN=full` or `check` | the viscosity on the CPU; the contact list made afresh, or merged and checked against one made afresh | on the card; merged | GPU7 |
  | `KENOMA_CUDA_NODE_SUMS=host`, `KENOMA_CUDA_VECTORS=host`, `KENOMA_CUDA_VOLUME_RATIOS=host`, `KENOMA_CUDA_KEPT_PATTERN=off` | the forces, vectors and ratios copied as before; every pattern made afresh | on the card; kept | GPU9 |
  | `KENOMA_CUDA_PRECISION=mixed` | a 32-bit factor refined in 64 bits | **off**: about twice as slow | GPU3 |
  | `KENOMA_CUDA_BRICKS=single` (or `reference`) | the bricks' stiffness in 32 bits (or the kernels before GPU7) | **off**: no gain | GPU7 |
  | `KENOMA_CUDA_COVER`, `KENOMA_CUDA_SHARE` | one pattern a time step | **off**: within the scatter, a different path | GPU5, GPU7 |
  | `KENOMA_CUDA_PRONY_FIBRES=device` | the Prony term's scaled fibre laws on the card | **off**: not bit for bit, no gain shown | GPU9 |
  | `KENOMA_CUDA_KERNEL_PROFILE=1`, `KENOMA_CUDA_COPY_PROFILE=1`, `KENOMA_CUDA_TERM_PROFILE=1` | each kernel's time, each copy's bytes, each term's time | off; diagnostics only | GPU7, GPU8, GPU4 |
  | `KENOMA_CUDA_AUDIT=1`, `KENOMA_CUDA_LINEINFO=1` | each accepted shape tested again on the CPU; the kernels compiled with line information for Compute Sanitizer | off; checks only, the path unchanged | V1 |

  Every switch in the first eight rows gives the same answer as the default to the bit, or, where the table above says so, to rounding. The four marked **off** were measured and found slower or no faster ([Making the solver efficient](efficiency.md#what-was-tried-and-did-not-help)). The solver's own items, which act on both back ends, are listed in [What is on today](efficiency.md#what-is-on-today).

**Why 64 bits on a games card.** The card does 64-bit arithmetic at a sixty-first of its 32-bit rate: 0.75 against 46 trillion operations a second, measured (GPU1, section 1.3). It still factorises in 64 bits, because a 32-bit factor would decide the shift's "is it positive definite?" on 32-bit pivots, and because the curl's matrices are too badly conditioned for 32 bits to pay (GPU3, section 5).

## Practical limits

- **Suspending the computer.** A CUDA context, the card's record of a program's memory and kernels, is not expected to survive the computer being put to sleep reliably; the program may resume with its device lost or stalled. Lane GPU5 judged this the likely reason a GPU run seemed to hang for 86 minutes on 2 December, without proving it (section 4). Another GPU run of tissue round 25 did finish across a night's suspend (`reports/tissue-round25.md`, checks). So the advice is GPU5's: restart a long GPU run after a suspend, rather than trust it.
- **Memory.** A curl on the card used about 2.5 GB of the card's memory (tissue round 25).
- **The host still matters.** Every iteration on the card needs the CPU for its remaining terms and decisions. On a busy machine that share grows, and wall times on the card moved by a quarter with the machine's load, more than anything one round changed (GPU3, section 6).

## The bottleneck, round by round

**Where it stands (13 December 2026).** The last whole curl on both back ends, GPU7's of 9 December, ran 4.3 times as fast on the card. On the card its time was shared about equally between the card's kernels, cuDSS's factorisations and solves, and the CPU's phases between them, with the card busy about half the time (GPU7, section 8). Rounds GPU8 and GPU9 then cut the CPU's planes, pressure updates, copies and patterns, each on the same path to the bit, and on a quiet machine an iteration of the setup and 12 steps takes 124 ms, with the card busy 65 % of the time (GPU9, section 3). Ten times the CPU needs about 65 ms. The rounds that followed, SOLVE3, T26 and T27, cut the number of iterations instead, by correcting the model's tendons: on the card the 12 steps took 767 iterations on GPU9's code and 525 on today's model (T27, section 4). The sections below tell how it got there.

### On 3 December, after round GPU5

The card was mostly waiting. While a default curl with GPU5's two covering options ran on the card on 2–3 December, NVIDIA's monitor showed the program keeping the card's processors busy 7 to 26 % of the time, and the lead saw 1 to 3 % at another moment. Over 33 minutes, the program's main CPU thread used 14 minutes of processor time and one worker thread 8; the others 1.3 to 1.7 each (GPU5, section 5.3). **The card waited for the CPU.**

What the CPU was doing was above all the sliding and bonded interfaces between muscles, whose closest points are found at every evaluation. They took 25.5 s of the 26.3 s of the CPU's terms on the first balance, and the CPU's terms took 130 to 165 ms of a 365 to 410 ms iteration on the card: about a third of it, more than everything on the card together (GPU5, section 5.2). A ten-times speed-up would have needed an iteration of about 60 ms, half of what those terms alone then took.

The plan the reports left, in order (GPU5, section 5.4; GPU4, section 6; GPU2, section 5), and what became of it:

1. **The sliding interfaces on the card**: their laws and their closest points. *Done for the interfaces on held pairings in GPU6; those whose closest point is searched at every evaluation are staged options and stay on the CPU.*
2. **The CPU's other serial work**: the list of pressing contact points, the spreading and sorting of the CPU's blocks, the volume laws and Prony fibre branches still on the CPU, and the copies they need at every trial. *The contact list is kept and merged since GPU7, the planes and pressure updates cut in GPU8, and the node sums, volume ratios, vectors and patterns moved or kept in GPU9. The volume laws and the Prony term's scaled fibre laws are still on the CPU.*
3. **Then fewer iterations and cheaper bricks**: the brick kernels took 70 to 80 ms an iteration. *The brick kernels were shared out in GPU7 (72 to 40 ms an iteration of the card's work); the iterations fell with the tendons' correction in T26 and T27.*
4. **The checks a speed-up waits for**: a whole GPU curl with GPU5's covering options, the looser force tolerance's five curls, and a calibrated band of 6 to 8 default runs. *The covering options' curl was run in GPU7 and they stay off; the other two are not done.*

### After round GPU6

Round GPU6 profiled the CPU's side of a GPU iteration phase by phase (`host phases` in the work line, and the card's utilisation sampled once a second) and found the third of an iteration was **one term**: a pair of muscles held by a sliding interface on held pairings, 25 ms an evaluation, which eight threads could not share. The deep fascia's eight slides beside it cost under a second over the whole run (GPU6, section 1). Every interface law on held pairings now runs on the card, each equal to its CPU form to the last digit, or, for the loose tissue's shear, to a few parts in 10¹⁶ (section 2).

On the curl's setup and 12 steps, one after the other with the round's base (GPU6, section 4):

| | Before (GPU4, SOLVE1) | After GPU6 |
|---|---|---|
| Time per iteration over the run | 331 ms | 220 ms |
| Per iteration in the 12 steps | 389 ms | 251 ms |
| The CPU's terms' share of the run | 41 % | 8 % |
| Card busy (mean of 1 s samples) | 30 % | 66 % |

On a later base (the measured arm origins, SOLVE2), the same build with the interfaces kept on the CPU (`KENOMA_CUDA_SLIDES=off`) took 296 ms an iteration against 237 ms with them on the card: a fifth less with everything else equal, the card busy 51 % against 36 % (GPU6, section 4.1). The CPU's largest part is now the list of pressing contact points, about 8 ms an evaluation, made while the card works. The card's brick responses, its factorisations and that list now take about the same time each; a ten-times speed-up needs an iteration of about 59 ms, which the brick responses alone exceed.

### After round GPU7

Round GPU7 (4–9 December 2026) put a clock on every kernel: with `KENOMA_CUDA_KERNEL_PROFILE=1` the back end records a CUDA **event**, a timestamp the card writes when its work reaches it, before and after each launch, and prints each kernel's own time on the card. GPU6's "brick responses" had been timed on the CPU, from launch to copy back, with the CPU's contact list made in between. On the card alone, over the curl's setup and first 12 steps, the brick family took 55 ms an iteration: the Prony laws 5.8 ms a launch, the bricks 3.1 ms, and the positive part, a fallback used 171 times, 67 ms each time (GPU7, section 2).

Three kernels were rewritten so that a brick's 64 threads share its work (GPU7, section 3):

- **The bricks.** One thread had formed each sample point's stress while 63 waited, and each of the 64 threads had repeated a contraction that eight of them need. Now the eight points are formed at once and each contraction is made once and shared. Every number is formed by the same expression in the same order, only by another thread, so the result is the old kernel's **to the last bit**.
- **The Prony laws.** Every sample point's matrix and fibre responses, and the 144 finite differences and unit stresses of the matrix's stiffness, are now formed side by side; again the same bits.
- **The positive part.** Each brick's 24 × 24 matrix now sits in the card's fast shared memory with 32 threads on it, and a brick that needs its negative curvature removed is rotated twelve pairs at a time (the parallel ordering of Jacobi's method, [Golub and Van Loan 2013](../appendix/sources.md#golub-van-loan-2013)) instead of one pair at a time. The same matrix to rounding, not to the bit.

Each launch now takes 1.3 ms for the Prony laws (4.4 times faster), 1.0 ms for the bricks (2.9 times) and 23 ms for the positive part (2.9 times). The Prony laws are also launched before the CPU makes its contact list, so the card works while the CPU does. The Kelvin–Voigt viscosity of the tendons moved to the card beside them, agreeing with the CPU's to 2 × 10⁻¹⁶ of the largest entry; the CPU's terms and sums fell from 11.3 to 5.7 ms an evaluation (GPU7, section 6). And the contact list is now kept and only the rows that items starting or stopping to press reach are made again, checked field for field against a list made afresh in 2,996 cases (GPU7, section 5).

On the setup and 12 steps, one after the other on 4 December, the kernels' changes took an iteration from 207 to 164 ms (219 to 177 ms in the 12 steps), the card's own work from 72 to 40 ms an iteration (GPU7, section 3.6).

**A 32-bit stiffness, measured.** Forming only the bricks' stiffness in 32 bits, with the forces and energy still in 64 so that every balance passes the same test, halved the bricks' kernel but not the Prony laws', and the less exact matrix took 4 % more iterations. It is an option, off (`KENOMA_CUDA_BRICKS=single`; GPU7, section 4).

**The whole curl, judged.** On 9 December the default curl ran on both back ends with this round's code (GPU7, section 1). Both met the claim (the elbow at 110°, 0.01° and 0.05° off at the end) and every contact check, and their work balances closed to 0.0002 J. The card's curl lay as far from the CPU's as the CPU's own perturbed run had lain from its default: 0.44° and 0.50 N·m at most, muscle pulls within 37 N, activations within 0.05. Only the largest surface difference, 28 mm, was above any of SOLVE1's CPU pairs (24 mm), though below one perturbed CPU pair of GPU1's base (30 mm). It was the short head of biceps, which only a sleeve and one tethered point hold, lying elsewhere during the fast part of the move and back in place by the hold; CPU runs move other loosely held bodies, such as brachioradialis, as far (**judgement**: the scatter of a path, not a fault of the card; GPU7, section 1.1). The two back ends took nearly the same work: 14,113 Newton iterations on the card and 14,984 on the CPU.

| 9 December 2026 | CPU | CUDA | Ratio |
|---|---|---|---|
| The curl's 340 steps | 9,711 s | 2,257 s | **4.3×** |
| Per Newton iteration | 648 ms | 160 ms | 4.05× |

The CPU ran at a load of 6–19 from another project's builds and the card's run at 3–12, so the CPU's figure is if anything high. Of the card's run, its kernels took about a quarter, cuDSS's analyses, factorisations and solves a quarter, and the CPU's phases between them (the planes held, the pressures updated, the contact list and the sums) about a quarter more; the card was busy 52 % of the time (GPU7, section 8).

GPU5's options that lay out a step's pattern over every block that may start pressing (`KENOMA_CUDA_COVER`, `KENOMA_CUDA_SHARE`) were run on the whole curl as well. They cut the layouts and analyses to about a quarter, a saving of about 6 % of the run, smaller than the difference between two runs' paths, and the hold ended 0.19° below the CPU's, more than any two CPU runs had differed there. They stay off (GPU7, section 7).

### After round GPU8

Round GPU8 (10 December 2026) measured before it changed anything (GPU8, section 1). Two new profiles name what each copy between the CPU and the card carries (`KENOMA_CUDA_COPY_PROFILE=1`, by source line) and time the factorisations that fail apart from those that succeed. Over the setup and 12 steps the run copied 46.9 GB up and 24.1 GB back; half the bytes up were the contact list's own lists, sent whole each time though only a few rows had changed.

**The failed factorisations cost as much as the good ones.** cuDSS, NVIDIA's sparse solver, finds that a matrix is not positive definite only at the end of its factorisation, so a failed try took 15.7 ms against 16.8 ms for one that succeeds: 17 of the 45 s of factorisation. A trace of every shift ladder showed the cheap bound that rules out hopeless shifts (above, and [Making the solver efficient](efficiency.md#skipping-work-that-cannot-change-the-answer)) had not settled in three ladders of four. Forty of its steps would have ruled out three quarters of the failed tries. But one step costs about 1.7 ms on the card, a tenth of a failed try, and every longer bound measured cost more in solves than it saved in factorisations, with the answer unchanged to the bit. The bound stays as it was (GPU8, section 2).

**The planes and pressure updates.** Their energy before and after each update, which only the ledger reads, had been found by evaluating the whole system. On the card it is now the contact terms' energy alone, the only part that changes. The gaps they read are now computed on the CPU's threads, each in its own place. Over the setup and 12 steps they fell from 28 to 5 s, the path the same to the bit; only the ledger's augmentation energy moved, in its fifteenth digit (GPU8, section 3). Without the `cuda` feature nothing changed: the CPU's 12 steps wrote the same 28 files, byte for byte.

**Only what changed is copied.** The contact list's lists on the card are now updated only between the first and the last value that differ, so the card holds exactly what a whole copy would have left. The copies up fell from 45.6 to 38.0 GB (GPU8, section 4). Keeping a system's matrix plan for the next was tried too. Only 3 of 70 systems could have used it, and checking cost more than it saved, so it was dropped.

**The whole curl again.** The card's curl on this code took the same path as GPU7's to every printed digit: 14,113 iterations, the same work balance, ledger and differences from the CPU's recording. It met the claim and every check. Its planes and pressure updates took 52 and 49 s against 109 and 166 s. But the machine was busier (load 13–22 against 3–12), and every part this round did not touch slowed with it: the kernels by a quarter, cuDSS by a third. The curl's steps took 2,972 s against 2,257 s, so the gain did not show on the wall clock (GPU8, section 6). On 11 December the two codes were run in turn, three times each, on the setup and 12 steps, because a quiet machine could not be had. The median pair took 0.94 of the time before, the card's own work the same on both sides; that is the round's gain (GPU8, section 5.1).

### After round GPU9

Round GPU9 (11–12 December 2026) went after the copies themselves. GPU8's profile had shown about 24 GB copied back over the setup and 12 steps, most of it forces the CPU only added up. Each change below gives the CPU's numbers **to the last bit**: the card does the same sums in the same order. Each has a switch that restores the old copies (GPU9, section 1).

- **The node sums.** The Prony laws and the tendons' viscosity had sent back each brick's 24 forces at every evaluation, for the CPU to add into each node's total in the order of the terms. Now the CPU sends its running total up, the card adds the bricks' forces per node in the CPU's order, and the totals come back: three numbers a node instead of 24 a brick.
- **The volume laws' vectors and the volume ratios.** The aggregates' vectors are now formed on the card from what it already holds, in the CPU's order, and no longer cross. Each brick's volume ratio is summed there from its eight points, so one number a brick comes back instead of eight.
- **The fibre laws' inputs.** The activations, time steps and step-start stretches are now sent only when they have changed, bit for bit.
- **The systems' patterns.** Every system of a step had made its sparsity pattern from every brick, aggregate and term. The bodies' part, the same for every system of the same meshes, is now made once and kept. Each system adds only its terms' couplings, leaving out those that only repeat a brick. The result is the same pattern, slot for slot.

Over the setup and 12 steps the bytes copied back fell from 23.8 to 11.6 GB and those copied up from 38.0 to 36.8 GB. The run wrote GPU8's 28 state files byte for byte (GPU9, section 2). The time changed less. In four interleaved pairs against GPU8's code, the median run took 0.92 of the time before (0.95 for the 12 steps), the card's own work the same on both sides. In the one pair at a quiet load, an iteration went from 131 to 124 ms. The saving came from the patterns (2 s) and from the CPU no longer waiting for the forces it used to fetch (about 5 s). Without the patterns' change, halving the copies alone saved nothing beyond the runs' scatter. The copies were again not the cost; the serial work around them was (GPU9, section 3).

One more step is built and left **off**: the Prony term's scaled fibre laws evaluated on the card (`KENOMA_CUDA_PRONY_FIBRES=device`). It would remove the largest copy left, 5.5 GB up. But the card's `exp` and kin can differ from the CPU's in the last place, so it is not bit for bit. In one run of the setup and 12 steps it took 3 % more iterations and ended 0.0005° and 0.006 N·m from the default, about as far as the default lies from the CPU (GPU9, section 4).

### After rounds SOLVE3, T26, T27 and T30

The next three rounds changed no kernel's path. They asked why so many iterations crept ([Making the solver efficient](efficiency.md#why-the-searches-creep)), found the cause in the model's internal tendons, and corrected it. Each was measured on both back ends, in three interleaved pairs of the setup and 12 steps:

| The 12 steps, iterations | CPU | Card |
|---|---|---|
| GPU9's code and model (SOLVE3's base) | 889 | 767 |
| T26: the internal tendons' force from the fibres that have ended | 427 | 499 |
| T27: the measured tendon law, the default | 449 | 525 |
| T30: fleshy origins at their surface, exact fills, biceps's anchored insertion, the defaults | 495 | 520 |

Within each side every count repeated exactly, and so did the state after step 12. The two back ends moved alike: at step 12 the default's answer moved by about a thousandth of a degree under T26 and 0.016° under T27 on both (T26, section 5.2; T27, section 4). T27's law runs on the card in the CPU's order, within 2.8 × 10⁻¹⁶ of the CPU's (the table above). Round T30's three new defaults moved both back ends alike as well: at step 12 the answer moved by −0.013° and +0.12–0.14 N·m on each, with 1.20 and 1.19 times the factorisations (T30, section 7; two pairs on the CPU, three on the card). None of these rounds ran the whole curl on the card.

## What this page leaves out

- **Other cards.** Every number here is from one laptop card of one generation. Nothing was written for that generation's special instructions: the work is 64-bit, and each brick's share is limited by the time its many small steps take, not by the arithmetic (**judgement**, GPU2, section 1.2).
- **The browser.** The book's laboratories run on the CPU in WebAssembly, by conjugate gradients, and have no CUDA back end.
- **A profiler's view of the card.** The profiler installed on this machine could not read its own traces (GPU2, section 5), and is older than this card. The times here are the back end's own counters and timers and, since GPU7, CUDA events around each kernel; how full each multiprocessor is, and where a kernel waits, have not been measured.
- **A whole curl on the card on today's model.** The card last ran the whole curl on GPU8's code (10 December), before the tendons changed. The committed recording is the CPU's, made by round T27 on 13 December. Round T30's CPU run on its new defaults (15 December) failed its contact check and is kept as an experiment.

## Summary

- The two back ends share the search, the tests and the physics' code above two seams: the factorisation (faer or cuDSS) and the evaluation of a system. Small systems stay on the CPU.
- On the card run the bricks, the arm's fibre laws (the measured tendon law since T27), the Prony laws, the contact with bones and between muscles, the interfaces on held pairings, the tendons' viscosity, the assembly, the reduction, the shifts, the factorisation and the matrix between uses; since GPU9 the node sums, the volume ratios and the aggregates' vectors as well. On the CPU stay the volume laws, the Prony term's scaled fibre laws, the interfaces whose closest point is searched at every evaluation, the other terms, and every decision of the search.
- Each back end repeats itself to the last digit. The CPU path is unchanged, byte for byte, by the CUDA code.
- Since round V1 the CPU can audit every shape the card accepts (`KENOMA_CUDA_AUDIT=1`): on the setup and 12 steps all 43 passed the CPU's test, its forces within 10⁻¹⁴ N of the card's. A memory and race check of the kernels (Compute Sanitizer) is prepared but not yet run.
- The card's pieces equal the CPU's to the last digit, except where the card's `tanh`, `exp`, `log1p` and kin differ by one unit in the last place, where its order of sums differs, and in the factorisation (10⁻¹³). A whole run then takes another path and is judged against the CPU's own spread, which on every base it matched.
- The back end is off by default, behind the `cuda` feature, chosen by `KENOMA_SOLVER` or the Solver choice in the desktop's header; NVIDIA's libraries are installed apart and never committed. Restart a long GPU run after a suspend.
- As of round GPU5 the card was busy 7–26 % of the time, waiting for the CPU's sliding interfaces, a third of each iteration. Round GPU6 moved every interface on held pairings to the card: the card is busy about two thirds of the time and an iteration takes a third less. Ten times is still not reached.
- As of 9 December 2026 (round GPU7) the whole curl runs 4.3 times as fast on the card as on the CPU, with the same claim, the same contact checks and a path within the CPU's own spread but for its largest surface difference. The card's kernels, cuDSS and the CPU's phases between them each take about a quarter of the run, so the next gain needs all three.
- Round GPU8 (10 December) cut the CPU's planes and pressure updates to between a fifth and a third, and sends only the changed parts of the contact list. The path is unchanged to the bit on both back ends. A failed factorisation on the card costs as much as one that succeeds, and a stronger bound to skip it cost more than it saved. In interleaved pairs on the setup and 12 steps the median run took 0.94 of the time before.
- Round GPU9 (11–12 December) sums the Prony and viscosity forces per node on the card, in the CPU's order, and keeps the bodies' share of each system's pattern. The bytes copied back halved, from 23.8 to 11.6 GB, on the same path to the bit. In interleaved pairs the median run took 0.92 of the time before. The Prony term's scaled laws on the card are built and left off, since they change the path's last digits.
- Rounds SOLVE3, T26 and T27 (12–13 December) cut the iterations instead, by correcting the model's tendons: the 12 steps on the card took 767 iterations before and 525 after, and the CPU's 889 and 449. On a quiet machine an iteration on the card takes 124 ms; ten times the CPU needs about 65 ms.

**Next:** the book turns to the surfaces that bodies meet on, beginning with the triangles they are drawn with: [Even triangles](../interfaces/remeshing.md).
