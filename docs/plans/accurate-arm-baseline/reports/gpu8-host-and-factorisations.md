# GPU8: the failed factorisations measured, the host's phases cut, the matrix plan kept and only changed spans copied

Lane GPU8, 2026-12-10 to 11, on branch `worktree-agent-a84169cc978645417` from `feature/accurate-arm-baseline` at `bb85cbbb` (GPU7 merged). The owner's goal: a CUDA solver about ten times the CPU's speed, with the same results or better. The brief, in order of payoff, measure first: cut the wasted shifted factorisations (38 % of the shift ladder's tries failed in GPU7's curl) without changing results; move the host's phases between the device's work onto the device or overlap them, the held planes and pressure updates first; keep the contact plan on the device; anything larger the profile shows. Every change byte-identical or behind a switch, off.

**Labels.** *Measured* numbers come from this lane's runs (logs, state dumps and monitors in the worktree's `target/gpu8/`, not committed; the scripts in `tools/research/gpu8/`). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build, test or run at a time, each capped by `timeout`. The machine was shared with another repository's work; each run's load (1-minute average at its start and end, 24 threads) is given with it. The A/B profile is GPU7's: the curl's setup and first 12 steps (`solver_cost.rs measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`, `tools/research/gpu8/run_cost.sh`), judged by its 28 state files (`SOLVER_DUMP`) byte for byte.

**Summary.**

- **Profile first** (section 1). Over the setup and 12 steps the run copied 46.9 GB up and 24.1 GB back; half the bytes up were the contact state's lists, copied whole. Failed factorisations, timed apart, took 17.3 of 44.6 s: on cuDSS a failed try costs as much as a good one (15.7 against 16.8 ms).
- **Failed factorisations (task 1): measured, not cut** (section 2). A trace showed the shift bound unsettled in three ladders of four; forty steps would rule out 733 of the 946 failed tries. But a step costs about 1.7 ms on the card, and every longer bound measured (more steps before the ladder or after a failed rung) cost 2.0–7.1 s in solves to save 0.8–3.1 s, the answer the same to the bit. Defaults unchanged; the knobs stay for measurement.
- **Planes and pressure updates (task 2)** (section 3). On the card their energies come from the contact terms alone, which only the ledger reads, and the gaps are read in parallel. They fell **28 → 5 s** on the setup and 12 steps and **275 → 101 s** on the whole curl. The path is the same to the bit; the ledger's augmentation energy moved in its fifteenth digit. **The CPU path is byte for byte unchanged** (28/28 files against GPU7's binary).
- **The contact state's copies (task 3)** (section 4). Only the span that differs is now copied; the device holds the same bits (new test). Copies up fell 45.6 → 38.0 GB. Keeping a system's matrix plan for the next was built, measured (3 of 70 systems could use it, costing more than it saved) and dropped.
- **Speed** (sections 5, 6). In three interleaved before/after pairs on the setup and 12 steps (11 December, load 6–16, the card shared in two), the median paired ratio was **0.94 for the whole run and 0.95 for the 12 steps**. The phases' own clocks agree: the planes and updates fell by 22 s, about 8 % of a run, and the device's times were unchanged. The whole-curl figures are 10 December's, from one run at load 13–22: 2,972 s against GPU7's 2,257 s at 3–12, with the card's kernels and cuDSS a quarter and a third slower. On the owner's instruction no whole curl was run again, so **the speed verdict rests on the sampled pairs. Ten times is not reached.**
- **Accuracy** (section 6). The whole GPU curl took GPU7's GPU path to every printed digit (14,113 iterations; against the CPU 0.438°, 0.497 N·m, 36.8 N, 0.051, 28.1 mm). GPU7's verdict stands: within the CPU's spread except the transient surface difference.

## 1. The profile first: where the setup and 12 steps went, and what crossed the bus

New, changing no result:

