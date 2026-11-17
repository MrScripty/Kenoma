# P4: a multigrid solver for the tissue's linear systems

Round P4, 2026-11-17. The task: build, from first principles, a Rust multigrid solver for the tissue's linear systems, as a toggle beside the faer direct solver, verify it, benchmark it against faer on round R12c's block and on the arm, and say what a mixed displacement–pressure form would need. R12c section 2.1 found no Rust crate that provides one.

**Labels.**

- **Measured:** a number from this round's runs. Logs are in the session's scratch directory, `p4/`. The benchmarks are the ignored tests in `crates/biomech/tests/multigrid_cost.rs` and `crates/biomech_arm/tests/solver_cost.rs`.
- **(est.):** this round's estimate, with its basis.
- **(judgement):** a reading that no source states.

**The machine was heavily loaded throughout.** Up to five agents shared its 24 hardware threads, and the load average was 38–127 during the measurements. So every wall time here is inflated, and unevenly. Two kinds of number are therefore given:

- Times of the direct solver and the multigrid, taken one after the other on the same matrix, alternately, best of three. Only their ratio means anything.
- Counts that do not depend on the load: iterations, V-cycles, stored entries, multiply–adds and bytes. The lead will re-time on a quiet machine with the same commands (section 9).

## 1. Summary

1. **Built:** `crates/biomech/src/tissue/multigrid/`. It contains:
   - smoothed-aggregation algebraic multigrid (`vanek-mandel-brezina-1996`), with the six rigid motions as its near-null space;
   - a Chebyshev smoother (`adams2003-chebyshev`);
   - conjugate gradients truncated at negative curvature (`steihaug-1983`);
   - Eisenstat–Walker forcing terms for inexact Newton (`eisenstat-walker-1996`);
   - MINRES (`paige-saunders-1975`) with a block preconditioner for the brick's mixed displacement–pressure form, as a prototype.

   It is plain Rust and builds for wasm32. With the `parallel` feature it runs on several threads and gives the same numbers bit for bit.
2. **The toggle.** `PathOptions::linear_solver`, selected by `TISSUE_PATH`:
   - `Direct`: the default, unchanged.
   - `multigrid`: the steps by the multigrid. This changes the path.
   - `multigrid-shadow`: the direct steps, bit for bit, with each system also solved by the multigrid and logged with both times and the difference between the two answers.

   With the toggle off, every result is unchanged bit for bit (section 8).
