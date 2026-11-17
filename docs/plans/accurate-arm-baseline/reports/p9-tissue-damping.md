# P9: physical damping of the soft tissue, and an energy ledger

Round P9, 2026-11-17. It builds what R13b recommended (`r13b-tissue-damping-energy.md`, sections 3.1, 4.1, 5 and 8) after P5 (`p5-tissue-dynamics.md`) found that the passive tissue had no damping of its own and that the trapezoidal rule gained energy on the arm. Two toggles, both off by default:

- `damping=voigt` or `damping=voigt:η`: a Kelvin–Voigt viscous stress on the shape-changing part of muscle (and of tendon, by its loss tangent).
- `ledger`: a per-step energy ledger, written as CSV to the path in `TISSUE_LEDGER_OUT`.

**Labels.** "Measured" numbers come from runs made in this round. Their logs and CSV files are in this worktree's `tmp/` (not committed). **(judgement)** marks a judgement. Registry ids are used where they exist; new ids are in section 9. The machine's load average was 7–25 during the runs, with three arm curls and the cost runs at once, so wall times are only indicative. Iteration counts are the cost figures to use.

## 1. Summary

**After the merge (section 13):**
- The Lean statements are in `proofs/`; `check.sh` passes with 65 theorems.
- The slow damped steps come from the Newmark strain-rate history, not from contact switching. `voigt-rate=backward` (a toggle, off by default) removes them.
- With it, the damped fast curl ran to the end at 21.7 Newton iterations a solve, against 37.5 undamped.
- The swing past the quasi-static shape at the stop is 9.5 mm damped against 28.4 mm undamped (P5: 12.6 / 15.8 mm on the older model).
- Over that curl the contact updates put 1.74 J into the tissue, against the viscous term's 0.43 J of dissipation.

- **The law.** The viscous stress is `σ_v = 2η dev(d)` with the rate taken from Green strain, so a rigid motion of any size is never damped. Each step stays one Newton minimisation: it adds the incremental dissipation potential `k η V Jₙ |dev(Cₙ⁻¹ Z)|²`, with the metric lagged to the step's start (`biomech::tissue::viscosity`).
  - Under backward Euler, BDF2 or a quasi-static tissue, the rate is the backward difference: `Z = ΔE`, `k = 1/Δt`.
  - Under the Newmark integrators (trapezoidal, Bossak), the strain is advanced by the integrator's own rule: `Z = ΔE + b/k`, `k = γ/(βΔt)`, with each Gauss point carrying `Ė` and `Ë` from step to step. This makes the viscous force second order in Δt.
  - The first build used the backward difference for every integrator. It gave 0.29 / 0.31 / 0.35 of the amplitude kept per period at 2.5 / 5 / 10 ms with Bossak 0.5, and ζ fell to 0.16 at 10 ms. That is not step-independent, so it was replaced.
- **Default η = 25 Pa·s for muscle.** This is ζ = 0.20 at 13.4 Hz with μ = 5.23 kPa (`eby2015`, `pain2002`). It is the middle of R13b's 21–31 Pa·s (ζ 0.17–0.25) and R13b's own test target, between the Myoton biceps (ζ 0.17) and MR elastography of the thigh (ζ 0.20–0.25).
  - Tendon: η = tan δ μ_tendon/ω with tan δ = 0.045 (`ker1981`), applied to tendon's ground substance. Its fibres stay elastic.
  - Fat: tan δ = 0.36 (`geerligs2010`), a constant ready for when fat has bodies.
- **Block validation (measured; 32 mm block of relaxed muscle, discrete lowest mode near 13 Hz).**
  - Bossak 0.5 keeps 0.291 / 0.302 / 0.313 of the amplitude per period at 2.5 / 5 / 10 ms (ζ 0.193 / 0.187 / 0.182).
  - The trapezoidal rule keeps 0.288 / 0.296 / 0.325 (ζ 0.194 / 0.190 / 0.176).
  - The law predicts ζ 0.18–0.20 at the frequencies measured. All of these are within R13b's 0.20–0.38 kept per period and ζ 0.17–0.25.
  - Backward Euler with the same damping keeps 0.150 / 0.082 / 0.028, because its own numerical damping is added to the material's.
  - The spread over the steps is 0.022 for Bossak and 0.037 for the trapezoidal rule. R13b's target was 0.02 (section 3).
- **Rigid motion.** A third of a turn of the bound block (2 rad in four steps) dissipates −3.3 × 10⁻¹⁶ J. Unit tests give zero force and energy to 10⁻¹² N for rotations up to 2.5 rad.
- **The ledger closes on the contact-free block**, in every run, to the work of the unbalanced Newton force (≈ 10⁻¹¹–10⁻¹⁰ J against 1.7 × 10⁻⁴ J). The two differ by rounding (< 10⁻¹² of the energy).
  - Trapezoidal rule: numerical dissipation 1.6 × 10⁻⁸ J over 159 steps. The first step adds 2.2 × 10⁻⁶ J, from starting Newmark at rest out of balance; it is booked apart.
  - Backward Euler: 1.69 × 10⁻⁴ J, which is all the energy.
  - Bossak 0.5 with damping: numerical dissipation is 1 % of the viscous line.
  - In the sudden stop, the ledger's carriage work (9.0759 mJ) matches the joint-force trapezoid (9.0754 mJ) to 5 × 10⁻⁵.
- **Arm.**
  - On the slow curl's first 26 steps the final ledger closes to the Newton tolerance (1.7 × 10⁻⁵ J). Numerical dissipation is 1.7 mJ and the contact updates 7.2 mJ, against 0.385 J of fibre work.
  - On P5's fast curl (1 kg, 90° in 0.3 s), undamped with Bossak 0.5, the contact updates put **1.04 J** into the potential (the solves' own record: 1.47 J). That is 8–11 % of the fibres' 13.4 J; the largest single step was 0.16 J, at the stop. The ledger's muscle line (13.42 J) matches the arm's independent fibre account (13.457 J).
  - **With damping the trapezoidal rule no longer gains energy.** Its tissue kinetic energy is 5–16 mJ to 0.195 s, against P5's 1.18 J by 0.135 s.
  - **Failures:**
    - the damped runs became slow: one step took 300 Newton iterations;
    - neither damped run reached the stop in this round (Bossak to 0.26 s, trapezoidal stopped at 0.195 s);
    - the stop's swing with damping was not measured;
    - the undamped run used the first, flawed contact split of the ledger.

    Section 5 has the details.
