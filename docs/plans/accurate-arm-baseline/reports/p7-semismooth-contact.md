# P7: semismooth Newton for the tissue's contact, and where the switching is

Round P7, 2026-11-17, on branch `worktree-agent-ab8b8f4ee053d6cb4` (from `feature/accurate-arm-baseline` at `25f5b505`).

## Summary

- **Built, off by default:** `TISSUE_PATH=semismooth`: contact as a complementarity condition (gap ≥ 0, pressure ≥ 0, gap · pressure = 0), solved by semismooth Newton in the primal–dual active-set form. The pressures are found inside each Newton iteration with the step's own factor. The matrix is not enlarged and its pattern is today's.
- **Built, changes no result:** `TISSUE_PATH=switching`: counts, contact pair by contact pair, the points that enter or leave contact between Newton iterations, and how many of those switches land on a shape that is already within 1 N of balance.
- **Bit-exact:** with every toggle off, and with `switching` alone, the curl's setup and first 12 steps write the same 14 state files byte for byte as the build of `25f5b505`. With `switching` the whole 2 kg curl writes the committed recording `models/arm/recordings/elbow-curl.kenrun` byte for byte.
- **Semismooth works on its own test and loses on the arm.**
  - On a pressed block it closes the gaps to 6e-6 of the nominal depth in one search: 6 Newton iterations, where the penalty takes 10 iterations and leaves 19 nominal depths.
  - On the curl's first 12 steps it does remove the penetration: the deepest point in bone goes from 0.38 mm to 0.0003 mm, and between muscles from 0.13 mm to 0.0007 mm.
  - But it takes **2.0× the Newton iterations** (592 against 296) and **2.9× the wall time a step**. The turn to 20° takes **7.9× the iterations**, and searches fail and are halved.
  - A hybrid that starts the pressure updates only below 1 N failed to converge in the first balance. It was taken out.
- **The switching is not what stalls the searches near the balance.**
  - In the curl's first 12 steps, 132 of the 296 iterations start below 1 N. Only 67 of the 489 switches arrive below 1 N.
  - Over the whole 2 kg curl, 2,542 of the 5,357 iterations start below 1 N. Only **403 of those shapes (16 %)** were reached by any switch at all, and only 731 of the 6,760 switches land below 1 N (section 5).
  - P3's reading, that contact switching causes the near-balance iterations, is therefore mostly wrong (judgement, from the counts). The steps are slow because of the positive (projected) stiffness, which 68–78 % of iterations use and which converges only linearly.
- **Where the switching is (whole curl):**
  - **Muscle–bone: 55 % of the switches**, mostly at the radius. Pronator teres on the radius has 25 %, ECRL on the radius 15 % (and 24 % of the switches near the balance), and brachioradialis on the radius 6 %.
  - **Muscle–muscle: 45 %.** The largest are BR–ECRL (7 %), brachialis–triceps medial head (6.5 %), brachialis–BR (5 %), ECRL–PT (4 %), and the triceps heads with each other (8 % together).

  The table is in section 5. The curl has no ligament or capsule bodies, so there is no muscle–ligament number to give.
