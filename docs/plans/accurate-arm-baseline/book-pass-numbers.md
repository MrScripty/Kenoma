# Numbers the book pass must bring up to date

Collected from the reports of modelling rounds M-A and M-B and the I47 fix round (2026-11-16). Each value is old → new. Two tests that read the chapters (`every_path_is_in_the_chapter_tables…`, `fit_to_person_shows_each_persons_measurement…`) fail until these are applied. Re-measure before writing: later rounds may move them again.

## From the I47 fix round

**`book/src/arm/anatomy.md`** tables (fibre cm; force N):

| Muscle | Fibre | Force |
|---|---|---|
| supraspinatus | 6.8 → 5.5 | 251 → 311 |
| subscapularis | 8.7 → 6.2 | 271 → 381 |
| teres major | 16.2 → 10.9 | 117 → 174 |
| latissimus dorsi superior | unchanged | 202 → 129 |
| latissimus dorsi middle | unchanged | 315 → 201 |
| latissimus dorsi inferior | unchanged | 270 → 172 |
| triceps lateral | 11.4 → 9.0 | 579 → 733 |
| extensor carpi ulnaris | 6.2 → 4.1 | 84 → 127 |
| extensor carpi ulnaris (ulnar head) | 6.2 → 4.1 | 52 → 78 |
| extensor pollicis brevis | 6.8 → 3.7 | 27 → 50 |
| abductor pollicis longus | 7.1 → 3.8 | 114 → 213 |

Also :66 (latissimus forces from Seth → volume rule) and :176 (331.0 N, 15.04 N·m → 377.0 N, 17.14 N·m).

**`book/src/arm/scaling.md`** table, columns raise sideways / pull down / elbow bend / elbow straighten / wrist to palm / wrist back, new (old):

- M1 0.35 (0.34) / 1.28 (1.35) / 0.80 (0.71) / 0.53 (0.49) / 0.94 (0.84) / 0.58 (0.49)
- M2 0.54 (0.53) / 1.32 (1.40) / 1.06 (0.94) / 0.66 (0.61) / 0.93 (0.83) / 0.73 (0.62)
- M3 0.42 (0.41) / 1.19 (1.26) / 0.88 (0.79) / 0.81 (0.74) / 0.73 (0.66) / 0.54 (0.46)
- M4 0.33 (0.32) / 1.17 (1.24) / 0.76 (0.68) / 0.48 (0.44) / 0.95 (0.85) / 0.83 (0.70)
- M5 0.38 (0.37) / 1.29 (1.37) / 0.95 (0.85) / 0.64 (0.59) / 1.34 (1.20) / 0.70 (0.59)
- Women, elbow bend / straighten: F1 1.83 (1.63) / 0.99 (0.90); F2 1.22 (1.09) / 0.80 (0.73); F3 1.34 (1.19) / 1.12 (1.03); F4 1.39 (1.24) / 1.01 (0.93); F5 2.06 (1.84) / 1.26 (1.16)
- Mean: pull down 1.25 (1.32), elbow bend 0.89 (0.79), elbow straighten 0.63 (0.57), wrist to palm 0.98 (0.88), wrist back 0.67 (0.57); raise sideways unchanged.
- Also :75–77 and :90 (49.85, 55.68, 0.712 → 55.92, …, 0.799) and :95, :110 ("five of the six columns"; elbow bending now has M2 above 1.0).

**`book/src/muscle/whole-arm-1d.md`**
- Step 7 (≈ line 300): 10 kg → 9 kg; biceps long fully on for a third of the lift; no muscle fully on in the hold (brachioradialis ends at 0.59); 39.52 → 34.84 J; 9.0 → 9.9 N·m.
- Stretching-tendon paragraph: "with every tendon reckoned at its slack length … the wrist ends 8.2° from its target" → the run leaves the wrist's range at about 1.3 s and stops; "no joint strays more than 1.06° … within 0.16° … 11.70 J … 10.83 J … 0.69 J … 0.68 J" → 1.67°, 0.11°, fibres 10.51 J, damping 0.87 J, gained 9.65 J, tendons 0.46 J; extra work over the rigid run's 9.85 J is 0.66 J.
- Rigid run (≈ line 312): 0.33°, 11.01, 10.14, 0.82, 0.70, 0.60 → 0.30°, 9.85, 8.98, 0.80, 0.68, 0.56.
- Step 6 stretching: largest distance 0.21°, fibre work 8.83 J, energy gained 8.13 J.
- From M-A: :88 latissimus forces; :108 brachioradialis on 2.80 µm, 1.39 → on 2.7 µm, 1.40; :109 the 0.94 rule → 1.00 (leg evidence); :110 "1.04 to 1.23 passes, … uses 1.13" → 1.23; :130–142 worked example (331.0 N, 15.04 N·m, 79 %); :212–241 strength tables (flexion at 15° −2.02 SD; Holzbaur ratios 0.89 / 0.63); :272 "0.40 … 1.32" → 0.40 … 1.25; :325 lowest latissimus tendon 1 mm → 63 mm; :337.

