# SOLVE3: why the searches creep, and what was tried against it

Lane SOLVE3 ran on 12 December 2026, on branch `worktree-agent-ad712c41a77d9526e` from `feature/accurate-arm-baseline` at `0d2515b5` (GPU9 merged).

**The goal.** The card is about 4.7 times the CPU per Newton iteration (about 124 against 587 ms). The owner wants ten times, and asked to cut the iterations and to improve the mathematics rather than the plumbing. The brief, in order of expected saving:

1. Fewer factorisations per iteration: reuse a factor (chord or inexact Newton with the old factor as a preconditioner), predict the shift so that fewer rungs fail, or whatever the profile shows.
2. Fewer iterations and line-search trials: better first guesses for large moves, the partly filled surface bricks, the line search's own count.
3. Optional: cheaper material laws on the CPU.

The rules: fp64 stays; a change of path goes behind a switch that is off unless interleaved pairs on both back ends show a gain and no regression; no whole curls; counts first, wall times second.

**Labels.** *Measured* numbers come from this lane's runs. Their logs, state dumps and records are in the worktree's `target/solve3/`, not committed; the run script is `tools/research/solve3/run_cost.sh`. **(judgement)** marks a reading that no single number decides.

**Machine.** GPU9's: Intel Core Ultra 9 275HX (24 threads) at the owner's **45 W** limit; NVIDIA GeForce RTX 5090 Laptop GPU. Every run used `RAYON_NUM_THREADS=8`, `nice -n 10`, the `measure` profile and cargo `-j 2`, one build, test or run at a time, each capped by `timeout`. The machine was shared with another repository's builds (load average 7 to 29 on 24 threads during this lane's runs), so wall times are quoted only with that warning; counts decide.

**The profile.** GPU9's: the curl's setup and first 12 steps (`solver_cost.rs measure_the_curl_setup_and_its_first_steps`, `TISSUE_PATH=near`), judged by its 28 state files (`SOLVER_DUMP`) and its counters.

## Summary

- **Where the iterations go (measured, section 2).** In the 12 steps on the CPU, 545 of 889 iterations moved no node more than 0.1 mm and left the largest force where it was (median ratio 0.997 from one iteration to the next). 228 iterations accepted less than 1/128 of their step and used 3,021 of the 4,581 line-search trials (66 %). The factorisations are not where most of the work goes: at most about 4 % of the CPU's time and 7 % of the card's is spent on factorisations that fail.
- **Why (measured, section 3).** A new diagnostic checks the forces against the energy's derivative and the stiffness against the forces' derivative along each Newton step, part by part and brick by brick (`KENOMA_CONSISTENCY`). The assembled derivatives are right: the whole system's curvature along the step agrees with the difference of the forces to a median 3 × 10⁻⁸. But the energy itself is far from quadratic in a handful of bricks, and one brick dominates. Brick 441 of the brachialis is an internal-tendon brick filled 1.6 × 10⁻⁵, weighted 0.02 by the smallest-weight rule, whose tendon fibres sit at slack length with a **reference stress of 3.15 × 10¹¹ Pa (315 GPa)**. Every other tendon brick of the arm has at most 96 MPa (the brachialis's next is 853 MPa, filled 0.008; medians 3–17 MPa). At slack the tendon law's stiffness jumps from zero to about 2.3 × 10¹² Pa. In 86 of the 105 checks (of 600) where the system's curvature 1 µm along the step differed from its stiffness by more than 1 %, the brachialis was the cause; in rejected full steps the brick that rose most above its own quadratic model held a median 98 % of its body's excess, and in 32 of 58 it was filled less than 0.02. The nodes of that brick carry the largest unbalanced force in many of the creeping iterations (2,123 to 2,125 in the system's numbering).
- **The cause is in the model, not the solver (judgement, section 3.3).** The internal tendon's stress is the muscle's peak force over the internal tendon's cross-section in each station (`tissue_arm.rs`, `materials`); one station's cross-section is a sliver, so its brick's tendon is some 5,000 times stiffer than tendon. Fixing it changes the arm's answers, which this lane may not do. It is put to the owner as a question (section 6).
- **Tried in the solver, and left off (measured, section 4):**
  - *Nonlinear elimination* (`relax=F`, new, off): the nodes held only by nearly empty bricks put where their own bricks balance them at every shape the line search tries (Lanzkron, Rose and Wilkes 1996; Cai and Li 2011). Without the contact, damping and inertia terms in the small problems, the first balance failed (33 iterations, 1,735 N left); with a limit on the move and the plain shape tried as well, it still took more iterations than the default (468 shift searches in 300 s without finishing, against 356 iterations for the whole first balance).
  - *The tendon's taut stiffness within 0.5 % below slack* (an experiment, not committed): the first balance took 435 iterations against 356, the turn 428 against 553, and the second of the 12 steps had not finished after 13 minutes.
  - The factorisation levers: the shift trace says what each could save at most; none was built (section 5).
