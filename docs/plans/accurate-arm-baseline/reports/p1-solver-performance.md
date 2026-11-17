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

## P2

Round P2, 2026-11-16. The owner asked for another speed round before fat and the fascia sleeve, which will both make runs heavier: "We should also begin another round for simulation speed before begining the fat and fat prerequisites so our simulation time doesnt get out of hand." This round made section 7's exact steps (ranks 3 and 7) and others found on the way, a build profile for long runs, the parallel evaluation of all bodies at once, and prototypes of four path-changing methods, which stay off.

**Labels.** As in P1, "measured" numbers come from this round's runs. Their logs and state dumps are in the session's scratch directory, `p2/runs/`. **(est.)** marks this round's estimate. The machine has 24 hardware threads. Another agent was building and testing throughout, at load average 5–9 before this round's own runs, so wall times carry some noise. Each comparison below names the runs it compares and how they ran.

### P2.1 Summary

- **Nine exact changes, every one bitwise identical.**
  - On the curl's setup and first 12 steps, every node position, the stored energy, the joint and contact forces, the deepest contacts, the pose and the activations are the same bit for bit after settling, after turning and after each of the 12 steps. Every search's trace (iterations, positive steps, residuals, deepest points) is the same too.
  - On a ligament-body balance at 90° under 2 N·m of valgus, the pose, every node and the stored energy are the same bit for bit.
- **Measured gain** (release build with `parallel`; the curl on 8 threads beside the ligaments on 4, before and after run the same way):
  - the curl's setup and 12 steps: 474 s → 241 s, **1.97×**;
  - the ligament bodies: rest pose at 90° 512 s → 405 s (1.26×), the 2 N·m valgus balance 47.5 s → 39.0 s (1.22×).
- **The whole 2 kg curl with everything exact** wrote a recording identical byte for byte to the committed `elbow-curl.kenrun`: every frame's angle, joint force, activations, pulls and surfaces. It took 53.5 min on 3 threads with four other curls sharing the machine (P2.8).
- **Long runs optimised:** `cargo measure` runs the tests in a new `measure` profile (release with line tables) with the threads on. It gives the same numbers bit for bit and leaves ordinary builds as they were.
- **Threads:** the results are the same bit for bit on 1, 4, 8 and 16 threads. The curl's setup and 12 steps take 564, 290, 243 and 223 s: gains stop near 8 threads, where the serial factorisation and analysis take over (P2.6).
- **Path-changing prototypes** (off by default): none gave more than 7 % on the whole curl.
  - The predictor was the best: 1.07× on the steps, with every result within the claim.
  - Project on demand let a contact point 2.31 mm into a muscle, failing the test.
  - The absolute-value filter was 0.56× as fast, and the pressure-change rule no faster.
  - Each moved the curl's results by up to 0.3° of angle, 0.15 N·m of joint force at the end and 13 mm of surface: a different balance, as I46 found (P2.7).

### P2.2 The exact changes

Each was committed on its own. Each is the same sum formed in the same order, so each is bitwise identical by construction. Seven have a unit or integration test comparing the new result with the old one to the bit, run with and without `parallel`. C5 and C8 rest on their construction and on the real-problem runs. The real-problem runs were cumulative: C1–C2, C1–C4, C1–C8, C1–C9, each compared byte for byte with the run of P1's code ("before"). All matched.

