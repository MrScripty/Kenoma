# P16: what the iterations begun below 1 N are

Round P16, 2026-11-17, on branch `worktree-agent-a5d26d27408b047a3` (from `feature/accurate-arm-baseline` at `bf8882f0`, with P11's branch `worktree-agent-a729c59fbfd235d86` merged: base `a35ed296`).

**Labels.** "Measured" numbers come from this round's runs. Logs, the iteration records (CSV) and recordings are in the session's scratch directory (`p16/`), not committed. **(judgement)** marks a reading that no single number states. The machine's load average was 10–17 on 24 threads. Wall times are given for the record; the comparisons rest on counts and on P3's modelled time (an assembly 47 ms, a positive stiffness 32 ms, a line-search trial 14 ms, a factorisation 15 ms, an analysis 37 ms).

## Summary

- **Built, changes no result:** `TISSUE_PATH=near` records every Newton iteration and every search: where the search began (the first solve of a step, an update of the contact pressures, a repairing of the interfaces, a halving of the bound nodes' move), the step's kind, its length, the line search's trials, `gᵀd`, `dᵀKd` with the exact stiffness, the potential and its change, the force before and after, which node carries the largest force, its lumped volume, whether a contact point switched (with `switching`), and **how far the shape still is from where the search ended**. With all toggles off, and with `near` on, the setup and 12 steps write the 28 state files of the base byte for byte, and `ncg,lm=100,near` gives exactly P11's whole-curl counts (5,782 iterations, 2,543 below 1 N, 901 positive steps). The whole curl with every toggle off writes the committed recording byte for byte (section 5).
- **What the iterations below 1 N are (whole 2 kg curl, `ncg,lm=100`, 2,543 of them).** They are not near the balance. At the median such iteration the shape is still **1.7 mm** from where its search ends (90th percentile 9.0 mm; 67 % more than 1 mm away). The steps there are full or nearly full Newton steps of the shifted stiffness, and the quadratic model of the energy along them is accurate (actual over predicted change: median 0.97). But each step moves a node by 0.1–2 mm for less than 1 N (median compliance 4.4 mm/N), and **the force after a full step grows with the step's length**: a median contraction of 0.05 for steps under 0.1 mm, 0.13 for 0.1–0.3 mm, 0.47 for 0.3–1 mm and **1.7 (the force rises)** above 1 mm. Soft directions (a few hundred N/m, against the bricks' bulk stiffness of about 8 × 10⁵ N/m) carry the search through mm of motion in a force range where the stiff, nonlinear terms make the linearised force wrong by as much as the force itself (judgement from these numbers).
- **Shares of the 2,543 (whole curl)**, by what the step before each did:

  | Cause | Iterations | Share |
  |---|---|---|
  | entering: the first iterate of a search below 1 N | 579 | 23 % |
  | a fast step (force cut tenfold) not yet at 10 mN | 159 | 6 % |
  | a contact point switched over the step before | 294 | 12 % |
  | the step before was cut by the line search | 412 | 16 % |
  | the step before came from the positive stiffness | 14 | 1 % |
  | a full Newton step raised the force, no switch | 432 | 17 % |
  | a full Newton step cut the force only by 0.1–1, no switch | 653 | 26 % |

  By origin: 63 % in a step's first search, **33 % in searches of a halved move** (83 searches that follow a failed first search), 4 % after pressure updates.
- **What the brief's candidates contribute:**
  - pressure and augmentation updates restarting the search: **4 %** (19 restarts in the whole curl; none begins below 1 N);
  - line-search acceptance at round-off: **0**. No near-balance step was accepted by the slope test, and no predicted or actual change fell below the potential's resolution (median Newton decrement ½|gᵀd| = 4.9 µJ against a resolution of 3 pJ);
  - tolerance definitions: an energy test (½|gᵀd| < 1 µJ) would have stopped 26 % of the iterations earlier, a step test (largest step < 1 µm) none, a Euclidean force test (< 0.05 N) 23 %. But the shapes there are still mm from the end;
  - contact-set or plane renewals: switching within searches 12 % (above); plane renewals come only with the pressure updates (4 %);
  - activation and controller updates between solves: they only set each step's first search, which begins at a median 10 N, above 1 N;
  - the coupling with the skeleton: the skeleton is explicit (one tissue solve per step, `motion.rs`), so no rigid-body unknown is in the Newton system. It enters through the bound nodes' move: **830 near-balance iterations (33 %) are in the 83 halved searches** that follow first searches that failed (their first iterates begin at a median 9 × 10¹⁴ N, nearly inverted bricks);
  - the largest force sits on a node of under a quarter of the mean lumped volume (a partly filled surface cube) in 42 % of the iterations, and in brachioradialis (33 %) and ECRL (14 %) most often.
- **Toggles built (all off by default):** `loose=F` (inexact augmented Lagrangian), `estop=E` (energy test near the balance), `merit` (the forces' sum of squares as a second line-search test), `exact-near` (with `lm`, the exact stiffness first below 1 N), `stretch` (a shifted or positive step lengthened to the exact model's minimum). Results on the 12 steps with `ncg,lm=100` (section 4): **`merit` fails** (the first balance does not converge in 400 iterations); `exact-near`, `stretch` and `exact-near,stretch` take as many or more iterations; `loose=0.1` doubles the turning's searches; **`estop=1e-6` is the only gain**: 0.69 of the turning's and 0.97 of the 12 steps' modelled time.
- **Whole curl with `ncg,lm=100,estop=1e-6`** (section 5): 4,257 iterations against `ncg,lm=100`'s 5,782 (1,963 below 1 N against 2,543); modelled 0.78 of `ncg,lm=100`'s time and **0.73 of off's**, wall 0.82 and 0.85 (run one after another); MET; **within the I46 tolerances** of off (0.046°, 0.086 N·m, 1.0 N) and of `ncg,lm=100` (0.107°, 3.4 N). It stops 305 of 454 searches with a largest force of median 63 mN, at most 0.76 N, instead of 10 mN.
- **Bit-exact off over the whole curl:** the frames are byte for byte the committed recording's (only the header differs, P12's version 2 with the load).
- **Recommendation (judgement):** the near-balance iterations are the cost of soft, nonlinear directions, not of a solver defect that a test or line search removes. Reducing them needs either a better-scaled problem (the soft modes of partly filled cubes, the halved searches) or a convergence test the owner accepts as physically sufficient (section 6).

