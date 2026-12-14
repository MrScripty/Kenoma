# XR1: what Kenoma's solver and Rheon's can learn from each other

Lane XR1, 14 December 2026. This is a study lane: nothing was built, run or measured in either repository. Rheon was read only through committed objects (`git show HEAD:<path>`, `git log`) at its `HEAD` **`871182f`** ("docs: record the voxel validation studies and open engineering questions"). Its working tree has about 600 uncommitted entries from another session; none of them was read, so no claim below rests on uncommitted Rheon work. Kenoma was read at `8058ec98` (feature/accurate-arm-baseline).

Both repositories are Apache-2.0. Rheon code could therefore be adapted into Kenoma with its notice kept, although every proposal below assumes Kenoma writes its own.

## Summary

- **The problems differ more than the words suggest.** Rheon solves a *linear, symmetric positive definite* pressure Poisson equation by preconditioned conjugate gradients (PCG) on up to 2.1 million cells. Kenoma solves a *nonlinear, often indefinite* elasticity problem with contact, of about 12,000 unknowns, by Newton's method with a shifted sparse Cholesky factorisation.
  - In Rheon's finite-volume cut cells, a tiny cell's volume enters only the time derivative. Its pressure operator's coefficients are face areas over spacing. So small cells limit Rheon's explicit time step, which it handles by sub-stepping those cells, not by stabilising them.
  - In Kenoma, the fill fraction multiplies the stiffness itself. Small cubes therefore make nodes that move far for little energy, which is the line-search creep (T26 §7).
- **Rheon has no remedy for Kenoma's three main solver items.** Rheon has nothing for the ghost penalty, nothing for failed factorisations (it has no direct solver), and no multigrid that would pay at Kenoma's size. Its multigrid evidence is at 2.1 M cells, where Kenoma's own measurement already puts the crossover with direct factorisation at 2.5–3 mm cubes (book, `solving/multigrid.md`).
- **Rheon's transferable strengths are geometry exactness and verification practice:**
  - exact clipped cut-cell volumes and moments, with an independent closed-mesh check;
  - CUDA Compute Sanitizer runs on every new kernel;
  - CPU audits of device results;
  - counterbalanced, pinned timing with predeclared cohorts;
  - step-doubling error control.
- **Top three for Kenoma, by value for cost:**
  1. **K1:** Compute Sanitizer on the CUDA kernels.
  2. **K2:** an in-run CPU audit of every balance the card accepts.
  3. **K3:** exact clipped fill fractions and first moments for the cut cubes, measured against the sampled ones.
- **Top three for Rheon** (proposals for the lead to pass on):
  1. **R1:** judge device and method changes on transient flows against the CPU's own *self-spread*: a second run with a solver constant changed by 10⁻⁵.
  2. **R2:** profile host phases, copies by source line, and kernel times with CUDA events before cutting transfers. Kenoma found that halving the copies saved nothing.
  3. **R3:** for Rheon's planned Lagrangian solid S, use Kenoma's energy-based Newton with a Cholesky positive-definiteness test, the shift ladder, `shift-certify` and the part-by-part consistency check. Kenoma's measured negatives come with them.

## 1. What each solver is (for the mapping)

| | Kenoma (tissue) | Rheon (voxel fluid) |
|---|---|---|
| Unknowns | ~11,800 node coordinates, 8 mm cubes, 3 × 3 blocks | up to 2.1 M cell pressures (128³), scalar |
| Equation | nonlinear hyperelastic balance with fibres, contact, Prony and Voigt terms; backward Euler | linear pressure Poisson per step, symmetric positive definite (SPD) after gauge |
| Linear solve | sparse Cholesky (faer; cuDSS), shifted until positive definite | PCG with Jacobi or aggregation multigrid (CPU and CUDA) |
| Cut cells | trilinear brick weighted by `max(fill, 0.02)`; Gauss-point shares by eighth; Badia aggregation (2 face steps) | exact convex clipping; face apertures and cell volumes; no merging, no floor; small cells sub-stepped |
| Acceptance | 10 mN force test; whole runs judged against the CPU's own spread | full true residual `≤ max(1e-12, 1e-11‖b‖)`, divergence ≤ 1e-8 s⁻¹, conservation gates |
| Determinism | gathers, fixed order, `--fmad=false`; bitwise CPU path | the same: gathers, no atomic float sums, `--fmad=false` (`native/cuda/build.rs`) |

