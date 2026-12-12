# GPU9: fewer copies between the CPU and the card

Lane GPU9 ran on 11–12 December 2026, on branch `worktree-agent-a436e1d01d7df4efa` from `feature/accurate-arm-baseline` at `1b19647d` (GPU8 merged).

**The goal.** The owner wants a CUDA solver about ten times the CPU's speed, with the same results or better. The standing direction is to use the card to get past the CPU's limits and to copy less between the CPU and the card. The brief, in order:

1. Sum the Prony and viscosity forces per node on the card, in the CPU's order (about 11 GB copied back).
2. Do the Prony term's fibre scaling on the card (about 5.5 GB copied up).
3. Build each system's matrix pattern from a kept pattern of the bodies (about 6 s).
4. Cut anything else large in the copy profile; try a cheaper shift bound only if it is clearly cheap.

The rules: fp64 stays. A result changes bits only behind a switch that is off by default. The CPU path stays byte for byte. No whole curls: speed is judged from interleaved pairs of the setup and 12 steps.

**Labels.** *Measured* numbers come from this lane's runs. Their logs, state dumps and monitors are in the worktree's `target/gpu9/`, not committed; the scripts are in `tools/research/gpu9/`. **(judgement)** marks a reading that no single number decides.

**Machine.** GPU8's machine, unchanged:

- CPU: Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** limit.
- GPU: NVIDIA GeForce RTX 5090 Laptop GPU, with the CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`.
- Every run used `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile and cargo `-j 2`. One build, test or run went at a time, each capped by `timeout`.
- Each run's load is given with it: the 1-minute average at its start and end, on 24 threads. So are the card's other users, from `nvidia-smi --query-compute-apps`.

**The profile.** It is GPU7's and GPU8's: the curl's setup and first 12 steps (`solver_cost.rs measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`). Runs are judged by their 28 state files (`SOLVER_DUMP`), compared byte for byte.

**Summary.**

- **Moved to the card, bit for bit** (section 1):
  - the Prony laws' and viscosity's forces summed per node in the host's order (task 1);
  - the aggregates' node vectors and each brick's volume ratio formed there;
  - the fibre laws' inputs sent only when changed;
  - each system's patterns made from a kept pattern of the bodies (task 3), skipping the couplings that only repeat a brick.

  Every run of the final code wrote GPU8's 28 state files byte for byte. **The CPU path is byte for byte unchanged** (section 6).
- **Copies** (section 2), over the setup and 12 steps: **38.0 → 36.8 GB up and 23.8 → 11.6 GB back** (86,962 → 81,846 copies up; 81,393 → 93,759 back). With the Prony scaled laws on the card as well, 32.5 GB up and 10.0 GB back.
- **The Prony scaled laws on the card (task 2) are built, tested and off** (`KENOMA_CUDA_PRONY_FIBRES=device`; section 4). The card's `exp` and kin differ in the last place. One run took 2.9 % more iterations and ended 0.0005° and 0.0055 N·m from the default, as far as the default lies from the CPU.
- **Speed** (section 3), from four interleaved pairs of the final code against GPU8's: median **0.915 of the time for the whole run and 0.947 for the 12 steps**. The clean pair (load 3–4) went 205.8 → 194.9 s. The device's times were unchanged. The full patterns fell 2.4 → 0.5 s, and the waits around the copies by about 5 s. Without the coupling skip, three pairs showed no gain (0.99, 1.00): halving the bytes back did not by itself cost or save time beyond the scatter. **Ten times is not reached.**
- **Not done** (section 5): a cheaper shift bound (not clearly cheap), and the contact plan's lists, now the largest copies left besides the off item.

## 1. What moved to the card

Every item below gives the CPU's result to the bit. Each is on by default and has a switch that restores GPU8's path. The one exception, item 5, is off.

1. **The Prony and viscosity node sums** (task 1). Before this lane, each evaluation copied back every brick's 24 forces: 25 values a brick for the Prony laws and 26 for the viscosity. The host then added them into the running force, term by term, in the order of the terms. Now a new kernel does that sum on the card (`term_node_sums`, `resident.cu`):
   - The host's running force (3N values) is copied up.
   - For each node, the kernel starts from that force and adds the corners' forces in the host's order: the term's bricks in order, and within a brick its corners. The per-node lists are made once per mesh owner (`set_term_sums`).
   - The sums (3N values) are copied back. Only each brick's energy and bad flag come back besides.

   The host's evaluation keeps its order of terms. The node sums are made at the first summed term's place. When no host term group starts between the viscosity and the Prony term, both are summed in one trip. That was so in 5,451 of the 6,207 trips (11,658 terms). The sum order on the card is the host's, so the forces are the same to the bit. `KENOMA_CUDA_NODE_SUMS=host` restores the copies.

