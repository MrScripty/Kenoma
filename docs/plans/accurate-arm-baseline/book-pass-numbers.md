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
## From book round B2b (chapters C3 `solving/multigrid.md` and C5 `solving/fast-methods.md`)

Sentences in chapters this round does not own that the two new chapters make stale or that should now point to them:

- **`book/src/solving/linear-systems.md`, "What this model leaves out", first item:** "The simulator has none; where iteration would be slow it factorises." The simulator now has a smoothed-aggregation multigrid preconditioner (off by default); the item could point to [Pressure as an unknown, and multigrid](multigrid.md) instead.
- **`book/src/solving/linear-systems.md`, "Bodies too large to factorise":** "The bodies of this book are far smaller." The multigrid chapter gives the measured crossover (block: between 3 and 2 mm; arm: est. 2.5–3 mm) and could be linked here.
- **`book/src/solving/linear-systems.md`, last line ("Next")** leads to `coupling.md`; with the new chapters it should lead to the next chapter in SUMMARY.md (C2 `saddles.md` if present, otherwise `multigrid.md`).
- **`book/src/solving/trust.md`, last line ("Next")** leads to `arm/anatomy.md`; it should now lead to `fast-methods.md`, which itself leads to `arm/anatomy.md`.
- **`book/src/solving/multigrid.md`, last line,** leads to `coupling.md`; if C4 `inertia.md` or C2 `saddles.md` are placed differently from r12-synthesis's layout, adjust it.
- **The 2 kg curl's whole-run time (about 17 minutes at 8 mm, `multigrid.md`, "Why the factorisation runs out")** is R12c's 16.6 min (commit `ec145f38`); if the curl is re-timed after P5–P10, update it there.
## From book part B5, "Shapes from numbers" (C21–C24)

The new part sits after "Solving"; the part "How good is the answer?" was not on this base, so the lead places the two when both are merged. Sentences in chapters this part does not own that should change:

