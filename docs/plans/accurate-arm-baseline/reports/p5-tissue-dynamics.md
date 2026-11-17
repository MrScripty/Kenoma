# P5: the soft tissue's weight and inertia, and the coupled time stepper

Round P5, 2026-11-17. The owner: "Ignoring inertia may be fine for the curl, but it will fail on faster movements, we need to solve for inertia and figure out how to make it work with the time stepper."

**Labels.** "Measured" numbers come from runs made in this round; their logs are in the session's scratch directory, `p5/`. **(est.)** marks this round's estimate, **(judgement)** a judgement. Source ids are registry ids unless listed as new in section 10. The machine was heavily loaded throughout (load average 40–65 on 24 hardware threads, several agents' curls at once), so wall times are inflated; iteration counts and ratios of runs made side by side are the meaningful cost figures.

## 1. Summary

- **Built, as toggles off by default (bit-exact when off, checked on the curl's setup and 12 steps):** the tissue's mass from a density per brick; its **weight** as a body force in the step's potential; its **inertia** as the incremental potential `½ c (x − x̂)ᵀ M (x − x̂)` of a selectable integrator (backward Euler, trapezoidal, Bossak/generalised-α with α_f = 0, BDF2), lumped or consistent mass, so each step stays one Newton minimisation with the same matrix pattern. The same mass, first moment and inertia come off the de Leva segments (0.628 kg of 1.76 kg upper arm, 0.112 kg of 1.05 kg forearm), or, with weight alone, only its weight. `TISSUE_PATH`: `gravity`, `dynamics=euler|trapezoidal|bdf2|bossak:R`, `consistent`.
- **Weight in the 2 kg curl:** elbow and forces change by at most 0.11° and 0.30 N·m (−0.05 N·m, 0.7 %, at the end); shapes by medians up to 0.6 mm and maxima of 0.5–4 mm by body at the end, 7.4 mm at most.
- **Integrator.** The trapezoidal rule, which keeps a wobble undamped, **failed on the arm**: the contact's in-place pressure and plane updates (0.3–2.2 J of stored energy changed per curl) became kinetic energy it never lost (1.18 J by 0.135 s in the fast curl), and Newton's iterations doubled. **Backward Euler** (robust; damps the 13.4 Hz wobble to 0.29 a period at 5 ms, by numerics) and **Bossak ρ∞ = 0.5** (second order, keeps 0.98 of a 10 Hz mode a period, damps unresolved modes) both ran. Recommended: Bossak 0.5 when the wobble matters, backward Euler when robustness does; neither until the tissue has damping of its own fitted to data.
- **Fast curl (1 kg, 90° in 0.3 s, hard stop):** the elbow's motion barely changes with inertia (≤ 0.08° and 0.28 N·m during the move, the forearm's tissue being 0.3 % of the elbow's inertia), but **the tissue's shape does**: at the stop the dynamic bellies swing up to 12.6 mm (BE) and 15.8 mm (Bossak) from the quasi-static shape, and stay millimetres apart through the hold; peak tissue kinetic energy 0.043 J.
- **Vibration against data:** a 40 mm block of relaxed muscle rings at 10.3–10.5 Hz (its discrete lowest mode 10.42 Hz) against 13.4 ± 2.2 Hz measured on the forearm (`pain2002`). Damping: the model has none of its own in a passive belly; the measured wobble dies in about two oscillations (qualitative). Backward Euler's 0.37 a period at 5 ms resembles it by coincidence.
- **Slow 2 kg curl, dynamic against quasi-static (both with weight):** angle ≤ 0.10°, joint force ≤ 0.22 N·m, pull ≤ 5.1 N, surfaces ≤ 7.7 mm (medians ≤ 1.2 mm at the end): within the solver-path tolerance accepted under I46 in angle (0.13°), just above it in pull (4.6 N). The tissue's kinetic energy peaks at 4.9 mJ. The claim is met either way.
- **Time step:** the period converges at second order on the block (5.0, 1.2, 0.40 % at T/8, T/16, T/32); on the arm the tissue's kinetic energy agrees within 3–10 % between 5 and 2.5 ms, while the elbow's angle moves 0.85° with the step, with or without inertia (the skeleton's and controller's discretisation).
- **Momentum and energy:** the momentum the bone gives the tissue equals its change to 1e-13 kg·m/s; the trapezoidal rule closes the energy of a sudden stop to 0.2 %, backward Euler loses 92 % of it; the curl's ledgers close (skeleton −0.0001 J; fibres against work, stored, kinetic −0.000 J with BE).
- **Cost:** no new work per iteration of note; with a dissipative integrator the mass term **cut Newton's iterations** (slow curl 9.5 a solve against 13.0 quasi-static, −27 %; fast curl −7 % over the run, −25–35 % in its first 52 steps).
- **Lean:** three statements checked in a scratch file (backward Euler divides the oscillator's energy by 1 + h²ω²; the trapezoidal rule keeps it; the step's minimiser satisfies the momentum equation), proposed, not added.

## 2. What was built

Every technique is a toggle, off by default. With every toggle off the code takes the old path and its results are unchanged bit for bit (section 8).

| Toggle | Where | `TISSUE_PATH` item | What it does |
|---|---|---|---|
| Weight | `CoupledTissue::dynamics.gravity` | `gravity` | A body force `ρ g` on every Gauss point, as nodal loads, in the step's potential as `−Σ f·x` |
| Inertia | `CoupledTissue::dynamics.inertia` | `dynamics=euler`, `dynamics=trapezoidal`, `dynamics=bdf2`, `dynamics=bossak:R` (renamed from `inertia=` on merging round P3, whose `inertia=T` is a Newton shift) | Each step minimises the incremental potential of the chosen integrator |
| Mass matrix | `InertiaOptions::mass` | `consistent` (lumped otherwise) | Lumped (row sums) or consistent brick mass matrix |
| Segment masses | `TissueElbow::give_tissue_mass` (`biomech_arm::tissue_mass`) | follows the two above | Takes the tissue's mass, first moment and inertia off the de Leva segments |

**Library (`crates/biomech`).**
- `tissue/dynamics.rs` (new): `BodyMass` (each brick's consistent 8 × 8 mass matrix and the lumped node masses, from a density per brick and the Gauss-point volumes the energy uses, `Solid::point_volumes`); `GroupMass`; the energy terms `Weight` and `Inertia`; `Integrator` (`BackwardEuler`, `Newmark { β, γ, α_m }` with `TRAPEZOIDAL` and `bossak(ρ∞)`, `Bdf2`) with `predict` (the coefficient `c` and anchor `x̂` of the step's inertia term) and `advance` (velocities and accelerations after the step); `NodeMotion`; `TissueDynamics`, `InertiaOptions`, `MassMatrix`.
- `tissue/coupled.rs`: `CoupledTissue::{dynamics, set_densities, body_mass, kinetic_energy, momentum, stop}`. Each group carries its mass, its nodes' motion and, during a step, the step's inertia term. The weight and inertia terms are added to the group's system after the contact and tie terms, only when set. `TissueShape` carries the motion, so a step that is halved starts again from the same velocities. `NodeForces` gains a `weight` list.
- `multibody.rs`: `MassProperties` (`of_points`), `Multibody::{mass_properties, with_mass_removed, with_mass_added, massless}`. Removal subtracts mass, first moment and the rotational inertia about the link's origin, which are linear in the mass distribution, and refuses a result with negative mass or an inertia that is not positive semi-definite.
- `tissue/motion.rs`: `Drive::relieved`, masses whose weight is taken off the skeleton while their inertia stays on it (section 3.3). The two other places that build a `Drive` (the tissue-skeleton lab and `tests/tissue_skeleton.rs`) pass `None`.
- `element.rs`, `solid.rs`: `point_volumes`, the reference volume of each Gauss point as the energy integrates it.

**Arm (`crates/biomech_arm`).**
- `tissue_mass.rs` (new): densities per region, the assignment of each node's mass to a segment, and the two skeletons (section 3.2).
- `tissue_elbow.rs`: `give_tissue_mass`, `tissue_kinetic_energy`; the elbow is moved by the skeleton with the tissue's mass taken off, and its energy account uses that skeleton. The controller's line model keeps the whole segments. An elbow placed by hand (`place`, `bring`) is solved without inertia and left at rest.
- `tests/tissue_lift.rs`, `tests/solver_cost.rs`: `TISSUE_PATH` reads the new items; the curl prints the segment shares and the tissue's kinetic energy in its work account. `TISSUE_MOVE`, `TISSUE_LEAD_IN`, `TISSUE_HOLD` (seconds) change the curl's plan and `TISSUE_FRAME` its frame interval. `compare_two_recordings` prints each body's largest and median surface difference at the last frame, and with `SOLVER_EACH_FRAME` every frame's differences.

**Tests (`crates/biomech/tests/tissue_dynamics.rs`, new; unit tests in `dynamics.rs`).** The weight's reaction, a hanging column against linear theory, free fall with every integrator and both mass matrices, free vibration against the discrete lowest mode, time-step convergence, and a sudden stop with its momentum and energy accounts (section 6).

## 3. Step 1: gravity on the tissue

### 3.1 The body force

`f_a = g Σ_g m_g N_a(ξ_g)` over each brick's eight Gauss points, `m_g = ρ × (the Gauss point's volume in the energy: brick volume share × point share × fill weight)`. This is r12c 3.5's "per Gauss point with the fill weights", consistent with how the energy is integrated. For a constant body force the consistent and lumped loads are the same numbers, and they sum to the body's weight (unit test; the 40 mm block weighs `ρV` to 1e-12).

The weight enters the potential as `−Σ f·x`, not as `minimise`'s constant loads, so that the joint forces stay `−dΠ/dq` and the reactions at the bound nodes include the weight carried there without any change to `CoupledTissue::load`.

**Densities** (r12c 3.2): muscle 1,060 kg/m³ (Mendez and Keys 1960 as quoted by Ward and Lieber 2005; both proposed ids, not yet registered). Tendon: no value has been read (`woodard-white-1986` should be read); the tendon regions get the muscle's density, a choice (owner decision 4).

### 3.2 The mass taken off the segments

Each node's lumped mass in the atlas pose is assigned to the segment it lies in, by de Leva's planes through the joint centres across each segment's axis (`deleva1996`): beyond the elbow's plane the forearm, beyond the wrist's the hand, between the shoulder's and the elbow's the upper arm, above the shoulder's the trunk. The forearm's share is split ulna/radius 0.55/0.45 as the segment itself is (`malone2016`). Measured (8 mm cubes):

| Segment | Tissue mass | Segment mass before | Share | Tissue centre in the link frame |
|---|---|---|---|---|
| upper arm (humerus) | 0.6280 kg | 1.7615 kg | 35.7 % | (−12.4, −158.4, 27.4) mm |
| ulna | 0.0615 kg | 0.5792 kg | 10.6 % | (19.9, −52.0, 34.1) mm |
| radius | 0.0503 kg | 0.4738 kg | 10.6 % | (17.9, −36.3, 20.4) mm |
| hand (with the 2 kg load) | 0.0002 kg | 2.3965 kg | — | — |
| trunk (nothing taken off; the trunk has no mass here) | 0.0021 kg | 0 | — | — |

These agree with r12c 3.1's estimate (0.61 kg upper arm, 0.12 kg forearm). The 2.1 g above the shoulder's plane (the long heads near their origins) adds to the arm.

Two ways of keeping the totals consistent, chosen by the inertia toggle:
- **With inertia** the tissue's mass, first moment and inertia are taken off the links (`with_mass_removed`). Segment plus tissue then has the segment's mass, centre and inertia in the atlas pose; as the tissue moves, so do they.
- **Weight alone** (quasi-static tissue). Taking the mass off would also take its inertia out of the dynamics, because a quasi-static tissue has none. Instead the skeleton keeps every segment whole and the tissue's weight is taken off it (`Drive::relieved`: the joint force that holds the tissue's masses, rigidly in the links, against gravity is added). The tissue's inertia rides with the bones, its weight acts through the tissue, and nothing is counted twice. The skeleton's energy in the work account loses the relieved masses' gravitational energy, which the tissue's stored energy now holds.

### 3.3 Checks

- The block's base carries exactly its weight; the joint along x feels nothing (`the_block_weighs_…`).
- A 10 × 100 × 10 mm column (50 kPa) hanging from its top drops 0.3397 mm against linear theory's ρgL²/(2E) = 0.3465 mm, 2 % less, from the bound top face that cannot narrow.

### 3.4 In the 2 kg curl

Measured: the 2 kg curl on 8 mm cubes with `TISSUE_PATH=gravity` (quasi-static tissue with its weight, skeleton relieved of it) against the committed recording of the same curl without (`models/arm/recordings/elbow-curl.kenrun`, made at this branch's base; the off path is bit-exact, section 8). Recordings compared frame by frame (35 frames, every 50 ms) with `solver_cost.rs`'s `compare_two_recordings`, which now also prints each body's largest and median surface difference at the last frame:

| | Weightless (recording) | With weight |
|---|---|---|
| End of the curl | 110.06°, joint force 7.041 N·m | 110.10°, 6.989 N·m |
| Largest difference over the frames | — | angle 0.114°, joint force 0.304 N·m, activation 0.016, pull 4.9 N, surface 7.35 mm |
| Motion (printed) | — | largest distance from the target 0.88° (lead-in), 1.57° (move); MET, ends 0.10° from 110° |
| Work account (printed) | — | skeleton unaccounted −0.0001 J; fibres − (work on skeleton + stored) = +0.045 J of 14.25 J |

Shape change at the end of the curl (surface vertices, largest / median): biceps long 1.30 / 0.19 mm, biceps short 1.91 / 0.63, brachialis 0.55 / 0.05, brachioradialis 2.04 / 0.47, pronator teres 4.08 / 0.16, ECRL 0.61 / 0.16, triceps long 2.78 / 0.47, triceps lateral 0.49 / 0.09, triceps medial 2.49 / 0.12 mm.

- **Forces:** the elbow's joint force at the end falls by 0.05 N·m (0.7 %), against r12c 3.3's estimate of about 0.02 N·m (0.3 %) from the forearm tissue's weight path; the rest is the controller's response to a changed arm, not separated here. Over the curl the joint force differs by at most 0.30 N·m and the pulls by at most 4.9 N.
- **Shape:** sub-millimetre medians and millimetre-scale maxima, as r12c 3.3 judged (upper bounds of 2.5–10 mm for a hanging relaxed muscle), largest in pronator teres and the triceps heads.
- **Path sensitivity for scale:** I46's two solver paths reached the same curl within 0.13°, 1.1 % and 4.6 N. The weight's effect on the angle and pulls is of that size; its effect on the surfaces (medians up to 0.6 mm, maxima 1–4 mm at the end) is larger than the 0.034 mm the reference start differs by.

## 4. Step 2: the tissue's inertia

### 4.1 The step as a minimisation

Each step minimises `Π(x) = ½ c (x − x̂)ᵀ M (x − x̂) + E(x) − f·x`. Its stationarity is `M c (x − x̂) + ∇E(x) = f`, the integrator's momentum equation once `c (x − x̂)` is its acceleration. So each step is still an energy minimisation for the same Newton search. The term is positive definite: it adds `c M` to the stiffness, on the diagonal blocks for the lumped mass and on the bricks' own blocks for the consistent one. The matrix pattern does not change.

| Integrator | `c` | `x̂` | velocity update |
|---|---|---|---|
| backward Euler | 1/Δt² | x₀ + Δt v₀ | v₁ = (x₁ − x₀)/Δt |
| Newmark β, γ with Bossak α_m | (1 − α_m)/(β Δt²) | x₀ + Δt v₀ + Δt²(½ − β) a₀ − α_m a₀/c | a₁ = (x₁ − x̃)/(β Δt²), v₁ = v₀ + Δt((1 − γ) a₀ + γ a₁) |
| BDF2 (same step as the last) | 9/(4 Δt²) | ⁴⁄₃x₀ − ⅓x₋₁ + ⅔Δt(⁴⁄₃v₀ − ⅓v₋₁) | v₁ = (3/(2Δt))(x₁ − ⁴⁄₃x₀ + ⅓x₋₁) |

The trapezoidal rule is Newmark with β = ¼, γ = ½, α_m = 0. Bossak with spectral radius ρ∞ at infinite frequency has α_m = (ρ∞ − 1)/(ρ∞ + 1), γ = ½ − α_m, β = ¼(1 − α_m)² (generalised-α with α_f = 0, which keeps the step a minimisation of E at the step's end). BDF2 falls back to backward Euler for a step whose length differs from the last, or with no step before it. A motion starts at rest with zero acceleration, which is right from a balance (every run starts from `hold`); started out of balance, the Newmark family's first step is half a step late (free-fall test).

**The bound nodes** are held where the skeleton puts them, as before. Their share of the inertia term does not change the shape, but it is in the gradient at those nodes, so the reaction on each bone includes the inertial force of the tissue it carries.

### 4.2 Which integrator

| | Backward Euler | Trapezoidal | Bossak ρ∞ = 0.8 / 0.5 | BDF2 |
|---|---|---|---|---|
| Order | 1 | 2 | 2 | 2 |
| Damping of a resolved mode (block, 10.4 Hz, 5 ms), amplitude per period, measured | 0.365 (theory 0.364) | 1.004 | 0.998 / 0.982 | 0.958 |
| Damping of unresolved stiff modes (bulk, tendon, contact) | strong (L-stable) | none: they ring | controlled, to ρ∞ | strong (L-stable) |
| Energy of a linear spring | divided by 1 + (ωΔt)² a step (Lean statement, section 9) | kept exactly | lost slowly | lost slowly |
| Energy lost in the sudden stop (block) | 92 % of the work put in | 0.2 % | — | — |
| Variable steps (the curl splits steps) | yes | yes | yes | falls back to backward Euler |
| Cost per step | one search | one search | one search | one search |

**Not built:** the implicit midpoint rule (the same as the trapezoidal rule for a linear spring; for the nonlinear solid it needs the bound nodes and the contact at the mid-step pose, a second pose per step); generalised-α with α_f ≠ 0 (the internal force at an intermediate state, not a minimisation of E at the step's end, and the same second pose); TR-BDF2 (two searches a step and an intermediate pose); energy-momentum or variational schemes (a discrete gradient of the hyperelastic and contact energies).

**On the arm (measured, section 5).** The trapezoidal rule failed: in the fast curl the tissue's kinetic energy grew from 4e-4 J in the lead-in to 1.18 J by 0.135 s, with the elbow hardly moving (physically about 0.04 J is expected at peak speed), and Newton needed 39 iterations a solve against 21 quasi-static; in the slow curl it reached 2.2e-2 J at 0.37 s, four to five times backward Euler's peak over the whole curl. Both runs were stopped. Backward Euler and Bossak (ρ∞ = 0.5) both ran both curls (Bossak the fast one) with bounded kinetic energy of the expected size.

**Why the trapezoidal rule fails here (judgement, from the measurements).** The arm's contact is not a conservative potential from step to step: the augmented-Lagrangian pressures are updated in place within a solve, and the planes the paired muscles are held against are taken again at each solve. Each such update changes the potential the search minimises. In the quasi-static tissue a change only moves the balance; with inertia, the shape's jump between steps becomes velocity. Measured, the updates changed the stored energy by +0.29 to +2.2 J over a curl (0.38–0.63 J slow, 1.2–2.2 J fast), against a physical tissue kinetic energy of 5e-3 J (slow) to 4.5e-2 J (fast) at most. Even at rest in the lead-in, every integrator shows 1–4e-4 J of this jitter, which corresponds to contact-tolerance-sized jumps (about 0.3 mm a step). A non-dissipative integrator keeps every kick; a dissipative one removes it within a few steps.

**Choice (judgement).**
- **Not the trapezoidal rule** while contact is enforced by in-place updates (owner decision 3 is the alternative: a contact that is a fixed potential within a step, for example the plain penalty or pressures updated between steps only, would let it work).
- **Bossak with ρ∞ = 0.5** when the tissue's wobble is to be seen: second order, 0.98 of a 10 Hz mode's amplitude kept per period at 5 ms, unresolved stiff modes damped. On the fast curl it was the cheapest of the three in the move (13.4 iterations a solve over the first 52 steps) but let one paired contact point reach 0.54 mm (tolerance 0.40, limit 1 mm) during the stop.
- **Backward Euler** as the robust choice: it damped the contact kicks most and was the cheapest over the whole fast curl (31.3 iterations a solve against 33.7 quasi-static), but it also damps the physical wobble (0.29 of a 13.4 Hz mode's amplitude per period at 5 ms), so a wobble seen with it is the step's, not the tissue's.
- Either way the tissue needs **damping of its own**, fitted to data, before the wobble's decay can be trusted (owner decision 2).

### 4.3 Coupling to the skeleton

The coupling stays staggered, one tissue search a step (`motion.rs`): the skeleton's pose at the end of the step is predicted from its acceleration at the start, the tissue takes its integrator's step there, and the joint forces it returns include the inertial reactions of the bound nodes. With the tissue's mass taken off the segments, momentum reaches the bones only through those reactions and contact. Checked on the block (section 6.3): the momentum the carriage gives the tissue over each step equals the tissue's change of momentum to 1e-13 kg·m/s for both the trapezoidal rule and backward Euler.

The staggered scheme is explicit in the inertial reaction, like added mass in fluid–structure coupling (r12c 3.5): the bound tissue's reaction is computed at the pose predicted from the skeleton's acceleration at the start of the step, so for tissue carried nearly rigidly the recurrence is `a₁ ≈ (τ − I_t a₀)/I`, stable while `I_t/I < 1`. On the elbow, the forearm's tissue (0.112 kg, centre about 65 mm from the elbow's centre) has `I_t ≈ 5e-4 kg·m²` against an elbow inertia of about 0.13 kg·m² with 1 kg in the hand and 0.25 with 2 kg (est.): a ratio of 0.2–0.4 %, far from the limit. The upper arm's 0.63 kg lies on a held humerus. No instability of the coupling was seen in any run; an iterated or monolithic coupling is not needed for this arm (judgement), and may be for a free shoulder, whose upper arm carries 36 % of its mass in the tissue.

**The energy account** now has the tissue's kinetic energy (`CoupledTissue::kinetic_energy`) and, through the stored energy, its gravitational energy: fibres' work = work on the skeleton + gain in stored (elastic, contact, tissue gravitational) + gain in the tissue's kinetic energy + what the integrator loses.

## 5. The arm: slow and fast curls

All on 8 mm cubes, 5 ms steps, with `TISSUE_VERBOSE` (each step's angle, joint force and the tissue's kinetic energy) and recordings compared frame by frame. "Weight" is `gravity`; "BE" `dynamics=euler`; "Bossak" `dynamics=bossak:0.5`; "trapezoidal" `dynamics=trapezoidal` (named `inertia=` when these runs were made); all lumped.

### 5.1 The slow 2 kg curl: dynamic against quasi-static

The claim's curl (20° → 110° in 1 s, 0.2 s lead-in, 0.5 s hold). Quasi-static with weight against weight + inertia (BE), and both against the committed weightless recording:

| | Weightless, quasi-static (recording) | Weight, quasi-static | Weight + inertia (BE) |
|---|---|---|---|
| End | 110.06°, 7.041 N·m | 110.10°, 6.989 N·m | 110.08°, 7.006 N·m |
| Largest distance from the target (printed) | — | 0.88° lead-in, 1.57° move | 0.89° lead-in, 1.59° move |
| Skeleton's work account, unaccounted | — | −0.0001 J | −0.0001 J |
| Fibres − (work on skeleton + stored + tissue kinetic) | — | +0.045 J of 14.25 J | −0.000 J of 14.17 J |
| Contact-pressure updates (stored energy changed in place) | — | +0.54 J | +0.29 J |
| Tissue kinetic energy, largest | 0 | 0 | 4.9e-3 J (4.4e-4 J at rest in the lead-in) |

Dynamic against quasi-static, both with weight, over the 35 frames: **angle ≤ 0.100°, joint force ≤ 0.223 N·m, activation ≤ 0.018, pull ≤ 5.1 N, surface ≤ 7.7 mm**; at the end, surface medians 0.01–1.16 mm by body, largest 4.3 mm (pronator teres). Dynamic against the weightless recording: angle ≤ 0.124°, joint force ≤ 0.306 N·m, pull ≤ 5.7 N, surface ≤ 6.3 mm.

**Stated tolerance and the verdict.** The tolerance the plan accepted for a change of solver path on this curl (I46, round 9) is 0.13°, 1.1 % and 4.6 N. The inertia's effect is within it in angle (0.10°), just above it in pull (5.1 N), and 0.22 N·m in joint force, 1.6 % of the 14 N·m the curl peaks at (3 % of the 7 N·m it holds at the end). Proposed tolerance for adopting inertia on the slow curl: **0.2°, 0.35 N·m, 6 N, surface medians 1.5 mm** — the size of the solver-path effect, since the tissue at rest after the curl (kinetic energy 0) differs from the quasi-static one by millimetres that are path, not inertia (judgement). The quasi-static model is confirmed for this curl: inertia's largest kinetic energy, 4.9 mJ, is the size r12c 3.4 estimated, and the claim (A8's motion part) is met with or without it.

The trapezoidal rule on the same curl was stopped at 0.375 s: its tissue kinetic energy had reached 2.2e-2 J (4.6 times BE's peak over the whole curl) during the slow start of the move, and its searches took twice the iterations (section 4.2).

### 5.2 A fast curl: where quasi-static should fail

1 kg, 20° → 110° in **0.3 s** by minimum jerk after 0.1 s, held 0.3 s: peak speed 9.8 rad/s (563°/s), peak acceleration 101 rad/s² (est. from the plan). The controller cannot follow it (the elbow lags 15.5° and overshoots to 121°; the line model itself strays 4.1°), so this is a fast motion with a hard stop and a rebound, not a tracking test.

| Over the frames (10 ms) | Weight, quasi-static, against weight + BE | against weight + Bossak 0.5 | Weightless against weight, both quasi-static (for scale) |
|---|---|---|---|
| During the move (to 0.355 s): angle / joint force / surface | 0.026° / 0.28 N·m / 3.9 mm | 0.075° / 0.22 N·m / 6.7 mm | 0.061° / 0.28 N·m / 6.7 mm |
| The stop (0.36–0.50 s): largest surface difference | **12.6 mm** at 0.44 s | **15.8 mm** at 0.44 s | 9.9 mm |
| Whole run: angle / joint force / pull | 0.31° / 0.61 N·m / 18.6 N | 0.94° / 1.18 N·m / 15.7 N | 1.35° / 1.75 N·m / 40.5 N |
| Tissue kinetic energy, largest | 0 | 4.3e-2 J (BE) | 4.5e-2 J (Bossak) |

At the end (0.7 s) the dynamic tissue differs from the quasi-static by surface medians of 0.13–3.6 mm by body and maxima of 1.3–10.1 mm (BE; largest pronator teres 10.1 mm, ECRL 9.7, biceps short 8.8).

**What this shows.**
- **The elbow's motion hardly notices the tissue's inertia** even here: during the move the angle differs by 0.03–0.08° and the joint force by up to 0.28 N·m (no more than the weight's own effect), because the forearm's modelled tissue is 0.11 kg, 0.3 % of the elbow's inertia with 1 kg (section 4.3). After the stop the runs part by up to 0.3–0.9° and 0.6–1.2 N·m, but so does the weightless run from the weighted one (1.35°, 1.75 N·m): the controller's rebound amplifies any small difference, which is sensitivity, not inertia (judgement).
- **The tissue's shape does notice it.** At the stop the dynamic bellies swing past the quasi-static shape by up to 12.6 mm (BE) and 15.8 mm (Bossak, which damps less), and differ by millimetres throughout the hold. This is the quasi-static model's failure the owner expected, in the tissue's shape and internal state, not in the joint's motion.
- Measured soft-tissue displacement after impacts was 1.7 ± 0.3 cm on the forearm (`pain2002`), the same order as the 1.3–1.6 cm here; the loadings differ (an impact against a voluntary stop), so this is a plausibility check only.

### 5.3 Time-step convergence on the arm

The fast curl again with 2.5 ms steps, quasi-static with weight and with BE, stopped after the move (0.42 s):

| t | angle, 5 ms / 2.5 ms (BE) | joint force, 5 / 2.5 ms (BE) | tissue kinetic energy, 5 / 2.5 ms | angle, 5 / 2.5 ms (quasi-static) |
|---|---|---|---|---|
| 0.20 s | 31.96 / 32.50° | 14.17 / 14.19 N·m | 1.12e-2 / 1.24e-2 J | 31.94 / 32.51° |
| 0.25 s | 52.45 / 53.25° | 13.14 / 13.04 N·m | 3.20e-2 / 3.28e-2 J | 52.42 / 53.25° |
| 0.30 s | 79.93 / 80.78° | 6.17 / 5.61 N·m | 4.29e-2 / 4.17e-2 J | 79.93 / 80.78° |
| 0.35 s | 106.11 / 106.48° | −6.55 / −7.15 N·m | 1.97e-2 / 1.79e-2 J | 106.11 / 106.49° |
| 0.40 s | 119.96 / 119.36° | −12.51 / −12.21 N·m | 1.68e-3 / 1.87e-3 J | — / 119.57° |

- The tissue's kinetic energy agrees to 3–10 % between the two steps: the tissue's dynamics are resolved at 5 ms on this motion.
- The **step's error in the elbow's motion (up to 0.85°, 0.7 N·m) is the same with and without the tissue's inertia** and is 30 times the inertia's own effect (0.02–0.03°) at the same step: it is the skeleton's and controller's time discretisation (velocity Verlet, the activation splitting), not the tissue's. A fast motion needs a smaller step for its joint motion whatever the tissue does.
- On the block the trapezoidal period converges at second order (section 6.2).

## 6. Free vibration, time-step convergence and a sudden stop (block)

A block of relaxed muscle, 40 mm a side in 10 mm bricks (μ = 5,230 Pa, `eby2015`; κ = 1,000 μ; ρ = 1,060 kg/m³), bound at its base to a carriage sliding along x.

### 6.1 Free vibration against data

Released from the shape a sideways 1 g weight gave it, the top rings in its lowest lateral mode. The discrete lowest mode (stiffness at rest, lumped mass) is **10.42 Hz**; a shear layer as thick has its quarter wave at √(μ/ρ)/(4h) = 13.88 Hz (r12c 3.4); a cube of that size bends as well as shears, so it is lower. Measured on the forearm's soft tissue: **13.4 ± 2.2 Hz** (markers) and 14.1 ± 2.1 Hz (sectors), with a low peak near 3 Hz, in one man after palm-heel impacts (`pain2002`); shank 14–50 Hz and thigh 14–18 Hz (`pain2006`).

| Integrator (5 ms, lumped) | Period | Amplitude, each peak against the last | Backward Euler's theory, 1/√(1 + (ωΔt)²) per step |
|---|---|---|---|
| backward Euler | 99.36 ms (10.06 Hz) | 0.365 | 0.364 |
| trapezoidal | 96.98 ms (10.31 Hz) | 1.004 | — |
| Bossak ρ∞ = 0.8 | 97.29 ms (10.28 Hz) | 0.998 | — |
| Bossak ρ∞ = 0.5 | 97.90 ms (10.21 Hz) | 0.982 | — |
| BDF2 | 99.23 ms (10.08 Hz) | 0.958 | — |
| trapezoidal, consistent mass | 94.83 ms (10.54 Hz) | 1.002 | — |

- **Frequency.** The model's relaxed block rings at 10.3–10.5 Hz, within the measured spread's lower edge (13.4 − 2.2 = 11.2 Hz) by 7 %; at the stretched shear modulus (16,130 Pa, r12c) or with activation it rises. This is the right order, not a validation of the arm's bellies, whose sizes, attachments and neighbours differ (judgement).
- **Damping.** `pain2002` did not quantify damping: the motion died out in "two small oscillations after rebound" (registry notes). Wakeling and Nigg (2001a, b; new, abstracts only, numbers not read) fitted damped sinusoids to leg soft-tissue vibrations and found frequency and damping both rising with muscle force. **The model has no damping of its own in a passive belly** (only the active fibres' force–velocity factor dissipates). With the trapezoidal rule the block rings undamped; backward Euler's 0.365 a period looks like the measured "two oscillations" by coincidence, and it is the step's, not the tissue's: at 2.5 ms it would be 0.60, at 10 ms 0.13 (theory). The measured decay should come from a viscoelastic ground substance fitted to data (owner decision 2).

### 6.2 Time-step convergence

Period of the trapezoidal rule against the discrete lowest mode: 5.03 % at T/8, 1.23 % at T/16, 0.40 % at T/32; ratios 4.1 and 3.1 on halving (second order; the last ratio carries the amplitude's small nonlinear shift and the interpolated zero crossings). The unit tests show second order on a linear spring for the trapezoidal rule, Bossak 0.5 and BDF2.

### 6.3 A sudden stop

The carriage moves 20 mm in 60 ms by minimum jerk (peak 32 m/s²) and stops; 2.5 ms steps, 0.25 s.

| | Largest lag of the top | Ringing after the stop | Work by the carriage | Kinetic + stored at the end | Left over | Momentum unaccounted |
|---|---|---|---|---|---|---|
| quasi-static | 0 | 0 | 1.9e-13 J | 0 | — | — |
| trapezoidal | 19.6 mm | 19.3 mm | 22.03 mJ | 21.98 mJ | +0.04 mJ (0.2 %) | 1e-13 kg·m/s |
| backward Euler | 15.5 mm | 14.4 mm | 22.19 mJ | 1.96 mJ | +20.2 mJ (92 %) | 1e-12 kg·m/s |

The quasi-static block is carried rigidly: no deformation, no force. With inertia it lags by nearly the whole travel, because the move lasts 0.6 of the block's period, and it rings after the stop. The trapezoidal rule closes the energy account to 0.2 % (its error on a nonlinear solid at a large amplitude); backward Euler loses 92 % of the energy put in, by numerics alone.

## 7. Cost

**Per iteration.** The weight adds one pass over the nodes (`−Σ f·x` and a constant gradient). The lumped inertia adds a diagonal block per node; the consistent one adds an 8 × 8 scalar block per brick on the bricks' own pattern. Neither changes the matrix pattern or the symbolic analysis. Per-iteration cost is unchanged within the noise of this loaded machine (not separately timed: wall times here vary 3× with the load).

**Iterations** (load-independent; Newton iterations per tissue solve, contact re-solves included):

| Run | Whole run | First 52 steps (lead-in and start of the move) |
|---|---|---|
| slow 2 kg curl, weight only (quasi-static) | 13.0 (374 solves) | 12.8 |
| slow, weight + inertia, backward Euler | **9.5** (374 solves) | 10.6 |
| slow, weight + inertia, trapezoidal (stopped at 0.375 s) | — | 19.3 |
| fast 1 kg curl, off | 33.7 (297 solves) | 20.7 |
| fast, weight + inertia, backward Euler | **31.3** (290 solves) | 15.8 |
| fast, weight + inertia, Bossak ρ∞ = 0.5 | 34.7 (290 solves) | **13.4** |
| fast, weight + inertia, trapezoidal (stopped at 0.135 s) | — | 39.3 (first 28 steps) |

- With a dissipative integrator the mass term **cuts the slow curl's iterations by 27 %** (9.5 against 13.0), as r12c 3.5 expected: it adds `c M` (here about 20 N/m a node, half the shear scale) to every diagonal block and so makes the exact stiffness positive definite more often (`zhu2010-multigrid` §8). On the fast curl the gain is 7 % for backward Euler over the whole run and 25–35 % over its first 52 steps; the stop and the controller's overshoot afterwards dominate the whole-run count.
- The trapezoidal rule doubles the iterations, because the energy it keeps from the contact kicks (section 4.2) leaves each step further from the last balance.
- Wall time (inflated, for the record): slow curl with weight 16.1 s a step, with weight and backward Euler 9.2 s a step, run partly side by side; fast curl off 75 s, backward Euler 57 s, Bossak 64 s a step. Peak memory 318–362 MB in every run.

**Coupling.** One tissue solve a step, as before; no iteration of the coupling was needed (section 4.3).

## 8. The off path is unchanged

With every toggle off, `solver_cost.rs`'s curl setup and first 12 steps (`SOLVER_DUMP`, every node to all its digits, energies, joint and contact forces, deepest contacts, pose, activations) were written before any change (label `base`, at this branch's base commit) and after (label `off`): all 14 phase files (`settled`, `turned`, `step1`–`step12`) are identical byte for byte (`cmp`). The step-12 result is 19.360663°, 3.992571 N·m in both. The code paths that make this so: the weight and inertia terms are added to a system only when set; `Drive::relieved` is `None`; a tissue without inertia has no motion state; the elbow's skeleton is the line model's unless `give_tissue_mass` was called.

## 9. Lean: proposed statements (checked, not written into the book)

Checked with the project's Lean and Mathlib (`lake env lean`, no errors) in a scratch file (`p5/lean/Inertia.lean`); proposed for `proofs/Kenoma/TimeStepping.lean`, which already holds `energy ω x v = v²/2 + ω²x²/2` and the explicit and semi-implicit Euler statements:

1. `backwardEuler_energy`: one backward-Euler step of the oscillator, solved, divides its energy by exactly `1 + h²ω²`. With `backwardEuler_solves` (the step solves `x₁ = x + h v₁`, `v₁ = v − hω²x₁`). Rust: `Integrator::BackwardEuler`; the unit test `backward_euler_damps_a_spring_…` checks the same factor.
2. `trapezoidal_energy`: one trapezoidal (Newmark ¼, ½) step keeps the oscillator's energy exactly, for every step size; with `trapezoidal_solves`. Rust: `Integrator::TRAPEZOIDAL`.
3. `incremental_potential_stationary`: for `c > 0`, `k ≥ 0`, the minimiser of `½c(x − x̂)² + ½kx²` is `c x̂/(c + k)`, where `c(x − x̂) + kx = 0`: the step's minimisation is the integrator's momentum equation (one coordinate; the general statement for differentiable E is r12c section 9, item 2).

r12c section 9, item 1 (the inertia shift makes `K + M/Δt²` positive definite when `m/Δt² > c`) remains a good further statement; this round did not measure whether the mass term removes the arm's failed exact factorisations (section 7).

## 10. Sources

Registry ids used: `pain2002`, `pain2006`, `eby2015`, `deleva1996`, `malone2016`, `gast2015-optimization-integrator`, `bank-1985`, `zhu2010-multigrid` (proposed in r12c). Proposed in r12c and still unregistered: `ward2005-density`, `mendez-keys-1960`, `woodard-white-1986`.

New, for the registry:

| Proposed id | Citation | DOI / URL | Licence | Read depth |
|---|---|---|---|---|
| `wood-bossak-zienkiewicz-1980` | Wood WL, Bossak M, Zienkiewicz OC (1980). An alpha modification of Newmark's method. International Journal for Numerical Methods in Engineering 15(10):1562–1566. | 10.1002/nme.1620151011 | not stated | not read; the Bossak parameters used are the standard ones (judgement) |
| `chung-hulbert-1993` | Chung J, Hulbert GM (1993). A time integration algorithm for structural dynamics with improved numerical dissipation: the generalized-α method. Journal of Applied Mechanics 60(2):371–375. | 10.1115/1.2900803 | not stated | not read; its α_f = 0 case is the Bossak member built here |
| `newmark-1959` | Newmark NM (1959). A method of computation for structural dynamics. Journal of the Engineering Mechanics Division (ASCE) 85(EM3):67–94. | 10.1061/JMCEA3.0000098 | not stated | not read |
| `wakeling-nigg-2001-jap` | Wakeling JM, Nigg BM (2001). Modification of soft tissue vibrations in the leg by muscular activity. Journal of Applied Physiology 90(2):412–420. | 10.1152/jappl.2001.90.2.412 | not stated | abstract (via search records); the publisher page refused the fetch |
| `wakeling-nigg-2001-jb` | Wakeling JM, Nigg BM (2001). Soft-tissue vibrations in the quadriceps measured with skin mounted transducers. Journal of Biomechanics 34(4):539–543. | 10.1016/S0021-9290(00)00203-0 | not stated | abstract (via search records) |

The DOIs of the three integrator papers and of Wakeling and Nigg's two are from memory and must be checked when they are registered.

## 11. Tests

- Workspace (`cargo test --workspace`): 880 passed, 7 failed, the seven that fail at the base (elbow flexion at 15° `elbow_strength_compared_with_frey_law_2012`, `wrist_strength_compared_with_measurements`, `the_atlas_arm_curls_a_two_kilogram_weight`, `shoulder_fibre_lengths_over_the_ranges_of_motion`, the two chapter-table tests, `a_muscle_held_at_both_ends_pulls…`). The new `tissue_dynamics.rs` (6 tests, 52 s in the dev profile) and the three unit tests in `dynamics.rs` pass.
- `cargo clippy --workspace --all-targets` and with `--features biomech/parallel`: clean. `cargo fmt --check`: clean on the files changed.
- `./book/build.sh` (the WASM build of `biomech` and the book): passes. `node tools/labcheck/labcheck.mjs`: 74 laboratories checked, 0 failed.
- Lean: the three proposed statements check (section 9); nothing was added to `proofs/`.

## 12. Owner decisions

1. **Defaults.** Weight on by default? It changes the 2 kg curl by at most 0.11° and 0.30 N·m and the surfaces by up to 7 mm, at no cost per iteration; it is needed for fat (r12c 3.3). Recommendation: on, once the book pass is made (`book-pass-numbers.md`). Inertia on by default? Recommendation: not yet; on for fast motions, with **Bossak ρ∞ = 0.5** when the wobble matters and **backward Euler** when robustness does, until decision 2 is made. Both change the curl's numbers within about the size of I46's path tolerances (section 5), so they cannot be judged bit for bit.
2. **The tissue's own damping.** The model has none in a passive belly, so its wobble's decay is set by the integrator. Measured decay exists only qualitatively for the arm ("two small oscillations", `pain2002`); leg data (Wakeling and Nigg 2001) give frequency and damping against muscle force and should be read in full. Options: a viscous (Kelvin–Voigt) ground substance, which keeps each step a minimisation (a dissipation potential `½ (x − x₀)ᵀ C (x − x₀)/Δt`), or Rayleigh damping. Either needs a fitted coefficient.
3. **Contact and a non-dissipative integrator.** The trapezoidal rule fails because contact pressures and held planes are updated within each solve. Making the contact a fixed potential within a step (pressures and planes updated only between steps, or the plain penalty) would make the step conservative; it changes the contact's accuracy within a step and the curl's path (I46). Wanted only if an energy-conserving integrator is wanted.
4. **Tendon density.** The tendon regions use the muscle's 1,060 kg/m³ for lack of a value read here; `woodard-white-1986` should be read (r12c 3.2).
5. **Segment assignment.** Nodes are assigned to de Leva's segments by planes through the joint centres; the 2.1 g above the shoulder plane is added to the arm because the trunk has no mass. Accept, or bind that mass to the scapula once it is a link.
6. **Weight without inertia.** With weight alone the skeleton keeps the tissue's inertia and has its weight relieved (section 3.2). The alternative, taking the mass off entirely, drops 0.2–0.4 % of the elbow's inertia. Recommendation: keep the relief.
7. **Lean.** Whether to add the three checked statements of section 9 to `proofs/Kenoma/TimeStepping.lean` with their Rust items, and later r12c's item 1.