The last row is a convergent practice, not a lesson in either direction: both projects arrived at the same determinism contract independently.

## 2. Rheon techniques mapped onto Kenoma

For each technique: where it is in Rheon, Rheon's evidence, how it maps onto Kenoma, the gain expected, and a proposed round.

### 2.1 Cut-cell treatment and stabilisation

**(a) No floor, no merging; small cells sub-stepped.**
- **Where:** `docs/implementation/voxel-cut-cells.md` §"What the equations conserve" and §"Local time integration"; `src/voxel_material/transport/subcycle.rs`; commit `7c4c92d`.
- **Rheon's evidence:**
  - Its smallest wet fraction is 5.7 × 10⁻⁵ at 128³.
  - The hydrostatic pressure solve takes 54 iterations on CPU and CUDA, and buoyancy is right to 1.1 × 10⁻¹⁰ N over five intervals.
  - "The solver does not merge cells or inflate fluid volumes"; "there is no fraction cutoff or phase refill".
- **Mapping onto Kenoma:** in Rheon's integrated balance the cell volume V appears only in the time-derivative and Courant terms. The projection's coefficients are A/(ρh), so a sliver's row is small but the PCG's diagonal scaling absorbs it.
  - In Kenoma the fill multiplies the element's energy, forces *and* stiffness. A nearly empty brick's outer nodes then have almost no stiffness, and the nonlinear energy along a step is far from quadratic there (SOLVE3 §3; T26 §7.3: 63 % of rejected-step maxima sit in floor cubes).
  - That is a nonlinear, geometric problem, not a linear-algebra one. Sub-stepping, Rheon's fix for small cells, has no counterpart in a quasi-static Newton balance.
- **Gain:** none for speed or robustness directly. Rheon's choice agrees with the owner's rule against floors (`kenoma-fix-causes-not-patches`). It is a reminder that the 0.02 floor is the one place where Kenoma adds tissue that is not there (0.49 %, T26 §7.1).
- **Round:** none of its own; it feeds K3 and the ghost-penalty lane.

**(b) Resolved samples instead of sliver samples; a correction tree that prefers full cells.**
- **Where:** `docs/plans/gpu-cut-cells/issues.md`; `voxel-cut-cells.md` ("The correction tree first spans the full-volume cells reachable from its root. It attaches the remaining cells in a second breadth-first traversal").
- **Rheon's evidence:**
  - Wall shear had used the velocity sample inside a thin sliver, which "restricted the cylinder's first step to 24 microseconds". It now uses "the normal distance to a resolved sample on the fluid side", and the first 128³ steps accept 2 ms each.
  - The earlier one-pass tree gave 1.20 × 10⁻⁶ m/s spurious velocity; the two-pass tree gives < 9.86 × 10⁻¹⁰ m/s.
- **Mapping onto Kenoma:** this is the same idea as Badia's aggregation (`badia2018-aggregated-unfitted`), which Kenoma already has. Its extensions were measured and rejected:
  - three face steps left 14–53 N unbalanced at bone contact;
  - fill-0.5 roots gave back most of what tying gains (`extension.rs`; T26 §7.4).
  - Kenoma's `locate_with` already moves an embedded surface vertex to the fullest neighbouring cube.
  - Rheon adds nothing beyond what was measured there.
- **Gain:** none new. No round.

**(c) Exact clipped geometry with first and second moments, checked independently.**
- **Where:** `src/cut_cell.rs`, `src/cut_cell/clipping.rs`, `src/cut_cell/closed.rs` (commit `7c4c92d`); tests `cut_cell_geometry_contract.rs` and `cut_closed_mesh_contract.rs`.
- **Rheon's evidence:**
  - The L bracket's displaced volume of 0.08778 m³ is recovered as 0.087780000000000 m³.
  - The cylinder's integrated volume equals the analytic polygon volume to every printed digit (0.153151781764938 m³). Buoyancy agrees with it to 1.4 × 10⁻¹³ relative.
  - The tests check every cell volume and face area against independent box intersections, plus reversed winding, notches and invalid shells. Each fragment keeps its centroid and six central second moments; an octahedron's torque error was traced to centroid-only loads and fixed with them.
