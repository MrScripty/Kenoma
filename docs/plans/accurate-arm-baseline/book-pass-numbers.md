# Numbers the book pass must bring up to date

Collected from the reports of modelling rounds M-A and M-B and the I47 fix round (2026-11-16). Each value is old → new. Two tests that read the chapters (`every_path_is_in_the_chapter_tables…`, `fit_to_person_shows_each_persons_measurement…`) fail until these are applied. Re-measure before writing: later rounds may move them again.

**Book pass B1 (2026-11-17, commit 97c5e03c).** Every item below was re-measured on the model at `4ba8b1a4` and applied, or checked and left, as its **Done** line says. The values written into the chapters are the model's as the labs and tests print them (the lab readouts, `biomech_arm`'s `atlas_*`, `real_elbow` and `muscle_dynamics` tests and `models/arm/spec.toml`'s findings); where they differ from the list's values, the chapters follow the re-measurement. Both chapter-table tests pass. Sentences that will change again when the tissue's weight, inertia and damping become the defaults are gathered at the end, under "Re-check after the defaults change".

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

**Done** (97c5e03c): the tables; :66 (forces by the volume rule from holzbaur2007vol; the lowest bundle's 63 mm tendon, kwon2026 and lin2025); :62 teres major (fibres bounded by the MRI muscle length, a 37 mm tendon in place of 1 mm); :50 (fibre lengths from the table or, for a few muscles, from pooled studies); the worked example (biceps long 377.0 N and 17.14 N·m, brachioradialis 228.4 and 11.74, brachialis 441.5 and 11.85; brachioradialis now gives "almost as much" torque as brachialis, not more); step 1's totals (64.12 and −29.26 → 69.26 and −32.39 N·m).

**`book/src/arm/scaling.md`** table, columns raise sideways / pull down / elbow bend / elbow straighten / wrist to palm / wrist back, new (old):

- M1 0.35 (0.34) / 1.28 (1.35) / 0.80 (0.71) / 0.53 (0.49) / 0.94 (0.84) / 0.58 (0.49)
- M2 0.54 (0.53) / 1.32 (1.40) / 1.06 (0.94) / 0.66 (0.61) / 0.93 (0.83) / 0.73 (0.62)
- M3 0.42 (0.41) / 1.19 (1.26) / 0.88 (0.79) / 0.81 (0.74) / 0.73 (0.66) / 0.54 (0.46)
- M4 0.33 (0.32) / 1.17 (1.24) / 0.76 (0.68) / 0.48 (0.44) / 0.95 (0.85) / 0.83 (0.70)
- M5 0.38 (0.37) / 1.29 (1.37) / 0.95 (0.85) / 0.64 (0.59) / 1.34 (1.20) / 0.70 (0.59)
- Women, elbow bend / straighten: F1 1.83 (1.63) / 0.99 (0.90); F2 1.22 (1.09) / 0.80 (0.73); F3 1.34 (1.19) / 1.12 (1.03); F4 1.39 (1.24) / 1.01 (0.93); F5 2.06 (1.84) / 1.26 (1.16)
- Mean: pull down 1.25 (1.32), elbow bend 0.89 (0.79), elbow straighten 0.63 (0.57), wrist to palm 0.98 (0.88), wrist back 0.67 (0.57); raise sideways unchanged.
- Also :75–77 and :90 (49.85, 55.68, 0.712 → 55.92, …, 0.799) and :95, :110 ("five of the six columns"; elbow bending now has M2 above 1.0).

**Done** (97c5e03c): both tables; the worked example (55.92, 62.46, 0.799; 29.67, 33.13, 0.532; "eight tenths … a little over half"); steps 1–4 (62.46 N·m; 0.33 to 0.54; F5 2.06 times); step 6 (1.057 → 0.867; mean 0.889 → 0.786); :110 (four of six columns, M5 in wrist flexion and M2 in elbow flexion on the other side); "for every man but M2"; the summary ("four of six directions").

**`book/src/muscle/whole-arm-1d.md`**
- Step 7 (≈ line 300): 10 kg → 9 kg; biceps long fully on for a third of the lift; no muscle fully on in the hold (brachioradialis ends at 0.59); 39.52 → 34.84 J; 9.0 → 9.9 N·m.
- Stretching-tendon paragraph: "with every tendon reckoned at its slack length … the wrist ends 8.2° from its target" → the run leaves the wrist's range at about 1.3 s and stops; "no joint strays more than 1.06° … within 0.16° … 11.70 J … 10.83 J … 0.69 J … 0.68 J" → 1.67°, 0.11°, fibres 10.51 J, damping 0.87 J, gained 9.65 J, tendons 0.46 J; extra work over the rigid run's 9.85 J is 0.66 J.
- Rigid run (≈ line 312): 0.33°, 11.01, 10.14, 0.82, 0.70, 0.60 → 0.30°, 9.85, 8.98, 0.80, 0.68, 0.56.
- Step 6 stretching: largest distance 0.21°, fibre work 8.83 J, energy gained 8.13 J.
- From M-A: :88 latissimus forces; :108 brachioradialis on 2.80 µm, 1.39 → on 2.7 µm, 1.40; :109 the 0.94 rule → 1.00 (leg evidence); :110 "1.04 to 1.23 passes, … uses 1.13" → 1.23; :130–142 worked example (331.0 N, 15.04 N·m, 79 %); :212–241 strength tables (flexion at 15° −2.02 SD; Holzbaur ratios 0.89 / 0.63); :272 "0.40 … 1.32" → 0.40 … 1.25; :325 lowest latissimus tendon 1 mm → 63 mm; :337.

**Done** (97c5e03c): every item above, and with them, re-measured: :88 (latissimus by the volume rule, the 63 mm tendon); :94 (the eight muscles whose fibres are not the table's: anconeus, ECU, EPB, APL from benoit2025, supraspinatus and subscapularis pooled, triceps lateral from murray2000, teres major bounded); :108 (brachioradialis pooled 3.78 µm over 2.7, 1.40; ECRB now lieber1997acta and cromie2013, 1.26, in place of lieber1994's 3.0 µm); :109 (ward2009's 2.70 µm, 1.00); :110 (no value from 1.00 to 1.30 passes, best 2.02 SD low for 1.18–1.24, 1.23 used, adkins2021pnas and sanchez2015); the worked example (slack 215.03 mm, 0.8575, f_l 0.8948, f_p 0.0070, 377.0 N, 17.14 N·m, 90 %); whole-arm steps 1, 2 (1.180 of optimal, 373.4 N, 7.84 N·m: about the same force, not more) and 5 (0.778); the strength tables, the elbow-strength steps 1, 2 and 4 and the bending and straightening paragraphs; the Holzbaur ratios (0.89, 0.63, at most 0.81); the wrist strength table (11.5, 11.9, 17.9, 17.6 N·m) and its paragraph (flexion no longer agrees; 19.2 N·m at 50° of extension); the forearm fibre lengths (only ECRL 0.30 and FCR just under 0.40 leave the range); the cuff sarcomere ranges (1.44–3.23, 2.35–3.85, 2.13–3.71, 1.66–3.62 µm); the weight-curl worked example and steps 1–7 (10.45 J, 2.95 J, 8.58 J, −2.58 J, 7.87 J, activations 0.08 / 0.31 / 0.17 / 0.18 / 0.16 / 0.16, 1.07 J, 9.30 J, 1.43 J, 0.62°, 0.90, 0.21°, 8.83 J, 8.13 J, 9 kg, 34.84 J, 0.59, 9.9 N·m); the energy check (8.58 J); the seven-joint runs; "three very short tendons"; the summary. Not re-measured: :312's 5.8°, 4.3° and 2.7° with the activations asked for at the present instant (no test runs that variant now; the tests' doc comment still gives those values).

**`book/src/solving/coupling.md`** (≈ lines 130, 155): "between 17 and 42 Newton steps" → between 25 and 42.

**Done** (97c5e03c): both places.

**`book/src/muscle/load-sharing.md`** (≈ line 146): "The tendon is held at that length for the instant" → add "and taken to go on stretching at its present rate". Also ≈ line 207: the heaviest weight is now 9 kg.

**Done** (97c5e03c): line 146. Line 207 checked and left: it is the Arm26 `reach-task` lab, whose load still runs to 12 kg (its test, `muscle_leverage.rs`, still quotes 9 kg, 10 kg and 12 kg); the 9 kg limit is the `weight-curl` lab's, in `whole-arm-1d.md`.

**`book/src/solving/trust.md`** (≈ line 93): 48.6 / 63.6 / 30.7 N·m, "never more than 1.9 SD", "1.13 … the middle" → re-measure; flexion at 15° is now −2.02 SD.

**Done** (97c5e03c): extension 0.4 to 1.3 SD and 35.1 N·m at 40°; flexion 47.7 / 65.2 / 29.2 N·m, −2.02 SD at 15°; 1.23, and that no value passes.

**`book/src/muscle/activation.md`** (≈ line 122): "These values are assumed, not measured" → deactivation 85 ms is fitted to measured twitches.

**Done** (97c5e03c): a paragraph after "Twitches" (85 ms fitted so a biceps twitch relaxes to half in 76.9 ms, arney2025 and zoughaib2026) and the summary line.

**`book/src/skeleton/scaling.md`:33 and `skeleton/rigid-body.md`:111**: the arm now uses centres of mass 50.1 % and 42.9 %, not de Leva's 57.72 / 45.74 %.

**Done** (97c5e03c): `skeleton/scaling.md`'s table and worked example are de Leva's and its lab's, so they stay; a paragraph in its "Check against measurement" gives chambers2011's and ae1992's centres and the arm's 50.1 % and 42.9 %. `rigid-body.md`:111 checked and left: it quotes de Leva's measurement and points to `scaling.md`.

## From round M-B (cartilage 6 MPa, ν 0.4)

**`book/src/joints/real-elbow.md`**: "0.7 MPa and a Poisson's ratio of 0.495" → 6 MPa and 0.4; the laxity, varus, cut and congruence tables, the curl's numbers (now measured with M-A and M-B together: fibre work 8.693 J, 1735 steps, slide 1.17 mm, tip 1.8°, deepest overlap 16.8 %, peak 405 N at 26°, 301 and 109 N, holding 218 N, 20.7 and 11.1 times the weight, heat 0.003 J, left over 7.985 J, ligaments 2.7 mJ, cartilage 23.4 mJ), the lab's holding forces (217.6 / 276.7 / 301.6 N), and the posterior-bundle strain at 140° (8.41 %). See the M-B report section in `models/arm/ligament-solid-report.md`.

**Done** (97c5e03c), from the `real-elbow` lab and `real_elbow.rs` run on this code (the congruence numbers differ from the M-B report's, which were measured before M-A): the cartilage; the worked example (2.46°, 8.47 %, 10.9 mm, 40.3 N, 1.92 N·m, 96 %); lab steps 1–7 (16.1 N; 1.3° at 130°; varus 12.2 % / 3.6 % / 3.68° and the overlap notice; 9.1 % at 140°; cut 13.5° and 29.2°; hanging 14.2 and 2.1 N; 160.2 / 11.2 N, 1.33 MPa, 274 mm²; holding 277 N, fourteen times, 212–303 N, and at 140° 8.4 % with no warning); the congruence table (3.83° and 1.13 mm hanging, 2.11° and 0.51 mm, 2.73° and 0.62 mm; single steps 6.3°); 1.8 mm for the fourteen moment arms; the laxity, cut and strain tables; the mean 2.29°; the gaps (1.39°, 2.22°, 2.82°); the stiffness (1.76 / 2.28 / 2.76 / 3.19°, 0.88, 1.71 to 0.76, 2.2 N·m/°); without the radial head 6.9 / 5.9 / 5.0 / 4.3°; the failure-strain paragraphs (98 %, valgus about 143° and 9.2 %, unloaded 8.4 %, holding short of the mark); overlaps 7.0 / 10.7 / 13.0 / 16.8 % and the varus case past the quarter (29.4 %); pressure and area (156–160 N, 1.31–1.33 MPa, 270–274 mm², "just below the measured range", 0.63 MPa over 55 mm², 2.3° at 60°); the curl and energy tables and text; the cartilage's source in "leaves out"; the summary.

**`book/src/joints/contact.md`**: E = 0.7 MPa, ν = 0.495, S = 23.6 MPa → 6 MPa, 0.4, S = 12.86 MPa; "12.6 / 12.8 MPa per mm" → about 6.9 MPa per mm.

**Done** (97c5e03c): kahmann2023's 6 MPa and 0.4, S = 12.86 MPa, 6.88 and 6.95 MPa/mm; rahman2018mcl's values kept as the other elbow model's; the models comparison (four models within a factor of two and a half); "leaves out" and the summary. The worked example of a ball in a 0.7 MPa layer is the lab's and stays.

**`book/src/joints/what-a-joint-is.md`**: steps 3 and 6 were measured with the old cartilage; re-measure.

**Done** (97c5e03c), from the `six-freedoms` lab: step 1 (−1.55 N·m, 26.9 mJ), step 2 (3.0 and 0.2 mJ), step 3 (0.38 mm, 581 N, 92.5 mJ), step 4 (21 N, twenty-five times), step 5 (7.8 N), step 6 (12.4 N·m, eight times, 713 N), step 7 (below 18 mJ, 92 mJ), and the laxity paragraph (1.55 N·m).

**Found in this pass, not listed: `book/src/joints/balance.md`**, the `joint-balance` lab after M-B. **Done** (97c5e03c): step 1 (1.44° and 1.84°, 8 steps, 2.46°, 40.4 N, 16.1 N), step 2 (the residual's course), step 3 (3.65°, 1.18° more, 73.7 N), step 4 (3.68°, 39.2 N), step 5 (10 steps, 13.5°, 105 N), step 6 (25 steps), step 7 (1.39°, 2.22°, 2.82°, 0.8°), and the checks (2.46°, 1.3 SD, 11.0°).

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

**Checked, no change** (B1): the toggle is off, so every sentence is still right. The optional teaching sentences are new material for whoever extends `linear-systems.md` and `elements.md`, and are left to them.

## From round P6 (stress display)

No sentence of the book states a number this round changed. Proposed additions, for the chapter writer:

- **New lab `stress-inside`** ("The stress inside a muscle", `crates/biomech_labs/src/labs/tissue/stress_inside.rs`) is in the lab list but in no chapter. r12c §7 proposes a section "Reading stress out of a body" after `book/src/tissue/stored-energy.md` (where `stress-stretch` is) or after `elements.md`: stress at sample points, averaging to corners, patch recovery, why a cell-constant pressure alternates, and checking a stress picture by the force through a cut (the lab's readouts give that check: 52.9–56.1 N through the planes against 54.05 N on the clamp).
- **`book/src/tissue/elements.md`** (the brick with mean dilatation): one sentence could say that the pressure is one number per brick and that pictures average it to the corners (`reports/p6-stress-display.md` §1.1).

**Done** (97c5e03c): the sentence in `elements.md`, after "One volume ratio for each brick". **Not done:** the section and the lab's placement are a new section of a chapter, not a number change; B1 wrote no new chapter material. They remain for the chapter writer.

## From round P3 (solver speed-ups as toggles, 2026-11-17)

No default changed, so no number the book quotes has moved. Sentences the pass may add to or sharpen, with the report's section (`reports/p1-solver-performance.md`, P3):

- **`book/src/tissue/equilibrium.md`:135**, "Far from balance the tissue's stiffness matrix can be of that kind": measured on the arm's curl, the exact matrix fails to factorise in 73–90 % of the iterations, 62 % of the failures with more than 10 N unbalanced, yet 36 of the 38 balances reached are strict minima and the other two are flat to within 0.1 N/m (P3.4).
- **`book/src/tissue/equilibrium.md`:133 and :184** (the line search halves the step): an interpolating line search was tried and needed more iterations on the arm (P3.6); the halving stays.
- **`book/src/solving/linear-systems.md`:35** (the minimum-degree order): on the arm's nine slender bodies a nested-dissection order gives 2.1–3.8 times the factor's entries and 5.8 times the time of a factorisation (P3.7).
- **`book/src/solving/stiff-steps.md`:195** ("A rule can keep both for several steps and renew them only when Newton's method starts to struggle"): reusing the factor for up to three steps was measured on the arm and lost (P3.6).
- **`book/src/solving/coupling.md`:130** (each search costs more the further the step goes): the curl with growing steps, P3.8.

**Done** (97c5e03c): all five, each as a sentence or two after the one named (the report's P3.4 gives 72–90 %, used in place of 73–90 %; reuse cost 1.21 times; growing steps 22 % fewer steps, 13 % more iterations, 1.17 times the cost). The summary line :184 is unchanged. These numbers were measured on the tissue curl and are listed again under "Re-check after the defaults change".

## From tissue round 10 (2026-11-17)

No number the book quotes changed. One statement is now out of date:

**`book/src/tissue/bodies-from-surfaces.md`** (line 211, "Tendon inside the belly"): "No chapter of this book adds internal tendon." The tissue arm now builds internal tendons for the biceps, brachialis, brachioradialis and ECRL, with fibres running onto them in a field fitted to the measured fibre length (`crates/biomech/src/tissue/internal_tendon.rs`, `FibreField::solve_along`; `reports/tissue-round10-fibre-fields.md`). The muscle-body table of `models/arm/tissue-report.md` changed for those muscles (fibre paths, mean fibre angles, muscle volume), if a chapter is written from it.

**Done** (97c5e03c): the "leaves out" item now says what the tissue arm adds and where the fit falls short (short head of biceps, brachioradialis). No chapter is written from `tissue-report.md`'s muscle-body table; the chapter's own numbers are the `fibre-field` lab's and did not change.

## From round P5 (the tissue's weight and inertia; `reports/p5-tissue-dynamics.md`)

Nothing changes while the toggles are off (the default). If the owner turns weight or inertia on by default, these sentences change:

- **`book/src/solving/coupling.md`** :3 "A muscle with no mass of its own…", :17 "The tissue has no mass, so nothing in that search needs an acceleration", :29 "One more consequence of masslessness: the forces … add up to nothing" (with weight and inertia they add up to the tissue's weight less the rate of change of its momentum), :140 "The muscle has no mass, so it has nowhere to keep energy except in its passive structures" (it also keeps kinetic and gravitational energy); the four lines of the step gain the tissue's integrator step.
- **`book/src/tissue/equilibrium.md`** :23 "The tissue has no mass here, so nothing overshoots or swings" and :174 "The tissue here has no mass and moves through no time" stay true of that chapter's statics but should point to the new treatment.
- **`book/src/solving/stiff-steps.md`**: the tissue's own integrator (trapezoidal / Bossak / backward Euler) and backward Euler's numerical damping of a 10–14 Hz wobble (0.365 of the amplitude a period at 5 ms on the 40 mm block) belong beside TR-BDF2.
- **`book/src/tissue/fibre-speed.md`** :39 "the step is still a search for the lowest point of an energy": with inertia the energy gains `½ c (x − x̂)ᵀ M (x − x̂)`.

**Checked, no change** (B1): the toggles are still off, so each sentence is right today. All four are listed under "Re-check after the defaults change".

## From round P8 (replay player; `reports/p8-replay-player.md`)

No number changes. Proposed additions to **`book/src/appendix/build.md`**:

- :14, the `crates/kenoma_desktop` row: "The desktop application, which draws the same laboratories natively and replays recorded tissue runs with their stress."
- The task table after :49: "Replay a recorded tissue run | `cargo run --release -p kenoma_desktop -- --replay models/arm/recordings/elbow-curl.kenrun`".

**Done** (97c5e03c): both.

## From round P7 (semismooth contact and switching counts; `reports/p7-semismooth-contact.md`)

Nothing changes while the toggles are off (the default), and no chapter quotes P3's reading that the iterations spent below 1 N come from contact switching. If a chapter is written on the solver's cost, it should give P7's count instead: only 403 of the 2,542 iterations taken below 1 N in the 2 kg curl (16 %) follow a contact switch. If `semismooth` were turned on by default, **`book/src/tissue/contact.md`** :61–65 and :193 (the penalty sized for a twentieth of a brick at the largest pressure; "too soft a penalty and the bodies sink") would describe only the search's matrix, because the gaps of pressed points would close exactly.

**Checked, no change** (B1): the toggle is off, and B1's additions to `equilibrium.md` do not say where the near-balance iterations come from.

## From round P9 (the tissue's damping and energy ledger; `reports/p9-tissue-damping.md`)

Nothing changes while the toggles are off (the default). If `damping=voigt` is turned on by default with inertia, these sentences change:

- **`book/src/solving/coupling.md`:140**, "The muscle has no mass, so it has nowhere to keep energy except in its passive structures". With inertia and damping, the muscle also keeps kinetic and gravitational energy, and it loses energy through its ground substance's viscosity. The muscle's account then gains the ledger's viscous and numerical lines.
- **`book/src/tissue/fibre-speed.md`:29**, "the passive part pulls the same whether the fibre is moving or not". This stays true of the fibres. Beside it belongs the ground substance's new stress, in proportion to its rate of shape change (Kelvin–Voigt, η = 25 Pa·s).
- **`book/src/solving/stiff-steps.md`**: backward Euler's numerical damping of the wobble (P5) now adds to a material damping. With η = 25 Pa·s, the 32 mm block keeps 0.150 / 0.082 / 0.028 of its amplitude per period at 2.5 / 5 / 10 ms under backward Euler. Under Bossak 0.5 it keeps 0.29–0.31 at every step.

**Checked, no change** (B1): the toggles are still off. All three are listed under "Re-check after the defaults change".

## From round P10 (shared-surface interfaces; `reports/p10-shared-interfaces.md`)

Nothing changes while the toggles are off (the default), and they are not recommended on the atlas surfaces. If the shared interfaces are adopted after gap-free surfaces are built, these sentences change:

- **`book/src/tissue/contact.md`:182**, "Muscles slide over each other and over bone with nothing to hold them back, and no chapter of this book adds friction between tissues": the interfaces add R13c's bounded shear of loose tissue (`τ_max tanh(k_t δ/τ_max)`, measured within 2 % of the law on two blocks).
- **`book/src/tissue/contact.md`:5 and :7** ("kept out of each other"): neighbouring muscles would be held together across one surface, sliding but not parting; contact would remain for bone, cartilage and skin.
- No number quoted in the book changes.

**Done in the book pass, 2026-11-28** (checked): the shared interfaces are still not used between muscles, so `contact.md`:182 and :5/:7 stand. The fascia sleeve of tissue round 18 holds the muscles through P10's interface with a new frictionless law that may lift off; `interfaces/interface-laws.md` now says so ("Touching a sheet"). No number changed.

## From tissue round 12 (the triceps; `reports/tissue-round12-triceps.md`)

Nothing changes while the variants are not adopted. If the owner adopts the medial head's 85 mm (variant `medial-85`), these sentences change:

- **`book/src/arm/anatomy.md`:98**, "The medial head's path is almost exactly as long as its fibres, which leaves it a tendon of a few millimetres": with 85 mm fibres it has a tendon of 25 mm.
- **`book/src/muscle/whole-arm-1d.md`:325**, "The tendon slack length of the medial head of triceps comes out at 3.8 mm. The table gives this head the fibre length of the lateral head, 114 mm": 25.0 mm, from a derived 85 mm (R14a2); the medial head leaves the list of near-rigid tendons (four remain).
- Elbow extension strength as the build report quotes it (35.6, 35.1, 35.4, 38.3 and 39.4 N·m against Frey-Law 2012; 0.63 of Holzbaur 2007's men) becomes 37.2, 37.0, 37.7, 40.6 and 41.4 N·m and 0.665, wherever a chapter quotes it.
- If `triceps_origins` were adopted, `book/src/arm/anatomy.md`:98's "the lateral head and the medial head start on the back of the humerus, above and below the groove of the radial nerve" would become true of the tissue model too; no chapter sentence states the present fibre-span rule. It is not recommended (the report's section 3).
**Checked, no change** (B1): off and not recommended; nothing to apply.

## Re-check after the defaults change

The owner has agreed that the tissue's weight, inertia and damping become the defaults once the research on damping values is in. Then the committed 2 kg tissue curl is re-recorded and these sentences have to be re-measured or rewritten. Line numbers are those after B1.

Measured on the 2 kg tissue curl as committed (written in B1; re-measure on the new recording):

- **`book/src/tissue/equilibrium.md`:135**: the exact matrix unusable in 72 to 90 % of the Newton steps, nearly two thirds of the failures above 10 N; 36 of 38 balances strict minima, two flat to within 0.1 N/m (P3.4). The mass term adds to the stiffness and will move all of these.
- **`book/src/tissue/equilibrium.md`:133**: the interpolating line search took more Newton steps than halving (P3.6).
- **`book/src/solving/linear-systems.md`:35**: nested dissection 2.1 to 3.8 times the factor's entries and 5.8 times the time (P3.7).
- **`book/src/solving/stiff-steps.md`:195**: reusing the factor for three steps cost 1.21 times as much (P3.6).
- **`book/src/solving/coupling.md`:130**: growing steps, 22 % fewer steps, 13 % more Newton steps, 1.17 times the cost (P3.8).
- **`book/src/appendix/build.md`**, the replay row: the file name of the committed recording (`models/arm/recordings/elbow-curl.kenrun`); keep it if the new recording replaces it under the same name.

Written for a tissue without mass, inertia or damping (P5, P9; rewrite when the defaults change):

- **`book/src/solving/coupling.md`** :3, :17, :29, :140, and the four lines of the step (P5 and P9 above).
- **`book/src/tissue/equilibrium.md`** :23 and :174 (P5 above).
- **`book/src/tissue/fibre-speed.md`** :29 and :39 (P5 and P9 above).
- **`book/src/solving/stiff-steps.md`**: the tissue's own integrator and the numerical and material damping of the wobble (P5 and P9 above).

No other number in the existing chapters comes from the tissue curl's recording: the arm chapters' curls are the line-muscle `weight-curl` lab and the line-muscle real elbow, which the tissue defaults do not touch.

### Round P17: the defaults changed (`reports/p17-new-defaults.md`)

The defaults changed on 2026-11-17 (`biomech_arm::tissue_defaults`; `TISSUE_PATH=legacy` restores the earlier path) and the committed 2 kg tissue curl was re-recorded with them. Every sentence listed above in this section now has to be re-measured or rewritten. In addition:

- The five P3 sentences above (`equilibrium.md`:133 and :135, `linear-systems.md`:35, `stiff-steps.md`:195, `coupling.md`:130) were measured on the default path of that time. On the new path the exact stiffness is never tried first (`ncg,lm=100`: every step is a shifted one, 0 of 1,079 exact tries in the 12 steps), so ":135, unusable in 72 to 90 % of the Newton steps" no longer describes what the simulator does; say instead that it adds a shift that shrinks with the unbalanced force and repairs the matrix only when that fails (P11's sentence above).
- **`book/src/tissue/stored-energy.md`:67, :161; `muscle/tendon.md`:132; `tissue/fibre-speed.md`:29, :160; `tissue/fibres.md`:134; `solving/coupling.md`:140**: P14's list above now applies. Two numbers differ from P14's: the matrix's branches are linear in the deviatoric Green strain (an exact free energy, `matrix=prony`), not P14's isochoric form, and the ground substance's cross-fibre modulus is per muscle: brachialis 0.27 (measured), both heads of biceps 0.69 (derived from wave speeds), the rest 0.27 (derived) of the along-fibre modulus (`fibres.md`:134: "5.23 and 1.41 kPa at 300 Hz" holds for brachialis; biceps 5.23 and 3.62 kPa).
- **`book/src/solving/saddles.md`:91** and P16's list: the balance now stops on the energy test (`estop=1e-6`) below 1 N, with no node left above 1 % of the smallest active muscle pull, and the force test is per unit of node volume (a node of a partly filled cube held to its share of the 10 mN, down to 1 mN).
- **`book/src/solving/energy-ledger.md`**: the ledger's Prony line now has a true free energy behind it (the report's section 2); quote the fast curl's ledger from the report's section 6 if the chapter quotes the arm.

**Done** (book pass P17, 0a4d7c7f), for this section and the one above, against `fad6e0bd` and P17's section 10: `equilibrium.md` :23 (points to weight and inertia), :133 (the line-search trial qualified as made on the massless path), :135 rewritten (the fading shift of `lm=100` with Newton–CG on the exact matrix, the repair only when the shifted matrix fails; P11's 73 %, 3,920 of 5,357, and 40 of 132 below 1 N, as measured on the massless path), :174 and "More than one valley" (pointers); `saddles.md`:91 and the paragraph after it (P16's reading; the energy stop and 1 % cap with section 10's 34 % / 18 %, 0.0001°, 0.004 N·m; the summary bullet); `coupling.md` :3, :17, :29, :140, step line 3, :130 (qualified as massless), leaves-out and Next; `stiff-steps.md`:195 (qualified) and the "Fast motion" item (the tissue's integrators, damping); `fibre-speed.md` :29, :39, mass and speed items; `stored-energy.md` :67, :161; `muscle/tendon.md`:132; `fibres.md`:134 (gennisson2010 registered in `reference/sources/book-pass-p17.toml`; 0.27 brachialis measured, 0.69 biceps and 0.27 elsewhere derived; 5.23/1.41 and 5.23/3.62 kPa); `damping.md` (a new section on the Prony matrix: 448 Pa to 5.3 kPa, tan δ ≈ 0.33 from 0.01 to 800 Hz, Green branches with an exact free energy, the 9.5 Hz block keeping 0.35; tendon branches); `energy-ledger.md` (the relaxing-branches line; the fast curl's books from P17 section 6.3); `inertia.md` (a section "The simulator's arm" with section 10's curl: MET, 110.5°, 0.29°, stray 1.86°, 6.72 N·m, 5,318 iterations, 9.3 a solve, 969 s, 0.38 / 0.39 mm, 13.97 / 11.11 J, and the comparison 1.10°, 2.29 N·m, 44.5 N, 0.8–3.9 mm; the consistent start); `tissue/weight.md` (the arm carries its weight by default); `accuracy/stress.md` (the fibre-stress check qualified; the recording's leaves-out item for stress file version 3). `linear-systems.md`:35 checked and kept: the orders' fill and time depend on the matrices' pattern, which the mass term and the shift do not change. `build.md`'s replay row kept: the re-recorded curl has the same name. **Not re-measured** (each is a whole-curl run on the new path, not made in this pass): P3.6's line search and factor reuse, P3.8's growing steps, the near-balance counts of P11/P16 with the new defaults; the sentences now say they were measured without the tissue's mass.

### Round P17: the medial head of triceps at 85 mm (adopted; tissue round 12's change 1)

`spec.toml`, `arm.json` and `tissue.json` were rebuilt. Tissue round 12's list above now applies, with these measured values (workspace tests of this round; each chapter-matching test below fails until its chapter and its quoted number are brought up to date together):

- **`book/src/arm/anatomy.md`:98** "a tendon of a few millimetres" → 25.0 mm; the chapter's fibre table row for the medial head 11.4 → 8.5 cm and its force 285.8 → 383.4 N (`arm_part.rs` `every_path_is_in_the_chapter_tables…`, `the_tendons_and_forces_the_anatomy_chapter_singles_out`); :189 the negative side fully active −32.39 → −34.26 N·m (`joint_levers_reproduces_the_worked_example`).
- **`book/src/muscle/whole-arm-1d.md`:325**: 3.8 mm → 25.0 mm (four near-rigid tendons remain). :295 (the `weight-curl` lab): fibre work 8.58 → 8.67 J, stretch −2.58 → −2.49 J, energy gained 7.87 → 7.96 J, biceps long in the lift 0.31 → 0.32, brachioradialis 0.17 → 0.18 (`weight_curl_gives_the_numbers_its_chapter_quotes`). :310: fibre work 9.85 → 9.88 J (`the_whole_arm_moves_a_held_kilogram_to_a_target_pose`); the stretching-tendon run's figures (`…with_stretching_tendons`, 0.711 against 1.004 in its assertion) need re-reading from the test's output.
- **`book/src/joints/real-elbow.md`:137–144**: fibre work 8.579 → 8.667 J (hinge) and 8.693 → 8.770 J (real elbow); 715 → 714 and 1,735 → 1,753 steps; largest slide 1.17 → 1.19 mm; deepest cartilage overlap 16.8 → 17.4 %; peak joint force 405 → 408 N at 26°, 301 → 303 N ulna, 109 → 110 N radius; holding 218 → 225 N; 20.7 → 20.8 and 11.1 → 11.5 times the weight; energy gained 7.985 → 8.062 J; ligaments 2.7 mJ, cartilage 23.4 → 24.7 mJ (`real_elbow.rs` `the_real_elbow_curls_the_weight…`, `joints.rs` `the_real_elbow_agrees…`).
- **`book/src/arm/scaling.md`:92–111** and its tables: the model's elbow bending at its own size 55.92 → 55.82 N·m and at M1's size 62.55 → 62.43 N·m; elbow straightening ratios rise (M1 0.53 → 0.57; the column has to be re-read whole) (`fit_to_person_*`).
- **`book/src/interfaces/remeshing.md`:71, :79**: the remeshed long head of biceps has 2,636 triangles, not 2,634 (its atlas surface was made free of overlap again with the new medial head; `interfaces_remesh.rs`); the rest of the worked example to be re-read from the lab.
- **`models/arm/tissue-report.md`**: rebuilt, the overlap relaxed over 9 stages instead of 6 (0.17 mm left between muscles as the contacts measure it, 0.65 mm before). Any chapter sentence that says the shapes are made free of overlap "over 6 balances" changes to 9.

**Done** (book pass P17, 0a4d7c7f), re-measured on `fad6e0bd` (tests and labs run in this pass): `anatomy.md` the medial head's row 8.5 cm, 383 N, the triceps paragraph (25.0 mm, the derived 85 mm with friden2001deltoid), step 1 −34.26 N·m; `arm_part.rs`'s anatomy test now holds the 25.0 mm (it held "a few millimetres"). `whole-arm-1d.md`: nine exceptions to the fibre table (the medial head's 8.5 cm), :325 (two short tendons; 3.8 → 25.0 mm), the weight-curl steps 2–7 and the energy check (8.67, −2.49, 7.96 J, 0.32, 0.18; no weight 1.16 and 2.49 J; fast 9.39 J, 0.61°, 0.91; stretching 0.22°, 8.92, 8.22 J; 9 kg 34.93 J), the seven-joint runs (rigid 9.88 / 0.87 / 9.01 J; stretching 1.67°, 0.11°, 10.55 / 0.87 / 9.68 J, 0.67 J more, 0.47 J in tendons) and "two very short tendons"; `atlas_shoulder.rs`'s quoted values with them. `real-elbow.md`: the curl tables and text (8.667 / 8.770 J, 714 / 1,753 steps, 1.19 mm, 17.4 %, 408 / 303 / 110 N, 225 N, 20.8 and 11.5 times, heat 0.004 J, 8.062 J, 24.7 mJ; summary 408 N) and the lab's holding forces (280 N at 60°, 220–305 N, 304 N at 25°, 225 N at 110°, the posterior bundle 8.3 % at 140°); `real_elbow.rs` and `joints.rs` hold the new values. `arm/scaling.md`: the worked example (55.82, 62.60, 62.43, 0.798; 31.55, 35.38, 35.37, 0.568), steps 1, 3, 4, 6 (62.43, 63.02, 1.062 → 0.871, 0.897 → 0.793), both tables (straightening 0.57 / 0.72 / 0.88 / 0.53 / 0.74, M5 bending 0.97, mean 0.69; women 1.76/0.97, 1.19/0.81, 1.31/1.13, 1.36/1.04, 2.08/1.39). `interfaces/remeshing.md` and `interfaces_remesh.rs`: the whole worked example and steps re-read from the lab (the atlas surface itself changed: 189.3 cm², 2,636 triangles, 6.26 mm, 52.3°, 2.06 mm, −2.4 %, 0.126 mm, −11.3 %; 5,386 / 2,536; free 0.24 %, origin −50 %, humerus −12 %; 8 mm 710 and −8.7 %; 3 mm 2.14 mm). No chapter says "over 6 balances". **Still failing:** `atlas_shoulder.rs` `the_whole_arm_moves_a_held_kilogram_with_stretching_tendons`, at its assertion that the medial head's fibres stay below 1.0 of optimal (they reach 1.004 with the 25 mm tendon): a property of the model, not a chapter number; widening the bound is the owner's call and was not done. And `biomech_labs` `joints.rs` `the_real_elbow_agrees_with_the_arm_tests…`, past the numbers it now holds: holding 2 kg, the `real-elbow` lab balances at 139° when reached from 138°, 110° or a fresh start, but not when stepped back from 140° ("No balance exists at this bend within 45° of rest…"): a path dependence of the lab's warm start with the new arm, not a chapter number; left failing.

## From book round B2b (chapters C3 `solving/multigrid.md` and C5 `solving/fast-methods.md`)

Sentences in chapters this round does not own that the two new chapters make stale or that should now point to them:

- **`book/src/solving/linear-systems.md`, "What this model leaves out", first item:** "The simulator has none; where iteration would be slow it factorises." The simulator now has a smoothed-aggregation multigrid preconditioner (off by default); the item could point to [Pressure as an unknown, and multigrid](multigrid.md) instead.
- **`book/src/solving/linear-systems.md`, "Bodies too large to factorise":** "The bodies of this book are far smaller." The multigrid chapter gives the measured crossover (block: between 3 and 2 mm; arm: est. 2.5–3 mm) and could be linked here.
- **`book/src/solving/linear-systems.md`, last line ("Next")** leads to `coupling.md`; with the new chapters it should lead to the next chapter in SUMMARY.md (C2 `saddles.md` if present, otherwise `multigrid.md`).
- **`book/src/solving/trust.md`, last line ("Next")** leads to `arm/anatomy.md`; it should now lead to `fast-methods.md`, which itself leads to `arm/anatomy.md`.
- **`book/src/solving/multigrid.md`, last line,** leads to `coupling.md`; if C4 `inertia.md` or C2 `saddles.md` are placed differently from r12-synthesis's layout, adjust it.
- **The 2 kg curl's whole-run time (about 17 minutes at 8 mm, `multigrid.md`, "Why the factorisation runs out")** is R12c's 16.6 min (commit `ec145f38`); if the curl is re-timed after P5–P10, update it there.

**Done** (book pass P17, 0a4d7c7f): the leaves-out items of `linear-systems.md` (multigrid and its measured crossover); `trust.md`'s Next leads to `fast-methods.md`, whose Next leads to `interfaces/remeshing.md`; `multigrid.md`'s Next already leads to `coupling.md`, as SUMMARY.md has it; the curl's time "about 16 minutes" (P17 section 10's 969 s). Also linked: `interfaces/tendon-volumes.md` → `accuracy/convergence.md` and `accuracy/other-methods.md` → `shapes/swept-sections.md`, the part order of SUMMARY.md.

## From book part B5, "Shapes from numbers" (C21–C24)

The new part sits after "Solving"; the part "How good is the answer?" was not on this base, so the lead places the two when both are merged. Sentences in chapters this part does not own that should change:

- **`book/src/solving/trust.md`:154**, "Next: … the book turns to the thing itself: [the arm, piece by piece]": the next chapter is now [A muscle from a few numbers](../shapes/swept-sections.md) (or the first chapter of whichever new part follows "Solving").
- **`book/src/arm/scaling.md`:160**, "Next: [What the model leaves out](limits.md)": the next chapter is now [One muscle, many people](shape-variation.md).
- **`book/src/tissue/bodies-from-surfaces.md`:211**, "No chapter of this book adds internal tendon": [Coordinates that live in the muscle](../shapes/muscle-coordinates.md) now treats internal tendon as a sheet in muscle coordinates, and the potential that ends on it and conducts along the muscle (round 10's `FibreField::solve_along`); round 10's internal tendons are also in the arm's spec.
- **`book/src/arm/limits.md`** (not yet written): should list that no muscle is shaped to a person and no arm muscle has a shape model (C24), and that the swept and O-grid muscles are built but not solved (C23).

**Done** (book pass P17, 0a4d7c7f): `trust.md`'s Next (now to `fast-methods.md`, the chapter after it); `scaling.md`'s Next was already `shape-variation.md`; `bodies-from-surfaces.md`'s internal-tendon item points to `shapes/muscle-coordinates.md` and `interfaces/tendon-volumes.md`. **Not done:** `arm/limits.md` is still unwritten ("This chapter is being written"); its items (B5, B4) are for its writer.

## From round P12 (replay player follow-ups; `reports/p12-replay-followups.md`)

No number or sentence of the book changes: the book does not describe the recording or stress file formats or the player's cut and dialogs. If P8's proposed additions to **`book/src/appendix/build.md`** are made, the `crates/kenoma_desktop` row could add "opened with its own or the desktop's file dialog".

**Done in the book pass, 2026-11-28** (checked): no chapter describes the file formats or the player's dialogs; the optional `build.md` wording was not added.

## From the scaling-rule change (owner's ruling 2026-11-17; `reports/scaling-rule-change.md`)

`ArmDefinition::scaled` no longer scales optimal fibre lengths with stature (`son2024`, `murray2000`): peak force now grows with body mass alone (× μ, not μ/λ), tendon slack lengths take up the growth of the path (derived; floor 1 mm), and torque near each muscle's optimum grows by about μλ, so **stature no longer drops out of strength**. `arm/scaling.md` is rewritten to match (and its "Next" now leads to `shape-variation.md`, B5's item above). Sentences elsewhere that assume the old rule, with the new values as the labs print them (re-measure before writing):

- **`book/src/muscle/whole-arm-1d.md`:193–201**, the proportional-scaling table and the sentence after it. Row 1 must drop "fibre and tendon lengths" (fibres unchanged; tendons take up the growth of the path); maximum isometric force × 1.254 (not 1.254 ÷ 1.047 = 1.197); joint torque ≈ 1.254 × 1.047 = 1.313 near each muscle's optimum, less elsewhere. :201 "Fibres and paths grow together … does not depend on stature" is now false: the fibres keep their length, and strength grows with body mass and, through leverage, with stature. :203's caution on the volume rule stands; it could cite `son2024` (leg muscle mass ∝ body mass^1.3).
- **whole-arm-1d.md elbow-strength steps:** step 1, 64.69 → 65.20 N·m (+0.35 → +0.39 SD) and 38.26 → 39.92 N·m (−1.07 → −0.93 SD); step 2, the fall to the model's own size is now 51.59 ÷ 65.20 = 0.791, not 65 ÷ 81.5 = 0.798 (moving the body mass alone, at one stature, still scales in proportion to it); step 3 "no torque changes" is false: at 1.6 m and 81.5 kg the model bends with 63.83 N·m at 90°; step 4's shares at 15° and 110° to re-measure.
- **whole-arm-1d.md strength tables (≈ :214–228)**, columns "Model at 1.801 m, 81.5 kg" and "Difference": bending 15° 29.2 → 30.3 (−2.02 → −1.93 SD), 40° 47.7 → 49.5 (−1.02 → −0.91), 65° 65.2 → 67.1 (+0.17 → +0.32), 90° 64.7 → 65.2 (+0.35 → +0.39), 110° 54.0 → 54.9 (−0.17 → −0.11); straightening 15° 35.6 → 35.7 (−0.41 → −0.40), 40° 35.1 → 36.0 (−1.05 → −0.99), 65° 35.4 → 36.5 (−1.28 → −1.20), 90° 38.3 → 39.9 (−1.07 → −0.93), 110° 39.4 → 41.3 (−0.56 → −0.38). The "own size" column is unchanged.
- **whole-arm-1d.md "Bending" and "Straightening" paragraphs (≈ :230–236):** "within a fifth of a standard deviation … at 65° and 110°" → at 110° only (65° is +0.32); "2.02 standard deviations below the mean at 15°, outside the band the calibration asked for" → 1.93, inside it (the brachialis calibration was done under the old rule; report, choice 5); "0.41 to 1.28" → 0.38 to 1.20; "between 35.1 and 39.4 N·m" → 35.7 and 41.3.
- **whole-arm-1d.md:241** (five more men): 0.89 → 0.90, 0.63 → 0.64, "no more than 0.81" → 0.83 (M3).
- **whole-arm-1d.md:272** (shoulder): 0.40 → 0.41, 1.25 → 1.29.
- **whole-arm-1d.md:328** ("scaling to another size assumes the same shape") stands; it could add that fibre lengths are kept at every size.
- **whole-arm-1d.md:336** (summary): "within two standard deviations … at four of five angles … and 2.02 below it near the straight arm" → at all five angles, 1.93 below near the straight arm; "0.41 to 1.28" → 0.38 to 1.20.
- **`book/src/solving/trust.md`:93**: "between 0.4 and 1.3 standard deviations: at 40° it gives 35.1 N·m" → between 0.4 and 1.2; 36.0 N·m. Its flexion sentence (47.7 / 65.2 / 29.2 N·m, −2.02 SD at 15°, "1.23, and that no value passes") → 49.5 / 67.1 / 30.3 N·m, −1.93 SD; whether any value now passes needs the calibration sweep rerun.
- **Wrist (`whole-arm-1d.md`:250–260)**: the wrist table and paragraph use the unscaled model (`wrist_strength_compared_with_measurements`) and do not change. Holzbaur's five men (`wrist_strength_compared_with_each_man_of_holzbaur_2007`): flexion mean ratio 0.98 → 1.01, extension 0.67 → 0.69, if any chapter quotes them.
- **Model files:** `models/arm/spec.toml` findings and `models/arm/build-report.md` "Strength." item are updated in this round (the rule, and the σ refit 49.6 (SE 3.7) under it). Not updated: the elbow flexors' `tendon_slack_length` provenance in `models/arm/arm.json` (and the operating rule in the spec), which describes a calibration "with the model scaled to the size of the 30 men" under the old rule; the ignored sweep `sweep_the_elbow_flexors_operating_length_against_frey_law_2012` in `muscle_dynamics.rs` would give the new result. `reports/r14a2-triceps-fibre-scaling.md` section 2.3 ("This is the owner's decision; it is not changed here") is now decided.
- **`book/src/appendix/glossary/muscle.md`:169**, "Proportional scaling — … multiplying every length by one number": the arm's scaling now keeps optimal fibre lengths; the entry could say so or point to `arm/scaling.md` (the arm glossary's "Stature ratio" and "Body-mass ratio" are updated in this round).
- **`book/src/arm/shape-variation.md`:61** ("At the same fibre length … 1.874 times as strong") is about volume, not body size; it stands.

**Done** (book pass P17, 0a4d7c7f), re-measured on `fad6e0bd` (with the 85 mm medial head, so extension differs from this list): `whole-arm-1d.md` the scaling table and the sentence after it (fibres kept; force × 1.254; torque ≈ 1.313 near optimum), step 1 (65.05 N·m, +0.38 SD; 42.42 N·m, −0.71 SD), step 2 (51.49 N·m, 0.792), step 3 (63.68 N·m at 1.6 m), step 4 (29 % and 25 % at 110°), both strength tables (bending 30.3 / 49.4 / 67.0 / 65.1 / 54.7; straightening 37.2 / 38.0 / 38.9 / 42.4 / 43.4; own size re-read too), the bending and straightening paragraphs (110° only; 1.93, inside; 0.19 to 1.02; 37.2 to 43.4 N·m), five men 0.90 / 0.69 / 0.88, shoulder 0.41 / 1.29, :328, the summary; `trust.md`:93/95 (0.2 to 1.0 SD, 38.0 N·m; 49.4 / 67.0 / 30.3 N·m, −1.93 SD; the sweep rerun: every value from 1.10 to 1.30 passes, best 1.93 for 1.20–1.23, so 1.23 lies in the best band); `glossary/muscle.md`:169; `spec.toml`'s `[operating.elbow_flexors]` note and the five provenance notes in `arm.json` rebuilt (`arm_builder`; values unchanged). Not changed: `reports/r14a2-triceps-fibre-scaling.md` 2.3 (a report).

## From book round B3a (part "Surfaces, sheets and tendons", chapters C6–C9)

Sentences in chapters this round does not own, which the new part makes out of date:

- **`book/src/tissue/contact.md`:182**, "no chapter of this book adds friction between tissues": `interfaces/interface-laws.md` now teaches the bounded shear of loose tissue and why Coulomb friction is not used; the item should point there.
- **`book/src/tissue/contact.md`:183**, "Everything between the points": should point to `interfaces/surface-contact.md` (the patch test, Gauss points and segments) and `interfaces/remeshing.md`.
- **`book/src/tissue/contact.md`:186**, "A little overlap, always": should point to `interfaces/barriers.md` (the augmented Lagrangian and the barrier).
- **`book/src/tissue/contact.md`:150** ("The points of A are tested against B, and the points of B against A"): this is two-pass node-to-segment reading, which `interfaces/surface-contact.md` shows fails the patch test on meshes that do not match; a pointer would help.

**Done** (book pass P17, 0a4d7c7f): all four pointers in `tissue/contact.md`.

## From book task B3b ("Surfaces, sheets and tendons", C10–C14)

Sentences elsewhere that the new chapters bear on (not changed here):

- **`book/src/tissue/elements.md`**, "What this model leaves out", first bullet (the 5.5 % shortfall from straight edges): could point on to `interfaces/thin-bending.md`, where the same straight-edge stiffness becomes shear locking of a brick one through a sheet (6.1 % of beam theory at 8 times as long as thick, lab `thin-brick-locking`).
- **`book/src/joints/what-a-joint-is.md`:110**, **`joints/real-elbow.md`:170, :183**, **`joints/balance.md`:139, :149** ("Nothing wraps the joint", "no capsule"): true of the joint model of that part; the tissue arm has a fabric capsule of bricks (`biomech_arm::ligament_solids`, `[capsule.fabric]`), now described in `interfaces/fabrics.md`. A forward pointer would avoid the appearance of contradiction.
- **`book/src/muscle/tendon.md`**, "What this model leaves out": a pointer to `interfaces/rods.md` and `interfaces/tendon-volumes.md` for a tendon's cross-section.
- **`book/src/tissue/bodies-from-surfaces.md`** (fibre field): the internal-tendon re-solve of round 10 (`tissue::internal_tendon`) is described in `interfaces/tendon-volumes.md`; the fibre-field chapter could mention that the field is solved again with the internal tendon at value 1.
- No number quoted elsewhere in the book changes.

**Done** (book pass P17, 0a4d7c7f): `elements.md` (thin-bending), the capsule pointers in `what-a-joint-is.md`, `real-elbow.md` and `balance.md` (leaves-out items and summaries say "this joint model"), `muscle/tendon.md` (rods, tendon volumes), `bodies-from-surfaces.md` (the re-solve with the internal tendon at 1).

## From book part "How good is the answer?" (B4, 2026-11-17)

No number in another chapter changed. Sentences elsewhere that could now point to the new part:

- **`book/src/tissue/elements.md`, "A brick that must keep its volume locks"** ("Making the bricks smaller helps only a little, because the count of conditions grows as fast as the count of coordinates"): the count is now proved (`Kenoma.Elements.conditionRatio_limits`): clamped on one face, conditions per free coordinate are `8/3 · m/(m+1) · k/(k+1)`, which *rises* towards 8/3 as the bricks across multiply (1.19 at two across, 1.71 at four); one per brick rises only to 1/3. The sentence could link `accuracy/higher-order.md` and the proofs appendix section "How good is the answer?".
- **`book/src/tissue/elements.md`, "What this model leaves out", first bullet ("The last few percent")**: could link `accuracy/convergence.md` (order of convergence, Richardson) and `accuracy/higher-order.md` (shear locking of straight-edged bricks).
- **`book/src/solving/trust.md`, "A worked example: halving the step"**: the same idea in space is `accuracy/convergence.md`; a one-line forward link would fit.
- **`book/src/tissue/stored-energy.md`**: P6's proposed section "Reading stress out of a body" is now the chapter `accuracy/stress.md`, which embeds `stress-inside`; the P6 proposal above is done.
- **Lab `stress-inside`'s summary** says the pressure "can alternate from brick to brick; averaging it to the corners removes that": now proved (`Kenoma.Stress.nodal_average_checkerboard`).
- **`book/src/arm/limits.md`**, if it lists what is unconverged: the arm has been solved statically at 8 and 6 mm only (P6 §2), not on the three sizes an order needs; `accuracy/convergence.md` says so.

**Done** (book pass P17, 0a4d7c7f): `elements.md` (the proved condition count, `higher-order.md`, `convergence.md`), `trust.md` (halving the step → `convergence.md`). The lab summary sentence and `arm/limits.md` not changed (a lab text that is right as it stands; an unwritten chapter).

## From book part B2a (weight, steps near a saddle, two pieces in one brick, fill-in; 2026-11-17)

New: `tissue/weight.md`, `solving/saddles.md`, the section "Two pieces in one brick" in `tissue/bodies-from-surfaces.md` and "Fill-in in three dimensions" in `solving/linear-systems.md`. Sentences elsewhere that should follow them (not edited here: other chapters' owners):

- **`book/src/tissue/equilibrium.md`** :135, the paragraph on the repaired matrix ("One new difficulty has no counterpart on a curve…"), and the leaves-out item "More than one valley": both can point to [Steps near a saddle](../solving/saddles.md), which measures the repair's linear finish and the balance a path reaches.
- **`book/src/tissue/equilibrium.md`** :23 and :174, and **`book/src/solving/coupling.md`** :3, :17, :29 and :140 ("no mass"): the tissue can now have weight (the chapter "Tissue that has weight"); the statements stay true of a weightless tissue but should say so. Listed under P5 as well.
- **`book/src/tissue/weight.md`**, leaves-out item "Inertia": points to `solving/stiff-steps.md` because `solving/inertia.md` (C4) is not written; point it to C4 when it is. The same chapter's `sag-and-jiggle` laboratory has only the gravity preset; C4's motion preset belongs to the same laboratory (`crates/biomech_labs/src/labs/tissue/sag.rs`).
- **`book/src/solving/saddles.md`**, "Next": leads to `coupling.md`; when C3 (`solving/multigrid.md`) is written it comes between them and the sentence should lead there.
- **`r12-synthesis.md` (c), S2**: names the `matrix-order` laboratory for fill-in, but that laboratory is about the order of two matrix products (`math/matrices.md`), not elimination order; S2 has no laboratory.
- If cell duplication (R12a step 1) is built into the arm's lattice builder, `tissue/bodies-from-surfaces.md` ("The lattices of the arm's muscles in this book are built without it…" and the leaves-out item "Separate pieces in the arm's bricks") changes, and the measured share of extra nodes replaces the 5–15 % estimate.

**Done** (book pass P17, 0a4d7c7f): `equilibrium.md` :135 and "More than one valley" point to `saddles.md`; :23, :174 and `coupling.md` say the tissue there is massless and point to `weight.md`/`inertia.md`; `weight.md`'s inertia item already points to `inertia.md`; `saddles.md`'s Next already leads to `multigrid.md`. Cell duplication is not built: nothing to change.

## From book task B2c (the chapters on inertia, damping and the energy ledger)

New chapters `book/src/solving/inertia.md`, `damping.md` and `energy-ledger.md` sit between `coupling.md` and `trust.md`. Sentences elsewhere that should change:

- **`book/src/solving/coupling.md`**, the closing "**Next:**" line points to `trust.md`; it should lead to [When tissue's own inertia matters](inertia.md). Its leaves-out item "**The muscle's own mass.** The tissue has none. In the arm its mass is counted in the bones'" should point to `inertia.md`.
- **`book/src/solving/stiff-steps.md`**, leaves-out item "**Fast motion that should be kept.**": the tissue's own integrators (backward Euler, trapezoidal, Bossak) are in `inertia.md` and can be linked there.
- **`book/src/tissue/fibre-speed.md`:29** ("the passive part pulls the same whether the fibre is moving or not") can link to `damping.md` for the ground substance's viscous stress.
- The damping value (η = 25 Pa·s; ζ 0.15–0.25 composite) is stated in `damping.md` as provisional. When R14c settles it, `damping.md` (sections "How much tissue loses", "The viscous law", the worked example, the table) and the default of the `damped-wobble` lab (`crates/biomech_labs/src/labs/solving/tissue_wobble.rs`, `Experiment::default_viscosity`) change together.

### Integration note (B2c damping value, 2026-11-17)

- **`book/src/solving/damping.md`** keeps η = 25 Pa·s. R14c (`reports/r14c-rate-dependent-tissue.md`, item 5) now recommends η = 20 Pa·s (range 16–30), ζ = 0.16 at 13.4 Hz, but the chapter's worked example (ζ = 0.190 from the block's 12.43 Hz ring), its rate-rule table, the lab's steps (η = 0 and η = 50) and its "what the lab shows" figures (12.4–12.7 Hz, ζ ≈ 0.19) were measured with 25 Pa·s, the simulator's current value. Changing the text alone would make those numbers wrong. If the owner adopts 20 Pa·s (R14c's open decision (b)), change the simulator's value and the lab's default, rerun `tissue-wobble`/`damped-wobble`, and update lines 53, 81–83, 103 and 118 of `damping.md` with the new measurements and a citation of R14c.

**Done** (book pass P17, 0a4d7c7f) (with B2c above): `coupling.md` Next and leaves-out, `stiff-steps.md` leaves-out, `fibre-speed.md`:29 → `damping.md`. The owner's 20 Pa·s (R14c, P14's `MUSCLE_VISCOSITY`) adopted in `damping.md` and in the `damped-wobble` lab's default (`Experiment::default_viscosity` 25 → 20); the lab re-run (`dynamics.rs` `print_the_tables`, now at 0, 20 and 40 Pa·s): the worked example (12.51 Hz, ζ 0.152, δ 0.966, 0.381; the lab 0.383), the rate table (0.374 / 0.383 / 0.384; 0.372 / 0.379 / 0.408; 0.195 / 0.107 / 0.041), steps 1–5 (0.383, 0.151; 0.374, 0.384; 0.107, 0.34; 40 Pa·s: 0.30, 0.14), "Check against measurement" (11.6–12.8 Hz, ζ ≈ 0.15), the viscous law (ζ 0.16, 20 Pa·s, ζ = 1 at 83 Hz); `energy-ledger.md` step 3 (9.59, 9.54, 0.003 mJ) and the 2 % / 10 % / backward Euler figures; `dynamics.rs`'s worked-example and ledger tests at 20 Pa·s.

## From round P15 (lagged contact and a consistent start; `reports/p15-lagged-contact.md`)

Nothing changes while the toggles are off (the default). If `contact=lagged` were adopted:
- **`book/src/tissue/contact.md`**: the augmented-Lagrangian passage ("after a balance is found every λ is set to the pressure it pushed with", then the balance sought again) would hold only for balances without a time step. Within a step the pressures would be fixed and updated between steps.
- A chapter on energy (R13b's proposed "Energy is the referee") should state P15's fact: an update of the contact pressures at a fixed shape always raises the stored energy (k d² a penetrating point), so a contact that "never creates energy" cannot update its pressures.
- P9's figure of 1.74 J of contact updates on the fast curl, if quoted, becomes 0.151 J against 0.047 J in-solve at 0.22 s with lagged contact (more, not less).

**Done** (book pass P17, 0a4d7c7f): `energy-ledger.md` states the fact (a pressure update at a fixed shape never lowers the stored energy: k d², λ²/2k) and the lagged update's 0.151 against 0.047 J; the frozen contact is called a setting. `contact.md` unchanged (lagged contact is not the default).

## From the joint round (seating, ligament groups; 2026-11-17)

Only if the owner makes the seated elbow the default (it is an option, `ELBOW_DEFINITION=seated`; nothing in the book changes while it stays off):

- **`book/src/joints/real-elbow.md`:90**, the 30° row: anterior bundle cut 28.37° → 9.12° (further opening 25.8° → 6.37°; today's atlas base gives 29.23°/26.55°); the 60/90/120° rows 13.46/8.54/4.29° → 7.12/4.86/1.91°; intact 2.68/2.46/2.28/1.75° → 2.75/2.39/2.24/1.25°.
- **`book/src/joints/real-elbow.md`:167**, "The joint surfaces of the ulna and radius are constructed … not seated": the seated elbow moves the ulna 2.48 mm and 6.19° and slides the radius 1.47 mm; the notch stays a congruent mate, the dish a 12.3 mm sphere tilted 16° (constructed).
- **`book/src/joints/real-elbow.md`:14**, the dish: a sphere of 12.3 mm (`griswold2023`) instead of a mate of the 11.42 mm ball.
- **`book/src/joints/balance.md`:133**, "opens 9.8° further at 60°": seated 4.73°.
- The real-elbow curl's quoted numbers (stray 0.021°, fibre work 8.693 J, 1735 steps) → 0.027°, 9.211 J, 2162 steps.

**Checked, no change** (book pass P17, 0a4d7c7f): the seated elbow is still an option (`ELBOW_DEFINITION=seated`), not the default.

## From round P11 (the stiffness fallback; `reports/p11-stiffness-fallback.md`)

Nothing changes while the toggles are off (the default). These sentences would change:

- **`book/src/tissue/equilibrium.md`:135**, "Far from balance the tissue's stiffness matrix can be of that kind. When it is, the simulator computes the step from a repaired matrix in which every brick's downward curvatures have been set to zero." **Measured:** the matrix is of that kind in 73 % of the curl's iterations (3,920 of 5,357), near the balance as well as far from it (in the first 12 steps, at 40 of the 132 iterations begun below 1 N). Its downward curvature comes mostly from the volume term's pressure in a few bricks of each body. The repair makes the steps 1.2–1.8× too short near the balance. The sentence could say "often, and not only far from balance". If `ncg,lm=100` is adopted, it would say instead that the simulator adds a small stiffness that shrinks with the unbalanced force, and repairs the matrix only if that is not enough.
- No number quoted in the book changes.

**Done** (book pass P17, 0a4d7c7f): `equilibrium.md`:135 with `ncg,lm=100` now a default (see Round P17 above).

## From round P13 (labelled volume and shared surfaces; `reports/p13-arm-volume-pipeline.md`)

Nothing changes while `surfaces=volume` is off (the default). If the volume's surfaces are adopted for the tissue bodies, these sentences change:

- **`book/src/tissue/bodies-from-surfaces.md`:110**, "the atlas's surface of the long head of the right biceps, 1,416 triangles … it encloses the same 95.46 cm³": the shared surface has 13,504 triangles of about 2 mm (smallest angle 41.6° on average against 13.6°) and encloses 98.8 cm³ (its voxels 95.6 cm³).
- **`book/src/tissue/contact.md`:154**, "The atlas was drawn, not solved, and its bodies overlap. The surfaces of the long head of the biceps and of the brachialis beneath it lie up to 2.1 mm inside each other…": on the volume's surfaces neighbours meet on one surface with the same vertices; the deepest point of any muscle inside a bone or another muscle is 0.00 mm, so the offset that forgives the start's overlap has nothing to forgive.
- A chapter on what fills a limb (R14f section 6, "When an atlas has holes") would quote: at mid-arm the atlas's convex hull leaves 7.2 cm² empty, a 5 mm closing of the muscles and bones only 1.85 cm² (4.3 % of 42.8 cm²), under R14f's 2.1–3.9 cm² of real filler.

**Checked, no change** (book pass P17, 0a4d7c7f): `surfaces=volume` is still off.

## From round P14 (rate-dependent matrix and tendon damping; `reports/p14-rate-dependent-matrix.md`)

Nothing changes while the toggles are off (the default). One number changes now in P9's list above: the default of `damping=voigt` is 20 Pa·s, not 25 (R14c 6.2), so the sentence proposed for **`book/src/tissue/fibre-speed.md`:29** would read "η = 20 Pa·s", and the backward-Euler block figures quoted there for 25 Pa·s would be remeasured. If `matrix=prony` and `tendon=prony` are adopted, these sentences change:

- **`book/src/tissue/stored-energy.md`:67** ("This is the law the simulator uses for the soft material in which muscle fibres lie"): with the Prony matrix the neo-Hookean law is the shape of the energy, but its modulus depends on how fast the tissue is loaded, from 448 Pa held long to 5.3 kPa at 300 Hz; μ = 5.23 kPa (`eby2015`) is the shear-wave (about 300 Hz) value.
- **`book/src/tissue/stored-energy.md`:161** ("The ground substance here always does [give back all the work], and no later chapter changes that"): it no longer does; its loss tangent is about 0.33 at every frequency from 0.01 to 800 Hz.
- **`book/src/muscle/tendon.md`:132** ("The model tendon is perfectly elastic … No chapter adds this"): the tendon fibres then have tan δ 0.045 (about 7 % hysteresis a cycle, 8.8 % in a 0.5 s ramp to a third of F₀); creep is still not modelled beyond `tendon-slow`'s relaxation.
- **`book/src/tissue/fibre-speed.md`:160** ("The ground substance is elastic and has no resistance to speed of its own, and neither has the passive part of the fibre stress"): the ground substance and the tendon fibres then resist speed; the muscle's passive fibre stress still does not.
- **`book/src/tissue/fibres.md`:134** ("The ground substance has one shear modulus for every direction"): with `matrix-anisotropic` it has two (5.23 and 1.41 kPa at 300 Hz, Gennisson's ratio 0.27).
- **`book/src/solving/coupling.md`:140** (the muscle's account): it gains the ledger's Prony line, the matrix's and tendon branches' dissipation.
- The 32 mm block of relaxed muscle (the damping chapters' wobble) rings at 9.5 Hz with the Prony matrix, not 12.5 Hz, and keeps 0.35 of its amplitude a period.

**Done** (book pass P17, 0a4d7c7f): every item, with P17's changes (Green branches, per-muscle ratios), in `stored-energy.md`, `tendon.md`, `fibre-speed.md`, `fibres.md`, `coupling.md`, `damping.md` (see Round P17 above).

## From round P16 (the iterations begun below 1 N; `reports/p16-near-balance.md`)

Nothing changes while the toggles are off (the default). The measurements contradict one sentence:

- **`book/src/solving/saddles.md`:91**, "The linear convergence of the repaired stiffness is the reading that remains." P11 removed the repaired stiffness from most steps and the iterations below 1 N stayed (2,543 against 2,542). P16: at the median such iteration the shape is still 1.7 mm from where its search ends; the steps are accurate in energy but move nodes 0.1–2 mm for under 1 N, and the force after a full step grows with the step's length (median contraction 0.05 below 0.1 mm, 1.7 above 1 mm). A third of them are in searches of a halved move after a failed first search; pressure updates restart 4 %; round-off of the potential plays no part. The bullet's "Only 16 % … switching" stays (P16 with `ncg,lm=100`: 12 % follow a switch).

**Done** (book pass P17, 0a4d7c7f): `saddles.md`:91 (see Round P17 above).

## From joint round 2 (the posterior bundle wrapped over the humerus; `reports/joint-round2-pb-wrap.md`)

Nothing changes while the `pb_wrap` group is off (the default). If it were adopted on the seated elbow:

- **`book/src/joints/real-elbow.md`:117 and :169** (the posterior bundle at the end of the bend, 10.1 % at 144.6°): the wrapped sub-bands reach 13.0 % (the ignored end-of-flexion test) and 14.1 % under ±2 N·m (R14l test c). They still fail.
- **`book/src/joints/ligaments-3d.md`:149** ("The posterior bundle is a fan"): the model's fan would be five sub-bands passing round a 9.2 mm sphere fitted to the posteromedial humerus. Without the wrap they run up to 1.9 mm through the bone from 60–85° of flexion.

**Checked, no change** (book pass P17, 0a4d7c7f): `pb_wrap` is still off.

## From tissue round 11 (the flexors across their fibres; `reports/tissue-round11-transverse.md`)

Nothing committed changes (every change is a variant). The measurements contradict or extend these sentences:

- **`book/src/interfaces/thin-bending.md`:38** ("That is one or two layers of cubes, 8 to 16 mm thick"): the rule's depth is 12 mm, but on 8 mm cubes it selects 13 mostly cut cubes holding 1.0 cm³ of tissue, a strip one or two cubes wide whose outer corners follow the whole cubes beside them. The bending arithmetic of the worked example is right for a slab of that depth; the arm's band is not such a slab.
- **`book/src/interfaces/thin-bending.md`:52** ("Whether the stiff layer is the cause has not been shown. It is the most likely candidate, and a sheet of the right thickness is the way to find out."): shown now: it is not the cause. One layer (12 cubes, soft across) and an embedded membrane of the measured stiffness (0.5 mm, 200/1 MPa) leave brachialis thinning on contraction (−5 to −7 % at 0.3 activation) and its pennation unchanged. Measured against the humerus in Herbert's sagittal plane, the committed brachialis lies at 8.5° in the atlas pose but at 17° relaxed at 80–90° (Herbert: 9.0 ± 2.0° at any angle), and at 19.4° fully active at 90°. The brachial fascia bonded over the flexors' free surfaces brings the relaxed angle to 9.3° and lets brachialis thicken (25.0 → 28.2 mm), at a cost of 18–47 % of the active pulls.
- **`book/src/interfaces/thin-bending.md`:101** (summary bullet "the tissue arm's 8 to 16 mm brachialis aponeurosis is 600 to 5,000 times too stiff"): qualify as the rule's depth, and add that thinning it changed nothing measurable.
- **`book/src/interfaces/thin-bending.md`:95** ("The tissue arm has neither; its one sheet, the elbow capsule, is made of bricks"): the tissue arm now has embedded membranes (`biomech::tissue::embedded_sheet`), behind variants only: the brachialis aponeurosis and the brachial fascia.

**Done** (book pass P17, 0a4d7c7f): `thin-bending.md` :38 (12 mm rule, 13 cut cubes, 1.0 cm³), :52 (8.5° / 17° / 19.4°; one layer and the 0.5 mm membrane change nothing; the fascia's 9.3°, 25.0 → 28.2 mm, 18–47 % of the pull), :95 (embedded membranes as options), :101.

## From joint round 3 (the radial head's dish, the notch's incongruity, the radial head's play, the 90° valgus rigs; `reports/joint-round3-radial-head.md`)

Nothing in the book changes while the seated elbow stays an option and the play stays off. If the seated elbow is adopted, the joint round's proposals above change again:

- **`book/src/joints/real-elbow.md`:167** (the joint round's replacement sentence): the dish is 2.0 mm deep (`luenam2021`), fitted to face the capitellum with the forearm in neutral rotation, and its 16° on the forearm's axis is a derived seating rule (8.0° on the neck, published 4.2-9.8°); the notch carries Eckstein's incongruity (6.0 % of the notch in contact at 10 N, 54.7 % at 1280 N, the two contacts merging between 160 and 640 N).
- **`book/src/joints/real-elbow.md`:90** (the joint round's seated values): intact valgus 4.45/3.73/2.94/1.61°, anterior bundle cut 6.91/5.12/4.61/3.41°.
- **The real-elbow curl's quoted numbers** (the joint round's 0.027°, 9.211 J, 2162 steps) → 0.109°, 9.193 J, 2267 steps; deepest overlap 66.4 % of the cartilage.
- **Wherever the 0.9-1.3 N·m/° target at 90° is quoted** (R14l's C4 and the posterior bundle's test b, e.g. `book/src/joints/ligaments-3d.md`), it is a post-slack slope of whole cadaver preparations (R16); like for like, the cadaver secants are 0.38-0.66 (roth2021) and ≤ 0.41 N·m/° (solitro2021). R14l's derived 17-39 N/mm of missing medial stiffness is withdrawn.

**Checked, no change** (book pass P17, 0a4d7c7f): the seated elbow is not the default; no chapter quotes the 0.9–1.3 N·m/° target.

## From round P18 (the elbow moment on the volume's surfaces; `reports/p18-volume-moment.md`)

Nothing changes while `surfaces=volume` is off (the default): `tissue.json` and the atlas bodies are as they were. If the volume's surfaces are adopted, add to P13's list:

- **Wherever the long head's binding in the groove is described** (`book/src/arm/anatomy.md`:92 "The long head is held in the groove" is about the line model and stands; a tissue chapter describing `held_on` would change): on the volume's surfaces the long head touches the humerus down most of the shaft and just above the elbow, so "bound wherever it lies on the humerus" bound its distal tendon too; the volume's definition binds only the tendon of origin (`held_tendon_of_origin_only`).
- No chapter quotes P13's 2.0–2.1 N·m. If one is written from P13's report: after the curl's first 12 steps the moment on the volume's surfaces is 3.50 N·m (19.274°) with contact and 2.91 N·m (18.971°) with `interfaces=shared`, against 3.905 N·m (19.372°) on the atlas.

**Checked, no change** (book catch-up pass 2026-11-19): `surfaces=volume` is still off; no chapter describes `held_on` or quotes P13's 2.0–2.1 N·m.

## From joint round 4 (R17 on the seated elbow: the radial head's oval and centre, its travel, Solitro's rig with flexion free, Eckstein's denominator; `reports/joint-round4-r17.md`)

The atlas elbow, which the book's chapters and labs run, is unchanged, so nothing in the book changes while the seated elbow is not the default elbow. If the seated elbow is adopted, the proposals above change again:

- **`book/src/joints/real-elbow.md`, wherever the seated radius is described.**
  - The radius has play in its ring by default, at `biewener2019`'s whole-joint secants of 25.8 and 57.1 N/mm.
  - Its head is an oval whose long axis points at the notch at +33° of pronation (`deschrijver2019`).
  - Its centre lies 1.0 mm off the forearm's axis, derived from `baeyens2006` over `matsuki2010`'s 157°.
  - Unloaded, the head travels 1.22 mm on the ulna from supination to pronation (`kim2011`: 1.17 ± 0.56 mm). With each rotator pulling 40–80 N it travels 1.76–2.64 mm.
- **The incongruity sentence** (joint round 3's 54.7 % at 1280 N). Over the notch's articular outline, which is Eckstein's denominator, the contact is 6.7–18.6 % at 10 N and 60.0–65.2 % at 1280 N, for contact gaps of 0–0.1 mm. Eckstein measured 10 % and 64–73 %.
- **The seated curl's quoted numbers** (joint round 3's 0.109°, 9.193 J, 2267 steps). With the play they become 0.669°, 9.430 J and 3499 steps. The deepest overlap is 67.9 % of the cartilage, and the peak joint force is 368 N (323 N ulnar, 69 N radial).
- **Wherever the valgus restraint after the anterior bundle is cut is discussed** (e.g. `book/src/joints/ligaments-3d.md`).
  - In the model the radial head is the pivot, 19–26 mm lateral of the trochlea's middle (the capitellum is at 24 mm), and the posterior bundle is the tie.
  - The tie's lever is 8–19 mm, against the 31–37 mm R17 derives.
  - So the cut joint stays linear only to 4 N·m, at 0.58–0.64 N·m/° against `solitro2021`'s 1.26 ± 0.32. By 5 N·m the head is levered off the capitellum.
- **Candidate new section** (R17 section 6, "Travel without stretch"): the 1 mm offset that gives the measured travel with no stretch of the ring is now a model fact the section can cite.

**Checked, no change** (book catch-up pass 2026-11-19): the seated elbow is still an option (`ELBOW_DEFINITION=seated` in `real_elbow.rs`), not the default; the candidate section "Travel without stretch" waits on it.

## From round P21 (the two unexplained failures; `reports/p21-two-failures.md`)

Nothing changes while `Tracking::stretch_from_present_pose` is off. If the owner makes it the default:

- **`book/src/muscle/whole-arm-1d.md` line 301** ("The arm still follows its target, to within 0.22°"): becomes 0.040° on the dev build (re-measure on the lab's build). The fibre work (8.926 J) and the energy gained (8.221 J) are unchanged to three figures.
- **Every chapter number from a stretching-tendon run that plans ahead** (whole arm in `atlas_shoulder.rs`, `real_elbow.rs`, the `weight_curl`, `reach_task` and `real_elbow` labs): re-measure. None was re-measured in P21.
- **I47's explanation** wherever the book or the issues give the curl's stray as tendon-force lag: the cause was the controller finding the tendon's rate of stretch at the predicted pose's path length.

**Done** (book catch-up pass 2026-11-19): `Tracking::stretch_from_present_pose` is the default since tissue round 14 (`biomech/src/task.rs`). `whole-arm-1d.md` step 6 within 0.03° (the lab prints 0.0287°), 9.14 J, 8.44 J; the whole-arm runs as under grasp round 2 below; `load-sharing.md`:164 gains two sentences: the tendon's rate of stretch is found with the path's present length and speed, and what goes wrong when it is found in the predicted pose. No chapter gives the curl's stray as tendon-force lag. The `reach_task` and `real-elbow` labs' tests pass with the numbers their chapters quote.

## From joint round 5 (seating under valgus; `reports/joint-round5-seating.md`)

The atlas elbow, which the chapters and labs run, changes only by the trochlea's curvature ramp beyond its crests:

- **`book/src/joints/real-elbow.md`:42** ("At 30° it tips 29.2°"): 29.3°.
- **`book/src/joints/real-elbow.md`:90–92** (anterior bundle cut): 29.23° → 29.31°, 13.46° → 13.47°, 8.54° → 8.53° (the gains 26.6°, 11.0°, 6.3° unchanged).
- **`book/src/joints/real-elbow.md`:41 and :76, `book/src/joints/balance.md`:122** (varus at 60°, 3.68°): 3.69°.
- **Wherever P20's stall at 139° is described** (if a chapter quotes it): the profile's second derivative is now continuous beyond the crests (a 2 mm ramp), and the lab's first search balances at every degree.

If the seated elbow is adopted, joint round 4's proposals above change again:

- **The seated curl's quoted numbers** (JR4's 0.669°, 9.430 J, 3499 steps): 0.185°, 9.369 J, 2755 steps; deepest overlap 62.9 %; peak joint force 354 N (253 ulnar, 120 radial); the ring is damped like the other ligaments (0.5 N·s/mm, `rahman2018mcl`).
- **The radial head's travel** (JR4's 1.22 mm unloaded, 1.76–2.64 mm at 40–80 N): 1.18 mm unloaded and 1.17 mm at 10 N against `kim2011`; 1.59 and 2.44 mm at 40 and 80 N, leads beside `galik2007`'s 2.1 mm.
- **The incongruity sentence:** at most 0.3 mm towards the notch's tips (`eckstein1993`); over the outline 4.2–14.8 % at 10 N and 57.3–62.8 % at 1280 N.
- **The seated cartilage law:** the large-strain foundation (`bei2004`), which cannot be compressed through its thickness.
- **Wherever the valgus restraint after the anterior bundle is cut is discussed** (e.g. `book/src/joints/ligaments-3d.md`): JR4's "the head is levered off the capitellum by 5 N·m" is replaced. The give-way was the olecranon tip sinking through linear cartilage; with the large-strain law the cut joint holds to 5 N·m at 0.54–0.56 N·m/° (`solitro2021` 1.26), with the posterior bundle at 174–177 N. Intact 1.47–1.50 N·m/° (1.52 measured).
- **Candidate new sections** (R18h section 8): "Smooth to the second derivative" (the ramp and P20's stall, now a model fact) and "What a rig measures" (the closed chain: height held balances, height free does not).

**Done** (book catch-up pass 2026-11-19), with joint round 6 below (whose values replace these). P20's stall: no chapter quotes it (`real-elbow.md` step 7 reads 140° only). The seated items: checked, no change (the seated elbow is not the default).

## From the line-model round wrist-hand (retinacula, forearm bone masses, grasp H1, tendon friction; `reports/line-model-round-wrist-hand.md`)

- **`book/src/muscle/whole-arm-1d.md` :255–262, the wrist strength table and paragraph:** bending the hand back 11.5 → 7.6 N·m (at 45° of extension, +0.3 SD); bending toward the palm at 40° 17.6 → 15.7 N·m ("1.5 standard deviations above their mean" → 0.95); tilting toward the thumb 11.9 → 11.8; toward the little finger 17.9 unchanged; the peak toward the palm 19.2 → 19.3 N·m at 50° of extension. The sentence "The tendons that bend the hand back gain leverage as the wrist bends back, because nothing in the model holds them down to the bones there" is no longer true: the extensor retinaculum, FCR's tunnel and the carpal tunnel now hold their tendons (held wraps; moment arms within 3 % over 45°). "Only tilting toward the thumb agrees" becomes: bending back and tilting toward the thumb agree. Candidate section from R18d: "Pulleys and bowstrings".
- **Same chapter, fibre lengths in the forearm:** "with two exceptions … flexor carpi radialis to just under 0.40" → one exception, extensor carpi radialis longus, 0.30 → 0.33; FCR no longer leaves the range.
- **Same chapter :312–316, the whole-arm runs:** rigid tendons, fibre work 9.88 → 9.89 J, gained 9.01 → 9.03 J (stray 0.30°, damping 0.87 J, activations 0.80, 0.68, 0.56 unchanged); stretching tendons, stray 1.67° → 1.57°, end 0.11° → 0.08°, work 10.55 → 10.63 J, gained 9.68 → 9.76 J, tendons 0.47 → 0.54 J.
- **The atlas 2 kg curl with stretching tendons**, wherever its stray is quoted: 0.20° → 0.22° (still failing).
- **Wherever the forearm's two bodies are described** (`book/src/skeleton/first-arm.md`, `scaling.md`): each now carries its own bone (0.057 and 0.058 kg, R18f) at its own centroid; their centres are 6.1 mm apart (they coincided).
- **The hand:** wherever the book says the finger muscles act on the wrist only because the hand is one rigid body, add the lumped grasp (H1), an option: grip 341 N against 402 (131) N; 26 % weaker with the wrist flexed; tenodesis; a weight held by friction loads the finger flexors (58–119 N for 2 kg in a curl). Candidate sections from R18e: the grasp, and holding by friction (N ≥ W/2μ).
- **`book/src/arm/scaling.md` :92–109 (the worked example) and its tables:** elbow bending at the model's own size 55.82 → 55.71 N·m; at M1's size by hand 62.60 → 62.48, from the model 62.43 → 62.31 N·m (0.798 → 0.797 of 78.2); M1's wrist toward the palm ratio 0.95 → 0.94; the joint-levers worked example's "torque of all, fully active" 69.26 → 69.29 N·m. The elbow-crossing wrist muscles' slack lengths moved with the held wraps. Tests failing until the chapter follows: `fit_to_person_reproduces_the_worked_example`, `fit_to_person_steps_read_as_the_chapter_says`, `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold`, `joint_levers_reproduces_the_worked_example` (`biomech_labs`, `arm_part.rs`; their literals mirror the chapter, so they were not changed).
- **The weight-curl lab's chapter (`whole-arm-1d.md`, "Try it: raising a weight"):** fibre work 8.67 → 8.69 J, stretch −2.49 → −2.47 J, gained 7.96 → 7.98 J, biceps long at 110° 0.16 → 0.17; no weight 1.16 → 1.18 J; fast 9.39 → 9.41 J; stretching 8.92 → 8.94 J and 8.22 → 8.24 J; 9 kg 34.93 → 34.95 J; 9 kg in 0.5 s falls 9.9 → 9.8 N·m short (the lab test's quotes were updated, as the test's convention is).
- **The real elbow's chapter (`real-elbow`):** the lab's holding force at 60° 280 → 277 N (`the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`, failing); the curl's fibre work 8.667 → 8.686 J (hinged) and 8.77 → 8.79 J (real elbow), 714 → 715 and 1753 → 1750 steps (`real_elbow.rs`, failing; real-elbow code is another lane's, not changed).
- **Tendon friction:** wherever the line model's pulleys are called frictionless, add the capstan option (off): ±0.2–2.4 % of wrist strength, ±4.5 % of grip at μ 0.03 (R18g's candidate section "The capstan equation").

**Done** (book catch-up pass 2026-11-19): `whole-arm-1d.md` wrist table and paragraph re-measured with `atlas_forearm.rs` (7.6 N·m at 45° of extension, +0.3 SD, 7.0 N·m straight (the chapter had 7.4); 11.8; 17.9, +3.8 SD; 15.7 at 40°, +0.95 SD; 19.3 at 50° of extension); "bending back and tilting toward the thumb agree"; the held tendons sentence, with a link to `muscle/retinacula.md`; the forearm fibre lengths (one exception, ECRL 0.33); also `arm/anatomy.md`:134 and :136, which still said a third, a fifth and a quarter (now FCR 0.43 and PL 0.40, "about four tenths"; ECRL 0.33 and ECRB 0.54, "a third and a half"). The whole-arm runs, `scaling.md`, the weight curl and the real elbow: superseded by tissue round 14 and grasp round 2 below. The forearm's two bodies: checked, no change: no chapter describes them (`first-arm.md` and `skeleton/scaling.md` use one de Leva forearm-and-hand body). Tendon friction: off by default; the frictionless paths of `moment-arms.md` are the default. Pulleys and bowstrings, the capstan equation, the grasp and holding by friction: covered by the new chapters `muscle/retinacula.md` and `arm/grasp.md`.
## From shoulder round 1 (2026-11-18)

The girdle is built behind `Girdle::Rhythm` and is not yet the default, so no quoted number changes yet. When the owner makes it the default, these sentences change (`reports/shoulder-round1-girdle.md`):

- `book/src/muscle/whole-arm-1d.md:28` "The model has five rigid parts: the shoulder blade and collar bone, which are fixed in space" -> seven parts; the clavicle and scapula move with the humerus by a measured rhythm.
- `book/src/muscle/whole-arm-1d.md:274` shoulder strength against Holzbaur's men: abduction 0.41 -> 0.21, adduction 1.29 -> 1.22 (with the reason: the scapula's muscles are absent).
- `book/src/muscle/whole-arm-1d.md:270` the Ackland comparison: still three of the other sign (subscapularis now in abduction at 94°) and nine far (teres major in flexion replaces subscapularis).
- `book/src/muscle/whole-arm-1d.md:322` and `book/src/arm/anatomy.md:213` "The scapula and clavicle are fixed": the girdle moves by a rhythm; what stays left out is its own muscles and its free motion on the ribs.
- `book/src/skeleton/joints.md:108` the shoulder blade and collar bone: add the SC and AC centres and the rhythm.
- The whole-arm run's quoted numbers (0.30°, 9.88 J, 0.87 J, 9.01 J; infraspinatus 0.80, deltoid_acromial 0.68, deltoid_clavicular 0.56) -> 0.31°, 9.90 J, 0.87 J, 9.04 J; deltoid_clavicular 0.74, infraspinatus 0.68, deltoid_acromial 0.62.
- `models/arm/spec.toml` findings ("The shoulder is a ball joint ... the shoulder blade and collar bone are fixed to the trunk"; shoulder strength) when the default changes.
- New sections R18c proposes, now with a model to describe: "How the atlas was posed" (the rest-pose fit against the ribs) and "Ligaments that only work at the ends" (the capsule lines).

**Checked, no change** (book catch-up pass 2026-11-19): `Girdle::Fixed` is still the default (`biomech_arm/src/girdle.rs`). "How the atlas was posed" and "Ligaments that only work at the ends": covered by the new chapter `arm/shoulder-girdle.md`.

## From shoulder round 2 (2026-11-18; `reports/shoulder-round2.md`)

The default stays `Girdle::Fixed`. One change moves the default (fixed-girdle) arm: the front of the deltoid is no longer held at the humeral neck. These sentences change now:

- `book/src/muscle/whole-arm-1d.md:150` (lab step 9, "A shoulder muscle that fails"): deltoid clavicular's flexion moment arm reads 9.4 mm at the side (15.69) and **21.3 mm** at 120° (−3.874), so the path no longer slips to the other side; the step needs a new example or a new point (the upper infraspinatus at 28° of abduction, −3.9 mm against 13.4 measured, still fails).
- `book/src/muscle/whole-arm-1d.md:268` Ackland: **two** of the thirty have the other sign (the upper infraspinatus in abduction, the middle subscapularis at the start of flexion), **eight** differ by more than 20 mm (the front of the deltoid leaves the list); drop "The front of the deltoid has lost its forward leverage by 120°".
- `book/src/muscle/whole-arm-1d.md:272` "The deltoid's turning leverage": the front part now turns the arm inward with **4.2 mm** at the side (20); the rear part's 43 mm stands.
- `book/src/muscle/whole-arm-1d.md:274` Holzbaur strength (fixed girdle): abduction 0.41 → **0.44**, adduction 1.29 → **1.27**.
- `book/src/muscle/whole-arm-1d.md:312–314` the whole-arm run (rigid tendons): 9.88 → **9.91 J**, 9.01 → **9.04 J**, stray 0.30° → **0.32°**; hardest-working muscles now the middle deltoid **0.76**, the front deltoid **0.65**, infraspinatus **0.61** (were infraspinatus 0.80, middle 0.68, front 0.56). With stretching tendons: stray **1.69°**, ended 0.07°, **10.52 J**, **9.65 J**, tendons **0.41 J**; activations 0.76 / 0.65 / 0.60.
- The joint-levers lab (`biomech_labs/tests/arm_part.rs`, the chapter step that quotes "deltoid clavicular: moment arm −10.94"): now −30.52 mm in that step's pose (raising sideways from the side); the fit-to-person lab's M1 "raising sideways" 0.37 → 0.35 (re-measure every man's row).
- The specific-tension refit (`muscle_dynamics.rs`, spec `[specific_tension]` note and findings "Strength"): 0.977 → **0.985** of 50.8, 49.6 → **50.0 N/cm²**; 50.8 is kept.
- `models/arm/spec.toml` findings "Shoulder moment arms", "The deltoid's rotation leverage", "Shoulder strength" (0.40 / 1.25 → 0.44 / 1.27) and "The whole arm in motion" (as above): re-measure with the build.

When the girdle becomes the default (not this round), replacing round 1's list above:

- Strength against Holzbaur's men with the moving girdle and its muscles: abduction **0.54**, adduction **1.43** (round 1 listed 0.21 / 1.22); against Hughes 1999's young men in every direction, 1.03 on average (new paragraph; table in the report, section 1.2).
- The rest posture: protraction 22.9°, upward rotation 9.4°, tilt −12.8°, clavicle retraction 15.1°, elevation 9.7°, against the ISB-frame composite 28.7 / 9.9 / −8.3 / 22.6 / 6.9 (round 1: 26.2 / 0.4 / −13.2 / 11.6 / 5.7 against 39.1 / −1.9 / −11.6 / 19.2 / 5.9). The proposed "How the atlas was posed" section should explain the frame difference (AC or glenoid centre against the acromial angle; `kolz2020`).
- The capsule: 3.0 N·m at 54.7° of external rotation against the scapula at 60° of glenohumeral abduction, from 10–15° on; the 5.34 sheet factor.
- The scapula's own muscles exist (`book/src/arm/anatomy.md:213`, `whole-arm-1d.md:322`); the moving-girdle whole-arm run: fibre work 9.49 J, the hardest-working muscle the lower serratus anterior (0.48).

**Done** (book catch-up pass 2026-11-19), re-measured with `atlas_shoulder.rs` and the `whole-arm`, `joint-levers` and `fit-to-person` labs: `whole-arm-1d.md` the deltoid departure (:87, the front part runs free), step 9 rewritten (deltoid clavicular 8.400 mm at the side and 21.32 mm at 120° against 40.0 mm; a new failing example, infraspinatus at 28° of abduction, −1.627 mm against the upper part's 13.4 mm), Ackland two and eight (the front-deltoid sentence dropped), the deltoid's turning leverage (rear 43 mm, front 4.2 mm inward, "the first is likely to be too large"), Holzbaur **0.42** and 1.27 (the report's 0.44 is not what the code prints: `shoulder_strength_compared_with_each_man_of_holzbaur_2007` and the fit-to-person lab give 0.42), the front deltoid's abduction leverage at 60° 18 mm (was 7), the summary; `anatomy.md` the deltoid paragraph and table row, step 4 −30.52 mm, :205 two and eight; `arm_part.rs` `joint_levers_steps_read_as_the_chapter_says` −10.94 → −30.52. `spec.toml` findings "Shoulder moment arms", "The deltoid's rotation leverage", "Shoulder strength" and "The whole arm in motion" updated and `build-report.md` regenerated (`arm_builder`; `arm.json` and the other outputs unchanged). Note: Ackland's upper infraspinatus at 28° is −1.6 mm with the fixed girdle; the report's −3.9 mm is the moving girdle's. The moving-girdle items: checked, no change.

## From tissue round 13 (the tissue bodies' anchorage on the default path; `reports/tissue-round13-anchorage.md`)

The default tissue changed: the long head of biceps is bound to the humerus by its tendon of origin only, the lateral head of triceps only above the radial groove, and brachioradialis on the base of the styloid. The 2 kg curl was re-recorded.

- **`book/src/solving/inertia.md`:106** (the curl). The current text reads: "peaks at 110.5° and ends 0.29° from 110°, never more than 1.86° from the wanted path, with a joint moment of 6.72 N·m at the end. The searches took 5,318 Newton steps, 9.3 a time step, and the whole run about 16 minutes … No muscle ends up more than 0.38 mm inside a bone, and no two neighbouring muscles more than 0.39 mm inside each other. The fibres did 13.97 J of work and the tissue 11.11 J on the skeleton". The new values:
  - the elbow peaks at 110.3° and ends 0.21° off;
  - it is never more than 1.56° from the path, with 6.85 N·m at the end;
  - the searches took 4,942 Newton steps, 8.1 a time step, about 19.5 minutes at a load of 10;
  - 0.39 mm into bone, and 0.40 mm between neighbours;
  - the fibres did 12.90 J of work, and the tissue 11.10 J on the skeleton.

  The comparison sentence after it (up to 1.10°, 2.29 N·m, 44.5 N, 0.8–3.9 mm) compares with the recording from before P17. Re-measure it against this recording, or drop it.
- **`book/src/tissue/attachment.md`** (being written): where the bodies are anchored and where they slide, taken from the report's table in section 2.2. Points to include:
  - the brachioradialis insertion now cites `koh2006` (a lead) and `gray1918`;
  - the lateral head's origin is above the radial groove (`carlan2007`).
- **`book/src/interfaces/remeshing.md`:71, :79, :80, :103 and the steps after them.** The remeshing laboratory remeshes the long head's surface as `tissue.json` writes it, and the overlap relaxation moved that surface. The numbers below are from `interfaces_remesh.rs`, whose expectations were updated.
  - At 4 mm with five iterations: 2,636 → **2,630** triangles (1,315 corners). The longest edge is 6.26 → 6.25 mm; the median edge (4.05 mm) and the median smallest angle (52.3°) are unchanged.
  - Thin triangles: 1.3 % → 1.29 %. The farthest distance between the surfaces is 2.06 → 2.64 mm.
  - Volume: −2.4 % → −2.5 %, and the restoring offset 0.126 → 0.132 mm, so "almost exactly the sag of a 4 mm chord" needs re-reading. The insertion's area changes by −11.3 % → −11.4 %.
  - One iteration: 5,386 → 5,400 triangles, median edge 3.17 → 3.16 mm, 19.7 % → 19.4 % under 20°. Ten iterations: 2,536 → 2,538 triangles, 1.50 % → 1.26 % under 20°.
  - The atlas surface: area 189.3 → 189.1 cm²; the ideal count 2,732 → 2,730; the longest edge 49.32 → 49.30 mm; under 10° 50.7 % → 50.4 %; under 20° 78.5 % (unchanged).
  - Attachments free: 0.24 % → 0.40 % under 20°.
  - At 8 mm: volume −8.7 % → −8.3 %; the farthest distance 5.77 → 5.63 mm.
- **`book/src/arm/anatomy.md`:96 and :98** (brachioradialis to the base of the styloid; the lateral and medial heads of triceps above and below the radial groove): these describe the anatomy and stand. The tissue model now follows them for brachioradialis and the lateral head.

**Done** (book catch-up pass 2026-11-19) for `interfaces/remeshing.md`, re-measured with `interfaces_remesh.rs` `measure_the_remeshing_for_the_chapter`: area 189.1 cm² (18,913 mm²); 2,630 triangles and 1,315 corners (the corners are the triangles' half, as before; the lab has no readout for them), 6.25 mm, 4.05 mm, 52.3°, 1.3 %, 2.64 mm, −2.5 %, 0.132 mm; 5,400, 3.16 mm, 19.4 %; 2,538, 1.26 %; origin −2.8 %, insertion −11.4 %, humerus −4.7 % (was 4.8); free 0.40 %, origin −47 % (was 50), humerus −9 % (was 12); 8 mm: **720** triangles (was 710), −8.3 %, 5.6 mm; 3 mm: **4,680** triangles (was 4,642), −1.4 %, **2.10** mm (was 2.14); leaves-out 2.5 %; summary. The values in bold and the patch changes were not in the list. `inertia.md`: superseded by tissue round 15 below. `anatomy.md` :96 and :98: stand. **Not done:** `tissue/attachment.md` is still a stub ("This chapter is being written"); the anchorage table and these points are for its writer.

## From round P22 (the volume curl and the muscles' geometry; `reports/p22-volume-curl-and-muscle-geometry.md`)

Nothing on the default path changed (no Rust, model file or chapter). These are sentences a chapter would change or gain.

- **Wherever P18's failure is read as the biceps wrapping over the brachialis** (no chapter found by search; only P18's report says so): the failure, and P22's stall, are at the olecranon fossa. There the triceps medial head's distal end is pressed into the humerus and into the lateral head (P22 section 2.3).
- **`book/src/arm/scaling.md`, "Muscle volume"** (Holzbaur's shares): a sentence could add that the atlas man's own muscles depart from those shares. The biceps is 25 % of the elbow set's volume against 18.8 ± 1.7 %, the brachialis 11.5 % against 19.1 ± 2.3 % (P22 section 3.2). Scaling the atlas therefore keeps its own proportions, not the measured ones.
- **`book/src/arm/anatomy.md`:94, "Brachialis … lies under biceps"**: stands. If the chapter gives sizes: the atlas's biceps is 2.2 times its brachialis by volume, where living young adults have them equal (`holzbaur2007vol`) and older men 1.6 to 1 (`vidt2012`).
- **A future chapter on the labelled volume** (add to P13's list): where the atlas draws a muscle's insertion end inside bone, the overlap rule (bone, then ligament, wins) cuts that end back. The triceps medial head lost its olecranon insertion this way (0.47 against 6.77 cm²).

**Done** (book catch-up pass 2026-11-19): `arm/anatomy.md`:94 (the atlas biceps 2.2 times its brachialis; equal in young adults; the share rule now in the model); `arm/scaling.md`:153 ("Proportions inside the limb": the main elbow muscles at their measured shares, the rest at the atlas man's). The older men's 1.6 to 1 (`vidt2012`) is a variant and was not added. The labelled-volume items: checked, no change (no such chapter).

## From carpus round 1 (the open 4-D CT data, the re-seated carpus, the two-row wrist; `reports/carpus-round1.md`)

No chapter was changed. The default arm now has a driven proximal carpal row. The hand's motion and every muscle number are unchanged, bit for bit, so no quoted moment arm, strength or curl number moves.

- **`book/src/arm/anatomy.md`:26** ("The model keeps the atlas's 27 bone surfaces of the wrist and hand and moves them as one body"): the hand now moves 23 of them. The scaphoid, lunate, triquetrum and pisiform form the **proximal row**, a sixth body with no freedom of its own. It turns 0.61 of the wrist's flexion and 0.32 of its ulnar deviation, and extends 0.70° per degree of ulnar deviation (R19a, `andreassen2026data`).
- **`book/src/arm/anatomy.md`:30** ("Four joints connect the five bodies, and seven joint coordinates …") and **:222** ("The model has five bodies … two axes at the wrist: seven coordinates in all"): there are now six bodies and still seven coordinates. The wrist is described as two joints. The radiocarpal joint takes 61 % of flexion and 32 % of deviation; the midcarpal joint takes the rest. The hand still turns about one centre in the capitate head, where the measured axes cross.
- **`book/src/muscle/whole-arm-1d.md`:66** ("The hand is one rigid piece in this model"): stands, since the hand still carries the distal row and the metacarpals. A clause could add that the proximal row moves with the hand's angles and that no muscle acts on it. Flexor carpi ulnaris pulls on the hand through the pisiform's ligaments.
- **Glossary (`book/src/appendix/glossary/arm.md`):** new entries for **proximal carpal row**, **distal carpal row**, **radiocarpal joint**, **midcarpal joint**, **intercalated segment** and **coupling coefficient** (how many degrees a bone turns per degree the hand turns).
- **R19a's proposed sections** ("Bones moved by their neighbours", "Finding the axis of a motion", "When is a group of bones one body?") and labs L1–L3 can now use the committed data in `models/ct/andreassen2026/` without a download.
- **A future atlas or geometry chapter:** by the mean of three living wrists, the atlas's carpus sits 6.1 mm ulnar and 2.8 mm dorsal on its radius, and its hand 4.3 mm ulnar, 2.4 mm dorsal and 1.8 mm proximal. Re-seated, every joint space falls inside the measured range (radiolunate 4.81 → 1.51 mm, against 0.78–1.55). See `carpus-round1.md` section 2.

**Done** (book catch-up pass 2026-11-19): `arm/anatomy.md` :11 (six rigid parts), :26 (the hand carries 23 bone surfaces; the scaphoid, lunate, triquetrum and pisiform are the sixth body; 0.61, 0.32 and 0.70° per degree, read from `arm.json`'s carpus section; `andreassen2026data` cited; link to `arm/carpus.md`), :30 (five joints, six bodies, seven coordinates), :38 (the wrist as two joints: 61 % and 32 % in the first, one centre in the head of the central wrist bone), :222 summary; `whole-arm-1d.md`:28 gains a sentence on the sixth part. `whole-arm-1d.md`:66 stands. Glossary entries and R19a's sections: the lead's (`arm/carpus.md`). The re-seated atlas carpus: no chapter, no change.

## From joint round 6 (the atlas elbow's large-strain cartilage law; `reports/joint-round6.md`)

The atlas elbow, which the chapters and labs run, now uses `bei2004`'s large-strain foundation law. Values are old → new as the labs read them; the old values are joint round 5's, so these lines replace that section's where they overlap:

- **`book/src/joints/real-elbow.md`:75–78** (varus column): −3.86° → −3.80°, −3.68° → −3.61°, −3.30° → −3.25°, −2.99° → −2.96°; valgus at 120° 1.75° → 1.74° (the others unchanged).
- **`book/src/joints/real-elbow.md`:41** ("tips 3.68° inward"): 3.61°. **`book/src/joints/balance.md`:122** ("opens 3.68°"; ulna 39.2 N): 3.61°; 39.0 N.
- **`book/src/joints/real-elbow.md`:42** ("tips 13.5° … At 30° it tips 29.2°"): 12.9°; 29.5°. **`book/src/joints/balance.md`:123** ("opens 13.5°, held by the posterior bundle with 105 N"): 12.9°, 103 N.
- **`book/src/joints/real-elbow.md`:90–93** (anterior bundle cut): 29.23° → 29.47°, 13.46° → 12.93°, 8.54° → 8.23°, 4.29° → 4.15°; further opening 26.6° → 26.8°, 11.0° → 10.5°, 6.3° → 5.95°, 2.5° → 2.4°.
- **`book/src/joints/real-elbow.md`:82 and `book/src/joints/balance.md`:125** (gap choices): 1.39° → 1.38°, 2.22° → 2.21°; 2.82° unchanged.
- **`book/src/joints/real-elbow.md`:84** (90°, 1–4 N·m): 3.19° → 3.18°; the slope from 2 to 4 N·m 2.19 → 2.21 N·m per degree (the printed "2.2" and "within 0.03" stand).
- **`book/src/joints/balance.md`:121** (4 N·m, 3.65°): 3.64°.
- **`book/src/joints/contact.md`:162** ("The simulator has that law too and the elbow does not use it"): both elbows now use it; the lab's worked example, a quarter of the thinnest layer deep, is unchanged.
- **`book/src/joints/real-elbow.md`:138–142 and :186** (the atlas curl): already stale before this round (the model gave 404.1 N and 1,750 steps against the printed 408 N and 1,753); with the law 404.4 N (radius 106.3 N), 1,782 steps, slides within 1.18 mm, deepest overlap 17.0 %, cartilage energy 23.8 mJ.
- **`book/src/joints/real-elbow.md`:45 and :144** (holding 2 kg: 280 N at 60°, 304 N at 25°): already stale before this round (277.1 and 300.2 N); the law moves them by 0.1 N.
- **If a chapter describes the notch's shape:** the bony notch spans about 180° about the trochlear centre (180 ± 15° in three CT arms; 182° on MRI, abstract), as the atlas's 191° does; cartilage runs on past the bone at both tips (a lead).

**Done** (book catch-up pass 2026-11-19), re-measured with the `real-elbow` and `joint-balance` labs and `real_elbow.rs`: `real-elbow.md` step 3 (12.0 %, 3.7 %, 3.61°), step 4 (12.9°, 29.5°), the laxity table (varus −3.80, −3.61, −3.25, −2.96°; valgus at 120° 1.74°), the gaps (1.38°, 2.21°), the stiffness (3.18°), the cut table (29.47, 12.93, 8.23, 4.15°; further 26.8, 10.5, 6.0, 2.4°; the list's 5.95 rounds to 6.0), leaves-out 27°; `balance.md` steps 1 (40.3 N), 2 (the residual drops to −3.1, −5.6 and −9.6; was −3.2, −6.6, −10.3, not in the list), 3 (3.64°, 73.6 N), 4 (3.61°, 39.0 N), 5 (12.9°, 103 N), 7 (1.38°, 2.21°) and the cut check (10.5°); `contact.md`:162 (the elbow of Stage 4 uses the large-strain law). Found in this pass, not in the list: `real-elbow.md` step 6 (160.3 and 11.3 N, 1.37 MPa, 268 mm²), the hinge table (3.82°, 0.59 mm; 2.86°, 2.65° and 0.65 mm), the opening without the radial head (6.7, 5.8, 4.9, 4.2°), the strain table (anterior band under varus 2.4 %, radial collateral 12.0 %, lateral ulnar collateral 4.1 %) and :117 (12.0 %), the overlaps (6.9, 10.4, 12.7 %, 20.5 % in the curl, 28.6 % under varus at 60°), the axial load (157–160 N, 1.36–1.37 MPa, now at the bottom of the measured range, 262–274 mm²), the ulnar pressure (0.64 MPa over 54 mm²) and the valgus tilt (2.2°). The curl: see grasp round 2. The notch's shape: no chapter describes it.

## From bone round 1 (beam strain and the hand-position error budget; `reports/bone-round1-strain.md`)

Nothing in the dynamics changed. These are sentences that would change or that a chapter would gain.

- **`book/src/skeleton/rigid-body.md`:13** ("in everyday use it changes far less … treating its bones as rigid loses almost nothing"). This stands, and can now be given numbers.
  - In the 2 kg curl the shaft strains peak at about 530 microstrain in the humerus and 1050 in the forearm. That is a quarter and a half of the 2000 microstrain measured in living bone in vigorous running (`burr1996`), and about a tenth of yield.
  - The hand ends 2.4–4.4 mm from where rigid bones put it (2–6 mm over the range of wall thickness and modulus). That is an extra "joint" of 0.4–1.4° per segment.
- **`book/src/skeleton/rigid-body.md`:116** (the limits of the rigid model; it lists only soft tissue). A bullet could be added: bones bend and twist too. The rigid model moves the hand by millimetres in daily tasks; impacts and throwing need elastic bone (R18f section 4.6).
- **A future chapter "How much does a bone bend?"** (R18f section 10). Its worked numbers can come from `bone_strain.rs`:
  - R18f's 2 kg hold gives 625 and 920 microstrain and 7.8 mm by R18f's hand method;
  - the full free-body method gives 662 and 789 microstrain and 8.4 mm, with 0.38° and 0.52° of twist that the hand method leaves out.

**Done** (book catch-up pass 2026-11-19): `skeleton/rigid-body.md` leaves-out gains "Bones that bend" with a link to `arm/bone-bending.md` (re-measured with `bone_strain.rs` `the_line_model_curl` on the merged tree: the hand 1.9–4.4 mm from the rigid bones' place). :13 stands; the numbers are left to the new chapter `arm/bone-bending.md`.

## From tissue round 14 (the default model corrected; `reports/tissue-round14-defaults.md`)

The line model's elbow muscles are at their measured shares of the elbow set (`holzbaur2007vol`): biceps ×0.7426, brachialis ×1.6697, brachioradialis ×0.7102, pronator teres ×1.9734, with peak forces through PCSA. P21's tendon reckoning is the default. The tissue bodies keep the atlas sizes; binding by area is not adopted. Every value below is the merged tree's, as the tests print it (the tests' comments give the old values too). Two chapter-reading tests stay failing until these are applied: `every_path_is_in_the_chapter_tables_with_the_models_fibre_length_and_force` and `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold`.

- **`book/src/arm/anatomy.md`:104–107** (the elbow paths' table, maximum isometric force): biceps long 418 → **310**, biceps short 285 → **212** (211.5), brachialis 453 → **757** (756.6), brachioradialis 232 → **165** (164.9). Pronator teres, if listed elsewhere: 125.9 → 248.4 N, its ulnar head 51.2 → 101.0 N. A sentence on where these come from: the atlas volume times the measured share (`holzbaur2007vol`, Table 2), so the atlas's biceps-to-brachialis ratio of 2.2 becomes the measured 1.0.
- **`book/src/arm/anatomy.md`:176–178 and the paragraph after** (the worked example of the joint-levers lab, elbow at 90°):
  - biceps long 45.45 mm, 377.0 → **280.0 N**, 17.14 → **12.72 N·m**;
  - brachioradialis 51.43 mm, 228.4 → **162.2 N**, 11.74 → **8.341 N·m**;
  - brachialis 26.84 mm, 441.5 → **737.2 N**, 11.85 → **19.78 N·m**;
  - "Brachioradialis, with about half the force of brachialis, gives almost as much torque" no longer holds: brachialis now gives the most torque of the four (19.78 N·m), more than biceps long (12.72). "The long head of triceps pulls harder than any of the bending muscles" no longer holds either (brachialis 737.2 N against triceps long 496.0 N).
- **`book/src/arm/anatomy.md`, step 1 of the joint-levers lab:** "69.26 N·m" → **67.27 N·m** on the positive side; −34.26 → **−34.27 N·m**. The chart's label for biceps long reads "45.5 mm, 12.72 N·m". (Step 4's deltoid numbers are shoulder round 2's item, above.)
- **`book/src/arm/scaling.md`:92–95** (the worked example, M1): bending torque at the model's own size 55.82 → **56.67 N·m**; by hand $56.67 \times 1.117 \times 1.004$ = 63.56 N·m *(our arithmetic; the lab prints it)*; from the model 62.43 → **63.42 N·m**; model ÷ measured 0.798 → **0.811**. Straightening: 31.55 → **31.65**, 35.37 → **35.48 N·m**, 0.568 → **0.569**.
- **`book/src/arm/scaling.md`, the table of the ten people (:118–127) and the steps (:109–114):** re-measure every row (the test prints each). Known: in every man the sideways raise is 0.34–0.56 of his strength (with shoulder round 2); in bending the elbow M2 (1.08) and M5 (1.00) are above 1.0; M4 and F5 bend with **64.31 N·m** (63.02), 1.4 per cent more than M1 (1.0); F5's ratio 2.08 → **2.12**; M2 1.062 → **1.081**, with stature cubed 0.871 → **0.887**; the five men's mean 0.897 → **0.916**, with stature cubed 0.793 → **0.810**.
- **`book/src/muscle/whole-arm-1d.md`:296–302** (the weight-curl lab):
  - step 2: fibre work 8.67 → **8.95 J**, stretch −2.49 → **−2.20 J**, gained 7.96 → **8.25 J** (damping 0.71 J, height 10.45 J unchanged);
  - step 3: the muscle most active at 20° is now **brachialis (0.09)**, then the long head of biceps (0.07); in the lift biceps long reaches **0.30** (0.32) and brachioradialis **0.12** (0.18); at 110° brachialis **0.25**, biceps long **0.12**, brachioradialis **0.12**;
  - step 4: 1.16 → **1.45 J**; the stretched fibres supply **2.20 J** (2.49);
  - step 5: 9.39 → **9.68 J**, 1.43 J, strays **0.75°** (0.61), biceps long **0.77** (0.91);
  - step 6: within 0.22° → **0.03°** (P21: the controller finds each tendon's rate of stretch in the present pose; the old 0.22° was that reckoning's error, not a lag); 8.92 → **9.14 J**; 8.22 → **8.44 J**;
  - step 7: **the arm no longer raises 9 kg**: the run stops at 0.20 s, 0.2 N·m short. The owner decides the lab's heaviest weight (report section 7, item 3); re-measure the step after.
- **`book/src/muscle/whole-arm-1d.md`, the whole-arm runs** (`atlas_shoulder.rs`): rigid tendons, stray **0.35°**, end 0.01°, fibre work **10.16 J**, damping 0.87 J, gained **9.29 J**; activations infraspinatus **0.60**, deltoid acromial **0.74**, deltoid clavicular **0.60**. Stretching tendons: stray **0.32°** (1.69°), end **0.02°**, **10.81 J**, 0.87 J, **9.94 J**, tendons **0.52 J**; activations 0.59, 0.73, 0.61.
- **`book/src/joints/real-elbow.md`:137 and :154** (the hinged and real curls): fibre work 8.667 → **8.953 J** (hinged) and 8.770 → **9.053 J** (real); largest departures 0.018° and 0.023°; 723 and 2,012 time steps; left over and gained **8.344 J**.
- **`book/src/joints/real-elbow.md`:142 and :184** (the joint force): the peak is **488 N** (408) at **31°** (26°), **24.9** times the weight (20.8: "about twenty times" → "about twenty-five times"); ulna on humerus **411 N**, radius on humerus **86 N**; holding at the end **269 N**, 13.7 times. Slide 1.15 mm, tip or twist 2.5°, overlap 16.7 % of the cartilage, 2.5 mJ in the ligaments and 28.6 mJ in the cartilage. Why it rose: brachialis, now the strongest flexor, has the shortest lever, so the same moment needs more force through the joint.
- **`book/src/joints/real-elbow.md`:45 and :144** (the lab holding 2 kg): at 60° **328 N** (280), at 25° **340 N** (304), at 110° **269 N** (225); "fourteen times" at 60° → about seventeen *(our arithmetic: 327.8 / 19.6)*; from 10° to 140° **251–351 N**, twelve to eighteen times the weight (220–305, ten to sixteen). The posterior bundle reaches **8.5 %** at 140° (8.3 %).
- **`book/src/muscle/*` or wherever the specific tension's refit is quoted:** 0.985 → **0.981** of 50.8 N/cm² (49.9 N/cm², SE 3.6); 50.8 is kept.
- **Elbow strength against Frey-Law's men** (`models/arm/spec.toml`'s finding and any chapter quoting it): flexion at 15, 40, 65, 90, 110° is **29.6, 46.8, 66.3, 68.2, 59.1 N·m** (30.4, 49.5, 67.0, 64.9, 54.4), z −1.98, −1.09, +0.26, +0.62, +0.19; extension 36.9, 38.1, 39.1, 42.5, 43.4 N·m (unchanged to 0.2). Against Holzbaur's five men, flexion 0.92 (0.90) of theirs.
- **`book/src/tissue/*` (the tissue curl, `solving/inertia.md`:106):** the re-recorded curl peaks at **110.3°**, ends **0.20°** off, strays at most **1.51°** (0.88° in the lead-in), **6.88 N·m** at the end; **6,550** Newton iterations (8.7 a tissue solve); 0.39 mm into bone and 0.40 mm between neighbours; fibres 12.78 J, 11.10 J on the skeleton. The bodies are at the atlas sizes; a sentence could say the measured sizes are in the line model only, and why (report section 1.4).
- **`book/src/tissue/attachment.md`** (being written): binding by area was tried as the default and not adopted (report section 2).

**Done** (book catch-up pass 2026-11-19): `arm/anatomy.md` the tables (310, 211, 757, 165; 248, 101), :50, the share paragraph at :94, the worked example (280.0, 162.2, 737.2 N; 12.72, 8.341, 19.78 N·m) and its paragraph (brachialis gives the most torque; triceps pulls harder than the long head of biceps), step 1 (67.27, −34.27). `whole-arm-1d.md` the force rule (0.7426: 70.9 cm³, 6.11 cm², 310 N), the worked example (279.95 N, 12.72 N·m, 310.4 N), steps 1–2 (280.0 N; 277.3 N, 5.820 N·m), :189, the strength steps (68.15 N·m, +0.62 SD; 42.53, −0.70; 53.43, 0.784; 65.14 at 1.6 m; at 15° brachialis 31 %, biceps long 27 %, short 20 %; at 110° brachialis 38 %, brachioradialis 19 %), both tables, the paragraphs (1.98; 0.19 to 1.00; 36.9 to 43.4), five men 0.92 / 0.69 / 0.88, the calibration paragraph :110 (the sweep re-run: every value from 1.02 to 1.24 passes, best 1.92 for 1.09–1.15, the assumed 1.036 about 1.97, 1.23 gives 1.98), the weight-curl steps 2–6 and the energy check (8.95, −2.20, 8.25 J; 0.09 brachialis and 0.07 biceps long at 20°; 0.30 and 0.12 in the lift; 0.25, 0.12, 0.12 at 110°; 1.45 and 2.20 J; 9.68 J, 1.43 J, 0.75°, 0.77; 0.03°, 9.14, 8.44 J), step 7 (below), the summary. `arm/scaling.md` the worked example (56.67, 63.55, 63.42, 0.811; 31.65, 35.49, 35.48, 0.569), steps 1–6 (0.811; 0.34 to 0.56; 64.31 against 63.42, 1.014; F5 2.12; three of the five men above the model; 1.081 → 0.887, 0.916 → 0.810), both tables (every row from the lab), :129 (M2 and M5 on the other side in bending; the deltoid-leverage clause dropped), :133 (M2 and M5). `muscle/anatomy.md` :174 (Stage 3 brings brachialis to 757 N, biceps long to 310 N) and "five answers" (310 N; twice the smallest). `solving/trust.md` :93 and :95 (38.1; 46.8, 66.3, 29.6, 1.98; 1.02–1.24, best 1.92 for 1.09–1.15). `real-elbow.md` step 7 (328 N, about seventeen times, 251–351 N, 8.5 %) and :117. `spec.toml` "Strength", "Elbow strength" and the `[specific_tension]` note (0.981, 49.9 N/cm², SE 3.6; 23.7 N·m; 1.062 on the ratios). Step 7 of the weight curl: **the arm no longer raises 9 kg** (the run stops at 0.20 s, 0.2 N·m short); the chapter now says so and that 8.7 kg is the heaviest weight the arm raises in 1 s (8.8 kg stops at 0.25 s); the lab's 9 kg default and `weight_curl_*` tests are unchanged, for the owner. The whole-arm runs and the real-elbow curl: superseded by grasp round 2. The tissue items: superseded by tissue round 15. `tissue/attachment.md`: a stub, not done.

## From grasp round 2 (the lumped grasp as the default; `reports/grasp-round2-default.md`)

Every weight is now held in the grasp's handle by friction, not welded to the hand (`KENOMA_HAND=welded` gives the old numbers, which the items above quote). The laboratories still weld their weights, so their steps are unchanged.

- **`book/src/arm/anatomy.md`:151** ("The model's hand is one rigid piece with no finger joints, so all it can show of them is what they do at the wrist"). The hand is still one rigid piece, but the four fingers now turn together on it about the knuckles (the lumped grasp). When the arm holds a weight, FDS, FDP and a lumped interossei muscle hold the fingers closed on a handle, and the long finger extensors open them.
- **`book/src/muscle/whole-arm-1d.md`:312–316** (the whole-arm runs, 1 kg). Rigid: stray **0.37°**, end **0.00°**, fibre work **10.10 J**, damping 0.87 J, gained **9.23 J**; activations infraspinatus **0.60**, acromial deltoid **0.73**, clavicular deltoid **0.60**. Stretching: stray **0.25°**, end 0.02°, **10.72 J**, 0.87 J, **9.85 J**, tendons **0.49 J**; 0.59, 0.73, **0.60**. A sentence could be added: holding the kilogram in the grasp raises the radial wrist extensors' activation from 0.11–0.12 to **0.16–0.18**, and FDP's from 0.03 to **0.12**. That is the co-contraction of a power grip.
- **`book/src/joints/real-elbow.md`:137 and :154** (the hinged and real curls): fibre work **8.966 J** (hinged) and **9.048 J** (real); largest departures 0.018° and **0.021°**; steps **739** and **2,121**.
- **`book/src/joints/real-elbow.md`:142, :144 and :184** (the joint force in the curl): peak **529 N** at **30°**, **471 N** ulna on humerus and **74 N** radius on humerus; **272 N** holding at the end; **27.0** and **13.9** times the weight ("about twenty-seven times"). Deepest overlap **20.5 %** of the cartilage; slide 1.14 mm, tip or twist 2.4°; ligaments 2.3 mJ, cartilage **31.7 mJ**, plus 3.1 mJ in the handle. A sentence could be added: the finger flexors that hold the handle add about 40 N to the joint's peak. The likely reason is that FDS crosses the elbow (judgement: not separated by a run).
- **`book/src/tissue/*` (the tissue curl; `solving/inertia.md`:106):** the re-recorded curl peaks at **110.3°**, ends **0.19°** off, strays at most **1.49°** (0.89° in the lead-in), **6.86 N·m** at the end (line muscles in the same state 15.74), 6,356 Newton iterations (9.4 a solve), 0.39 / 0.40 mm, fibres 12.64 J, 11.08 J on the skeleton.
- **A future section on the grasp** (R18e's "the grasp, and holding by friction"). For 2 kg the squeeze is 33.8–34.1 N (N ≥ W/2μ, μ 0.29). The fingers close 0.29° past the handle's surface. In the curl FDS + FDP carry 58–119 N (welded: 28–33 N), and the tension across the wrist rises from 148 to 234 N. Known gaps: FDP:FDS 0.98 against 1.6, no FPL, abrupt tenodesis.

**Done** (book catch-up pass 2026-11-19): `arm/anatomy.md`:151 (the fingers close on a handle; FDS, FDP and one line for the interossei; the long extensors open them) and leaves-out "Fingers"; `whole-arm-1d.md` :66, the whole-arm runs (grasp; rigid 0.38°, 0.01°, 10.10, 0.87, 9.23 J, deltoid acromial 0.73, clavicular 0.60, infraspinatus 0.60; stretching 0.26°, 0.02°, 10.72, 0.87, 9.85 J, 0.49 J, 0.62 J more work), the grip sentence (radial wrist extensors about 0.16 against about 0.11 welded, FDP 0.12 against 0.03; the welded values re-measured with `KENOMA_HAND=welded`), leaves-out "Fingers"; `real-elbow.md` :131 (the weight held in the fingers), the curl table (0.018° and 0.021°, 8.966 and 9.048 J, **741 and 2,117** steps: the list's 739 and 2,121 are not what the merged tree gives), :140 (1.14 mm, 2.4°, nearly three times the steps), :142 (529 N at 30°, 471 and 74 N, 272 N, 27.0 and 13.9 times), :144 rewritten (the lab fixes the weight: 340 N at 25°, 269 N at 110°; with the weight fixed to the hand the curl peaks at 488 N, so about 40 N of the peak is the finger flexors', measured with `KENOMA_HAND=welded`, which settles the report's judgement), the energy table (9.048, 8.339 J), :160 (2.3, 31.7 and 3.1 mJ), the summary (529 N, about twenty-seven times). `real_elbow.rs`: the grasped step counts 739 → 741 and 2121 → 2117, the welded real elbow 2012 → 2020. The tissue curl: superseded by tissue round 15. The grasp section: covered by the new chapter `arm/grasp.md`.

## From line-model round 2, wrist (ulnar deviation, the forearm's soft tissue, tendon friction in motion; `reports/line-model-round2-wrist.md`)

- **Wherever the forearm's two bodies are described** (`book/src/skeleton/first-arm.md`, `book/src/arm/scaling.md`, and the last round's item "each now carries its own bone"):
  - The soft tissue no longer divides as the bones' volume does (0.45 to the radius).
  - Each atlas muscle goes to the bone it turns with. A muscle crossing the radio-ulnar joints is divided by a uniform twist: f² of its mass at fraction f goes to the radius.
  - Skin, fat and the rest twist as a sleeve from the elbow to the wrist.
  - Radius body 0.474 → 0.325 kg (0.308 of the segment); ulna body 0.579 → 0.728 kg.
  - The bodies' centres are 6.1 → 72.6 mm apart. The radius body's moment about the pronation axis is 4.59 → 2.92 kg·cm².
  - The segment's totals are unchanged.
- **Where a chapter gives the forearm's tissues:** skin 8.4 % and fat 23.6 % of the forearm (`marfelljones1984`). In the model, muscle within the segment is 0.447 kg and other soft tissue 0.154 kg.
- **The whole-arm runs, and any quoted forearm-rotation inertia or stray** (`whole-arm-1d.md` :312–316, and wherever the whole-arm task's numbers are quoted): the numbers move with the pronation inertia. The new values are in this round's execution-ledger entry.
- **Tendon friction:** the capstan option now also acts in motion (`Model::with_sheath_friction`, off by default).
  - In a wrist flexion with 2 kg held, it turns 0.023 J (1.2 % of the fibre work) into heat.
  - The controller does not know of it, so the wrist strays 2.2° instead of 0.75°.
  - The 2 kg curl is unchanged.
  - Replace "static only" wherever the last round's sentence was added.
- **The wrist strength paragraph (`whole-arm-1d.md` :255–262):** ulnar deviation stays at 17.9 N·m, +3.8 SD. Add why:
  - FCU and ECU at their measured values give 9.4 N·m, on the measured mean.
  - The excess is the finger muscles, fully active under the comparison's rule (4.6 N·m at neutral), and the atlas's large FCU (46.4 against 34.6 cm³ pooled in vivo).

**Done** (book catch-up pass 2026-11-19): the ulnar-deviation paragraph of `whole-arm-1d.md`: at the straight wrist 16.8 N·m, 12.0 from FCU and ECU and 4.6 from the finger muscles (re-measured with a temporary per-muscle breakdown at elbow 90°, every muscle with an ulnar moment arm fully active, as `common::strength` does); the atlas FCU 46.4 cm³ against 37.1 ± 13.6 cm³ (`holzbaur2007vol`, Table 2; the pooled 34.6 cm³ uses two unregistered sources and is not quoted). **Not re-measured:** the 9.4 N·m with FCU at its measured size (a scratch diagnostic of the round, not committed); not quoted. The forearm bodies and tissues: checked, no change (no chapter describes them). The whole-arm runs: as under grasp round 2 (this merged tree). Tendon friction in motion: off; covered by `muscle/retinacula.md`.
## From volume round 2 (the triceps at the olecranon, sizes by share, the wider box; `reports/volume-round2.md`)

Nothing on the default (atlas) path changed; `tissue.json` is unchanged (`arm_builder --check`). These are sentences a chapter on the labelled volume would change or gain.

- **A future chapter on the labelled volume** (P13's and P22's lists):
  - The overlap rule no longer cuts the medial head of triceps off the olecranon. Its end follows the bone where the atlas draws it into the ulna, up to 12.9 mm from the tip (`wegmann2022`), with a 3.68 cm² footprint (P22: 0.47).
  - The common tendon is one label, carried by the long head; the lateral head is tied to it.
- **The same chapter, the fat pad:** the olecranon fossa's fat pad is given to the solver as a rigid obstacle carried by the humerus (0.79 cm³, filled to the fossa's rims, 9.6 mm deep, `yamamoto2026`). It stands in for the deformable fat body R13c asks for, and the chapter should say so.
- **The same chapter, the growth:**
  - The muscles grow into the gap by measured share (`holzbaur2007vol`), from their bellies only.
  - In the elbow set, members above their share give voxels to those below it.
  - P13's "nearest muscle takes the gap" is now the `--growth distance` choice.
- **`book/src/arm/scaling.md`, "Muscle volume"** (P22's item): on the volume's surfaces the elbow set now has Holzbaur's shares (biceps 19.1 %, brachialis 19.2 %, brachioradialis 9.0 %, pronator teres 5.0 %, triceps 47.7 %; all within 0.4 SD).
- **Any sentence giving the volume's box or its cut muscles:** the box is now z 660–1365 mm, round the scapula, the clavicle and every muscle. No muscle is cut.
- **Any sentence on the volume curl** (P22's 98.6° failure at the triceps): see the report's section 5. With the measured elbow-flexor shares the curl fails earlier, at the biceps–brachialis interface.

**Checked, no change** (book catch-up pass 2026-11-19): the default (atlas) path is unchanged and no chapter describes the labelled volume; `scaling.md`'s "Muscle volume" is about the line model, which now has the measured shares (tissue round 14, applied above).

## From tissue round 15 (the forearm's muscles beside the bodies; `reports/tissue-round15-line-muscles.md`)

The tissue arm now has the 22 forearm and hand muscles without bodies as line muscles beside its nine bodies. This is the default. `TISSUE_PATH=line-muscles=omit` gives grasp round 2's numbers, which the item above quotes. These items replace that item's tissue-curl numbers.

- **`book/src/solving/inertia.md`:106** (the tissue curl):
  - the curl peaks at **110.2°** and ends **0.15°** off, at most **1.48°** from the path (0.98° in the lead-in);
  - at the end the tissue gives **5.78 N·m** and the forearm's line muscles **1.15 N·m** more;
  - **5,275** Newton steps (8.2 a solve); 0.40 / 0.39 mm;
  - fibres **11.66 J**; on the skeleton, **10.33 J** from the tissue and 0.74 J from the line muscles.
  - A sentence should say that the forearm's other muscles have no bodies yet: they pull beside the bodies as the line model's muscles and touch nothing.
- **Wherever the tissue arm is described as nine muscles moving the elbow** (`solving/coupling.md`:130, and the tissue chapters that introduce the arm of bodies): the elbow is moved by the nine bodies and the forearm's 22 line muscles. The line muscles carry up to 1.2 N·m of the elbow moment, about a sixth of the holding moment at 110°, and pronate the held forearm by 0.3–0.4 N·m.
- **A future section on the grasp:** in the tissue curl FDS + FDP carry up to 98.5 N halfway through the move, and FDS's pull across the elbow is at most 0.14 N·m. Most of the forearm muscles' elbow moment comes from the wrist flexors and extensors that arise at the epicondyles.

**Done** (book catch-up pass 2026-11-19): `solving/inertia.md`:106 re-measured by running `measure_the_tissue_elbow_curling_a_two_kilogram_weight` (`--profile measure --features biomech/parallel`, 12 threads, the recording written to the scratchpad, not committed): MET, peak 110.2°, 0.15° off, stray 1.48° (0.98° in the lead-in), 5.78 N·m from the tissue and 1.15 N·m from the 22 line muscles at the end, 5,275 Newton iterations, 8.2 a solve, 0.40 and 0.39 mm, fibres 11.66 J, 10.33 J and 0.74 J on the skeleton, 1,063 s ("about 18 minutes"); the sentence on the forearm's muscles without bodies, with a link to `solving/line-and-tissue.md`; the comparison with the recording from before P17 dropped, keeping the amplification's tenth of a degree. `coupling.md`:130: checked, no change: it does not describe the arm as nine muscles (its numbers are of the arm without the tissue's mass). No other tissue chapter calls the arm nine muscles. The grasp section: covered by `arm/grasp.md`.

## From the book pass on the three stub chapters (2026-11-19; `arm/whole-arm-3d.md`, `arm/limits.md`, `tissue/attachment.md`)

Written on `feature/accurate-arm-baseline` at `9b941036`. Other lanes change the model at the same time (tissue round 16 resizes the bodies), so every number below must be re-checked against the code after they land. Numbers marked **(lab)** are read from a lab and held by `crates/biomech_labs/tests/arm_whole_and_attachment.rs`, which fails if they move; the rest are quoted from reports and the committed files.

- **`arm/whole-arm-3d.md`**
  - **(lab, `elbow-set-sizes`)** the worked example and steps: biceps 169.5 cm³, 25.1 % of the tissue arm's set (674.4 cm³), 703 N; line model 70.9 + 55.0 = 125.8 cm³ of 671.1 cm³, 18.75 %, 522 N (310.4 N, 116 mm; 211.5 N, 132 mm); measured 18.8 ± 1.68 %, +3.8 SD; brachialis 76.7 cm³, 11.4 % against 19.1 %, −3.3 SD, 453 N against 757 N; brachioradialis 11.7 / 8.4 %, +2.0 SD; pronator teres 3.2 / 5.0 %, −2.7 SD; triceps 327.3 cm³, 48.5 / 48.8 / 48.7 %. **When tissue round 16 gives the bodies their measured sizes, the section "Two arms, two sets of sizes", the worked example, the lab's purpose and the summary's third bullet change**: the lab's tissue shares come from `tissue.json`'s volumes through `line_peak_force`.
  - `tissue.json`: 9,578 surface corners, 690 cm³ in the nine bodies; the atlas biceps 2.2 times brachialis.
  - The 2 kg curl (tissue round 15, the recorded run): 110.2°, 0.15° off, stray 1.48°; 0.40 / 0.39 mm; deepest overlap 2.02 mm (biceps long in brachioradialis); 5.78 + 1.15 = 6.93 N·m against 7.13 N·m to hold (`beside-the-bodies`); stand-ins 13.59 N·m; 11.66 J, 10.33 J, 0.74 J; 0.0001 J; lines −0.27 to +1.19 N·m. The controller's finger flexors 118.5 N at 20°.
  - Resized bodies (tissue round 14): stall at 81.5° and 102.4°; brachialis +51 cm³, pronator teres +12 cm³.
  - Stress recording: eleven quantities, about 8.6 MB for the curl (tissue round 13).
  - Kobayashi: biceps's largest section 14.1 cm², +2.7 SD; brachialis −0.4 SD (P22).
  - The table "The default model, 19 November 2026" must follow every change of default.
- **`arm/limits.md`** (a living chapter: change the date of each section with its content)
  - The tissue table follows `complete-arm-roadmap.md`'s status table of 2026-11-18.
  - Failing comparisons: wrist ulnar deviation 17.9 against 9.5 (2.2) N·m, +3.8 SD; fingers 4.6 of 16.8 N·m; FCU 46.4 against 37.1 cm³, 18.6 against 11.7 (4.2) mm, pooled 15.4 N·m (+2.7 SD); flexion 19.2 N·m at 50° of extension; supraspinatus 0.38 fixed, 0.47–1.47 moving; twitch 0.176 against 0.228 (`arney2025`), 85 ms; weight curl 9 kg stops at 0.20 s, 0.2 N·m short, 8.8 kg at 0.25 s, 8.7 kg raised. **If the owner lowers the weight-curl lab's maximum, the "Try it" steps and failure 4 change.** If `Girdle::Rhythm` becomes the default, failure 2 goes.
  - Other disagreements: the cut elbow 10.5° against 2.8° (`joints/balance.md`); shoulder 0.42 / 1.27 fixed, 0.53 / 1.43 moving (`arm/shoulder-girdle.md`).
  - Calibrations: 5.34; 1.23 (1.02–1.24 pass, best 1.09–1.15); the elbow's gap; 85 ms; the girdle's rest within 1.3 SD; 50.8 N/cm².
  - TARO: 22 y, 172.8 cm, 65.0 kg (`nagaoka2002`).
- **`tissue/attachment.md`**
  - **(lab, `binding-rules`)** sheet 66 × 44 × 4 mm, 8 mm cubes, 24 mm triangles: 12 corners; by vertex 12 cubes, 96 nodes; by area 54 cubes, 140 nodes; 6.4 mm²; 2 mm triangles 140 / 140; by vertex 140 nodes to 20 mm (20 cubes at 20 mm), 96 from 22 mm; share 0.5: 50 cubes, 134 nodes; footprint face 2,904 mm².
  - From tissue round 13: 19 bound areas; lateral head 32.2 → 17.2 cm², relaxed 35.9 / 47.1 N against line 34.6 / 47.3 N (was 88.0 / 127.7 N); brachioradialis 17–31 mm from the styloid tip; brachialis origin 35.9 cm², 73.5–169.5 mm; 141 / 214 nodes by vertex, 187 / 197 by area on footprints of 35.86 / 36.86 cm² (re-run of `anchorage.rs`'s audit on `9b941036`: volume round 2 moved the volume surface's numbers from round 13's 208 and 187), up to 32 % (132 → 174); node distances 5.3–7.7 mm mean, 13.1 mm largest (the audit re-run; round 13 had 13.7), 13.9 mm diagonal; the medial head: 30.0 cm², 11.8 cm² above the groove, lowest 25 mm; band 18.2 cm², 54.6–118.3 mm, 20.5 / 26.3 N, 1.2 times; 8.6 mm and 12.8 mm inside the short head of biceps; 19 pairs kept apart; 15–22 times (rounds 9, 10, 12).
  - From tissue round 14: binding by area, curl peak 107.0°, 8.5° short; ECRL 0.15 against 0.44–0.48 (scaled shapes).
  - Footprint stress: 310.4 + 211.5 = 521.9 N; 4.8 to 3.3 MPa; 22.7 MPa in the tendon (23.0 mm², `smart2021`); 4.7 to 6.8 times; the tissue arm's 703 N, 6.5 to 4.5 MPa. `reports/r18f-bone-tissue.md` section 6 quotes 703 N for the line model's biceps, the size before tissue round 14; the line model's is now 521.9 N.
- **Sentences elsewhere to change**
  - `muscle/whole-arm-1d.md` ≈ line 322: "[What the model leaves out](../arm/limits.md) sorts everything below by how far each part of the model can be trusted" → "gathers everything below with the model's failing comparisons and calibrations". The chapter groups by kind (missing tissues, failing comparisons, calibrations, one person, imaging); it does not rank by trust.
  - `solving/coupling.md` defines the bound node; `tissue/attachment.md`, earlier in reading order, now defines it first. The glossary entry stays in `glossary/solving.md`; move it to `glossary/tissue.md` if the glossary is to follow first use.
  - `tissue/muscle-3d.md` (Stage 5, a stub, not this pass's) is linked from `attachment.md` as the chapter of the 2 kg curl.

**Done** (cleanup pass, 38e1a956, a3adb1b9, 2e924130; the curl from the lead's re-recording at 8ffe488f, `.tmp/curl.log`): **`whole-arm-3d.md`**: the bodies now have the line muscles' sizes, so "Two arms, two sets of sizes" became "One set of sizes" (the resizing per body from `tissue-report.md`: 95.5 → 70.9, 74.0 → 55.0, 76.7 → 128.1, 79.1 → 56.2, 12.1 → 24.0 cm³; 687 cm³ in the nine; 9,578 corners unchanged; σ 58.7 N/cm²); worked example re-measured from the lab and `arm.json` (358.7 + 244.4 N, 116/132 mm, 70.9 + 55.0 = 125.8 cm³ of 671.1, 18.75 %, −0.02 SD; brachialis 128.1 cm³, 19.1 %, 874 N; every row within 0.05 SD, by construction, and the chapter says so); lab purpose and steps (brachioradialis 79.1 → 56.2 cm³, 8.4 %; triceps 327.3 cm³, 48.8 against 48.7 %); the 2 kg curl: MET, 111.1°, 1.06° off and turning, stray 1.13° (lead-in) and 1.71°, 0.40/0.40 mm, deepest overlap 0.38 mm (pronator teres in biceps long), fibres 12.47 J, 10.01 and 1.25 J on the skeleton; at the end tissue 4.62 + lines 1.43 = 6.05 N·m against the hold's 7.15 N·m (`beside-the-bodies`), stand-ins 20.40 N·m, brachialis 292 against 465 N, biceps long 41 against 60 N; the comparison with the atlas sizes (0.13°, 1.37°) said plainly; the default table (sizes measured, the atlas's an option; a row for the balanced wrist); check-against-measurement (shares by construction; the resized heads' largest sections 5.78/4.63 cm², brachialis 12.04, not yet compared with `kobayashi2026`); summary. Test `elbow_set_sizes_reproduces_the_worked_example` re-quoted. **`tissue/attachment.md`**: footprint stress at 603.1 N (5.6 to 3.9 MPa, tendon 26.2 MPa; ratios 4.7–6.8 unchanged); the 703 N sentence dropped (both arms alike); the binding audit re-run (`audit_the_bound_nodes_of_every_body`, ignored, 1 s): brachialis origin 39.5 cm² on the resized atlas surface, 153 / 214 nodes by vertex, 224 / 201 by area at a tenth of a face, up to 30 % from quartering (medial head 135 → 176), node distances 4.6–7.6 mm mean, 13.2 mm largest. **`arm/limits.md`**: failing comparisons re-measured at HEAD: (1) wrist flexion, plateau 17.0–17.2 N·m from 40° extension to 25° flexion, 16.1 N·m at 40° (+1.05 SD), extension −1.50 SD across studies, Holzbaur 0.85/0.48; ulnar deviation now passes (8.7, −0.4 SD; 17.3 N·m fully active, 8.5 from the finger and other muscles); (2) supraspinatus 0.38 fixed, 0.42–1.47 moving; (3) palmaris longus 0.398 (new); the twitch and the weight curl moved to "now pass"; other disagreements: shoulder 34 comparisons, two signs, ten over 20 mm, 0.53/1.03 fixed, 0.94/1.14 moving, Hughes 1.26; the tissue bullet rewritten; calibrations 5.02, 1.07–1.29 (best 1.10–1.14), 75 ms, 58.7 N/cm² (a fit to nine studies, SE 5.9) and a new row for VA 0.96; one person and imaging (bone comparison added as a third item); "Try it" rewritten for 8.5 kg (0.31 s brachialis and 0.08 s biceps long at the ceiling; in 0.5 s it stops at 0.02 s, 2.9 N·m short). **Sentences elsewhere:** `whole-arm-1d.md`:330's "sorts … by trust" → "gathers … with the failing comparisons and calibrations". **Left:** the bound node's glossary entry stays in `glossary/solving.md`; `tissue/muscle-3d.md` is still a stub; `whole-arm-3d.md`:21's controller finger flexors (118.5 N at 20°) and the same in `solving/line-and-tissue.md`:23 not re-measured (no test prints it on the tissue controller; the line model's grip-law curl gives FDS + FDP 118.4 N at 0 s); the stress recording (8.6 MB) unchanged in size; `limits.md`'s cut-elbow 10.5°/2.8° and the girdle rest kept as `joints/balance.md` and `shoulder-girdle.md` give them; the tissue test `a_muscle_held_at_both_ends_pulls…` is not a comparison with measurement and is not listed.

## From joint round 7 (the notch's cartilage outline, T6's film threshold, the notch on MULTIS; `reports/joint-round7.md`)

Only the seated elbow changed. The chapters run the atlas elbow, so no printed lab number moves. The sentences below would change or could be added.

- **`book/src/joints/surfaces.md`:188** ("the notch of the ulna is the trochlea's cartilage surface again, moved outward by a small gap, over the half turn and the width that the atlas ulna covers"). For the seated elbow the notch now runs on past the bony tips by the cartilage that covers them: 6° at the olecranon and 9° at the coronoid (`giannicola2015`, abstract), 206° in all. The atlas elbow is unchanged.
- **`book/src/joints/surfaces.md`:182** (the cartilage of the two bones together is 1.87 mm, `miyamura2019`). A check could be added: on fat-suppressed MRI of three donated arms (MULTIS), the cartilage between the olecranon and the back of the trochlea is 1.5 mm (1.1–1.8). That is `miyamura2019`'s 0.78 + 0.82 mm for that part of the joint. The model's 1.87 mm is its mean over the whole notch.
- **If a chapter describes the notch's size:** on CT of the same three arms the bony notch is 19–23 mm wide and 744–1,120 mm² in area. That is 11–12 times the square of its groove's radius; the model's is 9 times. The model's notch stops 6.7 mm lateral of the groove, where the real one runs on 9.5–11.5 mm.
- **If a chapter quotes `smithson2021`'s contact areas (76–77 mm²):** they were read by a pressure film that registers only above a threshold. For the film used, at its listed range and default setting, that is 162 kPa (3 of 255 counts of 2,000 psi). The seated model's area above it is 12–30 % less than its whole contact.

**Done** (cleanup pass, 5a77e95d): `joints/surfaces.md` gains a paragraph "The seated elbow" (an option; the chapters run the atlas elbow): the notch runs on 6° and 9° past the bony tips (`giannicola2015`, abstract), 206° in all (`elbow-seated-report.md`: 6.0°/9.0°; joint round 7 section 3: 191.4° → 206.4°). `surfaces.md`:182 gains the MULTIS check (1.5 mm, slices 1.1–1.8, beside `miyamura2019`'s 0.78 + 0.82 = 1.60 mm, cited `multis-simtk`). Notch size: only the model's stop, 6.7 mm lateral of the groove, and the donors' 1.03–1.35 r0 are given (in the joint round 8 bullet of the same paragraph); no chapter describes the notch's width or area, so 19–23 mm and 744–1,120 mm² were not added. `smithson2021`: no chapter quotes it; not added.

## From joint round 8 (the trochlea's lateral flank, the notch widened to its measured extent, a cartilage map; `reports/joint-round8.md`)

Only the seated elbow changed. The chapters run the atlas elbow, so no printed lab number moves. The sentences below would change or could be added.

- **`book/src/joints/contact.md`:66** ("For the thickness the model adds the mean thickness of the two layers of each pair … 1.87 mm together; … 1.85 mm together"). True of the atlas elbow. For the seated elbow the thickness now varies over the joint, from `miyamura2019`'s regions:
  - the trochlea 0.82–1.12 mm by zone, its lateral ridge and the groove beside the capitellum 1.06–1.40 mm;
  - the notch's coronoid part rising to 2.20 mm at its front outer corner, its bare middle 0.27 mm, its olecranon part 0.68 mm;
  - the capitellum 0.67–1.23 mm, the dish 0.73 mm at its middle to 1.10 mm at its rim.

  Where the olecranon meets the back of the trochlea the two layers make 1.5 mm, the value measured on MRI of three donated arms (MULTIS). A sentence could add that the force then also pushes the bones towards thinner cartilage, because the stored energy depends on where the point lies.
- **`book/src/joints/surfaces.md`:188** ("the notch of the ulna is the trochlea's cartilage surface again … over the half turn and the width that the atlas ulna covers"). For the seated elbow:
  - Past the crest of its lateral ridge the trochlea is no longer a solid of revolution. It climbs behind and falls into the groove beside the capitellum in front, as the atlas bone does (fitted to 0.37 mm).
  - The notch runs on laterally to the width measured on CT of three donated arms, 1.18 times its groove's radius from the groove (the atlas ulna stops at 0.6–0.9), keeping only the part of that widening the measured notch covers.
  - That part's surface is built to clear the humerus through the whole range of bending.
- **If a chapter describes the trochlea as a solid of revolution** (`book/src/joints/real-elbow.md`:14, "a profile of degree 6 turned about the fitted axis"): true of the atlas elbow and of the seated elbow's trochlea between its crests. Lateral of the lateral crest the seated elbow adds a flank that varies with angle.

**Done** (cleanup pass, 5a77e95d), with the owner's ruling of 2026-11-19 (the widening off by default, `widen_notch = false` in `elbow-spec.toml`, `ELBOW_VARIANT=widened`; the flank and the cartilage map stay on, checked in `elbow-seated-report.md`): `joints/contact.md` after :66 gains the seated elbow's cartilage map (values checked against `elbow-seated-report.md`: trochlea 0.82–1.12, ridge and groove 1.06–1.40, notch coronoid part to 2.20, bare 0.27, olecranon 0.68, capitellum 0.67–1.23, dish 0.73–1.10 mm; 1.5 mm at the olecranon, `multis-simtk`); the sentence on the force pushing towards thinner cartilage was not added (not checked in the code). `surfaces.md`'s new paragraph: the flank (fitted to 0.37 mm) and the widened notch as **built, an option, off** (1.18 r0, the donors' 1.03–1.35; it moved no test into its band and cost two, `elbow-spec.toml`'s note). `real-elbow.md`:14: a parenthesis that the seated elbow adds the flank. The "clears the humerus through the whole range" sentence was dropped with the widening.

## From the muscle round, lane M (the weight curl's heaviest weight and the evoked twitch; `reports/muscle-round-twitch-curl.md`)

- **`book/src/muscle/whole-arm-1d.md`:304** (step 7 of "Try it: raising a weight"). The lab's heaviest weight is now **8.5 kg** (was 9 kg). The step should say:
  - at 8.5 kg, the heaviest the laboratory offers, the arm raises the weight in 1 s (rigid tendons);
  - the fibres do **33.34 J**, and the arm strays at most **0.04°**;
  - the long head of biceps is fully active for **a fifth** of the lift (0.20 s);
  - no muscle is fully active in the hold, and brachialis ends highest, at **0.77**;
  - in 0.5 s the run stops at 0.02 s, **8.3 N·m** short.
  - Why 8.5 kg (R19d): the mean of `freylaw2012`'s young men, scaled to the model's size, could move about **8.8 kg** in this move (6.3 kg for a man 1 SD weaker). He is limited mid-way, where the move is fastest; the model is limited near the start, where its leverage is least (9 kg stops at 0.20 s, 0.2 N·m short).
  - Drop "Lighten the weight a little at a time: the arm raises 8.7 kg in 1 s, and at 8.8 kg it stops at 0.25 s": the slider's 0.5 kg steps no longer reach 8.7 or 8.8 kg. Those two weights can stay as a statement about the model, not as a step.
- **`book/src/muscle/activation.md`:111** (the twitch fit of the deactivation time). The test now stimulates **biceps and brachialis** (`todd2003`), in `arney2025`'s posture (shoulder flexed 50°). The twitch is potentiated by 1.58 (`kohn2018`) and is compared at **0.201** of the young men's voluntary maximum (96 % activation), not 0.228. A 3.4 ms pulse reaches that share. With the arm's 85 ms the twitch relaxes to half in **72.0 ms**, not 76.9 ms. The test fails, and the re-fit (96.9 ms) waits for the owner. Rewrite this sentence only after the owner decides. In every case, "an evoked twitch of its biceps" should become "of its biceps and brachialis".
- **Proposed new section, "What a twitch measures"** (R19d): which muscles the current reaches, potentiation, and what the twitch is divided by. Write it after the re-fit decision.

**Done** (cleanup pass, e259b384 and 2e924130), with the lead's model changes (deactivation 0.075 s, re-fitted to `arney2025`'s young men; the controller capped at VA 0.96): **step 7** of "Try it: raising a weight" rewritten from `weight_curl_gives_the_numbers_its_chapter_quotes`: 8.5 kg raised in 1 s, fibres 33.42 J, stray 0.02°; the ceiling 0.96 (`arney2025`, why) with brachialis at it for 0.31 s and biceps long for 0.08 s of the lift (no muscle fully on any more); none at the ceiling in the hold; brachialis ends highest at 0.67; in 0.5 s it stops at 0.02 s, 2.9 N·m short; "Why 8.5 kg" from `freylaw2012` (8.8 kg, 6.3 kg 1 SD weaker; from the lab's source comment, R19d). The 8.7/8.8 kg step dropped; the model's own heaviest weight under the cap is not measured (the slider stops at 8.5 kg and no test prints it), so the "limited near the start" comparison is not quoted. Steps 1–6 and the worked example re-measured too (0.387 m; 7.59 + 2.98 = 10.57 J; 8.76 J, −2.51 J, 8.06 J, 0.71 J; activations 0.05/0.03, 0.22/0.11, 0.22/0.11/0.11; no weight 1.18 J, 2.98 J; fast 9.48 J, 1.42 J, 0.47°, 0.52; stretching 0.01°, 9.01 J, 8.30 J); the energy check's 8.76 J. **`muscle/activation.md`:111** rewritten from `an_evoked_twitch_of_the_elbow_flexors_relaxes_as_measured` (passes): biceps and brachialis, `arney2025`'s posture, 66.1 ms target, 75 ms, a 3.4 ms pulse, 11.18 N·m = 0.199 of the voluntary 56.2 N·m, half-relaxation 66.3 ms; 60 ms gives 58.1 ms; 64.7–71.2 ms over the share's 0.191–0.228; summary 85 → 75 ms. New section **"What a twitch measures"** (R19d): the current reaches biceps and brachialis (`todd2003`, read in part), potentiation by `kohn2018`'s 1.58 capped at full activation (an assumption; the model's gains 1.45–1.50), division by the voluntary maximum at VA 0.96. Glossary: post-activation potentiation. Tests: `weight_curl_raises_its_heaviest_weight_with_muscles_at_full_activation` renamed `…_at_their_voluntary_ceiling` and restated (the peak reaches 0.96 and never passes it); `weight_curl_gives_the_numbers_its_chapter_quotes` re-quoted, its "fully on" now "at the ceiling". **Left:** `weight_curl_stays_in_view_with_its_labels_apart_through_the_run` still fails (8.5 kg from 5° to 130°: the arm spans 60 % of the 460 × 438 view, just under the 0.6 asked); a label share of 0.20–0.2075 fixes the fill but then leaves 137 px beside the arm, too few for the labels, so no minimal framing fix exists and the lab source is unchanged.

## From grasp round 3 (the grip follows the load; `reports/grasp-round3-grip-control.md`)

The handle's squeeze now follows the load by R19b's grip law (safety factor 1.67, the load along the squeeze counted, a 70 ms slip reflex). The handle's friction is 0.45 (palm composite), with a wrap factor of 1.22, and its stiffness 27 N/mm (measured). `KENOMA_GRIP=constant` gives grasp round 2's constant squeeze on the new handle; `KENOMA_HAND=welded` is unchanged. The laboratories still weld their weights, but the `grasp` lab reads μ from the arm, so its default is now 0.45. Its test `grasp_reproduces_the_worked_example` (biomech_labs, `arm_catchup.rs`) fails until the chapter and the test are updated together.

- **`book/src/arm/grasp.md`**
  - :37–43, the worked example: the lab now opens at μ = 0.45. With no margin: 19.61/(2 × 0.45) = 21.8 N, 0.74 N·m. With the law: 29.8 N, 1.01 N·m, FDS 37.2 N, FDP 36.3 N, interossei 19.9 N, **3.74 N per newton** held (inside R18e's 1.5–3.9 band; the 4.2 was above it). Re-measure the lab's readouts. The lab has no wrap factor: either add it (the model's 2wμ) or say the lab's two contacts leave it out.
  - :51 and :54, steps 1 and 4: as above. Step 4's "raise the friction to 0.45" is now the default.
  - :64, the curl: least margin **1.59** (weaker contact; the law plans 1.67, the hold gives 1.72–1.73); stray 0.019°; FDS + FDP **33–125 N** (was 58–119), most at 0.3 s with the forearm low, 33–38 N with it raised; tension across the wrist up to 246 N, across the elbow 606 N.
  - :68–73, "How hard people squeeze … a law … not built": **built**. The squeeze follows the planned load (table in the report, section 3.1), leads it by 11 ms (V3, `toma2020` −12 to +17 ms), and a slip reflex recovers an object heavier than expected in 81 ms (V7).
  - :81, "Soft pads … 200 N/mm, chosen": 27 N/mm, measured on a cylinder handle (`dong2013`, palm and fingers in series). The fingers close 2.0° past the handle's surface for 2 kg held still (was 0.29°).
  - :86–90, the summary: N ≥ L⊥/(2wμ) + |L∥|/2; 3.74 N per newton; 33–125 N in the curl; "a law planned … not built" → built.
  - New point for the chapter: the load along the squeeze. The weaker of the two contacts governs; in the curl the along-load is 6–17 N. With round 2's constant squeeze, the weaker contact's margin would have been 0.79 at 0.3 s.
- **`book/src/joints/real-elbow.md`:131–146 and :184**, the curl: hinged and real strays 0.019° and 0.024° (0.018°, 0.021°); fibre work 8.939 and 9.023 J (8.966, 9.048); steps **907 and 2,125** (741, 2,117); slides 1.14 mm, tip or twist 2.5° (2.4°); peak **532 N at 31°** (529 at 30°), 477 N ulnar and 73 N radial (471, 74); holding 269 N (272); 27.1 and 13.7 times the weight (27.0, 13.9); deepest overlap 21.0 % (20.5); the energy table 8.313 J (8.339); stored 2.5 mJ in ligaments, 28.9 mJ in cartilage and **11.7 mJ** in the handle (2.3, 31.7, 3.1). :144: "about 40 N of it comes from the finger muscles" becomes about 44 N (532 − 488).
- **`book/src/muscle/whole-arm-1d.md`:314–316**, the whole-arm runs (1 kg): rigid stray 0.37°, fibre work 10.09 J, gained 9.22 J; stretching stray 0.26°, 10.70 J, 9.83 J, tendons 0.48 J (re-measure after the merge; section 6 of the report). The grip sentence: the radial wrist extensors reach 0.14–0.15 (was 0.16), FDP 0.11 (0.12), the interossei 0.22 (0.27).
- **`appendix/glossary/arm.md`**: add "slip margin" (the weaker contact's), "grip law" and "slip reflex".
- **The tissue curl** (`solving/inertia.md`:106, `solving/line-and-tissue.md`): MET, peak 110.2°, **0.14°** off (0.15°), stray 1.47° (0.98° in the lead-in), 0.40 and 0.40 mm, fibres 11.65 J, 10.31 J and 0.74 J on the skeleton, 5.77 N·m from the tissue at the end, 9.0 iterations a solve (389 solves); FDS + FDP halfway **103 N** (98.5). Re-measure the time on a quiet machine (1,399 s here, at a load of 15–20). The fingers close 1.97° past the handle (was 0.29°), which changes only the hand's mass distribution in the tissue arm.

**Done** (cleanup pass, 38e1a956, 2e924130; `joints/real-elbow.md` in 5a77e95d): `arm/grasp.md` from the `grasp` lab and `biomech_arm`'s `grasp.rs` at HEAD: μ 0.45 with its sources (`buchholz1988`, `seo2009b`, `seo2010`, `tomlinson2009`; 0.29 before); a paragraph on the wrap factor 1.22 (`welcome2004`), which the lab's two contacts leave out; worked example 19.61/(2 × 0.45) = 21.8 N, ℓ 33.7 mm, 0.74 N·m, FDS 27.1, FDP 26.4, interossei 14.5 N, 2.7 N per newton; steps: strongest in posture 340 N, 6 %; 40° flexed 296 N, strongest 394 N at 80° of extension (the end of the lab's range); margin 1.67 gives 36.4 N, 4.6 N per newton, the law's 29.8 N; a step 5 at 0.29 (33.8 N); the grip check at the protocol's VA 0.96: 379 N (−0.18 SD), 25 % weaker at 40°, and the lab's fully active curve 4 % higher; the curl (grip law): least margin 1.59 at 0.6 s, 1.72–1.73 in the hold, stray 0.018°, FDS + FDP 35–127 N (most at 0.3 s, 35–40 N raised; welded 33–38 N), wrist 264 N, elbow 600 N (welded 169 and 551 N); the load-along-the-squeeze paragraph (6–17 N along, 7–20 across); the grip law built: formula, S 1.67, leads by 11 ms (`toma2020`, −12 to +17 ms), slip reflex 70 ms, recovered in 81 ms, the still hold's 29.8 N, 1.01 N·m, 37.1/36.2/19.8 N, 3.7 N per newton; pads 27 N/mm (`dong2013`), fingers 2.0° past the handle; summary. `joints/real-elbow.md` (fork B, 5a77e95d): strays 0.018°/0.024°; fibre work 8.754/8.843 J; 896/2,087 steps; slides 1.14 mm, tip or twist 2.6°; peak 516 N at 32° (463 ulnar, 68 radial); holding 284 N; 26.3 and 14.5 times the weight; deepest overlap 19.8 %; energy table 8.843/−0.705/−0.004/8.133 J; stored 2.7, 29.5 and 11.7 mJ; :144 about 45 N from the fingers (welded peak 472 N); :184 516 N, about twenty-six times. `muscle/whole-arm-1d.md` whole-arm runs (1 kg, `atlas_shoulder.rs`, quotes re-measured in a416b797): rigid 0.38°, within 0.01°, 9.50 J, 8.63 J; front deltoid 0.59, middle 0.47, upper infraspinatus 0.46; stretching 0.26°, within 0.03°, 10.05 J, 9.18 J, tendons 0.40 J (0.55 J more work than rigid); grip: radial wrist extensors 0.12–0.13 (welded about 0.11), FDP 0.09 (0.03), interossei 0.17; welded runs 0.30°/9.57 J and 0.34°/10.16 J/0.44 J (test only). Glossary (arm): slip margin, grip law, slip reflex, wrap factor. Test `grasp_reproduces_the_worked_example` re-quoted at μ 0.45 (closed form W/0.90; step 4 at 1.67, step 5 at 0.29); `grip_strength_against_measurement…`'s quotes 394 and 296 N (the 1 SD and 20–30 % checks unchanged). The tissue curl: from the lead's re-recording (tissue round 16's item, below), not this list's values.

## From bone round 2 (measured forearm walls, the range beside every run, the forearm as a joined frame; `reports/bone-round2.md`)

Measured on `feature/accurate-arm-baseline` at `ebff1968` with bone round 2 merged. The lab test `bone_bending_reproduces_the_worked_example` (`crates/biomech_labs/tests/arm_catchup.rs`) quotes the old numbers and fails until the chapter and the test are updated together.

- **`arm/bone-bending.md`**
  - :33 "the forearm bones' is taken as 2.5 mm, within 1.5 to 3.5 mm" → measured on the CT of nine donors (MULTIS, `multis-simtk`): ulna 2.94 mm and radius 2.92 mm on average over the middle three fifths, 2.1 to 3.8 mm from the thinnest donor to the thickest. The ulna thins towards the wrist (3.25 to 2.51 mm), and the model follows each bone's measured profile. The humerus stays 4.4 mm (`tingart2003`); the CT gives 3.86 ± 0.84 mm, and the owner is to decide.
  - :54 (lab, worked example, 2 kg alone at 90°): humerus 662 µε and 0.82° unchanged; forearm 789 → **759 µε**; forearm turn 1.37° → **1.33°**; hand 8.4 → **8.2 mm**.
  - :55 (lab, the range): soft forearm 1272 → **1066 µε**, hand 14.3 → **13.5 mm**; stiff 604 → **603 µε**, 5.4 mm unchanged. "The forearm's wall, known least well, moves the answer most" → the forearm's wall is now measured; the modulus moves the answer most.
  - :57 (lab, the arm's own weight): 11.5 mm, **re-measure** in the lab.
  - :66 (the 2 kg curls): tissue curl forearm 1098 → **1044 µε** (humerus 513 unchanged), hand at most 3.8 → **3.7 mm**, range 2.6 to 5.7 → **2.6 to 5.5 mm**; line curl forearm 775 → **737 µε**, hand 4.4 → **4.3 mm**.
  - :85 "so the forearm's twist here is an upper bound" → it is not. Joined as the anatomy joins them (pivots at both radioulnar joints, the membrane, pronation held), the two bones twist 1.5 to 2.3 times as much per N·m as two tubes side by side, because the pivots stop them sharing the torque. Only bones rigidly joined at both ends would be stiffer (0.71 times). The membrane hardly resists twist.
  - New, if wanted: every tissue run now prints the bones' strain and the hand error in the soft, central and stiff sets and records them with the run (`RecordingHeader::bone_error`).
- **`arm/limits.md`**
  - :95 "Not yet compared: the bones' shapes and lengths against CT of many people" → the long bones' cortical walls, sections and lengths have been compared with the CT of nine donors (bone round 2): the atlas forearm bones are 17–22 % smaller in section at mid-length than the donors' mean, at about their mean length. The rest of the sentence stands.
  - :90–95 (cross-check against imaging): add the bone comparison as a third item.

**Done** (cleanup pass, 38e1a956, 2e924130), with the lead's ruling (humerus 3.86 mm from MULTIS, `tingart2003`'s 4.4 the cross-check, soft/stiff 3.4/5.4 mm): `arm/bone-bending.md`:33 walls from `bone_strain.rs` (`BoneAssumptions`): humerus 3.86 (SD 0.84) with Tingart's 4.4 ± 1.0, ulna 2.94 and radius 2.92 mm, 2.1–3.8 mm donor to donor, the ulna 3.25 → 2.51 mm, cited `multis-simtk`; the worked example redone at 3.86 mm (lever 0.316 m from `the_two_kilogram_hold_matches_r18f…`, 6.19 N·m; wall area 65.8 × 3.86 − π 3.86² = 207 mm², 0.633; I = 6310 mm⁴; EI 113 N·m²; 600 µε; our arithmetic, the same rule as the post-processor's area-matched hollow); lab (re-measured): 694 and 767 µε, 0.86° and 1.31°, 8.5 mm; soft 1077 µε and 13.6 mm, stiff 609 µε and 5.5 mm; "the modulus moves the answer most"; own weight 11.7 mm; the curls (`bone_strain.rs` on the lead's re-recorded curl): tissue 558 and 866 µε, hand at most 4.0 mm, 2.7–5.7 mm over the range; line curl 640 and 809 µε, 4.9 mm; :85 the joined frame (1.5–2.3 times, 0.71 rigid, the membrane hardly matters); summary 690/770 µε, 8.5 mm. `arm/limits.md`: the bone comparison added as a third imaging item; "not yet compared" no longer lists the bones' lengths. Test `bone_bending_reproduces_the_worked_example` re-quoted. **Left:** the item "every tissue run prints the bones' strain … `RecordingHeader::bone_error`" not added (no chapter describes the recording header).

## From shoulder round 3 (cuff parts, measured shares, the gliding surface; `reports/shoulder-round3.md`)

- **`book/src/arm/anatomy.md`:223 and the chapter's tables:** 32 muscles on **48** paths (was 45), **18 at the shoulder** (was 15). Infraspinatus is two paths (superior, inferior) and subscapularis three (superior, middle, inferior). Every shoulder row's peak force moved with the measured shares (pectoralis major ×0.57, subscapularis ×3.55, deltoid ×1.19, supraspinatus ×1.49, infraspinatus ×1.13, teres minor ×0.84, teres major ×0.87, coracobrachialis ×1.07). `every_path_is_in_the_chapter_tables…` and the chapter-count tests will fail until the tables follow.
- **`book/src/muscle/whole-arm-1d.md`, "Leverage at the shoulder":**
  - Seventeen parts, 34 comparisons (was fifteen and thirty).
  - Two have the other sign: the middle and lower subscapularis at the start of flexion. The upper infraspinatus is now right (8.6 mm against 13.4).
  - Ten are more than 20 mm off.
  - The paragraph's "a broad muscle is one line here" should say infraspinatus and subscapularis are now in Ackland's parts.
- **Same chapter, "The deltoid's turning leverage":**
  - The front deltoid winds round the shaft of the humerus.
  - It turns the arm inward with 4.8 mm at the side and 3.0 mm turned 40° out.
  - Measured shoulders have 16 to 28 mm at their peaks, rising with external rotation (`hik2019`, second-hand). The model's falls a little.
  - The rear deltoid's 43 mm is unchanged.
- **Same chapter, "Strength at the shoulder"** (and `book/src/arm/scaling.md`:127's shoulder columns): against Holzbaur's men, abduction **0.48** and adduction **0.93** (were 0.42 and 1.27). Each man's row in `scaling.md` moves (`shoulder_strength_compared_with_each_man_of_holzbaur_2007` prints them).
- **Same chapter, "All seven joints at once"** (grasp, the default hand):
  - Rigid tendons (with grasp round 3's grip law merged): stray **0.39°** (0.38° in the text), fibres **9.90 J**, energy gained 9.03 J. The hardest-working muscles are the front deltoid 0.69, the middle deltoid 0.54 and the upper infraspinatus 0.53.
  - Stretching tendons: **0.32°**, **10.49 J**, 9.62 J, tendons 0.49 J.
  - Real elbow (grasp): fibre work 8.939 / 9.023 J, 897 / 2094 steps; welded 727 / 2003 steps.
  - Welded hand: 0.34°, 9.96 J; and 0.46°, 10.60 J, tendons 0.53 J.
- **`book/src/arm/shoulder-girdle.md`:**
  - Line 71: abduction with the girdle fixed is **0.48** (0.42). With it moving: **0.84** and adduction **1.03**.
  - Line 79: "adduction is too strong" no longer holds (1.03; Hughes at 30°: 1.30, was 1.91). Replace it with the measured-shares paragraph.
  - Line 81: the capsule factor is **5.02**. It is still a calibration, kept by the owner's decision until a capsule membrane replaces it.
  - Line 97: Hughes mean **1.14** (was 1.02/1.03). Adduction is no longer the first of four reasons.
  - New material:
    - the gliding surface (an ellipsoid fitted to the ribs' outer surface, enlarged to envelope 95 % of it);
    - serratus over its elliptic section (3.1, 5.5, 1.2 mm inside the ribs, were 7.3, 10.0, 17.0);
    - posterior tilt 0.20 °/° to keep the scapula on the surface (AI 1.6–17.8 mm off it over 0–150°, against 38.9 mm at 150° before);
    - the reasons the default is still fixed (report section 6).
  - The lab `shoulder-girdle` quotes these numbers and should be re-checked.
- **A future section on the rhythm:** the posterior tilt is no longer r14m's composite 0.10 but 0.20, the top of the measured range, chosen for the gliding surface.
- **`book/src/arm/anatomy.md`:**
  - Line 60 says "in the model each is one path". Infraspinatus is now two paths and subscapularis three, the parts Ackland measured. The upper infraspinatus's failure is gone; the subscapularis parts still miss in flexion.
  - The atlas subscapularis is no longer "far smaller than the measured average": its volume is scaled to the measured share (×3.55).
  - Line 78 and every shoulder row of the tables have new forces.
  - Step 4 (line 192) quotes "subscapularis, 7.340 mm" raising the arm at the side. The lab now shows three subscapularis paths. `joint_levers_steps_read_as_the_chapter_says` fails with "no readout `subscapularis: moment arm`" until the step names a part.
- **`book/src/arm/scaling.md`** (`fit_to_person…` tests): every man's shoulder columns moved; M1's "raising sideways" is 0.35, was 0.41.
- **`book/src/arm/shoulder-girdle.md`, worked example:** "Head of the humerus moved from rest" is no longer 25.5 mm, because the rest posture's scapula is unchanged but the rhythm's tilt is 0.20. `shoulder_girdle_reproduces_the_worked_example` fails until the chapter takes the lab's new value.
- **Specific tension** (`spec.toml` findings, "Strength"; `muscle/anatomy.md` wherever the refit is quoted): with the shoulder's measured shares the refit to Holzbaur's men is **1.197 × 50.8 = 60.8 N/cm²** (SE 3.0; RMS residual 17.0 N·m, was 23.7). 50.8 is now 3.3 SE from the refit. `the_specific_tension_is_the_best_fit…` fails on that standard-error check; refitting is the owner's decision.

**Done** (cleanup pass, f43cb2be and 9126b34e; `muscle/whole-arm-1d.md` and the glossary are in the lead's commit of the shared files): every number re-measured at HEAD with the refit's 58.7 N/cm² on top of shoulder round 3, so most list values moved again. `arm/anatomy.md`: 48 paths, 18 at the shoulder (the tables list infraspinatus superior/inferior and subscapularis superior/middle/inferior; every force from the model: deltoid 393/605/871, supraspinatus 534, infraspinatus 464 + 464, teres minor 218, subscapularis 3 × 521, teres major 175, pectoralis major 110/963/61, coracobrachialis 142 N); the cuff paragraph (Ackland's parts, `ackland2008`; the narrow footprint; the middle and lower subscapularis wrong at the start of flexion; subscapularis's volume at its share); the deltoid and pectoralis sentences; the shares paragraph (the eight shoulder factors read from `arm.json`: 0.57, 3.55, 1.19, 1.49, 1.13, 0.84, 0.87, 1.07); step 4 names the three subscapularis parts (10.65, 7.719, 2.339 mm) and the front deltoid −30.44 mm; step 5; Check: two of 34, ten over 20 mm. `muscle/whole-arm-1d.md`: "Leverage at the shoulder" seventeen parts, 34 comparisons, two wrong signs (middle and lower subscapularis at the start of flexion), ten more than 20 mm off, upper infraspinatus 8.6 against 13.4 mm, subscapularis's parts 5, −2, −12 mm, the "one line" paragraph; "The deltoid's turning leverage": front deltoid wound round the shaft, 4.8 mm at the side and 3.0 mm at 40° out, `hik2019`'s 16–28 mm (secondary); rear 43 mm; "Strength at the shoulder": 0.53 and 1.03 (fixed girdle, the men's protocol), front deltoid's abduction lever at 60° 7.6 mm (was quoted 18 mm); cuff sarcomere ranges per part; whole-arm lab step 9 (infraspinatus superior 8.629 mm at 28°, inferior −9.178; front deltoid 8.792 and 21.20 mm). `arm/scaling.md` (lab `fit-to-person`): all of M1's worked example, steps 1–6 and both tables re-measured (M1 raising sideways 0.47, was listed 0.35; range 0.46–0.74; the lab still drives every muscle fully active, so its ratios exceed the protocol-matched ones; the chapter now says so and gives 0.78/0.71). `arm/shoulder-girdle.md`: tilt 0.20 and why; a paragraph on the gliding surface (semi-axes 110.2/234.1/149.0 mm, 95 % envelope, AI 1.6–17.8 mm and TS 6.4–8.0 mm off it, serratus 3.1/5.5/1.2 mm inside the ribs, from `build-report.md` and `the_scapula_slides_on_the_gliding_surface`); capsule factor 5.02; strengths fixed 0.53/1.03, moving 0.94/1.14, Hughes 1.26 (0.56 to 1.91, abduction at 90°; adduction at 30° is now 1.44, not the listed 1.30); "Built, not the default" rewritten from the measured blockers (4 wrong signs moving, lower serratus 0.41–1.65, middle subscapularis 0.37, capsule); steps 1 and 3: 25.0 and 50.4 mm. Tests: `arm_part.rs` table count 15 → 18, joint-levers worked example and steps, phone layout; `shoulder_girdle_reproduces_the_worked_example` 25.5 → 25.0 and 48.8 → 50.4 mm. The "All seven joints at once" bullet: the lead's. **Left:** the specific-tension bullet is superseded by the refit (below).

**Done** (cleanup pass, a416b797, 2e924130), the "All seven joints at once" bullet: `atlas_shoulder.rs`'s two whole-arm tests re-measured with the grasp and with `KENOMA_HAND=welded` and re-quoted (grasp rigid 0.38°, 9.50/8.63 J, 0.46/0.47/0.59; stretching 0.26°, 10.05/9.18/0.40 J, 0.45/0.47/0.60; welded 0.30°, 9.57/8.70 J, 0.46/0.47/0.60; welded stretching 0.34°, 10.16/9.29/0.44 J, 0.45/0.47/0.60); the chapter's paragraph as in grasp round 3's Done line. The real-elbow fibre work and steps are in `joints/real-elbow.md` (5a77e95d), not in this section of `whole-arm-1d.md`.

## From carpus round 2 (the seated hand, the wrist in series, the pisiform as its own body; `reports/carpus-round2.md`)

The default arm changed in the wrist and hand, so every wrist number moves. The elbow and shoulder numbers move only through the hand's 5 mm shift; section 7 of the report lists the quoted tests that moved.

- **`book/src/arm/carpus.md`:28** ("one body carrying the atlas surfaces of the scaphoid, lunate, triquetrum and pisiform"): the row now carries three surfaces. The **pisiform** is its own body, the sesamoid in the tendon of flexor carpi ulnaris. It rides on the triquetrum with the row, by its own driven turns with the row's coupling.
- **`arm/carpus.md`:34** ("No tendon is attached to it, so every muscle path, moment arm and strength of the arm is unchanged"): no longer true.
  - The hand hangs from the row: two joints in series.
  - FCU runs through the pisiform and on along the pisohamate and pisometacarpal ligaments to the hand.
  - FCU's deviation moment arm is 11.0 mm, where it was 18.7 (`garland2018`: 11.7, SD 4.2).
- **`arm/carpus.md`:72** ("The re-seated bones are kept for drawing and for the eight-bone wrist; the model's hand is …"): the hand now sits at its seated place, moved 5.25 mm (4.3 radial, 2.4 volar, 1.8 distal). Every bone is drawn there, and all 17 joint spaces of the built model lie inside the CT range.
- **`arm/carpus.md`:78** ("The hand hung from the row … is built but not used: three tendons … would pass inside their wrapping cylinders"): this form is now the default. The cylinders were re-derived for the two joints, and no path passes inside one.
- **`arm/carpus.md`, "What this model leaves out":** add two items.
  - The pisiform's own motion: its ligaments' stretch is counted as the tendon's.
  - How the soft tissue shares the hand's move: a linear rule over the carpus, a judgement.
- **`book/src/arm/anatomy.md`:142–143** (FCU peak forces 259 and 202 N): now 193.6 and 151.0 N. They come from the volume measured in living adults (34.6 cm³, three MRI series pooled), not the atlas's 46.4 cm³.
- **`arm/anatomy.md`:11, :26, :30, :222** (six rigid parts, five joints, six bodies): there are now seven bodies, counting the pisiform. The hand carries 23 surfaces, the row 3 and the pisiform 1. There are still seven coordinates.
- **`book/src/muscle/whole-arm-1d.md`:258–264** (the wrist strength table: 7.6, 11.8, 17.9 and 15.7 N·m):
  - extension 8.2 N·m (at 45° of extension);
  - radial deviation 11.6 (at 40° of ulnar deviation);
  - ulnar deviation **15.0** (+2.5 SD, inside the test's window);
  - flexion 14.8 at 40° of flexion; the flexion peak is 17.1 N·m at 35° of extension (it was 19.3 at 50°).

  The sentence on ulnar deviation should name the main remaining excess: the strength rule activates the finger muscles fully (R19c).
- **`whole-arm-1d.md`:252** (ten of twelve Garland moment arms within 2 SD): the count is unchanged. The values move: FCU deviation 10.8 mm, ECU 25.2 mm, ECRL −15.5 mm.
- **`whole-arm-1d.md`, fibre lengths:** palmaris longus now shortens to 0.398 of its optimal length with the elbow and wrist fully flexed. The test fails by 0.002; this is an owner decision.
- **Spec findings** "Wrist strength" and "Wrist moment arms" (`models/arm/spec.toml`): they still carry the base numbers and need re-measuring in the book pass.
- **Glossary:** **sesamoid** (a bone inside a tendon, such as the pisiform or the patella), and the **pisohamate and pisometacarpal ligaments**.

**Done** (cleanup pass, f43cb2be and 9126b34e; `whole-arm-1d.md` and the glossary in the lead's commit): `arm/carpus.md`: the row carries three surfaces, the pisiform its own body (a sesamoid, two driven turns with the row's coupling); :34 rewritten (the hand hung from the row, the wraps on the row, FCU through the pisiform and along the pisohamate and pisometacarpal ligaments; FCU's deviation lever 11.0 mm against 17.3 mm with a rigid wrist on the same arm (`carpus_round2.rs`; the listed 18.7 is the unseated base, not re-measurable) and `garland2018`'s 11.7 (4.2)); :72 the hand at its seated place, 5.25 mm, and 17 of 17 joint spaces re-measured with `tools/research/carpus2/joint_spaces.py`; :78's "built but not used" removed; two "leaves out" items added; the lab paragraph names three bones and the pisiform. `arm/anatomy.md`: seven bodies (:11, :26, :30, :222); FCU's two paths, volume 34.6 cm³ (`holzbaur2007vol`, `smeulders2010`, `greybe2013`) and its forces at 58.7 N/cm², 224 and 175 N (the listed 193.6/151.0 were at 50.8); the old claim that FCU makes the wrist stronger than the strongest man is gone. `whole-arm-1d.md`: Garland values (FCU 11.0, ECU 25.2, ECRL −15.5 mm; ECU flexion 2.1 and APL −2.8 mm; ten of twelve unchanged); whole-arm lab step 8 (FCR 13.51, ECU 2.390 / −5.253 mm); the fibre-length paragraph (ECRL 0.36, palmaris longus 0.398, left failing); the wrist table is the refit's (below). Glossary (arm): sesamoid, pisiform, pisohamate and pisometacarpal ligaments. **Left:** the spec findings "Wrist strength" (already carries the refit's numbers) and "Wrist moment arms" are under `models/`, the lead's; the `two-row-wrist` lab's drawing still lists the pisiform in the row (lab source).

## From the muscle refit round (activation matched to each strength study, brachialis's elbow lever, one specific tension for every study; `reports/muscle-refit-round.md`)

Every muscle's peak force rose by 58.7/50.8 = 1.155, and every strength comparison now drives the muscles as its study's subjects drove theirs. So every strength number and every peak force in the book moves. The whole-arm and curl numbers move too, because the same torque now needs less activation.

- **Specific tension, 50.8 → 58.7 N/cm²:**
  - `book/src/muscle/anatomy.md`:156–157 (the worked biceps: 50.8 N/cm², 418 N): 58.7 N/cm²; the force follows.
  - `muscle/force-length.md`:95 (the table row "50.8, best fit of a later arm model…"): add this model's own refit, 58.7 N/cm², to all its strength studies at once.
  - `arm/limits.md`:72 ("One specific tension, 50.8 N/cm², for every muscle"): now 58.7, refitted to every study, each counted once (SE 5.9).
  - `arm/scaling.md`:55 and every peak force in `arm/anatomy.md`'s tables: ×1.155.
  - The spec's "Strength" finding is updated; the paragraph quoting shoulder round 3's 1.197 (60.8 N/cm²) is superseded.
- **The strength rule** (`muscle/whole-arm-1d.md`, the strength-rule section; R19c's proposed "How hard does a person push?"):
  - The rule is no longer "agonists fully active, antagonists at rest" but each study's protocol: VA 0.96; finger muscles as the hand's task asks; measured co-contraction. The table is section 1.2 of the report.
  - Mark the judged values as judgements.
- **Wrist strength** (`whole-arm-1d.md`:258–264, the table carpus round 2 re-quoted):
  - Against `delp1996`: extension 7.9 N·m (+0.4 SD); radial deviation 9.8 (−0.6); ulnar deviation **8.7 (−0.4)**; flexion **17.2 N·m**, a plateau from 40° of extension to 25° of flexion (+1.4 SD), and 16.1 N·m at 40° of flexion (+1.05 SD).
  - The sentence "the model's flexion moment goes on rising as the wrist extends" no longer holds. The agonists' drive falls to 0.4 at the end of their range (`delp1996`), so the peak has moved from 50° of extension to a plateau ending at 25° of flexion. The test still fails on where it ends and on its size.
  - The ulnar excess was the rule's: the finger muscles gave 7.4 of the 15.0 N·m.
  - Across the other studies (register finding `wrist-strength-across-studies`): extension −1.50, flexion +0.90, ulnar deviation +0.45, radial deviation +1.09 SD (were −0.55, +2.5, +5.5, and radial not quoted).
  - Holzbaur's five men: 0.85 and 0.48 (were 0.95 and 0.67).
- **Elbow strength** (`whole-arm-1d.md` and `arm/scaling.md`, the `freylaw2012` table): flexion 31.2, 45.3, 60.4, 56.9, 45.2 N·m (−1.87, −1.19, −0.20, −0.27, −0.80 SD); extension 32.8, 37.0, 40.1, 44.3, 46.1 N·m. The model keeps 0.55 of its 90° moment at 15° (was 0.43). Holzbaur's men: 0.78 and 0.71 (were 0.92 and 0.69).
- **Brachialis's lever near extension** (the leverage paragraph and register finding `elbow-flexion-near-extension`):
  - brachialis 15.5 mm from 0° to 40° (was 11.4), on its interim 15.6 mm pulley (`murray1995`);
  - brachioradialis's pulley 14.1 mm (was 13.2) and ECRL's 4.0 mm (was 4.9): the builder now measures each muscle where it crosses the joint line;
  - the MRI layer (7.8 mm thick, 1.5 mm off the cortex, one MULTIS donor) as the anatomical check.
  - The register finding should take R20a's proposed text: leverage accounts for 3.5 of the 26.8 N·m at 15°.
- **Shoulder strength** (`whole-arm-1d.md`, "Strength at the shoulder"; `arm/shoulder-girdle.md`:71, :97): Holzbaur's men 0.53 and 1.03 with the girdle fixed (were 0.48 and 0.93), 0.94 and 1.14 with it moving; the Hughes mean **1.26** (was 1.14).
- **Grip** (wherever grip strength is quoted): the strongest grip is about 378 N (−0.18 SD of 402.1); it was 341 N.
- **The weight curl** (`whole-arm-1d.md`, the weight-curl lab's worked example; `weight_curl_gives_the_numbers_its_chapter_quotes`):
  - At 8.5 kg no muscle is fully on any more (the biceps long head was fully on for a fifth of the lift).
  - The model raises **11.0 kg** in the default move (11.5 kg stops at 0.18 s), above the measured 8.8 kg of the mean man. The lab's 8.5 kg is measured and stands. The reason is that the lab may drive muscles past the voluntary 0.96 (report section 4.2).
  - The fibre work and strays the chapter quotes at 2 kg and 8.5 kg move.
- **Every whole-arm quote** (`whole-arm-1d.md`, "All seven joints at once": the activations of the hardest-working muscles, fibre work, strays) and the twitch's share move with the peak forces. They are to be re-measured in the book pass.
- **Glossary:** **voluntary activation** (the share of a muscle's full drive a person reaches in a maximal effort, measured by twitch interpolation) and **co-contraction** (antagonists working at the same time).

**Done** (cleanup pass, f43cb2be and 9126b34e; `whole-arm-1d.md` and the glossary in the lead's commit), measured from `strength_refit.rs`, `atlas_arm.rs`, `atlas_forearm.rs`, `atlas_shoulder.rs`, `muscle_dynamics.rs` and the ignored one-minute sweep `sweep_the_elbow_flexors_operating_length_against_frey_law_2012` at HEAD: **specific tension** 58.7 N/cm² in `muscle/anatomy.md` (:129, the brachialis paragraph 874 N and biceps long 359 N, the "five answers" 359 N, a new table row; the worked example stays at `saul2015`'s 50.8 and 418 N because the `muscle-cross-section` lab hard-codes 50.8, and a sentence gives 483 N at 58.7), `force-length.md` (a 58.7 row, SE 5.9), `arm/scaling.md`:55, every peak force in `arm/anatomy.md`'s tables, and `whole-arm-1d.md`'s force paragraph (1.155, SE 0.117; Holzbaur-only factor 1.178 as a finding) and worked example (358.71 × 0.9017 = 323.45 N, 14.70 N·m; whole-arm lab steps 1, 2, 6). **Strength rule**: rewritten as each study's protocol (VA 0.96, co-contraction 0.10/0.05, wrist and finger muscles 0.3 judged, delp1996's 0.4 fall), judged values marked; the labs `elbow-strength` and `fit-to-person` still use the full rule and the chapters say so. **Elbow**: the freylaw2012 tables carry both the protocol values (31.2, 45.3, 60.4, 56.9, 45.2; 32.8, 37.0, 40.1, 44.3, 46.1 N·m) and the lab's fully-active ones; 0.55 at 15°; Holzbaur 0.78 and 0.71 (highest man 0.91); lab steps 1–4 re-measured (77.64, 49.20, 60.92, 74.38 N·m; 38/24/18 %). **Calibration** (the sweep): every operating length from 1.07 to 1.29 passes (was 1.02–1.24), best 1.76 SD at 1.10–1.14, 1.036 about 2.35, 1.23 gives 1.87. **Brachialis's lever**: 15.5 mm from 0° to 40° (lab), interim 15.6 mm (`murray1995`), MRI layer 14.3 mm (`multis-simtk`); brachioradialis's 14.1 and ECRL's 4.0 mm pulleys not quoted (no chapter gives pulley radii); R20a's 3.5 N·m not quoted (not re-measurable without the old lever). **Wrist** (delp1996, protocol): 7.9 (+0.4), 9.8 (−0.6), 8.7 (−0.4), flexion 17.2 at 25° on a plateau, 16.1 at 40° (+1.05 SD), the paragraph rewritten; the Full-rule breakdown re-measured as 17.3 N·m with 8.5 from the finger and other muscles (`where_the_ulnar_deviation_moment_comes_from`; the listed 7.4 of 15.0 was before the refit). The across-studies and Holzbaur wrist ratios (−1.50/+0.90/+0.45/+1.09; 0.85/0.48) are not quoted in my chapters. **Shoulder**: 0.53/1.03 fixed, 0.94/1.14 moving, Hughes 1.26. Glossary: voluntary activation (muscle); co-contraction was already there. **Left:** the grip (378.7 N against 402.1 (131.4), −0.18 SD) is quoted in `arm/grasp.md` and `arm_catchup.rs`'s grip test, the lead's; `arm/limits.md`:72 the lead's; the weight-curl and whole-arm/twitch bullets the lead's; register finding `elbow-flexion-near-extension` not in the book.

**Done** (cleanup pass, e259b384, a416b797, 2e924130), the weight-curl and whole-arm bullets: at 8.5 kg no muscle is fully on (under the cap since a763ee09 none can be); the weight-curl lab's fibre work and strays at 2 kg and 8.5 kg re-measured (muscle round lane M's Done line); the whole-arm quotes (grasp round 3's and shoulder round 3's lines). The model's heaviest raisable weight without the cap (11.0 kg) is superseded by the cap and not quoted; under the cap it is not measured. The twitch's share is the young men's 0.201, compared at 0.199 (`muscle/activation.md`). The grip: 379 N (−0.18 SD) in `arm/grasp.md`; the lab's fully active curve gives 394 N.

## From tissue round 16 (the wrist balanced, the brachialis at its measured size; `reports/tissue-round16.md`)

The tissue curl's controller now balances the wrist (`Wrist::Balanced`, the default; `TISSUE_PATH=wrist=held` gives tissue round 15's controller). The recording is re-made on the newest base (after carpus round 2 and the muscle re-fit).

- **`book/src/solving/inertia.md`:106** (the tissue curl): peak **110.2°**, **0.13°** off, at most **1.37°** from the path (1.18° in the lead-in); at the end the tissue gives **5.49 N·m** and the 22 line muscles up to **1.55 N·m**; **8,272** Newton iterations (11.5 a solve); 0.39 / 0.39 mm; fibres **11.47 J**; on the skeleton **10.02 J** (tissue) and **1.14 J** (line muscles); about 23 minutes.
- **`solving/line-and-tissue.md`** (lab `beside-the-bodies`) and wherever the controller is said to hold the wrist: the controller now holds the wrist still with the muscles that cross it, as a real arm does, and may use the wrist's muscles for the elbow only within that balance; a held wrist would carry 0.05 N·m at the end of the curl. The line muscles' elbow moment over the curl is −0.69 to +1.55 N·m, their pronating moment +0.32 to +0.77 N·m.
- **Where the tissue's sizes are discussed** (`solving/line-and-tissue.md`, or the tissue chapters that say the bodies keep the atlas sizes): the 2 kg curl with the bodies at the measured shares (`holzbaur2007vol`, variant `sizes-tissue`) is met (stray 1.75°, brachialis at 0.80 activation at the end), but they are not yet the default (owner's decision).
- **A future chapter on the labelled volume:** no curl on the volume's surfaces completes yet: with the brachialis sheet at 110 mm the curl reaches 96.7°, with the elbow set as drawn and the triceps sheets 99.4°; both stall at the front of the elbow.
- **Glossary:** **intermuscular septum** (a sheet of fascia from the deep fascia to the bone that divides the arm's muscles into front and back compartments).

**Done** (cleanup pass, 772f3893, 38e1a956; the lead's re-recording at 8ffe488f with the bodies at measured sizes, 58.7 N/cm², 0.075 s, the balanced wrist), so every number differs from this list's (which was the atlas sizes): **`solving/inertia.md`:106**: MET, peak 111.1°, 1.06° off and still turning back, at most 1.13° from the path in the lead-in and 1.71° once moving, a sentence comparing it with the atlas sizes (0.13°, 1.37°) and why (the bodies give less of their stand-ins' moment, the correction makes up more); tissue 4.62 N·m and the 22 line muscles 1.43 N·m at the end (summed from the log's per-muscle table); 7,252 Newton iterations, 13.6 a solve; 0.40 / 0.40 mm; fibres 12.47 J, 10.01 J and 1.25 J; about 22 minutes on a shared machine. **`solving/line-and-tissue.md`** (lab `beside-the-bodies` re-measured: 46.2 and 13.3 N·m, 22 %, 7.15 N·m; at 20° 2.0 against 30.9 N·m, 6 %; the three moment arms unchanged): the run (lines 1.43 of 6.05 N·m at the end, about a quarter; less than the hold because the elbow is still moving); a bullet on the balanced wrist (a held wrist carries at most 0.58 N·m of flexion and 0.19 of tilt); lines −0.49 to +1.70 N·m, pronating 0.33–0.61; ECRB up to 0.56, FCR 0.48, FDS 0.18 N·m; FDS + FDP 110 N halfway; fibres 12.47 J, 10.01 / 1.25 J; summary. Test `beside_the_bodies_reproduces_the_worked_example` re-quoted. **Sizes:** the measured sizes are now the default, written in `arm/whole-arm-3d.md` and `arm/limits.md` (the stub-chapter line above). **Left:** the labelled-volume curls (96.7°, 99.4°): no chapter describes the labelled volume yet. Glossary: intermuscular septum is already in `glossary/interfaces.md`; not duplicated.

## From joint round 9 (like-for-like radial share, the forearm's axial load paths; `reports/joint-round9.md`)

- **`joints/real-elbow.md`:129** ("Who carries the load"): the comparison there sets the atlas elbow's 91 % (forearm settled in valgus) against a straight-elbow review value and Markolf's alignment span. Add the like-for-like framing (R21d): the share depends on the rig. With the forearm free to tip, statics alone sets it (the lever rule: the share follows from where the load's line crosses between the two contacts). The cadaver values belong to their rigs: bones potted together, 57.2 ± 18.2 % (`kahmann2023`); hand-loaded, 57.8 % (`smithson2021`); alignment set, 7–93 % (`markolf1998`). The seated elbow in Kahmann's rig reads 44.6 % at 1,000 N in 60° pronation, film area 388 mm² against 395. In the hand-loaded rig the rigid forearm reads 30.0 %, and with the forearm's axial paths (options) 71.5 %.
- **A new section** (R21d's proposal, "Where the load line crosses the joint"): the lever rule (x − u)/(r − u) for two contacts on a free body, T4's statics band of 30.5–55.6 % (the model's mean 36.5 %), and why T4's earlier 50–60 % target could not be met.
- **A new paragraph on the forearm as a load path** (`joints/real-elbow.md`, or a forearm chapter after R18d): the radius rides up on the ulna under a hand load. The interosseous membrane's central band (toe to 1 mm, then 43.5 N/mm) and the TFCC carry part of the load to the ulna. In the model at neutral alignment, 90°, 134 N: 76.2 % reaches the proximal radius (`pfaeffle2005`: 75 ± 2), the membrane carries 10.5 % (19 %) and the TFCC 6.4 % (6 %). Shepard's gap closes at 109 N (89 N measured). Only once these paths are the default.
- **Glossary:** **interosseous membrane** (the fibrous sheet between radius and ulna whose central band runs from the radius down to the ulna; check `glossary/joints.md` first); **lever rule** (the share of a load that two supports take, set by where its line falls between them); **pressure film** (a thin sensor between joint surfaces that records pressure above a threshold; the force it reports is the sum of pressure times area where it registers).

**Done in the book pass, 2026-11-28**, re-measured on the merged base (`real_elbow_round9`, `real_elbow`, `real_elbow_round3` and `round14` suites run with `--include-ignored`; the `real-elbow` lab printed): `joints/real-elbow.md` "Who carries the load" keeps the atlas elbow's own share, now 92 % with the forearm 2.3° towards valgus (was 91 %, 2.6°), and adds the like-for-like framing and the **lever rule** $(x-u)/(r-u)$; a new section "The seated elbow in the rigs of cadaver studies" gives the forearm as a load path (radius riding on the ulna, membrane's central band and oblique fibres as rods, the TFCC's share set) and a table of the rigs. T4's statics band (30.5–55.6 %) and the earlier 50–60 % target are not quoted (the like-for-like rigs replaced them). Glossary (`glossary/joints.md`): lever rule, pressure film; interosseous membrane already in `glossary/interfaces.md`.

## From bone round 3, grasp round 4 and the lab fixes (lane X; `reports/round-bone3-grasp4-labs.md`)

Applied in this round with the tests that quote them (each test's comments keep the old value). Listed here for the book pass to check, and for the items still open.

- **`muscle/anatomy.md`** (lab `muscle-cross-section`, which now reads the arm's 58.7 N/cm²):
  - :148 the specific tension is the arm's own, 58.7 N/cm², Saul et al.'s method refitted;
  - :156–:159 the worked example's table, 8.23 × 58.7 = 483 N, about 49 kg; 418 N with the published 50.8;
  - :169–:176 the steps: 483.0 N; at half the fibre length 966.1 N; 721.0 to 337.8 N over 67–143 %; brachialis 523.6 N; brachioradialis 268.4 N;
  - :194 the brachialis at 58.7: 524 N (atlas) and 981 N (measured mean);
  - :215 "This chapter found 483 N"; :232 the summary's 483 N.
- **`arm/grasp.md`** (lab `grasp`, prime movers at 0.96):
  - :54 the strongest squeeze 327 N (was 340), the weight 7 % of it;
  - :55 285 N at 40° of flexion, 379 N at its strongest (were 296 and 394);
  - :61 the laboratory's curve is driven as a person drives a maximal effort; fully active it would be 394 N;
  - :82 the reflex raises the squeeze over 150 ms; V7's margin is back above 1 after 122 ms (was 81);
  - :89 the reflex's rise is the middle of the 100–200 ms that triggered pinch-grip responses last. **Open:** cite `cole1988` with a link once it is registered.
- **`arm/scaling.md`** (lab `fit-to-person`, at 0.96):
  - :92–:99 the worked example: 62.29, 69.86, 69.70 N·m, 0.891; 35.12, 39.39, 39.37 N·m, 0.632;
  - :103 the lab's rule (0.96, no co-contraction);
  - :111–:116 steps 1–4 and 6: 69.70 against 78.20 N·m (0.891); raising sideways 0.44–0.71, pulling down 0.96–1.11; M4 70.66 N·m (1.014 times M1's); F5 2.33; M2 1.188 → 0.974, the mean 1.006 → 0.890;
  - :124–:143 the men's and women's tables (every ratio about 4 % lower);
  - :131 "What the table shows": too weak for all five in raising sideways, straightening the elbow and bending the wrist back. Pulling down, bending the wrist towards the palm and bending the elbow are mixed (M3 and M4; M1–M3; M1, M3 and M4 stronger than the model). Before, pulling down was the same-direction column and straightening the mixed one;
  - :181 the summary bullet.
- **`muscle/whole-arm-1d.md`** (lab `elbow-strength`, at 0.96):
  - :195 the laboratories' rule;
  - :221–:223 steps 1–3: 74.80 N·m bending (+1.15 SD), 47.20 N·m straightening (−0.30 SD); 58.69 N·m at the model's own size (0.785); 71.63 N·m at 1.6 m;
  - :229 the strength table's second column stays fully active, now said not to be what the lab shows. Step 4's shares (38 / 24 / 18 %; 38 / 19 %) are unchanged.
- **`arm/bone-bending.md`** (lab `bone-bending`; the frame in the hand error; the humerus's CT ends):
  - :33 the soft and stiff humerus walls 2.46 and 5.07 mm, Tingart's ±1 SD the cross-check;
  - :54 the forearm's turn 1.41° (was 1.31°);
  - :55 soft 1092 / 1077 µε, 14.6 mm; stiff 530 / 609 µε, 5.5 mm;
  - :66 the tissue curl's hand at most 4.1 mm (2.8–6.4 across the range), the line curl's 5.1 mm;
  - :85 the frame bullet: the hand's twist now comes from the frame held at the joint, 1.6 times the tubes' per N·m.
- **Elsewhere:** no other chapter quotes the tissue curl's bone budget (searched). The run summary's central hand error on the committed recording is 4.12 mm (was 4.01).
- **Glossary:** none new. "Slip reflex" (`appendix/glossary/arm.md`:167) could add "over 150 ms".

**Done in the book pass, 2026-11-28** (lead's part): `arm/grasp.md` re-read from the grasp lab and `grasp.rs` before the final merge, then taken at the merge from R26a's re-measurement on the base (grip 412 N, 328 N at 40° of flexion, 3.9 N per newton held, the curl 34–132 N; the grasp lab's and grip tests pass as quoted); `cole1988` linked (bone round 4). `arm/bone-bending.md`: below. Glossary "slip reflex" left as it is. The muscle-chapter items: helper (below).

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): `muscle/anatomy.md` already as the lab gives it (tests pass). `arm/scaling.md`: worked example 69.07 / 77.46 / 77.31 N·m, 0.989; 35.56 / 39.88 / 39.86 N·m, 0.640; steps: raising sideways 0.54–0.87, pulling down 1.11–1.29; M4 78.49 against 77.31 N·m (1.015); F5 2.59; M2 1.318 → 1.081, mean 1.118 → 0.989; both tables re-read (four columns now err one way for all five men); Holzbaur driven as the men 0.88 / 0.72. `whole-arm-1d.md` elbow-strength steps with them.

## From shoulder round 4 (serratus from Klein Breteler's cadaver, subscapularis on its measured footprint; `reports/shoulder-round4.md`)

- **`book/src/muscle/whole-arm-1d.md`, "Leverage at the shoulder"** (line 276):
  - With the girdle fixed, still two of 34 have the opposite sign (the middle and lower subscapularis at the start of flexion), and ten are more than 20 mm off.
  - Subscapularis's parts at the start of flexion are now **2, −7 and −14 mm** (were 5, −2 and −12).
  - New sentence: the parts insert across a measured footprint (`vanbeesel2025`, scaled to `gabardo2024`). Raising the arm sideways near 90°, they now pull it down with 8, 11 and 17 mm, against Ackland's 10, 13 and 17.
- **Same chapter, "Strength at the shoulder"** (line 282): with the girdle fixed, abduction **0.52** and adduction **1.20** (were 0.53 and 1.03).
  - The sentence that adduction agrees no longer holds. The subscapularis now adducts with its measured leverage at 60°, and the test fails as a model disagreement.
  - The summary at line 350 quotes 0.53: now 0.52.
- **Same chapter, "All seven joints at once"** (lines 322–326), the grasp:
  - Rigid tendons: stray **0.37°**, fibres **9.67 J**, gained **8.81 J**. The hardest-working muscles are the front deltoid **0.60**, the middle deltoid **0.50** and the upper infraspinatus **0.48**.
  - Stretching tendons: **0.32°**, **10.23 J**, 9.36 J, tendons 0.41 J.
  - Welded hand: 0.34°, 9.74 J and 8.87 J; stretching 0.37°, 10.34 J, 9.47 J, tendons 0.45 J.
- **`book/src/arm/shoulder-girdle.md`:**
  - **Line 47** (the blade's own muscles): serratus anterior's fibres are now Klein Breteler's measured lengths (`kleinbreteler1996`), and its lower part arises where her cadaver's does.
  - **Line 73** (strength):
    - fixed girdle 0.52 and 1.20 (were 0.53 and 1.03);
    - moving girdle **0.59 and 1.23** (were 0.94 and 1.14);
    - Hughes mean **1.12** (was 1.26), from 0.61 (internal rotation at 90°) to 1.76 (external rotation at 15°). Abduction against Hughes is now 0.95, 0.97 and 1.22 at 30, 60 and 90° (the 1.91 is gone).
    - New sentence: the moving girdle's abduction against Holzbaur fell because the lower serratus's 778 N came from a fibre bounded by a short atlas path. At its measured cross-section it gives 296 N.
  - **Lines 79–87** ("Built, but not the default"):
    - "its tests pass" no longer holds: both Holzbaur tests fail.
    - "Four moment arms have the wrong sign" becomes **three**: the lower infraspinatus raising sideways, and the middle and lower subscapularis at the start of raising forward. With the girdle fixed, two.
    - Delete the bullet on the stretched lower serratus. Replace it with: it now runs 0.50–0.98 of optimal, 0.96 at the side as measured, and the whole-arm task's passive fibres give up 3.13 J (was 10.7). The upper and middle parts sit at 0.73 and 0.95 at the side against 0.89 and 1.09 measured, because their atlas paths are short.
    - Delete the bullet on the middle subscapularis's 0.37 (now 0.58–1.33).
    - Add: the strength against Holzbaur's men (0.59 / 1.23).
  - **Line 98** (summary, the rhythm): the 0.20 of posterior tilt is **interim**, kept by the owner until the rest posture and the rhythm are fitted together.
  - **Line 100** (summary): "averages 1.26" becomes **1.12**; "four cuff moment arms with the wrong sign, a stretched serratus" becomes "three cuff moment arms with the wrong sign, strength against Holzbaur's men".
  - The lab `shoulder-girdle` should be re-checked. The girdle's angles are unchanged, but readouts of muscle forces may move.
- **`book/src/arm/anatomy.md`**, the subscapularis rows (79–81): the forces are unchanged (same volumes). Where the text says the parts' insertion bands are cut from the atlas tendon's end, subscapularis's now come from a measured footprint.
  - **Step 4** (line 195) quotes subscapularis's raise-sideways leverage at the side as 10.65, 7.719 and 2.339 mm. The superior part now reads **3.109 mm**; re-read the middle and inferior parts from the lab. `joint_levers_steps_read_as_the_chapter_says` fails until the step is re-quoted. Whether subscapularis is still "on the positive side" at the side should be checked; the sentence may need rewording.
- **`book/src/arm/scaling.md`**, the Holzbaur table (lines 122–129) and step 2 (line 112):
  - every man's "Shoulder: raising sideways" and "pulling down" columns moved, because the subscapularis adducts more. After the merge with the labs at 0.96 activation, M1 raising sideways is **0.45** in the lab against the chapter's 0.44.
  - Step 2's range (0.44 to 0.71 in the chapter after the merged lab fixes) is now **0.43 to 0.70**.
  - `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold` and `fit_to_person_steps_read_as_the_chapter_says` fail until the table and step 2 are re-read from the lab.
- **Glossary:** **footprint** (the area on a bone where a tendon attaches) and **registration** (the move, turn and scale that lays one bone's surface on another's), if not there.
- **Sources appendix:** `kleinbreteler1996` and `veeger2024-4tu` where serratus is cited; never `kleinbreteler1999` (owner).

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base), together with shoulder rounds 5–7: fixed girdle 2 of 34 wrong signs, 10 over 20 mm; subscapularis 2 / −7 / −14 mm at the start of flexion, 8 / 11 / 17 mm sideways near 90° (Ackland 10 / 13 / 17); measured footprints (`vanbeesel2025`, `momma2018`, `mochizuki2008`); serratus from `kleinbreteler1996` via `veeger2024-4tu` (0.96 / 1.09 / 0.74 of optimal at the side; passive release 3.69 J); the 0.20 tilt marked interim; `joint-levers` step 4 3.109 / −2.978 / −8.580 mm. Strength as under round 7.

## From joint round 10 (the forearm's paths from measured anatomy; `reports/joint-round10.md`)

- **`joints/real-elbow.md`** ("Who carries the load", the item from joint round 9):
  - Name T4k (Kahmann's potted rig) as the acceptance test.
  - The default reads 44.6 % at 1,000 N in 60° pronation. With the forearm's measured paths (options) it reads 50.2 %.
  - The hand-loaded rig reads 73.4 % with the paths (Smithson 57.8 ± 13.0), not 71.5 %.
- **The forearm-as-load-path paragraph** (joint round 9's item; only once the paths are the default). Replace its numbers:
  - membrane 7.8 % (not 10.5), TFCC 7.6 % (not 6.4), proximal radius 77.6 % (not 76.2) at neutral alignment, 90°, 134 N;
  - Shepard's gap closes at 95 N (not 109; 89 measured).
- **Add to that paragraph:**
  - The wrist's split depends on how the wrist is loaded. Through the hand with the radial head seated, about 6 % crosses to the ulna (`pfaeffle2005`, `markolf1998`). Through the wrist's tendons, 15–18 % does (`palmer1984`, `ekenstam1984`).
  - The radius rides about 0.02 mm per degree towards the elbow as the forearm pronates (`fu2009`, `shiode2024`).
  - The central band runs about 21° to the forearm's axis (`skahen1997`). The atlas's bones stand too close for that angle, so the model's rods stand for the measured width.
- **Glossary** (check `glossary/joints.md` first):
  - **ulnar variance**: how far the ulna's end reaches past the radius's at the wrist; it rises as the forearm pronates.
  - **annular ligament**: the ring on the ulna that holds the radial head.
- **No chapter number changes with the defaults:** the paths stay options.

**Done in the book pass, 2026-11-28**: superseded by joint rounds 12–16 and applied as joint round 17's values (Kahmann 63.4 %, Smithson 69.3 %, Markolf neutral 73.1 % with membrane 13.0 % and TFCC 7.6 %). **Not done:** the wrist split through the tendons (`palmer1984` is registered as not read, `ekenstam1984` unregistered), the radius riding 0.02 mm per degree (`fu2009` unregistered) and the 21° band angle (left to the forearm chapter of the writing lane). Glossary: ulnar variance and annular ligament not added (the chapter calls the ligament the ring and does not use the variance by name).

## From shoulder round 5 (the middle serratus on its measured origin, infraspinatus on its measured footprint; `reports/shoulder-round5.md`)

These apply on top of the items "From shoulder round 4", which the book has not taken yet.

- **`book/src/muscle/whole-arm-1d.md`, "Leverage at the shoulder"** (line 276):
  - The upper part of infraspinatus raises the arm sideways at 28° with **9.4 mm** (was 8.6), against 13.4 measured.
  - New sentence: both parts of infraspinatus insert across a footprint of the measured mean size (24.6 × 12.8 mm over 144 shoulders), placed on the greater tuberosity lateral of the capsule's band (`momma2018`). The upper part ends on its front, the highest impression (`mochizuki2008`).
  - Line 278, "The parts of the cuff all end on the tendon's narrow end": no longer true for either cuff muscle. Both now end on measured footprints.
- **Same chapter, "Strength at the shoulder"** (line 282): fixed-girdle abduction **0.51** (round 4: 0.52) and adduction 1.20.
  - New sentence: at 60° the model raises the arm as hard as Hughes's young men (0.99) and half as hard as Holzbaur's men, who are 1.6 times as strong as Hughes's in that test.
  - New sentence: the long head of triceps, driven as a prime mover with the elbow braced straight, gives 16 of the model's 89 N·m of adduction.
- **Same chapter, "All seven joints at once"** (lines 322–326):
  - Grasp, rigid tendons: stray **0.38°**, fibres **9.46 J**, gained **8.59 J**. Activations: front deltoid **0.61**, middle deltoid **0.49**, upper infraspinatus **0.47**.
  - Grasp, stretching tendons: stray **0.30°**, end **0.04°**, fibres **10.04 J**, gained **9.17 J**, tendons 0.41 J. "0.55 J more work than with rigid tendons" becomes **0.58 J**.
  - Welded, rigid: 0.31°, 9.52 J, 8.65 J. Welded, stretching: 0.38°, 10.15 J, 9.28 J, tendons 0.45 J.
- **`book/src/arm/shoulder-girdle.md`:**
  - **Line 47** (the blade's own muscles): the middle part of serratus anterior also arises where Klein Breteler's cadaver's does, and works at her measured 1.09 of optimal length at the side. The upper part's origin is hers too. Its measured 0.89 cannot be held on a line, because her own straight span is shorter than her fibres.
  - **Lines 79–87** ("Built, but not the default"):
    - the round-4 replacement bullet on the serratus: "the upper and middle parts sit at 0.73 and 0.95" becomes "the middle part at 1.09 as measured; the upper at **0.70** against 0.89";
    - strength against Holzbaur's men: **0.60 / 1.21** (round 4: 0.59 / 1.23);
    - the whole-arm task's passive fibres give up **3.29 J** (round 4: 3.13).
  - **Line 100** (summary): Hughes mean 1.12, unchanged.
  - **New paragraph (optional):** why a kinematic rhythm credits the shoulder blade's own muscles with arm torque in a held-arm test. Under the rhythm they add 21 N·m of abduction through the gearing, while a dynamometer measures the moment about the glenohumeral joint.
- **`book/src/arm/anatomy.md`**, the infraspinatus rows: the forces are unchanged (same volumes). The text that the parts' insertion bands are cut from the atlas tendon's end now holds for neither cuff muscle.
- **`book/src/arm/scaling.md`**, the Holzbaur table and step 2: re-read the "Shoulder" columns from the lab. Step 2's range is now **0.42 to 0.69** (round 4: 0.43 to 0.70; the chapter 0.44 to 0.71), and M1 raising sideways is 0.45 in the lab against the chapter's 0.43.
- **Glossary:** **capsule band** (the strip of bone between the cartilage and a cuff tendon's footprint, where the joint capsule attaches), if wanted.

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): with round 4 above; upper infraspinatus 9.4 mm at 28° (13.4 measured).

## From carpus round 3 (forearm attachments and wrist paths from research, the pulley check in series; `reports/carpus-round3.md`)

Every elbow-flexor number that involves brachioradialis or pronator teres moves, and so do the wrist numbers that involve APL or ECU. Section 6 of the report lists the quoted tests that were re-measured.

- **`book/src/muscle/retinacula.md`** ("like a pulley", the held cord never beyond its radius): qualify this for the series wrist.
  - About its own axis the cord is a pulley of radius r.
  - The row's turn carries the cylinder sideways, so the moment arm is r + a·e·cos β, with a = 0.61 and e = 2.08 mm, and never more than r + 1.27 mm.
  - ECRB: 10.41 mm straight, 10.96 at most; radius 10.91.
  - Beside the row the old statement holds exactly.
- **`book/src/arm/anatomy.md` and `muscle/whole-arm-1d.md`, the elbow moment-arm table:**
  - brachioradialis now peaks at 76.7 mm at 107° (was 52.0; measured 70–90 mm);
  - pronator teres now peaks at 15.9 mm at 68° (was 10.5; measured 13–20 mm, at 94–113°).
  - The sentence that these two "attach closer to the axis than the measured arms" (issue I9) is retired. Say instead how the origins were placed: at Ds from `murray2002`'s law, BR on the far part of its ridge, PT onto the medial intermuscular septum.
  - BR near extension is now further above the old cadaver arms (about 26 mm at 25°, against 10.3).
- **Elbow strength (Frey-Law):** 32.0, 47.8, 65.9, 64.6 and 51.0 N·m at 15, 40, 65, 90 and 110° (z −1.81, −1.02, +0.23, +0.34, −0.38). Holzbaur's men: elbow flexion 0.88.
- **`whole-arm-1d.md`, Garland's wrist moment arms:**
  - all twelve are now within 2 SD (were ten);
  - ECU flexion −3.8 mm (was +2.1), held over the triquetrum by the extensor retinaculum;
  - APL +7.4 mm (was −2.8), held where MRI puts it;
  - ECU deviation 17.9 mm (was 25.2).
- **The wrist strength table:**
  - Delp: flexion 15.0 N·m at 40° of flexion (now within 1 SD), the flexion peak 18.5 at 25° of extension, extension 6.6, radial deviation 9.1, ulnar deviation 6.7 (−1.26 SD, now failing);
  - across studies: extension −1.64, flexion +1.30, radial deviation +0.85, ulnar deviation −0.21;
  - Holzbaur's men: wrist flexion 0.86.
  - Name APL as a flexor driven fully by the strength rule (a judgement).
- **Fibre lengths:** palmaris longus inserts where its tendon becomes the palmar aponeurosis. It now shortens to 0.378 (was 0.398); the test still fails.
- **Whole-arm runs and the real elbow's curl** (`atlas_shoulder.rs`, `real_elbow.rs` quotes):
  - rigid: 0.37°, 9.52 and 8.65 J (with shoulder round 4);
  - stretching: 0.30°, 10.06, 9.19 and 0.36 J;
  - the grasped real-elbow curl: fibre work 8.612 and 8.697 J, peak joint force 492 N at 31°.
- **Spec findings** "Wrist moment arms", "Fibre lengths" and "Anconeus" (`models/arm/spec.toml`): re-measure in the book pass. The anconeus finding is unchanged in substance.
- **Labs:** held-tendons' readouts are unchanged by this round (ECRB 10.8 and 17.5 mm). The joint-levers and elbow-set labs quote BR's and PT's levers, so check those numbers.
- **Labs that quote BR's and PT's levers** (tests failing until the book pass):
  - `joint-levers`: 9 of 9 elbow peaks are now in range;
  - `fit-to-person`: its "no stature puts brachioradialis and biceps both inside" claim no longer holds, because BR is inside at the atlas size;
  - `beside-the-bodies`: 46.2 N·m moves;
  - the real elbow's holding force at 110°: 261.9 N;
  - `weight-curl` at 8.5 kg: the move now fails at the start (owner first).
- **After the lead's follow-up:**
  - deactivation time 0.068 s (`muscle/activation.md`, "What a twitch measures", and every page quoting 75 ms);
  - weight-curl lab: the too-fast move falls 2.3 N·m short, and its other quotes are re-measured;
  - wrist strength with APL on the judged thumb rule: flexion across studies +0.81, radial deviation −1.51, Delp radial 7.2 N·m and ulnar 7.3 N·m, Holzbaur's flexion 0.79;
  - real-elbow curl: 2008 steps.

**Done in the book pass, 2026-11-28** (lead's part): the real elbow's curl and holding force re-measured on the merged base (above, joint round 16); the rest: helper (below).

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): elbow peaks BR 76.9 mm at 108°, PT 15.9 mm at 69°, 9 of 9 inside; the origins at `murray2002`'s Ds replace issue I9's text, the stature claim restated (both inside from 1.57 to 2.01 m); Garland 12 of 12 within 2 SD (ECU −4.3 / 18.1, APL +7.4, FCU 13.3, FCR deviation −6.3 mm); Frey-Law driven 32.2 / 48.1 / 66.3 / 64.8 / 51.1 N·m (−1.79 to −0.38 SD), fully active 39.6 / 59.7 / 84.0 / 86.9 / 73.6; fibres ECRL 0.35, PL 0.372; retinacula r + a·e·cos β, a 0.61, e 1.59 mm, at most r + 0.97 mm; twitch 68 ms (4.2 ms pulse, 12.6 N·m = 0.199 of 63.0; half-relaxation 65.9 ms; 64.8–68.3 ms); weight curl 0.386 m, 10.54 J, fibres 8.59 J, stretch −2.65 J, gained 7.89 J; 8.5 kg: brachialis at the ceiling 0.24 s, biceps never; in 0.5 s 1.7 N·m short. 75 ms elsewhere: only `limits.md` (lead, now 68 ms). `solving/trust.md`'s pre-carpus-round-3 moment-arm table and fibre travel (lead: all nine inside, BR 59 % against 55 %) and its strength paragraph (driven as the men).

## From joint round 11 (the radius's distal restraints, the forearm on CT; `reports/joint-round11.md`)

- **`joints/real-elbow.md`, the forearm-as-load-path paragraph** (only once the paths are the default):
  - Withdraw "the atlas's bones stand too close for that angle" (joint round 10's item above). On MULTIS CT, the three donors' interosseous gaps over the central band are 0.87–1.47 times the atlas's at the matching rotation. Like the atlas, they narrow to 4.5–11 mm over 50–64 % of the ulna.
  - Add: the central band holds the radius against riding up, not against being pulled down. It slackens when the radius moves towards the hand (`shepard2001jbjs`). What holds it then are the fibres that run the other way and the annular ligament's grip on the head. The other-way fibres are the oblique cord, the dorsal oblique accessory cord and the distal oblique bundle (`noda2009`, `carrillo2020`).
  - Add: in Solitro's valgus rig the radius and the ulna were potted together, so the radius could not slide. The model's copy now holds it the same way. With the paths on, the valgus slopes read 1.79 and 0.99 N·m/°, as they do without them.
- **Glossary** (check `glossary/joints.md` first):
  - **oblique cord**: a small band from the ulna's tubercle near the coronoid to the radius just below its tuberosity. It runs against the membrane's central band and is present in about half of arms.
  - **distal oblique bundle**: a band in the membrane's distal part, from the ulna's lower shaft to the radius near the wrist. It is present in about 4 arms in 10.
- **No chapter number changes with the defaults:** the paths and restraints stay options.

**Done in the book pass, 2026-11-28**: the restraints against being pulled towards the hand (oblique cord, the membrane's lower bundles; `noda2009`, `carrillo2020`) and Solitro's potted rig are in the new section of `real-elbow.md`; Solitro re-measured 1.81 and 1.00 N·m/° (joint round 17's base). The withdrawn "too close" sentence was never in the book. Glossary: oblique cord (the distal oblique bundle is described, not entered).

## From tissue round 17 (the brachialis held at its enthesis; `reports/tissue-round17.md`)

The tissue curl's bodies now bind the brachialis's tendon at its enthesis (the default). The recording is re-made on the merged base (`496428d4`). Re-measure every number from the run; these are this round's.

- **`book/src/solving/inertia.md`:106, `solving/line-and-tissue.md`:47, `arm/whole-arm-3d.md`:72 and :121, `arm/limits.md`:54** (the 2 kg tissue curl): MET, peak **110.2°**, **0.07°** from 110° at the end (was 1.06°, still turning back), at most **1.28°** from the path in the lead-in and **1.01°** once moving (was 1.13° and 1.71°); at the end the tissue gives **5.78 N·m** where the line muscles in the same state would give 18.41 N·m (about a third, no longer "less than a quarter"), and the controller's estimate of the model's error is **−12.84 N·m** (was −16.10); **8,043** Newton iterations (15.3 a solve); 0.40 / 0.40 mm; fibres **12.12 J**, on the skeleton **10.22 J** (tissue) and **0.93 J** (line muscles); the 22 line muscles −0.51 to +1.26 N·m at the elbow and +0.30 to +0.49 N·m pronating; a held wrist carries at most 0.63 N·m of flexion and 0.14 N·m of tilt. The sentences saying the measured sizes made the curl end further off than the atlas sizes (0.13°) no longer hold: it now ends closer.
- **Where a tendon's attachment to bone is described** (the tissue chapters on attachments and lattices): a tendon is held at its enthesis, the footprint itself; binding the whole cubes that hold a footprint bound the brachialis over the coronoid and the joint capsule, and at 90° moved its pull 10 mm toward the elbow's axis (16.7 against 26.3 mm; measured 26 ± 3 mm, `murray2002`). On 8, 6 and 5 mm cubes the enthesis gives the same lever.
- **A future chapter on the labelled volume:** the filler keeps a minimum round the neurovascular bundles (vessels and nerve trunks with a 0.5 mm sheath), within the measured filler share; the volume curl still does not complete (stopped at 79.8°).
- **Glossary** (check first): **enthesis** (where a tendon or ligament attaches to bone).

**Done in the book pass, 2026-11-28**: `tissue/attachment.md` gains "At the enthesis itself", re-measured with `measure_how_a_body_turns_the_elbow` (brachialis, 90°, fully active, dev profile): whole cubes 16.6 mm, enthesis 26.1 mm (453.6 N, 11.85 N·m), line 26.8 mm, `murray2002` 26 ± 3 mm (Table 3). The same-lever-on-three-cube-sizes sentence is not quoted (not re-run). The curl: under tissue round 18 below. The labelled-volume chapter: not written (no such chapter yet). Glossary: enthesis already in `glossary/interfaces.md`.

**Done in the book pass, 2026-11-28 (the tissue curl)**, re-measured by running `measure_the_tissue_elbow_curling_a_two_kilogram_weight` on the merge with `c263d35b` (R26a, joint round 17; R26b came after and was not re-run) (measure profile, `biomech/parallel`, 6 threads, 45 W power limit, machine load 15–37 from other lanes; 8,674 s; recording written to a scratch file, the committed recording left as it is): `solving/inertia.md`, `solving/line-and-tissue.md`, `arm/whole-arm-3d.md`, `arm/limits.md` and the new `tissue/muscle-3d.md`: MET, peak 110.1°, 0.09° off at the end (0.017 rad/s), stray 1.26° in the lead-in and 1.13° once moving; at the end the tissue 5.65 N·m and the lines beside it 1.31 N·m (6.96 against the 7.15 N·m hold), the stand-ins in the same state 21.93 N·m (about a quarter; the old "less than a quarter" and "ends further off than the atlas sizes" withdrawn), the controller's model-error estimate −16.39 N·m; 17,789 Newton iterations, 27.5 a solve, 345 solves; into bone 0.45 mm, between bodies 0.40 mm, deepest overlap 0.38 mm (brachioradialis in brachialis); fibres 12.74 J, on the skeleton 9.98 J (tissue) and 1.13 J (lines); brachialis at 0.58, 182 N against its stand-in's 428 N, biceps long 24 against 58 N; the 22 lines −0.48 to +1.41 N·m at the elbow and +0.32 to +0.51 N·m pronating; a held wrist at most 0.58 N·m of flexion and 0.25 N·m of tilt; FDS and FDP 101 N halfway; FCR up to 0.58, ECRB up to 0.41, FDS at most 0.11 N·m. The whole run's time is not quoted as a number ("hours"). **Not re-measured:** the controller's finger flexors at 20° (118.5 N, `line-and-tissue.md`:23, `whole-arm-3d.md`), which no test prints on the tissue controller.

## From joint round 12 (the ring counted once, the restrained forearm as the default, ulnar variance; `reports/joint-round12.md`)

- **`joints/real-elbow.md`, the forearm-as-load-path paragraph.** The paths are now the seated elbow's default. Apply joint round 11's items above, then:
  - Say that the forearm now carries a hand load through the radius, the membrane's central band and the wrist's ulnar path. The radius slides on the ulna. The oblique fibres and the annular ligament hold it against being pulled towards the hand.
  - Replace any figures for the rigid forearm with the default's:
    - Kahmann's potted rig: **50.4 %** through the radius (was 44.6 %);
    - Roth's valgus secant with the slides free: **1.38 N·m/°** (was 1.50);
    - Solitro's slopes: unchanged (1.79, 0.99).
  - Add, as a known disagreement: in a hand-loaded rig like Smithson's the model sends **73.8 %** through the radial head, against 57.8 ± 13.0 %. The membrane hands back too little because the head starts seated. A cadaver's head may start 1–2 mm low (68.8 % at 1 mm).
- **`joints/real-elbow.md` (or wherever the radial head's play is described), the ring.**
  - "The ring's stiffness is the whole joint's measured secant" becomes: the ring carries what the forearm's fibres do not.
  - Fitted to `biewener2019` with the fibres built, it is 16.8 N/mm forwards, 24.1 backwards and 52.6 sideways, against the whole joint's 25.8 / 25.8 / 57.1.
  - A teaching point, **counting a restraint once**: a structure measured as part of a whole must not be counted again when it is built on its own.
- **The wrist (where the TFCC or the wrist's load split is described).**
  - The atlas's ulna reaches about 5 mm further past the radius than in healthy wrists: +4.3 mm against −0.9 (healthy CT −1.6 ± 1.5 mm).
  - The model's split is prescribed, so no number changes.
  - A split computed from the atlas's bones would send several times the measured ulnar share (`palmer1984`: 18 % at neutral variance, about 42 % at +2.5 mm).
- **Glossary** (check `glossary/joints.md` first):
  - **ulnar variance**: how far the ulna's head reaches towards the hand compared with the radius's joint surface, positive when the ulna is longer. It is about 0 to −2 mm in healthy adults, and larger in pronation and in a grip.
  - **TFCC (triangular fibrocartilage complex)**: the disc and ligaments over the ulna's head. They carry part of the wrist's load to the ulna and hold the distal radio-ulnar joint. Its disc is thinner when the ulna is longer.

**Done in the book pass, 2026-11-28**: the restrained forearm as the seated elbow's default, the teaching point **counting a restraint once**, the ring fitted net of the fibres (now joint round 13's 25.6 / 24.0 / 55.6 N/mm, `RING_NET_PIVOT`) against Biewener's travels (1.50 / 0.70 / 1.60 mm, a calibration), and the hand-loaded rig as the model's known weakness, all in `real-elbow.md`. The ulnar variance is carried in `arm/carpus.md` through joint rounds 15–16's seat. Glossary: TFCC.

## From shoulder round 6 (strength pooled and like for like, the head-and-neck wrap, the deltoid's measured shares; `reports/shoulder-round6.md`)

These apply on top of the items "From shoulder round 5", which the book has not taken yet.

- **`book/src/muscle/whole-arm-1d.md`, "Strength at the shoulder"** (line 282):
  - Fixed girdle against Holzbaur's men: abduction **0.62**, adduction **1.04** (round 5: 0.51 and 1.20).
  - "The front part of the model's deltoid has 7.6 mm of leverage": unchanged, but add that the deltoid's three parts now have their measured shares of its cross-section (27 / 47 / 25 per cent, front / middle / rear; three cadavers), where the atlas gave the rear part almost half.
  - New sentence: in a shoulder test the two-joint muscles are driven at 0.3, a judgement (no measurement exists), and biceps at 0.80 in raising the arm forward (measured); the long head of triceps no longer counts as a prime mover of adduction.
  - New sentence: the two strength studies disagree 1.9 times in abduction; pooled by their men, the model holds 0.74 and 1.07 of them with the girdle moving, its leverage taken about the glenohumeral joint.
- **Same chapter, "Leverage at the shoulder"** (line 276): unchanged values (two wrong signs; the upper infraspinatus 9.4 mm at 28°, round 5's item). New sentence: subscapularis and the lower infraspinatus wrap a head joined to its neck, not the head's sphere alone, so their lines no longer pass under the head through the neck (deepest in the bone 8 mm, was 11.5).
- **Same chapter, "All seven joints at once"** (lines 322–326; values on the merged base): grasp rigid **0.36°, 8.87 J, 8.00 J**, activations upper infraspinatus **0.45**, middle deltoid **0.38**, front deltoid **0.49**; grasp stretching **0.33°, 0.01°, 9.35 J, 8.48 J, tendons 0.26 J** ("more work than with rigid tendons" becomes **0.48 J**); welded rigid 0.31°, 8.93 J, 8.07 J; welded stretching 0.36°, 9.46 J, 8.59 J, 0.31 J. The ranking of the hardest-working muscles changes: re-read it from the run (the front deltoid, 0.49, now leads the shoulder's muscles).
- **`book/src/arm/shoulder-girdle.md`:**
  - **Line 73** (Strength): fixed 0.62 / 1.04; moving, about the coordinate, 0.67 / 1.09; about the glenohumeral joint, 0.52 / 1.05 (new); Hughes mean **1.07** (the chapter says 1.26; round 5: 1.12).
  - **Line 79** ("Built, but not the default"): the strength sentence becomes the like-for-like one (0.52 / 1.05 Holzbaur, 0.85 / 1.08 Hughes, 0.74 / 1.07 pooled); the upper serratus is **0.74** against 0.89 (round 5: 0.70), its insertion now Klein Breteler's too; the moving whole-arm task's passive fibres give up **3.66 J** (round 5: 3.29).
  - **New paragraph (the one round 5 listed as optional):** why a held-arm test measures the moment about the glenohumeral joint, and that the model now compares that.
- **`book/src/arm/anatomy.md`**, the deltoid rows: forces 541 / 937 / 503 N (were 393 / 605 / 871); volumes 90.4 / 172.4 / 117.4 cm³.
- **`book/src/arm/scaling.md`**, the Holzbaur table and step 2: re-read the "Shoulder" columns from the lab (all moved: deltoid shares and the two-joint rule). Step 2's range is now **0.54 to 0.87** (round 5: 0.42 to 0.69).
- **The anatomy chapter's force table** read by `arm_part.rs` (`every_path_is_in_the_chapter_tables…`): the deltoid's forces 541 / 937 / 503 N.
- **Glossary:** **two-joint muscle**; **glenohumeral joint** if not there; **crease** (where the head's sphere meets the neck), if wanted.

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): deltoid 541 / 937 / 503 N at its measured shares 27 / 47 / 25 % (`ruggiero2016`); the two-joint rule (0.3 judged, biceps 0.80 measured, `aronis2025`, registered in this pass); the head-and-neck wrap; the glenohumeral paragraph; fixed girdle 0.62 / 1.04; moving 0.67 / 1.09 about the coordinate, 0.52 / 1.05 about the glenohumeral joint; Hughes mean 1.07 (0.61–1.51). Glossary: crease, glenohumeral joint, registration.

## From shoulder round 7 (strength over four studies, the head–neck–head wrap; `reports/shoulder-round7.md`)

These apply on top of the items "From shoulder round 6".

- **`book/src/muscle/whole-arm-1d.md`, "Strength at the shoulder":** the pooled sentence from round 6 changes.
  - Four studies of 30 men in all (Holzbaur, Hughes's young men, MacDonell & Keir, Saul), pooled by their men.
  - With the girdle moving, its leverage about the glenohumeral joint, the model holds **0.68** of their abduction and **1.12** of their adduction (round 6, two studies: 0.74 and 1.07).
  - Add that the abduction result lies 0.01 inside one pooled SD and rests on the deltoid's three-cadaver shares.
  - Fixed girdle, pooled: 0.80 / 1.10.
- **Same chapter, "Leverage at the shoulder":** round 6's new sentence (subscapularis and the lower infraspinatus wrap a head joined to its neck) gains a clause. Where both ends lie level with the head, the cord now runs round the neck at the crease between two arcs over the head, so no pose sends the lines through the neck. Deepest in the bone over the full ranges: 8.5 mm, at the lesser tubercle.
- **`book/src/arm/shoulder-girdle.md`, line 79 ("Built, but not the default"):** the strength sentence takes the four-study figures (0.68 / 1.12). New sentence: with the girdle moving, the upper infraspinatus has 7.6 mm of abduction leverage about the glenohumeral joint at 28°, but 2.7 mm about the arm's elevation, because the shoulder blade turns with the arm. Whether the measurement at that angle had a still blade is not yet read.
- **`book/src/arm/limits.md`, line 53:** the moving-blade strength clause may cite the pooled 0.68 / 1.12 beside the Holzbaur ratios.
- **Glossary:** **pooled SD** (the spread of several studies' subjects about their common mean), if wanted.

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): pooled over four studies (`macdonell2005`, `saul2015strength` registered in this pass and cited): fixed 0.80 / 1.10, moving about the glenohumeral joint 0.68 / 1.12, inside one pooled SD by 0.01; the deepest point in bone 8.5 mm. `limits.md` line 53 takes these (lead). **Not done:** the upper infraspinatus's 7.6 mm about the glenohumeral joint against 2.7 mm about the elevation (no test prints it). Glossary: pooled SD.

## From joint round 13 (which bone carries the ulnar variance, the radius pivoting on the distal radio-ulnar joint; `reports/joint-round13.md`)

These apply on top of the items "From joint round 12".

- **The wrist (where joint round 12's ulnar-variance sentence goes).**
  - Replace "about 5 mm further … +4.3 mm against −0.9" with: read as radiographs read it, along the radius's own shaft, the atlas's ulna reaches **2.7 mm** past the radius, against −0.6 to −0.9 mm in three healthy CT wrists.
  - Add: the atlas's bone lengths are ordinary (radius 237.5, ulna 255.1 mm, ratio 0.931 against 0.926–0.936 in East Asian men), and its radial head sits as measured at the elbow. What is unusual is the ulna's end: its dome reaches its styloid's level, where in living wrists the styloid stands 1.3–2.9 mm beyond it.
  - Add: the model shortens the ulna by **1.70 mm**, to **+1.1 mm**. The same wrists' lunate-to-ulna joint space allows no more, so the rest is a known disagreement.
  - A teaching point, **compare like with like**: a measurement must be read in the same frame in both. Read along the forearm's rotation axis, 13° from the radius's shaft, the atlas seemed 5 mm out, not 3.5.
- **`joints/real-elbow.md`, the radial head's play and the ring.**
  - "The radius slides on the ulna" becomes: the radius tilts on the distal radio-ulnar joint, so a point of the radius moves in proportion to its distance from the wrist.
  - Replace the net ring's figures (16.8 / 24.1 / 52.6 N/mm) with **25.6 / 24.0 / 55.6 N/mm**, close to the whole joint's 25.8 / 25.8 / 57.1. The forearm's fibres now carry **2.8 N** of Biewener's 40 N, not 14.9.
  - Kahmann's potted rig: **51.3 %** through the radius (was 50.4 %). Roth's secant with the slides free: **1.40 N·m/°** (was 1.38).
  - Smithson's hand-loaded rig: **72.2 %** (was 73.8 %), still a known disagreement.
- **Glossary** (check `glossary/joints.md` first): **distal radio-ulnar joint (DRUJ)**: the joint at the wrist where the radius's notch turns round the head of the ulna. The forearm's rotation axis passes through it, so the radius pivots there.
- **Chapter numbers the shortened ulna moves** (the labs' tests that fail on this round's `arm.json` and pass on the base's; re-measure and update with the chapters):
  - `muscle/retinacula.md` (`held_tendons_reproduces_the_worked_example`): ECRB's held moment arm, quoted 10.8 mm.
  - the grasp chapter (`grasp_reproduces_the_worked_example`): "FDS + FDP per newton held", quoted 4.56.
  - `interfaces/remeshing.md` (`the_laboratory_reproduces_the_chapter`): 2,350 triangles where 2,344 are quoted; re-measure the median edge, angles and volume with it.
  - `joints/real-elbow.md` (`flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives`): eleven muscles, not twelve, keep their moment arm within 2.0 mm of the hinged arm's at every angle; brachialis is 2.01 mm off at 20°.
  - The real elbow's curl (`real_elbow.rs`, re-pinned here): the hinged arm's fibre work 8.611 J and 884 steps, the real elbow's 1,988 steps, 61 N on the radius at the peak. The whole arm with stretching tendons (`atlas_shoulder.rs`, re-pinned): 9.34 and 8.47 J.

**Done in the book pass, 2026-11-28**: the radius tilting on the DRUJ and the ring's refit are in `real-elbow.md`; Kahmann, Roth and Smithson take joint round 17's values (re-measured). The variance sentences follow joint rounds 15–16 (`carpus.md`). Chapter numbers it listed: `held_tendons` (helper), grasp FDS+FDP per newton (the grasp lab's test passes as quoted), `interfaces/remeshing.md` (re-measured whole: 2,320 triangles, 4.07 / 9.04 mm, 51.8°, 1.6 %, 2.70 mm, −3.3 %, 0.148 mm; atlas 16,860 mm², 48.2 mm, 53.0 / 80.3 %; free 0.32 %, −59 / −100 / −14 %; 8 mm 650, −11.1 %, 5.4 mm; 3 mm 4,152, −1.9 %, 2.40 mm; `interfaces_remesh.rs` re-pinned), the real elbow's moment arms (now fourteen of eighteen within 2.0 mm, the triceps heads within 1.63 / 1.38 mm; `joints.rs` re-pinned and now prints each muscle), the curl (below). Glossary: DRUJ.

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): `muscle/retinacula.md` ECRB held 10.7 mm, cut 18.1 mm, radius 10.8 mm, 1.03 / 1.54; 10.8 mm at 60°; FCR 13.7 mm (`held_tendons…` re-pinned).

## From joint round 14 (the drawn ulna, the ulnar head's shape, the distal radio-ulnar joint's laxity; `reports/joint-round14.md`)

These apply on top of the items "From joint round 13".

- **The wrist (joint round 13's ulnar-variance sentences).**
  - Replace "its dome reaches its styloid's level, where in living wrists the styloid stands 1.3–2.9 mm beyond it" with: read in the radius's own frame, the atlas's ulnar head has the shape of the CT heads (its dome 2.1 mm below its styloid, against 0.9–2.4 mm). The excess is in where the ulna's end lies, not in its shape.
  - Keep "+1.1 mm" and the lunate-to-ulna limit. Add: what stops the full correction is the lunate's place against the ulnar head, 2–4 mm further from it than in the three wrists.
  - The teaching point "compare like with like" gains a second example: joint round 13's dome reading itself mixed the two frames.
- **Every picture of the ulna** (the skeleton, joints, arm and bone-bending chapters): the bone drawn is now the model's shortened ulna, not the atlas file. A caption that says the bones are "the atlas's surfaces" should say that the ulna is corrected from the atlas (`models/arm/bones/ulna.obj`).
- **`joints/real-elbow.md`, the radius's pivot.**
  - "The radius tilts on the distal radio-ulnar joint" gains: the joint is not a pin. The radius may shift a few millimetres on the ulna there: dorsally and palmarly at 4.4 N/mm in neutral and about 5.7 N/mm towards either end of rotation (cadaver measurements), and across the joint at 17.7 N/mm.
  - Smithson's hand-loaded rig: **70.8 %** (was 72.2 %), at the band's top and still a known disagreement; T6h **10 of 12** (was 8).
  - Markolf's rig with the forearm held in neutral: **75.8 %** (73–77, now inside; was 77.7 %).
  - Kahmann's potted rig: **51.4 %** (was 51.3 %). Biewener, Roth and Solitro are unchanged.
- **Glossary** (check `glossary/joints.md` first): **laxity**: how far a joint moves under a small load before its ligaments hold it, given as translation (mm) at a stated force or as stiffness (N/mm).
- **Chapter numbers this round moves** (the labs' tests that fail on this round and pass on the base; re-measure and update with the chapters):
  - the bone-bending chapter (`bone_bending_reproduces_the_worked_example`): the lab now bends the model's ulna. The forearm's largest shaft strain is 771.6 µε (quoted 767); the hand moves 8.55 mm, the forearm turns 1.42°. Re-measure the soft and stiff wall sets with it.

**Done in the book pass, 2026-11-28**: the DRUJ is not a pin (across 17.7 N/mm, `lamas2023`; the dorsal-palmar springs described without numbers, `orbay2021` being unregistered and its abstract silent on them); captions: no chapter says the bones drawn are the atlas's own surfaces (searched). The bone-bending numbers follow joint rounds 15–16 (below). Smithson's T6h 10 of 12, Markolf 73.1 %, Kahmann 63.4 % (joint round 17's values, re-measured). Laxity is already in `glossary/joints.md`.

## From nerves round 1 (the nerves as sliding lines; `reports/nerves-round1.md`)

No chapter quotes the nerves yet; these are for a new section (R18a section 10's "A cable that slides", "Toe regions and thresholds", "Who carries the load?").

- **A cable that slides.** A tension-only line through frictionless rings has one tension, so one strain, from end to end; the excursion at a ring depends on where the ring lies along the bed. The ends matter: lines ending on the cords and in the palm gave the median 2.37 mm of distal-forearm excursion and 3.51 % strain change from 90° to full extension; run from the C7 root to the index finger, 3.99 mm (living: 3.8 ± 1.2, `tomazin2026`) and 2.21 % (living: 1.0–1.1 % per joint, `dilley2003`, a failure).
- **Where the strain goes.** The model cannot concentrate strain over the joint: the ulnar nerve's strain from extension to 90° is 2.05 % everywhere, where the cadaver segment over the joint takes 9.3 ± 2.6 % (`mihata2025`). Tied at Struthers and at the FCU heads it would be about 20 %. The teaching point: sliding spreads the bed's change, tethering concentrates it (R18a 4.4).
- **Toe regions and thresholds.** The composite law: A = 1.583 kPa, B = 31.67, σ(0.18) = 0.47 MPa, then 15 MPa. In the committed curls and wrist motions no nerve passes a threshold; the largest is the ulnar nerve's +2.81 % beyond in situ (conduction is affected from about 6 %).
- **Who carries the load?** The nerves' largest moment in those motions is 0.0043 N·m, 0.19 % of the forearm and hand's 2.30 N·m gravity moment.
- **Glossary** (check `glossary/` first): **excursion** (a nerve's slide along its bed, mm); **in situ strain** (the strain a nerve carries in the body, from its slack length); **tension-only line** (a cable that pulls and goes slack instead of pushing).
**Done** (bone round 4, 2026-11-27): the bone-bending chapter re-measured with the model's ulna and the joined frame's strains; see "From bone round 4" below.

**Done in the book pass, 2026-11-28** (checked): no chapter quotes the nerves; the new section is the writing lane's.

## From bone round 4 (the joined frame's bending in the bone strains, three grip sources; `reports/bone-round4.md`)

**Done in this round** (measured on `300a4d70` with bone round 4; the lab test `bone_bending_reproduces_the_worked_example` re-quoted with the chapter):

- **`arm/bone-bending.md`**
  - :54 (lab, opening): forearm 767 → **772 µε** (771.7 with the frame, 771.6 as tubes), the forearm's turn 1.41° → **1.42°**, hand 8.5 → **8.6 mm** (8.553); humerus 694 µε and 0.86° unchanged.
  - :55 (lab, the range): soft forearm 1077 → **1083 µε**, stiff 609 → **613 µε**; humerus 1092 / 530 µε, hand 14.6 / 5.5 mm unchanged.
  - :57 (lab, the arm's own weight): hand 11.7 → **11.8 mm** (11.753).
  - :66 (the 2 kg curls; `the_recorded_tissue_curl`, `the_line_model_curl`): tissue curl humerus 558 → **576 µε**, forearm 866 → **856 µε** (ulna), "about a quarter" → "about three tenths", hand at most 4.1 → **4.0 mm**, range 2.8–6.4 → **2.7–6.2 mm**; line curl 640 / 809 → **662 / 784 µε**, hand 5.1 mm unchanged. These moved with joint round 14's ulna, not with the frame; a re-recorded curl (tissue round 18) would move them again.
  - :85 the frame bullet: opens on two tubes giving too little twist (the "upper bound" itself was already gone since the cleanup pass); the frame's ratios re-measured on the model's ulna: 1.5–2.2 times central (1.5–2.5 over the sets), rigid ends 0.70; the strains now come from the frame too; held at the radial head the radius carries the torque alone, the axial strains move by under 1 µε and the twisting shear moves from the ulna to the radius; the real hold (the pronators) not modelled.
  - Summary: 8.5 → **8.6 mm**.
- **`arm/grasp.md`** :89: `cole1988` linked (registered this round).

**Left:** none. If a chapter later quotes shear strain, the forearm's now sits in the radius (809 µε central in the tissue curl; the ulna 75 µε).

**Done in the book pass, 2026-11-28**, re-measured again after joint rounds 15–16 (the `bone-bending` lab; `bone_strain.rs` run): the lab 693 / 777 µε, 0.86° / 1.50°, hand 8.9 mm; soft 1091 / 1090 µε, 15.3 mm; stiff 529 / 617 µε, 5.7 mm; own weight 12.2 mm (`arm_catchup.rs` re-pinned); the tissue curl's recording 581 / 817 µε (ulna), hand at most 4.1 mm, 2.6–7.2 mm over the sets; the line curl 668 / 771 µε, 4.8 mm; the frame 1.5–2.2 times the tubes (1.4–2.5 over the sets), rigid ends 0.72, held at the joint 1.6; the summary 780 µε and 8.9 mm, "3 to 7 mm". The brief's "upper bound" correction: already applied (bone round 4); checked.

## From vessels round 2 (measured vessel sizes, the venae comitantes, the artery as a rod; `reports/vessels-round2.md`)

- **No chapter number moves:** no chapter describes the vessel geometry or the artery rod yet.
- **For R18b's proposed sections** ("Tubes under pressure", "Slack across a hinge", "Veins and collapse") when they are written:
  - pressure loads a tube as the effective axial force `N_wall − p A`; a brachial-sized tube at mean pressure, taut at an in-situ stretch of 1.2, goes slack at 1.037, so the elbow can take up 13.6 % of the span (not 16.7 %) before the artery folds (`biomech::vessel`, computed);
  - each deep artery has two venae comitantes, one each side, touching it: radial ones about 1.3–1.4 mm at the wrist (`leclerc2026`), brachial ones 2.5–3.5 mm (`shima1992`, `decastrosantos2019`);
  - the radial and ulnar arteries are 3.36 and 3.26 mm across (outer) 2 cm above the wrist (`zhang2025` plus walls); the deep brachial 2.86 mm and 57.6 mm long (`vandepol2016`; `przybycien2025`, abstract).
- **Glossary** (check first): **vena comitans** (plural venae comitantes): one of the paired deep veins that run beside a deep artery in one sheath.

**Done in the book pass, 2026-11-28** (checked): no chapter number moves; the vessel sections are the writing lane's new chapter, not this pass's.

## From tissue round 18 (the fascia's sleeve and septa as membranes; the triceps test at 5 mm; `reports/tissue-round18.md`)

The tissue curl now carries the brachial fascia as a membrane sleeve that the muscles slide in, joined to the humerus by the medial and lateral septa (the default). The recording is re-made on the merged base. Re-measure every number from the run; this round's are in the report, section 3.

- **`book/src/solving/inertia.md`:106, `solving/line-and-tissue.md`:47, `arm/whole-arm-3d.md`:72 and :121, `arm/limits.md`:54** (the 2 kg tissue curl): the met/off/stray figures, the tissue's and the line muscles' moments at the end, the model-error estimate, the iterations and the energy lines all move (on this round's base, with the sleeve and septa: 0.06° off, stray 1.31° in the lead-in and 1.14° once moving, tissue 5.71 against 20.43 N·m, model-error −14.86 N·m, 11,957 iterations; the recorded run, with every pair of the nine bodies kept apart, replaces them: MET, peak **110.2°**, **0.13°** off, stray **1.28°** in the lead-in and **1.05°** once moving, tissue **5.79** against **19.19 N·m**, model-error **−13.54 N·m**, **12,524** iterations (20.0 a solve), into bone 0.68 mm, between paired muscles 0.40 mm (all 36 pairs), fibres 12.47 J, on the skeleton 10.18 J (tissue) and 0.97 J (line muscles)). Where a chapter says which muscles are kept apart (neighbours within a cube), add: with the fascia, every pair of the arm's bodies.
- **Where the tissue chapters say the arm has no fascia** (or that the fascia is "bonded to each muscle" or "not built"): the deep fascia of the arm is a sheet 0.60 mm thick in front and 0.80 mm behind, on nodes of its own, that the muscles press on and slide in without friction; the septa tie it to the humerus's supracondylar ridges. It is built stretched round the arm to hold the resting compartment pressure (8 mmHg), and at the end of the curl it presses on the flexors with 23–42 mmHg on average. The muscles slide up to 6 cm under it over the curl.
- **`book/src/tissue/` chapter on sheets (membranes)**: a membrane can now be a body of its own (nodes, no bricks), not only a sheet embedded in a muscle's cubes; the new teaching point is that a sheet a body slides in must be able to lift off where the body falls away (a tied surface pulled the muscles outward where the sheet was laid inward of its own hull).
- **Interfaces chapter (`book/src/interfaces/`)**: a fourth law beside bonded, tied and saturating: frictionless contact that may lift off (`Touching`).
- **The tissue test chapter that quotes `a_muscle_held_at_both_ends…`**: it now runs on 5 mm cubes; the body pulls 0.873 / 0.944 of its line muscle (8 mm: 0.850 / 0.924, the lattice's error of about −0.03).
- **A future chapter on the labelled volume**: the vessels displace the muscles the atlas draws over them (12.3 cm³, within the measured filler share); the volume curl's moment is lost in the volume's brachialis body and the biceps–brachialis contact.
- **Glossary** (check first): **deep fascia**, **intermuscular septum**, **lacertus fibrosus (bicipital aponeurosis)**, **compartment pressure**, **prestretch**.

**Done in the book pass, 2026-11-28**: the frictionless touching law and its lesson (a sheet a body slides in must be able to lift off) in `interfaces/interface-laws.md`. The triceps test at 5 mm: no chapter quotes `a_muscle_held_at_both_ends…` (searched). See also the curl and fascia items under "Done in the book pass, 2026-11-28 (the tissue curl)" below.

**Done in the book pass, 2026-11-28 (the tissue curl)**, re-measured by running `measure_the_tissue_elbow_curling_a_two_kilogram_weight` on the merge with `c263d35b` (R26a, joint round 17; R26b came after and was not re-run) (measure profile, `biomech/parallel`, 6 threads, 45 W power limit, machine load 15–37 from other lanes; 8,674 s; recording written to a scratch file, the committed recording left as it is): the curl as under tissue round 17; with the fascia, every pair of the nine bodies is kept apart (`whole-arm-3d.md`'s default table, `muscle-3d.md`). The sleeve in `interfaces/membranes.md` ("The arm's sleeve"): 776 nodes, 587 cm² with its septa, 0.60 / 0.80 mm (`pirri2021`), built stretched 0.13–0.54 % for 8 mmHg (a composite), after the first balance 0.2–6.8 mmHg mean on the bodies, at the end 23–44 mmHg on biceps and brachialis (`vedsted2006`'s 30–42 mmHg, the order, not the same quantity), slides up to 7 cm (biceps short 69.6 mm); the touching law and its lesson (`interface-laws.md`); `fabrics.md` and `thin-bending.md` no longer say the sheets are not built. **Not done:** the labelled-volume chapter (none exists); glossary terms prestretch, compartment pressure and lacertus fibrosus not added (deep fascia, septum, enthesis are in `glossary/interfaces.md`; the bicipital aponeurosis is described in `membranes.md`). The triceps test (`a_muscle_held_at_both_ends…`) re-run on the merged base: 0.872 and 1.008 of its line on 5 mm cubes, above the test's 1.0 at 60°, so it **fails** now (a comparison with the line model, not with measurement; reported, not changed); `muscle-3d.md` quotes the new values.

## From the proofs round (bone beams, the head-and-neck wrap, the grip law, the activation rule, the forearm's rods; `reports/proofs-round-bone-wrap-grasp.md`)

The appendix (`appendix/proofs.md`) already carries the new statements. The chapters may point to them:

- **`arm/grasp.md`**: where the grip law is given, add that below the hand's greatest grip the law's squeeze is proved to leave the weaker contact a margin of at least the safety factor (1.67), and that the still squeeze `W √(g² + 1/4)` is proved to be the worst orientation's. Link "Holding a handle" in the appendix. Do not say the margin holds where the squeeze is at the ceiling (341 N) or between the plan's samples.
- **`muscle/whole-arm-1d.md`**: where the 58.7 N/cm² fit is described, the factor is the weighted least-squares one (proved). Keep the caveat that the fit scales each moment in proportion to the specific tension.
- **`arm/bone-bending.md`**: the two torsion settings bracket a round tube's stiffness, Bredt's the softer (proved for round tubes only); the forearm's frame is checked against two bars joined at their ends.
- **`muscle/moment-arms.md`** (wrapping): a cord round a cylinder on the joint's own axis has the radius for its moment arm when its ends are level, less when it climbs (`r` times the cosine of its climb).
- No chapter number moves this round.

**Done in the book pass, 2026-11-28** (lead's part): `arm/grasp.md` states the two proved properties of the grip law and links "Holding a handle", with the caveat that neither holds at the ceiling; `arm/bone-bending.md` states that the two torsion settings bracket a round tube (Bredt's the softer; round tubes only) and that the frame is checked against two bars joined by a rigid plate, linking "Bone as a hollow beam". `whole-arm-1d.md` and `moment-arms.md`: helper (below).

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): `whole-arm-1d.md` describes the 58.7 N/cm² fit as the weighted least-squares factor with the proportionality caveat (refit on today's model 1.016 × 58.7, SE 0.108, so 58.7 is kept; Holzbaur alone 1.131); `moment-arms.md` gains R cos γ for a climbing cord. Glossary: weighted least squares.

## From tissue round 19 (forearm stage F0: thin bodies, tendon lines, per-pair laws, the forearm share rule, ECRB staged; `reports/tissue-round19-forearm-f0.md`)

- **`book/src/arm/anatomy.md`, `arm/grasp.md`, `muscle/whole-arm-1d.md`**: the helper updated the 21 forearm peak forces and FCU's prose to the share rule (FCU 32.56 cm³, factor 0.7021; FPL 160.2 N, PL 80.5 N, FCR 284.6 N, ECRB 188.6 N). **Still to re-measure** (stale before this round, not edited): the wrist-strength table in `muscle/whole-arm-1d.md`, `arm/limits.md` item 1, `muscle/retinacula.md` line 70, the Frey-Law calibration band in `whole-arm-1d.md`, `fit_to_person`'s 62.29.
- **Any chapter quoting ECRL's body volume** (25.3 cm³): now 32.91 cm³ (share rule).
- **Tissue chapter, a section "Thinner than a cube"**: R22b's proposed section; the measured case: a 3 mm strip against beam theory, one cube across or fewer errs by −28 to +152 %, two across +4.8 %, converged +1.1 % (`biomech/tests/tissue_thin_bodies.rs`); and ECRB alone pulling 0.74 of its line muscle on 8 mm cubes, 0.955 on 3 mm, 0.993 on 2 mm. Lean candidate (R22b): the trilinear map is affine across one cube.
- **Tissue chapter, "Where a muscle becomes a line"** (R22b's proposal): the cut at the junction, the tendon line's energy `W(L)`, `L = |x_e − a| + L_d(q)`, and why action equals reaction exactly (net force 3e-11 N in the test).
- **Interfaces chapter**: each pair with its own law; R22b's 85-pair table (`models/arm/tissue-interfaces.toml`); bonded near a shared origin, sliding beyond.
- **Glossary** (check first): **musculotendinous junction**, **free tendon**, **local refinement**, **Richardson extrapolation**.
- **Chapter numbers moved, their tests failing (re-measure in the book pass):** the whole arm moving a held kilogram (`atlas_shoulder.rs`: energy gained 8.00 / 8.45 J, quoted 8.06 / 8.51), the real elbow's curl (`real_elbow.rs`: cartilage 26.5 mJ, quoted 28.0; ligaments 2.64, quoted 2.5), the grasp lab's FDP (quoted 38.7 N) and the grip chapter's 446 N (`arm_catchup.rs`).

**Done in the book pass, 2026-11-28** (lead's part): **Thinner than a cube** added to `accuracy/convergence.md`, re-measured with `tissue_thin_bodies.rs` (beam theory 1.43e-3 N/m; 2.52 / 1.22 / 0.72 / 1.75 / 1.048 / 1.034 / 1.021 from 8 to 0.5 mm cubes; order 1.21, extrapolated 1.011); ECRB's 0.74 / 0.955 / 0.993 not quoted (not re-run). **Not done:** "Where a muscle becomes a line" (the tendon line) and the per-pair interface table: both are staged (ECRB and `tissue-forearm.json` off by default), new sections left for the forearm-bodies chapter. Chapter numbers: the real elbow's cartilage 27.4 mJ and ligaments 2.5 mJ (re-measured on the final base), the grasp lab's FDP and the grip (tests pass as quoted). ECRL's body volume: quoted by no chapter. Glossary: none of the four terms used, none added.

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): the wrist table (Delp: back 6.3, thumb 9.3, little finger 7.3, palm 19.9 N·m), the Frey-Law calibration band 1.05–1.30 (best 1.08–1.13 at 1.67 SD; 1.23 at 1.79 SD), `fit_to_person` 69.07 N·m, `retinacula.md` line 70.

**Done by W4, 2026-11-28:** "Where a muscle becomes a line" and "The first forearm body: staged" in `solving/line-and-tissue.md`; "Cubes of a body's own" in `accuracy/convergence.md` (ECRB's 0.736–0.993 quoted from the report, dated, not re-run); "Each pair its own law" in `interfaces/interface-laws.md`; a pointer in `interfaces/tendon-volumes.md`. Glossary: musculotendinous junction, free tendon (`solving.md`); local refinement not used. See "From W4".

## From solver round P19 (the halved moves, the tangent prediction, the curl's reproducibility; `reports/p19-solver-cost.md`)

Measured on the default 2 kg tissue curl at `300a4d70` (before nerves round 1 merged); re-measure on the book's base before quoting.

- **`solving/saddles.md`:92** ("A third of them were in searches that had halved a move of the bones after a first search failed"): with today's defaults the halved moves are **42 %** of the iterations begun below 1 N and **53 % of all the curl's Newton iterations** (3,935 of 7,415), in a fifth of the solves (65 of 345). The first searches do not fail after many iterations: each fails **at its start**, because moving the bound nodes alone (by 2–4 mm in the fast part of the move) turns a brick beside them inside out; the halves and quarters then start nearly inverted (median 10¹¹ and 3.5 × 10⁵ N).
- **Where the search's starting shape is described** (`tissue/equilibrium.md`, `solving/coupling.md`): carrying the free nodes with the bound ones by the stiffness's tangent (a Newton step from the moved shape linearised about the last balance) makes the whole move start evaluable; on the curl it takes 0.65 of the iterations (an option, not the default). Under a twist the straight-line tangent motion changes a nearly incompressible brick's volume to second order, so the prediction helps less there.
- **`tissue/equilibrium.md`:133** ("A cleverer search, which fits a curve to the energy along the step"): the cubic fit was tried on the setup and 12 steps: it saved iterations in the steps and cost more in the turning (664 against 483); not adopted.
- **Where the curl's accuracy or reproducibility is stated** (`accuracy/convergence.md`, `arm/limits.md`): changing the Levenberg–Marquardt shift by one part in 10⁵ moves the default curl by up to 0.40° and 14.5 N in the overshoot and settling at 110°, and its iterations by a sixth (7,415 against 6,179); the end state differs by 0.013°. The I46 tolerance of 0.13° is tighter than this.

**Done in the book pass, 2026-11-28**: `solving/coupling.md` (the halving paragraph) says a first search fails at its very start, because moving the bound nodes alone inverts a brick, and describes the tangent start as an option and why it helps less under a twist; `tissue/equilibrium.md`:133 adds that the cubic fit was tried again with the tissue's mass and not adopted (no counts quoted). **Not done:** `saddles.md`:92's shares (42 % / 53 %, 3,935 of 7,415) and the reproducibility sentence (0.40°, 14.5 N, a sixth; 0.013°) need a traced curl and two perturbed curls on the book's base; they were not run, and `saddles.md`:92 keeps its sentence.

The curl above took 17,789 Newton iterations in 345 solves; the share of them in halved moves was not separated (no trace was taken).

## From joint round 15 (the carpus and the ulna re-seated together; `reports/joint-round15.md`)

These apply on top of the items "From joint round 14".

- **The wrist and the ulna (joint rounds 13 and 14's ulnar-variance sentences).**
  - "+1.1 mm" becomes **−0.77 mm**: the ulna is shortened 3.85 mm (was 1.70) and the variance is the three wrists' mean.
  - Replace the lunate-to-ulna limit ("what stops the full correction is the lunate's place…") with this: re-seated together with the ulna, the carpus keeps every one of its 17 joint spaces inside the three wrists' range (the lunate–ulna space 4.68 mm, against 2.04–4.71).
  - Add the cost. The lunate now sits nearer its scanned place on the ulnar head (1.9 mm off, was 3.7) and further from its place on the radius (4.3 mm, was 1.6). In the scans, the ulnar head sits 3.8 mm closer to the radius than the atlas's.
  - Teaching point: when two measurements of the same wrists disagree, solve them together rather than one after the other.
- **`arm/carpus.md`.**
  - "Re-seated, the hand moved 5.25 mm" becomes **4.1 mm** (3.1 radial, 1.4 toward the palm, 2.2 toward the fingers). The carpus is re-seated a second time with the shortened ulna.
  - The paragraph "Where the atlas put the carpus" keeps carpus round 1's numbers as the first seat.
- **The wrist's moment arms and strength** (`arm/wrist.md`, the wrist tables; check which numbers the chapter quotes):
  - Garland's twelve: all within 2 SD. ECU deviation 19.5 mm (−1.3 SD, was 18.4); FCR deviation −5.8 mm (+1.7 SD, was −6.5).
  - Peak strength: flexion 17.7 N·m (was 18.5), extension 7.0 (6.5), radial deviation 7.1 (7.4), ulnar deviation 8.4 (7.4).
  - Across every registered study of men: extension −1.37 SD (−1.64), flexion +0.63 (+0.81), ulnar deviation +0.69 (+0.16), radial deviation −1.81 (−1.49).
- **Pronator quadratus** (wherever its pronation moment arm is quoted): 5.2 / 5.4 / 4.0 mm at −30° / 0° / 30° (was 5.4 / 5.7 / 4.4), and 0.9 mm at 60°.
- **`joints/real-elbow.md`.**
  - Smithson's hand-loaded rig: 70.9 % (was 70.8 %), T6h **9 of 12** (was 10).
  - Markolf's neutral case: 75.1 % (was 75.8 %); free alignment 74.1 % (73.0).
  - Kahmann's potted rig 51.3 % (51.4). Biewener, Roth and Solitro are unchanged.
  - The curl: fibre work 8.603 and 8.691 J (8.611 and 8.697), 1970 steps (1988).
- **Glossary** (check `glossary/joints.md` first): **distal radio-ulnar joint space**, the gap between the ulnar head and the radius's sigmoid notch on CT. It is 0.1–0.3 mm bone to bone in the three scanned wrists and 2.4 mm in the atlas.
- **Chapter numbers this round moves** (the labs' tests that fail on this round and pass on the base; re-measure and update with the chapters):
  - the weight-curl chapter (`weight_curl_gives_the_numbers_its_chapter_quotes`): the too-fast 8.5 kg curl falls **2.2 N·m** short (quoted 2.3);
  - the grip chapter (`grip_strength_against_measurement_and_the_flexed_wrist`): strongest **377 N**, at 40° of wrist flexion **287 N** (quoted 379 and 285);
  - the anatomy chapter (`the_tendons_and_forces_the_anatomy_chapter_singles_out`): the medial head of triceps' tendon is **25.1 mm** (25.05; quoted 25.0);
  - the six-freedoms chapter (`six_freedoms_lab_reproduces_the_worked_example`): elbow centre to wrist centre is **254.8 mm** (quoted 254.3);
  - the bone-bending chapter (`bone_bending_reproduces_the_worked_example`, on top of bone round 4's numbers): the forearm's largest shaft strain is **780 µε** (780.4; quoted 772), the hand moves 8.62 mm (8.6) and the forearm turns 1.45° (1.42). Re-measure the soft and stiff wall sets with it.
- **No longer failing:** `grasp_reproduces_the_worked_example` (joint round 13's item) passes on this round's hand.

**Done in the book pass, 2026-11-28**: `arm/carpus.md` keeps carpus round 1's numbers as the first seat and adds the ulna and carpus seated together by one weighted fit (joint round 16's values, the model's constants: 3.91 mm shortening, the head 2.34 mm radially and 0.81 mm volarly to 0.02 mm of the radius, the hand 4.77 mm from the atlas, `carpus.rs`); the joint spaces re-measured with `write_seating.py --check` (matches): 15 of 17 inside, lunate–radius 0.61 and lunate–ulna 5.59 mm outside, so "every one of the seventeen" is withdrawn; summary bullet. Wrist moment arms and strength, PQ: helper (below). Real elbow: joint round 16's values. Six freedoms, weight curl, grip, anatomy tendon, bone bending: re-measured (below and helper).

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): PQ arms re-measured 5.0 / 5.3 / 4.1 mm, quoted by no chapter; Garland and wrist strength as under the forearm share round; the weight curl 1.7 N·m short; the medial triceps tendon as under joint round 16.

## From joint round 15, part 2 (one weighted fit of every measured relation; `reports/joint-round15.md` sections 7–9)

These replace the part-1 items above where they differ.

- **The wrist and the ulna.**
  - The ulna is shortened 3.86 mm **and its head is seated in the radius's notch**: the atlas's distal radio-ulnar joint stood 2.4 mm open, against 0.1–0.3 mm in the scanned wrists.
  - The carpus is re-seated with them by one fit of every measured relation, each weighed by its spread. Every relation lies within 1.5 SD but one: the ulnar head, still 1.4 mm towards the little-finger side.
  - The variance is −1.6 mm, against the wrists' −1.1, read the same way.
  - Teaching point: when measurements of the same anatomy disagree, fit them together, each weighted by how much people vary, rather than satisfying one at the others' expense.
- **`arm/carpus.md`:** the hand moved **5.0 mm** (4.98) from where the atlas draws it.
- **The forearm's axis** turns 0.7°, and the reference pronation is −78.4° (was −77.4°), wherever these are quoted.
- **`joints/real-elbow.md`:**
  - Smithson's rig 71.4 %, T6h 8 of 12;
  - Kahmann's 52.7 %;
  - Markolf's neutral 74.9 %;
  - Roth's released secant 0.67 N·m/° (just outside 0.38–0.66);
  - T5m 1.18 mm;
  - the curl's fibre work 8.637 and 8.723 J, 2018 steps.
- **Chapter numbers this change moves** (on top of part 1's): weight curl 2.1 N·m short; grip 377 and 284 N; grasp FDS 27.2 N; bone bending humerus 693 µε, forearm 777 µε, hand 8.56 mm; six freedoms 253.9 mm; ligament bundles slack 20.400 mm; joint balance cut at 30° 29.57°, intact at 90° 2.27°.
- **Glossary:** **AIC** (Akaike's information criterion): a fit's misfit plus twice its number of free unknowns, so that an extra correction is kept only if it lowers the misfit by more than it costs.

**Done in the book pass, 2026-11-28**: with part 1 above (`carpus.md`). The teaching point is given in one sentence; the variance (−1.6 / −1.70 mm) and the 1.5 SD relations are a fit's outputs (`joint_fit.py`, 80 min, not re-run), left to the CT-fit chapter of the writing lane. Forearm axis −78.4°: quoted nowhere. AIC: not used, not entered.

## From research round R25a (the soft-tissue design; `reports/r25a-soft-tissue-design.md`)

No model number changed. No chapter quotes the values R25a recomputed:
- R14e's 18 N squeeze-film force is 17.45 N;
- R14h's skin fibre tangents of 78 and 1,560 MPa are 76 and 1,532 MPa.

If a chapter on fillers, fat or skin is drafted (R25a section 7 item 8), take these values and the MULTIS composite from R25a section 2.1:
- fat 5.46 mm on the upper arm and 2.59 mm on the forearm (men aged 18–35, BMI 18.5–25);
- skin 1.41 and 1.30 mm (all men).

**Done in the book pass, 2026-11-28** (checked): no chapter quotes these values; no chapter on fillers, fat or skin was drafted in this pass.

## From research round R25b (the fat's stiffness from MULTIS indentation; `reports/r25b-fat-indentation.md`)

No model number changed and no chapter quotes R25b's values. R14e and R14h now print the corrected 17.45 N and 76 / 1,532 MPa (R25a's list above).

If a chapter on fat or skin is drafted, take from R25b:
- the arm's fat shear modulus fitted on all 95 MULTIS subjects with indentation data: 6.68 kPa (derived; plane strain, the fat sliding on the muscle, skin 0.13 MPa), against the abdominal ex vivo 0.59 kPa over the same 1 s ramp (`calvogallego2018`);
- why the published "fat modulus" of 37 kPa (`neumann2023`) is an apparent modulus: a thin, nearly incompressible layer under a wide probe has to flow sideways to thin;
- the reproduction of `neumann2023` Table 1 (within 1 %) as a worked example of reading open data like for like.
- **Glossary (proposed):** *compliance* (thinning per unit pressure); *apparent modulus* (pressure over strain in a test that is not a pure compression); *plane strain*.

**Done in the book pass, 2026-11-28** (checked): as R25a.

## From hand stage H2's build round (`reports/hand-h2-build.md`)

No chapter number moves: H2 is staged (`ArmDefinition::with_hand`) and the default hand is still H1. For the book pass when H2 is made the default, or now as a staged section:

- **`arm/anatomy.md` or a hand chapter — "A finger is a chain of hinges":**
  - The joints come from three CT hands. Each centre fits a sphere (MCP) or two condyles (PIP, DIP) to a fraction of a millimetre, and the PIP axes tilt 9° (index, middle).
  - The model's index links are 45.8, 24.8, 20.6 mm, the CT's scaled by the atlas's third metacarpal (×1.069).
- **"Two tendons, three joints":**
  - Kursa's press (FDP 2.4, FDS 1.5 N per N) is a fingertip press, not a grip.
  - H2 gives FDP 1.64 and FDS 2.13 with constant moment arms. FDP is set by the DIP's moment arm alone: the teaching point.
  - H1's 0.98 was one joint's arithmetic (r·F²).
- **"A saddle with skewed axes":** the thumb CMC's two axes are 54° apart and 10.7 mm apart in the model (Crisco 56 (19)°, 9.2 (2.5) mm). The saddle's curvature axes would give 86°, because each surface's principal directions are perpendicular.
- **"The relaxed hand":** with each joint's own moment (shi2020, dionysian2005), the fingers curl smoothly as the wrist extends: MCP 55 → 71°, PIP −9 → 58°, DIP −7 → 23° over 120° (su2005: 27 → 63, 19 → 70, 12 → 31°).
- **Labs (R22c):** "Press with one finger" can read H2's numbers above.
- **Glossary:** **held pulley** (a cylinder on a joint's axis the tendon cannot leave, so that its moment arm is the radius); **slip** (one finger's share of a muscle with tendons to several fingers).

**Done in the book pass, 2026-11-28** (checked): H1 is still the default (the grasp, grip and weight-curl quotes are H1's and their tests pass). **Not done:** the staged hand section (a new chapter section on the digits, H2, H2b–H2d); left for when H2 is made the default or for a chapter writer.

## From vessels round 3 (the brachial veins' calibre; the veins' tube law and channels; `reports/vessels-round3.md`)

- **No chapter number moves:** no chapter describes the veins yet; the coupling to the tissue is staged off.
- **For R18b's proposed section "Veins and collapse"** when it is written:
  - one brachial vena comitans is 2.82 ± 0.80 mm across 5 cm above the elbow (subject-weighted, n 69: 2.7 mm in 59 cadaver sides, `shima1992`; 3.5 mm in 10 patients, `decastrosantos2019`), not the atlas's 5.35 mm;
  - a living brachial vein's cross-section rises from 5.7 to 8.5 mm² as its pressure goes from 10 to 58 mmHg, steeply up to about 25 mmHg and then slowly (21 young adults, `oue2017`); at the resting supine pressure (11.3 mmHg, `shoemaker1999`) it is 2.73 mm across, the cadaver lumen;
  - hanging the arm adds about 23 mmHg above the elbow and distends a vein by about a third (law 36.6 %; basilic 27 %, cephalic 42 %, `cappelletti2022`);
  - a vein collapses as soon as the pressure outside exceeds the pressure inside: the probe pressure that shuts a forearm vein equals the venous pressure within 3.5 cmH₂O (`thalhammer2007`, abstract), which is why the deep veins are a compressible channel and not a solid;
  - a lesson in what a model's numbers mean: the tissue solver's mean stress beside the veins (hundreds to thousands of mmHg at rest) is not the pressure a vein feels (a few mmHg), so the veins are not yet read from it.
- **Lab idea (R18b's "raise-the-hand"):** the tube law and the blood column give each vein's calibre against the hand's height above or below the heart (`biomech::vessel::{tube_law, channel}`), instantly.
- **Glossary** (check first): **transmural pressure**: the pressure inside a vessel less the pressure outside it; **tube law**: a vessel's lumen area against its transmural pressure.

**Done in the book pass, 2026-11-28** (checked): as vessels round 2.

## From nerves round 2 (a bed that holds each nerve; `reports/nerves-round2.md`)

No chapter quotes the nerves yet. These items are for the new section that round 1 proposed (R18a section 10, "A cable that slides"):

- **Where the strain goes** replaces round 1's item of the same name. A bed that grips the nerve concentrates the strain at the joint whose bed lengthens:
  - In the cadaver bed (18.7 N/m, `kleinrensink1995`), the ulnar segment from Struthers to the tunnel strains +7.22 % from extension to 90°. Frictionless, it strains +2.05 %. `mihata2025` measured 9.3 ± 2.6 %.
  - The excursion falls away from the joint: 9.93 mm at the tunnel, 7.12 mm 3 cm above and 1.16 mm 14 cm above (`novak2012`: about 0, 7 ± 3 and 2 ± 2).
  - The teaching point: the bed's resistance against the nerve's tension sets how far the pull reaches.
- **Living and cadaver beds.** In the body, the median nerve carries only 0.15 N in situ. If its bed resisted more than about 0.4 N/m, it could not slide the 3.8 mm measured in living people. The living bed is therefore derived as 0.05 N/m. Cadaver profiles need at least 11 N/m. Two conditions are used, and each comparison uses its subjects' condition.
- **How strain is measured in living nerves.** Dilley's group measures it as the difference between two sites' excursions over their distance (`julius2004`). The model, measured the same way, gives +1.03 % for 40° of wrist extension (`dilley2003`: +1.1, SEM 0.2).
- **A trap in like-for-like.** `mihata2025`'s specimens ended at the scapula, so its 60° of shoulder abduction could not tension the nerve. In the model, the same abduction against the C8 root raises the ulnar tension from 0.11 to 3.07 N.
- **Who carries the load?** The largest moment in the committed motions is now 0.18 % of the gravity moment (round 1: 0.19 %). In the cadaver bed at 140° it is 0.99 %.
- **Lab candidate.** "Pin, wrap or slide" can now drive a `BedLine` directly, with a slider for *f* from 0 to 20 N/m.
- **Lean candidate.** A frictionless bed (*f* = 0) gives uniform strain, and the tree solve's elimination has no fill.
- **Glossary** (check `glossary/` first):
  - **paraneurium (mesoneurium):** the loose tissue round a nerve that lets it glide;
  - **bed resistance:** the force per metre needed to slide a nerve through its bed.

**Done in the book pass, 2026-11-28** (checked): no chapter quotes the nerves; their chapter is the writing lane's.

## From the line-model forearm share round (the forearm muscles at their measured shares; `reports/line-model-forearm-shares.md`)

These apply on top of the items "From joint round 15, part 2".

Already changed in the chapters this round:
- `arm/anatomy.md`: the 21 forearm path forces, and FCU's volume (32.6 cm³ by share, with the pooled 34.6 kept as context);
- `muscle/whole-arm-1d.md`: the account of the forearm step;
- `arm/grasp.md`: the worked example, strength, curl and FDP/FDS paragraph.

- **The rule, to teach in `muscle/whole-arm-1d.md`** (check the paragraph added after the shoulder step):
  - the forearm set's 18 rows take their measured shares of a total raised to the measured proportion of the elbow set: 0.5836 measured against the atlas's 0.5352, 390.8 cm³, ×1.0905;
  - shares are from mean volumes, because the smallest fractions are rounded by a quarter to a half of their value;
  - teaching point: a share rule needs a total, and the total can itself be measured.
- **Wrist strength** (`muscle/whole-arm-1d.md` table "Strength at the wrist", `arm/limits.md` item 1, `muscle/retinacula.md` "Strength"; all were already stale before this round):
  - Delp's peaks: bending back **6.3** N·m, toward the thumb **9.4**, toward the little finger **7.3**, toward the palm **20.1** (at 30° of extension).
  - Flexion at 40° of flexion is **16.5** N·m against 12.2 (3.7), +1.16 SD.
  - Against every study of men: extension −1.83, flexion +1.27, ulnar −0.68, radial −0.44 SD.
  - Holzbaur's five men: 0.86 of their flexion, 0.45 of their extension.
  - Radial deviation now agrees within 1 SD; flexion is further above.
- **`joints/real-elbow.md`, the curl** (already stale: it quotes carpus round 3's 516 N):
  - fibre work 8.575 and 8.669 J; 889 and 2121 steps; slides within 1.16 mm, tip and twist 2.4°; overlap 17.3 %;
  - peak 476 N at 31° (ulna 419, radius 67 N), 24.3 times the weight; 261 N holding, 13.3 times;
  - 7.960 J gained; 2.6 mJ in the ligaments, 26.5 in the cartilage.
- **The whole-arm task** (`atlas_shoulder`, wherever its stray is quoted): 0.42° (rigid tendons) and 0.30° (stretching); 8.87 and 9.32 J of fibre work.
- **The grip** (this replaces joint round 15's item "strongest 377 N, 287 N", which this round re-measured into `arm/grasp.md`): strongest **444 N** at 80° of extension, +0.32 SD; 337 N at 40° of flexion, 24 % weaker.
- **FDP and FDS** (`arm/grasp.md`, and the hand chapter when H2 is written up):
  - the model's volumes are at their measured proportion (FDP/FDS 1.234, `holzbaur2007vol`, n 10), and their forces at 1.19 (fibre lengths 7.9 and 7.5 cm);
  - least squared activation then gives FDP 2.12 times FDS in the lumped grasp;
  - Kursa's press with the digits (H2) is statically determinate, so it does not change.
- **Glossary** (check `glossary/muscle.md` first): **share rule**, a muscle's volume set to its measured fraction of a set of muscles, with the set's total kept or measured.
- **Chapter numbers left for the chapters:** none beyond the above. The labs' grasp and grip quotes pass on this round.

**Done in the book pass, 2026-11-28** (lead's part): the real elbow's curl (re-measured on the final base: 8.555 / 8.650 J, 887 / 2,039 steps, 473 N, 262 N); the grip and FDP:FDS in `arm/grasp.md` as R26a re-measured them (412 N; 2.3 times), checked against the grasp tests. The rest: helper (below).

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): the share rule taught in `whole-arm-1d.md` (bold, glossary "share rule"; a share rule needs a total, and the total can itself be measured); wrist strength across studies: extension −1.77, flexion +1.22, ulnar −0.66, radial −0.52 SD; Holzbaur 0.85 / 0.46; Delp flexion at 40° 16.5 N·m (+1.16 SD).

## From joint round 16 (the forearm's fitted parameters on the seated DRUJ, and the olecranon extended; `reports/joint-round16.md`)

- **`joints/real-elbow.md`** (and wherever joint round 15's elbow numbers are quoted):
  - Smithson's rig **69.5 %** (was 71.4 %, now inside 44.8–70.8), T6h **10 of 12** (was 8);
  - Kahmann's **59.9 %** (52.7);
  - Markolf's neutral case **73.8 %** (74.9), varus 20.1 % (23.7);
  - T5m **1.22 mm** (1.18) at 0 N, 0.79 mm at 10 N;
  - Roth's released secant still 0.67 N·m/° (just outside 0.38–0.66), Biewener 1.50 / 0.70 / 1.60 mm;
  - the curl: fibre work 8.644 and 8.730 J, 881 and 2004 steps, holding 264 N;
- **The radial head's play:** its centre now sits **1.12 mm** off the forearm's axis (was 1.0), straight lateral of it at **15° of supination** (was neutral). Both were fitted to every measured rig at once.
  - Teaching point: a fit can be flat. Here the old values lie within one unit of misfit, so the rigs fix the pose only to about ± 18°. Say so rather than quote the best value alone.
- **The olecranon** now stands **3.56 mm** further beyond the coronoid (27.5 mm, as in nine CT donors), fitted with the wrist's correction: ulna − radius becomes **17.25 mm**, the populations' mean.
  - The ulna is shortened **3.91 mm** (was 3.86) and its head seated 2.34 mm radially and 0.81 mm volarly (was 2.31 and 0.91); the hand sits 4.77 mm from the atlas (was 4.98).
  - Only the beak moves; the joint's notch is as before. Its tip now meets the humerus about 4° beyond straight.
  - Teaching point: a projection depends on the axis it is read along (the atlas styloid: 2.08, 0.44 and 0.00 mm along three axes 8–13° apart). R24a's styloid change rested on such an unlike pair and was withdrawn.
- **The distal radio-ulnar joint through rotation** (for the forearm-rotation section or a lab):
  - turned rigidly about the model's fixed axis, the radius passes up to 1.9 mm into the ulnar head near neutral, and it did so on the atlas's open joint too;
  - in living forearms the radius also slides on the head as it turns; the model has the slides, not the contact that drives them;
  - lab candidate: "Turn the forearm", the DRUJ space plotted against rotation for the atlas, shortened and seated ulna (`tools/research/jr16/out_druj_rotation*.txt`).
- **Chapter numbers this change moves:**
  - the anatomy chapter's medial triceps tendon: **23.7 mm** (quoted 25.0; its insertion now lies on the extended beak);
  - the whole arm moving a held kilogram: fibre work 8.93 J, front deltoid 0.39, stray 0.36°; with stretching tendons, tendons 0.23 J;
  - the hand moved 4.77 mm from the atlas (4.98);
  - six freedoms: elbow to wrist 253.8 mm;
  - joint balance: the cut joint at 30° opens 29.55° (29.57).
- **Glossary** (check `glossary/` first): **non-penetration floor**: the least bone-to-bone space a joint can show, set by the cartilage between the bones.

**Done in the book pass, 2026-11-28**, re-measured on the final merged base (with joint round 17 and R26a, below): `real-elbow.md` rigs as under joint round 17; the radial head's centre 1.12 mm off the axis with the teaching point **a fit can be flat** (±18°), its pose now joint round 17's 25° of supination; the olecranon extended 3.56 mm to about the 27.5 mm of nine CT donors (`carpus.md`, `multis-simtk`); the curl (`real_elbow.rs`, re-pinned): 8.555 / 8.650 J, 887 / 2,039 steps (joint round 16's 8.644 / 8.730 J and 881 / 2,004 no longer what the model gives), slides 1.17 mm, tip 2.3°, overlap 17.7 %, peak 473 N at 31° (421 / 64 N), holding 262 N, 24.1 and 13.3 times, 7.941 J, ligaments 2.5 and cartilage 27.4 mJ, handle 11.5 mJ; welded the peak is 445 N (`KENOMA_HAND=welded`); the lab's holding forces 323 N at 60°, 318 N at 25°, 261 N at 110°, 247–390 N over the range, 8.5 % at 140° (`joints.rs` re-pinned); six freedoms 253.8 mm (`joints.rs` re-pinned, with the lab's steps: 8.86 mm, −1.56 N·m, 27.0 mJ, 628 N, 97.5 mJ, 22 N, 14.7 N·m, 837 N); joint balance 29.55° at 30° cut (re-pinned with the whole laxity, varus, cut, gap and stiffness tables: 2.67 / 2.45 / 2.27 / 1.75°, gaps 1.37 / 2.21 / 2.81°, 1.76 / 2.27 / 2.75 / 3.17°, 0.88 and 2.2 N·m per degree); the ligament lab's slack 20.400 mm (6.24 %, 23.9 N). T5m and the DRUJ-through-rotation lab: not added. The projection teaching point: left to `joints/fitting-to-ct.md` (the writing lane). Glossary: non-penetration floor not added (no chapter uses it).

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base): the medial triceps tendon 23.7 mm (`arm_part.rs`); the held kilogram (`atlas_shoulder.rs`, run): rigid 0.41°, 8.87 J, gained 8.00 J, front deltoid and lower infraspinatus 0.50, upper infraspinatus 0.45; stretching 0.30°, 9.32 J, 8.45 J, tendons 0.23 J (the backlog's 8.93 J and 0.39 are not what the run gives). The `joint-levers` phone chart rescaled for BR's 77 mm peak (lead: `NARROW_PER_MM` 0.0072 → 0.0056, ruler every 30 mm; the label check re-pinned to "45.6 mm, 14.76 N·m").

## From hand round H2b (`reports/hand-h2b.md`)

No chapter number moves: H2 is still staged and the default hand is H1; the grasp, grip-strength and weight-curl quotes are H1's and unchanged. For the hand section when H2 is made the default, or now as a staged section, replacing the H2 build round's items where they differ:

- **"Two tendons, three joints"** (replaces the build round's numbers):
  - With Franko's angle-dependent moment arms, Kursa's press gives FDP 1.98 and FDS 1.57 N per N (measured 2.4 (0.7) and 1.5 (1.0)); FDP:FDS 1.26 against Kursa's 1.6.
  - Teaching point: FDP is set by the DIP's moment arm in the posture, 6.4 mm at 20° on Franko's curve, against the 7.7 mm mean.
- **"A finger's moment arms change with its angle":**
  - Franko's curves dip by 3–4 mm from straight to about 35° and rise beyond.
  - The model follows them within 2 SD at all 98 sampled angles.
  - Table 1's single number is the slope of a straight-line fit over the arc, and the model's slope matches it.
- **"The hood"** (new):
  - Of the long extensor's tension, 0.15 reaches the central slip and 0.24 the terminal tendon (Lee 2008, averaged over nine postures); the rest goes into the capsule and the sagittal bands.
  - The interossei and lumbricals reach the PIP and DIP only through the hood, which is why, without it, the fingertip's dorsal force was 1.0 N; with it, 5.0 N (measured 7.5 (1.5) N).
- **"A muscle that starts on a tendon"** (new): the lumbrical pulls its own origin, the FDP tendon, towards the finger. Net, in this model, it extends the MCP (−4.7 mm), because FDP's 11.5 mm knuckle arm outweighs its own 7.0 mm. Flag this as a model result to check.
- **"The relaxed hand"** (replaces the build round's numbers): MCP 39 → 73°, PIP 22 → 53°, DIP 13 → 22° from 60° of wrist flexion to 60° of extension (su2005, abstract: 27 → 63, 19 → 70, 12 → 31°).
- **"Holding a handle with every phalanx"**:
  - Wait until T-G1 passes. As built, the judged wrap lets mainly the fingertips touch, and the grip is 140 N against 402 N.
  - Do not quote it as the hand's strength.
- **Friction in a fist:** shortening, FDP's pull at the fingertip is 15.6 % less than frictionless after 0.17 of μθ of wrap (R22c's 15 %).
- **Labs:**
  - "Press with one finger" can use Franko's curves.
  - "Capstan in a fist" has its number: 15.6 % at μ 0.03.
- **Lean candidate:** a branched tendon whose shares are fixed has generalised force Σ sₖ rₖ T and length Σ sₖ Lₖ, so virtual work holds; a riding origin is a branch of share −1.
- **Glossary** (check `glossary/` first): **cam** (a pulley whose moment arm follows a measured curve of the joint angle); **central slip**, **lateral bands**, **terminal tendon**; **riding origin**.

**Done in the book pass, 2026-11-28** (checked): as the H2 build round.

## From hand round H2c (`reports/hand-h2c.md`)

No chapter number moves: H1 is still the default, and the grasp, grip-strength and weight-curl quotes are H1's. The items below are for the staged hand section and replace H2b's where they differ.

- **"Holding a handle with every phalanx"** (replaces H2b's "wait"):
  - The fingers are at a measured cylinder grip (Shimawaki 2019, CT, 10 men), interpolated to the 48 mm handle. MCP/PIP/DIP: index 46/62/38°, middle 53/62/42°, ring 48/64/34°, little 42/47/39°.
  - Placed where it fits them best, the handle lies 23° oblique to the knuckles, and every phalanx is within 2.4 mm of it.
  - Grip is 325 N with the wrist extended (measured 402 (131) N). It is 28 per cent weaker with the wrist flexed 40°.
  - Teaching point: the same posture holds 194 N if the contacts can push only along their normals. Friction at each phalanx is what lets the flexors' pull reach the handle.
- **"The thumb's zero"** (new):
  - The ISB's neutral is the metacarpal's frame aligned with the trapezium's. It lies 8.5° of flexion from the posture the atlas draws.
  - In Kalshoven's cadavers the passive CMC moment vanishes within 8° of it.
- **"Why a fingertip pushes sideways weakly in the model"** (a model limit to flag, not a fact to teach):
  - A sideways fingertip force has a 76 mm lever about the knuckle's floating deviation axis.
  - The index's interossei and tendons together can turn the knuckle sideways by 0.65 N m. So the model holds at most 9 N, where people hold 15–23 N.
- **"Pinch":** wait. The model's thumb cannot reach the index's pad; at best it stays 26 mm away.
- **Glossary** (check `glossary/` first):
  - **floating axis:** the ISB's middle axis, square to the first and the last;
  - **friction cone:** the directions in which a contact can push without slipping.

## From tissue round 20 (ECRB's cost, its tendon of origin, the triceps footprints after joint round 16; `reports/tissue-round20-ecrb.md`)

- **Wherever the book says the radial extensors (ECRB, ECU, ED) "assist extension" of the elbow, or that their elbow moment arm is unmeasured** (`arm/anatomy.md`, I29c): `ettema1998`'s three embalmed arms give ECRB a flexion moment arm in every arm at 60, 85 and 110° of flexion (0.7–13.9, 1.3–17.0, 3.4–19.7 mm; means 5.7, 9.9, 13.0 mm), and ECU one too (1.3–15.9 mm). The line model gives ECRB +6.4, +13.1, +17.7 mm.
- **Tissue chapter, attachments** (where binding an origin over its contact is described): a muscle that arises by a tendon from a small footprint cannot be bound over the atlas's contact without being clamped. ECRB's body, bound over 31 mm of the humerus behind and above the lateral epicondyle (where ECRL arises, `bernholt2020`), extended the elbow (−10.7 mm at 60°); held by a tendon of origin from Bernholt's measured footprint it flexes it, +4.2, +4.9, +4.7 mm at 60, 85, 110° half active, within Ettema's arms. A proposed figure: the force line along the belly behind the axis for the clamp, through the footprint for the tendon.
- **Tissue chapter, "Where a muscle becomes a line"** (round 19's item): the same tendon line now also serves at the origin, its path a millimetre stub on the bone.
- **Triceps footprints** (wherever `wegmann2022`'s 7.4 mm is quoted): measured from the olecranon's tip *as built* (joint round 16 extended it 3.56 mm). The long head's insertion is now bound over 459 mm² (7.7–18.3 mm from the tip), the lateral head's 217 mm², the medial head's 751 mm² (were 250, 161, 677 mm²). Round 17's "254 mm², within the measured 218 ± 41" is out of date.
- **The long triceps' body against its line** (`a_muscle_held_at_both_ends…`): 0.878 and 0.945 half active at 11.9 and 60° on 5 mm cubes.
- **Solving chapters, a thin body's cost** (`solving/saddles.md` or the cost section): with a staged ECRB on 3 mm cubes the 12 steps take 338 iterations against 218: the first search of 10 of 12 steps fails at its start (an inverted brick from the extrapolated start), each assembly costs 1.2–1.5 times as much, 2.08 factorisations an iteration against 1.68, and one nearly empty corner node of ECRB holds the largest residual in 117 of the 338 iterations. Counts; wall times at the 30 W power setting only.
- **Glossary** (check first): **tendon of origin**; **clamp** (a bound footprint that carries a couple).

**Done in the book pass, 2026-11-28** (checked): as the H2 build round.

**Added when tissue round 20 resumed (2026-11-28, evening; not yet in the book):**

- **Triceps footprints, again** (supersedes the 459 mm² item above): the long head is bound over `wegmann2022`'s superficial tendinous insertion, 14.7 to 26.7 mm from the tip as built (26.7 − 12.0, derived; `keener2010` 14.8 mm). On the atlas it binds 140 mm², 14.7–18.3 mm, because the atlas's long head ends 18–20 mm from the tip; on the labelled volume 221 mm² (Wegmann 218 ± 41 mm²). The body test reads 0.860 and 0.963.
- **The long head alone at 60°, half active** (a caution for any figure of the triceps body's lever): with the measured footprint the tendon lies on the olecranon over 7.7–14.7 mm and the body's lever is 16.5 mm (line 21.8 mm; `murray2002`'s peak 23 ± 3 mm, 18–28); bound from the capsule's end it was 21.1 mm.
- **Solving chapters, what made the curl dear:** a binding over 459 mm² next to the extended olecranon cost the first balance 4.5 times its iterations and 18 times its line-search trials, and the curl to 0.66 s 2.1 times round 19's. With the measured footprint the curl takes 12,340 iterations (round 19: 12,763); to 0.66 s 2,606 (2,106). A 10⁻⁵ change of one solver constant moves the 12 steps' count by 12–27 %.
- **Staged ECRB's curl to the end:** motion met (0.12° off, stray 1.21°), contact not (1.06 mm between kept pairs; ECRL in ECRB 1.83 mm); 16,000 iterations against the default's 12,340, the hold's last 0.3 s 3.3 times. Replaces round 19's "stopped at 1.235 s" figures once the book describes the staged body.

## From tissue round 21 (the bodies on M1's passive curve, ECRB against ECRL as built, the whole triceps against Murray; `reports/tissue-round21.md`)

- **"Only the line muscles" / "the tissue's fibres keep the published curve"** (`joints/passive-elbow.md` lines about 132 and 199; `arm/limits.md`, "Two passive curves"; the glossary's *strain at F0*): no longer so. The bodies' fibres take their line muscle's curve, `persad2021`'s (shape 9.86, strain 0.50 at F0), since it is stress against sarcomere length (the lead's decision). One curve, two scales of model.
- **The relaxed triceps' mismatch** (`accuracy/disagreements.md`, "A mismatch printed, not tested", 177.5 N against 8.8 N): in the re-recorded curl the relaxed lateral head's body pulls **53.2 N** at the end against its line's 8.8 N (long 11.1 against 5.7, medial 9.8 against 4.4). What is left is the body's spread of fibre stretch (relaxed at 110°, 35 % of its volume beyond l 1.2, its longest cube 1.80) on a curve that is extrapolated beyond l 1.34 (R43a), not two curves.
- **The recorded curl** (`solving/inertia.md`, "the recording made on 28 November 2026"; `tissue/muscle-3d.md` wherever T20 9.6's numbers are quoted): re-recorded on 29 November 2026 (tissue round 21, on the base with carpus round 7 and H2k): MET, 0.05° off 110°, stray 1.52° in the lead-in and 1.55° from the move's start; into bone 0.40 mm, kept pairs 1.00 mm and surfaces 1.00 mm (the long head of triceps in the lateral head at 0.75 s, just under the 1 mm limit; two earlier runs of this round 0.68 mm); 16,817 iterations, 1,223 searches, 38,712 factorisations, 39,646 line-search trials; model-error estimate −20.3 N·m at 1.70 s; end activations BL 0.377, BS 0.231, BA 0.608, BR 0.424, ECRL 0.192; brachialis 207.1 N; 5,293 s of steps at 45 W.
- **The long head's leverage** (`tissue/attachment.md`, "A cost to its leverage", 16.5 mm alone at 60°): that was one head on 5 mm cubes. Alone on the curl's 8 mm cubes it is 19.1 mm, and beside the other two heads 21.9 mm. **The like-for-like figure is the whole triceps** (`murray2002` measured the muscle as one, with one wire): the three bodies together give a peak of **23.5 mm at 30°**, against 23 ± 3 mm (18–28) at 44° (31–62°) in ten arms (five male, five female), falling to 12.3 mm at 120° (the line muscles: 20.7–20.8 mm at every angle). New test, passing.
- **Staged bodies and their neighbours** (tissue chapter, wherever the staged ECRB or the interface laws are described): the atlas drew ECRB 1.23 mm inside ECRL, and the sliding interface between them keeps its rest gap, so the overlap stayed 1.0–1.3 mm at rest and grew to 1.83 mm in round 20's curl. The builder now pushes a staged body out of the committed ones, which keep their shapes (0.00 mm left; at most 1.29 mm moved; volume kept). ECRB's elbow lever is unchanged (+4.2 / +4.9 / +4.7 mm at 60 / 85 / 110°; Ettema's three arms).
- **ECRB's curl** (replaces round 20's "contact not (1.06 mm; ECRL in ECRB 1.83 mm)"): on the pushed shape and the new curve, motion met (0.26° off, stray 2.05°), ECRL in ECRB 0.76 mm at worst, but the curl fails contact in the triceps (long head 1.92 mm in the lateral head at 0.85 s; medial head 1.13 mm into the humerus); 28,774 iterations against the default's 18,118 on the same base (×1.59). ECRB stays staged.
- **Glossary** (check first): **rest gap** (of an interface law: the gap it keeps).
- **Book pass W9 (done, 2 December 2026):** passive-elbow "Only the line muscles" rewritten (the bodies take Persad's curve since T21) and its leaves-out bullet; glossary *rest gap*. The other items were already current (limits, disagreements, inertia, attachment, all re-written by T22/T24).

## From hand round H2d (`reports/hand-h2d.md`)

No chapter number moves: H1 is still the default. For the staged hand section:

- **"Why a fingertip pushes sideways weakly in the model"** (replaces H2c's reading; a model limit to flag, not a fact to teach):
  - With the index straight, people abduct it with 43 (men) and 32 N (women) at the PIP (Sars 2018, 51 adults). The model manages 14 N, with its first dorsal interosseous at full strength.
  - So the sideways weakness is in the interossei's strength. It is not in the knuckle's axis, and not in the collateral ligaments.
  - The collaterals are lax under small loads: 18–40° of deviation under 0.075 N·m (Dy 2013). Their stiffness beyond that is not openly published.
- **"The thumb turns about its own axis"** (new):
  - The first metacarpal pronates as it flexes, about 16° over its flexion range (Crisco 2015, 44 adults). It also has 34° of external and 49° of internal passive rotation at 1 N·m (Kalshoven 2024).
  - The model's thumb now has that third freedom, and its zero is the ISB neutral in all three angles.
- **Glossary** (check `glossary/` first):
  - **conjunct rotation:** a turn about a bone's long axis that comes with a joint's other motions;
  - **laxity:** how far a joint moves under a small load before its ligaments tighten.

**Done in the book pass, 2026-11-28** (checked): as the H2 build round.

## From joint round 17 (the distal radio-ulnar joint's contact, the olecranon's stop, the forearm axis re-fitted; `reports/joint-round17.md`)

- **`joints/real-elbow.md`** (and wherever joint round 16's elbow numbers are quoted):
  - Smithson's rig **69.3 %** (69.5), T6h 10 of 12 (now failing at 0° of flexion in 45° of pronation and of supination);
  - Kahmann's **63.4 %** (59.9);
  - Markolf's varus / neutral / free cases **15.7 / 73.1 / 75.3 %** (20.1 / 73.8 / 72.9);
  - T5m **1.01 mm** at 0 N and **0.65 mm** at 10 N (1.22 / 0.79);
  - Roth's released secant 0.68 N·m/° (0.67; still just outside 0.38–0.66); Biewener 1.49 / 0.70 / 1.60 mm.
- **The radial head's play:** its centre lies straight lateral of the axis at **25° of supination** (was 15°), re-fitted on the new axis; the offset stays 1.12 mm.
- **The distal radio-ulnar joint** (for the forearm-rotation section; replaces joint round 16's item where they differ):
  - the joint now has its cartilage: the ulnar head's seat (radius 7.7 mm; measured 8.3) against the sigmoid notch (75 mm², as measured), 0.64 mm of cartilage on each side, the elbow's cartilage law;
  - the forearm's rotation axis now passes **0.65 mm dorsal and 0.5 mm radial** of the ulnar head's centre (was 1.9 mm dorsal), fitted so that the radius stays on the head through the arc; the head glides **2.5 mm** dorsally in its notch from supination to pronation (measured 2.2–3.9 mm);
  - teaching point: a joint space read from CT can be thinner than the cartilage in it (0.12–0.28 mm against 1.28 mm); the model seats the joint at the living relaxed gap, 1.3 mm, so the cartilage just touches at rest;
  - lab candidate: "Turn the forearm" with the contact: the bone space, the head's place on the notch and the contact force against rotation (`real_elbow_round17 druj_contact_through_rotation`).
- **The olecranon's stop:** the tip meets its fossa at **5.2° beyond straight** (healthy elbows extend passively 3.85 ± 4.85° beyond straight).
  - Teaching point: bone stops the joint only together with soft tissue. With relaxed muscles and no anterior capsule the stop lets the elbow open to 13° under 0.5 N·m, because the ulna pivots on the tip and the joint opens in front.
- **Glossary** (check `glossary/` first): **clearance** (of a joint): the gap left between two cartilage surfaces at rest; **bony end feel**: the hard stop an examiner feels when bone meets bone at the end of a joint's range.

**Done in the book pass, 2026-11-28**, re-measured (`real_elbow_round9`, `round3`, `round17` with `--include-ignored`): `real-elbow.md`'s rig table Kahmann 63.4 % (film 341 mm² against 395), Smithson 69.3 % (T6h 10 of 12), Markolf neutral 73.1 % (membrane 13.0 %, TFCC 7.6 %), varus 15.7 % with membrane 46.2 % and TFCC 20.6 % (Shepard 51.2 / 27.9 %), free 75.3 % against 88 %, Roth 1.37 and 0.68, Solitro 1.81 / 1.00, Biewener 1.49 / 0.70 / 1.60 mm; the rigid forearm's hand-loaded share 34.9 %; the head's pose 25° of supination; a paragraph on the DRUJ's cartilage (seat 7.7 mm, 0.64 mm each side; the CT space thinner than the cartilage; seated at `li2026druj`'s 1.3 mm; the head glides 2.52 mm against `matsuki2010`'s 3.9 ± 1.5) and the olecranon's stop (5.4° beyond straight by the test, not the report's 5.2°; `cdc-normal-rom` 3.85 ± 4.85°; 13° open under 0.5 N·m without the front capsule). T5m (1.01 / 0.65 mm) not quoted. The DRUJ lab candidate: not built. Glossary: clearance and bony end feel not added (not used).

## From vessels round 4 and nerves round 3 (the neurovascular volume; `reports/neurovascular-volume.md`)

- **No chapter number moves:** no chapter quotes the veins or the nerves yet; the default curl is unchanged.
- **For R18b's proposed section "Veins and collapse":**
  - the deep veins now lie in channels of their own in the labelled volume (5.9 cm³), so the muscles round them have walls;
  - a channel's wall is a free surface: it presses on its vein only once it closes below the vein's free lumen, and then with at most the venous pressure and a few mmHg (the tube law's holding pressure); at rest every wall leaves its vein room (1.2–3.1 times its free lumen);
  - in the model the brachial vein 5 cm above the elbow is 2.82 mm across at rest (cadavers 2.7 ± 0.75 mm, `shima1992`) and swells by 31 % in area when the arm hangs (superficial veins 27–42 %, `cappelletti2022`);
  - a lesson in reading a model: the stress recovered at a free wall should be nil and reads hundreds of mmHg on 8 mm cubes; that is the recovery's error at a surface that cuts its cubes, not a pressure;
  - with the flexors at 0.30 the walls close on only 3 of 39 brachial stations, by 10–17 %: the model's channels are open to filler, which does not press, so a contraction barely squeezes the veins; measured intramuscular pressures (30–42 mmHg, `vedsted2006`, abstract) are not reproduced.
- **For the nerve section ("A cable that slides"):**
  - on a recorded tissue run the nerve's bed moves with the muscles round it; in the living bed this changes excursions by under 0.3 mm;
  - cut at the cords, as in Mihata's scapula-to-fingers specimens, the ulnar nerve's cubital segment strains 7.0 % for 0–90° of flexion at 60° abduction (measured 9.3 ± 2.6 %, `mihata2025`): the like-for-like specimen, not the root-tied arm.
- **Glossary** (check first): **channel** (the space kept for a vein: its lumen and a sheath of loose tissue); **free lumen** (a vein's lumen with nothing pressing on it).

**Done in the book pass, 2026-11-28** (checked): no existing chapter quotes these; the vessels and nerves chapters (the writing lane, merged) carry them. `limits.md` now lists the vessels' and nerves' open items, among them the veins under a contraction.

## From research round R27a (targets for the skin, the fat and the arm's outer shape; `reports/r27a-skin-shape-targets.md`)

No model number changed and no chapter quotes these values yet. If a chapter on skin, fat or the arm's shape is drafted, take from R27a:

- **"The arm changes shape as it bends"** (new):
  - The mid upper arm's girth grows by about 1.9 cm (6.6 %) from a straight to a right-angled elbow, in every one of ten young adults (OpenArm 2.0 data). The elbow's own girth grows by 2.8 cm.
  - Lying down at 30 % of a maximal effort, the elbow flexors stand about 1.0–1.4 cm taller over the humerus and become 0.6–1.4 cm narrower (Akagi 2011, MRI, 11 men).
- **"Skin stretches by half at the back of the elbow"**: Obropta's six subjects at 90° reach principal Green strains of +0.36 to +0.60 and −0.34 to −0.49 on the lateral elbow (MIT thesis 2015).
- **"Skin is stiffer in one direction"** (a caution for R14h's section): on the volar forearm, suction finds the stiff direction about 70° from the limb's axis, on Kraissl's lines, with a ratio of 1.85 (Lakhani 2021). An extensometer study's abstract (Khatyr 2004) finds it along the axis. Different tests load the skin differently; the book should say so.
- **"The fat slides on the fascia, not within itself"**: under a 7.5 mm skin shear, tissue 2 mm deep follows the skin almost fully, and tissue 4–5 mm deep moves only 10–30 % as far (Yamada 2024, 5 men).
- **Glossary** (check `glossary/` first):
  - **girth:** a limb's circumference measured square to its axis;
  - **Kraissl lines:** surgical lines of skin tension that follow the wrinkles.

**Done in the book pass, 2026-11-28** (checked): no chapter on skin, fat or the arm's shape was drafted in this pass.

## From the book lane's new chapters (`reports/book-new-chapters-2026-11-28.md`)

- **Covered, no longer pending:** the chapter items of nerves rounds 1–2 (R18a's "A cable that slides", "Who carries the load?", "Toe regions and thresholds"; the lab "Pin, wrap or slide" as `nerve-bed`), of vessels rounds 2–4 (`arm/vessels.md`, lab `vein-tube-law`), and of joint rounds 15–16 with R24a/R24b (`joints/fitting-to-ct.md`, lab `weighted-fit`). Their numbers are pinned in `crates/biomech_labs/tests/arm_nerves.rs`, `arm_vessels.rs` and `joints_ct_fit.rs`: a change to the nerves, the vessel manifest, the tube law, the joint fit's outputs or the seating file fails there first.
- **`arm/limits.md`** (the dated chapter of open work) should gain the nerves' and vessels' open items: no waviness, no tunnel pressure, the plexus's bed, the Wright series' conflict, the two lines without a cross-section; the veins' push-back staged; and the fit's open items (the styloid's shape, the radial head against the coronoid, young adults' olecranon data).
- **Joint round 17** (merged during the lane) is mentioned in `fitting-to-ct.md` only where it changed a "leaves out" item (the olecranon's stop at 4.65° from `jr17/out_olecranon_contact.txt`, the DRUJ contact and axis re-fit). The DRUJ contact itself (its geometry, the 2.49 mm dorsal glide against `matsuki2010`) has no chapter yet.
- **Glossary:** added 21 nerve terms and the helper's 27 vessel terms to `glossary/arm.md`, and 12 fitting terms to `glossary/joints.md`. "Weighted misfit" is distinct from the joints glossary's existing "Misfit" (a point's distance from a fitted shape).
- **Lead's notes from the vessels helper:** the brief's atlas 5.35 mm is the manifest's verdict text only (the model's numbers are 5.04 at the measured site, median 5.29); `cappelletti2022`'s registry read level (abstract) disagrees with its notes (full); `vessels-round3.md`'s 2.43 mm, 3.0 % and 8.9 % do not reproduce from the code (2.42 mm, 3.3 %, 9.4 %).

**Done in the book pass, 2026-11-28**: `arm/limits.md` gains the nerves' open items (the wavy course, branches as tethers, the plexus's bed, tunnel pressure, two lines without a cross-section, the exposed-nerve excursions that match only a frictionless line), the vessels' (the artery not in the moving arm, tone and pulse, walls and valves, the veins' push staged, missing vessels, the blood's mass, the veins under a contraction) and the CT fit's (the ulnar head 2.8 SD to the little-finger side, the styloid's shape, the radial head against the coronoid, the DRUJ weighed in one pose, the donors' ages), each linked to its chapter. `cappelletti2022`: corrected to the article's DOI (10.21037/qims-21-987) and `read = "full"` with R18b's reading recorded. `vessels-round3.md`: the table's 2.43 mm, +3.0 % and +8.9 % corrected to the committed law's 2.42 mm, +3.3 % and +9.4 % with a dated note. The DRUJ contact now has a paragraph in `joints/real-elbow.md` (re-measured: glide 2.52 mm against `matsuki2010`; the olecranon's stop first carries force at 5.4° beyond straight by `real_elbow_round17`, where `fitting-to-ct.md` quotes bone meeting bone at 4.65° from `jr17/out_olecranon_contact.txt`: two readings of the stop, for the owner to reconcile).

## From R26a, the forearm fibre lengths (`reports/r26a-forearm-fibre-lengths.md`)

Nine line muscles change optimal fibre length, so their peak forces change. Each number below is re-measured in the report. The first two items are already done in this round's chapters, checked by `arm_part.rs` and `arm_catchup.rs`; the book pass need only read them.

- **`arm/anatomy.md`, the path tables' peak forces (done):**
  - FCR 284.6 → 312.3 N;
  - FDS 374.6 + 131.7 → 334.7 + 117.7 N;
  - FDP 600.4 → 559.1 N;
  - ECRL 238.5 → 216.3 N;
  - ECRB 188.6 → 183.9 N;
  - ECU 132.2 + 81.4 → 118.6 + 73.0 N;
  - EPL 63.0 → 64.6 N.

  The fibre lengths, where quoted: FCR 5.74, FDS 8.45, FDP 8.44, ECRL 8.93, ECRB 6.05, ECU 4.57 and EPL 5.26 cm.
- **`arm/grasp.md` (done):**
  - grip 444 → 412 N; at 40° of flexion 337 → 328 N, 20 % weaker (27 % measured);
  - the FDP:FDS paragraph: 2.1 → 2.3 times, 559 against 452 N;
  - the held 2 kg's ask 4.0 → 3.9 N per newton;
  - the worked example: FDS 17.1, FDP 39.3 and the interossei 11.2 N; strongest squeeze 363 N; 4.8 N per newton at the margin;
  - the curl's flexor forces: 34–132 N, welded 35–39 N.
- **The tendon-reckoning run**, wherever the chapter on whole-arm control says that reckoning the tendons at slack length sends the wrist off its range: it now reaches its end 12.5° off in deviation (`atlas_shoulder.rs`).
- **`muscle/whole-arm-1d.md`, "Muscle strength":** a sentence after the forearm step:
  - The fibre lengths come from every cadaver series whose fibres were measured with their sarcomere length and scaled to the same 2.7 µm. Seven muscles changed where a second series of five or more specimens agrees.
  - Living-arm ultrasound lengths are not used for this, because a resting fibre in a living arm is not at its optimal length.
- **"Why a PCSA from MRI is not a cadaver PCSA"** (a box wherever `holzbaur2007vol`'s PCSA is quoted):
  - That paper divides an MRI volume by an MRI muscle length times a cadaver ratio, so it estimates fibre length rather than measuring optimal fibre length.
  - Its FDS PCSA implies fibres of 12.4 cm, longer than any measured.
- **Glossary** (check `glossary/` first):
  - **sarcomere-length normalisation:** scaling a measured fibre to the length it would have at a standard sarcomere length (2.7 µm here), so that fibres fixed at different stretches can be compared.

**Done in the book pass, 2026-11-28** (lead's part): the anatomy and grasp chapters as R26a's lane re-measured them, kept at the merge (the grasp conflict resolved to the base's text); the real elbow's curl and holding forces, the `beside-the-bodies` lab (bodies 52.0, lines 12.5 N·m; at 20° 2.4 against 31.7 N·m) re-measured and re-pinned after it. The whole-arm-1d items: helper (below). The tendon-reckoning run's 12.5°: `whole-arm-1d.md` already says it.

**Done in the book pass, 2026-11-28** (helper's part, re-measured on the merged base), after the final merge: `whole-arm-1d.md` gains R26a's sentence (every cadaver series with sarcomere length, scaled to 2.7 µm; living ultrasound lengths not used) and the bold term **sarcomere-length normalisation** (`glossary/muscle.md`); "nine exceptions" to the fibre table became fifteen. What moved with R26a: FDS rows 8.5 cm; joint-levers positive side 83.71 N·m; FCR's shortest 0.38, ECRL and ECRB 0.44 and 0.56; fit-to-person 68.69 / 77.03 / 76.89 N·m, 0.983, M4 78.06, F5 2.58, M2 1.311 → 1.075, means 1.112 / 0.983, the elbow-bending, wrist-to-palm and wrist-back columns and the women's; the refit 1.035 (SE 0.110), Holzbaur 1.132; the Frey-Law band 1.04–1.30; the elbow-strength lab 83.22 N·m (+1.82 SD), 65.08, 79.07; Frey-Law bending 66.2 / 64.7 / 51.0, straightening 32.4 at 15°; Delp: back 6.2 at 10° of extension, thumb 9.4, little finger 7.0 (−1.16 SD), palm 19.4 (+1.9 SD), 15.7 at 40° of flexion (+0.95 SD); across studies −1.87 / +1.14 / −0.90 / −0.51 SD; Holzbaur's wrist 0.83 / 0.45; the weight curl 8.57 / −2.67 / 7.86 J …, 8.5 kg 33.16 J; the held kilogram 0.42°, 8.85 / 7.99 J, stretching 9.31 J; the twitch 12.5 N·m, 0.200 of 62.6, 65.7 ms. The "Why a PCSA from MRI is not a cadaver PCSA" box: **not done** (a new box; for the chapter writer). `limits.md` takes the wrist and fibre values (lead). **Also:** the moving-girdle run's passive release (re-measured when the run finished: 3.69 → 3.70 J; fibre work 8.67 J, gained 7.80 J).

## From R26b, pronator teres and the forearm's ranges (`reports/r26b-pronator-fibre-range.md`)

Pronator teres's optimal fibre length changes, so its peak force changes. Each number below is re-measured in the report.

- **`arm/anatomy.md`, the path tables:**
  - pronator teres 287.1 → 234.4 N (humeral head) and 116.7 → 95.3 N (ulnar head);
  - fibre length 4.9 → 6.0 cm, both heads.

  `arm_part.rs` and `arm_catchup.rs` may quote these, so re-run them after the change.
- **Wherever the elbow set's fibre lengths are described:** pronator teres now comes from every sarcomere-normalised cadaver series (39 specimens), not from one specimen.
- **The elbow strength chapter (Frey-Law), if it quotes the model:** flexion at 15° is 31.6 N·m (−1.84 SD), and Holzbaur's men 0.87 of their flexion.
- **"How far a muscle's fibres can shorten"** (a box beside the fibre-length ranges):
  - Measured muscles work over 0.81 to 1.17 of their optimal length on average, and never below about 0.38 or above 1.67 in the human data gathered by Burkholder & Lieber (2001).
  - Two of the model's wrist flexors go further when the elbow and wrist are both fully flexed. No one has yet measured where those two muscles work.
- **"Why ulnar deviation is weak in the model":**
  - The tendon of extensor carpi ulnaris turns the hand towards the little finger with a lever of 17–18 mm in the model.
  - Four sets of measurements put that lever at 23–29 mm.
  - The study the model is compared with tested the wrist straight, the forearm thumb-up and the fingers free, as the model is tested.
- **Glossary** (check `glossary/` first):
  - **operating range:** the span of a muscle's sarcomere or fibre lengths over the motion of the joints it crosses, as a fraction of its optimal length.

**Done in the book pass, 2026-11-28**, re-measured on 2b0a439b in the measure profile: the anatomy rows (6.0 cm, 234 / 95 N; R26b's lane) pass; the helper's chapters moved as follows: joint-levers positive side 83.34 N·m; fit-to-person 68.19 / 76.47 / 76.32 N·m, 0.976, M4 77.50, F5 2.56, M2 1.302 → 1.068, means 1.104 / 0.976, the elbow-bending column (M2 1.30, M4 0.94, M5 1.21, mean 1.10), women 2.12 / 1.44 / 1.58 / 1.65 / 2.56, Holzbaur 0.87 / 0.72; `whole-arm-1d.md` pronator teres in the pooled-fibre paragraph (6.0 cm, 39 specimens of six series, `lieber1992`), sixteen exceptions, the refit 1.036 (SE 0.111), Holzbaur alone 1.135, the band 1.04–1.30 with the best 1.09–1.14 (1.73 SD) and 1.23 at 1.84 SD, the elbow-strength lab 82.59 N·m, Frey-Law bending 31.6 / 47.2 / 65.1 / 64.0 / 50.6 N·m (−1.84 SD at 15°), the weight curl (8.61 J …, 8.5 kg 33.20 J, 0.25 s at the ceiling, 2.1 N·m short), the held kilogram (0.41°, 8.88 / 8.01 J; stretching 9.32 J), the twitch 0.201 of 62.1 N·m, the moving girdle's release 3.68 J. Lead: the real elbow's curl (471 N, 8.593 / 8.684 J, 884 / 2,074 steps, 17.4 %, 7.975 J, 2.6 / 27.2 mJ; welded 443 N; `real_elbow.rs` re-pinned), the holding forces (321 N at 60°, 316 at 25°, 261 at 110°, 247–364 N; `joints.rs` re-pinned), the bodies beside the lines 51.7 N·m (`arm_catchup.rs` re-pinned), `limits.md`'s calibration and weight-curl rows. **Not done:** the two optional boxes ("How far a muscle's fibres can shorten" rests on the abstract-only `burkholder2001`; ECU's measured 23–29 mm has no registered source); "operating range" is used by no chapter. **Not re-measured:** the 2 kg tissue curl, run on the base before R26b (pronator teres's body and stand-in strength moved with it).

**Done by W4, 2026-11-28:** "How far a muscle's fibres can shorten" and a worked pronator teres box in `muscle/whole-arm-1d.md` (`burkholder2001` is now read in full; `hauraix2018` from carpus round 4 added); **operating range** in `glossary/muscle.md`. "Why ulnar deviation is weak" not written. See "From W4".

## From hand round H2e (`reports/hand-h2e.md`)

No chapter number moves: H1 is still the default. For the staged hand section:

- **"How the thumb's base moves"** (replaces H2d's "The thumb turns about its own axis"):
  - The thumb's base joint (the CMC) has a saddle on the trapezium. Flexion turns about an axis along the saddle's ridge and carries the thumb across the palm. Abduction lifts it away from the palm.
  - Both axes tilt out of the saddle's plane, so the thumb pronates as it flexes and as it abducts: about 16° over 45° and 18° over 42° (Crisco 2015, 44 adults).
  - The model had its trapezium's frame turned a quarter turn, which swapped the two motions. It is now corrected.
- **"Why a fingertip pushes sideways weakly in the model"** (update):
  - The first dorsal interosseous is now sized from living adults: 2.8 cm² in young men and 2.0 in young women by ultrasound (Nishikawa 2024). The cadaver value was 1.5 cm².
  - The index abducts with 22 N at the PIP, against 32–43 N measured (Sars 2018, Tracy 2015).
- **Glossary** (check `glossary/` first):
  - **anatomical cross-section:** a muscle's area cut square to its length;
  - **physiological cross-section:** its area cut square to its fibres. For a pennate muscle this is the larger, and it sets the strength.

**Done in the book pass, 2026-11-28** (checked): as the H2 build round; H1 is still the default.

## From soft-tissue round ST1 (the intermuscular filler as the elbow bodies' pair laws; `reports/soft-tissue-st1.md`)

- **`book/src/interfaces/interface-laws.md`**, the bounded shear law: the chapter gives k_t = 10⁶ Pa/m (R13c, from `iatridis2003` and `bernabei2016`). The code now uses R14i's composite **2 × 10⁶ Pa/m** (four estimates: `iatridis2003` 3.1 × 10⁶, `osamura2007` 5.6 × 10⁶, `bernabei2016` 1.6–4.8 × 10⁶, an MR-elastography bound 2 × 10⁶; geometric mean 2.7 × 10⁶, lowered for the two upper bounds). In the sliding-strips worked example, "a slip of 69 ÷ 10⁶ m, 0.07 mm" becomes 69 ÷ (2 × 10⁶) m, **0.035 mm**; the lab's stiffness slider now starts at 2.0 kPa/mm (it reads the constant), so `biomech_labs` `interfaces.rs` `the_strips_reproduce_the_worked_example` fails until the chapter is re-measured (A's end ahead of B's: 0.2282 against the quoted 0.3001). τ = 300 Pa is unchanged (its three routes' centres have a geometric mean of 329 Pa).
- **Same chapter, after "the arm's muscles are kept apart by contact":** round ST1's answer to P10's failure: a **tether**, the bounded shear alone with the pair's contact as the normal. On the 2 kg curl the biceps' tethered face (9.9 cm²) passed 0.29 N, τ times its area, saturated; the bellies' shortening differed by 22.8 mm against Murray's moment arms' 25.1 mm over 20–110°. Of the 214 cm² the nine bodies share in the atlas, 40 cm² lie within the 2 mm reach.
- **Same chapter or the tissue chapter: the filler's effect** (R14f 3.3's bound, 12 mN·m): the passive moment moved by −4.7 mN·m at 20° and −10.7 mN·m at 50°; the curl's iterations rose by 8 %.
- **Bursae (if a section is drafted):** the triceps tendon lies 4–7.5 mm off the olecranon tip at 20–45° in the atlas bodies and comes onto it from about 65°; a measured friction for an arm bursa does not exist (synovium on glass 0.042 ± 0.024, `gangi2024`; tendon in pulley 0.016 ± 0.005, `uchiyama2008`).
- **Glossary** (check first): **tether** (an interface law that carries shear only), **loose areolar tissue**, **subtendinous bursa**.
## From joint round 18 (the DRUJ seat against its cartilage, the anterior capsule, pronator quadratus; `reports/joint-round18.md`)

No chapter quotes a number this round moved, except as below. For the book pass:

- **`joints/fitting-to-ct.md`, "What this model leaves out", the distal radio-ulnar item.** Add what round 18 found:
  - CT bone surfaces read joint spaces 0.4–0.9 mm short of the cartilage between them. On nine MULTIS cadaver elbows the humeroulnar joint reads 1.50 ± 0.23 mm at half-maximum edges, against about 2.3 mm of measured cartilage. The reading moves 0.8 mm between 200 and 400 HU.
  - So the three wrists' 0.12–0.28 mm radio-ulnar space is a closest point on biased surfaces. It is no longer what the seat is fitted to.
  - Fitted instead against the joint's 1.28 mm of cartilage, the atlas bones cannot be seated without turning the forearm's axis volar of the head (matsuki2010 −4 SD). The contact's clearance (2.23 mm) now stands for that shape mismatch.
  - li2026druj's 1.3 mm is a coronal point distance (0–4.5 mm), not the space the cartilage fills.
- **The same chapter, "Straightening the elbow".** The geometry is unchanged (bone meets bone 4.65° beyond straight). With the anterior capsule now in the default elbow, the contact first carries force at 3.6° beyond straight in the model's force scan (`real_elbow_round17`; 5.2° before).
- **A possible lab or chapter paragraph, "Why the elbow hyperextends too easily".**
  - Ten relaxed men need 3.7, 7.1 and 12.2 N·m to push the elbow 5, 10 and 15° beyond straight (Chen 1986).
  - The model's bones, capsule and ligaments give 0, 0.13 and 0.77 N·m.
  - What is missing is the stretched flexors' passive pull, which the elbow's balance does not yet carry.
- **Glossary** (check `glossary/` first):
  - **partial-volume effect:** a CT voxel that straddles two tissues reads an intensity between them, so a thin gap between bones reads brighter, and narrower, than it is;
  - **half-maximum edge:** where the intensity is halfway between a bone's peak and the gap's minimum, the usual estimate of a blurred surface.

**Done in the book pass, 2026-11-28** (lead): `joints/real-elbow.md`'s seated-elbow paragraph rewritten: the CT space is not the cartilage's (the humeroulnar space on nine MULTIS elbows 0.4–0.9 mm short of its cartilage, as joint round 18 measured it; not re-run here), the seat not fitted to the wrists' 0.12–0.28 mm, the clearance standing for the shapes' mismatch, the glide 2.52 mm (re-run); `li2026druj`'s 1.3 mm no longer quoted as the seat; the olecranon's stop at 3.6° with the anterior capsule (`real_elbow_round17`, re-run); the hyperextension against `chen1986` (0 / 0.13 / 0.77 N·m against 3.7 / 7.1 / 12.2; `real_elbow_round18`, re-run), also in `limits.md`. `joints/fitting-to-ct.md` (the writing lane's chapter): not edited in this pass. Glossary: partial-volume effect and half-maximum edge not added (the text explains the blur without the terms).

## From own-mesh stage 1 (`reports/ownmesh-stage1.md`)

- **`appendix/data.md`:** add the committed bone meshes, `models/imaging/multis-invitro/bones/`: 27 PLY files, the humerus, ulna and radius of the nine MULTIS in vitro donors. They are derived from MULTIS (Cleveland Clinic Foundation), CC BY 4.0, with the credit and funding line of `multis-simtk`. The changes made: segmented, smoothed and resampled.
- **`joints/fitting-to-ct.md`:** the radial styloid beyond the rim is 7.92 ± 1.79 mm on whole bones (n 9), against R24b's 7.23. Ulna − radius is 17.40 ± 2.48 mm, against 18.05. R24b's wrist slabs of donors 005 and 006 cut the styloid off. Quote the new numbers where the chapter quotes R24b's, once the lead takes them into the joint fit.
- **A section on the pipeline**, for a later chapter on our own meshes. It could cover:
  - the seeded watershed (why a threshold fails on osteopenic ends);
  - volume-keeping smoothing;
  - edge length as the decimation rule;
  - the ISB frames;
  - why the hand's distal carpal row is not resolved at 0.6 mm slices.
- **Glossary** (check `glossary/` first):
  - **watershed:** a segmentation that floods an image from seed points in order of intensity; regions meet along the darkest surfaces between them;
  - **marching cubes:** a method that turns a voxel field into a triangle surface at a chosen level;
  - **Euler characteristic:** vertices − edges + faces; 2 for a closed surface with no handles;
  - **GH (glenohumeral rotation centre):** the humeral head's centre, here a fitted sphere's.

**Done in the book pass, 2026-11-28**: `appendix/data.md`'s MULTIS row lists the 27 committed bone meshes and how they were made (segmented, smoothed, resampled); the credit is the registry's `multis-simtk`. `fitting-to-ct.md`'s styloid and ulna − radius: the writing lane's chapter, waiting for the joint fit to take them (as the item says). The pipeline section and its glossary: for a later chapter.

## From hand round H2f (`reports/hand-h2f.md`)

No chapter number moves: H1 is still the default. For the staged hand section:

- **"How a hand shares a grip"** (new):
  - In a full power grip on a handle about 5 cm across, the middle finger pushes most (about 37 %), then the index (26 %), the ring (24 %) and the little finger (13 %) (Kong & Lowe 2005, 24 adults).
  - About half the fingers' force is under the fingertips' segments.
  - The model's staged hand now presses each finger in these shares; before, it pressed every finger segment equally far, which gave the little finger a quarter of the grip.
- **"Why a fingertip pushes sideways weakly in the model"** (update):
  - The small hand muscles between the bones (interossei) and the lumbricals are now sized from living adults through the first dorsal interosseous's measured ratio, about 1.6 times their cadaver size. Forearm muscles are about 1.9 times larger in living young adults than in the elderly cadavers measured.
  - Pushing the index fingertip towards the middle finger is still weak: now the long extensors, not the interossei, run out first.
- **"What the thumb still lacks"** (new, short):
  - The thumb's base turns about its own long axis as it opposes. No open study has measured how far each thumb muscle's line passes from that axis, so the model's thumb cannot yet pinch.
- **Glossary** (check `glossary/` first):
  - **power grip:** the whole hand closed round a handle, the thumb wrapped the other way.

**Done in the book pass, 2026-11-28** (checked): H1 is still the default; the staged hand section is not written.

## From hand round H2g (`reports/hand-h2g.md`)

No chapter number moves: H1 is still the default. For the staged hand section:

- **"What the thumb still lacks"** (replace H2f's text):
  - The short thumb muscles now run where one dissected hand shows them (one woman of 87, Mirakhorlo 2016), and every one of them turns the thumb's metacarpal towards the fingers, as anatomy books say. Before, four of them turned it the other way.
  - The staged thumb still cannot pinch: pushed at its middle joint it holds 1 to 17 N, where people hold 26 to 105 N. Its base, not the long flexor, is what gives way.
- **"Why a fingertip pushes sideways weakly in the model"** (update):
  - Studies of index-finger sideways strength disagree by about two times. The two that hold the hand still, as the model does, average 27 N (75 people); the model gives 22 N, within their spread. A third study, where people hold the meter themselves, measures about 38 N.
- **Glossary** (check `glossary/` first):
  - **pinch gauge:** a small meter squeezed between the thumb and a finger; its flat jaws push back square to their faces.

## From joint round 19 (CT joint spaces corrected for their bias, passive muscle tension in the elbow's balance; `reports/joint-round19.md`)

No chapter quotes a number this round moved: the defaults are unchanged. For the book pass:

- **`joints/fitting-to-ct.md`, the CT spaces.** Add what round 19 found:
  - Corrected for the CT surfaces' bias, measured on the same surfaces against the cartilage on both sides (Moore 2011's micro-CT carpal layers), every narrow carpal joint should be about 1 mm wider than the CT reads. That is 1.4–1.7 mm against 0.2–0.8 mm.
  - The atlas carpus can open that far only by moving its bones up to 4.5 mm. That is still the owner's decision.
  - The atlas carpals are 0.88 of the CT carpals' volume, about what CT edges 0.3 mm outside the bone would read.
- **A possible lab or chapter paragraph, "Why the elbow hyperextends too easily" (round 18's item), now answered.**
  - With the relaxed muscles' passive pull in the balance, the model needs 2.5, 3.8 and 6.1 N·m to push the elbow 5, 10 and 15° beyond straight. Ten relaxed men need 3.7, 7.1 and 12.2 (Chen 1986).
  - Weightless and relaxed, the model's elbow rests at 73° of flexion, as living elbows do (Wiegner & Watts: 73 ± 10°).
  - But about that rest it is 2.8 times as stiff as theirs, because every muscle on the 0.6-strain passive curve pulls 10–80 N in mid-range.
  - The option is `RelaxedMuscles::Passive`; it is not yet the default.
- **Glossary** (check `glossary/` first):
  - **neutral body posture:** the posture a relaxed body takes without gravity (NASA: the elbow about 122° between upper arm and forearm);
  - **passive stiffness:** the change of a relaxed joint's resisting moment per radian of rotation.

**Done in the book pass, 2026-11-28** (lead): the hyperextension item, re-run with `real_elbow_round19` (measure profile): with `RelaxedMuscles::Passive` (an option) 2.49 / 3.77 / 6.07 N·m at 5 / 10 / 15° beyond straight against `chen1986`'s 3.66 / 7.08 / 12.16, the relaxed rest 72.8° (`wiegner1986` 73 ± 10°), the stiffness about it 2.66 N·m/rad against 0.96 ± 0.4 (that test **fails**, a measured comparison, round 19's); in `joints/real-elbow.md` and `arm/limits.md`. The CT-space items: `joints/fitting-to-ct.md`, the writing lane's chapter, not edited here. Glossary: neutral body posture and passive stiffness not added (not used).

## From carpus round 4 (`reports/carpus-round4.md`)

ECU's held point on the ulna moved into its groove; several ECU numbers in chapters were already stale before this round (carpus round 3 held it over the triquetrum).

- **`muscle/whole-arm-1d.md`, "Leverage at the wrist" and exercise 8:** all twelve of Garland's moment arms are within 2 SD (since carpus round 3). ECU now extends the wrist with 5.3 mm at the neutral forearm (measured 4.0, SD 0.9) and tilts it towards the little finger with 20.2 mm (measured 23.7, SD 3.3), averaged over the sweep. The text's 2.1 mm flexing, 25.2 mm and the sign change with the forearm turned describe the model before carpus round 3; re-read the lab's values.
- **`muscle/retinacula.md`, "Tendons that stay free":** ECU is no longer free: it is held on the ulna in its groove where its subsheath ends (Shoap 2024; the groove's place from Nemeth 2015) and over the triquetrum by the retinaculum (Omokawa 2021). The 12.2 / 24.2 mm comparison is out of date.
- **`arm/anatomy.md`, exercises 3 and 7:** ECU's elbow moment arm at 90° is now 4.2 mm (was 3.9); re-read the lab's ECU values at 20° of the elbow and at the wrist (2.390 / −5.253 mm are older than carpus round 3).
- **New, short, for the wrist section ("Why the ulnar extensor's leverage changes as the forearm turns"):** the tendon lies in a groove on the back of the ulnar head beside the styloid, held by its own sheath, and the ulna does not turn with the hand. Measured in cadaver arms, its sideways leverage is larger with the palm down (28 mm) than with it up (21 mm) (Loren 1996); in the model it is the other way round (16.5 against 19.4 mm), a disagreement the model has not yet fixed.
- **Glossary** (check `glossary/` first): **subsheath:** the tendon's own fibrous tunnel under the extensor retinaculum, fixed to the ulna; **fibro-osseous groove:** a groove in bone roofed by fibrous tissue that holds a tendon.
- **`muscle/whole-arm-1d.md`, the held kilogram's quotes** (`atlas_shoulder.rs`, re-pinned): rigid tendons 0.39° largest stray, 0.06° at the end, fibre work 8.85 J, gained 7.99 J (were 0.41°, 0.05°, 8.88, 8.01), clavicular deltoid 0.51; stretching tendons 9.31 and 8.44 J (were 9.32, 8.45). The slack-length reckoning's run now ends 11.6° off in wrist deviation (was 12.5°, strayed 15.0°).

## From solver round P20 (the default curl's reproducibility; `reports/p20-solver-band.md`)

Measured on the default 2 kg curl at `af85a62f` (F0 merged). Re-measure on the book's base before quoting.

- **Where the curl's accuracy or reproducibility is stated** (`accuracy/convergence.md`, `arm/limits.md`; replaces P19's quote):
  - Changing one solver constant by 10⁻⁵ or 10⁻⁶ moves the default curl by up to **0.44–0.57°, 1.1 N·m and 33 N** in the overshoot and settling. A ten-times smaller change moves it as far.
  - At the end of the hold the runs agree to ±0.012° and ±0.07 N·m. The long head of biceps, though, ends at 22–40 N, and brachialis takes the rest: the model does not determine how the two share the load to better than about ±10 N.
- **Where the solver's stopping rule is described** (`solving/coupling.md`, `tissue/equilibrium.md`): the searches end with a median of 25–52 mN unbalanced (the energy stop). Asking ten and a hundred times tighter costs 1.6 times the iterations over the first steps and changes their angle by 10⁻³°.
- **Where the fascia's cost is mentioned** (`arm/limits.md`): with the sleeve and septa, 207 of 345 steps' first searches fail at their start, and the searches after them take 80 % of the curl's iterations. Without the fascia it was 65 searches and 53 %.

## From vessels round 5 and nerves round 4 (`reports/neurovascular-volume-2.md`)

- **No chapter number moves:** no chapter quotes the veins or the nerves' ground yet, and the default curl does not
  read them.
- **For R18b's proposed section "Veins and collapse":**
  - the vein pushes back on the walls that close on it, with at most its venous pressure and a few mmHg; in the model
    that push hardly moves the walls (it opens a squeezed brachial vein by a few hundredths of a per cent);
  - a contracting biceps does not squeeze the brachial veins much, because they lie beside the muscles, in the groove
    along the medial septum, not inside them; the pressure measured inside biceps (30–42 mmHg, `vedsted2006`) is
    not what presses on them;
  - **a lesson in reading a model** (update of round 1's): the stress a model computes at a surface it does not
    resolve need not get better with finer cubes. Against an exact solution for a tube, the recovered pressure on a
    free channel wall converges only when the surface's own nodes are free to move; with them tied to the cubes
    inside, as the arm's are for robustness, it stays at about 40 % of the load however fine the cubes. So the model
    reads a vein's pressure from the contact itself, not from the wall's stress.
- **For the nerve section ("A cable that slides"):**
  - a nerve slides in the tissue that wraps it: the septa and the neurovascular sheath in the upper arm, the two heads
    of pronator teres for the median nerve, the spiral groove under triceps for the radial nerve; not on the belly of
    a muscle beside it (the median nerve slides independently of biceps, `buenogracia2022`);
  - Mihata's dissected specimens had the septal part of the ulnar nerve exposed; modelled so, the cubital segment
    strains 6.3 % for 0–90° of flexion, below the measured 9.3 ± 2.6 % (the model's cadaver bed is calibrated on
    embalmed arms).
- **Glossary** (check first): **tied node** (a lattice corner outside the body that follows the cubes inside it
  instead of moving freely).

**Done by W4, 2026-11-28** (`reports/book-w4-tissue-nv.md`): every item above is in `arm/nerves.md` and `arm/vessels.md`, and the "tied node" and "channel" terms in `glossary/arm.md`; see "From W4" below.

## From W3 (forearm and passive elbow)

Book-writing lane W3 (2026-11-28, `reports/book-w3-forearm.md`) wrote `joints/forearm-rotation.md` and `joints/passive-elbow.md` and corrected `joints/fitting-to-ct.md`. **No number was re-measured**: every number below is quoted from the report or test named, so a later pass can pin it with a chapter-number test. Arithmetic done in the chapters on quoted numbers is marked "chapter arithmetic".

**`joints/forearm-rotation.md`**
- Forearm range 85° supination to 76.9° pronation (`cdc-normal-rom`; `joint-round16.md` section 2); atlas reference pose 78.36° of supination (`joint-round15.md` section 7.4).
- Worked example (chapter arithmetic, $d = 2e\sin 78.5°$ over `matsuki2010`'s 157°): 0.60 / 1.00 / 1.12 mm give 1.18 / 1.96 / 2.20 mm; inputs `kim2011` 1.17 mm, `baeyens2006` 1.96 ± 0.24 mm (`radial_play.rs` header; `elbow-spec.toml` `centre_note`).
- Rigid forearm in Smithson's hand-loaded rig 30.0 % against 57.8 ± 13.0 % (`joint-round9.md` section 4, T4h default). With the slide, 71.5–74.8 % (same table).
- Radio-ulnar spring 0.94 × 25 N / 2 mm = 11.75 N/mm (`joint-round10.md` section 1.3).
- Solitro intact slope 1.79 → 0.79 N·m/° with the slide free (`joint-round10.md` section 3.2); 1.52 ± 0.51 measured.
- Seat's pronation rise 0.021 mm/° (`shiode2024`, `fu2009`; `joint-round10.md` section 1.2); Kahmann's rig 29.0 → 50.2 % with it (`joint-round10.md` section 3.1).
- Membrane: `noda2009` 53–64 % (radius) and 29–44 % (ulna); rods at 21° (`skahen1997`); 43.5 ± 18.6 N/mm (`carrillo2020`, n 5); k cos²θ = 0.87 k at 21° (`joint-round10.md` section 3.1); first rods 6–9°; atlas and donors 4.5–11 mm apart over the band (`joint-round11.md` section 2).
- Prevalence weighting (`joint-round11.md` section 1.2): 77.2 × 4/5 = 61.8 N/mm; 23.6 × 26/61 = 10.1 N/mm; 13.1 × 6.7 × 0.526 = 46.2 N/mm (`forearm_paths.rs` comment: probably high); annular capture 30.7 N/mm (derived).
- Solitro potted: 1.79 and 0.99 N·m/° (`joint-round11.md` section 3.2).
- Counting once (`joint-round12.md` section 1): fibres carry 15.6 N of 40 N; anterior travel 1.24 mm against 1.5; net anterior (40 − 14.9)/1.5 = 16.8 N/mm; whole joint 25.8 N/mm.
- Pivot (`joint-round13.md` section 2): 230 mm from the radial head; fibres 2.8 N of 40; ring 25.6 / 24.0 / 55.6 N/mm against 25.8 / 25.8 / 57.1.
- Lax DRUJ (`joint-round14.md` section 3): `orbay2021` 4.38 / 5.68 / 5.62 N/mm (abstract and quoted text; newly registered by W3 with that caution), `lamas2023` 17.7 N/mm across (osteotomised, lower bound); Smithson 72.2 → 70.83 %; neutral alignment 77.7 → 75.8 % (73–77).
- Radial play fits: offset 1.12 mm, range 0.60–1.12 (`joint-round16.md` section 4); pose 15° (`RadialPlay::jr16`) then 25° of supination (`RadialPlay::jr17`, `joint-round17.md` section 4); flat: 44.2–45.9 from 15° to 30°, ±18° for one unit; Smithson 69.3 %.
- DRUJ contact (`joint-round17.md` section 1): seat radius 7.67 mm (`li2026druj` 8.3, 6.45–11, 38 wrists); notch 75.6 mm² (`yi2026` 63.1, 11; `malone2016` 80.75, 24); 0.64 mm each side (`miyamura2020`; head judged); old axis 1.9 mm dorsal, spread 2.7 mm, preload 15–18 N; new axis 0.65 mm dorsal and 0.5 mm radial; offset 0.42 mm (−2.1 SD of 1.9 ± 0.7); glide 2.52 mm (`joint-round18.md` section 4; test `the_ulnar_head_glides_dorsally_in_its_notch_as_the_forearm_pronates`) against 3.9 ± 1.5 (`matsuki2010`), 2.2 (`li2026druj`), 1.3–2.2 (`olerud1988`).
- Clearance 0.95 + 1.28 = 2.23 mm, closest at 10–15° of supination (`joint-round18.md` section 1.4); touch at most 0.03 N (`joint-round17.md` section 1.3).
- Seat: CT wrists 0.12–0.28 mm (`andreassen2026data`); MULTIS humeroulnar 1.50 ± 0.23 mm against about 2.3 mm of cartilage, 0.8 mm between thresholds (`joint-round18.md` section 1.2); best seat 0.67 mm (−3.3 SD), axis 1.0 mm volar (−4.1 SD) (`joint-round18.md` section 1.4); seat interim (`joint-round19.md` section 2).
- Ulnar variance: +0.2 ± 1.6 mm (radiographs, pooled, `joint-round12.md` section 3.1); −1.6 ± 1.5 mm (`waris2023uv`, 121); atlas +4.26 against −0.51 / −0.71 / −1.46 (`joint-round11.md` section 2); +2.69 against mean −0.77, 13° shaft (`joint-round13.md` section 1.2); 1.70 mm shortening, +1.08 mm (`joint-round13.md` section 1.3); dome 2.11 mm below the tip, CT 0.87–2.37 (`joint-round14.md` section 2); 3.91 / 2.34 / 0.81 mm and variance −1.70 mm (−0.4 SD of −1.12) (`joint-round16.md` section 3).
- ECU (`carpus-round4.md` sections 2–3): 40° from the styloid (`nemeth2015`); centre 1.9 mm above the floor; neutral lever 18.1 → 20.2 mm against 23.7 ± 3.3 (−1.7 → −1.1 SD, `garland2018`); the rotation table 19.4 / 20.3 / 19.6 / 17.1 / 16.5 mm against 21 / 21 / 28 / 28.2 / 28.2 (`loren1996`), −2.9 against +7.2 mm, SD 4.0 = 1.8 × √5; held point 13.1 → 7.5 mm from the axis; test `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` (fails).
- Check table: Kahmann 63.2 % (`joint-round18.md` section 4, final; **`joints/real-elbow.md` quotes 63.4 %, the value before the anterior capsule**, to re-measure); T6h 10 of 12; Markolf free 75.3 % against 88–93; Roth released 0.68 against 0.38–0.66; Biewener 1.49 / 0.70 / 1.60 mm; T5m 0.99 mm against 1.17 ± 0.56 (`kim2011`); pronator quadratus's DRUJ load 45–64 % against 2–10 % (`gordon2006`; survey, `joint-round18.md` section 3).

**`joints/passive-elbow.md`**
- `cdc-normal-rom` 3.85 ± 4.85°, 674 people, 2–69 y (`joint-round17.md` section 3).
- `chen1986` f(a) = 1.010 + 0.510 a − 0.00187 a² + 0.00116 a³ N·m; 1.01 ± 1.15, 3.66 ± 2.03, 7.08 ± 4.86, 12.16 ± 9.65 N·m at 0 / 5 / 10 / 15° (`joint-round18.md` section 2; `real_elbow_round18`).
- `wiegner1986` rest 73 ± 10°, stiffness 0.96 ± 0.40 N·m/rad (19 adults); `howell1993` 1.20 ± 0.17 (13) (`joint-round19.md` section 3.2; `r29a-passive-muscle.md` section 2.1).
- Model curve: 1.8 % of F0 at l = 1, F0 at l = 1.6 (`r29a-passive-muscle.md` section 1.1).
- Worked example (chapter arithmetic): M(10) = 7.08 N·m; (3.77 − 7.08)/4.86 = −0.68; (2.66 − 0.96)/0.40 = +4.3; (2.66 − 1.06)/0.34 = +4.7.
- Olecranon stop (`joint-round17.md` section 3): sphere 3.20 mm (rms 0.25) plus 0.78 mm (`miyamura2019`); fossa patch 181.6 mm²; `haque2024` 24.24 ± 2.52 × 16.86 ± 2.62 mm; the old range limit 0.8°.
- **The stop's readings (reconciled):** rigid hinge, bone meets bone 4.65°, the tip's layer 1.58° (`tools/research/jr17/out_olecranon_contact.txt`); first force > 0.01 N, flexion held and the rest free, 5.2° in joint round 17's build (`joint-round17.md` section 3; the book pass's re-run read 5.4°, this file's joint round 17 "Done" note) and 3.6° from joint round 18 on (`joint-round18.md` section 2; test `the_olecranon_meets_its_fossa_a_few_degrees_beyond_straight`); joint round 16's script about 4.3° (`joint-round16.md` section 3). `joints/fitting-to-ct.md` now quotes 4.65° as the rigid-hinge geometry and 3.6° as the first-force reading compared with `cdc-normal-rom`.
- Holding without the capsule: 13.0 / 16.3 / 19.9° at 0.5 / 1 / 2 N·m, none at 5; force 14 mm from the axis (`joint-round17.md` section 3).
- Anterior capsule (`joint-round18.md` section 2): 11.6 ± 3.2 and 13.5 ± 3.3 mm (`kamineni2015`, 22); about 6 mm (`cage1995`, `shimura2016`); 1.3 ± 0.4 mm (`fukai2022`, 20); 2.97 MPa (`moore2010`); 1.7–2.1 N/mm per line, 5.7 in all; 0 / 0.13 / 0.77 N·m; `capsule_lead` 0 / 0.23 / 1.16 N·m; test `the_elbows_own_structures_resist_hyperextension_no_more_than_living_arms`.
- Capsule thickness: `cohen2007` 0.6 ± 0.2 mm (7); pooled 1.12 ± 0.47 mm over 27, 0.86 of 1.3 (`r29a-passive-muscle.md` section 4; **a proposal, not built**).
- Passive pull (`joint-round19.md` section 3): 2.49 / 3.77 / 6.07 N·m (−0.6 / −0.7 / −0.6 SD); rest 72.8°; stiffness 2.66 N·m/rad (+4.3 SD); rigs' misfit 44.31 → 207.33; at straight 1.73 N·m: brachialis 79 N, brachioradialis 43, biceps long head 18, pronator teres 13, triceps long head 13; brachialis 108 N at 15° beyond; mid-range 10–80 N; Chen rises 5×, model 3×. Tests `the_relaxed_elbow_resists_hyperextension_as_living_arms_do`, `the_relaxed_elbow_rests_where_living_elbows_do`, `the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest` (fails).
- R29a (`r29a-passive-muscle.md` sections 1–3, 5): `persad2021` f = exp(−9.86 + 19.77 (l − 1)), F0 at 1.50, measured to 1.34; 5e-5 against 1.8e-2 at l = 1; pooled target 1.06 ± 0.34 (n 32), window 0.37–1.75; `wu2018catch` 0.97 ± 0.46; predictions: today's 72.3° / 2.66 (+4.7 SD), Persad 60.6° / 0.29 (−2.2 SD), FCU fascicles 75.8° / 4.35 (+9.6), strain 1.0 83.8° / 1.38 (+0.9); shares long head 41 %, brachioradialis 27 %, lateral 15 %, brachialis 11 %, medial 6 %, biceps 5 % (triceps 62 %), lengths at rest 1.24 / 1.13 / 0.97 / 1.00 / 0.96 / 0.92; triceps 2.1 µm assumed (`murray2000`); biceps 3.53 µm at 25° (`adkins2021pnas`, 7 arms).
- **Glossary added** (`glossary/joints.md`): analogue, annular ligament, central band, clearance, distal oblique bundle, dorsal oblique accessory cord, forearm axis, hard end feel, hyperextension, moment–angle curve, olecranon fossa, passive stiffness, play of the radial head, prevalence weighting, proximal radio-ulnar joint, radial notch, rest angle, sigmoid notch, strain at F0, subsheath.

## From own-mesh stage 2 (`reports/ownmesh-stage2.md`)

No model number moves (the bones are not swapped). For a later chapter on our own meshes:

- **`appendix/data.md`:** add `models/imaging/multis-invitro/shape/`: the mean forms and modes of the humerus, ulna and radius of the nine MULTIS donors, derived from MULTIS (CC BY 4.0, the credit of `multis-simtk`); changes: segmented, meshed, template-fitted, averaged.
- **"A mean bone"** (new, short): one template surface fitted to every donor gives each point a partner on every bone; the mean bone is the mean of those points. Size is 94–97 % of how the nine bones differ. A mean blunts features that sit in different places on different bones (the ulnar styloid).
- **Glossary** (check `glossary/` first): **correspondence**, **Procrustes alignment**, **principal component (mode)**, **leave-one-out**.

## From W1 (evidence pages)

Writing lane W1, 2026-11-28: `book/src/accuracy/evidence.md` and `book/src/accuracy/disagreements.md` (report `reports/book-w1-evidence.md`). No number was re-measured; each is quoted from the report named. "WE" marks the worked example's own arithmetic on quoted inputs. Numbers later rounds will move: the stiffness target (if R29a's pooling is applied), the capsule (if 1.12 mm is adopted), and every failing test's value. A chapter-number test could pin the rows marked **pin**.

**`accuracy/evidence.md`**

| Number in the chapter | Source |
|---|---|
| 0.96 ± 0.40 N·m/rad, 19 adults (11 M, 8 F, 20–78 y) (`wiegner1986`) | `joint-round19.md` 3.2; `r29a-passive-muscle.md` 2.1 |
| 1.20 ± 0.17, 13 adults (6 M, 7 F, 22–32 y) (`howell1993`) | `r29a-passive-muscle.md` 2.1 |
| **pin** pooled 1.06 ± 0.34 N·m/rad, n 32; ±2 SD window 0.37–1.75 against 0.16–1.76 | `r29a-passive-muscle.md` 2.2 |
| WE: 18.24, 15.60, 2.88, 0.35, 3.23, 0.18, 0.26, 0.44 (the pooling arithmetic, rounded) | derived in the chapter from R29a's inputs |
| `wu2018catch` 0.97 ± 0.46, 9 men (printed only) | `r29a-passive-muscle.md` 2.1–2.2 |
| PT 4.9 → 6.00 cm, 39 specimens | `r26b-pronator-fibre-range.md` 1.1 |
| ECRL 8.1 cm (one specimen), series mean 8.87 cm at 2.7 µm, pooled 8.93 cm | `r26a-forearm-fibre-lengths.md` 3 |
| Ulnar deviation limit 28.3° → 39.9° → 40°, 582 adults, 18–49 y | register finding `wrist-ulnar-deviation-low` (`models/arm/register/arm.toml`) |
| Index abduction: `tracy2015` 27 (12 M, 15 F, 18–30 y) 41.0 (12.7) N; `cho2026himdna` 48 (21 M, 27 F, 20–39 y) 23.4 (6.4) / 15.3 (3.8) N; `sars2018` 51 (26 M, 25 F, 19–77 y) 37.6 (10.7) N | `hand-h2g.md` 5 |
| **pin** pooled 26.8 (14.1) N, n 75; model 22.3 N, −0.32 SD; against `sars2018` −1.50 SD | `hand-h2g.md` 5 (test `the_index_abducts_with_its_measured_strength`) |
| Capsule `fukai2022` 1.3 ± 0.4 mm (20), `cohen2007` 0.6 ± 0.2 mm (7); pooled 1.12 ± 0.47 mm, 27 elbows; the model still 1.3 mm | `r29a-passive-muscle.md` 4; `joint-round19.md` 6 item 3; `models/arm/elbow-spec.toml` |
| R26a's rule: a second series of n ≥ 5; donors of 87 and 104 y; PL kept at 6.4 cm, pool 6.70 cm | `r26a-forearm-fibre-lengths.md` 3; `r26b-pronator-fibre-range.md` (rule confirmed, judged) |
| T4: the rounds' mean 36–41 %; band 50–60 %; load line 14.9 mm medial; 30.5 % / 55.6 %; 7 % to 88–93 %; model 36.5 %; Kahmann 57.2 ± 18.2 %, 39.0–75.4 % | `r21d-radial-share.md` summary; `joint-round9.md` 1–2 |
| CT bias: humeroulnar 1.50 ± 0.23 mm against about 2.3 mm, 0.8 mm between 200 and 400 HU, nine donated elbows | `joint-round18.md` 1 |
| Bias +0.42 to +1.30 mm; misfit 22.4 → 318.5; 3 of 18 (14 of 18 raw); re-seat moves up to 4.5 mm | `joint-round19.md` summary, 1.2–1.3 |
| Mihata 9.3 ± 2.6 %, 7 fresh-frozen arms; opened 6.30 % (fails), intact 7.03 % | `neurovascular-volume-2.md` 1.2 |
| FDS PCSA +1.4 SD against `holzbaur2007vol` (unlike) | `r26a-forearm-fibre-lengths.md` summary 1 |
| Ulna shortened 3.91 mm; olecranon +3.56 mm; span 23.93 → 27.50 mm against 27.46 ± 1.52 mm, nine arms; "about fifty" relations | `joint-round16.md`; `joints/fitting-to-ct.md` |
| ECU groove 30–60° (`nemeth2015`, 6 forearms), placed at 40°; lever 18.1 → 20.2 mm; `garland2018` 23.7 (3.3) mm, ten wrists; −1.7 → −1.1 SD | `carpus-round4.md` summary, 1.1–1.2, 2.2 |
| Thenar origins 35–55 mm along the digit (chosen) against 25–44 mm ulnar (`mirakhorlo2016data`, n 1, F 87 y); four of six levers reversed; OP −7.21 → +5.95 mm | `r28a-hand-gaps.md` 1.2; `hand-h2g.md` 1.2 |
| SD score (2.66 − 0.96)/0.40 = +4.3 | `joint-round19.md` 3.2 |
| Mihata ±1.0 (SEM, n 7) → SD 2.6 | `nerves-round1.md` ("SD from SEM"); `r18a-nerves.md` (9.3 ± 1.0, SEM) |
| Loren: SD 4.0 mm from SE 1.8 × √5, five arms | `carpus-round4.md` 3 |
| AIC 78.4 (olecranon) against 82.7 (styloid) | `joint-round16.md`; `joints/fitting-to-ct.md` |
| Passive curves: 2.66 (+4.7 SD), 0.29 (−2.2), 4.35 (+9.6), strain 0.8 1.79 (+2.1), strain 1.0 1.38 (+0.9) | `r29a-passive-muscle.md` summary, 5 item 3 |
| Triceps 62 % of the stiffness about rest | `r29a-passive-muscle.md` 3.2 |
| Try it: 1.12 mm; +4.7 against +4.3 | as above |

**`accuracy/disagreements.md`**

| Number in the chapter | Source |
|---|---|
| **pin** book pass: 1,420 passed, 12 failed, 117 ignored, at `32d4e8f1` | `book-pass-2026-11-28.md` 5 |
| Lane counts: joint round 19 34; H2g 32; carpus round 4 37 (34 after its re-pins); R26b 33 after re-pins; ST1 34; "about twenty" chapter-number tests | each report's checks section; the twenty counted from `joint-round19.md` 7's list |
| Ulnar deviation: `delp1996` 9.5 (2.2) N·m, 10 men; model 7.0 N·m; −1.16 / −1.13 SD; within 1 SD required | `r26b-pronator-fibre-range.md` 3; `carpus-round4.md` 4; `book-pass-2026-11-28.md` 5; register (`delp1996`'s 10 men) |
| ECU 17–18 against 23–29 mm (R26b); `nichols2015` about 17.5–19.5 mm, 8 arms; span 17.5–29.3 mm; 18.1 → 20.2 mm; 0.05 N·m; FCU 14.0 mm at 20°, −5 mm at 28°; 0.77 of optimal | `r26b-pronator-fibre-range.md` summary, 3; `carpus-round4.md` summary, 1.1, 4 |
| Across studies: extension −1.87 / flexion +1.14 (R26b, book pass), −1.79 / +1.13 (carpus round 4); studies of 6–27 men; extension differs by about two | `r26b-pronator-fibre-range.md` 4; `carpus-round4.md` 4; register finding `wrist-strength-across-studies` |
| Holzbaur's five men: 0.83 of flexion | `book-pass-2026-11-28.md` 5; `carpus-round4.md` 4 |
| Fibre range 0.40–1.70; 90 ranges; extremes 0.37 / 1.63; FCR 0.381, PL 0.372; FCR's path 1.24 of its fibre length | `r26b-pronator-fibre-range.md` 2 |
| `hauraix2018`, 11 men; the model 1.134 (supinated) against about 1.14 | `carpus-round4.md` 5 |
| ECU through rotation: `loren1996` 21 / 28 / 28.2 mm, 5 arms, SD 4.0; model 20.3 (−0.2), 19.6 (−2.1), 17.1 (−2.8); −2.9 against +7.2 mm | `carpus-round4.md` 3 (test `ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996`) |
| Supraspinatus 0.38 (book pass), 0.377 (register) | `book-pass-2026-11-28.md` 5; register finding `supraspinatus-shortest-with-fixed-blade` |
| Stiffness 2.66 N·m/rad, +4.3 SD (Wiegner), +4.7 SD (pooled proposal 1.06 ± 0.34, 32 adults); rest 72.8° against 73 ± 10°; `chen1986` 10 men; triceps 62 %; `persad2021`'s curve 0.29 (−2.2 SD) | `joint-round19.md` 3.2; `r29a-passive-muscle.md` summary, 3.2, 5 |
| Rigs: Markolf 75.3 % against 88–93 %; Roth 0.68 against 0.38–0.66 N·m/°; Solitro's neutral zone 1.67° against 3.69 (1.65)°; T6h 10 of 12 inside 44–110 mm²; misfit 44.31 → 207.33 with passive tension | `joint-round17.md` 3–4; `joint-round18.md` 4; `joint-round16.md` (Solitro's measured value); `joint-round19.md` 3.3 |
| Seating: axes 1.7 mm apart against about 4 mm; carrying angle −0.5° against 11.6 ± 3.2° | `joint-round17.md` 3; the `real_elbow_seating` test output |
| Ulnar head +2.8 SD; corrected CT spaces 3 of 18, misfit 318.5; re-seat 10 of 18, 84.6, up to 4.5 mm, radiolunate 0.9 mm short | `joints/fitting-to-ct.md` (joint round 16); `joint-round19.md` 1.3, 6 |
| Grasp: band 1.5–3.9 N per newton, `kursa2005` 15 patients; model 3.94; FDP:FDS 2.30 against 1.6 | `line-model-forearm-shares.md` 4; `r26a-forearm-fibre-lengths.md` summary 5 |
| T-F2: `valerocuevas1998`, 8 subjects; palmar 38.8 against 27.9 (4.1) N, +2.7 SD; medial 2.2 against 22.9 (7.8), −2.7; dorsal 4.1 against 7.5 (1.5), −2.3 | `hand-h2g.md` 4, 7; `hand-h2-build.md` (n) |
| Pinches: norms 5.80 (2.16), 7.50 (2.29), 8.45 (2.35) kg, 18–25 y; model 0.27 (−2.57), 0.47 (−3.07), 0.00 kg (−3.60); the thumb at its IP 1–17 N against 26–105 N, 8 adults; FPL 22–27 of 126–162 N | `hand-h2g.md` 2.2–2.3; `hand_h2_grip` test output (18–25 y) |
| H2 curl: nine muscles at their ceiling | `hand-h2g.md` 3 |
| Index abduction 22.3 N, −0.32 SD (now passes) | `hand-h2g.md` 5 |
| Mihata 9.3 ± 2.6 %, 7 arms (2 F, 5 M, 66.4 y), band 6.7–11.9 %; 6.30 % opened, 7.03 % intact, 6.39 % variant; round 1's "passes either way" | `neurovascular-volume-2.md` 1.2; `neurovascular-volume.md` 5 item 3 |
| ST1: the tendon 4–7.5 mm off the tip at 20–45°, target under 0.2 mm; sleeve 30.7–33.8 mmHg inside 30–49; short head 22.7 mmHg; void 0.13 against 0.048 (+4.3 SD), volume 0.052; nine arms | `soft-tissue-st1.md` summary, 4 |
| Triceps body 1.008 against a window ending at 1.0 | `soft-tissue-st1.md` 7; `book-pass-2026-11-28.md` 5 |

**Glossary added** (`appendix/glossary/accuracy.md`): chapter-number test, default (of a value), finding (of the register), ignored test, like-for-like comparison, parameter register, printed reference, SD score, subject metadata, weighted misfit.

## From W2 (hand chapters) (`reports/book-w2-hand.md`)

Two new chapters describe the staged hand H2: `arm/fingers.md` and `arm/thumb.md`. No number was re-measured (writing lane; no cargo). Every quote below is copied from a merged report; a later pass should pin them with a chapter-number test (for example a new `crates/biomech_labs/tests/arm_hand.rs` reading the `hand_h2*.rs` prints). H1 is still the default; no H1 number moved. Test files: `crates/biomech_arm/tests/hand_h2.rs` (`h2`), `hand_h2_grip.rs` (`grip`), `hand_h2_curl.rs` (`curl`).

**`arm/fingers.md`**
- CT hands 2 F, 1 M, 29–39 y; centre scatter under 0.8 mm (SD 0.24–0.79): `r22c-hand-h2.md` summary item 1. Scale ×1.0685; index links 45.8 / 24.8 / 20.6 mm: `hand-h2-build.md` §1.2; `h2::the_joint_centres_are_the_ct_hands_mean_after_scaling`.
- Ranges table (`bk2024`, 390 hands, 116 M / 79 F, 32 (11) y; SDs 6–17°): `r22c-hand-h2.md` §1.4; MCP deviation ±20° chosen: `hand-h2c.md` §1.4. MCP passive `shi2020`, PIP 0.029 N·m/rad: `hand-h2-build.md` §1.2.
- Franko's curves dip 3–4 mm to about 35°; 6 arms, 4 F, 80.6 y; 98 samples within 2 SD: `hand-h2b.md` §1.1, §1.3; `h2::moment_arms_follow_frankos_curves_at_every_sampled_angle`. MCP 12.4 / 11.5 / −7.4 mm and finger ratios 1 / 0.996 / 0.920 / 0.839: `hand-h2-build.md` §1.2.
- FDS/FDP shares 0.1666 / 0.2057; volumes 65.1 / 80.4 cm³ against 74.2 (27.4) / 91.6 (39.3); ratio 1.234: `line-model-forearm-shares.md` §4.6. Forces 334.7 + 117.7 N and 559.1 N, fibres 8.45 / 8.44 cm: this file's R26a section.
- FDI (`nishikawa2024`) 2.80 (0.97) / 1.95 (0.40) cm², mean 2.36, 139 N; cadaver 1.50 cm², 90 N: `hand-h2e.md` §2.2, `hand-h2d.md` §1.3. Ratio 1.573; forearm ratios 1.29–3.45, mean 1.96 (0.57), summed 1.93, 16 muscles; thenar 1.50; 0.7 SD below the mean: `hand-h2f.md` §1.1.
- Worked example: PI1 0.75 → 1.18 cm², about 69 N; lumbrical 1 0.11 → 0.173 cm²: `hand-h2f.md` §1.2–1.3.
- Hood shares 0.1456 / 0.2416 / 0.613 and 0.7779 / 0.2701 / −0.048; ED index PIP 0.948 mm (6.51 mm pulley), DIP 1.093 mm (4.52 mm); lumbrical 1 own 7.0 mm, FDP 11.5 mm, net −4.7 mm: `hand-h2b.md` §2.1; `h2::the_extensor_network_and_the_riding_lumbrical_share_out_their_tendons`. "About seven times" is arithmetic (7.4 / 1.093, 7.4 / 0.948). Dorsal 1.0 N without the hood: `hand-h2-build.md` §2.
- `valerocuevas2007` 2.05 → 1.85 → 2.25; model 2.59 → 0.60; terminal share 0.63 (0.09) against about 0.31: `hand-h2g.md` §6, `hand-h2c.md` §1.4.
- Grip posture table (Shimawaki, 10 men, 21–25 y, hand length 185.8 (8.1) mm); handle 23.3°, gaps within 2.4 mm: `hand-h2c.md` §2.1–2.2; `grip::the_measured_grip_posture_wraps_the_handle_with_every_phalanx`.
- Kong shares 26.3 / 36.8 / 23.8 / 13.1 % (24 adults, 12 M / 12 F, 20–43 y), met within 0.5 points: `hand-h2f.md` §2.1–2.2; `grip::the_steering_presses_each_finger_in_its_measured_share`. Distal 33 % against about 55 %: `hand-h2f.md` §2.2.
- Kursa: FDP 1.98, FDS 1.57 per N (−0.6, +0.1 SD), ratio 1.26 against 1.6; constant arms 1.64; DIP 6.4 against 7.7 mm: `hand-h2b.md` §1.3, `hand-h2-build.md` §2; `h2::kursas_press_loads_each_flexor_within_its_measured_spread`.
- T-F2 38.8 / 31.1 / 2.2 / 11.5 / 4.1 N (+2.7, +0.8, −2.7, −0.7, −2.3 SD); wrist 79°; ED 35 N, EI 30 N in medial: `hand-h2f.md` §0, §1.3; `h2::the_index_fingertips_largest_forces_lie_within_the_measured_spread` (fails). Slips 1.4–2.2 × Holzbaur's, 19.2 N when scaled: `hand-h2c.md` §1.4.
- Abduction: Tracy 27, 41.0 (12.7); Cho 48, 23.4 (6.4) and 15.3 (3.8); Sars 51, 43.0 (11.2) and 32.0 (6.6); pooled 26.8 (14.1), n 75; model 22.3 N, −0.32 SD; against Sars 37.6 (10.7), −1.50 SD; 14.1 N before the FDI's living size: `hand-h2g.md` §5, `hand-h2d.md` §1.3; `h2::the_index_abducts_with_its_measured_strength`.
- Grip 344 N at 80° of extension (−0.44 SD), straight 301 N, 40° of flexion 265 N, 23 % (27 % measured); shares 27 / 44 / 24 / 5 %: `hand-h2f.md` §0; `grip::grip_on_the_phalanges_compared_with_measurements`. 325 / 194 N with and without friction: `hand-h2c.md` §2.3.
- Curl stops at t = 0, nine muscles at their ceiling: `hand-h2g.md` §3, `hand-h2f.md` §2.3; `curl` (ignored). Fist friction 15.6 %: `hand-h2b.md` §4. Collateral laxity 18–40°: `hand-h2d.md` §1.1.

**`arm/thumb.md`**
- Trapezium radii 6.2 (2.9) / 17.5 (3.7) mm; saddle axes 86°: `r22c-hand-h2.md` summary item 2.
- Crisco 44 people, 56 (19)°, 9.2 (2.5) mm; model 54.1°, 10.6 mm: `hand-h2e.md` §1.4; `h2::the_joint_centres_are_the_ct_hands_mean_after_scaling`.
- ISB zero; Kalshoven's neutral 7.9 (12.9)° / 0.2 (0.8)°: `hand-h2c.md` §3.1. Atlas posture 7.7°, −11.0°, −9.9°: `hand-h2e.md` §1.3.
- Frame error: +29.8 / −14.6 and +22.3 mm per rad; 34° and 23–25° (were 65° and 78–84°): `hand-h2e.md` summary, §1.2, §1.4.
- Conjunct rotation 16° over 45°, 18° over 42°; sin 21° = 0.358, sin 25° = 0.423; model 0.363 / 0.425: `hand-h2d.md` §2.1, `hand-h2e.md` §1.4; `h2::the_thumb_cmc_turns_internally_with_flexion_and_abduction_as_measured`. Worked example 0.358 × 45 = 16.1° is arithmetic.
- Rotation range −34.2 / +49.0°; 49.0 (18.8), 34.2 (8.1); 0.07 (0.03), 0.09 (0.02) N·m/° between 0.5 and 1 N·m; 10 cadavers, 5 M / 5 F, 44.9 (14.7) y: `hand-h2d.md` §2.1, `hand-h2f.md` §3.4. Ranges ±31.95, ±33.65 (63.9 and 67.3 halved), MCP −8.1 to 60.0, IP −12 to 88 (`barakat2013`, 100 adults, 62 F / 38 M, 26 y): `hand-h2c.md` §3.2.
- Thenar PCSAs (cadaver, `valerocuevas2003`): AdP 2.83 + 1.17 = 4.00, FPB 0.37 + 0.29 = 0.66: `hand-h2g.md` §1.1; APB 0.68 and OP 1.02 cm²: `models/arm/spec.toml` `[[hand.intrinsics]]` (also in the status note `hand-h2h.md`, not yet merged). `smutz1998` 7 hands: `hand-h2f.md` §3.1.
- Mirakhorlo: one arm, F 87 y; origins 25–44 mm ulnar; 14 of 14 signs; scale 47.5 / 44.5: `r28a-hand-gaps.md` §1.2, `hand-h2g.md` §1.1. Lever table (model, donor, before): `hand-h2g.md` §1.2; `h2::the_thenar_muscles_and_fpl_pronate_the_first_metacarpal_as_measured`. Worked example 11.10 × 47.5 / 44.5 = 11.85 (arithmetic), model 11.84.
- FPL 160 N: `arm/anatomy.md` path table (R26a). Franko 16.63 (5.02), 11.74 (1.54); model 16.03, 11.82: `hand-h2b.md` §1.3.
- Pinch norms (520 adults, 18–25 y): tip men 6.8 (2.1), women 4.8 (1.7); key 9.8 (2.2), 7.1 (1.6): `hand-h2b.md` §3.4; pooled 5.80 (2.16), 7.50 (2.29), 8.45 (2.35): `hand-h2c.md` §3.3. Cooney 19 adults, tip 28.0 (13), −18.2 (10), 18.7 (9): `hand-h2e.md` §1.5.
- Pinches 0.27 / 0.47 / 0.00 kg (2.6 / 4.6 / 0.0 N; −2.57 / −3.07 / −3.60 SD); the pinch's pronation 21.0 / 0.8 / 8.7 mm per N; EPL at its ceiling; FPL 22–27 N of 126–162 N, 0.75–1.01 of L₀, IP levers 12.5–16.9 mm; old contact +19.1 mm per N; 1.12 kg with the levers alone; contact 117°, CMC abduction +17.5°, rotation −6.5°: `hand-h2g.md` §1.3, §2.1–2.3; `grip::pinch_between_the_thumb_and_the_index_against_the_norms` (fails). Rotation held 17.1 N (1.7 kg): `hand-h2f.md` §3.5.
- Li and Goitz (abstract, 8 adults) 104.8 (14.2), 26.0, 59.9, 48.4 N; model 0.6, 16.8, 4.2, 1.4 N; one coordinate held 22.0, 25.7, 31.0, 16.5 N: `hand-h2g.md` §2.3; `grip::the_thumbs_force_at_its_ip_compared_with_li2003` (reported).
- Next steps: Cooney's SDs 13°, 10°, 9°; the deflection plan: `hand-h2g.md` §8. Straight lines differ from Smutz by up to ×7: `r28a-hand-gaps.md` §1.2.

**Other chapters touched:** `arm/grasp.md` (Next line; two "leaves out" items link the new chapters); `arm/limits.md` (the Hand row links them, says staged, and quotes FDP:FDS 2.3 to 1, R26a's lumped-grasp number already in `grasp.md`). `SUMMARY.md`: both chapters after `grasp.md`.

**Glossary** (`glossary/arm.md`, 34 terms): abductor pollicis brevis, adductor pollicis, axial rotation (of the thumb), cam (pulley), carpometacarpal joint, central slip, condyles, conjunct rotation, DIP, extensor mechanism, first dorsal interosseous, flexor pollicis brevis, floating axis, friction cone, held pulley, interossei, ISB, IP, lateral bands, linear programme, lumbricals, MCP, opponens pollicis, opposition, pinch gauge, pinch (tip, palmar, key), PIP, pulleys (of a finger), riding origin, saddle joint, tendon slip, terminal tendon, thenar muscles, trapezium.

**Registry:** `mirakhorlo2016data` gains a `credit` line (the CC BY 4.0 attribution, with the changes stated) and a fuller `credit_for`, so the credits page attributes it as CC BY requires.

## From W4 (book-writing lane: tissue round 19's F0 sections, R26b's boxes, neurovascular round 2; `reports/book-w4-tissue-nv.md`)

Every number below was copied from a merged report, not re-measured (the lane runs no cargo). None is pinned by a chapter-number test yet; `arm_nerves.rs` and `arm_vessels.rs` should still pass, since every number they look for is kept in the text. A later pass may pin the new ones.

- **`solving/line-and-tissue.md`, "Where a muscle becomes a line"** (`tissue-round19-forearm-f0.md` 2.1–2.3, 5.1; `biomech/tests/tissue_tendon_line.rs`; `measure_a_body_whose_tendon_runs_on_as_a_line`): ECRB's free tendon 114.4 mm (`blaker2026`); cap 79.3 mm²; body 18.83 of 19.77 cm³; the test block's 3.1e-11 N, 0.385033 N·m, 12.834 N and (our arithmetic) 30.0 mm; origin against tendon within 2e-6 of 90–93 N once balanced, 0.024 N in the relaxed start.
- **Same chapter, "The first forearm body: staged"** (round 19 1.3, 5.1–5.2): 3 mm cubes, 2,182 nodes, 1,351 cubes; pair with ECRL 18.2 cm²; at 60° the line +0.60 N·m, the body −0.99 N·m (3 mm), about 10 mm behind the axis; ECRL's body likewise at 90°; the ECRB curl stopped at 1.235 s, 108.5°, 1.5° short, 3 h 35 min, 108.34 / 108.59° at 1.20 s, 6,863 / 5,043 iterations (1.36×). Dated 27 November, before R26b. Re-measure when tissue round 20 re-runs ECRB.
- **Same chapter, dated note:** the 2 kg tissue curl's numbers (worked example and "Check against the run") marked as awaiting re-measurement after R26b, unchanged. **Not edited by W4, same note wanted:** `solving/inertia.md` (the stage paragraph), `arm/whole-arm-3d.md` ("The 2 kg curl"), `tissue/muscle-3d.md` ("Check against measurement"), `arm/limits.md`, `interfaces/membranes.md`.
- **`accuracy/convergence.md`, "Cubes of a body's own"** (round 19 1.1, 1.3; `measure_single_muscles_beside_their_line_muscles`): 21 forearm surfaces, 2V/A 2.1–5.8 mm; ECRB body ÷ line 0.736 / 0.710 / 0.881 / 0.955 / 0.993 at 11.9° and 0.874 / 0.801 / 0.964 / 0.995 / 0.997 at 60° on 8 / 6 / 4 / 3 / 2 mm; nodes 336 / 535 / 1,195 / 2,182 / 5,439; the 0.85 mark. Measured at ECRB's atlas size; the share rule later scaled it ×0.959 ("4 %").
- **`interfaces/interface-laws.md`, "Each pair its own law"** (round 19 section 3; `models/arm/tissue-interfaces.toml`, counted with `tomllib`): 85 pairs (≥ 0.5 cm² within 4 mm); 6 bonded (4 pairs of heads; 2 at the ulnar border, `drees2025`), 10 zoned at 30 mm (5 `hoshika2019`, 5 `krogh2017` by analogy), 34 sliding with loose tissue's shear everywhere, 35 against bone or membrane; 48 rows cite a registered source and 37 rest on judgement; `hoshika2019` 17 dissected elbows of 16 donors (8 M, 8 F, mean 83 y); `krogh2017` 4.9 mm, 264 adults; `diong2019` 0.1 %, 15 adults; the slider test 0.0408 / 0.0296 / 3e-12 N, limit 0.06 N, 1e-9, 0.87 (`tissue_pair_laws.rs`). If the table changes, these counts move.
- **`interfaces/tendon-volumes.md`, "Or a line beyond the body":** 114.4 mm (as above).
- **`muscle/whole-arm-1d.md`, "Pronator teres, worked through"** (`r26b-pronator-fibre-range.md` 1.1–1.2): the six series 4.47 (n 8) / 5.30 (9) / 7.02 (10) / 7.33 (10) / 3.81 (1) / 3.4 cm (1); 234.2 / 39 = 6.00 cm (our arithmetic, matching R26b's script); 6.13 cm without the single donors; ×0.817; 287.1 → 234.4 N and 116.7 → 95.3 N. The pooling threshold is now labelled a judgement. Also fixed in "Fibre lengths in the forearm": "with one exception" → "two", and the palmaris longus sentence that had drifted under ECRL (carpus round 3's insertion at the palmar aponeurosis).
- **Same chapter, "How far a muscle's fibres can shorten"** (R26b 2.1–2.3; `carpus-round4.md` section 5; `burkholder2001`, read in full): 90 ranges; 0.81 (0.17), 1.17 (0.21); 0.50–1.10, 0.92–1.67; 0.38 / 1.67 of 2.64 µm = 0.37 / 1.63 of 2.7 µm; FCR travel 1.24 (23.8 / 38.9 / 6.6 / 5.0 mm), ±0.62, 0.38; 0.418 with the wrist untilted; PL 0.83 of 6.4 cm, 0.394; FCU 2.84–4.16 µm = 1.05–1.54 (`lieber1997fcu`, 5 patients); centre ≥ 1.02, 1.70 at 1.08; passive wrist 1.7 against 1.2 N·m (`delp1996`); `hauraix2018` 11 men, 19.4 / 18.6 cm, 0.955, about 1.14 (judgement: the excess all fibre); model 1.134 supinated, 1.063 neutral. The fibre-range test (`atlas_forearm`) still fails on FCR 0.381 and PL 0.372.
- **`arm/nerves.md`** (`neurovascular-volume-2.md` 1.1–1.2; `tests/nerves.rs`): the check table's Mihata row is now **6.30 % (fails)**, with the cohort (7 fresh-frozen, 2 F 5 M, 66.4 ± 1.6 y); "Like for like with Mihata's arms": band 6.7–11.9 %, bed intact 7.03 %, root tied at rest 7.22 % (the lab's number, kept), Table 3's posture 6.39 %. New section "The bed in the tissue arm (28 November 2026)": the first rule's −68.8 to +32.1 mm, biceps short head 3–6 cm, `buenogracia2022` (nine arms), the embedding table (`gray1918` pp. 934–944), 8 median nodes on pronator teres, 69 radial nodes on the lateral head of triceps, offsets −8.7 to +9.2 mm (median −8.66 to +1.93, radial −0.02 to +9.22), slides within 0.003 mm, 8 of 33 nodes.
- **`arm/vessels.md`, "The veins in the tissue"** (`neurovascular-volume-2.md` 2.1–2.2, 3.1–3.6; `tests/veins.rs`, `biomech/tests/tissue_channel_walls.rs`): wall rms 196 / 323 / 230 mmHg on 8 / 6 / 4 mm; the Lamé tube (24 mm, 7 mm channel, 100 Pa), tied 1.568 / 0.586 / 0.425 / 0.395 / 0.357 and free 1.567 / 0.582 / 0.355 / 0.208 / 0.146 on 3 / 2 / 1.5 / 1 / 0.75 mm, "four tenths"; rooms 1.2–3.1 times the free lumen; in the arm 2.82 mm and +30.9 % (both pass); 3 of 39 brachial stations, 0.81 of the free lumen, 8.1 / 11.0 mmHg upright, 17.3 mmHg supine; about 30 mmHg bound (venous + 2.6 mmHg); biceps long −576 mmHg at 0.30; −t/3; the two-way term: 3 iterations, 1e-16 J, 0.01–0.02 %, 18.51 → 18.41 mmHg, 0.004 %, creep 0.15 / 0.11 %. These come from tissue runs, which `arm_vessels.rs` does not run (its header says the chapter quotes none; update that comment when pinning). **Open for the lead:** the arm's +30.9 % hanging distension and the chapter's tube-law 36.6 % (11.3 → 34.3 mmHg) differ. Round 1's report gives a 27.6 mmHg column at A′, which by the law alone would give about +39 % (our arithmetic). Neither report states why; the chapter quotes both without reconciling them.
- **`accuracy/stress.md`, "Stress in cut cubes":** "has not been measured" is replaced by the closed-form finding (about four tenths with the outer nodes tied; 0.15 with them free on 0.75 mm), linked to the vessels chapter.
- **Re-check of the vessels chapter's 2.42 mm, 3.3 % and 9.4 %:** unchanged. The tube law is round 3's (`neurovascular-volume-2.md`, Sources: "the shut lumen and the tube law are round 3's"). The committed constants give 2.4156 mm at 4.55 mmHg, and widths +3.33 % (60 → 140 mmHg) and +9.43 % (30 → 180 mmHg) (our arithmetic). Nothing moved.
- **Glossary added:** `solving.md` free tendon, musculotendinous junction, tendon line; `muscle.md` operating range; `interfaces.md` pair law, zone (of an interface); `accuracy.md` cubes of a body's own; `arm.md` channel (of a vein), ground (of a nerve's bed), ground offset, Lamé's solution, tied node. Not added: local refinement (not used); Richardson extrapolation (already there).
- **Not written:** R26b's "Why ulnar deviation is weak in the model" box (not in W4's brief; `garland2018` and `loren1996` are now registered, so it could be); R26a's "Why a PCSA from MRI is not a cadaver PCSA" box; carpus round 4's ECU leverage section.

## From R34a (`reports/r34a-traction-recovery.md`): stress at a body's surface

New section "Stress at a body's surface (pending implementation)" in `accuracy/stress.md`. Its numbers:

- 0.15 (free corners, 0.75 mm) and 0.36–0.43 (tied, 1.5 mm down) of the load: the free channel wall's traction error,
  `reports/neurovascular-volume-2.md` §2.2, test `measure_the_traction_on_a_channels_wall_as_the_cubes_shrink`
  (`crates/biomech/tests/tissue_channel_walls.rs`, ignored).
- 0.137 tied / 0.132 free (deviator part) and 0.234 tied / 0.015 free (pressure part) on 0.75 mm bricks, the outside
  pressed: the same test's printed output (NV run), quoted in R34a §1. To pin them, the test should print and assert
  the split (R34a plan, step 0).
- 0.047 (compressible control, tied), 0.035 (one volume law per aggregate) and about 0.39 (tied, as the arm) of the
  load at h = a/20, and the tie reactions falling to about a tenth: R34a §3, `tools/research/r34a/tied_traction_2d.py`
  (`out_tied_traction_2d.txt`, `out_control_compressible.txt`). A 2-D demonstration, not a model test.
- 4 to 8 mm bricks against a 2 to 4 mm channel: `reports/neurovascular-volume-2.md` §2.1.
- Glossary added (`glossary/accuracy.md`): aggregate, free surface, tie reaction (tied node is W4's, `glossary/arm.md`).
- `arm/vessels.md`, "Channels" paragraph: W4's sentence on why ties stall the traction is replaced by R34a's refined cause (the pressure; tied cut cubes keep their own volume rule), linking to the new section. No number changed.

## From W5 (editorial pass over the whole book)

Book lane W5 (2026-11-28, `reports/book-w5-editorial.md`). **No number was re-measured or recomputed.** Each number below is copied from the merged report or test named. "Awaiting re-measurement" marks a number left as it was, with a dated note in the chapter.

**Changed to a merged report's value**
- `joints/real-elbow.md`, the seated elbow's rig table and "Three lessons": Kahmann's rig **63.4 → 63.2 %** (`joint-round18.md` section 4, final column, after the anterior capsule).
- `joints/real-elbow.md`, "What this model leaves out": the posterior bundle at 144.6° **10.1 → 10.0 %**, to agree with the same chapter's "The end of the bend", which the book pass of 2026-11-28 re-measured (commit `73c8a3f3`).
- `muscle/whole-arm-1d.md`, "Leverage at the wrist": ECU's extension lever at the neutral forearm **4.3 → 5.3 mm** (`garland2018` 4.0 (0.9); +1.4 SD) and its deviation lever **18.1 → 20.2 mm** (23.7 (3.3); −1.7 → −1.1 SD) (`carpus-round4.md` summary and sections 3–4). The same values in `arm/anatomy.md` (5.3 mm) and `muscle/retinacula.md` (20.2 mm, −1.1 SD).
- `muscle/whole-arm-1d.md`, the held kilogram (`carpus-round4.md` section 6.1; `atlas_shoulder.rs` re-pinned):
  - rigid tendons: largest stray **0.41 → 0.39°**, end **0.05 → 0.06°**, fibre work **8.88 → 8.85 J**, gained **8.01 → 7.99 J**;
  - stretching tendons: fibre work **9.32 → 9.31 J**, gained **8.45 → 8.44 J**.
- `joints/fitting-to-ct.md`, "What this model leaves out", a new bullet (CT joint spaces read short):
  - 1.50 ± 0.23 mm against about 2.3 mm of cartilage, and 0.8 mm between 200 and 400 HU (`joint-round18.md` section 1.2);
  - about 1 mm wider when corrected, 1.4–1.7 mm against 0.2–0.8 mm (`moore2011carpal`; `joint-round19.md` section 2, as this file's round-19 item gives it);
  - the carpus would move up to 4.5 mm (`joint-round19.md` section 2, "Reading").

**Awaiting re-measurement (dated notes added, numbers unchanged)**
- **The 2 kg tissue curl, measured before R26b gave pronator teres 6.0 cm:**
  - `solving/inertia.md` ("The simulator's arm");
  - `arm/whole-arm-3d.md` ("The 2 kg curl" and the summary);
  - `tissue/muscle-3d.md` ("The curl" and the summary);
  - `arm/limits.md` (the curl's item);
  - `interfaces/membranes.md` (the sleeve's pressures and slides at the end of the curl);
  - `arm/bone-bending.md` (both curls: 581 / 817 µε and 668 / 771 µε; the hand's 4.1, 2.6–7.2 and 4.8 mm).
- `joints/real-elbow.md`: Kahmann's film area, 341 mm² against 395 mm². It is joint round 17's, before the anterior capsule; round 18 prints no area.
- ECU's lab readings, all from before carpus round 4:
  - `muscle/whole-arm-1d.md` exercise 8 and `arm/anatomy.md` exercise 7: −4.555 mm and −6.849 mm;
  - `arm/anatomy.md` exercise 3: −12.47 mm at 20° of the elbow (carpus round 4 moved the lever at 90° from 3.9 to 4.2 mm, `carpus-round4.md` section 4).
- `muscle/whole-arm-1d.md`, the slack-length reckoning's run: 14.6°, 12.7° and 12.6°.
  - The test that pins it now reads 11.6° at the end (`carpus-round4.md` section 6.1). Its "was" values, 12.5° and 15.0°, do not match the chapter's, so the chapter's three are left.
  - The "about 0.45 J" more work, and its 0.23 J, with stretching tendons were not recomputed from the re-pinned 9.31 and 8.85 J.

**Checked, nothing to apply**
- Solver round P20: no chapter quotes P19's or P20's reproducibility or stopping figures, so nothing was replaced. Adding them waits for a run on the present model; the report asks for a re-measure on the book's base.
- Soft-tissue round ST1, vessels round 5 with nerves round 4, and hand round H2g: their chapters are W4's and W2's.

## From B3 (the wrist's ulnar side; when two runs disagree; `reports/book-b3-wrist-trust.md`)

Book lane B3 (2026-11-28). **No number was re-measured or recomputed.** Each is copied from the merged report named, so that a later pass can pin it with a chapter-number test.

**`arm/carpus.md`, new section "The little-finger side of the wrist"**
- ECU groove: one o'clock in 4 wrists, two o'clock in 2 (`nemeth2015`); 40° derived as (4 × 30 + 2 × 60)/6; subsheath 0.5–10.7 mm above the styloid's tip (`shoap2024`). Source: `carpus-round4.md` §1.2, §2.2.
- ECU deviation lever at the neutral forearm: model 20.2 mm; `garland2018` 23.7 (3.3), 10 arms, 8 F 2 M, 49.7 y, −1.1 SD; `nichols2015` about 17.5–19.5 mm, 8 arms, 4 M 4 F, 62.3 y; `loren1996` 28 mm neutral, peak 29.3; pooled about 22.8 mm (judgement); range 17.5–29.3 mm. Source: `carpus-round4.md` summary, §1.1. Extension lever 5.3 mm against 4.0 (0.9): §3.
- Rotation trend: model −2.9 mm, `loren1996` +7.2 mm; gap 10.1 mm (derived). Source: `carpus-round4.md` §3; `r30a-wrist-ulnar.md` §2.4. Test `carpus_round4::ecu_deviation_moment_arm_as_the_forearm_turns_compared_with_loren_1996` (fails).
- Geometry: held point 7.5 mm from the axis; the hand turns about 162° round it; Loren 28 / 28.2 / 21 mm. Source: `r30a-wrist-ulnar.md` §2.4.
- `lee2009ecu`: 40 wrists, 20 volunteers, 13 F 7 M, 22.3 y; −1.19 (1.67), −0.57 (1.72), +1.46 (2.03) mm; 2.65 mm (derived). Source: `r30a-wrist-ulnar.md` §2.2 and summary.
- DRUJ glide 2.2–4.4 mm (`li2026druj`, `matsuki2010`, `wijffels2016` 0.25 widths, about 4.4 mm derived); `inoue2025ecu` 8 arms. Source: `r30a-wrist-ulnar.md` §2.3.
- FCU pooled levers (derived): sweep mean 13.15 mm (total SD 4.70), model 11.0, −0.46 SD; neutral wrist 18.5 mm (Loren 23.0 n 5, Brand 16.5 n 11), model 13.9 (R26b); flexion 11.56 mm (2.51) from 11.3 / 10.6 / 14.0, model 14.1, +1.0 SD. Source: `r30a-wrist-ulnar.md` §1.1.
- FCU curve: Loren peak 27.5 mm at 9° radial; zero at 21.4° ulnar (derived); Loren 5.4 mm at 20° ulnar; model 13.9 / 14.0 / −5 mm at 0 / 20 / 28°. Source: `r30a-wrist-ulnar.md` §1.1. `okeefe2013` 9 wrists: §1.2.
- Strength: model 7.0 N·m at 20° ulnar, −1.13 SD against `delp1996` 9.5 (2.2), 10 men; the ECU groove moved it by 0.05 N·m. Source: `carpus-round4.md` §4; test `atlas_forearm::wrist_strength_compared_with_measurements` (fails).
- Delp's protocol (R30a's re-read; palm down judged): 9.1 N·m at the neutral wrist, 2.8 N·m at full ulnar deviation (35°), mean limits 29° radial and 35° ulnar; model thumb-up at the neutral wrist 5.25 N·m (R26b), −1.75 SD (derived); pronation range end +76.9°, 13° short of 90°; ECU 16.5 mm pronated against Loren's 28.2. Source: `r30a-wrist-ulnar.md` §4.1, §4.3.
- CT bias (closest-surface gap, 18 pairs including the DRUJ): built model 14 of 18 inside the raw windows, 3 of 18 inside the corrected; carpus re-seated alone 10 of 18; moves up to 4.5 mm (pisiform), 3.2 (trapezium), 2.6 (hamate). Source: `joint-round19.md` §1.3 and summary. Joint round 20's windows (unmerged) are described without numbers.

**`solving/two-runs.md`, new page.** Every number is a report value, measured at `af85a62f` or earlier. Re-measure on the book's base before pinning.
- Search stops: median 52 mN unbalanced over the first 12 steps (no fascia); 10× tighter 1.7 mN; 261 → 415 iterations; about 1 × 10⁻³° from the converged path at step 12. Source: `p20-solver-band.md` summary, §2.
- Perturbation table: `n1` 0.283° / 1.111 N·m / 33.4 N / 0.027; `n2` 0.197° / 0.242 / 13.1 / 0.015; `n3` 0.443° / 0.446 / 16.7 / 0.054; old default up to 0.567° (`d2`). Source: `p20-solver-band.md` summary.
- Setup differs by 3–4 mN·m at t = 0; 0.01–0.07 N·m until about 0.35 s. Source: summary, §4.
- Long head 34–38 N (new runs), 22 / 40 / 27 N (old); brachialis 166–186 N; split from 0.85 s. Source: summary, §4.
- Stale recording: up to 0.88°, 0.60 N·m, 52.6 N. Source: summary.
- Envelope: under 0.03° and 0.08 N·m before 0.45 s; up to 0.07° and 0.2 N·m in the move; up to 0.44° (1.35 s), 0.45 N·m, 23.5 N and 0.054 in 1.0–1.7 s; spike of 1.1 N·m / 38 N at 0.85 s; end 0.11°, 0.08 N·m, 20.9 N. Source: summary, §3.
- Band: floor 0.13°, 1.1 % of the peak moment, 4.6 N, 0.012 activation; end window 0.024° and 0.139 N·m; means agree to ±0.012° and ±0.07 N·m; leave-one-out 125 / 68 / 39 / 23 at margins 0 / 1 / 3 / 6; 6–8 runs needed (judgement). Source: summary, §5.
- `predict-carry` (`pc1`): iterations 7,206 against 11,137 (10,267–12,439), 0.65; assemblies 8,010 / 11,893, 0.67; trials 12,773 / 23,717, 0.54; factorisations 15,134 / 24,007, 0.63; largest difference 0.198°, 0.174 N·m, 12.1 N; end +0.008°, +0.050 N·m; 26 frame-quantities outside at margin 1 (the long head in 14 frames, 1.05–1.2 s, by up to 4.8 N; 11 activations; the angle at 0.90 s by 0.046°); leave-one-out 31–70 against 4–48. Source: summary. P19's 0.65 over two pairs: `p19-solver-cost.md` summary.
- Wall time 3,510 s against 4,781 s at the same setting, 0.73; default iterations ±10 %. Source: `p20-solver-band.md` summary.
- About ±10 N for one run's muscle pulls (judgement). Source: §6.

**Jargon defined at first use (no numbers):** `skeleton/scaling.md` dual-energy X-ray absorptiometry; `solving/fast-methods.md` quasi-Newton; `solving/multigrid.md` algebraic and geometric multigrid; `arm/nerves.md` tether. Glossary: 11 terms in `glossary/solving.md`, 1 in `skeleton.md`, 2 in `arm.md`.

## From B2 (the one-dimensional muscle chapters; `reports/book-b2-muscle.md`)

Book lane B2 (2026-11-28). **No number was re-measured or recomputed.** Each number below is copied from the report named. Chapter arithmetic on quoted numbers is marked so. Nothing here changes the model: every new value is a proposal ("planned").

**`muscle/force-length.md`, "Research update: which passive curve?"** (`r29a-passive-muscle.md` sections 1.1–1.3, 5)
- Model curve: strain at F0 0.6, shape 4, 1.8 % of F0 at l = 1, rate 4/0.6 = 6.67.
- `persad2021` (gracilis, 11 patients, 10 M 1 F, 33 ± 12 y): f = exp(−9.86 + 19.77 (l − 1)); F0 at l = 1.50, strain 0.50 (derived); 5e-5 vs 0.018 at l = 1; 0.0027 vs 0.069 at l = 1.2; measured to l = 1.34; model's long muscles reach 1.37–1.40.
- Muscle-strain reading: 15 % → 59 %, stress ×17.4, rate 6.49 vs 6.67 (derived).
- Sarcomeres stretch 12 % while the muscle lengthens 44 % of fibre length (section 1.3).
- `debruin2014` FCU (10 controls, 3 M 7 F, 21–62 y, 20 °C): slack 2.44 ± 0.06 µm (fibres), 2.49 ± 0.05 µm (fascicles).
- `bindermarkey2021` (80 papers, 28 human data sets): muscle:fascicle 7.17, muscle:fibre 2.10 (Table 5).
- Biceps conflict: 3.53 µm at 25° (`adkins2021pnas`, 7 arms); slack angle 95° (`lacourpaille2013`, 10 men); onset near l ≈ 1.0 (derived, section 1.3).
- Elbow predictions (pointer to `joints/passive-elbow.md`): 2.66 N·m/rad (+4.7 SD), 0.29 (−2.2 SD); unmeasured strain 0.8–1.0 not to be chosen.

**`muscle/tendon.md`, "Research update: the model's tendon slack lengths"** (`r29b-slack-lengths.md`)
- Definition: tss = l_path(pose) − √((n L0)² − (L0 sin α)²) (section 1.1).
- Path / model tss / `murray2000` Table 2 tendon, shoulder 0, elbow 10° (section 1.2): long triceps 248 / 154 / 217 ± 29 (9); lateral 158 / 95 / 187 ± 18 (8); biceps long 361 / 215 / 229 ± 16 (6); brachialis 123 / 20 / 116 ± 13 (9); brachioradialis 315 / 79 / 169 ± 17 (10); brachialis fibres at 0.18 if Murray's tendon were taken.
- Operating lengths (sections 3.1–3.4, 5): triceps 0.75 → 0.789 at 10° (2.131 µm pooled over 6 cadavers: `murray2000` 5 × 2.13, `kleinbreteler1996` via `veeger2024-4tu` 1 × 2.135, 57 y); tss shorten ≈ 5.4 / 3.6 / 3.4 mm; biceps 1.23 at 10° → 1.307 at 25°, shoulder abducted 85° (3.53 µm; `adkins2021pnas` 3.59 × 7, 5 M 2 F, 59 ± 10 y; `sanchez2015` 3.10 × 1); brachioradialis 1.40 → 1.42 (3.83 µm; `lieber2005br` 3.90 × 8, `murray2005isb` 3.78 ± 0.27 × 11); brachialis 1.23 calibrated, unchanged.
- Correction: triceps 2.1 µm measured (2.13 µm, `murray2000` Fig. 2B), not assumed (section 7).
- Living vs cadaver flexors: ratios 1.09–1.30 (section 3.3); triceps sensitivities ×1.09 and ×1.25.
- Predictions, persad curve, hinge × 0.894 (section 4.1): today 60.6° (−1.24) / 0.29 (−2.27); triceps 0.789: 54.1° (−1.89) / 0.40 (−1.95); + biceps 1.307: 55.1° (−1.79) / 0.44 (−1.83); margin 0.05–0.17 SD; living-length sensitivities 0.62–1.39 N·m/rad, rest 42° or below (−3.1 SD).
- Fascicle shares (section 2.2): lateral triceps fascicles 15.3 mm over 80° → 25° (`nelson2016`, 11 adults) against the model path's 20.4 mm, share ≈ 0.75 (derived); brachialis 0.65 (`thom2017`, 15 adults).

**`muscle/load-sharing.md`, "Research update: how living flexors share a held load"** (`r35a-flexor-sharing.md`, `p20-solver-band.md`)
- Curl end activations BL 0.312, BS 0.268, BA 0.670, BR 0.460; BA/BL 2.15, BR/BL 1.47 (R35a section 0, from tissue round 19's default curl as tabulated in tissue round 20's report).
- `naito1998` (9: 6 M 3 F, 22–34 y), 90°, 7.2 N·m: supine BL 41.3, BS 23.8, BA 35.0, BR 11.3 %Max (BA/BL 0.85, BR/BL 0.27); prone 4.9, 3.4, 42.6, 17.9 (8.8, 3.7); windows BA/BL 0.30–1.20, BR/BL 0.04–0.58 (R35a section 1.2).
- `grinspan2023` (13 M): BA plateau by ≈ 14 % MVC; biceps above ≈ 11 % MVC; ICC 0.89–0.97 (sections 1.3, 3.1).
- `vanwijk2011` R² 0.0009 (BL) to 0.30 (BR); `gastaldi2021` biceps over-estimate up to 0.23 at 4 kg (section 2).
- Power-law ratios with BR/BL k-ratio 1.47: p = 2, 3, 4, 10 → 1.47, 1.21, 1.14, 1.04; min/max → 1 (section 3.2, T1).
- P20: activations differ ≤ 0.054; BL end pull 22–40 N; BA 166–186 N; end moments ±0.07 N·m; perturbation 10⁻⁵–10⁻⁶ (P20 summary; R35a section 3.1).
- Press: 90.5 N, biceps pull 108.5 → 30.8 N (−72 %), lever 32.9 → 20.4 mm (`tissue-round18-volume.md` 2.3 via R35a section 4); `siebert2018` −4.8 ± 7.0 % under 108 N, 15 young men; rat to −12.8 / −14.1 % (`siebert2014`, `siebert2016`).
- T3 expectation: 0.33 at 10 % MVC against 0.05 ± 0.08 (R35a section 3.2).

**`muscle/moment-arms.md`, "Research update: where a muscle is held decides which way it turns"** (`tissue-round20-ecrb.md`, unmerged branch `worktree-agent-aa5504e69adbc1923`, sections 2.1–2.4; **re-check against the merged report when it lands**)
- `ettema1998` ECRB ranges 0.7–13.9 / 1.3–17.0 / 3.4–19.7 mm at 60 / 85 / 110°; line model +6.4 / +13.1 / +17.7 mm.
- Round 19's body −10.7 mm at 60°; atlas binding over 31 mm; pull 10–12 mm behind the axis.
- `bernholt2020` (10 male arms): ECRB footprint from the epicondyle (5.5 mm anterior) to 20.7 mm distal, 18.2 mm anterior.
- Tendon of origin 12.6–12.9 mm; levers +4.2 / +4.9 / +4.7 mm; test `the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do` (passes on the branch).

**Corrections elsewhere** (R29b section 7): `joints/passive-elbow.md` (stiffness-share table and the triceps paragraph), `accuracy/disagreements.md` (the stiffness item's cause), `muscle/whole-arm-1d.md` (the "assumed value" bullet) now say the 2.1 µm was measured in cadavers and only the 10° was assumed. `passive-elbow.md` adds R29b's 0.789 and its 0.05–0.17 SD margin.

**Glossary added** (`glossary/muscle.md`): fine-wire EMG, hinge reading, intraclass correlation, laser diffraction, maximal voluntary contraction (MVC), normalised EMG (% MVC), operating length, power-law cost, shear-wave elastography, tendon of origin, transverse loading.

## From B1 (book lane: bones from CT scans; `reports/book-b1-bone-shapes.md`)

New chapter `arm/bone-shapes.md` (between `arm/shape-variation.md` and `arm/bone-bending.md`). **No number was re-measured** (writing lane; no cargo). Each number is copied from the report named. The model's bones are unchanged, so no model test pins any of them. A later pass could pin them with a chapter-number test that reads `models/imaging/multis-invitro/shape/shape_model.json`, `tools/research/ownmesh1/out_tables.txt` and `tools/research/ownmesh2/out_tables.txt`. All MULTIS values are measured on, or derived from, `multis-simtk` / `schimmoeller2020` (n 9: 4 F, 5 M, 39–65 y, 51.8 ± 8.9; statures 145–198 cm, mean 171.6; cadaver right arms, CT).

**"Why replace the atlas bones?"**
- Atlas humerus 309.8 against 324.0 ± 33.6 mm (−0.4 SD); head, TEW and forearm lengths −0.4 to −0.6 SD: `ownmesh-stage1.md` summary item 6 and section 5.2.
- Olecranon beyond the radial head's top 22.86 against 29.75 ± 1.72 mm (−4.0 SD); coronoid +1.07 against −2.35 ± 0.92 mm (+3.7 SD); trochlea −1.6, capitellum −1.1 SD: `ownmesh-stage1.md` section 5.2 table.
- Scan table: pixels 0.31–0.56 mm, slices 0.6 mm, 690–870 mm long; whole humerus with its head and the whole hand: `ownmesh-stage1.md` summary item 1. Statures: `ownmesh-stage2.md` section 1. Licence and credit: `multis-simtk` registry entry (`credit`, `credit_for`), `r24b-multis-elbow-wrist.md` section 1.

**"Step 1: cutting the bones out of the scan"** (`ownmesh-stage1.md` sections 2–3; `r24b-multis-elbow-wrist.md` section 2)
- Seeds above 550 HU, eroded once, pieces of 20 voxels or more; floor 200 HU; merge 330 HU; gaps of up to four slices closed: stage 1 section 2.1.
- Humerus and ulna fused at 400 HU in three donors (008–010), condyles broken at 450 HU: R24b section 2.
- One piece each; shaft wall closed in 95–100 % of slices; ends 66–99 %: stage 1 summary item 2 and section 2.2 table.
- Floor 250 HU moves lengths, widths and elbow relations about 0.5 mm or less; 150 HU leaks: stage 1 section 5.3.
- Blur σ 0.5 mm, 1.3 mm grid, 27 meshes, 17.8 MB, volume 98.4–99.7 %, rerun byte-identical: stage 1 summary item 4 and section 3.
- Euler characteristic 2 in 23 of 27; 007 and 009 humerus 0, 010 humerus −2, 010 radius −4: stage 1 section 3 table.
- "About 200 HU at its faintest edges to over 1000 HU": the 200 HU floor (stage 1 section 2.1) and radius–ulna contacts up to 1104 HU (section 2.2).

**"Step 2: one template, fitted to every bone"** (`ownmesh-stage2.md` section 2)
- Medoids humerus 005, ulna 010, radius 007; remeshed to 1.5 mm edges; templates 15,029 / 5,999 / 5,173 corners: section 2.1.
- Smoothness weight 1000 → 1 in steps: section 2.1.
- Surface distance table (mean 0.026–0.038 / 0.032–0.065 / 0.031–0.051 mm; 95th percentile 0.074–0.110 / 0.089–0.196 / 0.089–0.149; largest 0.50–2.93 / 0.53–2.06 / 0.50–2.22): section 2.2 table.
- Criterion 0.65 mm, met 4.6 times or more; at most 0.4 % of corners beyond 1 mm (donors 008–010): section 2.2 readings 1–2.
- Folds 0–0.8 %; ulna 009 92 of 11,994; second pass 233 → 204, 232 → 148, 40 → 23: section 2.2 reading 4.

**"Step 3" and "Step 4"** (`ownmesh-stage2.md` section 3.1)
- Procrustes 3–6 iterations.
- Form mode shares 96.2 / 1.9 / 0.8, 93.9 / 2.5 / 1.2, 97.1 / 1.2 / 0.6 %; mode 1 RMS at 1 SD 11.7 / 7.9 / 8.3 mm; mode 2 1.6 / 1.3 / 0.9 mm: table and readings.
- Mode 1 |r| 1.00 with centroid size, 0.91 with stature; mode 2 no variable above |r| 0.45: readings.
- Shape mode 1 51.1 / 36.4 / 35.4 %: table.
- Humerus template 15,029 corners × 3 = about 45,000 numbers (derived).
- **Worked examples (constructed, invented numbers, arithmetic only):** two 300 mm bones turned 90° average to 212.1 mm, 300 mm when lined up; at 60°, 259.8 mm. Three bones (310, 62), (320, 66), (330, 64): variances 100 and 4 mm², covariance 10 mm², λ 101.03 and 2.97 mm², θ 5.9°, share 97.1 %. Exercise 4: B at (320, 64) gives 101.0 and 1.0 mm², 99.0 %.

**"Step 5: how many modes"** (`ownmesh-stage2.md` sections 3.1–3.2)
- Leave-one-out table (0 / 1 / 2 / 3 / 7 modes): humerus 10.40 / 2.53 / 2.18 / 2.16 / 1.67; ulna 7.23 / 2.09 / 1.72 / 1.68 / 1.55; radius 7.48 / 1.52 / 1.38 / 1.32 / 1.16 mm.
- Lowering by modes 1–3: 75.7 / 14.0 / 0.6, 71.0 / 17.9 / 2.2, 79.6 / 9.3 / 4.8 %; form modes kept 2 / 2 / 2; shape 3 / 1 / 0; radius shape mode 1 3.1 %; humerus mode 4 21.5 %: section 3.2.
- Specificity 2.3–3.8 → 3.0–3.9 mm: section 3.1.
- Exercise 5: 71.1 / 17.7 / 2.3 % from the rounded errors (derived, arithmetic).

**"What the mean bone gets right" and "What averaging blunts"** (`ownmesh-stage2.md` section 4.2)
- The table's donors and atlas columns: stage 1 section 5.2; the mean column: stage 2 section 4.2 (323.9, 25.07, 64.9, 266.2, 248.6, 17.64, 30.09, −2.25, 27.85, 0.66, 6.16, 180.0°).
- Within 0.1–0.8 mm: stage 2 summary item 4. Olecranon extension 3.56 mm: `joints/fitting-to-ct.md` (joint round 15's fit).
- Styloid: landmark 2.09 against 2.23 mm; neck rule 0.00; styloids 10 mm dorsal to 6 mm volar; 3 mm core: stage 2 section 4.2 reading 3.
- Notch arc on 004: 185.4° voxels, 179.0° surface, 179.5° fit; about 6° low; up to 10°: stage 2 section 4.2 reading 4; stage 1 summary item 7.
- Radial styloid: 004 surface − voxels +2.21 mm (stage 2 section 4.2 table); 2.6 mm at STOP 250 (stage 1 section 5.3).
- Measured so far: `mean`, `mesh:004`, `fit:004`, `fit:008`: stage 2 section 4.1.

**"The atlas against the mean bone"** (`ownmesh-stage2.md` sections 4.3 and 6)
- 323.9 / 309.8 (+4.6 %), 266.2 / 255.1 (+4.4 %), 248.6 / 237.5 (+4.7 %): section 6 item 4.
- Area scale × 1.053 / 1.126 / 1.074; areas 10 / 27 / 15 % smaller; 1.12–2.00 mm after scaling and rigid ICP: section 4.3.
- About 4 % longer than `hong2021`'s proportions of stature: stage 1 section 5.2 reading 3.

**"What stage 3 will do"**: `ownmesh-stage2.md` section 6 (span 27.85 against 27.46 ± 1.52). The two owner questions are named in the chapter only as pending choices.

**Also changed:** `arm/limits.md` ("Checking against imaging": four comparisons, a line on the staged mean bones, 4.4–4.7 %); `arm/shape-variation.md`'s Next line; 28 terms in `glossary/arm.md`, with "Mean shape" and "Shape mode" widened to bones; "Hounsfield unit" in `glossary/joints.md`.

## From neurovascular round 3 (`reports/neurovascular-volume-3.md`)

**Already written by the lane** (re-measured, pinned where cheap): `arm/vessels.md` and `arm/nerves.md`.

- **Vessels** (`crates/biomech_labs/tests/arm_vessels.rs` pins each, 9/9 pass):
  - the tube law's axis: `oue2017`'s cuff pressure, converted by `halliwill1999` (0.95 × cuff − 0.3) less
    `ryder1944`'s tissue pressure, 27.6 mmH₂O = 2.03 mmHg; zero transmural at a cuff pressure of 2.45 mmHg,
    A(0) = 4.139 mm²;
  - the worked example: p_t 9.27 mmHg, cuff 12.21, tanh 0.567 = 0.5128, A = 6.017 mm², 2.77 mm; hanging p_t 32.27,
    cuff 36.42, tanh 1.690 = 0.9341, A = 8.090 mm², ×1.345, +34.5 % (was 36.6); squeezed 4.139 × 0.118 = 0.487 mm²,
    8.1 %;
  - the lab's steps: 6.017 mm², 2.768 mm, 100.0 %; 134.5 %, 8.090 mm²; 0.487 mm², 8.093 %; points 7.17–52.77 mmHg;
  - the checks: 2.77 mm (lying), 2.45 mm (upright), +34.5 %, the probe row 31.5–34.7 % (new); the chamber leads
    3.4 % and 8.6 %; the hanging fills 1.13 / 1.16 (brachial) and 1.33–1.34 (forearm);
  - the tissue section (tissue runs, not pinned): +29.4 % at site A′ (was 30.9), the stations 0.212 and 0.210 m below
    the humeral head (16.4 / 16.3 mmHg); at 0.30 straight from rest 2 of 39 held, 0.85 of the free lumen, 9.0 / 5.7
    mmHg; the push as the excess over 2.03 mmHg; round 2's 18.51 → 18.41 mmHg dated.
- **Nerves** (from `tests/nerves.rs` prints; not pinned):
  - Mihata asserted at maximum supination and wrist extension, 6.39 % (fails); 6.30 %, 7.03 %, 7.22 % beside it;
    the no-slide bound 48.86 → 48.86 mm over 45.24 mm (0 %); +8.14 / +14.53 % from slack against −4.6 / +4.7; six
    segments 6.39 % each against 6.4 → 14.1; Table 4 0.12 % against 2.8 ± 1.9 (fails), Table 5 0.01 % against
    −0.1 ± 0.5;
  - `suwannaphisit2021`: 0.13–0.17 mm (cadaver, opened) and 3.6–10.6 mm (frictionless) against 1.2–3.4 mm;
  - the spiral groove on bone (`carlan2007` 27/27, `qawasmi2023rn` 56 % / 44 %, `jenkins2021` 15/20, Gray pp. 444,
    943); offsets on the curl −10.54 to +1.66 mm (the recording since tissue round 19), the triceps sensitivity −0.57
    to +3.59 mm.
- **Done here:** `arm/limits.md`'s nerves row gains the Mihata failures and their cause (the path lengthens only
  beyond the cubital tunnel). **Open for the book lane:** the glossary may want **no-slide bound** and **tissue
  pressure** (`glossary/arm.md`).

## From integration lane I1 (the merged model's first full count; `reports/integration-2026-11-28.md`)

**Done by I1, 2026-11-28** (each value re-measured on the merged base `26fc146d`, measure profile, from the lab readouts and test prints; old → new). Causes: carpus round 4's ECU groove (`e4ee4249`) for the line-model numbers; ST1's `LOOSE_TISSUE_SHEAR_STIFFNESS` 1e6 → 2e6 for the strips.

- **`arm/anatomy.md`**, joint-levers steps 1, 3 and 7: positive side 83.34 → 83.40 N·m; ECU at 20° −12.47 → −12.36 mm; ECU about wrist flexion, thumb up −4.555 → −5.783 mm, palm up −6.849 → −6.483 mm. The two "awaits re-measurement" notes removed.
- **`muscle/whole-arm-1d.md`**: step 8 (whole-arm lab) the same ECU readings, −4.555 → −5.783 and −6.849 → −6.483 mm, the old values kept in the text; weight-curl steps 2–4: stretch −2.64 → −2.63 J (with and without the weight), brachialis at 110° 0.20 → 0.19.
- **`arm/scaling.md`**: the worked table 68.19 → 68.24, by hand 76.47 → 76.53, model 76.32 → 76.38, 0.976 → 0.977; straightening 35.56 → 35.55, by hand 39.88 → 39.87 (39.86 and 0.640 unchanged); steps 1, 3, 4, 6: 76.32 → 76.38, 77.50 → 77.56 N·m, 1.302 → 1.303, means 1.104 → 1.105 and 0.976 → 0.977 (1.015, 1.068 and 2.56 unchanged); the table's wrist-back column 0.62/0.79/0.58/0.91/0.80/mean 0.74 → 0.63/0.80/0.59/0.92/0.82/0.75.
- **`solving/line-and-tissue.md`**: the lines' moment 12.5 → 12.6 N·m (12.553), their share 19 % → 19.5 % (written "20 % (19.5 %)"); 51.7, 7.15, 2.4 and the three moment arms unchanged.
- **`joints/real-elbow.md`**: step 7, at 60° 321 → 323 N; the curl table 8.593/8.684 → 8.595/8.686 J, 884/2,074 → 883/2,097 steps; slides 1.17 → 1.16 mm; peak 471 → 472 N, 417/65 → 418/66 N, 24.0 → 24.1 times; held at 25° 316 → 317 N; the energy table 8.684 → 8.686 J, 7.975 → 7.977 J (twice); cartilage 27.2 → 27.1 mJ; the summary's 471 → 472 N.
- **`interfaces/interface-laws.md`**: k_t's derivation rewritten for R14i's 2 × 10⁶ Pa/m (iatridis2003, osamura2007, bernabei2016 and the MR-elastography slip bound; R13c's 10⁶ named as the value until ST1); the worked example's slip 0.07 → 0.03 mm; step 3: 1 → 2 kPa per mm, 0.300 → 0.228 mm, 12.0 → 12.4 mN, 224 → 268 Pa; step 4: 5.2 → 5.3 mN, 0.282 → 0.204 mm at 1000 Pa ("close to the 0.228 mm at 300 Pa").
- **`joints/fitting-to-ct.md`**: no change; the test now quotes the book lane's reworded sentence (4.65° unchanged).
- **`accuracy/disagreements.md`**: the merged model's count (1,466 passed, 24 failed, 122 ignored; 13 left failing after the re-pins: 11 against measurement, 2 against the model itself), and the relaxed elbow's 2.69 N·m/rad.

**Not re-measured (left as they were):** `real-elbow.md`'s welded-hand peak (443 N, "about 28 N" from the finger muscles) and its range 247–364 N (the test's ±1.5 N windows pass; the exact readings were not printed); `scaling.md`'s 0.87 and 0.72 with co-contraction (no test prints them); `line-and-tissue.md`'s 31.2 N·m for the bodies at 20° (the bodies do not include ECU).
## From joint round 20 (the bias-corrected joint spaces as a measured test, the re-seated carpus staged; `reports/joint-round20.md`)

No chapter quotes a number this round moved: the defaults are unchanged. For the book pass:

- **`joints/fitting-to-ct.md`, the CT spaces** (with joint round 19's item):
  - The model's carpal spaces are now tested against the CT wrists' spaces corrected for the CT edge's bias (`joint_round20.rs`). The committed carpus fits 3 of 17, the re-seated one 14 of 17.
  - The re-seat stays an option because it makes the wrist's flexion moment at 40° too large (16.9 N·m against Delp's 12.2 ± 3.7).
  - The smaller atlas bones cannot open every joint and still sit where the persons' larger bones sit. The distal row ends about 0.5 mm beyond the three wrists' range.
- **Wrist-strength chapter, "Why ulnar deviation is weak":** the staged seat raises the ulnar moment from 7.0 to 7.8 N·m at 20°. Wait for carpus round 5's like-for-like Delp test before writing numbers.
- **Glossary** (check `glossary/` first): **propagated uncertainty**, the uncertainty of a correction carried into the window it moves.
## From hand round H2j (`reports/hand-h2j.md`)

No default chapter number moves: H1 is still the default. `arm/thumb.md` (staged hand) was updated this round: the check table (pinches 0.54 / 0.51 / 0.72 kg; T-P3 2 of 10, 10.5 to 49.5 N; T-P4 9,728 N², −1.41 SD; T-P5 4,337 N², −1.42 SD), the own line in the levers' re-expression ("The abductor's adducting line explained"), Hollister's measured MCP sideways axis and its bound ("The thumb's knuckle"), "What is next" (CMC flexion 1.2 to 1.4× short, the adductor's Smutz abduction lever) and "What this model leaves out". For the book pass:

- **Glossary** (check `glossary/` first): **sesamoid** (a small bone inside a tendon; the thumb MCP has two, and Hollister's sideways axis passes between them); **weighting the sexes equally** (a mean of 2 women and 1 man counts the man as much as the two women together).
- **A possible worked example:** why a test that inverts a transform must use the transform's own line: T-M1 with the old line fails FPL's sign by −0.71 mm while the same levers, inverted with their own line, return Smutz's numbers to 0.01 mm (report section 1.2).
- `accuracy/disagreements.md`: the default hand's tenodesis now passes (hand round H2j fixed the grasp extensors' full-turn wrap); move its entry to the resolved items and take it off the counts (the hand's 8 become 7), alongside M2's own count changes. `arm/grasp.md` and `joints/passive-elbow.md` were updated this round.
- `joints/real-elbow.md`: the grasped curl's time steps 2,215 → 2,200 (updated this round; the test re-pinned).
- `arm/fingers.md` or the hand chapter where the CT digit table is described: the default is now the sex-weighted mean (P2 0.5, P1 and P3 0.25); the CT-to-atlas scale 1.0745 (was 1.0685), the index links 46.06 / 24.56 / 20.7 mm (report section 2).

## From hand round H2i (`reports/hand-h2i.md`)

No default chapter number moves: H1 is still the default. `arm/thumb.md` (staged hand) was updated this round: a new section "Where the axes lie on the bones", the axes' numbers (54.0°, 9.7 mm; 0.358 and 0.422 per unit; the atlas posture 12.8°, −12.3°, −4.1°), the check table (a new row for where the axes pierce Crisco's planes; pinches 0.96 / 0.74 / 0.69 kg; T-P3 3 of 10; T-P4 9,392 N²; T-P5 3,638 N²; valerio 0.39-0.64 rad), the restraint's deflection, "What is next" and the summary. For the book pass:

- **Glossary** (check `glossary/` first): **registration** (laying one bone's surface on another's by a rotation, shift and scale); **bone-fixed frame** (a frame belongs to one bone; carrying it through a neighbour moves it by however differently the neighbours sit).
- **A possible worked example:** the same axis read in two frames: the model's old FE axis pierced Crisco's X-Y plane at x +6.0 to +6.9 mm where Crisco gives -2.1 (SD 1.6): (6.4 + 2.1) / 1.6 = 5.3 SD (report section 2.2).
- `arm/carpus.md` or the carpus chapter, when the carpus lane reports: the seated trapezium overlaps the first metacarpal's base by up to 3.4 mm at the atlas posture (report section 2.4).

## From hand round H2h (`reports/hand-h2h.md`)

No default chapter number moves: H1 is still the default. `arm/thumb.md` (staged hand) was updated this round: new sections "A lever belongs to its axis" and "The joint's own restraint", the check table (pinches 0.00 kg, T-P3, T-P4, T-P5, the in-vivo laxity), the thenar sizes, "What is next" and the summary. For the book pass:

- `arm/fingers.md` (staged hand): a paragraph "A sharing law, built and set aside" added after "Two measurements that conflict" (`valerocuevas2007`'s law, staged; Lee's sharing is inverse statics).
- **Glossary** (check `glossary/` first): **moment arm about an axis** (a lever belongs to the axis it was measured about); **laxity test** (a small load on a relaxed joint, the turn it causes).
- **A possible worked example:** re-expressing a lever, u · (m + (c − p) × F), with the adductor's numbers (report section 1.1).

## From own-mesh round 2b (`reports/ownmesh-stage2b.md`): the hand bones from MULTIS CT

For `arm/bone-shapes.md` (B1's chapter), a section on the hand bones, and for `joints/fitting-to-ct.md`:
- Hand bones of 9 donors: 223 of 243 bone-donor cases resolve (carpals 67 of 72, metacarpals 45 of 45, phalanges 111 of 126). The prior is Andreassen's three CT hands, registered bone by bone. A watershed on the CT places each boundary. Small seeds fail because the osteopenic bones' insides are darker than their joints' bright contacts (004's capitate). Source: report section 2.
- The narrow carpal joints and the DRUJ are fused at 0.6 mm slices: the DRUJ in 8 of 9 donors, trapezium–trapezoid in 4 of 7, capitate–hamate in 3 of 8. Source: section 3.
- MULTIS reads the narrow joints 0.5–0.9 mm wider than Andreassen's 0.2 mm CT (e.g. lunate–triquetrum 1.34 ± 0.29 against 0.52–0.78 mm). MULTIS's own CT bias by joint round 19's rules is 0.39 mm (Andreassen 0.98). This is a worked example of "like for like": the same correction rule applied to each CT's own readings. Source: section 4.
- The cadaver wrists sit in 20° mean ulnar deviation (9–29°); the wide spaces vary with posture (triquetrum–capitate 4.90 ± 2.40 mm). Source: section 3.
- Stage 2's `bone_shape --check` reproduces all seven files byte for byte; the measurement check on all nine fits is complete. Source: section 1.


## From passive round M1 (the relaxed muscles' passive tension; `reports/passive-m1.md`)

Measured on the model at the round's hand-back, unless marked otherwise. B2's "planned" sections are now done: the model has the curve and the operating lengths.

**`muscle/force-length.md`, "Research update: which passive curve?"** The model now uses `persad2021`'s curve for every line muscle: shape 9.86, strain 0.50 at F0 (derived; the transfer to the arm is judged). The 3-D tissue's fibre law keeps the published 0.6 / 4 curve. 31 of the 48 tabulated muscles exceed l = 1.34 somewhere in their joints' ranges, 11 exceed 1.5 and 4 exceed 1.6 (report section 7).

**`muscle/tendon.md`, "Research update: the model's tendon slack lengths"** (report section 3)
- The triceps is labelled measured: 0.789 at 10°. Its slack lengths are 153.8 → 148.4, 95.4 → 91.8 and 20.3 mm (medial; it was 23.7).
- Biceps 1.307 at 25° with the shoulder abducted 85° (its own entry): long head 215.3 → 203.9, short head 169.3 → 172.2 mm.
- Brachioradialis 1.42: 78.6 → 75.1 mm. Brachialis is calibrated, unchanged.
- The anatomy chapter's triceps medial tendon slack length (`arm_part` test `the_tendons_and_forces_the_anatomy_chapter_singles_out`) is 0.0236728 → 0.0202871 m.

**`joints/passive-elbow.md`, `accuracy/disagreements.md`, `accuracy/evidence.md`, `arm/limits.md`** (report sections 5.1–5.3)
- `Passive` is the default.
- Rest 72.8 → 57.3° (−1.57 SD of `wiegner1986`).
- Stiffness 2.66 → 0.515 N·m/rad, against the pooled 1.06 ± 0.34 (n 32; −1.60 SD). The stiffness disagreement is resolved.
- Beyond straight: 2.49 / 3.77 / 6.07 → 0.73 / 1.03 / 2.24 N·m (−1.44 / −1.24 / −1.03 SD).
- Over `howell1993`'s window the slope is 0.395 against 1.20 ± 0.17 (printed, −4.7 SD).
- Fragility: "extended" = 0° gives a rest −1.99 SD; 20° gives a stiffness −1.91; −1 SE gives a stiffness −2.11 (fails); +1 SE gives a rest −2.34 (fails).
- Carriers at 0°: brachioradialis 25.4 N (+0.35 of +0.47 N·m), brachialis 5.3 N, biceps long head 2.4 N.
- Postures: to the side 61.7° and 0.69; hanging 97.5° and 0.20; the weightless posture 72.9° and 0.36.
- The joint alone (`real_elbow_round18`): 0.00 / 0.12 / 0.76 N·m with the 1.12 mm capsule.
- New disagreement: Frey-Law flexion at 15°, −1.84 → −2.03 SD.

**`joints/real-elbow.md` ("Stage 4: the real elbow"), the curl's quotes** (report section 6.4)
- 0.022° and 0.019°; 10.835 and 10.901 J; 896 and 2215 steps; 1.13 mm; 2.3°; 22.8 %.
- 407 N at 37°, 383 and 37 N; 170 N; 20.7 and 8.7 times the weight.
- 0.705 and 0.004 J; 10.191 J; 2.4 and 16.2 mJ.

**`muscle/whole-arm-1d.md`, the held kilogram**
- Rigid tendons: 0.41°, 0.10°, 11.40, 0.87 and 10.53 J; infraspinatus 0.46, the deltoid's middle and front 0.39 and 0.51.
- Stretching tendons: 0.44°, 0.06°, 11.87, 0.87, 11.01 and 0.40 J; 0.44, 0.39, 0.50.
- The slack-reckoned wrist ends 3.8° off (11.6° before) and strays 14.6°.
- The medial head of triceps runs 0.751–1.050 of optimal.

**The muscle dynamics chapters:** the deactivation time 0.068 → 0.063 s (re-fitted; the twitch relaxes in 66.0 ms; the published 0.060 s gives 64.1 ms).

**Strength chapters** (report section 6)
- Frey-Law flexion 29.0 / 45.7 / 64.8 / 68.8 / 55.7 N·m, extension 38.7 / 41.9 / 44.4 / 45.5 / 43.7.
- Holzbaur's ratios: flexion 0.93, extension 0.74.
- The refit: factor 1.020 (SE 0.101), RMS z 1.68.
- Grip 405.8 N.

**Lab tests failing on chapter quotes** (left for this pass):
- `arm_catchup` grip "412" → 406 N at −80°;
- `arm_part` joint levers "45.6 mm, 14.76 N·m" (the biceps' force at its new slack length);
- `arm` weight-curl fibre work 8.61 → 10.88 J;
- `interfaces_remesh` triangles 2320 → 2346: `tissue.json`'s biceps origin areas follow the line muscle's fibre length, 140.4 → 154.2 mm.

## W6 (book pass for passive round M1, neurovascular round 3 and tissue round 20; `reports/book-w6.md`)

Written into the book on 2026-11-29. Every number below is quoted in a chapter and comes from a merged report or a merged test's pinned output; none was re-measured. "M1" is `reports/passive-m1.md`, "NV3" `reports/neurovascular-volume-3.md`, "T20" `reports/tissue-round20-ecrb.md`. *Derived* marks this lane's arithmetic on reported numbers.

**`joints/passive-elbow.md`** (rewritten from "The relaxed muscles' passive pull" on)
- Persad's curve in the model's form: shape 9.86, strain 0.50 (R29a's fit 0.499); f(1.0) 5 × 10⁻⁵, f(1.2) 0.0027, f(1.34) 0.043 (R43a correction; was 0.084), f(1.5) 1, f(1.6) ≈ 7; published curve f(1.0) 0.018, f(1.5) 0.62 (M1 section 2).
- Operating lengths: triceps 0.789 at 10°, 2.131 µm over 6 arms; biceps 1.307 at 25°, shoulder abducted 85°, 3.53 µm over 8 (derived: (7 × 3.59 + 3.10)/8); brachioradialis 1.42, 3.83 µm over 19 limbs (M1 section 3).
- Pooled target 1.06 ± 0.34 (32 adults); window 0.37–1.75 against 0.16–1.76 (M1 section 4).
- Capsule 1.12 mm adopted; the joint alone beyond straight 0.00 / 0.12 / 0.76 N·m (M1 section 4, `real_elbow_round18`); rigs' misfit 44.21 against 44.31 (M1 section 5.4).
- The table: 0.73 / 1.03 / 2.24 N·m (−1.44 / −1.24 / −1.03 SD); rest 57.3° (−1.57); stiffness 0.515 (−1.60); before: 2.49 / 3.77 / 6.07, 72.8°, 2.66 (+4.7 against the pooled target) (M1 section 5.1, summary table).
- Worked example: r = (1.03 − 7.08)/4.86 = −1.24; (0.515 − 1.06)/0.34 = −1.60; against Wiegner alone (0.515 − 0.96)/0.40 = −1.11 (derived); 1.03 is "a seventh" of 7.08 (derived).
- Printed: Howell's window 0.395 against 1.20 ± 0.17 (−4.7 SD); `wu2018catch` 0.97 ± 0.46; `vandervelden2022` median 0.63 (M1 section 5.1).
- Survey: 57.3° / 0.52; 57.5° / 0.49; 61.7° / 0.69; 97.5° / 0.20; weightless posture (shoulder flexed 36°, abducted 49°) 72.9° / 0.36; `kim2019nbp` 58°, `mount2003nbp` about 69° (M1 section 5.2).
- Who pulls: +0.47 N·m at 0°, brachioradialis 25.4 N (+0.35), brachialis 5.3 N, biceps long 2.4 N; at 30° 9.3 N, +0.25 of +0.26; triceps under 1 N; old curve brachialis 79 N (M1 section 5.2).
- Beyond straight: 22.4° at 6 N·m, 64° at 8 N·m, 83° at 20 N·m; 26° at 12 N·m hanging or to the side (M1 section 5.2).
- Extrapolation: 31 of 48 beyond 1.34, 11 beyond 1.5, 4 beyond 1.6: ECRB 1.61, FCR 1.62, palmaris longus 1.63, triceps long 1.70 (shoulder abducted 150°, elbow 145°) (M1 section 7).
- R29b's hinge estimate 55.1° and 0.44 (M1 section 5.1).
- Fragility table: SE 0.050; 0° 53.1° (−1.99) / 0.662 (−1.17); 20° 61.3° (−1.17) / 0.409 (−1.91); 0.739: 64.5° (−0.85) / 0.342 (−2.11) fails; 0.839: 49.6° (−2.34) / 0.821 (−0.70) fails (M1 section 5.3).
- Elsewhere: Frey-Law 15° −1.84 → −2.03 SD; curl fibre work 8.60 → 10.84 J, joint 472 → 407 N; deactivation 0.068 → 0.063 s (M1 summary).

**`joints/real-elbow.md`** (the passive paragraph; the curl and energy tables): the numbers M1 already listed above for "Stage 4" (0.022° / 0.019°, 10.835 / 10.901 J, 896 / 2,215 steps, 1.13 mm, 2.3°, 22.8 %, 407 N at 37°, 383 / 37 N, 170 N, 20.7 and 8.7 times, 0.705 / 0.004 J, 10.191 J, 2.4 / 16.2 mJ), as pinned in `real_elbow.rs` (`GRASPED`). The lab holding at 110°: 170 N (T20 section 9.7, the `joints` failure reads 169.8 N). "Under 1 % more work" and "about twenty-one times" derived. The lab's 25° and 60° holding forces and the welded-weight peak (443 N) are **removed, not re-read**.

**`muscle/whole-arm-1d.md`**
- Measured slack-length entries: brachioradialis 3.78 ± 0.27 µm × 11 + 3.90 × 8 = 3.83 µm, 1.42; biceps 1.307; triceps 0.789; "fifteen paths" (derived count: 10 before + 2 biceps + 3 triceps).
- Frey-Law table, driven as the men (M1 section 6.1): flexion 29.0 / 45.7 / 64.8 / 68.8 / 55.7 N·m (−2.03 / −1.16 / +0.14 / +0.67 / −0.05 SD); extension 38.7 / 41.9 / 44.4 / 45.5 / 43.7 (−0.13 / −0.59 / −0.62 / −0.45 / −0.16). The fully-active column is **removed** (not re-printed). 0.42 = 29.0 / 68.8 (derived).
- Holzbaur's five men: 0.93 and 0.74 (M1 section 6.2).
- The held kilogram, rigid tendons: 0.10°, 11.40 J, 0.87 J, 10.53 J, 0.41°; deltoid front 0.51, infraspinatus superior 0.46, deltoid middle 0.39 (`atlas_shoulder.rs`, M1 re-pins). Stretching tendons: 0.44°, 0.06°, 11.87, 0.87, 11.01 J, tendons 0.40 J; 0.47 J more work (derived).
- The slack-reckoned wrist: ends 3.8° off towards the little finger, strays 14.6° (was 11.6° towards the thumb) (`atlas_shoulder.rs`).
- Medial triceps tendon 20.3 mm (M1 section 3).
- The weight-curl lab note: fibre work 10.88 J (M1's book-pass items, `arm` weight-curl test).

**`muscle/tendon.md`, `muscle/force-length.md`, `muscle/activation.md`**
- Slack lengths 148 / 92 / 204 / 20 / 75 mm (M1 section 3, rounded); 153.8 → 148.4, 95.4 → 91.8, 23.7 → 20.3, 215.3 → 203.9, 169.3 → 172.2, 78.6 → 75.1 mm.
- The twitch: 69.6 ms with 0.068 s (+0.33 SD, 66.1 ± 10.6); re-fitted 0.063 s, 66.0 ms; 0.060 s gives 64.1 ms (M1 section 6.3).

**`arm/grasp.md`**: grip 406 N, +0.03 SD (M1 section 6.3, 405.8 N; `arm_catchup` reads 406 N at −80°); tenodesis: extensor indicis no balance below 5 F0 at 60° of wrist flexion (M1 section 7).

**`arm/anatomy.md`**: the medial head's tendon 20.3 mm; the note on 215.3 → 203.9, 153.8 → 148.4, 78.6 → 75.1 mm (M1 section 3).

**`accuracy/disagreements.md`**: 1,468 passed, 32 failed on `4f2c6b0f` (T20 section 9.7), 123 ignored (NV3 section 5); 19 against measurement, 12 chapter-number tests, 1 desktop check (this lane's count from T20's list); T-P3 9 of 10 cells, 0.8–3.2 SD low; T-P4 5,403 N² against 20,628 (7,747), −1.97; T-P5 2,265 N², −1.89; `valerio2024` 0.37–0.62 against 0.10–0.24 rad, +2.5 to +10 SD; cadaver laws 2–6 times more compliant (hand-h2h.md summary and section 5); joint round 20: 3 of 17, 0.02 mm against 1.10–1.42, 14 of 17 on the variant, +0.95 → +1.27 SD (joint-round20.md summary); Mihata 6.39 % (Table 3), 0.12 % against 2.8 ± 1.9 (Table 4), 0.01 % against −0.1 ± 0.5 (Table 5), 7.03 % intact, segments 6.4 → 14.1 % (NV3 sections 1.2–1.4); T-B1 4.47 / 5.29 mm, long head on bone from 0.85 s (85°), tendon 3–9 mm above the tip's first 5 mm (T20 section 9.6); triceps 0.860 / 0.963, 3.56 mm (T20 sections 4, 9.2); lateral triceps 177.5 N against 8.8 N (T20 section 9.6); model error −23.1 N·m (T20 section 9.6).

**`arm/limits.md`**: ECRB 1.06 mm (T20 section 9.5); T-B1 4.47–5.29 mm; veins measured to 60° (NV3 section 3); the relaxed-elbow item as above; the curl 0.10°, 2.14°, −23.1 against −16.2 N·m (T20 section 9.6); calibrated: 63 ms, the three-path operating length and −2.03 SD.

**`arm/scaling.md`**: a note only (0.87 → 0.93, 0.72 → 0.74); the table and lab readings are **not re-read**.

**`accuracy/evidence.md`**: capsule adopted; Mihata 6.39 %; z examples −1.60 and −1.11 (derived).

**`appendix/build.md`**: CI since 2026-11-29 (commit `a38ce86bc`: the simulator's tests over 25 minutes on a hosted runner; `.github/workflows/book.yml` steps).

**From the helper (tissue and nerve chapters)**
- T20 section 9.6 (the recorded default): 0.10°, 2.14°, 0.92 / 0.80 / 0.75 mm, 18,346 iterations, 4,881 s at 45 W, −23.1 N·m at 1.70 s (pre-M1 −16.2 N·m, stray 1.24°), end activations 0.416 / 0.254 / 0.672 / 0.471 / 0.203, brachialis 191.1 N, lateral triceps 177.5 N against 8.8 N. Section 9.4: 12,340 iterations (round 19 12,763).
- T20 section 9.2: 14.7–26.7 mm, 12.0 ± 1.5, 26.7 ± 2.3, 7.4 ± 1.5 mm; Keener 14.8 mm; 140 / 221 / 218 ± 41 mm²; the atlas long head ends 18–20 mm from the tip; 0.860 / 0.963; lever 16.5 / 21.8 / 21.1 mm; Murray 23 ± 3 (18–28) mm. Section 4: 217 and 751 mm²; 3.56 mm.
- T20 section 9.3: ×4.5 iterations, ×18 trials, 4,393 against 2,106 to 0.66 s; noise 12–27 %. Section 9.5: 0.12°, 1.21°, 1.06 / 1.83 mm at 1.00 s, 16,000 against 12,340 (×1.30), ×3.3 in the last 0.3 s. Sections 2.2–2.3: −0.96 N·m, 10.7 mm, 31 mm, 10–12 mm; tendon of origin 12.6–12.9 mm on a 1 mm stub; +4.2 / +4.9 / +4.7 mm; means 5.7 / 9.9 / 13.0 mm; 0.80 / 0.82 of the line. Section 3.2: ECRL 30 % larger.
- `muscle/load-sharing.md`: BA/BL 1.62 and BR/BL 1.13 (derived from 0.672 / 0.416 and 0.471 / 0.416).
- NV3 section 2.4: biceps long −470 mmHg mean (−1,714 / +725). Section 3: 6 + 11 stations held at 60°, up to 29 mmHg, room to −14.4 ×, 0.887 N after 400 iterations at 110°, two-way −2.7 / +4.9 %, up to 1.1 mmHg.

**Chapter-number tests that pin a changed quote** (for the lead; not run here):
- `biomech_labs/tests/arm_part.rs`, `the_tendons_and_forces_the_anatomy_chapter_singles_out`: pins 0.0237 m in the test; the chapter now says 20.3 mm (the model's 0.0202871).
- `biomech_labs/tests/arm_catchup.rs`, `grip_strength_against_measurement_and_the_flexed_wrist`: pins 412.0; the chapter now says 406 N.
- Not changed, still stale and pinned (values not in any report): `arm_part` joint levers (45.57 mm, 323.8 N, 14.76 N·m and the table's other rows, 83.40 / −40.00 N·m); `arm.rs` weight curl (8.61 J; the lab's other readings); `interfaces_remesh.rs` 2,320 triangles (M1 read 2,346, T20's run 2,360); `joints.rs` real-elbow holding forces (261.3 / 322.7 / 317.1 N and 246.7 / 363.9 N; T20 read 169.8 N at 110°); `arm/scaling.md`'s table (`fit_to_person…`); the elbow-strength lab's steps (82.59 N·m etc.); whole-arm-1d's worked example (215.32 mm, 323.84 N).
- All of these were re-measured and re-pinned in Q1 (below).

## Q1 (the laboratories' chapter quotes re-pinned after passive round M1; `reports/quotes-q1.md`)

Measured on 2026-11-29 on `feature/accurate-arm-baseline` at `aabbb6aa` (M1, NV3, T20, W6 and R43a merged), release build, 45 W. Every number is the model's own output, read from the laboratory or the test, and is pinned by the test named. *Derived* marks this lane's arithmetic on those numbers. Values in brackets are what the chapter or the test held before.

**`muscle/whole-arm-1d.md`, "A worked example" and the whole-arm laboratory's steps** (`biomech_labs/tests/arm.rs`, `whole_arm_worked_example_and_steps_read_as_the_chapter_says`, new)
- Biceps long at 90°: path 314.90 mm; tendon slack length 203.85 mm (215.32); fibre 111.05 mm (derived); 0.9573 of optimal (0.8584); $f_l$ 0.9832 (0.8958); $f_p$ 0.00002 (0.0070; the arm's passive curve at 0.957, derived); force 352.70 N (323.84), 98 % of 358.71 N (derived); moment arm 45.57 mm; torque 16.07 N·m (14.76).
- At 30°: 1.279 of optimal (1.180), 229.4 N (320.3), 20.75 mm, 4.762 N·m (6.646); "about two thirds" and "under a third" (derived).
- Forearm −75°: 304.2 mm, 48.00 mm (unchanged). Shoulder forward 60°: 305.7 mm, 0.878 of optimal (0.779), 11.07 mm.

**`arm/anatomy.md`, "A worked example" and step 1** (`arm_part.rs`, `joint_levers_reproduces_the_worked_example`; the bar label in `joint_levers_compares_elbow_peaks_with_murray_2002` and `joint_levers_lays_its_chart_out_for_a_phone`)
- biceps long 45.57 mm, 352.7 N, 16.07 N·m (323.8, 14.76); brachioradialis 73.59 mm, 190.5 N, 14.02 N·m (194.5, 14.31); brachialis 26.82 mm, 825.2 N, 22.13 N·m (834.5, 22.38); triceps long −21.76 mm, 571.8 N, −12.44 N·m (573.1, −12.47). The three readings of the table's prose still hold (derived ratios 0.23, 0.63, 2.74, 0.48).
- Both sides, fully active: 83.37 and −38.30 N·m (83.40, −40.00). Bar label "45.6 mm, 16.07 N·m" (14.76).
- The medial head of triceps' tendon 20.3 mm (`the_tendons_and_forces_the_anatomy_chapter_singles_out`; 0.0203 m, was 0.0237).

**`muscle/whole-arm-1d.md`, "Try it: strength at each angle"** (`arm.rs`, `elbow_strength_steps_read_as_the_chapter_says`, new)
- At the men's size, 90°: bending 87.52 N·m, +2.16 SD (82.59, +1.77); straightening 48.72 N·m, −0.17 SD (47.80, −0.25).
- At the model's own size 68.18 N·m, 0.779 of it (64.58, 0.782); at 1.6 m 82.17 N·m (78.45).
- Shares at 15°: brachialis 36 %, biceps long 24 %, short 18 % (37, 23, 17). At 110°: brachialis 33 %, brachioradialis 23 %, biceps long 7 %, the short head among the smaller muscles (35, 24; both heads among the smaller).

**`muscle/whole-arm-1d.md`, "Try it: raising a weight" and "Check: the energy account"** (`arm.rs`, `weight_curl_gives_the_numbers_its_chapter_quotes`)
- Step 2: fibre work 10.88 J (8.61); stretch −0.36 J (−2.63); energy gained 10.17 J (7.90); damping 0.71 J; height 10.54 J. The account closes to 0.00002 J in 10.88 J.
- The passive curve at 1.2 of optimal: 0.3 % of $F_0$ against the published curve's 7 % (from `muscle/force-length.md`'s table, 0.0027 and 0.069).
- Step 3: at 20° brachialis 0.19 (0.04; newly pinned), biceps long 0.08 (0.03); in the lift biceps long 0.27 (0.20), brachioradialis 0.13; at 110° brachialis 0.16 (0.19), brachioradialis 0.11 (0.14), biceps long 0.10 (0.09).
- Step 4, no weight: 3.31 J (1.04); stretch −0.36 J (−2.63); damping 0.71 J (0.70); height 2.97 J.
- Step 5, 0.5 s: 11.60 J (9.32), 1.42 J, 0.47° (0.28), biceps long 0.54 (0.50).
- Step 6, stretching tendons: 0.02° (0.01), 10.93 J (8.86), 10.23 J (8.15).
- Step 7, 8.5 kg: 35.47 J (33.20), 0.02°; at the ceiling in the lift: brachialis 0.375 s (0.25), biceps long 0.16 s (never, peak 0.94; the assertion that it never reaches the ceiling became a pinned quote), short head 0.13 s (printed); brachialis ends at 0.52 (0.59); in 0.5 s the run stops at 0.02 s, 6.1 N·m short (2.1).

**`muscle/whole-arm-1d.md`, all seven joints** (`biomech_arm/tests/atlas_shoulder.rs`, `the_whole_arm_moves_a_held_kilogram_to_a_target_pose`, grasped hand, newly asserted): the radial wrist extensors' largest activations 0.19 (longus) and 0.12 (brevis) (0.13 to 0.15 before M1).

**`arm/scaling.md`** (`arm_part.rs`, `fit_to_person_reproduces_the_worked_example`, `fit_to_person_shows_each_persons_measurement_and_the_chapter_tables_hold`, `fit_to_person_steps_read_as_the_chapter_says`)
- Worked example: own size 71.61 and 36.55 N·m (68.24, 35.55); by hand 80.31 and 40.99 N·m (asserted; 76.53, 39.87); model 80.19 and 40.99 N·m (76.38, 39.86); ratios 1.025 and 0.658 (0.977, 0.640); "2.5 % harder" (derived).
- Holzbaur's five men driven as they drove: 0.93 and 0.74 (M1 section 6.2; as `muscle/whole-arm-1d.md` quotes them).
- Step 2: raising sideways 0.55 to 0.90 (0.54 to 0.87); pulling down 1.10 to 1.27 (1.11 to 1.29; newly pinned).
- Step 3: M4 81.62 N·m against M1 80.19, 1.018 (77.56, 76.38, 1.015); "1.8 %" (derived).
- Step 4: F5 81.62 N·m, 2.69 times (2.56). Step 5: one man's dot, M4's, above the model's point (two before).
- Step 6: M2 1.369 → 1.123 (1.303 → 1.068); means 1.162 → 1.028 (1.105 → 0.977).
- The men's table: M1 0.57 / 1.18 / 1.03 / 0.66 / 1.02 / 0.66; M2 0.90 / 1.23 / 1.37 / 0.83 / 1.02 / 0.84; M3 0.70 / 1.11 / 1.14 / 1.02 / 0.81 / 0.62; M4 0.55 / 1.10 / 0.99 / 0.61 / 1.06 / 0.96; M5 0.66 / 1.27 / 1.28 / 0.86 / 1.56 / 0.86; mean 0.68 / 1.18 / 1.16 / 0.80 / 1.09 / 0.79. Men above 1: bending 4 (3), straightening 1, M3 (0). The model errs one way for all five men in three columns (four before): it straightens more strongly than M3 by 2 %, and bends less strongly than M4 by under 1 %. Spreads 1.4 / 1.7 / 1.9 (unchanged).
- The women's table: F1 2.20 / 1.12; F2 1.51 / 0.94; F3 1.65 / 1.31; F4 1.73 / 1.20; F5 2.69 / 1.61.

**`arm/grasp.md`** (`arm_catchup.rs`, `grip_strength_as_the_grasp_chapter_quotes_it`, new; the measured checks stay in `grip_strength_against_measurement_and_the_flexed_wrist`)
- Strongest 406 N at −80° (412); 332 N with the wrist bent 40° toward the palm (328); 18 % weaker (derived; 20 % before), against 27 % measured: **the measured test fails** (window 20–30 %, kept).

**`solving/line-and-tissue.md`** (`arm_catchup.rs`, `beside_the_bodies_reproduces_the_worked_example`)
- At 110°: bodies 54.8 N·m (51.7), lines 12.4 N·m (12.6), 18.5 % (19.5 %; the lab's readout), holding 7.15 N·m. The lines' moment arms 17.7 (printed 17.8), 11.1 and 9.7 mm (newly pinned).
- At 20°: lines 2.3 N·m (2.4), bodies 28.5 N·m (31.2; newly pinned), 7 %.

**`joints/real-elbow.md`** (`joints.rs`, `the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`)
- Holding 2 kg: 169.8 N at 110°, 259.7 at 60°, 234.4 at 25° (261.3, 322.7, 317.1); over the bends 144.6 N (140°) to 272.9 N (40°) (246.7 to 363.9); 154 N at 10° (read, not pinned); seven to fourteen times the weight (twelve to twenty). The posterior bundle at 140°, holding: 8.59 % (8.49), printed 8.6 %.

**`interfaces/remeshing.md`** (`interfaces_remesh.rs`, `the_laboratory_reproduces_the_chapter`)
- Default: 2,360 triangles, 1,180 corners (2,320, 1,160); median edge 4.05 mm (4.07); longest 6.38 mm (9.04); 51.8°; 1.40 % under 20° (1.64); 2.66 mm (2.70); −3.12 % (−3.32); offset 0.138 mm (0.148). The atlas: 1,416, 48.22 mm (48.23), 53.1 % under 10° (53.0), 80.3 %, 16,860 mm². A 40 mm ball's sink between points 6.4 mm apart: 0.13 mm (derived; 0.26 mm at 9.0 mm).
- Free attachments: 0.31 % (0.32), the humerus patch −12 % (14 %). At 8 mm: 644 triangles (650), −11.4 % (−11.1), 4.77 mm (5.39). One iteration: 5,232, 3.09 mm, 24.8 % (5,210, 25.0 %). Ten: 2,266, 1.46 % (2,242, 1.78 %). At 3 mm: 4,162, −1.9 %, 2.14 mm (4,152, 2.40 mm). Steps 2, 4 (the count) and 5 are newly pinned.

**`accuracy/disagreements.md`, `arm/limits.md`**: the bent-wrist grip added as a failure against measurement (20 known on the merged model; the full count was not run again).

## From carpus round 5 (the wrist tests like for like; `reports/carpus-round5.md`)

No model value changed (the staged seat was adopted and reverted). For the book pass:

- **Wrist-strength chapter:** Delp's 12.2 N·m (SD 3.7) is the mean of each man's own peak, reached between 0° and 70° of flexion; the mean curve peaks at 11.1 N·m at 40° (Fig. 2). Any chapter that compares the model's 40° value with 12.2 should compare it with 11.1 (model 16.0 N·m, +1.35 SD).
- **"Why ulnar deviation is weak":** Delp's deviation trials were palm down and at three wrist angles only. In that posture the model gives 5.5 N·m at the neutral wrist against 9.1 (the earlier thumb-up sweep gave 7.2 at 20°).
- **`joints/fitting-to-ct.md`** (replaces joint round 20's second bullet): the re-seated carpus stays an option because, with it, FCU stays an ulnar deviator past 30° of ulnar deviation and the wrist loses its radial moment at full ulnar deviation (−1.25 N·m against the ten men's 1.4–12.4), not because of the flexion moment at 40° (that fails on both seats once compared like for like).
- **Glossary** (check `glossary/` first): **ensemble average**, the mean of several subjects' curves taken angle by angle, as against the mean of each subject's own peak.

## From carpus round 6 (FCU's lever through the pisiform; `reports/carpus-round6.md`)

No model value changed (the measured pisiform is staged). For the book pass:

- **`arm/carpus.md`, "The shape of the curve"** (line 146): the model's collapse "to −5 mm at 28°" is not anatomy. FCU's last span, from the pisiform to the hook of the hamate and the fifth metacarpal, shrinks from 10 mm to 1 mm by 28° of ulnar deviation and flips, because the pisiform rides on the proximal row. In 60 living wrists (the Brown carpal database) the pisiform's pole stays within 2 mm of its neutral 13.8 mm from the hook. With the pisiform turned as measured, FCU's lever stays 12–16 mm to 30° and does not cross zero; Loren's crossing at 21.4° is not reproduced by the path alone.
- **`arm/carpus.md`, the pisiform:** it is measured now. In the Brown database it turns 0.73° per degree of wrist flexion and 0.29° per degree of ulnar deviation, and hardly extends in ulnar deviation (−0.04°/°), where the row extends 0.63–0.70°/°; Moojen et al. 2001 (11 living wrists) agree. The model still carries it with the row (the measured coupling is an option, `pisiform-measured`).
- **The pisiform note in `arm.json`** printed its ligament span as "0.0 mm"; it reads 9.2 mm now. Any chapter that quoted the note should be checked.
- **Glossary** (check `glossary/` first): **pisohamate ligament** and **pisometacarpal ligament**, FCU's continuation beyond the pisiform to the hook of the hamate and the base of the fifth metacarpal; **attitude vector**, a rotation written as its axis times its angle, whose components the carpal kinematics studies report.

## From passive round M2 (like-for-like elbow strength, `pinter2010`, the extrapolation flag; `reports/passive-m2.md`)

No model value changed except the recorded measured range (`measured_to = 1.344`). For the book pass:

- **`muscle/whole-arm-1d.md`** (line 259) and **`accuracy/disagreements.md`** (line 93): Frey-Law at 15° is now compared like for like, less the model's relaxed moment, as Frey-Law subtracted each angle's relaxed torque. The model gives **27.9 N·m (29.0 as built), −2.11 SD** (−2.03 before). Other angles move by ≤ 0.09 SD (40° flexion −1.21; extension at 15° −0.04).
- **The same chapters, and `joints/passive-elbow.md` lines 180 and 213, and `arm/limits.md` line 50:** add the mapped-angle check, printed only. Frey-Law's set 15° is about a measured 35° in `pinter2010`'s Table 1, where the model is **−1.09 SD**; every Frey-Law point lies within 1.1 SD at the mapped angles (a judged transfer between postures).
- **New measured comparisons** (`atlas_arm.rs`), against `pinter2010`'s normalised torque at measured angles:
  - flexion fails at −2.08 SD (104°, horizontal adduction 44°) and agrees near extension (+0.64 at 32°);
  - extension fails at +3.27 SD (20°): the model's extension torque is nearly flat with angle (32.3 → 26.7 N·m from 20° to 116°), while living elbows rise to a peak at 50–60°.
- **`arm/grasp.md`** (line 65), **`joints/passive-elbow.md`** (line 181), **`accuracy/disagreements.md`** (line 129): the tenodesis test's thrown error is not the extrapolated curve. It comes at the fingers' open end (grasp 0°), where the extensors' knuckle pulley winds a full extra turn (extensor indicis l 1.23 → 2.01, +46 mm). With the fingers closed and the wrist flexed 60°, extensor indicis is at l 1.39–1.42, beyond the measured range and flagged, but in balance at 0.11 F0.
- **`joints/passive-elbow.md`** (line 130), **`muscle/force-length.md`** (line 86): the measured range is now recorded with the curve (l 1.344, 3.63 µm / 2.7 µm), and each pose beyond it prints a flag naming the muscle, the pose and its l. The committed 2 kg curl has brachioradialis beyond it in 12 of 35 frames, longest 1.407 at 19°.
- **The elbow-strength laboratory** (`biomech_labs`, `elbow_strength.rs`) still plots the model against Frey-Law unsubtracted. It should take `strength_less_relaxed`; its quotes would move by up to 1.1 N·m. **Done in L1** (it also took `Protocol::Elbow`, so its quotes moved further; section "L1").
- **Glossary** (check `glossary/` first): **set angle and measured angle**, the angle a dynamometer is set to, and the joint's angle measured during the contraction.

## W7 (book pass for carpus rounds 5 and 6, hand round H2i and passive round M2; `reports/book-w7.md`)

Written into the book on 2026-11-29. Every number below is quoted in a chapter and comes from a merged report; none was re-measured. "CR5" is `reports/carpus-round5.md`, "CR6" `reports/carpus-round6.md`, "H2i" `reports/hand-h2i.md`, "M2" `reports/passive-m2.md`. *Derived* marks this lane's arithmetic on reported numbers. No chapter-number test pins any of them yet; the measured test that prints each is named, so a later pass can pin the quote. The measured pisiform's numbers are CR6's runs of the staged option `pisiform-measured` (jr15 + P); carpus round 7's confirming run will replace them.

**`arm/carpus.md`** (FCU, pisiform, strength, CT, leaves out, summary rewritten)
- FCU's Garland lever +0.4 SD on jr15 (CR6 section 2.7, `atlas_forearm`, Garland's twelve levers).
- Pooled-lever table: sweep mean 13.3 mm, +0.03 SD (CR5 2.4, `carpus_round5::fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm`: 13.31); neutral 13.9 mm, −1.94 SD against Loren 23.0 (4.7, judged) (same test); flexion lever mean over ±60°, +0.50 SD against 11.56 (2.51) (CR6 2.3, `carpus_round6::fcu_flexion_lever_compared_with_loren_1996_and_the_pooled_measurements`), 12.8 mm *derived* (11.56 + 0.50 × 2.51 = 12.82); flexion lever at 0° and 20° within 0.33 SD (+0.01, −0.33; same test).
- FCU's tilting lever: 14.0 mm at 20° against Loren 5.4; −17.3 mm at 30°; crossing 27.3°, window 18.7–23.2° derived (CR6 2.4, `carpus_round6::fcu_deviation_lever_changes_sign_where_loren_1996_measured`); −25.4 mm at 40° (CR6 2.4 table, printed).
- The artefact: span 10.0 mm at 0°, 1.0 mm at 28°; ligament-span share +19.4 mm at 20°, −12.0 mm at 30° (CR6 2.4, scratch probe, not committed); Brown pole-to-hook 13.8 mm (SD 3.5), within 2 mm (CR6 1.2, summary).
- Brown database: 30 volunteers, 15 F and 15 M, 21–28 y for 20 recorded, 60 wrists; 438 positions within 70° / 40° (CR6 1.1).
- Pisiform coupling table: women / men / model 0.744 / 0.714 / 0.729; −0.080 / −0.000 / −0.040; 0.026 / 0.109 / 0.067; 0.211 / 0.366 / 0.289; row 0.694 / −0.625 / 0.025 / 0.309; Andreassen row 0.61 / −0.70 (CR6 1.1; `tools/research/cr6/pisiform_kinematics.py --check`; `models/arm/register/arm.toml`).
- Moojen: 11 wrists (7 M, 4 F, mean 32 y), 5° steps; 6 of 32 beyond 2 SD, up to 4.9 SD; 0 with P, largest +1.54; 15.8° at 20° radial against Moojen's 5.6° (CR6 1.1, 2.1, `carpus_round6::pisiform_turns_compared_with_moojen_2001_in_living_wrists`).
- With the measured pisiform: FCU 15.6 / 14.6 / 11.6 / 3.4 mm at 0 / 20 / 30 / 40° (CR6 2.4 table); pisohamate bins failing 6 of 12 committed, 4 with P; 3–7 mm shortening in ulnar deviation (CR6 2.2, `carpus_round6::the_pisohamate_span_keeps_its_length_as_in_the_brown_database`); FCU sarcomere length 1.94 against 1.70 µm, `lieber2002` 2.41 µm in 12 patients (CR6 2.5, `carpus_round5::fcu_sarcomere_length_at_full_wrist_flexion_compared_with_lieber_2002`).
- Atlas pisiform seat: Brown 7.4 (3.1) / 2.3 (1.6) mm; model 2.8 / −0.7 mm; 4.6 mm proximal, 3.0 mm radial (CR6 1.3, derived).
- Delp re-read: 10 men, 23–33 y; 12.2 (3.7) mean of peaks, 0–70°; mean curve 11.1 at 40°; limits 29° radial, 35° ulnar (CR5 1).
- Worked example: interval 8.49–13.73 N·m, half-width 2.62, SD = 2.62 × 3.162 / 2.262 = 3.66 (CR5 1; derived there).
- Tests (CR5 2.1–2.3, committed jr15): flexion at 40° 16.0 N·m, +1.35 SD (`atlas_forearm::wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean`); greatest ulnar 5.48, −1.83; neutral ulnar −1.65 (9.1, SD 2.2 judged); radial 10.57, −0.21 (`atlas_forearm::wrist_deviation_strength_compared_with_delp_1996_in_its_posture`); Table 1 3 of 6 (`atlas_forearm::wrist_deviation_moments_at_delp_1996_s_three_positions_lie_in_the_ten_men_s_ranges`); pronation limit 76.9°, 13° short; 24° radial.
- Fig. 2 table: model 6.0 (at −79) / 12.9 / 19.0 / 19.1 / 18.5 / 17.4 / 16.0 / 13.1 / 10.7; Delp 4.4 / 5.0 / 6.5 / 8.1 / 9.6 / 10.4 / 11.1 / 10.4 / 8.8 (CR5 2.1, printed by the flexion test).
- Table 1 on jr15: 2.32, 10.57, 5.48, 5.88, 4.27, 4.61 against 6.1 (2.0–11.9), 7.6 (4.4–10.4), 9.1 (5.9–11.9), 11.0 (7.9–15.3), 2.8 (2.3–7.3), 6.9 (1.4–12.4) (CR5 2.3). With P: greatest ulnar 8.46, −0.47 SD; neutral 6.28 inside; full-ulnar 8.46 and −1.86 outside; "70 % less than at neutral" (Delp, via CR6 2.6).
- CT: joint round 19's 14 / 3 / 10 of 18, 4.5 / 3.2 / 2.6 mm (unchanged); joint round 20 3 of 17, DRUJ 0.02 against 1.10–1.42 mm; re-seat 14 of 17, fails scaphoid–capitate and the lunate's two (CR5 2.6, `joint_round20`); distal row 0.5–0.6 mm beyond (CR5 section 5, from joint round 20); re-seat −1.25 N·m against 1.4–12.4 (CR5 2.3); with P, re-seat +2.14 SD at 20°, committed +1.96 (CR6 2.4, `carpus_round5::fcu_deviation_lever_compared_with_loren_1996_in_the_neutral_forearm` on the variants); flexion at 40° +1.67 against +1.35 (CR5 2.1).
- MC1 on the trapezium: 20 of 93 corners, 3.37 mm (jr15); 34, 3.92 mm (jr20) (H2i 2.4; CR6 section 6, `h2i_cmc_axes.py --contact`).
- Leaves out: the pisiform's slide 0.16 mm per degree (CR6 1.1).

**`arm/thumb.md`**
- Pinch SD scores −2.24 / −2.95 / −3.30; pads 14.2 mm apart before (H2i section 5, `hand_h2_grip::pinch_between_the_thumb_and_the_index_against_the_norms`).
- T-P3 9 of 10 failing before; T-P4 5,514 N², −1.95 before; T-P5 2,227 N², −1.89 before; `valerio2024` +2.7 to +10.4 SD (H2i section 5, the `hand_h2_grip` tests).
- Why the pinches fail: 56.9 N; +3.10 against +0.85 N·m (3.6×); ±10° limit; +4.96 against +2.97 (1.7×; 4.8× before); palmar 2.0×, key 1.6×; ED 33 of 33 N, EI 35 of 35 N; 5.3 → 7.2–9.7 N; restraint 2.7–10.4 SD (H2i section 6, by-coordinate diagnostics, printed).
- MC1 overlap 20 of 93, 3.37 mm; 2.7–4.1 mm over ±30°, 1.2 mm at +30° abduction (H2i 2.4).

**`accuracy/disagreements.md`**
- Counts: H2i 1,484 / 24 / 124 (H2i section 9); CR6 1,485 / 27 / 124 (CR6 8.1); M2 1,488 / 26 / 125 (M2 section 8); expected 29 on the merged tree, 28 against measurement (M2 section 8, "the base's 27 plus this round's 2"); the region split 11 / 2 / 3 / 1 / 9 / 2 *derived* from the three reports' lists.
- Wrist: the Delp and CR6 numbers above; extension across studies −1.62 SD (CR5 2.6); passive flexion moment 0.3 N·m against 0.8–2.0, 1.2 measured (`delp1996` via R30a; CR5 2.6, `atlas_forearm::wrist_strength_compared_with_measurements`).
- Elbow: Frey-Law 27.9 N·m, −2.11 SD (29.0, −2.03 as built; −1.84 before M1); relaxed moment 1.11 N·m; "about 28 N·m" shortfall; mapped 35°, −1.09, all within 1.1 (M2 1.2, 2.2, `atlas_arm::elbow_strength_compared_with_frey_law_2012`, which prints the mapped table).
- Pinter: 11 adults, 6 M 5 F, 22–44 y; flexion −2.08 at 104° (TH45), +0.64 at 32°; extension +3.27 at 20°, 32.3 → 26.7 N·m from 20° to 116°, peak 50–60° (M2 2.1, 2.3, `atlas_arm::elbow_flexion_torque_angle_shape_compared_with_pinter_2010`, `…_extension_…`).
- Tenodesis: 46 mm, l 1.23 → 2.01, 2π × 7.4 = 46.5 mm (M2 4.3, derived there); closed 1.39–1.42, 0.11 F0 (M2 3.3, 4.2; `grasp::the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest` prints the flags; the ignored `survey_the_finger_extensors_lengths_against_wrist_and_grasp` prints the lengths).
- Pinches and thumb: H2i's numbers above; 0.54 / 1.10 / 0.69 kg unrestrained; 8.1 mm; 41 mm against 39.2 (H2i summary, 5).

**`muscle/whole-arm-1d.md`**
- Lab step 1: 1.11 N·m at 15°, under 0.2 N·m from 65° on (M2 1.2: +0.14, −0.01, −0.10).
- Frey-Law tables (M2 1.2): flexion 27.9 / 44.9 / 64.6 / 68.8 / 55.8 (as built 29.0 / 45.7 / 64.8 / 68.8 / 55.7), −2.11 / −1.21 / +0.13 / +0.67 / −0.04 (−2.03 / −1.16 / +0.14 / +0.67 / −0.05); extension 39.8 / 42.6 / 44.5 / 45.4 / 43.6 (38.7 / 41.9 / 44.4 / 45.5 / 43.7), −0.04 / −0.54 / −0.61 / −0.45 / −0.17 (−0.13 / −0.59 / −0.62 / −0.45 / −0.16); relaxed moment +1.11 / +0.73 at 15° / 40°. 0.41 = 27.9 / 68.8 *derived*.
- Mapped angles: 15° → 35.0°, 40° → 52.0°; 41.7 N·m against 56.4, −1.09; all ten within 1.1 (M2 2.2). Pinter's 0.64 at 20° (M2 2.3, 0.639).
- Wrist table (CR5): 10.57 against 11 (2); 5.48 against 9.5 (2.2); 16.0 against 11.1 (3.66); −0.21, −1.83, +1.35; "about 19 N·m with the wrist bent back 20 to 40°" against 6.5–8.1 (CR5 2.1 table). Extension 6.2 against 7.1 (2.1) kept, labelled not re-read. Across studies extension −1.62, ulnar −0.70 (CR5 2.6); R26b's +1.14 and −0.51 kept, labelled.
- Summary: 2.11; within 1.1; 0.61.

**`joints/passive-elbow.md`**: measured range 1.344 (3.63 / 2.7 µm); brachioradialis 1.423, 52.8 N, 0.22 F0; operating length 1.42; curl 12 of 35 frames, 1.407 at 19.4° (M2 3.1–3.3; `passive_range` test over `elbow-curl.kenrun`); Frey-Law 1.11 N·m, 27.9 N·m, −2.11, mapped 35°, −1.09 (M2 1.2, 2.2).

**`arm/grasp.md`**: 15.8°; 46 mm, 1.23 → 2.01; 7.4 mm, 46.5 mm; least turn +45° and −45°; 1.39–1.42, 0.11 F0 (M2 4.2, 4.3).

**`arm/limits.md`**: the CR5, CR6 and M2 numbers above (11.1, 12.2, 16.0, +1.35, 5.48, 9.5 (2.2), −1.83, 3 of 6, 27°, 60 wrists, −1.62, 0.83, 0.45, 0.3 against 1.2; 27.9, 56.4 (13.5), −2.11, 35°, −1.09, −2.08, +3.27); the calibrated-values row −2.11.

**`accuracy/evidence.md`**: −2.03, −2.11 (M2 1.2); 1 mm span (CR6 summary).

**`solving/trust.md`**: dated note, 27.9 N·m, −2.11, within 0.61 (M2 1.2).

**`muscle/force-length.md`**: 1.344, 3.63 / 2.7 µm (M2 3.1).

**`joints/fitting-to-ct.md`**: 3 of 17, 14 of 17 (CR5 2.6). No number the chapter's own test (`joints_ct_fit.rs`) reads was changed; text was only added.

**Glossary**: artefact, confidence interval (2.262 for ten, from CR5), ensemble average, pass from a fault (`accuracy.md`); least turn, relaxed moment, set angle and measured angle (20° near the straight elbow: 15° → 35°, M2 2.2) (`muscle.md`); hook of the hamate, pisiform updated (`arm.md`).

## From lane LS1 (elbow flexor load sharing tested like for like; `reports/sharing-ls1.md`)

No model value changed. Every item is for **`muscle/load-sharing.md`**.

- **"The model's split is outside the windows"** (the paragraph after Naito's table). The comparison is now like for like (`tests/flexor_sharing.rs`).
  - **Posture:** Naito's, with the forearm's rotation held by its own muscles, as the subjects' was.
  - **Palm up, 7.2 N·m:** the line controller gives
    - **brachialis / long head 1.34** (window 0.30–1.20, fails);
    - **brachioradialis / long head 0.48** (window 0.04–0.58, passes);
    - short head / long head 0.18 (window 0.17–0.95, passes).
  - **Palm up, 4.8 N·m:** every ratio passes (1.29, 0.20, 0.42).
  - **Palm down:** both biceps heads and brachioradialis stay at the activation floor (0.01), and brachialis carries the hold (0.306). Measured, brachioradialis is at 22 %Max (LS1's reading of Fig. 4), so the sign test fails.
  - **The curl's figures:**
    - the committed recording gives 1.61 and 1.13 (the chapter says 1.62);
    - the line controller at the same posture gives 1.56 and 1.12;
    - the 2.15 and 1.47 are tissue round 20's.
- **Each muscle's activation (T2)** fails in 7 of 16 places. Palm up, every activation is 0.5–1.7 SD below Naito's means.
  - The model holds 7.2 N·m at 15.6 % of its own maximal flexion there (46.1 N·m).
  - The subjects' EMG was 35–48 %Max for the long head and brachialis.
  - So EMG %Max and activation are not one for one at low force (**judged**).
- **The elastography profile (T3).** Grinspan's posture; model scaled to 1.799 m and 84.7 kg; MVC 61.1 N·m.
  - Every muscle reads 0.33 at 10 % MVC and 0.50 at 15 %, as the chapter predicted.
  - Biceps fails at +3.6 SD. Brachialis fails at −1.5 and −1.6 SD.
- **"No simple power of activation can fix it":** add the measured mechanism's result, brachioradialis / long head:

  | Posture | Forearm held (the curl's rule) | Forearm balanced |
  |---|---|---|
  | Naito's | 1.02 | 0.48 |
  | The curl's end posture | 1.12 | 0.62 |

  - With the forearm balanced, no cost tried passes every window: Σa², Σa³, Σa⁴, Σ stress², Σ stress³, Σ force².
    - The higher powers fix brachialis and break brachioradialis.
    - The stress costs make the short head absurdly active. With the shoulder flexed it sits at l 0.556, with active fraction 0.14.
  - Palm down, every power-law cost silences brachioradialis, which would then supinate against pronator teres.
- **New evidence on criteria** (sources in `reference/sources/ls1.toml`):
  - `vanbolhuis1999` (n 7, full text): the squared costs and the pseudoinverse fit the directional tuning of elbow EMG best (r about 0.75), with brachialis and brachioradialis lumped.
  - `borzelli2013` (n 8): least Σa² over individual muscles explained R² 0.02 of 17 muscles' EMG.
  - The chapter's "The 1981 paper itself was not read" can say that no elbow validation of Σ stress³ was found (`crowninshield1981`, `prilutsky2002`: leg tasks only).
- **"Planned":** items 1–3 are built, and they fail with the numbers above. Rewrite the list as "Built", with the verdicts.
  - R35a's check of the forearm's turning is done (above).
  - Proposed for the tissue lane: balance the forearm in the curl's controller.
- **Glossary** (check `glossary/` first):
  - **activation floor:** the 0.01 the controller never asks below;
  - **balanced and held joint:** a joint held by the muscles, or by a support.

## L1 (laboratories: the elbow-strength lab like for like, and a new Delp-protocol wrist lab; `reports/labs-l1.md`)

Written on 2026-11-29 (**done**: in the book). Every number is a laboratory's own output on the committed model after carpus round 7 (joint round 15's carpal seat, the pisiform turning as measured on its Brown seat), measure profile, and is pinned by a chapter-quote test in `crates/biomech_labs/tests/arm.rs`. *Derived* marks arithmetic on those outputs. Measured values are the committed tables'.

**`muscle/whole-arm-1d.md`, "Try it: strength at each angle"** (`elbow_strength_steps_read_as_the_chapter_says`; the lab now drives `Protocol::Elbow` and subtracts the relaxed moment, as `atlas_arm::elbow_strength_compared_with_frey_law_2012` does)
- Step 1, 90°, at 1.801 m and 81.5 kg: bending 68.81 N·m, +0.68 SD against 60.3 (12.6); straightening 45.45 N·m, −0.45 SD against 50.7; relaxed moment −0.01 N·m (−0.0055). Before (old rule, after CR7): 87.66 (+2.17), 48.72 (−0.17).
- Step 2, 15°: bending 27.86 N·m, −2.11 SD against 56.4 (13.5); relaxed moment +1.10 N·m; held back by triceps' co-contraction 4.45 N·m; shortfall 28.5 N·m, more than 25 times the relaxed moment (*derived*: 56.4 − 27.86 = 28.54; 28.54 ÷ 1.10 = 25.9).
- Step 3, the model's own size (1.72 m, 65 kg): 53.86 N·m, 0.783 of 68.81 (before 68.28, 0.779); body mass alone 0.798 (*derived*, 65 ÷ 81.5).
- Step 4, 1.6 m and 81.5 kg: 65.34 N·m (before 82.28).
- Step 5, shares of the bending torque: at 15° brachialis 40 %, biceps long 27 %, biceps short 20 %; at 110° brachialis 42 %, brachioradialis 29 %, biceps long 9 %, biceps short among the smaller muscles (before 36 / 24 / 18 and 33 / 23 / 7 %).
- Re-measured after carpus round 7 with the test that prints them (`atlas_arm::elbow_strength_compared_with_frey_law_2012`), and changed in the book: the Frey-Law table's 90° flexion +0.67 → **+0.68 SD**, extension at 15° −0.04 → **−0.03 SD**, extension at 40° as built −0.59 → **−0.58**; the relaxed moment at 15° 1.11 → **1.10 N·m** (`muscle/whole-arm-1d.md` lines 263, 268, 269, 274; `accuracy/disagreements.md` line 139; `joints/passive-elbow.md` line 185). Other chapters quoting M2's +0.67 or 1.11 were not found.

**`arm/carpus.md`, "Try it: Delp's tests"** (`wrist_strength_steps_read_as_the_chapter_says`; the moments equal `atlas_forearm`'s three Delp tests, checked by `wrist_strength_shows_the_moments_of_the_models_delp_tests`; they agree with CR7's table in the same chapter)
- Step 1, thumb up, 40°: 17.06 N·m; SD 3.66 N·m (from Fig. 2's interval, derived in the lab as in the test); +1.63 SD; fails (1 SD allowed).
- Step 2: at −40° 18.74 N·m against the men's 6.5; the model's greatest bending moment 19.54 N·m at −41° (1° sweep) against the ten men's own greatest, 5.2 to 18.7 N·m, reached at 0° to 70° of flexion (`delp1996`); the model's greatest straightening moment 6.78 N·m at −29° against 3.4 to 9.4 N·m (printed, not tested).
- Step 3, palm down (pronation 76.9°), neutral: 6.66 N·m toward the little finger (5.9–11.9, inside; −1.11 SD in CR7's table) and 5.88 N·m toward the thumb (7.9–15.3, below every man).
- Step 4, 24° toward the thumb: 3.98 N·m (2.0–11.9, inside), 10.54 N·m (4.4–10.4, outside).
- Step 5, 35° toward the little finger: 7.94 N·m (2.3–7.3, outside) and −1.85 N·m (1.4–12.4, outside); 2 of 6 inside; honest failures (before CR7, 4.27 and 4.61 were inside from the fault).
- Step 6: greatest ulnar of the three positions 7.94, −0.71 SD (passes, of the wrong shape, judged as in CR6); greatest radial 10.54, −0.23 SD (passes, 1.5 SD allowed).
- BodyParts3D attribution: in both labs' summaries and source lists, and under the chapter's lab.


## CR7 — carpus round 7 (the measured pisiform adopted and re-seated; `reports/carpus-round7.md`)

**Model values changed.** The pisiform turns by its measured coupling (`pisiform_measured` on) and sits on the triquetrum where the Brown carpal database puts it (`carpus_seating_cr7.json`). Flexor carpi ulnaris's tendon slack length follows: 226.8 → 222.3 mm (humeral head), 166.7 → 162.1 mm (ulnar head). Every value below is old → new, measured on the final model; where the chapter was updated in this round it says **done**.

- **`arm/carpus.md`** (**done**): the pisiform's turns, seat, ligaments and slack option (new section "The pisiform's own motion and its seat"); FCU's tilting lever against Garland 13.4 (row) → 16.1 mm (+1.1 SD); the pooled table's model column 11.0 / 13.9 / 14.1 → 16.1 (+0.63 SD) / 16.7 / 12.5 mm (+0.37 SD, over 60° either way); FCU at 0° and 20° of ulnar deviation 13.9 / 14.0 → 16.7 / 15.4 mm (+2.12 SD, fails); no zero crossing (was 27.3°; 0.8 mm at 40°); the like-for-like strength table: 3.98 / 10.54 / 6.66 / 5.88 / 7.94 / −1.85 N·m, 2 of 6 inside (the row: 2.32 / 10.57 / 5.48 / 5.88 / 4.27 / 4.61, 3 of 6); greatest ulnar 7.94 N·m (−0.71 SD, was 5.48, −1.83); at neutral 6.66 (−1.11, was −1.65); flexion at 40° 17.06 N·m (+1.63 SD; 16.03, +1.35 on the row); CT carpal spaces 4 of 17 inside the corrected windows (3); pisiform–hamate 4.23 → 4.78 mm, triquetrum–pisiform 0.75 → 0.86 mm; "What this model leaves out" and the summary rewritten.
- **`arm/limits.md`** (**done**): new item 1a, the full-tilt Table 1 values as honest failures and FCU at 20° (+2.12 SD).
- **`accuracy/disagreements.md`** (**done**): four new wrist entries (Table 1 at full tilt, FCU at 20°, FCU's zero crossing, the pisohamate span). Its test count still needs the book pass: see the report's section 8 for this round's count.
- **`muscle/whole-arm-1d.md`** (**done**): whole-arm task "within 0.10°" → 0.09°; the slack-length run strays 14.6° → 13.8° and ends 3.8° → 2.1° off; the stretched-tendon run "within 0.06°" → 0.05°; the elbow-strength steps 87.52 → 87.66 N·m (+2.16 → +2.17 SD), 68.18 → 68.28, 82.17 → 82.28 N·m. **Not done:** the wrist strength paragraph (line 285 onwards) quotes the old thumb-up deviation sweep (7.0 N·m, 1.2 SD below); the like-for-like comparison is in `arm/carpus.md`. FCU's tilting lever there is **done** (13.3 → 16.1 mm).
- **`arm/scaling.md`** (**done**): 71.61 → 71.72, by hand 80.31 → 80.43, model 80.19 → 80.31 N·m, 1.025 → 1.027; M4 and F5 81.62 → 81.74; F5 2.69 → 2.70; step 6 1.369 → 1.371, 1.123 → 1.125, means 1.162 → 1.164 and 1.028 → 1.030; the men's table, wrist flexion column M1 1.02 → 1.04, M2 1.02 → 1.04, M3 0.81 → 0.82, M4 1.06 → 1.08, M5 1.56 → 1.59, mean 1.09 → 1.11; M4's elbow flexion 0.99 → 1.00; F1 2.20 → 2.21, F5 2.69 → 2.70.
- **`arm/anatomy.md`** (**done**): the positive side at 90°, 83.37 → 83.36 N·m.
- **`arm/nerves.md`** (**done**): the largest living-bed moment in the wrist motion 0.18 % → 0.14 % (three places); the largest strain beyond in situ 2.9 % → 2.8 %.
- **`solving/line-and-tissue.md`** (**done**): the line muscles' bending moment 12.4 → 12.6 N·m, their share 18.5 % → 18.7 %.
- **`joints/real-elbow.md`** (**done**): time steps 896 / 2,215 → 894 / 2,224 (2,224 after merging H2j's grasp fix, which had made it 2,200).
- **`joints/fitting-to-ct.md`** (not done): the seat the builder reads is `carpus_seating_cr7.json`, joint round 15's with the pisiform moved by carpus round 7; the pisiform–hamate space is now inside its corrected window.
- **`arm/thumb.md` or the H2 chapters** (not done; for H2j's lane): the first metacarpal's base sits 2.5 mm into the seated trapezium by the closest-surface rule (3.37 mm by H2i's vertex depth), and the Brown database puts it 5.9 mm towards the thumb, 4.4 mm dorsal and 1.2 mm proximal of where the model has it; its long axis is 29.6° from the database's mean direction.
- **Glossary** (check `glossary/` first): **slack length** of a ligament, the length below which it carries no force.

## H2k — hand round H2k (the thumb ray seated on the trapezium; `reports/hand-h2k.md`)

**Model values changed.** The first metacarpal and its phalanges are carried by the trapezium and sit 7.44 mm from where the capitate carried them (TM space 0.54 mm). The four long thumb tendons follow, so H1's wrist numbers move by hundredths of a newton-metre and the whole-arm runs by hundredths of a degree.

- **`arm/thumb.md`** (**done**): new section "The metacarpal on its trapezium"; the check table (a TM row; pinches 0.63 / 1.17 / 0.77 kg; T-P3 9 of 10 fail, 5.7 to 24.8 N; T-P4 6,821 N², −1.78 SD; T-P5 2,451 N², −1.84 SD; `valerio2024` 0.43 to 0.70 rad); the atlas posture's CMC rotation −9.7°; FE's head motion 35.6 / 16.8 mm, AA's 25.4 mm; "Why the pinches still fail" (MCP 2.91 / 0.81 N·m, CMC 4.89 / 2.12 N·m, the index 4.7 → 6.5 to 8.7 N); "What is next" (FPL's MCP break); leaves-out; summary.
- **`arm/carpus.md`** (**done**): Delp's three tests (17.0 N·m +1.60 SD; 7.89 −0.73; 6.71 −1.09; 10.48 −0.26), the bending curve row, Table 1 (4.04, 10.48, 6.71, 5.83, 7.89, −1.80) with the old column noted, L1's lab steps, the thumb's base (built), leaves-out (the other metacarpals; variants without the thumb's seat), summary.
- **`muscle/whole-arm-1d.md`** (**done**): ends within 0.07° (0.09), strays 0.40° (0.41); slack-length run strays 12.35° (13.8) and ends 1.2° off (2.1); stretched run 0.43°, 0.02°, 11.00 J, 0.39 J.
- **`joints/real-elbow.md`** (**done**): time steps 896 / 2,238 (894 / 2,224).
- **`arm/scaling.md`** (**done**): the men's wrist-flexion column M1–M5 1.02, 1.02, 0.81, 1.06, 1.57, mean 1.10 (1.04, 1.04, 0.82, 1.08, 1.59, 1.11); M4's extension 0.97 (0.96).
- **`accuracy/disagreements.md` and `arm/limits.md`** (not done): the full-ulnar Table 1 values now read 7.89 and −1.80 N·m (7.94, −1.85); the thumb's strength entries move to the seated metacarpal's numbers above; add the H2 continuity failure (FPL at the MCP, pre-existing) to the hand's count.
- **Wherever APL's Garland comparison is quoted** (check): APL's flexion lever 5.0 mm (−0.9 SD; was 7.4) and deviation lever −19.3 mm (+1.7 SD; was −22.2).
- **`joints/fitting-to-ct.md`** (not done): the seat the builder reads is now `carpus_seating_h2k.json`, carpus round 7's with the thumb ray's seat added.
- **Glossary** (check `glossary/` first): **carried by** (a bone placed by its neighbour's seat composed with its own place on it).

## H2l — hand round H2l (the flexors' pulleys at the knuckles, the CMC lever transform's centre, the variants' thumb seat; `reports/hand-h2l.md`)

**Model values changed.** Only arm.json's `hand` key: the staged hand's flexor paths (FPL held from 1.98 mm before its MCP to 20.40 mm beyond it; the 12 finger flexor slips to 0.59 of the proximal phalanx past the knuckle) and the thumb's CMC levers (the transform's centre at the midpoint of Crisco's axes). No H1 number moved.

- **`arm/thumb.md`** (**done**): new sections "The centre of the description" (the lever table: FPL +9.1 / −6.0, APB +18.0 / +12.9, OP +14.0 / −1.3, FPB superficial +19.4 / +6.2, AdP oblique +2.9 / −28.9, EPL −12.4 / −5.5 mm) and "The flexors' pulleys at the knuckles" (28°; 0.80 mm; 75–84°; 1.98, 15.72, 4.68, 20.40 mm; 0.506 of 40.3 mm; 0.59); the check table (a continuity row, 1,492 sweeps; pinches 0.47 / 0.48 / 0.71 kg, −2.47 / −3.06 / −3.29 SD; T-P3 7.7 to 48.7 N, 9 of 10 fail; T-P4 7,483 N², −1.70 SD; T-P5 3,141 N², 42.0 %, −1.69 SD); "Why the pinches still fail" (MCP +0.68 of +2.91 N·m, 4.3×; CMC +4.14 of +4.89 N·m, 1.2×; palmar 1.6×, key 1.2×); "What is next"; leaves-out (the pulleys as bodies); summary.
- **`accuracy/disagreements.md`** (**done**): H2k's and H2l's counts in "How many tests fail" (the merged model fails 32: 31 against measurement and the desktop check; elbow 7 with LS1's four); the wrist's H2k numbers (17.0 N·m +1.60 SD; 7.89 −0.73; 6.71 −1.09; radial −0.26; Table 1 7.89 and −1.80); the staged thumb's entries (the numbers above; `valerio2024` 0.43 to 0.70 rad, +3.3 to +11.6 SD).
- **`arm/limits.md`** (**done**): item 1 (17.0 N·m, 1.60 SD; 7.89, 0.73, 1.09); item 1a (7.89 and −1.80); the pulleys row; the hand row (pinches 0.5 to 0.7 kg; the derived CMC centre).
- **`arm/fingers.md`** (not done): where the knuckle's pulley points are described (10 mm before, 6 mm after), the finger flexors' point after the knuckle is now A2's distal edge, 0.59 of the proximal phalanx (`iruretagoiena2024a2us`).
- **`muscle/retinacula.md` or wherever the held wrap is explained** (check): a held cord's unrolled length must stay positive; where a model's points pass each other about the axis and the ends sit at different heights along it, the length jumps by twice the rise (the reason for H2l's fix).
- **`joints/fitting-to-ct.md`** (not done): the variants `carpus-ct-bias` and `pisiform-atlas-seat` read `carpus_seating_jr20_thumb.json` and `_jr15_thumb.json`, their seats with the default's thumb ray carried on their trapezia.
- **Glossary** (check first): **held pulley** (a tendon held at a joint at the distance of its moment arm, standing for a sheath's pulleys together).

## W8 (book pass for carpus round 7, hand rounds H2j, H2k and H2l, lane LS1 and lane L1; `reports/book-w8.md`)

Written into the book on 2026-11-29. Every number comes from a merged report; none was re-measured. "CR7" is `reports/carpus-round7.md`, "H2j", "H2k", "H2l" the hand reports, "LS1" `reports/sharing-ls1.md`. *Derived* marks this lane's arithmetic. No chapter-number test pins any of them; the test that prints each is named, so a later pass can pin it.

**`muscle/load-sharing.md`** (research update rewritten; check, leaves-out, summary)
- Curl: 1.61 and 1.13 from the recording's last frame (110.1°); 1.56 and 1.12 from the line controller at the same posture (LS1 summary 2, 3.2; `flexor_sharing::survey_what_sets_the_elbow_flexors_shares`, ignored).
- Naito's posture: supine −78.2°, prone +70°; 1.72 m, 65 kg (LS1 1.1, judged).
- T1–T3 table: palm up 4.8 N·m 1.29 / 0.20 / 0.42 / 0.32 against 0.36–1.80 / 0.06–1.19 / 0–0.89 / 0–0.80; 7.2 N·m 1.34 / 0.18 / 0.48 / 0.36 against 0.30–1.20 / 0.17–0.95 / 0.04–0.58 / 0.07–0.76; palm down BA/BL 20–31, BR/BL 1.00 against 14 and 5.4, 4.1 and 2.8; T2 7 of 16, 0.5–1.7 SD low, BR −2.33; T3 0.33 / 0.50 against biceps 0.05 (0.08) / 0.15 (0.16), BR 0.43 (0.26) / 0.82 (0.29), BA 0.86 (0.34) / 1.03 (0.34), biceps +3.6 SD (LS1 summary 1, 2.1, 2.2; the four `flexor_sharing` tests).
- Prone bars read by LS1: BL 7.8 ± 6.0, BS 5.1 ± 6.7, BA 42.4 ± 15.5, BR 22 ± 9 % (LS1 1.2). Grinspan: 1.799 m, 84.7 kg, MVC 61.1 N·m (LS1 1.1).
- Elbow angle: BA/BL 1.14 / 1.16 at 30 / 60° against 0.89; BR/BL 0.68 at 15° nearer neutral (LS1 3.2, survey).
- T2 amplitude: 15.6 % of 46.1 N·m; EMG 35–48 % (LS1 2.1).
- Held / balanced table: Naito palm up BR/BL 1.02 / 0.48, BA/BL 1.64 / 1.34; curl end posture BR/BL 1.12 / 0.62, BA/BL 1.56 / 1.29 (LS1 3.2, survey).
- Levers: BR +10.6, BL −3.8 mm supine; BR −10.0, BL −10.7 mm prone; PT 0.235 activation; floor −0.15 N·m; BR 0.034 with it cancelled (LS1 3.2, 3.3).
- Capacity table: BL 12.9 N·m 26 %, l 0.735, 0.755; BS 1.6, 3 %, 0.556, 0.141; BA 21.9, 44 %, 0.923, 0.944; BR 13.1, 26 %, 1.083, 0.971 (LS1 3.1). Peaks 46.1 / 28.2 / 76.9 mm against 47 ± 4 / 26 ± 3 / 77 ± 7 (LS1 3.1).
- Cost table: as LS1 3.4. Measured BS/BL 0.58 and BA/BL 0.85 (LS1 3.4; derived from Naito's regressions 23.8 / 41.3 and 35.0 / 41.3).
- Evidence: `vanbolhuis1999` n 7, 20 N, 16 directions, r about 0.75; `borzelli2013` 9 people (5 M, 4 F; 8 analysed), R² 0.02 ± 0.20 against 0.65 (LS1 4; registry notes).

**`accuracy/disagreements.md`**
- New elbow entry for LS1's four tests (numbers above); elbow summary.
- CT: 4 of 17 (3 before CR7); the re-seat's FCU check now failed by the committed model too (+2.12 SD, CR7 3.3), not re-judged since (no report does).
- T-F2 palmar 37.7 N (H2j section 2 table), +2.4 SD *derived* ((37.7 − 27.9) / 4.1 = 2.39); index spread 21.7 N, −0.37 SD (H2j section 2 table). Ignored tests 126 (H2l section 5).
- Across studies −1.56 SD extension, +1.29 flexion; Holzbaur flexion 0.85 (H2k section 5).

**`arm/limits.md`**: across studies −1.56, Holzbaur 0.85 (H2k 5); new group 8 (LS1 numbers above); eight groups; tenodesis passing in the summary.

**`arm/carpus.md`**: the re-seat's staging after CR7 (+2.12, CR7 3.3); the variants' thumb seat 0.54 mm (H2l section 3).

**`joints/fitting-to-ct.md`**: 4 of 17 (CR7 3.3); the seat files `carpus_seating_h2k.json`, `_jr20_thumb.json`, `_jr15_thumb.json` (H2k 1.2, H2l 3; `models/arm/spec.toml`, `variants.toml`). No number `joints_ct_fit.rs` reads was changed.

**`muscle/whole-arm-1d.md`** (wrist strength)
- APL 5.0 mm against 6.8 (1.9), 19.3 against 23.6 (2.5); was 7.4 and 22.2 (H2k section 5).
- Table: 10.48 (−0.26), 7.89 (−0.73), 6.71 (−1.09), 17.0 (+1.60) (H2k section 5; `atlas_forearm` Delp tests); the row's 5.48 (−1.83), 16.0 (+1.35) kept as history (CR5).
- Across studies −1.56 / +1.29 / +0.12 / −0.47 (H2k 5; `wrist_strength_compared_with_every_isometric_study_of_men`); Holzbaur flexion 0.85 (H2k 5), extension 0.45 kept, labelled an earlier round.

**`arm/fingers.md`**
- CT table: man 0.5, women 0.25 each; mean moved ≤ 1.0 mm and 2.3°; scale 1.0745; index 46.1 / 24.6 / 20.7 mm (H2j section 2; H2j's book-pass entry for the 20.7).
- Pulley ends: 0.4–4.2 mm at 71–84° (H2l 1, summary); A2 far edge 16.2 (1.8) of 39.5 (5.5) mm, 0.59 (H2l 1.3); 10 mm judged before the knuckle (H2l 1.3); 1,492 sweeps, 85 breaks before (H2l 1.5; `hand_h2k::every_hand_path_is_continuous_over_every_joint_it_crosses`).
- T-F2 palmar 37.7 N, +2.4 *derived*; spread 21.7 N, −0.37 SD (H2j 2).

**`muscle/retinacula.md`** (new section "When a held tendon's ends pass each other"): F = 8.19 − 16.63 q mm, 0.4925 rad = 28.2°, rise 0.40 mm, jump 0.80 mm (H2l 1.1); 1.98 and 20.40 mm (H2l 1.4); 1,492 sweeps, 85 breaks (H2l 1.5).

**`accuracy/evidence.md`**: the load-sharing case (1.62 *derived* from tissue round 20's activations; 0.85; 1.34 against 0.30–1.20; 0.48 → 1.02, LS1 3.2); the pisiform seat (+2.12, CR7 3.3); H2k's thumb (2.5 mm, H2k summary); spread 21.7 N, −0.37 (H2j 2).

**`solving/trust.md`**: one sentence on the split (LS1's four tests; Frey-Law at 90°, +0.68 SD, L1).

**Glossary**: activation floor, balanced joint, held joint (`muscle.md`); sexes weighted equally (`accuracy.md`); carried by, A2 pulley (`arm.md`); held pulley and sesamoid extended.

## H2m — hand round H2m (the bent-wrist grip like for like; what gives way in the thumb's pinches; `reports/hand-h2m.md`)

**Model values changed.** Only arm.json's `hand` key: the thumb CMC's ranges (flexion −32.45 to +35.47°, abduction −43.16 to +28.74°) and two-sided passive laws (walls 29.38 / −25.78° and 23.355 / −38.16°), and with them the thenar muscles' slack lengths. No H1 number moved.

- **`arm/grasp.md`** (**done**): "Grip strength" (men and women; 386 N at 35° of extension, −0.12 SD; 406 N at 80°); new "The wrist bent toward the palm" (the table: Bhardwaj 46 % at 30°, model 6 %; Mogk and Keir 46 / 41 / 44 % at 45°, model 13 %; Caumes 33 %); "Why the model loses so little" (FDP 34 N, FDS 31 and 9 N, extensors 1 N, interossei 69 N at every angle; M1's ±6 N; held wrist 307 N, −0.14 SD, 266 N at 45°, peak at 45° of extension). Step 3 of the laboratory's walk-through still reads 332 and 406 N, unchanged and true.
- **`arm/thumb.md`** (**done**): the ranges table (per direction, women's and men's values); the check table (pinches 0.57 / 0.85 / 0.71 kg, −2.43 / −2.90 / −3.29 SD; T-P3 5.8 to 43.9 N; T-P4 7,849 N², −1.65 SD; T-P5 3,169 N², 40.4 %, −1.68 SD; `valerio2024` 0.44 to 0.78 rad, +3.0 to +13.3 SD); "The joint's own restraint" (0.44 to 0.78 rad; new "Each direction apart", "What gives way without it", "What holds it in the model": 1.5 N tip unrestrained, 1.9 N·m for a key pinch, 2.1 N·m tip on the halved ranges, Cooney 28 (13)°); "What is next". "Why the pinches still fail" items 1 and 2 (+0.61 of +3.03 N·m, 5.0×; FPB at 0.2–0.6 of optimal, about 1.2 N·m at optimal; +3.52 of +5.01, 1.4×) and "What is next" (**done**). **Check:** the chapter's summary and any later H2l pinch figures (0.47 / 0.48 / 0.71 kg).
- **`accuracy/disagreements.md`** (**done**): the bent-wrist grip's entry rewritten (two tests; causes); the H2m count line. **Check:** the staged thumb's entries still carry H2l's pinch numbers (now 0.57 / 0.85 / 0.71 kg) and `valerio2024`'s 0.43 to 0.70 rad (now 0.44 to 0.78).
- **`arm/limits.md`** (**done**): group 6's grip sentence (6 % braced at 30°, 13 % held at 45°, against 46 and 44 %). **Check:** the hand row's pinch range (0.5 to 0.7 kg → 0.6 to 0.9 kg).
- **Glossary** (check first): **collapse motion** (a way a balanced chain can give, along which no muscle lengthens while the load does work: no activation can hold it); **braced and held wrist** (the grip with the wrist's balance left out, as a splint holds it, or held by the muscles alone).
- **Book pass W9 (done, 2 December 2026):** glossary *collapse motion*, *braced and held wrist*. The three checks: the thumb's summary, the staged thumb's entries and the limits hand row carry H2q/H2w's numbers, current.

## H2n — hand round H2n (the thenar muscles' fibre lengths; the thumb MCP's sideways axis, levers and restraint; `reports/hand-h2n.md`)

**Model values changed.** Only arm.json's `hand` key: six thenar optimal fibre lengths (FPB superficial 49.6 → 58.4, deep 23.0 → 27.1, APB 49.7 → 50.9, OP 29.9 → 42.2, AdP oblique 30.7 → 36.7, transverse 40.8 → 48.8 mm) and with them their slack lengths. No H1 number moved.

- **`arm/thumb.md`** (**done**): the check table (pinches 0.60 / 1.07 / 0.71 kg, −2.41 / −2.80 / −3.29 SD, the palmar's abduction yielding 22.6°; T-P3 6.5 to 35.7 N, 10 of 10 fail; T-P4 7,793 N², −1.66 SD; T-P5 3,517 N², 45.1 %, −1.61 SD); "What gives way without it" (3.5 N tip unrestrained); new "The short muscles' fibre lengths" (the table; deep head 0.34–0.43, superficial 0.64–0.70, OP 0.73–0.75, APB 0.68–0.76; tip 0.57 → 0.60, palmar 0.85 → 1.07 kg) and "The knuckle's sideways axis" (Wu's re-plot: 11.0 / 8.7 mm at 0°, 8.7 / 6.3 at 10° of abduction, the model's 10.4 / 8.6; Cooney's 19 (8.8)°; the UCL's 2.3 N·m; the contact 65° off the pad, 53 → 16 mm/N); "Why the pinches still fail" items 1 and 2 (+0.71 of +3.03, 4.3×; +4.23 of +5.01, 1.2×); "What is next"; "What this model leaves out"; the summary.
- **`accuracy/disagreements.md`** (**done**): the staged hand's pinch entry (H2n's numbers and cause), T-P3 (0 of 10), T-P4 and T-P5, `valerio2024` (0.44 to 0.78 rad, +3.0 to +13.3 SD, H2m's numbers carried); the hand's summary line (0.6 to 1.1 kg). **Check:** the H2n count line (added with the workspace numbers).
- **`arm/limits.md`** (**done**): the hand row's pinch range (0.6 to 1.1 kg).
- **`arm/fingers.md`** (checked): no quote of the thenar fibre lengths; nothing to change.
- **Glossary** (check first): **operating length** (where on its force–length curve a muscle works in a given posture; for the hand's small muscles the model sets it by a chosen rule, the middle of one joint's range).
- **Book pass W9 (done, 2 December 2026):** *operating length* already in the glossary (muscle.md).

## H2o — hand round H2o (every small hand muscle on 2.7 µm; the pulp pinch at one study's measured posture; `reports/hand-h2o.md`)

**Model values changed.** Only arm.json's `hand` key: the fibre lengths and PCSAs of the interossei, the lumbricals and ADM; FDM's PCSA; and the PCSAs of APB, OP and both FPB heads (report section 1.3). The slack lengths follow. No H1 number moved.

- **`arm/fingers.md`** (**done**):
  - new paragraph "One sarcomere length for every muscle";
  - the worked example (0.611, 0.517, 0.95 cm², about 56 N; lumbrical 0.138 cm²);
  - T-F2's distal row (24.3 N, −0.0 SD) and its note.
- **`arm/thumb.md`** (**done**):
  - "What the norms' pinches are" and "One study's posture for the pulp pinch" (Goislard's table; at most 0.74 SD of change; CMC 14.4°);
  - Nataraj's intercepts noted;
  - the check table (tip 0.24 kg, −2.58 SD; palmar 0.80 kg, −2.92 SD, marked unlike; key 0.71; T-P3 6.0 to 52.4 N, 0 of 10 counted; T-P4 7,218 N², −1.73 SD; T-P5 3,274 N², 45.4 %, −1.66 SD);
  - new section "The pulp pinch at a measured posture" (74.9 / 29.3 / 40.3 / 12.3 mm per newton against Goislard's derived 73.5 / 37.0 / 25.7 / 9.7; 2.29 against 0.91 N·m; FPB deep 0.64);
  - "What is next" and the summary.
  - **Check:** "Why the pinches still fail" item 1 still quotes the old posture's numbers (3.03 / 0.71 N·m, 65°), as H2n's. They now describe the palmar and key pinches' kind of posture, not the tip pinch's; a later pass may relabel them.
- **`arm/grasp.md`** (**done**): two items under "What this model leaves out": the thumb at the measured posture (0.24 kg), and H1's lumped interossei at 6.71 cm² against H2's 9.20 cm².
- **`arm/limits.md`** (**done**): the hand row's pinch range (0.24 to 0.80 kg).
- **`accuracy/disagreements.md`** (**done**): the pinch entry (H2o's posture and numbers; the 2-point and 3-point norms); T-P3, T-P4 and T-P5; the hand summary line; the H2o count line.
- **Glossary** (check first):
  - **sarcomere length** (as normalisation);
  - **three-jaw chuck**;
  - **pulp pinch**.
- **Book pass W9 (done, 2 December 2026):** glossary *three-jaw chuck*, *pulp pinch*; *sarcomere length* is in the glossary as *sarcomere-length normalisation*. The item-1 check was settled by H2p's note.

## From neurovascular round 4 (`reports/neurovascular-volume-4.md`)

**Already written by the lane** (re-measured; `crates/biomech_labs/tests/arm_nerves.rs` pins the nerves chapter's
quotes, 3/3 pass): `arm/nerves.md`, `arm/vessels.md`, `arm/limits.md`, `accuracy/disagreements.md` (the Mihata entry),
`accuracy/evidence.md` (the opened-bed paragraph).

- **Nerves chapter:** the groove's entry (24 mm above the axis, `przyklenk2024` M3) and the tunnel as a roof station
  (`munro2024` 32.1 ± 4.8 mm; the model's 30.7 mm straight); worked example 15.3 mm, 738 mm, 2.07 %; lab steps 2.07 %, 8.01 %,
  7.78 and 1.37 mm, 2.19 %; Mihata 6.84 % (passes; was 6.39), wrist 0.08 % (fails), the segments' glide 0.10–0.14 mm
  against 1.9–5.4 (fails, new row); novak 7.78 and 1.37 mm; frictionless median 3.98 mm; the cadaver ulnar 2.40 N,
  0.97 %; the no-slide bound 47.45 → 56.90 mm (21.0 %); the radius sensitivity 6.54 / 8.23 %; the staged waviness
  10.18 %; the living wrist moment 0.16 %; `wright2001` 5.09 mm at the groove's entry.
- **Still to do (book pass):** `accuracy/disagreements.md`'s counts (the nerves' two failures are now Mihata's wrist
  strain and its segments' glide, both wrist; the elbow's passes) once the next full count is taken; the glossary
  (check `glossary/` first): **roof station**, **retrocondylar groove**, **re-base** (a vein channel's room measured
  afresh).
- **Vessels chapter** (`arm/vessels.md`, written by the lane): the sweep's paragraph and the leaves-out bullet. The
  sweep reaches 90° (not 110°); no room below nought (the radial vein's −14.4 × at 60° is now 0.00); held at rest 2
  brachial and 7 forearm cross-sections at 60°, 3 and 11 at 90°; the lateral brachial vein +3.1 mm from the humerus at
  90° (`salihov2022`, the artery +1.7 mm); the push opens held rooms by up to 17 % (60°) and 72 % (90°); 120° failed to
  converge.
- **Book pass W9 (done, 2 December 2026):** disagreements' nerves count (Mihata's wrist strain and glide; the elbow's passes) is current, and its summary now says so; glossary *roof station*, *retrocondylar groove*. *Re-base* is not used in any chapter, so not added.

## H2p — hand round H2p (the three-jaw chuck like for like; H1's interossei on H2's rule; the thumb MCP's sideways range; `reports/hand-h2p.md`)

**Model values changed.**
- `[grasp].intrinsic`: PCSA 6.71 → 9.20 cm², fibre 25 → 32.0 mm, peak 394 → 540 N.
- `[hand.thumb].mcp_abduction_deg`: ±10° → −15.6 / +18.7°.
- The palmar pinch test is now a three-jaw chuck.
- H1's numbers moved wherever a weight is held in the grasp.

- **`arm/grasp.md`** (**done**):
  - the worked example (FDS 15.7, FDP 36.1, interossei 19.4 N; 52 N, 2.6 N/N);
  - the lab steps (392, 360 and 434 N; 4.4 N/N);
  - the grip check (415 N, +0.10 SD; 434 N);
  - the wrist table (mogk 12 %) and the held-wrist grip (335 / 294 N);
  - the curl paragraph (25–115 N, interossei 10–45 N, wrist 161 N, elbow 472 N; margin 1.59, hold 1.73–1.74, 0.022°);
  - the grip law's 2 kg (FDS 21.5, FDP 49.5, interossei 26.5 N; 3.6 N/N, the squeeze test now passing);
  - "What this model leaves out" (the lump on H2's rule; the thumb 0.21 kg) and the summary.
  - **Check:** "Why the model loses so little" keeps the flexors' 34 / 31 / 9 N split of the 74 N fall. The fall is unchanged (434 − 360), but the split was not re-printed this round.
- **`arm/thumb.md`** (**done**):
  - the ranges table (the MCP's sideways row) and "What the norms' pinches are";
  - Goislard's paragraph (0.45 SD, CMC 12.2°, MCP 17.3°);
  - "Posing the key pinch" (Cooney's lateral CMC; Nataraj moved to a note) and the gauge-jaws paragraph;
  - new "The three-jaw chuck" (posture table, 56.9 mm, 0.67 kg, 0.64–1.42 kg);
  - the check table (tip 0.21 kg; palmar the chuck; the path check failing) and the H2n "range" bullet;
  - the pulp-pinch section's new bullet (2.0 N, 52°, 35.8 mm/N, +0.81 / +0.91 N·m, 3.4 N) and the note to "Why the pinches still fail" item 1;
  - "What is next" (the chuck, the sideways range by direction, the path break) and the summary.
- **`arm/fingers.md`** (**done**): new paragraph "The same rule in the default hand"; the path check row (2 breaks, fails).
- **`arm/limits.md`** (**done**): the hand row's pinches (0.21 to 0.71 kg; the palmar a chuck).
- **`muscle/whole-arm-1d.md`** (**done**): the held kilogram's quotes (0.05°, 0.35°; ECRL / ECRB 0.16 / 0.10; the slack-length run 11.72° and 0.48°; the stretching run 0.44° and 0.01°).
- **`accuracy/disagreements.md`** (**done**):
  - the H2p count line (1,508 / 33 / 128: 31 against measurement, one construction check, the desktop) and the hand's count (8);
  - the squeeze entry (passes, and why it counts);
  - the pinches entry (H2p's chuck and tip; the test's new name);
  - a new entry for the staged hand's paths, and the summary's hand line.
- **`joints/real-elbow.md`** (**to do**). It is left to the book lane because lane LG1 is editing the elbow chapters. `real_elbow.rs` holds the new values, with H2p and LG1 merged:
  - the curl table: hinged 897 steps; real elbow 10.902 J, 2,205 steps;
  - "deepest overlap 22.3 %";
  - "peaks at 404 N … 381 N … 36 N … 20.6 times", holding 169 N, 8.6 times;
  - the energy table: 10.902, 10.192 and 10.192 J;
  - "2.1 mJ … 15.8 mJ";
  - the summary's "up to 404 N".
- **`joints/passive-elbow.md`** (**to do**, same reason): "407 N at the peak" → 404 N.
- **Glossary** (check first): **three-jaw chuck** (now built); **model-own pin**.
- **Book pass W9 (done, 2 December 2026):** real-elbow's and passive-elbow's quotes were re-written by Q2, E2, E4 and T24 since; passive-elbow's "407 N" kept as M1's before/after and the present 438 N added. Glossary *three-jaw chuck*, *model-own pin*.

## LG1 — elbow ligament round LG1 (the anterior bundle on measured values; `reports/ligaments-lg1.md`)

**Model values changed.** The anterior bundle: stiffness 72.3 → 42.7 N/mm (both models; 36.15 → 21.35 per line band), footprints 32.3 / 187.6 → 25.0 / 95.1 mm² (the line model's origin disc too), origin ring 11.7 ± 1.4 → 12.3 ± 1.9 mm (same point picked); failure strain 8.7 → 8.2 % (labs too); the bodies' window 7–10 → 4–7 %; PB footprints 18.7 / 10.8 → 20.0 / 13.4 mm²; LUCL insertion 14.77 → 12.6 mm; seated fan failure 9.4 → 8.9 %. Cartilage register only: schenck1994 for loy2018. The tissue arm is unchanged.

- **`joints/ligaments-3d.md`** (**done**): origin (two series pooled), the two bands (three series, sexes weighted equally, 2.1 mm apart), slack table (posterior band 23.36 mm), stiffness and its caveats, failure (pooled 8.2 %), worked example (21.761 / 20.403 mm, 6.66 %, 15.9 N, 81 %; ±0.5 mm: 9.34 % / 26.9 N / 114 %, 4.11 % / 6.3 N / 50 %), lab steps 1–4, lengths table (within 0.23 mm), the strain at full bend (133°, 10.2 %), leaves-out, summary.
- **`joints/real-elbow.md`** (**done**): worked example (3.09°, 11.75 %, 13.7 mm, 38.1 N, 1.82 N·m, 91 %, 143 %); lab steps 1–7; the hinge table (3.58/0.40, 4.12/1.06; 3.02/0.71, 2.31/0.56, 0.64; 2.89/0.60, 2.72/0.60) and 6.7°; laxity table (3.52/3.09/2.69/1.99; −3.82/−3.68/−3.33/−3.07; mean 2.82°); the gap calibration (1.99 / 3.09 / 2.84 / 3.49°); the stiffness check (1.92/2.69/3.34/3.95°, 0.74, 1.29–0.65, 1.59 N·m/°, now failing Roth's first group); the cut table (26.0 / 9.9 / 5.5 / 2.2°); without the radial head (9.2 / 7.4 / 6.1 / 5.2°); the strain table and "Against the failure strain: a failure" with the sensitivity; the end of the bend (136°, 140°, 8.3 %, 8.6 % beyond); overlaps (6.6 / 11.2 / 12.3 / 22.8 %); pressure (161–169 N, 1.37–1.42 MPa, 268–275 mm²; ulna 1.09 MPa over 35 mm²; 2.9° tip); the curl (2,198 steps, 169 N, 8.6×, 2.1 / 15.9 mJ; the lab 169 / 259 / 234 N, 144–273 N); leaves-out; summary. The seated-rig table's Roth row (1.13, now a failure; 1.37 before) and Solitro row (1.50 intact; 1.81 before) (**done**).
- **`joints/balance.md`** (**done**): second worked example (12.6 %, beyond the mark), lab steps 1–4 and 7 (1.49 / 1.94°, 10 steps, 3.09°, 38.1 + 1.8 N, 17.1 N; the log −2.7 → −10.2; 4.53°, 1.44°, 62.5 / 19.1 N; −3.68°, 38.6 N; 1.99 / 2.84 / 3.49°, 0.85°), the intact joint (−0.64 SD), the cut joint (9.9°).
- **`joints/contact.md`** (**done**): "Against other models' numbers" (schenck1994's 0.8 MPa, ν 0.07, 1.14 mm, via sverrisdottir2019) and "Time" (the settled values, the drainage time, the short-time regime).
- **`accuracy/disagreements.md` and `arm/limits.md`** (not done): add the four new honest failures (the line elbow's medial strain under 2 N·m, 150 % of 8.2 %; the lab's Roth slope beyond 2 N·m, 1.59 N·m/°; the lab's posterior bundle holding 2 kg at 139–140°, 8.35–8.60 %; the seated Roth rig's intact secant with the slides free, 1.13 against 1.25–1.42) to the elbow's count; the anterior bundle's stiffness is now measured (derived), the footprints pooled.
- **`muscle/ligaments.md`** (check): its tie of 72.3 N/mm is a published model's value used for teaching; a sentence could say the arm now uses the measured 42.7 N/mm.
- **`accuracy/evidence.md`** (check): the anterior bundle is a new case of a fault pass made honest (the second-hand stiffness passed the failure check by 3 %; the measured mean fails it).
- **Glossary** (check first): **derived stiffness** (a structural stiffness from a measured tissue modulus times a section over a length, when the section is not the study's).
- **Book pass W9 (done, 2 December 2026):** disagreements: a new entry for the anterior bundle's three failing tests and the seated Roth rig; limits item 5 rewritten (LG1's numbers); ligaments.md: the arm's 42.7 N/mm, the 72.3 kept as a teaching value; evidence: the bundle as a fault pass made honest; glossary *derived stiffness*.

## Own-mesh stage 3 (the mean bones in the arm, staged; `reports/ownmesh-stage3.md`)

**Model values changed: none in the default.** The variant `mean-bones` is staged.

- **`arm/bone-shapes.md`** (**done**):
  - "What stage 3 will do" is replaced by "Stage 3: the mean bones in the arm, staged";
  - the owner's two choices; the balanced humerus 321.3 against 323.5 mm; 321.7 against 321.8 ± 33.7 mm; span 27.09 against 27.33 ± 1.57 mm;
  - the head 24.4 against 22.9 mm, moved 2.0 mm; flexion 15.6°; the residual 0.02–0.04 mm; the seat 0.95 mm and 1.1° against 2.48 mm and 6.2°;
  - 22 measured failures and 2 passes; the biceps peak at 104° against 80–93°; 38 quotes and windows, 13 other;
  - 10 of 23 beyond 1 SD (−3.9, +3.8, −2.7, −2.2 SD); the carrying angle 0.3° and 13.4° against 11.6 ± 3.2° and 16.7 ± 2.6°; the wrist 72 mm;
  - the leaves-out and summary bullets.
- **`joints/fitting-to-ct.md`** (**done**): the new table "On the measured mean bones":
  - 17.72 mm, +0.2 SD;
  - 27.09 mm, −0.2;
  - −1.03 mm, +0.1 (the atlas +2.76 mm, +2.6 by this rule);
  - 0.64 mm, −1.0;
  - −2.65 mm, −4.4 (the nine arms −2.27 ± 1.17).
  - The chapter's quote test (`joints_ct_fit`) already failed on the base; the new text adds no quoted value it checks.
- **Still to do (book pass):**
  - `arm/limits.md` and `accuracy/disagreements.md`: the staged variant's 22 measured failures belong to the variant, not to the default's count. Add one line saying the mean bones are staged and why they are not adopted.
  - `joints/real-elbow.md` and `arm/carpus.md`: a sentence that their fits are atlas-specific and wait to be fitted again on the mean bones.
  - Glossary (check `glossary/` first): **carrying angle**, **variant** (a staged build of the model), **sex-balanced mean**.
- **Book pass W9 (done, 2 December 2026):** disagreements "What this page leaves out": the variants' own failures; real-elbow's and carpus's leaves-out: their fits are atlas-specific; glossary *carrying angle*, *variant*; *sexes weighted equally* already there.

## H2q — hand round H2q (the thumb CMC's measured angles; the squeeze test's share; FPB's insertion; `reports/hand-h2q.md`)

**Model values changed.**
- `[[hand.passive]]` cmc_flexion and cmc_abduction: `jcs = true`. The laws are of `kalshoven2024`'s measured Euler angles, not of the coordinates.
- The coordinates' ranges are derived: flexion −40.42 / +39.83°, abduction −48.28 / +32.45°. The thenar slack lengths follow by the existing rule.
- `[[hand.intrinsics]]` FPB superficial and deep: `held = { mcp_flexion = { after_share = 0.216 } }`, the insertion 7.28 mm past the MCP.
- Pinch postures are set at the measured CMC angles exactly.
- No H1 number moved.

- **`arm/thumb.md`** (**done**):
  - the ranges table (the CMC's two rows);
  - the check table: path check passes; tip 0.16, chuck 0.88, key 0.72 kg; T-P3 0 of 10 (the key dorsal cell a fault pass); T-P4 5,704 N², −1.93; T-P5 2,901 N², 50.9 %, −1.74; `valerio2024` 0.38–0.79 rad;
  - "The joint's own restraint" (0.38 to 0.79 rad);
  - two new sections, "The angles the CMC was measured in" (with "The short flexor's insertion") and "Why the gathered pinches meet at the base's stop";
  - "What is next" and the summary.
- **`arm/grasp.md`** (**done**): "FDP against FDS". Kursa's ratio is a fingertip press (full); the squeeze is 3.58 N/N held at 1.6 against 3.62 free.
- **`arm/fingers.md`** (**done**): the path check row passes.
- **`arm/limits.md`** (**done**): the hand row's pinches (0.16 to 0.88 kg).
- **`accuracy/disagreements.md`** (**done**):
  - the H2q count line (1,510 / 35 / 130) and the summary count (35: 34 against measurement, the desktop; the elbow's 10 with LG1's three);
  - the squeeze entry's sensitivity;
  - the pinches entry (H2q);
  - the paths entry (passes again);
  - the summary's hand line.
- **Still to do (book pass):**
  - Glossary (check `glossary/` first): **joint coordinate system** (Grood and Suntay's three successive turns), **Euler angles**, **gathered posture**.
  - `arm/thumb.md`'s "What holds it in the model" paragraph (H2m) still describes the search ending at the coordinate's stop, 35.5°. A sentence should say that since H2q the stop is the measured angle's end.
- **Book pass W9 (done, 2 December 2026):** glossary *joint coordinate system*, *Euler angles*, *gathered posture*; thumb.md "What holds it in the model": the stop in the measured angles since H2q (the coordinate's 35.5° was a measured 31°).

## From lane S1 (one volume law per aggregate, the known-normal-traction readout; `reports/tissue-s1-stress.md`)

Written by the lane (the book lane may polish):

**`accuracy/stress.md`**, section renamed "Stress at a body's surface" (was "… (pending implementation)"; the anchor
`#stress-at-a-bodys-surface-pending-implementation` is gone, its two links updated):
- Opening paragraph: the fix is built; the arm's bricks still too coarse for a vein's channel.
- "The test": "as the arm's were" (one rule per brick); numbers unchanged (0.15; 0.36–0.43).
- "What it gives": 0.60, 0.42, 0.23, 0.17, 0.11 of the load on 2, 1.5, 1, 0.75, 0.5 mm (S1 §3.2, per aggregate);
  free corners 0.58, 0.36, 0.21, 0.15, 0.10 (the untied column rounded); 0.39 per brick on 0.5 mm; pressure part 0.01
  (was 0.31); tie reactions a tenth (0.033 against 0.330 on 0.5 mm). Test
  `measure_the_traction_on_a_channels_wall_as_the_cubes_shrink` (`biomech/tests/tissue_channel_walls.rs`, ignored;
  0.5 mm with `TUBE_CUBES=0.0005`).
- "What it costs": 0.85 against 0.93 on 7.5 mm, 0.93 against 0.94 on 5 mm (S1 §4.1, `tissue_belly.rs`); "about a tenth
  more iterations" (18,302 against 16,817, S1 §5).
- "A second reading": 0.29 of the load imposed against 0.13 recovered (per aggregate) along the free wall on 0.75 mm
  (S1 §2 table: 0.294 and 0.126).
- "What the model does now": 42 to 68 mmHg per aggregate, 61 to 112 per brick, on 8 to 4 mm (S1 §4.2,
  `veins.rs` `measure_the_wall_traction_as_the_walls_cubes_shrink`).
- The 2-D demo's sentence: "where one rule per brick stays near 0.39" (was "the arm's way").
- Leave-out list: "Stress in cut cubes" rewritten (0.11 on 0.5 mm); new bullet "Bodies softer near their surface on
  coarse cubes" (0.85 on 7.5 mm, 0.93 on 5 mm; the coarse-and-fine check fails). Summary bullet rewritten.

**`arm/vessels.md`**, "Channels" paragraph: past tense for the per-brick rule; "Now each aggregate of cubes keeps one
rule, and the error falls again as the cubes shrink, to 0.17 of the load on 0.75 mm"; "The table's tied column is the
old rule's." The table itself is unchanged (per-brick numbers).

**Not yet updated (for the book lane):**
- `tissue/muscle-3d.md` and `tissue/attachment.md` quote bodies against their lines (e.g. the long head 0.860 / 0.963,
  half active, 5 mm) measured with one law per brick. With one law per aggregate the bodies pull 1–6 % less on 8 mm,
  fully active (S1 §4.3: biceps long 0.968 / 0.711, brachialis 1.096 / 0.548, triceps long 0.783 / 0.835 at 11.9° /
  90°); the half-active 5 mm cases were not re-measured.
- Any chapter quoting the ties' gain (0.61–0.70 free to 0.78–1.09 tied, `tissue_arm.rs` step 8): part of that gain was
  the per-brick law's over-constraint (S1 §4.1).
- The 2 kg curl's numbers wherever quoted: S1 §5 (MET 0.18°, stray 1.76°, contact 0.50 / 0.95 / 0.50 mm, relaxed
  lateral triceps 85.7 N against its line's 8.8 N).
- `tissue/elements.md` ("one volume ratio for each brick") could point on to the aggregate's.
- Glossary: no new term; **aggregate** (`glossary/accuracy.md`) could add "which keeps one volume rule".
- **Book pass W9 (done, 2 December 2026):** muscle-3d.md "The bodies against their lines": the per-aggregate pulls (1–6 % less on 8 mm; S1 §4.3's six values) and the half-active cases not re-measured; elements.md points on to the aggregate; glossary *aggregate* extended. The ties' gain (0.61–0.70 → 0.78–1.09) is quoted in no chapter; the 2 kg curl's numbers are T24's now.

## From tissue round 22 (the volume rebuilt, the relaxation checked, body flags, 5 mm, the balanced forearm; `reports/tissue-round22.md`)

**Done in this round** (quotes from the re-recorded curl, report section 5, and sections 3–4):
- `tissue/muscle-3d.md`: the curl's checks (0.08°, 1.48°, 0.39 / 0.40 / 0.39 mm), the controller's shortfall −15.3 N·m,
  the "Re-recorded (30 November 2026)" paragraph (relaxed lateral triceps 42.5 N against 9.5 N; fibres about 13 N of
  it, 4 N extrapolated, flagged), the summary bullet.
- `arm/whole-arm-3d.md`: the same checks, 19,602 iterations, 7,666 s; end activations 0.489 / 0.373 / 0.231 / 0.284 /
  0.139, brachialis 152.7 N; new bullet "The forearm held by its muscles" (1.31 and 0.76 against 1.61 and 1.13);
  "Two passive curves" replaced by "One passive curve, one arm, a stiffer body".
- `accuracy/disagreements.md`: the printed mismatch (42.5 N against 9.5 N; alone 25 N on 8 and 5 mm) and the shortfall
  −15.3 N·m.
- `arm/limits.md`, "Two passive curves": bodies flagged too; 42.5 N against 9.5 N.
- `muscle/load-sharing.md`: the curl's ratios with the forearm balanced (1.31, 0.76; LS1's 1.29, 0.62); the held and
  balanced joints paragraph.
- `tissue/attachment.md`, the leverage bullet: the three heads 23.5 mm (8 mm) and 22.2 mm (5 mm) at 30°, not yet
  independent of the cubes.

**Not yet updated (for the book lane):**
- `arm/vessels.md` and `arm/nerves.md`, if they quote the volume's labels: abductor pollicis brevis 7.23 → 6.96 cm³,
  flexor retinaculum 1.02 → 1.27 cm³ (report section 0).
- `solving/line-and-tissue.md`, wherever the curl's controller is said to hold the forearm's turn: it balances it since
  this round; the skeleton the tissue moves still holds it.
- `muscle/force-length.md` ("which passive curve"): the bodies' cubes beyond l 1.344 are flagged at the curl's end
  (pronator teres 22 % of its volume; every body some).
- ECRB's curl (report section 6) where `solving/line-and-tissue.md` says ECRB stays staged.
- **Book pass W9 (done, 2 December 2026):** line-and-tissue's held-joints bullet: the controller balances the forearm's turn since T22; force-length.md: bodies flagged, pronator teres 22 %; the volume labels (APB, retinaculum) are quoted in no chapter; ECRB's curl is T24's.

## H2r — hand round H2r (the finger flexors' measured wrist levers and operating lengths; H1's PIP and DIP excursion; `reports/hand-h2r.md`)

**Model values changed.**
- FDS (both heads) and FDP: `levers = { flexion_mm, extension_mm, blend_deg }` on the wrist wrap; a cam on the held cylinder (14.9 / 10.3 and 14.8 / 9.3 mm).
- `[operating.flexor_digitorum_superficialis_mvc]` (FDS, both heads) and `[operating.long_finger_flexors_mvc]` (FDP, FPL): slack lengths 294.7, 216.2, 209.4 and 147.6 mm (295.3, 214.9, 207.2 and 141.5).
- `[grasp] interphalangeal_note`: H1's tendons' `interphalangeal_excursion` (FDS +5.1, FDP +8.5, ED −0.0, EI +0.2, EDM +1.3 mm).

- **`arm/grasp.md`** (**done**):
  - the lab steps 2 and 3 (354 N; 253 and 411 N);
  - the grip check (382 N, −0.16 SD; 411 N);
  - the bent-wrist table (19 %, 23 %);
  - "Why the model lost so little" rewritten (the three steps; the table by step; the interossei's share);
  - the curl (24–110 N, interossei 11–53 N, 156 and 474 N).
- **`arm/carpus.md`** (**done**):
  - the three tests' table (19.8, +2.37; 8.65, −0.38; 6.80, −1.05; 10.50, −0.25);
  - the bending curve (a new model row, the old kept);
  - Table 1's model column;
  - "Try it: Delp's tests" steps 1 to 6;
  - the summary's SDs.
- **`muscle/retinacula.md`** (**done**): a new paragraph, "The finger flexors are not pulleys".
- **`arm/fingers.md`** (**done**): a leave-out bullet on the slips' operating lengths and H1's excursion.
- **`arm/scaling.md`** (**done**): the five men's wrist-bending column (1.12, 1.12, 0.89, 1.17, 1.72; mean 1.20); F5's 81.75 N·m.
- **`muscle/whole-arm-1d.md`** (**done**): 0.04°, deltoid 0.50, 0.42°, 10.67° and 0.24°.
- **`arm/limits.md`** (**done**): item 1 (19.8 N·m, +2.37; 8.65, −0.38; −1.05; 1.69 SD; 0.93).
- **`accuracy/disagreements.md`** (**done**):
  - the H2r count line;
  - the bent-wrist entry (19 %, 23 %; cause);
  - Delp's entry;
  - a new entry for the held-tendons window and the pulley checks;
  - the summary count.
- **Still to do (book pass):**
  - Glossary (check `glossary/` first): **cam** (a pulley whose radius changes with the joint's angle), **operating length**.
  - `muscle/retinacula.md`'s "Strength" paragraph still quotes an older 15.7 N·m at 40° (line-model round).
  - `arm/fingers.md`'s summary quotes the staged hand's grip as 344 N; T-G1 now prints 337 N (−0.49 SD; 339 before H2r).
- **Book pass W9 (done, 2 December 2026):** glossary *cam* and *operating length* already there; retinacula.md's strength paragraph: 19.8 N·m (+2.36 SD) against Delp's mean curve 11.1 (3.66), the 15.7 kept as history, the 6.2 N·m labelled an earlier round's; fingers.md: T-G1 337 N (−0.49 SD) in the check table and the summary.

## From soft-tissue rounds ST2/ST3 (skin, fat and pads, staged; `reports/soft-tissue-st2-st3.md`)

**New chapter `arm/skin-and-fat.md`** (after "Arteries and veins"). Every number in it comes from the report:
- strip tangents 0.212 / 0.172 MPa at the start and 0.470 / 0.155 at 1.188 (R39a B4's "OCE-ratio" set, μ 43 kPa;
  `skin/tests.rs` `the_strip_tangents_match_r39a_b4`);
- resting tension 22.3 / 22.2 N/m at λ₀ 1.05 / 1.08, 1.41 mm (`st3_checks.py` B), against 5.6–11.4 and 17.6–19.0 N/m;
- fibre direction 57.1° (men), 21.7° (women), 39.4° (sexes equal) (`st3_checks.py` A);
- the slab of 64 wedges within 0.2 % (`prism/tests.rs`);
- the elbow profile's ratios 0.03 / 0.48 / 0.42 and the level dip 0.29; scaled 0.17 / 2.6 / 2.3 mm (`elbow_profile.py`);
- the solver section's compliance 0.44–0.60 of R25b's; without skin 1.5–3.7 times (bulk); pre-stretch 12–23 %;
  the refit 6.68 → 3.27 → 19.4 kPa; the default 6.33 kPa; subgroups 5.87 / 8.76 / 5.67 / 7.92 / 9.65 kPa
  (`fit_fat.py linear:0.16`, report section 3);
- T-F3 in the solver's section: 191 against 315 ± 113 and 161 against 263 ± 102 mm/MPa;
- T-F7: 0.997 and 0.985 against 0.8–1.1 and 0.1–0.3;
- the sleeve: 34 rings, 2,112 triangles, 698 cm², 2,081 wedges, 270 cm³, 0.17–8.65 mm; pads 1.99 cm³, fossa 7.97.

**`arm/limits.md`**: the rows "Filler between muscles" (ST1's default, previously still "—"), "Bursae", "Fat" and
"Skin" rewritten.

**Not yet updated (for the book lane):**
- `interfaces/membranes.md` could point on from "Under compression it wrinkles" to the skin's relaxed law (the chapter
  says the simulator's two cures are a small matrix stiffness and bending; the skin now uses the relaxed energy).
- Glossary: **tension field** (`glossary/interfaces.md`) could add "the relaxed energy, the least over hidden
  wrinkles"; **layer body**, **wedge (prism)** and **compliance** (the probe's) are new terms of the new chapter.
- The integrated numbers (T-A5, T-S11, T-B1, passive moment) and the staged curl's, once run, belong in section 9.
- **Book pass W9 (done, 2 December 2026):** membranes.md points on to the skin's relaxed energy; glossary *relaxed energy*, *layer body*, *wedge (prism)*, *compliance (of a probe)*. The integrated numbers (T-A5 etc.) have not been run, so nothing to add.

## R46a — research lane R46a (the intrinsic muscles' share of a maximal power grip; `reports/r46a-interossei-grip.md`)

No model number changed, so no chapter quote moves. **For the book lane (when `arm/grasp.md` next changes):**
- The lumped interossei are a constant 96.9 N, 27.4 % of the braced neutral grip. The chapter could say what the measurements bound: a wrist-level ulnar block costs 27–38 % of grip, sensory loss included (`kozin1999`, `wachter2018ulnar`, abstracts). The interossei's EMG is low in a maximal cylinder grip (`buchholz2001`). No study measures the share against wrist angle.
- The constant share is why the bent-wrist grip loses less than the long flexors do (19.4 against 26.7 % at 30°, braced).
- Glossary candidate: **ulnar nerve block** (what it paralyses and spares at the wrist).
- **Book pass W9 (done, 2 December 2026):** applied by H2s (its own section).

## From soft-tissue round ST4 (the probe in 3-D, the turned pre-stretch, two fat layers, the pads from labels; `reports/soft-tissue-st4.md`)

**`arm/skin-and-fat.md` rewritten in sections 4, 6, 8, 9, 10 and the summary.** Every number comes from the report:
- pre-stretch 1.08 along / 1.05 across; 28.8 / 18.8 N/m; brackets low 1.021 (7.7 N/m) and high 1.10 / 1.05 (35 / 21 N/m)
  (`skin/tests.rs` `the_prestretch_brackets_hold_r47a_tensions`; `r47a_checks.py` A); leads 5.6–130 N/m (R47a);
- the probe block: 35,035–102,879 nodes, 13–124 min a site (45 W); 3-D within −10 to +8 % of plane strain; at the
  default moduli fat + muscle 347.7 / 504.5 / 182.2 / 153.9 against 591.0 ± 207.5 / 922.3 ± 390.9 / 314.5 ± 112.5 /
  263.3 ± 101.6 mm/MPa (`tools/research/st4/out/site_medians_default.txt`);
- the fit: μ_fat 3.80 kPa, objective flat from 2.8 to 6.2 kPa; muscle scales 0.26–0.69 (outside the grid); check half
  passes one way, fails at two sites the other (`out/fit_probe.txt`); the low bracket +7–9 %, unstretched +11–14 %
  (fat + muscle; `out/brackets_plane.txt`);
- two layers: share 0.49 (men 0.44, women 0.53; R48b); T-F7 at 4.5 mm 0.118 / 0.131 / 0.133 / 0.989 for shares 0.13 /
  0.3 / 0.5 / 0.7; alternatives 0.985, 0.79, 0.00 (`out/t_f7_slip.txt`);
- the sleeve: 4,162 wedges, 1,024 nodes paired at the membranous layer (`out/as_built.txt`);
- pads 3.42 cm³ built, 1.70 below M3's levels, 1.72 within; fossa fat 5.2 (4 mm) and 11.9 cm³ (12 mm) by M3's rule
  (`out/m3_on_model.txt`).

**`arm/limits.md`**: the "Fat" and "Skin" rows rewritten.

**Not yet updated (for the book lane):** the glossary could add **membranous layer** (the superficial fascia between
the two fat layers) and **superficial share**; `interfaces/interface-laws.md` could name the membranous layer as a
second home of S T1.
- **Book pass W9 (done, 2 December 2026):** glossary *membranous layer*, *superficial share*; interface-laws.md: a paragraph on the membranous layer as the bounded shear's second home.

## From R49a (the relaxed muscle across its fibres; `reports/r49a-relaxed-muscle-transverse.md`)

No quote changed. For the book lane:
- `tissue/fibres.md` (the "Separate resistance to shear" item): `gennisson2010` Table 1's 1.58 / 5.86 kPa is one
  volunteer (no. 1), and the biceps's 0.69 comes from the same volunteer's Table 2; say so. The same correction is due
  in the register (`models/arm/register/tissue.toml`, "n = 5"), `tissue-spec.toml` and `tissue_viscoelastic.rs`.
- `arm/skin-and-fat.md` (the probe section): the muscle in the probe block is R25b's isotropic 1 s fit, not the
  solver's anisotropic, rate-dependent muscle; R49a's like-for-like reading (0.35–0.90 kPa against 0.77 needed at the
  front of the upper arm; the triceps and forearm unmeasured across the fibres) when the next probe round reports.
- **Book pass W9 (done, 2 December 2026):** applied by ST5 (fibres.md) and ST5's skin-and-fat section; nothing left.

## From R50a (ECRB's elbow lever; `reports/r50a-ecrb-elbow-lever.md`)

No quote changed. For the book lane (after the lead decides on R50a's recommendation and its confirming run):
- `muscle/moment-arms.md` (the ECRB section):
  - Gray does not say ECRB extends the elbow. Its Actions (p. 456) give ECRB no elbow action, and its p. 323 sentence
    groups "the Extensors of the wrist", which include ECRL.
  - Lieber's 3.34 and 3.81 µm are pooled relative positions C and D, one 30° step apart, not the ends of 90°. The two
    groups' net changes from 0 to 95° are −0.17 and +0.21 µm (derived from Fig. 2), and the authors cite Amis and An
    for "a small flexor moment arm".
  - The line and the body differ by the origin point only (Bernholt's midpoint against its proximal end).
- `accuracy/disagreements.md` (the extensors' item) and `accuracy/evidence.md` (the fault pass on the wrist-extension
  check): the same two readings. The Holzbaur wrist-extension judgement should not rest on "Lieber measured
  lengthening".
- The test `three_forearm_extensors_assist_elbow_extension_as_gray_says` cites p. 323; Gray's muscle-by-muscle
  statements for ECU and ED are on p. 456.
- **Book pass W9 (done, 2 December 2026):** applied by E2; nothing left.

## H2s — hand round H2s (one interossei lever for both hands; `reports/hand-h2s.md`)

Applied in this round: `arm/grasp.md` (the lever, the worked example, the lab steps, the grip and bent-wrist numbers, the squeeze, the 30° gap, the summary; R46a's two suggestions), `arm/fingers.md` (T-G1's numbers, the phalanx loads, the ulnar block), `muscle/retinacula.md` (the restated window), `accuracy/disagreements.md` (the bent-wrist grip, the held tendons, the squeeze, the counts).

**Still to bring up to date (for the book lane; re-measure first):**
- `arm/grasp.md` "A curl held by friction": FDS + FDP and the interossei's range in the 2 kg curl and the wrist's and elbow's tendon totals are H2r's (24–110 N, 11–53 N, 156 and 474 N); the curl test prints the new ones (report section 6).
- `arm/limits.md`: the grasp row, if it names the interossei's lever or the squeeze test.
- Glossary candidates: **ulnar nerve block**; **split handle** (a dynamometer handle in two halves, read across the split).
- **Book pass W9 (done, 2 December 2026):** grasp.md "A curl held by friction": the tendon forces are H2r's and no report prints H2s's, so they are labelled dated (**not re-read**: needs the curl test's print); limits' hand row: the FDP/FDS ratio's measurement named as a fingertip press; glossary *ulnar nerve block*, *split handle*.

## H2t — hand round H2t (the wrist's swing settled; the squeeze band replaced; Σa² among H2's optima; a two-bar handle; `reports/hand-h2t.md`)

Applied in this round: `muscle/whole-arm-1d.md` (why the wrist swung and what settles it; the three runs' new numbers; the slack-length reckoning's), `arm/grasp.md` (the band's basis, Kaufmann's cadavers, the summary), `arm/fingers.md` (the least-activation choice, Neumann phalanx by phalanx, the two-bar handle, the cadaver pull), `accuracy/disagreements.md` (the squeeze entry replaced; two new H2 entries; the counts).

**Still to bring up to date (for the book lane; re-measure first):**
- `muscle/load-sharing.md` ("From a task to excitations"): a paragraph on the fibres' damping of the error and the new option, after the planning-ahead paragraph (the module notes of `biomech::task` have the text).
- `arm/limits.md`: the grasp row (the squeeze band replaced by the cadaver pull) and the staged hand's row (the two-bar handle, Neumann).
- `accuracy/evidence.md`: the squeeze band as an unlike comparison replaced like for like.
- `arm/fingers.md` "The grip (T-G1)": "a third of the grip is friction" is H2s's reading (337 − 204 N); this round's friction share of the grip, 47 %, counts the tangential forces' part of the reading: say both, defined.
- Glossary candidates: **two-bar dynamometer**; **activation horizon** (if not there).
- **Book pass W9 (done, 2 December 2026):** load-sharing's paragraph on the fibres' damping was written by T24 ("The fibres' speed"); limits' hand row: the phalanx loads and the two-bar handle; evidence: the squeeze band replaced like for like; fingers.md T-G1: both friction readings (a third, H2s; 47 %, H2t), defined; glossary *two-bar dynamometer* (*activation horizon* already there).

## H2u — hand round H2u (the fingers' posture under load; `reports/hand-h2u.md`)

Applied in this round: `arm/fingers.md` (the two-bar numbers re-measured, 299 / 289 / 268 N and 13.4 %; the cadaver pull in the solved posture; new paragraphs "Fingers that close on the handle under load", "The wrist held by its own muscles" and "What still separates the bent wrist from Bhardwaj's"; the summary), `arm/grasp.md` ("What is left at 30°": the posture tried in the staged hand), `accuracy/disagreements.md` (the two-bar entry re-measured; two new H2 entries; the hand count).

**Still to bring up to date (for the book lane; re-measure first):**
- `accuracy/disagreements.md` "How many tests fail": the H2u count bullet (`hand-h2u.md` section 5).
- `arm/limits.md`: the staged hand's row (the posture option, staged; the held-wrist test).
- `accuracy/evidence.md`: a search that keeps the largest LP answer checks its balances (the small simplex's failures), as a method note.
- Glossary candidates: **posture solved under load**; **braced** / **held** wrist (if not there).
- **Book pass W9 (done, 2 December 2026):** the H2u count bullet was already in disagreements; limits' hand row: the posture option and the held-wrist test; evidence: a new section "When the method itself is wrong" (every LP answer checked); glossary *posture solved under load*, *braced and held wrist*.

## H2v — hand round H2v (a robust LP for the hand tests; Di Domizio's splinted grip; `reports/hand-h2v.md`)

Applied in this round: `arm/fingers.md` (the Kaufmann pull re-measured, 10.3 kgf measured posture and 16.5 kgf solved; "A second splinted study"; "How the strength tests are solved"), `arm/grasp.md` (Di Domizio's row in the bent-wrist table; "A second splinted study, which the model meets"; "What is left at 30°" updated), `accuracy/disagreements.md` (the default hand's bent-wrist entry; new "Two splinted studies disagree on the bent wrist" with the protocols side by side; the staged two-bar entry; the H2v count bullet).

**Still to bring up to date (for the book lane; re-measure first):**
- `arm/limits.md`: the staged hand's row, if it names the held measured posture as without an answer at 45°.
- `accuracy/evidence.md`: a method note: every strength LP's answer is checked (balances, bounds, a dual certificate), and two disagreeing measured targets are kept as separate tests rather than one band.
- Glossary candidates: **linear programme (LP)**; **dual certificate**; **splinted** / **braced** (if not there).
- **Book pass W9 (done, 2 December 2026):** limits' hand row and item 6 (Di Domizio met, 23.9 %); evidence: the LP check and "Two studies that disagree are kept apart"; glossary *dual certificate*, *splinted* (*linear programme* already there).

## Own-mesh stage 4a (the joint fits re-run on the mean bones; `reports/ownmesh-stage4a.md`)

**Model values changed: none in the default.** The variant `mean-bones` reads its re-fits from `models/imaging/multis-invitro/shape/stage3/fits/`. One committed test changed: Bottlang's flexion-axis check now reads the medial angle and is an ignored failure (atlas 91.5°, seated 91.4°, against 81.1–91.1°).

- **`joints/fitting-to-ct.md`** (**done**): new paragraph and table "The fit, run again on the mean bones":
  - misfits 107.3 / 41.0 / 37.3 / 39.6 / 30.3 / 18.4;
  - AIC 76.4 for every correction: the ulna −8.5 mm, the radius −5.6 mm and moved 3.1 mm;
  - Doornberg −4.4 → −0.2 SD; the nine arms −2.27 ± 1.17 mm;
  - without that relation the carpus alone, 70.1 against 70.4;
  - 15 of 17 spaces; DRUJ 0.38 mm against 0.12–0.28 mm.
  - The chapter's quote test (`joints_ct_fit`) checks the committed model's quotes only; nothing it reads changed.
- **Still to do (book pass):**
  - **`joints/real-elbow.md` or `joints/seating.md`** (wherever the flexion axis against the humerus is told): Bottlang's 86.1° is the medial angle. The atlas reads 91.5° there, an axis tilted 1.5° into varus. The committed elbow fails it; the mean bones read 86.9°.
  - **`accuracy/disagreements.md`, `arm/limits.md`, `accuracy/evidence.md`:** add Bottlang to the elbow's honest failures, and to the evidence chapter's fault passes made honest (a test reading the wrong side of a lateral-positive axis).
  - **`arm/bone-shapes.md`**, stage 3's section, one paragraph on stage 4a:
    - the re-fits;
    - the 22 sorted: 1 / 1 / 17 / 3;
    - the carrying angle and Bottlang passing on the mean bones;
    - the joint fit's Doornberg choice.
  - **`joints/forearm-rotation.md`**, a sentence: on the mean bones the axis's distal point refits to 0.15 mm dorsal of the head (atlas 0.65), and Kahmann's T4k then fails (21 %).
- **Book pass W9 (done, 2 December 2026):** real-elbow (J27 bullet): Bottlang's medial angle, the lateral-side fault pass; disagreements, limits ("The elbow's bones against measured axes") and evidence (a test reading the wrong side of an angle); bone-shapes.md: a stage 4a paragraph (re-fits, the 22 sorted 1 / 1 / 17 / 3, the carrying angle and Bottlang on the mean bones, the joint fit's Doornberg choice); forearm-rotation: the mean bones' distal point 0.15 mm and T4k's 21 %.

## Own-mesh stage 4b (measured attachment sites in the default and the variant; `reports/ownmesh-stage4b.md`)

**Model values changed (default):**
- The origins of ECRL, ECRB, ED, EDM, ECU and anconeus are on `bernholt2020`'s footprints, and pronator teres's is at `frangiamore2018`'s centre.
- Triceps long and lateral insert 19.9 mm from the olecranon's tip.
- The biceps inserts 34 mm distal to the radial head, −144° from the styloid.
- FDS's and FDP's wrist cylinders grow from 11.2 to 11.6 mm and from 8.4 to 8.7 mm; the biceps's radius shaft ends 28.5 mm above the insertion.
- The tissue is rebuilt from these.

- **`muscle/whole-arm-1d.md`** (**done**): Murray table rows:
  - biceps 48.3 mm at 105° and 48.6 at 103°; ECRL 25.6 at 103°; triceps −24.5 and −22.8; pronator teres 18.8 at 101°.
  - New paragraph on the biceps fault pass.
  - Pronator teres's origin is now Frangiamore's centre, not the law.
- **`joints/passive-elbow.md`** (**done**): the rest now fails, 51.2° (−2.18 SD); the other readings of that table are not re-measured.
- **`joints/fitting-to-ct.md`** (**done**): paragraph "Where the muscles attach, on either set of bones".
- **Still to do (book pass; each is a failing quote test until done):**
  - **`arm.rs`**: elbow-strength steps (45 % against the quoted 40 %); wrist-strength steps (deviation 8.41/10.51 N·m against 8.65/10.50); the whole-arm worked example (biceps 30° lever 17.82 against 20.75 mm, torque 4.063 against 4.762 N·m, palm-up path 311.3 against 304.2 mm, …).
  - **The weight curl's chapter example no longer starts** (7.8 N·m short at 0.02 s). It needs a lighter weight or another start posture, chosen with the owner.
  - **`arm_catchup.rs`**: beside the bodies (bending moment quoted 54.8); grip with the wrist flexed (quoted 253 N).
  - **`arm_part.rs`**:
    - fit to person (elbow bending 68.87 against 71.72 N·m; ratios 1.03 against 0.99; count 3 against 4);
    - joint levers (biceps 46.68 against 45.57 mm; 8 inside Murray against 9; ECRB's steps; the chart label "45.6 mm, 16.07 N·m");
    - scaling (biceps 48.3 against 46.1 mm).
  - **`joints.rs`** / **`real_elbow.rs`**: the real elbow's flexors at 90° now include pronator teres (13 against 14 entries; the list of muscles that match the hinged arm); the curl's energy quotes move in the third decimal.
  - **`atlas_shoulder.rs`**: the held kilogram's ECRB activation 0.08 against 0.10, the stray 0.34 against 0.42, and the slack-length run ending −5.85° off. These are internal windows; re-pin with a comment after the lead's decision.
  - **`atlas_forearm::three_forearm_extensors_bend_the_elbow_at_a_right_angle`**:
    - ECRB, ED and ECU now extend the elbow at 90° (−5.3, −1.0, −4.7 mm), as Gray says; the build report's stated deviation is gone.
    - ECRB flexes near straight (+4.9 mm).
    - The test's 90° pins are the base's own values.
  - **`arm/limits.md`, `accuracy/disagreements.md`, `accuracy/evidence.md`**: add the biceps peak (fault pass made honest), wrist extension strength 0.43 (ECRB against `lieber1997acta`), elbow extension 0.81, the relaxed rest 51.2° and ECRL's 25.6 mm.
- **Book pass W9 (done, 2 December 2026):** the quote tests were re-pinned by Q2; limits, disagreements and evidence carry the failures (Q2, E1–E4); nothing left.

## Elbow round E1 (the biceps's late peak, the triceps's extension strength, the relaxed rest, ECRL; `reports/elbow-e1.md`)

**No model value changed.** One measured test was added (`atlas_forearm::the_biceps_supinates_as_schmidt_2019_measured`).

- **`muscle/whole-arm-1d.md`** (**done**, text only):
  - "Where the late peak comes from": the side contact, 95° to the radius's middle, the helix, brachialis's 109°, and Schmidt's supination check (9.4 / 8.7 / 5.6 mm against 8.2 / 9.6 / 5.5).
  - ECRL: the footprint's midpoint and the 0.5 mm.
  - "Since own-mesh stage 4b ... 0.81": the per-muscle trace (+2.3, +1.4, +0.6 N·m at M2's size).
- **`joints/passive-elbow.md`** (**done**, text only): "What moved the rest": 58.1° to 53.5° with the muscles alone; triceps long and ECRB.
- **For the quotes lane (Q2), in addition to stage 4b's list:**
  - `atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007`: the extension window 0.6–0.8 is the model's own (its comment). The mean is now 0.81 (men 0.67, 0.85, 1.04, 0.62, 0.88). Re-pin it with E1's trace, or replace it with a like-for-like test once the triceps's lever shape is measured.
  - `muscle/whole-arm-1d.md`, "Five more men": 0.93 and 0.74. The model now gives 0.93 and 0.81.
  - `muscle/whole-arm-1d.md`, "Turning the forearm": the biceps's largest supination lever at elbow 85° is quoted as 11.0 mm. The model now prints 9.4 mm at 40° of pronation; the Murray 1995 check still passes.
  - `arm/limits.md`, `accuracy/disagreements.md`, `accuracy/evidence.md`: with stage 4b's items, add brachialis's late peak (109°, the same cause judged as the biceps's), the triceps's constant lever against `sugisaki2010`'s fall, and the variant's supination levers (+2.8 SD).
- **Book pass W9 (done, 2 December 2026):** applied by Q2; nothing left.

## ST5 — soft-tissue round ST5 (the probe with the solver's own muscle; `reports/soft-tissue-st5.md`)

Applied in this round:
- `tissue/fibres.md` (the "Separate resistance to shear" item): `gennisson2010`'s ratio is one volunteer's (Table 1),
  and the biceps's 0.69 the same volunteer's wave speeds.
- `arm/skin-and-fat.md` section 6: the probe with the simulator's own muscle (plane strain, `out/brackets_plane.txt`:
  562 / 1,079 / 315 / 398 against 591 ± 208 / 922 ± 391 / 315 ± 113 / 263 ± 102 mm/MPa); the anterior forearm's
  pass not counted (its rigid floor at 11 mm, against 31 mm of muscle to the bones and membrane in the volume); the
  limb's sections (`out/sections_plane.txt`: back of the upper arm 860, back of the forearm 404, front of the forearm
  no result); the transverse SWE check (biceps 3.7 kPa in 2.4–6.5, brachialis 1.4 in 1.1–3.4); section 10 and the
  summary.
- `arm/limits.md`: the "Fat" row.

For the book lane (not done here):
- The glossary could add **cross-fibre shear modulus** (μ_T, r μ_L) and **shear-wave elastography across the
  fibres**, which the skin-and-fat chapter now uses.
- `tissue/fibres.md` could point to the transverse SWE check (`muscle_transverse_swe.rs`) under "Check against
  measurement".
- `solving/damping.md`'s Prony section could quote the probe's ramp (1.0–1.1 s) as a use of the series at the
  trials' own rate, and that the elastic stand-in 0.249 reads 1.2–1.3 times more compliant than the run at the rate.
- **Book pass W9 (done, 2 December 2026):** glossary *cross-fibre shear modulus* (SWE across the fibres explained in fibres.md, *shear-wave elastography* already there); fibres.md "Check against measurement": the transverse SWE check; damping.md: the probe's ramp and the 1.2–1.3 times of the elastic stand-in.

## Q2 — quotes lane Q2 (stage 4b's and E1's quotes and windows re-pinned; `reports/quotes-q2.md`)

**Done in this lane** (the stage 4b and E1 lists above). Every number below is the model's own, read from a test's print or a laboratory's readout on the merged model (stage 4b, E1, H2s, H2t; release profile). The pinning test is named.

- **`muscle/whole-arm-1d.md`**:
  - worked example: path 320.23 mm, slack 207.74, fibre 112.49, 0.9697 of optimal, f_l 0.9900, f_p 0.00003 (derived from the curves), 355.14 N, 46.68 mm, 16.58 N·m (`arm.rs::whole_arm_worked_example_and_steps_read_as_the_chapter_says`);
  - steps: 30° 1.281, 228.0 N, 17.82 mm, 4.063 N·m; palm up 311.3 mm and 48.51 mm; shoulder 60° 311.0 mm and 0.891; the pronation lever −8.736 mm (`arm_part.rs::joint_levers_steps_read_as_the_chapter_says`); triceps long −24.54 mm (`joint_levers_reproduces_the_worked_example`);
  - strength steps: 69.60 N·m (+0.74 SD), 49.40 (−0.11), −0.04 relaxed, 54.36 and 0.781, 65.67 at 1.6 m, 15°: 24.26 (−2.38), 1.12, 4.71; shares 45 / 23 / 17 % and 42 / 29 / 11 % (`elbow_strength_steps_read_as_the_chapter_says`);
  - Frey-Law tables, Pinter's two curves and the measured-angle mapping: the outputs of `atlas_arm`'s `elbow_strength_compared_with_frey_law_2012` and the two `pinter2010` tests (no chapter pin);
  - Holzbaur 0.93 / 0.81 (`atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007`, window re-pinned 0.7–0.9);
  - supination lever 9.4 mm at 40° (`atlas_forearm::forearm_rotation_moment_arms_compared_with_measurements`, printed);
  - fibre travel: biceps short 50 %, triceps long 29 % (`atlas_arm::fibre_excursions_compared_with_murray_2000`, printed);
  - weight curl: 10.90 J, −0.34, 10.19, 0.21 / 0.08 at 20°, 0.26 / 0.13 in the lift, 0.16 / 0.11 / 0.11 at 110°; no weight 3.33 J; fast 11.62, 1.43, 0.48°, 0.57; stretching 0.01°, 10.97, 10.26; 8.5 kg 35.49 J, ceilings 0.417 / 0.20 / 0.18 s, brachialis 0.51; too fast 7.8 N·m (`arm.rs::weight_curl_gives_the_numbers_its_chapter_quotes`);
  - held kilogram: rigid 0.23°, 11.41 / 0.87 / 10.54 J, 0.49 / 0.46 / 0.38, ECRL 0.22 and ECRB 0.14; stretching 0.20°, 0.03°, 11.92 / 0.87 / 11.06 J, tendons 0.44; slack-length run 5.32° stray, wrist tilt ends 2.75° and wrist bending 0.96° (`atlas_shoulder`, three tests).
- **`arm/anatomy.md`**: biceps long 46.68 mm, 355.1 N, 16.58 N·m; triceps long −24.54 mm, 570.3 N, −13.99 N·m; sides 79.87 / −41.84 N·m; ECRB/ECU/ED at 90° −5.334 / −4.699 / −0.972 mm and at 20° 2.757 / −4.373 / −2.868 mm; biceps palm −8.736 / −8.534 mm; eight of nine inside Murray, ECRL 25.57 mm (`arm_part.rs`, joint-levers tests; the count is `joint_levers_compares_elbow_peaks_with_murray_2002`, measured, failing).
- **`arm/scaling.md`**: worked example 68.87 / 77.24 / 77.14 / 0.986 and 40.87 / 45.83 / 45.83 / 0.736; M4 78.62 and 1.019; F5 78.62 and 2.59; M2 1.318 and 1.081; means 1.119 and 0.991; both tables; band 1.57–1.91 m with biceps 48.3 / 48.6 mm (`arm_part.rs`, fit-to-person and scaling tests; the tables are read from the chapter).
- **`joints/real-elbow.md`**: thirteen within 2.0 mm (largest 1.68), five far incl. pronator teres 17.9 / 15.8 mm at 120° and its origin 29.3 mm along the axis (`joints.rs::flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives`); curl 0.023° / 0.020°, 10.856 / 10.913 J, 884 / 2,007 steps, 1.14 mm, 2.4°, overlap 26.2 %, peak 434 N (411, 41) at 37°, 22.1 and 8.6 times (`real_elbow.rs`, the curl test, failing on the chosen 25 % overlap limit); holding 168 / 271 / 248 N, 153–292 N, seven to fifteen times, posterior bundle 9.07 % at 140° and 8.78 % at 139° (`joints.rs::the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`, failing on the measured failure strain).
- **`solving/line-and-tissue.md`**: 57.2 / 6.4 / 7.15 N·m at 110°, 10.1 %; 20°: 2.9 / 25.6; FCR 11.1, FCU 8.4, FDS 3.9 mm (`arm_catchup.rs::beside_the_bodies_reproduces_the_worked_example`).
- **`arm/carpus.md`**: 19.66 N·m (+2.34), 23.11 at 10°, 6.77 at −30°, 18.37 at −40°; Table 1 4.27 / 10.51, 6.86 / 5.59, 8.41 / −2.42; greatest 8.41 (−0.49) and 10.51 (−0.24); the bending curve row (`arm.rs::wrist_strength_steps_read_as_the_chapter_says`; the curve from `atlas_forearm::wrist_flexion_moment_at_40_degrees_compared_with_the_ten_men_s_mean`, printed).
- **`joints/passive-elbow.md`**: 0.69 / 1.04 / 2.26 N·m (−1.46 / −1.24 / −1.03 SD), rest 51.2° (−2.18), stiffness 0.564 (−1.46), Howell 0.427 (−4.5), 22.6° at 6 N·m (`real_elbow_round19`, three tests, printed).
- **`muscle/moment-arms.md`**: ECRB's line −1.2 / −3.6 to −4.7 / −6.2 mm at 60° / 85° / 110°, forearm −75° (from `models/arm/build-report.md`'s table; no test).
- **`joints/fitting-to-ct.md`**: E1's note on the two bearing conventions (judged, text only).
- **`arm/limits.md`, `accuracy/disagreements.md`, `accuracy/evidence.md`**: stage 4b's and E1's failures and printed disagreements added; wrist across studies −1.81 / +1.66 / +0.18 / −0.56 (`atlas_forearm::wrist_strength_compared_with_every_isometric_study_of_men`, printed); the count (report section 3).

**Still to do (book pass or the lanes named):**
- **Tissue round 22:** `solving/line-and-tissue.md`'s "What the run did" and the four readings marked dated are the tissue curl's from before stage 4b; the lines' share of the strength is now 10 %, not 18.5 %, so the run should be re-recorded on the rebuilt `tissue.json`.
- **`joints/passive-elbow.md`**: the surveys (other postures, who pulls, the triceps's fragility table) are passive round M1's; `passive_muscles_survey` and `passive_balance_fragility_survey` (ignored) would re-print them.
- **Done in elbow round E2 (see E2 below):** **A measured test for ECRB's line against `ettema1998`'s three arms** (its elbow lever now has the opposite sign); the tissue lane's staged body already has one. Owner's question: which of Ettema (strings, embalmed) and Lieber (surgical sarcomeres) the line should follow.
- **Glossary candidates:** none new.
- **Book pass W9 (done, 2 December 2026):** T22's line-and-tissue re-recording was done by T24; passive-elbow's surveys are labelled "passive round M1's model, not re-run" (they need `passive_muscles_survey`, not run here).

## GPU1 — the GPU back end (`reports/gpu1-cuda-solver.md`)

- **`solving/linear-systems.md`, new section "On the CPU or on the GPU"** (written in the lane): quotes the measured arithmetic rates (0.75 against 46 trillion operations a second, 64- and 32-bit) and the agreement of the two devices' steps (about one part in 10¹³). Re-check if the machine or cuDSS changes. The summary bullet names the GPU.
- `solving/two-runs.md` could add the GPU run as a worked example of a path change judged against the default's spread (section 2.3 of the report: 0.43° and 21.6 N against a 10⁻⁵ change of the shift's 0.37° and 27.5 N).
- No other chapter number changed.
- **Book pass W9 (done, 2 December 2026):** two-runs.md: new section "A second worked example: the graphics card" (GPU1's 0.43°, 0.46 N·m, 21.6 N, 0.043 against the CPU's 0.37°, 0.85 N·m, 27.5 N, 0.060).

## J21 — joint round J21 (the real elbow's curl past its contact law's overlap limit; `reports/joints-j21.md`)

**Done:**
- **`joints/real-elbow.md`**:
  - *Cartilage, Overlap*: the curl's 22.8 % → 26.2 % (stale since H2s), with a pointer to the new subsection.
  - *The joint force in a curl*: the stage 4b paragraph re-attributed. With the biceps back the peak is 411 N; the extensors and pronator teres add about a third of a point each; the triceps almost nothing (`real_elbow.rs::the_real_elbow_curls…`, run with `KENOMA_ARM_JSON` variants; report section 1). A sentence notes that OrthoLoad has no elbow implant.
  - New subsection *Why the curl presses past the quarter*:
    - deepest at the notch's medial edge, coronoid half, 0.49 mm at 45°;
    - welded hand 19.6 % at 379 N, the force's tilt 3.1° → 4.8°;
    - the quarter = 3.70 MPa, the curl 3.91 MPa;
    - 1.65 mm gives 27.2 %, 2.2 mm gives 25.0 %;
    - Kahmann 10.1 ± 3.3 MPa at 1000 N; Liu 7–23 %; Li ten-fold against 1.3-fold.

    The curl test prints the map (`J21 humero-ulnar map`); the variant numbers come from the runs in the report.
  - The summary bullet is extended.
- **`joints/contact.md`**: the *Deep overlaps* bullet gains the measured stiffening (`li2021cartilage`) and the chosen quarter.

**Still to do:** none from this round. If the owner chooses a short-time law (report section 5), every number in the contact chapters moves.
- **Book pass W9 (done, 2 December 2026):** nothing to do.

## E2 — elbow round E2 (ECRB's line at Bernholt's proximal point; `reports/elbow-e2.md`)

Applied in this round, each number with the test that pins or prints it:
- **`muscle/moment-arms.md`** (the ECRB section rewritten): line +4.58 / +4.96 / +4.40 mm mid-prone and +4.55 / +4.95 / +4.42 mm over ±30° at 60 / 85 / 110°, 0.7 mm straight (`atlas_forearm::the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do`, printed); Lieber's two groups −0.17 / +0.21 µm (R50a, derived) and the model's −0.26 µm from 0 to 95°, forearm +60° (`atlas_forearm::ecrb_sarcomere_change_with_elbow_beside_lieber_1997`, printed); Gray p. 456 and p. 323 read as R50a reads them.
- **`arm/anatomy.md`**: sides 80.63 / −41.20 N·m; step 3 rewritten on Gray p. 456: ECU and ED −4.699 / −0.972 mm at 90° and −4.373 / −2.868 mm at 20°, ECRB 4.920 and 2.323 mm (`arm_part.rs::joint_levers_reproduces_the_worked_example`, `…_steps_read_as_the_chapter_says`).
- **`arm/scaling.md`**: worked example 69.76 / 78.23 / 78.13 / 0.999 and 40.11 / 44.98 / 44.98 / 0.722; M4 79.64 (1.019); F5 79.64 and 2.63; M2 1.335 and 1.095; means 1.134 and 1.003; both tables; "M3 stronger by 12 %", "M4 by 3 %, the model 0.999 of M1" (`arm_part.rs::fit_to_person_*`).
- **`muscle/whole-arm-1d.md`**: strength steps 69.95 (+0.77) / 49.13 (−0.14) / −0.03 N·m; 24.09 (−2.39), shortfall 32.3; 54.62, 0.781; 65.98; shares 45 / 24 / 17 % and 41 / 29 / 11 % (`arm.rs::elbow_strength_steps_read_as_the_chapter_says`); the Frey-Law table and its text, Pinter +0.42 / +2.48 / −2.08 / −2.10 and +3.10, straightening 33.5 → 28.6 N·m and 49.1 N·m at 90° (`atlas_arm` Frey-Law and both Pinter tests, printed); Holzbaur 0.94 / 0.81 (0.806), ECRB's 0.27 N·m of extension at M2's size gone (`atlas_arm::elbow_strength_compared_with_each_man_of_holzbaur_2007`; `tools/research/e2/out_strength_M2_e2.txt`); weight curl 10.89 / −0.35 J, no weight 3.32 / 0.35, fast 11.61 J and 0.49°, stretching 10.96 / 10.25 J, 8.1 N·m short (`arm.rs::weight_curl_gives_the_numbers_its_chapter_quotes`); held kilogram ECRB 0.15, the stretching run ends within 0.02° and gains 11.05 J (`atlas_shoulder` ×2).
- **`arm/carpus.md`**: 19.76 N·m (+2.36), 23.03, straightening's greatest 6.78 N·m at −17°, 18.35 at −40°; Table 1 4.20 / 10.58, 6.78 / 5.80, 8.40 / −2.35; greatest 8.40 (−0.50) and 10.58 (−0.21); neutral −1.05 SD (`arm.rs::wrist_strength_steps_read_as_the_chapter_says`; `atlas_forearm` Delp tests, printed).
- **`solving/line-and-tissue.md`**: lines 7.3 N·m at 110° (11.3 %), 2.6 N·m at 20°; step 3 now says the lab ranks the lines by moment (`arm_catchup.rs::beside_the_bodies_reproduces_the_worked_example`).
- **`joints/passive-elbow.md`**: rest 51.4° (−2.16 SD); ECRB's relaxed pull +0.004 N·m at 50–60°, the muscles' zero 53.5 → 53.8° (`real_elbow_round19`, printed; `tools/research/e2/out_relaxed_e2.txt`).
- **`arm/limits.md`, `accuracy/disagreements.md`, `accuracy/evidence.md`**: the count (1,549 / 46 / 141 after merging GPU1; 42 against measurement), Holzbaur wrist extension 0.454 passing a model-own window, the Gray check passing on ECU and ED, the rest 51.4°, wrist across studies −1.77 SD, Lieber printed; R50a's corrections of the Lieber and Gray readings; held-wrist grip 30 % at 45° (31 % before E2; the chapter's 13 % was stale).
- **`joints/real-elbow.md`**: the curl table 0.019°, 10.848 / 10.904 J, 881 / 1,959 steps; overlap 25.9 %; 168 N holding (`real_elbow.rs::the_real_elbow_curls_…`); the lab's held forces 167 / 271 / 248 N and 152–293 N (`joints.rs::the_real_elbow_agrees_…`); J21's map section keeps its 26.2 % with a note. The largest of the thirteen lever comparisons is now ECRB's 1.83 mm (`joints.rs::flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives`).

**Still to do (book pass):**
- `joints/passive-elbow.md`'s table column "Own-mesh stage 4b": the moments beyond straight were not re-read on E2's model (their test passes).
- `arm/limits.md` item 6: the braced grip's "6 % at 30°" was not re-read (the test fails on the base and here).
- ~~ECU's line against Ettema (R50a section 4.2, test 4) is the next like-for-like check; until then the chapters say Gray has ECU straighten the elbow and say nothing of Ettema's ECU.~~ Done in E3.
- **Book pass W9 (done, 2 December 2026):** passive-elbow: a note that the stage 4b column's moments were Q2's, not re-read; limits item 6: 23 % braced (H2s), 29 % held, Di Domizio met.

## E3 — elbow round E3 (every forearm muscle Ettema strung, like for like; `reports/elbow-e3.md`)

No model file changed, so no quoted model number moved. Applied in this round, each number with the test that prints it:
- **`muscle/moment-arms.md`**, new section *Every forearm muscle beside the same strings*: the table of model levers at 60 / 85 / 110° mid-prone (brachioradialis 56.6 / 71.6 / 76.8; ECRL 19.1 / 24.3 / 25.4; ECRB 4.6 / 5.0 / 4.4; PT 14.7 / 18.1 / 18.6; FCR 11.4 / 12.7 / 11.6; FCU 0.8 / 5.0 / 8.4; ECU −5.5 / −4.9 / −3.4 mm) and the three arms' ranges (`atlas_forearm::the_*_line_turns_the_elbow_as_ettemas_three_arms_do`, printed); the axis 4.7 mm distal and 5.7 anterior of EL, ECU's footprint 3.7–9.0 mm below it, every point extending by 1.9–8.9 mm, Ettema's fitted ECU screws 3.8–13 mm above, `gan2024`'s exit 9.2 ± 5.2 / 11.4 ± 4.1 mm and the footprint still extending there (−4.4 to −7.3 at 60°, −0.3 to −5.0 at 85°), FCR from Frangiamore's centre 6.9 / 8.4 / 8.5 mm, PT's peak 18.8 mm at 101° (`tools/research/e3/strings.py`, `out_strings.txt`, derived; the PT peak from `elbow_moment_arms_compared_with_murray_2002`'s print).
- **`arm/anatomy.md`** step 3: one paragraph on Ettema's ECU (1.3–15.9 mm, measured); no model number changed (`arm_part.rs::joint_levers_steps_read_as_the_chapter_says` still reads −4.699 / −0.972 and −4.373 / −2.868 mm).
- **`arm/limits.md`**: a paragraph on E3's six tests.
- **`accuracy/disagreements.md`**: the count 1,551 / 50 / 141, 46 against measurement, the elbow 18; the textbook entry rewritten (ED only); the four failing lines with their causes; the triceps item gains Murray 2002 Fig. 5 (helper's figure reading: medians 22 / 19 / 17 mm at 60 / 90 / 119°, every arm below 21 mm at 90°; not checked) and the model's 24.5 / 22.8 / 18.5 mm (`tools/research/e3/out_triceps_levers.txt`).

**Still to do (book pass):**
- `muscle/moment-arms.md`'s *Check against measurement* says the wrapped triceps is "constant once the tendon lies on the cylinder"; when the triceps build change (E3 section 5) lands, that paragraph and the triceps row move.
- Murray 2002 Fig. 5's medians in `accuracy/disagreements.md` are the helper's eye reading; replace them with a proper digitisation (data request 1.E3) before any test uses them.
- **Book pass W9 (done, 2 December 2026):** moment-arms' check paragraph now points to E4's section (the teaching cylinder against the arm's surface); Murray Fig. 5 was digitised by E4.

## E4 — elbow round E4 (the triceps on the olecranon; Murray 2002 Fig. 5 digitised; the supinator's humeral part staged; `reports/elbow-e4.md`)

`arm.json` changed (the triceps heads' surfaces), so model numbers moved. Applied in this round, each number with the test that prints it:
- **`muscle/moment-arms.md`**, new section *The triceps's lever falls as the olecranon turns*: Murray's means 22.5 / 21.8 / 18.9 / 16.5 mm at 40 / 60 / 90 / 120° and ranges (`a_murray2002_fig5_triceps_moment_arms.csv`); the heads' levers 24.7 / 22.6 / 19.7 / 16.7 (long), 24.5 / 23.0 / 19.9 / 16.0 (lateral), 24.5 / 23.8 / 20.5 / 15.6 (medial) at 30 / 60 / 90 / 120°; peaks 24.5–24.7 mm at 30–38°; clearance 5.2 / 3.9 mm into the humerus at 145° (`atlas_arm.rs::the_triceps_lines_turn_the_elbow_as_murrays_ten_arms_do`; build report); the supinator part 0.9–2.0 and 0.1 mm (`atlas_forearm.rs::the_supinators_humeral_line_…`, ignored, variant `supinator-humeral`).
- **`muscle/whole-arm-1d.md`**: strength steps 70.60 (+0.82) / 42.69 (−0.69) / −0.04 N·m; 23.67 (−2.42), shortfall 32.7, held back 5.13; 55.11, 0.781; 66.54; both Frey-Law tables and the new straightening paragraph (`arm.rs::elbow_strength_steps_read_as_the_chapter_says`; `atlas_arm.rs::elbow_strength_compared_with_frey_law_2012`); the weight curl 10.90 / −0.34 J, brachialis 0.22, 3.33 / −0.34 J, 11.62 J / 0.50° / 0.58, 10.26 J, 0.21 s (`arm.rs::weight_curl_gives_the_numbers_its_chapter_quotes`); the stretching tendons' 0.43 J (`atlas_shoulder.rs`); joint-levers step 6 −19.70 mm, the medial head's tendon 21.5 mm.
- **`arm/scaling.md`**: worked example 69.80 / 78.28 / 78.17 / 1.000 and 35.10 / 39.36 / 39.36 / 0.632; the men's straightening column 0.63 / 0.80 / 0.98 / 0.59 / 0.82, mean 0.76; the women's 1.07 / 0.90 / 1.26 / 1.15 / 1.54; M4 79.68; M2 1.336 / 1.096; means 1.135 / 1.004; "four of the six columns" (`arm_part.rs::fit_to_person_*`); Holzbaur 0.95 / 0.70.
- **`arm/anatomy.md`**: triceps long −19.70 mm, 571.8 N, −11.27 N·m; negative side −35.99 N·m (`arm_part.rs::joint_levers_reproduces_the_worked_example`).
- **`joints/real-elbow.md`**: the curl table 0.020°, 10.854 / 10.908 J, 881 / 1,980 steps; overlap 26.0 %; peak 438 N (414, 42), 167 N holding, 22.3 and 8.5 times (`real_elbow.rs::the_real_elbow_curls_…`); the lab's holds 166 / 271 / 251 N and 143–295 N (`joints.rs::the_real_elbow_agrees_…`).
- **`joints/passive-elbow.md`**: rest 50.2° (−2.28 SD), stiffness 0.589 N·m/rad (−1.39 SD) (`real_elbow_round19`); the muscles' zero 53.8 → 54.4° and the long head's −0.151 N·m at 60° (`elbow_parts relaxed`, `tools/research/e4/out_relaxed_e4.txt`).
- **`accuracy/disagreements.md`**: the count (1,555 / 50 / 143, after merging J22); Pinter +2.13 / +4.02 SD; stiffness; the rest; the curl's 26.0 % and 438 N; the triceps item now a passing test; the staged supinator part.

**Still to do (book pass):**
- `muscle/moment-arms.md`'s *Check against measurement* still describes the second laboratory's wrapped triceps (a cylinder on the hinge, a teaching model); a sentence pointing at E4's section would help.
- `joints/passive-elbow.md`'s other postures and the "who pulls" survey were passive round M1's and were not re-run on E4's model.
- **Book pass W9 (done, 2 December 2026):** the same moment-arms sentence; passive-elbow's other postures are labelled not re-run (needs the survey).

## J22 — joint round J22 (R51a's stiffening law built, run and left staged; `reports/joints-j22.md`)

**Done:**
- **`joints/contact.md`**, *Deep overlaps*: the third law, p = A (e^{B d/h} − 1); B 9.0 from `robinson2016cartilage` (derived; 6.4-fold from 10 to 30 %); A = S/B; meant to 30 % (the unit test `the_stiffening_law_is_its_energys_derivative_…` pins the values).
- **`joints/real-elbow.md`**:
  - New subsection *A law that stiffens as cartilage does*:
    - 2.09 / 7.21 / 19.83 MPa against 1.36 / 2.87 / 4.59 at 10 / 20 / 30 % (unit test);
    - the curl 17.9 % at 5.75 MPa, B 6 20.3 %, B 12 16.1 %, peak 435 N (ulna 423, radius 20) (`real_elbow.rs::the_real_elbow_curls_…` on the staged files and with `ELBOW_DEFINITION` at B 6 and 12);
    - T4k 67.0 → 93.2 %, Markolf varus 15.3 → 0.6 %, stiffness +110 % and +83 % at A/7 (`real_elbow_round9::t4k_…`, `rigs.py`);
    - the radial head's 17–32 mm² against 76 ± 27 (`real_elbow_seating::contact_area_…`);
    - 58 % at 12.4 MPa and 36 % at 39 MPa (T4k's new print).
  - *Why the curl presses past the quarter*: the last bullet adds Robinson's human curve.
  - Lab steps 3 and 4: the notice's new wording.
  - Summary bullet extended.
- **`accuracy/disagreements.md`**, *The real elbow's cartilage in the curl*: J22's 17.9 % on the staged law and T4k's 93.2 % against 57.2 ± 18.2 %.

**Still to do:** none from this round. If the seated radial head's seat is corrected and the law is then adopted, every number of the curl table, the energy table, the lab's worked examples (real elbow, joint balance, opening, levers) and the rig table moves; the re-pins are listed in the report, section 3.4.
- **Book pass W9 (done, 2 December 2026):** nothing to do.

## J23 — joint round J23 (the rigs' validity check; the seated radial dish from its measured depth and diameter; the laws compared again; `reports/joints-j23.md`)

**Done:**
- **`joints/real-elbow.md`**, *A law that stiffens as cartilage does*: the "Why" bullet replaced.
  - 91 mm² mean radiocapitellar area in Smithson's rig on the old dish (`real_elbow_round9::t4h_…`, J23's base);
  - 12.35 MPa and the whole dish in Kahmann's rig (`t4k_…` and `radiocapitellar_contact_map_in_kahmanns_rig`);
  - griswold2023's 12.3 mm is the rim's; the dish 2.03 mm deep, 17.1-18.6 mm across, 20.6 mm (derived), 21.1 / 18.7 mm measured; the new dish 17.7 mm across, bearing 2-16° (`elbow-seated-report.md`; `t5_sagittal_…` bearings);
  - Kahmann's 67.0 % read at 61.7 % overlap; 54 % and 23 % for 10.1 MPa under the two laws (derived);
  - T6h at 0°, +45°: 47.0 against 40.7 mm² (T4h on both laws);
  - 45.7 MPa and 100 % with the stiffening law in Kahmann's rig at 60°; Geyer's neck about 2 mm too volar in pronation (−2.04 against +0.7 mm).
  - Summary bullet rewritten.
- **`joints/contact.md`**, *Deep overlaps*: one sentence on the rigs' validity check.
- **`accuracy/disagreements.md`**, *The seated elbow in the cadaver rigs*: a J23 bullet (12 of 12 ulnar areas; 59.5 against 67.8 mm²; Markolf held 68.8 %; Kahmann 69.7 % read past the bound).

**Still to do:**
- The bullets above it in *The seated elbow in the cadaver rigs* (Markolf free 75.3 %, Roth released 0.68, Solitro's neutral zone 1.67°, "10 of 12" areas) are joint rounds 17-18's. On the corrected dish they read 75.2 %, 0.47 (past the bound), 1.35° and 12 of 12 (`reports/joints-j23.md` section 2.4); the J23 bullet states the new ones, and the older bullets should be folded into it at the next book pass.
- `joints/surfaces.md`, *The seated elbow*: it lists three ways the seated surfaces differ and does not mention the dish. Add the 20.6 mm dish (17.7 mm across) there.
- **Book pass W9 (done, 2 December 2026):** disagreements "The seated elbow in the cadaver rigs": the joint rounds 17–18 bullets folded into the current (J25/J27) readings, J23's kept as history; surfaces.md: the dish (20.6 mm, 17.7 mm across, 3.2°, the 1.16 mm slide).

## J24 — joint round J24 (the radius through forearm rotation; the forearm axis's proximal point from `oki2019`; `reports/joints-j24.md`)

**Done:**
- **`joints/forearm-rotation.md`**:
  - *A worked example*: the closing paragraph rewritten; `oki2019`'s 0.0 / 0.4 mm and `vanloon2025`'s 0.51 mm; 0.78 mm of orbit at 0.4 mm (derived).
  - *The head's play, fitted*: a J24 paragraph (the orbit was in the reading only; about 2 mm of it front to back, derived; the head's own travel 0.89 mm unloaded and 1.39 mm at 10 N, backwards; `real_elbow_round4::t5_head_travel_with_the_muscles_acting`).
  - The evidence table's head-travel row; the first summary bullet.
- **`joints/real-elbow.md`**, *A law that stiffens as cartilage does*: three J24 bullets (Geyer's −1.87 mm taken apart, from `real_elbow_round3::t5_sagittal_radiocapitellar_offset_against_geyer`: the axis 1.5 mm in front at neutral, the 7.2° neck line, the 1.7 mm push back; `schamberger2024`, `vieider2026`, `sandman2016`; the fit rotation and the 3.8 mm offset from `elbow-seated-report.md`; the stiffening law's T6h 51.2 → 43.3 mm² and T3o 52.8–57.1 → 40.1–44.8 %).

**Still to do:**
- `joints/real-elbow.md`, the cadaver-rig table: Kahmann's row quotes joint round 18's 63.2 %. On J24's model T4k reads 66.7 % at 1,000 N in 60° of pronation, past the law's bound (radial head 67.2 %), so the row should say it fails on validity (as since J23). Markolf: free 75.1 %, held 67.0 %, varus 20.8 % read with the ulna at 78.1 % (`real_elbow_round9`).
- `joints/forearm-rotation.md`, the evidence table: Smithson's mean share 64.1 % (was 69.3 %), 12 of 12 ulnar areas (was "10 of 12"), Roth's released secant 0.51 past the bound (was 0.68), Markolf free 75.1 %, Kahmann 66.7 % past the bound (`real_elbow_round9`, J24).
- `joints/surfaces.md`, *The seated elbow*: the forearm axis passes 0.4 mm from the head's centre (J24); the dish's axis is 18.9° off the forearm axis, the capitellum's centre 3.82 mm off the head's line, the radius slid 0.82 mm (`elbow-seated-report.md`).
- `accuracy/disagreements.md`, *The seated elbow in the cadaver rigs*: Geyer's offset against Schamberger, Vieider and Sandman (radius 0.4–1.8 mm behind the capitellum's centre); the model's axis about 2.5 mm in front (J24 section 2.1).
- **Book pass W9 (done, 2 December 2026):** surfaces.md (superseded by J25's numbers, written); disagreements: Geyer's offset against Schamberger, Vieider and Sandman (positive = radius behind the centre).


## J25 — joint round J25 (the forearm seated where the capitellum's centre was measured against its axis; `reports/joints-j25.md`)

**Done:**
- **`joints/forearm-rotation.md`**:
  - **New subsection, *Where the axis passes the capitellum*:**
    - R52a's +0.33 ± 1.94 / +0.68 ± 0.77 mm, sexes equal (F +1.59 / +1.17, M −0.93 / +0.20; sex and size not separable);
    - the atlas's −1.61 / +3.27 mm;
    - the derived seat (5.25°, 2.74 mm, scatter 0.48 → 0.70 mm; `elbow-seated-report.md`);
    - the dish 3.2° (was 18.9°), the head on its neck 4.3°;
    - the 60° pre-load −0.155 → −0.032 mm (`real_elbow_round9` seat lines);
    - the head's travel 0.42 / 0.61 mm (`real_elbow_round4::t5_head_travel_with_the_muscles_acting`);
    - the fit rotation's spread 0.11 mm (1.96 before; `elbow-seated-report.md`).
  - **The check table, at J25's numbers:**
    - Smithson 78.8 % and 7 of 12;
    - Kahmann 68.5 %, invalid (radial head 62 %, olecranon 54 %);
    - Markolf free 82.0 %; Roth released 0.72, invalid;
    - head travel 0.42 / 0.61 mm, FAIL; glide 2.57 mm;
    - the axis 0.47 mm from the ulnar head's centre (`druj_axis.py`);
    - a new capitellum row (a calibration; the variant reads +0.12 / −0.33 mm).
    - This clears J24's "still to do" for this table.
  - **Other edits:**
    - *What this model leaves out*: the hand-loaded rig line rewritten, and a bullet on the capitellum centred on the flexion axis (`veeger1997`; 0.3 mm);
    - a summary bullet.
- **`joints/real-elbow.md`**:
  - **The cadaver-rig table, at J25's numbers** (`real_elbow_round9`, `real_elbow_round3`); this clears J24's "still to do" for the table:
    - Kahmann 68.5 %, invalid;
    - Smithson 78.8 % and 7 of 12;
    - Pfaeffle's held alignment 71.4 % (membrane 15.8 %, TFCC 7.7 %);
    - Shepard's varus case 47.4 / 19.5 %;
    - Markolf free 82.0 %;
    - Roth 1.34 / 0.72 and Solitro 1.53 / 0.79, all past the bound.
  - ***A law that stiffens as cartilage does*:**
    - a J25 bullet with five sub-bullets: Geyer +2.77 / −2.01 (along the axis +0.5 / −0.1); the pre-load and the fit rotation; Kahmann; Smithson; the axes and the carrying angle;
    - the stiffening-law bullet on J25: T3o 56.1–61.3 → 42.0–47.3 %, T6h 7 → 4 of 12, curl 17.9 / 26.0 %.
- **`accuracy/disagreements.md`**, *The seated elbow's axes and carrying angle*:
  - the axes 0.3 mm apart at 97.3°;
  - the carrying angle −1.9°;
  - the hand-loaded rig after J25;
  - the plan: the capitellum off the flexion axis.

**Still to do:**
- **`joints/surfaces.md`, *The seated elbow*.** It supersedes J24's item for this chapter (0.82 mm, 18.9°, 3.82 mm). The numbers (`elbow-seated-report.md`):
  - since J25 the ulna's seat is the notch's fit made to put the capitellum's centre at R52a's mean against the forearm axis;
  - the radius slides 1.16 mm;
  - the dish's axis lies 3.2° off the forearm axis, and C 0.66 mm off the head's line;
  - the forearm and flexion axes are 82.7° and 0.3 mm apart.
- **`joints/forearm-rotation.md`, *The distal joint's cartilage*.** The clearance is 2.32 mm on J25's seat (was 2.23 mm; `tools/research/jr17/druj_contact.py`, `elbow-druj.json`). The arithmetic line `0.95 + 1.28 = 2.23 mm` becomes 1.04 + 1.28 = 2.32 mm.
- **`joints/passive-elbow.md`, the rest table** (after J25):
  - rest 51.3° (−2.17 SD), stiffness 0.705 N·m/rad (−1.04 SD) (`real_elbow_round19`);
  - the olecranon's stop first carries at −1.4° (was −3.2°; `real_elbow_round17`).
- **Any chapter quoting the olecranon stop's fitted meeting angles.** They are now +1.23° (cartilage) and −2.19° (bone), where they were −1.58° and −4.65° (`tools/research/jr17/olecranon_contact.py`).
- **Book pass W9 (done, 2 December 2026):** surfaces.md "Where the seated forearm sits" (+0.33 / +0.68 mm, 1.16 mm, 3.2°, 0.66 mm, 82.7° and 0.3 mm); forearm-rotation: 1.04 + 1.28 = 2.32 mm (and the summary, leaves-out, glossary *clearance*); passive-elbow: rest 51.3° (−2.17 SD), stiffness 0.705 (−1.04 SD), the stop 1.4° (−0.51 SD, derived), the olecranon's meeting angles +1.23° / −2.19° in the stop table, check table and summary; real-elbow's seated passages and limits' relaxed elbow likewise.

## GPU2 — the tissue's assembly on the GPU (`reports/gpu2-cuda-assembly.md`)

- **`solving/linear-systems.md`, new subsection "Building the matrix on the card"** (written in the lane): the arm's 3,424 bricks, 64 threads per brick, the fibre laws and contact on the CPU, agreement to a few parts in 10¹⁶; measured on the default curl (base `e319e91a`, 45 W, CPU contended): 3,940 s against 9,902 s, 0.21 against 0.44 s an iteration. Re-check if the machine, the model or the back end changes. The summary bullet says the card can build the matrix.
- `solving/two-runs.md` could add the CPU's own spread on this base (`lm=100.001`: 0.83°, 0.95 N·m, 37 N, 0.086 activation) beside GPU1's older one.
- No other chapter number changed.
- **Book pass W9 (done, 2 December 2026):** two-runs.md table: the CPU's own spread 0.83°, 0.95 N·m, 37 N, 0.086, and the card's 0.70°, 0.85 N·m, 42.7 N, 0.095 (GPU2 §2.3).

## J26 — joint round J26 (the capitellum against the flexion axis; Smithson's share traced; `reports/joints-j26.md`)

**Done:**
- **`joints/real-elbow.md`**, *A law that stiffens as cartilage does*:
  - Kahmann's default corrected to 66.9 % (radial head 61 %, olecranon 54 %). J25 quoted 68.5 %, which is the round-10 forearm's line in `real_elbow_round9`. Corrected in the rig table and in the J25 bullet.
  - The J25 bullet's "cause not yet traced" and "1.9 to 4.3 mm" sentences now point to J26.
  - Two J26 bullets:
    - **the capitellum against the flexion axis**: +0.35 / +0.31 mm; 86.0 ± 3.2° against `bottlang2000`'s 86.1 ± 2.5°; the trochlea's own axis 82.0°; the axes +0.03 ± 1.94 mm apart at 95.45 ± 1.95°; the toggle's effects; the atlas's 90.4°;
    - **Smithson traced**: the force 18–23° → 5–9° off the axis; the causes ruled out; the membrane 6.9 % against 19 %.
- **`joints/forearm-rotation.md`**:
  - *What follows*: the hand-loaded bullet carries J26's trace.
  - The check table: Kahmann 66.9 %; Smithson's row notes the old pass.
  - *What this model leaves out*: the hand-loaded bullet gains the membrane's 6.9 %. The capitellum bullet is rewritten as "measured, and not needed".
  - The summary bullet.
- **`accuracy/disagreements.md`**, *The seated elbow's axes and carrying angle*:
  - the axes like for like;
  - the capitellum and the flexion axis;
  - the carrying angle's source (the atlas's 90.4°);
  - the hand-loaded rig, traced.
  - The "planned" line is gone.

**Still to do:**
- **`joints/surfaces.md`, *The capitellum*.** Two things to say:
  - the ball sits on the flexion axis, as measured (J26: 0.47 mm on the donors, within the method's repeatability);
  - the capitellum is not coaxial with the trochlea's own axis (2.2 mm).
- **J25's still-to-do items stand**, because the default seat is J25's.
- **Book pass W9 (done, 2 December 2026):** surfaces.md "The capitellum on the flexion axis" (0.35 / 0.31 mm, 0.47 mm, 2.2 mm off the trochlea's own axis, 82.0 ± 3.9° against 86.1 ± 2.5°).

## ST8 — soft-tissue round ST8 (the front of the upper arm's section; the probe across the limb; the arm's membranous layer; `reports/soft-tissue-st8.md`)

Applied in this round:
- `arm/skin-and-fat.md` section 6, after the sections' bullets: why the front of the upper arm's section is stiff (the
  fascia unstretched 316, no septa 561, neither 753 mm/MPa; the closed compartment in plane strain, judged; the 3-D
  section did not finish; `tools/research/st8/out/ua_a.txt`, `ua_a_3d.txt`); the probe held on its line (MULTIS's
  protocol; a free probe slides off; the side force across the limb from the probe's own axes, 0.09 / 0.07 / 0.25 /
  0.26 against the model's 0.26 / 0.15 / 0.27 / 0.23; `out/probe_axes.txt`);
- section 9: the arm's two fat layers cross from the first balance (slide 6 mm, drift 1.9 mm, crossing 2.9 mm, 3.8 mm
  straightened; `out/sweep_membranous.txt`) and the fix does not yet balance there;
- section 10 and the summary.

For the book lane (not done here):
- `arm/limits.md` ("Fat", "Skin"): the sleeve's membranous layer crosses; UA_A's section stiff for a judged reason.
- `solving/` could add the free probe on a convex limb as a worked example of an unstable frictionless contact.
- **Book pass W9 (done, 2 December 2026):** limits' Fat row (UA_A's section too stiff for a judged reason; the membranous layer) and Skin row; trust.md: the free probe on a convex limb as a worked example.

## ST7 — soft-tissue round ST7 (the fat's layers under large slide; MULTIS's probe face; `reports/soft-tissue-st7.md`)

Applied in this round:
- `arm/skin-and-fat.md` section 6: the two front sections' three solver faults and their fixes (the tie's held planes,
  the folds' stiffness, the one-way tie); MULTIS's probe face from its own meshes (`multis-probe-stl`); the sections'
  table (UA_A 301, UA_P 544, LA_A 197 / staged 238, LA_P 326 / 296 mm/MPa; `tools/research/st7/out/sections.txt`);
  after the forearm-ratio table, a paragraph with ST7's flat block (525 / 1,003 / 294 / 351; LA_P over four meshes
  338–356 and 290–299; `plane.txt`, `mesh_la_p.txt`): LA_P no longer separates the ratios, LA_A's section does;
  section 10 and the summary.

For the book lane (not done here):
- Section 6's ST5 table (562 / 1,079 / 315 / 398) and the forearm-ratio table (348–398 → 310–325; section 407 → 330)
  are kept as the history the text tells; a later pass may fold them into ST7's numbers.
- `solving/` could take the three faults as a worked example: a held plane has no curvature; the Gauss–Newton part leaves
  out a faceted surface's folds; a one-way tie lets the other face through. And the crossing check read anywhere.
- `arm/limits.md` ("Fat"): UA_A's section too stiff; LA_A counted.
- The glossary could add **Gauss–Newton stiffness** if not there.
- **Book pass W9 (done, 2 December 2026):** trust.md: the three faults and the crossing read everywhere as worked examples; limits' Fat row (UA_A too stiff, LA_A counted); glossary *Gauss–Newton stiffness*. The ST5 and forearm-ratio tables kept as the history the text tells (judged).

## ST6 — soft-tissue round ST6 (the forearm's cross-fibre ratio staged; the anterior sections; `reports/soft-tissue-st6.md`)

Applied in this round:
- `arm/skin-and-fat.md` section 6:
  - the staged forearm ratio (0.61 from `yin2018swe`'s FCR, 10 M / 10 F, abstract only; extensors by analogue,
    `smith2023mre`, `romano2021`), with its table: back of the forearm 348–398 → 310–325 mm/MPa over five meshes,
    section 407 → 330, against 263 ± 102 (`tools/research/st6/out/mesh_bands.txt`, `sections.txt`);
  - the back of the upper arm's section 856 (was 860);
  - the two front sections unresolved, with the traced cause;
  - section 10 and the summary.
- `tissue/fibres.md` ("Separate resistance to shear"): the staged forearm ratio.
- `arm/limits.md`: the "Fat" row.

For the book lane (not done here):
- `solving/` could describe the probe's active-set contact on a curved section, and the layers-crossed check
  (`soft_tissue_block`, ST6) as an example of a fault caught before it becomes a reading.
- The glossary could add **membranous layer** if not yet there (the chapter uses it), and **abstract-only input**.
- When the staged curl has run with `matrix-anisotropic:forearm`, the chapter's sentence "becomes the forearm's default
  only after..." needs its outcome.
- **Book pass W9 (done, 2 December 2026):** trust.md: the layers-crossed check as a fault caught before a reading; glossary *membranous layer*, *abstract-only input*. The staged ratio's outcome was already written (the default since its curl met every check).

## J27 — joint round J27 (the humerus's axis as Bottlang read it; the carrying angle's source; the membrane's toe; `reports/joints-j27.md`)

**Done:**
- **`joints/real-elbow.md`**, *A law that stiffens as cartilage does*:
  - the rig table: Kahmann 65.3 %, Smithson 76.6 %, ulnar areas 8 of 12, Pfaeffle's neutral rig (67.7 % of the elbow's force; membrane 20.7 %, TFCC 6.8 %, 72.5 % to the proximal radius), Shepard's varus rig (51.9 % / 18.5 %), Markolf's free rig (80.6 %);
  - the J26 bullets on the carrying angle and the membrane now point to J27;
  - two J27 bullets: **the humerus's axis as Bottlang read it** (86.7°; the donors 85.2 ± 2.9°; the atlas head 16 mm medial of its shaft; the carrying angle between the shafts −2.7° against 10.3 ± 5.4° and 8.5°; the ulna's 84.0° against 94.6 ± 3.8°; the mean bones 95.5° and 10.7°), and **Pfaeffle's rig like for like** (6.7 % straight, 15.7 % at 90°; the rest gap 0.09 → 0.74 mm; the toe to 1 %; 20.5 %, 92 N, 51.9 %, 10.5 %; Smithson 76.6 %, 8 of 12).
- **`joints/forearm-rotation.md`**: the membrane's toe in *The membrane, from its footprints*; two J27 bullets after J26's trace; the check table (Smithson, ulnar areas, Pfaeffle's and Shepard's rows new, Kahmann, Markolf free); *What this model leaves out*: the hand-loaded bullet.
- **`accuracy/disagreements.md`**, *The seated elbow's axes and carrying angle*: the carrying angle (sexes equal; the shafts; the ulna) and the hand-loaded rig (J27's reading).
- **`arm/bone-shapes.md`**, *The carrying angle*: the atlas's −1.9° since J25 and J27's finding.

**Still to do:**
- **`joints/surfaces.md`** and J26's still-to-do items stand.
- **A figure** (optional): each donor's b1 and b2' with the atlas and the mean bones, from `tools/research/j27/out_axis_shaft.json`.
- **Book pass W9 (done, 2 December 2026):** surfaces.md and J26's items written (above). The optional figure was not made.

## H2w — hand round H2w (the thumb's extrapolated strengths; the curl past its start; `reports/hand-h2w.md`)

**Model values changed: none** (`arm.json` unchanged). Test-side and solver changes only: the CMC deflection search's branch guard, the thumb readings' flags, the Jacobian's inward column.

**Done:**
- **`arm/thumb.md`**: the check table's T-P4 (5,668 N², −1.93 SD; 39 of 72 directions flagged; the base's 5,557 given, since the chapter's 5,704 was stale) and T-P5 (3,108 N², 54.8 %, −1.70 SD; 48 flagged; the base's 2,800); new paragraph *Readings beyond the measured ranges* in *The joint's own restraint* (the branch jumps, 8 × 10¹⁸ N, the corner at −32.5° / 28.7° / 49.0°, l 2.08); a *What is next* bullet (the base's ranges together).
- **`arm/fingers.md`**: the curl's row (starts; not run to its end; not known) and *The curl* rewritten (the Jacobian's nudge to 1.0000001; 10 ms numbers; 18 µs against 240 µs steps; about 17 hours); one sentence in *How the strength tests are solved* on the flags.
- **`accuracy/disagreements.md`**, the staged thumb's T-P4/T-P5 line (it still quoted H2o's 7,218 and 3,274 N²): 5,668 and 3,108 N², and the flags.

**Still to do:**
- **`arm/limits.md`**, the line on the two passive curves (line 77): the strength tests too now say which readings rest on a muscle past 1.34 (the staged thumb's, hand round H2w).
- **`accuracy/evidence.md`**: a method note: a numerical stop read as physiology (the curl's t = 0) and a solver landing on another branch of its angles (the thumb's deflection) are faults of the method, found by tracing the number back to its first wrong step.
- **`muscle/force-length.md`**, after the measured-range bullet: the strength tests now flag, as the dynamic tests do, a muscle past l 1.344.
- **Book pass W9 (done, 2 December 2026):** limits' "Two passive curves": the staged thumb's strength tests flag; evidence: the numerical stop and the branch jump in "When the method itself is wrong"; force-length.md: the strength tests flag; disagreements' staged curl entry and summary (the curl starts, not run to its end).

## J28 — joint round J28 (a measured ulna, staged; J26's forearm-axis check read signed; `reports/joints-j28.md`)

**Done:**
- **`joints/real-elbow.md`**: J26's *axes' distance* bullet (the angle had no side; the distance alone quoted); a J28 bullet block, **a measured ulna, staged** (the whole forearm 12° into varus below the coronoid; the fault pass; the rule; 95.3°, 93.7°, 8.8°, 8.5°; the cost: 2.9 mm at the PRUJ, the hand 44 mm, Kahmann 51.1 %, Smithson 78.1 %, varus membrane 55.7 %, a lost rest pose; staged until the set is replaced).
- **`joints/forearm-rotation.md`**: a J28 bullet, *the forearm axis's side* (93.65 ± 4.73°; the model 82.8°; the staged ulna 93.7°; Kim 0.57 mm, Geyer 4.53 mm, Pfaeffle 20.5 %, Shepard 91 N on it).
- **`accuracy/disagreements.md`**, *The seated elbow's axes and carrying angle*: the forearm-axis bullet (the fault pass) and the carrying-angle bullet (J28's reading and the staged ulna).
- **`arm/bone-shapes.md`**, *The carrying angle*: J28's reading along the ulna and the staged measured ulna.

**Still to do:**
- **The check tables** (`joints/real-elbow.md`, `joints/forearm-rotation.md`) show the default; no row changes this round. If `measured-ulna` is adopted, every rig row and about 30 quoted numbers change (report section 4).
- **A figure** (optional): the ulna's centreline in the frontal plane, the nine donors, the atlas and `measured-ulna`, from `tools/research/j28/out_ulna_profile.json`.
- **Book pass W9 (done, 2 December 2026):** nothing to do (figure optional, not made); limits and disagreements now list the forearm-axis check as an honest failure.

## OM5 — own-mesh stage 5 (the mean-bones set evaluated as the candidate default; `reports/ownmesh-stage5.md`)

**Done:**
- **`joints/real-elbow.md`**, J28's *what it costs* bullet: the lost rest pose was the search's, not the joint's; the sweep now splits such a step, and the reshaped ulna passes it.
- **`accuracy/disagreements.md`**, after *The variant's supination levers*: a new bullet, **the biceps's path jumps where the radius's shaft ends** (the default: 6.1 / 7.4 mm at +70° / +80° of pronation near 25–27°; the mean bones up to 16.8 mm; the energy account).
- **`arm/bone-shapes.md`**: a stage 5 paragraph after *what adoption still needs* (four measured passes gained, 18 measured checks and 2 rig criteria lost, two passes not yet counted, ten items before the swap); *The swap itself* and the summary's last bullet (from "fails 22 measured checks" to stage 5's counts).

**Still to do:**
- No default number moved this round, so no check table changes.
- On adoption (stage 5's blocker 10): the about 40 quotes and windows of report section 1.3 (`biomech_labs` `arm.rs`, `arm_catchup`, `arm_nerves`, `arm_part`, `arm_vessels`, `joints.rs`, `joints_ct_fit`; `atlas_forearm`, `atlas_shoulder`, `nerves`), including the weight curl's too-fast move (8.1 → 9.3 N·m short on the set) and the held arm's stray (5.32 → 4.45°; wrist flexion 0.96 → 1.84°).
- **Book pass W9 (done, 2 December 2026):** nothing to do.

## OM6 — own-mesh stage 6 (blockers 1–6 of the mean-bones set, worked on the variant; `reports/ownmesh-stage6.md`)

**Done:**
- **`accuracy/disagreements.md`**, *the biceps's path jumps where the radius's shaft ends*: now tested (`atlas_forearm.rs`); the rim rule built and staged; on the default it removes both jumps and moves no other biceps reading; on the mean bones the end's jump goes and a winding-window jump (up to 10.4 mm) remains.
- **`arm/bone-shapes.md`**: a stage 6 paragraph after stage 5's (the seat re-applied: Lee 0.44 mm, Kim's earlier pass a fault pass; the biceps's rim rule; the ulnar nerve's strain 8.4 % and slide 12.1 mm; what is not cleared; Pinter's shape on the set withdrawn as a fault pass), and *The swap itself*.

**Still to do:**
- No default number moved this round (the rim rule is staged), so no check table changes.
- **When `[shaft_rims]` is turned on in the default** (after tissue round T24): `accuracy/disagreements.md`'s bullet loses "staged" and "until then the new test fails on the default"; **`arm/anatomy.md`'s *Try it by hand* step 4** (the shoulder at the side, raised sideways): latissimus dorsi superior 6.394 → **7.724 mm**, with `biomech_labs` `arm_part::joint_levers_steps_read_as_the_chapter_says` re-pinned (its old path ran through the humerus there). No other quoted number moves (the workspace with the rule on: only that quote and the continuity test change).
- On adoption of the set (stage 5's blocker 10): `nerves.rs`'s last line in `the_corrected_landmarks_lie_where_the_measurements_put_them` pins R23a's atlas arithmetic (−13.2 mm; −15.9 on the mean bones' landmarks) and becomes variant-aware or is re-pinned with a comment.
- **Book pass W9 (done, 2 December 2026):** done by D1.

## GPU3 — the matrix kept on the GPU, the fibre laws there, condition numbers, mixed precision (`reports/gpu3-device-resident.md`)

- **`solving/linear-systems.md`, new subsections "Keeping the matrix on the card" and "Thirty-two bits after all?"** (written in the lane): the reduced stiffness kept on the card (12.6 MB back and 9 MB out again per iteration before), the contact blocks the only part of the matrix that crosses, the same states to the last digit on the curl's first 12 steps; the bricks' forces summed and the arm's fibre laws evaluated on the card; copied back per Newton iteration about 21 → under 7 MB (12-step run, base `b630cd0a`, 45 W, CPU contended); condition numbers of the curl's matrices 10⁴ to 2 × 10⁹, about 10⁷ in the middle, 10⁴ to 5 × 10⁶ scaled; the 32-bit factor 1.7 times quicker, the solves nine times slower, 5–6 refinements a solve and one in eight falling back. Re-check if the machine, the model or the back end changes. The summary bullet says the card can keep the matrix between the steps.
- The subsection "Building the matrix on the card" still says the fibre laws stay on the CPU; that is GPU2's state, and the next subsection says they moved. A later pass could merge the two.
- `solving/two-runs.md` could add the CPU's own spread on this base (`lm=100.001`: 0.41°, 0.64 N·m, 45 N, 0.047 activation) beside GPU1's and GPU2's.
- No other chapter number changed.
- **Book pass W9 (done, 2 December 2026):** linear-systems: GPU2's subsection says the fibre laws and contact moved to the card since; two-runs.md table: the CPU's own spread 0.41°, 0.64 N·m, 45 N, 0.047 and the card's 0.61°, 0.60 N·m, 40.3 N, 0.037 (GPU3 table).

## OM7 — own-mesh stage 7 (the shoulder's measured sites and capsule ends, staged; `reports/ownmesh-stage7.md`)

**Done:**
- **`arm/anatomy.md`**, after *Coracobrachialis*: a paragraph on the measured attachment sites, built but staged (the deposit's centroids, the head's clock and margin, why they are not the default: teres minor's line through the head).
- **`arm/shoulder-girdle.md`**, *Built, but not the default*: a bullet on the capsule's humeral ends (the rule not like for like; the staged ends' IGHL lengths 39.2 and 49.1 mm against 47 and 54; the factor 12.10).

**Still to do:**
- No default number moved this round, so no check table changes.
- **When the `capsule` stage is flipped:** `arm/shoulder-girdle.md`'s factor of 5.02 (three places: *the capsule* paragraph, *Check against measurement*, *Built, but not the default*) becomes 12.10, and the capsule paragraph's ends and lengths change (report section 3.3); `atlas_shoulder.rs`'s capsule comment (5.02) likewise; the shoulder-girdle lab's worked example is unchanged on the atlas (its test passes with the stage on).
- **When `head`, `origins` or `shaft` are flipped:** the joint-levers and whole-arm labs' quotes (`arm_part.rs` ×3, `arm.rs` worked example), the held-kilogram windows of `atlas_shoulder.rs` and Holzbaur's two model-own windows (report section 3.1).
- **Book pass W9 (done, 2 December 2026):** done by D1; the flips listed have not happened.

## From tissue round 24 (ECRB in the default tissue arm; the fibres at the target's speed by default; the curl re-recorded; `reports/tissue-round24.md`)

**Done in this round** (quotes from the re-recorded curl, report section 5, and the re-pinned laboratories, section 4):
- `arm/whole-arm-3d.md`: ten bodies (ECRB described: cut at its junction, tendon of origin, 3 mm cubes), 10,289
  corners, 713 cm³; 21 line muscles; the controller's 31 = 21 + 10; the curl's paragraphs (0.09°, 1.20°, 0.40 /
  0.68 / 0.70 mm, work, 18,166 iterations, 11,149 s, −14.7 N·m, end activations, ECRB 6.0 N against 5.7, ratios
  1.31 and 0.76 as before, lateral triceps 46.3 N); the default table dated 1 December 2026; the summary.
- `tissue/muscle-3d.md`: ten bodies (8,472 nodes, 4,699 cubes, 10,289 corners), 45 pairs, the ECRB–ECRL law; the
  curl's checks; "Re-recorded (1 December 2026)"; the summary bullets.
- `solving/line-and-tissue.md`: 21 lines; the worked example (58.1 / 6.4 N·m, 9.9 %; 2.3 / 25.9 N·m at 20°); the
  run's readings from the new recording (the dated readings kept as one sentence); "The first forearm body" (passed,
  the default); the cap and belly (78.3 mm², 18.35 cm³); what the model leaves out; the summary.
- `interfaces/interface-laws.md` ("In the arm"), `muscle/moment-arms.md` (staged, then the default),
  `accuracy/disagreements.md` (46.3 N; −14.7 N·m), `arm/limits.md` (ten bodies; 46.3 N).
- `muscle/load-sharing.md`: new paragraph **The fibres' speed** in the controller's steps; the fast lift 0.33°; the new
  recording's activations (0.363, 0.224, 0.475, 0.277; ratios 1.31, 0.76).
- `muscle/whole-arm-1d.md` (fast lift: 1.42 J, 0.48°), `joints/real-elbow.md` (the curl table: 0.022° / 0.019°,
  886 / 1,965 steps, with a note).
- `solving/inertia.md`, the recording's paragraph: 1 December 2026, ten bodies, 21 lines, 0.09°, 1.20°, 18,166
  iterations, 11,149 s, 0.40 and 0.68 mm.
- `README.md`, stage 5's row: ten bodies; within 0.7 mm of one another.

**Not yet updated (for the book lane):**
- `solving/energy-ledger.md` and `accuracy/convergence.md`, wherever they quote the curl's
  counts or say nine bodies (not searched line by line this round).
- `tissue/attachment.md` speaks of "the nine bodies' 19 bound areas": true of the audit it reports; ECRB's origin is
  a tendon of origin, not a bound area, and could be named there.
- The stress file's size in `arm/whole-arm-3d.md` is the nine bodies' 8.6 MB with an estimate for the tenth; replace
  it when a stress file of the new recording is written.
- A figure (optional): the ten bodies at the curl's end, ECRB highlighted.
- **Book pass W9 (done, 2 December 2026):** energy-ledger.md and convergence.md checked: neither quotes the present curl's counts nor "nine bodies"; attachment.md's audit names the tenth body's tendon of origin. The stress file's size waits for a new stress file (not done).

## D1 — defaults round D1 (`[shaft_rims]` and the capsule stage of `[shoulder_sites]` on by default; `reports/defaults-d1.md`)

**Done:**
- **`arm/anatomy.md`**, *Try it by hand* step 4: latissimus dorsi superior 6.394 → **7.724 mm** (model-own; `biomech_labs` `arm_part::joint_levers_steps_read_as_the_chapter_says` re-pinned with a comment: its old path ran through the humerus). OM6's item done. The measured-sites paragraph: the capsule's ends are the default, the muscles' sites staged.
- **`accuracy/disagreements.md`**, *the biceps's path jumps where the radius's shaft ends*: the rule is the default, the test passes, the latissimus quote named. OM6's item done.
- **`arm/bone-shapes.md`**, stage 6's biceps line: "(the default since defaults round D1, on both bone sets)".
- **`arm/shoulder-girdle.md`** (OM7's item done): *The capsule* — the ends from the cartilage's edge by `dekker2020`'s clocks and half `momma2018`'s widths, about 0.25 N·m unscaled (was "about 0.55", which was round 2's), the factor **12.10** on the four tissue-law lines and why it is large (`ciccone2000`, `rainis2012`; derived in the report, section 3.2); *Check against measurement* — 12.10 and the IGHL lengths 39.2 / 49.1 mm against 47 (6) / 54 (7) as a check; *Built, but not the default* — the calibration bullet at 12.10, the unlike-for-like ends bullet removed.
- **`arm/limits.md`**: the calibrations table row and the eight calibrated values (12.10).
- `atlas_shoulder.rs`'s capsule comment (12.10).

**Still to do:**
- The shoulder-girdle lab's step 4 (the capsule at the ends) is qualitative and its test passes; if a later pass quotes the capsule's torque at −80°, take it from the new curve (14.8 N·m at the model's −50°, report section 3.1).
- `arm/limits.md` or `accuracy/disagreements.md` could add the capsule's stiffness under internal rotation at 90° of abduction (−8.26 N·m at 60°, against −0.34 before), which no check covers.
- **When `head`, `origins` or `shaft` are flipped:** OM7's list stands.
- **Book pass W9 (done, 2 December 2026):** shoulder-girdle "Check against measurement": 14.8 N·m at 50° outward and −8.26 N·m at 60° inward at 90° of abduction (−0.34 before), no check covering them; disagreements' capsule entry carries the −8.26.

## C1 — capsule round C1 (the shoulder capsule as a staged membrane; the capsule's end-range checks; `reports/capsule-c1.md`)

**Done:**
- **`arm/shoulder-girdle.md`**: new closing section *The capsule against its measured range (1 December 2026)*. It gives `southgate2009`'s ranges, the lines' failure (53.9° against 118 ± 22 in neutral; 13.5° at 90°; 8 of 12 readings) and the membrane: built, staged, 3 N·m at 49° with no fit, 26 N·m at rest, 37° at 30° against 140 ± 31.
- **`arm/limits.md`**: new closing section *The shoulder capsule's factor exceeds its basis (1 December 2026)*: the flag, the arithmetic (662 against about 579 mm²), the measured consequence and what carries the flag.

**Still to do (for the book lane):**
- `arm/shoulder-girdle.md`'s earlier paragraphs (*The capsule*, *Check against measurement*, *Built, but not the default*, *What this model leaves out*: "The capsule as a sheet. It is six lines with a calibrated cross-section.") predate C1. They should point to the new section, and the *Summary* could add the failed range check.
- `arm/limits.md`: the list of failing comparisons (*Nine groups of comparisons fail*) and its *Summary* should count the capsule's range check (`shoulder_capsule::the_capsule_lines_rotation_range_against_southgate_2009`), and the calibrations table's row could carry "flagged". This round appended the section and left those lines.
- `accuracy/disagreements.md` could list the lines' range failure beside the other shoulder disagreements.
- The shoulder-girdle lab's step 4 (the capsule at the ends) quotes nothing numeric; if a pass quotes the capsule at 90° of abduction, use the lines' 13.5° range.
- **If the membrane is ever made the default:** every quote of the capsule's moment, the sheet factor's rows in both chapters and the glossary's capsule entry change.
- **Book pass W9 (done, 2 December 2026):** shoulder-girdle's earlier capsule paragraphs (*The capsule*, *Check*, *Built, but not the default*, *What this model leaves out*, the summary) point to the new section; limits: group 11 (the capsule's range), the count "Eleven groups", the calibrations row flagged, the Shoulder joint row; disagreements: a capsule entry (five tests).

## OM8 — own-mesh stage 8 (the shoulder's paths under the staged sites, the elbow's quotes, the set's blockers; `reports/ownmesh-stage8.md`)

**Done:**
- **`arm/anatomy.md`**, *Measured attachment sites, built but not yet the default*: the teres minor sentence corrected (stage 7 said its line cuts through the head; it does not: the straight line clears the head, and every free line between its measured ends raises the arm); a paragraph on the parts' own measured sites (latissimus untwisted in the atlas, twisted in the deposit) and the new stage `arm_origins`.
- **`arm/bone-shapes.md`**, after stage 6's list: *Stage 8* (the nine donors' olecranon reach, 33.4 mm at 30° against Murray's top of 28.0: the default's triceps pass does not count; the head's own radius on the mean bones; what is still not cleared).

**Still to do:**
- No default number moved this round (every change is staged), so no check table changes.
- **When `shaft` is flipped:** `arm/anatomy.md` *Try it by hand* step 4: latissimus dorsi superior, "7.724 mm" (D1) on the positive side, goes to the negative side, as the textbook says: −17.12 mm, read on the base before D1 turned `[shaft_rims]` on, so re-read at the flip (re-pin `arm_part.rs` `joint_levers_steps_read_as_the_chapter_says` with a comment; the sentence "Two muscles are on the positive side ..." loses latissimus). `fit_to_person`: M1 raising sideways 0.56 (0.57 pinned; the steps' pair 0.54 / 0.89 against 0.55 / 0.90), read before D1 likewise.
- **When `origins` is flipped:** step 4's deltoid acromial 24.13 → **25.51 mm**; `fit_to_person` M1 0.60 (0.57 pinned; the pair 0.58 / 0.95).
- **When `head` is flipped:** step 4's supraspinatus 19.54 → **19.45 mm**; `fit_to_person` M1 0.59 (0.57 pinned; the pair 0.57 / 0.94).
- **When `arm_origins` is flipped** (model-own quotes; report section 3's table): `arm.rs` the elbow's strength step 16 % (17 %); the weight curl's worked example stops at its start, 7.1 N·m short, so the chapter's example takes a lighter weight or new quotes; `arm_catchup.rs` the bending moment beside the bodies (57.2 N·m pinned); `arm_part.rs` the elbow's bending at the model's size 67.00 (69.80) N·m, biceps long's force 340.1 (355.1) N, biceps short's lever −8.511 (−8.534) mm, the joint-levers chart's label ("46.7 mm, 16.58 N·m"), M1 0.54 (0.57) and the pair 0.53 / 0.86; `joints.rs` the real elbow's flexion levers.
- With any stage flipped, the held-kilogram windows of `atlas_shoulder.rs` (model-own) take the stage's values (report section 4).
- **On adoption of the set:** `atlas_arm.rs`'s triceps check becomes an honest failure (the default's pass is a fault pass, report section 5.2); the chapters that quote it as passing say so.
- **Book pass W9 (done, 2 December 2026):** nothing to do until a flip; the triceps' fault pass written into disagreements, limits and evidence (with OM9).

## C2 — capsule round C2 (the shoulder capsule as a staged fibre-reinforced membrane; `reports/capsule-c2.md`)

**Done:**
- **`arm/shoulder-girdle.md`**: new closing section *The capsule with fibres (2 December 2026)*:
  - the transverse ratios (3.3, 4.8, abstracts);
  - Kim's fold-free posture (30°, neutral) and the volume as a check (26.5 against 23.15 ± 3.48 mL);
  - the results: 3 N·m at 47°, 5.4 N·m at rest, a neutral total of 37° against 118 ± 22, 8 of 12 readings;
  - the split by part of the law (fibres 0.003 against 3.6 N·m at 30° outward with the arm down).
- **`arm/limits.md`**: new closing section *The capsule membrane's ratios rest on abstracts (2 December 2026)*: the flag (gap rank 28), Rainis's contrary abstract, the failed checks.

**Still to do (for the book lane):**
- C1's list stands (the earlier capsule paragraphs of `arm/shoulder-girdle.md` and `arm/limits.md`'s counts predate both rounds).
- `arm/limits.md`'s list of failing comparisons could add the fibre membrane's two failing checks only if it counts staged models; it does not now (judged: leave it).
- The glossary could gain *tension field*, *fibre-reinforced* and *transverse ratio* if a pass adds the capsule's membranes to the glossary.
- Every number quoted is on the committed 72 × 18 mesh; converged values (report section 4) are 5.02 N·m at 54.7° and 4.53 N·m at rest. A chapter that quotes the converged values should say so.
- **Book pass W9 (done, 2 December 2026):** glossary *fibre-reinforced membrane*, *transverse ratio*, *relaxed energy*; shoulder-girdle: the 72 × 18 mesh's numbers and the converged 5.02 N·m at 54.7° and 4.53 N·m at rest.

## GPU4 — the contact terms on the GPU (`reports/gpu4-contact-device.md`)

- **`solving/linear-systems.md`, new subsection "Contact on the card"** (written in the lane): the bones' contact, the muscles kept apart and the filler's tethers on the card; 51,600 points read against the bones' grids and 9,300 planes an evaluation, about 60 and 200 pressing, about 900 tethered points; one byte per point back; the bones' and planes' energy, forces and blocks the CPU's to the last digit, the tethers' to the last digit of `tanh`, `exp`, `log1p`; on the curl's first 12 steps an assembly 40–54 ms instead of 70–83, an iteration 148–209 ms instead of 174–272 (10–25 % less); back to the CPU per iteration about 5 MB more (the blocks between bodies), out about 1 MB less. Base `95611bac`, 45 W, CPU contended. Re-check if the machine, the model or the back end changes.
- `solving/two-runs.md` could add the kept-pair contact check's spread across runs (CPU 0.40–1.30 mm, GPU 0.40–1.23 mm over four bases): a failure of that check on one run is a stalled pressure update, not a property of the back end (report section 1).
- No other chapter number changed.
- **Book pass W9 (done, 2 December 2026):** two-runs.md: "A check that fails on one run" (CPU 0.40–1.30 mm, card 0.40–1.23 mm; 2 of 7 runs each).

## OM9 — own-mesh stage 9 (the shoulder's measured sites on by default; the olecranon's reach check; `reports/ownmesh-stage9.md`)

**Done:**
- **`arm/anatomy.md`**: the measured-sites paragraph's heading and its "staged" sentence (now the default; `arm_origins` still staged); a new paragraph *What changed in own-mesh stage 9* (the two measured gains, the three honest Ackland failures and why); *Try it* step 4 (25.51 / 20.68 mm; every textbook adductor on the negative side: subscapularis −1.400 / −2.187 / −10.80, latissimus superior −17.12, deltoid −30.49 / −13.78) and step 5 (latissimus inward; deltoid spinal −41.11 mm, 1.87 × the next); *Check against measurement* (four wrong signs, twelve over 20 mm).
- **`arm/scaling.md`**: the table's shoulder columns (M1–M5 and the mean, 0.73 / 1.25); step 2 (0.60–0.97, 1.17–1.35); *What the table shows* (twelve of 34).
- **`muscle/whole-arm-1d.md`**: *Leverage at the shoulder* (four wrong signs, twelve over 20 mm, the values, a paragraph on why); *Try it* step 9 (6.525 / 22.08 / 6.614 / −1.937 mm); *Strength at the shoulder* (0.70 / 1.10; pooled 0.93 / 1.15); Ward's sarcomere ranges; the held kilogram's paragraphs (11.40 / 10.53 J, infraspinatus 0.57, middle deltoid 0.40; stretching 0.23°, 11.94 / 11.07 / 0.46 J); the summary bullet.
- **`arm/shoulder-girdle.md`** *Strength* and **`arm/limits.md`**'s shoulder bullet: the ratios re-read on the new default (they were older than the model before this round; both given).

**Still to do:**
- `muscle/whole-arm-1d.md` *Strength at the shoulder*: "The front part of the model's deltoid has 7.6 mm of leverage for raising the arm sideways at that height" was not re-read (the abduction lever at 60°).
- **When `arm_origins` is flipped:** OM8's list stands unchanged (`arm.rs`, `arm_catchup.rs`, `arm_part.rs`, `joints.rs`, the weight curl's worked example; book pass "OM8").
- **On adoption of the set:** `atlas_arm`'s olecranon-reach check is expected to pass (the mean olecranon 33.7 mm) and Murray's triceps check to fail; the chapters that quote the triceps check as passing should then say so.
- The glossary could gain *fault pass* if a pass adds it.
- **Book pass W9 (done, 2 December 2026):** whole-arm-1d: the deltoid's 7.6 mm labelled as read on the atlas's sites, not re-read; glossary *fault pass* (pointing to *pass from a fault*); shoulder-girdle's *Built, but not the default* on OM9/OM10's numbers (five wrong signs moving, four fixed; 0.57 / 1.08; the fibre band's failure); limits group 10; disagreements' shoulder entries.

## OM10 — own-mesh stage 10 (Ackland's comparisons one by one; pectoralis major's trunk origins as fans; `reports/ownmesh-stage10.md`)

**Done:**
- **`muscle/whole-arm-1d.md`**: *Leverage at the shoulder* (eleven over 20 mm; pectoralis major middle 51 mm; the lower parts and latissimus 39 to 48 mm); two new paragraphs after it, *Each comparison on its own* (Ackland's angles and levers are glenohumeral, the scapulohumeral pulleys rode with the scapula, the trunk muscles' lines were modelled; six printed SDs; 16 of 34 within two) and *What changed in own-mesh stage 10*; *Strength at the shoulder* (1.05; pooled 1.10); the stretching run's stray (0.24°); the summary bullet.
- **`arm/anatomy.md`**: the measured-sites paragraph (the trunk origins measured since stage 10), a new paragraph *What changed in own-mesh stage 10*, *Check against measurement* (eleven over 20 mm; sixteen within the spreads).
- **`arm/scaling.md`**: the table's pulling-down column (1.21, 1.26, 1.14, 1.13, 1.30; mean 1.21) and M1's raising sideways (0.62); step 2 (1.13 to 1.30); *What the table shows* (eleven of 34).
- **`arm/shoulder-girdle.md`** *Strength* and **`arm/limits.md`**'s shoulder bullet: 1.05 fixed, 1.06 and 1.08 moving, 1.10 and 1.15 pooled, Hughes 1.10 (0.61 to 1.52).

**Still to do:**
- `muscle/whole-arm-1d.md` *Leverage at the shoulder* still says the model's shoulder blade being fixed makes the comparison looser; since this round's reading that is true only of pectoralis major and latissimus dorsi (the new paragraph says so; the old sentence could be cut in a pass).
- **When `arm_origins` is flipped:** OM8's list stands, but its strength-dependent values (fit-to-person, the held kilogram) sit on the fans now and must be re-read, not copied.
- The glossary could gain *fan* (a muscle part drawn as several lines sharing its force) and *glenohumeral angle*.
- **Book pass W9 (done, 2 December 2026):** whole-arm-1d: the fixed-blade sentence rewritten (true only of pectoralis major and latissimus dorsi); glossary *fan*, *glenohumeral angle*; disagreements and evidence: the moving-girdle test unlike, kept and flagged; the 18 single comparisons counted.

## ST9 — soft-tissue round ST9 (the sleeve's twisted elbow band; the guard the faceting cannot meet; the membranous layer settled; `reports/soft-tissue-st9.md`)

**Done:**
- **`arm/skin-and-fat.md`**: a new closing section, *The sleeve untwisted, and the two fat layers in the arm (2 December 2026)*: the twisted band (125°, 24 triangles inside out, 64 wedges left out, the angles below the elbow; the skin's area 617 cm², was 698); why a guard between two faceted layers cannot hold at the arm's 8 mm (0.45 mm on a smooth ring; about 0.5 mm of slide breaches 50 μm; 491 of 505 crossings within their own faceting); `membranous:settled` (bonded through the first balance, then the deep fat tied on the superficial fat; 0.014 mm one way, 0.89 mm at hollows the other, within 0.1 mm of their depth); the forearm's rotation (1.37 / 0.012 mm, beyond the faceting 0.22; ST4's held planes 2.30 mm); the curl stopped after sixteen steps (3.4 times the iterations; about 21 h projected), no measured check of the skin run on the corrected sleeve, still staged.

**Still to do (for the book lane):**
- **Section 9** (*In the arm*) still gives the twisted sleeve's numbers: "2,112 triangles of skin (698 cm²) over 4,162 wedges of fat ... (270 cm³)". The fixed sleeve has 2,112 triangles, 616.8 cm², 4,224 wedges, 272.25 cm³ (0.17–8.65 mm). Its paragraph *The two fat layers in the arm* (ST8's first-balance numbers on the twisted sleeve) should point to the new section.
- **Section 10** and the **Summary**'s last bullets ("In the arm's sleeve they still cross") should say: in the arm the layers stay together to the triangles' own error with `membranous:settled`, which is staged; the skin is still not a default (the curl, and the raw crossing at the 0.1 mm mark).
- `arm/limits.md` ("Skin", "Fat"): the sleeve's faces are 7–8 mm triangles whose own bulge (0.45 mm on a smooth ring, up to 8 mm at ridges) bounds how well the two fat layers can be kept apart.
- `solving/` could take the guard as a worked example: two faceted surfaces tied one way and guarded the other are over-constrained once they slide more than `2Rδ/h`; the master side should be the convex, stiffer one.
- Readings by angle on the forearm's rings before ST9 (ST3/ST4's staged T-S11 lateral region below the elbow, the fat's side there) were read 125° off; no chapter quotes a forearm-ring reading by side, but a pass that finds one should drop it.
- **Book pass W9 (done, 2 December 2026):** skin-and-fat section 9 (617 cm², 4,224 wedges, 272 cm³; ST8's paragraph pointed on), section 10 and the summary; limits' Skin and Fat rows; trust.md: the guard as a worked example ($2R\delta/h$ with R 35 mm, h 6.9 mm, δ 50 μm). No chapter quotes a forearm-ring reading by side (searched).

## W9 (book pass for every round since W8: H2m–H2w, LG1, NV4, OM3–OM10, S1, T21–T24, ST2–ST9, R46a–R54a, E1–E4, Q2, J21–J28, D1, C1–C2, GPU1–GPU4; `reports/book-w9.md`)

Written into the book on 2 December 2026, from `feature/accurate-arm-baseline` at `c694118b` (ST9 merged; `18d753c8` merged later, no content). Every number comes from a merged report or a committed build report; none was re-measured. *Derived* marks this lane's arithmetic. No chapter-number test reads a number changed here: the chapters with quote tests (`arm/anatomy.md`, `arm/scaling.md`, `arm/nerves.md`, `arm/vessels.md`, `joints/fitting-to-ct.md`) were not edited. Each round's disposition is the "Book pass W9" line at the end of its section above.

**New or changed numbers, with their source** (for a later pass to pin):
- `accuracy/disagreements.md`: the counts J25 1,555 / 51 / 144, J26 1,557 / 51 / 146, J27 1,560 / 54 / 149, J28 1,566 / 55 / 149, H2w 1,568 / 54 / 149, T22 1,570 / 57 / 150 (56 after a re-pin), ST7 1,571 / 56 / 151, T24 1,582 / 60 / 151, D1 1,583 / 59 / 151, C1 1,588 / 62 / 155, C2 1,588 / 64 / 158, OM9 1,588 / 65 / 158, **OM10 1,605 / 83 / 158**, ST9 1,590 / 65 / 158 (by addition 1,607 / 83 / 158) (each round's report, checks section). The 83 sorted by this lane from `tools/research/st9/out/workspace_failures.txt` and OM10 §5 (derived): 79 against measurement (wrist 10, CT 2, elbow 22, shoulder 28, hand 13, soft tissue 2, nerves 2), 3 tissue self-checks, the curl. The held long head 0.848 against 0.85 (T22 report, checks). LG1: 12.3 %, 150 % of 8.2 %; 1.59 N·m/° against 2.29 ± 0.57 (−1.23 SD) and 2.16 ± 0.88; 8.35–8.60 % at 139–140°; seated Roth secant 2.04 against 1.25–1.42 (LG1 §2.1–2.2). Olecranon reach 26.3 against 33.4 mm (men 34.2, SD 2.0; women 32.6, SD 3.4; range 28.0–36.4), −2.66 SD (OM9 §3; `atlas_arm::the_olecranons_reach_against_the_nine_multis_donors`). Shoulder: biceps short origin +4.5 mm (OM7's table, `shoulder_origins_against_the_delft_deposit_r54a`); Ackland four / eleven fixed, five / twelve moving (OM9 §2 table, OM10 §5); 16 pass and 18 fail, −38.2 against −33.6 mm (OM10 summary); subscapularis superior 0.39 (OM9 §2.2). Capsule: 53.9°, 13.5°, 8 of 12, 26 N·m, 37° at 30°, 5.4 N·m, 37° (C1, C2); −8.26 N·m (D1 §3.1). Rigs (J25/J27, as in `joints/real-elbow.md`'s table): 80.6 %, 65.3 % (61 / 54 %), 1.34 / 0.72, 1.53 / 0.79, 76.6 %, 8 of 12, 71.4 %; Solitro 1.35° on J23's dish (J23 §2.4); Geyer +2.77 / −2.01 and +0.5 / −0.1 mm, the three studies 0.4–1.8 mm behind (J24 §2.1, J25 summary).
- `arm/limits.md`: the same; item 5's 136° / 140° / 10.0 % (real-elbow's text, LG1); item 6's 23 % braced and 29 % held, Di Domizio 23.1 % against 23.9 % (disagreements' H2s and H2v entries); rest 51.3° (−2.17 SD), 0.705 N·m/rad (J25 summary); curl 26.0 %, 438 N (E4); tissue curl 0.09°, 1.20°, −14.7 N·m (T24); Bottlang 91.5°, 86.7°, 84.0° against 94.6 ± 3.8°; carrying angle −1.9° against 14.2 ± 3.9° (disagreements, J27); forearm axis 82.8° against 93.65 ± 4.73° (J28).
- `joints/passive-elbow.md`: the stop 1.4° (J25 §3.2 table; −0.51 SD against 3.85 ± 4.85°, derived), bone 2.19°, cartilage +1.23° (J25 §2.1, re-fits table); rest 51.3° (−2.17 SD) and 0.705 N·m/rad (−1.04 SD) (J25; SDs derived from 73 ± 10 and 1.06 ± 0.34); E4's 438 N.
- `joints/surfaces.md` (from `models/arm/elbow-seated-report.md`): dish 20.6 mm, 2.00 mm deep, 17.71 mm across, 3.2°, 0.66 mm, slide 1.16 mm; capitellum +0.33 / +0.68 mm (−1.61 / +3.27 before), axis 0.40 mm from the head, 82.7°, 0.3 mm; J26 +0.35 / +0.31 mm, 0.47 mm, 2.2 mm, 82.0 ± 3.9°, 86.0 ± 3.2° (J26 summary).
- `joints/forearm-rotation.md`: 1.04 + 1.28 = 2.32 mm (J25 §2.1 re-fits table; 1.04 derived); the mean bones' distal point 0.15 / 0.0 mm, T4k 21 % (OM4a table and summary).
- `arm/bone-shapes.md`: stage 4a's 1 / 1 / 17 / 3, 91.5° / 86.9°, 11.8°, 8.5 mm, −4.4 SD, −2.27 ± 1.17 mm, 15 of 17 (OM4a summary).
- `arm/shoulder-girdle.md`: 0.57 / 1.08, 1.10, 0.75 / 1.15 (its own *Strength* paragraph, OM10); five and four wrong signs, twelve over 20 mm (OM9, OM10); 0.39 (OM9 §2.2); the atlas-site figures 0.55 / 1.03, 1.07, 0.72 / 1.09 (its *Strength* paragraph); 14.8 N·m and −8.26 against −0.34 N·m (D1 §3.1); C2's 5.80 → 5.02 N·m and 5.40 → 4.53 N·m, about 1.3° (C2 §4).
- `arm/skin-and-fat.md`: 617 cm², 4,224 wedges, 272 cm³ (ST9 §2); the 0.9 mm crossing (ST9's own section).
- `solving/two-runs.md`: GPU1 0.43° / 0.46 N·m / 21.6 N / 0.043 against 0.37° / 0.85 / 27.5 / 0.060 (GPU1 §2.3); GPU2 0.70° / 0.85 / 42.7 / 0.095 against 0.83° / 0.95 / 37 / 0.086 (GPU2 §2.3 table); GPU3 0.61° / 0.60 / 40.3 / 0.037 against 0.41° / 0.64 / 45 / 0.047 (GPU3's table); GPU4 2 of 7, 1.30 / 1.04 / 1.23 / 0.91 mm, 0.40–1.30 and 0.40–1.23 mm (GPU4 §1).
- `solving/trust.md`: $s(h-s)/2R$, R 35 mm, h 6.9 mm, 50 μm, about 0.5 mm, and 0.45 mm (ST9 §3).
- `muscle/retinacula.md`: 19.8 N·m against 11.1 (3.66), +2.36 SD (`arm/carpus.md`'s E2 values).
- `arm/fingers.md`: T-G1 337 N, −0.49 SD; 337 − 204 N; 47 % (H2r, H2s, H2t).
- `muscle/ligaments.md`: 42.7 N/mm (LG1). `tissue/muscle-3d.md`: S1 §4.3's 0.968 / 0.711, 1.096 / 0.548, 0.783 / 0.835; T22's 0.848. `muscle/force-length.md`: 22 % (T22), 39 and 48 of 72 (H2w). `solving/damping.md`: 1.0–1.1 s, 1.2–1.3 times (ST5). `tissue/fibres.md`: 3.7 kPa in 2.4–6.5, 1.4 in 1.1–3.4 (ST5; `muscle_transverse_swe.rs`).

**Not done** (needs a run, or a report that does not exist): the 2 kg curl's tendon forces in `arm/grasp.md` after H2s (labelled dated); the deltoid's 7.6 mm after OM9 (labelled); passive-elbow's surveys (labelled M1's); the stress file's size after T24; the optional figures of J27 and J28.


## From tissue round 23 (the forearm free in the tissue skeleton; the atlas muscle surfaces remeshed; the curl re-recorded; `reports/tissue-round23.md`)

**Done in this round** (quotes from the re-recorded curl, report section 5, and the builder's report, section 2):
- `arm/whole-arm-3d.md`: the bodies from remeshed surfaces, 15,230 corners; "Re-recorded (2 December 2026)"; *What it
  did* (0.02°, 1.66° / 1.62°, the forearm within 3.2°, 0.40 / 0.70 / 0.65 mm, work, ledger −0.39 J, 24,403
  iterations, 13,765 s); *What it shows* (−19.5 N·m; end activations; the forearm free and the shares 1.49 / 1.07
  with their cause; lateral triceps 21.2 N); the summary bullet.
- `tissue/muscle-3d.md`: remeshed surfaces, 8,331 nodes, 4,641 cubes, 15,230 corners; the curl's checks; the
  estimates −19.5 N·m and −0.44 N·m; "Re-recorded (2 December 2026)"; the lateral triceps 21.2 N.
- `interfaces/remeshing.md`: *What this model leaves out*, the simulator's own bodies (now remeshed, the rule, the
  two measures agreeing at 0.38 mm); the laboratory now starts from the atlas's own long head
  (`models/arm/tissue-atlas-biceps-long.json`). The laboratory's quotes re-measured: the atlas 1,416 triangles, 49.7 % and 78.3 % thin, longest 48.9 mm, 188.4 cm² (2,720 ideal); at 4 mm 2,588 triangles, 4.09 / 6.91 mm, 52.9°, 1.7 %, 3.47 mm, −2.8 %, 0.148 mm; one iteration 5,358, 3.15 mm, 17.8 %; ten 2,520, 1.55 %; free 0.44 %, origin −52 %, held −20 %; 8 mm 722, −8.8 %, 5.6 mm; 3 mm 4,662, −1.4 %, 2.22 mm.
- `tissue/attachment.md`: the remeshed bodies bind the patch everywhere (409 and 342 nodes).
- `muscle/load-sharing.md`: *What is next* item 1 done (controller T22, skeleton T23; LS1's tests unchanged); the new
  recording's activations and ratios (0.385, 0.239, 0.572, 0.410; 1.49, 1.07) and their cause; *What this model
  leaves out*: how people hold the forearm's turn (unmeasured).
- `solving/line-and-tissue.md` (the new recording's headline; the readings below kept as T24's, dated; ECRB's end
  pull 8.9 N against 7.6), `solving/inertia.md` (the recording's paragraph), `accuracy/disagreements.md` (21.2 N;
  −19.5 N·m and the forearm's −0.44 N·m), the glossary's *held joint* and *balanced joint*.

**Not yet updated (for the book lane):**
- `solving/line-and-tissue.md`'s readings from the recording (the worked moments' paragraph) are still T24's,
  dated; re-read them from the new recording (the line muscles' forearm moment is now part of the balance).
- `solving/energy-ledger.md` and `accuracy/convergence.md`, wherever they quote the curl's counts (not searched
  line by line).
- `arm/limits.md` still quotes the 28 November recording's 2.14° stray in one bullet (older than T24).
- A figure (optional): the forearm's turn through the curl (+3.2° in the lead-in, ±2° in the move).

## SOLVE1 — fewer Newton iterations (`reports/solve1-fewer-iterations.md`)

- **`solving/fast-methods.md`, new subsection "Carrying the free corners with the bones"** (written in the lane): the curl's 19,600 CPU iterations profiled (63 % of first searches cannot start; four failures in five at partly filled surface bricks; the 72 steps whose bones move 2–4 mm take 55 % of the iterations); the tangent prediction $\delta = -K^{-1}(r + K\Delta)$; CPU 19,602 → 14,505 iterations, 20,657 → 15,654 assemblies, 42,782 → 31,794 factorisations, 63,251 → 49,252 trials; the second pair 17,782 → 12,538; GPU 17,378 → 12,803; the old default's three runs up to 0.44° and 0.60 N·m apart, one new run of three 0.9–1.2° from every other in the settling. Model of `95611bac`, 45 W, the CPU contended. The paragraph on predictors in *What the fast methods are good for* and the summary updated. Re-check if the model or the default path changes.
- **`solving/two-runs.md`, new subsection "Adopted in round SOLVE1"**, a *leaves out* bullet and the summary's `predict-carry` bullet.
- **`solving/coupling.md`, *What a step costs*:** the tangent start is the default since SOLVE1 (was "an option, not the default").
- The page's older table (P3's ways, "17.2 Newton iterations a time step") is round P3's; a later pass could mark it as of its date.

## From tissue round 25 (the forearm's moment body by body; `reports/tissue-round25.md`)

**Done in this round** (quotes from the report, sections 2–4):
- `muscle/load-sharing.md`, *What the model does now*: brachioradialis's −0.44 of −0.41 N·m (0.42 against 0.86
  N·m); ECRL −0.15, PT −0.06, biceps +0.27; the shares 1.48 / 1.06 and, with BR's error out, 1.30 / 0.75; the
  levers 6.7 against 10.2 mm at 78°; 2.9 against 5.9 mm and the strings' mean 2.1 mm at 30° of supination.
- `tissue/muscle-3d.md`, *Check against measurement*: the bodies within 2.5 mm of Ettema at ±30°; ECRL 3–4 mm the
  wrong way against about 1.6; BR 6.7 against 10.2 mm at 78°.
- `accuracy/disagreements.md`: the closing paragraph's forearm sentence (BR, 6.7 against 10.2 mm).

**Not yet updated (for the book lane):**
- `arm/whole-arm-3d.md`'s *The forearm held by its muscles* bullet says the bodies pronate 0.44 N·m less; it could
  name brachioradialis and link the load-sharing paragraph.
- `arm/limits.md` and the glossary have no entry for a body's lever (moment per newton of pull); one may help.

## GPU5 — the blocks between bodies on the device (`reports/gpu5-blocks-and-tolerance.md`)

- **`solving/linear-systems.md`, new subsection "The blocks between bodies, and one pattern a step"** (written in the lane): about 80,000 blocks between bodies an assembly kept on the card (the curl's first 12 steps the same to the last digit; about 4 MB back and 3 MB out an iteration saved, under 1 % of its time); about ten analyses a time step cut to about two by the candidates and sharing options (off by default until a whole curl is judged), analyses and factorisations a quarter shorter; the CPU's own terms 130–160 ms of a 365–410 ms GPU iteration, the card busy 7–26 % of a curl. Model of `75b7220c`, 45 W, the machine contended. Re-check if the model or the default path changes, and when the options are switched on.

## W10 — the solver chapters (`reports/book-w10.md`)

Three new chapters in the Solving part: `solving/equations-to-code.md`, `solving/efficiency.md`, `solving/back-ends.md`. No number was measured by this lane; each is quoted from the report or code named. GPU5's report (`reports/gpu5-blocks-and-tolerance.md`) was on its own branch (`worktree-agent-a7328b7053543f6a4`, commit `9adebddb`) when W10 was written; its numbers below hold once it is merged.

**`solving/equations-to-code.md`**
- Bossak ρ∞ = 0.5 at 5 ms: `tissue_defaults.rs` (`dynamics=bossak:0.5`); `solving/inertia.md`.
- Numerical loss 0.75–1.58 J against 12.8–13.3 J muscles in, six curls: SOLVE1 section 3 table (ledger rows).
- Work balance closed to 0.0001 J: SOLVE1 section 3; GPU1 2.3; GPU2 2.3; GPU3 4.3; GPU4 4.
- Three identical CPU runs of the setup and 12 steps: GPU1, "Machine" paragraph (595, 617, 680 s, bit-identical).
- Prony transversely isotropic stiffness by central differences, step 10⁻⁶: GPU2 1.1 and 2.1.
- 11,844 unknowns; residuals 1.6–6.7 × 10⁻¹³; cuDSS against faer 1.0–3.1 × 10⁻¹³: GPU1 2.2.
- `lm=100`, σ = 100 N/m × |r|/|r₀|, four tries ×4 from a quarter of the last raise, repaired stiffness, 40 CG iterations: `tissue_defaults.rs`, `newton.rs`, `fallback.rs` (`CONTINUATION_TRIES` 4, `CG_ITERATIONS` 40, `SHIFT_GROWTH` 4); SOLVE1 1.2.
- 36 of 38 balances minima, two flat within 0.1 N/m: `tissue/equilibrium.md` (an earlier round, as quoted there).
- 57 % of shifted factorisations failed; 2.2 factorisations an iteration: SOLVE1 1.2 and summary.
- Line search: 40 halvings, 10⁻⁴ sufficient decrease, 10⁻¹² potential resolution, slope halved: `newton.rs` (`MAX_HALVINGS`, `SUFFICIENT_DECREASE`, `POTENTIAL_RESOLUTION`, `SLOPE_REDUCTION`).
- 16 % of iterations with a step under 0.01, using 55 % of trials: SOLVE1 1.2.
- 10 mN; 1 N; 10⁻⁶ J; 1 % of the weakest active pull, 0.14–0.5 N: SOLVE1 1.3; `solving/saddles.md`.
- 1 × 10⁻³° after 12 steps: P20 via SOLVE1 1.3. Energy test within 0.0001° and 0.004 N·m: `solving/saddles.md`.
- 394 searches, median 50 mN, 90th percentile 134 mN, largest 221 mN: SOLVE1 1.3.
- Curls 0.27–0.90° apart; 300–900 times finer: SOLVE1 sections 3 and 5.
- Tangent prediction's σ of 1, 4, 16 … N/m: SOLVE1 2.1.
- Contact: 0.4 mm (0.05 × 8 mm), 10 updates, two stalled updates: GPU4 1.1; `contact.rs` `DEFAULT_PENETRATION_FRACTION`, `coupled.rs` `STALLED_UPDATES`. The 1 mm test: GPU4 1.1.
- Kept pairs 0.40–0.51 mm over SOLVE1's six runs: SOLVE1 section 3 table. Up to 1.30 mm in earlier rounds: GPU4 1.3.
- 1.74 J added by the updates on an earlier model: `interfaces/barriers.md`.
- Ledger residual −0.03 to −0.55 J (new default), −0.22 to −1.25 J (old): SOLVE1 section 3.

**`solving/efficiency.md`**
- 45 W since 28 November 2026: the owner's setting (every report's "Machine").
- Profile counts (19,602 / 17,378 iterations; 20,657 / 18,320 assemblies; 42,782 (2.18) / 38,222 (2.20) factorisations; 63,251 (3.2) / 60,181 (3.5) trials; 5,155 / 1,854 analyses): SOLVE1 section 1 table.
- 72 steps, 2–4 mm in 5 ms, 9,573 iterations, 55 %: SOLVE1 1.1. 57 % failed; 16 % / 55 %: SOLVE1 1.2.
- 27 blocks a row: `solving/linear-systems.md`. About 990,000 stored entries for 11,844 unknowns: GPU1 2.2. 140 million: derived, 11,844².
- Nested dissection 2.1–3.8× the entries, 5.8× slower: `solving/linear-systems.md` (round P3).
- 80 ms to choose an order, 4 ms to analyse in a given one; covering patterns halved the analyses 173 → 83; lent order within 1.2× the entries: GPU1 1.3.
- CPU analyses 5,155, about one in four iterations: SOLVE1 1.2.
- GPU5 options: layouts 318 → 103, device analyses 524 → 189, linear algebra 49.8 → 38.2 ms an iteration; candidates within 1 mm: GPU5 2.3.
- 12.6 MB back, 9 MB up: GPU2 section 5. Back 21.1 → 6.6 MB, up 20.8 → 18.9 MB; per iteration 150/181/220 → 151/179/216 ms: GPU3 summary and section 2. GPU5 back 18.7 → 14.6 MB, about 3.5 ms, under 1 %: GPU5 1.4.
- 28 state files byte for byte: GPU3 4.2; GPU5 1.3.
- Tangent prediction: 19,602 → 14,505 (0.74), 17,782 → 12,538 (0.71), GPU 17,378 → 12,803 (0.74); halves 72 → 23: SOLVE1 2.1 and 4.1.
- Energy test saved a third over 12 steps: `solving/saddles.md`.
- `RAYON_NUM_THREADS=8`: every GPU and SOLVE report's "Machine".
- Scatter about ±10 %: SOLVE1 2.1.
- Mixed precision: 1.68× (9.6 against 16.1 ms), 5.2 steps a solve, 13 % fell back, 10.2 against 1.2 ms a solve, 578 against 297 s: GPU3 section 5.
- Chord steps: 5,220 added; 13,704 against 13,807 assemblies: SOLVE1 2.2 table and 2.4.
- `lm-retry`: trials −26 %, 13,106 against 12,803 iterations, factorisations +8 %, about 1 % net: SOLVE1 2.2.
- `carry-loose=1`: 13,942 iterations: SOLVE1 2.3.
- A 32-bit cuDSS factor on saved matrices 1.3×: GPU1 1.3.
- P3's 0.74 / 1.17× slower and 22 % / 13 % / 1.17× slower: `solving/fast-methods.md` (round P3's table).
- Superset patterns 254 against 245, 30 % more blocks: GPU3 summary; SOLVE1 1.2.
- Multigrid four times the factorisation's time: `solving/fast-methods.md`.
- 6 × 10⁻⁸ and 10⁸: `carson-higham-2018` Table 9.1, via GPU3 section 3. Condition numbers 1.0 × 10⁴ – 2.4 × 10⁹, median 6.6 × 10⁶, 27 matrices: GPU3 section 3. 16-bit about 10⁻³: GPU3 section 3.
- GPU5 phase table (587; 386–409; 213; 160–187; 36.5; 16.4–17.4; 81 (2.19 of 37); 37–40 (2.19 of about 18); 132–164; 77–80 ms): GPU5 5.1. 25.5 of 26.3 s, 97 %: GPU5 5.2.
- Speed history: GPU1 460 against 260 ms (1.8×), 8,929 against 8,616 s (1.04×): GPU1 summary, 1.2, 3.1. GPU2 440 against 212 ms (2.1×), 9,902 against 3,940 s (2.5×): GPU2 3.1. GPU3 385 against 208 ms (1.85×), 6,851 against 4,195 s (1.6×): GPU3 section 6. GPU4 351 against 193 ms (1.8×), 7,529 against 4,087 s: GPU4 section 4. SOLVE1 8,070 → 5,712 s (0.71), 3,440 → 2,776 s (0.81): SOLVE1 4.2. GPU5 587 against 386–409 ms (1.4–1.5×): GPU5 5.4. "1.4–2.1×": the range of these rows (derived). About 60 ms for 10×: GPU5 5.4.

**`solving/back-ends.md`**
- Machine: GPU1 "Machine" (Core Ultra 9 275HX, 24 threads; RTX 5090 Laptop GPU, 24 GB).
- Thresholds 4,000 and 8,000 free coordinates: GPU1 1.1; GPU2 section 4.
- About 0.2 MB a solve: GPU2 section 5. 24.3 MB up, 14.6 MB back: GPU5 1.4. 21.1 → 6.6 MB: GPU3 summary.
- 28 of 28 state files: GPU1 2.1, GPU2 2.2, GPU3 4.2, GPU4 section 5, GPU5 section 6.
- Agreement table: tethers 1.0 × 10⁻¹⁶ / 1.6 × 10⁻¹⁶ (GPU4 2.3); fibre laws 6.9 × 10⁻¹⁶ / 3.6 × 10⁻¹⁶ (GPU3 4.1); bricks 8.3 × 10⁻¹⁷ / 1.3 × 10⁻¹⁴ and the central differences' 10⁶ (GPU2 2.1); spread blocks 10⁻¹⁴ (GPU4 2.3); one solve 1.0–3.1 × 10⁻¹³ (GPU1 2.2). Asserted bounds 10⁻¹¹ and 10⁻¹⁰ (GPU2 2.1), 10⁻¹³ and 10⁻¹² (GPU4 2.3).
- Spread table: GPU1 2.3; GPU2 2.3; GPU3 4.3; GPU4 section 4; SOLVE1 section 3 ("CPU new against CPU new `lm`; GPU new": 1.055° / 0.893°, 1.156 / 1.416 N·m, 27.7 / 36.5 N, 0.067 / 0.107). GPU new against the old runs 0.14–0.44° (0.443°, 0.268°, 0.142°): SOLVE1 section 3.
- Kept-pair readings 1.23, 1.30, 1.04 and 0.91 mm; 2 of 7 each: GPU4 1.3.
- Forced failures: 2 × 10⁻¹¹ N, near 10⁻⁸ N (GPU1 section 4); condition numbers 4 × 10³ – 7.6 × 10⁴ and 4.0 × 10⁷ – 2.8 × 10¹⁰ (GPU3 section 3); 1,770 nodes, 10⁻¹⁰ N, 10⁹ Pa/m, 5.8 × 10⁻⁹ N (GPU2 section 4). Nine orders of magnitude: GPU1 section 4.
- 0.8 GB install: GPU1 1.1. 0.75 against 46 TFLOP/s, a sixty-first: GPU1 1.3.
- 86 minutes and the suspend judgement: GPU5 section 4. Tissue round 25's GPU run over a night's suspend; 2.5 GB of device memory: `reports/tissue-round25.md`.
- Wall times move by a quarter with load: GPU3 section 6.
- Utilisation 7–26 %, the lead's 1–3 %, 33 minutes, 14 and 8 minutes, 1.3–1.7: GPU5 5.3. 130–165 of 365–410 ms; 25.5 of 26.3 s: GPU5 summary and 5.2. About 60 ms; brick kernels 70–80 ms: GPU5 5.4.

**Not yet pinned:** none of these numbers has a chapter-number test. The efficiency chapter's speed history is dated by round and should be extended, not overwritten, by later GPU and SOLVE rounds.

## OM11 — own-mesh stage 11 (the biceps's and the long triceps's measured scapular origins by default; the moving-girdle Ackland comparison made a diagnostic; `reports/ownmesh-stage11.md`)

**Done:**
- **`arm/anatomy.md`**: the measured-sites paragraph and *What changed in own-mesh stage 9* (the two-joint origins no longer staged); a new paragraph *What changed in own-mesh stage 11* (6.9 and 2.1 mm lower, z +4.5, 0.91 of optimal, 67.1 against 70.6 N·m, 1.08 and 1.12); the joint-levers worked example (340.1 N, 15.88 N·m; −19.80 mm, −11.32 N·m), step 1 (79.50, −36.05 N·m) and step 6 (−8.511 mm).
- **`arm/scaling.md`**: the worked example's table (67.00, 75.14, 74.99, 0.959; 35.21, 39.49, 39.47, 0.634) and its paragraph; steps 1–4 and 6 (74.99, 0.959; 0.57–0.93 and 1.22–1.40; 76.14, 1.015; 2.51; 1.279, 1.049, 1.084, 0.959); the table (every man's raising, pulling down and bending; the women's bending); *What the table shows* (M1 and M4 stronger by 4 and 7 %); 1.5 % for M4 over M1; Holzbaur's men as driven 0.90 / 0.70.
- **`muscle/whole-arm-1d.md`**: the worked example (314.14, 208.36, 105.78 mm, 0.912, 0.9483, 340.14 N, 15.88 N·m) and its paragraph; *Try it* 1, 2, 4, 5, 6; elbow strength steps 1–5; the Frey-Law tables and paragraphs; the weight curl's steps 2–7 and the stage-4b note; the shoulder's strength (0.69 / 1.08; pooled 0.91 / 1.12); the held kilogram (11.53 / 10.66 J, 0.59, 0.51, 0.42; strays 0.24° and 0.23°; 12.05 / 11.19 / 0.48 J; the slack reckoning 3.27° and 0.36°).
- **`arm/shoulder-girdle.md`** *Strength* and *Built, but not the default* (0.72 / 1.09, 0.55 / 1.12, Hughes 1.09 from 0.61 to 1.54, pooled 0.72 / 1.18; the moving-girdle Ackland comparison printed, not tested); **`arm/limits.md`** group 10; **`accuracy/disagreements.md`** Ackland's entry; **`solving/line-and-tissue.md`** (54.7 N·m, 10.5 %; 26.4 N·m at 20°).

**Still to do (for the book lane):**
- The curl's chapters (`arm/whole-arm-3d.md`, `tissue/muscle-3d.md`, `muscle/load-sharing.md`, `solving/line-and-tissue.md`'s recording paragraph, `solving/inertia.md`) still quote T23's recording, which is of the model before this flip and the solver before `predict-carry`: right as T23's numbers, dated, until the curl is re-recorded.
- `muscle/whole-arm-1d.md` *The shape against measured angles* quotes Pinter's z-scores of elbow round E2; on this model bending is furthest at +2.77 SD (81°) and straightening at +3.46 SD (20°); both tests still fail.
- `solving/trust.md` quotes the flexors' Frey-Law values of an older model (48.1, 66.3, 32.2 N·m); on this model 40.5, 61.2 and 23.6 N·m like for like.
- `accuracy/disagreements.md`'s counts: the moving-girdle test is ignored since this round (one failure fewer at the shoulder, one ignored more).

## SOLVE2 — skipped shifts, trials without the stiffness (`reports/solve2-factorisations-and-iterations.md`)

- **`solving/equations-to-code.md`, "Skipping shifts that cannot work"** (in "Shifts that keep the matrix bowl-shaped"): 28 state files byte for byte; 0.76 of the factorisations and half the failed ones — report section 1.3 (CPU 3,474 / 4,562; failed 1,163 / 2,251; GPU 3,392 / 4,537).
- **`solving/efficiency.md`, "Skipping work that cannot change the answer"**: 2,251 of 4,562 failed; 3,474 against 4,562 (0.76); 1,163 against 2,251; 0.69 in the 12 steps (1,685 / 2,428); three solves and four products an iteration (3.2 and 4.3); the 12 steps' factorisation time 71–63 s against 89 s (`new3` 71.5, `new2` 63.4, base 88.9) — section 1.3. The profile's 41 %, 4.65 / 0.23 ms, 18 %, 12 % — section 3. The speed-history row "3 Dec, SOLVE2".

**Not yet pinned:** no chapter-number test; the 28-state byte comparison is a measurement run (`solver_cost.rs`, `SOLVER_DUMP`), the bit-for-bit material test is `material.rs` `the_response_without_stiffness_is_the_same_bit_for_bit`.

## GPU6 — the host's serial work; the interfaces on held pairings on the device (`reports/gpu6-host-bottleneck.md`)

Quoted in `solving/back-ends.md` ("What runs where", "One Newton iteration on the card", "After round GPU6", Summary) and `solving/efficiency.md` ("Where the time goes now", "The speed so far", Summary):
- The third of an iteration was one sliding interface on held pairings, 25 ms an evaluation; the fascia's eight slides under a second over the run: GPU6 section 1.
- Bit for bit, or a few parts in 10¹⁶ for the loose shear: GPU6 section 2.
- 331 → 220 ms an iteration over the run; 389 → 251 ms in the 12 steps; the CPU's terms 41 % → 8 %; card busy 30 % → 66 %; setup and 12 steps 670 → 399 s: GPU6 section 4.
- About 6,900 pressing items an evaluation; the list about 8 ms an evaluation: GPU6 sections 3 and 4.
- 587 ms (GPU5's CPU run) against 251 ms, 2.3×; about 59 ms for ten times: GPU6 section 4.
- 296 against 237 ms, a fifth; card busy 36 % against 51 %, `KENOMA_CUDA_SLIDES=off` on the later base: GPU6 section 4.1.

**Not yet pinned:** none of these numbers has a chapter-number test.

## GPU7 — the brick kernels shared out; the viscosity and the contact plan's changes on the device; `shift-certify` the default (`reports/gpu7-brick-kernels.md`)

Quoted in `solving/back-ends.md` ("What runs where", "One Newton iteration on the card", "After round GPU7", "What this page leaves out"), `solving/efficiency.md` ("What was tried and did not help", "Skipping work that cannot change the answer", "The speed so far", Summary) and `solving/equations-to-code.md` (shifts):
- The brick family 55 ms an iteration on the device; Prony laws 5.8 ms a launch, bricks 3.1 ms, positive part 67 ms; 171 positive stiffnesses: GPU7 section 2.
- 1.3 ms (4.4×), 1.0 ms (2.9×), 23 ms (2.9×) a launch; 207 → 164 ms an iteration, 219 → 177 ms in the 12 steps; the device's work 72 → 40 ms an iteration: GPU7 section 3.6.
- The bit-for-bit claims (bricks and Prony laws) and the positive part to rounding (8.7 × 10⁻¹⁶–4.3 × 10⁻¹⁵): GPU7 section 3.5.
- 32-bit stiffness: 0.70 against 1.18 ms, 1.48 against 1.45 ms, 1,838 against 1,766 iterations (+4 %): GPU7 section 4.
- 2,996 merged plans checked equal; 6.3 against 41 ms: GPU7 section 5.
- The viscosity to 2 × 10⁻¹⁶; the CPU's terms and sums 11.3 → 5.7 ms an evaluation: GPU7 section 6.
- `shift-certify` on the card: the same angle and moment to every printed digit: GPU7 section 2.
- The whole curl on both back ends, 9 December: CPU 14,984 iterations, 9,711 s; GPU 14,113, 2,257 s (4.3×; 160 against 648 ms an iteration, 4.05×); GPU against CPU 0.438°, 0.497 N·m, 36.8 N, 0.051; the claim and every contact check met on both: GPU7 sections 1 and 8.
- Where the GPU curl's time goes: kernels 24 %, cuDSS 25 %, the host's planes and pressure updates 12 %, its preparation, sums and plans 15 %; card busy 52 %: GPU7 section 8.
- The covering options: 0.23 of the layouts, 0.28 of the analyses, the hold 0.19° below the CPU's; left off: GPU7 section 7.
- The committed recording is now the GPU7 CPU curl's (it replaces T23's); the tests that read it were run again: GPU7 section 9.

## GPU8 — the failed factorisations measured; the planes and pressure updates cut; only changed spans copied (`reports/gpu8-host-and-factorisations.md`)

Quoted in `solving/back-ends.md` ("After round GPU8", Summary) and `solving/efficiency.md` ("What was tried and did not help", "The speed so far", Summary):
- 46.9 GB up and 24.1 GB back over the setup and 12 steps; half the bytes up the contact list's lists: GPU8 section 1.
- A failed factorisation 15.7 against 16.8 ms; 17 of 45 s; the bound unsettled in three ladders of four; 40 steps would rule out 733 of 946; a step about 1.7 ms; 70–185 fewer failures saved 0.8–3.1 s and cost 2.0–7.1 s: GPU8 section 2.
- The planes and pressure updates 28 → 5 s (setup and 12 steps); the augmentation energy in its fifteenth digit; the CPU's 28 files byte for byte: GPU8 sections 3 and 7.
- Copies up 45.6 → 38.0 GB; the matrix plan kept for 3 of 70 systems: GPU8 section 4.
- Three interleaved pairs, median 0.94 of the time before (0.939 whole run, 0.953 the 12 steps): GPU8 section 5.1.
- The whole curl: GPU7's path to every printed digit; 2,972 against 2,257 s at load 13–22 against 3–12; planes and updates 109 and 166 → 52 and 49 s; kernels and cuDSS a quarter and a third slower; 211 against 160 ms an iteration; 275 → 101 s: GPU8 section 6.

## GPU9 — the Prony and viscosity node sums, the volume ratios and vectors on the card; the bodies' pattern kept (`reports/gpu9-transfers.md`)

Quoted in `solving/back-ends.md` ("One Newton iteration on the card", "Switching it on", "After round GPU9", Summary) and `solving/efficiency.md` ("What was tried and did not help", "Keeping the data on the card", "The speed so far", Summary):
- Copies over the setup and 12 steps 38.0 → 36.8 GB up and 23.8 → 11.6 GB back; 15.1 → 7.4 MB back an iteration (1,572 iterations); GPU8's 28 files byte for byte: GPU9 sections 1 and 2.
- Four interleaved pairs, median 0.915 (whole run) and 0.947 (12 steps); the clean pair 205.8 → 194.9 s, 131 → 124 ms an iteration; full patterns 2.4 → 0.5 s; about 5 s of waiting and stretches; without the coupling skip medians 0.99 and 1.00: GPU9 section 3.
- The Prony scaled laws on the card, off: 5.5 GB up and 2.1 GB back removed; 1,618 against 1,572 iterations; step 12 0.0005° and 0.0055 N·m from the default (the CPU 0.0004° and 0.0074 N·m); 16.6 against 16.8 mm: GPU9 section 4.

## SOLVE3 — why the searches creep; nonlinear elimination and the internal tendon's stress cap, off (`reports/solve3-factorisations-and-iterations.md`)

Quoted in `solving/efficiency.md` ("What was tried and did not help", "Why the searches creep", Summary) and `interfaces/tendon-volumes.md` (the internal tendon's law):
- 545 of 889 iterations of the CPU's 12 steps moved no node more than 0.1 mm; 228 accepted less than 1/128 of their step and used 3,021 of 4,581 trials (two thirds); failed factorisations at most about 4 % (CPU) and 7 % (card) of the time: SOLVE3 sections 2 and 5.
- Derivatives right to a median 3 × 10⁻⁸; at 1 µm 105 of 600 checks off by more than 1 %, 86 of them the brachialis; brick 441 filled 1.6 × 10⁻⁵ (weight 0.02) at 3.15 × 10¹¹ Pa (315 GPa), every other tendon brick at most 96 MPa (the brachialis's next 853 MPa): SOLVE3 section 3.
- Nonlinear elimination: the first balance failed (33 iterations, 1,735 N); with a move limit and fallback, slower than the default's 356 iterations. Taut band 0.5 %: 435 against 356 and 428 against 553 iterations; step 2 stalled: SOLVE3 section 4.
- The stress cap at 10⁸ Pa (off): the card's 12 steps 767 → 481 iterations (0.627), 3,453 → 1,099 trials, median time 0.716 (0.818 whole run); the CPU's 889 → 439 (0.494), 4,581 → 945 trials, median time 0.332 (0.549 in the quietest pair); step 12 0.0008° and 0.0121 N·m (card), 0.0012° and 0.0009 N·m (CPU) from the default, against the back ends' 0.0004° and 0.0074 N·m: SOLVE3 section 4.3.
- Tendon failure stress 51.6–74.0 MPa in five forearm tendons (`loren1995`, p. 796), quoted for the owner's question only: SOLVE3 section 6.

## T26 — the internal tendon's force by station, the default; the partly filled cubes (`reports/t26-tendon-force-and-cut-cubes.md`)

Quoted in `interfaces/tendon-volumes.md` ("The tendons inside the tissue arm's muscles", "What this model leaves out", Summary), `solving/efficiency.md` ("What was tried and did not help", "The speed so far", "Why the searches creep", Summary), and for the re-recorded curl in `arm/whole-arm-3d.md` ("Re-recorded", "What it did", the readings, Summary), `solving/inertia.md`, `tissue/muscle-3d.md` ("The curl", "Re-recorded"), `muscle/load-sharing.md` and `arm/nerves.md` ("What changed"):
- Five muscles with internal tendons (both heads of biceps, brachialis, brachioradialis, ECRL); every fibre's share ends somewhere (none lost); the brachialis's internal tendon carries 0.38 → 0.84 of the peak force along its stations: T26 sections 3 and 4.
- Largest internal-tendon stress by muscle, old rule → new: 85.2 → 5.8, 16.6 → 3.8, 315,080 → 8.5, 49.5 → 10.9, 11.6 → 5.2 MPa; the new range 1.9–10.9 MPa; measured 2.3–4.1 MPa at peak force and 51.6–74 MPa at failure in five wrist tendons (`loren1995`): T26 section 4.
- Brachialis fibre angle 7.4° and 7.8° relaxed, 9.5° fully active at 90°, with either rule (measured 9.0 ± 2.0° and 24.7 ± 2.4°, `herbert1995`); tissue round 10's 9.2°, 9.5° and 11.1°: T26 section 6.
- The 12 steps, three interleaved pairs each: the card 767 → 499 iterations (0.651), 3,453 → 1,050 trials (0.304), 1,199 → 885 factorisations, median time 0.685; the CPU 889 → 427 (0.480), 4,581 → 1,012 (0.221), 1,427 → 760, median time 0.364 (0.21–0.83, scattered load); step 12 0.0007° and 0.011 N·m (card), 0.0013° and 0.0054 N·m (CPU) from the old rule: T26 section 5.2.
- The diagnostic: 37 of 411 checks flagged at 1 µm (was 105 of 600), the brachialis in none, the sliding and touching interfaces in 29: T26 section 5.1.
- Partly filled cubes: 681 of 4,641 below 0.02; 5.11 cm³ added, 0.49 % of 1,045.8 cm³; aggregation leaves 1,694 cubes (36 %) unreached, 525 of them below 0.02; rejected steps' top brick below 0.02 in 103 of 164: T26 sections 7.1–7.3.
- The smallest weight on the card's 12 steps: 1,129, 664, 499, 493 and 496 iterations at 0.005, 0.01, 0.02, 0.05 and 0.1; step 12 +0.017° and +0.065 N·m at 0.1: T26 section 7.4.
- The smallest weight's κ estimates, the setup on the CPU: median 5.45 × 10⁶, 1.59 × 10⁶ and 1.04 × 10⁶ at 0.005, 0.02 and 0.05: T26 section 7.2.
- The re-recorded curl (CPU, 12 December): MET, end 0.02° off; stray 1.64° in the lead-in, 3.34° from the move's start (GPU7's 1.71°); forearm 3.29° lead-in, 5.55° in the move, 0.25° at the end; contact 0.40, 0.77, 0.93 mm; work unaccounted −0.0002 J; ledger residual −0.504 J of 14.76 J in; controller's shortfall −29.3 N·m in the hold (GPU7 −20.6); 10,436 iterations and 18,161 factorisations (GPU7 14,984 and 24,677); steps 8,803 s: T26 section 8.
- The curl's end, activation and pull: biceps long 0.541, 87.7 N; short 0.335, 18.9 N; brachialis 0.831, 363.6 N; brachioradialis 0.542, 85.3 N; pronator teres 0.156; ECRL 0.206; ECRB 0.044, 8.7 N (its line 7.3 N); triceps lateral 20.6 N (its line 9.5 N); ratios 1.54 and 1.00; against GPU7's recording up to 1.63°, 0.51 N·m, 155 N, 0.227 of activation, 29.7 mm: T26 section 8.
- The bodies alone, activation 0.8, both rules: brachialis 371.2 / 283.2 N at 90° / 110° either way, biceps long within 0.7 %; brachialis 27.7 → 12.8 iterations a step: T26 section 8.
- The control curl with the old rule (13 December): byte for byte GPU7's recording (14,984 iterations, 24,677 factorisations, steps 13,390 s under load); the rules' curls agree to 0.1° until 0.84 s, then the new rule's bodies give 0.2–0.7 N·m less for the same activation; the internal tendons' stiffness by station falls up to 3.3 times (brachialis), 2.4 (biceps long), 4.5 (brachioradialis): T26 section 8.1.
- Naito 1998 at 7.2 N·m, 90°, palm up (mean ± SD): biceps long 0.48 ± 0.22, short 0.27 ± 0.14, brachialis 0.36 ± 0.14, brachioradialis 0.15 ± 0.11; the old rule's hold 0.402, 0.250, 0.630, 0.426; the new 0.541, 0.335, 0.831, 0.542: T26 section 8.1.

## T27 — the tendon tissue's own stiffness, from measurement, the default; the curl re-recorded (`reports/t27-tendon-modulus.md`)

Quoted in `interfaces/tendon-volumes.md` ("How stiff the tendon is", "What this model leaves out", Summary), `solving/efficiency.md` (the table, "A stiffness that does not depend on force", Summary), `arm/whole-arm-3d.md` ("What it shows"), `tissue/muscle-3d.md` ("Check against measurement", "Re-recorded"), `muscle/load-sharing.md` (the tissue curl's activations), `solving/inertia.md` ("The simulator's arm"), `arm/nerves.md` ("What changed") and `arm/bone-bending.md` ("Not yet re-measured"):
- Five wrist tendons' linear modulus 905, 604, 1021, 858, 541 MPa, mean 785.6 (SD 204.8); at P0 2.30–4.06 MPa at 1.78–3.68 %, slope 438–726 MPa (`loren1995`); in vivo distal biceps 811 (men) and 935 MPa (women), upper bounds (`smart2022-thesis`); Achilles 816–822 MPa (`wren2001`): T27 section 1.
- The law's toe end 2.617 % (SD 0.737) and shape 4.511 (SD 0.835), derived; stress at the toe's end 4.51 MPa; 3.26 MPa at 2.43 % (measured mean 2.46 %); Fig. 1's strains at 25 % and 50 % of P0 within 0.34 %: T27 section 2.
- At 6.4 MPa the old law strains the brachialis's station 6 by 4.90 %, the new 2.86 %; at 1 MPa the old law's stations range 0.84–3.53 %, the new 1.77 %: T27 section 2.
- Distal biceps in vivo 7.6 % strain at 25 % MVC (15–17 MPa) against the law's about 4 %: T27 sections 1 and 7.
- Held still at 90° (settled 8 × 50 ms), the scale for 7.2 N·m and the brachialis's activation: old rule 0.649, 0.388; default 0.647, 0.387; measured law 0.662, 0.396; measured internal only 0.648, 0.388; at the measured law's scale biceps long 0.248, short 0.171, brachioradialis 0.217 (Naito 0.48 ± 0.22, 0.27 ± 0.14, 0.36 ± 0.14, 0.15 ± 0.11): T27 section 3.2.
- Move samples, bodies' moment at the curl's activations: 88° (0.85 s) old 5.928, default 5.890, measured 5.723, internal 5.774 N·m; 103° (1.00 s) 4.400, 4.656, 4.835, 4.930 N·m; iterations to 88° 7,759, 5,719, 4,358, 5,509: T27 section 3.1.
- The 12 steps, three interleaved pairs each, A/B: the card 499 → 525 iterations, 1,050 → 1,264 trials, 885 → 845 factorisations; the CPU 427 → 449, 1,012 → 923, 760 → 746; the turn to 20° 455 → 312 (card) and 530 → 345 (CPU); step 12 18.906° → 18.922°, 4.04 → 4.10 N·m: T27 section 4.
- The diagnostic under the measured law: 28 of 363 checks flagged (T26's default 37 of 411); most frequent top brick brachialis 36 (17), ECRL 235 not among them: T27 section 4.1.
- Bodies alone, activation 0.8, 8 mm, default → measured law: brachialis 371.2 → 350.8 N at 90°, 283.1 → 276.2 N at 110°; biceps long 137.6 → 162.8 N and 100.0 → 115.3 N (pull ÷ line 0.648 → 0.766, 0.841 → 0.969): T27 section 5.
- Measured tests, default and measured law: ECRB's lever 4.2, 4.9, 4.7 mm both (Ettema's 0.7–13.9, 1.3–17.0, 3.4–19.7 mm); the whole triceps 23.1 / 23.4 mm at 30°, 17.4 / 17.5 at 90°, 14.4 / 14.3 at 120° (Murray's ten arms); brachialis fibre angle 7.4°, 7.8°, 9.5° / 9.6° (Herbert 9.0 ± 2.0°, 24.7 ± 2.4°): T27 section 5.
- The re-recorded curl (CPU, 13 December, measured law the default): MET, end 0.03° off; stray 1.58° in the lead-in, 1.53° from the move's start at 1.13 s (T26 3.34°, GPU7 1.71°); forearm 3.01° lead-in, 2.12° in the move (0.88 s), 0.06° at the end; contact 0.40 mm into bone, 0.81 mm between kept pairs, surfaces 0.62 mm (ECRL in ECRB, 0.90 s); work: bodies 10.392 J, lines 0.730 J, damping 0.728 J, skeleton gained 10.394 J, unaccounted −0.0001 J; ledger: muscles in 13.69 J, residual −0.370 J; fibres 14.816 J, fibres − (work + stored) +2.130 J; shortfall estimate −19.0 N·m, forearm −0.53 N·m; 8,401 iterations, 15,655 factorisations; first balance 93 s, turn 129 s, steps 3,666 s, whole run 3,890 s: T27 section 9.
- The hold at 1.70 s (T26 → T27; activation, pull): biceps long 0.541 → 0.369, 87.7 → 73.0 N; short 0.335 → 0.230, 18.9 → 17.0 N; brachialis 0.831 → 0.592, 363.6 → 165.9 N; brachioradialis 0.542 → 0.416, 85.3 → 66.5 N; pronator teres 0.156 → 0.124; ECRL 0.206 → 0.175; ECRB 0.044 → 0.045, 9.4 N (line 7.5 N); moment 6.59 → 6.64 N·m; ratios 1.60 and 1.13; lateral triceps 19.3 N (line 9.5 N; fibres 6.6 + 5.7 N): T27 section 9.
- Against T26 by step: within 0.21° until 0.85 s; 1.273° at 1.00 s, 1.865° at 1.10 s, 0.047° at 1.70 s; pull up to 201.1 N, activation up to 0.257 (brachialis); surface up to 33.0 mm (brachioradialis, 0.50 s). Against GPU7: 0.296°, 0.368 N·m, 49.9 N, 0.043, 25.4 mm (spread 0.438°, 0.496 N·m, 30.3 N, 0.047, 12.4 mm): T27 section 9.
- Nerves on the new recording: median ground −11.94 to +1.37 mm; radial on triceps up to +8.06 mm; slide at the septum −8.835 against −8.791 mm: `nerves.rs the_bed_moves_with_the_tissue_on_the_recorded_curl`.
- Bone post-processor's budget printed by the curl: humerus 609 µε, forearm 947 µε (ulna, 0.35 s), hand 6.58 mm peak (4.34–11.21), 3.75 mm at the end: `target/t27/curl-cpu.log`.

## W11 — book pass for OM11, SOLVE2, GPU6–GPU9, SOLVE3, T26 and T27 (`reports/book-w11.md`)

No number was measured by this lane. Each new quote below is from the report section or code named; quotes moved or reworded without a new number are not listed again (their rounds' sections above still apply).

**`solving/efficiency.md`** (restructured: *What is on today*; the SOLVE2 section moved before *What was tried*; *Why the searches creep* told in order SOLVE3 → T26 → T27; *Where the time goes now* three dated measurements; the honest summary dated 13 December):
- 8,401 and 24,403 iterations (intro): T27 section 9; GPU7 section 1 table (T23's recording).
- *What is on today*: the items `predict-carry`, `estop=1e-6`, `balance-cap=0.01`, `shift-certify` and the minus-sign rule: `tissue_defaults.rs` (`DEFAULT_ITEMS`, `resolve`); P16/P17 for the energy test from its doc comment. Model settings and switches: T26 section 12 (`TISSUE_TENDON_FORCE`, `TISSUE_MIN_FILL`, 0.02), T27 section 2 (`TISSUE_TENDON_LAW=force|measured|measured-internal`). The built-and-off list: SOLVE1 2.2–2.3, SOLVE3 4.1, GPU3 5, GPU5 2 / GPU7 7, GPU7 4, GPU8 2, GPU9 4. Diagnostics: SOLVE2 3, SOLVE3 3, GPU7 2, GPU8 1.
- The bodies' kept pattern, slot for slot: GPU9 section 1 item 6. 28 files: GPU9 section 2.
- Covering options on a whole curl, about 6 %, the hold 0.19° below the CPU's: GPU7 section 7.
- Up to 3.3 times as compliant (brachialis): T26 section 8.1. 69 of 147 rejected steps' top bricks below 0.02: T27 section 4.1.
- *Where the time goes now*: GPU7 section 8 table (2,367 s; kernels 566 s, 24 %; cuDSS 135, 384, 61 s, 25 %; planes 109 s and updates 166 s, 12 %; 147, 96, 104 s, 15 %; card busy 52 %; about 38, 26 and 40 ms an iteration). GPU8 section 6 (275 → 101 s). GPU9 section 3, pair 2 (1,572 iterations, 194.9 s, 124 ms; kernels 58.1 s; cuDSS 16.1 + 40.5 + 6.8 = 63.4 s, a derived sum; failed factorisations 15.7 s; busy 65 %).
- Summary "about half the CPU's iterations and two thirds of the card's of SOLVE3's base": derived, 449/889 = 0.51 and 525/767 = 0.68 (SOLVE3 4.3; T27 section 4).

**`solving/back-ends.md`** ("What runs where" dated 13 December; a full switch table in "Switching it on"; "The bottleneck, round by round" with a current standing and the GPU5 plan's outcomes; "After rounds SOLVE3, T26 and T27"):
- 7.4 MB back an iteration: GPU9 section 2. One volume ratio a brick: GPU9 section 1 item 3.
- Agreement rows: interfaces on held pairings (GPU6 section 2); viscosity 2 × 10⁻¹⁶ (GPU7 section 6); node sums, ratios and vectors bit for bit (GPU9 section 1, `tissue_cuda_transfers`); the measured tendon law 2.8 × 10⁻¹⁶ (T27 section 2, `the_gpu_evaluates_the_toe_linear_tendon_law_as_the_cpu_does`).
- GPU7's spread row 0.438°, 0.497 N·m, 36.8 N, 0.051 against 0.438°, 0.496 N·m, 30.3 N, 0.047; work balance 0.0002 J: GPU7 section 1.
- Switch table: `system_device.rs` (`VOIGT_VARIABLE`, `OUTSIDE_VARIABLE`, `COVER_VARIABLE`, `KENOMA_CUDA_TERM_PROFILE`), `device_contact.rs` (`SLIDES_VARIABLE`, `PLAN_VARIABLE`), `backend.rs` (`PRECISION_VARIABLE`, `PRONY_FIBRES_VARIABLE`, `VECTORS_VARIABLE`, `VOLUME_RATIOS_VARIABLE`), `direct/gpu.rs` (`SHARE_VARIABLE`), `biomech_cuda/src/gpu/bricks.rs` (`BRICK_FORM_VARIABLE`: `reference`, `single`, default `shared`); thresholds 4,000 and 8,000 (GPU1 1.1, GPU2 4); `KENOMA_CUDA_TERM_PROFILE` new in GPU4.
- Standing: 4.3× (GPU7 section 8); 124 ms, 65 % (GPU9 section 3); 767 → 525 iterations (SOLVE3 4.3; T27 section 4); 72 → 40 ms (GPU7 3.6).
- SOLVE3/T26/T27 table: 889 / 767 (SOLVE3 4.3), 427 / 499 (T26 5.2), 449 / 525 (T27 section 4); step 12 about 0.001° (T26 5.2) and 0.016° (T27 section 4).

**`solving/equations-to-code.md`:** work balance 0.0002 J since GPU7 (GPU7 section 1; T26 section 8; T27 section 9). New table rows for `shift-certify` (SOLVE2 1.3; GPU7 section 2) and trials without the stiffness (`material.rs` `the_response_without_stiffness_is_the_same_bit_for_bit`).

**`interfaces/tendon-volumes.md`:** 3 to 4.5 times as compliant (T27's goal; T26 8.1); −2.8 % at 88° and +3.8 % at 103° (T27 3.1); the donors' sex not reported and no sex difference found (T27 section 1); the shortfall at the end −29.1 → −19.0 N·m (T26 section 8 table; T27 section 9 table).

**`tissue/fibres.md`:** 785.6 MPa (T27 section 2); a pointer only.

**`solving/line-and-tissue.md`** ("Check against the run"): end 0.03°, stray 1.53°; fibres 14.816 J, tissue 10.392 J, lines 0.730 J, damping 0.728 J, skeleton 10.394 J, 0.0001 J: T27 section 9. The other readings stay tissue round 24's, labelled so. "Their own joints": the forearm free since tissue round 23.

**`solving/linear-systems.md`, `solving/two-runs.md`:** GPU7's 6 % and 0.19° (GPU7 section 7); 4.3× (GPU7 section 8); GPU7's spread row (GPU7 section 1); T26's control curl byte for byte (T26 8.1).

**`solving/trust.md`:** 40.5 N·m at 40° and 61.2 N·m at 65°, derived from OM11's printed SD scores −1.51 and −0.14 with Frey-Law's 62.9 ± 14.8 and 63.0 ± 12.9; 23.6 N·m and −2.43 SD at 15°: OM11 section 1 (`arm.rs` `elbow_strength_steps_read_as_the_chapter_says`; the Frey-Law row of 1.3).

**`muscle/whole-arm-1d.md`:** +2.77 SD at 81°, +3.46 SD at 20°: OM11 section 1.3.

**`accuracy/disagreements.md`:** 1,608 / 82 / 159 (OM11 section 3); 1,616 / 82 / 160 (SOLVE3, as quoted in T26 section 10); 1,618 / 82 / 162 (T26 section 10); 1,622 / 82 / 162 (T27 section 8); 78 against measurement, derived by subtraction from stage 10's 79; −2.43 SD (OM11 1.3); lateral triceps 19.3 N against 9.5 N, fibres 6.6 and 5.7 N (T27 section 9, via T27's list above); 20.6 N in T26's (T26 section 8 table); −19.0 and −0.53 N·m (T27 section 9).

**`arm/limits.md`:** 19.3 N against 9.5 N; 0.03°, 1.53°; −19.0, −29.1 and −20.6 N·m at the end (T27 section 9 table); brachialis 0.59 against 0.36 ± 0.14 (T27 section 9).

**`appendix/build.md`:** about 0.8 GB (GPU1 1.1); `kenoma_desktop`'s `cuda` feature (`crates/kenoma_desktop/Cargo.toml`).

**Glossary** (`appendix/glossary/solving.md`, `interfaces.md`): consistency check, event (on a graphics card), ghost penalty, interleaved pairs, item (of the solver), nonlinear elimination, Rayleigh quotient; reference stress (of a tendon law), station, toe-linear law.

**OM11's "still to do" items:** done here for `solving/trust.md`, `muscle/whole-arm-1d.md`, `accuracy/disagreements.md` and `solving/line-and-tissue.md`; the curl's chapters owned by T28 (`arm/whole-arm-3d.md`, `tissue/muscle-3d.md`, `muscle/load-sharing.md`, `solving/inertia.md`) already quote T27's recording.

**Not yet pinned:** no chapter-number test pins any of these.

## V1 — the card checked by the CPU at every accepted shape; Compute Sanitizer prepared, not run; the cut cubes' exact fills (`reports/v1-gpu-verification.md`)

Quoted in `solving/back-ends.md` ("Checking the card's work", the switch table, Summary).
- 43 accepted shapes on the setup and 12 steps, all passing: 18 balanced (largest 9.31 mN against 10 mN), 25 energy stops (largest 0.598 N against 1 N); CPU against card at most 8.1 × 10⁻¹⁵ N; 1.6 s of the CPU in a 191.5 s run; the 28 state files byte for byte the audit-off run's: V1 section 2.2.
- 448 accepted shapes in the two stretch samples (87° at 0.85 s, 108° at 1.10 s), all passing, CPU against card within 1.6 × 10⁻¹³ N: V1 section 2.3.
- The sanitizer: the system's 2022.4.1 cannot start; CUDA 13.2's would not start from the checkout's path; not yet run: V1 section 1.2.

Not quoted in the book (report only): the exact fills (V1 section 3), pending the owner's decision on K3.

**Not yet pinned:** no chapter-number test pins any of these.

## T28 — why the curl holds with high flexor activation; the energy term (`reports/t28-motion-hold-and-energy.md`)

Quoted in `arm/whole-arm-3d.md` ("What it shows": the bodies pull less, the like-for-like bullet and its sub-bullet), `tissue/muscle-3d.md` ("Check against measurement"), `muscle/load-sharing.md` (the tissue curl's activations, the T28 bullet). W11's quote fixes made in the same chapters (`reports/book-w11.md`).
- Held still at 110°, the curl's activations at 1.70 s, settled 12 × 50 ms: bodies 6.348 N·m, lines 25.680, shortfall −19.332 (unsettled 2.31); ×0.05 −2.078 / 1.180; ×0.6 3.392 / 15.364; ×0.8 5.099 / 20.522; ×1.15 8.229 / 29.549; the curl's hold 6.64 N·m and estimate −19.0: T28 section 1.
- Replayed 0.85–1.70 s: 6.211 / 5.905 (0.90 s), 5.120 / 4.954 (1.00 s), 6.626 / 6.565 (1.20 s), 6.652 / 6.641 N·m (1.70 s); brachialis 171.9 against 165.9 N: T28 section 1.
- 90° against 110°, same activations: bodies 11.495 / 6.348 (0.552), lines 27.909 / 25.680 (0.920), `freylaw2012` 60.3 ± 12.6 / 56.4 ± 14.0 (0.935, men); scale for 7.2 N·m 0.615 / 1.068; brachialis 0.364 / 0.632: T28 section 2.
- By body at 110° (body / line, N·m): biceps 2.046 / 6.461, brachialis 2.159 / 12.146, brachioradialis 3.317 / 5.942; at 90° 3.598 / 8.242, 5.193 / 13.084, 3.736 / 5.508; brachialis lever 20.8 and 11.2 mm (lines 26.8, 28.2); relaxed brachialis at 110° 105.6 N, −1.659 N·m (90°: 15.8 N, −0.004); all relaxed −2.078 and +0.090: T28 section 3.
- Alone, 8 mm: brachialis 110° active 5.182 N·m, 208.9 N, 24.8 mm; relaxed +0.097, 5.6 N; 90° 6.460, 269.4 N, 24.0 mm; biceps long 110° 2.590, 88.8 N, 29.2 mm; 90° 4.480, 125.6 N, 35.7 mm: T28 section 3.
- Energy, move to 110° (force / measured law): term +0.677 / +0.764 J; contact numerical 0.306 / 0.727; ΔC 0.302 / 0.012. Replays (force / measured): 0–0.85 s +0.844 / +0.598 J, 0.85–1.70 s +0.174 / +0.048 J; fibres − ledger muscles +0.523 / +0.204 and −0.059 / −0.174 J: T28 section 4.

## F1 — exact clipped fills and eighths, built, not the default; T26's volume corrected (`reports/f1-exact-fills.md`)

Quoted in `tissue/bodies-from-surfaces.md` ("The arm's bodies: exact fractions", Summary), `solving/efficiency.md` (built and left off; the nearly empty cubes) and `interfaces/tendon-volumes.md` ("With exact fills").
- The stall: the long head up to 7.97 mm into the medial head at 120° with exact fills, at most 1.02 mm with the samples; 25 N left unbalanced: F1 §8.
- The counts with exact fills: CPU 0.87 of the iterations and 0.75 of the trials, card 0.84 and 0.65: F1 §3.
- 4,614 cubes, 712.46 cm³ (sampled 4,641, 718.09; +0.79 %, 0.26–2.10 % by body); 28 cubes dropped, 1 added: F1 §2.2.
- Below the 0.02 floor: 695 cubes adding 4.37 cm³ (0.61 %); sampled 681 and 4.24 cm³ (0.59 %): F1 §2.3.
- **Correction:** T26's 1,045.8 cm³ and 5.11 cm³ (0.49 %) counted ECRB's 3 mm cubes at 8 mm; the right figures then were 718.1 cm³ and 4.24 cm³: F1 §2.3, noted in T26's report §7.1.
- The internal tendons' largest station stresses with exact fills, fibres that have ended: 5.0, 28.7, 13.1, 7.1, 19.1 MPa: F1 §2.4.

Not quoted: the curl (not re-recorded; F1 §5).

**Not yet pinned:** no chapter-number test pins any of these.

## T29 — what presses on the bodies as the elbow closes; fleshy origins held at their surface, behind a switch (`reports/t29-elbow-contact.md`)

Quoted in `arm/whole-arm-3d.md` (the T29 sub-bullets under "Brachialis loses most of it"), `tissue/muscle-3d.md` ("Check against measurement"; "How an origin is bound"), `muscle/load-sharing.md` (the T29 bullet), `tissue/attachment.md` ("At a fleshy origin").
- At 110° with the curl's hold activations: pronator teres on brachialis 173.5 N (relaxed 110.6 N), pulling 30.1 N; brachioradialis 59.3 + 21.4 N; biceps 25.1 N; the fascia 4.7 N; the filler under 0.5 N: T29 §1.2.
- Without the pronator teres–brachialis contact: brachialis 4.662 N·m, 188.0 N, 24.8 mm: T29 §1.3.
- Bound origin nodes, whole cubes against the surface: pronator teres 39 / 11, brachialis 200 / 56, triceps medial 186 / 33, lateral 110 / 33; biceps short 16 / 1: T29 §1.4.
- Brachialis alone, 8 mm, 110°: 5.18 N·m, 209 N (whole cubes) against 3.51 N·m, 140 N (surface); volume beyond 1.2: 15.5 % against 0.7 %: T29 §1.4.
- With the switch: brachialis lever 24.4 and 23.9 mm at 90° and 110°; pronator teres on brachialis 24.2 N (relaxed 3.2 N); relaxed +0.326 and −0.252 N·m; 110°/90° 0.648; brachialis for 7.2 N·m 0.352 (90°) and 0.562 (110°): T29 §3.
- Biceps long head alone, 90°/110° levers: 35.7 / 29.2 mm (whole cubes), 43.3 / 38.0 mm (insertion at its surface): T29 §2.

Not quoted: Murray's triceps table with the switch (report only).

**Not yet pinned:** no chapter-number test pins any of these.

## T30 — the rest of the 110° weakness; the new defaults; the curl re-recorded (`reports/t30-elbow-110-strength.md`)

Quoted in `arm/whole-arm-3d.md` (the curl section; "On T30's defaults, held still"), `tissue/muscle-3d.md` ("The curl"; "Re-recorded (15 December 2026)"), `tissue/attachment.md` ("Anchoring over the footprint"; "A second head"), `muscle/load-sharing.md` (the T30 bullet), `solving/efficiency.md` (the settings table, the history table, "as of 15 December"), `solving/back-ends.md` (the T30 row).
- The curl: end 0.12° off, stray 1.16° (lead-in 1.57°), contact 0.39 / 1.03 / 0.55 mm, 8,591 iterations, 16,411 factorisations, steps 13,418 s, hold brachialis 0.516, brachioradialis 0.342, biceps 0.334 / 0.208, pronator teres 0.102, ECRL 0.155, shortfall −15.7 N·m, skeleton 10.534 / 0.616 / 0.742 / 10.407 J, ledger in 13.18 J, residual −0.05 J, term +1.914 J: T30 §8.
- Held still: 12.007 / 7.988 N·m, 0.665; relaxed +0.354 / −0.221; brachialis 0.344 / 0.531; biceps −36 %, brachialis −40 %: T30 §1.3.
- Brachialis alone: 0.68 (aponeurosis), 0.81 (without), line 0.93: T30 §1.1.
- Anchor: 481 points, 113 mm²; not converged on the final defaults: 8 vs 6 mm pull 11 %, moment 12 % / 21 %, 6 vs 5 mm pull 4–6 %; lever 35–37 mm at 90°: T30 §2.3 (the 7.5 % / 8.4 % withdrawn).
- The curl's recording: T27's is committed; T30's run is experimental; its contact check read 1.03 mm, split into penetration (< 1 mm) and a tie's displacement (< 0.8 mm, derived): T30 §8.1.
- Pronator teres alone at 90°, fully active: ulna 36 N, −1.06 N·m: T30 §3.
- Pairs: CPU 449 → 495, card 525 → 520; factorisations 1.20 / 1.19; step 12 −0.013°, +0.12–0.14 N·m: T30 §7.

**Not yet pinned:** no chapter-number test pins any of these.