## 1. What was built

Module `biomech::tissue::near_balance` (new); `PathOptions::near: NearBalanceOptions`; parsed in `crates/biomech_arm/tests/common/solver.rs`.

| `TISSUE_PATH` item | Field | What it does |
|---|---|---|
| `near` | `observe` | Records each iteration ([`IterationRecord`]) and search ([`SearchRecord`]); `NEAR_BALANCE_CSV` names a file the records are appended to. A summary is printed after each phase of `solver_cost.rs` and after the curl in `tissue_lift.rs`. Changes no result |
| `loose=F` | `loose_updates` | Every search of a solve to F N instead of 10 mN, then one more search to 10 mN from the shape reached (origin `Polish`): an inexact augmented Lagrangian |
| `estop=E` | `energy_stop` | Below 1 N, stop a search (without the step) when a step of the exact or shifted stiffness promises less than E J (−½ gᵀd) |
| `merit` | `force_merit` | Below 1 N, a Newton or shifted step must also lower the free forces' sum of squares by the Armijo fraction, halving up to 40 times; then the ordinary line search |
| `exact-near` | `exact_first` | With `lm=` or `ptc=`, try the exact stiffness first below 1 N, the shifted one only if it fails to factorise |
| `stretch` | `stretch` | Below 1 N, lengthen a shifted or positive step to the minimum of the exact stiffness's quadratic model along it, −gᵀd / dᵀKd, at most fourfold |

Shared files edited (small): `newton.rs` (the hooks, the energy test, `merit_line_search`, `exact_first`, `stretch`), `coupled.rs` (the search origin set before each `solve_groups` and in `carry`; `solve_augmented` wraps the former body, now `solve_augmented_to`, for `loose`), `semismooth.rs` (`observe` returns whether a reading switched), `system.rs` (`body_offsets`), `solver_cost.rs` and `tissue_lift.rs` (the summary lines).

Records of searches that end in an error (a brick inverted in an assembly) are lost: the counters' 541 searches of the curl include 83 such failed first searches, whose iterations the counters do not count either.