3. **Rate per cycle against ν** (measured; displacement-only form; a block without fibres, one end held):

   | ν | 0.3 | 0.4 | 0.45 | 0.49 | 0.499 | 0.4999 | 0.49997 (the arm's) |
   |---|---|---|---|---|---|---|---|
   | Rate, 8 mm | 0.43 | 0.43 | 0.55 | 0.84 | 0.96 | 0.993 | 0.996 |
   | Rate, 4 mm | 0.45 | 0.48 | 0.58 | 0.83 | 0.97 | 0.995 | 0.997 |

   At ν ≤ 0.45 it is independent of the grid. It degrades as ν → ½, as R12c predicted from `zhu2010-multigrid` (0.9 at ν = 0.49 there; 0.83–0.89 here). As a preconditioner for CG, it took 14 iterations at ν = 0.3 and 400–650 at the arm's ν.
4. **The mixed form is robust in ν, but its iterations grow with refinement.** Keeping the brick's pressure as an unknown needs no change to the element (section 2.4). On the fibre-less block at ν = 0.49997, MINRES needed:

   | Form | 8 mm | 4 mm | 3 mm |
   |---|---|---|---|
   | Mixed, β = 1 | 107 | 191 | 300 |
   | Mixed, β = 10 | 67 | 132 | — |
   | Displacement-only CG | 407 | 549 | 624 |

   The counts are constant from ν = 0.499 up. On R12c's fibre-reinforced block, though, it bought nothing: 72–139 MINRES iterations against 123–138 for CG (section 7).
5. **On R12c's block itself, the displacement-only multigrid is nearly independent of the grid.** The block has fibres at activation 1, both ends held, and the positive stiffness. Conjugate gradients took:
   - 123–147 iterations to 1e-6, from 8 mm down to 2 mm;
   - 49–72 iterations to 1e-2.

   At 2 mm that is 26 times fewer multiply–adds than faer's factorisation (2.6e10 against 6.7e11). The factor needs 2.0 GB; the whole hierarchy 0.23 GB.
6. **Crossover with the direct solver, on the block:** between 3 and 2 mm (measured, one thread each, loaded machine).
   - At 3 mm the direct solve took 2.4 s, against 1.1 s of setup plus 3.7 s (to 1e-2) or 8.0 s (to 1e-6) for the multigrid.
   - At 2 mm the direct solve took 54 s, against 4.3 + 15.8 s or 4.3 + 33 s.
   - On 8 threads the multigrid was no faster on this machine at load 70–100. Its oversubscribed threads waited on one another. The quiet-machine timing is still owed (section 9).
   - In a whole Newton search on the pressed block (inexact steps, 4 threads), the multigrid took 1.9–9× the direct search's time from 8 to 3 mm, with 6–7 Newton iterations against 4–5.
7. **The arm, at 8 mm** (measured, the curl's first balance: nine bodies, up to 9,453 coordinates, 142 Newton iterations):
   - **The direct path takes 146 s.**
   - **The shadow mode leaves the search byte for byte as the direct one** (`cmp` of the two state dumps). It also solved all 251 systems by the multigrid:
     - 8.7 iterations per system for the exact stiffness and 12.2 for the positive one, at the forcing tolerance (mean 0.09);
     - 155 s of setup and 132 s of iterations, against 21 s of direct solves in the same run.
   - **With the multigrid's steps,** the search converged in 137 Newton iterations (direct: 142) and took 640 s. It reached **a different balance**:
     - two bodies up to 35 and 28 mm from the direct one, with medians of 0.04 and 0.11 mm;
     - the others within 0.74 mm;
     - an energy 0.46 mJ higher.

     That is the I46 sensitivity again, which P1 also met when it changed the path.
   - **Detecting indefiniteness without a factorisation,** the multigrid agreed with it on 140 of the 142 exact stiffnesses (a failed setup or a truncated CG for a failed factorisation). It missed 2 and raised no false alarm.
   - **At 5 mm** (23,337 coordinates, shadow mode): the direct solve took 0.52 s per system and the multigrid 3.8 s. The ratio fell from 14× at 8 mm to 7.3×, which points to a crossover on the arm near 2.5–3 mm (est.). The first balance needed 328 Newton iterations against 142 at 8 mm.
8. **Curl time.** Not reached at 4 mm or finer in this round. On the arm's first balance the multigrid was 4.4× slower than the direct solver at 8 mm, with its own steps. In shadow mode, per system, it was 14× slower at 8 mm and 7.3× at 5 mm. So neither the 8 mm nor the 5 mm curl would gain. A 4 mm estimate is in section 6.4 (est.): at best level with the direct solver's 5 h, and 2–4× faster at 3 mm.
9. **What it needs to become the default at finer cells** (section 10):
   - a factorisation-free definiteness test, and the I46 comparison of the curl;
   - a faster cycle (3 × 3 block storage, 32-bit preconditioner);
   - threads that pay on a quiet machine;
   - the mixed form in the loop where tissue is near-incompressible without fibres (fat, relaxed muscle), with a Schur approximation that does not grow with refinement;
   - a quiet-machine timing of the arm at 4–5 mm.

## 2. Design

### 2.1 Geometric or algebraic coarsening

- **Geometric multigrid.** The tissue's lattice is a regular hex grid. Each body is embedded in it, with cut cells carrying a filled fraction and tied outer corners (`tissue/extension.rs`). Geometric coarsening would merge 2 × 2 × 2 cells and interpolate trilinearly. This is what `zhu2010-multigrid` and `mcadams2011-skinning` do. Against it:
  - The coarse cells of a cut boundary need their own coarse filled fractions and tied nodes, or the coarse operator misrepresents the boundary. Zhu et al. handle this with boxwise smoothing near the boundary (§4).
  - The nine bodies are coupled by contact blocks, ties and attachments. These are terms over arbitrary node pairs, outside the lattice; a geometric hierarchy has no place for them.
  - The tied nodes and held coordinates change from one search to the next.
- **Algebraic multigrid by smoothed aggregation** (`vanek-mandel-brezina-1996`; convergence theory in `vanek2001-convergence`) needs only the assembled matrix and its near-null space. It works on the arm's matrices as they are:
  - **Cut cells.** Their weights are in the matrix.
  - **Contact, ties and attachments.** They are blocks of the matrix. Aggregates follow the matrix graph, so bodies that do not touch are never merged.
  - **Held and tied coordinates.** They are decoupled as identity rows, are left out of every aggregate, and are smoothed only.
  - **The rigid motions.** They are interpolated exactly by construction, which is the property elasticity needs (`baker-kolev-yang-2010`).

  The Galerkin coarse operator `Pᵀ A P` makes the coarse levels consistent with whatever the fine matrix holds.
- **Choice:** smoothed aggregation. On a regular lattice with every coupling strong, its aggregates are close to 3 × 3 × 3 node boxes. That is geometric coarsening by a factor of three, found algebraically. The strength threshold θ was swept from 0 to 0.1: up to 0.05 the aggregates are identical; at 0.1 the conjugate-gradient iterations did not change (188 → 189 at degree 2, 5 mm). The fibres' anisotropy, about 10² along the fibres at activation 1, did not show as weak couplings at these thresholds.

### 2.2 Smoothers

| Smoother | For | Against |
|---|---|---|
| Damped (block) Jacobi | Parallel, symmetric, GPU-ready | Needs a tuned damping. Weak on the upper spectrum compared with a polynomial |
| **Chebyshev in D⁻¹A** (`adams2003-chebyshev`) | Products with the matrix only, so as parallel as Jacobi. Symmetric, which keeps the V-cycle SPD for CG. Needs only an estimate of λ_max (20 power iterations here, boosted by 1.1). Shown competitive with Gauss–Seidel in parallel AMG | Needs the eigenvalue estimate. Not robust in ν on its own |
| Gauss–Seidel / symmetric GS | Strong smoothing per sweep | Sequential, or colouring needed. Hybrid forms are not symmetric across threads |
| Vanka (`vanka1986`), Braess–Sarazin (`braess-sarazin-1997`) | Smoothers for the saddle point itself (velocity–pressure patches, or an inexact Uzawa step). They make a mixed-form multigrid robust | They need the mixed system on every level, which means a coarse pressure space. Larger setup |
| Schöberl's patch smoother (`schoberl1999`) | Robust in λ for the displacement-only (primal) form, if the kernel of the divergence is spanned by functions with local support | The kernel condition is not known for mean-dilatation Q1 on cut cells (judgement). Overlapping patches cost more |

**Choice:** block-Jacobi Chebyshev, degree 3, aimed at [λ/30, 1.1 λ]. Degree 2, 3 and 4 gave 188, 138 and 112 iterations on the block at 5 mm, at the same number of multiply–adds per solve (1.5e9). So the degree is not a lever, and 3 is kept.

### 2.3 Standalone cycle or preconditioner

- **As a standalone iteration,** a cycle with a rate of 0.996 needs about 3,000 cycles per 10⁻⁵.
- **As a preconditioner for conjugate gradients,** the same cycle needs about 130–650 iterations (measured). CG's polynomial removes the few slow modes that dominate a near-incompressible cycle.
- **For the indefinite mixed system,** MINRES with a symmetric positive definite block preconditioner (`paige-saunders-1975`; `elman-silvester-wathen-2014` algorithm 4.1). GMRES with a block-triangular preconditioner (`klawonn1998`) typically needs fewer iterations, but is not symmetric and keeps every direction (judgement).

**Choice:** CG for the condensed system. CG also gives the positive-definiteness test the Newton loop needs (section 2.5). MINRES is used for the prototype mixed form.

### 2.4 The pressure

- **The brick already has a pressure.** It uses mean dilatation: one θ per brick, with the pressure condensed out (`element.rs`). So each brick's stiffness splits exactly as `K_e = A_e + c_e g_e g_eᵀ`, with `g_e = ∇θ` and `c_e = V U''(θ)`. The condensed system is the same as the saddle-point system `[A Bᵀ; B −C⁻¹][u; q] = [f; 0]` with `q = C B u`.
- **So keeping the pressure as an unknown changes the solve, not the element or its answer.** The prototype's displacements agree with the direct condensed solve to 1e-9 relative (section 7).
- **R12c's "mixed u–p" therefore needs no formulation change for the existing element.** Only the solve changes. A stable mixed element (Q2/Q1, or stabilised Q1/Q1) would be a formulation change. The unstabilised Q1/P0 pair is what the tissue has today.
- **The block preconditioner** (`silvester-wathen-1994` for block-diagonal forms; `klawonn1998` for saddle points with a penalty term, which `C⁻¹ = 1/(κV)` is):
  - **Displacement block:** one V-cycle on `A' = A + Bᵀ C₀ B`. Here `C₀ = β (μ/κ) C` leaves a small bulk part, `β = 10`, in the displacement block. This is the augmented-Lagrangian idea of `benzi-olshanskii-2006`: a little bulk makes `A'` an ordinary compressible elasticity for the multigrid. `A` alone does not resist volume change at all, and β = 0.1, 1, 3 and 10 gave 228, 107, 78 and 67 MINRES iterations at 8 mm.
  - **Pressure block:** each brick's `S̃_e = 1/c₁ₑ + g_eᵀ D⁻¹ g_e`, the diagonal of the Schur complement with `A'⁻¹` replaced by its block diagonal.

### 2.5 Positive definiteness, constraints and contact

- **What the Newton loop relies on now.** A failed Cholesky factorisation tells it that the exact stiffness is not positive definite (`newton.rs`).
- **What the multigrid gives instead:**
  1. **A failed setup.** A node block or the coarsest matrix that cannot be factorised by Cholesky.
  2. **CG meeting a direction with `pᵀKp ≤ 0`.** This is Steihaug's test, which the browser build's block-Jacobi CG already uses.
  - Either sends the step to the positive stiffness, as a failed factorisation does.
- **These are not the same test.** CG may converge on an indefinite matrix without meeting the negative direction, and then returns a Newton step on a saddle. The slope test, `rᵀd < 0`, still guards descent.
- **So the multigrid path is labelled path-changing, and is off.** A factorisation-free certificate would be:
  - a Lanczos estimate of the least eigenvalue from the CG coefficients (`saad2003` §6.7);
  - or, in the mixed form, `A'` SPD with `C₁ > 0`, which implies `K` SPD. This is sufficient, not necessary.
- **Constraints and contact.** Held coordinates and tied nodes (the extension) become identity rows and are left out of the coarse spaces. Contact, ties and attachments are blocks of the matrix, and the Galerkin coarse operator carries them. Contact changes the matrix's pattern within a search; the hierarchy is rebuilt for every matrix, so that costs nothing extra here.
- **Nothing was changed for exact contact constraints.** A semismooth Newton method with contact pressures as unknowns (R12c 2.2) would make the system a saddle point too. The MINRES path would then be the natural home for it (judgement).

### 2.6 Parallelism and the GPU

- **What runs in parallel.** Every product, smoothing step, block inverse, aggregation step and Galerkin product runs row by row (`multigrid/par.rs`). A sum over rows is taken in chunks of a fixed length, so the results are identical with any number of threads. The aggregation is sequential and is a small part of the setup.
- **The GPU.** The cycle is products of sparse matrices with vectors, and Chebyshev needs no colouring. That is the bandwidth-bound kernel R12c section 2.4 expected to gain 3–8× on a GPU. The preconditioner could run in 32 bits:
  - the outer CG, the residual and the Newton test stay in 64 bits;
  - in the mixed form the displacement block holds only shear-scale entries, which 32 bits keep to about 7 digits (R12c 2.4).

  Not built.

### 2.7 WebAssembly

The module uses no dependency beyond the crate's own (`nalgebra`, `thiserror`, optionally `rayon`).

- The only platform-dependent part is the wall clock of the measurement log, gated as `newton.rs` gates `Direct`.
- `cargo build -p biomech --target wasm32-unknown-unknown` passes, and the book's build passes (section 8).
- The browser build can therefore use the multigrid where it now uses block-Jacobi CG. Its default is unchanged.

## 3. What was built

| File | What |
|---|---|
| `tissue/multigrid/mod.rs` | Rigid motions; `stiffness_hierarchy`; `solve` |
| `tissue/multigrid/csr.rs` | Compressed sparse rows: from a `BlockMatrix` with held coordinates decoupled, the product with a vector, the transpose, Gustavson's product of two matrices; dense Cholesky |
| `tissue/multigrid/hierarchy.rs` | `MultigridOptions`, `Hierarchy`: strength, aggregation in three phases, the tentative prolongation by Gram–Schmidt twice per aggregate (dropping columns that lose rank), the smoothed prolongation, the Galerkin coarse operator, the Chebyshev smoother, the V-cycle; `Complexity` (sizes, entries, operator complexity, multiply–adds per cycle, bytes) |
| `tissue/multigrid/krylov.rs` | CG truncated at negative curvature; the cycle as a stationary iteration (for rates); preconditioned MINRES |
| `tissue/multigrid/forcing.rs` | Eisenstat–Walker choice 2: γ = 0.9, α = 2, safeguard. Capped at η_max = 0.1, and never tighter than a linear residual of 0.1 × the force tolerance |
| `tissue/multigrid/mixed.rs` | The prototype mixed form for one `Solid`: the split, the saddle-point product, the block preconditioner, MINRES, the condensed residual |
| `tissue/multigrid/step.rs`, `record.rs` | The Newton loop's multigrid steps and shadow solves; the log of every solve (counts and times) |
| `tissue/newton.rs` | `LinearSolver { Direct, Multigrid, MultigridShadow }` in `PathOptions`; the forcing; the dispatch. Under `Direct` the code path is the old one |
| `tissue/element.rs` | `ElementResponse` also returns `dilatation_gradient` (∇θ) and `volumetric_curvature` (V U''). Both were already computed; nothing else changes |
| `biomech_arm/tests/solver_cost.rs`, `tissue_lift.rs` | `TISSUE_PATH` items `multigrid` and `multigrid-shadow`; a summary of the log; `SOLVER_SPACING`; `SOLVER_STOP=first` |
| `biomech/tests/multigrid_cost.rs` | The benchmarks of sections 5–7 |

**The tolerance tied to Newton.** The search stops when no free coordinate has more than `force_tolerance` unbalanced (10 mN on the arm). The forcing term relates the linear residual to the nonlinear one:
- η_k starts at 0.1 and falls as the square of the nonlinear residual's fall;
- by the theory of `dembo-eisenstat-steihaug-1982`, Newton stays superlinear while η_k → 0;
- the floor stops the linear solve from working below what the force test can see.

Each step's CG stops at `max(η_k, 0.1 · force_tolerance / ‖F_k‖)` relative. It is capped at 1,000 iterations (`step::MAX_ITERATIONS`); an unconverged step is used as it is and logged. The cap of 0.1, tighter than Eisenstat and Walker's 0.9, is a judgement for a residual dominated by the stiff volumetric modes.

## 4. Verification

The unit tests are in `tissue/multigrid/tests.rs`, `csr.rs`, `krylov.rs` and `forcing.rs`. All pass.

- **Poisson.** The seven-point Laplacian on 12³ and 24³ grids:
  - CG reaches 1e-10 in at most 20 iterations, and the solution in error below 1e-7;
  - the cycle's rate is below 0.5 on both grids and differs between them by less than 0.15.
- **Linear elasticity with a known solution.** A 4 × 4 × 10 block at ν = 0.3, one face held, and a smooth displacement u*. The right-hand side is `K u*`:
  - CG recovers u* to 1e-7 relative within 40 iterations;
  - the held coordinates stay at zero.
- **The mixed split.** At ν = 0.4999, `A' u + Bᵀ C₁ B u` equals the assembled `K u` to 1e-9 of its largest entry. MINRES recovers the displacement to 1e-5 relative, with a condensed residual below 1e-6.
- **Newton.** A pressed block of fibre-reinforced muscle at activation 0.5:
  - `Multigrid` reaches the direct balance to within 1e-7 m;
  - `MultigridShadow` gives the direct search bit for bit and logs its solves.
- **Rate against ν and grid independence.** Measured by `measure_the_rate_against_poisson_ratio_and_cell_size`. The rate is that of the stationary cycle, the residual's mean reduction per cycle over cycles 10–20. The block is 40 × 40 × 200 mm, without fibres, one end held.

| cell | ν | κ/μ | cycle rate | CG it. to 1e-8 | mixed (β = 1) MINRES it. to 1e-8 | mixed, difference from direct |
|---|---|---|---|---|---|---|
| 8 mm | 0.3 | 2.2 | 0.434 | 14 | 33 | 3.8e-10 |
| 8 mm | 0.45 | 9.7 | 0.552 | 16 | 60 | 1.2e-9 |
| 8 mm | 0.49 | 50 | 0.838 | 33 | 87 | 3.4e-10 |
| 8 mm | 0.499 | 500 | 0.956 | 105 | 105 | 3.2e-10 |
| 8 mm | 0.4999 | 5,000 | 0.993 | 272 | 107 | 5.2e-10 |
| 8 mm | 0.49997 | 16,700 | 0.996 | 407 | 107 | 1.2e-9 |
| 6 mm | 0.3 | 2.2 | 0.408 | 13 | 31 | 4.1e-10 |
| 6 mm | 0.49 | 50 | 0.789 | 30 | 104 | 2.8e-10 |
| 6 mm | 0.49997 | 16,700 | 0.996 | 477 | 158 | 7.4e-10 |
| 5 mm | 0.3 | 2.2 | 0.499 | 15 | 33 | 3.2e-10 |
| 5 mm | 0.49 | 50 | 0.888 | 40 | 107 | 1.4e-10 |
| 5 mm | 0.49997 | 16,700 | 0.998 | 646 | 147 | 3.7e-10 |
| 4 mm | 0.3 | 2.2 | 0.453 | 14 | 33 | 4.1e-10 |
| 4 mm | 0.49 | 50 | 0.834 | 33 | 113 | 2.8e-10 |
| 4 mm | 0.49997 | 16,700 | 0.997 | 549 | 191 | 2.7e-9 |
| 3 mm | 0.3 | 2.2 | 0.479 | 15 | 34 | 2.0e-10 |
| 3 mm | 0.49 | 50 | 0.829 | 35 | 125 | 1.4e-10 |
| 3 mm | 0.49997 | 16,700 | 0.998 | 624 | 300 | 5.8e-9 |

Every displacement-only CG answer agreed with the direct one to 1e-9 or better. The full table, with ν = 0.4, 0.45 and 0.499 at every size, is in `p4/rate.log`.

**What the table shows:**
- The displacement-only multigrid is grid-independent at every ν: the rate at 8 mm and at 3 mm differs by less than 0.05.
- It is not robust in ν: CG iterations grow about as (κ/μ)^0.4 from ν = 0.49.
- The mixed form is robust in ν (constant from ν = 0.499), but not in h: 107 → 158 → 147 → 191 → 300 from 8 to 3 mm at β = 1, and 67 → 132 from 8 to 4 mm at β = 10.

## 5. Benchmark against faer on R12c's block

This is R12c's case: the arm's muscle (μ 5,230 Pa, κ 1e8 Pa, the fibre law at activation 1, fibres along the block), both ends held, and the positive stiffness at the reference shape with the 1e-9 shift. The direct solver is the crate's `DirectSolver` (faer 0.24, AMD ordering, one thread). The multigrid uses the defaults. Its times are on **one thread** here (`RAYON_NUM_THREADS=1`), for the like-for-like comparison. The load average was 38–127.

| cell | free | direct: analyse s | factorise + solve s | factor entries | factor multiply–adds | MG setup s | levels (unknowns) | operator complexity | MG bytes | multiply–adds per cycle | CG to 1e-6: it., s, diff. | CG to 1e-2: it., s, diff. |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 mm | 2,592 | 0.010 | 0.013 | 0.48 M | 7.2e7 | 0.049 | 2,808 / 192 | 1.08 | 3.6 MB | 2.6e6 | 128, 0.45, 9e-9 | 52, 0.18, 8e-5 |
| 6 mm | 6,144 | 0.025 | 0.079 | 1.9 M | 5.3e8 | 0.17 | 6,528 / 594 | 1.13 | 12 MB | 7.2e6 | 123, 1.38, 5e-9 | 49, 0.56, 5e-5 |
| 5 mm | 9,477 | 0.047 | 0.110 | 3.7 M | 1.5e9 | 0.21 | 9,963 / 702 / 30 | 1.10 | 14 MB | 1.1e7 | 138, 2.24, 3e-9 | 59, 0.91, 4e-5 |
| 4 mm | 17,787 | 0.068 | 0.498 | 9.6 M | 5.5e9 | 0.48 | 18,513 / 1,632 / 144 | 1.15 | 30 MB | 2.3e7 | 131, 3.80, 2e-9 | 57, 1.60, 3e-5 |
| 3 mm | 38,808 | 0.248 | 2.43 | 35.7 M | 3.8e10 | 1.09 | 39,984 / 3,300 / 192 | 1.14 | 66 MB | 5.0e7 | 138, 7.98, 2e-9 | 62, 3.70, 1e-5 |
| 2 mm | 130,977 | 1.05 | 54.3 | 248 M | 6.7e11 | 4.33 | 133,623 / 9,702 / 594 | 1.13 | 230 MB | 1.8e8 | 147, 33.3, 9e-10 | 72, 15.8, 8e-6 |

"diff." is the multigrid answer's distance from the direct answer over its size. "Factor entries" are the entries of faer's Cholesky factor (`len_val`); one entry is 8 bytes, so 2.0 GB at 2 mm against 0.23 GB for the whole multigrid. "Factor multiply–adds" is Σ c_j², c_j the entries of column j of the factor.

**Contention-free comparison:**

- **The direct factorisation's work grows as n^2.1–2.3,** as R12c measured: 7.2e7 → 5.5e9 → 6.7e11 for 8 → 4 → 2 mm.
- **The multigrid's work grows as n^1.0–1.1:**
  - (128 + 1) × 2.6e6 = 3.4e8 at 8 mm;
  - 132 × 2.3e7 = 3.0e9 at 4 mm;
  - 148 × 1.8e8 = 2.6e10 at 2 mm;
  - setup not counted, about 1–2 cycles' worth of time.
- **In multiply–adds the multigrid is cheaper than the factorisation from 4 mm down,** by 1.8× at 4 mm, 5× at 3 mm and 26× at 2 mm (to 1e-6).
- **In time it is not, until 2 mm.** The cycle's sparse products ran at about 0.9 GFLOP/s on one loaded core (3 mm: 139 cycles × 5.0e7 in 8.0 s). faer's supernodal factorisation ran at about 15–25 GFLOP/s (3.8e10 in 2.4 s). The cycle is bound by memory bandwidth: 12 bytes per stored entry for two operations. The factorisation's dense blocks are bound by arithmetic.

**Crossover (measured, one thread):** between 3 and 2 mm.

| Cell | Direct, s | Multigrid to 1e-2 (setup + solve), s | Multigrid to 1e-6, s |
|---|---|---|---|
| 3 mm | 2.4 | 1.1 + 3.7 | 1.1 + 8.0 |
| 2 mm | 54 | 4.3 + 15.8 | 4.3 + 33 |

**On 8 threads** (`RAYON_NUM_THREADS=8`; faer stays on one), measured right after, at a load average of 71–100:

| cell | direct factorise + solve s | MG setup s | CG to 1e-6 s | CG to 1e-2 s |
|---|---|---|---|---|
| 8 mm | 0.010 | 0.062 | 0.91 | 0.31 |
| 5 mm | 0.19 | 0.23 | 4.9 | 1.8 |
| 4 mm | 0.50 | 0.48 | 5.6 | 2.0 |
| 3 mm | 2.5 | 1.1 | 12.0 | 5.4 |
| 2 mm | 131 | 4.2 | 38 | 19.6 |

The counts were identical to the one-thread run, iteration for iteration. The times were not better than on one thread. With 70–100 runnable threads on 24 hardware threads, a parallel loop waits on its slowest, descheduled thread (judgement). The thread scaling is the main number the quiet-machine run must supply. The direct solve's 131 s at 2 mm (54 s in the one-thread run, 22–29 s in R12c) shows how far the load moves a single timing.

## 6. Newton on the block, and the arm

### 6.1 Newton on the pressed block

`measure_newton_on_a_pressed_block`: R12c's block at activation 1, both ends held, and the top pressed down by 4 % and moved 2 mm sideways. Every node starts on the same affine map. Force tolerance 1 mN. A fresh hierarchy for every system (the committed code), 4 threads, load average about 90–100.

| cell | free | solver | s | Newton it. | positive steps | linear it. | MG multiply–adds | largest distance from direct |
|---|---|---|---|---|---|---|---|---|
| 8 mm | 2,592 | direct | 0.57 | 4 | 2 | — | — | — |
| 8 mm | 2,592 | multigrid | 5.16 | 6 | 2 | 256 | 6.8e8 | 1.7e-4 mm |
| 6 mm | 6,144 | direct | 0.90 | 5 | 2 | — | — | — |
| 6 mm | 6,144 | multigrid | 9.45 | 6 | 2 | 270 | 2.0e9 | 1.5e-4 mm |
| 5 mm | 9,477 | direct | 1.71 | 5 | 2 | — | — | — |
| 5 mm | 9,477 | multigrid | 16.5 | 6 | 3 | 283 | 4.1e9 | 9.7e-5 mm |
| 4 mm | 17,787 | direct | 6.02 | 5 | 2 | — | — | — |
| 4 mm | 17,787 | multigrid | 19.7 | 6 | 2 | 280 | 6.5e9 | 9.5e-5 mm |
| 3 mm | 38,808 | direct | 27.1 | 5 | 2 | — | — | — |
| 3 mm | 38,808 | multigrid | 52.7 | 7 | 2 | 367 | 1.9e10 | 2.6e-5 mm |

**Reading:**
- **One balance.** Both reach the same balance, within 3e-5 to 2e-4 mm; the block has only one.
- **The inexact steps cost one or two Newton iterations,** each a brick evaluation that is the same for both solvers.
- **Linear work per Newton iteration** stays near 43–52 cycles at every size. The multiply–adds grow as n.
- **Time.** The gap closes from 9× at 8 mm to 1.9× at 3 mm. Extrapolating the two trends crosses between 3 and 2 mm (est.), as for the single solve.
- **An earlier run kept the hierarchy within the search** (commit `465d8052`, reverted in `e9a4ba0d`). Its counts were much the same: 265, 288, 287, 287 and 396 linear iterations.

### 6.2 The arm at 8 mm: shadow mode

`TISSUE_PATH=multigrid-shadow SOLVER_STOP=first`, the curl's first balance, 8 threads, a fresh hierarchy for every system (the committed code). A repeat on 4 threads gave the same counts.

| | exact stiffness | positive stiffness |
|---|---|---|
| systems | 142 | 109 |
| free coordinates | up to 9,453 | up to 9,453 |
| factorisation failed | 109 | 0 |
| multigrid setup failed / CG truncated | 53 / 54 | 0 / 0 |
| CG iterations per system | 8.7 | 12.2 |
| mean forcing tolerance | 0.093 | 0.098 |
| multiply–adds in the cycles | 2.4e10 | 2.6e10 |
| operator complexity | 1.13 (where set up) | 1.13 |
| largest hierarchy | 21 MB | 22 MB |
| MG setup s / iterations s | 90 / 74 | 64 / 58 |
| direct s, same run | 12.8 | 7.9 |
| answer's distance from direct (median, largest) | 0.72, 0.98 | 0.42, 1.0 |

**Reading:**
- **Detecting indefiniteness.** The multigrid flagged 107 of the 142 exact stiffnesses as indefinite (a failed setup or a truncation); the factorisation found 109. A repeat on 4 threads with the committed code gave the same counts, solve for solve. It also recorded each system's pair of verdicts:

| Factorisation | Multigrid | Systems |
|---|---|---|
| succeeded | went on | 33 |
| failed | stopped (53 failed setups, 54 truncated) | 107 |
| succeeded | stopped | 0 |
| failed | went on | 2 |

So the multigrid agreed with the factorisation on 140 of 142 exact stiffnesses. In the 2 it missed, CG converged to the forcing tolerance without meeting the negative direction, and its step was a Newton step on an indefinite matrix. The slope test still guards descent. The arm's systems held about 1.04 million stored entries each, 110 a row, against 81 for a bare lattice: the contact blocks.
- **The answers are far apart.** The differences of 0.4–0.7 are what a relative residual of 0.1 allows on this ill-conditioned system: that is the inexact Newton step, not an error.
- **The setup dominated:** 155 s against 132 s of iterations. That led to keeping the hierarchy between steps (section 6.3).
- **Per-solve cost.** The direct solves took 21 s in all, about 80 ms each. The multigrid took about 1.1 s each. Its cycles ran at about 0.2 GFLOP/s here (5.0e10 in 132 s on 8 oversubscribed threads), against about 0.9 GFLOP/s on one thread on the block.

### 6.3 The arm at 8 mm: multigrid steps

`TISSUE_PATH=multigrid SOLVER_STOP=first`, fresh setups, 8 threads:

| | direct | multigrid |
|---|---|---|
| first search: Newton it. (positive) | 125 (97) | 111 (76) |
| second search | 17 (12) | 26 (12) |
| first balance, s | 146 | 640 |
| CG iterations per system, exact / positive | — | 36.9 / 42.2 |
| MG setup s / iterations s | — | 132 / 419 |
| stored energy, J | −1.532068 | −1.531605 |
| elbow joint force (first component) | 1.47478 | 1.47287 |
| largest node distance from direct, by body | — | 35.0, 27.8, 0.20, 0.15, 0.33, 0.74, 0.023, 0.003, 0.13 mm |
| median node distance, by body | — | 0.036, 0.111, 0.003, 0.006, 0.005, 0.023, 0.004, 0.00001, 0.001 mm |

**Reading:**
- **The search converges** with inexact multigrid steps, in fewer Newton iterations.
- **It lands in another balance** for bodies 0 and 1, as P1's path-changing trial did (35 mm there too). Every path-changing method meets this (I46, R12c 2.2). So the multigrid's steps cannot be adopted for the curl until the curl's stated tolerances are checked against the direct path.
- **The searches differ,** so its systems needed 37–42 CG iterations each, against 9–12 in the shadow run.

**Keeping the hierarchy between steps was tried and reverted.** Commit `465d8052` kept a search's hierarchy as the preconditioner of later systems, and rebuilt it when a solve took more than twice the iterations of the first with it, plus ten. On the same first balance (4 threads, load near 100):
- the setup time halved, 132 s → 64 s;
- the CG iterations per system rose from 37 to 46 (exact) and from 42 to 90 (positive stiffness);
- the balance took 1,015 s against 640 s;
- in counted work it was about 17,700 cycle-equivalents against 12,100, a setup being about 15 cycles.

Commit `e9a4ba0d` went back to a fresh hierarchy for every system. A smarter reuse would keep the aggregates and the tentative prolongation, which depend only on the pattern and the positions, and redo the smoothed prolongation and the Galerkin product. It was not tried.

### 6.4 The arm at finer cells

**The arm at 5 mm, shadow mode** (`SOLVER_SPACING=0.005 TISSUE_PATH=multigrid-shadow SOLVER_STOP=first`, 8 threads, load near 100). This run's shadow solves kept their hierarchy between steps (the binary of commit `465d8052`). That makes the multigrid's counts pessimistic by about the factor measured at 8 mm (section 6.3). The search itself is the direct one.

| | 8 mm (fresh) | 5 mm (kept hierarchy) |
|---|---|---|
| free coordinates, largest | 9,453 | 23,337 |
| stored entries per system | 1.04 M | 3.32 M |
| Newton iterations in the first balance | 142 (2 searches) | 328 (4 searches: 214, 43, 44, 27) |
| systems (exact + positive) | 142 + 109 | 328 + 207 |
| direct solves, s (total) | 19 | 279 |
| direct, s per system | 0.08 | 0.52 |
| multigrid setup + iterations, s | 147 + 123 | 262 + 1,775 |
| multigrid, s per system | 1.1 | 3.8 |
| ratio, multigrid over direct | 14× | 7.3× |
| CG iterations per system, exact / positive | 8.7 / 12.2 | 26.7 / 34.1 |
| largest hierarchy | 22 MB | 66 MB |
| definiteness: agreed / missed / false alarm | 140 / 2 / 0 | 320 / 8 / 0 |
| first balance, s | 407 | 2,713 |

**Reading:**
- **Not crossed at 5 mm.** The direct solve is 6.5 times dearer per system from 8 to 5 mm, and the multigrid 3.5 times. The ratio fell from 14× to 7.3×. At that pace (a factor of about 2 for each 1.6-fold refinement) the two would meet near 2.5–3 mm on the arm (est.). That is near the block's 2–3 mm.
- **The Newton iterations rose,** from 142 to 328 for the first balance. Mesh independence (`allgower1986-mesh-independence`) does not hold for this contact-coupled, folding problem. Every solver pays this, so it is the direct solver's cost too.
- **The definiteness test** agreed with the factorisation on 320 of 328 exact stiffnesses: 8 misses, no false alarm.

**The curl at 4 mm** (est.):
- **Per Newton iteration today at 8 mm** (R12c 1.4): about 0.30 s of work that grows with the cells, and about 0.07 s of factorisation. At 4 mm the first becomes about 2.4 s and the factorisation about 4.5 s, so the direct curl takes about 5 h.
- **The multigrid at 4 mm.** The systems' size is near the block's at 2–3 mm, about 75,000 coordinates. At about 10–40 CG iterations per system and two systems per iteration, and with the cycle at about 1e8 multiply–adds, the linear work is 2–8e9 per Newton iteration. That is about 2–8 s at the measured 1 GFLOP/s on one core.
- **So at 4 mm the multigrid is at best level with the factorisation's 4.5 s,** unless the cycle gets faster (section 10) or threads pay. The curl at 4 mm would then take 3–5 h against 5 h, if the Newton iterations stay as they are.
- **At 3 mm** the factorisation's share grows fivefold more and the multigrid's twofold, so the gain would be 2–4× on the curl, about 21 h → 6–10 h.

These are estimates from block-shaped systems. The arm's own systems at 4–5 mm still have to be measured.

## 7. The mixed form

**On the fibre-less block** (section 4's table and the β sweep, measured): MINRES iterations to 1e-8 at ν = 0.49997.

| β | 8 mm | 4 mm |
|---|---|---|
| 0.1 | 228 | 426 |
| 1 | 107 | 191 |
| 3 | 78 | 137 |
| 10 | 67 | 132 |
| Displacement-only CG, for comparison | 407 | 549 |

**On R12c's block with fibres.** At activation 1 the block's exact stiffness at the reference shape is not positive definite (nor at activation 0, both ends held). So the matrix used is the mixed form's own positive stiffness (`MixedSystem::for_solid_positive`): each brick's shape-changing part is clamped and its volume-changing part kept. It is solved three ways: directly, in its condensed form; by displacement-only CG; and by MINRES, with β = 10. Measured on 2 threads.

| cell | free | direct s | CG to 1e-6: it., diff. | CG to 1e-2: it., diff. | MINRES to 1e-6: it., diff. | MINRES to 1e-2: it., diff. |
|---|---|---|---|---|---|---|
| 8 mm | 2,592 | 0.06 | 128, 9e-9 | 52, 8e-5 | 72, 6e-7 | 15, 4e-3 |
| 6 mm | 6,144 | 0.19 | 123, 5e-9 | 48, 5e-5 | 96, 9e-7 | 16, 3e-3 |
| 5 mm | 9,477 | 0.37 | 138, 3e-9 | 59, 4e-5 | 99, 4e-7 | 19, 3e-3 |
| 4 mm | 17,787 | 2.2 | 131, 2e-9 | 57, 2e-5 | 112, 4e-7 | 17, 3e-3 |
| 3 mm | 38,808 | 4.4 | 138, 2e-9 | 62, 1e-5 | 139, 8e-7 | 19, 2e-3 |

MINRES's tolerance is in the preconditioner's norm, so its rows are not at the same accuracy as CG's. At equal answers (1e-6 against 1e-2 for CG, both about 1e-5 to 1e-6 from direct), MINRES needs 72–139 iterations and CG 48–62. **With active fibres the mixed form does not help.** The fibres' stiffness along the block, about 10² times the shear modulus, dominates the conditioning there, and the volumetric part matters less (judgement).

**Reading:**
- **Robust in ν, as `klawonn1998` predicts for a penalty term.** The iterations are the same from ν = 0.499 to 0.49997.
- **Not robust in h.** The count about doubles from 8 to 4 mm. Two causes are possible (judgement):
  1. Q1/P0 is not inf-sup stable. Its inf-sup constant falls with h on some meshes and boundary conditions, so the Schur complement is not spectrally equivalent to the pressure mass matrix uniformly in h (`elman-silvester-wathen-2014` chapter 3 discusses Q1–P0 and its stabilisation).
  2. The diagonal Schur approximation `g_eᵀ D⁻¹ g_e` is itself an h-dependent approximation.

  The test that would separate them, the exact Schur complement on a small block, was not run.

**What the full tissue formulation would need** for the mixed solve in the Newton loop. None of it changes the default element or its answer:

1. **Per-brick data from `System::evaluate_keeping`:** the brick's nodes in system numbering, `g_e = ∇θ`, `c_e = w V U''(θ)` (w the brick's weight). `ElementResponse` returns them now; `System` and `Solid::add_responses` would have to keep them, like `KeptStiffness`.
2. **The displacement block from the assembled exact stiffness,** `A' = K − Σ_e (1 − β μ/κ) c_e g_e g_eᵀ`. This needs no second assembly. The subtraction loses about log₁₀(κ/μ) ≈ 4 of 16 digits in the bulk-dominated entries, which leaves 12 (computed here).
3. **The tied nodes:** each `g_e` mapped through the extension, `Eᵀ g_e`, as the stiffness is reduced.
4. **The contact, tie and attachment terms** stay in `A'`; nothing changes for them.
5. **The positive stiffness:** clamp `A_e`'s eigenvalues and keep `c_e g_e g_eᵀ` (positive while ln θ < 1). This is a different and cheaper projection than clamping `K_e`, so it changes the path.
6. **Definiteness:** `A'` SPD and `C₁ > 0` imply `K` SPD. A CG with truncation on `A'`, or a failed setup, would trigger the positive stiffness, as now. This is stricter than today's test: some steps that are exact now would become positive steps.
7. **The Krylov method:** MINRES as prototyped, or GMRES with Klawonn's block-triangular preconditioner.
8. **Better scaling in h:** a pressure Schur approximation that is uniform in h, or a stabilised element. The second is a formulation change; it would need the owner's decision and a curl re-measured against its tolerances.

## 8. Checks

- **With every option off, results are unchanged bit for bit.** `LinearSolver::Direct` is the default. Under it the Newton loop runs the same calls in the same order: the forcing term is computed only for the other two, and the new element fields are outputs only. Evidence:
  - `newton_with_the_multigrid_reaches_the_direct_balance_and_the_shadow_changes_nothing` shows the shadow mode bit-identical to `Direct`;
  - the existing bit-for-bit tests of P1/P2 (`tissue_cost.rs`, the direct solver's kept-order test) pass;
  - on the arm, the curl's first balance with `multigrid-shadow` and with no option wrote byte-identical state dumps (`cmp`, section 6.2).
- **Thread independence.** `the_multigrid_gives_the_same_bits_on_one_thread_and_on_several` runs the setup and solve on a pool of one thread and on one of five, and compares them bit for bit.
- **Workspace tests** (`cargo test --workspace --no-fail-fast`, measure profile, `biomech/parallel`): 83 test binaries pass and 6 fail. The 7 failing tests are the 7 the brief lists:
  - `elbow_strength_compared_with_frey_law_2012` (elbow flexion at 15°, −2.02 SD);
  - `wrist_strength_compared_with_measurements`;
  - `shoulder_fibre_lengths_over_the_ranges_of_motion` (supraspinatus 0.38);
  - `the_atlas_arm_curls_a_two_kilogram_weight` (strayed 0.21° in this run; I47 records 0.20°; this line model does not use the tissue solver);
  - the two chapter-table tests in `arm_part.rs`;
  - `a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`.
- **Other checks:**
  - `cargo clippy -p biomech --all-targets --features parallel`: no warnings.
  - `cargo fmt --check` on `biomech` and `biomech_arm`: clean.
  - The wasm32 build of `biomech`, and `./book/build.sh`: pass.
  - `node tools/labcheck/labcheck.mjs`: 74 laboratories, 0 failed.

## 9. How to re-time on a quiet machine

```text
RAYON_NUM_THREADS=1 cargo test --profile measure --features parallel -p biomech --test multigrid_cost -- --ignored --nocapture --test-threads 1 direct_solver
RAYON_NUM_THREADS=8 cargo test --profile measure --features parallel -p biomech --test multigrid_cost -- --ignored --nocapture --test-threads 1 direct_solver
cargo test --profile measure --features parallel -p biomech --test multigrid_cost -- --ignored --nocapture --test-threads 1 rate
MIXED_AUGMENTATION=10 cargo test --profile measure --features parallel -p biomech --test multigrid_cost -- --ignored --nocapture --test-threads 1 mixed_form
cargo test --profile measure --features parallel -p biomech --test multigrid_cost -- --ignored --nocapture --test-threads 1 newton_on
TISSUE_PATH=multigrid-shadow SOLVER_STEPS=2 cargo test --profile measure --features biomech/parallel -p biomech_arm --test solver_cost -- --ignored --nocapture --test-threads 1 measure_the_curl
```

`MULTIGRID_SIZES=4,3` narrows the cell sizes. `MULTIGRID_THETA`, `MULTIGRID_DEGREE` and `MULTIGRID_COARSE` change the settings. `SOLVER_SPACING=0.004 SOLVER_STOP=first` gives the arm's first balance at 4 mm.

## 10. Limits, and what is needed to make it the default at finer cells

**Limits:**
- **κ/μ.** The displacement-only form's iterations grow with κ/μ (section 4). On the fibre-reinforced block they were 130–150, but nothing guarantees that bound on the arm's folded, contact-coupled states.
- **The definiteness test** is weaker than a factorisation's (section 2.5). So `multigrid` changes the path and needs the I46 comparison.
- **The cycle's speed.** It runs at about 1 GFLOP/s, bound by memory, against faer's 15–25. On one thread the crossover is below 3 mm.
- **The setup is redone for every matrix.** It costs about 10–20 cycles: on the arm it was about half the multigrid's time. Keeping the whole hierarchy through a search made it slower overall (section 6.3). Keeping only the aggregates and the tentative prolongation, which depend only on the pattern and the positions, was not tried.
- **The mixed form is a prototype for one body.** It is not in the Newton loop, and its iterations grow with refinement.

**Needed for the default at 4 mm and finer** (ordered by expected gain; est.):
1. **The mixed form in the Newton loop** (section 7's list): 3–5× fewer iterations at the arm's ν.
2. **A faster cycle:** 3 × 3 block storage (12 → 8.9 bytes an entry); the preconditioner's matrices in 32 bits (→ 4.4 bytes; R12c 2.4). Together about 2–3× on the cycle. Plus a cheaper setup: the aggregates kept through a search, and fewer power iterations.
3. **Threads:** the cycle can scale with threads where faer does not. On this machine at load 70–100 it did not (section 5); a quiet-machine measurement decides.
4. **A factorisation-free definiteness certificate** (section 2.5), then the I46 test on the curl: the stated tolerances on joint angle, joint force and surface position against the direct path.
5. **A quiet-machine timing** of the arm's first balance and a few curl steps at 4 and 5 mm with `multigrid` and `multigrid-shadow`.

## Sources

Registry ids used: `vanek-mandel-brezina-1996`, `baker-kolev-yang-2010`, `benzi-golub-liesen-2005`, `eisenstat-walker-1996`, `dembo-eisenstat-steihaug-1982`, `steihaug-1983`, `mcadams2011-skinning`, `li2020-ipc` (all in `reference/sources/solver-performance.toml` or older files). R12c's proposed ids `zhu2010-multigrid` and `klawonn1998` are repeated below so this report stands alone.

New sources, for the registry's owner to add. "Recalled" means the method was known before this round and implemented from that knowledge; the bibliographic record was checked against Crossref on 2026-11-17, but the text was not re-read this round. These are therefore leads for their numbers, and authorities only for the methods as implemented and tested here.

| Proposed id | Citation | DOI | Read depth |
|---|---|---|---|
| `adams2003-chebyshev` | Adams M, Brezina M, Hu J, Tuminaro R (2003). Parallel multigrid smoothing: polynomial versus Gauss–Seidel. Journal of Computational Physics 188(2):593–610. | 10.1016/S0021-9991(03)00194-3 | Crossref record; method recalled |
| `vanek2001-convergence` | Vaněk P, Brezina M, Mandel J (2001). Convergence of algebraic multigrid based on smoothed aggregation. Numerische Mathematik 88:559–579. | 10.1007/s211-001-8015-y | Crossref record |
| `paige-saunders-1975` | Paige CC, Saunders MA (1975). Solution of sparse indefinite systems of linear equations. SIAM Journal on Numerical Analysis 12(4):617–629. | 10.1137/0712047 | Crossref record; method recalled |
| `elman-silvester-wathen-2014` | Elman HC, Silvester DJ, Wathen AJ (2014). Finite Elements and Fast Iterative Solvers, 2nd ed. Oxford University Press. | ISBN 978-0-19-967879-2 | recalled (algorithm 4.1, preconditioned MINRES; chapter 3, Q1–P0) |
| `silvester-wathen-1994` | Silvester D, Wathen A (1994). Fast iterative solution of stabilised Stokes systems. Part II: using general block preconditioners. SIAM Journal on Numerical Analysis 31(5):1352–1367. | 10.1137/0731070 | Crossref record |
| `klawonn1998` | Klawonn A (1998). Block-triangular preconditioners for saddle point problems with a penalty term. SIAM Journal on Scientific Computing 19(1):172–184. | 10.1137/S1064827596303624 | Crossref record |
| `zhu2010-multigrid` | Zhu Y, Sifakis E, Teran J, Brandt A (2010). An efficient multigrid method for the simulation of high-resolution elastic solids. ACM Transactions on Graphics 29(2):16. | 10.1145/1731047.1731054 | as R12c (sections) |
| `vanka1986` | Vanka SP (1986). Block-implicit multigrid solution of Navier–Stokes equations in primitive variables. Journal of Computational Physics 65(1):138–158. | 10.1016/0021-9991(86)90008-2 | Crossref record |
| `braess-sarazin-1997` | Braess D, Sarazin R (1997). An efficient smoother for the Stokes problem. Applied Numerical Mathematics 23(1):3–19. | 10.1016/S0168-9274(96)00059-1 | Crossref record |
| `schoberl1999` | Schöberl J (1999). Multigrid methods for a parameter dependent problem in primal variables. Numerische Mathematik 84(1):97–119. | 10.1007/s002110050465 | Crossref record |
| `benzi-olshanskii-2006` | Benzi M, Olshanskii MA (2006). An augmented Lagrangian-based approach to the Oseen problem. SIAM Journal on Scientific Computing 28(6):2095–2113. | 10.1137/050646421 | Crossref record |
| `brandt1977` | Brandt A (1977). Multi-level adaptive solutions to boundary-value problems. Mathematics of Computation 31(138):333–390. | 10.1090/S0025-5718-1977-0431719-X | Crossref record |
| `allgower1986-mesh-independence` | Allgower EL, Böhmer K, Potra FA, Rheinboldt WC (1986). A mesh-independence principle for operator equations and their discretizations. SIAM Journal on Numerical Analysis 23(1):160–169. | 10.1137/0723011 | as R12c (registry) |
| `saad2003` | Saad Y (2003). Iterative Methods for Sparse Linear Systems, 2nd ed. SIAM. | 10.1137/1.9780898718003 | recalled (§6.7, Lanczos and CG) |
