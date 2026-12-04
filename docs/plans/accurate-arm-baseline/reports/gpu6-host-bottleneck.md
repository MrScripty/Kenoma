# GPU6: the host's serial work in a GPU iteration, and every interface on held pairings on the device

Lane GPU6, 2026-12-03, on branch `worktree-agent-ac0126148a97e7ce3` from `feature/accurate-arm-baseline` at `59b44582` (tissue round 25), merged with the base at GPU5 and W10. The owner's goal: a CUDA solver about ten times the CPU's speed with the same results or better. The brief: profile the host's serial path in a GPU iteration, move `SharedInterface` onto the device (or parallelise it on the host), cut the other host-serial work, and measure.

**Labels.** *Measured* numbers come from this lane's runs (logs and utilisation samples in the worktree's `target/gpu6/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build, test or run at a time, each capped by `timeout`. The machine was shared with another repository's builds and lane SOLVE2 (load 5–14 on 24 threads); costs are compared by counts and per-phase times.

## Summary

- **Task 1, the profile:** new `host_phases` timers (printed after the GPU work line) and a once-a-second monitor of the GPU's utilisation and the process's threads. On the base, the setup and 12 steps took 331 ms an iteration; the host's terms were 41 % of the wall time, the GPU busy 30 %, and the process used 1.2 cores. The third of an iteration GPU5 found in `SharedInterface` was **one term**: a sliding pair-law interface on held pairings, 25 ms an evaluation, which eight threads could not share. The deep fascia's eight bonded and frictionless slides beside it cost under a second over the run.
- **Task 2, built:** every `SharedInterface` law on held pairings on the device (bonded, frictionless, sliding free and with the loose tissue's shear), as items of GPU4's tether terms. Bit for bit against each term's CPU form, but the loose sliding law (a few parts in 10¹⁶: the device's `tanh` and the order of its two items' blocks). `KENOMA_CUDA_SLIDES=off` keeps them on the host. The laws searched inside the energy (staged options only) stay on the host.
- **Task 3:** the contact plan, now the host's largest item, laid out by a counting sort (8.2 against 11.0 ms an evaluation) and made while the device forms the bricks' responses (no gain measurable under the load at the time; no number changed). Per-step planning and bookkeeping are 3–4 % of the run and were left.
- **Task 4, measured:** setup and 12 steps, **220 against 331 ms an iteration (0.66), 251 against 389 ms in the 12 steps** against the lane's base; on the merged base with only the interfaces' placement changed, **237 against 296 ms (0.80)**; host terms 8 % of the run; **GPU busy 66 % against 30 %**. Against the CPU: 3.0× on the first balance and 2.4× on the turning (same load), 2.3× against GPU5's CPU figure in the steps. **10× not reached:** the device's brick responses, its factorisations and the contact plan each take about the 59 ms a tenfold speed-up would allow.
- **The answer kept:** the CPU path 28 of 28 state files byte for byte; the GPU path with and without the last change 28 of 28; after 12 steps the GPU lies 0.0001° and 0.004 N·m from the CPU (the base's GPU path 0.0002° and 0.013 N·m). The whole GPU curl was not run.

## 1. The profile (task 1)

New, changing no result:

- `biomech::tissue::host_phases`: wall time of the host's phases of a solve, printed after the GPU back end's work line (`host phases: …`). Phases: the held planes taken at a solve's start (`planes`), the held pairings renewed (`holds`), a solve's systems and guesses built (`setup`), the Newton searches with their carried moves (`searches`), the pressure updates between searches (`pressure updates`), one evaluation on the device (`device evaluations`), and inside it the host's work before the bricks' responses (`device prepare`) and after them (`device sums`, which holds the host's terms).
- `tools/research/gpu6/monitor.sh`: once a second, the GPU's utilisation (`nvidia-smi`), the process's CPU seconds and its running threads; `run_cost.sh` runs `solver_cost.rs`'s setup and 12 steps beside it.

### 1.1 The base (`59b44582`), GPU, the setup and 12 steps

`solver_cost.rs` `measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`, `KENOMA_SOLVER=cuda`, `KENOMA_CUDA_TERM_PROFILE=1`. Whole run 669.7 s; 2,023 Newton iterations (first balance 337, turning 487, steps 1,199): **331 ms an iteration**.

| Phase (whole run) | Wall time | Count |
|---|---|---|
| Searches (Newton, with their evaluations and factorisations) | 619.3 s | 65 |
| of which: evaluations on the device | 494.6 s | 10,515 |
| of which: the host's work after the bricks' responses (the host's terms and the sums) | 275.6 s | 8,999 |
| of which: the host's work before the responses | 37.1 s | 8,999 |
| Held planes taken at the solves' starts | 12.7 s | 34 |
| Pressure updates between searches | 19.4 s | 40 |
| Held pairings renewed | 1.3 s | 34 |
| Setup of the solves' systems | 0.01 s | 37 |

The host's terms (thread time, `KENOMA_CUDA_TERM_PROFILE`): **`SharedInterface` 234.4 s (80,991 evaluations, 2.9 ms each; nine terms an evaluation)**, Voigt viscosity 44.4 s, the sheets 7.2 s, ties, tendon lines, weight and inertia 1.5 s together. Their thread time (287 s) is no less than the wall time of the part that holds them (275.6 s): **the host's terms ran, in effect, one after another**, though they are dealt to groups on eight threads.

**Utilisation** (645 samples over the run): the GPU busy (`utilization.gpu`) 30 % on average; the process used 814 CPU-seconds in 668 s of wall time, **1.2 cores on average**, with 2.5 threads running at a sample on average.

**Which interfaces.** The nine `SharedInterface` terms an evaluation are not the filler's tethers (those run on the device since GPU4). Eight are **the deep fascia's slides** (`tissue_fascia.rs`, `CoupledTissue::add_slide`): its nodes held without friction against each muscle they lie on (`InterfaceLaw::Touching`, on held pairings renewed at the start of each solve) and bonded where the fascia is attached (`InterfaceLaw::Bonded`). A bonded slide has no held pairings, so on the host each of its evaluations builds the muscle's surface tree and winding tree and finds every point's closest point, only to add zero forces through it: the bond acts through the anchor alone. The ninth is a pair law (below). (GPU5's report and the book's `back-ends.md` called them all "the sliding and bonded interfaces between muscles".)

**After the fascia moved (an intermediate build, `gpu6a`).** With the bonded and held frictionless slides on the device, one `SharedInterface` an evaluation was left on the host, and it took as long as the nine had (25 ms an evaluation, 195 s over the run): a pair law held by **a sliding interface on held pairings** (`InterfaceLaw::Sliding` with the loose tissue's saturating shear; `KENOMA_CUDA_TERM_PROFILE` now names each interface's law and pairing). The eight fascia slides had cost under a second together. So the third of an iteration was one term, which is why eight threads did not share it.

## 2. `SharedInterface` on the device (task 2)

Every law on held pairings now runs on the device, as items of GPU4's tether terms (`kernels/contact.cu` `tether_items`, `biomech_cuda` `AnchorLaw`, `device_contact.rs`):

| Law (`InterfaceLaw`) | Items a point | Acts through | Presses |
|---|---|---|---|
| Tethered (GPU4) | the saturating shear | the anchor | always |
| **Bonded** | `½ k A |r|²`, block `k A I` | the anchor | always |
| **Touching, held** | `½ k A min(0, g − g₀)²`, block `n nᵀ k A` | the held closest point | while `g < g₀` (a byte a point comes back) |
| **Sliding, free, held** | the tied normal `½ k A (g − g₀)²` | the held closest point | always |
| **Sliding, saturating, held** | the tied normal's force and block; then the shear, with the point's whole energy and the anchor's slope formed as the CPU forms it (`(n k A (g − g₀) + r A φ′/s) − n k A (g − g₀)`) | held point; anchor | always |
| Sliding, unpaired point | the shear alone | the anchor | always |

Each item's gap is read against its held plane, so no closest point is searched on the device. The laws whose closest point is searched inside the energy (`held` `None`: the membranous layer's `searched` options, staged and off) stay on the host. `EnergyTerm::kind` of `SharedInterface` now names the law and pairing for the term profile. `KENOMA_CUDA_SLIDES=off` keeps every law but the tether on the host (the base's path). The CPU path is untouched: `SharedInterface::held_shares` (new) and the `kind` names are read only by the CUDA back end and the profile.

**Equivalence, term by term** (`tests/tissue_cuda_contact.rs`, extended: B's points against A's surface paired at rest, held at rest, the nodes shaken by 0.2 mm; the exact and the positive curvature; untied, and with A's outer nodes tied):

| Term | Energy | Forces | Blocks |
|---|---|---|---|
| Bonded | bit for bit | bit for bit | bit for bit (6,188 blocks) |
| Touching, held | bit for bit | bit for bit | bit for bit (4,985 blocks) |
| Sliding, free, held | bit for bit | bit for bit | bit for bit (6,188 blocks) |
| Sliding, loose, held, every seventh point unpaired | bit for bit in this case | within 6.9 × 10⁻¹⁹ of the largest | within 1.4 × 10⁻¹⁶ of the largest |
| Tied (all four) | as above | as above | `uᵀ K u` of the CPU's full matrix and the device's spread one within 10⁻¹⁴ relative (asserted 10⁻¹²) |

The loose sliding law is held to the tether's bound (10⁻¹³ of the largest): its shear uses the device's `tanh`, `exp` and `log1p`, and its two items add the tied normal's block before the shear's where the CPU adds the shear's first.

## 3. The other host-serial work (task 3)

- **The contact plan** (`HostContacts::plan`) is now the largest host item. With every interface point on the device an evaluation plans about 6,900 items (813 before), and the plan is made again whenever any item starts or stops pressing. Timed (`contact plans` in the phases line) on the first balance: 11.0 ms an evaluation. The plan's rows are now laid out by a counting sort, which keeps their order (the stable sort's): 8.2 ms (the row layout 5.5 ms before, 3.3 after). Measured, no gain: the pattern's slot lookups moved into the per-row parallel pass (reverted).
- **Not done:** the per-step planning (held planes 10.6–12.7 s, pressure updates 16–19 s over the run: 3–4 % of it) and the Newton bookkeeping are small beside the evaluation. The remaining host terms (Voigt viscosity 19–44 s, the sheets 6–7 s) are evaluated in groups on eight threads, but their blocks go into each group's matrix outside its pattern (`BlockMatrix` extra blocks), which is serial in each group **(judgement, from the term profile's 40 million new blocks for Voigt)**. No host and device work was overlapped: each device stage the host waits on is followed by work that reads its result.

## 4. The result (task 4)

The setup and 12 steps (`solver_cost.rs`, `TISSUE_PATH=near`), GPU, one after the other on the same machine at loads 5–14 (45 W). `base-gpu`: the lane's base `59b44582` (GPU4, SOLVE1, T25). `gpu6e`: this lane's final build, merged with GPU5 (the blocks between bodies on the device, on by default) and W10. The two runs take different paths, as any change in the order of sums does, so per-iteration figures are the comparison.

| | Base (`59b44582`) | **GPU6** |
|---|---|---|
| Newton iterations: first balance, turning, 12 steps | 337, 487, 1,199 | 347, 508, 955 |
| Whole run | 669.7 s | **398.6 s** |
| Per iteration: first balance, turning, steps | 200, 274, 389 ms | **132, 220, 251 ms** |
| Per iteration over the run | 331 ms | **220 ms (0.66)** |
| Evaluations on the device (whole run) | 494.6 s, 10,515 | 251.9 s, 8,669 |
| The host's work after the bricks' responses (host terms, sums) | 275.6 s | 33.7 s |
| The host's work before them (contact stage and its plan, laws) | 37.1 s | 83.8 s (plans 38.8 s) |
| Host terms' thread time: `SharedInterface`; Voigt; sheets | 234.4; 44.4; 7.2 s | **0**; 18.9; 5.5 s |
| Brick and Prony responses on the device | 104.4 s | 106.3 s |
| Factorisations on the device; analyses | 61.9 s; 18.1 s | 64.2 s; 19.1 s |
| Contact items pressing per evaluation | 813 | 6,887 |
| Copied up; back (whole run) | 47.4; 33.2 GB | 50.0; 18.5 GB |
| **GPU busy (`utilization.gpu`, mean of 1 s samples)** | **30 %** | **66 %** |
| Process CPU time over wall time | 1.22 cores | 1.26 cores |

**Reading.** The host's terms fell from 41 % of the run's wall time to 8 %, and the GPU is busy about two thirds of the time instead of a third. An iteration is a third shorter over the run, and 35 % shorter in the 12 steps (251 against 389 ms). Where an iteration of the steps now goes (whole-run phases spread over the iterations, **judgement**): the contact stage about 40 ms (its plan 20 ms), the device's brick responses 59 ms, factorisations and analyses 46 ms, the host's terms and sums 19 ms, held planes and pressure updates 15 ms.

**The contact plan beside the responses** (`gpu6f`, the final build: the plan made while the device forms the bricks' responses) against `gpu6e` (the plan before them), one after the other at loads 45–133: whole run 557.5 against 536.9 s, first balance 64.3 against 87.7 s, turning 145.8 against 174.8 s, 12 steps 341.8 against 266.3 s, on the same path (28 of 28 GPU state files byte for byte, `tools/research/gpu6/gpu_bits.sh`). The load moved too much between and within the runs for a gain to show; it is kept because it changes no number and lets the host's plan, about 8 ms an evaluation, run while the device works **(judgement)**.

**Against the CPU.** The CPU run of this lane's build (`KENOMA_SOLVER=cpu`, the same phases, section 5) followed at once, but the machine's load rose from about 10 to 58 during its 12 steps, so only its first two phases compare with the GPU run's: **first balance 394 against 132 ms an iteration (3.0×), turning to 20° 522 against 220 ms (2.4×)**; its 12 steps took 1,023 ms an iteration at loads 30–58 (GPU5 measured 587 ms on this model at a lighter load; against that, the GPU's 251 ms is 2.3×). GPU5's back end on this model: 386–409 ms in the 12 steps (1.4–1.5×), GPU4's 1.8× on an earlier, smaller model. **10× is not reached.** A tenfold speed-up needs about 59 ms an iteration of the steps; the device's brick responses alone take about that.

### 4.1 On the merged base, the same build each way

After merging own-mesh stage 11 (the measured arm origins by default) and SOLVE2, the final build (`c6b471af`) ran the setup and 12 steps twice, one after the other at loads 10–20: as built, and with `KENOMA_CUDA_SLIDES=off` (the interfaces on the host, everything else this lane's). On this model the fascia has no bonded slides; eight held frictionless slides and the one sliding pair law remain.

| | `KENOMA_CUDA_SLIDES=off` | **GPU6 (default)** |
|---|---|---|
| Newton iterations: first balance, turning, 12 steps | 354, 420, 1,460 | 355, 669, 862 |
| Whole run | 661.6 s | 446.2 s |
| Per iteration over the run | 296 ms | **237 ms (0.80)** |
| Per iteration in the 12 steps | 290 ms | **232 ms (0.80)** |
| Host terms' thread time: interfaces (sliding held; touching held); Voigt | 238.8; 10.7; 33.9 s | 0; 0; 37.4 s |
| GPU busy (mean of 1 s samples) | 36 % | 51 % |
| Step 12 | 18.906607°, 4.036716 N·m | 18.908115°, 4.026036 N·m |

**Reading.** With everything else equal, moving the interfaces takes a fifth off an iteration on this base (the sliding pair law's 25 ms an evaluation, about 2.5 evaluations an iteration, less the plan's added items). The larger fall against the lane's base (section 4, 0.66) also holds GPU5's blocks between bodies and this lane's plan changes. The two runs take different paths (the turning 420 against 669 iterations, the steps 1,460 against 862); the 12 steps' end lies 0.0015° and 0.011 N·m apart.

## 5. The answer kept

- **The CPU path, byte for byte:** the setup and 12 steps on the CPU (`SOLVER_DUMP`, `tools/research/gpu6/cpu_bits.sh`), the lane's base binary (`59b44582`, before GPU5's merge) against the final build: **28 of 28 state files byte for byte** (both runs 361, 589 and 1,110 iterations; step 12 at 18.913908°, 4.037928 N·m).
- **The GPU against the CPU after 12 steps** (the same build): GPU6 18.914010°, 4.033680 N·m, 0.0001° and 0.0042 N·m from the CPU; the base's GPU path 18.913680°, 4.025203 N·m, 0.0002° and 0.0127 N·m from it (GPU5 measured 0.0002° and 0.013 N·m for its base path). The whole curl on the GPU was not run in this lane (section 6).
- **The contact plan made beside the responses** changes no number: the same kernels on the same stream in the same order; checked by the GPU state files: 28 of 28 byte for byte (section 4).

## 6. What is left

- **The whole curl on the GPU**, judged against the CPU's spread (the claim, the contact checks, the ledger), on this base: not run (a GPU curl takes about an hour; the machine was due offline). Until it is, GPU6's path is checked by its terms' equivalence and the 12 steps.
- **The device's brick responses** (about 59 ms an iteration of the steps, 14,000 launches in the run) are now the largest single part.
- **The contact plan** (about 20 ms an iteration): made again whenever any item starts or stops pressing; with the interfaces' always-pressing points among the items, a plan of the always-pressing items kept and only the others' rows merged in would save most of it.
- **The remaining host terms:** Voigt viscosity and the sheets add their blocks outside each group's pattern on the host; Voigt's blocks lie in the bricks' pattern and could be formed on the device beside the bricks.
- **Factorisations and analyses** (about 46 ms an iteration): GPU5's covering options (off) cut the analyses; SOLVE2's work cuts the iterations.
- The laws searched inside the energy (the membranous layer's staged `searched` options) stay on the host: their closest points would need a search on the device.

## Sources

No new source. Registered and used: `cudss-1.0`, `cudarc-0.19`, `nvrtc-13.2`; the reports of GPU1–GPU5 and SOLVE1.

## 7. Tests and checks

- **Workspace, no `cuda` feature** (`measure`, `biomech/parallel`; tree before own-mesh stage 11 and SOLVE2): **1,610 passed, 83 failed, 159 ignored**, tissue round 25's count exactly (1,610 / 83 / 159): measured comparisons and chapter-number tests on the CPU path, which this lane leaves byte for byte unchanged (section 5).
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`** (after merging own-mesh stage 11): **1,620 passed, 82 failed, 160 ignored**. The 82 are the feature-off run's 83 by name less `girdle_moment_arms_compared_with_ackland_2008`, which stage 11 made an ignored diagnostic (stage 11's own count 1,608 / 82 / 159; the 12 more passes are the tests built only with the feature, `tissue_cuda_contact.rs`'s two among them).
- **The lane's tests:** `tests/tissue_cuda_contact.rs` (2, with the bonded, held frictionless and sliding laws), on the GPU, again after merging SOLVE2.
- **Byte for byte:** the CPU path 28 of 28 state files (section 5); the GPU path with and without the plan's overlap 28 of 28.
- **Clippy** (`-D warnings`, `--all-targets`): the workspace without the feature, and `biomech`, `biomech_cuda`, `biomech_arm` with `biomech/cuda`, `biomech_cuda/cuda`, `biomech/parallel`: clean, before and after merging SOLVE2. `cargo check -p biomech --target wasm32-unknown-unknown`: clean. rustfmt on this lane's files.
- `arm_builder --check` passes; `python3 tools/book/sources.py check`: 2,679 sources ok after merging SOLVE2; `./book/build.sh` built, again after SOLVE2 (the base's warnings: mdbook-katex's version note, an unclosed `<run>` in `appendix/sources.md`, the search index's size); `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed. No proofs touched.
- **Not run:** the workspace after merging SOLVE2 (clippy both ways, the WASM check and the contact tests were); the whole curl on the GPU.
