# V1: verifying the GPU solver, and the cut cubes' exact fills (XR1's K1–K3)

Lane V1 ran on 14 December 2026, on branch `worktree-agent-a724c42f4956b527a` from `feature/accurate-arm-baseline` at `e97ff839` (XR1 and W11 merged). It takes up the three proposals of XR1 (`reports/xr1-rheon-cross-study.md`) ranked first by value for cost:

- **K1:** run NVIDIA's Compute Sanitizer over the CUDA kernels;
- **K2:** have the CPU audit every balance the card accepts (`KENOMA_CUDA_AUDIT=1`);
- **K3:** compute each cut cube's exact fill by clipping the surface, and compare it with the sampled fill.

No model default was changed.

**Labels.** *Measured* numbers come from this lane's runs. Their logs, state files and CSV are in the worktree's `target/v1/` and are not committed. The scripts are in `tools/research/v1/`. **(judgement)** marks a reading that no single number decides.

**Machine.** Intel Core Ultra 9 275HX at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU (driver 595.84, CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`). Runs used `nice -n 10`, the `measure` profile and cargo `-j 2` under the shared build lock, one at a time, each capped by `timeout`. Lane T28 ran simulations at the same time (1-minute load 3–5 on 24 threads), so wall times are given only beside counts.

## Summary

- **K1, Compute Sanitizer: not run (blocked).** It is a failure of this lane, not a finding about the kernels.
  - The system's sanitizer (`/usr/bin/compute-sanitizer`, 2022.4.1, from CUDA 12.0) cannot start. It reports "Unable to find injection library libsanitizer-collection.so", and it predates compute capability 12.0.
  - The CUDA 13.2 release's sanitizer (2026.1.1), pinned by digest (`tools/research/v1/requirements-sanitizer-13.2.txt`), installs. From the checkout it stops with "Target application terminated before first instrumented API call".
  - **(judgement)** The likely cause is the space in the checkout's path ("Linux Software"). The sanitizer injects itself with `LD_PRELOAD`, which splits paths at spaces.
  - Runs from a path without spaces (`/tmp`, `~/.cache/kenoma`, or a relative injection path) were refused by this session's permission policy. They were not attempted again.
  - **What is ready:**
    - the kernels can be compiled with line information (`KENOMA_CUDA_LINEINFO=1`, off; the default program text is unchanged, as a unit test checks);
    - a positive control, `biomech_cuda`'s ignored `sanitizer_control`, compiles and loads a faulty kernel (a read past the end, a shared-memory hazard) the back end's own way;
    - `tools/research/v1/sanitize.sh` runs memcheck, racecheck, initcheck and synccheck over the control and every kernel family's tests. It is not in CI.
  - **Whether the sanitizer instruments NVRTC's kernels is therefore still open.** The control is built to settle it.
- **K2, the CPU's audit: built and run. Every accepted shape passed** (section 2).
  - **Setup and 12 steps on the card:** 43 searches, all audited.
    - 18 ended balanced: largest force on the CPU 9.31 mN against the 10 mN tolerance.
    - 25 ended by the energy stop: largest 0.598 N against its 1 N bound.
    - The CPU's largest force and the card's differ by at most **8.1 × 10⁻¹⁵ N**.
  - **Path unchanged:** the 28 state files are byte for byte those of the audit-off run, with the same 525 iterations.
  - **Overhead:** 1.63 s of CPU evaluations (about 38 ms each) in a 191.5 s run, under 1 %. No count changed.
  - **The 0.84–1.10 s stretch,** by two move samples (the owner's rule: no whole curls), to 87° with the curl's activations at 0.85 s and to 108° with those at 1.10 s: **448 of 448 accepted shapes pass.**
    - 200 ended balanced, the largest at 9.92 mN; 248 ended by the energy stop, the largest at 0.855 N.
    - The CPU's force and the card's differ by at most 1.6 × 10⁻¹³ N.
    - The audit took about 1 % of each sample.
  - **XR1's premise needs a correction.** Most step searches end by the energy stop, not by the 10 mN test. For those the audit repeats the force part (below 1 N) and reports the CPU-against-card difference. It does not repeat the energy part.
- **K3, exact fills: built and run. The sampled fills are biased high** (section 3).
  - **Sampled against exact:** over the ten bodies' 4,641 cubes, the 3³-sample fills hold 718.09 cm³ against the exact 712.46 cm³, **+0.79 %**.
  - **By body:** +0.26 % (ECRB) to **+2.10 % (ECRL)**. Every body is high.
  - **Per cube:** mean +2.7 × 10⁻³; 99th percentile of |difference| 0.025; largest 0.10.
  - **Independent check:** at 9³ samples the bias falls to +3.1 × 10⁻⁴. Each body's exact total equals the surface's signed volume to 10⁻⁹.
  - **The 0.02 floor:** 43 cubes sampled at or above it are exactly below it, and 2 the other way. Below 0.02: 681 sampled, 722 exact.
  - **The 113 cubes below 10⁻⁴:** exactly, 27 are empty, 85 are below 10⁻⁴ and 1 lies at 1.09 × 10⁻⁴. No cube crosses the floor from below 10⁻⁴.
  - **Proposal for the lead and the owner (not adopted):** use the exact clipped fills in the model, and the exact eighths for the Gauss-point shares. Adopt after the confirming 12-step pair on each back end.
- **Roadmap:** K1–K6 are added to the solver list, with XR1 as the source.

## 1. K1: Compute Sanitizer

### 1.1 What was built

- **Line information, off by default.**
  - `KENOMA_CUDA_LINEINFO=1` compiles the kernels with NVRTC's `--generate-line-info`, preceding each source with `#line 1 "<file>"`. A finding then names its file and line in `crates/biomech_cuda/src/gpu/kernels/`.
  - Without the variable the program text and the options are exactly as before. The unit test `the_default_program_is_the_joined_sources` checks the text.
- **A positive control.**
  - `gpu::kernels::tests::sanitizer_control` (ignored) compiles a small kernel with the back end's own NVRTC 13.2 path to a cubin and loads it with the driver, as the back end's kernels are.
  - The kernel has two deliberate faults: its last thread reads one element past the end of its input, and every thread writes one shared slot that thread 0 then reads with no barrier.
  - Without the sanitizer the faults are silent: the read lands in the allocation's padding, and the test passes, printing `out[0] = 1.0`.
  - Under memcheck the read must be reported, and under racecheck the hazard. If they are not, the sanitizer does not see NVRTC's kernels, and no clean result from it would mean anything.
- **The script.** `tools/research/v1/sanitize.sh [TOOL...]`:
  - installs the pinned sanitizer to a path without spaces (`$KENOMA_SANITIZER_HOME`, by default `~/.cache/kenoma/cuda-sanitizer-13.2`);
  - builds the CUDA tests under the build lock;
  - for each of memcheck, racecheck (all hazards), initcheck (with unused memory tracked) and synccheck, runs the control and then the tests of every kernel family: `tissue_cuda_bricks` (bricks in all three forms, Prony, Voigt, the positive part, the fibre laws, the resident operations), `tissue_cuda_contact`, `tissue_cuda_outside`, `tissue_cuda_transfers`, and `biomech_cuda`'s own;
  - sets `KENOMA_CUDA_MIN_UNKNOWNS=0` and `KENOMA_CUDA_LINEINFO=1`, caps each binary's run (`V1_CAP`, 1 h by default), and writes the logs to `target/v1/sanitize/`. CI does not run it.

### 1.2 What happened

| Sanitizer | Result |
|---|---|
| `/usr/bin/compute-sanitizer` 2022.4.1 (Ubuntu's CUDA 12.0 package) | "Unable to find injection library libsanitizer-collection.so". It also predates compute capability 12.0 (**judgement**, from its release). |
| CUDA 13.2's, 2026.1.1, from `local/` in this worktree | "Target application terminated before first instrumented API call"; the program produced no output at all. |
| The same from `/tmp`, from `~/.cache/kenoma`, or with a relative `--injection-path` | Refused by this session's permission classifier (three times), so not run. |

**(judgement)** The likely cause of the second row is `LD_PRELOAD`, which separates entries at spaces and colons. The checkout's path contains "Linux Software". The script therefore installs the sanitizer outside the checkout.

### 1.3 What the lead needs to do

- Run `tools/research/v1/sanitize.sh` from a session allowed to start the sanitizer from a path without spaces. A pinned copy is already in `~/.cache/kenoma/cuda-sanitizer-13.2` (and in this worktree's `local/`).
- Read the control first. Then read each tool's `ERROR SUMMARY` or `RACECHECK SUMMARY` per family.
- XR1 counted 32 barriers in three kernels (`bricks.cu` 9, `prony.cu` 19, `voigt.cu` 4). They are untested by any tool until then.

## 2. K2: the CPU's audit of the card's accepted shapes

### 2.1 What was built

- `KENOMA_CUDA_AUDIT=1` (off by default; nothing at all on the CPU back end) is handled by `biomech::tissue::audit`.
- The audit runs where `newton::minimise_with` accepts a shape:
  - when the force test is met (**balanced**);
  - at the **energy stop** (round P17: the force below `near_balance::NEAR`, 1 N, or the stop's cap, and the next Newton step promising less energy than the stop asks).
- At each accepted shape it does three things:
  1. it evaluates the shape once more by the CPU's code, `System::evaluate_on_cpu`. This is the CPU path of `evaluate_with` without a stiffness, with the same system, so the same time step's inertia, viscosity and Prony history;
  2. it applies the search's own loads, held coordinates and per-node shares;
  3. it repeats the force part of the test that accepted the shape.
- It prints one line per shape: the end, `pass` or `FAIL`, the CPU's largest force, the card's, their difference, the bound and the CPU's time. `audit::summary()` gives the totals.
- It changes nothing the search uses. Unit tests check the force test and that the audit is off on the CPU.

**XR1 assumed every balance passes the 10 mN test.** On the default path most step searches end by the energy stop instead (25 of 43 here). Its energy part needs the step and the stiffness, so the audit does not repeat it. It checks the force part and reports the CPU-against-card difference, which is what would expose a term the card evaluates differently.

### 2.2 The setup and 12 steps (measured)

These are `tools/research/v1/audit.sh` jobs `off` and `on`: `solver_cost.rs` on the card, `TISSUE_PATH=near`.

| | Audit off (`run-off.log`) | Audit on (`run-on.log`) |
|---|---|---|
| Searches; iterations; assemblies; factorisations | 43; 525; 585; 845 | the same |
| Step 12 | 18.922278°, 4.106795 N·m | the same |
| 28 state files | | byte for byte the off run's |
| Balanced ends audited; passed; largest CPU force | | 18; 18; 9.3128 mN (card 9.3128 mN) |
| Energy stops audited; passed; largest CPU force | | 25; 25; 0.59817 N (card the same) |
| Largest CPU-against-card difference | | 8.06 × 10⁻¹⁵ N |
| Audit's CPU time; whole run | 189.7 s (load 3.8 → 3.2) | 1.63 s (43 evaluations, 33–40 ms each); 191.5 s |

- The off run used the binary before the energy-stop hook was added (identical when the audit is off).
- The CPU's largest force equals the card's to the last digit in most audits. The largest difference, 8 × 10⁻¹⁵ N, is the rounding of the force sums, consistent with the pieces' agreement of 10⁻¹⁶ relative (`book/src/solving/back-ends.md`).
- XR1 expected about 213 ms per audit (a CPU assembly with the stiffness, GPU5). An evaluation without the stiffness on eight threads takes 38 ms, so the cost is under 1 % of the run, not 3 %.

### 2.3 The stretch 0.84–1.10 s (measured, sampled)

There is no way to start a run at 0.84 s without running the curl up to it, and the owner's rule forbids whole curls. The stretch was therefore sampled with `solver_cost.rs`'s move sample, as in T27 §3.

Each sample makes the setup's first balance. It then brings the elbow from 12° to the angle, one degree a solve of 5 ms, while the bodies' activations go to the committed curl's (T27's recording) at the given time. The angles are the recording's own at those times: 87.57° at 0.85 s and 107.76° at 1.10 s. The recording's frames are 50 ms apart, so 0.85 s is the nearest to 0.84 s. Both samples ran with the audit on (jobs `s085` and `s110`).

| | To 87° at 0.85 s | To 108° at 1.10 s |
|---|---|---|
| Solves; searches; iterations | 75; 377 (+2 first); 4,228 | 96; 483 (+2 first); 5,329 |
| Accepted shapes audited; passed | 195; 195 | 253; 253 |
| Balanced: number; largest CPU force | 74; 9.921 mN (card the same) | 128; 9.851 mN |
| Energy stops: number; largest CPU force | 121; 0.8552 N | 125; 0.8411 N |
| Largest CPU-against-card difference | 4.5 × 10⁻¹⁴ N | 1.6 × 10⁻¹³ N |
| Audit's CPU time; whole sample | 7.32 s; 767.3 s (load 4.9 → 3.7) | 9.58 s; 951.0 s (load 3.7 → 5.4) |
| Bodies' moment at the end | 5.615 N·m | 2.403 N·m |

- Every search that did not end in an accepted shape failed at its start and was halved and retried (184 and 232 searches). None of these is an accepted shape, so none was audited.
- The differences are larger than on the 12 steps (10⁻¹³ against 10⁻¹⁵ N), as the forces are larger. They remain at the rounding of the sums.
- **(judgement)** The card's accepted shapes are the CPU's accepted shapes throughout the setup, the first steps and this stretch, as far as the force test can tell. The card's curl differs from the CPU's (GPU7: up to 0.44°) because its searches take another path between accepted shapes, which no audit at the accepted shapes can see. The shapes it accepts are not wrongly accepted.

## 3. K3: exact clipped fills

### 3.1 The method

`biomech::tissue::exact_fill::grid_moments` computes each cube's exact volume inside a closed, outward surface, and its first moment.

- Take a column of cubes along x over a square Q of the y–z plane. Let P(X) be the volume inside the surface, over Q, with x < X.
- The field F = (x − X, 0, 0) has divergence one, vanishes on the plane x = X, and is tangent to the column's walls. So P(X) is the flux of F through the part of the surface over Q with x < X.
- Each triangle is clipped against the column's walls and the plane (Sutherland–Hodgman against axis planes), and n_x dA over each piece is its signed area projected on the y–z plane.
- A cube's volume is P(x_{i+1}) − P(x_i). Pieces wholly below a cube add −h ∫ n_x through a running sum.
- The first moments use F = (½(x² − X²), 0, 0) and ((x − X) y, 0, 0). Each piece is integrated exactly by the edge-midpoint rule, which is exact to degree two.
- No sampling is involved: the result is exact up to rounding for the triangulated surface. This is the divergence-theorem form of Rheon's cut-cell clipping (XR1 §2.1c), with moments as in `muller-kummer-oberlack-2013`.

**Checks.**

- *Unit tests:*
  - an axis-aligned box gives each cube the product of its overlaps to 10⁻¹⁵, with the box's centroid;
  - a box tilted about three axes sums to its volume to 10⁻¹⁴, every fill lies in [0, 1], and the whole centroid is the box's centre to 10⁻¹².
- *On the arm:*
  - each body's exact total equals `TriangleMesh::signed_volume` (a different computation) to better than 10⁻⁹ relative (asserted);
  - the 9³-sampled fills lie 8 to 9 times closer to the exact than the 3³ (below), which they should if the clipping is right and the sampling converges.

The census is `crates/biomech_arm/tests/exact_fills.rs`, `measure_exact_fills` (ignored, 6 s). It lays each of the ten bodies on its lattice as `MuscleBody::build` does: `Lattice::from_surface` at the body's spacing, 8 mm, and 3 mm for ECRB's own cubes. The cube counts, 4,641 in all, 681 below 0.02 and 113 below 10⁻⁴, are T26's (§7.1), so the lattices are the model's.

### 3.2 Volumes by body (measured)

| Body | Cubes | Sampled (cm³) | Exact (cm³) | Sampled − exact | Below 10⁻⁴ sampled, exact | Below 0.02 sampled, exact | Over 0.02 → under | Under → over |
|---|---|---|---|---|---|---|---|---|
| biceps_long | 378 | 71.731 | 70.886 | +1.19 % | 12, 16 | 73, 79 | 6 | 0 |
| biceps_short | 297 | 55.622 | 54.957 | +1.21 % | 4, 7 | 53, 55 | 3 | 1 |
| brachialis | 587 | 128.674 | 128.085 | +0.46 % | 22, 26 | 91, 92 | 2 | 1 |
| brachioradialis | 336 | 56.909 | 56.173 | +1.31 % | 10, 13 | 66, 74 | 8 | 0 |
| pronator_teres | 180 | 24.384 | 23.964 | +1.75 % | 10, 10 | 51, 52 | 1 | 0 |
| ECRL | 236 | 33.601 | 32.911 | **+2.10 %** | 7, 9 | 55, 64 | 9 | 0 |
| triceps_long | 538 | 133.832 | 133.245 | +0.44 % | 16, 18 | 75, 79 | 4 | 0 |
| triceps_lateral | 515 | 130.411 | 129.893 | +0.40 % | 8, 8 | 55, 56 | 1 | 0 |
| triceps_medial | 318 | 64.678 | 64.146 | +0.83 % | 6, 7 | 43, 46 | 3 | 0 |
| ECRB (3 mm) | 1,256 | 18.245 | 18.199 | +0.26 % | 18, 20 | 119, 125 | 6 | 0 |
| **All** | **4,641** | **718.09** | **712.46** | **+0.79 %** | **113, 134** | **681, 722** | **43** | **2** |

- The exact totals equal each surface's signed volume, to the printed digits.
- **Why the samples are high (judgement):**
  - Each boundary sample counts the part of its small cube on the inner side of the plane through the closest surface point. For a convex surface that plane lies outside the surface, so the count is too high, at second order in h/R.
  - The atlas's muscles are mostly convex, and thin ones have the smallest R. That is why ECRL, pronator teres and brachioradialis are highest, and the thick triceps and brachialis lowest.
  - ECRB, on 3 mm cubes, is lowest.
- **T26's figures do not reproduce.** T26 §7.1 gives the bodies as 1,045.8 cm³, with 5.11 cm³ added by the floor. Here they are 718.1 cm³ and 4.24 cm³ (exact: 712.5 and 4.60 cm³), on the same cubes.
  - **(judgement)** 1,045.8 is what ECRB's fills give when multiplied by an 8 mm cube's volume instead of its 3 mm one: 700 + 346 cm³. T26's counts are unaffected.

### 3.3 Per cube (measured)

| Sampled − exact fill | Mean | 1 % | Median | 99 % | Largest |
|---|---|---|---|---|---|
| 3³ samples (the model) | +2.7 × 10⁻³ | −3.1 × 10⁻³ | +1.0 × 10⁻³ | +2.5 × 10⁻² | +0.101 |
| 9³ samples (check) | +3.1 × 10⁻⁴ | −3.5 × 10⁻⁴ | +1.4 × 10⁻⁴ | +2.7 × 10⁻³ | +0.018 |

By exact fill band, the mean difference is:

- +1.5 × 10⁻³ below 0.02 (720 cubes);
- +4.2 × 10⁻³ from 0.02 to 0.1 (641);
- +4.6 × 10⁻³ from 0.1 to 0.5 (1,364);
- +1.9 × 10⁻³ from 0.5 to 1 (1,385);
- −9 × 10⁻⁸ for whole cubes (529; grazed by the surface).

**Crossing the 0.02 floor.**

- *Down:* 43 cubes sampled at 0.0202–0.111 are exactly 0.0039–0.0199, so the floor would weight them. By body: ECRL 9, brachioradialis 8, biceps long 6, ECRB 6, triceps long 4, biceps short 3, triceps medial 3, brachialis 2, pronator teres 1, triceps lateral 1.
- *Up:* 2 cubes, biceps short (0.0193 → 0.0219) and brachialis (0.0198 → 0.0201).
- **The floor's added weight rises from 4.24 to 4.60 cm³** (0.59 % → 0.65 % of the tissue).

**The 113 cubes the samples put below 10⁻⁴.**

- These are mostly `UNRESOLVED_FILL` cubes, kept because a surface vertex lies in them. Exactly:
  - 27 are empty (≤ 10⁻¹²);
  - 85 lie between 10⁻¹² and 10⁻⁴;
  - 1 lies at 1.09 × 10⁻⁴.
- Their median is 2.5 × 10⁻⁶. None reaches the floor, so the floor weights them all at 0.02 either way.
- **(judgement)** The 27 empty ones hold a vertex on a cube face or at the lattice's origin, which is the surface's lowest corner. They are artefacts of embedding, not tissue, as XR1 suspected.
- One grid cube outside the lattices holds tissue (below 10⁻¹² mm³).

**The Gauss-point shares.** Each cube's eight shares come from its eighths' fills, measured exactly on the grid of half the spacing.

| | Median | 90 % | 99 % | Largest |
|---|---|---|---|---|
| Largest share change per cube, all cubes | 0.009 | 0.099 | 1.01 | 7.8 |
| Same, cut cubes exactly at or above 0.02 | 0.012 | 0.084 | 0.37 | 1.22 |
| Centroid the sampled shares imply − exact centroid, those cubes (in spacings) | 0.059 | 0.197 | 0.244 | 0.262 |
| Same with the exact eighths' shares | 0.057 | 0.196 | 0.243 | 0.262 |

- The large share changes are in nearly empty cubes, where the 0.02 floor on an eighth's share decides most of the answer.
- In the cubes that matter, sampling moves a share by about 1 % at the median.
- **The eighths limit the centroid more than the sampling does.** Shares taken from the exact eighths miss each cut cube's exact centroid by 0.057 h at the median and 0.26 h at most, almost exactly what the sampled shares miss.
- So moment-fitted shares (`muller-kummer-oberlack-2013`) would move the Gauss points' weights by more than exact eighths would. **(judgement)** That is a change of quadrature, not of measurement. It should be judged as one, with the ghost penalty.

### 3.4 Proposal (not adopted; for the lead and the owner)

- **The change:** replace the sampled fills (`Lattice::from_surface`'s 3³ samples with the tangent-plane correction) by the exact clipped fills, and the 2³-sampled eighths in `Lattice::material_shares` by the exact eighths. Keep the 0.02 floor as it is.
- **The evidence:**
  - Every body's tissue volume is 0.26–2.10 % too large today, 0.79 % in all, with the thin muscles worst.
  - The exact fills remove that bias. They also remove the 27 empty "vertex" cubes' guesswork and the sampled fills' scatter of up to 0.10 in a cube.
  - **(judgement)** A muscle's volume enters its force through its cross-section. A 2 % excess in ECRL is the same size as effects the curl's comparisons resolve.
- **The cost:** small. The whole census, which also lays every body again at 9³ samples, took 6.3 s; the clipping needs no new dependency.
- **What would change:**
  - 41 more cubes would be weighted by the floor, and the floor would add 0.36 cm³ more;
  - the curl's path would change, the bodies being lighter and weaker by their volume excess.
  - So adoption needs the confirming 12-step pair on each back end (XR1's condition), and then a re-recording in a tissue round.
- **Not proposed:** first-moment fitting (section 3.3). Neither the exact nor the sampled eighths capture the centroid to better than about 0.06 h. That is a quadrature question for the ghost-penalty lane.

## 4. Checks before handing back

All on 14 December 2026, 45 W, with T28 running on the same machine; cargo `-j 2`, `nice -n 10`, every build under `/tmp/kenoma-build.lock`.

- **Clippy, no features** (`--workspace --all-targets -D warnings`): clean, after two lint fixes in this lane's own files (`exact_fill.rs`'s negated comparison; the census's indexing allowance).
- **Clippy with `cuda`** (`-p biomech -p biomech_cuda -p biomech_arm -p kenoma_desktop`, `biomech/cuda,biomech/parallel,kenoma_desktop/cuda`, `--all-targets -D warnings`): clean. The dead-code warnings in `system_device.rs` seen in some plain builds (`SPREAD_BANDS`, `SpreadOrder`'s `counts` and `order`, `parts`) are not this lane's and did not fail clippy.
- **CUDA tests** (measure profile, `biomech/cuda,biomech/parallel`): `biomech` library 365 passed (4 ignored), `tissue_cuda_bricks` 7, `tissue_cuda_contact` 2, `tissue_cuda_outside` 1, `tissue_cuda_transfers` 2, `cholesky` 6, `biomech_cuda` library 4 (1 ignored: the sanitizer control). **0 failed.**
- **Workspace tests** (measure profile, no `cuda`, `--no-fail-fast`): **1,624 passed, 82 failed, 163 ignored**.
  - T27's base had 1,622 / 82 / 162; the extra passes and the extra ignored test are this lane's.
  - The 82 failures are in 26 test binaries, all among the base's known failures (`tissue_belly`, `biomech_arm`'s library and its atlas, carpus, elbow, shoulder, hand, grasp and nerve tests, three `biomech_labs` tests). None is in a file this lane changed; the audit's and the exact fills' unit tests pass.
  - **Not compared name by name:** the base's list (`target/t27/ws-off.log.failed`) went with T27's worktree. This run's names: `target/v1/ws.failed`.
- **`arm_builder --check`:** passed. (`--volume --check` not run: no volume output changed.)
- **`python3 tools/book/sources.py check`:** 2,733 sources ok, after merging the base at `37e2e378`.
- **`./book/build.sh`** under the lock, before and after the merge: the base's three warnings (mdbook-katex's version, `<run>` in `appendix/sources.md`, the search index's size).
- **`node tools/labcheck/labcheck.mjs`:** 113 laboratories, 0 failed (before the merge; the merge brought no laboratory).
- **Merge:** `feature/accurate-arm-baseline` at `37e2e378` (R55, documents and data only), without conflict.

## 5. Files

- `crates/biomech/src/tissue/audit.rs` (new): the audit.
- `crates/biomech/src/tissue/newton.rs`: its two hooks.
- `crates/biomech/src/tissue/system.rs`: `evaluate_on_cpu`, `evaluated_on_device`.
- `crates/biomech/src/tissue/exact_fill.rs` (new): the clipping, with unit tests.
- `crates/biomech_cuda/src/gpu/kernels.rs`: `KENOMA_CUDA_LINEINFO`, the program's sources, the unit tests and the sanitizer control.
- `crates/biomech_arm/tests/exact_fills.rs` (new): the census. **This is a new file in `biomech_arm`**, outside the brief's list; it builds the bodies' lattices exactly as the model does and touches no T28 file.
- `tools/research/v1/`: `sanitize.sh`, `requirements-sanitizer-13.2.txt`, `audit.sh`, `audit_table.py`.
- `book/src/solving/back-ends.md`: "Checking the card's work" and a summary line.

## 6. Sources

No new registry entries. Cited: `nvidia-compute-sanitizer-2026` (K1), `muller-kummer-oberlack-2013` (moments), `de-prenter-2017` and `badia2018-aggregated-unfitted` (by way of T26 and XR1), all in `reference/sources/`. The sanitizer's wheel, `nvidia-cuda-sanitizer-api` 13.2.87 from PyPI, is a tool (NVIDIA's CUDA EULA). It is installed outside git and pinned by its SHA-256.
