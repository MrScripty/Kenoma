# GPU3: the matrix kept on the GPU, the fibre laws there, condition numbers, mixed precision

Lane GPU3, 2026-12-01, on branch `worktree-agent-a8906791da986bb6d` from `feature/accurate-arm-baseline` at `b630cd0a` (GPU2 merged). The owner's request: a CUDA solver with the CPU's results or better, an order of magnitude faster, API-compatible, selectable in the GUI and optimised for Blackwell; and (2026-12-01) "there may be cpu bottlenecks, i suggest improving on the cuda solver and making efficiency improvements such as reducing the needed memory transfer during a solve. We can take advantage of cuda to avoid cpu limitations". On precision the lead's ruling: the residual and force accumulation stay in 64 bits, the tangent and factorisation may be 32-bit, 16-bit formats are not usable, and the conditioning is measured first.

**Labels.** *Measured* numbers come from this lane's runs (logs, dumps and recordings in the worktree's `target/gpu3/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit (unchanged through the lane); NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), driver 595.84, CUDA 13.2 libraries in `.tools/cuda-13.2`. Every tissue run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build or run at a time. The machine was shared with other lanes and another repository's builds (load average 8–25 on 24 threads); wall times are given with that caveat, and costs are compared by counts and per-phase times.

## Summary

- **Built (task 1, the device-resident solve):** with `KENOMA_SOLVER=cuda` the reduced stiffness stays on the GPU after its assembly (`biomech_cuda::DeviceBlocks`; `BlockMatrix` holds it and copies it back only if the host reads its values). The factorisation and the Levenberg–Marquardt shift base gather the lower triangle on the device through a map made once per covering pattern; only the blocks outside the fixed pattern (contact between bodies, computed on the host) are copied up. The host's contact blocks that fall inside the reduced pattern touch up only the blocks they reach, in the host's order of addition. The search's own uses of the matrix (its product with a vector for the near-balance record and Newton–CG, its largest diagonal entry, the shifts of its diagonal) run on the device. **The matrix is GPU2's bit for bit:** the curl's setup and 12 steps write GPU2's 28 state files byte for byte.
- **Also moved to the device (task 2, in part):** the bricks' forces are summed into each node's on the device (bit for bit the host's sums), and the arm's fibre laws (the bellies' fibres, held still and over a time step with the force–velocity law, and the tendons') are evaluated there at every Gauss point, their arithmetic repeated in the Rust's order (one evaluation within 7 × 10⁻¹⁶ of the CPU's largest force). **Not moved:** the contact terms.
- **Bytes per Newton iteration** (setup and 12 steps, `transfer_bytes`): **back to the host 21.1 → 6.6 MB** (−69 %; 9.2 MB with the matrix kept on the device alone, 6.8 MB with the forces summed there); **to the device 20.8 → 18.9 MB** (−9 %). What still crosses is what the host still computes: the contact terms' blocks (about 9 MB up), and the Gauss points' volume ratios and fibre stretches and the Prony bricks' results for the volume laws and Prony fibre branches on the host.
- **Speed on the default curl:** 4,195 s on the GPU against 6,851 s on the CPU (1.6×), **208 against 385 ms an iteration (1.85×)**; GPU2's GPU curl took 212 ms an iteration. On the setup and 12 steps the time per iteration hardly moved (150 → 151, 181 → 179, 220 → 216 ms on the three phases of the 12-step run with the matrix kept on the device; the host's share fell 112 → 88 s with the forces and fibre laws moved, within the machine's load changes); the copies were a few milliseconds of 150–220. Against the CPU on the same run: **2.5× the wall time (297 against 734 s), 2.1–3.0× per iteration. The 10× asked is not reached**, and this lane's measurements say why (section 6): 36 % of the GPU run's time is the host's physics (contact terms, fibre laws, sums), 25 % the factorisations (cuDSS, 17 ms each), and neither moved.
- **Condition numbers (task 4, measured first):** on 27 of the curl's own matrices (11,844 unknowns) the 2-norm condition is 1.0 × 10⁴ to 2.4 × 10⁹ (median 6.6 × 10⁶), 1.0 × 10⁴ to 5.3 × 10⁶ with the diagonal scaled to one. GPU1's two small "ill-conditioned" bodies: the ringing block is not ill-conditioned (κ 4 × 10³ – 8 × 10⁴; its stall on the GPU is an absolute-force tolerance at the rounding of its forces), the thin strip is (4 × 10⁷ – 2.8 × 10¹⁰).
- **Mixed precision (task 4):** `KENOMA_CUDA_PRECISION=mixed` factorises in 32 bits and refines each solve in 64 bits from the matrix and residual in 64 bits, falling back on a 64-bit factor when ten steps do not settle. Measured on the 12-step run: the 32-bit factorisation is **1.68× faster** (9.6 against 16.1 ms), but a solve takes 5.2 refinement steps on average and 13 % fall back, so the solves are 8.5× slower (10.2 against 1.2 ms); the run took **longer** (578 against 297 s). Off by default; the reference stays 64-bit.
- **Fewer analyses (task 3):** the analysis is reused while the pattern is unchanged, and the covering patterns already keep every block they have seen (none was ever dropped); new ones are needed because contact reaches new nodes (about 40 rows and 450 blocks each time, every 6.5 iterations). A superset anticipating the neighbours of those blocks was tried: no fewer patterns (254 against 245), 30 % more blocks laid out; reverted. **Not done:** a superset from the step's contact candidates.
- **Not done:** the contact terms on the device (the rest of task 2) and task 5 (a full-32-bit preview), section 7.
- **The CPU bug (task 6):** `DirectSolver::matches` now compares the fixed pattern itself, in a separate commit (`9e978b72`) with a regression test. On the setup and 12 steps a detector saw no matrix the old test would have mistaken, and the 28 state files are byte for byte the base's. On both full CPU curls of this lane (the default and the perturbed one) it saw nothing either. **No committed result was affected** on the curl's path; the fix changes nothing where the old test was right, and nothing found here shows where it was wrong.
- **The curl (equivalence):** the default curl on the GPU (final code, fibre laws on the device) **meets the claim** (peak 110.2°, end 0.15° off), its work balance (+0.0001 J) and ledger (residual −0.160 J; CPU −0.137 and −0.407 J), but **fails the kept-pair contact check: 1.23 mm against the 1 mm limit** (both CPU runs pass, 0.78 and 0.40 mm; on GPU1's and GPU2's bases the CPU default itself failed it at 1.30 and 1.04 mm). Against the CPU default it differs by 0.61°, 0.60 N·m, 40 N, 0.037 activation; the CPU's own spread (a 10⁻⁵ change of the shift) is 0.41°, 0.64 N·m, 45 N, 0.047: inside but for the angle (and inside on every measure against the perturbed CPU run). A second GPU curl with the fibre laws on the host (`KENOMA_CUDA_FIBRES=off`: GPU2's arithmetic, bit for bit on the 12-step run) also meets the claim and **fails the same check at 1.23 mm**: four runs on this base, the two CPU runs passing (0.78, 0.40 mm) and the two GPU runs failing (1.23, 1.23 mm), which looks systematic rather than the spread of a margin **(judgement; not resolved in this lane)**.

## 1. What was built

### 1.1 The matrix stays on the device

GPU2's assembly formed the reduced stiffness on the GPU and copied it into the search's `BlockMatrix` (12.6 MB), and every factorisation gathered its lower triangle on the host and copied it to the GPU again (about 9 MB). Now:

| Stage | Where | What moves |
|---|---|---|
| Assembly and reduction | GPU (`Bricks::assemble_resident`) | the reduced blocks stay in a pool buffer of the device; a buffer is reused only when no matrix holds it |
| The host's contact blocks outside the full pattern, spread over the unknowns | host, two passes (`spread_outside_only`, `spread_inside_only`) | the blocks that fall outside the reduced pattern stay on the host, as before; the reduced blocks the others reach (22,000 of 200,000 per assembly) come back, gain their parts in the order the host always added them, and go back (1.6 MB each way) |
| `BlockMatrix` | host | holds the device's blocks (`Resident`); the host's copy is made only when something reads the values there, and a matrix the host changes takes its blocks back first |
| Factorisation, shift base | GPU (`SparseCholesky::factorise_blocks`, `shift_base_blocks`) | the lower triangle gathered on the device through a map made once per covering pattern (4.4 MB); only the blocks outside the fixed pattern copied up (3.9 MB an iteration on the curl) |
| Product with a vector, largest diagonal entry, shifts of the diagonal | GPU (`DeviceBlocks::multiply`, `download_blocks`, `with_identity_added`) | the vector and the result; the diagonal blocks; the shifts |

The two-pass touch-up keeps every sum in its order: a block the contact reaches is `((r + p₁) + p₂) + …`, `r` the reduced block, as GPU2 formed it (and as the CPU's `Reduction` forms it). The device's product with a vector forms each row's sum as `BlockMatrix::multiply` does, block by block from zero. The shifts add `1 · a` and `0 · a` to each diagonal block's entries as `Matrix3::identity() * a` is added on the host. Each of these is checked against the host's own operation on the copied-back matrix (`tests/tissue_cuda_bricks.rs`, `resident_operations`: products, largest diagonal, shifted blocks and the factorisation's solution all equal).

`KENOMA_CUDA_RESIDENT=off` copies the matrix back after each assembly as GPU2 did, for comparisons. The CPU path is unchanged (section 4).

### 1.2 The forces and the fibre laws on the device

- **Forces summed on the device** (`Bricks::respond_summed`, kernel `node_forces`). GPU2 copied each brick's 24 forces and 24 volume derivatives back (49 numbers a brick, 1.3 MB an evaluation) and summed them on the host, corner by corner, into the nodes' forces. Now each node sums its corners' `(force + dilatation · β) · fill` on the device, in the order of the bricks and their corners, from zero: the host's sum, bit for bit (with the fibre laws on the host the 12-step run writes GPU2's 28 state files byte for byte). Only the nodes' forces and each brick's energy come back; each brick's volume derivative only when a stiffness needs the aggregates' vectors.
- **The arm's fibre laws on the device** (`kernels/fibre.cu`; `Bricks::set_fibre_laws`, `fibre_laws`; `FibreLaw::device_law`, default `None`, given by `BellyFibre` and `TendonFibre`). The belly's law: its geometry (pennation, the normalised fibre length and its derivatives), De Groote et al.'s active and passive curves, the active work by the eight-point Gauss rule on panels of 0.05 optimal lengths, and over a time step the force–velocity law with its work integrated over velocity or over the multiplier, as `active_work_over_step` does; the tendon's exponential law. Every operation is written in the Rust's order; Rust's own `asinh` formula is repeated; the device's `exp`, `sinh`, `log1p`, `hypot` may differ from glibc's by an ulp. A system uses them when every one of its bricks' laws has a device form (on the curl's setup and 12 steps, 87 % of the evaluations: the tissue's; the rest are systems with other laws), and the fibre laws' values then never cross: no 0.65 MB up an evaluation, and no host time for 27,000 points. `KENOMA_CUDA_FIBRES=off` keeps them on the host.

### 1.3 Supporting changes

- `BlockMatrix::add_identity_to_nodes` (new): adds the identity times a value to each listed node's diagonal block, in turn; `add_to_diagonal` and `newton`'s `add_shift` use it. On the CPU it is the same additions in the same order as before.
- `direct.rs` `dissection` reads the blocks' places, not their values (a resident matrix would otherwise be copied back).
- `Band::slot`, `BlockMatrix::resident`, `keep_on_device`; `biomech_cuda`: `resident.rs` (`DeviceBlocks`, `GatherMap`, `RowPlan`, `touch_up`, `gather`), `kernels/resident.cu` (gather and scatter of values and blocks, the identity shift, the block product, the symmetric product, the rounding to single precision), `Bricks::assemble_resident` and its pool, `SparseCholesky::{gather_map, factorise_blocks, shift_base_blocks}`.
- Counters in the work line: the causes of new covering patterns, the values copied for gathers, the reduced blocks the contact touches, the matrices read back and the products formed on the device, the refinement's steps and fallbacks.
- `KENOMA_CONDITION=n` (`direct/condition.rs`): Lanczos estimates of the condition of every `n`-th matrix the CPU factorises (section 3). Off by default; it never changes a result.

All unsafe code is in kernel launches in `biomech_cuda` (`resident.rs`, `mixed.rs`, `bricks.rs`), each with its `SAFETY:` proof and the module's invariants (every index checked on the host before a launch; a resident buffer written only before it is handed out, and reused only when no matrix holds it, every reader waiting for its reads).

## 2. Bytes and time per iteration

The setup and 12 steps (`solver_cost.rs` `measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`): the base's own binary on the GPU (GPU2's path), then this lane's, one after the other, and the base's on the CPU. The two GPU runs took the same path (the same 28 state files), so their counts are equal and every difference is the back end's.

| | CPU (base) | GPU2 (base) | **GPU3** |
|---|---|---|---|
| Whole run | 733.7 s | 301.0 s | **297.3 s** |
| First balance: time, iterations, each | 169.9 s, 374, 454 ms | 63.4 s, 423, 150 ms | 64.1 s, 423, **151 ms** |
| Turning to 20° | 277.5 s, 578, 480 ms | 109.4 s, 604, 181 ms | 108.1 s, 604, **179 ms** |
| 12 steps | 283.8 s, 620, 458 ms | 125.3 s, 569, 220 ms | 122.7 s, 569, **216 ms** |
| Assembly, each (first / turning / steps) | 169 / 162 / 158 ms | 62 / 67 / 72 ms | 67 / 69 / 73 ms |
| Line-search trial, each | 34 / 35 / 27 ms | 10.5 / 11.9 / 9.4 ms | 10.3 / 11.6 / 8.8 ms |
| Factorisation, each | 68 / 55 / 60 ms | 17.9 / 17.8 / 17.4 ms | 17.8 / 17.7 / 17.3 ms |
| **Copied to the device, per iteration** | | 18.8 / 20.7 / 22.4 MB | **18.0 / 19.7 / 21.7 MB** |
| **Copied back, per iteration** | | 19.3 / 21.2 / 22.4 MB | **8.3 / 9.2 / 9.9 MB** |
| Matrices read back to the host | | every assembly (1,770) | 0 |
| Products with the matrix on the device | | | 1,731 |

With the forces summed and the fibre laws evaluated on the device (section 1.2), measured later in the day at a lower load (5–10), so their wall times are not comparable with the columns above:

| | GPU3, fibre laws on the host (`KENOMA_CUDA_FIBRES=off`) | **GPU3 final** (fibre laws on the device) |
|---|---|---|
| State files against GPU2's | 28 of 28 byte for byte | a different path (the laws' last-ulp differences), as any change of rounding |
| Whole run | 274.3 s | 278.5 s |
| First balance; turning; 12 steps: iterations, each | 423, 136 ms; 604, 161 ms; 569, 206 ms | 372, 136 ms; 695, 169 ms; 566, 191 ms |
| Host's share of the run (laws, sums, terms) | 94.3 s | 87.6 s |
| **Copied to the device, per iteration** (first / turning / steps; whole run) | 18.0 / 19.7 / 21.7; **20.0 MB** | 16.9 / 19.0 / 20.1; **18.9 MB** |
| **Copied back, per iteration** | 6.1 / 6.7 / 7.4; **6.8 MB** | 6.0 / 6.6 / 7.2; **6.6 MB** |

What an iteration still moves (the first balance, measured with the counters, before the forces and fibre laws moved; since then about 1.1 MB less back and 0.65 MB less up an evaluation):

| Copy, per iteration | MB | Why it is still there |
|---|---|---|
| Up: the contact terms' blocks inside the full pattern (66,000 an assembly) | 5.2 | the contact terms are on the host |
| Up: the blocks outside the fixed pattern, for the factorisation's gather | 3.9 | the same |
| Up and back: the reduced blocks the contact reaches (22,000) | 1.7 + 1.6 | the same |
| Up: positions, fibre laws' values, volume coefficients, Prony fibre values; patterns' maps and analyses | about 7.2 | the fibre laws are on the host |
| Back: each brick's energy, forces, volume derivative, the Gauss points' volume ratios and fibre stretches, the Prony bricks' energies and forces | about 6.6 | the sums over the bricks are on the host |

**Reading (judgement).** The matrix's round trip is gone, but it was never the cost: the PCIe bus moves 20 MB in a few milliseconds, and the waits for it were part of the 2–5 ms GPU2 measured. An iteration's 150–220 ms are the host's physics (the work line's "host's share", 107 s of the 297 s run, 36 %), the factorisations (52 s, two an iteration at 17 ms, cuDSS), the device's brick responses (43 s) and the covering patterns (18 s). The owner's point about CPU bottlenecks stands: on a contended CPU the host's share is what grows.

## 3. Condition numbers

Lanczos estimates (60 steps each with full reorthogonalisation, for `λ_max` on `K` and `1/λ_min` on `K⁻¹` with the factor just made; both from inside the spectrum, so `κ` is a lower bound, close for extreme eigenvalues that stand apart). Every 60th matrix the CPU factorised on the setup and 12 steps (`KENOMA_CONDITION=60`), and every matrix of GPU1's two small bodies.

| Matrices | n | κ₂ (min / median / max) | κ₂ of `D^-½ K D^-½` | λ_min (N/m) |
|---|---|---|---|---|
| The curl's tissue, 27 matrices (mostly shifted by the search's `lm`) | 11,844 | 1.0 × 10⁴ / 6.6 × 10⁶ / 2.4 × 10⁹ | 9.7 × 10³ / 1.5 × 10⁵ / 5.3 × 10⁶ | 2.1 × 10⁻² to 6.2 × 10³ (λ_max 1.9–3.1 × 10⁷) |
| Two small bodies of the curl's setup | 765, 299 | 2.2 × 10⁴, 2.1 × 10⁴ | 6.0 × 10³, 2.4 × 10² | |
| GPU1's ringing block (`tissue_dynamics::a_released_block_rings…`), 2,907 matrices | 300 | 4.0 × 10³ – 7.6 × 10⁴ | 2.2 × 10³ – 6.2 × 10³ | |
| GPU1's thin strip (`tissue_thin_bodies::a_strip_thinner…`), 39 matrices | 132–9,525 | 4.0 × 10⁷ – 2.8 × 10¹⁰ | 1.3 × 10⁸ – 2.9 × 10⁹ | |

**Reading.** With single precision's unit roundoff `u₃₂ = 6 × 10⁻⁸`, refinement with a 32-bit factor and 64-bit residuals is guaranteed to converge up to κ ≈ 10⁸ (`carson-higham-2018`, Table 9.1). Half the curl's matrices have `κ u₃₂` above 0.4 and the worst far above one; scaled, the worst is 0.3. So single precision can serve, slowly, with a 64-bit fallback for the worst; a 16-bit format (`u` = 10⁻³ or 4 × 10⁻³) cannot, as ruled. GPU1's ringing block is not ill-conditioned: its search must reach 2 × 10⁻¹¹ N with forces whose rounding is of that order, an absolute tolerance, not a condition number. The thin strip is (κ up to 2.8 × 10¹⁰), and mixed precision would fall back on it every time.

## 4. Equivalence

### 4.1 One evaluation and the device's operations

`tests/tissue_cuda_bricks.rs`: GPU2's four comparisons pass unchanged with the matrix kept on the device (it is read back through the same `blocks()`). New, `resident_operations` in each: the product with a vector, the largest diagonal entry, the diagonal shifted (`add_to_diagonal` and four `add_identity_to_nodes` additions) and the shifted matrix's product, against the host's same operations on the copied-back matrix: equal; and the factorisation of the resident matrix (gathered on the device) against the factorisation of its host copy (gathered on the host): the same solution. `biomech_cuda/tests/cholesky.rs`: the mixed precision's solve against the 64-bit one (section 5).

The device's fibre laws: `the_gpu_evaluates_the_belly_and_tendon_laws_as_the_cpu_does` (new): a bar of belly fibres and tendon fibres, held still, over a 5 ms step, and over the step with the Prony laws: energy equal, forces within 6.9 × 10⁻¹⁶ (8.3 × 10⁻¹⁶ with the Prony laws) and the stiffness within 3.6 × 10⁻¹⁶ (4.4 × 10⁻¹⁶) of the largest, against 1.7 × 10⁻¹⁷ and 9.4 × 10⁻¹⁷ for the same bar with its laws on the host; asserted below GPU2's bound, 10⁻¹¹.

### 4.2 The setup and 12 steps

- **GPU3 against GPU2, byte for byte:** with the matrix resident, and with the forces summed on the device (the fibre laws on the host, `KENOMA_CUDA_FIBRES=off`), the 28 state files are GPU2's byte for byte: the same matrices, gathers, factors, forces and steps. With the fibre laws on the device the path differs from the first steps on, as GPU2's did from the CPU's: the laws' values differ in their last digit.
- **The CPU path unchanged:** the setup and 12 steps on the CPU, the base's binary against this lane's (with the matches fix and a detector of the old test's mistakes): 28 of 28 files byte for byte; the detector saw nothing.

### 4.3 The default curl

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`, recordings to `target/gpu3/curl-*.kenrun`, one run at a time at 45 W: the CPU default and the CPU with the shift changed by 10⁻⁵ (`lm=100.001`, the CPU's own spread, as GPU1 and GPU2 measured it) with this lane's binary before the forces and fibre laws moved (the CPU path is the same in every binary of the lane), then the GPU with the final binary. The committed recording is stale on this base (GPU1, section 2.3), so the CPU runs are the reference.

| | CPU (reference) | CPU, `lm=100.001` | **GPU (final)** |
|---|---|---|---|
| Claim (motion) | MET: peak 110.3°, end 0.21° off 110° | MET: peak 110.2°, end 0.14° off | MET: peak 110.2°, end 0.15° off |
| Stray: lead-in; from the move's start | 1.49°; 1.97° | 1.49°; 1.57° | 1.50°; 1.50° |
| Contact (limit 1 mm each): into bone; between kept pairs; surfaces' overlap | 0.40; 0.78; 0.72 mm — passes | 0.40; 0.40; 0.39 mm — passes | 0.39; **1.23**; 1.10 mm — **the test fails** (triceps_long into triceps_lateral at 1.00 s) |
| Work: tissue on the skeleton; line muscles; joint damping; skeleton gained (unaccounted) | 10.462; 0.667; 0.697; 10.432 J (+0.0001) | 10.471; 0.650; 0.698; 10.423 J (+0.0001) | 10.442; 0.679; 0.696; 10.425 J (+0.0001) |
| Fibres delivered; passive and contact gained; fibres − (work + stored) | 14.137; 2.663; +1.012 J | 13.772; 2.271; +1.031 J | 14.051; 2.518; +1.091 J |
| Energy ledger: muscles in; bones (bound); elastic change; numerical loss; **residual** | +14.103; −10.428; +2.386; +1.704; **−0.137 J** | +13.738; −10.344; +1.967; +1.654; **−0.407 J** | +14.016; −10.272; +2.327; +2.800; **−0.160 J** |
| Detector of the old `matches` test | 0 | 0 | (GPU path) |

Largest over the frames (`tools/research/gpu1/compare_curls.py`):

| | angle | joint moment | pull | activation | surface | end of the hold (mean from 1.5 s): angle; moment |
|---|---|---|---|---|---|---|
| **GPU against the CPU default** | 0.610° | 0.604 N·m | 40.3 N | 0.037 | 24.5 mm | +0.057°; −0.025 N·m |
| GPU against the CPU's `lm=100.001` run | 0.261° | 0.610 N·m | 33.7 N | 0.040 | 27.8 mm | +0.014°; −0.023 N·m |
| **The CPU's own spread** (`lm=100.001` against the default) | **0.405°** | **0.643 N·m** | **45.2 N** | **0.047** | **26.7 mm** | **+0.043°; −0.001 N·m** |

The second GPU curl (fibre laws on the host; whole run 5,028 s, the curl's steps 4,858 s, 18,118 iterations, 268 ms each, at load 9–13): claim MET (end 0.14° off), work +0.0000 J unaccounted, ledger residual −0.121 J, contact 0.40 / **1.23** / 0.86 mm (the check fails, triceps_long into triceps_lateral). Against the CPU default 0.58°, 0.97 N·m, 33.6 N, 0.051, 20.8 mm (end of the hold +0.014°, −0.080 N·m); against the perturbed CPU run 0.62°, 0.75 N·m, 59.7 N, 0.082, 25.2 mm; against the first GPU run 0.65°, 0.77 N·m, 53.4 N, 0.065, 28.5 mm.

**Reading (judgement).** The GPU run is as far from the CPU default as the CPU's own perturbed run is in moment, pull, activation and surface, and further in angle (0.61° against 0.41°, at 1.5 s); against the perturbed CPU run it is inside on every measure but the surface (27.8 against 26.7 mm). With two CPU runs this is the scale of the spread, not a calibrated band (P20's item 1 still stands). The claim, the work balance and the ledger hold. The kept-pair contact check fails at 1.23 mm, in both GPU runs, with the fibre laws on the device and on the host; it does not come from this lane's fibre laws. That check has sat at its margin on every base the GPU lanes measured (the CPU default failed it on GPU1's base at 1.30 mm and on GPU2's at 1.04 mm; GPU2's GPU run passed at 0.53 mm), but here both CPU runs pass and both GPU runs fail by the same amount at the same pair, so it may be systematic in the GPU path (GPU2's back end, which the host-law run repeats bit for bit) rather than a margin. It is reported as a failure; finding its cause (the triceps_long–triceps_lateral pair on the GPU path: the terms' groups, the dropped zero blocks, the positive stiffness's Jacobi clamp are the differences from the CPU) is the next step before the GPU curl can be called equivalent.

## 5. Mixed precision

`KENOMA_CUDA_PRECISION=mixed` (or `backend::select_precision(GpuPrecision::Mixed)`; patterns analysed afterwards): the stiffness, the residuals and the forces stay in 64 bits; the factor is computed in 32 bits from the 64-bit matrix rounded on the device; each solve is refined, `x ← x + F⁻¹(b − K x)`, the residual from the 64-bit matrix on the device (the pattern's symmetric product, each row summed in a fixed order), until a correction is at most 10⁻¹² of the solution, up to ten steps; then the same matrix is factorised in 64 bits (the pattern analysed once more, in the same order) and solved with that. Whether the matrix is positive definite is decided by the 32-bit factor.

Tests: `biomech_cuda/tests/cholesky.rs` `a_single_factor_refined_in_double_solves_as_the_double_one`: a free-ended chain of 400 unknowns with shifts 0.05 (2 steps), 10⁻⁶ (κ ≈ 4 × 10⁶: 9 steps) and 10⁻⁸ (κ ≈ 4 × 10⁸: falls back), each solution within 10⁻⁹ of the 64-bit one and its residual within ten times the 64-bit one's.

Measured on the setup and 12 steps (`KENOMA_CUDA_PRECISION=mixed`, one run after the 64-bit one, same binary):

| | 64-bit factor | mixed |
|---|---|---|
| Factorisations on the device | 3,219 in 51.7 s, **16.1 ms** each | 3,070 in 29.4 s, **9.6 ms** each (1.68×) |
| Solves | 1,685 in 2.0 s, 1.2 ms | 1,709 in 17.4 s, **10.2 ms** |
| Refinement | | 1,510 solves, 7,850 steps (5.2 a solve); 199 fell back on a 64-bit factor (13 %); none of those not positive definite |
| Analyses | 428 in 12.6 s | 499 in 15.1 s (the fallbacks' 64-bit patterns) |
| First balance; turning; 12 steps | 64.1 s (423 it.); 108.1 s (604); 122.7 s (569) | 128.4 s (544); 119.9 s (386); 327.5 s (516) |
| Whole run | 297.3 s | **578.0 s** |

**Reading.** The 32-bit factorisation is 1.7× faster here, more than GPU1's 1.3× on saved matrices, but the refinement costs more than it saves: the curl's matrices sit near the limit of refinement in single precision (section 3), five steps a solve on average and one in eight not settling. Factorisation and solve together take about the same device time per iteration as in 64 bits. The mixed run's wall time per iteration was higher still (235 against 151 ms on the first balance) by about 85 ms an iteration that no counter of the back end attributes; the analyses and shift bases were timed and ruled out, the rest not found **(judgement: not pursued further, as the device's own work already shows no gain)**. The mixed path is a different path to the balances (544 iterations on the first balance against 423), as any change of the steps' rounding is. **The 64-bit factor stays the default.** f32 for the element tangent kernels was not tried: the brick kernels take 2–4 ms of an iteration (GPU2), and the tangent's 64-bit accumulation in the assembly would remain.

## 6. Speed against the 10× goal

On the setup and 12 steps, at 45 W with the CPU contended: **2.5× the CPU's wall time** (297 against 734 s), **3.0×, 2.7× and 2.1× per iteration** on the first balance, the turning and the steps. On the default curl: **4,195 s against the CPU's 6,851 s (1.6×)**, the CPU run at load 9–12 and the GPU's at 6–9; per Newton iteration of the curl's steps, which does not depend on each run's path, **208 against 385 ms (1.85×)**: assembly 71 against 130 ms, line-search trial 7.1 against 16.4 ms, factorisation 18.5 against 42 ms. GPU2's curl took 212 ms an iteration (its CPU run 440 ms, under a heavier load): the GPU's time per iteration is where GPU2 left it, and the ratio to the CPU is lower here only because the CPU ran on a quieter machine. The second GPU curl (fibre laws on the host) took 268 ms an iteration at load 9–13: wall times on this machine move by a quarter with its load, more than anything this lane changed. **The 10× asked is not reached, and this lane did not move the GPU's time per iteration.** Where an iteration's 150–220 ms go on the GPU (the 12-step run's counters):

| Phase | Time in the run | Share |
|---|---|---|
| The host's physics: contact terms, fibre laws, volume laws, sums | 107 s | 36 % |
| Factorisations (cuDSS, 64-bit, two an iteration, half failing) | 52 s | 17 % |
| The device's brick and Prony responses | 43 s | 14 % |
| Covering patterns: layouts and analyses | 18 s | 6 % |
| Device assembly, reduction, touch-up; the rest of the search | about 77 s | 26 % |

An order of magnitude, about 45 ms an iteration, would need the contact terms and the fibre laws on the device (task 2) and a factorisation several times faster than cuDSS gives on these matrices, whose condition rules out cheaper precision (section 5) **(judgement from these numbers)**.

## 7. What was not done

- **Task 2's contact terms on the device.** Not attempted. The contact terms (mesh and signed-distance contact with point location and pull-back, surface and layer contact, interfaces) are about 2,000 lines, each to be compared bit-level as the bricks were. Measured stake: the host's share, 88 s of a 279 s run with the fibre laws moved, most of it the contact terms (GPU2: 20–27 ms an assembly), and the 9 MB an iteration of their blocks. **(judgement)** This is the next lane's work, and the only one left that can move the GPU's time much. The fibre laws other than the arm's (`MuscleFibre`, `RateMuscleFibre`, `WeissMakerFibre`, the ligaments' laws) stay on the host; a system with any of them keeps all its laws there.
- **Task 3's superset from the contact candidates.** The step's pair contacts would have to report every block they could make before the search; not built. The covering patterns' causes are now counted (section 1.2).
- **Task 5, the full-32-bit preview.** The brief makes it conditional on tasks 1–4; with task 2 not done and section 5's result it was not started. A full-32-bit residual on matrices of condition 10⁶–10⁹ would also leave forces at about 10⁻³ of their size, too coarse for the 10 mN balance **(judgement)**.