2. **The aggregates' node vectors** (`aggregate_vectors`). The volume laws' blocks need each aggregate's node vectors. These are the volume derivatives weighted by each element's volume share. The host had fetched the derivatives (24 values a brick) and sent the vectors back up with the matrix's values. The card now forms the vectors in the host's order from what it already holds, and the assembly reads them there. `KENOMA_CUDA_VECTORS=host` restores the copies.

3. **The bricks' volume ratios** (`brick_theta`). The host formed each brick's θ = Σ w_g J_g / V from the eight points' J, which were copied back (8 values a brick). The card now sums the products in the same order, from zero, and copies back one value a brick. The points' J come back only when a point is inverted, for the error report (859 of 7,067 evaluations). `KENOMA_CUDA_VOLUME_RATIOS=host` restores the copies.

4. **The fibre laws' inputs copied only when they change.** The activations, time steps and step-start stretches were sent at every evaluation with the fibre laws on the card. They change only between steps and trials. Each is now compared bit for bit with what was last sent, and sent only when different. Over the profile they fell from 2.08 GB to 0.01 GB.

5. **The Prony term's scaled fibre laws on the card** (task 2, `prony_fibre_laws`, **off**). The Prony term scales the arm's fibre laws, held at activation 0, by each branch's share. The host evaluated them at every point and sent their energies and stresses up (5.5 GB). A new kernel evaluates them on the card from the stretches already there. The card's `exp`, `tanh` and `log1p` may differ from the CPU's by one unit in the last place, so this item cannot be bit for bit. It stays behind `KENOMA_CUDA_PRONY_FIBRES=device`, **off**. Its difference is in section 4.

6. **Each system's patterns from a kept pattern of the bodies** (task 3). Every system of a step had made its sparsity pattern, over every node and over the unknowns, from all its groups: every brick, every aggregate and every term's couplings. The bodies' share is the same for every system of the same meshes. On the CUDA back end it is now made once per mesh key and kept (`body_patterns`, in `system_device.rs`). Each system merges its terms' couplings into the kept rows (`BlockMatrix::with_groups`, `sparse.rs`). Rows are sorted and free of repeats on both sides, so the merge gives each row the same columns in the same order, and so the same slots. The Prony and viscosity terms declare every brick again as a coupling. Merged as they were, they cost as much as making the pattern afresh: in the `a3` pairs the full patterns took 2.2 s against 2.35 s before. So a coupling equal to one of the bodies' bricks is now skipped, found in a kept set of the bricks (final code, `a4`). Over the profile, one pattern was made and used again 71 times. Of the terms' couplings, 637,496 were merged and 7,724,472 skipped as repeated bricks. `KENOMA_CUDA_KEPT_PATTERN=off` makes every pattern from all groups, as before. The kept pattern is never used on the CPU back end.

Each piece has a test against the copied path and the CPU (`crates/biomech/tests/tissue_cuda_transfers.rs`):

- **`the_device_paths_give_the_copied_paths_bits_and_the_cpus_results`.** It uses GPU2's bar with a belly and tendon solid, a fibre history, springs, a tied link, Kelvin–Voigt viscosity (backward rule, geometric) and Prony branches, both Green and fibre. The terms come in two orders: viscosity and Prony together, and apart with a host term between them. Each order is run exact and positive, with and without the stiffness.
  - The kept paths (items 1–4) equal the copied paths **bit for bit**: energy, forces and every stiffness block.
  - With item 5 on, against the copied paths: energy 0, forces 9.2 × 10⁻¹⁶ and stiffness up to 2.2 × 10⁻¹⁶ of the largest entry.
  - Against the CPU: forces 9.2 × 10⁻¹⁶, stiffness 2.9 × 10⁻¹⁶ (exact) and 1.0 × 10⁻¹⁴ (positive). That is within the existing tests' bounds (ROUNDING, DIFFERENCED, CLAMPED).
