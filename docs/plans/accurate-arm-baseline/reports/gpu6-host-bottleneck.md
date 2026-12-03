# GPU6: the host's serial work in a GPU iteration, and the fascia's slides on the device

Lane GPU6, 2026-12-03, on branch `worktree-agent-ac0126148a97e7ce3` from `feature/accurate-arm-baseline` at `59b44582` (tissue round 25), merged with the base at GPU5 and W10. The owner's goal: a CUDA solver about ten times the CPU's speed with the same results or better. The brief: profile the host's serial path in a GPU iteration, move `SharedInterface` onto the device (or parallelise it on the host), cut the other host-serial work, and measure.

**Labels.** *Measured* numbers come from this lane's runs (logs and utilisation samples in the worktree's `target/gpu6/`, not committed). **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** CPU limit; NVIDIA GeForce RTX 5090 Laptop GPU (compute capability 12.0, 24 GB), CUDA 13.2 libraries from the main checkout's `.tools/cuda-13.2`. Every run: `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, cargo `-j 2`, one build, test or run at a time, each capped by `timeout`. The machine was shared with another repository's builds and lane SOLVE2 (load 5–14 on 24 threads); costs are compared by counts and per-phase times.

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

**Which interfaces.** The nine `SharedInterface` terms an evaluation are not the filler's tethers (those run on the device since GPU4) but **the deep fascia's slides** (`tissue_fascia.rs`, `CoupledTissue::add_slide`): its nodes held without friction against each muscle they lie on (`InterfaceLaw::Touching`, on held pairings renewed at the start of each solve) and bonded where the fascia is attached (`InterfaceLaw::Bonded`). A bonded slide has no held pairings, so on the host each of its evaluations builds the muscle's surface tree and winding tree and finds every point's closest point, only to add zero forces through it: the bond acts through the anchor alone. (GPU5's report and the book's `back-ends.md` call them "the sliding and bonded interfaces between muscles"; they are the fascia's.)
