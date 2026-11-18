# P17: the researched physics as the tissue's defaults, and the curl re-recorded

Round P17, 2026-11-17. The owner approved (2026-11-17) switching the tissue simulation's defaults to the researched physics in one round and re-recording the curl once. Branch `worktree-agent-a5a14f331b5d3cee4`, from `feature/accurate-arm-baseline` at `190c19fe`. It builds on P5, P9, P11, P14, P15 and P16 (`reports/p5-tissue-dynamics.md`, `p9-tissue-damping.md`, `p11-stiffness-fallback.md`, `p14-rate-dependent-matrix.md`, `p15-lagged-contact.md`, `p16-near-balance.md`), R14c, R14d and R14j, P6 and P12 (stress display and replay player) and tissue round 12 (the triceps).

**Labels.** "Measured" numbers come from this round's runs; logs, dumps, ledgers, recordings and the stress file are in this worktree's `tmp/runs/` (not committed). **(judgement)** marks a judgement. "Derived" marks a value computed from measurements for a condition no study measured. **Machine:** load average 7–17 on 24 threads for most of the round (lower than earlier rounds); runs one at a time, `nice -n 10`, 8 threads.

## Summary

@@SUMMARY@@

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

**The proposal for the cap: 1 % of the smallest active muscle pull** (a body active from activation 0.05; floor 10 mN). A node force of that size can misplace at most 1 % of the weakest active muscle's pull, well inside I46's 6 N pull tolerance for every active muscle (judgement). @@CAP@@

**Volume scaling**: a node passes when its force is at most 10 mN × (its lumped volume / a whole cube's), floor 0.1 (1 mN). This is a test of the unbalanced force per unit volume: interior nodes keep 10 mN, the nodes of partly filled cubes, where P16 found 42 % of the near-balance iterations, are held to their share.

**Against the strict stop** (the setup and 12 steps, everything else at the new defaults; the strict stop is the force test alone, 10 mN at every node):

@@STOPTABLE@@

## 5. Step 4: the medial head at 85 mm

`spec.toml`'s `triceps_medial` fibres: 0.085 m (R14a2, derived; source `friden2001deltoid`, locator as the variant's). `arm.json`: optimal fibre length 85.0 mm, tendon slack 25.0 mm (3.8 before), peak force 383.4 N (285.8). The register entry (`register/arm.toml`) states the adoption; holzbaur2005's candidate is no longer `used`.

**The tissue changed too, which tissue round 12 did not measure.** Round 12's variant `medial-85` used the committed `tissue.json`; a rebuild does not: the builder cuts the medial head's bound origin at its line muscle's fibre span (0.40 → 0.52 of its contact, 23.5 → 30.0 cm²) and the overlap relaxation then leaves every shape slightly different (`tissue-report.md`). The deepest overlap between two muscles at the start of a run is **2.60 mm** (0.63 before), the first balance on the legacy path takes 65.7 s against 16.6 s. Variant `medial-114` with `own_tissue = true` rebuilds the old `arm.json` (only a note differs) and the old `tissue.json` exactly (parsed equal, ignoring the new ratio fields).

`cargo run -p arm_builder -- --check` passes on the new files.

## 6. Step 5: the defaults switched, and the two curls

**Bit for bit: `TISSUE_PATH=legacy` with `KENOMA_VARIANT=medial-114` writes the 28 dump files of the setup and 12 steps byte for byte as the base binary (`190c19fe`) does** (step 12 at 19.372093°, 3.905026 N·m in both).

### 6.1 The setup and 12 steps, item by item (new model)

@@TABLE12@@

### 6.2 The slow 2 kg curl (re-recorded)

@@SLOW@@

### 6.3 The fast curl (1 kg, 20° → 110° in 0.3 s after 0.1 s, held 0.3 s) with the ledger

@@FAST@@

## 7. Step 6: stress file version 3 and the player

@@STRESS@@

## 8. Tests and checks

@@CHECKS@@

## 9. For the owner

@@OWNER@@

## Sources

Registry ids: `eby2015`, `holzapfel2000`, `friden2001deltoid`, `holzbaur2005`, `murray2000` and those R14a2 cites. Proposed and not registered (another agent edits the registry):

| Proposed id | Citation | Read depth | Used for |
|---|---|---|---|
| `gennisson2010` | Gennisson JL, Deffieux T, Macé E, Montaldo G, Fink M, Tanter M (2010). Viscoelastic and anisotropic mechanical properties of in vivo muscle tissue assessed by supersonic shear imaging. Ultrasound Med Biol 36(5):789–801. doi:10.1016/j.ultrasmedbio.2010.02.013 | full (R14c) | the cross-fibre ratios |
| `govindjee-reese-1997` | Govindjee S, Reese S (1997). A presentation and comparison of two large deformation viscoelasticity models. J Eng Mater Technol 119(3):251–255. doi:10.1115/1.2812252 | record (not read in this round) | the context: Simo's model against a multiplicative split, near equilibrium |
| `taylor-pister-goudreau-1970` | as P14 | record | the exact recursion |
