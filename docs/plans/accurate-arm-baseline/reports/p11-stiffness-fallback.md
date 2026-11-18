# P11: the stiffness fallback — why the exact stiffness is indefinite, and better steps where it is

Round P11, 2026-11-17, on branch `worktree-agent-a729c59fbfd235d86` (from `feature/accurate-arm-baseline` at `4ba8b1a4`).

**Labels.** "Measured" numbers come from this round's runs; logs and state dumps are in the session's scratch directory (`p11/`). **(est.)** marks an estimate, **(judgement)** a reading that no single number states.

**The machine.** Other agents shared it: the load average was 5 at the start, 30–240 for most of the round and 17–30 at its end, on 24 hardware threads. Wall times are given, but the comparisons rest on the counts, which do not depend on the load, and on P3's modelled time (P3 introduction: an assembly 47 ms, a positive stiffness 32 ms, a line-search trial 14 ms, a factorisation 15 ms, an analysis 37 ms on 8 threads; here also a conjugate-gradient iteration, one product with the matrix and one solve with a kept factor, 4 ms (est.)).

## Summary

- **Why the exact stiffness is indefinite** (`why`, new; changes no result). Measured at all 561 failures of the curl's setup and 12 steps:
  - **the bricks, not the contact:** with the bricks clamped and the terms exact, `K` factorises at 89 % of the failures; with only the terms' curvature dropped, at 7 %;
  - **almost every brick is slightly indefinite** (76–92 % of each body's bricks), through the **volume term's pressure geometric stiffness** `p ∂²θ` (the most negative part in 48–78 % of them) and the isochoric split of the **fibre** term (20–51 %); the neo-Hookean shear rarely (1–7 %). The clamp discards only 0.01–0.11 % of the bricks' trace;
  - **a few bricks decide definiteness:** 0.04–4.6 bricks per body per failure have an eigenvalue below −0.1 of their mean diagonal, nearly all through the volume term (volume ratios mostly 0.90–1.06). Clamping only those makes `K` factorise at every one of the 581 failures it was tried at;
  - it is not buckling or folding of a body, and not fibre compression as such. Searches that start above 10 N after the bound nodes move meet single nearly inverted bricks (eigenvalues down to −8 × 10¹⁷ N/m);
  - **what the clamp discards matters along its own step:** near the balance the exact curvature along the positive stiffness's step is a median 56–86 % of the clamped one (10 % in the turning). Its steps are therefore 1.2–1.8× too short. On the 12 steps, curing that halves the iterations; over the whole curl it does not reduce the near-balance iterations (next item).
- **Built, all off by default.** With every toggle off the 28 dumps of the setup and 12 steps are byte for byte `4ba8b1a4`'s, and the whole curl is byte for byte the committed recording. The toggles:
  - `ncg`: Newton–CG on `K`, preconditioned by the factor of `K₊`;
  - `trust`: Steihaug–Toint;
  - `negcurv`: Moré–Sorensen curvilinear search;
  - `partial`: clamp only the strongly indefinite bricks;
  - `blend`: a fraction of the clamp;
  - `lm=S`: Levenberg–Marquardt with the shift proportional to the residual;
  - `ptc=T`: the same with the lumped mass, inertia as a regulariser that fades with the residual.
- **Setup and 12 steps:** the best is **`ncg,lm=100`**:
  - 137 iterations against 296 in the 12 steps (71 against 132 begun below 1 N), with 4 positive steps against 202;
  - modelled time 0.34 of off's, and **wall time 0.51 run side by side** (36 s against 70 s); the turning 0.90 modelled.
  - Alone, `ncg` gives 0.68, `lm=100` 0.39 (but the turning 1.9×) and `ptc=0.002` 0.47. `trust`, `negcurv`, `partial` and `blend` do not help (0.78–1.67, or worse in the turning).
- **The whole 2 kg curl with `ncg,lm=100`:** the advantage mostly does not carry over. It takes 5,782 Newton iterations against 5,357 (+8 %), and **as many iterations begun below 1 N (2,543 against 2,542)**, though the positive steps fall from 3,920 to 901. The time is a modelled 0.94 and **0.91 measured side by side** (1,007 s against 1,110 s for the 340 steps). The results stay within the I46 tolerances (angle 0.108°, pull 3.5 N, joint force 0.13 N·m), and the claim is met. The near-balance iterations are therefore not the clamp's.
- **With inertia and damping on** (`gravity,dynamics=bossak:0.5,damping=voigt,voigt-rate=backward`, 12 steps): `ncg,lm=100` still helps, at 0.70 of the steps' modelled time and 0.72 of the turning's. Inertia alone already halves the steps' iterations, but leaves 61 % of them on the positive stiffness.
- **Recommendation:** keep `why`, and make no toggle the default yet (section 8). The next lever for the near-balance iterations is not the clamp.

## 1. Why the exact stiffness is indefinite, and what the fallback discards

### 1.1 What the fallback is

When the exact stiffness `K` fails to factorise, the search steps with the positive stiffness `K₊` (`Curvature::Positive`): every brick's own 24 × 24 stiffness has its negative eigenvalues set to zero, and the contact and other terms drop the parts of their curvature that can be negative (for bone contact, the `−p A ∇²φ` bend term). The sum of positive semi-definite parts is positive semi-definite (`teran2005-quasistatic` §5); a shift of 10⁻⁹ of the largest diagonal entry makes it factorise. The clamp is the "numerical" projection of `longva2023-pitfalls` §4.2.3, on the whole brick matrix, not Teran's projection of `∂P/∂F` at each point.

### 1.2 How it was diagnosed

New toggle `why` (`FallbackOptions::why`, module `tissue/indefinite.rs`). At every iteration whose `K` fails to factorise it records, without changing the search (bit-exact, section 3):

- **every brick**: its smallest eigenvalue and the sum of its negative ones (what the clamp discards), against its trace;
- **for each indefinite brick, which part is indefinite alone.** The brick's stiffness is evaluated again in three parts that sum to it (`Solid::brick_parts`): the ground substance's shear `μ/2 (Ī₁ − 3)`, the fibres `w(λ̄)`, and the volume `κ/2 (ln θ)²` (its curvature and the geometric term of its pressure, `p ∂²θ`). It also records the brick's volume ratio `θ`, fibre stretch `λ̄` and activation;
- **whether the bricks or the terms break `K`**: `K` is factorised twice more, once with the bricks exact and the terms' positive part, and once with the bricks clamped and the terms exact;
- **what the clamp adds along its own step `d`**: `dᵀ K d` against `dᵀ K₊ d`;
- with P3's `diagnose` beside it, the smallest shift `σ` that makes `K + σI` factorise.

Run on the curl's setup and 12 steps (`solver_cost.rs`), `TISSUE_PATH=why,diagnose` and `why` alone: 561 failures examined (107 in the first balance, 252 in the turning to 20°, 202 in the 12 steps).

### 1.3 What was found

**The bricks break `K`, not the contact.** With the bricks clamped and the terms exact, `K` factorises at 497 of the 561 failures (89 %: 75 % in the first balance, 92 % in the turning, 91 % in the steps). With the bricks exact and only the terms' curvature dropped, it factorises at 39 (7 %). So contact curvature (the bone's distance field's bend, the pairs' planes) is a minor cause, as P7's switching counts already suggested for the convergence.

