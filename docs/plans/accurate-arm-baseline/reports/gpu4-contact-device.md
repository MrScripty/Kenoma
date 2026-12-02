# GPU4: the contact terms on the GPU, and the GPU-only contact failure

Lane GPU4, 2026-12-01, on branch `worktree-agent-ac9eaff77c72be1fa` from `feature/accurate-arm-baseline` at `95611bac` (GPU3 merged). The owner's direction (2026-12-01): "port contact to gpu and cut the itterations"; lane SOLVE1 cuts the iterations (the Newton, direct-solve and line-search code), this lane owns the contact terms and the device side. The brief: first find the cause of GPU3's GPU-only kept-pair contact failure (1.23 mm against the 1 mm limit); then put the contact terms on the device, each matching its CPU form to round-off with bit-level tests; then measure bytes and per-phase times and the curl's equivalence.

**Labels.** *Measured* numbers come from this lane's runs (logs in the worktree's `target/gpu4/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build, test or run at a time (while the second CPU curl ran, it was stopped with `SIGSTOP` for three builds and short runs, about 50 minutes in all, and continued with `SIGCONT`; its wall time is not used). Another repository's builds and lane SOLVE1 shared the machine (load 4–25 on 24 threads); costs are compared by counts and per-phase times, and wall times only between runs made one after the other.

## Summary

- **Task 1, the GPU-only kept-pair failure: a path difference, not a fault (section 1).** The check (1 mm) can only be exceeded where the augmented Lagrangian's pressure updates stall (two updates without progress, or ten), which happens on whichever back end a path meets a point held between two faces of an edge. Over four bases the CPU failed it in 2 of 7 runs (1.30, 1.04 mm) and the GPU in 2 of 7 (GPU3's two 1.23 mm runs). **GPU3's failing arithmetic (GPU2's, on GPU3's base) passes at 0.91 mm when the shift is changed by 10⁻⁵**; on this base all four runs pass (CPU 0.40 and 0.51 mm, GPU3's back end 0.40 mm, GPU4 0.69 mm). None of the named candidates is a fault: the planes, pressures and depths are taken by the host on the same schedule whichever back end solves, and the device's matrix and contact terms equal the CPU's. The check was not loosened or changed.
- **Task 2, built:** the bones' contact (the smooth signed distance with the augmented pressures), the muscles kept apart against held planes, and the filler's tethers (the arm's interface ties) run on the GPU with `KENOMA_SOLVER=cuda`. The device finds each point's and plane's gap, pressure and energy (51,600 points, 9,300 planes and about 900 tethered points an evaluation); a byte per item says which press; the host plans the pressing few hundred; the device sums every force and block over them in the term's order. **Bit for bit against each term's CPU form** for the bones and the planes (energy, every force, every block, exact and positive curvature), **within 1.6 × 10⁻¹⁶ of the largest** for the tethers (the device's `tanh`, `exp`, `log1p`), and over tied nodes to rounding (`tests/tissue_cuda_contact.rs`). `KENOMA_CUDA_CONTACT=off` keeps GPU3's path bit for bit; the CPU path is byte for byte unchanged.
- **Task 3, measured** (the curl's setup and 12 steps, against GPU3's back end one after the other): an assembly **40–54 against 70–83 ms**, an iteration **148–209 against 174–272 ms (11–23 % less)**, the host's share 35–62 against 54–77 ms an iteration. **The copies did not shrink:** up 18.9 against 19.7 MB an iteration, **back 14.6 against 8.7 MB**, because the blocks between bodies (86–96 thousand an assembly) are still copied back to the host's extra blocks and up again for the factorisation; keeping them on the device is the next step, in files lane SOLVE1 holds now (section 6).
- **The default curl** (GPU4, base `95611bac`): claim MET, every contact check passes (0.39 / 0.69 / 0.69 mm), work +0.0001 J unaccounted, ledger residual −0.61 J (CPU −1.25 and −0.68 J). Against the CPU default 0.27°, 0.43 N·m, 30.6 N, 0.035 activation, 17.8 mm; the CPU's own spread 0.44°, 0.50 N·m, 30.3 N, 0.047, 12.4 mm: inside but for the surface and the end of the hold's angle (+0.06°). **Speed: 193 ms an iteration against the CPU's 351 (1.8×) and GPU3's back end's 240 (1.24× faster than GPU3)**; whole run 4,087 s against 7,529 s (CPU) and 4,437 s (GPU3's back end), the CPU's at a lighter load. **10× not reached.**

## 1. The GPU-only contact failure (task 1)

**Finding: a path difference, not a fault.** The kept-pair check fails where the pressure updates between balances stall, and they stall on the CPU's paths as on the GPU's. The same GPU arithmetic that failed at 1.23 mm on GPU3's base passes at 0.91 mm when the search's shift is changed by 10⁻⁵, and on this base every run, CPU and GPU, passes.

### 1.1 What the check measures, and when it can exceed 0.4 mm

`tissue_lift.rs` fails the curl when any recorded sample's `deepest_in_muscle` reaches 1 mm: the deepest point of any kept pair inside the other body's triangles (`MeshContact::load`), in the balance found at that sample. Each solve keeps pairs apart by the augmented Lagrangian (`CoupledTissue::solve_augmented_to`, after NIKE3D's sequence, `nike3d-manual-1995` p. 2-8): balance, read how deep the deepest point lies, update each plane's pressure from the gap it was held at, take the planes again, balance again, until the deepest point is within **0.4 mm** (`DEFAULT_PENETRATION_FRACTION` × the 8 mm cube). The loop also stops after 10 updates, or after two updates in a row that bring the deepest point no nearer (`STALLED_UPDATES`, which the code's comment explains: a point held against one face of an edge and then the other goes back and forth). So a sample above 0.4 mm is always a solve whose updates stalled or ran out; whether one stalls, and how deep its point then sits, depends on exactly where the balances land, which any rounding change moves (GPU1's and GPU2's reports, `solving/two-runs.md`).

### 1.2 The candidates the brief named

- **The summation order** differs (GPU2's grouped terms, the device's sums): rounding only, which moves the path but cannot bias a stall one way.
- **Contact-set changes at different moments:** none. The planes are taken, the pressures updated and the deepest point read on the host, between solves, by the same code on the same schedule whichever back end solves (`take_planes`, `freeze`, `gaps`, `held_gaps`); within a search the planes and pressures are fixed. The device's search reaches its balance to the same force tolerance.
- **The contact blocks' upload or assembly on the device:** GPU3 showed its resident matrix equal to GPU2's bit for bit, and GPU2's one evaluation equal to the CPU's to 10⁻¹⁶; this lane's own device contact terms equal the CPU's terms bit for bit (section 2.3). With `KENOMA_CUDA_CONTACT=off` this lane's binary writes GPU3's 28 state files of the setup and 12 steps byte for byte.
- **A path difference within the CPU's spread that crosses the limit:** what the runs show (1.3).

### 1.3 The runs

Deepest kept-pair point over the curl's samples (the check's number; limit 1 mm; 0.40 mm is the update loop's own tolerance, reached by every solve whose updates did not stall):

| Base | CPU default | CPU, shift × (1 + 10⁻⁵) | GPU |
|---|---|---|---|
| GPU1's | **1.30 mm (fails)** | | 0.90 mm |
| GPU2's (`e319e91a`) | **1.04 mm (fails)** | 0.52 mm | 0.53 mm |
| GPU3's (`b630cd0a`) | 0.78 mm | 0.40 mm | **1.23 mm (fails)** with the fibre laws on the device and **1.23 mm** with them on the host (GPU3); **0.91 mm** with the shift × (1 + 10⁻⁵) (this lane; GPU2's and GPU3's host-law arithmetic, the base's own code) |
| this lane's (`95611bac`) | 0.40 mm | 0.51 mm | 0.40 mm (GPU3's back end); 0.69 mm (GPU4, contact on the device) |

Over the four bases the CPU has failed the check twice in seven runs and the GPU twice in seven; on GPU3's base the GPU's own perturbed run passes. Where the excursions above 0.4 mm happened in this lane's runs (each a stalled solve): GPU3's base, GPU with the perturbed shift, 0.87 mm at 0.345 s and 0.91 mm at 0.71 s; this base, GPU4, 0.69 mm at 0.90 s; the CPU's perturbed run 0.51 mm at 0.67 s; the CPU default and GPU3's back end on this base none (0.399 and 0.396 mm at most). **(judgement)** GPU3's two failing runs reached 1.23 mm at the same pair (triceps_long in triceps_lateral, about 1.0 s), which is what made the failure look systematic. Whether that was the same stall met on two nearby paths or a coincidence, the base's own GPU arithmetic passes once its path is moved by 10⁻⁵ of the shift, and the CPU has failed the same check by as much on two other bases: the margin of this check is a property of the update loop's stalls, not of the back end. Nothing was changed for it, and the check was not touched. Whether the stalls themselves should be fixed (more updates, or a different treatment of a point held between two faces) is a question for the contact method, not the GPU (section 6).

## 2. The contact terms on the device (task 2)

### 2.1 Which terms, and what they cost on the host

A profile of the host's terms (`KENOMA_CUDA_TERM_PROFILE=1`, new: each kind of term timed per evaluation, summed over the threads) on the curl's setup and 12 steps with GPU3's back end, base `95611bac`:

| Term (per system evaluation) | Thread time | Evaluations of it | Its new blocks per assembly |
|---|---|---|---|
| Muscles kept apart (`PairTerm`: mesh contact against held planes, and the filler's tethers) | 19 ms | 83 terms | 149,000 |
| Bones (`Augmented<Smooth<ObstacleContact>>`) | 15 ms | 27 terms | 1,600 |
| Voigt viscosity (in time steps) | 6.7 ms | 1 | 15,000 |
| Interfaces, sheets, ties, weight | 3.5 ms | 13 | 30,000 |

Counted in a temporary build (not committed) over the first balance: an evaluation reads **51,600 surface points against the bones' grids (25,700 inside a grid), of which 63 press**, and **9,300 held planes, of which 200 press** (155,000 node-pair contributions to blocks). The filler's tethers (`SharedInterface` with `InterfaceLaw::Tethered`, soft-tissue round ST1) were half the `PairTerm` time: about 900 points, every one pulling. These three are the "contact terms and interface ties used in the arm" of the brief; all three now run on the device. The arm uses no other contact kind in the curl (no cube or surface contact); the Voigt term, the sheets, the non-tethered interfaces and the ties stay on the host.

### 2.2 How

- **The seam.** `EnergyTerm::device_contact` (new, default `None`; `system.rs`) gives a term's data as `DeviceContact::{Obstacle, Mesh, Tether}`: `Smooth<ObstacleContact>` and `Augmented<Smooth<ObstacleContact>>` (`contact.rs`), `MeshContact` with held planes (`mesh_contact.rs`), `SharedInterface` with the tethered law (`interface.rs`), and `PairTerm` forwarding to them (`coupled.rs`). Only the CUDA back end reads it. The CPU path is untouched: two pieces of the terms' own code were moved into functions so the host can call them for the device's plan, with the same operations in the same order (`MeshContact::slopes`, the hit's node merge; `SharedInterface::anchor_shares`, a tethered point's shares).
- **Stage 1, on the device** (`kernels/contact.cu`: `obstacle_items`, `plane_items`, `tether_items` and their energies' kernels). One thread per item: an obstacle point's position, its place in the bone's frame (`Rᵀ (p − t)`), the quadratic B-spline of the signed distance (`smooth_interpolant`, 27 grid values, value, gradient and second derivative), `R g` and `R H Rᵀ`, the gap, the augmented pressure `max(0, λ − k g)`, the energy part, the force and the block before the corner weights; a plane's gap against its held plane, pressure and energy; a tethered point's offset from its anchor, the saturating shear law (`SaturatingShear::at`: `tanh`, `exp`, `log1p`), its slope and exact block. Each term's energy is then summed by one thread in the term's own order. The grids, the surfaces and the carried meshes are copied once and kept while unchanged (each table compared with the copy last sent); a system's items and pressures when they change.
- **The plan, on the host** (`device_contact.rs`). One byte per obstacle point and plane comes back (which press); every tethered point presses. The host lists the pressing items with their nodes and coefficients, in the system's numbering (for the forces) and over the unknowns (each tied node spread over its masters, for the blocks), the nodes each item reaches, and each block row's columns with their slots in the reduced pattern. A plan of the same pressing items as the last is reused. A few hundred items: the host's work is integer lists, not arithmetic.
- **Stage 2 and 3, on the device.** Each node's force: one thread per node, summing its items in their order (`contact_forces`). Each block over the unknowns: one thread per block, summing its row's items in their order, each item's part found by bisection in its node list (`contact_blocks`); a first version with one thread per row took 33 ms an assembly on rows that reach a hundred items, this one 1 ms. Blocks inside the reduced pattern wait on the device and are added to the resident matrix after the host's parts (`add_slotted_blocks`, in `Bricks::assemble_resident`); blocks outside it (between bodies) are gathered and copied back, and the host adds them to the matrix's extra blocks, where the factorisation's covering patterns are worked out.
- **The order of sums.** Within a term each force and block is summed in the term's own order. Across terms the device's terms form one more group beside the host's groups (GPU2's grouping), so the system's sums differ from the CPU's in order, as GPU2's and GPU3's already did. Over the unknowns a block is the sum of each item's spread block (`(Eᵀ s)(Eᵀ s)ᵀ k A`) where the CPU spreads the summed block (`Eᵀ (Σ s sᵀ k A) E`): equal but for rounding.
- **Switches and counters.** `KENOMA_CUDA_CONTACT=off` keeps the three on the host (GPU3's path, bit for bit: section 5). The work line gains the contact counters (evaluations, items pressing, blocks outside the pattern), the host's share by part (contact stages, the host's terms, sorting, spreading, the contact blocks) and the blocks kernel's time.
- **Unsafe code** is in `biomech_cuda/src/gpu/contact.rs`'s kernel launches only, each with its `SAFETY:` proof against the module's invariants (every index of the tables, items, plan and columns checked on the host before it is copied; buffers allocated with the lengths the kernels index; one stream, waited on before each stage returns).

### 2.3 Equivalence, term by term

`crates/biomech/tests/tissue_cuda_contact.rs` (new; needs the `cuda` feature, says so and passes without a device): two bodies (a 20 × 20 × 10 mm block on 4 mm cubes and a 10 × 10 × 6 mm block on 2.5 mm cubes pressed 1 mm into it), a ball's signed distance (radius 8 mm, 1 mm grid, rotated and moved) 2.5 mm into the first, pressures on some points and planes, nodes shaken by 0.2 mm; each term alone in a system, evaluated by `System::device_contact_parts` (new: the device's contact stages alone) against the term's own `accumulate` on the CPU, with the exact and the positive curvature.

| Term | Energy | Forces at every node | Blocks |
|---|---|---|---|
| Bones (augmented, smooth) | bit for bit | bit for bit | bit for bit (400 blocks) |
| Muscles against held planes | bit for bit | bit for bit | bit for bit (4,320 blocks) |
| Tether | bit for bit in this case | within 1.0 × 10⁻¹⁶ of the largest | within 1.6 × 10⁻¹⁶ of the largest (6,188 blocks) |
| All three, outer nodes of the first body tied (`the_gpu_spreads_the_contact_terms_over_the_unknowns`) | as above | as above | `uᵀ K u` for three shapes whose tied nodes follow their masters, the CPU's full matrix against the device's spread one: within 10⁻¹⁴ relative (asserted 10⁻¹²) |

The tether's bound (asserted 10⁻¹³ of the largest) is that of the device's `tanh`, `exp` and `log1p`, which may differ from glibc's by an ulp, as GPU3's fibre laws. Every other operation repeats the Rust's in its order (nalgebra's 3 × 3 products as sums over columns, its dot product as `(a₀b₀ + a₁b₁) + a₂b₂`, `round` half away from zero), compiled without fused multiply-adds.

## 3. Bytes and time (task 3)

The curl's setup and 12 steps (`solver_cost.rs`, `TISSUE_PATH=near`), this lane's final binary then the base's, one after the other (load 12–14), 45 W. The two GPU runs take different paths (as any change of the sums' order does), so per-iteration figures are the comparison.

| | GPU3's back end (base) | **GPU4** |
|---|---|---|
| Whole run | 411.2 s | 402.4 s |
| First balance: time, iterations, each | 59.4 s, 341, 174 ms | 48.4 s, 327, **148 ms** |
| Turning to 20° | 174.8 s, 790, 221 ms | 189.0 s, 964, **196 ms** |
| 12 steps | 174.3 s, 641, 272 ms | 162.5 s, 777, **209 ms** |
| Assembly, each (first / turning / steps) | 70 / 73 / 83 ms | **40 / 51 / 54 ms** |
| Line-search trial, each | 10.3 / 11.8 / 10.3 ms | 11.5 / 13.1 / 11.4 ms |
| Factorisation, each (device) | 18.4 ms | 18.3 ms |
| Host's share per iteration (first / turning / steps) | 54 / 77 / 75 ms | **35 / 62 / 55 ms** |
| Copied to the device per iteration (first / turning / steps; whole run) | 16.0 / 20.6 / 20.5; 19.7 MB | 16.5 / 19.8 / 18.8; **18.9 MB** |
| Copied back per iteration | 6.5 / 10.1 / 8.1; 8.7 MB | 11.8 / 15.7 / 14.5; **14.6 MB** |
| Host terms' blocks per assembly: outside the pattern / inside | 76–92 / 63–90 thousand | 0 / 35–60 thousand |
| Contact on the device: items pressing per evaluation; blocks outside the pattern per assembly | | 1,100–1,135; 86–96 thousand |

Where the GPU4 run's host time went (the work line's parts, whole run): the contact stages (activity, plan, forces, with the device's work and waits) 41.7 s (4.6 ms an evaluation), the host's remaining terms 39.9 s, spreading the host terms' blocks and adding the contact's outside blocks 9.4 s, the contact blocks 10.8 s (kernel 2.2 s, gathers and copies 3.5 s, the host's list of them the rest), sorting 2.9 s.

**Reading.** The contact terms' arithmetic left the host: the assembly is 30–45 % shorter and an iteration 11–23 % shorter on each phase. A line-search trial (forces only) is about 1 ms *longer*: it now waits for the device's contact stages and the byte of activity per item, where the host's threads used to do the same work beside the bricks. **The copies did not shrink as asked:** about 1 MB less goes up per iteration, but 6 MB more comes back, because the blocks between bodies (86–96 thousand an assembly, 6–7 MB) are still copied back to join the matrix's extra blocks on the host, where the factorisation's covering patterns are made, and copied up again for the factorisation's gather. Keeping them on the device needs the resident matrix to carry its extra blocks there too (the factorisation's gather and the device's products reading them where they are); that is `direct/gpu.rs` and `sparse.rs`, lane SOLVE1's files at the moment, and was not started (section 6) **(judgement)**.

## 4. The curl's equivalence

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`, `TISSUE_VERBOSE=1`, `TISSUE_TRACE=1`, recordings to `target/gpu4/curl-*.kenrun`, base `95611bac`, one run at a time at 45 W: GPU3's back end (the base's own code, `KENOMA_SOLVER=cuda`) and the CPU default with the base's binary, then the CPU with the shift changed by 10⁻⁵ (`lm=100.001`, the CPU's own spread), then GPU4's final binary. The committed recording is stale on this base (GPU1, section 2.3), so the CPU runs are the reference.

