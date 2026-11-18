# R14j: the numerical settings that have no physical meaning — ρ∞, the contact treatment in time, and the time step

Research round R14, topic j, 2026-11-17, base commit `5f0b1479`. It builds on P5 (`p5-tissue-dynamics.md`), P9 (`p9-tissue-damping.md`), R13b (`r13b-tissue-damping-energy.md`), P7 (`p7-semismooth-contact.md`), P10 (`p10-shared-interfaces.md`) and R13c (`r13c-tissue-interfaces.md`, section 4.2 and 7 for which interfaces stay true contact). Nothing in code, book, plan, issues, ledger or registry was changed and no cargo was run.

**Labels.** As in R10a and R13b:
- **full**: the methods and the parts the statements come from were read.
- **partial**: named sections were read.
- **abstract**: only the abstract or a search record was read; its claims are leads.
- **record**: bibliographic record only. **not read**: known from citing literature or general knowledge; to be checked before it is relied on.

"**Computed here**" marks this round's arithmetic. It was done with a small script (`scratchpad/r14/r14j/spec.py`, `damped.py`, `rates.py`, not committed) that builds the 3 × 3 amplification matrix of the Newmark family (Newmark, Bossak, HHT, generalised-α) for a single damped mode and reads the principal root. The script reproduces P5's and P9's block measurements (section 2.2), so it is checked against this model. **(judgement)** marks a reading no source states.

**Failures to report.**
- HAL's bot protection refused Erlicher, Bonaventura & Bursi 2002, Doyen, Ern & Piperno 2011, Krenk 2006 and Laursen & Chawla 1997. Their claims here come from abstracts and from Acary 2014, which reviews them; they are marked so.
- Chung & Hulbert 1993, Wood, Bossak & Zienkiewicz 1980, Hilber, Hughes & Taylor 1977 and Hilber & Hughes 1978 were not read. Their parameter formulas are the standard ones; the script checks the property they are chosen for (spectral radius → ρ∞ at infinite frequency, second order), so nothing here rests on the papers' text.
- IPC's barrier-stiffness algorithm is in its supplement, which was not read.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| §2.3 check, undamped 10.4 Hz block at 5 ms, Bossak 0.5 / 0.8 | 0.985 / 0.997 | 0.986 / 0.996 | `tools/research/r14/r14j_integrator_spectrum.py` |

## 1. Summary