**Almost every brick is a little indefinite, and the volume and the fibres make it so.** At every failure, 76–92 % of each body's bricks have a negative eigenvalue (for example biceps long head 400 of 466, triceps lateral head 442 of 538). But what the clamp discards is small: the sum of the negative eigenvalues is 0.01–0.11 % of the bricks' trace (excluding the few searches that begin with nearly inverted bricks, below). By part, in the indefinite bricks:

| | shear part negative alone | fibre part negative alone | volume part negative alone | most negative part: shear / fibres / volume |
|---|---|---|---|---|
| range over the nine bodies and three phases | 84–99 % | 99–100 % | 84–99 % | 1–7 % / 20–51 % / 48–78 % |

- **Volume (the pressure's geometric term).** `p ∂²θ/∂x²` is indefinite whenever the pressure `p = κ ln θ / θ` is not zero, whatever its sign. With `κ` large (near-incompressible tissue) a volume change of a few tenths of a percent gives a pressure large enough to dominate the brick's smallest eigenvalue: it is the most negative part in 48–78 % of the indefinite bricks. Compressed and dilated bricks both appear (12–54 % compressed).
- **Fibres.** Every brick of an active muscle has a fibre part with a negative eigenvalue; 55–96 % of them have shortened fibres (`λ̄ < 1`). The fibre energy is written in the isochoric stretch `λ̄ = J^(−1/3) λ`, and that split adds curvature of either sign even where the fibre's own force–length slope is positive (judgement: the known effect of the isochoric split on fibre terms; not separated further here).
- **Shear.** The neo-Hookean ground substance is indefinite in compression of its isochoric invariants, but it is the dominant part in only 1–7 % of indefinite bricks.

**A handful of bricks carry most of the negative curvature that matters.** Per body and failure, 0.04–4.6 bricks have an eigenvalue below minus a tenth of their mean diagonal ("strongly indefinite", `why` run alone, all three phases). In nearly all of them the volume part is the most negative (85–100 % per body; the exception is ECRL in the 12 steps, 48 % volume and 52 % fibres, where single bricks reach volume ratios of 0.02–3.05, nearly inverted). Their volume ratios are otherwise mostly 0.90–1.06. They carry 2–98 % of the discarded trace. Clamping only these and keeping every other brick exact (the `partial` toggle, section 2) factorises at **every one** of the 581 failures it was tried at (122 + 257 + 202). So the global indefiniteness is local: a few bricks with a strongly negative pressure term; the mild negative curvature of the other thousands of bricks is balanced by their neighbours (judgement from the two numbers: partial clamping always factorises; a uniform fraction of the full clamp does not, `blend` below). Whether they are the partly filled cubes at a body's surface, whose small volume makes a given pressure relatively large, was not measured (judgement, a lead).

**Searches that begin far from balance meet nearly inverted bricks.** In the searches that begin above 10 N, after the bound nodes have moved, the most negative brick eigenvalue reached −2 × 10¹² N/m (brachioradialis) and −8 × 10¹⁷ N/m (ECRL), and the exact curvature along the clamp's step was negative in 52–69 % of those failures (dᵀKd/dᵀK₊d median −0.2 to −47). That is buckling of single bricks near the bound ends, not of a body (judgement).

**How far from definite `K` is** (`diagnose`): the smallest shift that makes `K + σI` factorise has a median of 65 N/m in the first balance, 870 N/m in the turning and 1,160 N/m in the steps (90th percentiles 2,700 N/m, above 10⁸ N/m, above 10⁸ N/m). A brick's shear stiffness is of order μh ≈ 42 N/m and its bulk stiffness κh ≈ 8 × 10⁵ N/m (R12c §3.5). The lumped mass at 5 ms (about 20 N/m a node) makes `K` positive definite at 44 of the 561 failures (8 %), as P3 found (3.6 %).

**What the clamp discards along its step.** The curvature the clamp gives its own step is larger than the true one:

| failures | dᵀKd / dᵀK₊d: 10 % / median / 90 % | negative |
|---|---|---|
| first balance, below 1 N (26) | 0.06 / 0.56 / 0.88 | 3 |
| turning, below 1 N (67) | −0.02 / 0.10 / 0.83 | 29 |
| 12 steps, below 1 N (40) | 0.57 / 0.86 / 0.98 | 0 |
| 12 steps, 1–10 N (51) | −0.06 / 0.89 / 0.99 | 6 |
| 12 steps, above 10 N (111) | −61,500 / −47 / 0.78 | 77 |

So near the balance the true curvature along the step is 56–86 % of what the clamp claims (median): **the positive stiffness's step is too short by a factor of about 1.2–1.8, and up to ten in the turning.** A Newton step shortened by a roughly constant factor contracts the residual only linearly, which is P7's reading. On the 12 steps the measurements of section 4 bear it out, but over the whole curl removing the clamp leaves the near-balance iterations as they were (section 5), so this is not the whole story.

**Answer to the brief's list (judgement from the above):** the indefiniteness is not buckling or folding of a body, not contact (7 %), not fibres in compression as such; it is the near-incompressible volume term's pressure geometric stiffness in a few bricks per body, on top of a small, balanced negative curvature from the isochoric split of the fibre and shear terms in nearly every brick, plus single bricks near inversion at the start of searches after the bound nodes move. The fallback discards 0.01–0.1 % of the bricks' trace, but that is concentrated in the softest directions, where the steps go.

## 2. What was built

Every way is a field of `biomech::tissue::fallback::FallbackOptions`, held in `PathOptions::fallback` (new module `tissue/fallback.rs`; the diagnosis in `tissue/indefinite.rs`). Each is off by default and named in `TISSUE_PATH` (`crates/biomech_arm/tests/common/solver.rs`).

| `TISSUE_PATH` item | Field | What it does |
|---|---|---|
| `why` | `why` | The diagnosis of section 1. Changes no result |
| `ncg` | `newton_cg` | **Line-search Newton–CG** (`nocedal-wright-2006` algorithm 7.1): after the positive step `d₊ = K₊⁻¹(−g)`, conjugate gradients on the exact `K`, preconditioned by the factor of `K₊` (kept, `keep_last`), starting from `d₊` as the first preconditioned residual, stopped at the first direction of negative curvature, at a forcing tolerance `min(½, √(|r|/1 N))`, or after 40 iterations. The first iterate is `d₊` rescaled to the minimum of the exact quadratic along it; later iterates add the exact curvature in the directions the clamp distorts. Every iterate is a descent direction of the exact model; the step falls back to `d₊` if it is not downhill |
| `trust` | `trust` | **Steihaug–Toint** truncated CG (`steihaug-1983`; `conn-gould-toint-2000` §7.5.1), the same iteration within a radius in the norm of `K₊`, going to the boundary along negative curvature. No separate ratio test: the radius is set by the line search (unbounded at a search's start; after a step cut to `s`, `s` times that step's norm; doubled after a full step on the boundary) |
| `negcurv` | `negative_curvature` | **Curvilinear search** along `x + α² d + α s` (Moré & Sorensen 1979), `s` the direction of negative curvature met by the same iteration, oriented downhill and scaled to `d`'s size in `K₊`, `α` halved from 1 until the potential falls by 10⁻⁴ of `α²(gᵀd + ½ sᵀKs)`; the ordinary line search along `d` if none is accepted |
| `partial` | `partial` | **Per-brick projection only where it matters:** first clamp only the bricks with an eigenvalue below −0.1, then −0.01, of their mean diagonal (`EigenFilter::Partial`), keeping the others exact; the full clamp if neither factorises |
| `blend` | `blend` | **A fraction of the clamp:** `K + t(K₊ − K)` for `t` from 1/16 (later from a quarter of the last that worked), raised fourfold until it factorises, `K₊` if none below 1 does |
| `lm=S` | `continuation`, identity | **Levenberg–Marquardt with the shift proportional to the residual** (Yamashita & Fukushima 2001): at every iteration `K + σI` with `σ = S · |r|/|r₀|` N/m (`|r|` the largest force, `r₀` the search's first), raised fourfold up to four times, starting from a quarter of the raise that last worked in the search; then `K₊ + σI`. The shift vanishes as the force does, so the last steps are exact Newton steps |
| `ptc=T` | `continuation`, lumped mass | The same with `σ M`, `M` the lumped mass at 1,060 kg/m³ and `σ = (1/T²) |r|/|r₀|`: **pseudo-transient continuation** (Kelley & Keyes 1998), P5's inertia term used as a regulariser that fades with the force. It changes the matrix only, not the forces, so the balance sought is the same |

Also:

- `Solid::brick_parts`, `System::stiffness_filtered` (bricks and terms filtered separately), `EigenFilter::Keep` and `EigenFilter::Partial`; `System::positive_stiffness_filtered` now goes through the same gather, unchanged bit for bit.
- Work counts of the new ways (`fallback::work`), one relaxed atomic addition each, printed by `solver_cost.rs` and `tissue_lift.rs` beside P3's counts; the diagnosis summary (`common::solver::why`) after each phase.
- Unit tests: `fallback.rs` (CG on a clamped diagonal reaches the Newton step; negative curvature stops it with a descent step; the radius is met); `tissue_extension.rs`'s twisted bar now also runs `why` bit for bit and every new way to its single balance (within 5 nm measured, limit 100 nm).

**Not built: Gauss-point projection.** Teran's projection of `∂P/∂F` at each Gauss point (`teran2005-quasistatic` §5; with the analytic eigensystems of `smith2018-stable-nh`, `smith2019-analytic-eigen`) projects a finer unit than the brick. A brick whose eight points are each made positive is positive, but a brick may be positive while its points are not, so the point projection generally discards more curvature than the brick one, and the trouble measured here is that too much is discarded along the soft directions. It also cannot treat the mean-dilatation pressure term, which is one per brick, not per point, and is the dominant negative part (section 1.3). `partial` and `blend` go the other way (less projection), and even they gain nothing (section 4): what helps is using the exact curvature (`ncg`) or a small shift that fades (`lm`, `ptc`), not a different projection. Building it was judged not worth a run (judgement).

## 3. Bit-exactness

- **Off.** With every toggle off, the 14 state dumps (and 14 surface dumps) of the curl's setup and 12 steps are byte for byte those of the build of `4ba8b1a4` (`cmp`, 28 files).
- **`why`.** With `why` alone the same 28 dumps are byte for byte off's, and the twisted bar's balance is bitwise the default's (unit test).
- **Whole curl, off:** the whole 2 kg curl, run twice with this round's final build and every toggle off, wrote `models/arm/recordings/elbow-curl.kenrun` byte for byte (`cmp`).

## 4. The curl's setup and 12 steps (`solver_cost.rs`, 8 mm cubes)

Iterations in the three phases (first balance / turning to 20° / 12 steps of 5 ms), the 12 steps' iterations begun below 1 N, steps with the positive stiffness, factorisations, the 12 steps' modelled time and its ratio to off, and how far the result after 12 steps is from off's (largest difference of the elbow angle and the elbow's tissue moment over the 12 steps; surface vertices after step 12, largest and median). Runs side by side in batches of 2–4 at 3–6 threads each; wall time is that of the 12 steps.

| Way (`TISSUE_PATH`) | Iterations | 12 steps: below 1 N | Positive steps (12 steps) | Factorisations (12 steps) | Modelled: first balance / turning / 12 steps (ratio of the 12 steps) | Apart over 12 steps: angle; moment | Surface after step 12: largest; median | Bone depth after step 12 |
|---|---|---|---|---|---|---|---|---|
| off | 126 / 322 / 296 | 132 | 202 | 498 | 19.3 / 48.0 / 46.5 s (1) | — | — | 0.381 mm |
| `ncg` | 140 / 349 / **200** | 94 | 138 | 338 | 23.5 / 57.1 / 31.7 s (**0.68**) | 0.00000°; 0.0006 N·m | 0.16; 0.0001 mm | 0.381 mm |
| `trust` | 141 / 801 (39 searches, halved) / — | — | — | — | first balance 1.2× off's iterations; the turning 2.5× | stopped in the turning | — | — |
| `negcurv` | 241 / 526 / 227 | 99 | 165 | 392 | 41.8 / 84.5 / 36.4 s (0.78) | 0.0016°; 0.024 N·m | 1.6; 0.018 mm | 0.301 mm |
| `ncg,negcurv` | 245 / 370 / 436 | 175 | 365 | 801 | 44.0 / 62.1 / 77.8 s (1.67) | 0.00005°; 0.0007 N·m | 0.28; 0.0005 mm | 0.381 mm |
| `partial` | 137 / 304 / 295 | 125 | 202 | 497 | 21.2 / 49.9 / 46.0 s (0.99) | 0.00004°; 0.0008 N·m | 0.026; 0.0002 mm | 0.381 mm |
| `blend` | 132 / 318 / 285 | 122 | 212 | 722 | 21.7 / 53.4 / 49.8 s (1.07) | 0.00004°; 0.0007 N·m | 0.015; 0.0002 mm | 0.381 mm |
| `ptc=0.002`, without the remembered raise¹ | 128 / 283 / 161 | 72 | 68 | 499 | 23.7 / 50.2 / 26.0 s (0.56) | 0.00007°; 0.0006 N·m | 0.19; 0.0005 mm | 0.381 mm |
| `ptc=0.002` | 126 / 353 / 178 | 99 | 11 | 318 | 15.3 / 52.6 / 21.7 s (0.47) | 0.0048°; 0.030 N·m | 1.6; 0.037 mm | 0.265 mm |
| `lm=100` | **99** / 545 / 163 | 97 | 4 | 216 | **12.0** / 89.6 / 18.0 s (0.39) | 0.0057°; 0.031 N·m | 1.6; 0.031 mm | 0.292 mm |
| `ncg,ptc=0.002` | 120 / 359 / 152 | 79 | 9 | 279 | 15.1 / 52.5 / 18.9 s (0.41) | 0.0009°; 0.022 N·m | 1.6; 0.029 mm | 0.304 mm |
| **`ncg,lm=100`** | 130 / **272** / **137** | **71** | 4 | **200** | 15.2 / **43.4** / **15.7** s (**0.34**) | 0.0006°; 0.007 N·m | 0.80; 0.0065 mm | 0.381 mm |

¹ The first build of `ptc`, before the shift's raise was remembered within a search (now the only form): it tried four raises in nearly every iteration and fell back on `K₊ + σM` in 68 of them.

Fallback work behind the rows (12 steps): `ncg` took 138 CG steps with 208 CG iterations, and met negative curvature in 95 of them (69 %); so most CG steps stop after one iteration, which is the clamp's step rescaled to the minimum of the exact quadratic along it. `negcurv` searched along 107 curves and accepted all 107. `partial` factorised at its first rung in all 202 failures; `blend` factorised in 14 of 239 tries (`t` = 1/16 or 1/4 almost never suffices). With `lm=100` the shifted exact stiffness factorised in 159 of the 163 iterations of the steps.

**Wall time, run side by side** (off and `ncg,lm=100` again, 4 threads each, at load 30–60; the counts were identical to the first runs, and off's 28 dumps again byte for byte `4ba8b1a4`'s):

| | first balance | turning | 12 steps | whole measurement |
|---|---|---|---|---|
| off | 40.0 s | 85.9 s | 70.0 s (5.83 s a step) | 198.8 s |
| `ncg,lm=100` | 28.4 s | 73.6 s | **36.0 s (3.00 s a step), 0.51** | 140.5 s (0.71) |

The other ways' wall times were taken at loads from 5 to 240 in different batches and are not comparable; they are in the logs.

## 5. The whole 2 kg curl

`tissue_lift.rs`'s measurement, the default path and the best of section 4, `ncg,lm=100`, 8 threads each, run twice:
- first in overlapping hours at load 60–240, when each got about half a core (49 % and 51 % CPU); a run of `ncg,ptc=0.002` started beside them was stopped early in the curl to free the machine;
- then **side by side on a quieter machine** (load 17–30), which gives the wall times below.

Each pair of runs wrote the same recording byte for byte both times.

| | off | `ncg,lm=100` |
|---|---|---|
| The recording | **byte for byte `models/arm/recordings/elbow-curl.kenrun`** (`cmp`) | — |
| Searches / Newton iterations | 535 / 5,357 | 541 / 5,782 (**+8 %**) |
| Iterations begun below 1 N | 2,542 | 2,543 |
| Steps with the positive stiffness | 3,920 (73 %) | 901 (16 %); 4,881 shifted |
| Factorisations tried (failed) / analyses | 9,277 / 1,072 | 11,524 (5,742 shifted failed) / 1,148 |
| Assemblies / line-search trials / CG iterations | 5,892 / 13,021 / 0 | 6,323 / 12,159 / 1,153 |
| Modelled time of the 340 steps | 763 s (1) | 716 s (**0.94**) |
| Wall time of the 340 steps, side by side at load 17–30 | 1,110 s (3.26 s a step) | **1,007 s (2.96 s a step), 0.91** |
| Whole run, side by side | 1,206 s | 1,086 s (0.90) |
| Peak; end, from 110° | 110.1°; 0.09° | 110.1°; 0.09° |
| Largest stray: lead-in; from the move on | 0.90°; 1.82° | 0.90°; 1.83° |
| Deepest in bone; between muscles; overlap of surfaces | 0.40; 0.39; 3.89 mm | 0.40; 0.40; 3.93 mm |
| Fibre work; work on the skeleton; skeleton unaccounted | 14.560; 11.165; −0.0000 J | 14.626; 11.163; −0.0000 J |
| Pressure updates in place during the curl | +0.20 J | +0.59 J |
| The test's claim | MET | MET |
| **Largest difference from off over the 35 frames** | — | **angle 0.108°, joint force 0.13 N·m, pull 3.5 N**, activation 0.017, surface 11.3 mm (last frame: medians 0.005–2.2 mm per body) |

- **Within the I46 tolerances** (0.13°, 4.6 N): 0.108° and 3.5 N. The joint force differs by 0.13 N·m, 0.9 % of the 14 N·m the curl peaks at. The largest surface differences are in the two biceps heads (11.3 and 7.4 mm, medians 1.5 and 2.2 mm), the I46 multiplicity again.
- **The 12 steps' gain does not carry to the whole curl.** On the 12 steps `ncg,lm=100` took 0.46 of the iterations and 0.34 of the modelled time; over the curl it takes 1.08 of the iterations and 0.94 of the modelled time. The positive steps fall from 73 % to 16 % of the iterations, as on the 12 steps, but **the iterations begun below 1 N do not fall at all** (2,543 against 2,542). So over the whole curl the slow iterations near the balance are not the clamp's: they remain when the steps there are (nearly) exact Newton steps of `K + σI` with `σ` ≤ 100 N/m × |r|/|r₀|. This contradicts P7's reading (judgement, from these two counts), and agrees with P3's warning that twelve steps cannot rank path-changing ways (P3.6).
- **Wall time: 0.91 of off's** for the 340 steps, against 0.94 modelled. It saves 10 % of the whole run, from fewer positive stiffnesses and line-search trials, despite more iterations and factorisations. The first, loaded pair gave 0.70 (5,942 s against 8,485 s), which the quiet pair does not confirm: under heavy load the positive stiffness's 3,000 eigensolutions seem to cost more than P3's 32 ms (judgement).

## 6. With inertia and damping on (`gravity,dynamics=bossak:0.5,damping=voigt,voigt-rate=backward`)

Another agent may make the tissue's weight, inertia and damping the default. The same setup and 12 steps with `TISSUE_PATH=gravity,dynamics=bossak:0.5,damping=voigt,voigt-rate=backward`, alone and with the two best combinations (4 threads each; the first pair side by side):

| Way | Iterations | 12 steps: below 1 N | Positive steps: first balance / turning / 12 steps | Factorisations (12 steps) | Modelled: first balance / turning / 12 steps (ratio of the 12 steps) | Wall, whole measurement | Apart over 12 steps: angle; moment | Surface after step 12: largest; median |
|---|---|---|---|---|---|---|---|---|
| dynamics alone | 134 / 401 / 145 | 62 | 110 / 342 / 88 | 233 | 20.2 / 69.4 / 21.5 s (1) | 1,720 s | — | — |
| with `ncg,ptc=0.002` | 135 / 337 / 147 | 73 | 6 / 110 / 11 | 265 | 16.7 / 52.8 / 17.9 s (0.83) | 1,115 s (side by side: 0.65) | 0.0012°; 0.004 N·m | 0.88; 0.021 mm |
| with `ncg,lm=100` | 152 / 328 / **129** | 61 | 3 / 96 / 5 | **190** | 17.2 / **50.0** / **15.0** s (**0.70**) | 1,330 s (later, load 190–240) | 0.0015°; 0.006 N·m | 0.58; 0.006 mm |

- **The mass term alone already cuts the quasi-static 12 steps' iterations from 296 to 145** (P5's −27 % per solve over the slow curl, here −51 % on the 12 steps), but 61 % of its iterations still fall back on the positive stiffness (88 of 145): at 5 ms the mass adds about 20 N/m a node, and the median shift `K` needs is 1,160 N/m in the steps (section 1.3).
- **The fallback toggles still help with it:** `ncg,lm=100` takes 0.70 of the modelled time of the 12 steps and 0.72 of the turning, with 5 positive steps in the 12 steps instead of 88. The gain is smaller than without inertia (0.34), because inertia has already removed half the iterations. The iterations below 1 N do not fall (61 against 62): with inertia, the near-balance iterations are no longer the clamp's slow ones.
- The results move by less than in the quasi-static case: 0.0015° and 0.006 N·m at most over the 12 steps.