## 8. Tests and checks

Base `b630cd0a`, `measure` profile, `biomech/parallel`, cargo `-j 2`.

- **Workspace, no `cuda` feature:** **1,562 passed, 51 failed, 145 ignored.** The 51 are the base's, the same 23 targets GPU2 listed (`tissue_belly` ×2, `biomech_arm` lib `tissue_fat_pads`, `atlas_arm`, `atlas_forearm`, `atlas_shoulder`, `carpus_round4–6`, `flexor_sharing`, `grasp`, `hand_h2`, `hand_h2_grip`, `joint_round20`, `nerves`, `real_elbow`, `real_elbow_round9`, `real_elbow_round19`, `real_elbow_seating`, `soft_tissue_probe`, `biomech_labs` `arm_catchup`, `arm_part`, `joints`, `kenoma_desktop` `headless::every_lab_renders_as_a_whole_window`): measured comparisons and chapter-number tests on the CPU path, which this lane leaves bit for bit unchanged (`tissue_belly`'s two failures are the spindle's pull against the line muscle, unchanged by `BellyFibre::device_law`). GPU2 counted 1,558 / 51 / 144 on its base; the difference is this lane's new tests (`an_analysis_matches_only_its_own_fixed_pattern`, the condition estimate's test, and the mixed-precision cholesky test, which skips without a GPU) and the merges since.
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`:** **1,569 passed, the same 51 failed, 145 ignored**; the seven more passes are the GPU tests that build only with the feature (`tests/tissue_cuda_bricks.rs` ×5, with the new belly-and-tendon comparison and the resident operations, and `direct/gpu.rs`'s two unit tests); `biomech_cuda/tests/cholesky.rs` (6) runs on the GPU in this build. Run before the clippy changes; those (a checked counting sort in place of indexing, in the same order) were checked by re-running the GPU tests and the setup and 12 steps: GPU2's 28 state files on the GPU, the base's 28 on the CPU, byte for byte.
- **After merging the feature branch again** (`eed7e9e2`: tissue round 22, J27, J28, H2w, ST7 and others): with `cuda` and `KENOMA_SOLVER=cuda` **1,583 passed, 56 failed, 151 ignored**. The five new failures (`tissue_muscles::a_muscle_held_at_both_ends_pulls_keeps_its_volume_and_stays_out_of_bone`, body over line 0.848 against 0.85; `real_elbow_seating`'s J26 and J27 axis comparisons; `hand_h2_grip`'s Mogk 2003 grip and grip posture) fail identically on the CPU (`KENOMA_SOLVER=cpu`, the same binaries; the tissue test to the last digit): the merged base's. The measurements of this report are on `b630cd0a`; the merge changed the arm's model (`tissue.json`, the volume), so its curl numbers are of the earlier base.
- **Forced onto the GPU** (`KENOMA_CUDA_MIN_UNKNOWNS=0`): not run (GPU1's three forced failures stand; the ringing block's is explained in section 3).
- **Mixed precision against the tests:** only the measurement runs of section 5 and the cholesky test; the workspace was not run with `KENOMA_CUDA_PRECISION=mixed` (few of its tests reach the GPU's 4,000-unknown threshold).
- **CPU bit check:** the setup and 12 steps, the base's binary against the final one: 28 of 28 byte for byte; and the same with the detector of the old `matches` test, which saw nothing there or on either CPU curl.
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without the feature, clean; `biomech`, `biomech_cuda`, `biomech_arm` with `biomech/cuda`, `biomech_cuda/cuda`, `biomech/parallel`, clean. `cargo check -p biomech --target wasm32-unknown-unknown`: clean. rustfmt clean on this lane's files.
- `arm_builder --check` passes; `python3 tools/book/sources.py check`: 2,640 sources ok; `./book/build.sh` built (its one warning, an unclosed `<run>` in the generated `appendix/sources.md`, is the base's); `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. No proofs touched.

## Sources

Registered and used: `carson-higham-2018` (the refinement's convergence limit, Table 9.1, read before by round P1), `cudss-1.0`, `cudarc-0.19`, `nvrtc-13.2`, `faer-0.24`; GPU1's and GPU2's reports. No new source.