- **Mapping onto Kenoma:** Kenoma's fill comes from 3³ samples per cube, each corrected by the tangent plane at the closest surface point (`lattice.rs`).
  - Its test bounds the volume error by 0.05 (h/R)², which is 1.9 % at its coarsest test lattice (`tests/tissue_bodies.rs`). On thin arm muscles at 8 mm, with R a few millimetres, the bound is much looser.
  - Cubes that hold a surface vertex but no inside sample get `UNRESOLVED_FILL = 1e-9` and then the 0.02 floor.
  - The Gauss-point shares are eighths measured with 2³ samples each and floored at 0.02 of the mean (`Lattice::material_shares`).
  - Exact convex clipping of the closed atlas surface against the lattice would give each cube's exact fill and first moment. Moment-fitted shares would then follow (`muller-kummer-oberlack-2013`), and an independent check would come from the sum of fills against `TriangleMesh::signed_volume`.
  - Clipping is easier for Kenoma than for Rheon: a closed triangle surface clipped by axis planes, without phases or apertures.
- **Gain:** accuracy, with the size unknown until measured.
  - **(judgement)** Three effects are expected. Each body's volume, and so its cross-section and force, becomes exact with respect to its triangulation. The fills of the 681 floor cubes become geometric rather than sampling-limited: 113 cubes now sit below 10⁻⁴, and some may be artefacts. The shares become exact first moments.
  - Speed could follow if fewer cubes fall below 0.02, since they carry the creep. This cannot be estimated without the census.
  - It is also a prerequisite for the ghost penalty, which needs the exact set of cut faces (T26 §7.4).
- **Round (K3):** a test-only census, `measure_exact_fills`, on the ten bodies. For exact against sampled fills, report:
  - the volume error per body;
  - the distribution of per-cube fill differences;
  - the change in the count below 0.02, below 10⁻³ and below 10⁻⁴;
  - how far each cube's shares move under first-moment fitting.

  The model is not changed. Adoption follows only if the census shows a material difference, with a confirming 12-step pair on each back end.

### 2.2 Multigrid and preconditioners for cut domains

- **Where:**
  - `src/pressure/multigrid.rs`: 2 × 2 × 2 aggregation, a Galerkin coarse operator for piecewise-constant transfer, damped Jacobi ω = 2/3, coarse correction 1.6, 16 coarse sweeps, used as a PCG preconditioner;
  - `native/cuda/src/multigrid.cuh`: one thread per aggregate in a fixed child order, with no atomics;
  - `docs/implementation/voxel-128.md`;
  - book chapter 37 §37.6–37.7.
- **Rheon's evidence** (128³, mirrored case, three rotating launches per back end, 45 W laptop, other builds paused):

  | Method | PCG iterations | Median time |
  |---|---|---|
  | CPU Jacobi PCG | 1,534 | 51.2 s |
  | CPU multigrid PCG | 54 | 9.3 s (5.5×) |
  | CUDA Jacobi PCG | 1,534 | 4.62 s |
  | CUDA multigrid PCG | 54 | 3.59 s |

  CUDA multigrid was 22 % faster than CUDA Jacobi and 39 % faster than CPU multigrid. The CPU and CUDA multigrid results differ by ≤ 1.43 × 10⁻¹³ Pa.
- **Mapping onto Kenoma:** Kenoma already has a stronger algebraic multigrid: smoothed aggregation with the six rigid motions (`vanek-mandel-brezina-1996`; `tissue/multigrid/`). It also has a mixed u–p MINRES with a block preconditioner, and it measured both.
  - At 8 mm a linear solve takes 1.1 s by multigrid against 0.08 s by factorisation (14×); at 5 mm 7.3×. The crossover is estimated at 2.5–3 mm.
  - Kenoma's iterative path also cannot test positive definiteness as Cholesky does, although negative curvature in CG agreed on 140 of 142 matrices.
  - Rheon's scalar 2³ aggregation would be weaker on elasticity: no rigid modes, and the near-incompressible locking that `zhu2010-multigrid` describes.
