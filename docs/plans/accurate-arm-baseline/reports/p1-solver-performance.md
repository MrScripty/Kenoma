# P1: where the tissue solve spends its time, and how to make it faster without changing the answer

Round P1, 2026-11-16. The owner asked: "we should launch another subagent to do algo optomization research so we can solve the physics faster. Our curl simulation is extremly slow. im sure we could make it much faster without loosing accuracy." This round measures and researches. It does not rewrite the solver. Two small changes that give the same answer bit for bit were prototyped and committed separately (section 5).

**Labels.** "Measured" numbers come from runs made in this round. Their logs are in the session's scratch directory, `p1/`. **(est.)** marks this round's own estimate. Every source id is registered in `reference/sources/solver-performance.toml` (53 new entries, made for this round), or in an older registry file where the id says so. Read depth is stated there: only `longva2023-pitfalls`, `chen2024-abs-eigen` and `cholmod-licence` were read in full. Most of the rest were read as abstracts or named sections only. Speed-ups quoted from them are leads, not results.

## 1. Summary

- **Most of the time goes into forming the stiffness matrix, not into solving with it.** In the curl's first steps, measured in the build the curl test uses:
  - 76 % goes into evaluating the energy with its stiffness. Of the whole: element stiffnesses 32 %, removing their negative curvature 16 %, rebuilding and reducing matrices for the tied nodes 23 %, contact terms 4 %.
  - Line searches take 10 %.
  - The sparse factorisation takes 2.4 %, failed attempts included. All linear algebra together takes 7.7 %.
- **The direct solver is not the bottleneck.** It factorises the roughly 9,300 free coordinates in about 37 ms. Faster linear solvers (AMG, supernodal libraries, GPU) would buy little at this size.
- **83 % of Newton iterations pay twice.** The exact stiffness is assembled and factorised, the factorisation fails because the matrix is not positive definite, and then the positive stiffness is assembled and factorised again. This is the largest algorithmic waste.
- **The curl runs in an unoptimised build.** The test runs in Cargo's `dev` profile, where `biomech` is at `opt-level = 2` with debug assertions and incremental code generation. The same code built with `--release` evaluates element stiffnesses about 3× faster and gives the same numbers bit for bit (section 4).
- **Measured gain from no algorithm change:**
  - What was done: the release build, element evaluation on 4 threads, and the two cached matrix patterns.
  - Result: the curl's setup, removing the atlas's overlap in six stages, fell from 2,626 s to 1,059 s (2.5×). The shapes, energies and joint forces came out bitwise identical.
  - The machine was heavily loaded throughout (load average 33–46 on 24 hardware threads), so every wall time here is inflated. Ratios between runs made side by side are the meaningful numbers.
- **A warning for every method that changes the search's path.** Trying the exact stiffness less often settled the nine bodies in a different balance (section 5). Both passed the same 10 mN force test, yet the biceps and triceps were up to 35 mm apart and the stored energy differed by 0.036 J. Such methods must be judged on the curl test's measured results, and the reference state needs defining first.
- **Expected gains** (est.):
  - The bitwise-exact steps (section 7, steps 1–3): 3–5× on the curl. They are the release build, the cached patterns, parallel bricks, and a faster reduction of tied nodes and contact blocks. The first three measured 2.2× over the whole run on the loaded machine.
  - Adding the path-changing steps (fewer exact attempts, the absolute-value eigenvalue filter, a predictor), once a reference is agreed: 10–20× overall. This takes a curl step from about 17 s towards 1–2 s.

## 2. What the solver does, confirmed and corrected from the code

The brief's description is right in outline. Corrections and details:

- **The tissue is massless.** It is brought to balance once per skeleton step by `CoupledTissue::step` (`tissue/coupled.rs`). The skeleton is advanced by velocity Verlet with one tissue solve per step (`tissue/motion.rs`). With rate-dependent fibres, each solve minimises the step's incremental potential. Settling and turning the elbow use the same solve with the fibres held still.
- **All nine bodies are solved as one system.** The 20 contact pairs join them into a single group: 6,351 nodes, 3,399 bricks, 9,578 surface vertices on 8 mm cubes. The brief's "about 1,300 cubes each" overstates the size: the nine bodies have 134–541 cubes each.
  - Because the outer corners of cut cubes are tied to whole cubes (`tissue/extension.rs`) and bound nodes are held, only about 9,300 coordinates are free at a factorisation. This was measured as the mean over 1,874 factorisations.
  - The `parallel` feature therefore does nothing for the curl today: it only solves separate groups side by side.