**ρ∞ (how much the integrator damps what it cannot resolve).**
1. With P9's Voigt damping on, **ρ∞ barely changes the decay of the resolved wobble.** At 13 Hz and 5 ms, Bossak keeps 0.302 / 0.299 / 0.298 of the amplitude per period at ρ∞ = 0.5 / 0.8 / 0.9, against 0.286 for the exact damped oscillator (computed here; P9 measured 0.302 at ρ∞ = 0.5). The error in the decay *rate* is −6.9 / −5.0 / −4.4 % and in the period +2.7 / +1.6 / +1.4 %. The step size, not ρ∞, sets these errors.
2. **P9's "9 % extra damping" is a bookkeeping split, not over-damping.** The ledger books 9 % of the loss as numerical, but the total decay is 4–7 % *less* than the exact one, because the discretised viscous force itself under-dissipates at 15 steps a period. The sum is what the wobble shows, and the sum is close (computed here).
3. **Physical damping already handles the unresolved shear modes.** The Voigt law's ζ = ηω/(2μ) reaches 1 at 67 Hz, so every shear mode above that is overdamped by the material (computed here). What stays undamped are the **bulk (volume) modes** of the nearly incompressible penalty (440 Hz for a 40 mm block, about 4.4 kHz at cell scale; ζ 0.009–0.09 from the shear viscosity), **tendon** (about 65 kHz at cell scale) and **contact kicks**. Those are exactly the modes ρ∞ is for. At 5 ms they all have ωΔt from 14 to 2000, where the per-step damping is ρ∞ (to within 1–2 %).
4. **Criterion and value.** Choose the largest ρ∞ that (i) removes a kick's energy to 1 % within the hold's natural time, and (ii) leaves the physical outputs unchanged when ρ∞ changes further. ρ∞ = 0.8 takes 10.3 steps (52 ms at 5 ms) to remove 99 % of a kick's energy; 0.5 takes 3.3, 0.9 takes 22 (computed here). **Recommendation: ρ∞ = 0.8 for the arm once contact is lagged (section 3), with 0.5 kept as the fallback while the in-solve contact updates remain.** The insensitivity test in section 5 decides it.
5. **Bossak is the right member of the family for us (judgement).** Chung & Hulbert's generalised-α with α_f ≠ 0 is slightly more accurate (13 Hz, 5 ms, ρ∞ 0.8: period +1.2 % against +1.6 %) and can be written as one minimisation (section 2.4, contrary to P5's note), but it reaches its high-frequency damping only slowly (spectral radius 0.93 at ωΔt = 10, against Bossak's 0.82), which is the wrong way round for bulk modes at ωΔt 14–140.
6. **Start each run with a consistent acceleration** (`M a₀ = f − ∇E(x₀)`, a diagonal solve with the lumped mass). P9's 2.2 × 10⁻⁶ J first-step error and P5's "half a step late" come from starting the Newmark family at a₀ = 0 out of balance.

**True contact (skin against outside objects, bursae, the joint cavity).**
7. **(a) Contact frozen within each step** (pressures and planes fixed while the step is solved, updated once after it, the energy change booked): exact fit to one minimisation per step, no extra cost, closes the ledger, but the update can add energy (P9: 1.74 J, 13 % of the fibres' work, mostly from muscle–muscle pairs that R13c turns into permanent interfaces) and penetration is corrected over several steps.
8. **(b) IPC barrier:** a fixed smooth potential, so it never adds energy by itself; no crossing at any iterate; one solve per step. It leaves a gap of up to d̂, needs collision checks in every line search, and its stiffness κ and friction bases are adapted during the solve, which are state changes that must also be frozen per step and booked.
9. **(c) Semismooth Newton (P7):** exact contact at convergence, 2.0× the iterations and 2.9× the wall time on the curl; the potential changes at every iteration, and on its own it did not stop the trapezoidal rule's energy gain. Acary 2014 (partial) states the general result: no scheme meets the contact at both position and velocity level and conserves energy.
10. **Recommendation:** IPC for skin against outside objects (accepted) and for any pair that opens and recloses with impact; lagged augmented Lagrangian (a) for the bursae and the joint cavity, whose walls stay in contact almost always; semismooth Newton kept as the quasi-static reference for exact contact, not used in dynamics. Bossak absorbs what each update leaves.

**Time step.**
11. For the tissue wobble the errors are second order in the period and first order in the decay with P9's backward-difference viscous rate. Fifteen steps a period (5 ms at 13 Hz) gives about 1.5 % period and 5 % decay-rate error; thirty steps (2.5 ms) 0.4 % and 1.5 %. Activated muscle rings faster (Wakeling 2002 report up to 50 Hz in full activation), but the Voigt law overdamps it there.
12. **For the fast curl the joint motion, not the tissue, decides the step.** P5 found 0.85° between 5 and 2.5 ms with or without tissue inertia (the skeleton and controller), 30 times the tissue's own effect. Recommendation: the slow curl stays at 5 ms; the fast curl at **2.5 ms provisionally**, settled by a three-step study (5, 2.5, 1.25 ms) that measures the observed order and the step needed for I46's tolerances.

## 2. ρ∞: what it does and how to choose it

### 2.1 What it is, in plain words

Every implicit integrator of the Newmark family turns one step into a multiplication of the state by a fixed matrix (for a linear mode). Its largest eigenvalue is the **spectral radius**: how much of a mode's amplitude survives one step. For a mode the step resolves well (many steps per period) a good integrator keeps almost all of it. For a mode much faster than the step (ωΔt → ∞), where the integrator cannot follow the motion anyway, it is better to destroy the mode than to let it ring. ρ∞ is the fraction kept per step in that limit: ρ∞ = 1 keeps everything (the trapezoidal rule), ρ∞ = 0 kills it in one step (backward Euler).

The **Bossak** method (Wood, Bossak & Zienkiewicz 1980, not read) shifts the inertia term to a weighted acceleration; **HHT** (Hilber, Hughes & Taylor 1977, not read) shifts the stiffness term to a weighted average of forces at the step's two ends, and can only reach ρ∞ ≥ 0.5; **generalised-α** (Chung & Hulbert 1993, not read) shifts both, and for a given ρ∞ minimises the damping of the low, resolved modes. All three are second order and unconditionally stable for linear problems when their parameters are tied to ρ∞:

| | α_m | α_f | γ | β |
|---|---|---|---|---|
| Bossak (built, P5) | (ρ∞ − 1)/(ρ∞ + 1) | 0 | ½ − α_m | ¼(1 − α_m)² |
| HHT | 0 | (1 − ρ∞)/(1 + ρ∞) | ½ + α_f | ¼(1 + α_f)² |
| Generalised-α | (2ρ∞ − 1)/(ρ∞ + 1) | ρ∞/(ρ∞ + 1) | ½ − α_m + α_f | ¼(1 − α_m + α_f)² |

Checked by computation here: at ωΔt = 10⁷ the Bossak eigenvalues are {0, −ρ∞, −ρ∞} and generalised-α's {−ρ∞, −ρ∞, −ρ∞}.

### 2.2 The criteria in the literature, and what applies here

Hilber & Hughes 1978 (not read; the list is the standard one from citing literature) list the properties a structural integrator should have: unconditional stability, second-order accuracy, controllable high-frequency dissipation, as little low-frequency dissipation as possible, no overshoot, and one implicit solve per step. Chung & Hulbert 1993 (abstract via search records) made the trade between the third and fourth optimal.

For nonlinear problems:
- Erlicher, Bonaventura & Bursi 2002 (abstract via search records): generalised-α keeps second order in the nonlinear regime whatever quadrature is used for the internal forces, and its stability needs an energy-based argument because linear G-stability does not carry over. Their stability conditions were not read.
- Kuhl & Crisfield 1999 (record): methods stable in linear dynamics can be unstable in high-energy nonlinear states; energy-momentum and energy-decaying schemes (Simo & Tarnow 1992; Gonzalez 2000; Armero & Romero 2001; all record or not read) give energy statements by construction, at the price of discrete gradients of every energy term. R13b section 7.1's AVF step is such a scheme that stays a minimisation; it is the verification reference, not the working integrator.
- Krenk & Høgsberg 2005 and Krenk 2006 (abstracts): high-frequency damping through a first-order filter on the equations, which contains the α-methods as special cases and gives an explicit energy balance with a "filter" energy term. Acary 2014 (partial) uses it to extend the energy statements to contact.

What applies to our tissue, nearly incompressible with contact (judgement, from the sources and P5/P9):
- **The low-frequency criterion has to be stated against physical damping, not against zero.** The literature's criterion ("as little numerical damping as possible in the resolved band") was written for undamped or lightly damped structures. With ζ ≈ 0.2 in the wobble band, the integrator's contribution should be judged by the error in the total decay and period of a damped mode, computed below.
- **The high-frequency criterion has to be stated against the modes that are physically undamped.** For the tissue these are the bulk modes, which exist only because κ = 1000 μ is a penalty (R13b section 6.2), tendon modes, and contact kicks.
- **Nonlinearity and contact break the linear guarantees.** P5's trapezoidal failure and P7's semismooth run are the evidence on the arm. A dissipative ρ∞ < 1 is the usual safeguard, and the contact's own energy must be dealt with separately (section 3).

### 2.3 The resolved band: numerical against physical damping (computed here)

One mode with P9's Voigt law (η = 25 Pa·s, μ = 5.23 kPa, so ζ = ω·2.39 ms; ζ 0.195 at 13 Hz, 0.30 at 20 Hz, 0.45 at 30 Hz). "n" is P9's Newmark strain rate (second order, the block's default), "b" the backward-difference rate (`voigt-rate=backward`, recommended by P9 for the arm). Errors are of the numerical damped period and the amplitude decay rate σ, against the exact damped oscillator.

**Check against P9's block** (Bossak 0.5, 13 Hz): computed kept per period 0.292 / 0.302 / 0.315 at 2.5 / 5 / 10 ms with the Newmark rate, against P9's measured 0.291 / 0.302 / 0.313; with the backward rate 0.289 / 0.307 / 0.350 against 0.288 / 0.307 / 0.351. Without damping (P5's 10.4 Hz block at 5 ms) the computed kept per period is 0.985 (ρ∞ 0.5) and 0.997 (0.8), against P5's 0.982 and 0.998. One mode describes the block's measurements to within 0.003.

| 13 Hz, ζ 0.195 | Bossak 0.5 n | Bossak 0.8 n | Bossak 0.9 n | Gen.-α 0.8 n | Bossak 0.5 b | Bossak 0.8 b | Trapezoidal n |
|---|---|---|---|---|---|---|---|
| 2.5 ms (31 steps a period): period / decay rate | +0.7 / −2.1 % | +0.4 / −1.4 % | +0.3 / −1.2 % | +0.3 / −1.0 % | −1.4 / +0.7 % | −1.6 / +1.6 % | +0.3 / −1.0 % |
| 5 ms (15 steps) | +2.7 / −6.9 % | +1.6 / −5.0 % | +1.4 / −4.4 % | +1.2 / −4.0 % | −1.3 / −4.3 % | −2.5 / −1.9 % | +1.2 / −3.8 % |
| 10 ms (8 steps) | +10.3 / −16.2 % | +6.4 / −15.7 % | +5.5 / −14.8 % | +4.9 / −14.4 % | +3.5 / −18.9 % | −1.0 / −20.3 % | +4.6 / −13.8 % |

| 20 Hz, ζ 0.30 (a moderately active belly, judgement) | Bossak 0.5 n | Bossak 0.8 n | Bossak 0.5 b | Bossak 0.8 b |
|---|---|---|---|---|
| 2.5 ms | +1.2 / −4.7 % | +0.7 / −3.0 % | −3.7 / +1.9 % | −4.3 / +4.4 % |
| 5 ms | +5.5 / −14.6 % | +3.1 / −10.7 % | −4.0 / −10.9 % | −7.3 / −5.7 % |

| 30 Hz, ζ 0.45 | Bossak 0.5 n | Bossak 0.8 n | Bossak 0.5 b | Bossak 0.8 b |
|---|---|---|---|---|
| 2.5 ms | +1.1 / −9.2 % | +0.5 / −5.6 % | −11.3 / +5.3 % | −12.3 / +12.8 % |
| 5 ms | +8.6 / −26.7 % | +3.6 / −19.8 % | −10.9 / −26.9 % | −19.2 / −24.7 % |

Reading (judgement):
- **The decay error is negative**: the discrete wobble dies slightly *slower* than the real one. The discretised viscous force loses dissipation at finite ωΔt faster than ρ∞ adds it. So "numerical dissipation 9 % of the viscous" (P9 section 4) is not 9 % too much damping: it is the ledger's split of a total that is 4–7 % too little.
- **ρ∞ matters for the period more than for the decay.** From 0.5 to 0.8 the period error at 13 Hz and 5 ms falls from 2.7 to 1.6 %; above 0.8 the gain is small (1.4 % at 0.9, 1.2 % for the trapezoidal rule).
- **The backward-difference rate** (first order) shortens the period instead of lengthening it, and its decay error changes sign between 2.5 and 5 ms; above 20 Hz it is worse than the Newmark rate. P9 chose it for robustness on the arm (its Newmark rate amplified contact jitter). A filtered second-order rate (P9 section 13.2) would recover the "n" columns.
- **Criterion adopted here (judgement):** in the band the wobble is compared with data (10–20 Hz), period error ≤ 2 % and decay-rate error ≤ 5 %. Bossak 0.8 meets it at 13 Hz with 2.5 ms, and nearly at 5 ms (−5.0 %); at 20 Hz it needs 2.5 ms. The measured data themselves spread far more (13.4 ± 2.2 Hz, `pain2002`; ζ 0.15–0.25, R13b), so this is a numerical criterion, not a validation limit.

### 2.4 The unresolved band: what ρ∞ must damp (computed here)

| Mode | Estimate | ωΔt at 5 ms | Physical ζ from the Voigt law |
|---|---|---|---|
| Shear wobble above 67 Hz | ζ = ηω/(2μ) ≥ 1 | ≥ 2.1 | overdamped: no numerical damping needed |
| Bulk, 40 mm block | c_p = √((κ + 4μ/3)/ρ) = 70 m/s; c_p/(4 × 40 mm) ≈ 440 Hz | 13.8 | 0.009 (shear viscosity on the deviatoric part of a compression) |
| Bulk, cell scale (8 mm) | c_p/(2h) ≈ 4.4 kHz | 138 | 0.09 |
| Tendon, cell scale | √(1.2 GPa / 1120 kg/m³) = 1035 m/s; ≈ 65 kHz | 2000 | tendon ground substance only (tan δ 0.045); fibres elastic |
| Contact kicks (in-solve or between-step updates) | an impulse each update | all | none |

The bulk modes are the reason ρ∞ < 1 is needed with near-incompressibility: they are penalty artefacts, nearly undamped by the material, and every contact kick excites them. Per-step amplitude factor at ωΔt = 3 / 10 / 30 / 100 (computed here): Bossak 0.5: 0.77 / 0.56 / 0.51 / 0.50; Bossak 0.8: 0.91 / 0.82 / 0.80 / 0.80; Bossak 0.9: 0.95 / 0.91 / 0.90 / 0.90; generalised-α 0.8: 0.99 / 0.93 / 0.87 / 0.83; trapezoidal: 1 throughout.

Steps for a kick's energy (∝ amplitude²) to fall to 1 %: n = ln 0.01 / (2 ln ρ∞) = 3.3 (ρ∞ 0.5), 10.3 (0.8), 21.9 (0.9), 44.9 (0.95). At 5 ms that is 17, 52, 110 and 225 ms.

**Generalised-α with α_f ≠ 0 is a minimisation** (derived here, one line). P5 section 4.2 set it aside as "not a minimisation of E at the step's end". In the force-averaged form, the step's balance `M a_{n+1−α_m} + (1 − α_f) ∇E(x_{n+1}) + α_f ∇E(x_n) = f_{n+1−α_f}` is the stationarity in x_{n+1} of
```text
Π(x) = ½ c (x − x̂)ᵀ M (x − x̂) + (1 − α_f) E(x) + α_f ∇E(x_n) · x − f_{n+1−α_f} · x,
```
with a symmetric Hessian `c M + (1 − α_f) ∇²E`. The start's forces ∇E(x_n) are the last balance's, which P9's ledger already keeps; contact and viscous forces at x_n go in the same way, so it needs a frozen contact state within the step (section 3). It was not recommended here because of the table above: its high-frequency damping arrives later than Bossak's, at the ωΔt where our undamped modes are. Its resolved-band advantage at ρ∞ 0.8 is 0.4 % in period and 1 % in decay at 13 Hz, 5 ms.

### 2.5 Recommended ρ∞, and what confirms it

**Value (judgement).** ρ∞ = **0.8** as the working value once contact is lagged (section 3); ρ∞ = 0.5 stays as the fallback while the in-solve contact updates remain, because they deliver many kicks per step and P5 and P9 ran the arm at 0.5 only (P9's 0.8 run was stopped at 0.24 s, not measured).

**Why not higher.** At 0.9 a kick needs 110 ms to lose 99 % of its energy at 5 ms, comparable to the hold after the fast curl's stop (0.3 s), and the resolved-band gain over 0.8 is 0.2 % in period.

**Why not 0.5 for good.** It doubles the period error at 13 Hz (2.7 against 1.6 % at 5 ms) and damps the bulk modes faster than needed.

**Tests that confirm it** (to run; pass marks set now):
1. **Block, two-mode check.** P9's 32 mm block at 2.5, 5, 10 ms with ρ∞ = 0.5, 0.8, 0.9, Voigt on. Pass: kept per period within ±0.005 of this report's one-mode numbers (sections 2.3), confirming the model of the integrator.
2. **Bulk-mode decay.** The same block given a uniform dilatation (a 1 % volume change) and released, Voigt on. Pass: the pressure oscillation decays per step within 2 % of ρ∞ (it is unresolved at every step tested); report the shear wobble it excites.
3. **Kick test.** P9's block resting on a rigid plate with lagged contact (R13b 8.4 item 5), dropped from 1 mm. Pass: after each contact update, the kinetic energy in modes above 100 Hz (from the ledger's kinetic line minus a low-pass of it) falls to 1 % within the number of steps of section 2.4.
4. **Insensitivity on the arm (the deciding test).** P9's damped fast curl (Bossak, `voigt-rate=backward`, ledger) at ρ∞ = 0.5, 0.8 and 0.9. Pass for the chosen value: against the next one up, the stop's swing differs by less than 1 mm, the elbow angle by less than 0.13° and the pulls by less than 6 N (I46's path tolerances, P5 section 5.1), and the Newton iterations a solve are no more than 1.1 times the 0.5 run's. A numerical parameter should not change the physics by more than the solver's own path does.
5. **Ledger.** In the same runs, the numerical line must be smaller than the viscous line in the hold, and the high-frequency energy after the stop must not grow.

## 3. True contact in time

### 3.1 Which contacts are "true"

After R13c's permanent interfaces (bonded or tied-normal sliding) replace the muscle–muscle pairs, unilateral contact remains only where surfaces really part (R13c section 4.2, table 7):
- skin against outside objects (and forearm skin against arm skin in deep flexion);
- the three bursae (bicipitoradial, subtendinous triceps, subcutaneous olecranon): sliding with bounded separation, walls normally touching through a fluid film;
- the joint cavity: cartilage on cartilage, high pressures (not modelled in the tissue arm yet; the elbow is `real_elbow.rs`).

These carry far fewer points than today's 20 muscle–muscle pairs, which made 45 % of the switching and most of the in-solve energy (P7, P9).

### 3.2 The three options, in plain words

**(a) Contact frozen within each step.** At the start of a step, the contact's settings (the pressure each point is expected to push with, the plane each point is held against) are fixed. The step is solved with those fixed. After the step they are corrected once, to what the step found, and the energy that the correction adds or removes is written down in the ledger. It is like a referee who blows the whistle only between plays, and writes down each call. The penalty part (a point pushes back harder the deeper it goes) stays live within the step, so a point that arrives during a step is still pushed back, only less exactly.

**(b) A barrier (IPC).** Each pair of surface pieces carries an invisible cushion that pushes harder and harder as they approach, and becomes infinitely hard at touching, so they can never pass through. Every trial move the solver makes is first checked along its whole path for crossings, and shortened if it would cross. The cushion is one fixed spring law, the same in every step, so it never adds energy behind the scenes. The price is that touching surfaces stay a tiny distance apart (d̂, a setting), and every trial move costs a collision check.

**(c) Semismooth Newton (built in P7).** Inside each Newton iteration, solve exactly which points touch and how hard each presses, so that at the end no point overlaps and no point pulls. It gives exact contact, but the rules change at every iteration, it costs 2–3 times as much, and on its own it did not stop the energy gain of the trapezoidal rule.

### 3.3 What each guarantees

| | (a) Lagged (frozen within the step) | (b) IPC barrier | (c) Semismooth Newton |
|---|---|---|---|
| **Energy within a step** | the integrator's property on a fixed potential: conserved by AVF, decaying by Bossak (R13b 7.1) | the same: the barrier is a fixed C² potential (`li2020-ipc`, section 4.2, read here) | none: the potential changes each iteration (P7 section 2.1) |
| **Energy between steps** | each update changes the stored energy; booked exactly (`contact_update`, P9 section 6); can be positive (P9: +1.74 J over the fast curl, mostly muscle–muscle) | no update of the contact law, **but** IPC adapts κ during the solve and lags friction bases (`li2020-ipc` sections 4.3, 5); both must be frozen per step and booked like (a) (judgement) | at a converged search the contact stores no energy; the active set jumps; P7: the trapezoidal rule still gained 0.67 J by 0.14 s |
| **Penetration** | the penalty's p/k within a step, corrected over the next steps (R13b 8.1: record what it reaches) | none at any iterate (CCD in the line search) | about zero at convergence (P7: 0.38 → 0.0003 mm in bone) |
| **Gap left** | none | up to d̂ (ε-complementarity, `li2020-ipc` section 2.1 via r12b) | none |
| **Cost** | none extra; fewer solves than today (one solve a step instead of up to 11, R13b 8.3) | collision detection in every line search; dynamic sparsity (symbolic analyses); IPC reports costs that fall only sublinearly with the step, because the CCD and distance work does not shrink (`li2020-ipc` section 7.4, read here) | 2.0× iterations, 2.9× wall a step on the curl's 12 steps; 7.9× in the turn (P7) |
| **Fit with one Newton minimisation a step** | exact | exact, with a line search that is filtered by CCD | no: an inner Uzawa loop inside each iteration, and a moving merit function |
| **Known failure** | an update may inject energy; penetration lingers if the step is long against the approach | stiff and ill-conditioned when κ and d̂ are badly scaled; convergence under mesh refinement needs the 2023 reformulation (`li2023-convergent-ipc`, abstract) | cut-backs far from balance; hybrid failed (P7) |

**The literature's bound on what is possible.** Acary 2014 (partial: introduction, sections 5–6 conclusions) reviews the field: applying Newmark, HHT or generalised-α directly to unilateral contact "leads to energy blow-up" in bad cases and spurious oscillations of contact velocities in good ones; Newmark with position-level constraints cannot conserve energy even with γ = 2β = ½ (citing Krause & Walloth 2012, not read); and "there exists no algorithm satisfying the constraints at both position and velocity levels and ensuring the energy conservation simultaneously" (citing Krause & Walloth 2012). Energy statements exist for schemes that impose the contact at velocity level with an impact law (Moreau–Jean; Laursen & Chawla 1997; nonsmooth generalised-α, Chen et al. 2013, not read), and Acary proves that nonsmooth Newmark and HHT keep their unconstrained dissipation properties with contact. Those schemes split each step into a smooth part and an impulse, which is not our one-minimisation structure (judgement).

So none of (a)–(c) can promise conservation through an impact. What can be promised:
- (b) never *creates* energy through the contact law, and with Bossak the impact energy goes into high modes and is removed;
- (a) books every joule it creates, and refusing or limiting updates that raise the stored energy (R13b 8.1, after Laursen & Chawla's dissipative penalty, abstract) makes it never create energy either, at the cost of slower penetration correction.

### 3.4 Recommendation (judgement)

- **Skin against outside objects: IPC** (the owner's accepted choice). These contacts open and close with real impacts, few points are involved, and the no-crossing guarantee matters for display. Fix κ within each step (adapt between steps; book the change). d̂ is a numerical setting: choose it from a convergence test (halve d̂ until the contact force and the skin's indentation change by less than 2 %), starting near 0.1 mm against 8 mm cells (judgement).
- **Bursae and the joint cavity: (a) lagged augmented Lagrangian** on R13c's gap-free shared surfaces, with the bursa's gap cap as a one-sided spring. Their walls touch almost always, so updates are small and rare. A barrier would hold touching walls d̂ apart and needs d̂ ≪ the cartilage's compression (about 0.1 mm), which makes it stiff at MPa joint pressures (judgement, not tested).
- **Book every update** in the ledger and set a pass mark: the contact-update line over the fast curl below 1 % of the fibres' work (today 13 %), with the R13c interfaces in place.
- **Semismooth Newton:** keep the toggle as the quasi-static reference for exact contact (it is the only one with no penalty overlap and no gap), not for dynamics.
- **Integrator with this:** Bossak ρ∞ 0.8 (section 2.5). With (a) or (b) the trapezoidal rule and AVF become usable as references on the block, as R13b planned.

**Tests.**
1. R13b 8.4 item 5 (block dropped on a table, 20 bounces) with (a), (b) and (c), trapezoidal and Bossak 0.8: total energy between updates constant to 10⁻⁴ of the drop energy with (a) and (b) under AVF; every update booked; deepest penetration and the gap recorded.
2. The fast curl with (a) on the remaining true contacts: contact-update line, deepest point, iterations, against today's in-solve updates.
3. A hand-on-table case for IPC on skin once skin exists: halve d̂ twice; report force and indentation change, CCD share of the wall time.

## 4. The time step

### 4.1 What sets it

| Process | Time scale | Steps needed (criterion) | Step |
|---|---|---|---|
| Relaxed tissue wobble | 13 Hz (75 ms) | ≥ 15 a period for ≤ 2 % period, ≈ 5 % decay rate; ≥ 30 for ≤ 0.5 % and ≤ 2 % (section 2.3) | 5 ms acceptable, 2.5 ms accurate |
| Moderately active wobble | 20–30 Hz (judgement; Wakeling 2002 report the frequency rising with activation, to about 50 Hz fully active) | as above | 2.5 ms or less; at 30 Hz and above the Voigt law damps it so strongly that little energy remains |
| Skeleton and controller (fast curl) | move 0.3 s, a hard stop | P5: 0.85° and 0.7 N·m between 5 and 2.5 ms, with or without tissue inertia | to be measured (4.2) |
| Contact closing in a step | approach speed × Δt against the penalty overlap (0.4 mm) | at 0.1 m/s: 0.5 mm at 5 ms, 0.25 mm at 2.5 ms (computed here) | IPC makes this a matter of accuracy only (`li2020-ipc` section 7.4) |
| Unresolved modes | bulk, tendon | damped by ρ∞ at any step | none |

### 4.2 Recommendation and tests

**Recommendation (judgement).** Keep the slow 2 kg curl at 5 ms (P5: dynamic and quasi-static agree within I46's tolerances there). Run the fast curl at **2.5 ms provisionally**. Do not tie the step to the tissue: the tissue's kinetic energy already agrees within 3–10 % between 5 and 2.5 ms (P5 section 5.3), while the elbow's angle does not.

**The three-step study** (5, 2.5, 1.25 ms) on P9's damped fast curl with Bossak 0.8 and lagged contact:
- Record the elbow angle, joint moment, pulls, the stop's swing, the tissue's kinetic energy and every ledger line at common frames.
- Estimate the observed order p = log₂(|e₅ − e₂.₅| / |e₂.₅ − e₁.₂₅|) for each, and the Richardson limit.
- Choose the largest step whose error against the limit is within I46's tolerances (0.13°, 6 N, surface medians 1.5 mm) and 5 % in the swing.
- If p ≈ 1 in the angle, the first-order part is in the skeleton or the activation splitting (P5 section 5.3); then a second-order coupling there is worth more than a smaller tissue step.

**Cost.** Each halving doubles the steps; the mass term `c M` grows as 1/Δt² and makes each step better conditioned (P5 measured 27 % fewer iterations from it at 5 ms). Estimated 1.5–1.8× the wall time per halving (judgement). P9's damped fast curl at 5 ms took 4,731 s; at 2.5 ms about 2–2.4 h, at 1.25 ms about 3.5–4.5 h on this machine (est.).

**Later:** a step-doubling error estimate (one step of 2Δt against two of Δt in the elbow angle and the tissue's kinetic energy) would let the step shrink only at the stop and at impacts. It changes nothing that each step is one minimisation.

## 5. Owner decisions

1. **ρ∞ = 0.8** as the working value after lagged contact, chosen by the insensitivity test of section 2.5 item 4; 0.5 until then.
2. **Contact:** IPC for skin against the outside; lagged augmented Lagrangian for the bursae and joint cavity; semismooth kept for quasi-static reference only.
3. **Whether to allow the lagged update to raise the stored energy** (accept and book), or to limit it (never create energy, slower penetration correction).
4. **Time step:** 5 ms for the slow curl, 2.5 ms provisionally for the fast curl, settled by the three-step study (about 6–8 h of machine time).
5. **Consistent starting acceleration** for the Newmark family (small change; removes the first-step error P9 booked).

## 6. Proposed measurement rows

These are computed numerical properties, not subject measurements: subject metadata (n, sex, age, site) does not apply and is recorded as such. Proposed file `reference/measurements/k_multi_integrator_numerics_r14j.csv`, same header as the `k_multi_*_r10a.csv` files:

```csv
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,note,source_id
"amplitude kept per period, damped mode",Bossak rho_inf 0.5 Newmark rate,0.302,1,,,not applicable (numerical),"13 Hz, zeta 0.195 (Voigt eta 25 Pa s, mu 5.23 kPa), dt 5 ms",r14j section 2.3,computed here,"exact oscillator 0.286; P9 block measured 0.302",
"amplitude kept per period, damped mode",Bossak rho_inf 0.8 Newmark rate,0.299,1,,,not applicable (numerical),"13 Hz, zeta 0.195, dt 5 ms",r14j section 2.3,computed here,exact 0.286,
"period error, damped mode",Bossak rho_inf 0.8 Newmark rate,1.6,%,,,not applicable (numerical),"13 Hz, zeta 0.195, dt 5 ms",r14j section 2.3,computed here,"+0.4 % at 2.5 ms, +6.4 % at 10 ms",
"decay-rate error, damped mode",Bossak rho_inf 0.8 Newmark rate,-5.0,%,,,not applicable (numerical),"13 Hz, zeta 0.195, dt 5 ms",r14j section 2.3,computed here,"-1.4 % at 2.5 ms",
"steps to remove 99 % of an unresolved mode's energy",Bossak rho_inf 0.8,10.3,steps,,,not applicable (numerical),omega dt >> 1,r14j section 2.4,computed here,"0.5: 3.3; 0.9: 21.9",
"Voigt frequency of critical damping (zeta = 1)",muscle eta 25 Pa s,66.6,Hz,,,not applicable (derived),"zeta = eta omega / (2 mu), mu 5.23 kPa",r14j section 2.4,computed here (derived),from P9's eta and eby2015's mu,eby2015
"dilatational wave speed of the penalised tissue",muscle kappa = 1000 mu,70,m/s,,,not applicable (derived),"mu 5.23 kPa, rho 1060 kg/m3",r14j section 2.4,computed here (derived),"a penalty artefact, not water's 1.5 km/s",eby2015
```

## 7. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| **What the step cannot see, it should forget** | Spectral radius; ρ∞ as the fraction of an unresolved mode kept per step; why near-incompressibility creates fast, physically meaningless volume modes; criteria stated against the physical damping | `solving/stiff-steps.md`; P5/P9 material on inertia and damping; R13b's "Energy is the referee" (proposed) |
| **A numerical setting should not change the answer** | Insensitivity tests for ρ∞, d̂ and Δt; Richardson extrapolation and observed order | the time-stepping chapter (`TimeStepping.lean`'s oscillator statements) |
| **Touching in time** | The three treatments of contact (lagged, barrier, exact) and what each promises; why no method keeps energy through an impact (Acary 2014) | `tissue/contact.md`; R12b's "Barriers" (proposed) |

## 8. Proposed labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| **spectral-radius** | Choose Bossak, HHT or generalised-α, drag ρ∞ and ωΔt, add Voigt ζ(ω) | Kept per period and period error against exact; the curve falls to ρ∞; with damping the integrator's share is small | analytic: a 3 × 3 eigenvalue per point, instant |
| **kick-and-forget** | A 1-D chain of 50 masses with stiff and soft springs; apply a kick; vary ρ∞ and Δt | Stiff (bulk-like) modes vanish in ρ∞-set steps while the soft wobble decays physically | 50 unknowns, a few hundred steps |
| **contact-in-time** | A 1-D bar bouncing on a wall with lagged penalty, barrier, or exact contact, trapezoidal or Bossak | Energy plot with booked update work; the barrier's gap; the exact method's cost | 1-D, 50–100 unknowns |

## 9. Proposed Lean statements

What can honestly be proved:
1. **Bossak's limit.** With α_m = (ρ − 1)/(ρ + 1), γ = ½ − α_m, β = ¼(1 − α_m)², the characteristic polynomial of the amplification matrix in the limit ωΔt → ∞ is λ(λ + ρ)². Algebra on the limiting matrix (`ring`, `field_simp`); a statement about rational functions, not about the 3-D solid.
2. **Generalised-α's step is a minimisation (one coordinate).** For c > 0, k ≥ 0, 0 ≤ α_f < 1, the minimiser of ½c(x − x̂)² + (1 − α_f)½kx² + α_f k x₀ x satisfies the force-averaged balance. The same form as P5's `incremental_potential_stationary`.
3. **Kick decay count.** For 0 < ρ < 1, ρ^(2n) ≤ ε when n ≥ ln ε / (2 ln ρ). Elementary.
4. **Lagged contact's update is exact bookkeeping.** If the step's potential is fixed and the update changes only the state s, then the ledger's identity holds with the update term C(x₁; s₁) − C(x₁; s₀) (definitional; useful as a stated invariant of the ledger).

Must be tested instead: the nonlinear 3-D integrator's errors; the insensitivity of the arm's outputs to ρ∞, d̂ and Δt; energy through impacts with any of (a)–(c); IPC's cost on skin.

## 10. Sources

Registry ids used: `pain2002`, `eby2015`, `li2020-ipc` (read here: sections 3, 4.3–4.4, 7.2, 7.4; the registry says abstract, r12b read sections 2, 4–5, 8, 9), `li2023-convergent-ipc`, `li2021-cipc`, `simo-laursen-1992`, `hintermueller2002`, `alart-curnier-1991`, `hairer-geometric-2006`, `gast2015-optimization-integrator`. Proposed earlier and still unregistered, used here at the depth their proposers gave: `wood-bossak-zienkiewicz-1980`, `chung-hulbert-1993`, `newmark-1959` (P5); `hilber-hughes-taylor-1977`, `kuhl-crisfield-1999`, `krenk2006`, `simo-tarnow-1992`, `gonzalez2000`, `laursen-chawla-1997`, `laursen-love-2002`, `quispel-mclaren-2008`, `wakeling2002`, `brown2018-dissipative` (R13b).

New:

| Proposed id | Citation | DOI / URL | Licence | Read depth |
|---|---|---|---|---|
| `acary2014-energy` | Acary V (2014). Energy conservation and dissipation properties of time-integration methods for the nonsmooth elastodynamics with contact. INRIA Research Report RR-8602; arXiv:1410.2499 (later in ZAMM 2016, not checked) | https://arxiv.org/abs/1410.2499 | arXiv | partial (abstract, introduction, section 5 remarks, conclusion) |
| `erlicher2002` | Erlicher S, Bonaventura L, Bursi OS (2002). The analysis of the generalized-α method for non-linear dynamic problems. Computational Mechanics 28(2):83–104 | 10.1007/s00466-001-0273-z; HAL hal-00345290 | HAL copy (refused to automated fetch) | abstract (search records) |
| `doyen2011` | Doyen D, Ern A, Piperno S (2011). Time-integration schemes for the finite element dynamic Signorini problem. SIAM Journal on Scientific Computing 33(1):223–249 | 10.1137/100791440; HAL hal-00440128 | HAL copy (refused) | abstract (search records) |
| `krenk-hogsberg-2005` | Krenk S, Høgsberg JR (2005). Properties of time integration with first order filter damping. International Journal for Numerical Methods in Engineering 64(4):547–566 | 10.1002/nme.1392 | closed | abstract (search records) |
| `krause-walloth-2012` | Krause R, Walloth M (2012). Presentation and comparison of selected algorithms for dynamic contact based on the Newmark scheme. Applied Numerical Mathematics 62(10):1393–1410 | 10.1016/j.apnum.2012.06.014 (from memory, to check) | closed | not read (quoted by Acary 2014) |
| `chen2013-nsga` | Chen Q-Z, Acary V, Virlez G, Brüls O (2013). A nonsmooth generalized-α scheme for flexible multibody systems with unilateral constraints. International Journal for Numerical Methods in Engineering 96(8):487–511 | 10.1002/nme.4563 (from memory, to check) | closed | not read |
| `hilber-hughes-1978` | Hilber HM, Hughes TJR (1978). Collocation, dissipation and 'overshoot' for time integration schemes in structural dynamics. Earthquake Engineering & Structural Dynamics 6(1):99–117 | 10.1002/eqe.4290060111 (from memory, to check) | closed | not read |
| `armero-romero-2001` | Armero F, Romero I (2001). On the formulation of high-frequency dissipative time-stepping algorithms for nonlinear dynamics. Part I: low-order methods for two model problems and nonlinear elastodynamics. Computer Methods in Applied Mechanics and Engineering 190(20–21):2603–2649 | 10.1016/S0045-7825(00)00256-5 (from memory, to check) | closed | not read |
| `arnold-bruls-2007` | Arnold M, Brüls O (2007). Convergence of the generalized-α scheme for constrained mechanical systems. Multibody System Dynamics 18(2):185–202 | 10.1007/s11044-007-9084-0 (from memory, to check) | closed | not read (quoted by Acary 2014) |

## 11. Access needed

| Citation | DOI / URL | What it would give us | Who to ask |
|---|---|---|---|
| Erlicher et al. 2002 | HAL hal-00345290 (open, but blocks automated fetch) | the nonlinear energy-stability conditions on α_m, α_f, and whether Bossak (α_f = 0) is covered | owner: download in a browser to `Downloads/medical kenoma` |
| Doyen, Ern & Piperno 2011 | HAL hal-00440128 | the classification of contact schemes by energy and oscillation, with 1-D benchmarks for our lab | owner, browser |
| Krenk 2006 | HAL hal-03282182 | the Newmark energy balance with filter damping, for the ledger's numerical line | owner, browser |
| Laursen & Chawla 1997 | HAL hal-01435617 | the dissipative-penalty argument behind limiting lagged updates (decision 3) | owner, browser |
| IPC supplement (κ adaptation) | via ipc-sim.github.io | how κ changes within a solve, to freeze it per step | owner, browser |
| Chung & Hulbert 1993; Hilber & Hughes 1978 | 10.1115/1.2900803; 10.1002/eqe.4290060111 | the original criteria, for the book's citations | library access |