| | CPU (reference) | CPU, `lm=100.001` | GPU3's back end | **GPU4** |
|---|---|---|---|---|
| Claim (motion) | MET: peak 110.3°, end 0.08° off 110° | MET: peak 110.2°, end 0.09° off | MET: peak 110.2°, end 0.12° off | **MET**: peak 110.4°, end 0.16° off |
| Stray: lead-in; from the move's start | 1.38°; 1.48° | 1.38°; 1.35° | 1.38°; 1.22° | 1.38°; 1.37° |
| Contact (limit 1 mm each): into bone; between kept pairs; surfaces' overlap | 0.39; 0.40; 0.39 mm | 0.39; 0.51; 0.38 mm | 0.40; 0.40; 0.40 mm | 0.39; **0.69**; 0.69 mm — passes |
| Work: tissue on the skeleton; line muscles; joint damping; skeleton gained (unaccounted) | 10.385; 0.732; 0.701; 10.416 J (+0.0001) | 10.401; 0.718; 0.701; 10.417 J (+0.0001) | 10.413; 0.711; 0.702; 10.422 J (+0.0001) | 10.404; 0.724; 0.702; 10.426 J (+0.0001) |
| Fibres delivered; passive and contact gained; fibres − (work + stored) | 12.841; 1.908; +0.548 J | 12.901; 1.820; +0.681 J | 12.990; 1.704; +0.873 J | 12.937; 1.795; +0.738 J |
| Energy ledger: muscles in; bones (bound); elastic change; numerical loss; **residual** | +12.799; −10.699; +1.595; +1.416; **−1.25 J** | +12.859; −10.670; +1.506; +1.128; **−0.680 J** | +12.953; −10.696; +1.362; +0.754; **−0.217 J** | +12.895; −10.605; +1.532; +1.578; **−0.611 J** |
| Whole run; the curl's 340 steps; iterations; each | 7,529 s; 6,875 s; 19,602; **351 ms** | (stopped for other work; not timed) | 4,437 s; 4,162 s; 17,378; **240 ms** | 4,087 s; 3,878 s; 20,105; **193 ms** |

