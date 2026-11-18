# P14: a tissue matrix whose stiffness depends on the loading rate, and tendons that damp along their fibres

Round P14, 2026-11-17. Base `feature/accurate-arm-baseline` at `0438c6de` (R14c and R14d merged). It builds what R14c recommends (`r14c-rate-dependent-tissue.md`, sections 6.2–6.4) and, by the owner's ruling relayed mid-round, what R14d recommends for tendon (`r14d-tendon-viscoelasticity.md`, sections 9–10). It follows P9 (`p9-tissue-damping.md`: `viscosity.rs`, `voigt-rate=backward`, the ledger) and P5 (`p5-tissue-dynamics.md`), and uses R14j's step choices (`r14j-integrator-contact-numerics.md`).

**Labels.** "Measured" numbers come from runs made in this round; their logs, recordings and ledgers are in this worktree's `tmp/runs/` (not committed). **(judgement)** marks a judgement. "Derived" marks a value computed from measurements for a condition no study measured. Registry ids are used where they exist; ids proposed by R14c and R14d are used as those reports give them.

**Machine.** The load average was 110–200 on 24 cores through the round (several agents' arm curls at once). Wall times are indicative only; iteration counts are the cost figures to use.

## 1. Summary

- **Built, each a toggle, off by default; all off is bit-exact** with the base (28 of 28 dump files of the curl's setup and 12 steps).
  - `damping=voigt:20` existed; **20 Pa·s is now the documented default of `damping=voigt`** (R14c 6.2; P9 had 25).
  - `matrix=prony`: R14c's seven-term Prony series on the muscle's isochoric ground substance (G∞ 448 Pa, τ 0.1 ms–100 s), finite strain, the branches' stresses updated after each step so that each step stays one Newton minimisation. A balance without a step is the fully relaxed (slow-loading) state.
  - `matrix-anisotropic[:r]`: a transversely isotropic ground substance, cross-fibre shear `r` × along-fibre; `r` = 0.27 from Gennisson 2010's brachialis (**measured** for brachialis, **derived** for the other muscles).
  - `tendon=prony` (R14d, by the owner's ruling): five Prony branches on the tendon fibres' stress, the 1-D curve as the relaxed response, also on the aponeuroses **as an analogue**; `tendon-slow` adds 100 s and 1000 s branches for held postures; no temperature correction (±30 %).
  - `damping=tendon`: P9's Voigt on the tendon matrix only, to go beside the Prony muscle matrix.
  - The ledger books the laws' forces and stored energy (three new columns).
- **Validation on bricks and blocks: the laws do what the research specifies.** R14c tests 1, 2, 3 and 7 pass: the brick's G′ and tan δ equal the series' to 4 digits, the block rings at 9.5 Hz with ζ within 0.01 of tan δ/2 at every step and ρ∞, an indentation relaxes 7.7-fold (Palevski 7–14). R14d's T1–T7 and T10 pass (tan δ 0.044–0.047 at 0.1–30 Hz, spread over steps 0.0004, hysteresis 8.8 %, slow relaxation 48 % by 1800 s).
- **Failures, reported as failures.**
  - Test 5: the law is **more dispersive along the fibres than measured** (phase speed ×1.24 over 100–800 Hz against ×1.10 for Gennisson's own fit); the arrival speed at 300 Hz passes (+3.7 %), dω/dk does not (+14 %).
  - Test 6: the springpot α is 0.19 by phase, 0.17 by slope, against the input 0.20 (slope fails) and Klatt's 0.253 (fails, by design of the composite α).
  - Test 4, the Myoton laboratory: F 21.5 Hz, D 1.97, S 479 N/m, all outside Mooney's; the model has no skin and is too thin (section 4.3).
  - Test 8 (forearm tap) was not run; the block's 9.5 Hz analogue lies below the forearm's 13.4 ± 2.2 Hz.
  - **The ledger's matrix stored energy is unusable on the arm** (it reaches 4,300 J in nearly inverted bricks; section 5.1); on the blocks it closes.
  - R14d's own table fails its own T1 at 0.1 Hz (0.0415); the five weights were refitted.
- **The slow 2 kg curl** (section 5.1): with the Prony matrix in place of Voigt the curl meets its claim with **24 % fewer Newton iterations** (3,434 against 4,507). It differs from the Voigt run by 0.21°, 0.16 N·m, 15 N of pull and surface medians up to 6 mm: more than I46's tolerances, as a change of material should; torque within 2 %. The tendon branches improve the tracking (largest stray 1.43° against 1.69–1.81°).
- **The fast curl's stop:** against a quasi-static run of the same laws, the bellies swing **7.7 mm** past it with the Prony matrix and tendon branches, against **10.5 mm** with Voigt 20 Pa·s (P9, older model: 9.5 mm with 25 Pa·s), at 20.2 Newton iterations a solve against 21.0 (section 5.2).
- **Recommendation** (section 8): `matrix=prony,tendon=prony,damping=tendon,voigt-rate=backward` with weight and Bossak 0.5: the only combination that matches the measured rate dependence of muscle matrix and tendon, at no extra cost on the slow curl. Before it becomes the default the owner should settle R14c's decision 1 (5.23 kPa is the 300 Hz value), whether the matrix ledger must first be given a finite-strain free energy, and how the relaxed setup should be treated. If the elastic μ is kept: `damping=voigt:20,voigt-rate=backward,tendon=prony`.

## 2. What was built

Every item is a `TISSUE_PATH` item, off unless named, read by `biomech_arm::tissue_damping::TissueDamping::from_items` (so `tests/common/solver.rs` needs no change).

| Item | What it does | Where |
|---|---|---|
| `damping=voigt` | P9's Kelvin–Voigt law, its default now **20 Pa·s** (R14c 6.2; was 25). `damping=voigt:η` as before | `biomech_arm::tissue_damping::MUSCLE_VISCOSITY` |
| `damping=tendon` | Voigt on the tendon regions only (tan δ 0.045, P9), none on muscle: for use beside `matrix=prony` | same |
| `matrix=prony` | R14c's seven-term Prony series on the muscle bricks' isochoric ground substance, in place of the elastic μ | `biomech::tissue::prony`, `CoupledTissue::set_viscoelastic`, `biomech_arm::tissue_viscoelastic` |
| `matrix-anisotropic[:r]` | the muscle's ground substance transversely isotropic about the fibres: cross-fibre shear `r` × along-fibre (default 1.58/5.86 = 0.27) | same (`MatrixShape`) |
| `tendon=prony` | R14d's five Prony branches on the tendon fibres' stress, the 1-D tendon curve as the relaxed response; origin, insertion and internal tendons (aponeuroses) | same (`FibreBranches`) |
| `tendon-slow` | the tendon branches with two more (100 s, 1000 s) for held postures | same |

**Library (`crates/biomech`).**
- `tissue/prony.rs` (new): `PronySeries` (storage, loss, relaxation, step factors), `MatrixShape` and `matrix_response` (the unit-modulus matrix law, isotropic or transversely isotropic), `MatrixLaw`, `FibreBranches`, `BodyLaw`, `BodyState` (the branches' stresses), `BodyStep` (a step's history `H`, `h̃` and scale factors), `advance`, `stored_energy`, and the term `Viscoelastic` (an `EnergyTerm`, bricks evaluated in parallel with `parallel` and summed in brick order).
- `tissue/coupled/viscoelastic.rs` (new child module of `coupled`): `CoupledTissue::set_viscoelastic`, and the step's begin, term, end state and stored energy for the ledger.
- `tissue/coupled.rs` (small edits): a `Group::viscoelastic_step`, the term in `GroupTerms` and the system, the state carried in `TissueShape` (so `set_shape`, `hold_and_return` and the elbow's step halving restore it), the step begun and finished in `advance` (the state is kept only when the step and its load succeed).
- `tissue/coupled/ledger.rs`: the term's forces in the mean-force quadrature, and three new columns `prony_stored`, `d_prony_stored`, `prony` (dissipation), in the identity.
- `tissue/solid.rs`: `Solid::set_shear_modulus` (the matrix law sets the ground substance of the bricks it takes over to zero, and puts it back when taken off).

**Arm (`crates/biomech_arm`).** `tissue_viscoelastic.rs` (new): the series and their sources, parsing, and `give_viscoelasticity` (muscle bricks get the matrix law, every non-muscle brick the tendon branches). `tissue_damping.rs`: the new items, the 20 Pa·s default, `damping=tendon`.

**Tests.**
- `biomech/src/tissue/prony_tests.rs` (unit, 3): force against the energy's derivative and stiffness against the force's (finite differences) for the isotropic and anisotropic matrix and the fibre branches (R14d T10); rigid rotation of loaded branches stores and dissipates nothing beyond what a hold does, and the forces have no resultant (R14d T6); the anisotropic shape's two shear moduli and its along-fibre extension.
- `biomech/tests/tissue_prony.rs` (8, 41 s optimised): R14c tests 1, 2, 3 and 7; R14d T1–T5 and T7; the anisotropic block.
- `biomech/tests/tissue_prony_waves.rs` (ignored, 1 s): R14c tests 5 and 6.
- `biomech/tests/tissue_prony_myoton.rs` (ignored, long): R14c test 4.
- `biomech_arm::tissue_viscoelastic` (unit, 2): the series against R14c's and R14d's spectra; parsing.

## 3. The laws

### 3.1 The matrix (`matrix=prony`)

R14c 6.3's series, per unit of the brick's modulus as built (5230 Pa for muscle, `eby2015`):

| | G∞ | τ = 0.1 ms | 1 ms | 10 ms | 0.1 s | 1 s | 10 s | 100 s |
|---|---|---|---|---|---|---|---|---|
| g (Pa) | 448 | 4178 | 2021 | 1325 | 828 | 522 | 348 | 105 |

- **Form** (Simo 1987; R13b section 4, R14c 6.3). The ground substance stores `μ∞ ψ̂(F)`, with `ψ̂ = ½(Ī₁ − 3)` per unit modulus (the body's neo-Hookean ground substance). Branch `i` carries a second Piola–Kirchhoff stress `Qᵢ` with `Q̇ᵢ + Qᵢ/τᵢ = gᵢ dŜ/dt`, `Ŝ = 2∂ψ̂/∂C`.
- **Update.** `Qᵢ¹ = aᵢ Qᵢⁿ + gᵢ βᵢ [Ŝ(C¹) − Ŝ(Cⁿ)]`, `aᵢ = e^{−Δt/τᵢ}`, `βᵢ = (1 − aᵢ)τᵢ/Δt`. This is exact when `Ŝ` changes linearly over the step (Taylor, Pister & Goudreau 1970; the discrete QLV of `puso-weiss-1998`). Simo's midpoint factor `e^{−Δt/2τ}` would also do; the exact-linear one is used for both laws, as R14d 9.3 recommends.
- **One minimisation a step.** `Qᵢ¹` depends on the unknown shape only through `Ŝ(C¹)`, so the step adds the potential `Σ_g V_g [(μ∞ + Σ gᵢβᵢ) ψ̂(F) + H : E]`, with `H = Σ (aᵢ Qᵢⁿ − gᵢβᵢ Ŝ(Cⁿ))` fixed for the step: a scaled copy of the matrix energy and a term linear in Green strain. Its exact second derivative is the scaled neo-Hookean stiffness plus `δ_ik H_lj`; `Curvature::Positive` clamps each brick's 24 × 24 block. State: 7 symmetric tensors per Gauss point (stored as 3 × 3), 3,445 muscle and tendon bricks on the arm.
- **The fastest branch.** At the arm's 5 ms steps the 0.1 ms branch has `β = 0.02`: it is relaxed and acts as a dashpot of 0.42 Pa·s, as a Maxwell element faster than the step should. R14c 6.3 says it "acts as an instant spring" and could be folded into the elastic part; that is the wrong limit (it stiffens only above about 1.6 kHz, as R14c's own parenthesis says), so it is left in the series and not folded.
- **A balance without a step** (the setup, `hold`) has no rate. It is taken as infinitely slow loading: every branch relaxes (`Q = 0`) and the matrix is `μ∞ = 448 Pa`. A quasi-static run that steps through time (fibre rates, no inertia) gets the stiffness of its own loading rate. This is the "slow-loading stiffness" R14c asks for.
- **The body's own ground substance** is set to zero for the bricks the law takes over (`Solid::set_shear_modulus`), so the stiffness is not counted twice. The stress display (`tissue::stress`) then shows the fibres and the bulk part only for those bricks, not the matrix's; that is a follow-up for P6's display.
- **Energy** (ledger). Stored: `μ∞ ψ̂ + Σ tr(C Qᵢ C Qᵢ)/(4gᵢ)` per unit volume. The branch part is exact for small strain (`|Q|²/(4g)` for `Q = 2gε`), approximate at finite strain. The ledger's `prony` line is the term's work (mean forces) less the change of that stored energy.

### 3.2 The anisotropic matrix (`matrix-anisotropic`)

R14c section 2: along the fibres, shear-wave elastography measures the shear modulus in a plane containing the fibres; across them, the modulus in the plane normal to them. Gennisson et al. 2010 (`gennisson2010`, full in R14c, Table 1, n = 5): brachialis at rest 5.86 ± 0.20 kPa along, 1.58 ± 0.15 kPa across.

- **Measured:** the two shear moduli of the brachialis; their ratio 0.27. **Derived:** the same ratio for every arm muscle, applied to `eby2015`'s biceps along-fibre 5.23 kPa (so 1.41 kPa across). The biceps' group velocities in the same study (2.27 against 2.73 m/s) would give 0.69 instead: the ratio is uncertain by that much, and it is a parameter (`matrix-anisotropic:r`).
- **Law** (`MatrixShape`): `ψ̂ = (r/2)(Ī₁ − 3) + (1 − r)[½(Ī₅/Ī₄ − Ī₄) + ⅜(Ī₄ − 1)²]`. At small strain: shear modulus 1 in planes containing the fibres, `r` across them, and the isotropic matrix's stiffness for an isochoric stretch along them. The `Ī₄` part is a **judgement**: the measurements fix only the two shear moduli, and without it the matrix's along-fibre extension is also cut to `r` (the first build did this; on the block, fibres along y, the sideways mode fell from 9.5 to 6.2 Hz because it bends the block along its fibres). Rigid motions change neither invariant.
- Its second derivative is taken by central differences of its exact stress (18 stress evaluations a Gauss point): a toggle's cost, kept simple.
- With `matrix=prony` the series acts on this law.

### 3.3 The tendon fibres (`tendon=prony`, `tendon-slow`)

- **Form** (R14d 9.2–9.3). The same recursion on the fibres' nominal stress `S∞(λ̄) = dW∞/dλ̄`, with `W∞` the body's own tendon curve, taken as the relaxed response: `hᵢ¹ = aᵢ hᵢⁿ + γᵢ βᵢ [S∞(λ̄¹) − S∞(λ̄ⁿ)]`, one scalar per branch and Gauss point. The step's term is `V [(Σ γᵢβᵢ) W∞(λ̄) + h̃ λ̄]`, `h̃ = Σ (aᵢ hᵢⁿ − γᵢβᵢ S∞(λ̄ⁿ))`. Its stiffness is the fibre curve's, scaled: no new cost in the matrix.
- **Regions.** Origin and insertion tendons, and the internal tendons (aponeuroses). The aponeuroses get the tendon law **as an analogue**: R14d found no aponeurosis measurement in 1–30 Hz (section 5; `grega2020`'s porcine set is slow-band only, `shan2019` embalmed).
- **The weights.** R14d's table (0.0733 … 0.0275 of the instantaneous modulus for tan δ 0.05, scaled by 0.9) gives tan δ 0.0415 at 0.1 Hz, below its own test T1's 0.042 (computed here). The same five time constants were refitted to tan δ = 0.045 at 21 frequencies over 0.1–32 Hz (least squares; `tmp/fit2.py`): γ = 0.0977, 0.0806, 0.0766, 0.0750, 0.0489 (relaxed-curve form). tan δ is 0.0437–0.0469 over 0.1–30 Hz and 0.012 at 1 kHz; E′(13.4)/E′(1) = 1.078.
- **Slow branches** (`tendon-slow`, R14d 9.1 and decision 3). Seven branches (adding τ = 100 s and 1000 s) fitted together to tan δ = 0.045 over 0.1–32 Hz and to 46 % of the peak stress relaxed 900 s and 47.5 % 1800 s after a 0.4 s ramp (T4's protocol; human patellar tendon 46 ± 9 % in 15 min, `johnson1994`, abstract; supraspinatus 37–53 % by 30 min, `huang2009`, full): γ = 0.168, 0.139, 0.132, 0.129, 0.014, 0.667, 0.120. Because the slow branches add stiffness at every frequency above 0.01 Hz, the relaxed curve is scaled to 0.582 of the body's curve, so that the storage modulus at 1 Hz is the stage-1 set's: the band is unchanged and the 1-D curve becomes the response of the first minute, not the long-time one **(judgement)**. A first fit to a step (instead of a ramp) relaxed only 37 % after T4's ramp; it was replaced.
- **No temperature correction** (R14d section 7: `huang2009` and `woo1987` disagree in sign; ±30 % on tan δ covers both).
- **Energy.** Each branch is a Maxwell element in the curve's own stress, `h = γ[S∞(λ) − S∞(λᵥ)]` with an internal stretch `λᵥ`. Its free energy is the gap of the curve's energy above its tangent at `λᵥ`, `γ[W∞(λ) − W∞(λᵥ) − S∞(λᵥ)(λ − λᵥ)]`: never negative for a convex curve, and its dissipation `(λ − λᵥ)h/τ` never negative for a rising one (derived here). The ledger finds `λᵥ` by bisection. The first build used R14d 9.3's linearised `h²/(2γk)` with `k` the curve's linear-region tangent: on the tendon bar one step booked −5.6 % of the whole curve's loss (−1.95 × 10⁻⁵ J), because the curve is exponential everywhere (De Groote's, `muscle::curves::tendon_force`), with no linear region. With the exact form the lowest step is +2.2 × 10⁻⁹ J.

## 4. Validation: R14c's nine tests and R14d's ten

### 4.1 R14c's tests

| # | Test | Criterion | Measured | Verdict |
|---|---|---|---|---|
| 1 | One brick in sinusoidal shear at 1, 13.4, 50, 300 Hz (200 steps a period, 12 periods); relaxation after a step | G′ and tan δ within 2 % of the table; G(t) within 2 % | G′ 1649.9 / 2804.0 / 3639.2 / 5292.9 Pa against 1649.7 / 2803.6 / 3638.9 / 5292.7; tan δ 0.3382 / 0.3425 / 0.3077 / 0.3159, equal to the series' to 4 digits, also from the loop's lost work; G(t) 3593.8 / 2654.5 / 1674.4 / 1058.9 / 581.1 / 486.6 Pa at 2 ms … 100 s, equal to the series' | **pass** |
| 2 | Rigid motion; the ledger books the Prony dissipation and closes | zero for rigid motion; closes to the Newton tolerance | rigid rotation of the block by 2 rad: Prony line 4 × 10⁻¹⁷ J, stored −5 × 10⁻¹⁹ J; ringing block (trapezoidal): residual 1.5 × 10⁻¹⁰ J = −(unbalanced work); every step's Prony line ≥ 6 × 10⁻⁷ J | **pass** (see note a) |
| 3 | Block wobble (32 mm, 8 mm bricks), Bossak 0.5 and 0.8 at 2.5, 5, 10 ms | ζ = tan δ(f_mode)/2 within 0.02; independent of Δt within 0.02 | f_mode 9.05–9.56 Hz (R14c predicted about 9.1); ζ 0.160–0.167 against the law's 0.168–0.169; spread 0.007 (ρ∞ 0.5) and 0.009 (0.8) | **pass** |
| 4 | Myoton laboratory | f 14.8 ± 0.9 Hz, D 1.06 ± 0.12, S 225 ± 28 N/m | F 21.5 Hz, D 1.97 (1.42–1.47 between later maxima), S 479 N/m; preload indentation 7.85 mm | **fail** on all three (section 4.3) |
| 5 | Simulated SWE along the fibres (plane shear wave, the law's recursion, λ/60 cells; section 4.4) | group speed √(5230/1060) = 2.221 m/s ± 5 %; nearly non-dispersive 100–800 Hz | burst-envelope speed 2.304 m/s (+3.7 %); phase speed 2.315 m/s (+4.2 %); dω/dk 2.535 m/s (+14 %); phase speed 800/100 Hz = 1.239 against Gennisson's own along-fibre Voigt fit 1.104 | **pass** on the arrival speed (the scanner's kind of measure); **fail** on dispersion: the law is more dispersive along the fibres than measured, as R14c warned |
| 6 | Simulated MRE 25–62.5 Hz | α within 0.03 of the input 0.20 and of Klatt's 0.253 | springpot α from the phase of G* 0.193, from the slope of \|G*\| 0.165 | against the input: **pass** by the phase, **fail** by the slope (the one-term-a-decade ripple: tan δ 0.306–0.318 there); against Klatt 2010: **fail** (the composite α = 0.20 is below the thigh's 0.253 by design, R14c 3.2) |
| 7 | Indentation 1 mm in 2 ms by a 4 mm punch on a 16 mm block, held 100 s (quasi-static) | G_S/G_L within Palevski's 7–14 | force 2 ms / 20 s = 7.66; 2 ms / 100 s = 9.36; the series' G(2 ms)/G(20 s) = 6.18 | **pass** |
| 8 | Arm tap on the forearm | 13.4 ± 2.2 Hz, 0.2–0.38 kept per period (`pain2002`) | **not run** on the arm (no forearm tap driver exists; the fast curl's stop, section 5.2, is the nearest arm measurement). On the block (test 3), 9.0–9.6 Hz and 0.34–0.37 kept per period: frequency **below** the forearm's range, decay at its upper edge | not run; block analogue fails on frequency |
| 9 | Slow curl, I46 tolerances | angle, moment against the elastic μ | section 5.1: B against A, 0.21°, 0.16 N·m, 15.2 N, end surface medians to 6.1 mm | runs to the end, MET; **outside** I46's tolerances in angle, pull and shape (a change of material, not of path); torque within 2 % |

Notes.
- (a) In the ringing test the block is set moving by a 10 ms sideways pulse of 10 g on its own weight. The ledger has no line for a weight switched off: the pulse's work lands in the numerical line (−2.5 × 10⁻³ J against 1.26 × 10⁻² J of Prony dissipation). The books still close to the unbalanced force's work. It is the test's excitation, not the law; the Voigt tests of P9 released the block from a held shape instead, which with this law would ring about a slowly creeping centre.
- Test 3's frequency, 9.5 Hz, is what R14c predicted from √(2.8/5.23): the matrix law makes the elastic block's 12.5 Hz wobble 25 % slower.

### 4.2 R14d's tests

| # | Test | Criterion | Measured | Verdict |
|---|---|---|---|---|
| T1 | One tendon brick, fibre strain 2 % ± 0.25 %, 0.1–30 Hz, Δt = T/40 | tan δ 0.042–0.058 by the phase and by the loss per cycle | phase 0.0436 / 0.0459 / 0.0441 / 0.0467 / 0.0438; loss per cycle 0.0434 / 0.0457 / 0.0439 / 0.0465 / 0.0436 at 0.1 / 1 / 3 / 13.4 / 30 Hz | **pass** |
| T2 | The same at T/20, T/40, T/80 | spread < 0.003 | 0.0004 at every frequency | **pass** |
| T3 | Ramp 0 → F₀/3 → 0 in 0.25 + 0.25 s | hysteresis 5–9 % | 8.77 % (to 2.68 % strain) | **pass**, near the top: the exponential curve's toe makes a ramp lose more than a sinusoid's (π/2) tan δ = 7.1 % |
| T4 | Ramp to 4 % in 0.4 s, hold | R14d's 4.5 / 9.1 / 10.2 % at 1 / 10 / 100 s for its set; with slow branches 40–55 % by 1800 s | R14d's set on a linear curve: 5.56 / 9.16 / 10.24 % (the closed form gives the same to 0.001 %; R14d's 4.5 / 9.1 / 10.2 % are the closed form's values at 1, 10 and 100 s counted from the ramp's start, 0.6 / 9.6 / 99.6 s into the hold: 4.46 / 9.11 / 10.24 %, so the implementation reproduces R14d's arithmetic); on the tendon curve 6.5 / 10.1 / 11.2 %. As built: 6.7 / 11.0 / 12.6 %. Slow set: 6.7 / 12.1 / 31.1 / 46.6 / 48.1 % at 1 / 10 / 100 / 900 / 1800 s | **pass** for the slow set; stage 1's numbers differ from R14d's by the refit and by the curve's toe (R14d's are a linear estimate, not a band) |
| T5 | E′(13.4 Hz)/E′(1 Hz) | 1.077 ± 0.01 | 1.0782 | **pass** |
| T6 | Rigid rotation of a stretched tendon brick, 2 rad in 4 steps | < 10⁻¹² J | stored energy unchanged against a hold of the same steps to 10⁻¹² of it; no net force | **pass** |
| T7 | Ledger: tendon line ≥ 0 every step; closes | as stated | tendon bar (4 × 4 × 40 mm, 1 % and back in 0.2 s, Bossak 0.5): branches 3.42 × 10⁻⁴ J, 2.1 % of the carriage's work; lowest step +2.2 × 10⁻⁹ J; residual −3.4 × 10⁻¹³ J | **pass** (after the exact free energy, section 3.3; the first build failed) |
| T8 | All toggles off: bit-exact | 28/28 | 28/28 identical (section 7) | **pass** |
| T9 | Arm fast curl: tendon dissipation (expect 0.05–0.2 J), the stop's swing | a measurement | section 5.2 | measured |
| T10 | Finite differences | force and stiffness to 10⁻⁶ | unit test (with the matrix laws) | **pass** |

### 4.3 The Myoton laboratory (test 4): a failure, and why

`tests/tissue_prony_myoton.rs`: a 12 mm cube of 0.75 mm bricks (4,096), 3.75 mm of fat (the matrix law scaled so that G′(90 Hz) = 1.61 kPa, `debernard2013`'s in vivo thigh fat; derived) over 8.25 mm of relaxed muscle (the matrix law, no fibres), bound at its base (bone). An 18 g probe (`vain2015`'s Myoton-3 mass, R14c 4.1), a 3 mm square bonded to the top centre, moved by its own equation of motion: the preload ramped to 0.18 N over 0.3 s and held, then 0.42 N more for 15 ms at 0.8 s; tissue inertia with Bossak 0.5, 2 ms steps then 0.5 ms from the tap; 6,994 s.

| | Model | Mooney 2013 (21 men) |
|---|---|---|
| preloaded indentation | 7.85 mm | not reported |
| F | 21.5 Hz | 14.8 ± 0.9 Hz |
| D = ln(a₁/a₂), successive acceleration maxima | 1.97 (first to second); 1.47 and 1.42 for the later pairs | 1.06 ± 0.12 |
| S = m a_max/Δl | 479 N/m | 225 ± 28 N/m |

All three fail. The model is not the arm's layered composite, and the failure says more about the model than about the law:
- **No skin.** R14c 4.2 judges skin pre-tension (28–92 kPa, `flynn2011b`) the main source of the probe's stiffness; there is no membrane with pre-stress to give it.
- **Too thin and too soft at once.** The relaxed preload (G∞ 448 Pa in muscle) presses the probe 7.85 mm into a 12 mm layer, two-thirds of its depth: the bound base then stiffens the contact (F and S too high), and the tissue under the probe is far into its nonlinear range. The biceps at Mooney's site is about 30 mm deep over the humerus.
- **The tap is a third of a period** at 21.5 Hz, so the first maximum is still forced; the later maxima give D ≈ 1.45, still 0.4 above Mooney's. The law's tan δ at 21.5 Hz is 0.326 (ζ 0.163 alone, D ≈ 1.04 for a light linear contact with radiation 0.017 added, R14c 4.2). The extra loss here is the nonlinear, deeply indented contact's (judgement, not separated).
- What would make the test meaningful: a skin layer with pre-tension, a 30 mm muscle over bone, a domain several probe diameters wide with non-reflecting sides. Not built in this round.

### 4.4 How tests 5 and 6 were simulated

A 3-D strip of the arm's bricks would carry a plate wave: its free faces make the wave dispersive by geometry, which is what Brum et al. (`brum2014`, abstract) say confounds tendon elastography. Both methods invert their data as a plane shear wave, so the test uses one: a line of tissue `ρ ü = ∂τ/∂x` with the law's small-strain shear stress and the same recursion (checked against the 3-D brick in test 1), cells of λ/60, explicit central differences. The simulated phase speed and attenuation agree with the law's analytic plane-wave values to 0.04 % and 0.3 % at every frequency from 25 to 800 Hz. The group speed was measured two ways: the arrival of a 300 Hz tone burst's envelope over 10 mm (what a shear-wave scanner's time of flight sees), 2.304 m/s, and dω/dk, 2.535 m/s; they differ because the strongly attenuated burst loses its high-frequency side on the way.

## 5. The arm

### 5.1 The slow 2 kg curl (R14c test 9)

All three runs: 8 mm cubes, 5 ms steps, `gravity,dynamics=bossak:0.5`, the ledger on. A is the comparison the task names; B puts the Prony matrix in place of Voigt; C adds the tendon branches and keeps P9's Voigt on the tendon matrix only (`damping=tendon`). Recordings compared frame by frame with `compare_two_recordings` (35 frames, 50 ms apart).

| | A: `damping=voigt:20,voigt-rate=backward` | B: `matrix=prony` | C: `matrix=prony,tendon=prony,damping=tendon,voigt-rate=backward` |
|---|---|---|---|
| Newton iterations (curl) | 4,507 (8.9 a solve, 377 solves) | **3,434** (7.6 a solve, 376) | 3,683 (8.5 a solve, 367) |
| wall time, 340 steps (load 110–200) | 8,557 s | 7,282 s | 7,375 s |
| first balance (setup) | 139 s (lower load) | 740 s | 778 s |
| elbow: largest stray after the move starts; at the end | 1.81°; 0.14° from 110° | 1.69°; 0.19° | **1.43°; 0.08°** |
| active fibres' work | 14.76 J | 13.87 J | 14.01 J |
| contact-pressure updates, stored energy changed in place | 3.04 J | 0.30 J | 0.20 J |
| deepest overlap between paired muscles; any two surfaces | 0.57 mm; 3.73 mm | 0.39 mm; 4.92 mm | 0.40 mm; 4.91 mm |
| ledger: viscous; Prony forces' work | 0.069 J; — | 0; 0.724 J | 0.011 J; 0.881 J |
| biceps long head thickness at 0 s / 1.5 s | 31.4 / 44.5 mm | 32.7 / 45.9 mm | 32.7 / 46.4 mm |
| MET (peak 110.2°, end within 0.2°) | met | met | met |

**Against I46's tolerances** (0.13°, 6 N, surface medians 1.5 mm; R14j section 1), B against A:
- angle 0.21° (largest, at 1.10 s), joint force 0.16 N·m, pull 15.2 N, activations 0.057;
- surfaces up to 17.0 mm; at the end, medians 0.36–6.06 mm by body (brachioradialis 6.06, pronator teres 1.28, ECRL 1.29, triceps long 1.28; the rest below 1.25 mm).
- **So `matrix=prony` changes the curl by more than I46's tolerances** in angle, pull and surface (median of brachioradialis): it is a change of material, not of solver path, and I46's tolerances are for the latter. R14c expected "surface shape and contact pressure, not torque": the joint force moves by 0.16 N·m of 7 N·m (2 %), the shapes by millimetres.
- The surfaces differ by 13 mm already at the start: the setup is a balance without a step, so the matrix is fully relaxed there (448 Pa against 5,230 Pa), and the bodies settle under their weight into a different start shape (the biceps long head 1.3 mm thicker).

C against B (the tendon branches): angle 0.41°, joint force 1.05 N·m, pull 22.2 N; at the end, surface medians 0.04–0.65 mm. The tendons are dynamically 14–23 % stiffer at 1–13 Hz (section 3.3), and the controller tracks better with them (stray 1.43° against 1.69°). C against A: angle 0.55°, joint force 1.20 N·m, pull 26.4 N.

**The ledger on the arm: a failure.** The Prony lines do not close usefully. The books close (residual 1.8–3.5 × 10⁻⁴ J = the unbalanced force's work), but the matrix branches' stored-energy estimate `Σ tr(C Q C Q)/(4g)` grows to 3,300–4,300 J during the move, and the Prony "dissipation" line goes to −3,735 J, with single steps of −175 J. The term's forces' work is sensible (0.72 J in B, 0.88 J in C): equilibrium storage plus dissipation. The estimate is exact only for small strain; on the arm it is dominated, by judgement, by the nearly inverted boundary bricks (volume ratio down to 0.008 at 110°), where the history `Q`, accumulated in the reference frame from `Ŝ ∝ J^{−2/3} C⁻¹`, is pushed forward by a very different `C`. On the blocks (strains of a few per cent) the same line is positive in every step and closes (section 4). A finite-strain free energy for the matrix branches (a multiplicative split, Reese & Govindjee 1998, with its own variational update) is the fix; it is not built. The same history enters the branches' stress, so in those bricks the Prony stress is also of uncertain accuracy at finite strain **(judgement)**; the runs converge, with fewer iterations than A.

### 5.2 The fast curl's stop (P5's curl: 1 kg, 20° → 110° in 0.3 s after 0.1 s, held 0.3 s; R14d T9)

Each dynamic run is compared, frame by frame, with a quasi-static run (weight, no inertia) of the **same material laws**, so the difference is the tissue's own motion. The recordings have 50 ms frames (P9's had 10 ms), so a peak between frames can be missed. A first Voigt run, started at the same time, was stopped to give the others the machine and run again later; the quasi-static Prony run was added when it was clear that the elastic reference starts from a different (unrelaxed) shape.

| Largest surface difference from the quasi-static tissue of the same laws | During the move (to 0.35 s) | **The stop (0.40–0.50 s)** | After (0.55–0.70 s) | Whole run: angle / joint force / pull |
|---|---|---|---|---|
| P9 (older model, 10 ms frames): Voigt 25 Pa·s, backward rate | 10.6 mm | 9.5 mm | 8.2 mm | 0.43° / 1.04 N·m / 30.6 N |
| A: Voigt 20 Pa·s, backward rate | 8.7 mm | **10.5 mm** (0.45 s) | 8.9 mm | 0.44° / 0.87 N·m / 31.1 N |
| C: `matrix=prony,tendon=prony,damping=tendon` | 5.6 mm | **7.7 mm** (0.45 s) | 8.2 mm | 0.72° / 0.87 N·m / 24.6 N |

| | Newton iterations a solve | wall time (load 7–15, 8 threads) | ledger: viscous; Prony forces' work | contact updates | tissue's largest kinetic energy |
|---|---|---|---|---|---|
| quasi-static, elastic | 34.7 | 10,511 s (load 30–200) | — | 2.44 J in place | — |
| quasi-static, Prony and tendon | 23.4 | 2,627 s | — | — | — |
| A: Voigt 20 | 21.0 | 2,918 s | 0.358 J; — | 1.27 J | 0.057 J |
| C: Prony and tendon | 20.2 | 10,415 s (load 30–200) | 0.085 J (tendon matrix); 1.74 J | 1.16 J | 0.054 J |

- **The stop's swing is 27 % smaller with the Prony matrix** (7.7 against 10.5 mm), and the swing during the move 36 % smaller. After the stop the two are alike (8.2 against 8.9 mm, in the rebound).
- At the end (0.7 s), C against its reference: surface medians 0.16–2.3 mm by body, the largest 8.2 mm (biceps long head); A against its reference: medians 0.27–4.8 mm, the largest 8.9 mm.
- **R14d T9, the tendon dissipation:** not separable from the matrix's in the ledger's one Prony line, and that line's stored energy fails on the arm (section 5.1). Measured instead: the term's forces did 1.74 J of work (matrix and tendon, storage and loss). R14d expected 0.05–0.2 J of tendon loss.
- Both dynamic runs miss the claim, as every fast curl has (P5: the controller cannot follow the plan): the elbow peaks at 119.9° (C) and 120.6° (the elastic reference) and is still rebounding at the end.

## 6. Cost and accuracy per toggle (the curl's setup and 12 steps)

`solver_cost.rs`, every run with `gravity,dynamics=bossak:0.5` ("gb", P9's comparison base), 8 mm cubes, 4 threads, two runs at a time on a machine at load 30–200: the wall times are indicative only, the iteration counts are the figures to use. "Surface" is the largest / the largest per-body median distance of the surface vertices from gb's at step 12 (`compare_two_states` on the `-surface` dumps).

| Toggles (beside gb) | First balance: iterations | Turn to 20°: iterations | 12 steps: iterations, s a step | Step 12: angle, moment | Δ from gb: angle, moment | Surface at step 12 |
|---|---|---|---|---|---|---|
| none (gb) | 134 | 341 | 176, 31.3 | 19.374138°, 3.878218 N·m | — | — |
| `damping=voigt:20,voigt-rate=backward` | 134 | 395 | 151, 35.3 | 19.374154°, 3.876969 | +0.00002°, −0.0012 N·m | 0.17 / 0.04 mm |
| `matrix=prony` | 289 | 219 | 212, 57.6 | 19.372988°, 3.919938 | −0.0012°, +0.042 | 13.0 / 1.28 mm |
| `matrix-anisotropic` | 178 | 542 | 179, 41.1 | 19.374008°, 3.896691 | −0.0001°, +0.018 | 2.2 / 0.39 mm |
| `tendon=prony` | 134 | 337 | 163, 29.7 | 19.381087°, 3.922689 | +0.0069°, +0.044 | 0.35 / 0.15 mm |
| `tendon-slow` | 168 | 328 | 188, 33.9 | 19.368103°, 3.971374 | −0.0060°, +0.093 | 1.6 / 0.52 mm |
| `matrix=prony,tendon=prony,damping=tendon,voigt-rate=backward` | 289 | 250 | 151, 19.1 | 19.380961°, 3.967044 | +0.0068°, +0.089 | 13.0 / 1.30 mm |
| the same with `matrix-anisotropic` | 561 | 449 | 183, 15.4 | 19.383621°, 3.960483 | +0.0095°, +0.082 | 15.9 mm largest |

- **The first balance** with `matrix=prony` takes 2.2 times the iterations, nearly all with the positive stiffness (287 of 289 exact factorisations fail): it is fully relaxed (448 Pa against a bulk modulus still 1,000 × 5,230 Pa, a ratio of 11,700). With `matrix-anisotropic` too it takes 561.
- **Through the steps** the Prony matrix costs about the same as elastic: 212 iterations against 176 alone, 151 with the tendon branches, and the whole curl took fewer iterations than with Voigt (section 5.1). Its term costs a neo-Hookean evaluation per Gauss point with the stiffness, plus 7 tensors of history once a step.
- `tendon=prony` costs nothing measurable (its stiffness is the fibre curve's, scaled).
- `matrix-anisotropic`'s finite-difference stiffness makes each evaluation dearer, and the turn to 20° took 542 iterations against 341.
- `tendon-slow` changes the first balance too: the tendon's long-time curve is 0.58 of the 1-D curve, and a balance without a step is the long-time state.
- **Shapes.** Every matrix toggle moves the start shape (the relaxed first balance); at step 12 the surfaces lie 13 mm from gb's at most, 1.3 mm in the median.

## 7. Checks

- **Bit-exact off.** `solver_cost.rs`'s curl setup and 12 steps with `SOLVER_DUMP`, every toggle off, built from `git archive feature/accurate-arm-baseline` (`0438c6de`) and from this branch (`fb7774aa`): 28 of 28 phase files identical (`cmp`); step 12 at 19.372093°, 3.905026 N·m in both. Later commits change only code that runs when a law is given. The changed `damping=voigt` default is reached only when `damping=voigt` is named.
- **Workspace tests** (`cargo test --workspace --no-fail-fast`): 964 passed, 7 failed, the seven that fail at the base (elbow strength at 15°, wrist strength, the 2 kg curl's stray, shoulder fibre lengths, `a_muscle_held_at_both_ends_pulls…`, the two chapter-table tests). The new tests pass: 3 unit tests in `prony_tests.rs`, 8 in `tests/tissue_prony.rs`, 2 in `biomech_arm::tissue_viscoelastic`, the parsing test of `tissue_damping`.
- `cargo clippy -p biomech -p biomech_arm --all-targets`, with and without `--features biomech/parallel`: clean. `rustfmt` on the new files: clean.
- `./book/build.sh` (the WASM build of `biomech` and the book): passes. `node tools/labcheck/labcheck.mjs`: 74 laboratories checked, 0 failed.

## 8. Recommendation and owner decisions

### 8.1 Which damping and matrix law should be the default (with weight and inertia)

**Recommended: `matrix=prony,tendon=prony,damping=tendon,voigt-rate=backward`** (run C), with `gravity,dynamics=bossak:0.5`.

Why, against the owner's rule to match the research:
- R14c shows that μ = 5.23 kPa is a shear-wave value near 300 Hz. An elastic μ at that value is about three times too stiff for the slow curl and twice too stiff for the wobble; a Voigt term on it is right in one band only (R14c 4.3: high-frequency Voigt fits predict a Myoton decrement of 0.14 against 1.06). The Prony matrix is the one law that matches the measured spectrum at every rate: the brick reproduces R14c's G′ and tan δ from 0.01 to 800 Hz and its relaxation, and the block rings with the damping the law predicts at any step and ρ∞.
- R14d shows that tendon damps along its fibres (tan δ about 0.045, flat). `tendon=prony` meets R14d's tests, costs nothing measurable, and the curl tracks better with it.
- P9's Voigt stays on the tendon matrix (R14d 9.4).
- It is no dearer: the slow curl took 3,683 iterations against Voigt's 4,507.
- At the fast curl's stop the bellies swing 7.7 mm past the quasi-static shape against Voigt's 10.5 mm, with slightly fewer iterations a solve (20.2 against 21.0).

What argues against, or must be settled first:
1. **The ledger's matrix stored energy fails at finite strain** (section 5.1). The forces are the law's, but the energy statement for the matrix cannot be made on the arm until a finite-strain free energy (or a better history measure) is built. If energy accounting is a condition for the default, this must come first.
2. **The setup becomes a fully relaxed balance** (448 Pa), which moves the start shape by up to 13 mm and doubles the first balance's iterations. Decide whether the start state should instead be a held posture of finite duration (for example the setup's balance taken as a step of a few seconds).
3. **The block wobble is 9.5 Hz**, below the forearm's 13.4 ± 2.2 Hz (`pain2002`, one man, with skin and fascia). R14c expected this (its section 6.1); the missing skin and fascia, and the along/across anisotropy, are the candidates. Test 5's dispersion failure says the along-fibre α may need to be lower than 0.20.
4. R14c's decision 1 is the owner's: accept that 5.23 kPa is the 300 Hz value. This recommendation assumes yes.

**If the owner keeps the elastic μ** (R14c's alternative), use `damping=voigt:20,voigt-rate=backward,tendon=prony` (A with the tendon branches).

**Not recommended as default yet:** `matrix-anisotropic` (the ratio is uncertain between 0.27 and 0.69 on Gennisson's own data, the finite-difference stiffness costs, and the turn to 20° took 1.6 times the iterations); `tendon-slow` (it makes the 1-D curve the response of the first minute and softens every quasi-static solve to 0.58 of it; only for long holds).

### 8.2 Owner decisions

1. The default law (8.1), and whether the matrix ledger must be fixed first.
2. The setup's state: fully relaxed (as built), or a held posture of a stated duration.
3. `matrix-anisotropic`'s ratio: 0.27 (brachialis moduli) or 0.69 (biceps group velocities), or wait for Deffieux 2009 / Chatelin 2015 (R14c's access list).
4. The aponeurosis analogue (R14d decision 2): built as recommended; keep?
5. `tendon-slow`'s anchoring of the 1-D curve (the first minute's response): accept, or anchor the curve as the long-time response and accept a 1.7-times stiffer tendon in the band?
6. A Myoton laboratory with skin pre-tension and a realistic depth (section 4.3), and a forearm tap driver (test 8): the next validation work.

## 9. Sources

Registry ids used: `eby2015`, `pain2002`, `geerligs2010`, `debernard2013`, `ker1981`, `flynn2011b`, `huang2009`, `johnson1994`, `woo1987` (as R14d gives them). Proposed by R14c and R14d and used unchanged: `gennisson2010`, `mooney2013`, `klatt2009ismrm`, `klatt2010`, `palevski2006`, `vain2015`, `myotonpro-manual`, `puso-weiss-1998`.

New in this round (for the registry):

| Proposed id | Citation | Read depth | Used for |
|---|---|---|---|
| `simo1987` | Simo JC (1987). On a fully three-dimensional finite-strain viscoelastic damage model: formulation and computational aspects. Computer Methods in Applied Mechanics and Engineering 60(2):153–173. 10.1016/0045-7825(87)90107-1 | record (R13b) | the internal-variable form of the matrix law |
| `taylor-pister-goudreau-1970` | Taylor RL, Pister KS, Goudreau GL (1970). Thermomechanical analysis of viscoelastic solids. International Journal for Numerical Methods in Engineering 2(1):45–59. 10.1002/nme.1620020106 | record (not read) | the recursion exact for a stress linear over the step |