- **The two bricks' cost, measured (section 4.3).** A new builder switch caps an internal tendon's reference stress (`BodySettings::internal_tendon_stress_cap`, `TISSUE_TENDON_CAP`; off). At 10⁸ Pa it touches only those two brachialis bricks. In three interleaved pairs on each back end, the 12 steps took **0.627 of the iterations and 0.318 of the trials on the card** (481 against 767; 1,099 against 3,453), median time 0.716 (whole run 0.818); **on the CPU 0.494 of the iterations and 0.206 of the trials** (439 against 889; 945 against 4,581), median time 0.332 at a load that scattered widely (0.549 in the quietest pair)**. Step 12 moved 0.0008° and 0.012 N·m on the card, 0.0012° and 0.0009 N·m on the CPU: outside the back ends' own spread in one number each, and up to 2.5 mm on the surface. It is a model change, so it stays off.
- **Defaults unchanged.** No default changed, so the counts and times after the lane are GPU9's on both back ends. The lane's code with its switches off reproduces GPU9 on the CPU byte for byte and on the card to every printed count and digit (section 7).
- **The question for the owner (section 6):** whether the internal tendon's cross-section should take a floor, at the cost of a re-recorded curl. It is the largest saving this lane found.

## 1. The base (measured, GPU9)

GPU9's runs of the setup and 12 steps, which this lane's code reproduces:

| Measure, 12 steps | CPU | CUDA |
|---|---|---|
| Newton iterations | 889 | 767 |
| Line-search trials (per iteration) | 4,581 (5.2) | 3,453 (4.5) |
| Assemblies | 953 | — |
| Factorisations | 1,427 | — |
| Shifted factorisations tried / failed | 1,306 / 481 | 1,095 / 378 |
| Searches failed at their start | 19 | 18 |
| Wall time (ms an iteration) | 428 s (481) | 98.1 s (128) |
| Step 12 | 18.907528°, 4.040213 N·m | 18.907173°, 4.032849 N·m |

Where the time goes: on the CPU, assembly 36 %, trials 32 %, factorisations 12 %; on the card, trials 24 %, assemblies 25 %, factorisations 20 % (GPU9's logs).

## 2. Where the iterations go (measured)

`TISSUE_PATH=near,switching` records every iteration (`NEAR_BALANCE_CSV`). From this lane's CPU run with the diagnostic on (`diag1`, the same path: its 28 state files are GPU9's byte for byte):

| 12 steps, by the length the line search accepted | Iterations | Trials |
|---|---|---|
| The full step | 381 | 381 |
| 1/2 to 1/8 | 172 | 480 |
| 1/16 to 1/128 | 108 | 699 |
| Below 1/128 | 228 | 3,021 |

| Largest move of the accepted step | Iterations | Median force after / before | Force rose | Median accepted length |
|---|---|---|---|---|
| Below 0.1 mm | 545 | 0.997 | 142 | 1/64 |
| 0.1 to 0.3 mm | 183 | 0.387 | 49 | 1 |
| 0.3 to 1 mm | 128 | 0.564 | 43 | 1 |
| Above 1 mm | 33 | 0.711 | 14 | 1 |