## 7. Tests and checks

- **New tests:**
  - in `fallback.rs`, `newton_cg_preconditioned_by_the_positive_part_reaches_the_newton_step` and `negative_curvature_stops_the_iteration_with_a_descent_step`;
  - in `tests/tissue_extension.rs`, `every_path_changing_way_reaches_the_balance_of_a_twisted_bar` now also checks:
    - `why` against the default path, bit for bit (8 failures examined on the bar);
    - each of `ncg`, `trust`, `negcurv`, `ncg,negcurv`, `partial`, `lm=1` and `ptc=0.005` reaching the bar's single balance: measured within 5 nm, the test's limit being 100 nm.
- **Workspace tests** (`cargo test --release --workspace --no-fail-fast`): 953 passed, 7 failed, 69 ignored. The failures are the known seven:
  - elbow strength (Frey-Law) and wrist strength;
  - the atlas arm's 2 kg curl;
  - shoulder fibre lengths (supraspinatus);
  - `a_muscle_held_at_both_ends_pulls…`;
  - the two chapter-table tests.
- **Clippy:** `cargo clippy --workspace --all-targets -- -D warnings`, with and without `--features biomech/parallel`: clean. `cargo fmt --check`: clean.
- **WASM build and book:** `cargo check -p biomech --target wasm32-unknown-unknown` is clean, and `./book/build.sh` built the labs for wasm32 and the book. The new modules have no native-only code. On wasm32 the direct solver's stubs return `None`, so `ncg` and `lm`/`ptc` fall back as the default does.
- **Labs:** `node tools/labcheck/labcheck.mjs`: 74 laboratories checked, 0 failed (two earlier runs under load 190 checked only 9 and 25 laboratories, with none failed; the run at load 20 checked all 74).
- **Long runs:**
  - the setup and 12 steps for 16 ways, two of them repeated with identical counts;
  - the whole curl, off and `ncg,lm=100`, twice each;
  - a whole curl of `ncg,ptc=0.002`, stopped in its first steps to free the machine.