- **`a_kept_pattern_of_the_bodies_gives_each_systems_pattern`.** For a solid with and without tied nodes, and with and without a term coupling far nodes, the pattern from the kept bodies' pattern equals the pattern made from every group, block for block. That holds for the first system and for later systems of the same bodies.

## 2. Copies before and after (measured)

These are the setup and 12 steps under `KENOMA_CUDA_COPY_PROFILE=1`. "Before" is GPU8's final run `il-a3`; this lane's before runs (`pq-b*`, GPU8's binary) counted the same to the copy. "After" is this lane's code, run `a3` (11 December 13:55–13:58, load 3.6 → 1.7). The final code's runs `pq-a*` counted the same, since the coupling skip copies nothing. All take the same path: 1,572 Newton iterations, and the same 28 state files byte for byte.

| | Copies up | GB up | Copies back | GB back |
|---|---|---|---|---|
| Before (GPU8, `il-a3`) | 86,962 | 38.0 | 81,393 | 23.8 |
| After (GPU9, `a3`) | 81,846 | 36.8 | 93,759 | **11.6** |
| After, with the Prony scaled laws on the card (`on`, off by default; another path: 1,618 iterations) | 78,535 | 32.5 | 91,968 | 10.0 |

The places that changed:

| Place | Before | After |
|---|---|---|
| Prony laws' forces back (25 a brick) | 5,761 MB | — (energies: 231 MB) |
| Viscosity's forces and flags back (26 a brick) | 5,262 MB | 405 MB (energy and flag, 2 a brick) |
| Running force up and node sums back (3N each, 6,207 trips) | — | 1,357 + 1,357 MB |
| The points' J and stretches back | 4,198 MB | 2,099 (stretches) + 262 (θ) + 255 (J, inverted only) MB |
| The volume derivatives back (24 a brick) | 1,574 MB | — |
| The matrix's values, curvatures and vectors up | 2,210 MB | 1,699 MB |
| The fibre laws' activations, steps and stretches up | 2,080 MB | 10.5 MB |
| The Prony term's scaled fibre laws up | 5,531 MB | 5,531 MB (0 with item 5 on) |

The bytes back halved: 23.8 → 11.6 GB. The number of copies back rose by 12,366: the node sums' 6,207 round trips and the θ fetches replaced larger copies. The largest places now are:

- the Prony scaled laws up (5.5 GB; item 5 removes them, off);
- the contact plan's two longest lists (4.5 and 3.5 GB; already span copies since GPU8);
- the stretches back (2.1 GB; needed by the host's Prony scaled laws, so item 5 removes them too);
- the shift bound's products (1.9 GB each way, 8,721 round trips).

## 3. Speed (measured): interleaved pairs

The two binaries were run in turn, before then after, on the setup and 12 steps (`tools/research/gpu9/interleaved.sh`, `paired.py`).

- **Before** is GPU8's final code (`1b19647d`).
- **After** is this lane's code. Two sets were run:
  - 12 December, 07:35–07:58: three pairs against `a3`, which has everything except the coupling skip of item 6;
  - 08:06–08:36: four pairs against the final code `a4`.

A first set, started on 11 December at 13:58, ran into the owner's overnight suspend. Its first run hit its cap (exit 124), so it was stopped by its process numbers and discarded.

Every run's 28 state files were byte for byte GPU8's `il-a3`, on both sides. Every run reached step 12 at 18.907173° and 4.032849 N·m, in 1,572 Newton iterations. The card's other users were a 33 MiB `/usr/bin/python` in every run, and also another repository's programs (Rheon's `strain` 906 MiB and a test of 310 MiB) in `pq-b4` and `pq-a3`. These users were sampled at each run's start and end.

**The final code, four pairs (`pq`):**

| Pair | Load before (start, end) | Load after | 12 steps, before; after | Ratio | Whole run, before; after | Ratio |
|---|---|---|---|---|---|---|
| 1 | 18.9, 4.8 | 4.8, 4.2 | 104.2; 101.9 s | 0.978 | 219.3; 193.5 s | 0.882 |
| 2 | 4.2, 3.1 | 3.1, 3.5 | 107.0; 98.1 s | 0.917 | 205.8; 194.9 s | 0.947 |
| 3 | 3.5, 15.8 | 15.8, 28.6 (card shared) | 144.1; 165.7 s | 1.150 | 246.4; 302.6 s | 1.228 |
| 4 (card shared) | 28.6, 6.9 | 6.9, 4.7 | 116.5; 102.0 s | 0.876 | 260.7; 199.3 s | 0.764 |
| **Median** | | | | **0.947** | | **0.915** |

**Without the coupling skip, three pairs (`pr`, against `a3`):** the 12 steps' ratios were 0.986, 1.449 and 0.763, with a median of **0.986**. The whole runs' ratios were 0.995, 1.333 and 0.851, with a median of **0.995**. The loads were 2.5–4.3 in pair 1, while the after run of pair 2 and the before run of pair 3 rose to 11.6–11.9.

Pair 2 of `pq` is the only pair where both sides ran at load 3–4 with the card unshared. Its parts, per whole run:

| Part | Before (`pq-b2`) | After (`pq-a2`) |
|---|---|---|
| Whole run (1,572 iterations) | 205.8 s (130.9 ms) | 194.9 s (124.0 ms) |
| The searches (host phase) | 188.7 s | 177.2 s |
| All kernels on the card (device time) | 57.7 s | 58.1 s |
| — of them the new kernels: node sums 6,207; θ 7,067; vectors 1,766 | — | 0.49; 0.04; 0.01 s |
| cuDSS analyses; factorisations (of them failed); solves | 16.0; 40.8 (15.8); 6.8 s | 16.1; 40.5 (15.7); 6.8 s |
| Device evaluations, all on the host's clock | 95.4 s | 91.6 s |
| — to the points' stretches (the points' kernel and copies) | 8.68 (1.59) s | 6.60 (1.36) s |
| — waiting for the responses | 3.29 s | 0.72 s |
| Host: the work before the responses; the terms and sums | 13.8; 9.9 s | 12.9; 10.6 s |
| Systems' plans: full patterns; reductions; the device's plan | 2.43; 2.97; 1.08 s | **0.46**; 3.05; 1.09 s |
| Host: planes; updates; contact plans | 2.2; 2.2; 9.1 s | 2.4; 2.3; 9.5 s |
| Mean utilisation of the card | 63 % | 65 % |

In all four pairs the full patterns fell from 2.4–3.5 s to 0.46–0.92 s. The reductions and the device's plan, which this lane did not touch, stayed at 3–4 and 1–1.5 s, except at load 28.

**Verdict (measured; judgement on its size).**

- The device's own work is the same on both sides (58 s), as it should be on an unchanged path. So are cuDSS's times.
- The final code took a median **0.92 of the time for the whole run and 0.95 for the 12 steps**. The one clean pair saved 11 s of 206. The parts that saved it are:
  - the full patterns, 2 s;
  - the wait for the Prony and viscosity responses, 2.6 s;
  - the work up to the points' stretches, 2.1 s.

  The node sums' trip added 0.7 s to the terms and sums.
- Without the skip, the patterns cost what they did before. The three `a3` pairs then showed **no gain beyond the scatter**, with medians of 0.99 and 1.00.
- Halving the bytes copied back therefore bought little time by itself: about the 5 s of waiting and stretches. That is GPU3's and GPU5's finding again: the copies, about 7 MB an iteration back, are not the cost. The cost was the serial host work waiting on them.
- The spread between pairs at a changing load (0.76–1.23) is far larger than the gain, so the size of the gain is uncertain. Its sign rests on three of four pairs and on the phases' clocks, which agree (**judgement**).
- **No regression was measured in any part that this lane touched.** So the bit-for-bit paths are on by default.
- **Ten times is not reached.** On the clean pair an iteration takes 124 ms, against the 65 ms that ten times needs.

## 4. The Prony scaled laws on the card (item 5, off): the difference

One run of the setup and 12 steps with `KENOMA_CUDA_PRONY_FIBRES=device` on the final code (run `on`; 12 December 08:37–08:41, load 4.6 → 13.7; the card shared with Rheon's `bulk`, 694 MiB).

| | Default (`pq-a2`) | Scaled laws on the card (`on`) | For scale: the CPU (GPU8's `cpu-new`) |
|---|---|---|---|
| Newton iterations | 1,572 | 1,618 (+2.9 %) | |
| Step 12: angle; moment | 18.907173°; 4.032849 N·m | 18.906672°; 4.038395 N·m | 18.907528°; 4.040213 N·m |
| Step 12: energy | 4.294924 J | 4.294311 J | |
| Largest node distance from the default, step 12: all nodes; surface | | 16.6 mm; 0.72 mm | 16.8 mm; 0.77 mm |
| Copies up; back | 36.8; 11.6 GB | 32.5; 10.0 GB | |
| 12 steps; whole run | 98.1; 194.9 s (load 3) | 145.4; 247.3 s (load 5–14, card shared) | |

Only the settled shape is the same; from the turned shape on, the path differs. It differs from the default as much as the default differs from the CPU: 0.0005° against 0.0004°, and 16.6 against 16.8 mm, the largest being a loosely held node inside a body. That is a path's scatter, not an error (**judgement**, as in GPU7, section 1.1).

It removed the 5.5 GB of scaled laws up and the 2.1 GB of stretches back. But it took 46 more iterations, and its one run went at a higher load on a shared card, so no gain can be claimed. **It stays off.** Turning it on would need interleaved pairs at a quiet load and, because it changes the path, the judgement of a whole curl.

## 5. What was not done

- **A cheaper shift bound.** The bound's matrix products are 8,721 round trips of a 3N vector each way: 1.9 GB each way and about 1.7 ms a step. Keeping the whole bound on the card would remove them. That means its block solves and small eigenproblems, not a kernel swap, so it is not "clearly cheap" (**judgement**). Not tried.
- **The contact plan's lists** (8 GB up). These are already copied only between the first and last value that differ (GPU8). A merged plan's lists shift when an item is added, so the span is long. Keeping them in place would need the plan made on the card. Not tried.
- **The J of an inverted brick.** Only the first inverted brick's eight values are read, but all are fetched: 255 MB over 859 evaluations. Cheap to cut; left for the next round so that the measured binary stays the final one.

## 6. Tests and checks

12 December, on this lane's final code (`08576187`, the docs after it):

- **Workspace, no `cuda` feature** (`measure`, `biomech/parallel`; 08:57–09:50, load 5–9): **1,613 passed, 82 failed, 160 ignored**, GPU8's counts.
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`** (`biomech/parallel,biomech/cuda,kenoma_desktop/cuda`; 09:50–10:39, load 5–22): **1,627 passed, 82 failed, 160 ignored**. That is GPU8's 1,625 and this lane's two new tests.
  - The 82 failures are the same tests by name in both runs (`target/gpu9/ws-off.failed`, `ws-cuda.failed`), and their number is GPU8's. GPU8's own lists went with its worktree, so the names were not compared with them.
  - No test was changed and no window re-pinned.
- **The lane's own tests on the card:** `tissue_cuda_transfers.rs` (2, new), `tissue_cuda_bricks.rs` (6), `tissue_cuda_contact.rs` (2), `tissue_cuda_outside.rs` (1) and the `biomech_cuda` crate's tests (8), all passing.
  - The new file is compiled only with `cuda`. Its device test says so and passes without a card; its pattern test needs none.
  - CI runs no simulator test.
- **Byte for byte:**
  - every GPU run of the lane's code against GPU8's `il-a3`, 28 of 28: `a1`–`a4`, the seven after runs and the seven before runs of the pairs;
  - **the CPU's setup and 12 steps, built without `cuda`, against GPU8's CPU run, 28 of 28** (08:43–08:57, load 7–10; step 12 at 18.907528°, 4.040213 N·m, 428.1 s for the 12 steps).
- **Clippy** (`-D warnings`, `--all-targets`) is clean both ways: the workspace without features, and `biomech`, `biomech_cuda`, `biomech_arm` and `kenoma_desktop` with `biomech/cuda,biomech/parallel,kenoma_desktop/cuda`.
- **Other checks:**
  - `cargo check -p biomech --target wasm32-unknown-unknown` is clean.
  - `arm_builder --check` and `--volume --check` pass.
  - `python3 tools/book/sources.py check`: 2,679 sources ok.
  - `./book/build.sh`, with the main checkout's `.tools/cargo/bin` on `PATH`, gave the base's three warnings.
  - `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- **Not run, on the owner's instruction:** a whole curl on either back end. The default path is GPU8's to the bit on the card and byte for byte on the CPU, so GPU7's and GPU8's whole-curl judgements stand for it.

## 7. Sources

No model value and no source added.