The largest unbalanced force sat in the brachialis (body 2) in 548 of the 889 iterations; its nodes 2,031, 2,125, 2,137 and 2,235 held it in 197, 157, 57 and 36. Where the step was accepted, the potential fell as its quadratic model said (median ratio 0.99). The trouble is the steps the model gets wrong.

**The first balance and the turn** behave alike: in the first balance, steps under 0.1 mm shrink the largest force by a median 0.375 only, and moves of 0.3–1 mm raise it 2.2-fold; in the turn, 44 iterations accepted less than 1/128 of the step and used 553 of the 1,526 trials (36 %); a contact switched in 56 % of the turn's iterations.

**The shifts** (`KENOMA_SHIFT_TRACE`, first balance and turn, 1,037 shift searches): 596 found their rung at the first try, 247 failed once, 94 twice, 54 three times and 46 four times; 104 found none and fell back. 307 failures came where the Rayleigh bound was positive, so it could not rule out any rung; where it was negative and a rung still failed, the rung that worked was a median 15 times the bound's size. The bound misses the lowest mode where it matters.

## 3. Why: the energy is far from quadratic in a few bricks (measured)

### 3.1 The derivatives are right

The diagnostic (`consistency.rs`, `KENOMA_CONSISTENCY=file`) takes central differences of the potential and of the forces along the iteration's own step, at two lengths (a largest node move of 1 and 0.1 µm), for the whole system and for each body and term alone (`dennis-schnabel-1996`'s derivative checks). Over 600 checks spread through the setup and 12 steps (every third iteration):

| Along the step | At 0.1 µm, median (90 %) | At 1 µm, median (90 %) |
|---|---|---|
| Slope against the potential's difference | 4 × 10⁻⁷ (3 × 10⁻⁵) | 7 × 10⁻⁷ (0.09) |
| Curvature against the forces' difference | 3 × 10⁻⁸ (3 × 10⁻⁵) | 5 × 10⁻⁶ (400) |

At 0.1 µm the assembled forces and stiffness are the energy's derivatives. At 1 µm a tenth of the checks are wildly off: the energy is not smooth on that scale.

### 3.2 Which part, which brick

At 1 µm, 105 of the 600 checks had the system's curvature off by more than 1 %. In 86 of them the brachialis's bricks were the part most off; a contact interface was in 1. At the worst checks the brachialis's curvature by difference is constant between 1 and 0.1 µm (21.9 and 20.9 against an assembled 4.8 × 10⁻⁵) and its slope error falls tenfold with the length: the signature of an energy whose first derivative is continuous and whose second jumps at the shape itself. The worst nodes were 2,123 to 2,125 in every such check.

A second diagnostic run (`diag3`, the first balance) split each rejected full step's rise above the quadratic model by part and then by brick. Bodies holding a fifth or more of a rejected step's excess: the biceps's long head 14 times, the brachialis 13, the others 1 to 8 times each. Within such a body the brick that rose most held a median 98 % of the body's excess (quartiles 42 % and 100 %); 32 of those 58 bricks were filled less than 0.02 and 50 less than 0.1. The brachialis's brick 441 led most often (4 times). Late in the turn and in the first two steps (`diag2`), the brachialis was the part with the largest excess in 18 of 25 rejected full steps.

### 3.3 Brick 441

| Brick 441 of the brachialis | Value |
|---|---|
| Filled fraction | 1.57 × 10⁻⁵ (weighted 0.02, the smallest weight) |
| Law | the internal tendon's: reference stress 3.15 × 10¹¹ Pa, strain at it 0.049, reference length 1.0025 of slack |
| Its eight points' shares | 7.86 at the corner inside the body, 0.0197 elsewhere |
| Stored energy (unweighted) | −3.74 J (the tendon shortened from its reference) |
| Its nodes | 8; three held by it alone (2,123) or with one other sliver (2,124, 2,125) |

Every tendon brick of the arm, by body (`census` lines of `diag6`):

