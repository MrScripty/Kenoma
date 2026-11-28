# P19: what the default curl's Newton iterations cost, and the halved moves

Round P19 (lane S), 2026-11-27, on branch `worktree-agent-a66bf1d86e2ea6b64` from `feature/accurate-arm-baseline` at `300a4d70`. It builds on P16 (`reports/p16-near-balance.md`, the near-balance iterations), P11 (`p11-stiffness-fallback.md`, the fallbacks and `ncg,lm=100`) and P17 (`p17-new-defaults.md`, today's defaults), and on tissue rounds 16 and 17 for the curl's cost (8,043 iterations in tissue round 17's recording).

**Labels.** *Measured* numbers come from this round's runs (logs, records and recordings in the worktree's `target/p19/`, not committed). **(judgement)** marks a reading no single number states. The machine was shared: load average 20–70 on 24 threads for the base curl, 12–15 for the others, below 1 after a restart for the last. Wall times are given for the record; the comparisons rest on the counts (assemblies, line-search trials, factorisations), which do not depend on the load, and on the time this round now records inside the searches (assemblies, trials, factorisations).

## Summary

- **Diagnosis of the halved moves (the default 2 kg curl, `near` records; changes no result: the recording is byte for byte the base's).**
  - **When:** 65 of the curl's 345 solves (19 %). Their first search **fails at its start, before any iteration**: the shape with the bound nodes moved to the bones' new place (and the free nodes extrapolated from the last step) has a brick turned inside out, so its first assembly fails. No iterations are lost in the failed searches (P16's guess of "400 iterations" was wrong: none of the 65 reached an iteration).
  - **Why:** the bound nodes move by a median **2.1 mm** in those steps (0.40 mm in all steps): the steps of the fast part of the curl, where the bones move 2.5–4.2 mm in 5 ms. Moving the bound nodes alone shears the bricks beside them until one inverts. In 25 small moves (median 0.22 mm) the extrapolation of the free nodes did it: the whole move again from the step's start shape succeeds.
  - **What each halving gains:** the whole move again from the start (depth 0) succeeds in 25 of 65 (all the small moves); halves (depth 1) succeed for moves of 1.6–2.6 mm (13 solves, median 69 iterations); moves of 2.5–4.2 mm need quarters (27 solves, median 98 iterations, four searches of 13–65 iterations each). Each halving only makes the start evaluable: the halves start at a median 1.3 × 10¹¹ N and the quarters at 3.5 × 10⁵ N, nearly inverted bricks that the search must first untangle. An ordinary solve takes a median 6 iterations.
  - **What they cost: 3,935 of the curl's 7,415 iterations (53 %)**, for a fifth of the solves; 1,200 of the 2,871 iterations begun below 1 N (42 %).
  - **Where the time goes** (new timers, 8 threads): assemblies 549 s, line-search trials 231 s and factorisations 191 s of the 1,517 s of steps. Half the factorisations (7,387 of 15,144) are of the Levenberg–Marquardt shift's first try in each iteration, which fails. The line search takes 2.1 trials an iteration (2.5 in the halved searches above 1 N, 1.6 in the first searches below 1 N).
- **Built, all off by default; with every toggle off the setup and 12 steps write the base's 28 state files byte for byte and the whole curl writes the base's recording byte for byte.**
  - `near` now also records how each search ended (balanced, energy test, iteration limit, line search, failed at the start or within) and how far its bound nodes moved, keeps the searches that end in an error (P16 lost them), and numbers the halving depth (`halving0` … `halving3`); the counters time the assemblies and line-search trials.
  - **`predict-carry`:** a search of a carried move starts from the **tangent prediction** of the move (new, `economy::bound_predictor`): the free nodes moved by `−(K + σI)⁻¹(r + KΔ)` from the step's start shape, `Δ` the bound nodes' move, `K` the exact stiffness there (`σ` = 0, or from 1 N/m raised fourfold until it factorises). The bricks beside the bound nodes are carried with them instead of being sheared.
  - **`predict-start`:** the same prediction for every step's first search, from the extrapolated shape.
  - **`cubic`:** the line search shortens a rejected step to the minimum of the cubic through the start and the last two trials (Nocedal & Wright §3.5).
  - **`hold-shift`:** with `lm=`, each iteration's shifts start from the raise that last factorised, not a quarter of it.
  - Refuted by the diagnosis and removed: going straight to the halves (25 of 65 whole retries succeed).
- **The whole curl with `predict-carry`:** **4,570 iterations against 7,415 (0.62), assemblies 0.64, line-search trials 0.54, factorisations 0.60; 903 s of steps against 1,517 s (0.60)**; MET, end 0.04° from 110° (base 0.05°), stray 0.95° from the move's start (0.86°), into bone 0.55 mm (0.63), between paired muscles 0.39 mm (0.74). **But it is not within the I46 tolerances of the default**: over the 35 frames the elbow differs by up to **0.56°** (tolerance 0.13°), the joint force by 0.68 N·m, the pulls by 22.7 N (4.6 N) and the activations by 0.058; the differences stay below 0.04° and 0.1 N·m until 0.45 s, grow in the fast part of the move and are largest in the overshoot and settling around 110° (1.05–1.35 s); at the end (1.70 s) 0.014°.
- **But the default curl itself does not stay within those tolerances.** The same default with the Levenberg–Marquardt shift changed by one part in 10⁵ (`lm=100.001`, physically nothing) differs from the default by up to **0.40°, 0.50 N·m, 14.5 N and 0.034 activation**, in the same frames, and takes 6,179 iterations instead of 7,415. A second `predict-carry` run with that shift (4,232 iterations) differs from the default by 0.23°, 0.51 N·m and 13.7 N. So the curl's transient around 110° is sensitive to any change of path at the level of a few tenths of a degree; `predict-carry`'s differences (0.23–0.56°) are of the size of the default's own (0.40°), and the I46 tolerances (0.13°, 4.6 N, set in tissue round 9 before the tissue had inertia and the controller its model error) are below the default's reproducibility under a negligible perturbation. **By the rule `predict-carry` cannot become the default, and neither can any other change of path: I have not switched it.** Over the two pairs of runs it takes **0.65 of the default's iterations** (4,401 against 6,797 on average), 0.67 of its assemblies, 0.60 of its line-search trials and 0.63 of its factorisations.
- **The setup and 12 steps** (table, section 4): `predict-carry` halves the turning's iterations (252 against 483); the 12 steps after a different turning are not comparable step by step (section 4). `predict-start` (every step's first search predicted) does about as well in the turning (223) but adds an assembly and factorisations to every step; `cubic` makes the turning dearer (664) and moves step 12's moment most (+0.080 N·m); `hold-shift` (on the merged base) saves factorisations (283 / 1,699 / 381 against 392 / 2,431 / 452) but takes more iterations (271 / 1,141 / 313 against 196 / 1,004 / 261): the larger shift shortens the steps; not worth a curl.
- **For the owner** (section 6): a tolerance for path changes that the default itself meets, then whether `predict-carry` (0.65 of the iterations) becomes the default.

## 1. What was built

Module `biomech::tissue::economy` (new): `EconomyOptions` in `PathOptions::economy`, `bound_predictor`, the cubic rule. Parsed in `crates/biomech_arm/tests/common/solver.rs` (`TISSUE_PATH` items `predict-carry`, `predict-start`, `cubic`, `hold-shift`).

| Item | Field | What it does |
|---|---|---|
| `predict-carry` | `predict_carry` | Each search of `CoupledTissue::carry` (a step whose first search failed: the whole move again, then halves) starts from `bound_predictor` of its move from where it begins, instead of the shape with the bound nodes moved alone; if the prediction cannot be made or evaluated (also with half or a quarter of its free motion), the base's guess |
| `predict-start` | `predict_start` | Every step's first search starts from `bound_predictor` of the move from the extrapolated shape |
| `cubic` | `cubic` | The line search's next scale after a rejection: the minimum of the quadratic (first rejection) or of the cubic through the last two trials, kept within 0.1–0.5 of the scale; a step rejected because a brick inverted is still halved |
| `hold-shift` | `hold_shift` | With `lm=`, the shift ladder of each iteration starts from the raise that last factorised in the search instead of a quarter of it |
| `near` (extended) | — | `SearchRecord::end` (`SearchEnd`) and `bound_move`; searches dropped by an error are recorded (`Drop` of the observer); `SearchOrigin::Halving(depth)`; the CSV's search lines gain two columns |
| (counters) | — | `assemblies … s, line-search trials … s` after the factorisations' time in every work line |

Shared files edited (small): `newton.rs` (the observer made before the first assembly, the end kinds, the cubic call, the timers, `hold_shift`), `coupled.rs` (the two prediction hooks, the halving depth and bound move records), `near_balance.rs`, `counters.rs`, `mod.rs`. No physics changed: every option chooses only where a search starts or how it steps to a shape that passes the same balance test.

## 2. Bit-exactness

- **Setup and 12 steps** (`solver_cost.rs`, `SOLVER_DUMP`): the base binary (`300a4d70`) and this round's with every toggle off: **28 of 28 files byte for byte.**
- **Whole curl with `near`** against the base binary's curl: the recording **byte for byte** (`cmp`), the same counts (639 searches, 7,415 iterations, 8,054 assemblies, 15,916 trials, 15,144 factorisations).
- Unit tests: `economy.rs` (the quadratic and cubic rules, their bounds), `near_balance.rs` (the halving depth survives its code), `tests/tissue_extension.rs`: `cubic` reaches the twisted bar's balance (2.2 × 10⁻¹⁰ m from the default's), and `the_tangent_prediction_of_a_bound_move_starts_nearer_its_balance` (a tied bar pulled from 2 to 4 mm: the largest force at the start falls from 12.4 N to 0.072 N and the search from 6 iterations to 2, to the same balance within 10⁻⁷ m). Under a twist the tangent's straight-line motion of a turning node changes the nearly incompressible bricks' volume to second order: from 0.30 to 0.35 rad the prediction starts at 0.17 N against 0.05 N for the bound nodes moved alone (measured, not asserted).

## 3. The diagnosis, measured

Whole 2 kg curl, every default, `TISSUE_PATH=near`, 340 steps of 5 ms, 345 solves.

| Solves by what happened | Solves | Iterations (all their searches) | Median a solve | Bound move, median (range) |
|---|---|---|---|---|
| first search balanced | 280 | 3,343 | 6 | 0.27 mm (0–4.15) |
| failed at the start; the whole move from the start shape balanced | 25 | 381 | 16 | 0.22 mm (0–1.16) |
| failed; whole failed; two halves balanced | 13 | 1,043 | 69 | 2.07 mm (1.63–2.58) |
| failed; whole and both halves failed; four quarters balanced | 27 | 2,648 | 98 | 3.15 mm (2.53–4.15) |

- Every failed search failed **at its start** (`failed-start`): 65 first searches, 40 whole retries, 54 halves. None failed by the iteration limit or the line search.
- The searches that balance start at a median force of: first searches 20 N; whole retries 42 N; halves 1.3 × 10¹¹ N; quarters 3.5 × 10⁵ N.
- Line search, trials per iteration (and share of steps cut): carried searches above 1 N 2.50 (39 %), below 1 N 1.78 (39 %); first searches above 1 N 2.49 (29 %), below 1 N 1.59 (27 %); after pressure updates 1.1–1.2 (7–16 %).
- Time inside the searches: assemblies 549 s (36 % of the steps' 1,517 s), trials 231 s (15 %), factorisations 191 s (13 %); 7,387 of the 15,144 factorisations are failed shifted tries.

**Reading (judgement).** The halved moves are not a convergence problem but a starting-shape problem: the move of the bound nodes is applied to them alone, and the bricks beside them cannot take a 2–4 mm shear. Halving makes the start evaluable but nearly inverted, so each quarter search spends 15–65 iterations untangling it. Carrying the free nodes with the move removes the cause.

## 4. The toggles on the setup and 12 steps

`solver_cost.rs`, 8 threads, load 12–15, one run at a time. Iterations, line-search trials and factorisations: first balance / turning to 20° / 12 steps; wall time of the three phases; the elbow after step 12 (off: 19.210501°, 3.993130 N·m).

| Way | Iterations | Line-search trials | Factorisations | Wall (s) | Step 12: angle, moment |
|---|---|---|---|---|---|
| off (base, 28/28 dumps byte for byte) | 216 / 483 / 446 | 339 / 1,406 / 953 | 433 / 1,168 / 813 | 33 / 95 / 91 | 19.210501°, 3.993130 N·m |
| `predict-carry` | 216 / **252** / 199 | 339 / 540 / 334 | 433 / 689 / 325 | 34 / 55 / 44 | −0.0010°, +0.0031 N·m |
| `predict-start,predict-carry` | 221 / **223** / 221 | 378 / 472 / 346 | 465 / 606 / 524 | 33 / 47 / 52 | +0.0006°, +0.0136 N·m |
| `cubic` | 209 / 664 / 163 | 379 / 1,703 / 221 | 406 / 1,479 / 269 | 30 / 112 / 39 | −0.0002°, +0.0803 N·m |

On the merged base (`cecb275b`, nerves round 1 and the membranes of tissue round 18 in; its first balance and turning differ from `300a4d70`'s), every toggle off against that base's binary: **28 of 28 files byte for byte**; and:

| Way (merged base) | Iterations | Line-search trials | Factorisations | Step 12: angle, moment |
|---|---|---|---|---|
| off | 196 / 1,004 / 261 | 296 / 2,778 / 436 | 392 / 2,431 / 452 | 19.203205°, 3.987933 N·m |
| `hold-shift` | 271 / 1,141 / 313 | 290 / 2,501 / 402 | 283 / 1,699 / 381 | −0.0012°, +0.0076 N·m |

The turning (9 solves of 2.2°, bound moves of 4.4 mm, four of them halved to quarters in the base) is the direct test of the carried searches. The 12 steps follow from the turning's end, which every path changes; the base's turning leaves a state from which the 12 steps take 446 iterations, and the other paths' states take 163–221 (judgement: the 12 steps' cost depends on where the turning ended more than on the toggle, so they are no ranking).

## 5. The whole 2 kg curl

`tissue_lift.rs`, 8 threads, one curl at a time.

| | Default (`near`, the base's recording byte for byte) | Default, `lm=100.001` | `predict-carry` | `predict-carry,lm=100.001` |
|---|---|---|---|---|
| Searches; iterations (a solve) | 639; **7,415** (13.9 incl. failed) | 631; 6,179 | 495; **4,570** | 490; **4,232** |
| Assemblies; line-search trials; factorisations (failed shifted tries) | 8,054; 15,916; 15,144 (7,387) | 6,820; 13,054; 12,840 (6,325) | 5,190; 8,667; 9,031 (3,610) | 4,845; 8,721; 8,566 (3,516) |
| Inside the searches: assemblies; trials; factorisations (s) | 549; 231; 191 | 1,023; 388; 330 (loaded) | 323; 113; 106 | 405; 136; 119 |
| Steps' wall time (load) | 1,517 s (12–15) | 2,805 s (15–20) | **903 s** (12–15) | 1,131 s (6–11) |
| Claim | MET | MET | MET | MET |
| End: off 110°; stray from the move's start | 0.05°; 0.86° | 0.07°; 1.03° | 0.04°; 0.95° | 0.09°; 0.92° |
| Into bone; between paired muscles; deepest overlap | 0.63; 0.74; 0.39 mm | 0.40; 0.40; 0.40 mm | 0.55; 0.39; 0.37 mm | 0.40; 0.40; 0.40 mm |
| At 1.70 s: wanted; model-error estimate; tissue; line muscles in the same state (N·m) | 6.89; −12.70; 5.88; 18.48 | 6.35; −13.00; 5.77; 18.40 | 6.57; −12.01; 5.86; 17.60 | 6.62; −12.75; 5.79; 18.33 |
| Brachialis at the end: activation; pull | 0.501; 165.1 N | 0.504; 166.5 N | 0.482; 163.2 N | 0.500; 172.1 N |
| Work: tissue on the skeleton; skeleton gained; unaccounted | 10.193; 10.446; −0.0000 J | 10.198; 10.448; −0.0000 J | 10.201; 10.444; −0.0000 J | 10.196; 10.450; −0.0000 J |
| Fibres delivered | 12.298 J | 12.185 J | 12.218 J | 12.087 J |
| **Largest difference from the default over the 35 frames**: angle; joint force; pull; activation; surface | — | 0.40°; 0.50 N·m; 14.5 N; 0.034; 19.1 mm | 0.56°; 0.68 N·m; 22.7 N; 0.058; 21.3 mm | 0.23°; 0.51 N·m; 13.7 N; 0.023; 19.9 mm |

- **Where the differences arise** (frame by frame, `predict-carry` against the default): below 0.04° and 0.1 N·m until 0.45 s; 0.09° at 0.55 s; then the fast part of the move and the overshoot and settling at 110° (0.95–1.35 s: −0.16° to +0.56°), alternating in sign with the settling's period; 0.014° at 1.70 s. The perturbed default has the same pattern (−0.36° to +0.36° in 1.1–1.6 s).
- **Reading (judgement).** The curl's balances are not unique (I46) and the controller feeds the elbow's state back into the activations, so a different path to a balance of the same test becomes a different transient a few tenths of a degree away. The cost of the default is itself uncertain by about a fifth (7,415 against 6,179). `predict-carry` lowers it to two thirds in both pairs, by removing the cause found in section 3: in the default 53 % of the iterations are in carried searches.

## 6. For the owner

1. **The tolerance for path changes.** The I46 tolerances (0.13°, 4.6 N) are now tighter than the default curl's own reproducibility: a 10⁻⁵ change of the shift moves it by 0.40° and 14.5 N. A path change can only be judged against a band measured from the default itself (for example the spread of a few default runs with negligible perturbations, or a comparison of the hold's end state instead of the transient). Which do you want? Until it is set, no solver change can pass the rule.
2. **`predict-carry` as the default.** It takes 0.65 of the default's iterations and 0.60–0.67 of its assemblies, trials and factorisations over two pairs of runs, with differences from the default (0.23–0.56°) of the size of the default's own (0.40°), and the claim and contact checks met. Adopt it once the tolerance is settled? It is a starting guess only: the balance test is unchanged.
3. `predict-start` (every first search predicted), `cubic`, `hold-shift`: keep as off-by-default records, or remove. None was measured on the whole curl.
4. Not done in this round: an analytic stiffness for the anisotropic matrix (P17's item 5): the assemblies are 36 % of the steps' time, and their finite-difference part is the tissue lane's; factor reuse (`reuse=`) and the trust region (`trust`) were measured in P3 and P11 and not again.

## 7. Tests and checks

- **Workspace** (`cargo test --release --workspace --no-fail-fast`, merged `cecb275b`): **1,362 passed, 23 failed**, 106 ignored. All 23 are in files this round does not touch and are the base's: `atlas_forearm` 4 (wrist strength 3, fibre lengths), `atlas_shoulder` 1 (fibre lengths), `nerves` 3 (nerves round 1's three failing measured comparisons), and `biomech_labs` chapter numbers awaiting the book pass (`arm_catchup`, `arm_part`, `interfaces_remesh`, `joints`).
- **New tests:** `economy.rs` (3), `tests/tissue_extension.rs` (the predictor's test; `cubic` added to the twisted bar's ways). All pass.
- **Clippy** (`-p biomech -p biomech_arm --all-targets --features biomech/parallel -D warnings`): clean. **WASM:** `cargo check -p biomech --target wasm32-unknown-unknown` clean. **rustfmt** clean on the changed files.
- `arm_builder --check` passes; `python3 tools/book/sources.py check` ok (2,052 sources); `./book/build.sh` built; `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- **Long runs**, one at a time: setup and 12 steps ×9 (base, off, three toggles on `300a4d70`; base, off, `hold-shift` on `cecb275b`); whole curls ×5 (base binary; default with `near`; `predict-carry`; default and `predict-carry` with `lm=100.001`). One sensitivity curl was lost to a machine restart and run again.

## Sources

Registered and used: `nocedal-wright-2006` (§3.5, the interpolating line search; chapter 3 and 7 for the Newton steps), as in P3 and P16. No new sources.