- **All toggles off: bit-exact with `6a4945b6`.** The curl's setup and 12 steps (`solver_cost.rs`, `SOLVER_DUMP`) give 28 of 28 phase files identical byte for byte. The ledger alone is also bit-exact (28/28), and adding the ledger to a damped run changes nothing (28/28).
- **Cost.** On the curl's 12 steps with Bossak 0.5 and weight, damping costs 1.29× the wall time per step (7.15 against 5.56 s). It uses 165 iterations against 176, so about 1.37× per iteration. The term's 24 × 24 Gauss-point Hessian is the cost; section 7 gives a cheaper form.

## 2. What was built

| Toggle | `TISSUE_PATH` item | Where | What it does |
|---|---|---|---|
| Viscous damping | `damping=voigt` (η = 25 Pa·s) or `damping=voigt:η` | `biomech::tissue::viscosity`; `CoupledTissue::set_viscosities`; `biomech_arm::tissue_damping` | The term `Voigt` is added to each group's step potential when a time step is taken and a body of the group has viscosities. Tendon gets η from its loss tangent. |
| Energy ledger | `ledger` | `biomech::tissue::coupled::ledger` (`EnergyStep`, `LEDGER_CSV_HEADER`); `CoupledTissue::ledger` | Appends one line per successful balance or step. It is a diagnostic: it evaluates, never solves. CSV goes to `TISSUE_LEDGER_OUT` (`tests/common/solver.rs::write_ledger`). |

