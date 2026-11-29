# R12c: solvers, compute, the tissue's weight and inertia, and stress output

Research round R12, topic c, 2026-11-17. The question: how to make the tissue solve faster without giving up accuracy, what changes when the soft tissue gets its own weight and inertia, and how to read accurate internal stresses out of a solution for display. This round measures and reads. It builds nothing. No code, book, plan, issue, ledger or registry file was changed.

**Labels.**

- **Measured:** a number from this round's own benchmark (section 1.3). The logs are in the session scratch directory, `r12c/direct.log` and `r12c/cg.log`; the benchmark is the scratch crate `r12c/bench`, which depends on `crates/biomech` by path and touches no tracked file.
- **Measured (P1/P2):** a number from `reports/p1-solver-performance.md`, quoted with its section.
- **Computed here:** this round's arithmetic on stated inputs.
- **(est.):** this round's estimate, with its basis stated.
- **(judgement):** a reading of the evidence that no single source states.
- **Read depth** is given for each source in the Sources table. Numbers taken from sources read only as abstracts or registry records are leads, not inputs. "As quoted" means a number read in one source and attributed by it to another.

## Summary

1. **Where the time goes.** After P2 and I46, the 2 kg curl takes 994 s on 8 threads (commit `ec145f38`), or 2.9 s a step. P2's thread scaling implies that about 36 % of a 1-thread run is serial (computed here from P2.6). That serial part is the factorisation, the symbolic analysis, the additions into the matrix and the contact readings. The largest algorithmic lever is still the number of Newton iterations: before I46 that was 19.4 a step, 72 % of them with the positive stiffness (P2.7). It has not been re-counted since I46.
2. **Cost against cell size, current direct solver.** Measured on a 40 × 40 × 200 mm block of muscle with the arm's material, the factorisation grows as the number of free coordinates to the power 2.2–2.3. Halving the cell multiplies it by 65–100; assembly multiplies by about 8. Projected for the curl with today's iteration counts (est.):
   - 6 mm: about 50 min;
   - 4 mm: about 5 h;
   - 3 mm: about 21 h;
   - 2 mm: about two weeks, with a factor of about 14 GB.

   From 4 mm down, the factorisation is most of the cost.
3. **Iterative solvers.** At 8 mm they buy nothing. Block-Jacobi CG lost to the direct solver by a factor of 3–10 on every lattice measured, and drew level only at 2 mm. A multigrid whose rate does not depend on ν needs **pressure as an unknown**, a mixed u–p form (`zhu2010-multigrid`: 0.26–0.28 per V-cycle at any ν, against 0.9 at ν = 0.49 without it). No Rust crate provides one for this problem, so it would be built on the lattice. It is worth building only if cells of 4 mm or finer are wanted.
4. **Gravity and inertia.** Today the tissue has no weight. Its weight is counted in the rigid segments (de Leva masses: upper arm 1.76 kg, ulna 0.58 kg, radius 0.47 kg), and the 2 kg load hangs at the grip.
   - **Gravity is cheap to add.** It is a constant nodal load, which `minimise` already accepts. It matters for shape:
     - relaxed muscle, μ = 5.23 kPa: sag of up to millimetres (computed here);
     - fat, μ ≈ 0.5 kPa: strains of 20–50 %, so fat cannot be modelled without it.
   - **Inertia is small for this curl.** The curl's tissue accelerations are at most 0.14 g (computed here). The forcing frequency, ≤ 2 Hz, is far below the tissue's measured 13–14 Hz wobble (`pain2002`), so the quasi-static model is valid to a few per cent of an already small inertial load.
   - **Inertia is cheap in compute:** a lumped mass term on the diagonal, M/Δt² ≈ 20 N/m per node at 5 ms, about half the cell's shear stiffness. It may even make Newton converge faster. Two conditions come with it: the tissue's mass must be taken off the segments, and the integrator must not be backward Euler if the wobble is to be seen.
5. **Stress output.** The model already has what a stress display needs.
   - **What to show:** the Cauchy stress σ = J⁻¹ P Fᵀ at the Gauss points, split into the fibre stress (active and passive), the hydrostatic pressure and the deviatoric part.
   - **Recovery:** the element-constant Q1/P0 pressure must be averaged to nodes, which also removes any checkerboard. The deviatoric stress needs superconvergent patch recovery (SPR).
   - **Error map:** the Zienkiewicz–Zhu indicator then shows where 8 mm cells are too coarse.
   - **Choice of measure:** von Mises stress is a poor measure for nearly incompressible tissue (judgement). Fibre stress, fibre stretch, along-fibre shear and pressure are the measures with physiological meaning; pressure can be checked against measured intramuscular pressure.
6. **Ranked speed work** (all est.). Factors are for the 8 mm curl unless stated.

   | Rank | Work | Expected factor |
   |---|---|---|
   | 1 | Diagnose the iteration count: are the balances minima? Try the inertia shift | 1.5–3× if the iterations fall |
   | 2 | Body-wise or nested-dissection factorisation, to cut the serial part | 1.3–1.8× at 8–16 threads |
   | 3 | Adaptive steps in the lead-in and the hold | 1.2–1.4× |
   | 4 | Predictor | 1.05–1.1×, measured 1.07× in P2 |
   | 5 | For 4 mm or finer: mixed u–p with a geometric multigrid block preconditioner and inexact Newton | 2–15× against direct at 4–2 mm; none at 8 mm |
   | 6 | After 5: GPU kernels for brick evaluation and multigrid | 3–8× on those kernels |

   Projective dynamics, ADMM, XPBD and model reduction are not recommended as solvers, because each changes or loosens the answer (section 2.6).

## 1. Where the time goes now

### 1.1 The state after P1, P2 and I46

- **The solver as it is:**
  - Newton on the total potential (`crates/biomech/src/tissue/newton.rs`).
  - Each iteration assembles the exact stiffness and tries a sparse Cholesky factorisation (faer 0.24, AMD ordering).
  - When that fails, it forms the positive stiffness from the brick matrices already evaluated, each brick's 24 × 24 matrix clamped to non-negative eigenvalues (`System::positive_stiffness_filtered`, P2 C4). It adds a 1e-9 diagonal shift and factorises again.
  - The line search backtracks on the potential, or on its slope where the potential cannot resolve the step (`line_search`).
  - The symbolic analysis is kept across searches while the pattern is the same (`Factorisation`, P2 C5).
- **The element:** an eight-node brick with mean dilatation (`element.rs`, Q1/P0 in effect): the pressure is one number per brick, condensed out, so the unknowns are displacements only.
- **The material:** μ = 5,230 Pa (`eby2015`) and κ = 1e8 Pa (chosen), so κ/μ = 1.9e4 (ν ≈ 0.49997, computed here).
- **Timings:**
  - The re-recorded 2 kg curl: 340 steps in 994 s on 8 threads, 2.92 s a step (commit `ec145f38`).
  - Before I46, P2 measured 7.3 s a step in the lead-in on 8 threads and 6,594 Newton iterations over 340 steps: 19.4 a step, 4,728 of them (72 %) with the positive stiffness.
  - The iterations have not been counted since I46, which removed settling and started from overlap-free shapes. The 2.5× fall in step time suggests they fell too (est.).

### 1.2 Shares of a step

From P2.3 (exact build C1–C4, 12 curl steps, 8 threads) with C7–C9 applied afterwards:

- **Factorisation:** about 18 % of the step time (14.7 s in about 82 s), about 15 ms each, and about two per iteration whenever the exact stiffness fails.
- **Symbolic analysis:** about 6 % (5.0 s, 136 analyses, 37 ms each), redone when the set of contact blocks changes.
- **Contact readings between balances:** about 5 % (4.4 s).
- **Parallel work:** the bricks with stiffness, the positive stiffness, the forces-only trials and the reduction, now run in parallel by C2 and C6–C9.

**Serial fraction, computed here from P2.6's thread scaling.** The 12 steps took 191.2 s on 1 thread and 77.0 s on 16. Amdahl's law, 77.0/191.2 = s + (1 − s)/16, gives s = 0.36. So about 36 % of a 1-thread run is serial. That share bounds every speed-up from more threads at about 2.8×, and P2 measured 2.5× at 16 threads.

**What would matter most at 8 mm** (judgement):
1. **The number of Newton iterations per step** (19 before I46), and the 72 % of them that use the positive stiffness. Projected Newton converges linearly near the answer (`longva2023-pitfalls` §4). P1 measured 2.8 line-search trials an iteration.
   - A small 5 ms change from a balance should take 2–4 full Newton iterations if the exact stiffness were positive definite there. The block-on-a-hinge test in `motion.rs` takes 2 iterations at 2 ms and 4 at 16 ms.
   - That the arm needs about five times as many suggests one of two things. Either the balances themselves sit near loss of stability (folding near broad origins, compressed fibres, frozen contact planes), or the augmented-Lagrangian outer loop (1.43 searches a step, P2.7) restarts the search each time.
   - **This is not known.** It is the first thing to measure (section 5, rank 1).