Largest over the frames (`tools/research/gpu1/compare_curls.py`):

| | angle | joint moment | pull | activation | surface | end of the hold (mean from 1.5 s): angle; moment |
|---|---|---|---|---|---|---|
| **GPU4 against the CPU default** | 0.269° | 0.429 N·m | 30.6 N | 0.035 | 17.8 mm | +0.058°; +0.010 N·m |
| GPU3's back end against the CPU default | 0.369° | 0.423 N·m | 25.0 N | 0.054 | 12.6 mm | +0.036°; −0.002 N·m |
| **The CPU's own spread** (`lm=100.001` against the default) | **0.438°** | **0.496 N·m** | **30.3 N** | **0.047** | **12.4 mm** | **+0.012°; −0.031 N·m** |
| GPU4 against the CPU's `lm=100.001` run | 0.181° | 0.489 N·m | 25.9 N | 0.018 | 14.4 mm | +0.046°; +0.041 N·m |
| GPU3's back end against the CPU's `lm=100.001` run | 0.266° | 0.603 N·m | 24.9 N | 0.034 | 12.6 mm | +0.024°; +0.029 N·m |

**Reading.** GPU4's curl is as far from the CPU default as the CPU's own perturbed run is in angle (0.27 against 0.44°), moment (0.43 against 0.50 N·m), pull (30.6 against 30.3 N: equal) and activation (0.035 against 0.047), and further in the surface (17.8 against 12.4 mm) and the end of the hold's angle (+0.058 against +0.012°, both under a tenth of a degree); against the perturbed CPU run it is inside the spread on every measure but the surface (14.4 mm) and the end of the hold. GPU3's back end on the same base is within the same scale (its activation 0.054 slightly over). It meets the claim and every contact check, its work balances to 0.0001 J and its ledger closes within the range of the CPU's two runs (−0.61 J against −1.25 and −0.68 J). With two CPU runs this is the scale of the spread, not a calibrated band (P20's item 1 still stands) **(judgement)**.

