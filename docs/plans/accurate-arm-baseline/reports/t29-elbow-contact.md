# T29: what presses on the bodies as the elbow closes (front and back)

Tissue round T29 ran on 14 December 2026, on branch `worktree-agent-a0d6bf6efa6890dfb` from `feature/accurate-arm-baseline` at `d7f4680c` (T28 and F1 merged).

**Labels.** *Measured* numbers come from this round's runs; logs are in the worktree's `target/t29/` (not committed); scripts and job lists are in `tools/research/t29/`. *Derived* numbers are computed from measured ones by a stated rule. **(judgement)** marks a reading no single number decides.

**Machine.** Intel Core Ultra 9 275HX at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU. Samples ran on the card (`KENOMA_SOLVER=cuda`), `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile, each capped by `timeout`; builds under `/tmp/kenoma-build.lock` with cargo `-j 2`. The machine was shared with other repositories, so wall times are not compared.

## Status (kept current while the round runs)

- Built: term-by-term moments (`CoupledTissue::term_moments`), `MuscleContact::NearExcept`, `SOLVER_DROP_PAIRS`, `TISSUE_FASCIA` and `SOLVER_SAMPLE_TERMS` in `solver_cost.rs` (commit `843d365a`).
- Measured: base110 (T28's b110 again, reproduced to 4 digits); the drop batch (`jobs-drops.txt`) running.
- Not yet: triceps at 120°, biceps TURN report, the fix, Murray under both fills, A/B pairs, checks, book, ledger.

## 1. Separating the cause in the whole arm (measured)

### 1.1 How the whole arm is built with pairs left out

`MuscleContact::NearExcept(pairs)` keeps apart every pair the default keeps and leaves out the named ones, with any law of their own (the filler's tethers). The brief named `MuscleContact::Between`, as the six-flexor test uses; in the whole arm it is not like for like: with the fascia on (the default), the default keeps **every** pair of the arm's bodies apart (tissue round 18: the sleeve presses bodies together that lie more than a cube apart as built), while `Between` keeps only named pairs that lie within a cube as built. With nothing left out `NearExcept` builds exactly the default's pairs.

### 1.2 The base, term by term (110°, the curl's hold activations at 1.70 s, settled)

`SOLVER_SAMPLE=move:110:1.70`, `SOLVER_SAMPLE_SETTLE=12:0.05`, `SOLVER_SAMPLE_SCALES=0.05`, `TISSUE_PATH=near`, with `SOLVER_SAMPLE_TERMS` (job `base110`). It reproduces T28's b110 to every printed digit: unsettled 2.3058 N·m, settled **6.3482 N·m**, lines 25.6804 N·m, brachialis pulling 191.99 N; nearly relaxed −2.0783 N·m with brachialis pressing on its attachments with 105.57 N.

`CoupledTissue::term_moments` splits what acts on each body into its terms: the force each term applies to the body's own nodes, its moment about the elbow's axis, and the bindings' reactions by link. On a body in balance the entries sum to about zero (brachialis +0.37 N·m of entries of up to 4.6 N·m: the static evaluation leaves out the step's history). A contact's moment on one body is not by itself a share of the elbow moment (it is passed between bodies), but where a contact's force goes is read directly.

What presses on brachialis at 110° (measured, newtons on its nodes):

| Term | Curl's hold (×1) | Nearly relaxed (×0.05) |
|---|---|---|
| **pronator teres on brachialis** | **173.5 N** (7 points, 0.00 mm deep) | **110.6 N** (3 points) |
| brachialis on brachioradialis; brachioradialis on brachialis | 59.3; 21.4 N | 4.4; 1.0 N |
| biceps long on brachialis; brachialis on biceps long | 25.1; 4.9 N | 3.1; 0.6 N |
| brachialis on the medial head; the lateral head on brachialis | 6.4; 1.9 N | 1.5; 0.4 N |
| the humerus (contact) | 31.7 N | 4.3 N |
| the fascia's sleeve | 4.7 N | 0.6 N |
| the filler's tethers (biceps long, brachioradialis) | 0.45, 0.09 N | 0.45, 0.08 N |
| its binding on the humerus; on the ulna | 202.2; 183.1 N | 12.8; **102.8 N** |

- **Pronator teres is what presses on brachialis**: 173.5 N while it pulls its own insertion with only 30.1 N, and nearly relaxed 110.6 N, which is the relaxed push T28 found (brachialis's ulnar binding takes 102.8 N; T28's 105.6 N). Pronator teres passes the force to its own binding on the humerus (188.9 N there, −3.05 N·m), so it acts as a strut held at its bound origin, not as a cord (a cord wrapped over brachialis with 30 N of tension could press with at most twice that).
- Brachioradialis presses less (59.3 + 21.4 N) and biceps 25.1 N; the fascia's sleeve 4.7 N and the filler's tethers under 0.5 N.