- **Newton's method** (`tissue/newton.rs`):
  - Each iteration assembles the exact stiffness and tries a sparse Cholesky factorisation (faer 0.24, AMD ordering, simplicial or supernodal chosen by faer).
  - If that fails, the matrix is not positive definite. The whole system is then evaluated again with the "positive" stiffness, which clamps each brick's 24 × 24 matrix to non-negative eigenvalues by a full symmetric eigensolution (`teran2005-quasistatic` in spirit; `longva2023-pitfalls` §4.2.3 calls this numerical projection). That matrix is factorised again.
  - The line search backtracks on the total potential. Each trial evaluates energy and forces without the stiffness.
- **The symbolic analysis is kept only within one search.** Each search starts a new `DirectSolver`. Within a search it is redone whenever the set of contact blocks changes; measured, 197 of 215 analyses were redone inside a search during settling.
  - `minimise_reusing` exists, but the coupled tissue calls `minimise`.
  - Between searches nothing is kept. This includes the analysis and the matrix patterns, and also a factor that could start the next step.
- **Contact:**
  - Bones: a penalty on signed-distance grids with augmented-Lagrangian pressures.
  - Muscle against muscle: points held against frozen planes through their closest point on the other body's deformed triangles (`tissue/mesh_contact.rs`, a BVH and winding-number tree rebuilt per reading).
  - After each balance the pressures and planes are updated and the balance sought again: up to 10 times, stopping after 2 updates that do not reduce the deepest point.
  - Contact couplings fall outside the matrix's fixed pattern and are kept in a `BTreeMap` of extra blocks: 52,700 extra 3 × 3 blocks per factorisation on average while settling.
- **Tied nodes are reduced afterwards.** With tied nodes, every evaluation of the stiffness builds a new zero matrix over all nodes, assembles into it, and then reduces it to the unknowns block by block (`System::evaluate`, `Extension::reduce`). Each block of the full matrix is spread over up to 64 blocks of the reduced one, each found by binary search, and every contact block goes through the `BTreeMap`.

## 3. The profile

### How it was measured

- **Timers, not a sampling profiler.** `perf` is not usable without root (`perf_event_paranoid` = 4).
  - Wall-clock timers and counters were put into `System::evaluate`, the brick loop, each contact term, the extension reduction, the direct solver and the Newton loop.
  - The instrumentation is a scratch patch, `p1/instrumentation.patch`, and was not committed. Its overhead is two clock reads per brick, a few tens of nanoseconds against tens of microseconds per brick.
- **The run** (`crates/biomech_arm/tests/p1_profile.rs`, scratch, not committed) follows the curl test:
  - builds the nine bodies;
  - settles them in six stages;
  - turns the elbow to 20° in nine solves;
  - takes the curl's first 12 steps of 5 ms;
  - writes every node position, the energy and the joint force after each phase.
- **Build:** the curl test's own profile (`cargo test`, `dev`: `biomech` and dependencies at `opt-level = 2` with debug assertions; `biomech_arm` and the test at `opt-level = 0`), on one thread.
- **The machine was heavily loaded.** Another agent's curl and about 25 other simulation processes ran throughout, at load average 33–46 on 24 hardware threads, so this process got about two thirds of a core. Absolute times are therefore about 1.5–3× those of an idle machine.
  - The round-8 ledger's 17–21 s per step was measured on a quieter machine. The shares below are what matters.
  - The 12 steps measured are the start of the lead-in, which needs more iterations than the average step: 27 against the round-8 mean of 12.5.

### Curl steps (12 steps, dev build, one thread): 683 s, 57 s a step

| Where | Seconds | Share |
|---|---|---|
| **Evaluations with the stiffness** (621) | **518** | **75.9 %** |
| – brick energy, forces and 24 × 24 stiffness (2.1 M brick evaluations, 103 µs each) | 216 | 31.7 % |
| – removing negative curvature (eigensolutions in positive evaluations) | 110 | 16.1 % |
| – reducing the full matrix to the unknowns (`Extension::reduce`) | 97 | 14.2 % |
| – building a new full zero matrix for every evaluation (`System::full_pattern`) | 61 | 9.0 % |
| – contact with bone, stiffness | 13 | 1.9 % |
| – contact between muscles, stiffness | 13 | 1.9 % |
| – adding brick blocks into the matrix, ties | 6 | 0.9 % |
| **Line-search trials** (902, energy and forces only) | **68** | **10.0 %** |
| – of which bricks / bone contact / muscle contact | 60 / 11 / 2 | |
| **Linear algebra** | **53** | **7.7 %** |
| – building the sparse matrix from triplets (sorting) | 26.6 | 3.9 % |
| – symbolic analysis (105, of which 85 redone within a search) | 7.3 | 1.1 % |
| – numeric factorisation that succeeded (327) | 12.2 | 1.8 % |
| – numeric factorisation that failed, the exact stiffness not positive definite (272) | 4.3 | 0.6 % |
| – triangular solves | 2.1 | 0.3 % |
| Contact readings between balances (pressures, planes, BVH and winding trees) | 25.5 | 3.7 % |
| Load on the skeleton after the solve, reduced patterns at the start of each search, fibre accounting | 19.7 | 2.9 % |