- **Trapezoidal rule with semismooth (P5's fast curl):** the energy gain shrinks to a quarter to a ninth (0.13 J against 1.18 J at 0.135 s), but it still grows without bound (0.67 J at 0.140 s). The trapezoidal rule still fails (section 6).
- **Recommendation:** leave `semismooth` off. Use `switching` to choose pairs for R13c's permanent interfaces. Its counts are bit-exact and cost nothing in result.

## 1. How contact is chosen and updated today (at `25f5b505`)

The arm's nine bodies form one group. Contact enters each group's system as energy terms. All of the following is read from `tissue/coupled.rs`, `tissue/contact.rs`, `tissue/mesh_contact.rs` and `biomech_arm/src/tissue_arm.rs`.

**Muscle against bone** (`Augmented<Smooth<ObstacleContact>>`, one term per body per bone):

- **Points.** The points are the body's active surface vertices (those away from its attachments). The triangle centres are added when the body has triangles.
- **Gap.** Each point's gap is the bone's signed distance, read through the quadratic B-spline of the bone's grid (`smooth_interpolant`) in the bone's frame, plus the offset. It is read again at every evaluation (each Newton iteration and each line-search trial). So the geometry follows the point within a search.
- **Pressure.** The pressure is `p = max(0, λ − k g)`. Here `λ` is the point's augmented-Lagrangian multiplier, held fixed through a search. `k = 1 MPa / (0.05 × 8 mm) = 2.5e9 Pa/m`.
- **Energy and stiffness.** The energy is `A (p² − λ²) / 2k`. The stiffness is `k A n nᵀ − p A ∇²φ` (exact).

**Muscle against muscle** (`MeshContact` with held planes; `pair_planes` is on by default):

- **When the planes are taken.** At the start of every solve (`take_planes`), each point of A within reach of B is projected onto B's deformed triangles. The closest point comes from a BVH, and the side from the winding number.
- **What a point is held against.** The point is held against the plane through that closest point: the triangle, the barycentric place and the normal are fixed. The point keeps the pressure of its old plane if that plane is on the same triangle. A second, older plane on another triangle is kept if it still carries pressure.
- **Gap and pressure.** Within a search the gap is linear in the nodes, and `p = max(0, λ − k g)` per held plane, with `k = 0.1 K / h = 1.25e9 Pa/m`. The stiffness is `k A ∇g ∇gᵀ`, which is exact for a plane.

**Within a search**, the active set is not a separate object. A reading presses wherever `λ − k g > 0` at the shape being evaluated, so it can switch at any iteration or line-search trial. Newton's method on this piecewise-quadratic energy is already a semismooth Newton method for the *penalised* problem, with the active set read from the iterate (`hintermueller2002`'s observation in reverse).

**Between searches** (`solve_augmented`):

1. After a balance, the deepest point is measured. Bone is measured through the grid, and pairs against B's triangles themselves.
2. If that point is deeper than 0.05 h = 0.4 mm, every `λ` is set to the pressure it pushed with (Uzawa; `simo-laursen-1992`).
3. The pairs' planes are taken again with those pressures, and the balance is sought again from the shape found.
4. This repeats up to 10 times. It stops early after two updates that do not reduce the deepest point.

Each update changes the potential the search minimises. That change is P5's 0.3–2.2 J a curl.

**Pattern.** Contact couplings lie outside the matrix's fixed pattern. A change of active set changes the pattern, and with it the symbolic analysis.

## 2. What was built

### 2.1 Semismooth contact (`tissue/semismooth.rs`, `PathOptions::semismooth`)

**Complementarity.** `Cᵢ = λᵢ − max(0, λᵢ − k gᵢ) = 0`, Alart and Curnier's function (`alart-curnier-1991`). It is semismooth. Newton's method on it, with the generalised derivative, is the primal–dual active-set method (`hintermueller2002`; with mortar condensation, `popp2009`, and Hüeber and Wohlmuth 2005, table below). In each Newton iteration:

1. **Active set.** Readings with `λᵢ − k gᵢ > 0` at the present shape are active (HIK's rule with `c = k`).
2. **Factor.** The search assembles and factorises its matrix `M` as before. On the active set `M` already holds `k A ∇g ∇gᵀ` from the contact terms.
3. **Pressures.** The active readings' pressures `μ` are found with that factor by the augmented-Lagrangian (Uzawa) iteration on the *linearised* problem:

   ```text
   M δx = −r + Σᵢ Aᵢ (μᵢ − λᵢ) ∇gᵢ,    μᵢ ← μᵢ − k (gᵢ + ∇gᵢ · δx)
   ```

   It starts at `μ = λ`. Each inner iteration is one forward and back solve with the factor already made. Its fixed point is the solution of the saddle-point system of the active set (the tissue's matrix bordered by the active gaps' rows), without forming that system: **condensed, not enlarged**. The pattern is the one faer already factorises.
4. **Update.** `λ ← max(0, μ)` on the active set and 0 elsewhere. The search's energy and forces are corrected for the new pressures. `δx` is then the Newton step of that energy, and the line search takes it.
5. **Convergence test.** A search is balanced only when the forces are within the force tolerance (10 mN) *and* every reading meets `Aᵢ |λᵢ − max(0, λᵢ − k gᵢ)| ≤ 10 mN`.
6. **Safeguard.** The inner iteration contracts only where the tissue's part of `M` is positive semi-definite. The exact stiffness need not be: the first run without this check diverged to a residual of 5e29 N while turning. An inner iterate that opens the linearised gaps further is not taken; the last one is used (counted as "cut back").

Implementation:

- **Terms.** `LiveObstacle` and `LiveMesh` wrap the existing bone and pair terms, reading their pressures from atomics (`Multipliers`) that the search may change. `System::complementarities` finds them.
- **Coupled tissue.** `CoupledTissue::solve_groups` builds them when the toggle is on, and writes the pressures back after the search. `solve_augmented` then skips the Uzawa pressure update, because the pressures are already solved for, and only retakes the pairs' planes while a point lies deeper than 0.4 mm in B's triangles.
- **Reporting.** The existing terms read the final pressures, so loads, joint forces, contact pressures and node forces are reported unchanged.

**Geometry.**

- **Bone: per iteration.** The bone's gap and normal are read at every evaluation, as today. Within a search the bone geometry is updated each iteration, consistent with the energy. Its curvature term stays in `M`.
- **Pairs: per search.** The pairs' planes are frozen per search, as today, and taken again between searches.

**Energy implications.**

- **At the solution.** At a converged search every reading has `p = λ`. Each reading's contact energy `A (p² − λ²) / 2k` is then zero: the contact stores no energy, and its forces are constraint forces.
- **Pressure updates.** The in-solve pressure updates of today change nothing at a converged search, because `λ` already equals `p`.
- **What remains.** The only change of potential between searches is the pairs' re-taken planes. At a point lying on its old plane, the new plane through a nearby closest point gives a gap of second order in the sliding distance. The energy change is about `−A λ g'`.
- **Within a search.** The potential changes at every iteration, because `λ` does. The line search is on the energy with the new `λ`, so it is a merit function per iteration, not one function for the whole search.

**Compliance, tried and removed.** A compliance (`g + λ/κ ≥ 0`), intended to keep an over-constrained active set solvable, converged on the test block for `κ = 1, 3, 10⁴ k` and failed for `10 k` and `100 k`. It was taken out.

**Hybrid, tried and removed.** Pressure updates only in iterations that start below 1 N failed the curl's first balance: 4.17 N left after 400 iterations. It was taken out.

### 2.2 Switching counts (`TISSUE_PATH=switching`)

- **Observe-only mode.** `Semismooth { observe_only: true }` builds the same live terms but never changes a pressure.
- **What is counted.** At every Newton iteration (`semismooth::observe`), each contact term's active set is read and compared with the previous iteration's in the same search. Entries and exits are counted per (body, other body or bone) pair. Switches arriving at a shape with less than 1 N unbalanced are counted separately, as are the shapes below 1 N reached by any switch.
- **Iterations below 1 N.** These are counted on every path (`semismooth::work`). A relaxed atomic addition changes no result.
- **Output.** `solver_cost.rs` prints the counts after each phase and `tissue_lift.rs` after the curl.

### 2.3 Files

- New: `crates/biomech/src/tissue/semismooth.rs`, `crates/biomech/tests/tissue_semismooth.rs`.
- Small edits:
  - `system.rs`: `EnergyTerm::complementarity`, `System::complementarities`;
  - `newton.rs`: the option, the observation, the update and the convergence test, all behind the option;
  - `coupled.rs`: `LiveStores`, `system_with`, the pressures written back and the update skipped;
  - `contact.rs` and `mesh_contact.rs`: two functions and a type made `pub(super)`;
  - `biomech_arm/tests/common/solver.rs`, `solver_cost.rs`, `tissue_lift.rs`: the keys and the printing.

## 3. Bit-exactness

- **Reference.** P5's last default run (`p5/dumps2/off-*`, made on the code merged as `25f5b505`, which P5 checked against its own base).
- **Off.** With every toggle off, `solver_cost.rs`'s 14 state files (`settled`, `turned`, `step1`–`step12`; every node to all digits, energies, joint and contact forces, deepest contacts, pose, activations) are identical byte for byte (`cmp`).
- **`switching`.** With `switching` the same 14 files are identical to the off run's. Its 12-step work counts are identical too.
- **Unit test.** `watching_the_switching_changes_nothing_and_counts_it` checks bitwise equality on the block.

## 4. The curl's setup and first 12 steps (`solver_cost.rs`, 8 mm cubes)

Iterations are counted, so they do not depend on the machine's load. Wall times are on a loaded machine: off and switching ran with 4 threads side by side, and semismooth with 8 threads, so the wall times are indicative only.

| phase | off: iterations (below 1 N) | semismooth: iterations (below 1 N) | semismooth: solves with the factor, cut back |
|---|---|---|---|
| first balance | 126 (43) | 195 (91) | 3,440, 18 |
| turn to 20° | 322 (136) | 2,533 (1,029); 46 searches against 16 (halvings) | 34,564, 988 |
| 12 steps of 5 ms | 296 (132) | 592 (86) | 11,707, 133 |
| wall, 12 steps | 6.4 s a step | 18.7 s a step | |

Results after step 12, semismooth against off (`compare_two_states`):

| quantity | off | semismooth |
|---|---|---|
| elbow angle | 19.372093° | 19.370225° (−0.0019°) |
| elbow tissue moment | 3.905026 N·m | 3.920235 N·m (+0.015 N·m) |
| contact part of the joint force | −0.0174 N·m | −0.0209 N·m |
| deepest point in bone | 0.381 mm | 0.00028 mm |
| deepest point between muscles | 0.131 mm | 0.00070 mm |
| stored energy | 0.6006 J | 0.5946 J |
| stored energy changed by pressure and plane updates since the start | 0.113 J | 0.077 J |
| activations | — | up to +0.2 % (flexors) |
| nodes, median apart per body | — | 0.0001–0.34 mm |
| nodes, largest apart | — | 38 mm (biceps short head), 24 mm (pronator teres), 14 mm (ECRL); others ≤ 6.7 mm |

**Reading.**

- The joint's result moves by far less than the I46 spread (0.21°, 0.52 N·m).
- The gaps are closed, as intended.
- A few nodes of three bodies end in another local balance, tens of millimetres away. This is I46's multiplicity, not an error of the method (judgement): the medians are below 0.34 mm.
- The cost is two to eight times the iterations. Below 1 N the semismooth path spends fewer iterations (86 against 132). It spends many more far from the balance, where the active set and the pressures change together and the inner iteration often cannot contract (133 cut-backs in 592 iterations).

## 5. Which pairs switch (owner's question; for R13c)

**What is counted.** At every Newton iteration of every search, each contact term's active set (the readings with `λ − k g > 0`) is compared with the one at the previous iteration of the same search.

- **A switch** is a reading entering or leaving contact.
- **"Near balance"** counts the switches that arrive at a shape with less than 1 N unbalanced, the regime P3 found half the iterations in.
- **Direction.** A muscle–muscle pair is counted in both directions (A's points against B, and B's against A) and summed here.
- **Readings.** Muscle–muscle readings are A's points against B's held planes. Muscle–bone readings are A's points against the bone's distance grid.

**Source.** The whole 2 kg curl (`tissue_lift.rs`, `TISSUE_PATH=switching`, 340 steps of 5 ms, 376 solves), which reproduced the committed recording byte for byte. Its totals:

- 5,357 iterations, 2,542 of them starting below 1 N;
- 6,760 switches, 731 of them near the balance;
- 403 of the shapes below 1 N reached by any switch at all.

| pair | kind | switches | share | switches near the balance | share near the balance | mean readings in contact (sum of both directions) |
|---|---|---|---|---|---|---|
| pronator teres – radius | muscle–bone | 1,687 | 25.0 % | 64 | 8.8 % | 8.9 |
| ECRL – radius | muscle–bone | 1,003 | 14.8 % | 179 | 24.5 % | 3.0 |
| brachioradialis – ECRL | muscle–muscle | 457 | 6.8 % | 49 | 6.7 % | 5.4 |
| brachialis – triceps medial head | muscle–muscle | 437 | 6.5 % | 74 | 10.1 % | 9.9 |
| brachioradialis – radius | muscle–bone | 429 | 6.3 % | 0 | 0 | 1.5 |
| triceps medial head – humerus | muscle–bone | 423 | 6.3 % | 48 | 6.6 % | 12.4 |
| brachialis – brachioradialis | muscle–muscle | 346 | 5.1 % | 66 | 9.0 % | 21.7 |
| ECRL – pronator teres | muscle–muscle | 288 | 4.3 % | 21 | 2.9 % | 2.2 |
| triceps lateral – medial head | muscle–muscle | 256 | 3.8 % | 44 | 6.0 % | 4.3 |
| triceps long – medial head | muscle–muscle | 256 | 3.8 % | 38 | 5.2 % | 15.6 |
| brachioradialis – pronator teres | muscle–muscle | 239 | 3.5 % | 21 | 2.9 % | 2.6 |
| biceps long head – pronator teres | muscle–muscle | 185 | 2.7 % | 9 | 1.2 % | 2.9 |
| biceps long head – brachialis | muscle–muscle | 163 | 2.4 % | 25 | 3.4 % | 7.4 |
| triceps lateral – long head | muscle–muscle | 162 | 2.4 % | 18 | 2.5 % | 5.8 |
| biceps long – short head | muscle–muscle | 155 | 2.3 % | 47 | 6.4 % | 30.1 |
| brachialis – pronator teres | muscle–muscle | 111 | 1.6 % | 5 | 0.7 % | 5.2 |
| biceps long head – humerus | muscle–bone | 78 | 1.2 % | 7 | 1.0 % | 3.3 |
| brachialis – humerus | muscle–bone | 45 | 0.7 % | 12 | 1.6 % | 8.9 |
| brachioradialis – humerus | muscle–bone | 17 | 0.3 % | 2 | 0.3 % | 0.5 |
| triceps lateral head – humerus | muscle–bone | 17 | 0.3 % | 1 | 0.1 % | 1.3 |
| biceps short head – brachialis | muscle–muscle | 4 | 0.1 % | 1 | 0.1 % | 0.1 |
| brachialis – triceps lateral head | muscle–muscle | 2 | 0 | 0 | 0 | 0.4 |

The remaining 34 muscle–bone and muscle–muscle terms never switched, and most never touched.

**Totals by kind:** muscle–bone 3,699 switches (55 %), 313 near the balance (43 %); muscle–muscle 3,061 (45 %), 418 near the balance (57 %). There is no ligament or capsule body in the curl. The elbow's ligaments are a separate model (`real_elbow.rs`) with little contact, so muscle–ligament switching cannot be measured on this curl.

**With the toggle (first 12 steps of the curl, `solver_cost.rs`).** The off counts come from `switching`, the on counts from `semismooth`. Switches, with those near the balance in brackets:

| pair | off | semismooth |
|---|---|---|
| brachioradialis – ECRL | 206 (23) | 325 (4) |
| ECRL – radius | 110 (3) | 186 (6) |
| brachioradialis – pronator teres | 37 (8) | 133 (1) |
| pronator teres – radius | 23 (0) | 68 (0) |
| biceps long – short head | 17 (9) | 18 (5) |
| brachialis – humerus | 15 (5) | 9 (3) |
| brachialis – triceps medial head | 14 (6) | 7 (2) |
| triceps long – medial head | 13 (2) | 21 (7) |
| triceps medial head – humerus | 13 (3) | 25 (0) |
| brachialis – brachioradialis | 12 (6) | 13 (1) |
| all pairs | 489 (67) | 872 (30) |

Semismooth Newton switches more in all, because each iteration moves the pressures as well as the shape. It switches less near the balance (30 against 67 switches).

**What this says for R13c (judgement).**

1. **The forearm group switches most.** Brachioradialis, ECRL and pronator teres against the radius and against each other make 61 % of all switching (4,103 of 6,760, the sum of their six rows). Over the curl the radius rotates under them while they lie on it. Their muscle–muscle interfaces (BR–ECRL, BR–PT, ECRL–PT) are anatomically joined by fascia and intermuscular septa (not looked up for this round), so they are the first candidates for a permanent tied-normal, sliding-tangential interface.
2. **The muscle–bone contacts that switch most** (PT and ECRL on the radius) are not neighbours joined by connective tissue in the same way. A muscle sliding over a bone's surface is closer to true unilateral contact, so a permanent tie there is a modelling change, not a correction (judgement).
3. **Brachialis – triceps medial head** (6.5 %, the most switching near the balance after ECRL–radius) and **brachialis – brachioradialis** (5 %) are the upper arm's candidates. Brachialis and the triceps medial head lie on either side of the lateral intermuscular septum, which joins them.
4. **The three triceps heads** (8 % together) are one muscle with a common tendon. A permanent interface among them is natural.
5. **Near the balance** the switching is small whatever is done. Making the forearm group and brachialis–triceps permanent would remove about 56 % of the 731 near-balance switches (408). But those switches touch only 16 % of the near-balance shapes, so the expected saving in iterations is small (judgement). R13c's case for permanent interfaces should rest on anatomy and on the pressure updates between searches (P5's energy), not on Newton's convergence.

## 6. The trapezoidal rule with semismooth contact (fast curl)

**Run.** P5's fast curl: 1 kg, 20° → 110° in 0.3 s after a 0.1 s lead-in, 5 ms steps, `TISSUE_PATH=gravity,dynamics=trapezoidal`, now with `semismooth`. It was stopped at 0.140 s, as P5's was at 0.135 s.

| t (s) | tissue kinetic energy, P5 (trapezoidal, Uzawa updates) | trapezoidal with semismooth |
|---|---|---|
| 0.085 | 8.7e-4 J | 2.3e-4 J |
| 0.100 | 2.3e-3 J | 1.3e-3 J |
| 0.110 | 4.5e-3 J | 2.7e-3 J |
| 0.120 | 1.7e-2 J | 4.6e-3 J |
| 0.125 | 9.9e-2 J | 1.1e-2 J |
| 0.130 | 0.49 J | 5.6e-2 J |
| 0.135 | 1.18 J | 0.13 J |
| 0.140 | (stopped) | 0.67 J |

**Iterations.**

| interval | P5 (Uzawa updates) | semismooth |
|---|---|---|
| lead-in, 0.005–0.085 s (17 solves) | 597 | 694 |
| move, 0.090–0.135 s (46 solves) | 1,882 | 1,237 |

**Reading.**

- **The energy gain shrinks.** In the move it is a quarter to a ninth of P5's at the same time. The growth is delayed by about 5 ms.
- **But it is not removed.** The tissue's kinetic energy still grows exponentially, about fivefold every 5 ms after 0.125 s, against an expected peak of about 0.04 J. The trapezoidal rule still fails with this contact.
- **Why it still fails (judgement).** The pressures no longer jump between searches, but two things still change the potential from step to step:
  - the pairs' planes are taken again at every solve, and again within it while a point lies deeper than 0.4 mm in B's triangles;
  - the active set and the pressures are those of each step's KKT point. A constraint that switches on with a jump in force is not a smooth conservative potential, so a non-dissipative integrator is not energy-stable with it.

  Making the planes fixed per step, and following the bone's curvature with a smooth barrier or a fixed linearisation, would be the next test. Owner decision 3 of P5 stands.

## 7. Tests and checks

- **New tests:** `crates/biomech/tests/tissue_semismooth.rs`.
  - `semismooth_contact_closes_the_gaps_the_penalty_leaves_open_in_one_search`, on the plate block of `tissue_contact.rs`, with a penalty sized for a twentieth of the weight's pressure:
    - penalty: 19.4 nominal depths in 10 iterations;
    - semismooth: 5.9e-6 nominal depths in 6 iterations;
    - the plate carries 8.000000000 N, and the complementarity residual is 9e-9 N.
  - `watching_the_switching_changes_nothing_and_counts_it`: observe-only gives the penalty's search bit for bit.
- **Workspace tests** (`cargo test --release --workspace --no-fail-fast`): 912 passed, 7 failed. The failures are the known seven: elbow strength (Frey-Law), wrist strength, the atlas arm's 2 kg curl, shoulder fibre lengths (supraspinatus), `a_muscle_held_at_both_ends_pulls…`, and the two chapter-table tests.
- **Clippy:** with and without `biomech/parallel`, all targets: clean.
- **Formatting:** `cargo fmt --check` clean.
- **WASM build and book:** `./book/build.sh` built the labs for wasm32 and the book. The new module has no native-only code; on wasm32 the direct solver's `predicted` returns `None`, so the semismooth update is skipped.
- **Labs:** `node tools/labcheck/labcheck.mjs` checked 74 laboratories, 0 failed.
- **Bit-exactness:** section 3, and the whole curl with `switching` (section 5).

## 8. Owner decisions

1. **Semismooth contact as built: do not adopt.**
   - It closes the gaps exactly, but costs 2–8× the iterations.
   - The near-balance stalls it was meant to cure are mostly not caused by switching.
   - It does not make the trapezoidal rule stable, though it cuts the energy kicks several-fold.
   - Keep it as a toggle, or remove it.
   - The 2 kg curl was not run with it: the 12-step cost (2.9× the wall time a step) did not meet the brief's condition.
2. **Permanent interfaces (R13c).** Use section 5's per-pair counts. The pairs whose switching dominates are listed there.
3. **What the near-balance iterations are.** 84 % of the iterations taken below 1 N follow no contact switch at all. They come with the projected (positive) stiffness, which 68–78 % of iterations use (judgement: its convergence is linear). The levers are P3's shifts and trust-region ideas, or a better treatment of negative curvature; contact is not.

## Sources

Registered: `hintermueller2002`, `alart-curnier-1991`, `popp2009`, `simo-laursen-1992`, `nocedal-wright-2006`, `wriggers2006-contact`, `nike3d-manual-1995`. None was re-read for this round. The method is built from their standard statements, and is held by its own tests.

New:

| id (proposed) | citation | DOI | read |
|---|---|---|---|
| `hueeber-wohlmuth-2005` | Hüeber S, Wohlmuth BI (2005). A primal–dual active set strategy for non-linear multibody contact problems. Computer Methods in Applied Mechanics and Engineering 194(27–29):3147–3166 | 10.1016/j.cma.2004.08.006 | not read; named by the brief; the method is described from general knowledge |