2. **The serial factorisation and analysis.**

### 1.3 Measured here: cost against cell size

**What was run.** A scratch benchmark (`r12c/bench/src/main.rs`):

- **Body and material:** a block 40 × 40 × 200 mm, biceps-like in size and slenderness, the arm's muscle material (μ 5,230 Pa, κ 1e8 Pa, the arm's fibre law at activation 1, fibres along the long axis), both end faces held.
- **What was timed:**
  - assembly of the exact and the positive stiffness;
  - the symbolic analysis and the numeric factorisation with a solve, by the crate's own `DirectSolver`, on the positive stiffness, best of 3;
  - in a second run, the crate's block-Jacobi preconditioned CG (`sparse::conjugate_gradient`) to relative residuals of 1e-6 and 1e-10.
- **Machine:** release build, one thread, Intel Core Ultra 9 275HX (24 threads), shared at load average 8–11.
- **Size:** two runs of 1 min 40 s and about 3 min. Peak memory was 2.5 GB, at 2 mm.

**Results (measured; second run in brackets where it differs):**

| Cell | Bricks | Nodes | Free coordinates | Assembly, exact / positive (s) | Analysis (s) | Factorise + solve (s) | Block-Jacobi CG to 1e-6: iterations, s | CG to 1e-10: iterations, s | CG error against direct (1e-6 run) |
|---|---|---|---|---|---|---|---|---|---|
| 8 mm | 625 | 936 | 2,592 | 0.010 / 0.028 | 0.005 | 0.0046 (0.0039) | 733, 0.038 | 983, 0.051 | 1.3e-8 |
| 6 mm | 1,617 | 2,176 | 6,144 | 0.020 / 0.057 | 0.015 | 0.028 (0.026) | 1,138, 0.17 | 1,489, 0.23 | 1.2e-8 |
| 5 mm | 2,560 | 3,321 | 9,477 | 0.032 / 0.090 | 0.023 | 0.056 (0.051) | 1,427, 0.36 | 1,856, 0.47 | 6.3e-9 |
| 4 mm | 5,000 | 6,171 | 17,787 | 0.061 / 0.177 | 0.051 | 0.30 (0.27) | 1,906, 0.84 | 2,460, 1.04 | 5.7e-9 |
| 3 mm | 11,323 | 13,328 | 38,808 | 0.155 / 0.418 | 0.139 | 1.48 (1.13) | 2,628, 4.2 | 3,369, 5.3 | 2.9e-9 |
| 2 mm | 40,000 | 44,541 | 130,977 | 0.52 / 1.49 | 0.72 | 29.4 (22.3) | not run | not run | — |

**What this shows** (computed here from the table):

- **The factorisation grows as n^2.2–2.3** in free coordinates n:
  - 8 → 4 mm: n × 6.9, time × 64, exponent 2.16;
  - 4 → 2 mm: n × 7.4, time × 99, exponent 2.30.

  This agrees with `tests/tissue_cost.rs` (compact blocks, n^2.15 then n^2.6) and with the theory for three-dimensional lattices. Nested dissection needs O(n²) operations and O(n^{4/3}) memory (`lipton1979-nested-dissection`). faer has no nested dissection of its own and uses AMD, which on 3-D lattices does no better than that bound (judgement; P1 §9).
- **Assembly grows as n,** × 5.9–8.5 per halving.
- **Per halving of the cell,** the factorisation's share therefore grows about tenfold: from 30 % of one assembly-plus-factorisation at 8 mm to 95 % at 2 mm.
- **Block-Jacobi CG.** Its iterations grow about as 1/h: × 2.6 from 8 to 4 mm, as CG's √κ bound predicts when the condition number grows as h⁻² (judgement). Its time grows as about n^1.4.
  - It loses to the direct solver by 3–10× at 8–3 mm, at the looser tolerance.
  - The two lines cross near 2 mm (est., extrapolated: about 21 s against 22–29 s).
  - With a preconditioner whose iterations do not grow with refinement, the crossover would move to about 4–5 mm (est.).
- **CG's error was 100 times smaller than its residual** (1e-8 against 1e-6). The residual of a nearly incompressible body is dominated by its stiff, volume-changing modes, which carry little displacement (judgement). A loose CG tolerance is therefore safer for displacements than it looks. It is not safer for the pressure, which is what those modes carry.

### 1.4 Projected cost of the curl against cell size (est.)

**Model.** Per Newton iteration, today on 8 mm:
- about 0.30 s of work that grows with the cell count;
- about 0.07 s of factorisation, which grows as the factorisation ratio measured above.

These shares come from P2.3; P2's per-iteration time was about 0.37 s. Contact points are atlas vertices and do not grow with refinement. Iterations per step are assumed unchanged; the mesh-independence principle (`allgower1986-mesh-independence`) supports that for smooth problems, but contact and near-instability may not obey it. The curl now takes 994 s at 8 mm.

| Cell | Cells × | Factorisation × | Per iteration × | Whole curl, 8 threads | Factor memory (est.) |
|---|---|---|---|---|---|
| 8 mm | 1 | 1 | 1 | 16.6 min (measured) | < 0.1 GB |
| 6 mm | 2.4 | 6 | 3.1 | about 50 min | about 0.2 GB |
| 5 mm | 4.1 | 12 | 5.6 | about 1.5 h | about 0.4 GB |
| 4 mm | 8 | 64 | 19 | about 5 h | about 1 GB |
| 3 mm | 19 | 320 | 76 | about 21 h | about 3 GB |
| 2 mm | 64 | 6,400 | 1,260 | about 14 days | about 14 GB |

Round 8's estimate of 23 h for the 6 mm curl was made before P1 and P2. Below 5 mm, the direct solver decides the cost.

## 2. Options and expected gains

### 2.1 Linear solvers