- **Newton:** 327 iterations in 22 searches.
  - The 12 tissue solves needed 8 re-solves after pressure updates and 2 halvings.
  - 272 iterations (83 %) needed the positive stiffness, so each iteration evaluated the stiffness 1.9 times.
  - Line-search trials averaged 2.8 per iteration.
  - Iterations per step: 77, 17, 13, 23, 12, 17, 15, 9, 29, 19, 43, 53.
  - Cost per iteration: 2.1 s.

### Setup (dev build, one thread)

| Phase | Wall | Searches / iterations / positive | Stiffness evaluations | Line search | Linear algebra | `reduce` + `full_pattern` |
|---|---|---|---|---|---|---|
| Settling, 6 stages (`settle(6)`) | 2,626 s | 18 / 894 / 765 (86 %) | 2,072 s (79 %) | 308 s (12 %) | 200 s (7.6 %) | 644 s (24.5 %) |
| Turning to 20° (`bring`, 9 solves) | 1,479 s | 42 / 686 / 511 (74 %) | 1,137 s (77 %) | 175 s (12 %) | 111 s (7.5 %) | 360 s (24.3 %) |

- **The first search dominates settling.** The first stage's first search alone took 180 iterations, 151 of them with the positive stiffness.
- **Turning the elbow halves its bound nodes' motion often.** It ran 42 searches for 14 balances: 28 extra searches carried the bound nodes in halves after a failed search.

### Answers to the brief's questions

- **Element evaluation:** 32 % of curl steps, and 16 % more for the eigensolutions of the positive stiffness.
- **Assembly:** adding brick blocks is under 1 %. Rebuilding and reducing the matrix for the tied nodes is 23 %, and turning blocks into a sparse matrix is 4 %.
- **Factorisation and solves:** 2.7 % including failed attempts and analysis.
- **Contact:** contact terms 4 %, readings and BVH and winding trees 3.7 %. Contact acts mostly indirectly:
  - its blocks (52,700 per matrix) make the reduction and the matrix conversion slow;
  - its changing pattern forces re-analysis;
  - its pressure updates repeat whole searches, 8 extra searches in 12 steps.
- **Line searches and fallbacks:** line searches 10 %. The fallback costs about a third of all time (est.): the positive evaluation, about 16 % in eigensolutions plus the second assembly and reduction, and the failed factorisation.
- **Newton iterations per step:** 9–77 in the lead-in (27 mean). Round 8 averaged 12.5 over the whole curl.
- **Repeated setup work:**
  - the full zero matrix is rebuilt on every evaluation (9 %);
  - the reduced pattern at the start of every search (1.8 %);
  - the symbolic analysis in every search and on every change of contact pattern (1.1 %);
  - the BVH and winding trees on every reading (2 %).

## 4. Does the build matter? Yes

`Cargo.toml` optimises `biomech` and every dependency at `opt-level = 2` in development builds. But `cargo test` still uses the `dev` profile:
- debug assertions and overflow checks are on;
- incremental compilation splits each crate into many code-generation units, which stops nalgebra's small fixed-size matrix code from being inlined well;
- `biomech_arm`, which holds the curl's driver code, is at `opt-level = 0`. Its own work is small: the fibre account takes 0.08 s per step.

A benchmark on a 9 × 9 × 42 block of muscle (3,402 bricks, 12,300 free coordinates), fully active, was built four ways and run interleaved three times on the loaded machine. The table gives the fastest of three, in ms:

| Part | `dev` (as the curl runs) | `dev`, no debug assertions | `dev`, `biomech` at `opt-level = 3`, one codegen unit | `--release` |
|---|---|---|---|---|
| Energy and forces only | 54 | 35 | 34 | 32 |
| With the exact stiffness | 273 | 274 | 93 | 86 |
| With the positive stiffness | 696 | 456 | 281 | 247 |
| Numeric factorisation | 322 | 296 | 333 | 285 |
| Solve with the factor | 23 | 7.5 | 12 | 7.3 |
| Two Newton iterations from rest | 2,850 | 2,390 | 1,590 | 1,360 |

- **Results are the same bit for bit in every build.** The same iterations, residual and energy to all 17 digits. Rust does not reorder or contract floating-point operations at any optimisation level.
- **Debug assertions** slow the gradient, the eigensolution and faer's solves.
- **`opt-level = 3` and one codegen unit** speed the element stiffness by 3×.
- **The factorisation** is unaffected; faer is a dependency and is already optimised.

Recommendation: run every long measurement with `--release`, e.g. `cargo test --release -p biomech_arm --features parallel --test tissue_lift -- --ignored …`. Change the commands in the test files' headers to match. Optionally, add a named profile (`[profile.measure]`, inheriting `release`, with `debug = "line-tables-only"`) so that profiling keeps line information.