The ledger's residual (the unbalanced forces' work) differs from run to run by more than any back end does: −1.25 J on the CPU default, −0.22 and −0.61 J on the two GPU runs; GPU3 measured −0.14 and −0.41 J for its two CPU runs on its base **(judgement: a property of the path, as the stalls are; it was not examined further)**.

## 5. Tests and checks

Final code merged with the feature branch (`f3061745`: capsule C1, defaults D1, tissue round 24, own-mesh 6–7), `measure` profile, `biomech/parallel`, cargo `-j 2`.

- **Workspace, no `cuda` feature:** **1,588 passed, 62 failed, 155 ignored**, exactly C1's count on the merged base (1,588 / 62 / 155, its ledger entry): measured comparisons and chapter-number tests on the CPU path, which this lane leaves bit for bit unchanged (below).
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`:** **1,597 passed, the same 62 failed by name, 155 ignored**; the nine more passes are the GPU tests that build only with the feature (`tissue_cuda_bricks.rs` ×5, `tissue_cuda_contact.rs` ×2, `direct/gpu.rs`'s two unit tests); no warning from the back end.
- **The lane's tests:** `tests/tissue_cuda_contact.rs` (2, section 2.3), on the GPU, also after the clippy changes.
- **CPU bit check:** the curl's setup and 12 steps on the CPU, the base's binary against the final one (`SOLVER_DUMP`): **28 of 28 state files byte for byte**.
- **GPU3's path kept:** the same with `KENOMA_SOLVER=cuda KENOMA_CUDA_CONTACT=off`, the base's binary against this lane's: 28 of 28 byte for byte.
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without the feature, clean; `biomech`, `biomech_cuda`, `biomech_arm` with `biomech/cuda`, `biomech_cuda/cuda`, `biomech/parallel`, clean (after replacing the new module's indexing in its checks by patterns). `cargo check -p biomech --target wasm32-unknown-unknown`: clean. rustfmt on this lane's files.
- `arm_builder --check` passes; `python3 tools/book/sources.py check`: 2,654 sources ok; `./book/build.sh` built (its warnings the base's: an unclosed `<run>` in the generated `appendix/sources.md`, the search index's size, mdbook-katex's version note); `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. No proofs touched.
- **After merging `31a6115b`** (own-mesh stage 8, soft-tissue ST8): with `cuda` and `KENOMA_SOLVER=cuda` **1,597 passed, the same 62 failed by name, 156 ignored** (one more ignored test merged); the contact tests pass; clippy with the feature clean.
- **Not run:** the whole workspace forced onto the GPU (`KENOMA_CUDA_MIN_UNKNOWNS=0`); the curl on the merged base (the model changed with D1 and T24; this report's curls are of `95611bac`).

## 6. What is left

- **The blocks between bodies on the device.** 86–96 thousand blocks an assembly (6–7 MB) still come back to join the matrix's extra blocks, and go up again for the factorisation's gather and the device's products. Keeping them there needs the resident matrix (`sparse.rs` `Resident`, `biomech_cuda::DeviceBlocks`) to hold its extra blocks' values on the device beside their keys on the host, and the gather (`direct/gpu.rs` `on_device`) to read them there. Those files are lane SOLVE1's now; this is the next step for the copies **(judgement)**.
- **The contact stages' waits.** A line-search trial waits for the device's three contact kernels and one copy of a byte per item (about 61 KB) before its forces are known; 4.6 ms an evaluation over the curl, about 1 ms more per trial than before. Fusing the activity into the bricks' stage, or keeping the pressing list on the device for a trial, would save most of it.
- **The host's remaining terms** (Voigt viscosity in time steps, the sheets, the non-tethered interfaces, the ties): about 520 s of the curl's 1,235 s of host time; the Voigt term is the largest.
- **The kept-pair check's stalls.** The check is a measure of the pressure updates' stalls, on either back end (section 1). Whether a point held between two faces of an edge should be treated otherwise is a question for the contact method, not for the GPU.
- **10× is still not reached:** GPU4's curl is 1.8× the CPU's per iteration (193 against 351 ms; GPU3's back end 1.5× in this lane's runs).

## Sources

Registered and used: `cudss-1.0`, `cudarc-0.19`, `nvrtc-13.2`, `nike3d-manual-1995` (the augmented Lagrangian's update loop the contact check depends on, as `mesh_contact.rs` cites it); GPU1's, GPU2's and GPU3's reports. No new source.