| Body | Tendon bricks | Median reference stress | Largest |
|---|---|---|---|
| 0 biceps long | 109 | 13.8 MPa | 85 MPa |
| 1 biceps short | 75 | 3.9 MPa | 17 MPa |
| 2 brachialis | 59 | 8.8 MPa | **315 GPa** (brick 441, fill 1.6 × 10⁻⁵); 853 MPa (brick 504, fill 0.008) |
| 3 brachioradialis | 59 | 5.6 MPa | 49 MPa |
| 4 pronator teres | 19 | 17.5 MPa | 46 MPa |
| 5 ECRL | 55 | 15.5 MPa | 96 MPa |
| 6–9 | 50–124 | 2.8–6.1 MPa | 26 MPa |

The stress of an internal-tendon brick is the line muscle's peak force over the internal tendon's cross-section in its station (`crates/biomech_arm/src/tissue_arm.rs`, `materials`, `tendon(nearest(&fibres.internal_area, station), …)`). A station whose internal tendon is one sliver of a cube has a cross-section near zero and a stress beyond any tendon's. The tendon law (`fibre.rs`, `TendonFibre`) carries nothing below slack and rises at 0.2 k σ_ref ≈ 7.3 σ_ref above it, so this brick's stiffness jumps by about 2.3 × 10¹² Pa as its points cross slack, which they do in the balances. **(judgement)** This, with the smallest-weight rule that gives the sliver 1,250 times its filled volume, is why the brachialis's nodes 2,123–2,125 carry the largest force in many creeping iterations and why the line search halves so often near them.

## 4. What was tried (measured)

### 4.1 Nonlinear elimination (`relax=F`, built, off)

**The idea.** Where a few equations are much more nonlinear than the rest, Newton's method slows down for all of them; solving those few by a small nonlinear search of their own, inside each evaluation, restores the global method's speed (Lanzkron, Rose and Wilkes 1996; Cai and Li 2011, who call it nonlinear elimination). `relax.rs` finds, once per search, the free nodes (not held, not tied, followed by no tied node) whose every brick is filled less than F and has its own volume law, and groups those that share a brick. At each shape the line search tries, each group gets up to four Newton steps on its bricks' energy less the loads' work, each step's stiffness made positive by raising its eigenvalues to a floor, and halved until the group's energy falls.

**The flaw.** The groups' energy leaves out the system's terms: contact on the surface (whose points lie inside the cut bricks and move with their outer corners), the Prony damping of the same bricks, and the tissue's inertia. A node at its bricks' balance is not at the system's.

| Run (CPU) | First balance |
|---|---|
| Default | 356 iterations |
| `relax=0.02` | failed: no acceptable step after 33 iterations, 1,735 N left |
| `relax=0.02`, each group kept within the step's own move of the plain shape, and the plain shape tried at the same length when the relaxed one is rejected | not finished in 300 s; 468 shift searches already, against 356 iterations for the whole default balance; stopped after 25 minutes in a longer run |

Left off, with two tests (`relax.rs`: the far face of a row of bricks whose last is nearly empty goes to its balance; a loaded row reaches the same balance with and without it, to 10⁻⁸ m). **(judgement)** A version that includes the terms would need their energies per node group, which the terms do not offer; Cai and Li's variant applies the elimination once per Newton iteration rather than at every trial, which would cost less but has the same flaw.

### 4.2 The tendon's taut stiffness just below slack (experiment, not committed)

The tendon law's energy is continuous with its first derivative; its second jumps at slack. The stiffness at a point just below slack may be taken from either side without changing the forces or the balance (any element of the generalised derivative; semismooth Newton). Taking the taut side within 0.5 % below slack (`KENOMA_TENDON_BAND=0.005` in a local build, CPU only):

| Phase (CPU) | Default (GPU9) | Taut band 0.005 |
|---|---|---|
| First balance: iterations, trials | 356, 656 | 435, 731 |
| Turn to 20°: iterations, trials | 553, 1,526 | 428, 964 |
| Step 1 | 19.987430°, 0.094008 N·m | 19.987509°, 0.121618 N·m |
| Step 2 | the 12 steps took 428 s (36 s a step) | not done after 13 minutes; stopped |

Not kept. **(judgement)** A band wide enough to cover the points that sit at slack also stiffens points that should go slack, and step 2's search stalled on them.