**Library (`crates/biomech`).**
- `tissue/viscosity.rs` (new): `Voigt` (an `EnergyTerm`), `brick_response` (energy, gradient, exact or positive Hessian), `RateRule` (`Backward`, `Newmark{β, γ}`), `StrainMotion`/`PointRate` (`Ė`, `Ë` at every Gauss point), `advance_rates`, `ViscousStep`, `viscosity_for_loss_tangent`, `damping_ratio`. Bricks are evaluated in parallel with the `parallel` feature and summed in brick order, so serial and parallel runs are bit-identical (checked on the curl's 12 damped steps: 28/28 identical).
- `tissue/coupled/ledger.rs` (new, a child module of `coupled`, so `coupled.rs` changes stay small): `EnergyStep`, `EnergyStep::total`, `csv_row`, the ledger's evaluation, and the forces kept from the last balance.
- `tissue/coupled.rs`: the group's `viscous_start` (a `ViscousStep`); `set_viscosities`; the viscous term in `terms` and `system`; the strain rates advanced after each Newmark step and carried in `NodeMotion`; the ledger line after each balance; `hold_and_return` forgets its line, and `set_shape` forgets the kept forces.
- `tissue/dynamics.rs`: `NodeMotion::strain`, so the rates are restored with the motion (`TissueShape`, a failed step).
- `tissue/solid.rs`: `Solid::material_of`.

**Arm (`crates/biomech_arm`).** `tissue_damping.rs` (new): the options, their parsing, the viscosity per region, and the constants with their sources. `TissueElbow::give_tissue_damping`. `tests/common/solver.rs::{tissue_damping, write_ledger}`; `tissue_lift.rs` and `solver_cost.rs` read them. With `TISSUE_VERBOSE`, `tissue_lift.rs` prints the ledger's running totals each frame.

**Tests.**
- `tests/tissue_damping.rs` (new; 4 tests, 12 s optimised): free vibration at three steps; rigid rotation; ledger closure; the sudden stop.
- Unit tests in `viscosity.rs` (6): force against the energy's derivative and stiffness against the force's (finite differences) under both rate rules; rigid motion; non-negativity; uniform swelling undamped; simple shear gives `η γ̇`; the ζ conversions.
- `tissue_damping.rs` (arm, 1): parsing.

## 3. The damping law and its parameters

**Form** (r13b 4.1; derivation in the module documentation). Per Gauss point with reference volume `V` (as the energy integrates it, fill and shares included), and with `A = Cₙ⁻¹` and `Jₙ` from the step's start shape:

```text
D(x) = k η V Jₙ [tr(A Z A Z) − (tr A Z)² / 3],    Z = E(x) − Eₙ + b/k
∂D/∂x_a = F S G_a,  S = 2 k η V Jₙ (A Z A − tr(A Z)/3 · A)
```

- The bracket is `|dev(A^½ Z A^½)|²`, so `D` is a convex quadratic in `E`. Its material Hessian is positive semi-definite.
- The geometric part `(G_aᵀ S G_b) I` is indefinite. It is left out of `Curvature::Positive`.
- No bulk viscosity: κ = 1000 μ is a numerical penalty (r13b section 5).

**Why the Newmark rate.** A backward difference puts the viscous force at the step's mean velocity. With the force applied at the step's end, that is half a step late. Measured with the first build (backward difference in every integrator):

| Bossak 0.5, η = 25 Pa·s | 2.5 ms | 5 ms | 10 ms |
|---|---|---|---|
| backward-difference rate: kept per period (ζ) | 0.288 (0.194) | 0.307 (0.185) | 0.351 (0.164) |
| Newmark rate (built): kept per period (ζ) | 0.291 (0.193) | 0.302 (0.187) | 0.313 (0.182) |

The Newmark rate keeps the dependence on the term's position in the Hessian unchanged and adds 18 numbers per Gauss point of state for damped bodies (`Ė`, `Ë` as 3 × 3), carried only while a Newmark integrator runs.

**Parameters.**

| Region | η | Basis |
|---|---|---|
| Muscle | 25 Pa·s (`damping=voigt`), any value with `damping=voigt:η` | r13b section 5: ζ = 0.15–0.25 composite. ζ = 0.20 at 13.4 Hz (`pain2002`) with μ = 5.23 kPa (`eby2015`) is η = ζ μ/(π f) = 24.8 Pa·s. This is the middle of 21–31 Pa·s: Myoton biceps ζ 0.166 (`mooney2013`, proposed), MRE springpot α 0.24–0.29, ζ 0.20–0.25 (`klatt2009ismrm`, proposed). It is also r13b 8.4.2's test target (ζ = 0.2). **Choice:** the middle, not the arm-specific Myoton figure, because the Myoton includes its probe's mass (r13b 2.3). |
| Tendon (origin, insertion, internal) | 0.045 · μ_tendon / (2π · 13.4 Hz) | `ker1981` tan δ ≈ 0.045, sheep tendon to 11 Hz (r13b 3.1(b)). Applied to tendon's ground substance only. A fibre-direction loss would need a separate fibre viscosity (not built; r13b says tendon loss is minor for the wobble). |
| Fat (no body yet) | `FAT_LOSS_TANGENT` = 0.36 on its own μ | `geerligs2010` tan δ 0.34–0.38 (r13b 3.1(d)) |

r13b's caveat holds: a Voigt law's loss grows with frequency, so η tuned at 13 Hz overdamps modes above about 50 Hz (5–7 times Debernard's 4.5 Pa·s at 70–110 Hz). Owner decision 2 of r13b (which frequency μ is for) is unchanged. Stage 1 keeps the static μ.

## 4. Validation on the block

The block is 32 mm a side in 8 mm bricks, of relaxed muscle (μ 5,230 Pa, κ = 1000 μ, ρ 1,060 kg/m³), bound at its base. It is released from the shape a sideways 1 g weight gave it, with lumped mass. The Newton force tolerance is 10⁻⁷ N: below about 5 × 10⁻⁸ N the line search cannot lower the energy further in the bulk directions (rounding), and P5's 10⁻⁹ stalled with damping. The amplitude kept per period comes from the extrema of both signs over the first 3.5 periods. ζ = δ/√(4π² + δ²). "The law's ζ" is `η ω/(2μ)` at the measured undamped frequency.

| Integrator | Δt | Period | Kept per period | ζ | The law's ζ | Viscous / numerical dissipation over 0.4 s |
|---|---|---|---|---|---|---|
| Bossak ρ∞ = 0.5 | 2.5 ms | 78.83 ms (12.69 Hz) | 0.291 | 0.193 | 0.194 | 1.656e-4 / 3.67e-6 J |
| Bossak ρ∞ = 0.5 | 5 ms | 80.45 ms (12.43 Hz) | 0.302 | 0.187 | 0.190 | 1.559e-4 / 1.34e-5 J |
| Bossak ρ∞ = 0.5 | 10 ms | 86.42 ms (11.57 Hz) | 0.313 | 0.182 | 0.177 | 1.286e-4 / 4.07e-5 J |
| trapezoidal | 2.5 ms | 78.55 ms (12.73 Hz) | 0.288 | 0.194 | 0.195 | 1.674e-4 / 1.88e-6 J |
| trapezoidal | 5 ms | 79.25 ms (12.62 Hz) | 0.296 | 0.190 | 0.193 | 1.628e-4 / 6.45e-6 J |
| trapezoidal | 10 ms | 81.99 ms (12.20 Hz) | 0.325 | 0.176 | 0.186 | 1.495e-4 / 1.98e-5 J |
| backward Euler | 2.5 ms | 82.42 ms (12.13 Hz) | 0.150 | 0.289 | 0.190 | 1.119e-4 / 5.74e-5 J |
| backward Euler | 5 ms | 88.20 ms (11.34 Hz) | 0.082 | 0.370 | 0.183 | 8.61e-5 / 8.32e-5 J |
| backward Euler | 10 ms | 103.74 ms (9.64 Hz) | 0.028 | 0.495 | 0.167 | 6.48e-5 / 1.05e-4 J |

- **Against r13b's targets** (8.4.2: 0.28 ± 0.02 kept per period with Bossak 0.5 at 2.5, 5 and 10 ms, independent of Δt within 0.02).
  - Bossak gives 0.291–0.313: a spread of 0.022, and 0.013 above 0.30 at 10 ms.
  - The trapezoidal rule gives 0.288–0.325 (spread 0.037).
  - The residual dependence is the integrators' own second-order error. At 10 ms there are eight steps per period, `(ωΔt)² ≈ 0.6`. It shows in the period as well (P5: 5 % at T/8).
  - Measured ζ follows the law's ζ at the discrete frequency to within 0.01.
  - The test asserts ζ in 0.17–0.25, kept in 0.20–0.38, and a spread below 0.025 (Bossak) or 0.04 (trapezoidal).
- **Against the data.** The block's 12.4–12.7 Hz with ζ ≈ 0.19 sits inside the forearm's 13.4 ± 2.2 Hz (`pain2002`) and R13b's ζ 0.15–0.25. The 0.29–0.31 kept per period is "two small oscillations" (judgement, as in r13b).
- **Backward Euler** double-counts, as r13b 6.2 said: with damping on, its decay depends on the step by a factor of 5 (0.150 → 0.028). Its numerical dissipation is as large as the viscous one at 5 ms.
- **Bossak 0.5's** own loss is 2 % of the viscous loss at 2.5 ms, 9 % at 5 ms and 32 % at 10 ms. That is r13b's "< 5 % of viscous in the resolved band" only at 2.5 ms. At 5 ms (the arm's step) a 13 Hz mode is resolved by 15 steps a period, and ρ∞ = 0.5 damps it measurably **(judgement: use ρ∞ = 0.8 or a smaller step if the wobble's decay matters; ρ∞ = 0.8 kept 0.998 a period undamped in P5)**.

**Rigid motion.** The block, bound at its base to a link turning about z, is turned 2 rad in four 5 ms steps, quasi-static, with damping on. The ledger's viscous line is −3.3 × 10⁻¹⁶ J and the elastic energy is 5 × 10⁻¹⁸ J. In unit tests a deformed brick rotated by 0.01, 0.5 and 2.5 rad and translated has dissipation potential below 10⁻¹⁸ J and force below 10⁻¹² N. A uniform swelling about the lagged metric is not damped either. (A Rayleigh `aM` term for contrast, r13b 8.4.4, was not built: it is not a toggle anyone proposed adopting.)

**Ledger closure** (`the_ledger_closes_on_the_contact_free_block`, 2.5 ms, 160 steps; energy at release 1.693 × 10⁻⁴ J):

| Run | Work in | ΔK + ΔU | Viscous | Numerical, first step / the 159 after | Residual | Unbalanced-force work |
|---|---|---|---|---|---|---|
| trapezoidal | 0 | −2.230e-6 | 0 | 2.213e-6 / 1.58e-8 | 3.75e-10 | −3.75e-10 |
| backward Euler | 0 | −1.690e-4 | 0 | 8.24e-6 / 1.608e-4 | 9.3e-11 | −9.3e-11 |
| trapezoidal, damped | 0 | −1.693e-4 | 1.674e-4 | 1.87e-6 / 1.8e-9 | 1.1e-11 | −1.1e-11 |
| Bossak 0.5, damped | 0 | −1.693e-4 | 1.656e-4 | 2.01e-6 / 1.67e-6 | −8.4e-12 | 8.4e-12 |

- In every run the residual equals minus the unbalanced Newton force's work to rounding (asserted below 10⁻¹² of the energy). With a tighter Newton tolerance it would fall with it.
- The trapezoidal rule's numerical line after the first step is 10⁻⁴ of the energy: its error on the nonlinear block.
- The first step's 2.2 × 10⁻⁶ J is the Newmark family starting from rest with zero acceleration while out of balance (the half step late of P5's free-fall test). It is real, and the ledger books it.
- **Sudden stop** (P5's carriage, 20 mm in 60 ms, held; damped, trapezoidal, 2.5 ms × 100): the ledger's work of the carriage through the bound nodes is 9.0759 mJ against 9.0754 mJ from the joint force by the trapezoid rule. Viscous 9.062 mJ, kinetic left 0.010 mJ, elastic 0.001 mJ, numerical 0.002 mJ, residual 4 × 10⁻¹² J.

## 5. The arm: the ledger on the curl, and P5's fast curl

All runs are on 8 mm cubes with 5 ms steps, weight, and the lumped mass. Logs and ledgers are in `tmp/arm/` and `tmp/cost-ledger12c.*`.

**Failures, first.**
- **The damped Bossak fast curl did not finish in the time of this round.** It reached t = 0.26 s (57.6°) after about 70 minutes. One step needed 300 Newton iterations (t = 0.250 s), against 19 undamped. So no recording of its stop exists, and the stop's swing with damping on (r13b 8.4.6) was **not measured**.
- **The damped trapezoidal fast curl was stopped by me at t = 0.195 s**, when one step had run for more than ten minutes. Its ledger CSV is lost with it: only the running totals the log prints every frame remain.
- **The undamped Bossak fast curl finished, but with the first version of the ledger.** That version valued the obstacles' motion at the start shape (section 6), so its bones-through-contact and contact-numerical lines are not usable separately; their difference is. It ran to the end before the fault was found.
- The partial runs are listed as they stood. A rerun of both damped curls with the final ledger is the first thing to do next (section 12).

### 5.1 The slow curl's first 26 steps (final ledger; `solver_cost.rs`, Bossak 0.5, weight, no damping)

| Line (26 steps, J) | Value |
|---|---|
| muscles (active fibres) | +0.3850 |
| bones, bound nodes | −0.1562 |
| bones, through contact | +0.0021 |
| contact updates (start shape and pose) | +0.0072 (the solves' own record +0.0074) |
| Δ kinetic / elastic / contact / gravitational | +0.0005 / +0.2113 / +0.0176 / +0.0069 |
| numerical (inertia / elastic / contact) | +0.0017 (+0.0002 / +0.0000 / +0.0014) |
| residual (= −unbalanced-force work) | +1.7 × 10⁻⁵ |

- The ledger closes to the Newton tolerance's work.
- The largest single contact update was 4.8 mJ, in one step of the move. Most steps have updates of microjoules.
- The setup's first balance (a line without a step) carries 1.81 J of "numerical": the 0.6 mm overlap being pushed out with no previous forces to average. It is left out of the totals.

### 5.2 The fast curl (1 kg, 20° → 110° in 0.3 s after 0.1 s, held 0.3 s)

| | Bossak 0.5, undamped (to 0.70 s, first ledger) | Bossak 0.5, damped (to 0.26 s) | Trapezoidal, damped (to 0.195 s) | P5's trapezoidal, undamped (to 0.135 s) |
|---|---|---|---|---|
| Tissue kinetic energy at 0.135 s | 5.0 mJ | 4.6 mJ | 4.9 mJ (first build) | **1.18 J** |
| at 0.195 s | 12.0 mJ | 11.5 mJ | 16.0 mJ | — |
| at 0.26 s | 36.8 mJ | 35.9 mJ | — | — |
| largest | 54 mJ (at the move's peak speed) | — | — | — |
| Muscles' work (ledger) | 13.42 J (the arm's own fibre account: 13.457 J) | 12.84 J by 0.26 s | 6.83 J by 0.195 s | — |
| Contact updates, ledger line | +1.04 J (at the start shape and end pose, first ledger) | +0.151 J by 0.26 s | +0.023 J by 0.195 s | 0.3–2.2 J a curl (P5) |
| Contact updates, the solves' own record | +1.466 J | +0.151 J | +0.025 J | — |
| Viscous | 0 | 0.095 J | 0.075 J | 0 |
| Numerical | see text | +0.240 J (0.024 J before the 300-iteration step) | +0.002 J | — |
| Residual | +3 × 10⁻⁴ J | +1.9 × 10⁻⁴ J | −1.0 × 10⁻⁴ J | — |

**What this shows.**
- **The trapezoidal rule runs with damping.** Its tissue kinetic energy at 0.135–0.195 s is 5–16 mJ, the size of the Bossak runs'. P5's undamped trapezoidal run had pumped 1.18 J into the tissue by 0.135 s.
  - With damping, the contact kicks that P5 found are removed by the material, as they should be, not by the integrator. The trapezoidal run's numerical line is +2 mJ against 75 mJ viscous.
  - Its contact-update line by 0.195 s is 23 mJ, half the Bossak damped run's 47 mJ at the same time.
  - But its Newton searches were the slowest of the three (64 iterations a solve near 0.195 s, then a step that did not finish in ten minutes). Whether it would get through the stop is not known.
- **The contact-update line's size.**
  - On the undamped Bossak curl the updates put 1.04 J into the potential at the steps' starts. The solves' own record, at the shapes where they were made, says 1.47 J. The fibres delivered 13.4 J over the whole curl, so this is 8–11 % of the fibres' work, from no modelled agent.
  - The largest single step's update was 0.16 J (at 0.35 s, the stop), and another at 0.58 s was 0.16 J. The mean over steps was 3.8 mJ.
  - By phase: 0.33 J during the move and 0.72 J during the hold (the solves' record: 0.32 and 1.15 J). The hold's overshoot and rebound make most of it.
  - With `contact=lagged` this line can be compared directly (section 6).
- **The muscles' line checks against the arm's independent fibre account** (per Gauss point, stress times change of stretch): 13.42 J against 13.457 J over the curl.
- **Numerical, undamped Bossak, first ledger.** The inertia part is +0.138 J and the elastic part +0.071 J. The contact part and the bones-through-contact are ±22 J and cancel to −0.69 J. With the final ledger, the slow curl's 26 steps show that the contact part is small once the obstacles' work is taken along the path (section 6).
  - Bossak's own loss of 0.14 J is three times the tissue's largest kinetic energy (0.054 J). It is the high-frequency contact chatter being removed, as P5 found.
- **Damping and the elbow.** At the frames compared (0.10, 0.135, 0.195, 0.245, 0.25, 0.26 s), the damped and undamped Bossak runs agree in angle within 0.11° and in moment within 0.2 N·m. The tissue's kinetic energy differs by up to 7 % either way. The viscous term had dissipated 0.095 J by 0.26 s. The stop, where damping should matter, was not reached.
- **The cost of damping on the arm's fast motion** is the open problem. The damped runs needed up to 300 iterations for a step that the undamped one took in 19. A likely cause (judgement, not tested): under the Newmark strain rule the start's strain acceleration `Ë` carries the contact chatter's second differences into the step's rate offset `b`. That makes large viscous stresses with an indefinite geometric stiffness. Two remedies to try:
  - the backward-difference rate for the arm (first order, but with no history);
  - leaving the geometric part out of the viscous term's exact Hessian.

## 6. The ledger's design

Each line holds, in joules:
- states at the end of the step: kinetic, elastic (ground substance and passive fibres, with every activation zero), contact (bones, between bodies, ties), gravitational;
- their changes over the step;
- work in: by the active fibres (`muscle_work`), by the bones through the bound nodes (`bone_work_bound`) and through moving obstacles (`bone_work_contact`), by other loads (`external_work`, zero in `CoupledTissue`), and by contact-state updates (`contact_update`);
- losses: viscous and numerical (split into inertia, elastic and contact parts);
- the unbalanced-force work (`newton`) and the residual.

How each piece is computed:
- **Forces are the mean of the last balance's and this one's**, each with its own step's potential: the trapezoid rule of quadrature. With it, the trapezoidal integrator's inertial work is exactly its ΔK, and the bones' work matches the joint-force trapezoid (section 4). The first build used end-point forces: it made the trapezoidal sudden stop's numerical line −1.2 mJ of 9.3 mJ, an artefact of first-order quadrature. Where the last balance's forces are not known (the first line, after `set_shape`, or after a failed ledger evaluation), the end's are used alone.
- **Numerical dissipation** for each term `T` is `Δx · mean(∇T) − ΔT`: what the step's force evaluation does beyond the change of the state function. For a linear body it is exactly zero for the trapezoidal rule. For backward Euler it is `½ΔvᵀMΔv + ½ΔxᵀKΔx` per step.
- **Contact update = `C(x₀; s₁, q₀) − C(x₀; s₀, q₀)`**: the change of the contact potential at the step's start shape and pose when the contact state `s` (augmented-Lagrangian pressures, held planes) goes from the start's to the end's. Beside it is `contact_update_in_solve`: the existing `augmentation_energy` record, which measures each update at the shape where it was made.
- **For `contact=lagged`.** A lagged update between steps changes `s` at the end shape `x₁` and pose `q₁` of one step, which are the start shape and pose of the next. This line of the next step is then exactly that update's energy. The line is therefore directly comparable between today's in-solve updates and lagged ones. The only difference is that an in-solve update is valued at the start, not at the intermediate shapes where it was made. That difference is the gap between the two columns.
- **The contact's change with the end's state, from `(x₀, q₀)` to `(x₁, q₁)`**, is split between tissue and bones along the straight path in shape and pose.
  - The tissue's share is `∫ ∇ₓC · Δx ds`, by two-point Gauss on four panels (eight contact gradient evaluations).
  - The bones' share (`bone_work_contact`) is the rest.
  - Two earlier versions were measured and rejected on the curl's first 26 steps (`solver_cost.rs`, Bossak 0.5 and weight). Valuing the obstacles' motion at the start shape gave +0.64 J of numerical dissipation. Splitting it evenly between the two ends gave −2.0 J. Both came from the nine 10 ms steps of the turn to 20°, where a bone moves millimetres in a step into a shape that the tissue has already left. The path quadrature gives +0.0017 J.
- **The identity** `work in = ΔK + ΔU + ΔC + ΔG + viscous + numerical + residual` holds with residual = −(unbalanced-force work) + rounding, by construction. The ledger therefore shows where energy goes, not whether the solve is right. A large numerical or contact-update line is the finding, not the residual.
- **Holds** (balances without a step) are lines with `time_step` 0. The setup's first balance moves the shape far with no previous forces to average, so its numerical line is quadrature error, not an integrator's. The printed totals leave holds out.

## 7. Cost

On the curl's setup and 12 steps (`solver_cost.rs`, weight and Bossak 0.5, 8 mm, `RAYON_NUM_THREADS=6`, back to back on a loaded machine):

| Run | Turn to 20° (9 solves): iterations, force evaluations, wall | 12 steps: iterations, force evaluations, wall per step | Result at step 12 |
|---|---|---|---|
| Bossak 0.5 + weight | 341, 1095, 106 s | 176, 502, 5.56 s | 19.374138°, 3.878218 N·m |
| + `damping=voigt` | 401, 1691, 194 s | 165, 371, 7.15 s | 19.374015°, 3.876873 N·m |
| + `damping=voigt,ledger` | 401, 1691, 214 s | 165, 371, 8.82 s | identical to the line above (28/28 files) |
| all off (base and this branch) | — | — | 19.372093°, 3.905026 N·m, bit-identical |
| `ledger` alone | — | 9.52 s (load) | bit-identical to off |

- Damping changes the result at step 12 by 1.2 × 10⁻⁴ ° and 1.3 × 10⁻³ N·m.
- The viscous term costs about 1.3–1.4× per iteration. The turn's line searches needed 1.5× the evaluations (from rest, the first steps' high-frequency content is damped by a stiff `η/Δt` term).
- Cheaper Hessian (not built): with `A = LLᵀ`, each of the 24 `A W_i` products becomes a symmetric `Lᵀ W_i L` of 6 numbers, and the material block is `2c(Σ w y_i y_j − t_i t_j/3)`. This is about a third of the present arithmetic.
- The ledger costs a few gradient evaluations per step (about 0.3–1.5 s per step on the arm here, under load).

## 8. Checks

- **Bit-exact off:** `solver_cost.rs` curl setup and 12 steps with `SOLVER_DUMP`, built from `git archive 6a4945b6` and from this branch, every toggle off: 28 of 28 phase files identical (`cmp`). Also with `ledger` alone (28/28); `damping=voigt` with and without `ledger` (28/28); serial and parallel viscous term (28/28).
- Workspace tests, clippy, WASM book build, labcheck: section 11.

## 9. Lean: proposed statements (checked in a scratch file, not added to `proofs/`)

Checked with the project's Lean 4.19 and Mathlib (`lake env lean`, no errors) in a scratch `Damping.lean`:

1. `voigt_bracket_nonneg`: for a symmetric 3 × 3 matrix with diagonal `a b c` and off-diagonal `d e f`, `a² + b² + c² + 2(d² + e² + f²) − (a + b + c)²/3 ≥ 0`. This is the Voigt dissipation's bracket `|dev M|²`, so the dissipation potential, and the viscous power at the step's rate, is never negative. `nlinarith`. Rust: `brick_response`'s energy; test `the_dissipation_is_never_negative…`.
2. `green_rigid`: `(QF)ᵀ(QF) = FᵀF` when `QᵀQ = 1`. A rigid rotation leaves Green strain, and so `ΔE`, the potential and the force, unchanged. Rust: test `a_rigid_motion_of_any_size_is_not_damped`.
3. `trapezoidal_damped_energy`: the damped oscillator stepped by Newmark ¼, ½ with `m a + c v + k x = 0` at both ends of the step loses exactly `c h ((v₀ + v₁)/2)²` of energy. This is the ledger's viscous line (the mean force's work) on one coordinate; the integrator adds nothing. `linear_combination`. Rust: test `the_ledger_closes…` (trapezoidal, damped: numerical 1.8 × 10⁻⁹ J after the first step).

Further statements worth proving: the minimiser of the step potential satisfies `S = 2η dev(rate)` (r13b 10.3 item 4 style), and that the Newmark strain rule reproduces `Ė₁` exactly for strain histories quadratic in time.

## 10. Sources

Registry ids used: `pain2002`, `eby2015`, `ker1981`, `geerligs2010`.

New, for the registry (all from r13b section 9, which has the full citations; read depth as r13b gives it):

| Proposed id | Citation | Read depth |
|---|---|---|
| `mooney2013` | Mooney K, Warner M, Stokes M (2013). Symmetry and within-session reliability of mechanical properties of biceps brachii muscles in healthy young adult males using the MyotonPRO device. Working Papers in the Health Sciences 1(3), University of Southampton | full (r13b) |
| `klatt2009ismrm` | Klatt D, et al. (2009). Multifrequency MR elastography on human thigh muscle in relaxation and in contraction. Proc. ISMRM 17:2499 | full (r13b) |
| `brown2018-dissipative` | Brown GE, Overby M, Forootaninia Z, Narain R (2018). Accurate dissipative forces in optimization integrators. ACM TOG 37(6):282. 10.1145/3272127.3275011 | abstract (r13b); the lagged metric |
| `ortiz-stainier-1999` | Ortiz M, Stainier L (1999). The variational formulation of viscoplastic constitutive updates. CMAME 171:419–444. 10.1016/S0045-7825(98)00219-9 | record; the incremental-potential form |

## 11. Tests and tools

- **Workspace** (`cargo test --workspace --no-fail-fast`): 924 passed, 7 failed. These are the seven that fail at the base: `elbow_strength_compared_with_frey_law_2012`, `wrist_strength_compared_with_measurements`, `the_atlas_arm_curls_a_two_kilogram_weight`, `shoulder_fibre_lengths_over_the_ranges_of_motion`, the two chapter-table tests, and `a_muscle_held_at_both_ends_pulls…`. The new `tests/tissue_damping.rs` (4), the 6 unit tests in `viscosity.rs` and the arm's parsing test pass. They also pass with `--features biomech/parallel` in release.
- `cargo clippy --workspace --all-targets`, with and without `--features biomech/parallel`: clean. `rustfmt --check` on the changed files: clean.
- `./book/build.sh` (the WASM build of `biomech` and the book): passes. `node tools/labcheck/labcheck.mjs`: 74 laboratories checked, 0 failed.
- Lean: the three proposed statements check (section 9). Nothing was added to `proofs/`.

## 12. Owner decisions

1. **Adopt `damping=voigt` (25 Pa·s) by default with inertia?**
   - For: it brings the block's decay into r13b's band at every step (with Bossak or the trapezoidal rule), and it changes the slow curl's first 12 steps by 10⁻⁴ °.
   - Against: it costs about 1.3× per iteration, and on the fast curl's move some steps took up to 300 Newton iterations.
   - Recommendation: **not yet.** First rerun the damped fast curls with the final ledger, and try the two remedies of section 5.2 for the slow steps: the backward-difference rate on the arm, and no geometric part in the viscous Hessian. Never use it with backward Euler, which then damps twice.
2. **Working integrator.** At 5 ms, Bossak ρ∞ = 0.5 adds 9 % of the material's dissipation to a 13 Hz mode. Use ρ∞ = 0.8 if the wobble's decay is to be compared with data. With damping, the trapezoidal rule no longer gains energy on the arm's fast curl (to 0.195 s), but its searches were the slowest.
3. **Next runs** (not made for lack of time): the damped Bossak and trapezoidal fast curls to the end with the final ledger, with recordings, to measure the stop's swing with damping (r13b 8.4.6). On this machine each takes 2.5–4 hours.
4. **η: 25 Pa·s (the composite's middle) or 21 Pa·s (the arm-specific Myoton, which includes its probe).** The difference is ζ 0.20 against 0.17.
5. **Tendon's fibre-direction loss.** It is not modelled; it needs a fibre viscosity term. R13b judges it minor for the wobble.
6. **Lean.** Whether to add section 9's three statements with their Rust items. (Done after the merge: section 13.1.)

## 13. Continuation (after the merge into `feature/accurate-arm-baseline` at 9f7ec97a)

### 13.1 Lean, added to `proofs/`

Section 9's three statements are now in `proofs/` in the project's pattern:
- `Kenoma.Tissue.voigt_bracket_nonneg` and `Kenoma.Tissue.green_rigid` are in `Tissue.lean`.
- `Kenoma.TimeStepping.trapezoidal_damped_energy` is in `TimeStepping.lean`.

Each doc comment names its Rust item. Each is registered in `claims.toml` (`tissue.voigt.nonnegative`, `tissue.voigt.rigid`, `stepping.trapezoidal.damped-energy`) and paired with a sampled test in `crates/biomech/tests/proved_properties.rs`:
- `voigt_dissipation_is_never_negative`: the `Voigt` term on a two-brick block, both rate rules;
- `voigt_damping_ignores_a_rigid_motion`: rotations of 0.01–2.9 rad give energy below 10⁻¹⁶ J and force below 10⁻¹² N;
- `trapezoidal_rule_loses_exactly_the_viscous_mean_work`: to 10⁻¹² of the energy.

They are also listed in the book's proofs appendix and the `proofs/README.md` table. `proofs/check.sh`: **OK, 65 theorems** (clean build, no sorry, only the standard axioms, 65 Rust tests registered).

### 13.2 Why the damped fast curl was slow

**Toggles added** (`DampingOptions`, `CoupledTissue::damping`; off by default):
- `voigt-rate=backward`: the backward-difference rate even under a Newmark integrator.
- `voigt-geometric=off`: the viscous term's exact Hessian without its geometric part. The forces are unchanged.

**Diagnostics added** (they change no result):
- `TISSUE_SWITCHING_EACH_FRAME`, which prints P7's switching count every frame;
- the viscous term's largest strain rates `|Ė|`, `|Ë|` and rate offset `|b/k|` under the Newmark rule (`viscosity::take_rate_extremes`), printed per frame by the same variable.

With every toggle off, the curl's setup and 12 steps on the merged branch are bit-exact with `6a4945b6` (28/28 files).

Measured on P5's fast curl, Bossak 0.5, weight, η = 25 Pa·s, Newton iterations summed over the frames:

| Run | to 0.20 s | 0.20–0.26 s | worst step in 0.20–0.26 s |
|---|---|---|---|
| undamped | 832 | 336 | 57 (0.26 s) |
| damped, Newmark rate (as built) | 735 | 695 | **300** (0.25 s) |
| damped, `voigt-geometric=off` | 781 | 973 | **398** (0.24 s); stopped at 0.245 s |
| damped, `voigt-rate=backward` | 816 | 549 | 171 (0.26 s); **ran to the end** |

**The contact-chatter hypothesis, tested with `switching`.**
- The damped run (Newmark rate, with or without the ledger) switches 200–330 contact points per frame between 0.205 and 0.235 s. The undamped run switches 200–600 per frame at the same times, yet stays fast. Switching is not what separates the slow steps from the fast ones.
- **What does separate them is the Newmark strain rule's history.** The largest Gauss-point strain rate in the damped run grows to `|Ė|` = 2–8 × 10³ 1/s, and `|Ë|` to 1–4 × 10⁶ 1/s². The rate offset `|b/k|` (in strain units) grows from 1.2 at 0.1 s to 15 at 0.235 s, just before the 99- and 300-iteration steps.
- Physical strain rates in this curl are of order 10 1/s. So the strain-rate recurrence `Ė₁ = k ΔE + b` amplifies the step-to-step jitter of a few Gauss points: P5's contact kicks, and nearly empty boundary bricks (judgement, the points were not located). The viscous stresses that follow make the steps hard.
- The backward difference has no such history and removes the slow steps. Dropping the geometric part of the stiffness made them worse.
- **Recommendation:** on the arm, `damping=voigt,voigt-rate=backward`. Its cost is first order in Δt on the block: Bossak 0.5 keeps 0.288 / 0.307 / 0.351 of the amplitude per period at 2.5 / 5 / 10 ms (section 3), against 0.291 / 0.302 / 0.313 with the Newmark rate. A filtered strain rate (a strain rule with numerical damping of its own) would be the next thing to try for a second-order rate.

### 13.3 The damped fast curl to the end (Bossak 0.5, `voigt-rate=backward`, ledger)

It ran 140 steps in 4,731 s (33.8 s a step, 292 solves). That is **21.7 Newton iterations a solve, against 37.5 for the undamped run** (8,688 s, under more load). With the backward rate, damping makes the fast curl cheaper.

**Energy balance over the curl's 301 steps (J):**

| In | | Changes and losses | |
|---|---|---|---|
| muscles | +13.202 (the arm's own fibre account: 13.246) | Δ kinetic | +0.007 |
| bones, bound nodes | −11.133 | Δ elastic | +2.544 |
| bones, through contact | +0.184 | Δ contact | −0.585 |
| contact updates | **+1.740** (the solves' own record +1.888) | Δ gravitational | +0.142 |
| | | viscous | **0.429** |
| | | numerical | +1.454 (inertia 0.077, elastic 0.046, contact 1.331) |
| | | residual | +2.4 × 10⁻⁴ (= the unbalanced force's work) |

- **The contact-update line** is 1.74 J, 13 % of the fibres' work.
  - By phase: 0.23 J during the move and 1.51 J during the hold.
  - The largest single steps were 0.37 J at 0.577 s and 0.33 J at 0.470 s, both during the rebound after the stop.
- **Where the books still don't close cleanly** is the contact's numerical line, 1.33 J. Of it, 0.95 J falls in the steps where the contact state was updated by more than 1 mJ. For example, at 0.470 s there was an update of 0.33 J and a numerical contact line of 0.31 J.
  - There the trapezoid mean mixes the contact forces of two different potentials: the last step's state and this step's.
  - It is the in-solve updates' cost seen a second way, and a `contact=lagged` would remove both lines together (judgement).
- **Viscous dissipation** is 0.13 J in the move and 0.30 J in the hold.
- **Kinetic energy.** The tissue's peak kinetic energy is 55 mJ (undamped 54 mJ), at the move's peak speed: it is bone-driven, so damping hardly changes it.

**Damped against undamped** (both Bossak 0.5; `compare_two_recordings`):
- angle within 1.65°, joint force within 1.36 N·m, pulls within 34.8 N, surfaces within 24.6 mm (at 0.42 s);
- at the end, surface medians 0.4–6.2 mm by body, the largest 21.1 mm (brachioradialis).

**The stop's swing.** This uses a new quasi-static reference (weight only, same curl, 4,083 s), compared frame by frame (10 ms) as P5 did. P5's own recordings are of an older model: its Bossak run differs from this branch's by up to 27 mm, so its reference cannot be reused.

| Largest surface difference from the quasi-static tissue | During the move (to 0.355 s) | **The stop (0.36–0.50 s)** | After (0.50–0.70 s) | Whole run: angle / joint force / pull |
|---|---|---|---|---|
| P5, backward Euler / Bossak 0.5 undamped (older model) | 3.9 / 6.7 mm | **12.6 / 15.8 mm** | — | 0.31° / 0.61 N·m / 18.6 N; 0.94° / 1.18 N·m / 15.7 N |
| Bossak 0.5, undamped (this model) | 21.0 mm | **28.4 mm** (0.42 s) | 25.3 mm | 1.56° / 1.66 N·m / 36.6 N |
| Bossak 0.5, damped (η = 25 Pa·s, backward rate) | 10.6 mm | **9.5 mm** (0.37 s) | 8.2 mm | 0.43° / 1.04 N·m / 30.6 N |

At the end (0.7 s), against the quasi-static tissue:
- damped: surface medians 0.25–3.1 mm by body, the largest 7.6 mm (brachioradialis);
- undamped: medians 0.46–8.8 mm, the largest 25.3 mm (brachioradialis).

**What this shows.**
- With the tissue's own damping, the bellies' swing past the quasi-static shape at the stop falls threefold, from 28.4 to 9.5 mm. The swing left after the stop falls from 25 to 8 mm, so the tissue settles.
- The elbow's own path stays closer to the quasi-static one too: 0.43° against 1.56°.
- The undamped model swings more than P5's did on its model (28.4 against 15.8 mm), mostly in brachioradialis. That is a difference between the models, not measured further.
- Measured soft-tissue displacement after impacts on the forearm is 1.7 ± 0.3 cm (`pain2002`); the loadings differ (judgement, as in P5).

### 13.4 ρ∞ = 0.8

Started (Bossak 0.8, backward rate, ledger) and stopped at 0.24 s, to give the quasi-static reference run the machine. Not measured.

### 13.5 Checks and owner decisions

- `cargo clippy -p biomech -p biomech_arm --all-targets --features biomech/parallel`: clean.
- The new `proved_properties` tests pass, and so does `proofs/check.sh`.
- With every toggle off, the curl's setup and 12 steps are bit-exact (28/28).
- The workspace tests were not rerun after the merge; the changes since are a test file, the Lean sources and off-by-default toggles.

Owner decisions:
- **Damping on the arm:** `damping=voigt,voigt-rate=backward`, with inertia. Measured on the fast curl, it cuts the stop's swing threefold and the Newton work by 42 %. Recommendation: adopt it with inertia once a slow 2 kg curl with it has been compared under I46's tolerances (not run).
- **The second-order strain rule** (the default Newmark rate) needs damping of its own history before it can be used on the arm. Keep it for the block, where it is step-independent.
- **`contact=lagged`:** the contact-update line (1.74 J) and the contact-numerical line (1.33 J, mostly in the same steps) are its targets.