## 5. Quick wins tried: same answer, measured speed-up

Two changes were committed on this branch, each on its own, with nothing else in either commit:

1. **`biomech: keep the system's matrix patterns instead of rebuilding them`.**
   - What it does: `System` makes the zero matrix over all nodes, and the reduced pattern, once on first use (`OnceLock`) and copies them afterwards. Adding a body or a term forgets them.
   - Effect: removes `full_pattern_build`, which fell from 142 ms to 2.3 ms per evaluation (9 % of curl steps), and most of the reduced-pattern cost at each search's start.
   - The matrices start out the same, so every sum is formed in the same order.
2. **`biomech: evaluate a body's bricks on several threads`** (the existing `parallel` feature).
   - What it does: each brick's response, including its positive clipping, is computed apart from the others with rayon, then added in brick order.
   - The energy, forces and matrix are summed in exactly the serial order, so the results are bitwise the same with or without the feature and for any number of threads.
   - Errors are reported for the first failing brick in brick order, as before.

**Verification.**

- **The real problem.** Run A was the original code with the timers, dev build, one thread. Run B had both changes, `--release`, `--features parallel`, 4 threads (`RAYON_NUM_THREADS=4`).
  - The trace of every search was identical: iterations, positive steps, residuals, deepest contact points.
  - The node positions, stored energy, joint force and pose are bitwise identical after settling, after turning and after each of the 12 curl steps (`cmp` of the dumps).
  - Run B used the instrumented build of the same code. The committed versions differ from it only by the timer calls removed.
- **Unit level.** The benchmark block gives the same Newton report to the last digit with 1, 2, 4 and 8 threads.
- **The test suites** that cover the changed code: `cargo test -p biomech` (all targets, with and without `parallel`) and `cargo test -p biomech_arm` (non-ignored targets). Results are listed under "Checks".

**Measured speed-up** of run B over run A. Both ran on the same loaded machine and overlapped for most of B:

| Phase | A: dev, 1 thread, original | B: release, 4 threads, both changes | Ratio |
|---|---|---|---|
| Settling | 2,626 s | 1,059 s | 2.5× |
| Turning to 20° | 1,479 s | 736 s | 2.0× |
| 12 curl steps | 683 s | 382 s | 1.8× (B's steps overlapped this round's own test suites, so this understates the gain) |
| Whole run | 4,796 s | 2,182 s | 2.2× |

Where B's time went while settling (1,059 s wall):
- **Evaluations with the stiffness:** 707 s (67 %). `Extension::reduce` alone took 312 s (29.5 %) and is now the largest single cost; it is serial.
- **Line-search trials:** 207 s (19.5 %).
- **Linear algebra:** 130 s (12 %). Triplet conversion 66 s, analysis 16 s, numeric factorisation 45 s, solves 3 s.
- **Contact readings:** 13 s.
- **Brick work** summed over the four threads was 726 CPU-seconds: 433 s for elements and 292 s for eigensolutions. That is at most about 180 s of wall time if the threads had had free cores.

Thread scaling of the brick evaluation alone on the loaded machine (benchmark block, release), in ms:

| Part | 1 thread | 2 | 4 | 8 |
|---|---|---|---|---|
| Exact stiffness | 83 | 74 | 52 | 69 |
| Positive stiffness | 255 | 231 | 117 | 113 |
| Forces only | 35 | 30 | 25 | 32 |

The machine had no idle cores, so these understate what an idle machine would give. The serial addition into the matrix (about 10 ms here) limits the exact stiffness in any case.

### A third experiment, not committed: try the exact stiffness less often

- **What it does.** After the exact stiffness fails to factorise, the next four iterations use the positive stiffness without trying the exact one, and skip its assembly. This is the "project on demand" Newton of `longva2023-pitfalls` (§5, algorithm 1), without its rule on the step length.
- **What changes.** It changes the path of the search, not the equation solved. The answer must meet the same 10 mN test, but it is not bitwise the same.
- **Run.** Settling only, release, 4 threads, `P1_POD=4`, on the same code as run B.

**Results** (run B in brackets):
- **Wall time:** 825 s (1,059 s), 1.28×. The two runs did not overlap the same other work, so this ratio is rough.
- **Newton iterations:** 898 (894), the same number.
- **Stiffness evaluations:** 1,073 (1,677), 36 % fewer.
- **Failed factorisations:** 161 (765).
- **Searches:** 20 (18). The pressure updates took two more searches.

**The settled shape is not the same.**
- Both runs end balanced to the 10 mN test, but node positions differ by up to 34.8 mm:
  - long head of biceps: median 2.4 mm, 640 of 861 nodes more than 1 mm apart;
  - short head of biceps: up to 27.5 mm;
  - lateral head of triceps: up to 27.9 mm;
  - brachialis: up to 22.5 mm;
  - long head of triceps: up to 16.0 mm;
  - medial head of triceps: up to 13.9 mm;
  - brachioradialis, pronator teres and extensor carpi radialis longus: under 1 mm.