### 4.3 The internal tendon's stress capped (model change, built, off)

To size what the two bricks cost, the builder takes an optional largest reference stress for an internal tendon's cubes: `BodySettings::internal_tendon_stress_cap` (`tissue_arm.rs`, `internal_tendon_stress`; in the cost test `TISSUE_TENDON_CAP=PASCALS`). It is `None` in `BodySettings::with_spacing`, so no committed run changes. At 10⁸ Pa only bricks 441 (315 GPa) and 504 (853 MPa) of the brachialis are touched; every other tendon brick of the arm is below 96 MPa (section 3.3). It changes the model and is **not** a candidate for this lane's defaults; it is measured so that the owner can weigh section 6. A first run with the same cap applied inside the tendon law (`capB`, a local build, not committed) wrote the same 28 files as the builder's switch, byte for byte (CPU).

**Interleaved pairs** (`tools/research/solve3/pairs.sh`, `pairs_table.py`), each the setup and 12 steps, B (no cap) then A (cap 10⁸ Pa), three times on each back end; one binary per back end; each run's load and the card's other programs recorded (`target/solve3/pair-*.load`, `.gpu`). The counts are those of the 12 steps.

On the card (`--features biomech/parallel,biomech/cuda`, `KENOMA_SOLVER=cuda`):

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 4.93–3.15 | 767 | 3453 | 829 | 1199 | 1095 / 378 | 98.6 s | 192.1 s | 18.907173°, 4.032849 N·m |
| 1A | 3.15–7.99 | 481 | 1099 | 539 | 880 | 761 / 337 | 85.8 s | 188.1 s | 18.907932°, 4.044970 N·m |
| 2B | 7.99–10.62 | 767 | 3453 | 829 | 1199 | 1095 / 378 | 120.7 s | 247.2 s | 18.907173°, 4.032849 N·m |
| 2A | 10.62–9.33 | 481 | 1099 | 539 | 880 | 761 / 337 | 82.8 s | 188.7 s | 18.907932°, 4.044970 N·m |
| 3B | 9.33–2.97 | 767 | 3453 | 829 | 1199 | 1095 / 378 | 93.8 s | 190.8 s | 18.907173°, 4.032849 N·m |
| 3A | 2.97–2.84 | 481 | 1099 | 539 | 880 | 761 / 337 | 67.2 s | 156.0 s | 18.907932°, 4.044970 N·m |

Ratios A/B, each pair (and median): iterations 0.627, trials 0.318, factorisations 0.734 (the same in every pair); 12 steps 0.870, 0.686, 0.716 (median **0.716**); whole run 0.979, 0.763, 0.818 (median **0.818**). Each side repeated itself byte for byte (28 of 28 files, runs 2 and 3 against run 1). Another repository's programs held 0.7–1.3 GB of the card during some runs.

On the CPU (`--features biomech/parallel`):

| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |
|---|---|---|---|---|---|---|---|---|---|
| 1B | 2.13–15.56 | 889 | 4581 | 953 | 1427 | 1306 / 481 | 697.8 s | 1089.9 s | 18.907528°, 4.040213 N·m |
| 1A | 15.56–6.60 | 439 | 945 | 501 | 795 | 692 / 270 | 231.6 s | 622.8 s | 18.906361°, 4.039349 N·m |
| 2B | 6.60–5.40 | 889 | 4581 | 953 | 1427 | 1306 / 481 | 466.5 s | 971.9 s | 18.907528°, 4.040213 N·m |
| 2A | 5.40–6.52 | 439 | 945 | 501 | 795 | 692 / 270 | 256.3 s | 767.8 s | 18.906361°, 4.039349 N·m |
| 3B | 6.52–13.74 | 889 | 4581 | 953 | 1427 | 1306 / 481 | 1279.6 s | 1622.4 s | 18.907528°, 4.040213 N·m |
| 3A | 13.74–5.88 | 439 | 945 | 501 | 795 | 692 / 270 | 216.9 s | 639.4 s | 18.906361°, 4.039349 N·m |

