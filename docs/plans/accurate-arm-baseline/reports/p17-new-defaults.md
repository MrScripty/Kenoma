# P17: the researched physics as the tissue's defaults, and the curl re-recorded

Round P17, 2026-11-17. The owner approved (2026-11-17) switching the tissue simulation's defaults to the researched physics in one round and re-recording the curl once. Branch `worktree-agent-a5a14f331b5d3cee4`, from `feature/accurate-arm-baseline` at `190c19fe`. It builds on P5, P9, P11, P14, P15 and P16 (`reports/p5-tissue-dynamics.md`, `p9-tissue-damping.md`, `p11-stiffness-fallback.md`, `p14-rate-dependent-matrix.md`, `p15-lagged-contact.md`, `p16-near-balance.md`), R14c, R14d and R14j, P6 and P12 (stress display and replay player) and tissue round 12 (the triceps).

**Labels.** "Measured" numbers come from this round's runs; logs, dumps, ledgers, recordings and the stress file are in this worktree's `tmp/runs/` (not committed). **(judgement)** marks a judgement. "Derived" marks a value computed from measurements for a condition no study measured. **Machine:** load average 7–17 on 24 threads for most of the round (lower than earlier rounds); runs one at a time, `nice -n 10`, 8 threads.

## Summary

**Superseded in part by section 10** (2026-11-18): the tissue is relaxed over 9 stages, `volume-tolerance` is not a default, and the curl was re-recorded: MET, stray 1.86°, 5,318 iterations, 969 s, contact checks pass.