- The stored energy is −0.7605 J against −0.7248 J; the experiment found a state 0.036 J lower.
- The elbow's joint force is 1.1811 against 1.1732 N·m (0.7 %).

**What this means.** The relaxed, touching muscles have balances, or near-balances, that the force test cannot tell apart. Which one a search reaches depends on its path: the pressures and held planes are updated between searches, and an update stops after two that do not reduce the deepest point. So:
1. **Path-changing methods must be judged on the test's measured results, not on node positions.** These are ranks 4, 5, 6, 8, 10 and 11 in section 6. This is check 3 of section 7, with the physical outputs as the criterion.
2. **The dependence on the path is itself an accuracy question for A7 and A8, independent of speed.** Two runs that differ only in how Newton steps are chosen settle the biceps up to 35 mm apart. Before any path-changing method is adopted, the owner should decide what the reference is. Options:
   - a tighter force tolerance in settling;
   - continuing the pressure updates until they converge;
   - checking that the settled state is a minimum (the exact stiffness positive definite there).

   This round did not investigate further.

## 6. Ranked plan

**Rank** orders by expected gain for cost, exactness first.

**"Same answer"** means:
- **bitwise:** the same floating-point operations in the same order;
- **to rounding:** the same equations, summed in another order, so the results agree to about 10⁻¹² relative;
- **to tolerance:** another path to the same balance, which meets the same 10 mN force test. Here the equilibria must be compared, because a non-convex problem with contact can have more than one balance;
- **changes physics:** a different model.

Gains are for the curl on the current mesh and are estimates unless marked measured.