- **One lesson does transfer.** Kenoma's multigrid *steps* ended in a different balance, 35 mm away for one body. They were inexact Newton steps with forcing η = 0.1. Rheon and McAdams et al. use multigrid only *as a preconditioner*, with acceptance by a tight true residual (`mcadams2010-multigrid`). A PCG step solved to about 10⁻¹⁰ of the right-hand side differs from the factorisation's by rounding only, like the CPU against cuDSS (10⁻¹³). Whether the arm's path then stays inside its own spread is a question no Kenoma round has asked: the comparison was made with inexact steps.
- **Gain:** negative at 8 mm (an iteration would be slower). It is only of value if the cubes are refined, R12c's projection: factorisation grows 65–100× per halving.
- **Round (K6, low priority):** only together with a refinement lane. Run the existing multigrid as a PCG preconditioner to 10⁻¹⁰ relative on the first balance's matrices at 5 and 4 mm, with Cholesky still deciding the shift. Report the time per solve against faer, and the path difference after the first balance against the CPU's own spread.

### 2.3 Warm starts

- **Where:** `docs/plans/accepted-pressure-warm-start/results.md` and `issues.md` (merged as PR 59, `e763332`).
- **Rheon's evidence:**
  - Warm-starting PCG from the last accepted pressure saved 8–15 % on localized flows, 41–55 % on changing-force flows and 63–86 % on steady ones, over full 16-step horizons.
  - A first candidate was rejected because a full-norm restart rule destroyed conjugacy under the gauge: it reached 3,000 iterations at step 1.
  - Abrupt force removal made the warm guess *slower*. Short cohorts were adverse in five of six pairs where 128-step confirmations were neutral.
- **Mapping onto Kenoma:** a direct factorisation has no initial guess to warm. Kenoma's equivalents already exist and were measured:
  - extrapolation plus the tangent prediction (SOLVE1: 0.71–0.74 of the iterations);
  - the shift bound's eigenvector carried from the last iteration (SOLVE2);
  - "remembering the last shift that worked", 0.74 of the time over 12 steps but 1.17× *slower* over the whole curl (P3).

  Rheon's adverse switch pilot and Kenoma's P3 are the same finding: a warm start that pays in a steady stretch can lose after an abrupt change, and only full horizons tell.
- **Gain:** none new for Kenoma; the evidence agrees. No round.

### 2.4 GPU data layout and kernels

- **Where:**
  - `native/cuda/src/` (`multigrid.cuh`, `cut_projection.cuh`, `cut_phase.cuh`, `cut_momentum.cuh`);
  - `voxel-cut-cells.md` §"GPU work and host checks" and §"GPU momentum comparison";
  - book chapter 37 §37.2 (the step-time accounting model and an Amdahl check), §37.10 (a resource ledger), §37.11.
- **Rheon's evidence:**
  - Structure-of-arrays stencils with implicit neighbour indexing: 80 bytes per fine cell, 64 per coarse.
  - Moving transport and pressure assembly to the card (`--cuda-bulk`) made transport 2.48× and the whole step 1.75× faster, with wall CSVs equal byte for byte. Extending it cut a further 23.5 %, in A B B A order.
  - "CUDA accelerates pressure and leaves the other timestep stages on the host" was the limit before that.
- **Mapping onto Kenoma:** Kenoma's matrix is a 3 × 3 block-sparse pattern for a direct solver, not a stencil, so Rheon's layout does not apply. Matrix-free lattice products would matter only with an iterative solver (K6).
  - The general lesson, *move the remaining host stages, not the bytes*, is the one Kenoma reached itself: GPU6 moved the sliding interfaces and halved an iteration; GPU9 halved the copies and saved about nothing.
  - Rheon's §37.2 model `T ≈ T_up + T_down + Σ(L_k + max(B/𝓑, F/𝓟)) + T_dep + T_host` is a useful frame for Kenoma's 65 ms target (GPU7 §8: kernels ~38 ms, factorisations ~26 ms, host ~40 ms).
- **Gain toward 10×:** none specific. Rheon has no technique for Kenoma's remaining host work: contact lists, sheets, volume laws, line-search decisions. Nor does it have one for failed cuDSS factorisations, which cost as much as good ones (GPU8 §2).
- **Round:** none from Rheon.

### 2.5 Recording and validation practice