Ratios A/B, each pair (and median): iterations 0.494, trials 0.206, factorisations 0.557 (the same in every pair); 12 steps 0.332, 0.549, 0.170 (median **0.332**); whole run 0.571, 0.790, 0.394 (median **0.571**). The load moved between 2 and 16 within runs, so the CPU's times scatter widely (the B side's 12 steps took 467 to 1,280 s); in the quietest pair (2, load 5–7) the 12 steps took 0.549 of the time, about what the iterations predict. Each B run wrote the 28 files of the diagnostic run `diag1`, which had matched GPU9's CPU run byte for byte; each A run wrote those of `capB`, byte for byte.

**Accuracy against the default (measured).**

| | Step 12 angle | Step 12 moment | Largest node distance, step 12: all; surface |
|---|---|---|---|
| CPU against the card, default (GPU9's spread) | 0.0004° | 0.0074 N·m | 16.8 mm; 0.77 mm |
| CPU, capped against default | 0.0012° | 0.0009 N·m | 22.9 mm; 1.18 mm |
| Card, capped against default | 0.0008° | 0.0121 N·m | 22.5 mm; 2.47 mm (body 1) |

**(judgement)** The cap saves a third of the iterations on the card and half on the CPU, and two thirds to four fifths of the line search's trials. But the capped arm lies outside the two back ends' own spread: the angle three times it on the CPU, the moment 1.6 times it on the card, and the surface up to 2.5 mm from the default where the spread is 0.8 mm. That is what a changed tendon should do, and it is why it is the owner's choice (section 6) and would need a re-recorded curl, which this lane did not do.

## 5. The factorisation levers, bounded (measured and judgement)

From the base's counts: on the CPU the factorisations take 12 % of the time and the failed ones about a third of them, so at most about 4 % is to be had by never failing; on the card about 7 %. The shift trace (section 2) says the Rayleigh bound gave no information in 307 of the 781 failures (a positive bound) and was a median 15 times too small in the rest; GPU8 measured longer bounds as costing more than they save. A shift predicted with a safety factor would trade failed factorisations for larger shifts and so for more iterations (each 4× raise of the shift lengthens the creeping, section 2). Reusing a factor as a preconditioner for an inexact Newton step was tried as the chord method in P19 and saved nothing. None was built: **(judgement)** the iterations, not the factorisations, are the lever, and their cause is section 3's.

## 6. For the owner

The internal tendon's cross-section per station has no floor; the brachialis has one station whose cross-section is a sliver, giving its tendon brick 315 GPa (5,000 times tendon), and a second at 853 MPa. **Should the internal tendon's stress take a floor on its cross-section (for example the nearest station's with at least a cube's filled face, or the tendon's own median), or a cap on its stress, at the cost of a re-recorded curl?** That changes the arm's answers (the forces of the brachialis's tendon near its insertion), so it is a model decision, not a solver one. Section 4.3 measures what the two bricks cost: a third of the card's iterations and half of the CPU's over the setup and 12 steps, with step 12 within about a thousandth of a degree.

**(judgement)** A cap is the simplest form (one number, built and tested here), but its value would itself want a source. Five forearm tendons of cadaveric arms failed at 51.6–74.0 MPa (`loren1995`, p. 796, sex not reported), so a cap of that order bounds the brick by what tendon can carry rather than by a geometric accident. A cap that low would also touch a few bricks of bodies 0 and 5 (up to 85 and 96 MPa); the 10⁸ Pa measured here touches only the brachialis's two. A floor on the area would be closer to the definition (force over a cross-section that exists). Either way the recording and the curl's checks would be re-run in a tissue round, not here.

## 7. Tests and checks

12 December, on this lane's code (`3d52dae7`, then the clippy fix below):

- **Workspace, no `cuda` feature** (`measure`, `biomech/parallel`, `--no-fail-fast`; 16:12–17:04): **1,616 passed, 82 failed, 160 ignored**. That is GPU9's 1,613 and this lane's three new tests (two in `relax.rs`, one in `tissue_arm.rs`).
- **Workspace with `cuda`, `KENOMA_SOLVER=cuda`** (`biomech/parallel,biomech/cuda,kenoma_desktop/cuda`; 17:04–17:40): **1,630 passed, 82 failed, 160 ignored**, GPU9's 1,627 and the same three.
  - The 82 failures are the same tests by name in both runs (`target/solve3/ws-off.failed`, `ws-cuda.failed`), and their number is GPU9's. GPU9's lists went with its worktree.
  - No test was changed and no window re-pinned. CI runs no simulator test.
- **Byte for byte, switches off:**
  - the CPU's setup and 12 steps (`pair-cpu-1B`–`3B`) against `diag1`, 28 of 28 each; `diag1` had matched GPU9's CPU run, 28 of 28, before that run's files were deleted with GPU9's worktree;
  - the card's (`pair-cuda-1B`–`3B`): each run the same as the others, 28 of 28, with GPU9's counts (767 iterations, 3,453 trials, 1,199 factorisations, 1,095 / 378 shifted) and its step 12 (18.907173°, 4.032849 N·m) to every printed digit. GPU9's own card files are gone, so they were not compared byte for byte.
- **Clippy** (`-D warnings`, `--all-targets`) is clean both ways: the workspace without features, and `biomech`, `biomech_cuda`, `biomech_arm` and `kenoma_desktop` with `biomech/cuda,biomech/parallel,kenoma_desktop/cuda`. It needed one change after the tests, in the diagnostic (`consistency.rs`: `!(largest > 0.0)` written as `largest.is_nan() || largest <= 0.0`, the same test), which runs only with `KENOMA_CONSISTENCY`.
- **Other checks:**
  - `cargo check -p biomech --target wasm32-unknown-unknown` is clean.
  - `arm_builder --check` and `--volume --check` pass.
  - `python3 tools/book/sources.py check`: 2,682 sources ok.
  - `./book/build.sh`, with the main checkout's `.tools/cargo/bin` on `PATH`, gave the base's three warnings.
  - `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- **Not run:** a whole curl on either back end (the brief); the capped arm's curl, which would be a re-recording (section 6).

## 8. Switches and diagnostics

| Name | Where | Default |
|---|---|---|
| `relax=F` (nonlinear elimination) | `TISSUE_PATH`, `economy.rs` `EconomyOptions::relax`, `relax.rs`, `newton.rs` `line_search` | off |
| `KENOMA_CONSISTENCY=file` (and `_CHECKS`, `_EVERY`, `_SKIP`): derivative checks along each step, per part and per brick; rejected steps' excess by brick; a census of nearly empty bricks' nodes and of the tendon bricks' stresses | `consistency.rs`, `system.rs` | off |
| `internal_tendon_stress_cap` (a model change: the largest reference stress of an internal tendon's cube; `TISSUE_TENDON_CAP=PASCALS` in `solver_cost.rs`) | `tissue_arm.rs` `BodySettings`, `internal_tendon_stress` | `None` |
| `SOLVER_SAMPLE=move:DEGREES:SECONDS` (a large move from the first balance with the recording's activations at SECONDS, instead of the turn and steps) | `solver_cost.rs` | off |

## 9. Sources

- `lanzkron-rose-wilkes-1996`: P. J. Lanzkron, D. J. Rose and J. T. Wilkes, "An analysis of approximate nonlinear elimination", *SIAM J. Sci. Comput.* 17(2):538–559, 1996, doi:10.1137/S106482759325154X (abstract read).
- `cai-li-2011`: X.-C. Cai and X. Li, "Inexact Newton methods with restricted additive Schwarz based nonlinear elimination for problems with high local nonlinearity", *SIAM J. Sci. Comput.* 33(2):746–762, 2011, doi:10.1137/080736272 (abstract read).
- `dennis-schnabel-1996`: J. E. Dennis and R. B. Schnabel, *Numerical Methods for Unconstrained Optimization and Nonlinear Equations*, SIAM Classics in Applied Mathematics 16, 1996, doi:10.1137/1.9781611971200 (registry record).
- Already registered: `nocedal-wright-2006`, `knyazev-2001`, `golub-van-loan-2013`.