| Option | What the evidence says | Expected gain here (est.) | Accuracy |
|---|---|---|---|
| **Sparse Cholesky (now)** | Measured n^2.2–2.3 (section 1.3). Indefiniteness shows as a failed factorisation, which the Newton logic relies on | — | exact to rounding |
| **Nested-dissection ordering** (METIS via `metis` 0.2, Apache-2.0, given to faer as a custom ordering) | Optimal O(n²) / O(n^{4/3}) on 3-D lattices (`lipton1979-nested-dissection`; `george1973-nested-dissection`, `karypis-kumar-1998`, both P1) | 1–2× on the factorisation at 8–5 mm; 1.5–3× at 3–2 mm (judgement: AMD and nested dissection differ most on large, compact 3-D problems) | to rounding |
| **Body-wise factorisation with a Schur complement on the contact coordinates** (P1 rank 9) | The nine bodies are coupled only by contact blocks. Each body factorises on its own thread | Moves most of the factorisation into parallel work. At 8 threads, with the serial fraction going from 36 % to about 15–20 %: 1.3–1.8× on the whole step | to rounding |
| **PCG / MINRES, block Jacobi (in the crate)** | Measured 3–10× slower than direct at 8–3 mm (section 1.3). Iterations grow as 1/h and with κ/μ (`book/src/solving/linear-systems.md`: 23× as many at muscle's κ/μ as at κ = μ) | none at ≤ 3 mm; break-even near 2 mm | to the tolerance; cannot certify positive definiteness except by the Steihaug truncation |
| **AMG on the displacement-only (condensed) system** (`vanek-mandel-brezina-1996`, P1) | Degrades as ν → ½: multigrid on a non-augmented discretisation slows to a rate of 0.9 per cycle at ν = 0.49, and AMG shows the same problem (`zhu2010-multigrid` §9.1, citing Griebel et al. 2003). `li2020-ipc` §7 found AMG uncompetitive with direct at graphics sizes (P1) | none | — |
| **Mixed u–p with a block preconditioner** (MINRES or GMRES; AMG or GMG on the displacement block; a scaled pressure mass matrix for the Schur complement) | Robust in ν for saddle-point problems with a penalty term, which the bulk modulus is here (`klawonn1998`). Used at scale for nearly incompressible, fibre-reinforced cardiac tissue: GMRES with PETSc's smoothed-aggregation AMG in a block preconditioner (`karabelas2022` §3; `augustin2016-amg`, registry). Iterations still grew: about 100 on the coarsest and about 1,000 on the finest of seven grids, summed over a loaded artery's load steps (`karabelas2022` §3.1) | Needed for any iterative method to work at κ/μ = 1.9e4. Its gain over direct appears only below 5 mm (est.) | to the tolerance |
| **Geometric multigrid on the lattice, mixed form** | The lattice is uniform, which suits geometric coarsening. `zhu2010-multigrid` augments the elasticity equations with a pressure unknown and smooths distributively, then boxwise at the boundary. Its V-cycle reduced residuals by 0.26–0.28 per cycle even for highly incompressible material, independent of resolution, against 0.9 at ν = 0.49 without the augmentation. It runs on embedded, irregular bodies, handles corotated linear elasticity by frozen coefficients, and "the effect of inertia actually improves the conditioning" (§8). `mcadams2011-skinning` used the same lattice for flesh (106,567 cells, 1–2 V-cycles per Newton iteration, 0.88 s per Newton iteration on a CPU) but states it "does not support near incompressible materials" | With rate 0.27, eight V-cycles reduce the residual by 1e-5. At 4 mm, about 8 × (2–3 fine-grid matrix-vector products) per Newton iteration instead of a 1 s factorisation: 2–4× at 4 mm and 10–15× at 2 mm on the linear solve (est.). Neither source treats the nonlinear, fibre-reinforced, contact-coupled case, so this needs a prototype | to the tolerance |
| **Rust availability** | faer 0.24 has direct solvers only (LLᵀ, LDLᵀ, LBLᵀ; P1 §9). crates.io, searched 2026-11-17, has `kryst` 4.3 (Krylov and preconditioners, 9.6 k downloads), `scirs2-sparse` 0.6, `oxiblas-sparse` 0.2, `nalgebra-sparse-linalg` 0.1, `schwarz-precond` 0.4 and `russell_sparse` 5.4 (an FFI wrapper of MUMPS and UMFPACK). None documents multigrid for nearly incompressible elasticity | A lattice multigrid would be written here. It is linear algebra but tied to the lattice. faer would serve for the coarsest-grid solve | — |

**Inexact Newton** (`eisenstat-walker-1996`, P1) applies only once the linear solve is iterative. It chooses each linear tolerance from the progress of the nonlinear residual. Typical savings are a factor of 2–3 in linear iterations over a fixed tight tolerance (est.; no source read gives a number for this class). The 10 mN force test is unchanged, so the balance is accepted by the same rule.

### 2.2 Nonlinear solvers

| Option | Evidence | Expected gain (est.) | Accuracy |
|---|---|---|---|
| **Newton with projection on failure (now)** | 72 % of iterations used the positive stiffness before I46. Projected Newton converges linearly (`longva2023-pitfalls` §4) | — | balance to 10 mN |
| **Project on demand** | Measured 1.03–1.04× on the curl; it let a point 2.31 mm into a muscle (P2.7) | none | failed the test as prototyped |
| **Absolute-value eigenvalue filter** (`chen2024-abs-eigen`) | Measured 0.56× on the curl (P2.7) | none | passed the test |
| **Trust region with the exact Hessian** (Steihaug–Toint truncated CG, `steihaug-1983`; or a dogleg on the factorised shifted matrix; `chen2024-trust-region-filter` switches between filters) | Uses the exact curvature, negative included, inside a radius. Near a minimum it is Newton with quadratic convergence; near a saddle it moves along negative curvature instead of ignoring it, which projection does not. Untested here | 1–2× if the positive-stiffness iterations are many because the balance is near a saddle; none otherwise | to tolerance; may reach another balance (I46) |
| **Shifted Newton** (K + σI, or K + σM, with σ raised until the factorisation succeeds and lowered after; Levenberg–Marquardt style; `nocedal-wright-2006` ch. 3) | One factorisation attempt mostly succeeds, so there is no second assembly. Convergence becomes quadratic as σ → 0 | 1.2–1.5×, from fewer failed factorisations and better steps | to tolerance |
| **Quasi-Newton, L-BFGS** (`liu-bouaziz-kavan-2017`, P1) | Removes stiffness assembly, but converges linearly. At κ/μ = 1.9e4 it needs many iterations | none expected | to tolerance |
| **Continuation / load stepping** | Already present: activation steps of at most 0.025 and step halving on failure (`tissue_elbow.rs`) | — | — |
| **Warm starts** | Extrapolation from the last two steps (now). Tangent predictor measured at 1.07× (P2.7). A predictor from a reduced model is section 2.5 | 1.05–1.1× | to tolerance |
| **Semismooth Newton for contact** (contact pressures as unknowns solved with the displacements, active-set; `hintermueller2002`, registered) | Replaces the outer augmented-Lagrangian loop of up to 10 searches (1.43 searches a step on average before I46) with one Newton search on a saddle-point system | 1.2–1.4× from the searches removed. It also enforces the contact constraint exactly at the points, where the penalty and augmentation allow 0.40 mm | changes the constraint's accuracy, for the better |

**On the balance reached.** Every method in this table except the shift and inexact Newton changes the search's path, and P1/P2 measured the curl landing in other balances 9–13 mm apart in surface position (I46). I46's overlap-free start removed settling, the worst case. The remaining sensitivity should be re-measured before any of these is judged (judgement).

### 2.3 Time stepping

- **Now.** Fixed 5 ms steps of velocity Verlet for the skeleton, with one tissue solve a step. A step is split where an activation would change by more than 0.025, and halved where a solve fails (`motion.rs`, `tissue_elbow.rs`). The tissue has no inertia, so its step limit is accuracy of the fibre rate and the skeleton; activation's time constant is 15 ms.
- **Adaptive steps.**
  - **How.** An error estimate per step lets the step grow where nothing changes: from step doubling on the skeleton, or from TR-BDF2's embedded estimate (`bank-1985`, already the book's integrator in `solving/stiff-steps.md`).
  - **Where steps could grow.** The plan has a lead-in, a 1.0 s move and a hold: of the 1.7 s, 0.7 s is waiting (computed here). In the lead-in and hold the target is still and activations change slowly, so steps could grow 2–4×.
  - **What limits the gain.** The tissue's search grows with the step: on the hinge block, 2 iterations at 2 ms, 4 at 16 ms and 35 at 128 ms (`motion.rs`).
  - **Expected gain: 1.2–1.4× (est.).** Accuracy is controlled by a stated error tolerance instead of a fixed step. That changes the numbers, so the claim's tolerances decide.
- **With tissue inertia (section 3).** The step also has to resolve the tissue's wobble, which the measured 13–14 Hz (`pain2002`) puts at a period of about 75 ms. At 5 ms that is 15 steps a period, enough for a second-order integrator that does not damp (section 3.5).

### 2.4 Hardware: GPU

**The GPU.** The machine's GPU is an RTX 5090 Laptop (24 GB). Spec listings, not an NVIDIA source, put its 64-bit rate at about 1/64 of its 32-bit rate: 0.5–0.7 TFLOPS against 34–45 TFLOPS (`gpu-spec-rtx5090-laptop`, lead). The CPU's 64-bit peak, a Core Ultra 9 275HX with 8 performance and 16 efficient cores and AVX2, is of the same order, about 1 TFLOPS (est.). So the GPU gains nothing on 64-bit arithmetic. It gains on memory bandwidth, and on 32-bit arithmetic where 32 bits are enough.

**wgpu.** WGSL has no 64-bit floats (`wgsl-2026`, P1). wgpu's `SHADER_F64` exists only on Vulkan (`wgpu-types-29`, P1).

**What maps well:**
- **Brick evaluation:** 3,399 independent bricks, a 24 × 24 matrix and an eigen-decomposition each. The work is regular and embarrassingly parallel. In 64 bits it gains nothing over 8 CPU threads (above). It is a fit only for CUDA (`cudarc`, P1), at the cost of tying the simulator to NVIDIA.
- **Matrix-free matrix-vector products and multigrid smoothing** on the uniform lattice. Bandwidth-bound, so the GPU's roughly 900 GB/s against roughly 100 GB/s of system memory gives 3–8× on those kernels (est.).
- **Precision.** 32-bit arithmetic is acceptable inside a preconditioner. The outer Krylov iteration, the residual and the Newton test stay in 64 bits, and a preconditioner's precision changes only the rate of convergence, not the solution's accuracy (`carson-higham-2018`, P1, for the related iterative refinement; judgement for the preconditioner case).

  A mixed u–p form also helps 32 bits. In the condensed form each brick's stiffness adds a bulk part 1.9e4 times its shear part, which leaves about 3 significant digits of the shear in 32 bits (P1 rank 13). In the mixed form the displacement block holds only shear-scale entries.

**What maps badly:** the sparse direct factorisation. cuDSS is proprietary (P1).

**Conclusion:** the GPU is worth considering only after an iterative, lattice-based solver exists (rank 6).

### 2.5 Model reduction

- **Methods.** Reduced bases, modal derivatives and substructuring (`barbic-james-2005`, `craig-bampton-1968`, P1), with cubature for the reduced forces (`an2008-cubature`). They make each solve far cheaper by limiting the shape to a subspace of tens to hundreds of modes.
- **Effect on accuracy.** The answer is then the subspace's, not the lattice's. Local effects are what reduction loses first: contact, the folding near broad origins, stresses near attachments (judgement). Used as the solver, reduction **changes the physics**.
- **Uses that keep the answer:**
  1. **A predictor:** solve the reduced problem for the step, then let full Newton finish to the same 10 mN test. It changes the path, so the I46 caution of section 2.2 applies.
  2. **A coarse space** for multigrid or a deflated Krylov method, where it changes only the rate.
- **Expected gain:** 1.1–1.5× as a predictor (est.). The predictor P2 measured gave 1.07×.