| | Change | What it removes | Test |
|---|---|---|---|
| C1 | Blocks outside a matrix's pattern kept in a hashed list read in key order, instead of a `BTreeMap` (`sparse.rs`) | A tree walk for each addition outside the pattern, up to 64 per contact block (est. about a million per reduction) | Sums and order compared with an ordered map |
| C2 | `Extension::reduce` by a plan made once per system: each reduced block lists the full blocks that reach it, with their weights, in `reduce`'s order; blocks formed side by side (`extension.rs`, `system.rs`) | Up to 64 binary searches per full block, and the serial loop | Plan against `reduce`, with extras and parts outside the reduced pattern |
| C3 | The factorisation keeps the order of its entries from the analysis (faer's `try_new_from_indices` / `new_from_argsort`, the two halves of `try_new_from_triplets`) (`direct.rs`) | Sorting every triplet of the lower triangle again at each factorisation | Factor and solutions against sorted triplets |
| C4 | The positive stiffness formed from the bricks' stiffnesses already evaluated for the exact one (`System::evaluate_keeping`, `System::positive_stiffness`) | Evaluating every brick's law a second time in most iterations | Twisted tied bars with springs: positive matrix against a positive evaluation |
| C5 | Each tissue group keeps its symbolic analysis from one search to the next (`coupled.rs`, `minimise_each_reusing`) | An analysis per search when the pattern has not changed | None of its own: `matches` decides reuse, as within a search |
| C6 | The bricks of all of a system's bodies evaluated as one parallel task, added body by body in brick order | Nine waits for the slowest thread per evaluation | A system of three bodies against each body alone |
| C7 | The contact part of the reduction added in 64 bands of rows side by side (`BlockMatrix::add_in_bands`) | The serial part of the reduction that C2 left | The C2 test, with `parallel` |
| C8 | Contact points' gaps against bone, and the hits between muscles, found side by side, then added in order (`contact.rs`, `mesh_contact.rs`) | The serial per-point work of the contact terms | None of its own: each point's result depends on that point only |
| C9 | Without the stiffness, the first brick that would fail (activation missing, or a Gauss point's deformation not invertible) found cheaply, in order, before any brick is evaluated (`Brick::inversion`, sharing the evaluation's own code) | Evaluating every brick of a line-search trial that will fail | The check's error against the evaluation's, to the determinant's bit; a system's error against its body's |

Not done, and why:

- **The double assembly, done as the brief suggested.** C4 assembles the bricks once and filters their eigenvalues afterwards. The iteration path is unchanged: the exact stiffness is still tried first in every iteration. Skipping the exact attempt is the path-changing method of P2.7.
- **Keeping the analysis over a contact change whose pattern is a superset.** It cannot be bitwise. Another pattern gives another AMD ordering and other supernodes, so the factor's sums are formed in another order. Settling repeats the analysis 174 times in 566 evaluations (6.3 s of 110 s, measured on C1–C4), so the most it could save is about 5 %. Not worth a result that changes to rounding in a problem that is sensitive to its path (section 5).

### P2.3 Where the time goes now

Measured with scratch timers (`p2/instrumentation.patch` on C1–C4, `p2/instrumentation2.patch` on C1–C8; not committed), release, `parallel`, 8 threads:

| Part (curl's 12 steps, C1–C4 build, 303 s run) | Seconds | Calls | Each |
|---|---|---|---|
| Bricks with stiffness | 9.7 | 521 | 18.7 ms |
| Bricks, forces only (line-search trials; 1,943 of the 2,800 ended at a brick's error before the terms, as the counts show) | 17.9 | 2,800 | 6.4 ms |
| Contact terms with stiffness / forces only / positive | 6.8 / 6.6 / 5.8 | | 13 / 7.6 / 12.6 ms |
| Reduction to the unknowns | 15.2 | 978 | 15.5 ms |
| Positive stiffness from the kept bricks | 9.0 | 459 | 19.5 ms |
| Symbolic analysis | 5.0 | 136 | 37 ms |
| Factorisation (values and numeric) | 14.7 | 962 | 15.3 ms |
| Line searches in all | 23.4 | 503 | 46.5 ms |
| Contact readings between balances | 4.4 | 16 | 277 ms |

C7, C8 and C9 then took on the serial reduction, the contact terms' per-point work and the failing trials. What remains serial is the factorisation (faer on one thread), the symbolic analysis, the terms' additions into the matrix, and the contact readings between balances.

Ligament rest at 90° (C1–C8 build, 4 threads, 461 s): bricks with stiffness 104 s (5,066 evaluations), forces only 118 s (16,240, most of them the statics search's probes and line-search trials), positive stiffness 70 s, factorisation 109 s (6,938), solves 19 s. There is one analysis in all. The ligaments have few tied nodes and little contact, so C1–C3 and C7–C8 hardly apply. What is left for them is the bricks, the factorisation and the number of evaluations the statics search asks for.

### P2.4 Timings before and after

"Before" is P1's code at the start of this round. "After" is C1–C9, built in the `measure` profile. Both ran with `parallel`: the curl on 8 threads and the ligaments on 4, side by side, as both pairs did.

| Phase | Before | After | Ratio |
|---|---|---|---|
| Curl: settling, six stages | 168.9 s | 87.9 s | 1.92× |
| Curl: turning to 20° (9 solves) | 136.2 s | 68.9 s | 1.98× |
| Curl: 12 steps of 5 ms | 166.8 s (13.9 s a step) | 82.3 s (6.9 s a step) | 2.03× |
| Curl: whole run | 473.9 s | 241.1 s | **1.97×** |
| Curl: CPU used / peak memory | 180 % / 185 MB | 293 % / 391 MB | |
| Ligaments: rest at 90° (statics in 15° steps) | 512.3 s | 404.9 s | 1.27× |
| Ligaments: 2 N·m valgus at 90° (9 iterations) | 47.5 s | 39.0 s | **1.22×** |

The cumulative runs on the way, all bitwise identical:
- C1–C2: whole curl 315 s, run beside the C1–C2 ligaments. Ligaments 538 s.
- C1–C4: 293 s, run beside a timed run and the ligaments. Ligaments 524 s.
- C1–C8: 313 s, with this round's own builds running beside it. Not comparable.

The memory doubled. The likely causes (est.) are the kept brick stiffnesses (16 MB), the reduction plans (about 4 million parts of 12 bytes) and all bodies' responses held at once.

### P2.5 Release builds for long runs

- **What was done:** a `[profile.measure]` that inherits `release` with `debug = "line-tables-only"`, and an alias in `.cargo/config.toml`:
  - `cargo measure` = `cargo test --profile measure --features biomech/parallel`;
  - for example, `cargo measure -p biomech_arm --test tissue_lift -- --ignored --nocapture measure`;
  - the headers of `tissue_lift.rs`, `ligament_solids.rs` and the new `solver_cost.rs` name it.
- **Same answer:** P1 measured `--release` to give the same results as the `dev` build bit for bit. Here the `measure` build of C1–C9 matched the release build of C1–C8 and the release build of P1's code byte for byte.
- **Compile cost,** measured at load 9–19:
  - a first `cargo measure` build of `biomech_arm`'s tests, dependencies included: 109 s;
  - a rebuild after an edit to `biomech` (a comment line added): 24–26 s;
  - `cargo test`'s incremental rebuild after the same edit: 1.8 s. An edit to code costs it more.
- **Not chosen:**
  - Raising `biomech_arm`'s own optimisation in `dev` buys almost nothing; its code is a small share of the run (section 4).
  - Giving `biomech` `opt-level = 3` and one code-generation unit in `dev` gets most of the gain (P1's table), but makes every `cargo test` after a change to `biomech` rebuild the crate whole (est. 25 s or more instead of 2 s).
  - A separate profile costs ordinary builds nothing.

### P2.6 Threads

**What was run:** the exact build (C1–C9, `measure`), each problem alone and one thread count at a time, through `solver_cost.rs`. The absolute-value prototype's whole curl ran beside them on 3 threads. Load average 7–10 at the starts.

| Threads (`RAYON_NUM_THREADS`) | 1 | 4 | 8 | 16 |
|---|---|---|---|---|
| Curl: settling | 224.5 s | 113.8 s | 86.4 s | 82.9 s |
| Curl: turning to 20° | 146.3 s | 80.8 s | 67.6 s | 61.5 s |
| Curl: 12 steps | 191.2 s | 92.4 s | 87.2 s | 77.0 s |
| Curl: whole run (speed-up) | 564 s (1×) | 290 s (1.95×) | 243 s (2.32×) | 223 s (2.53×) |
| Curl: CPU used | 96 % | 220 % | 295 % | 397 % |
| Ligaments: rest at 90° | 672.9 s | 370.2 s (1.82×) | 324.8 s (2.07×) | 329.6 s (2.04×) |
| Ligaments: 2 N·m valgus | 69.1 s | 36.1 s (1.91×) | 32.8 s (2.11×) | 31.9 s (2.17×) |

- **The same at every thread count:** the 14 state dumps of the curl and every search's trace are the same byte for byte at 1, 4, 8 and 16 threads. They also match the run of P1's code on 8 threads, node by node, with the same energy, joint forces and contact depths. The ligament bodies' pose, nodes and energy after the rest pose and after the loaded balance are the same byte for byte at the four thread counts, and the same as the run of P1's code on 4 threads.
- **Gains stop near 8 threads.** What remains serial bounds them (P2.3): the factorisation, the symbolic analysis, the contact terms adding into the matrix, and the readings between balances. These take roughly a third of a 1-thread run's work (est., from the 16-thread time). Going past 8 threads therefore helps little until the factorisation is split, by body or by nested dissection (section 6, rank 9).
- **For a long run, 8 threads is the sensible setting** on this machine when it is shared: it gives 92 % of the 16-thread speed for half the cores.
- **The ligaments gain no more past 8 threads.** Their factorisation, on one thread, took 109 s of the 461 s rest pose on 4 threads (P2.3), and it bounds them.
- **For the "before" comparison of P2.4:** P1's code ran the ligaments on 4 threads beside the curl in 512 s and 47.5 s. The exact build on 4 threads alone takes 370 s and 36.1 s.

### P2.7 Path-changing prototypes

Each is behind a setting, off by default:
- `biomech::tissue::newton::PathOptions` within `biomech::tissue::coupled::TissuePath`, the `CoupledTissue::path` field;
- in the measurements, `TISSUE_PATH=positive=4`, `absolute`, `predictor` or `pressures=0.1`.

What each does:
- **Project on demand (`positive=4`).** After the exact stiffness fails to factorise, the next 4 steps use the positive stiffness without trying or assembling the exact one (`longva2023-pitfalls` §5, without its rule on the step length; P1's experiment).
- **Absolute-value filter (`absolute`).** A brick's negative eigenvalues are replaced by their absolute values instead of zero (`chen2024-abs-eigen`).
- **Predictor (`predictor`).** Each search after the first starts with one step of the last factor the previous search used, against the forces at the extrapolated start, taken with the line search. This is a tangent predictor for the bound nodes' motion and the change of activation.
- **Fewer pressure re-solves (`pressures=0.1`).** The updates of the contact pressures also stop when an update would change them by less than 10 % (relative root of summed squares), FEBio's sliding-elastic default (`febio-sliding-elastic`). The penetration test stays.

A unit test checks that the default path is the old one bit for bit, and that every way reaches a twisted bar's single balance to within 3 nm (`tests/tissue_extension.rs`).

**How they were measured.** The whole 2 kg curl (`tissue_lift.rs`'s measurement), the exact build and the four prototypes side by side, each on 3 threads, at load average 16–27. The times are therefore comparable with each other only. The reference is the exact run, whose recording is the committed one byte for byte (P2.8). "Largest difference" is over the recording's 35 frames.

| | Exact | Project on demand | Absolute value | Predictor | Pressures 0.1 |
|---|---|---|---|---|---|
| Settling / turning | 211 / 138 s | 186 / 120 s | 149 / 265 s | 251 / 164 s | 211 / 139 s |
| The curl's 340 steps | 2,859 s | 2,783 s (1.03×) | 5,098 s (0.56×) | 2,670 s (**1.07×**) | 2,894 s (0.99×) |
| Whole run | 3,210 s | 3,092 s (1.04×) | 5,515 s (0.58×) | 3,087 s (1.04×) | 3,248 s (0.99×) |
| Searches / Newton iterations / with the positive stiffness | 485 / 6,594 / 4,728 | 432 / 6,851 / 5,314 | 482 / 9,751 / 7,508 | 415 / 6,211 / 4,466 | 407 / 7,666 / 5,026 |
| Peak; end, from 110° | 110.2°; 0.02° | 110.1°; 0.07° | 110.1°; 0.06° | 110.0°; 0.03° | 110.1°; 0.09° |
| Largest stray: lead-in; from the move on | 0.86°; 1.75° | 0.87°; 1.73° | 0.86°; 1.70° | 0.81°; 1.64° | 0.86°; 1.75° |
| Deepest contact point: in bone; in a muscle | 0.40; 0.40 mm | 0.40; **2.31 mm** | 0.40; 0.40 mm | 0.40; 0.40 mm | 0.49; 0.80 mm |
| Deepest overlap of two surfaces | 0.39 mm | 0.35 mm | 0.39 mm | 0.38 mm | 0.49 mm |
| Fibre work; work on the skeleton | 14.610; 11.153 J | 14.693; 11.159 J | 14.527; 11.158 J | 14.717; 11.152 J | 14.631; 11.162 J |
| Fibres − (skeleton + stored); pressure updates during the curl | −0.201; +1.261 J | −0.201; +1.590 J | −0.243; +1.347 J | −0.127; +0.412 J | −0.097; +2.018 J |
| Joint force at the end | 7.176 N·m | 7.052 N·m | 7.028 N·m | 7.096 N·m | 7.030 N·m |
| Largest difference from exact: angle; joint force; pull; surface | — | 0.17°; 0.20 N·m; 5.9 N; 9.6 mm | 0.17°; 0.22 N·m; 7.0 N; 9.2 mm | 0.31°; 0.66 N·m; 15.9 N; 13.4 mm | 0.15°; 0.23 N·m; 5.7 N; 9.6 mm |
| The test's own assertions | pass | **fail**: 2.31 mm into a muscle (limit 1 mm) | pass | pass | pass |

What this shows:
- **None gives a large gain on the curl.** The P1 estimate of 10–20× from path-changing steps (section 1) is not borne out at this stage:
  - The predictor saves 6 % of the iterations and 7 % of the curl's time. It slows settling (251 s against 211 s): a factor from the stage before predicts a stage whose offsets changed.
  - Project on demand saves 12 % in settling, close to P1's 1.28× there. In the curl it takes 4 % more iterations, because the positive stiffness converges more slowly near a balance (`longva2023-pitfalls` §4). And it lets a point go 2.31 mm into another muscle, so the test fails.
  - The absolute-value filter settles faster (149 s against 211 s), but turns and steps much more slowly: 48 % more iterations in all, the curl 0.56× as fast. It ran alone for its last half hour, so even that flatters it. This is the slowdown on small deformations that `chen2024-abs-eigen` §8 warns of. The tissue here is near incompressible, but the curl's steps are small.
  - Fewer pressure re-solves saves 78 re-solves but needs 16 % more iterations, because each balance then starts further from its final pressures. It lets points in deeper: 0.49 mm into bone, 0.80 mm into a muscle.
- **Every one lands in another state,** as P1 found for settling:
  - surfaces up to 9.6–13.4 mm from the exact run's;
  - pulls up to 6–16 N apart;
  - the elbow up to 0.15–0.31° apart;
  - the joint force at the end 0.08–0.15 N·m (1–2 %) apart;
  - the fibre work 0.02–0.11 J (0.1–0.7 %) apart.

  The four that pass meet the claim (peak 110.0–110.1°, at most 0.09° off at the end, strays 1.64–1.75°). This is the size of the "different balance" effect of I46: smaller than the claim's tolerances, larger than any rounding.

### P2.8 The whole curl, everything exact

- **The run:** `tissue_lift.rs`'s `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, the exact build (C1–C9), `measure` profile, 3 threads, side by side with the four prototypes (load average 16–27). The recording was written to the scratch directory through `TISSUE_RECORDING_OUT`; `models/arm/recordings/elbow-curl.kenrun` was not touched.
- **Result: the recording is byte for byte the committed one.** All 35 frames are identical, as is the header. The committed recording was made by round M-A with P1's code.
  - So the nine exact changes leave the curl's whole run as it was: every angle, joint force, activation, pull and surface position the recording holds.
  - The test's printed results are M-A's too: peak 110.2°, 0.02° from 110° at the end, largest stray 1.75°, 0.40 mm into bone, deepest overlap of surfaces 0.39 mm, skeleton unaccounted −0.0000 J.
- **Time:** 53.5 min wall for the whole run (2,859 s for the 340 steps, 8.4 s a step), with five such runs sharing the machine. On 8 threads alone (P2.6) the steps take about 7.3 s each in the lead-in.
  - Estimate for the whole curl on 8 threads, alone: about 35–40 min (est.), against "the better part of an hour" before P1 and about 1.5 h in round 8's ledger.

### P2.9 What to adopt after I46

1. **Keep the exact changes,** already committed. Run every long measurement with `cargo measure` on about 8 threads.
2. **Path-changing methods, once I46's overlap-free start and fixed load steps exist:**
   - **The predictor** is the only one that both saved time and kept every result within the claim's tolerances. Re-measure it with I46's reference, steps only (not settling), and judge it on the curl's measured results with stated tolerances. Its gain is small (est. 5–10 %).
   - **Do not adopt project on demand as prototyped.** It broke the muscle-contact limit and did not save iterations in the curl. If it is tried again, it needs Longva's rule on the step length, and the contact check run after it.
   - **Do not adopt the absolute-value filter** for these tissues. It needs many more iterations on the curl's small steps. Chen's trust-region switch between the two filters (`chen2024-trust-region-filter`) might keep its settling gain alone, but that is untested here.
   - **Do not adopt the pressure-change rule.** It costs iterations and lets points in deeper.
3. **What would matter more:**
   - I46's overlap-free start removes the six-stage settling itself, 36 % of the setup-and-12-steps run (88 s of 241 s).
   - What remains of every step is dominated by work that does not use threads:
     - the factorisation, about 15 ms each and twice in most iterations: rank 9 of section 6, body-parallel factorisation or nested dissection, is now worth measuring;
     - the analysis on every change of contact pattern;
     - the contact terms' additions into the matrix.
   - The ligament balances are bounded by the bricks and the factorisation, and by the number of evaluations the statics search asks for (16,240 force evaluations for one rest pose). The probes' count is the lever there.

### P2.10 Checks

On the final branch (exact changes, settings and harness):
- `cargo fmt --check` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes, with and without `--features biomech/parallel`.
- `cargo test -p biomech`: 30 targets, 417 passed, 13 ignored, none failed. With `--features parallel`: 418 passed (the default-path test of the prototypes runs in both), 13 ignored, none failed.
- `cargo test -p biomech_arm`: 16 targets, 47 passed, 43 ignored, 7 failed; the same 7 with `--features parallel`.
  - The 7 are in `atlas_arm`, `atlas_forearm`, `atlas_lift` and `atlas_shoulder`, line-muscle tests that do not use the tissue solver: issue I47, being fixed in parallel.
- The long ignored tests run:
  - the whole curl (P2.8), and the prototypes' whole curls (P2.7);
  - `solver_cost.rs`'s two measurements at 1, 4, 8 and 16 threads (P2.6).

  Not run: the other long ignored measurements (the thickness table, `tissue_muscles.rs`, the ligament validations), the labs, the desktop tests and the proofs.

**Commits** (on the worktree branch, not pushed):
- Exact, each bitwise:
  - C1 `19e4331d`, C2 `fa2cae9f`, C3 `dc25a789`, C4 `b5ccde46`, C5 `a423778e`, C6 `7773b52a`, C7 `f8c026db`, C8 `06d58522`, C9 `56b4fa9b`.
- Settings:
  - `5b578294`: the `measure` profile and the alias;
  - `ec80eac0`: `TISSUE_RECORDING_OUT`;
  - `bbed0222`: the path-changing prototypes, off;
  - `6cc556d3`: `TISSUE_PATH`.
- Harness:
  - `e8d771ce`: `solver_cost.rs`.

## P3

Round P3, 2026-11-17. The speed-ups that round R12c ranked cheapest (`reports/r12c-solvers-compute.md`, section 5), each built as a toggle: the Newton iterations first (its rank 1), the factorisation's order and a body-by-body split (rank 2), growing time steps (rank 3), and the predictor (rank 4). The multigrid solver, real inertia and the stress output belong to other agents and were left alone.

**Labels.** "Measured" numbers come from this round's runs; their logs and state dumps are in the session's scratch directory, `p3/`. **(est.)** marks this round's estimate, **(judgement)** a reading that no single number states.

**The machine.** Up to five agents shared it. The load average was 8–16 at the start of the round and 80–110 for most of it, on 24 hardware threads, so wall times are inflated several times over and noisy. They are given only for runs made side by side. The comparisons rest on counts that do not depend on load: Newton iterations, factorisations, assemblies, line-search trials and symbolic analyses, counted by the new `biomech::tissue::counters`.

**Modelled time.** The counts are turned into seconds with P2.3's unit costs on 8 threads:
- an assembly of the exact stiffness, 47 ms (bricks 18.7, reduction 15.5, contact 13);
- a positive stiffness, 32 ms;
- a line-search trial, 14 ms;
- a factorisation, 15 ms;
- a symbolic analysis, 37 ms.

It is a model, not a measurement. The winners are for the lead to re-time on a quiet machine.

### P3.1 Summary

- **Built:** ten toggles in `PathOptions` and `ElbowSettings`, each named in `TISSUE_PATH` or `TISSUE_STEP_CONTROL`, and counts of the solver's work that do not depend on the machine's load. **With every toggle off the whole 2 kg curl is byte for byte what the code before this round gives.**
- **Iterations after I46:** 17.2 Newton iterations a step over the whole curl (19.4 before I46), 72 % of them with the positive stiffness, as before.
- **The balances are minima:** 36 of 38 probed are strict minima, and the other two are flat to within 0.1 N/m. The exact stiffness fails far from the balances: 62 % of the failures with more than 10 N unbalanced, against a 10 mN tolerance. A mass term `M/(5 ms)²` would make only 3.6 % of the failed matrices positive definite.
- **Where the iterations go:** about half of each step's iterations are spent below 1 N, where full Newton steps of a positive definite stiffness raise the largest force again in 30 % of cases. That points at the contact terms' switching, not at the curvature (judgement). R12c's semismooth Newton for contact is the next thing to try; it was not built here.
- **No Newton toggle is faster on the whole curl.** The two best on 12 steps, a remembered shift and a regularised positive stiffness, modelled 0.74 and 0.78 of the default's time there, and 1.17× and 1.61× slower over the whole curl. Twelve steps cannot rank path-changing ways, because each lands in a different balance (I46) and the next search's cost depends on which.
- **Orderings:** faer offers minimum degree, none, or a given order. A nested-dissection order gives 2.1–3.8 times the factor's entries and 5.8 times the time of a factorisation on the arm's slender bodies. A body-by-body Schur complement would have up to 2,800 interface coordinates, a dense block costlier than the whole sparse factor. Neither is worth it at 8 mm.
- **Growing time steps** meet the claim (peak 110.1°, stray 1.82° against the 2° limit) with 22 % fewer steps, but 13 % more iterations: modelled 1.17× slower.
- **The predictor** now costs 1.37× on the 12 steps; P2 measured it 1.07× faster before I46.
- **Recommendation: turn none on by default** (P3.11). Keep `diagnose` and the counts for measuring.
- **For the lead:** the committed recording `elbow-curl.kenrun` is not reproduced by the committed code (P3.10).

### P3.2 What was built

Every technique is a field of `biomech::tissue::newton::PathOptions` (the steps: of `ElbowSettings`). Each is off by default and named in `TISSUE_PATH`, now parsed in one place (`crates/biomech_arm/tests/common/solver.rs`) for `tissue_lift.rs` and `solver_cost.rs`.

| `TISSUE_PATH` item | Field | What it does |
|---|---|---|
| `diagnose` | `diagnose` | Probes the curvature without changing the search (bitwise the default path). Wherever the exact stiffness `K` fails to factorise, and at every balance reached, it finds the smallest `σ` that makes `K + σI` factorise (by tens from 10⁻³ N/m, then bisection to within 1.2×) and whether `K + M/τ²` factorises, `M` the lumped mass at 1,060 kg/m³ and `τ` 5 ms. It records each step: the largest force before it, the fraction the line search took, and whether the positive stiffness made it. Once per search it records the factor's size in both orders |
| `shift=S` | `shift`, `ShiftMetric::Identity` | When `K` fails, try `K + σI` from `σ` = S N/m, ×4 up to eight times, before the positive stiffness: shifted Newton (`nocedal-wright-2006` ch. 3) |
| `inertia=T` | `shift`, `ShiftMetric::LumpedMass` | The same with `σM` from `σ` = 1/T²: the term an implicit step of T seconds would add for the tissue's inertia (R12c §3.5). It regularises the step only; the forces, and so the balance, are unchanged. It is named `LumpedMass` and `REGULARISER_DENSITY` so that it is not mistaken for the real inertia another agent is building |
| `adapt` | `Shift::adapt` | Levenberg–Marquardt: keep `σ` between iterations without trying `K`, lower it fourfold after a full step and double it after a shortened one, and drop it below S/16. The shift stands for a trust region's radius (`nocedal-wright-2006` ch. 4) |
| `remember` | `Shift::remember` | Still try `K` first in each iteration, but start the shifts at a quarter of the last one that worked |
| `pshift=S` | `positive_shift` | Add S N/m to every free coordinate of the positive stiffness, in place of 10⁻⁹ of its largest diagonal entry: a regularised projected Newton step |
| `interpolate` | `interpolate` | The line search's next trial at the minimum of the quadratic through the start, its slope and the rejected trial, kept within 0.1–0.5 of it, instead of half (`nocedal-wright-2006` §3.5). An inside-out trial is still halved |
| `reuse=N` | `reuse` | Up to N more steps with the last factor, against the forces only, while each halves the largest force. This is a chord Newton method, the form of inexact Newton open to a direct solver; Eisenstat–Walker tolerances (`eisenstat-walker-1996`) need an iterative linear solver, which the multigrid agent owns |
| `nd` | `nested_dissection` | Eliminate in a nested-dissection order (`biomech::tissue::ordering`: recursive coordinate bisection with a vertex separator, `george1973-nested-dissection`), handed to faer as `SymmetricOrdering::Custom` |
| `TISSUE_STEP_CONTROL=tol,rung` | `ElbowSettings::step_control` | Growing time steps (P3.8) |

P2's `positive=N`, `absolute`, `predictor` and `pressures=F` are unchanged.

Also new:
- `counters::snapshot()` and `Counts`, printed after each phase by `solver_cost.rs` and for the curl by `tissue_lift.rs`;
- `Solid::lumped_volumes` and `System::lumped_volumes`, for the mass metric;
- `direct::factor_sizes`;
- `solver_cost.rs` writes every surface vertex beside the nodes (`…-surface.txt`). A lattice node outside a body (a tied corner, or a cube of small fill) can move by centimetres between two balances without any consequence, so the nodes alone overstate how far two states are apart.

**With every toggle off, the results are unchanged bit for bit.** The 14 state dumps of the curl's setup and first 12 steps match those of the code before this round byte for byte: every node, the energy, the joint and contact forces, the deepest contacts, the pose and the activations. So do those of a run with `diagnose`, of default runs on 4, 6 and 8 threads, and of a default run with the round's final build (8 threads, load 14: the whole measurement in 248 s). Over the whole curl, a build from early in the round (the counts and the first toggles) wrote the same recording byte for byte as a build of the code before it (P3.10); the toggles added later are branches the default path does not enter. `tests/tissue_extension.rs` checks both on the twisted bar, and that every new way reaches the bar's single balance to within 3 nm.

### P3.3 Newton iterations after I46

Measured on the curl's setup and first 12 steps (`solver_cost.rs`), default path, after I46 (`TissueElbow::start`):

| Phase | Searches | Newton iterations | With the positive stiffness | Line-search trials per iteration | Factorisations | Analyses |
|---|---|---|---|---|---|---|
| First balance (`start`) | 2 | 142 | 109 (77 %) | 2.4 | 251 | 56 |
| Turning to 20° (9 solves) | 23 | 623 | 560 (90 %) | 4.2 | 1,183 | 131 |
| 12 steps of 5 ms | 21 | 293 | 215 (73 %) | 2.6 | 508 | 89 |

- **24 iterations a step** in the lead-in's first 12 steps (P2 measured 19.4 over the whole curl before I46). The first step alone took 97: the curl's first search begins far from its balance. Steps 2–12 took 196, about 18 a step, half of them below 1 N.
- **The whole 2 kg curl** (`tissue_lift.rs`, default path, 6 threads at load 80–110; the 340 steps only, after the first balance and the turning):

  | Searches | Newton iterations | With the positive stiffness | Assemblies | Line-search trials | Analyses | Factorisations |
  |---|---|---|---|---|---|---|
  | 565 | 5,857 (17.2 a step) | 4,220 (72 %) | 6,422 | 14,089 (2.4 an iteration) | 1,057 | 10,077 |

  So I46 cut the iterations a step from 19.4 to 17.2, 11 %; the share with the positive stiffness, 72 %, did not change. The 340 steps took 5,430 s here against 994 s for the recording's run on a quiet machine with 8 threads: the load, not the code. Modelled from the counts they take 824 s, against 994 s measured quiet: the model leaves out the contact readings between balances, the pressure updates' evaluations and the skeleton's work, so it is a lower bound and good for ratios.

### P3.4 Are the balances minima?

From the `diagnose` run, on the same setup and 12 steps:

- **Yes.** Of the 38 balances probed, 36 have a positive definite exact stiffness on the free coordinates: they are strict minima. The other two need a shift of 0.087 and 0.015 N/m, a nearly flat direction rather than a saddle; the lumped mass at 5 ms (about 20 N/m a node on 8 mm cubes) makes all 38 positive definite. The other 8 of the 46 searches ended without a balance (and were taken again, in halves), so there was none to probe.
- **The exact stiffness fails far from the balances.** 884 failures were probed:
  - 547 (62 %) at a largest force above 10 N, against the 10 mN tolerance;
  - 157 needed more than 10⁸ N/m (none tried was enough), mostly in the turning, where searches begin with forces of 10⁶–10³⁸ N after the bound nodes are moved;
  - the shift needed had a median of 100 N/m in the first balance, 2.4 × 10⁵ N/m in the turning and 21 N/m in the steps.
- **The mass term would not cure them.** `K + M/(5 ms)²` is positive definite at 32 of the 884 failures (3.6 %); a shift of up to 20 N/m (about the mass term) cures 203 (23 %).

So the 72–90 % of iterations with the positive stiffness are not the sign of balances near a saddle: they come from searches that begin, or pass, far from the balance, where the curvature is strongly negative (judgement from the numbers above).

### P3.5 Where the iterations go

The step records (`diagnose`) show two regimes:

- **Far from the balance,** most steps are cut by the line search to 1/4–1/64 of their length, nearly all with the positive stiffness. In the turning, 8 of the 15 traced searches begin above 10⁶ N, where the bound nodes have been moved by a whole solve's turn and the bricks next to them are nearly inside out; each takes 20–60 cut steps to come down.
- **Near the balance** the search stalls. In the 12 steps, 139 of the 293 iterations (47 %) are taken with the largest force already below 1 N. Of the 54 full steps of the exact stiffness, which near a strict minimum should cut the force quadratically, 16 (30 %) were followed by a larger force. One search of the turning ends: 0.40 → 3.8 → 3.8 → 0.097 → 1.8 → 0.44 → 1.2 → 0.41 → 0.68 → 0.41 → 0.65 → 0.11 → 0.26 → 0.10 → 0.15 → 0.014 → 0.024 N.

**What the bouncing means** (judgement). A smooth energy cannot do this under full Newton steps at a positive definite minimum. The contact terms are not smooth: the penalty `max(0, λ + k d)` switches as points come and go, and the bone's distance field is interpolated trilinearly, so its gradient jumps at cell faces. The search then cycles near the balance while contact points switch on and off. That is the case for which R12c ranked **semismooth Newton for contact** (its rank 4; `hintermueller2002`): it treats the switching as part of the Newton step instead of between them. It was not built in this round (P3.9).

### P3.6 The Newton toggles, on the setup and 12 steps

**How they were run.** `solver_cost.rs`'s measurement, 4 threads each, three or four side by side at load average 80–110. The reference is a default run made beside the first of them (`default2`, bitwise the same as the first default run). Times are given for the record only; the counts decide.

**The columns.**
- *Iterations*: in the three phases, first balance / turning / 12 steps; then the 12 steps split into the first step and steps 2–12.
- *Positive*: steps with the positive stiffness, in the 12 steps.
- *Factorisations*: all tried in the 12 steps, failures included.
- *Modelled*: the 12 steps' time from the counts (see the labels), and its ratio to the default's.
- *Apart after 12 steps*: from the default's state. Surface: largest and median distance of the 9,578 surface vertices. Joint force: the elbow's tissue moment. Bone: the deepest contact point in bone (default 0.220 mm).

| Way | Iterations | 12 steps: first / 2–12 | Positive | Factorisations | Modelled 12 steps | Wall, whole run | Apart after 12 steps: surface; joint force; bone |
|---|---|---|---|---|---|---|---|
| default | 142 / 623 / 293 | 97 / 196 | 215 | 508 | 43.2 s (1) | 1,004 s | — |
| `shift=10` | 239 / 847 / 217 | 90 / 127 | 46 | 923 | 38.1 s (0.88) | 1,020 s | not dumped¹; −0.006 N·m; 0.257 mm |
| `shift=10,remember` | 262 / 861 / 216 | 56 / 160 | 28 | 683 | 32.0 s (0.74) | 1,033 s | 2.0 mm, median 0.017 mm; −0.029 N·m; 0.321 mm |
| `shift=10,adapt` | 157 / 576 / 329 | 76 / 253 | 54 | 971 | 47.2 s (1.09) | 830 s | 1.9 mm, median 0.017 mm; −0.009 N·m; 0.170 mm |
| `shift=40` | 151 / 462 / 1,410 | 75 / 935 | 905 | 10,625 | 374.9 s (8.7) | 1,902 s | 1.8 mm, median 0.026 mm; −0.046 N·m; 0.313 mm |
| `inertia=0.005` | 114 / 532 / 263 | 62 / 201 | 40 | 1,076 | 42.4 s (0.98) | 746 s | not dumped¹; −0.030 N·m; 0.323 mm |
| `pshift=10` | 199 / 864 / 220 | 68 / 152 | 159 | 379 | 33.5 s (0.78) | 1,333 s | not dumped¹; −0.001 N·m; 0.263 mm |
| `pshift=30` | 141 / 939 / 390 | 93 / 297 | 388 | 778 | 56.8 s (1.31) | 1,820 s | 2.1 mm, median 0.016 mm; −0.031 N·m; 0.256 mm |
| `interpolate` | 191 / 1,321 / 271 | 154 / 117 | 206 | 477 | 44.7 s (1.03) | 1,816 s | 0.65 mm, median 0.007 mm; −0.034 N·m; 0.316 mm |
| `reuse=3` | 171 / 664 / 397 | 70 / 327 | 203 | 496 | 52.3 s (1.21) | 1,191 s | 1.1 mm, median 0.020 mm; −0.006 N·m; 0.256 mm |
| `predictor` (P2) | 150 / 584 / 381 | 51 / 330 | 290 | 671 | 59.3 s (1.37) | 1,212 s | 0.95 mm, median 0.015 mm; −0.001 N·m; 0.071 mm |

¹ The first batch ran before the surfaces were dumped. Their lattice nodes lie 35–39 mm from the default's at most, as do every other way's; the surfaces of the later ways show these to be nodes outside the bodies.

**What this shows.**
- **No toggle cuts the iterations by the 1.5–3× R12c hoped for.** The best on the 12 steps, the remembered shift and the regularised positive stiffness, model at 0.74–0.78 of the default's time. Both are slower in the first balance and the turning: more halvings, and many failed shifted factorisations.
- **A larger first shift is not safer.** `shift=40` made the turning the cheapest of all (462 iterations), then spent 1,410 iterations on the 12 steps: some searches went on with shifted steps that the line search cut to almost nothing, and fell back on the positive stiffness only after eight failed shifts each (8,310 tried).
- **The shifts do what they are meant to:** with them, 13–21 % of the steps use the positive stiffness instead of 73 %. But a shift large enough to factorise is often far above the negative curvature that matters (P3.4), and each failed try costs a factorisation. Remembering the last shift halves the failed tries.
- **The inertia-like shift at 5 ms is no better than the plain one.** As the probes predicted, `M/(5 ms)²` is too small for most failures, and it is raised fourfold four or five times per iteration (1,076 factorisations).
- **Adapting the shift (Levenberg–Marquardt) costs iterations near the balance,** where it keeps a shift on a matrix that no longer needs one.
- **Interpolation, reuse and the predictor lose.** Interpolation picks short steps where the potential jumps (contact, nearly inverted bricks). A reused factor halves the force less often than expected near the balance (P3.5's bouncing), so its steps are wasted. The predictor, which gave 1.07× before I46 (P2.7), now costs 1.37×: the first step after the turning starts better (51 against 97 iterations), the rest worse.
- **Twelve steps are too few to rank the ways.** Steps 2–12 took 117–330 iterations depending on the way, a spread larger than any toggle's effect. Each way lands in a slightly different balance (I46), and the next step's search depends on where it landed. Only whole curls average that out (P3.10).
- **How far the results move.** After 12 steps every way is within 0.034 N·m of the default's joint force (of 3.99 N·m) and 0.007° of its angle. The surfaces are at most 0.65–2.2 mm apart with medians of 0.007–0.020 mm: the I46 effect, a few points in a few places, and smaller than the claim's tolerances.

### P3.7 Factorisation: orderings and a body-by-body split

**faer's orderings.** faer 0.24's sparse Cholesky offers three: `SymmetricOrdering::Amd` (approximate minimum degree, the default and today's), `Identity` (no reordering), and `Custom` (a permutation given by the caller). It has no nested dissection of its own, and its numeric factorisation runs the supernodes in sequence: `Par::rayon` parallelises only the dense work inside a supernode, and was measured slower on these matrices (`crates/biomech/Cargo.toml`). The custom order needs faer's lower-level `factorize_symbolic_cholesky` and `LltRef`, which `direct.rs` now uses for `nd`; the default path still uses `SymbolicLlt` and `Llt`, as before.

**Measured: the factor's size in each order** (`diagnose`, 38 searches, 9,453 free coordinates, 0.40–0.57 million entries in the matrix's lower triangle):

| Order | Entries of `L` |
|---|---|
| Minimum degree (faer, now) | 0.73–1.19 million |
| Nested dissection (this round's, geometric) | 1.50–4.36 million: 2.1–3.8 times as many |

**Measured: the time of a factorisation** (`nd` and `default2`, 4 threads each, at about the same load average, 85–110, half an hour apart):

| | Factorisations in the run | Seconds in them | Each |
|---|---|---|---|
| Minimum degree (`default2`) | 1,942 | 70.1 s | 36 ms |
| Nested dissection (`nd`) | 1,677 | 352.4 s | 210 ms |

At that load both are several times P2's 15 ms. The ratio, 5.8×, is larger than the 2.1–3.8× of the factor's entries, as the separators' dense blocks cost more than their size. The `nd` run follows the default's path to rounding: after the first balance its surfaces are 0.002 mm from the default's. By the 12th step they are 0.61 mm apart (median 0.005 mm), and the joint force 0.024 N·m. **A change to rounding alone grows into the I46 differences within a dozen steps**, so a toggle that changes the answer only to rounding cannot be held to a tighter test than one that changes the path.


- **Why nested dissection loses here** (judgement). Its advantage is asymptotic, on large compact three-dimensional meshes (R12c §1.3). The nine bodies are slender, 134–549 cubes each, side by side; minimum degree eliminates along them with little fill. A plane that halves the arm cuts across every body, and its separator becomes a dense block. A better ND (METIS, `karypis-kumar-1998`, through the `metis` crate, which compiles C) might narrow the gap, but at 8 mm the numeric factorisation is 9–14 % of a phase's time (4.5 s of 37.5 s in the first balance, 17.9 of 132.6 s in the turning, 11.7 of 125.0 s in the 12 steps, in the first default run at load 12–40), so even halving it would give 1.05–1.07×.
- **A body-by-body factorisation with a Schur complement is not worth building at 8 mm** (est.). The coupling is not small: 279–944 free nodes (840–2,800 coordinates) carry contact blocks. Their Schur complement would be a dense matrix of up to 2,800², whose Cholesky factorisation alone (about 7 × 10⁹ operations) exceeds the whole sparse factorisation now (1.2 million entries of `L`, about 15 ms). Its gain would need much finer cubes, where R12c's multigrid applies instead.

### P3.8 Growing time steps

**What was built** (`biomech_arm::tissue_elbow::StepControl`, `ElbowSettings::step_control`, `TISSUE_STEP_CONTROL=tolerance,rung`):
- **The steps.** A step is 1, 2, 5 or 10 base steps of 5 ms. Each multiple divides the next, and a step starts only where its own length divides the time, so the steps fall on the 50 ms frames of the recording and the plan's end.
- **The error measure.** The skeleton is stepped by velocity Verlet, whose local error in position is of order `h³ q⃛`. The change of the elbow's acceleration over a step estimates `h q⃛`, so a step's error is estimated as `e = h² |q̈(t + h) − q̈(t)| / 6`, in radians. Its tolerance is stated in the setting.
- **The controller.** Since `e` grows as `h³`, the next step is one rung longer when the prediction `e (r_next/r)³` is within half the tolerance, one rung shorter when `e` exceeded it, and the same otherwise. A step that erred is not taken again; one rung beyond a step within half the tolerance errs by at most the cube of the rungs' ratio times that half.
- **What it leaves out.** The measure covers the skeleton's integration only. The controller is sampled once a step and the fibres' rate is a difference over the step, so longer steps change those too; the curl's own tolerances decide.
- With `None` (the default) every step is one base step, and the loop gives the curl's numbers bit for bit (P3.2).

**Measured: the whole 2 kg curl with a tolerance of 10⁻⁵ rad (0.000 57°) and steps up to 50 ms**, beside the default run (6 threads each, load 50–110):

| | Default, 5 ms | Growing steps |
|---|---|---|
| Steps | 340 | 266: lead-in 36 of 5 ms and 2 of 10 ms; move 156 of 5 ms and 22 of 10 ms; hold 50 of 10 ms |
| Tissue solves (steps in parts included) | 375 | 317 |
| Searches / Newton iterations | 565 / 5,857 | 534 / 6,630 |
| Iterations a solve | 15.6 | 20.9 |
| Assemblies / positive / line-search trials | 6,422 / 4,220 / 14,089 | 7,164 / 5,051 / 16,972 |
| Factorisations / analyses | 10,077 / 1,057 | 11,681 / 1,415 |
| Modelled time of the 340 or 266 steps | 824 s (1) | 964 s (**1.17× slower**) |
| Wall time of the steps | 5,430 s | 5,034 s |
| Peak; end, from 110° | 110.1°; 0.05° | 110.1°; 0.03° |
| Largest stray: lead-in; from the move on | 0.90°; 1.62° | 0.90°; 1.82° |
| Deepest point in bone; in a muscle; deepest overlap of surfaces | 0.39; 0.40; 2.23 mm | 0.38; 0.40; 2.24 mm |
| Skeleton unaccounted; fibres − (skeleton + stored) | −0.0001; +0.019 J | −0.0001; +0.029 J |
| Largest difference from the default: angle; joint force; pull; surface | — | 0.21°; 0.52 N·m; 13.2 N; 3.5 mm |

- **The curl still meets its claim** with the growing steps: the test passes, peak 110.1°, 0.03° from 110° at the end, the largest stray 1.82° (the test's limit is 2°), contact within 0.40 mm.
- **But it is slower.** It took 22 % fewer steps, yet 13 % more iterations, because the search grows with the step (R12c §2.3's limit, measured here: 20.9 iterations a solve against 15.6). The steps did not grow where R12c expected: the controller kept 5 ms for nearly all the lead-in, where the activations still ramp, and doubled only in the hold.
- **Its effect on the motion** is larger than the I46 spread between paths: 0.21° and 0.52 N·m at most against 0.11° and 0.20 N·m (P3.10). It moves the answer more than it saves.
- A looser tolerance would let more steps grow (est.), but each longer step costs more iterations, and R12c's 1.2–1.4× would need steps of 20–50 ms in the lead-in and hold at no more iterations a step, which this measurement contradicts. **Not recommended** at the curl's 8 mm and 5 ms.

### P3.9 The predictor and semismooth Newton

- **The predictor** (P2's `predictor`) was re-measured on the 12 steps after I46: modelled 1.37× slower (P3.6). It is no longer worth having on.
- **Semismooth Newton for contact** was not built. It replaces the augmented-Lagrangian loop and the penalty's switching by contact pressures solved with the displacements, on a saddle-point system (`hintermueller2002`). That needs an indefinite linear solve (faer's LBLᵀ, or a reduction to the inactive set), a new contact interface for all three contact kinds, and its own tests: more than this round could build and measure. P3.5 makes it the most promising next step for the iterations (judgement): about half of each step's iterations are spent near the balance, where its local convergence would be superlinear instead of the bouncing measured. It also enforces the contact exactly at the points, which changes the constraint's accuracy (R12c §2.2) and so needs the owner's decision.

### P3.10 The whole curl with the two best Newton toggles

The two ways that modelled best on the 12 steps, `pshift=10` and `shift=10,remember`, were run through the whole 2 kg curl (`tissue_lift.rs`), with the default and the code before this round, 6 threads each, at load 15–110.

| | Before this round (`ec145f38`) | Default (all off) | `shift=10,remember` | `pshift=10` |
|---|---|---|---|---|
| The recording | — | **byte for byte the run before this round's** | | |
| Searches / Newton iterations | — | 565 / 5,857 | 531 / 6,516 | 606 / 8,274 |
| Steps with the positive stiffness | — | 4,220 (72 %) | 1,030 (16 %); 3,757 shifted | 6,935 (84 %) |
| Assemblies / line-search trials | — | 6,422 / 14,089 | 7,047 / 14,874 | 8,880 / 29,600 |
| Factorisations / analyses | — | 10,077 / 1,057 | 22,075 / 1,624 | 15,242 / 1,303 |
| Modelled time of the 340 steps | — | 824 s (1) | 964 s (**1.17× slower**) | 1,330 s (**1.61× slower**) |
| Wall time of the 340 steps | 2,578 s | 5,430 s | 2,897 s | 5,067 s |
| Peak; end, from 110° | 110.1°; 0.05° | 110.1°; 0.05° | 110.1°; 0.05° | 110.1°; 0.08° |
| Largest stray: lead-in; from the move on | 0.90°; 1.62° | 0.90°; 1.62° | 0.90°; 1.68° | 0.89°; 1.57° |
| Deepest point in bone; in a muscle; deepest overlap of surfaces | 0.39; 0.40; 2.23 mm | 0.39; 0.40; 2.23 mm | 0.39; 0.39; 2.56 mm | 0.40; 0.40; 2.51 mm |
| Skeleton unaccounted; fibres − (skeleton + stored) | −0.0001; +0.019 J | −0.0001; +0.019 J | −0.0000; −0.003 J | −0.0001; +0.073 J |
| Largest difference from the default: angle; joint force; pull; surface | 0 | — | 0.11°; 0.20 N·m; 6.6 N; 6.2 mm | 0.13°; 0.29 N·m; 6.9 N; 10.7 mm |

The wall times come from different spells of load: the default (with the growing steps of P3.8 beside it) ran mostly at 50–110, `pshift=10` at 25–110, and the code before this round with `shift=10,remember` beside it at 15–50. Only that last pair ran over nearly the same hour.

- **Both toggles are slower on the whole curl,** though both looked faster on the 12 steps. The remembered shift takes 11 % more iterations and twice the factorisations; the regularised positive stiffness 41 % more iterations and twice the line-search trials. In wall time, `shift=10,remember` was 1.12× slower than the run beside it.
- **Both meet the claim**, with every result within the I46 spread: 0.11–0.13° and 0.20–0.29 N·m at most from the default over the 35 frames.
- **The default path is the old one over the whole curl:** this round's build with every toggle off (an early build; see P3.2) wrote the same recording, byte for byte, as a build of `ec145f38` made for the comparison.
- **The committed `models/arm/recordings/elbow-curl.kenrun` is not reproduced by `ec145f38`'s code.** Both runs differ from it by 0.11° of angle, 0.20 N·m of joint force and 6.0 mm of surface at most (its header's quantisation step too). **The cause is the stored muscle volumes.** The recording was made with `models/arm/tissue.json` as it was before `be3738e5`, which stored the muscles' volumes with fewer digits (for one muscle 0.0000954564 m³, now 0.0000954563626 m³; the builder's comment gives 10⁻¹³ m³ now). With the old file, today's code reaches the recording's state after 10 steps (its frame at 0.05 s) to within the recording's quantisation of 0.0084 mm, at most 0.007 mm apart. With today's file it is 0.92 mm apart there. Both files give the same state after the turning to within that quantisation; the first balance moves by 0.015 mm, and the difference grows in the curl's first steps as P3.7's rounding test showed. The thread count is not the cause: the 12-step dumps were the same on 4, 6 and 8 threads. Re-recording the curl with today's file would make the recording match the code.

### P3.11 Recommendation per toggle

The owner decides; this round recommends:

| Toggle | Measured | Same answer? | Recommendation |
|---|---|---|---|
| `diagnose`, the counts | No change to any result; a diagnose run costs about twice the time | bitwise | Keep, off; use for measurements |
| `shift=S` (`remember`, `adapt`) | 12 steps: 0.74–1.09× modelled, `shift=40` 8.7×; whole curl with `remember`: 1.17× slower | to tolerance (I46 spread) | Off |
| `inertia=T` (solver-side lumped mass) | 12 steps: 0.98×, with 1,076 factorisations; cures 3.6 % of failures at 5 ms | to tolerance | Off. Real inertia (another agent) would add the same diagonal term to the forces as well, which this round's numbers say will not cure most failures at 5 ms |
| `pshift=S` | 12 steps: 0.78× (S = 10), 1.31× (S = 30); whole curl 1.61× slower | to tolerance | Off |
| `interpolate` | 12 steps: 1.03× modelled, the turning twice the iterations | to tolerance | Off |
| `reuse=N` | 12 steps: 1.21× | to tolerance | Off |
| `nd` | factorisations 5.8× slower | to rounding, which grows to the I46 spread in 12 steps | Off |
| `step_control` | whole curl 1.17× slower; meets the claim | changes the time discretisation | Off |
| `predictor` (P2) | 12 steps: 1.37× | to tolerance | Off (was the best of P2) |

**What would help instead** (judgement, in order):
1. **Semismooth Newton for the contact** (R12c rank 4), for the half of each step's iterations spent bouncing near the balance (P3.5).
2. **A better start for the turning's searches**, which begin at 10⁶–10³⁸ N because the bound nodes are moved and the nearby bricks almost inverted. Carrying the free nodes along by the bound nodes' motion (a tangent predictor for the turning alone) would remove most of the 623 iterations of the setup. It is a one-off cost of a run, 2–4 minutes.
3. **The multigrid** that another agent builds pays only at finer cubes (R12c rank 5); at 8 mm the factorisation is 9–14 % of the time.

### P3.12 Checks

On the branch with this round's commits:
- `cargo fmt --check` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes, with and without `--features biomech/parallel`.
- `cargo check -p biomech --target wasm32-unknown-unknown` passes without warnings; `./book/build.sh` builds the WASM labs and the book.
- `node tools/labcheck/labcheck.mjs`: 74 laboratories checked, 0 failed.
- `cargo test -p biomech --features parallel`: 419 passed, 13 ignored, none failed. New: `ordering`'s test, and the twisted bar's test extended to every P3 way and to `diagnose` bit for bit. `biomech_arm`'s `step_control` tests: 2 passed.
- `cargo test --workspace --release --no-fail-fast`: 874 passed, 59 ignored, 7 failed. These are the seven known failures: wrist strength, elbow flexion at 15°, the supraspinatus at 0.38, the line-model 2 kg curl's stray, the two chapter-table tests, and `a_muscle_held_at_both_ends_pulls…`.
- Long runs: the setup and 12 steps for 16 ways; the whole curl for the default, the code before this round, the growing steps, `shift=10,remember` and `pshift=10`. A `diagnose` whole curl was stopped early to free the machine; its 12-step runs stand for it.

### P3.13 Sources

Every source cited is in the registry (`nocedal-wright-2006`, `george1973-nested-dissection`, `karypis-kumar-1998`, `eisenstat-walker-1996`, `longva2023-pitfalls`, `hintermueller2002`, `faer-0.24`) or quoted from R12c as R12c cites it:

| Id | What | Read in this round | Use |
|---|---|---|---|
| `lipton1979-nested-dissection` | Lipton, Rose, Tarjan 1979, generalized nested dissection | not read; as quoted in R12c §1.3 | the `O(n²)` / `O(n^{4/3})` bound in `ordering.rs`'s comment |
| `mendez-keys-1960` | Mendez & Keys 1960, density of muscle, 1.06 g/cm³ | not read; as quoted in R12c §3.2 | `REGULARISER_DENSITY`, the scale of the solver-side mass term only |

### P3.14 Commits

On the worktree branch, not pushed:
- `84439984`: the counts, the curvature probe, the toggles, the ordering, the growing steps and the harness;
- `fd50f151`: a clippy fix in the step control;
- `ac71fec1`: this report section, the ledger entry and the book-pass list.