## 2. Bit-exactness

- **Off.** The setup and 12 steps (`solver_cost.rs`, `SOLVER_DUMP`) with the base binary (`a35ed296`) and with this round's, every toggle off: 28 of 28 files byte for byte.
- **`near,switching`** on the default path: 28 of 28 byte for byte against the base. **`ncg,lm=100,near,switching`** against `ncg,lm=100`: 28 of 28.
- **Whole curl with `ncg,lm=100,near,switching`:** the counts are P11's exactly: 541 searches, 5,782 iterations, 2,543 below 1 N, 901 positive steps, 10,623 shifted tried, 12,159 line-search trials. MET, 110.1°, 915 s.
- **Whole curl, every toggle off:** counts identical to P11's off (535 searches, 5,357 iterations, 3,920 positive steps), and the recording's frames byte for byte the committed `elbow-curl.kenrun`'s (section 5, note 1).
- Unit tests: `near_balance.rs` (origin codes, the merit test); `tests/tissue_extension.rs`'s twisted bar now also checks `near` bit for bit and `merit`, `stretch`, `exact-near` (with `lm=1`) reaching the bar's single balance (limit 100 nm).

## 3. The causes, measured

### 3.1 Shares (by what the step before each iteration did)

Mutually exclusive, in this order: entering (no earlier iterate below 1 N in the search); a fast step (force after < 0.1 of before); a contact switched over the step before; the step before was cut; it came from the positive stiffness; a full Newton step that raised the force; one that cut it by 0.1–1. "Distance" is the largest node's distance from where its search ended, median.

| Cause | off, setup + 12 steps (311) | `ncg,lm=100`, setup + 12 steps (237) | `ncg,lm=100`, 12 steps (71) | `ncg,lm=100`, whole curl (2,543) | distance (curl) |
|---|---|---|---|---|---|
| entering | 15 % | 30 % | 30 % | 23 % | 2.6 mm |
| fast, not yet at 10 mN | 3 % | 5 % | 4 % | 6 % | 1.9 mm |
| contact switched | 12 % | 22 % | 28 % | 12 % | 1.4 mm |
| step cut by the line search | 20 % | 12 % | 1 % | 16 % | 2.1 mm |
| positive stiffness | 26 % | 3 % | 0 % | 1 % | 2.5 mm |
| full step raised the force | 9 % | 12 % | 15 % | 17 % | 0.6 mm |
| full step, 0.1–1 | 15 % | 16 % | 21 % | 26 % | 1.7 mm |
| **by origin:** first search / after an update / halved move | 60 / 12 / 28 % | 62 / 14 / 24 % | 83 / 11 / 6 % | 63 / 4 / 33 % | |

The "entering" and "fast" rows are what a quadratically converging Newton method would need anyway: about 29 % of the whole curl's 2,543. The rest, 71 %, are steps that left the force where it was or raised it.

### 3.2 The steps

Whole curl, `ncg,lm=100`, iterations begun below 1 N:
- 98 % shifted (`lm`) steps, 2 % positive steps improved by CG; 21 % cut by the line search (1.45 trials a step);
- 37 % followed by a larger force, 19 % of those with a contact switch; 31 % of full steps followed by a larger force;
- actual change of the potential over the exact model's prediction: 10 % 0.46, median 0.97, 90 % 1.05;
- **the length of the step decides the contraction** (full Newton or shifted steps, by the largest node move):

  | largest move in the step | steps | force after / before (median) | force rose |
  |---|---|---|---|
  | under 0.1 mm | 144 | 0.053 | 6 |
  | 0.1–0.3 mm | 498 | 0.125 | 34 |
  | 0.3–1 mm | 832 | 0.47 | 243 |
  | over 1 mm | 518 | 1.7 | 333 |

  On the 12 steps a regression of log(force after) on log(step) and log(force before) gives an exponent of 0.6 (off) and 1.5 (`ncg,lm=100`) on the step, R² 0.40 and 0.60: between the first power of a kink (contact) and the second of a smooth nonlinearity (judgement).
- the largest step over the largest force: 10 % 0.36, median 4.4, 90 % 48 mm/N.

### 3.3 The potential's resolution