### 2.6 Projective dynamics, ADMM and XPBD: what they converge to

All three are built for speed at a fixed, small number of iterations. Since accuracy is the goal, what matters is what each gives when converged, and how fast it gets there.

| Method | What it solves | Converged answer | Rate and its dependence on stiffness | Fit for nearly incompressible, fibre-reinforced, active tissue |
|---|---|---|---|---|
| **Projective dynamics** (`bouaziz2014-pd`) | Implicit Euler for energies of the form "weighted squared distance to a constraint set". It alternates a local projection per element with a global solve of a constant matrix, factorised once | The implicit-Euler step **for that restricted energy**. The fibre law, the active stress and the force–velocity factor are not of that form | Linear (local–global is block coordinate descent). Slow for stiff, coupled constraints. `liu-bouaziz-kavan-2017` accelerates it with L-BFGS, still linearly | Poor. A volume constraint projection stands in for the bulk energy, and anisotropic active fibres must be approximated. The model is changed |
| **ADMM-PD** (`overby2017-admm-pd`) | General hyperelastic energies by ADMM splitting | The implicit-Euler step of the true energy, at full convergence | ADMM converges linearly and is known to be slow to high accuracy (judgement; the source reports fixed iteration counts) | Possible in principle. Reaching 10 mN at κ/μ = 1.9e4 would need many iterations (est.) |
| **XPBD** (`macklin2016-xpbd`) | Implicit Euler on compliant constraints, by Gauss–Seidel on the constraint equations | The paper takes K ≈ M, "which omits the geometric stiffness and constraint Hessian terms, and introduces a local error on the order of O(Δt²)". It says this does not change the solution of the fixed-point iteration. It then assumes g(xᵢ, λᵢ) = 0, true on the first iteration and small when constraint gradients change slowly, which changes the equations solved when they do not (§3–4) | Gauss–Seidel converges linearly. "XPBD does not converge faster than PBD, simply that behavior remains consistent at different iteration counts" (§6). `macklin2019-small-steps` replaces iterations by many substeps of one iteration each, effectively explicit dynamics | Poor for quasi-statics. Reaching a balance means simulating dynamic relaxation to rest, and with stiff volume constraints Gauss–Seidel stalls. At a fixed iteration count the answer depends on it |

**Assessment (judgement).** None of the three reaches a 10 mN balance of the arm's energy faster than Newton with a direct solver. Projective dynamics and XPBD also change the model. They suit an interactive preview, not the reference solution. Their one honest use here would be the predictor of section 2.5.

## 3. Gravity and inertia on the soft tissue

### 3.1 Where body weight acts today (checked in the code)

- **The tissue is massless and quasi-static.** `coupled.rs`: "The tissue has no mass of its own here (it is counted in the skeleton's segments), so the forces and moments it applies to the skeleton add up to nothing: action equals reaction". `motion.rs`: "The skeleton has inertia; the tissue has none of its own".
- **Gravity acts on the rigid links only.** `Multibody::new(&links, gravity)` (`multibody.rs` lines 236–246) takes it as an upward acceleration of the base in the inverse dynamics (line 396) and in the potential energy, `link.mass · g · com` (line 623).
- **The link masses** come from de Leva's segment fractions of the 65 kg atlas subject (`models/arm/spec.toml`, `[segments]`, `deleva1996`), with the forearm split between radius and ulna 0.45/0.55 (`malone2016`). In `models/arm/arm.json`:
  - upper arm (humerus): 1.7615 kg;
  - ulna: 0.579 kg;
  - radius: 0.474 kg;
  - hand: 0.3965 kg.

  These are whole-segment masses. They already include the muscles that the tissue bodies also model.
- **The 2 kg load** is a mass at the grip landmark, 30 mm in front of the palm (`tissue_elbow.rs`, `ElbowSettings::load`).
- **In the curl,** the shoulder is held, so the upper arm's weight and the upper-arm muscles' weight do not affect the elbow except through the forearm.
- **Modelled tissue mass** (computed here, volumes from `models/arm/tissue-report.md` at 1.06 g/cm³):
  - the six upper-arm bodies: 573 cm³, 0.61 kg, 35 % of the upper-arm segment;
  - brachioradialis, pronator teres and ECRL: 116 cm³, 0.12 kg, 12 % of the forearm.

  If the tissue is given weight, these masses must be **taken off** the segments, along with their share of the segment's centre of mass and inertia. Otherwise they are counted twice (judgement).

### 3.2 Measured tissue densities

| Tissue | Density | Source and read depth | Notes |
|---|---|---|---|
| Skeletal muscle, fresh | 1.0597 g/cm³ | Mendez & Keys 1960 (not registered: no record of it could be found), as quoted by `ward2005-density` (abstract) and used by `buchanan1995` (registered) | The value used across PCSA studies |
| Skeletal muscle, 4 % formaldehyde-fixed | 1.112 ± 0.006 g/cm³ (SE; n = 54) | `ward2005-density`, abstract | Fixed muscle is denser. The abstract warns that the wrong density or hydration gives 5–10 % errors in PCSA |
| Skeletal muscle, 37 % formaldehyde-fixed | 1.055 ± 0.006 g/cm³ (n = 54) | `ward2005-density`, abstract | |
| Adipose tissue, whole body, dissected | 0.925–0.970 g/ml | `martin1994`, abstract (6 unembalmed male cadavers) | Varies with lipid fraction (0.54–0.85) |
| Adipose tissue, arm | 957 kg/m³ (computed in R9 from `marfelljones1984`); 961 kg/m³ (`clauser1969`) | R9 (`reports/r9-fat.md` §2.2) | R9 recommends about 0.96 g/cm³ for the arm |
| Lipid | 900.7 kg/m³ | Siri constant as quoted in `levitt2007` (R9) | Lower bound for very fatty tissue |
| Fat-free mass | 1,100 kg/m³ | as above | |
| Forearm soft tissue (one man) | 1,020 kg/m³, used by the source | `pain2002`, full | A modelling value, not a measurement |
| Skin, tendon | Not read in this round | `woodard-white-1986` (registry) is the standard radiological compilation of tissue compositions and densities and should be read before a value is used | Unknown here |

For a model, muscle 1,060 kg/m³ and arm fat 960 kg/m³ are the best-supported values; the spread in the table above is about ±4 % (judgement).

### 3.3 What weight changes (computed here; order of magnitude)

**Stress from the tissue's own weight**, ρ g h:
- relaxed muscle, h = 40 mm: 1,060 × 9.81 × 0.04 = 416 Pa;
- active muscle carries up to 5.08e5 Pa along its fibres (`tissue-spec.toml`).

The weight therefore changes **fibre forces and joint moments by well under 1 %**, and A7's force claims are not affected (judgement).

**Shape.** Against the ground substance's shear modulus the weight is not small.

- **Strain scale, ρ g h / μ:**
  - relaxed muscle (μ = 5,230 Pa, `eby2015`), h = 0.05–0.1 m: 0.10–0.20;
  - fat (μ ≈ 500 Pa, R9), h = 0.01–0.025 m: 0.19–0.47.
- **Sag of a body hanging between its two ends,** treated as a shear beam (δ = ρ g L² / 8μ):

  | Body | Length | μ | Sag |
  |---|---|---|---|
  | Relaxed muscle | 0.2 m | 5,230 Pa | 9.9 mm |
  | Relaxed muscle | 0.1 m | 5,230 Pa | 2.5 mm |
  | Stretched muscle | 0.2 m | 16,130 Pa | 3.2 mm |
  | Fat layer | 0.05 m | 500 Pa | 5.9 mm |

  These are upper bounds. Real muscles rest on bone and on each other, inside fascia and skin, and passive fibre tension adds stiffness along the fibres. In the curl the humerus hangs vertically, so gravity runs mostly along the upper-arm muscles. Weight then shifts their bellies distally against their tendons rather than sagging them sideways. The forearm muscles turn through 90° against gravity during the curl, so their sag changes direction.
- **Expected effect** (judgement): millimetre-scale changes in the shapes of relaxed muscles and in where they touch. That is comparable with the 0.40 mm contact tolerance and with A8's thickness measurements, larger than the first and of the same order as the effects A8 measures. For fat it is a first-order effect: fat cannot be modelled without gravity.

**The tissue's weight also moves the load path.** Part of the forearm muscles' weight then reaches the bones through their attachments and contact, rather than at the segment's centre of mass. With 0.12 kg of modelled forearm tissue, the change in elbow moment is of order 0.12 × 9.81 × 0.02 ≈ 0.02 N·m. That assumes a 20 mm shift of where the weight acts (est.). The curl's joint force at the end is 7.2 N·m, so the change is about 0.3 %.

### 3.4 Is quasi-static valid for the curl's speeds?