**(a) Compute Sanitizer on every new kernel.**
- **Where:** `docs/plans/gpu-cut-cells/execution-ledger.md` ("Compute Sanitizer reported no errors in memcheck, racecheck or synccheck on the odd changing-reference case"); `docs/plans/voxel-wall-refinement/execution-ledger.md` (zero errors on a 16³ growth case).
- **Rheon's evidence:** a routine gate on the same RTX 5090 Laptop GPU.
- **Mapping onto Kenoma:** Kenoma has never run it. No report, script or test mentions it.
  - Three of its kernels use shared memory with 32 barriers between them: `bricks.cu` 9, `prony.cu` 19, `voigt.cu` 4. That count includes GPU7's rewrites, in which a brick's 64 threads share each point's work, and the Jacobi rotations of the positive part on a 24 × 24 shared matrix.
  - Kenoma's determinism tests (identical runs, CPU equality to the bit) cannot see a race that resolves the same way on one card, or an out-of-bounds read of memory that happens to hold the right value.
  - The tools are described in `nvidia-compute-sanitizer-2026`.
- **Gain:** robustness. It may find nothing, but a hit would be a silent fault in the default GPU path.
- **Round (K1):** run the existing CUDA unit tests that exercise each kernel family under `compute-sanitizer --tool memcheck`, `racecheck`, `synccheck` and `initcheck`, with `KENOMA_CUDA_MIN_UNKNOWNS=0` where the tests are small. The families are:
  - `tissue_cuda_bricks`;
  - `tissue_cuda_contact`;
  - `resident_operations`;
  - the fibre-law, Prony and Voigt equality tests;
  - GPU6's interface tests.

  Report every finding by kernel. First confirm that the sanitizer instruments NVRTC-compiled kernels (the part of the manual read did not say) and that its version supports compute capability 12.0. Cost: a few hours, no model change.

**(b) A CPU audit of device results.**
- **Where:** `voxel-128.md` ("A CPU-only desktop opened and audited the CUDA archive. A CPU multigrid rerun differed by at most 1.43e-13 Pa"); `voxel-cut-cells.md` (the reader "checks the recorded phase masses and aperture-weighted divergence against the reconstructed geometry").
- **Mapping onto Kenoma:** a card run is now judged against the CPU's spread, which the book calls a **judgement, not a pass** (`back-ends.md`, "Judging a whole run"). A direct test is cheap: at every balance the card accepts, evaluate the CPU back end's forces at the same state, all history included, and log the largest free-node force.
  - The test is the same one the card's search passed: ≤ 10 mN, in the reference arithmetic.
  - The CPU code is untouched below the `System::evaluate_with` seam, so the audit reuses it as it is.
- **Gain:** validation, not speed. It turns "within the spread" into a per-step pass or fail.
  - Expected cost when switched on: one CPU assembly per accepted step, about 213 ms (GPU5) × 340 steps ≈ 72 s on a curl of about 2,300 s, about 3 %.
  - Expected result: residuals at the 10⁻¹³-relative level of the evaluations' agreement, far below 10 mN. A failure would point at a term the card evaluates differently.
- **Round (K2):** a switch `KENOMA_CUDA_AUDIT=1`, off by default. Report the largest CPU-evaluated force over the setup and 12 steps on the card, and the overhead. Nothing in the path may change: the CPU's 28 state files must stay byte for byte.

**(c) Counterbalanced, pinned timing; predeclared cohorts; adverse counts.**
- **Where:**
  - `voxel-cut-cells.md`: runs in "B A A B, then A B B A" order, under `taskset -c 4` or `taskset -c 5`;
  - `voxel-128.md`: three rotating launches per back end;
  - `accepted-pressure-warm-start/results.md`: a predeclared 228-run cohort, each case reported as median change, range and adverse count out of 12, with a candidate-cold control.
- **Rheon's evidence:** its ranges are tight enough to separate a 22 % gain (3.44–3.96 s against 4.27–4.62 s).
- **Mapping onto Kenoma:** Kenoma's interleaved A B pairs under shared load scatter widely. T26's CPU 12-step ratio ranged 0.21–0.83 over three pairs, and adoption needs a margin over ±10 %.
  - A B B A order cancels a linear drift in load, which plain A B pairs do not.
  - Pinning cores reduces migration and frequency noise from other builds; it cannot stop them sharing the core.
  - The candidate binary with its switch off guards against a build or layout effect. Kenoma already does this for exact rewrites (byte-for-byte files) but not for timings.
  - Measurement bias of this kind, and reporting by median with an interval, is the subject of `hoefler-belli-2015`.
- **Gain:** fewer wrong adopt-or-reject calls. Cheap.
- **Round (K4):** a script in `tools/research/timing/` that runs a predeclared A B B A cohort, optionally pinned, and prints the median ratio, the range and the adverse count. Validate it on an A/A cohort (the same binary twice), pinned and unpinned, to measure the scatter it achieves on this machine. Following the owner's rules, it runs one build at a time and no full curls.