The median potential is 2.7 J, so its resolution (10⁻¹² of it) is 3 pJ. The median Newton decrement ½|gᵀd| is 4.9 µJ (10 % 0.26 µJ). No step below 1 N had a predicted or actual change under the resolution, and none was accepted by the slope test rather than the potential. **Round-off plays no part.**

### 3.4 Other tests

Iterations below 1 N that follow the first iterate at which another test would have stopped the search (whole curl):

| Test | Iterations after it | Share |
|---|---|---|
| ½|gᵀd| < 1 µJ | 670 | 26 % |
| ½|gᵀd| < 0.1 µJ | 107 | 4 % |
| ½|gᵀd| < 10 nJ | 6 | 0 % |
| largest step < 1 µm | 0 | 0 % |
| Euclidean force < 0.1 N / 0.05 N / 0.02 N | 1,027 / 579 / 39 | 40 / 23 / 2 % |
| largest force < 0.1 N / 0.05 N / 0.02 N | 1,590 / 1,176 / 584 | 63 / 46 / 23 % |

A step test is never met: the steps stay above 1 µm to the end (the last steps of a search still move 0.04–0.07 mm). The force test is the binding one.

### 3.5 Where the largest force sits

- On a node of under a quarter of the mean lumped volume in 42 % of the iterations (median 0.50 of the mean): the partly filled cubes of the bodies' surfaces.
- On the same node as the iteration before in 43 %.
- By body (curl): brachioradialis 829, biceps long head 377, ECRL 361, brachialis 288, biceps short head 259, triceps lateral 165, pronator teres 117, triceps medial 109, triceps long 38. On the 12 steps with the default path ECRL alone had 78 of 132, one search of the 12 steps 46 iterations below 1 N creeping with constant Newton decrements of 2–5 µJ and steps of 0.2–0.6 mm.
- The largest force is concentrated: largest over Euclidean norm median 0.43.

### 3.6 The skeleton, the controller and the updates