**The curl's motion** is minimum-jerk over 90° in 1.0 s (`ElbowPlan`, `duration: 1.0`). Computed here:
- **Peak speed** 1.875 Δθ/T = 2.95 rad/s; **peak angular acceleration** 5.77 Δθ/T² = 9.07 rad/s².
- **Largest tissue acceleration** at 0.15 m from the elbow (bellies of brachioradialis and ECRL), from the tangential and centripetal parts over the move: 1.39 m/s², **0.14 g**. The upper-arm muscles' bodies lie on a held humerus and accelerate only near their insertions.
- **So the inertial loads are at most 14 % of the tissue's own weight,** which is itself small against the active stresses.

**Frequency.** For a quasi-static model to be valid, the loading must be slow against the tissue's lowest natural frequencies.
- **Measured:** the forearm's soft-tissue motion after palm-heel impacts had a second spectral peak at 13.4 ± 2.2 Hz (markers) and 14.1 ± 2.1 Hz (sectors), with a low peak near 3 Hz, in one man (`pain2002`, full). The shank's soft tissue rang at 14–50 Hz and the thigh's at 14–18 Hz (`pain2006`, full). Pain & Challis also quote 14 Hz for the shank (`pain2001jab`, second-hand).
- **Cross-check, computed here:** the quarter-wave frequency of a shear wave across a layer h thick, f ≈ √(μ/ρ)/(4h). With μ = 5,230 Pa and ρ = 1,060 kg/m³, c = 2.2 m/s, which gives 14 Hz for h = 40 mm and 28 Hz for h = 20 mm. At the stretched 16,130 Pa: 24–49 Hz. Activation raises μ further. This agrees with the measured 13–14 Hz.
- **The curl's forcing** has its content below about 2 Hz (est., from a 1 s minimum-jerk profile). The dynamic amplification of a single mode, 1/(1 − (f/fₙ)²), is then 1.02–1.03 at fₙ = 13.4 Hz (computed here).
- **Conclusion (judgement):** for this curl the quasi-static tissue is accurate to a few per cent of an inertial effect that is itself at most 0.14 g. That is sub-millimetre at the sags above. **Add gravity first, which is the larger effect. Inertia is not needed for the curl.**
- **Where quasi-static fails:**
  - fast or ballistic motions: elbow extension in throwing reaches thousands of degrees per second (not read here);
  - impacts and heel strike, where the forearm's soft tissue moved 1.7 ± 0.3 cm and carried 70 % of the forearm's kinetic energy in a wave (`pain2002`);
  - the "jiggle" of a relaxed belly, which is exactly the 13–14 Hz mode;
  - fat, later, which is softer still (lower fₙ).

### 3.5 How to add body forces and dynamics, and what it costs

**Gravity (body force).**
- **Equivalent nodal loads:** fₐ = ρ g ∫ Nₐ dV over the inside of each cube. On the lattice the inside fraction is the cube's `fill` (`lattice.rs`). With the trilinear shape functions over a whole cube scaled by fill, each corner gets ρ g fill V_cube / 8. Done per Gauss point with the fill weights, it is consistent with how the energy is integrated now.
- **Where it goes:** `minimise` already takes constant nodal `loads`, and loads on tied nodes are already carried to the nodes they follow (`extension.carry`). Gravity is fixed in the world, so the loads are the same in every pose.
- **Reactions:** they pass to the bones through the bound nodes and the contacts, as now. The skeleton's link masses must lose the modelled tissue (section 3.1).
- **Cost: none per iteration** (one dot product in the potential). The iteration count may change, because the tissue rests on bone and on its neighbours more.

**Inertia (dynamics).**
- **The incremental potential:** each step minimises

  Π(x) = ½ (x − x̃)ᵀ M (x − x̃)/Δt² + E(x) − f_g · x,

  with x̃ the inertial prediction. For backward Euler, x̃ = xₙ + Δt vₙ. `gast2015-optimization-integrator` calls this the optimisation form of implicit time stepping, and it is the form the rate-dependent fibre step already shares.
- **What it adds:** M/Δt² to the stiffness, which for a lumped (diagonal) mass touches only the diagonal blocks. There is no pattern change, the symbolic analysis is kept, and the evaluation gains O(n) work: negligible (est.). Velocities per node are kept as state.
- **Size of the term, computed here:** at 8 mm and 5 ms, M/Δt² = ρ h³/Δt² = 1,060 × 5.12e-7 / 2.5e-5 = 20 N/m per node. A cube's shear stiffness is of order μ h = 42 N/m and its bulk stiffness κ h = 8e5 N/m. So the mass term is about half the shear scale. It shifts every eigenvalue of the per-node stiffness up by about 20 N/m. Where the exact stiffness fails to be positive definite by less than that, Newton would take full, exact steps instead of projected ones.
  - "The effect of inertia actually improves the conditioning" (`zhu2010-multigrid` §8). Whether it removes the arm's 72 % positive-stiffness iterations depends on how negative the negative curvature is, which is not known. It can be measured cheaply: try factorising K + M/Δt² wherever K fails (section 5, rank 1).