**(d) Step-doubling error estimates.**
- **Where:** `voxel-cut-cells.md` §"Automatic timestep selection"; `src/voxel_material/step/adaptive.rs`.
- **Rheon's evidence:**
  - A full interval is compared with two half intervals from the same accepted state, on quantities of interest (phase volume, speed, force, torque).
  - Its transient study found the stability-limited 2 ms load 28 % below the finest one. Force changes of 0.122 N and then 0.062 N on halving show first order.
- **Mapping onto Kenoma:** Kenoma's halving check is in the book for the rigid swing (`solving/trust.md`). On the arm it was done once, in round P5 on an older model: 5 against 2.5 ms moved the elbow angle by 0.85°. That is larger than the CPU and the card differ by (≤ 0.44°, GPU7) and has not been measured since.
- **Gain:** accuracy evidence. It bounds the time-discretisation error the whole-curl comparisons silently include (`thacker-2004`; `hairer-norsett-wanner-1993` for the estimate).
- **Round (K5):** at sampled steps of the current default only, following the owner's rule of sampled steps, not full curls. Take two steps in the fast part, one in the turn and one in the hold. Re-solve each from its accepted state as two half steps and report the Richardson estimates of elbow angle, moment, each muscle's pull and kinetic energy. No re-recording.

## 3. Ranking for Kenoma

Value is the expected effect on the owner's goals: accuracy first, then robustness, then speed. Cost is lane time on the shared machine.

| Rank | Proposal | Kind | Value | Cost | Backing |
|---|---|---|---|---|---|
| 1 | **K1** Compute Sanitizer on the kernels | robustness | medium (a hit would be a silent fault in the default path) | very low; no model change | `nvidia-compute-sanitizer-2026`; Rheon ledgers |
| 2 | **K2** in-run CPU audit of the card's balances | validation | medium: turns a judgement into a test | low; about 3 % when on | `thacker-2004`; Rheon `voxel-128.md` |
| 3 | **K3** exact clipped fills and moments, census | accuracy, maybe speed | medium to high, unknown until measured | medium (clipping code and a census test) | `johansen-colella-1998`, `muller-kummer-oberlack-2013`, `de-prenter-2017`, `badia2018-aggregated-unfitted` |
| 4 | **K4** A B B A pinned timing cohorts | method | medium: fewer wrong decisions | low | `hoefler-belli-2015` |
| 5 | **K5** step-doubling at sampled steps | accuracy evidence | medium: P5's 0.85° is unrevisited | low to medium (four sampled steps) | `hairer-norsett-wanner-1993`, `thacker-2004` |
| 6 | **K6** multigrid as a tight PCG preconditioner | speed at refinement only | low at 8 mm | medium; only with a refinement lane | `mcadams2010-multigrid`, `vanek-mandel-brezina-1996`, `zhu2010-multigrid` |

**Not offered by Rheon** (judgement):
- the ghost penalty, which stays T26's proposal, backed by `burman2010-ghost`, `burman2025-acta` and `badia2022-ghost-aggregation`;
- failed factorisations;
- serial host work beyond "move it";
- line-search creep;
- a route to 10× on the card.

## 4. Kenoma for Rheon (proposals only; the lead passes them on)

**R1. Judge against the solver's own spread.**
- **What Kenoma has:** a second CPU run with the shift changed from 100 to 100.001 N/m, physically nothing, gives the band that any device or method change is judged against. On five bases the card's run fell inside it (`book/src/solving/two-runs.md`; `back-ends.md`).
- **For Rheon:** its transient comparisons (Taylor–Green Re = 1600, the bracket impulses, warm-start "tighter-reference" trajectories) state agreement without such a band. For chaotic or sensitive flows, a 10⁻⁵ perturbation of a solver constant calibrates what "agree" can mean.

**R2. Profile before cutting transfers.**
- **What Kenoma measured:**
  - GPU3 cut what came back from 21.1 to 6.6 MB an iteration; time moved ≤ 1 %.
  - GPU9 halved 23.8 GB to 11.6 GB copied back and saved nothing beyond scatter, until the serial work around the copies went too.
  - The tools that found the real costs were CUDA-event kernel timing (`KENOMA_CUDA_KERNEL_PROFILE`), a copy profile by source line (`KENOMA_CUDA_COPY_PROFILE`), host phases in the work line, and card utilisation sampled each second. The card was busy 7–26 % before GPU6 and 66 % after.