- `TissueElbow::part` → `Drive::step` (`motion.rs`): the skeleton is advanced explicitly around one tissue solve per step (velocity Verlet with the tissue's load at the predicted pose). No rigid-body unknown is in the Newton system, and the activations and pose are fixed within a solve. They set each step's first search: its first iterate begins at a median 10.3 N (whole curl), never below 1 N.
- **Halved moves:** 83 of the curl's first searches fail (a brick turned inside out, or 400 iterations), and the bound nodes are carried in halves (`CoupledTissue::carry`). The halved searches begin at a median 9 × 10¹⁴ N and take 2,410 iterations, 830 of them below 1 N: a third of the near-balance iterations.
- **Pressure updates:** 19 restarts in the whole curl (18 first updates, one second), beginning at a median 15 N, 102 iterations below 1 N (4 %).

## 4. The toggles on the setup and 12 steps (`ncg,lm=100` as base)

Runs side by side, 3 threads each (4 for `estop=1e-6`), load 10–17. Iterations first balance / turning / 12 steps; 12 steps' iterations below 1 N; modelled time of the turning and of the 12 steps (ratio to `ncg,lm=100`); the elbow after step 12 (`ncg,lm=100`: 19.372730°, 3.902821 N·m).

| Way | Iterations | 12 steps below 1 N | Modelled: turning; 12 steps | Step 12: angle; moment, from `ncg,lm=100` |
|---|---|---|---|---|
| off (for reference) | 126 / 322 / 296 | 132 | 48.0; 46.5 s | −0.00064°; +0.0022 N·m |
| `ncg,lm=100` | 130 / 272 / 137 | 71 | 43.4 (1); 15.7 s (1) | — |
| `+estop=1e-7` | 130 / 270 / 131 | 68 | 41.0 (0.94); 15.3 s (0.97) | −0.00028°; +0.0018 N·m |
| **`+estop=1e-6`** | 130 / **176** / **125** | 74 | **29.9 (0.69)**; **15.2 s (0.97)** | −0.00016°; +0.0021 N·m |
| `+loose=0.1` | 119 / 580 / 131 | 55 | 101.1 (2.33); 16.3 s (1.04) | −0.00050°; −0.0021 N·m |
| `+merit` | **failed**: the first balance stopped at 0.43 N after 400 iterations | — | — | — |
| `+exact-near` | 130 / 353 / 136 | 71 | 54.3 (1.25); 16.4 s (1.04) | +0.00023°; +0.0006 N·m |
| `+stretch` | 146 / 624 / 251 | 178 | 96.9 (2.23); 27.1 s (1.73) | −0.0062°; +0.0095 N·m |
| `+exact-near,stretch` | 146 / 542 / 161 | 86 | 89.0 (2.05); 19.8 s (1.26) | −0.0061°; +0.0090 N·m |
| `stretch` on the default path | 133 / 284 / 195 | 93 | 43.0 (0.90 of off); 29.6 s (0.64 of off) | (from off) −0.00002°; −0.0005 N·m |

(Modelled times from the printed counts; the turning's include the CG iterations at 4 ms.)

- **`merit` fails.** Demanding that the forces fall makes the search halve steps that the soft directions need, and it stalls (judgement: the force has to rise on the way along such a direction).
- **`stretch` loses with `lm`.** The `lm` shift makes its steps 1.38× shorter than the exact model's minimum along them (median; 90 % 2.5×), but lengthening them makes the force rise further: the shift is what keeps the steps inside the region where they contract. On the default path, where 30 % of the near steps come from the clamp, `stretch` is what `ncg`'s first iterate already does (P11), and gives 0.64 of the 12 steps' modelled time.
- **`exact-near`**: the exact stiffness factorises near the balance about as often as the shift needs, and the shifted steps are not worse than the exact ones there. No gain.
- **`loose=0.1`** saves iterations in the searches before an update, but adds a polishing search to every solve, and in the turning the loose searches meet more failures (39 searches against 16).
- **`estop=1e-6`** takes the energy decrement as the test below 1 N and stops 26 % of the near iterations earlier on the whole curl's records. On the 12 steps it saves 9 % of the iterations and most of the turning's.

## 5. The whole 2 kg curl

`tissue_lift.rs`'s measurement, 8 threads, **one curl at a time** (load 11–17), in this order: `ncg,lm=100,near,switching`; every toggle off; `ncg,lm=100,estop=1e-6,near,switching`. Modelled time of the 340 steps from the counts.

| | off | `ncg,lm=100` (with `near`) | `ncg,lm=100,estop=1e-6` |
|---|---|---|---|
| The recording | frames byte for byte the committed `elbow-curl.kenrun`¹ | the same frames as P11's run (largest differences from off: 0.1076°, 0.1318 N·m, 3.506 N, as P11) | — |
| Searches / iterations | 535 / 5,357 | 541 / 5,782 | 543 / **4,257** (0.79 of off, 0.74 of `lm`) |
| Iterations begun below 1 N | 2,542 | 2,543 | **1,963** |
| Positive steps; line-search trials; factorisations | 3,920; 13,021; 9,277 | 901; 12,159; 11,524 | 859; 8,620; 9,596 |
| Modelled time, 340 steps | 763 s (1) | 716 s (0.94) | **561 s (0.73)** |
| Wall time of the 340 steps (run one after another) | 828 s | 855 s | **702 s (0.85 of off, 0.82 of `lm`)** |
| Whole run | 899 s | 915 s | 753 s |
| Peak; end | 110.1°; within 0.1° of 110° | the same | the same |
| Deepest in bone; between muscles; overlap of surfaces | 0.40; 0.39; 3.89 mm | 0.40; 0.40; 3.93 mm | 0.40; 0.40; 3.92 mm |
| Work on the skeleton; unaccounted | 11.165; −0.0000 J | 11.163; −0.0000 J | 11.167; −0.0000 J |
| The claim | MET | MET | MET |
| **Largest difference from off over the 35 frames** | — | angle 0.108°, joint force 0.13 N·m, pull 3.5 N, surface 11.3 mm | **angle 0.046°, joint force 0.086 N·m, pull 1.0 N, activation 0.005, surface 3.6 mm** |
| Largest difference from `ncg,lm=100` | — | — | angle 0.107°, 0.124 N·m, 3.4 N, surface 11.3 mm |

¹ The committed recording is P12's format version 1; this build writes version 2, whose header also states the load (149 bytes more). The 2,014,460 bytes after the headers are identical (`cmp`). The counts are P11's off counts exactly.

- **`estop=1e-6` is within the I46 tolerances (0.13°, 4.6 N)** of both off and `ncg,lm=100`, and nearer off than `ncg,lm=100` is. It saves 26 % of `ncg,lm=100`'s iterations and 23 % of those below 1 N, 0.78 of its modelled time and 0.82 of its wall time.
- **What it gives up:** 305 of the 454 searches recorded stop on the energy test before the force test, with a largest unbalanced force of median 63 mN, 90 % 0.24 N, at most 0.76 N (against 10 mN). The shapes at those stops are by section 3 still up to mm from where the force test would have ended; the curl's results move less than between the two ways of stepping (judgement: the shape differences are the I46 multiplicity of the relaxed, touching muscles, not the stop).
- **Its own records:** of its 1,963 iterations below 1 N, the median is still 1.66 mm from its search's end, 64 % more than 1 mm; the energy test removes the tail, not the cause.

## 6. What would reduce the near-balance iterations (judgement)

1. **They are a property of the problem's scaling.** A force test of 10 mN on the largest coordinate, with soft directions of a few hundred N/m, asks for the shape to within tens of µm along directions where Newton's steps are mm long and their linearisation is wrong by as much as the force. A test on the energy (`estop`) or on a scaled force (force per node volume, or a stress) would state the accuracy in terms the owner can judge; it changes the result, within section 5's differences.
2. **The halved searches** are a third of the near-balance iterations. A first search that fails throws away its iterations and starts two more searches. A better start for the bound nodes' move (P3's predictor lost; a continuation that does not restart from the start shape) is the next lever (not built here).
3. **The partly filled cubes** carry the largest force in 42 % of the iterations. Their soft, small-volume nodes are what P3 called "nodes that can move by centimetres without consequence". Tying them to their neighbours or weighting the force test by volume would remove part of the creep (not measured).
4. **Not causes:** round-off of the potential, the pressure updates (4 %), the clamp (P11), and, mostly, contact switching (12 %).

## 7. Tests and checks

- **Workspace** (`cargo test --release --workspace --no-fail-fast`): 1,106 passed, 4 failed, 81 ignored. The four are among the known seven: wrist strength, shoulder fibre lengths (supraspinatus), the atlas arm's 2 kg curl, `a_muscle_held_at_both_ends_pulls…`. (The other three known failures passed on this base.)
- **New tests:** `near_balance.rs` (2 unit tests); `tests/tissue_extension.rs`: `near` bit for bit on the twisted bar, and `merit`, `stretch`, `exact-near` with `lm=1` reaching its balance within 100 nm.
- **Clippy** (`-p biomech -p biomech_arm --all-targets --features biomech/parallel -D warnings`): clean. **rustfmt**: clean on the changed files (`proved_properties.rs`, not touched here, is not).
- **WASM:** `cargo check -p biomech --target wasm32-unknown-unknown` clean; `./book/build.sh` built the labs for wasm32 and the book.
- **Labs:** `node tools/labcheck/labcheck.mjs`: 100 laboratories checked, 0 failed.
- **Long runs:** setup and 12 steps for 13 ways (two runs of the base binary's and this build's off path); three whole curls, one at a time.

## 8. Owner decisions

1. Keep `near` (changes no result).
2. Whether to adopt the energy test near the balance (`estop=1e-6`) with the `ncg,lm=100` default: 0.78 of its modelled time and within I46 over the whole curl, at the price of balances left with up to 0.76 N (median 63 mN) on the largest coordinate. It is a change of the convergence criterion, not of the stepping, so the owner should state what accuracy the balance must have (a force, an energy, or a stress). Not yet tested with inertia and damping on.
3. `merit`, `stretch`, `exact-near`, `loose`: keep as off-by-default records, or remove.
4. Whether the force tolerance should be scaled by node volume (or stated as a stress), given that 42 % of the near-balance iterations are spent on partly filled cubes' nodes.
5. The halved searches (a third of the near-balance work) as the next round's target.

## Sources

Registered and used: `nocedal-wright-2006` (chapter 3, line searches and the Armijo condition; chapter 7, inexact Newton), `simo-laursen-1992` (the augmented Lagrangian updates), `eisenstat-walker-1996` (forcing terms, for the inexact inner solves of `loose`). No new sources; none re-read in this round.