**`book/src/solving/coupling.md`** (≈ lines 130, 155): "between 17 and 42 Newton steps" → between 25 and 42.

**`book/src/muscle/load-sharing.md`** (≈ line 146): "The tendon is held at that length for the instant" → add "and taken to go on stretching at its present rate". Also ≈ line 207: the heaviest weight is now 9 kg.

**`book/src/solving/trust.md`** (≈ line 93): 48.6 / 63.6 / 30.7 N·m, "never more than 1.9 SD", "1.13 … the middle" → re-measure; flexion at 15° is now −2.02 SD.

**`book/src/muscle/activation.md`** (≈ line 122): "These values are assumed, not measured" → deactivation 85 ms is fitted to measured twitches.

**`book/src/skeleton/scaling.md`:33 and `skeleton/rigid-body.md`:111**: the arm now uses centres of mass 50.1 % and 42.9 %, not de Leva's 57.72 / 45.74 %.

## From round M-B (cartilage 6 MPa, ν 0.4)

**`book/src/joints/real-elbow.md`**: "0.7 MPa and a Poisson's ratio of 0.495" → 6 MPa and 0.4; the laxity, varus, cut and congruence tables, the curl's numbers (now measured with M-A and M-B together: fibre work 8.693 J, 1735 steps, slide 1.17 mm, tip 1.8°, deepest overlap 16.8 %, peak 405 N at 26°, 301 and 109 N, holding 218 N, 20.7 and 11.1 times the weight, heat 0.003 J, left over 7.985 J, ligaments 2.7 mJ, cartilage 23.4 mJ), the lab's holding forces (217.6 / 276.7 / 301.6 N), and the posterior-bundle strain at 140° (8.41 %). See the M-B report section in `models/arm/ligament-solid-report.md`.

**`book/src/joints/contact.md`**: E = 0.7 MPa, ν = 0.495, S = 23.6 MPa → 6 MPa, 0.4, S = 12.86 MPa; "12.6 / 12.8 MPa per mm" → about 6.9 MPa per mm.

**`book/src/joints/what-a-joint-is.md`**: steps 3 and 6 were measured with the old cartilage; re-measure.

## From round P4 (multigrid, `reports/p4-multigrid.md`)

The multigrid is a toggle and off by default, so no sentence of the book is wrong today. These sentences would change if it is adopted, or could take its measured numbers now:

- **`book/src/solving/linear-systems.md`, "Which solver the simulator uses":** "On the desktop, every Newton step of a deformable body is solved by sparse Cholesky factorisation." With `TISSUE_PATH=multigrid`, it is instead solved by conjugate gradients with a smoothed-aggregation multigrid preconditioner, to a tolerance set by the Newton search (Eisenstat–Walker). The browser sentence ("conjugate gradients with the corner-by-corner preconditioner") would also change if the browser build switched.
- **`book/src/solving/linear-systems.md`, "Why tissue is slow" and "Preconditioning":** the measured counterpart for a multigrid preconditioner, on a 40 × 40 × 200 mm block at 8 mm without fibres:
  - CG iterations to 1e-8 of 14 at κ/μ = 2.2;
  - 33 at κ/μ = 50;
  - 407 at κ/μ = 16,700;
  - against block Jacobi's 23× growth already in the chapter.

  With the pressure kept as an unknown (MINRES), the count stays at 67–107 for κ/μ from 500 to 16,700. These numbers are for a teaching sentence that the multigrid also slows as tissue gets harder to squeeze, unless the pressure is solved for.
- **`book/src/tissue/elements.md` or `volume.md`, if it describes the mean-dilatation brick:** the brick's condensed pressure can be kept as an unknown without changing the element or its answer (P4 section 2.4).

## From round P6 (stress display)

No sentence of the book states a number this round changed. Proposed additions, for the chapter writer:

- **New lab `stress-inside`** ("The stress inside a muscle", `crates/biomech_labs/src/labs/tissue/stress_inside.rs`) is in the lab list but in no chapter. r12c §7 proposes a section "Reading stress out of a body" after `book/src/tissue/stored-energy.md` (where `stress-stretch` is) or after `elements.md`: stress at sample points, averaging to corners, patch recovery, why a cell-constant pressure alternates, and checking a stress picture by the force through a cut (the lab's readouts give that check: 52.9–56.1 N through the planes against 54.05 N on the clamp).
- **`book/src/tissue/elements.md`** (the brick with mean dilatation): one sentence could say that the pressure is one number per brick and that pictures average it to the corners (`reports/p6-stress-display.md` §1.1).

## From round P3 (solver speed-ups as toggles, 2026-11-17)

No default changed, so no number the book quotes has moved. Sentences the pass may add to or sharpen, with the report's section (`reports/p1-solver-performance.md`, P3):

- **`book/src/tissue/equilibrium.md`:135**, "Far from balance the tissue's stiffness matrix can be of that kind": measured on the arm's curl, the exact matrix fails to factorise in 73–90 % of the iterations, 62 % of the failures with more than 10 N unbalanced, yet 36 of the 38 balances reached are strict minima and the other two are flat to within 0.1 N/m (P3.4).
- **`book/src/tissue/equilibrium.md`:133 and :184** (the line search halves the step): an interpolating line search was tried and needed more iterations on the arm (P3.6); the halving stays.
- **`book/src/solving/linear-systems.md`:35** (the minimum-degree order): on the arm's nine slender bodies a nested-dissection order gives 2.1–3.8 times the factor's entries and 5.8 times the time of a factorisation (P3.7).
- **`book/src/solving/stiff-steps.md`:195** ("A rule can keep both for several steps and renew them only when Newton's method starts to struggle"): reusing the factor for up to three steps was measured on the arm and lost (P3.6).
- **`book/src/solving/coupling.md`:130** (each search costs more the further the step goes): the curl with growing steps, P3.8.

## From tissue round 10 (2026-11-17)

No number the book quotes changed. One statement is now out of date:

**`book/src/tissue/bodies-from-surfaces.md`** (line 211, "Tendon inside the belly"): "No chapter of this book adds internal tendon." The tissue arm now builds internal tendons for the biceps, brachialis, brachioradialis and ECRL, with fibres running onto them in a field fitted to the measured fibre length (`crates/biomech/src/tissue/internal_tendon.rs`, `FibreField::solve_along`; `reports/tissue-round10-fibre-fields.md`). The muscle-body table of `models/arm/tissue-report.md` changed for those muscles (fibre paths, mean fibre angles, muscle volume), if a chapter is written from it.

## From round P5 (the tissue's weight and inertia; `reports/p5-tissue-dynamics.md`)

Nothing changes while the toggles are off (the default). If the owner turns weight or inertia on by default, these sentences change:

- **`book/src/solving/coupling.md`** :3 "A muscle with no mass of its own…", :17 "The tissue has no mass, so nothing in that search needs an acceleration", :29 "One more consequence of masslessness: the forces … add up to nothing" (with weight and inertia they add up to the tissue's weight less the rate of change of its momentum), :140 "The muscle has no mass, so it has nowhere to keep energy except in its passive structures" (it also keeps kinetic and gravitational energy); the four lines of the step gain the tissue's integrator step.
- **`book/src/tissue/equilibrium.md`** :23 "The tissue has no mass here, so nothing overshoots or swings" and :174 "The tissue here has no mass and moves through no time" stay true of that chapter's statics but should point to the new treatment.
- **`book/src/solving/stiff-steps.md`**: the tissue's own integrator (trapezoidal / Bossak / backward Euler) and backward Euler's numerical damping of a 10–14 Hz wobble (0.365 of the amplitude a period at 5 ms on the 40 mm block) belong beside TR-BDF2.
- **`book/src/tissue/fibre-speed.md`** :39 "the step is still a search for the lowest point of an energy": with inertia the energy gains `½ c (x − x̂)ᵀ M (x − x̂)`.

## From round P8 (replay player; `reports/p8-replay-player.md`)

No number changes. Proposed additions to **`book/src/appendix/build.md`**:

- :14, the `crates/kenoma_desktop` row: "The desktop application, which draws the same laboratories natively and replays recorded tissue runs with their stress."
- The task table after :49: "Replay a recorded tissue run | `cargo run --release -p kenoma_desktop -- --replay models/arm/recordings/elbow-curl.kenrun`".
## From round P7 (semismooth contact and switching counts; `reports/p7-semismooth-contact.md`)

Nothing changes while the toggles are off (the default), and no chapter quotes P3's reading that the iterations spent below 1 N come from contact switching. If a chapter is written on the solver's cost, it should give P7's count instead: only 403 of the 2,542 iterations taken below 1 N in the 2 kg curl (16 %) follow a contact switch. If `semismooth` were turned on by default, **`book/src/tissue/contact.md`** :61–65 and :193 (the penalty sized for a twentieth of a brick at the largest pressure; "too soft a penalty and the bodies sink") would describe only the search's matrix, because the gaps of pressed points would close exactly.
## From round P9 (the tissue's damping and energy ledger; `reports/p9-tissue-damping.md`)

Nothing changes while the toggles are off (the default). If `damping=voigt` is turned on by default with inertia, these sentences change:

- **`book/src/solving/coupling.md`:140**, "The muscle has no mass, so it has nowhere to keep energy except in its passive structures". With inertia and damping, the muscle also keeps kinetic and gravitational energy, and it loses energy through its ground substance's viscosity. The muscle's account then gains the ledger's viscous and numerical lines.
- **`book/src/tissue/fibre-speed.md`:29**, "the passive part pulls the same whether the fibre is moving or not". This stays true of the fibres. Beside it belongs the ground substance's new stress, in proportion to its rate of shape change (Kelvin–Voigt, η = 25 Pa·s).
- **`book/src/solving/stiff-steps.md`**: backward Euler's numerical damping of the wobble (P5) now adds to a material damping. With η = 25 Pa·s, the 32 mm block keeps 0.150 / 0.082 / 0.028 of its amplitude per period at 2.5 / 5 / 10 ms under backward Euler. Under Bossak 0.5 it keeps 0.29–0.31 at every step.


## From round P10 (shared-surface interfaces; `reports/p10-shared-interfaces.md`)

Nothing changes while the toggles are off (the default), and they are not recommended on the atlas surfaces. If the shared interfaces are adopted after gap-free surfaces are built, these sentences change:

- **`book/src/tissue/contact.md`:182**, "Muscles slide over each other and over bone with nothing to hold them back, and no chapter of this book adds friction between tissues": the interfaces add R13c's bounded shear of loose tissue (`τ_max tanh(k_t δ/τ_max)`, measured within 2 % of the law on two blocks).
- **`book/src/tissue/contact.md`:5 and :7** ("kept out of each other"): neighbouring muscles would be held together across one surface, sliding but not parting; contact would remain for bone, cartilage and skin.
- No number quoted in the book changes.

## From round P14 (rate-dependent matrix and tendon damping; `reports/p14-rate-dependent-matrix.md`)

Nothing changes while the toggles are off (the default). One number changes now in P9's list above: the default of `damping=voigt` is 20 Pa·s, not 25 (R14c 6.2), so the sentence proposed for **`book/src/tissue/fibre-speed.md`:29** would read "η = 20 Pa·s", and the backward-Euler block figures quoted there for 25 Pa·s would be remeasured. If `matrix=prony` and `tendon=prony` are adopted, these sentences change:

- **`book/src/tissue/stored-energy.md`:67** ("This is the law the simulator uses for the soft material in which muscle fibres lie"): with the Prony matrix the neo-Hookean law is the shape of the energy, but its modulus depends on how fast the tissue is loaded, from 448 Pa held long to 5.3 kPa at 300 Hz; μ = 5.23 kPa (`eby2015`) is the shear-wave (about 300 Hz) value.
- **`book/src/tissue/stored-energy.md`:161** ("The ground substance here always does [give back all the work], and no later chapter changes that"): it no longer does; its loss tangent is about 0.33 at every frequency from 0.01 to 800 Hz.
- **`book/src/muscle/tendon.md`:132** ("The model tendon is perfectly elastic … No chapter adds this"): the tendon fibres then have tan δ 0.045 (about 7 % hysteresis a cycle, 8.8 % in a 0.5 s ramp to a third of F₀); creep is still not modelled beyond `tendon-slow`'s relaxation.
- **`book/src/tissue/fibre-speed.md`:160** ("The ground substance is elastic and has no resistance to speed of its own, and neither has the passive part of the fibre stress"): the ground substance and the tendon fibres then resist speed; the muscle's passive fibre stress still does not.
- **`book/src/tissue/fibres.md`:134** ("The ground substance has one shear modulus for every direction"): with `matrix-anisotropic` it has two (5.23 and 1.41 kPa at 300 Hz, Gennisson's ratio 0.27).
- **`book/src/solving/coupling.md`:140** (the muscle's account): it gains the ledger's Prony line, the matrix's and tendon branches' dissipation.
- The 32 mm block of relaxed muscle (the damping chapters' wobble) rings at 9.5 Hz with the Prony matrix, not 12.5 Hz, and keeps 0.35 of its amplitude a period.