- **For Rheon:** chapter 37 §37.2 states the model; Kenoma's counts are evidence that `T_host` dominates once kernels are fast. Its CUDA-pressure-only path ("leaves the other timestep stages on the host") is the same situation.

**R3. For the Lagrangian solid S (chapter 36), when it is implemented.**
- **Rheon's plan:** dense partially pivoted LU and a residual-merit gradient fallback.
- **What Kenoma would bring for a hyperelastic *energy*:**
  - Newton with Armijo on the energy and a positive definite modification of the Hessian, using Cholesky's success as the test (`nocedal-wright-2006` §3.4; Kenoma's shift ladder);
  - per-element positive-part projection (`teran2005`);
  - `shift-certify`, a Rayleigh-quotient upper bound on the lowest eigenvalue that skips shifts bound to fail: 0.76 of the factorisations on the CPU, bit-identical results;
  - the part-by-part consistency diagnostic (`KENOMA_CONSISTENCY`), which compares forces with the energy's slope and stiffness with the forces' slope along each Newton step, median agreement 3 × 10⁻⁸.
- **Measured negatives to pass on with them:**
  - chord steps saved no assembly;
  - a 32-bit factor with refinement was twice as slow at condition numbers up to 2.4 × 10⁹ (`carson-higham-2018`);
  - remembering the last shift was faster on 12 steps and slower on the whole curl.

**Further, smaller items:**
- **(R4)** Estimate condition numbers on Rheon's own water/air pressure matrices before any f32 pressure experiment (chapter 37 §37.11). Kenoma found that the condition number, not bandwidth, decided whether 32 bits paid.
- **(R5)** Count cost in units of work (iterations, factorisations, trials), and record the CPU power limit with every wall time. Rheon already reports iterations; the power limit is not recorded in its tables.

## 5. Scope and checks

- **Rheon:** read only. Every command was a `git show HEAD:<path>`, `git ls-tree`, `git log` or `git grep HEAD` against `871182f`. No file was written, built or run there; its uncommitted tree was not read.
- **Kenoma:** no build, test or simulation (study lane). Files added:
  - this report;
  - `reference/sources/xr1.toml`, with six new sources, read depths as recorded there.
- **Not touched:** the execution ledger, the roadmap and book-pass items, which other lanes are editing. The lead may add a ledger line, and K1–K6 to the roadmap's solver list.
- **Checks:** `python3 tools/book/sources.py check` (result in the hand-back).

## 6. Sources

New this lane (`reference/sources/xr1.toml`):

| Id | Read | Used for |
|---|---|---|
| `mcadams2010-multigrid` | abstract (pages 1–2) | K6, multigrid as a preconditioner |
| `johansen-colella-1998` | registry | §2.1(a), Rheon's finite-volume cut cells |
| `muller-kummer-oberlack-2013` | registry | K3, moment-fitted shares |
| `hoefler-belli-2015` | abstract (page 1) | K4 |
| `hairer-norsett-wanner-1993` | registry | K5 |
| `nvidia-compute-sanitizer-2026` | abstract (tools overview) | K1 |

Already registered and used: `burman2010-ghost`, `burman2025-acta`, `badia2018-aggregated-unfitted`, `badia2022-ghost-aggregation`, `de-prenter-2017`, `vanek-mandel-brezina-1996`, `zhu2010-multigrid`, `carson-higham-2018`, `nocedal-wright-2006`, `teran2005`, `thacker-2004`.

Rheon paths cited, all at `871182f`:
- `docs/plans/{gpu-cut-cells,voxel-wall-refinement,voxel-validation,accepted-pressure-warm-start,lagrangian-fem-book,gpu-grid-research}/`;
- `docs/implementation/{voxel-cut-cells,voxel-128,voxel-validation}.md`;
- `docs/research-book/chapters/{33,36,37}-*.md` and `docs/research-book/sources/gpu-algorithm-bibliography.md`;
- `src/pressure/multigrid.rs`, `src/cut_cell.rs`, `src/cut_cell/{clipping,closed}.rs`;
- `native/cuda/src/multigrid.cuh`, `native/cuda/build.rs`.