## 8. Owner decisions

1. **`why`: keep it, off.** It changes no result and answers the question this round was given. Its diagnosis is that the bricks' volume term, not contact, makes `K` indefinite, and that the clamp shortens the steps along the soft directions.
2. **`ncg,lm=100`: do not make it the default on this evidence.**
   - On the 12 steps it halves the wall time.
   - Over the whole curl it takes 8 % more iterations, at a modelled 0.94 and a measured 0.91 of off's time, and lands within the I46 tolerances (0.108°, 3.5 N).
   - The owner may still adopt it for the wall time alone. It is a path change within tolerance, of the kind I46 allows.
   - It should first be re-timed against the multigrid and inertia defaults another agent may set. With inertia it is still 0.70 on the 12 steps (section 6).
3. **`ncg` alone** is the safe half of the pair: it uses the factor already made, changes the result least (0.16 mm of surface after 12 steps), and gives 0.68 modelled on the 12 steps. It was not run through the whole curl.
4. **`trust`, `negcurv`, `partial`, `blend`: do not adopt; keep as toggles or remove.**
   - `partial` and `blend` show where the indefiniteness is (a few bricks), not how to step.
   - `negcurv` and `trust` move along directions of negative curvature, which are single bricks' local modes, and so waste iterations.
5. **`ptc=T` (inertia as a fading regulariser)** is close to `lm` on the 12 steps (0.41–0.47). It is the form to keep if the solver-side mass term is wanted. P5's real inertia makes it redundant.
6. **What the near-balance iterations are (for the next round).** Over the whole curl, 2,543 iterations begin below 1 N whether the steps there come from the clamp or from (nearly) exact Newton steps. They are therefore neither the clamp's (this round) nor, mostly, the contact switching's (P7).
   - That is 4.7 per search. Each solve's later searches start after an augmented-Lagrangian pressure update, already close to the balance.
   - The candidates (judgement, not measured) are the searches restarted by the pressure updates, and the line search's acceptance when the potential no longer resolves a step.
   - The step records of `diagnose`, split by search within a solve, would tell them apart.