- **Failed factorisations timed apart.** The device's work line now says `factorisations N in X s (not positive definite N in X s)` (`biomech_cuda/src/gpu/cholesky.rs`): cuDSS reports a matrix not positive definite only at the end of its factorisation, so a failed try costs as much as one that succeeds.
- **Copies by place** (`KENOMA_CUDA_COPY_PROFILE=1`): every counted copy up or back is recorded by its source line (`#[track_caller]` on the counters and on the contact state's `Mirror::set`), printed as `copies by place:` after the kernel line.
- **The host's phases in finer parts:** `update terms`, `update energies` and `update gaps` inside the planes and pressure updates (`host_phases.rs`); the device evaluation's host work before the responses split into the points' kernel and copies, the fibre laws, the volume laws and the Prony term's scaled laws, and the wait for the responses (`evaluation parts (lane GPU8)`); a system's matrix plan split into its full pattern, its reduction and the device's plan (`systems' matrix plans`).
- **A trace of the shift ladder** (`KENOMA_SHIFT_TRACE=FILE`, diagnostic only): every ladder's rungs, which failed, which the bound ruled out, and, beside the four-step bound the solver uses, what a 40-step bound, one from a random start and the best of them would have ruled out (`shift_ladder.rs`, `tools/research/gpu8/ladder_trace.py`).

**The base, instrumented** (`p0`, 10 December, load 4.1–4.3; GPU7's code with the counters): 1,572 Newton iterations; the 12 steps 128.8 s, the whole run 243.5 s; step 12 at GPU7's figures (its `k5` counts to the digit).

| Part (whole run, 243.5 s) | Time | Per iteration |
|---|---|---|
| All kernels on the card (device time) | 63.0 s | 40.1 ms |
| cuDSS factorisations 2,735 | 44.6 s | 28.4 ms |
| — of them not positive definite, 1,105 | **17.3 s** | 11.0 ms |
| cuDSS analyses 470; solves 6,918 | 19.7; 7.6 s | 12.5; 4.9 ms |
| Host: held planes; pressure updates | **12.9; 15.0 s** | 8.2; 9.5 ms |
| — of them the energies before and after (`update energies`, 105 whole evaluations) | 9.0 s | |
| Host: the work before the responses; the terms and sums; contact plans | 15.5; 9.6; 11.2 s | 9.9; 6.1; 7.2 ms |
| Mean utilisation of the card | 67 % | |

**Copies** (whole run): **88,889 up, 46.9 GB; 82,437 back, 24.1 GB**. Half the bytes up were one place: the contact state's mirrors (`contact.rs:376`, 28,723 copies, 23.3 GB), of which the merged contact plan's two longest lists, the blocks' nodes and coefficients, were 14.0 GB on 1,683 copies each (`p4`). The next were the Prony responses back (5.9 GB), the Prony term's scaled fibre laws up (5.6 GB), the viscosity's responses back (5.4 GB) and the points' volume ratios and stretches back (4.3 GB) (`tools/research/gpu8/copies.py`).

## 2. The failed factorisations (task 1): measured, not cut

The ladder (SOLVE2's `shift-certify`, the default since GPU7) tries shifts σ₀·4ⁱ, i = 0..3, the first that factorises taken. A Rayleigh-quotient upper bound on the stiffness's lowest eigenvalue, improved by at most four preconditioned (LOBPCG) steps until it settles to 1 %, rules out the rungs it proves too small. What it rules out never changes the rung taken, so any stronger bound changes no bit.

**The trace** (`t1`, setup and 12 steps, load 5.3–6.0): 1,586 ladders, 770 rungs ruled out, 946 failed factorisations. 105 ladders ended with no rung (the positive stiffness), with 231 of the failures; the 1,481 that ended on a rung took rung 0 in 639, 1 in 506, 2 in 218, 3 in 118. The bound used all four of its steps in 1,151 ladders: it had not settled. Forty steps would have ruled out 733 more of the 946 failed rungs, the best of three estimates 770, **none beyond the rung taken**. The trace's extra estimates took 117,000 more solves and products, about 115 s; **a step of the bound costs about 1.6–1.9 ms on the card** (a product and a preconditioning solve, each a round trip), and **a failed factorisation 15.7 ms** against 16.8 ms for one that succeeds.

**Measured options** (new knobs, none changing the rung taken: `KENOMA_SHIFT_STEPS`, the bound's most steps, 4; `KENOMA_SHIFT_SETTLE`, 0.01; `KENOMA_SHIFT_AFTER_FAILURE`, more steps after a rung fails, 0). Setup and 12 steps, all 28 state files byte for byte the base's:

| Run | Load | Ruled out | Failed factorisations (s) | Bound's solves; device solves (s) | Factorisations + solves |
|---|---|---|---|---|---|
| 4 steps (the default) | 6.1–7.1 | 770 | 1,105 (16.6) | 5,251; 6,918 (7.2) | 50.0 s |
| 8 steps | 7.1–11.2 | 911 | 964 (14.4) | 8,071; 9,738 (10.3) | 50.9 s |
| 12 steps | 11.2–9.6 | 882 | 993 (15.2) | 9,744; 11,411 (12.2) | 54.3 s |
| 20 steps | 9.6–12.9 | 955 | 920 (13.6) | 12,239; 13,906 (14.3) | 54.0 s |
| none after a failure (the default) | 12.5–4.0 | 770 | 1,105 (16.0) | 5,251; 6,918 (6.9) | 48.0 s |
| 4 more after a failure | 4.0–4.8 | 840 | 1,035 (14.9) | 7,085; 8,752 (8.9) | 48.8 s |
| 8 more | 4.8–9.0 | 877 | 998 (15.1) | 8,161; 9,828 (10.6) | 52.4 s |
| 16 more | 9.0–5.6 | 917 | 958 (13.8) | 8,887; 10,554 (10.7) | 49.8 s |

**Reading.** Every option saved fewer seconds of failed factorisations (0.8–3.1 s) than its extra solves cost (2.0–7.1 s). The bound converges slowly where it matters (near-singular stiffnesses at contact changes), and on the card a step is a tenth of a failed factorisation, so the steps to rule out one rung cost about as much as the rung. **The defaults stay SOLVE2's** (four steps, none after a failure); the knobs remain for measurement. **(judgement)** Fewer failed tries would need a cheaper bound (the steps' products and solves kept on the card without the round trips, or a block of vectors at once) or a ladder that starts where the last one ended, which changes the path and would need its own A/B; cuDSS has no early exit on a negative pivot.

## 3. The held planes and pressure updates (task 2, first)

Of their 27.9 s, 9.0 s was the energy before and after each update, taken by evaluating the whole system (105 times), and most of the rest the contact gaps, read point by point on one thread.

- **The update's energy from the contact terms alone** (`coupled.rs`, `update_energy`): the energy before and after a plane is held or a pressure updated only feeds the ledger's augmentation line, and only the contact terms' energies change between the two; on the CUDA back end it is now the sum of the obstacle and body contact terms' own energies at the shape. `KENOMA_UPDATE_ENERGY=whole` keeps the whole evaluation; without `cuda` the whole evaluation is always used, so **the CPU path is unchanged**.
- **The gaps in parallel, in order**: the mesh contact's unfrozen readings (`mesh_contact.rs`), the obstacle term's gaps (`contact.rs`) and each pair's freeze in `take_planes` and the pressure update (`coupled.rs`, `each_apart`) run on the threads, every result in its own place; the arithmetic of each is unchanged, so their bits are.

Measured (`p0` against `p4`, load 4.1–4.3 against 5.5–7.0): planes **12.9 → 2.6 s**, pressure updates **15.0 → 2.5 s**; the 12 steps 128.8 → 113.8 s, the whole run 243.5 → 218.4 s. The 28 state files are the base's byte for byte except one figure: the augmentation's energy in the ledger line (`pressure updates 1.5688826188106416e1` → `…423e1`, 6 × 10⁻¹⁵ relative), which is the same quantity summed over fewer terms; the path, iterations, angles and moments are the same bits.

## 4. The contact plan's copies and the matrix plan (tasks 2 and 3)

**Only the span that changed is copied** (`biomech_cuda/src/gpu/contact.rs`, `Mirror::set`). The contact state keeps each of its lists on the host beside the device's copy and copied a list whole whenever it differed from the last. GPU7's merged plan changes only the rows its changed items reach, but its lists were copied whole 1,683 times each. Now the span between the first and the last value that differ *to the bit* is copied (the whole list when the buffer must grow), so the device holds exactly what a whole copy would have left; the test for "unchanged" is the old one, so the device's contents are the old code's in every case. New test `a_mirror_copies_only_what_changed_and_holds_the_list` (on the card: spans, a zero's sign, shorter and longer lists).

Measured (`p6` against `p4`, setup and 12 steps, 28 of 28 state files byte for byte): the plan's blocks' nodes and coefficients **14.0 → 8.0 GB**; **all copies up 45.6 → 38.0 GB** (87,443 → 86,962 copies; the count falls only where a list is now equal to the bit). The wall time this saves is small (the copies are of pageable memory at several GB/s, about a second over the run) **(judgement)**. Moving the plan's making to the card (task 3) was not done: the host merges a plan in 3–4 ms and the merging overlaps the bricks' kernels, so the card would gain little until the kernels themselves are shorter **(judgement)**.

**A system's matrix plan kept: measured, not kept.** Each new system (a search, a held plane, a pressure update) made its full pattern, its reduction to the unknowns and the device's plan afresh: 70 set-ups in 9.5–12.1 s on the setup and 12 steps, about 150 ms each (full pattern 2.9 s, reduction 3.3 s, the device's plan 1.1 s, `p6`). A plan kept with what decides it (the node count, the groups of coupled nodes and the tied nodes) and given to a later system with the same three was built and measured: **3 of the 70 systems matched** (the contact terms' couplings change between searches), and keeping it, which copies the patterns, cost 3.1 s against about 0.4 s saved. It was removed. **(judgement)** The full pattern could instead be made from a kept pattern of the bodies with the terms' couplings merged in; not built.

**The device evaluation's other host parts** (`p6`, 6,208 evaluations with the points): the points' kernel and its copies 2.1 s; the fibre laws' inputs 0.8 s; the volume laws 0.9 s; the Prony term's scaled fibre laws 1.5 s; the wait for the responses after the contact plan 4.0 s. None is large enough alone to repay moving it; the largest copies left are the Prony and viscosity responses fetched for the host's node sums (5.8 and 5.3 GB back) and the Prony scaled laws sent up (5.5 GB), which a device sum in the host's order (as GPU3 did for the bricks) and the scaling on the card would remove **(judgement; not built)**.

## 5. Speed before and after

**Paired runs, one after the other** (`target/gpu8/ab.sh`: GPU7's code with this lane's counters, then this lane's final code, twice; setup and 12 steps). Every "after" run wrote the 28 state files of `p2`/`p4` byte for byte; every "before" run differs from them only in the augmentation energy's last digits (section 3). Step 12 at 18.907173°, 4.032849 N·m in all.

| Run | Load (start, end) | The 12 steps | Whole run |
|---|---|---|---|
| before 1 | 7.5, **37.6** | 248.2 s | 402.2 s |
| after 1 | 37.6, 11.3 | 134.8 s | 280.3 s |
| before 2 | 11.3, 9.9 | 137.8 s | 251.1 s |
| after 2 | 9.9, 9.1 | 139.9 s | 248.4 s |
| `p0` (before, instrumented), earlier | 4.1, 4.3 | 128.8 s | 243.5 s |
| `p4` (the host phases' changes), after it | 5.5, 7.0 | 113.8 s | 218.4 s |

The first pair ran while another project's build took the machine to a load of 37, and is not a comparison. **Where the run's time goes, per Newton iteration** (whole run, 1,572 iterations; GPU7 section 8's rows):

| Part | Before (`ab-before2`) | After (`ab-after2`) | Before (`p0`) | After the host phases (`p4`) |
|---|---|---|---|---|
| Whole run | 251.1 s (159.7 ms) | 248.4 s (158.0 ms) | 243.5 s (154.9 ms) | 218.4 s (138.9 ms) |
| All kernels on the card (device time) | 61.4 s (39.1 ms) | 60.5 s (38.5 ms) | 63.0 s (40.1 ms) | 57.5 s (36.6 ms) |
| cuDSS analyses | 18.9 s (12.0 ms) | 19.6 s (12.4 ms) | 19.7 s (12.5 ms) | 16.7 s (10.6 ms) |
| cuDSS factorisations | 43.1 s (27.4 ms) | 42.9 s (27.3 ms) | 44.6 s (28.4 ms) | 41.3 s (26.3 ms) |
| — of them not positive definite | 16.7 s (10.6 ms) | 16.6 s (10.6 ms) | 17.3 s (11.0 ms) | 16.0 s (10.2 ms) |
| cuDSS solves | 7.4 s (4.7 ms) | 7.4 s (4.7 ms) | 7.6 s (4.9 ms) | 6.9 s (4.4 ms) |
| Host: held planes | 11.0 s (7.0 ms) | **3.5 s (2.2 ms)** | 12.9 s (8.2 ms) | **2.6 s (1.6 ms)** |
| Host: pressure updates | 17.7 s (11.2 ms) | **3.6 s (2.3 ms)** | 15.0 s (9.5 ms) | **2.5 s (1.6 ms)** |
| Host: the work before the responses | 16.1 s (10.2 ms) | 16.0 s (10.2 ms) | 15.5 s (9.9 ms) | 14.3 s (9.1 ms) |
| Host: the terms and sums | 10.7 s (6.8 ms) | 11.9 s (7.6 ms) | 9.6 s (6.1 ms) | 10.4 s (6.6 ms) |
| Host: contact plans (overlapped with the kernels) | 13.0 s (8.3 ms) | 12.6 s (8.0 ms) | 11.2 s (7.2 ms) | 10.4 s (6.6 ms) |
| Mean utilisation of the card | 60 % | 60 % | 67 % | 59 % |

**Transfers** (whole run): before, **88,889 copies up, 46.9 GB; 82,437 back, 24.1 GB**; after, **86,962 up, 38.0 GB; 81,393 back, 23.8 GB** (the 105 whole evaluations of the update energies no longer made, and the contact plan's spans).

**Reading of 10 December (judgement).** The held planes and pressure updates fell from 28–29 s (53 s at the load of 37) to 5–7 s in all three comparisons, the other parts within their run-to-run scatter. On the wall clock that showed as 25 s of the whole run between `p0` and `p4` (load 4–7) but as 2.7 s in the second pair (load 9–11), whose searches took 14 s longer after than before with no part of theirs changed. A single pair could not resolve it.

### 5.1 Interleaved pairs (11 December)

Since a quiet machine could not be had (another repository's builds, load 6–16), the two binaries were run interleaved, before then after, three pairs, one after the other (`tools/research/gpu8/interleaved.sh`, `paired.py`; 12:08–12:35). Each run's load and the card's other users (`nvidia-smi --query-compute-apps`) were recorded. From the second pair on, another program (`voxel_sphere_wake`, three processes, about 0.5 GB each) shared the card. Every after run wrote `p2`'s 28 state files byte for byte; every before run wrote `ab-before2`'s; the two sides differ only in the augmentation energy's last digits. Step 12 at 18.907173°, 4.032849 N·m in all six.

| Pair | Load before (start, end) | Load after | The 12 steps, before; after | Ratio | Whole run, before; after | Ratio |
|---|---|---|---|---|---|---|
| 1 | 8.5, 6.8 | 6.8, 16.2 | 127.1; 129.1 s | 1.016 | 258.0; 254.0 s | 0.984 |
| 2 (card shared) | 16.2, 12.7 | 12.7, 8.0 | 180.1; 127.5 s | 0.708 | 313.4; 261.9 s | 0.836 |
| 3 (card shared) | 8.0, 5.9 | 5.9, 11.3 | 139.5; 132.9 s | 0.953 | 260.2; 244.4 s | 0.939 |
| **Median ratio** | | | | **0.953** | | **0.939** |

The medians over the six runs of the parts the load moves least:

| Part (whole run, median of three) | Before | After |
|---|---|---|
| All kernels on the card (device time) | 61.2 s | 61.1 s |
| cuDSS analyses; factorisations (of them failed); solves | 20.9; 43.4 (16.8); 7.7 s | 21.8; 43.3 (16.8); 7.7 s |
| Host: held planes; pressure updates | **11.3; 18.3 s** | **3.6; 3.9 s** |
| Host: the work before the responses; the terms and sums; contact plans | 16.4; 14.5; 14.1 s | 15.7; 13.2; 13.4 s |
| The whole run; the 12 steps | 260.2; 139.5 s | 254.0; 129.1 s |

**Verdict (measured; judgement on its size).** The device's own times are the same on both sides to within 2 %, as they should be on an unchanged path. The planes and pressure updates fell by 22 s, 8–9 % of a run. The median paired ratio, **0.94 for the whole run and 0.95 for the 12 steps**, agrees with that. The scatter is large: pair 1 showed 2 % slower in the 12 steps with the after run's load rising to 16, and pair 2's before run sat at load 16. **The round's gain is about 5–8 % of the setup and 12 steps, consistent across the phases' clocks and the median of the pairs; no other part changed.** The failed factorisations are unchanged (section 2).

## 6. The whole curl

**These are 10 December's figures, from one run at load 13–22; on the owner's instruction (11 December) no whole curl was run again, and the speed verdict rests on section 5.1's sampled pairs.** One whole default curl on the card with this lane's final code (`tissue_lift.rs measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,ledger`, `tools/research/gpu8/curl.sh`; 10 December 14:18–15:10, cap 1 h, **load 13–22**, another project's builds and runs alongside). The CPU path is byte for byte unchanged (section 7), so the CPU curl was not run again and `elbow-curl.kenrun` was not re-recorded; the comparison is against that recording, GPU7's CPU curl.

| | CPU, GPU7 (the committed recording) | GPU, GPU7 | **GPU, GPU8** |
|---|---|---|---|
| Claim | MET: peak 110.0°, end 0.01° off | MET: peak 110.0°, end 0.05° off | **MET**: peak 110.0°; the claim's line "ends within 0.0° of 110°" (its last frame 0.044° above the CPU's) |
| Contact (1 mm each): into bone; kept pairs; surfaces | 0.40; 0.75; 0.82 mm | 0.40; 0.73; 0.81 mm | 0.40; 0.73; 0.81 mm |
| Work on the skeleton, unaccounted | −0.0002 J | −0.0002 J | −0.0002 J |
| Ledger residual | −0.461 J | −0.607 J | −0.607 J |
| Fibres delivered; fibres − (work + stored) | 14.097; +1.245 J | 13.958; +1.350 J | 13.958; +1.350 J |
| Curl's iterations; shifted tried (failed) | 14,984; | 14,113; 20,651 (7,858) | **14,113; 20,651 (7,858)** |
| Curl's steps; whole run | 9,711 s; 10,390 s | 2,257 s; 2,367 s | **2,972 s; 3,101 s** |

Against the CPU's recording (`tools/research/gpu1/compare_curls.py`, `tools/research/p20/curl_band.py diff`): angle 0.438°, joint moment 0.497 N·m, pull 36.8 N, activation 0.051, surface 28.1 mm; the hold's end +0.035°, +0.032 N·m. These are GPU7's GPU figures to every printed digit.

**Accuracy (measured, with a judgement).** The card's curl took the same path as GPU7's: the same iterations and shifts, the same work balance and ledger, the same differences from the CPU. Every change of this lane leaves the path's bits alone (sections 2–4); the one figure that changes, the augmentation energy, is in the ledger's last digits only. So GPU7's verdict stands unchanged: the claim and every contact check met, within the CPU's measured run-to-run spread except the largest surface difference (28.1 against 23.5 mm), the short head of biceps during the move (GPU7, section 1.1; judgement there: path scatter, not a defect of the card).

**Speed (measured; judgement on the load).** The curl's steps took 2,972 s against GPU7's 2,257 s, 211 against 160 ms an iteration: **slower on the wall clock**, at a load of 13–22 against GPU7's 3–12. Every part the lane did not touch slowed with it, and the parts it changed fell:

| Whole curl (the same 14,113 iterations and setup) | GPU7 (load 3–12) | GPU8 (load 13–22) |
|---|---|---|
| All kernels on the card (device time) | 566 s | 700 s |
| cuDSS: analyses; factorisations; solves | 135; 384; 61 s | 234; 509; 73 s |
| — of the factorisations not positive definite | | 9,930 in 189 s |
| Host: held planes; pressure updates | **109; 166 s** | **52; 49 s** |
| Host: the work before the responses; the terms and sums; contact plans | 147; 96; 104 s | 168; 135; 112 s |
| Mean utilisation of the card | 52 % | 72 % |
| Copies up; back | | 776,602, 344.9 GB; 738,692, 221.7 GB |

The device's own clocks (kernels 24 % longer, cuDSS 33 %) show the card itself was slower during this run, not only the host. The utilisation monitor reads the whole card's use, and another program may have used it. **(judgement)** Scaled by the untouched parts, the planes and updates' 174 s saving is worth about 7 % of the curl; it could not be shown on the wall clock at this load. A repeat at GPU7's load would settle it; not run.

## 7. Tests and checks

11 December, on this lane's code with the feature branch at `78144782` merged (the same tree as `bb85cbbb`):

- **Workspace, no `cuda` feature** (`measure`, `biomech/parallel`; load 14–21): **1,613 passed, 82 failed, 160 ignored**, GPU7's counts.
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`** (`biomech/parallel,biomech/cuda,kenoma_desktop/cuda`; load 9–17): **1,625 passed, 82 failed, 160 ignored**. That is GPU7's 1,624 and the new mirror test. The 82 failures are the same tests by name in both runs (`target/gpu8/ws-off.failed`, `ws-cuda.failed`): the base's measured comparisons and chapter-number tests, as GPU7 listed. No test was changed and no window re-pinned.
- **The lane's own tests on the card:** `tissue_cuda_bricks.rs` 6, `tissue_cuda_contact.rs` 2, `tissue_cuda_outside.rs` 1, and the new `a_mirror_copies_only_what_changed_and_holds_the_list` (`biomech_cuda`, unit), all passing. Without a device the new test says so and passes, as the others do; CI runs no simulator test.
- **Byte for byte:**
  - the CPU's setup and 12 steps against GPU7's binary, 28 of 28 files (section 3);
  - every GPU run of this lane's later builds against `p2`, 28 of 28, 16 runs, the final code's five among them (sections 2, 4, 5);
  - every before run against the others.
- **Clippy** (`-D warnings`, `--all-targets`): the first run found two lints in this lane's code, both now fixed. `KENOMA_UPDATE_ENERGY`'s constant was dead without `cuda`; it is now behind the feature. `ok_or_else` became `ok_or` in the mirror. After the fixes the workspace without features is clean, and so are `biomech`, `biomech_cuda`, `biomech_arm` and `kenoma_desktop` with `biomech/cuda,biomech/parallel,kenoma_desktop/cuda`. Neither fix changes what runs (the mirror test passes again); the workspace tests ran before them.
- **Other checks:**
  - `cargo check -p biomech --target wasm32-unknown-unknown` is clean.
  - `arm_builder --check` and `--volume --check` pass.
  - `python3 tools/book/sources.py check`: 2,679 sources ok.
  - `./book/build.sh` built with the main checkout's `.tools/cargo/bin` on `PATH`. The worktree's default `wasm-bindgen` 0.2.108 does not match the lock's 0.2.129, so the first try stopped there. It gave the base's three warnings.
  - `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- **Not run, on the owner's instruction:** a second whole curl on either back end. The CPU curl was not needed: the CPU path is unchanged.

## 8. Sources

No model value and no source added. The Rayleigh-quotient bound and LOBPCG are SOLVE2's (`knyazev-2001`), in `reference/sources/solver-performance.toml`.