- **`book/src/solving/trust.md`:154**, "Next: … the book turns to the thing itself: [the arm, piece by piece]": the next chapter is now [A muscle from a few numbers](../shapes/swept-sections.md) (or the first chapter of whichever new part follows "Solving").
- **`book/src/arm/scaling.md`:160**, "Next: [What the model leaves out](limits.md)": the next chapter is now [One muscle, many people](shape-variation.md).
- **`book/src/tissue/bodies-from-surfaces.md`:211**, "No chapter of this book adds internal tendon": [Coordinates that live in the muscle](../shapes/muscle-coordinates.md) now treats internal tendon as a sheet in muscle coordinates, and the potential that ends on it and conducts along the muscle (round 10's `FibreField::solve_along`); round 10's internal tendons are also in the arm's spec.
- **`book/src/arm/limits.md`** (not yet written): should list that no muscle is shaped to a person and no arm muscle has a shape model (C24), and that the swept and O-grid muscles are built but not solved (C23).

## From book round B3a (part "Surfaces, sheets and tendons", chapters C6–C9)

Sentences in chapters this round does not own, which the new part makes out of date:

- **`book/src/tissue/contact.md`:182**, "no chapter of this book adds friction between tissues": `interfaces/interface-laws.md` now teaches the bounded shear of loose tissue and why Coulomb friction is not used; the item should point there.
- **`book/src/tissue/contact.md`:183**, "Everything between the points": should point to `interfaces/surface-contact.md` (the patch test, Gauss points and segments) and `interfaces/remeshing.md`.
- **`book/src/tissue/contact.md`:186**, "A little overlap, always": should point to `interfaces/barriers.md` (the augmented Lagrangian and the barrier).
- **`book/src/tissue/contact.md`:150** ("The points of A are tested against B, and the points of B against A"): this is two-pass node-to-segment reading, which `interfaces/surface-contact.md` shows fails the patch test on meshes that do not match; a pointer would help.

## From book task B3b ("Surfaces, sheets and tendons", C10–C14)

Sentences elsewhere that the new chapters bear on (not changed here):

- **`book/src/tissue/elements.md`**, "What this model leaves out", first bullet (the 5.5 % shortfall from straight edges): could point on to `interfaces/thin-bending.md`, where the same straight-edge stiffness becomes shear locking of a brick one through a sheet (6.1 % of beam theory at 8 times as long as thick, lab `thin-brick-locking`).
- **`book/src/joints/what-a-joint-is.md`:110**, **`joints/real-elbow.md`:170, :183**, **`joints/balance.md`:139, :149** ("Nothing wraps the joint", "no capsule"): true of the joint model of that part; the tissue arm has a fabric capsule of bricks (`biomech_arm::ligament_solids`, `[capsule.fabric]`), now described in `interfaces/fabrics.md`. A forward pointer would avoid the appearance of contradiction.
- **`book/src/muscle/tendon.md`**, "What this model leaves out": a pointer to `interfaces/rods.md` and `interfaces/tendon-volumes.md` for a tendon's cross-section.
- **`book/src/tissue/bodies-from-surfaces.md`** (fibre field): the internal-tendon re-solve of round 10 (`tissue::internal_tendon`) is described in `interfaces/tendon-volumes.md`; the fibre-field chapter could mention that the field is solved again with the internal tendon at value 1.
- No number quoted elsewhere in the book changes.

## From book part "How good is the answer?" (B4, 2026-11-17)

No number in another chapter changed. Sentences elsewhere that could now point to the new part:

- **`book/src/tissue/elements.md`, "A brick that must keep its volume locks"** ("Making the bricks smaller helps only a little, because the count of conditions grows as fast as the count of coordinates"): the count is now proved (`Kenoma.Elements.conditionRatio_limits`): clamped on one face, conditions per free coordinate are `8/3 · m/(m+1) · k/(k+1)`, which *rises* towards 8/3 as the bricks across multiply (1.19 at two across, 1.71 at four); one per brick rises only to 1/3. The sentence could link `accuracy/higher-order.md` and the proofs appendix section "How good is the answer?".
- **`book/src/tissue/elements.md`, "What this model leaves out", first bullet ("The last few percent")**: could link `accuracy/convergence.md` (order of convergence, Richardson) and `accuracy/higher-order.md` (shear locking of straight-edged bricks).
- **`book/src/solving/trust.md`, "A worked example: halving the step"**: the same idea in space is `accuracy/convergence.md`; a one-line forward link would fit.
- **`book/src/tissue/stored-energy.md`**: P6's proposed section "Reading stress out of a body" is now the chapter `accuracy/stress.md`, which embeds `stress-inside`; the P6 proposal above is done.
- **Lab `stress-inside`'s summary** says the pressure "can alternate from brick to brick; averaging it to the corners removes that": now proved (`Kenoma.Stress.nodal_average_checkerboard`).
- **`book/src/arm/limits.md`**, if it lists what is unconverged: the arm has been solved statically at 8 and 6 mm only (P6 §2), not on the three sizes an order needs; `accuracy/convergence.md` says so.

## From book part B2a (weight, steps near a saddle, two pieces in one brick, fill-in; 2026-11-17)

New: `tissue/weight.md`, `solving/saddles.md`, the section "Two pieces in one brick" in `tissue/bodies-from-surfaces.md` and "Fill-in in three dimensions" in `solving/linear-systems.md`. Sentences elsewhere that should follow them (not edited here: other chapters' owners):

- **`book/src/tissue/equilibrium.md`** :135, the paragraph on the repaired matrix ("One new difficulty has no counterpart on a curve…"), and the leaves-out item "More than one valley": both can point to [Steps near a saddle](../solving/saddles.md), which measures the repair's linear finish and the balance a path reaches.
- **`book/src/tissue/equilibrium.md`** :23 and :174, and **`book/src/solving/coupling.md`** :3, :17, :29 and :140 ("no mass"): the tissue can now have weight (the chapter "Tissue that has weight"); the statements stay true of a weightless tissue but should say so. Listed under P5 as well.
- **`book/src/tissue/weight.md`**, leaves-out item "Inertia": points to `solving/stiff-steps.md` because `solving/inertia.md` (C4) is not written; point it to C4 when it is. The same chapter's `sag-and-jiggle` laboratory has only the gravity preset; C4's motion preset belongs to the same laboratory (`crates/biomech_labs/src/labs/tissue/sag.rs`).
- **`book/src/solving/saddles.md`**, "Next": leads to `coupling.md`; when C3 (`solving/multigrid.md`) is written it comes between them and the sentence should lead there.
- **`r12-synthesis.md` (c), S2**: names the `matrix-order` laboratory for fill-in, but that laboratory is about the order of two matrix products (`math/matrices.md`), not elimination order; S2 has no laboratory.
- If cell duplication (R12a step 1) is built into the arm's lattice builder, `tissue/bodies-from-surfaces.md` ("The lattices of the arm's muscles in this book are built without it…" and the leaves-out item "Separate pieces in the arm's bricks") changes, and the measured share of extra nodes replaces the 5–15 % estimate.

## From book task B2c (the chapters on inertia, damping and the energy ledger)

New chapters `book/src/solving/inertia.md`, `damping.md` and `energy-ledger.md` sit between `coupling.md` and `trust.md`. Sentences elsewhere that should change:

- **`book/src/solving/coupling.md`**, the closing "**Next:**" line points to `trust.md`; it should lead to [When tissue's own inertia matters](inertia.md). Its leaves-out item "**The muscle's own mass.** The tissue has none. In the arm its mass is counted in the bones'" should point to `inertia.md`.
- **`book/src/solving/stiff-steps.md`**, leaves-out item "**Fast motion that should be kept.**": the tissue's own integrators (backward Euler, trapezoidal, Bossak) are in `inertia.md` and can be linked there.
- **`book/src/tissue/fibre-speed.md`:29** ("the passive part pulls the same whether the fibre is moving or not") can link to `damping.md` for the ground substance's viscous stress.
- The damping value (η = 25 Pa·s; ζ 0.15–0.25 composite) is stated in `damping.md` as provisional. When R14c settles it, `damping.md` (sections "How much tissue loses", "The viscous law", the worked example, the table) and the default of the `damped-wobble` lab (`crates/biomech_labs/src/labs/solving/tissue_wobble.rs`, `Experiment::default_viscosity`) change together.

### Integration note (B2c damping value, 2026-11-17)

- **`book/src/solving/damping.md`** keeps η = 25 Pa·s. R14c (`reports/r14c-rate-dependent-tissue.md`, item 5) now recommends η = 20 Pa·s (range 16–30), ζ = 0.16 at 13.4 Hz, but the chapter's worked example (ζ = 0.190 from the block's 12.43 Hz ring), its rate-rule table, the lab's steps (η = 0 and η = 50) and its "what the lab shows" figures (12.4–12.7 Hz, ζ ≈ 0.19) were measured with 25 Pa·s, the simulator's current value. Changing the text alone would make those numbers wrong. If the owner adopts 20 Pa·s (R14c's open decision (b)), change the simulator's value and the lab's default, rerun `tissue-wobble`/`damped-wobble`, and update lines 53, 81–83, 103 and 118 of `damping.md` with the new measurements and a citation of R14c.