| Rank | Method | Expected gain (est.) | Same answer? | Cost | Risk |
|---|---|---|---|---|---|
| 0 | **Release build** for measurements (section 4) | Measured 2–3× on brick evaluation; overall about 1.5–2× | bitwise | none | none |
| 1 | **Cache the full and reduced patterns** (committed) | Measured: removes 9 % plus 1.8 % | bitwise | done | none |
| 2 | **Parallel brick evaluation** (committed) | 2–4× on brick work on a busy machine, more on an idle one; about 1.5× overall | bitwise | done | low |
| 3 | **Assemble into the reduced matrix directly**, or reduce with a precomputed map, and replace the `BTreeMap` of contact blocks by a vector sorted once (stable sort by key keeps each block's addition order) | Removes most of the 14 % of `reduce` and the 4 % of triplet conversion. After 0–2 this is the largest serial cost (29.5 % of settling and 30 % of turning in run B) | bitwise with the map and the stable sort; to rounding if assembled directly as `Eᵀ Kₑ E` per brick | medium | low |
| 4 | **Do not try the exact stiffness every iteration.** After a failure, use the positive stiffness for N iterations and while the step is cut (`longva2023-pitfalls` §5, algorithm 1), and keep the exact brick matrices from the attempt instead of evaluating the constitutive law again for the positive one (this round's suggestion; no source read for it) | Removes the failed factorisation and one of the two assemblies in 83 % of iterations: 1.3–1.8× (est.). Measured on settling: 36 % fewer stiffness evaluations, 1.28× faster (rough), but a different settled shape (section 5) | to tolerance, **but measured to land in another balance** | low | medium: settling landed in another balance up to 35 mm away (section 5); projected Newton also converges more slowly near the answer (`longva2023-pitfalls` §4) |
| 5 | **A predictor for each step.** Start from the extrapolated shape, as now, plus one back-solve with the last factor for the change of bound-node positions and activation (a tangent predictor; `allgower-georg-2003`, registry only) | Fewer iterations per step: perhaps 27 → 10–15 in the lead-in (est.; no literature number found) | to tolerance (only the starting point changes) | low–medium | low; the line search already guards inverted bricks |
| 6 | **Absolute-value eigenvalue filter** instead of clamping to zero, or the trust-region switch between the two (`chen2024-abs-eigen`, `chen2024-trust-region-filter`) | Fewer iterations where the pressure dominates (ν = 0.49997 here). Chen et al. report a speed-up that appears above ν ≈ 0.47 and grows with ν and with volume change, 2.5× on average over the Thingi10k models under large deformation. Largest gain in settling (180-iteration searches) | to tolerance | trivial (one line) | low–medium: may slow small-deformation steps (`chen2024-abs-eigen` §8). Measure both |
| 7 | **Keep the symbolic analysis across searches and over contact changes.** Reserve the blocks of candidate contact pairs in the pattern (a superset with explicit zeros), use `minimise_reusing` in the coupled tissue, and compare patterns without copying 52,700 keys | Removes most of 1.1 % analysis and avoids re-analysis entirely | bitwise if the pattern is the same; to rounding if zeros are added (fill-in changes the order of operations) | medium | low |
| 8 | **Contact economy:** carry the pressures from step to step (already done); stop updating when the pressures change by less than a relative tolerance as FEBio does (`febio-sliding-elastic`) *in addition to* the penetration test; refit the BVH instead of rebuilding it (`vandenbergen1997-aabb`) | Fewer re-solves: 8 extra searches in 12 steps today. 1.2–1.5× (est.) | to tolerance if the penetration test stays; **changes the constraint accuracy if it replaces it** | low | low |
| 9 | **Parallel factorisation by body.** The nine bodies are coupled only through contact blocks; factorise each body on its own thread and handle the coupling by a Schur complement on the contact coordinates (`farhat-roux-1991`, abstract) or by a nested-dissection ordering that puts the contact coordinates last (`george1973-nested-dissection`, `karypis-kumar-1998`, abstracts) | Factorisation is 2.4 % today; worth it only after 0–8 and for finer meshes (6 mm: 2.4× the nodes; factorisation grows faster than assembly, `crates/biomech/tests/tissue_cost.rs`) | to rounding | high | medium |
| 10 | **Mixed precision:** single-precision factor with double-precision refinement (`carson-higham-2018`) | ≤2× on 2.4 % | to tolerance in principle; condition number about 2·10⁷ (est.) is within a factor of 5 of the method's limit | medium | medium–high |
| 11 | **Quasi-Newton / reuse of factors across iterations** (L-BFGS seeded with the factor, `liu-bouaziz-kavan-2017`) | Uncertain: factorisation is not the cost; assembly is, and L-BFGS needs no stiffness, but converges linearly | to tolerance | medium | medium–high |
| 12 | **Iterative linear solvers with AMG** (`vanek-mandel-brezina-1996`) | None expected: `li2020-ipc` §7 found AMG uncompetitive with a direct solver; the bulk-to-shear ratio of 2·10⁴ makes the system very ill-conditioned for Krylov methods (`crates/biomech/src/tissue/direct.rs` notes thousands of CG iterations) | to tolerance | high | high |
| 13 | **GPU (wgpu or CUDA)** | Poor fit: WGSL has no 64-bit floats (`wgsl-2026`), wgpu's `SHADER_F64` is Vulkan-only and "16 and 64 times slower" (`wgpu-types-29`); 32-bit brick stiffnesses keep about 3 significant digits of the shear part next to a bulk modulus 2·10⁴ times larger | to tolerance only with care | high | high |
| — | *Changes the physics; listed apart* | | | | |
| P1 | IPC barrier contact (`li2020-ipc`) | One solve per step instead of up to 11 | **No**: a barrier keeps a gap and has a band of influence | high | high |
| P2 | Plain penalty without augmentation, or a looser penetration tolerance | Removes re-solves | **No**: penetration grows to pressure / penalty | trivial | high |
| P3 | Reduced bases or modal substructuring (`barbic-james-2005`, `craig-bampton-1968`) | Large | **No**: the solution is restricted to a subspace | high | high |
| P4 | Coarser lattice or fewer contact points | Large | **No**: the discretisation changes (A7/A8 depend on it) | — | — |

## 7. Recommended order of work, and how each step is checked

Every step is checked against the step before it on the same machine. Measure with `--release`, and say whether the machine is loaded.

### The checks

1. **Bitwise steps (0–3, 7 if the pattern is unchanged).** Run `p1_profile`-style dumps after settling, after turning and after 12 curl steps. `cmp` must report the node positions, the energy, the joint forces and the pose identical. Every search's trace (iterations, residuals, deepest points) must be identical.
2. **To-rounding steps (3 if assembled directly, 7 with added zeros, 9).**
   - Largest node displacement difference below 1 nm after settling and after 12 steps.
   - Energies equal to 10⁻⁹ relative.
   - Same iteration counts, or within one.
3. **To-tolerance steps (4, 5, 6, 8, 10, 11).** The search reaches a balance, not the same path, so:
   - **Balance check:** every free coordinate's force is under the 10 mN tolerance (already enforced). The *difference* of the two balances is reported. Expected: equal to within what the tolerance allows, about the tolerance divided by the smallest stiffness. A difference of more than 0.01 mm means a different equilibrium, and that is investigated before going on.
   - **Energy check:** the two stored energies differ by much less than the tolerance times a displacement scale.
   - **The test's measured results:** run `measure_the_tissue_elbow_curling_a_two_kilogram_weight` to the end. Compare with the run before:
     - largest stray from the target (0.60° in round 8);
     - deepest penetration into bone (≤ 0.40 mm) and between muscles (≤ 0.38 mm);
     - the work account (skeleton unaccounted 0.0000 J; fibre residual −0.171 J of 13.25 J);
     - the thickness table and the muscle pulls at mid-move and at the end.

     Each must agree to the precision the ledger records. Then run `measure_thickness_against_elbow_angle_and_activation` and `tissue_muscles.rs`'s measurements, and compare with their ledger values.
4. **Always:**
   - `cargo test -p biomech` and `cargo test -p biomech_arm`, with and without `parallel`;
   - fmt; clippy with `-D warnings`;
   - the ligament tests of round 4, which share `minimise` and `System`.

### Order

1. **Release build for every long run** (step 0). No code. Do it now.
2. **The two committed changes** (1, 2): already checked bitwise.
3. **Reduction and contact blocks** (3).
   - Bitwise version first: precomputed slot map and stable-sorted contact blocks.
   - Expected about 1.3–1.5× more (est.), since `reduce` is 30 % of run B.
   - Check 1.
4. **Decide the reference for path-changing methods.**
   - The settled shape depends on the search's path (section 5).
   - Before steps 5–6, fix how settling and each step are judged: a tighter settling tolerance, pressure updates continued to convergence, or a check that the state is a minimum.
   - Record the curl's measured results with that rule as the baseline.
5. **Fewer exact attempts** (4), then **the eigenvalue filter** (6).
   - One at a time, settling first (its 180-iteration first search is the best test), then 12 curl steps, then the full curl.
   - Check 3, on the measured results.
6. **Predictor** (5) and **contact economy** (8).
   - Check 3, with the whole curl and the work account.
7. **Pattern reuse** (7).
   - Check 1 or 2.
8. **Only if 6 mm cubes are wanted:** body-parallel factorisation (9) and nested dissection.
   - Check 2.
   - Re-measure the factorisation share first: on 6 mm cubes it grows faster than everything else.

If steps 1–6 deliver what is estimated, a curl step on 8 mm cubes would take about 1–3 s on an idle machine, and the 1.7 s curl 6–15 minutes instead of about 1.5 hours (est.). The 6 mm curl, estimated at 23 h in round 8, would then take about 2–4 h before step 8.

## 8. The ligament bodies

- **They share the same core.** The ligament and cartilage bodies use the same `minimise`, `System` and brick evaluation (`joint/solid_ligament.rs`). Round 4 recorded that a positive evaluation (the eigensolutions) "is now the largest single cost" (`models/arm/ligament-solid-report.md`). Ranks 0 and 2 of section 6 apply directly, with the same bitwise results; rank 4 applies too, with the path caveat of section 5.
  - Their bodies have tied nodes only where built with an extension, so rank 1's gain there depends on the body.
  - The statics search's finite-difference probes already reuse the last factor (`LinearResponse`).
  - The ligament balances were not profiled in this round.
- **Measuring them would cost runs of an hour.** Another agent was running them at the time. Expected (est.) at least the build's 1.5–2× and the parallel bricks' gain at once, with no change to their answers.

## 9. Rust crates: maturity and licences

Checked on crates.io on 2026-11-16. D1 allows linear algebra from established crates; the physics stays in this repository. The project is Apache-2.0.

| Crate | Version | Licence | Use here | Maturity, notes |
|---|---|---|---|---|
| `faer` | 0.24.4 (in use) | MIT | Sparse LLᵀ; LDLᵀ with dynamic regularisation; intranode Bunch–Kaufman LBLᵀ; orderings AMD, identity or a given permutation; threads behind its `rayon` feature | 5.9 M downloads, active. Already the solver. No nested dissection of its own; one can be given through `SymmetricOrdering::Custom` |
| `rayon` | 1.12.0 | MIT or Apache-2.0 | Data parallelism | The standard; already optional in `biomech`. Its reductions (`sum`) have no fixed order (`rayon-1.12`), so sums must stay serial for bitwise results, as in the committed change |
| `metis` | 0.2.2 | MIT or Apache-2.0; METIS itself Apache-2.0 (`metis-github`) | Nested-dissection ordering to hand to faer | 377 k downloads; compiles METIS's C source |
| `feral`, `feral-metis`, `feral-amd` | 0.23 / 0.3 / 0.2 | MIT | Pure-Rust indefinite solver with inertia; pure-Rust orderings | Started 2026-05, one author: watch, do not depend yet |
| `sprs`, `sprs-ldl` | 0.11.6 / 0.10.0 | MIT or Apache-2.0 / **LGPL-2.1** | Storage; simplicial LDLᵀ | `sprs-ldl` unmaintained since 2022 and LGPL |
| `nalgebra-sparse` | 0.12.0 | Apache-2.0 | Storage, simplicial Cholesky | No supernodal path |
| `russell_sparse` | 5.2.0 | MIT wrapper; MUMPS CeCILL-C (`mumps-download`), UMFPACK GPL | MUMPS, UMFPACK, Intel DSS by FFI | Needs Fortran and system libraries; copyleft parts |
| `suitesparse_sys` | 0.1.4 | MIT wrapper; CHOLMOD's Supernodal module **GPL-2+** (`cholmod-licence`) | CHOLMOD by FFI | Its fast supernodal path would bind the workspace to the GPL |
| `pardiso-wrapper` | 0.1.4 | Apache-2.0 wrapper; MKL PARDISO proprietary (`onemkl-licence-faq`), Panua proprietary (`panua-pardiso`) | PARDISO by dynamic loading | Proprietary binaries |
| `kryst`, `algebra_linear`, `scirs2-sparse` | 4.3 / 2.1 / 0.6 | MIT / BSD-3 / Apache-2.0 | Krylov and AMG solvers | Young; nothing documented for near-incompressible elasticity |
| `cudarc` | 0.19.10 | MIT or Apache-2.0 | CUDA, 64-bit kernels possible (`cudarc-0.19`) | Ties the simulator to NVIDIA; cuDSS is proprietary (`cudss-licence`) |
| `wgpu` | 29 (in use by the desktop) | MIT or Apache-2.0 | Compute shaders | No 64-bit floats in WGSL (`wgsl-2026`) |

Conclusion: nothing in the recommended order needs a new dependency. Rank 2 uses `rayon`, which is already optional. Ranks 7 and 9 may want `metis`; it is permissively licensed but brings C code. The fast paths of CHOLMOD, MUMPS and PARDISO carry GPL, CeCILL-C or proprietary terms, and they are not needed at this size.

## 10. Checks

All on the branch with both commits, release build, 4 test threads:
- `cargo fmt --check` passes.
- `cargo clippy -p biomech -p biomech_arm --all-targets -- -D warnings` passes, with and without `--features biomech/parallel`.
- `cargo test -p biomech`: 30 targets, 409 passed, 13 ignored, none failed.
- `cargo test -p biomech --features parallel`: 410 passed, 13 ignored, none failed.
- `cargo test -p biomech_arm --features parallel`: 13 targets, 51 passed, 33 ignored (the long measurements), none failed.
- `python3 tools/book/sources.py check`: 1,121 sources ok.

Not run: the ignored long measurements (the full curl and the ligament tests), the labs, the desktop tests and the proofs. The full curl was not run, as the brief asked; the 12 steps compared bitwise above stand in for it.

## 11. Sources

Registered in this round in `reference/sources/solver-performance.toml`, with read depth:

- **full:** `longva2023-pitfalls`, `chen2024-abs-eigen`, `cholmod-licence`.
- **abstract,** several read in named sections beyond the abstract (stated in each entry's notes): `chen2024-trust-region-filter`, `teran2005-quasistatic`, `smith2018-stable-nh`, `smith2019-analytic-eigen`, `li2020-ipc`, `gast2015-optimization-integrator`, `liu-bouaziz-kavan-2017`, `steihaug-1983`, `eisenstat-walker-1996`, `dembo-eisenstat-steihaug-1982`, `davis2016-survey`, `cholmod-2008`, `george1973-nested-dissection`, `karypis-kumar-1998`, `metis-github`, `amestoy-davis-duff-1996`, `mumps-2001`, `mumps-download`, `onemkl-licence-faq`, `panua-pardiso`, `baker-kolev-yang-2010`, `farhat-roux-1991`, `fetidp-2001`, `barbic-james-2005`, `febio-sliding-elastic`, `teschner2003-spatial-hashing`, `teschner2005-survey`, `vandenbergen1997-aabb`, `cecka-lew-darve-2011`, `demmel-nguyen-2013`, `rayon-1.12`, `wgsl-2026`, `wgpu-types-29`, `cudss-docs`, `cudss-licence`, `carson-higham-2017`, `carson-higham-2018`, `higham-mary-2022`, `buttari-2008-mixed-sparse`.
- **registry only:** `conn-gould-toint-2000`, `allgower-georg-2003`, `davis2006-direct-methods`, `schenk-gaertner-2004`, `vanek-mandel-brezina-1996`, `benzi-golub-liesen-2005`, `craig-bampton-1968`, `wriggers2006-contact`, `alart-curnier-1991`, `cudarc-0.19`, `higham2002-accuracy-stability`.
- **Already registered elsewhere and reused:** `faer-0.24`, `badia2018-aggregated-unfitted`, `simo-laursen-1992`, `hintermueller2002`, `nocedal-wright-2006`, `lsdyna-theory-r14`, `nagtegaal1974`, `simo1985`, `jacobson2013-winding`, `bonet-wood-2008`.

**Not verified:**
- No literature figure was found for typical augmentation counts or for the gain of a step predictor.
- The 3-D nested-dissection statements are this round's own; George 1973 is 2-D.
- The full texts of Smith et al. 2018 and 2019 could not be reached.