- **Built, all as toggles with `legacy` restoring the old path bit for bit** (28/28 dump files with the old model, `KENOMA_VARIANT=medial-114`):
  1. `matrix=prony` on **Green branches** with an exact finite-strain free energy (P14's form stays as `matrix=prony-qlv`). **The ledger now closes on the arm's fast curl:** residual 4.6 × 10⁻⁵ J (the unbalanced work), Prony stored energy at most 0.87 J (P14: 4,300 J), dissipation +1.10 J, positive in 281 of 282 steps (lowest −5.2 mJ; P14: −175 J).
  2. **Per-muscle cross-fibre ratio:** brachialis 0.2696 measured, biceps 0.6914 derived, 0.2696 elsewhere derived, in `tissue-spec.toml` and the register.
  3. **Stopping rule:** `estop=1e-6`, `balance-cap=0.01` (1 % of the smallest active pull, 0.14–0.5 N in the curl), `volume-tolerance` (force per unit node volume, floor 0.1). Within I46 of the strict stop on the 12 steps (0.028°, 0.025 N·m, medians ≤ 1.27 mm). **But the volume scaling costs 4.1 times the iterations of the strict stop**, and the energy stop saved nothing on the 12 steps with inertia on (failure against P16's expectation).
  4. **Medial head 85 mm** adopted; files rebuilt; `--check` passes. **The rebuilt tissue starts with 2.60 mm of overlap** between triceps heads (0.63 before).
  5. **Defaults switched** (`biomech_arm::tissue_defaults`). Without `ncg,lm=100` the new physics' first balance fails.
  6. **Stress file version 3** (lattice, raw and recovered) and **cut faces coloured** by the stress inside in the player.
  7. **Curl re-recorded** (version 2 with the load).
- **The new 2 kg curl: MET** (peak 110.3°, end 0.19° off), **stray 1.85°** (1.82°), **torque at the end 6.92 N·m** (7.04), **12,609 Newton iterations, 19.1 a solve** (5,357, 10.0), **1,933 s for the 340 steps, 2,731 s in all** (899 s), **folds 535** (430; 334 near the origins against 256). **Failure:** the run's own check of 1 mm between paired muscles fails (2.96 mm, triceps, at 0.00 s: the rebuilt tissue). From the committed recording: 0.46°, 0.52 N·m, 38 N, medians up to 4.7 mm (model and physics together).
- **The fast curl** (1 kg, 0.3 s) is NOT MET as before (peak 119.5°, 4.9° short at the end), 39.0 iterations a solve, 5,812 s.
- **Stress file:** 8.6 MB, not committed.
- **Workspace:** 1,133 passed, 15 failed: 3 of the known seven, and 12 chapter-matching tests that follow the 85 mm medial head (left for the book pass; `book-pass-numbers.md`).

## 1. What was built

| Step | What | Where |
|---|---|---|
| 1 | `matrix=prony` now uses **Green branches**: each Prony branch is a Maxwell element linear in the deviatoric Green strain, with an exact free energy `Q : 𝔸⁻¹ : Q / (4g)` (never negative) and a never-negative dissipation. P14's isochoric branches stay as `matrix=prony-qlv` | `biomech::tissue::prony` (`BranchStrain`, `green_unit_stress`, `green_branch_energy`) |
| 2 | `matrix-anisotropic` takes **each muscle's cross-fibre ratio** from the tissue definition: brachialis 0.2696 (measured), biceps long and short 0.6914 (derived from wave speeds), every other muscle 0.2696 (derived, brachialis's); `:r` uniform, `:uniform` P14's | `tissue-spec.toml` (`constants.matrix_transverse_ratio`, `muscles[…].matrix_transverse_ratio`), `register/tissue.toml`, `TissueDefinition`, `BodyInfo::matrix_transverse_ratio`, `biomech_arm::tissue_viscoelastic` (`TransverseRatio`) |
| 3 | **Stopping rule:** the energy stop `estop=1e-6` (P16) taken only while no free node's force exceeds `balance-cap=0.01` of the smallest active muscle pull (set before each solve from the last solve's pulls, floor the 10 mN tolerance); `volume-tolerance`: the force test per unit of node volume (each node's share of the tolerance its lumped volume over a whole cube's, floor 0.1) | `biomech::tissue::near_balance` (`force_cap`, `volume_scaled`, `tolerance_shares`, `scaled_largest`), `newton.rs` (3 small edits), `biomech_arm::tissue_elbow::BalanceCap` (`tissue_elbow/balance_cap.rs`) |
| 4 | **Triceps medial head 85 mm** (R14a2) in `spec.toml`; `arm.json`, `tissue.json` and their reports rebuilt; `--check` passes. Variant `medial-114` (with a new `own_tissue` option) rebuilds the old model | `models/arm/*`, `register/arm.toml`, `variants.toml`, `arm_builder::variants` |
| 5 | **Defaults switched:** `biomech_arm::tissue_defaults::DEFAULT_ITEMS`; a named item replaces the default of its key, `-key` drops it, **`legacy`** drops them all | `tissue_defaults.rs`; `tests/common/solver.rs` (`items()`, `balance_cap()`); `solver_cost.rs` reads the model through `common::variant` |
| 6 | **Stress file version 3:** the bricks' corner nodes once; per frame the node positions (u16 in the frame's box), the recovered stress at the nodes and the raw stress of each brick, nine channels each. Versions 1 and 2 still read; without a lattice the writer still writes version 2. **Player:** cut faces split to 2 mm and coloured by the stress inside, recovered (trilinear from the nodes) or raw (the brick's own); pointing at a face reads both | `biomech_arm::tissue_stress` (`VolumeHeader`, `BrickLattice`, `VolumeStress`, `brick_value`), `kenoma_desktop::replay::inside` (new), `player.rs`, `stress.rs`, `run.rs` |
| 7 | The committed curl re-recorded (version 2, with the load), and its version 3 stress file | `models/arm/recordings/elbow-curl.kenrun` |

The defaults (`DEFAULT_ITEMS`): `gravity`, `dynamics=bossak:0.5`, `start=consistent`, `matrix=prony`, `matrix-anisotropic`, `tendon=prony`, `damping=tendon`, `voigt-rate=backward`, `ncg`, `lm=100`, `estop=1e-6`, `balance-cap=0.01`, `volume-tolerance`.

## 2. Step 1: a free energy for the Prony matrix

**Why P14's estimate failed.** P14's branches evolve as `Q̇ + Q/τ = g Ṡ̂` with `Ŝ = 2∂ψ̂/∂C` of the neo-Hookean shape. For a nonlinear `ψ̂` no free energy is known for this evolution whose dissipation is never negative; Govindjee and Reese 1997 (recorded, not read in this round) compare Simo's model with a multiplicative one and treat it as valid near equilibrium, and a branch energy quadratic in a strain makes the linear evolution an exact Maxwell element (derived here, below). P14's `tr(CQCQ)/(4g)` is a small-strain estimate. On a brick sheared, stretched and squeezed to a fifth of its volume in 5 ms steps (new unit test), the isochoric branches book a step's dissipation of **−0.25** of the largest step's work.

**The fix.** Each branch is linear in the deviatoric Green strain `ε = dev E` (reference-frame deviator): `Qᵢ = 2gᵢ 𝔸 : (ε − εᵥ,ᵢ)`, with `𝔸` the matrix shape's small-strain form (`φ = |dev E|² − (1 − r)|T(E)|²`, `T` the transverse-shear projection about the fibre: shear modulus 1 in planes holding the fibre, `r` across them, the isotropic stiffness for an isochoric stretch along them, as `MatrixShape`). Then:

- the update `Qᵢ¹ = aᵢQᵢⁿ + gᵢβᵢ[Ŝ_G(E¹) − Ŝ_G(Eⁿ)]` is the exact solution of a Maxwell element in that strain (TPG 1970), unchanged in form, and the step stays one minimisation (`c φ(E) + H : E`, stiffness analytic: no finite differences);
- the free energy `Q : 𝔸⁻¹ : Q / (4g)` is exact at any strain and never negative; its dissipation `Q : 𝔸⁻¹ : Q / (2gτ)` is never negative;
- at small strain `Ŝ_G = 2 dev E = Ŝ` to first order: R14c's spectrum is kept;
- the equilibrium part stays `μ∞ ψ̂(F)` (neo-Hookean or transversely isotropic).

**Checks (measured).**

| Check | Result |
|---|---|
| Force = −∂energy, stiffness = ∂force (finite differences), isotropic and r = 0.27, both forms | pass (1e-6) |
| Rigid rotation of loaded branches: no stored or dissipated energy, no net force | pass |
| Small-strain moduli (shear 1 and r, isochoric stretch 3/2 ε², dilation 0); `Q:𝔸⁻¹:Q/(4g) = g ε:𝔸:ε` | pass (1e-12) |
| Squeeze to a fifth of the volume and back: stored ≥ 0, stored ≤ work done, lowest step's dissipation ≥ −2e-3 of the largest work | pass (isochoric: −0.25) |
| R14c tests 1, 2, 3, 7 and R14d T1–T7 with Green branches (`tests/tissue_prony.rs`) | 8 of 8 pass; block 9.3–9.5 Hz, ζ 0.161–0.168 against the law's 0.169; indentation ratio 7.25 (Palevski 7–14) |
| R14c test 2's rigid rotation (Prony line < 1e-14 J) | passes only with the test's balance solved to 1e-11 N: at the default 1e-7 N the Green branches book −9.5e-13 J (the work of the term's own force over 16 mm moves at the Newton tolerance; P14's form 4e-17 J). The test's solver tolerance was tightened; its assertion was not loosened |

**On the arm** (the step's test, the fast curl's ledger): section 6.

## 3. Step 2: the cross-fibre ratio per muscle

`gennisson2010` (proposed id, not yet registered; R14c section 2, read in full there):

| Muscle | Ratio | Label | From |
|---|---|---|---|
| brachialis | 0.2696 | measured | Table 1, at rest, 1.58 ± 0.15 kPa across / 5.86 ± 0.20 kPa along, n = 5 |
| biceps long | 0.6914 | derived | Table 2, passive at 90°, group velocities (2.27 / 2.73 m/s)² |
| biceps short | 0.6914 | derived | the long head's (not measured apart) |
| every other muscle | 0.2696 | derived | brachialis's |

The values are in `tissue-spec.toml` (labelled in their `kind` and notes) and in `register/tissue.toml` (keys `constants.matrix_transverse_ratio.value` and `muscles[…].matrix_transverse_ratio.value`; `sources.py check` passes). The same study's brachialis wave speeds would give 0.16, not 0.27: the step from speed to modulus is uncertain by that much (judgement, as P14 said).

## 4. Step 3: the stopping rule

**The proposal for the cap: 1 % of the smallest active muscle pull** (a body active from activation 0.05; floor 10 mN). A node force of that size can misplace at most 1 % of the weakest active muscle's pull, well inside I46's 6 N pull tolerance for every active muscle (judgement). In the slow curl the bodies counted active (activation 0.05 or more) pull from 14 N (extensor carpi radialis longus halfway through the move) to 100–120 N, so the cap runs from about 0.14 N to 0.5 N: below P16's largest leftover with `estop=1e-6` alone (0.76 N), above its median (63 mN). How often the cap bound was not counted (no counter was built; judgement: rarely, since `novol` and `estoponly` below differ by 5 iterations in 12 steps).

**Volume scaling**: a node passes when its force is at most 10 mN × (its lumped volume / a whole cube's), floor 0.1 (1 mN). This is a test of the unbalanced force per unit volume: interior nodes keep 10 mN, the nodes of partly filled cubes, where P16 found 42 % of the near-balance iterations, are held to their share.

**Against the strict stop** (the setup and 12 steps, everything else at the new defaults; the strict stop is the force test alone, 10 mN at every node):

| Stop | Iterations: first balance / turn to 20° / 12 steps | Wall: first balance / turn / 12 steps (s) | Step 12: angle, moment | From strict: angle, moment | Surfaces at step 12 from strict: largest / largest per-body median |
|---|---|---|---|---|---|
| strict (force test 10 mN) | 389 / 2,024 / 186 | 46 / 298 / 37 | 19.408280°, 3.871315 N·m | — | — |
| `estop=1e-6` alone | 389 / 1,603 / 259 | 52 / 251 / 42 | 19.403772°, 3.895236 | −0.0045°, +0.024 N·m | 11.7 / 0.80 mm |
| `estop`, `balance-cap=0.01` | 389 / 1,603 / 264 | 51 / 239 / 43 | 19.403812°, 3.896337 | −0.0045°, +0.025 N·m | 11.7 / 0.80 mm |
| **the full rule** (`estop`, cap, `volume-tolerance`) | **843 / 4,677 / 1,079** | **136 / 657 / 131** | 19.380381°, 3.896701 | −0.028°, +0.025 N·m | 12.4 / 1.27 mm |

- **Within I46 of the strict stop** (0.13°, surface medians 1.5 mm): every variant. The pulls are not in the dumps; the whole-curl comparison of section 6.2 has them.
- **The energy stop and its cap** cost nothing on the setup and save 21 % of the turning's iterations, but take 39 % more iterations over the 12 steps than the strict stop (259 against 186). With inertia and the Prony terms on, the steps begin closer to their balance and the energy test's gain (P16: 0.97 of the 12 steps' time without inertia) does not show on this sample. **Failure against P16's expectation, on this sample.**
- **The volume-scaled force test is the expensive part: 4.1 times the strict stop's iterations over the 12 steps (1,079 against 259), 2.9 times in the turning, 2.2 times in the first balance**, for a result within 0.03° of the strict one. The nodes of partly filled cubes, held to as little as 1 mN, are where the searches now spend their iterations (judgement from P16's finding that 42 % of the near-balance iterations sat on such nodes). It is in the defaults as approved; whether to keep it is the owner's (section 9).

## 5. Step 4: the medial head at 85 mm

`spec.toml`'s `triceps_medial` fibres: 0.085 m (R14a2, derived; source `friden2001deltoid`, locator as the variant's). `arm.json`: optimal fibre length 85.0 mm, tendon slack 25.0 mm (3.8 before), peak force 383.4 N (285.8). The register entry (`register/arm.toml`) states the adoption; holzbaur2005's candidate is no longer `used`.

**The tissue changed too, which tissue round 12 did not measure.** Round 12's variant `medial-85` used the committed `tissue.json`; a rebuild does not: the builder cuts the medial head's bound origin at its line muscle's fibre span (0.40 → 0.52 of its contact, 23.5 → 30.0 cm²) and the overlap relaxation then leaves every shape slightly different (`tissue-report.md`). The deepest overlap between two muscles at the start of a run is **2.60 mm** (0.63 before), the first balance on the legacy path takes 65.7 s against 16.6 s. Variant `medial-114` with `own_tissue = true` rebuilds the old `arm.json` (only a note differs) and the old `tissue.json` exactly (parsed equal, ignoring the new ratio fields).

`cargo run -p arm_builder -- --check` passes on the new files.

## 6. Step 5: the defaults switched, and the two curls

**Bit for bit: `TISSUE_PATH=legacy` with `KENOMA_VARIANT=medial-114` writes the 28 dump files of the setup and 12 steps byte for byte as the base binary (`190c19fe`) does** (step 12 at 19.372093°, 3.905026 N·m in both).

### 6.1 The setup and 12 steps, item by item (new model)

Setup and 12 steps of `solver_cost.rs`, 8 mm cubes, 8 threads, one run at a time (load 7–17). The model is the new one (85 mm medial head) except in the first row.

| Run (`TISSUE_PATH`) | Iterations: first balance / turn / 12 steps | Wall (s): first / turn / steps / whole run | Step 12: angle, moment |
|---|---|---|---|
| `legacy`, `KENOMA_VARIANT=medial-114` (the old model) | 126 / 322 / 296 | 17 / 44 / 48 / 110 | 19.372093°, 3.905026 N·m (bit for bit the base's) |
| `legacy` (the new model, the old path) | 428 / 1,225 / 204 | 66 / 169 / 33 / 271 | 19.362338°, 3.871565 |
| `legacy` + the physics (no `ncg,lm=100`) | **failed**: the first balance stopped at 0.133 N after 400 iterations | — | — |
| the physics + `ncg,lm=100` (strict stop) | 389 / 2,024 / 186 | 46 / 298 / 37 / 382 | 19.408280°, 3.871315 |
| + `estop=1e-6` | 389 / 1,603 / 259 | 52 / 251 / 42 / 347 | 19.403772°, 3.895236 |
| + `balance-cap=0.01` | 389 / 1,603 / 264 | 51 / 239 / 43 / 335 | 19.403812°, 3.896337 |
| **+ `volume-tolerance` (the new defaults)** | **843 / 4,677 / 1,079** | **136 / 657 / 131 / 928** | **19.380381°, 3.896701** |
| the new defaults without `matrix-anisotropic` | 1,039 / 1,053 / 362 | 115 / 158 / 58 / 332 | 19.402959°, 3.871522 |

How each change contributed (12 steps; surfaces are the largest / largest per-body median distance from the other run's at step 12):

- **The model (85 mm medial head, tissue rebuilt):** the first balance takes 3.4 times the iterations (428 against 126; the start overlap is 2.60 mm, not 0.63) and the turn 3.8 times; the 12 steps fewer (204 against 296).
- **The physics** (weight, Bossak 0.5, consistent start, Prony matrix on Green branches, per-muscle anisotropy, tendon Prony, tendon Voigt): it cannot be solved on the old path (the first balance fails, as P14 saw with the relaxed matrix's 11,700:1 bulk-to-shear ratio); with `ncg,lm=100` it takes 186 iterations in the 12 steps (0.91 of legacy's), moves the elbow +0.046° at step 12 and the surfaces up to 16.9 mm (medians up to 3.3 mm, triceps long) from legacy's.
- **`ncg,lm=100`:** required (above).
- **The stopping rule:** above (section 4): the volume scaling is 4.1 times the iterations.
- **`matrix-anisotropic`** (finite-difference stiffness of the equilibrium part): without it the 12 steps take 362 instead of 1,079 iterations and the turn 1,053 instead of 4,677, and the first balance more (1,039 against 843); step 12 moves 0.022° and the surfaces up to 13.4 mm (medians up to 1.1 mm).

### 6.2 The slow 2 kg curl (re-recorded)

`tissue_lift.rs`'s curl, the new defaults, 8 threads, alone on the machine (load about 10), `TISSUE_STRESS_OUT` set; written to `models/arm/recordings/elbow-curl.kenrun` (format version 2 with the load: 2 kg at the grip, 19.6 N, no other external force; 2,015,407 bytes, 35 frames, position step 8.4 µm).

| | Committed before (legacy path, old model; P16 and tissue round 12 reruns) | **New defaults (this round)** |
|---|---|---|
| The claim (A8) | MET: peak 110.1°, end 0.09° off | **MET: peak 110.3°, end 0.19° off** (still turning at −0.009 rad/s) |
| Largest stray from the move's start | 1.82° | **1.85°** (0.88° in the lead-in) |
| Joint moment at the end | 7.04 N·m | 6.92 N·m |
| Newton iterations (a solve) | 5,357 (10.0) | **12,609 (19.1)**, 380 solves; 4,338 begun below 1 N; 2,495 positive steps |
| Wall time: 340 steps / whole run | 828 s / 899 s (P16, load 11–17) | **1,933 s (5.68 s a step) / 2,731 s** (first balance 146 s, turn 650 s) |
| Into bone; between paired muscles | 0.40; 0.39 mm | 0.40; **2.96 mm (triceps long in lateral at 0.00 s): the run's own check (1 mm) fails** |
| Deepest overlap of any two surfaces | 3.89 mm | 3.30 mm (biceps long in brachioradialis, 0.50 s) |
| Folds (I44's count, 20° → 110°; near the origins) | 430 (256) | **535 (334)** |
| Work: fibres; on the skeleton; damping | 14.7 J (round 12) ; 11.17 J ; — | 14.10 J ; 11.09 J ; 0.706 J (skeleton unaccounted −0.0000 J) |
| Contact pressure updates, stored energy changed in place | — | +1.66 J during the curl (+6.02 J in all, the setup included) |
| Peak memory | — | 565 MB |

**Against the committed recording** (`compare_two_recordings`; the model differs too, so this is the two changes together): angle up to 0.458°, joint force 0.52 N·m, activation 0.040, pull 38.2 N, surfaces up to 25.5 mm (medians at the end 0.6–4.7 mm: brachioradialis 4.67, triceps long 4.30). All are beyond I46's tolerances: a change of model and material, not of path.

**The contact failure is the rebuilt tissue's, not the physics'** (judgement): the overlap is at 0.00 s, between the triceps' long and lateral heads, where the builder's relaxation now ends 2.60 mm deep (section 5). The run's claim is met; its `deepest_muscle < 1 mm` assertion fails. Recorded and committed as asked; flagged for the owner.

**The stress file** (version 3): 8,615,470 bytes (`tmp/runs/slow.kenstress`), above the ~5 MB limit: **not committed**. Computed in 2.1 s.

### 6.3 The fast curl (1 kg, 20° → 110° in 0.3 s after 0.1 s, held 0.3 s) with the ledger

`TISSUE_PATH=ledger` over the defaults, `TISSUE_LOAD=1 TISSUE_LEAD_IN=0.1 TISSUE_MOVE=0.3 TISSUE_HOLD=0.3`, 5 ms steps, recording to `tmp/runs/fast.kenrun` (15 frames), ledger to `tmp/runs/fast-ledger.csv`. Load about 8–10.

**Step 1's test, the ledger on the arm (measured):**

| | P14 (isochoric branches, slow curl and fast curl) | **This round (Green branches, fast curl)** |
|---|---|---|
| Residual of the books over the time steps | 1.8–3.5 × 10⁻⁴ J (= the unbalanced force's work) | **+4.58 × 10⁻⁵ J = −(unbalanced forces' work), 281 steps**; largest single step 1.6 × 10⁻³ J |
| Prony stored energy (matrix and tendon branches), largest | 3,300–4,300 J | **0.87 J** (0.45 J at the end) |
| Prony line (dissipation, quadrature included) | −3,735 J in all, single steps −175 J | **+1.10 J in all; 281 of 282 steps positive, the lowest −5.2 mJ** (one step; the next lowest +0.26 mJ) |
| The term's forces' work | 1.74 J (P14 C, fast curl) | stored change + dissipation = 1.55 J |

**So the ledger closes on the arm with a free energy that is bounded and a dissipation that is positive in every step but one** (that step's −5.2 mJ is 1.2 % of the largest step's Prony work, within the quadrature's error at the stop's large moves; judgement). The rest of the books: muscles 12.86 J in, bones (bound) −10.88 J, contact updates +4.65 J (the solves' own record +5.44 J), kinetic +0.002 J, elastic +1.28 J, weight +0.14 J, viscous (tendon matrix) 0.126 J, numerical +3.95 J (contact +3.81 J of it: the in-solve pressure updates, P9/P15).

**The curl itself (measured):** NOT MET, as every fast curl so far (P5, P9, P14): the elbow peaks at 119.5° (P14 C: 119.9°) and ends 4.9° short of 110°, still turning at 2.1 rad/s; largest stray 14.3° from the move's start; the line model of the same muscles strays 4.1°. 272 solves, **30,194 Newton iterations (39.0 a solve; P14 C 20.2)**, 140 steps in 4,508 s (32.2 s a step), whole run 5,812 s (turning 1,166 s). Into bone 0.45 mm; between paired muscles 2.96 mm (the same start overlap as the slow curl). Fibres 12.89 J, skeleton gained 7.30 J (unaccounted −0.0014 J).

**Not run:** the fast curl on the legacy path, and a quasi-static reference of the new laws (P14's measure of the stop's swing): each is another 1.5–3 h run. The comparison with legacy rests on P14 (Voigt 20 Pa·s: 21.0 iterations a solve; Prony and tendon on the old model and old stop: 20.2).

## 7. Step 6: stress file version 3 and the player

**Format** (`biomech_arm::tissue_stress`, module description "Layout"): version 3 = version 2's header and surface channels, plus `header.volume` (each body's node and brick counts, the volume channels' keys, a sentence each on the nodal and the raw values), a lattice block written once (each brick's eight corner nodes, `u32`, numbered by the corner's bits as the lattice numbers them; each brick's fill, `f32`), and per frame and body: the nodes' bounding box and their positions as `u16` in it (1/65535 of the box: 3–5 µm on the arm's bodies), then the nine recovered quantities of `RECORDED` at the nodes and the same nine as raw brick values, each `f32 low, high` and one byte a value as before.

- **Raw** (`brick_value`): each brick's mean-dilatation pressure; principal and von Mises stress of the mean of its eight Gauss points' Cauchy stress; the mean of its Gauss points' active and passive fibre tensions, and the normal and shear stress of that mean stress along their mean fibre direction; its recovery error.
- **Recovered:** the nodal values the surface channels are interpolated from (`stress::Recovery`, P6), before that interpolation.
- **Versions:** 1, 2 and 3 read; a version 3 header without the lattice, or a version 2 header with one, is refused; the writer writes version 2 when no lattice is given (P6's and P12's tests unchanged). The desktop's size pre-check (`replay::run::read_stress`) counts the lattice.
- **Size of the 2 kg curl's file:** 8,615,470 bytes against version 2's 4.0 MB (P6): 4.6 MB more for 16,700 nodes and 10,400 bricks over 35 frames. **Not committed** (over ~5 MB).

**Player** (`kenoma_desktop::replay::inside`, new; `player.rs`):

- With a version 3 file and a stress quantity chosen, each muscle's cut face is split into triangles of at most 2 mm (`subdivide`, up to six levels), each point found in the frame's deformed bricks (a grid of brick boxes, then Newton on the trilinear map, `Locator::find`) and coloured by the **recovered** value (trilinear from the brick's corners) or the **raw** value (the brick's own), as the reader chooses under "Cut". The contact pressures, which have no inside, leave the face in its darker shade, as do the bones.
- Pointing at a cut face reads both: "biceps long: cut face, brick 532: recovered … kPa, raw … kPa".
- A version 1 or 2 file shows the faces as P12 did, and says why.
- **Checks:** `inside` unit tests (a point finds its brick and the recovered value of a linear field exactly, the raw value its brick's; subdividing keeps the face's area); `tests/replay.rs` `a_version_3_stress_file_gives_the_cut_faces_the_stress_inside` (a version 3 file for the committed curl with one brick per muscle: the middle of each muscle's surface finds its brick with the recovered and raw values written; with the GPU, the cut, coloured view renders); the curl's real version 3 file opens in the player beside its recording (`kenoma --replay … --stress … --cut …` rendered 6 views). **Not done:** a by-eye check of a coloured cross-section of the arm: the views rendered show the muscles' surfaces from outside, and finding a camera that looks into the cut was not achieved in the time given to it.

## 8. Tests and checks

- **Bit for bit:** `TISSUE_PATH=legacy` with `KENOMA_VARIANT=medial-114`: 28 of 28 dump files of the setup and 12 steps byte for byte the base binary's (`190c19fe`). `the_defaults…` unit test: named items replace or drop defaults; `legacy` drops them all.
- **New tests:** `prony_tests.rs` (Green branches' moduli and inverse, the large-strain dissipation, both forms in the derivative and rigid-motion tests); `tissue_defaults` (resolution); `tissue_viscoelastic` (`prony-qlv`, per-muscle and uniform ratios); `tissue_stress` (version 3 round trip, sizes, refusals, version 2 without a lattice; `brick_value`); `kenoma_desktop::replay::inside` (2) and `tests/replay.rs` (version 3).
- **Tests whose numbers follow from this round's changes, updated:** `tests/tissue_prony.rs` now tests the Green branches (R14c 1, 2, 3, 7, R14d T1–T7 pass); its rigid-rotation sub-test is solved to 1e-11 N (assertion unchanged); `atlas_forearm.rs` (the medial head's derived 85 mm), `scaling.rs` (the medial head no longer at the shortest tendon); `kenoma_desktop/tests/replay.rs`'s committed-curl test (the recording is now version 2 with its 2 kg load; version 1 reading stays tested on the fixture). No tolerance was loosened.
- **After the final merge** (`feature/accurate-arm-baseline` with tissue round 11 and joint round 3): `arm_builder --check`, `sources.py check`, clippy, `biomech_arm` unit tests, `tissue_muscles`, the prony unit tests and `replay.rs` pass. The legacy bit-for-bit dump comparison was made before this merge and not repeated after it.
- **Workspace** (`cargo test --release --workspace --no-fail-fast`, after merging `feature/accurate-arm-baseline` at `a5b12164`): **1,133 passed, 15 failed.** Three are among the known seven (wrist strength; supraspinatus 0.38; the atlas arm's 2 kg curl, its stray now 0.22° against 0.20°). Elbow flexion at 15° and `a_muscle_held_at_both_ends_pulls…` pass in this build. **Twelve fail because the medial head is now 85 mm**, each a test that holds the model to a number its chapter quotes: `atlas_shoulder` (2: whole-arm fibre work 9.88 against 9.85 J; the stretching-tendon run), `real_elbow` (fibre work 8.667 against 8.579 J, …), `weight_curl_gives_the_numbers_its_chapter_quotes`, `arm_part` (6: the chapter tables, the joint-levers and fit-to-person worked examples, the anatomy chapter's tendons; these include the two known chapter-table failures), `interfaces_remesh` (2,632 triangles against 2,634) and `joints::the_real_elbow_agrees…` (225 against 218 N). They are left failing: their expected numbers are the chapters' and change with the chapters in the book pass (`book-pass-numbers.md`, "Round P17").
- **`tissue_lift.rs`'s curl** (ignored, run here): MET, but its assertion of 1 mm between paired muscles fails (2.96 mm at 0.00 s; section 6.2).
- **Clippy** (`-p biomech -p biomech_arm -p kenoma_desktop -p arm_builder --all-targets --features biomech/parallel`): clean. **rustfmt** on the changed files.
- **`./book/build.sh`** (WASM build of `biomech` and the book): built. **`node tools/labcheck/labcheck.mjs`:** 100 laboratories, 0 failed. **`python3 tools/book/sources.py check`:** passes. **`arm_builder --check`:** passes (also after the merge).

## 9. For the owner

1. **The volume-scaled force test** (`volume-tolerance`): in the defaults as approved, it takes 4.1 times the iterations of the 12 steps and 2.9 times the turning's, and the slow curl 2.4 times legacy's iterations (12,609 against 5,357) and 2.3 times its time, for results within 0.03° and 1.3 mm (medians) of the strict stop. Keep it, drop it (`-volume-tolerance`; the energy stop and cap alone are within I46 too), or soften it (a floor above 0.1, or a share by area, `(V/V₀)^{2/3}`)?
2. **The energy stop with inertia on** did not save iterations on the 12 steps (259 against the strict stop's 186); it saved 21 % of the turning's. Keep it? The whole-curl comparison was not made (one long run at a time).
3. **The rebuilt tissue overlaps 2.60 mm** (triceps long and lateral) at the start, and the curl's own 1 mm check fails there. The builder's relaxation did not reach its 0.40 mm target with the new medial head's origin. Options: more relaxation stages in `arm_builder::tissue_overlap`, the round 12 way (new `arm.json`, old `tissue.json`, which `--check` would not accept), or accept and loosen the check (not done).
4. **Folds rose** from 430 (256 near the origins) to 535 (334): the model and the physics together; not separated.
5. **The anisotropic matrix's cost:** its finite-difference stiffness makes the volume-scaled searches dearer (1,079 against 362 iterations in the 12 steps without it); an analytic stiffness for `MatrixShape` would remove most of that.
6. **Commit the 8.6 MB stress file?** Not committed (over 5 MB).
7. P14's open items still stand: R14c's decision 1 (5.23 kPa as the 300 Hz value: assumed yes), the relaxed setup (448 Pa), the aponeurosis analogue.

## Sources

Registry ids: `eby2015`, `holzapfel2000`, `friden2001deltoid`, `holzbaur2005`, `murray2000` and those R14a2 cites. Proposed and not registered (another agent edits the registry):

| Proposed id | Citation | Read depth | Used for |
|---|---|---|---|
| `gennisson2010` | Gennisson JL, Deffieux T, Macé E, Montaldo G, Fink M, Tanter M (2010). Viscoelastic and anisotropic mechanical properties of in vivo muscle tissue assessed by supersonic shear imaging. Ultrasound Med Biol 36(5):789–801. doi:10.1016/j.ultrasmedbio.2010.02.013 | full (R14c) | the cross-fibre ratios |
| `govindjee-reese-1997` | Govindjee S, Reese S (1997). A presentation and comparison of two large deformation viscoelasticity models. J Eng Mater Technol 119(3):251–255. doi:10.1115/1.2812252 | record (not read in this round) | the context: Simo's model against a multiplicative split, near equilibrium |
| `taylor-pister-goudreau-1970` | as P14 | record | the exact recursion |

## 10. Fixes after the coordinator's review (2026-11-18)

**This section supersedes sections 4–6 where they differ:** the committed recording, the defaults and the tissue are those below.

**(1) The starting overlap.** `arm_builder::tissue_overlap::STAGES` 6 → **9**. With six stages the relaxation's pressure updates swung between 1.1 and 2.9 mm at the triceps long/lateral pair and stopped at 2.60 mm. Twelve stages left 0.26 mm, but the curl on those shapes pressed the lateral head 1.30 mm into the humerus (new defaults) and 1.14 mm (legacy path): both runs failed their 1 mm check. **Nine stages leave 0.17 mm** (contacts' measure; 0.21 mm at the curl's start, against 0.63 mm before P17) and the curl passes. Tissue option `relax_6_stages` keeps the old relaxation; variant `medial-114` uses it and still rebuilds the old `tissue.json` exactly. `--check` passes.

**(2) The stopping rule.** `volume-tolerance` is now an option only. Re-measured on the setup and 12 steps (the 12-stage tissue, new defaults): with `estop=1e-6` and the cap, 247 / 1,177 / 176 iterations (first balance / turn / steps); without `estop`, 247 / 997 / 267. **The energy stop saves 34 % of the steps' iterations and costs 18 % in the turning** (whole run 279 s against 252 s; step 12 within 0.0001° and 0.004 N·m). The curl is dominated by its 340 steps, so `estop=1e-6` and the 1 % cap stay default (judgement).

**The re-recorded 2 kg curl** (new defaults, 9-stage tissue; `models/arm/recordings/elbow-curl.kenrun`, version 2 with the load):

| | Before P17 (legacy, committed) | First P17 recording (withdrawn) | **Now** |
|---|---|---|---|
| Claim | MET, 110.1°, 0.09° off | MET, 110.3°, 0.19° off | **MET, 110.5°, 0.29° off** |
| Largest stray | 1.82° | 1.85° | **1.86°** |
| Moment at the end | 7.04 N·m | 6.92 N·m | **6.72 N·m** |
| Newton iterations (a solve) | 5,357 (10.0) | 12,609 (19.1) | **5,318 (9.3)** |
| Steps / whole run | 828 s / 899 s | 1,933 s / 2,731 s | **794 s / 969 s** |
| Into bone; between paired muscles | 0.40; 0.39 mm | 0.40; 2.96 mm (fails) | **0.38; 0.39 mm (passes)** |
| Folds (near origins) | 430 (256) | 535 (334) | **507 (311)** |
| Fibre work; on the skeleton | 14.7 J; 11.17 J | 14.10; 11.09 J | 13.97; 11.11 J |

From the old recording: angle up to 1.10°, joint force 2.29 N·m, pull 44.5 N, surface medians at the end 0.8–3.9 mm (model and physics together). Stress file (version 3) 8,610,798 bytes, `tmp/runs/slow9.kenstress`, **not committed**.

**How each change contributed now:** the volume scaling removed accounts for the drop from 19.1 to 9.3 iterations a solve; the 9-stage tissue removes the contact failure (the 12-stage one fails on both paths).