## Sources

Registered and used: `teran2005-quasistatic` (section 5 as registered: element definiteness sufficient; clamp to zero), `longva2023-pitfalls` (§4.2.3, numerical projection; §4–5 as registered), `smith2018-stable-nh`, `smith2019-analytic-eigen` (as registered; for the Gauss-point argument), `chen2024-abs-eigen`, `chen2024-trust-region-filter`, `steihaug-1983`, `conn-gould-toint-2000`, `nocedal-wright-2006` (algorithms 7.1, 7.2; chapter 4), `eisenstat-walker-1996`, `zhu2010-multigrid`. None was re-read in this round; the methods are built from their standard statements and held by their own tests.

New (proposed; not in the registry, which another agent is editing):

| id (proposed) | citation | DOI | read |
|---|---|---|---|
| `more-sorensen-1979` | Moré JJ, Sorensen DC (1979). On the use of directions of negative curvature in a modified Newton method. Mathematical Programming 16:1–20 | 10.1007/BF01582091 | not read; the curvilinear search from general knowledge |
| `kelley-keyes-1998` | Kelley CT, Keyes DE (1998). Convergence analysis of pseudo-transient continuation. SIAM Journal on Numerical Analysis 35(2):508–523 | 10.1137/S0036142996304796 | not read; the shift that fades with the residual (switched evolution relaxation) from general knowledge |
| `yamashita-fukushima-2001` | Yamashita N, Fukushima M (2001). On the rate of convergence of the Levenberg–Marquardt method. Computing Supplementum 15:239–249 | 10.1007/978-3-7091-6217-0_18 | not read; the shift proportional to the residual from general knowledge |
| `toint-1981` | Toint PhL (1981). Towards an efficient sparsity exploiting Newton method for minimization. In: Duff IS (ed.), Sparse Matrices and Their Uses, Academic Press, 57–88 | — | not read; named with Steihaug for truncated CG in a trust region |