- **Which integrator:**
  - **Backward Euler damps the wobble artificially.** Per step its amplitude factor for a mode of angular frequency ω is 1/√(1 + (ωΔt)²). For 13.4 Hz at 5 ms, ωΔt = 0.42, so 0.92 a step and 0.29 over one 75 ms period (computed here). A jiggle would be gone in one cycle, by numerics alone.
  - **Use a second-order integrator that does not dissipate:** the trapezoidal rule (Newmark average acceleration) or TR-BDF2 (`bank-1985`, already the book's). Then model the tissue's real damping as viscoelasticity, so that the damping seen is the material's. The jiggle is measured to die in about two oscillations (`pain2002`). For the curl, backward Euler is acceptable, because inertia hardly matters there.
- **Coupling to the skeleton.**
  - **Momentum through the bound nodes:** with the tissue's mass taken off the segments, the tissue's momentum reaches the bones through the reactions at the bound nodes. Those reactions then include the tissue's inertial forces, and the joint-force account (`coupled.rs`, virtual work) must include the kinetic energy.
  - **The staggered scheme:** the skeleton's explicit step uses the tissue's load from the end of the step. A partitioned scheme can go unstable when the coupled mass is a large share of the rigid mass (the added-mass effect known from fluid–structure coupling; judgement, not read here). It is 12 % for the forearm and 35 % for the held upper arm.
  - **If it goes unstable:** iterate the coupling within a step, or solve the joint coordinates in the same Newton system. Each coupling iteration costs one tissue solve, so 1–3× per step.
- **Cost:** in the best case, the same per step or less, if the mass term cuts the iterations. In the worst case 1–3×, if the coupling must be iterated (est.).

## 4. Internal stress output

### 4.1 The measures

In the element today (`material.rs`, `element.rs`, `fibre.rs`, `belly.rs`):
- **The isochoric response** gives the first Piola–Kirchhoff stress P at each of a brick's 8 Gauss points.
- **The mean-dilatation volumetric stress** U′(θ) = κ ln θ / θ, from U(θ) = (κ/2)(ln θ)² (`element.rs`), is one value per brick. The pressure is p̄ = −U′(θ).
- **No stress is output today.**

| Measure | Formula | Use |
|---|---|---|
| First Piola–Kirchhoff P | force per reference area. Not symmetric | What the element computes. Not for display (judgement) |
| Second Piola–Kirchhoff S | F⁻¹ P. Symmetric, in the reference configuration | Recovery and averaging in the reference lattice, where cubes do not move (judgement) |
| **Cauchy σ** | J⁻¹ P Fᵀ: true stress in the deformed body. Symmetric for frame-indifferent energies (`holzapfel2000`, `bonet-wood-2008`). With mean dilatation, σ = J⁻¹ P_iso Fᵀ + U′(θ) I at the Gauss point, with one U′(θ) = κ ln θ / θ per brick (positive in expansion; the pressure is p = −U′(θ)) | What should be shown, and what other models report |
| **Fibre stress** | σ_ff = a · σ a with a = F a₀ / ‖F a₀‖, split into active σ₀ a f_act f_v and passive σ₀ f_pas parts (`fibre.rs`, `belly.rs`) | The muscle's own load, in the terms of the line model and of A7 |
| **Along-fibre shear** | ‖σ a − σ_ff a‖ | Load passed between fibres and the matrix, and at aponeuroses (judgement) |
| **Hydrostatic pressure** | −tr σ / 3 | Tissue fluid pressure; can be compared with intramuscular pressure, which rises with force and is well correlated with it in biceps (`korner1984-imp`, registry) |
| **Principal stresses** | eigenvalues of σ, with directions | Tendon, ligament and capsule loads along their fibres; compression in contact regions |
| **von Mises** | √(3/2 s : s), s the deviator | The yield measure of metals. It ignores pressure, which carries most of a nearly incompressible tissue's stress, and it has no fibre direction. Not recommended as the main display for tissue (judgement); it may be shown as a deviatoric magnitude |
| Strain energy density, fibre stretch | from F | Measures of damage risk with physiological meaning (stretch and strain) |

**Contact pressures and attachment tractions** need no recovery from gradients.
- **Contact:** the augmented-Lagrangian contact pressures and penalty forces are pressures at the contact points.
- **Attachments:** the reactions at the bound nodes are the attachment forces. Reactions computed from the assembled residual are more accurate than stresses differentiated from displacements (judgement; the standard reaction argument, `bonet-wood-2008`).

These two should be displayed directly.

### 4.2 Recovery, smoothing and error indicators

**Pressure.** Q1/P0 elements can carry a checkerboard pressure mode, in which neighbouring bricks alternate in sign (`sani1981`). Volume-weighted averaging of the brick pressures to the nodes cancels that mode exactly on a uniform lattice, because each interior node touches four bricks of each sign (computed here: the 2 × 2 × 2 bricks around a node split four and four in a checkerboard). Averaging also gives a continuous field. Show the pressure averaged to nodes and never the brick values, and report the size of the checkerboard component, the difference between the two, as a diagnostic.

**Deviatoric stress.** Use superconvergent patch recovery (`zienkiewicz-zhu-1992a`).
- **The method:** fit a low-order polynomial by least squares to the Gauss-point stresses of the patch of bricks around each node, and evaluate it at the node.
- **Why it works:** gradients at certain points of an element are more accurate than elsewhere, the "optimal stress locations" (`barlow1976`). For a uniform lattice of trilinear cubes the brick centres are such points (judgement from `barlow1976`, which is for 2-D elements; to be checked on the lattice).
- **What it gives:** SPR recovers stresses one order more accurate than the raw element stresses on regular meshes (`zienkiewicz-zhu-1992a`, registry).
- **A variant suited to large strain (judgement):** recover the deformation gradient F by SPR, then evaluate the constitutive law at the recovered F. That keeps the stress consistent with the material, instead of averaging stresses that come from a nonlinear law.

**Error indicator.** The Zienkiewicz–Zhu indicator η_e = ‖σ* − σ_h‖ on each brick, with σ* the recovered and σ_h the raw stress (`zienkiewicz-zhu-1987`, `zienkiewicz-zhu-1992b`).
- **What it gives:** a map of where the discretisation is too coarse. With SPR the estimate becomes asymptotically exact as the mesh is refined (`zienkiewicz-zhu-1992b`, registry).
- **For Kenoma:** it answers "where is 8 mm not enough". The biceps short head's groove and the folding near broad origins should show up in it. It can drive local refinement of the lattice (an octree) if that is ever built (judgement).

**Cut cubes.**
- **What a cut cube has:** the bricks at the surface are cubes of which only a fraction is filled (`fill`), and their 8 Gauss points span the whole cube. The stress there is the extension of the inside field, not a stress at the surface.
- **What recovery must do there:** use only filled bricks, weighted by fill, and extend the patch inward where a node has too few.
- **The tied corners help:** the corners of cut cubes are already tied to whole cubes nearby (`badia2018-aggregated-unfitted`, `extension.rs`). That is what keeps their gradients bounded, and the recovery patch can use the same aggregates (judgement).
- **Show stresses on the atlas surface,** which rides inside the cubes, by evaluating the recovered nodal field at each surface vertex's embedded position.

**Features smaller than a cube** move rigidly (I43, I44, R12 brief). They have no stress of their own, and no recovery can create one. The error indicator will flag them.

### 4.3 What each discretisation family gives (sources registry or named sections; judgement where marked)

| Family | Displacement / stress accuracy, smooth solutions | Near-incompressibility | Stress quality |
|---|---|---|---|
| **Q1 brick with mean dilatation (now)** | O(h²) / O(h) in L², better at the brick centres on uniform lattices (`barlow1976`) | Mean dilatation avoids volumetric locking (`nagtegaal1974`, `simo1985`). Q1/P0 is not inf-sup stable, so the pressure may show a checkerboard (`sani1981`). With stiff fibres, the lowest-order elements also lock in the fibre direction: Q1/P0 with an anisotropic split converged to a lower value even on fine grids (`karabelas2022` §1, §3.1–3.2) | Deviatoric stress fair after SPR; pressure only after averaging. Fibre stress should be checked by refinement (6 mm and 4 mm against 8 mm) before it is trusted (judgement) |
| Linear tetrahedra (P1) | O(h²) / O(h) | Lock unless mixed or averaged-pressure | Constant stress per element; the poorest |
| Stabilised P1–P1 | O(h²) / O(h), continuous pressure | Robust; used for anisotropic cardiac tissue at scale (`karabelas2022`) | Better pressure, same deviatoric order |
| Quadratic tetrahedra, Taylor–Hood P2–P1 | O(h³) / O(h²), continuous pressure | inf-sup stable | Good. Needs a conforming tetrahedral mesh of the atlas surfaces, whose slivers (0.4–100 mm edges) make that hard |
| Higher-order bricks on the lattice: the finite cell method (Q2 or B-splines on cut cells; `parvizian2007`) | Higher-order rates on embedded domains, if the cut cells are integrated accurately | Q2/P1-discontinuous is stable (judgement) | Stresses smoother and more accurate per unknown. It keeps the lattice and the embedded surface, and features near a cube's size move with more than a rigid cube (judgement) |
| Reduced models | The subspace's | as the full model | Local stresses poor unless the basis is enriched (judgement) |
| PD / XPBD | Not a converged balance of the material's energy (section 2.6) | Constraint projection | Stress can be computed from F afterwards, but it belongs to an unconverged or modified model. Not suitable for quantitative stress (judgement) |

**Recommendation for stress output** (judgement):
1. Compute σ at the Gauss points.
2. Average p̄ to nodes.
3. Recover the deviatoric part, or F, by SPR on whole and aggregated bricks.
4. Display fibre stress (active and passive), pressure, along-fibre shear and principal stresses, with contact pressures and attachment tractions taken directly from the solver.
5. Show the ZZ indicator beside them.
6. Validate by refinement on the block and on one muscle: 8, 6 and 4 mm, where the projection above makes 4 mm a 5 h curl, or use a static pose only.

The post-processing costs O(n) per frame and is negligible next to the solve.

## 5. Recommendation: ranked speed work

The factors are estimates for the 2 kg curl on 8 mm unless stated, with their basis given. "Same answer" uses P1's terms.

| Rank | Work | Expected factor (est.) | Same answer? | Basis |
|---|---|---|---|---|
| 1 | **Measure why Newton takes about 19 iterations a step,** 72 % projected (re-count after I46 first). At each failed factorisation, record whether K + σI factorises for σ = M/Δt² and for smaller σ, and the smallest σ that works (the negative curvature's size). At each converged balance, record whether the exact stiffness is positive definite: is it a minimum or a saddle? Then try either a shifted Newton step (K + σI, σ reduced as steps succeed) or, if physics is to be added anyway, the mass term of section 3.5 | 1.5–3× if the iterations fall towards the 2–4 of the hinge block; 1× if the balances are genuine saddles | the shift: to tolerance. The mass term: changes the physics, toward the real tissue | `motion.rs` hinge block, 2–4 iterations; `zhu2010-multigrid` §8; P2.7 |
| 2 | **Factorisation in parallel:** by body with a Schur complement on the contact coordinates, or by a METIS nested-dissection ordering (faer `SymmetricOrdering::Custom`). Also do the symbolic analysis on a superset pattern of candidate contact blocks, so it is not redone (P2.2 found that not bitwise; 5 % at most) | 1.3–1.8× at 8–16 threads; more on finer cells | to rounding | the 36 % serial fraction, computed from P2.6 |
| 3 | **Adaptive steps** in the lead-in and hold, by a TR-BDF2 or step-doubling estimate | 1.2–1.4× | to a stated error tolerance | 0.7 of 1.7 s is waiting |
| 4 | **Predictor** (prototyped, off) and **semismooth Newton contact** in place of the augmentation loop | 1.05–1.1× and 1.2–1.4× | to tolerance; the contact method changes the constraint's accuracy | P2.7; 1.43 searches a step |
| 5 | **Only if cells of 5 mm or finer are wanted:** pressure as an unknown (un-condense the mean dilatation), MINRES or GMRES with a block preconditioner (geometric multigrid on the displacement block, a scaled pressure mass matrix on the Schur complement), and inexact Newton with Eisenstat–Walker tolerances. Keep faer for the coarse grid. Keep a direct solve, or a Lanczos estimate, to detect indefiniteness | 2–4× at 4 mm and 10–15× at 2 mm on the linear solve; none at 8 mm | to tolerance | section 1.3; `zhu2010-multigrid`; `klawonn1998`; `karabelas2022` |
| 6 | **GPU after rank 5:** matrix-free products and smoothing in 32 bits inside the preconditioner, residual and Newton in 64 bits, through wgpu where f64 is not needed, or CUDA | 3–8× on those kernels | to tolerance | bandwidth, section 2.4 |
| — | Not recommended: AMG on the condensed system; L-BFGS; projective dynamics, ADMM or XPBD as solvers; model reduction as the solver; a 32-bit factorisation with refinement (P1 rank 10) | — | — | sections 2.1, 2.2, 2.5, 2.6 |

**Physics work from this round that costs little speed** (not speed work, listed because it is cheap):
- **Gravity on the tissue** as constant nodal loads, with the modelled tissue mass taken off the segments. It is needed before fat. Cost: none per iteration.
- **Stress output** (section 4). Cost: negligible.

## 6. Unknowns and open questions

- **The Newton iteration count after I46** has not been counted, and nobody knows why the exact stiffness fails in most iterations (rank 1).
- **Whether the arm's balances are minima.** P1 suggested checking it; it has not been done.
- **The size of the negative curvature,** and so whether inertia's M/Δt² at 5 ms would cover it.
- **No source measures the gravity sag of the arm's muscles** in a known posture. MRI of the arm in two postures would show it; none was found or read here.
- **The wobble frequencies are those of the forearm in impacts and of the leg,** from one subject (`pain2002`, `pain2006`). There is no upper-arm value, and none during voluntary movement.
- **The densities of skin and tendon** were not read (`woodard-white-1986`).
- **Mixed u–p on cut cubes.** Whether its inf-sup behaviour on the lattice is good enough for a block preconditioner to keep its rate there is not known; Q1/P0 is not stable.
- **The GPU's 64-bit rate** comes from a spec listing, not from NVIDIA.

## 7. Proposed book chapters and sections

| Title | Principle it teaches | Prerequisites already in the book |
|---|---|---|
| **Tissue that has weight** (tissue part, after "Finding the shape that balances") | A body force becomes nodal loads through the shape functions; on cut cubes only the filled part weighs. Where the weight goes when the segments are rigid; counting mass once. The scale ρ g h / μ: why weight matters for shape and not for force | `tissue/equilibrium.md`, `tissue/bodies-from-surfaces.md`, the rigid-segment chapters |
| **When can tissue ignore its own inertia?** | Natural frequency of a soft layer, f ≈ √(μ/ρ)/(4h); dynamic amplification 1/(1 − (f/fₙ)²); the curl against a punch; measured wobble at 13–14 Hz | `solving/coupling.md`, `solving/stiff-steps.md` |
| **Inertia in the step's potential** | The incremental potential ½‖x − x̃‖²_M/Δt² + E − W; inertia as a stiffness that grows as the step shrinks; numerical damping of backward Euler against the trapezoidal rule (0.29 of the amplitude per period at 13 Hz and 5 ms) | `tissue/equilibrium.md`, `solving/stiff-steps.md` (TR-BDF2), `tissue/fibre-speed.md` |
| **Why the direct solver runs out in three dimensions** | Fill-in on a 3-D lattice; the O(n²) operations and O(n^{4/3}) memory of nested dissection; this round's measured 65–100× per halving of the cell | `solving/linear-systems.md` |
| **Pressure as an unknown, and multigrid on the lattice** | A penalty against a saddle point; why condensed near-incompressible systems defeat smoothers; augmentation and block preconditioning; a V-cycle's rate independent of h and ν | `solving/linear-systems.md`, `tissue/volume.md`, `tissue/elements.md` |
| **Fast methods and what they converge to** | Projective dynamics, XPBD, reduction: what each solves when converged; "fast at a fixed iteration count" is not "accurate" | `tissue/equilibrium.md`, `solving/trust.md` |
| **Reading stress out of a solution** | P, S and σ; fibre stress, pressure, principal stresses, and why von Mises misleads for tissue; superconvergent points and patch recovery; the checkerboard and nodal averaging; the ZZ error map; reactions as accurate forces | `tissue/deformation.md`, `tissue/stored-energy.md`, `tissue/elements.md`, `tissue/fibres.md` |

## 8. Proposed labs

| Lab | What the reader does | What it demonstrates | Size for WASM |
|---|---|---|---|
| **solver-race** | Refines a tissue block (2 × 2 × 8 to 12 × 12 × 48 bricks) and raises κ/μ; compares block-Jacobi CG with a two- or three-level geometric multigrid on the mixed form (iterations, time) | CG iterations grow with 1/h and with κ/μ; multigrid on the augmented form stays flat. The direct column comes from this report's table, since faer is not in WASM | ≤ 25 k unknowns; under 1 s per solve |
| **sag-and-jiggle** | A soft bar bound at both ends: toggles gravity, sets μ (fat 0.5 kPa to active muscle 50 kPa), moves the ends with a minimum-jerk motion of chosen duration, picks backward Euler or trapezoidal | Sag ∝ ρ g L²/μ; quasi-static error against motion duration and fₙ; numerical damping of backward Euler | 4 × 4 × 24 bricks, a few hundred steps of a few Newton iterations |
| **newton-shift** | A small block with a buckling mode under fibre compression: compares projected Newton, a shifted Newton and Newton with the mass term | Why projected Newton is slow near a saddle; how a shift or inertia restores quadratic convergence | 3 × 3 × 12 bricks |
| **stress-recovery** | A 2-D or thin 3-D lattice body with a notch or a bound end: shows raw Gauss-point stress, brick-constant pressure (with its checkerboard), nodal averages, SPR and the ZZ error map, and refines | Superconvergent points; averaging removes the checkerboard; the error map points to where refinement is needed | 2-D up to 64 × 64 cells, or 3-D 8 × 8 × 16 |
| **which-stress** | A fibre-reinforced block, active or passive, compressed by a plate: switches between fibre stress, pressure, principal stresses and von Mises | von Mises misses the pressure and the fibre; the fibre stress is what the muscle carries | 6 × 6 × 12 bricks |

## 9. Proposed Lean statements

**What can honestly be proved** (definitions, invariants, small theorems):

1. **Inertia shift makes the step positive definite.** For symmetric K with xᵀKx ≥ −c‖x‖² and a diagonal M with entries ≥ m > 0, K + M/Δt² is positive definite whenever m/Δt² > c. A finite-dimensional inner-product argument, provable with Mathlib's matrices.
2. **The incremental potential's stationarity is backward Euler.** If x minimises ½(x − x̃)ᵀM(x − x̃)/Δt² + E(x) − f·x, with E differentiable, then M(x − x̃)/Δt² + ∇E(x) = f. That is the backward-Euler momentum equation with x̃ = xₙ + Δt vₙ. Provable for differentiable E on ℝⁿ.
3. **Backward Euler's amplitude factor** is 1/√(1 + (ωΔt)²) < 1 for the linear oscillator, and the trapezoidal rule's has modulus 1. A complex-number identity.
4. **Cauchy stress is symmetric for the model's laws.** For the isochoric neo-Hookean term and a fibre term P_f = g(λ)(F a₀) ⊗ a₀, the product P Fᵀ is symmetric. Direct matrix algebra on the specific forms used, not the general frame-indifference theorem.
5. **Fibre stress lies between the principal stresses:** λ_min(σ) ≤ a·σa ≤ λ_max(σ) for unit a (the Rayleigh quotient). Uses Mathlib's spectral theorem for symmetric matrices.
6. **von Mises ignores pressure:** σ_vm(σ + pI) = σ_vm(σ). Trace algebra.
7. **Nodal averaging annihilates the checkerboard pressure** on a uniform lattice: the volume-weighted average at every interior node of the field (−1)^{i+j+k} is zero. A finite-sum identity.
8. **SPR reproduces linear fields:** a least-squares fit over a patch with a basis that contains linear polynomials returns a linear stress field exactly, given enough independent sample points. Least squares in finite dimensions.
9. **Amdahl's bound:** with serial fraction s, the speed-up on p threads is at most 1/(s + (1 − s)/p) < 1/s. Trivial, but it anchors the threads discussion; with s = 0.36 the bound is 2.8.
10. **Body force on a cut cube:** the trilinear shape functions sum to 1, so the nodal loads ρ g fill V/8 sum to the cube's weight ρ g fill V. Finite sum.

**What cannot be proved and must be tested:**
- the convergence rates of multigrid or CG on this nonlinear, contact-coupled, cut-cell problem;
- the Newton iteration counts and whether the arm's balances are minima;
- the accuracy of recovered stresses against refinement or measurement;
- the timing projections of section 1.4;
- the dynamic amplification on the real arm;
- the effect of gravity on A8's thicknesses.

Each needs a measurement: the curl test, refinement studies, and the comparison with intramuscular pressure.

## Sources

Ids already in the registry are listed only where this round used them in a new way. New ids are proposed in lower case, author + year + letter or tag. Read depth: **full** = methods and the parts the numbers come from were read; **sections** = the named sections were read in the full text; **abstract**; **registry** = bibliographic record only (Crossref), nothing beyond it read here.

| Proposed id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `zhu2010-multigrid` | Zhu Y, Sifakis E, Teran J, Brandt A (2010). An efficient multigrid method for the simulation of high-resolution elastic solids. ACM Transactions on Graphics 29(2), article 16, 18 pp. | 10.1145/1731047.1731054; author copy https://math.ucdavis.edu/~jteran/papers/ZSTB10.pdf | not stated (author copy; ACM copyright) | sections: abstract, §4 (augmentation, distributive smoothing), §7 (corotated), §8 (dynamics), §9.1 (rates 0.26–0.28; 0.9 at ν = 0.49 without augmentation) |
| `mcadams2011-skinning` (registered) | McAdams A et al. (2011). Efficient elasticity for character skinning with contact and collisions. ACM TOG 30(4):37. | 10.1145/2010324.1964932 | as registered | add to its notes: the timing and multigrid paragraphs (106,567 cells; 0.876 s per Newton iteration on the CPU; 1–3 V-cycles per Newton update; "does not support near incompressible materials") |
| `karabelas2022` | Karabelas E, Gsell MAF, Plank G, Haase G, Augustin CM (2022). An accurate, robust, and efficient finite element framework with applications to anisotropic, nearly and fully incompressible elasticity. Computer Methods in Applied Mechanics and Engineering 394:114887. | 10.1016/j.cma.2022.114887; arXiv 2111.00612; PMC7612621 | open access (PMC; licence to check) | sections: §1, §3–3.2 (first 100 k characters of the arXiv HTML) |
| `klawonn1998` | Klawonn A (1998). Block-triangular preconditioners for saddle point problems with a penalty term. SIAM Journal on Scientific Computing 19(1):172–184. | 10.1137/S1064827596303624 | not stated | registry |
| `augustin2016-amg` | Augustin CM, Neic A, Liebmann M, Prassl AJ, Niederer SA, et al. (2016). Anatomically accurate high resolution modeling of human whole heart electromechanics: a strongly scalable algebraic multigrid solver method for nonlinear deformation. Journal of Computational Physics 305:622–646. | 10.1016/j.jcp.2015.10.045 | not stated | registry |
| `lipton1979-nested-dissection` | Lipton RJ, Rose DJ, Tarjan RE (1979). Generalized nested dissection. SIAM Journal on Numerical Analysis 16(2):346–358. | 10.1137/0716027 | not stated | registry |
| `allgower1986-mesh-independence` | Allgower EL, Böhmer K, Potra FA, Rheinboldt WC (1986). A mesh-independence principle for operator equations and their discretizations. SIAM Journal on Numerical Analysis 23(1):160–169. | 10.1137/0723011 | not stated | registry |
| `macklin2016-xpbd` | Macklin M, Müller M, Chentanez N (2016). XPBD: position-based simulation of compliant constrained dynamics. Proceedings of Motion in Games (MIG '16), 49–54. | 10.1145/2994258.2994272; author copy http://mmacklin.com/xpbd.pdf | not stated (ACM copyright) | sections: §3–4 (the two approximations), §6 (convergence remarks) |
| `macklin2019-small-steps` | Macklin M, Storey K, Lu M, Terdiman P, Chentanez N, Jeschke S, Müller M (2019). Small steps in physics simulation. Proceedings of SCA '19, article 2. | 10.1145/3309486.3340247 | not stated | registry |
| `bouaziz2014-pd` | Bouaziz S, Martin S, Liu T, Kavan L, Pauly M (2014). Projective dynamics: fusing constraint projections for fast simulation. ACM Transactions on Graphics 33(4), article 154. | 10.1145/2601097.2601116 | not stated | registry |
| `overby2017-admm-pd` | Overby M, Brown GE, Li J, Narain R (2017). ADMM ⊇ projective dynamics: fast simulation of hyperelastic models with dynamic constraints. IEEE Transactions on Visualization and Computer Graphics 23(10):2222–2234. | 10.1109/TVCG.2017.2730875 | not stated | registry |
| `an2008-cubature` | An SS, Kim T, James DL (2008). Optimizing cubature for efficient integration of subspace deformations. ACM Transactions on Graphics 27(5), article 165. | 10.1145/1409060.1409118 | not stated | registry |
| `zienkiewicz-zhu-1987` | Zienkiewicz OC, Zhu JZ (1987). A simple error estimator and adaptive procedure for practical engineering analysis. International Journal for Numerical Methods in Engineering 24(2):337–357. | 10.1002/nme.1620240206 | not stated | registry |
| `zienkiewicz-zhu-1992a` | Zienkiewicz OC, Zhu JZ (1992). The superconvergent patch recovery and a posteriori error estimates. Part 1: The recovery technique. IJNME 33(7):1331–1364. | 10.1002/nme.1620330702 | not stated | registry |
| `zienkiewicz-zhu-1992b` | Zienkiewicz OC, Zhu JZ (1992). The superconvergent patch recovery and a posteriori error estimates. Part 2: Error estimates and adaptivity. IJNME 33(7):1365–1382. | 10.1002/nme.1620330703 | not stated | registry |
| `barlow1976` | Barlow J (1976). Optimal stress locations in finite element models. IJNME 10(2):243–251. | 10.1002/nme.1620100202 | not stated | registry |
| `sani1981` | Sani RL, Gresho PM, Lee RL, Griffiths DF (1981). The cause and cure (?) of the spurious pressures generated by certain FEM solutions of the incompressible Navier–Stokes equations: Part 1. International Journal for Numerical Methods in Fluids 1(1):17–43. | 10.1002/fld.1650010104 | not stated | registry |
| `parvizian2007` | Parvizian J, Düster A, Rank E (2007). Finite cell method: h- and p-extension for embedded domain problems in solid mechanics. Computational Mechanics 41(1):121–133. | 10.1007/s00466-007-0173-y | not stated | registry |
| `ward2005-density` | Ward SR, Lieber RL (2005). Density and hydration of fresh and fixed human skeletal muscle. Journal of Biomechanics 38(11):2317–2320. | 10.1016/j.jbiomech.2004.10.001; PMID 16154420 | not stated (Elsevier) | abstract |
| (not registered) mendez-keys-1960 | Mendez J, Keys A (1960). Density and composition of mammalian muscle. Metabolism 9:184–188. | not found (Crossref has no DOI for it) | not stated | not read (value as quoted by `ward2005-density` and used in `buchanan1995`) |
| `woodard-white-1986` | Woodard HQ, White DR (1986). The composition of body tissues. British Journal of Radiology 59(708):1209–1218. | 10.1259/0007-1285-59-708-1209 | not stated | registry |
| `korner1984-imp` | Körner L, Parker P, Almström C, Andersson GBJ, Herberts P, Kadefors R, Palmerud G, Zetterberg C (1984). Relation of intramuscular pressure to the force output and myoelectric signal of skeletal muscle. Journal of Orthopaedic Research 2(3):289–296. | 10.1002/jor.1100020311 | not stated | registry (search summary only) |
| `korner1984-emg` | Körner L, Parker P, Almström C, Herberts P, Kadefors R (1984). The relation between spectral changes of the myoelectric signal and the intramuscular pressure of human skeletal muscle. European Journal of Applied Physiology 52:202–206. | 10.1007/BF00433393 | not stated | registry |
| `gpu-spec-rtx5090-laptop` | Spec listings for the NVIDIA GeForce RTX 5090 Laptop GPU (FP32 33.5–45.3 TFLOPS, FP64 0.52–0.71 TFLOPS by power tier). hmc-tech.com, accessed 2026-11-17. | https://hmc-tech.com/gpus/nvidia-geforce-rtx-5090-laptop-150w | not stated | lead only; not an NVIDIA source |
| `cratesio-search-2026-11-17` | crates.io search API for "amg", "multigrid", "krylov", "conjugate gradient" and "preconditioner", sorted by downloads, 2026-11-17. | https://crates.io/api/v1/crates?q=multigrid | — | full (the listings) |
| `pain2002` (registered, full) | Pain MTG, Challis JH (2002). Soft tissue motion during impacts. J Appl Biomech 18:231–242. | 10.1123/jab.18.3.231 | as registered | used here for the 13.4/14.1 Hz forearm frequency and the 1,020 kg/m³ modelling density |
| `pain2006`, `pain2001jab`, `martin1994`, `eby2015`, `deleva1996`, `levitt2007`, `clauser1969`, `marfelljones1984` (registered) | as registered | — | — | as registered |
| `longva2023-pitfalls`, `chen2024-abs-eigen`, `chen2024-trust-region-filter`, `steihaug-1983`, `eisenstat-walker-1996`, `liu-bouaziz-kavan-2017`, `gast2015-optimization-integrator`, `li2020-ipc`, `vanek-mandel-brezina-1996`, `george1973-nested-dissection`, `karypis-kumar-1998`, `carson-higham-2018`, `barbic-james-2005`, `craig-bampton-1968`, `wgsl-2026`, `wgpu-types-29`, `faer-0.24`, `hintermueller2002`, `badia2018-aggregated-unfitted`, `nagtegaal1974`, `simo1985`, `bonet-wood-2008`, `holzapfel2000`, `nocedal-wright-2006`, `bank-1985` (registered) | as registered (P1 and earlier rounds) | — | — | as registered; not re-read here except where a section is named above |

Not verified in this round: the frequency content of a minimum-jerk curl (estimated); the added-mass stability limit for the staggered coupling; the speed-up of nested dissection over AMD at these sizes; the inf-sup behaviour of a mixed u–p form on cut cubes.
