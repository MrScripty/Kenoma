# Execution ledger — accurate arm baseline

Dated slice, verification, deviation and commit summaries. Newest last.

## 2026-11-13 — plan admitted

- Repository review found no model output tested against any published measurement, and no ligament, cartilage or multi-joint model. Details are in the review delivered to the owner the same day.
- Owner set the objective, the five-stage fidelity ladder, the chapter-with-model-and-test method, the book structure, Rust with a native desktop target, and gave the `start` operation.
- Branch `feature/accurate-arm-baseline` created from `origin/main` at `66e76ca`.
- Atlas check: the BodyParts3D index shipped in `education/data/elbow-v1/sources/` lists the right upper-limb bones and most muscles, the forearm interosseous membrane and the wrist flexor retinaculum. It lists no limb ligaments and no articular cartilage. Those must be built from published anatomy and labelled as constructed. Recorded as issue I1.

## 2026-11-13 — M0 foundations (in progress)

Committed on `feature/accurate-arm-baseline`:
- `de110bd` plan + `crates/biomech` rigid dynamics (spatial algebra, recursive Newton–Euler, composite rigid body, RK4, Dormand–Prince). Checked against closed-form results: large-amplitude pendulum period, double-pendulum Lagrangian equations, energy conservation of a three-link spatial chain. 15 tests.
- `c70031e` lab framework (`crates/biomech_labs`), WebAssembly bindings (`crates/biomech_wasm`), book skeleton with viewer (`book/`), citation registry and `tools/labcheck`. First labs: `force`, `time-stepping`. Browser check: 2 of 2 labs pass in headless Chromium.
- `bb95ed7` registry split into `reference/sources/*.toml`; `book/AUTHORING.md`.

Tooling installed in git-ignored `.tools/cargo`: mdbook 0.5.4, mdbook-katex 0.10.0, wasm-bindgen-cli 0.2.129 (the globally installed 0.2.108 does not match the lockfile).

Decisions:
- Owner confirmed OpenSim may be used locally to generate test fixtures only; it is never a dependency of the simulator.
- Labs are defined once in Rust and drawn by both front ends; a lab's camera states the extent that must stay in view.
- Clippy's `indexing_slicing` is allowed in the numeric crates (issue I2).

Delegated, running in parallel (each in its own staging directory or git worktree):
- R1a muscle model definitions → `reference/_staging/muscle-models/`, `reports/r1a-muscle-model-definitions.md`
- R1b measured muscle/tendon/strength/anthropometry data → `reference/_staging/muscle-tendon/`, `reports/r1b-measured-muscle-tendon-data.md`
- R2 OpenSim oracle and upper-limb model licences → `.tools/`, `tools/oracles/`, `reference/_staging/opensim/`, `reports/r2-opensim-oracle.md`
- R3 joints, ligaments, cartilage → `reference/_staging/joints/`, `reports/r3-joint-ligament-cartilage.md`
- R4 full right-upper-limb atlas geometry → `models/_staging/atlas/`, `reports/r4-atlas-geometry.md`
- Book part 1 (mathematics), part 2 (rigid mechanics), part 3 (skeleton): chapters, labs, tests, glossary and sources, each on a worktree branch.
- Desktop application shell (`crates/kenoma_desktop`) on a worktree branch.

Integration is serial: each branch is reviewed, merged and re-verified (tests, clippy, book build, labcheck) by the plan owner.

## 2026-11-13 — core physics checkpoint

Committed on `feature/accurate-arm-baseline` (61 tests in `crates/biomech`, clippy clean):
- `8655a44` tissue solver core: material point law, mean-dilatation brick, block-sparse matrix with truncated conjugate gradients, Newton equilibrium. Benchmarks: incompressible neo-Hookean stretch (0.3%), isometric active force (0.2%), an activated block shortening to the analytic stretch and bulging by λ^(-1/2) with volume kept to 0.1%, cantilever against beam theory, exact patch test.
- `e076f84` muscle–tendon model (De Groote–Fregly 2016 as coded in OpenSim 4.6). Against OpenSim-generated tables for Arm26: 4,000+ curve samples to 1e-12, activation step response to 1e-8, rigid-tendon and stretchy-tendon isometric states for every muscle, angle and activation to 1e-7. Tendon strain at peak isometric force 4.9%. **A1 and A4 satisfied for this formulation.**
- `fb0f151` research data promoted: `reference/muscle-models`, `reference/measurements` (59 tables), `reference/joints`; registry at 217 sources with read depth recorded. Issues I4–I6 opened.
- `5038aa8` muscle paths, moment arms, muscle-driven skeleton model. The Arm26 forearm swinging under gravity follows OpenSim to 1e-9 rad.
- `57227f9` tissue fibre laws on the 1D curves: a block of muscle tissue pulls like the 1D model to 0.3% of maximum isometric force (stable range). Issue I7 opened (falling-limb instability).
- `a8d698e` wrapping around spheres and cylinders; pulley check exact.

Decisions:
- Primary muscle formulation is De Groote–Fregly 2016 (closed-form, smooth, rigid-tendon mode available), chosen over the research task's suggestion of Thelen 2003 because it is already verified against OpenSim to rounding error and its smoothness suits the implicit solves and the tissue fibre law.
- OpenSim-exact wrapping (quadrant constraints, ellipsoids) is not reproduced. The simulator's own wrapping (sphere, cylinder) is validated analytically; full muscle-driven dynamics is compared with OpenSim on a wrap-free variant of Arm26 (requested from R2).
- Tissue contact will use signed-distance fields carried in each body's reference shape, with points of one body tested against the field of another (the approach of McAdams et al. 2011), on brick lattices built from the atlas surfaces.

Research results received: R1a (definitions), R1b (measurements; gaps in I4, I6), R3 (joints; ligament stiffness and cartilage properties paywalled, no licensed ligament or cartilage geometry found). Still running: R2 (OpenSim fixtures, wrap-free Arm26 requested), R4 (atlas), book parts 1–3, desktop app, geometry utilities.

Next: integrate finished branches; compare the muscle-driven model with OpenSim on wrap-free Arm26; build the stage-1 arm lab and Part 4 chapters; then lattice bodies, fibre fields, attachments and contact for the 3D arm.

## 2026-11-13 — integration checkpoint: parts 1–4, desktop, geometry, proofs, atlas arm

Merged and re-verified on `feature/accurate-arm-baseline` (workspace tests, clippy, registry check, book build, 29 labs in headless Chromium, `proofs/check.sh`):
- Book parts: mathematics toolkit (4 chapters, 8 labs), rigid mechanics (3 chapters, 5 labs), skeleton (6 chapters, 8 labs), muscle fibre and tendon (8 chapters, 7 labs). Two review passes asked each author how much of every source was actually read; the registry now records that per source (`read`), and eleven sentences that claimed more than was read were corrected.
- `crates/kenoma_desktop`: egui application with a wgpu 3D viewport, headless screenshots and a smoke run.
- `biomech::geometry`: meshes, OBJ text, BVH closest points, winding numbers, signed-distance grids.
- `proofs/`: 59 Lean theorems about the implemented laws, each mirrored by a Rust test; no `sorry`, no added axiom. A12 satisfied.
- Core additions: sparse direct solver for tissue equilibrium; segment mass properties and quaternions; task tracking by muscle excitation (`biomech::task`); both adaptive integrators now retry a step shorter when a trial point is outside the derivative's domain.
- Atlas: 138 release-4.0 surfaces promoted to `models/atlas/` with licence evidence; release 3.0 kept out (licence unresolved).
- Research R5 (`reports/r5-arm-model-inputs.md`): subject, ranges of motion, joint axes, sarcomere lengths in stated postures, latissimus dorsi path; 66 sources registered.

The atlas arm (`crates/arm_builder` → `models/arm/arm.json`, loaded by `crates/biomech_arm`):
- Skeleton: seven coordinates (three at the shoulder, elbow flexion, forearm rotation, two at the wrist) with centres and axes measured on the atlas bones; segment masses from de Leva 1996 for a 65 kg subject.
- Nine elbow muscles with attachments, centrelines and wrapping radii measured on their atlas surfaces by general rules; no path point was adjusted.
- Against measurement: A2 partial (issue I9), A3 satisfied, A5 partial (curl of 2 kg). Fibre excursions over 100° of flexion: biceps long head 54 % of optimal length (measured 56 %), short head 50 % (48 %), triceps long head 26 % (28 %).

Decisions:
- A muscle path is a taut string from the centre of its origin area to the centre of its insertion area, bending only at held points and wrapping surfaces; attachments and wrapping radii are measured from the atlas, never typed in.
- Where the atlas and published measurements disagree (brachioradialis, pronator teres), the atlas geometry is kept and the disagreement is reported (I9) rather than fitted away.
- Tendon slack length comes from the fibres' length in one stated pose. That length is measured for brachioradialis (Lieber 2005), assumed by the source for triceps (Murray 2000), and calibrated for the other flexors (one number against Frey-Law's flexion strength), each labelled as such in the model file.
- The model's world frame is the book's and the ISB's: x forward, y up, z to the subject's right.

Delegated and running: remaining forearm, hand and shoulder muscles; the real elbow (stage 4); chapters and labs for the stage 1 and 2 models and for leverage, load sharing and ligaments.

Next for the plan owner: the arm as a laboratory (book and desktop), the stage-3 chapter, then the stage-5 design (tissue bodies from the atlas surfaces, fibre fields, contact).

## 2026-11-13 — decision: muscle strength from the subject's own muscle volumes

Measured on the atlas surfaces, the subject's muscle volumes differ widely from the generic model whose peak forces had been copied (biceps 169.5 cm³, brachialis 76.7, brachioradialis 79.1, triceps 327.3; Holzbaur 2007's ten adults average 143.7, 143.7, 65.1 and 372.1). Keeping the copied forces would mean a force per unit of muscle volume that differs several-fold between muscles, and the three-dimensional tissue model, whose force is stress times cross-section, could not agree with the line model.

Decision: peak force = one specific tension (50.8 N/cm², fitted by Saul et al. 2015 to in-vivo volumes of young men) × the muscle's enclosed atlas volume ÷ its optimal fibre length. Strength is then compared with measurements after scaling the model to the measured group's stature and body mass (`ArmDefinition::scaled`: lengths with stature, masses with body mass, peak force with mass over stature). The one calibrated number, the elbow flexors' fibre length at 10°, is re-derived under the new forces. The change is being made by the delegated muscle task, which owns the builder for now; acceptance claim A3 and issue I14 are re-evaluated when it lands.

Also done by the plan owner since the last entry: issues I5 (mathematics stylesheet and fonts vendored) and I12 (two fragile spots in the core) fixed; the book's remaining parts outlined (58 chapters); proportional scaling of the arm (milestone M6's mechanism) added with tests.

## 2026-11-13 — stage 4 merged: the real elbow

Merged from the delegated task (four commits) and re-verified (builder check, 359 tests with 3 ignored, clippy, registry at 323 sources):
- `biomech::joint`: passive force elements on the muscle-driven model (ligament bundles on wrapping paths; cartilage contact as an elastic foundation between an analytic surface and a patch of points), with their elastic energy and dissipation in the energy account, a static solver for the pose where forces balance, and a six-coordinate joint.
- `crates/arm_builder/src/elbow.rs` → `models/arm/elbow.json`: trochlea fitted as a solid of revolution (0.26 mm rms), capitellum as a ball (0.41 mm rms), both covered with published cartilage thickness; five ligament bundles placed on the atlas bones by geometric rules.
- `biomech_arm::real_elbow`: the arm with the ulna free in six directions; with the five new coordinates at zero it is the hinged arm to 1e-12.

Results (`crates/biomech_arm/tests/real_elbow.rs`): contact law against a closed form within 1 %; joint congruent through 10–140° (overlap ≤ 9.3 % of cartilage thickness); the joint's axis of motion within Bottlang's measured wander; flexion moment arms within 1.9 mm of the hinge; the 2 kg curl tracks to 0.16° with fibre work within 1 % of the hinge and the energy account closing; peak joint force in the curl 390 N. A6 is partial: see issues I16 (forearm joint surfaces are constructed mates because the atlas forearm is not seated), I17 (laxity calibrated through the joint gap), I18 (posterior bundle over-strained at the end of flexion; that test is kept, ignored, with its reason), I19 (no capsule).

Interruption: all six delegated tasks stopped on a usage limit and were resumed from their saved worktrees; nothing was lost.

Also merged since the last entry: chapters and labs on leverage, load sharing and ligaments (6 labs) and on the stage 1 and stage 2 models (4 labs); 39 labs pass in headless Chromium. Five sources registered twice were merged and the registry check now refuses a second id for one DOI.

## 2026-11-13 — the arm in both front ends; solving and tissue-foundation chapters

Merged and re-verified (workspace tests, clippy, registry at 343 sources, book build, 55 labs in headless Chromium, desktop smoke run):
- Lab framework: a lab declares named mesh assets once and places them each frame by a rigid transform; the browser viewer and the desktop renderer build each geometry once. 29 arm bone surfaces are embedded (only the scapula is reduced, 26,172 to 2,000 triangles); the WebAssembly module grew from 1.27 to 2.40 MB.
- Three arm laboratories reading the model file: `whole-arm` (any pose, every muscle's path, moment arms beside Murray's measured peaks), `elbow-strength` (model at a chosen stature and mass beside Frey-Law's means), `weight-curl` (target motion followed by muscle excitation, energy account). A10 satisfied.
- Chapters: stage 3 (the whole arm in one dimension); stiff steps, linear systems, how the simulator is checked; six chapters on the foundations of deformable tissue (8 labs). 45 of the 58 chapters in the outline are now written.
- Core additions from the chapter work: fixed implicit steps and amplification factors (`integrate.rs`, with `tr_bdf2` refactored to share them, bit-identical on four cases), steepest descent, outer faces of a brick body, a pointwise-volume brick used only to demonstrate locking. `dopri5` now takes an interval shorter than its minimum step in one step.

Operations: the shared disk filled completely (3.1 TB drive) during these merges; the build caches of finished worktrees were deleted (about 50 GB) and dependencies are now built without debug information.

Known follow-ups: the stage-3 and checking chapters quote strength numbers that will change when muscle forces are taken from atlas volumes (the delegated muscle task); the tissue solver stalls when fibres shorten below about 0.52 of optimal length (passed to the tissue task); the arm is small in the lab view because room is kept for the hanging arm.

## 2026-11-13 — stage 5 machinery merged

Merged from the delegated task (ten commits) and re-verified (488 tests in the simulator, arm and lab crates; clippy; WebAssembly build; 55 labs):
- `tissue/lattice.rs`: a body on a regular lattice from a closed surface, each cut cell weighted by its filled fraction (volume error below 0.05 (h/R)² for ball, cylinder and bent tube; whole cells overshoot by 17–94 %), with the surface embedded in the lattice.
- `tissue/fibre_field.rs`, `regions.rs`: fibre directions from a Laplace solution between the attachments (within 2.5° of the tangent of a bent tube; exact on an aligned cylinder), cross-sectional area along the muscle, tendon and muscle regions from that area.
- `tissue/rate.rs`: fibres that feel their own speed through an implicit step; a uniform block reproduces the one-dimensional force at each length and speed within 0.5 % of peak force; issue I7's case now converges below a derived time step.
- `tissue/contact.rs`: penalty contact against a rigid obstacle's distance grid and between two deformable bodies, with exact gradient and Hessian; reaction equals load to 1e-6; force against Hertz's law within 5 % on the largest block.
- Fix: the fibre energy is now consistent with the fibre stress to 2e-12 of peak stress over 0.25–1.8 of optimal length (it was off by up to 1.6 % below 0.45), which removes a stall of the solver at short fibre lengths found while writing the tissue chapters.

Delegated next: the atlas muscles as tissue bodies attached to the skeleton and the elbow driven by tissue (claims A7 and A8); three chapters on the machinery; the six chapters on real joints; the chapter "What a muscle is". Still running: the remaining muscles of the line model.

## 2026-11-14 — the whole arm in one dimension is assembled

Merged and re-verified (simulator, arm, lab and desktop tests; clippy; registry at 353 sources; book build; 64 labs in headless Chromium):
- The remaining muscles: 45 muscle units in all over the shoulder, elbow, forearm, wrist and hand, each built from its atlas surface by general rules (attachment areas on sets of bones, tendons held at named levels, wrapping round the elbow, the wrist's two axes, bone shafts and the head of the humerus, several surfaces per span). Latissimus dorsi, absent from the atlas release in use, is borrowed from Seth 2019's model (issue I23).
- Peak force from the subject's own muscle volumes (50.8 N/cm² × volume ÷ fibre length); strength compared after scaling to the measured group. A3 satisfied on the new basis; A5 satisfied with rigid tendons (all seven joints, 1 kg). The build report gained a section stating every comparison and every known failure.
- Chapters and labs merged since the last entry: real joints (6 chapters, 8 labs), "What a muscle is" (1 chapter, 1 lab; plane cuts through closed surfaces added to the geometry code). 52 of the 58 chapters in the outline are written.

Open after this merge: the shoulder (I21), paths inside bone at range ends (I22), the borrowed latissimus dorsi (I23), named wrist and forearm deviations (I24), slow load sharing (I25, delegated), controller lag on light joints (I26), five very short tendons (I10).

Delegated and running: the atlas muscles as tissue bodies and the tissue-driven elbow (A7, A8); three chapters on the tissue machinery; a faster load-sharing solver with identical results; regeneration of the stage-3 and checking chapters' numbers, a clearer arm view, a visual review of the 45 paths, and the chapters "The arm, piece by piece", "Fitting the arm to a person" and "What the model leaves out".

## 2026-11-14 — tissue machinery chapters merged; a verification gap closed

Merged and re-verified: three chapters and six labs on bodies from surfaces, fibre speed and contact (70 labs pass in headless Chromium; 55 of the 58 chapters in the outline are written).

A gap in the plan owner's verification, found and closed: `cargo test` stops at the first test file that fails, so after the muscle merge a failing real-joints lab test (a pinned joint force that the new muscle set changed from 233 to 212.8 N) was hidden behind an earlier failure and the merge was committed with it. All verification runs now use `--no-fail-fast`. The pinned value was brought up to date; the chapters that quote numbers depending on the muscle set (stage 3, how the simulator is checked, the real elbow) are being regenerated by their authors.

Two chapter sets had each embedded the long head of biceps at the same path, prepared differently; one script and one manifest were kept, and the tissue labs read a byte copy of the atlas file until their recorded numbers are regenerated on the shared surface (delegated). Issue I27 opened (contact between two bodies at flush faces).

## 2026-11-14 — delegated work moved to another model; state of the tissue arm

At the owner's instruction, delegated work other than chapter writing already under way was handed over: each running task committed its work, reported, and was continued by a new engineer in the same worktree from a written hand-over (`handover/` in that worktree, deleted when the task finishes).

The tissue arm as handed over (branch `worktree-agent-ab70b216e0ce6c371`, not merged): nine atlas muscles are deformable bodies attached to the skeleton, and the elbow can be driven by them, but neither claim is met.
- A7: volume change at most 0.21 % (met); fixed-end force of a body 0.47 to 0.60 of the line muscle's at full activation (not met: the claim is within 5 %); muscle surfaces overlap by up to 18.5 mm in the curl because contact between muscles is switched off (not met).
- A8: the tissue-driven 2 kg curl stalls near 87° of a 110° target; the tissue delivers 7.69 N·m where the line muscles in the same state would deliver 44.86 N·m. Thickness changes are of the measured size (belly shortening 27.3 % against 26.3 % measured mid-belly).
- Working hypotheses handed to the continuing task, to be tested before anything is built on them: the bodies' fibres span the whole belly, so the fibre architecture of the line model (fibres shorter than the belly) is lost; the bodies' moment arms are a third of the line model's because the flexors pass through each other and lie on the joint; the controller has no correction for the difference between the line model it plans with and the bodies it drives.

Issue I27's cause was found on that branch (contact points at vertices only). Issue I28 opened (the load-sharing solver's early stop on requests beyond strength).

## 2026-11-14 — the stage-3 chapter regenerated; four tasks delegated

Merged and re-verified (212 laboratory tests with `--no-fail-fast`, clippy, the stored arm model against a fresh build, the book build, 70 laboratories in headless Chromium, 355 sources): the chapter "The whole arm in one dimension" and the arm's numbers in "How the simulator is checked", rewritten for the 45-path arm with strength from the subject's muscle volumes. The weight-curl laboratory now keeps activations between 0 and 1 at the trial states inside a time step: its default 10 kg run had stopped at 0.50 s with an activation of 1.0000172, a rounding overshoot the muscle model rightly refuses. A test holds the run.

Also done by the plan owner: the repository's front page rewritten for the present state; the build workflow runs every test file even after one fails and includes the builder's tests and the check of the drawn bone surfaces; issue I20 partly closed (Hertz's law confirmed against a textbook section read in full).

Delegated and running: the tissue arm (A7, A8); the faster load-sharing solver (I25); the arm view (camera that follows the arm, choice of muscle groups, label column) with a review by eye of all 45 muscle paths, report only (I22); the chapters "The arm, piece by piece" and "Fitting the arm to a person" with the glossary of their part. Held back until the tissue arm and the path review settle: "What the model leaves out" and the four chapters on attachment, a muscle in three dimensions, coupling and the whole arm in three dimensions.

## 2026-11-14 — faster load sharing merged

Merged and re-verified (695 tests of the simulator, arm, builder, laboratories, WebAssembly bindings and desktop application with `--no-fail-fast`; clippy on the workspace; the stored arm model against a fresh build; the drawn bone surfaces; the book build; 70 laboratories in headless Chromium; 59 proofs; 356 sources):
- `share_load` finds the least-effort activations on the joint equations, one unknown per joint, and for a request beyond the muscles' strength runs the old rounds with each round solved exactly. About 300 times faster per call. The old routine is kept in `control/reference.rs` and the two are compared on 30,000 random problems, 1,500 at the edge of strength and every problem recorded from the three slow arm tests.
- `PathMemo` lets a caller find each pose's muscle paths once. With both, `cargo test -p biomech_arm` takes about a minute and a half where it took about thirty.
- No pinned number changed. In the slow tests only the printed shortfalls, the step counts (744 to 746, 2518 to 2499) and the sampling times of printed tables differ; replayed with the old solver, both tasks' trajectories agree within the integration tolerance.
- One defect fixed on the way: a muscle set with no capacity made the scaled request infinite and the answer not a number; the answer is now no activation, reported as not converged.
- Text brought into line by the plan owner: the load-sharing chapter's account of the solver, the proofs appendix, the claim and Lean docstring for the solver's matrix, the run time in the arm specification and report.

Issue I25 closed as fixed. Issue I28 (the old stopping rule's early stop beyond strength, reproduced on purpose) stays open and will be fixed as its own change once the arm-view branch, which edits the same laboratory test file, is merged. Known and left: the direct solve misses a few requests at the very edge of strength (3 of 15,000) and hands them to the rounds; the excitation bisection and passive joint forces computed twice are now the largest costs in the arm's tasks.

## 2026-11-14 — two chapters of the last part merged; the Sources page repaired

Merged and re-verified (222 laboratory tests, clippy, the stored arm model against a fresh build, the book build, 73 laboratory instances in headless Chromium, 356 sources): "The arm, piece by piece" and "Fitting the arm to a person", with the glossary of the part and the laboratories `joint-levers` and `fit-to-person`. Anatomical statements are sourced to Gray 1918, read at the pages named in its registry entry. Every model number the chapters quote is held by a test that reads the chapter's own tables. Counted from the outline: it has 58 pages besides "About this book" (53 chapters and 5 appendices), and 5 are still stubs: attachment, a muscle in three dimensions, coupling, "The whole arm in three dimensions" and "What the model leaves out". So 53 of 58 are written. (Earlier entries of this ledger gave 52 and 55 of 58 when seven were stubs; those counts were wrong, the right figure then was 51.)

A fault of the plan owner's found and repaired: 150 entries of the measurement and joint registries carried a copy of their licence line in the notes field (the script that promoted the staged research records took the wrong field), so the book's Sources page printed a licence after "Used for:". The notes were rebuilt from the staged records: the data tables that hold values from each source, the place in the source, and the researcher's remarks.

Checked on the printed pages after the chapters' author flagged it: the two papers of Holzbaur et al. 2007 disagree on the ages of two subjects, and the first gives a body-mass range in its text (50 to 86 kg) that its own table exceeds (93.0 kg). The tables in `reference/measurements` are as printed; nothing in the model uses the ages or the text's range. Issue I29 opened for three smaller findings of the same report.

## 2026-11-14 — the arm view merged; the paths reviewed by eye

Merged and re-verified (720 tests with `--no-fail-fast` including the desktop application; clippy on the workspace; the stored arm model against a fresh build; the drawn bone surfaces; the book build; 73 laboratory instances in headless Chromium; 59 proofs; 356 sources): the arm laboratories fit the view to the pose and follow it while playing, draw the chosen muscle thick and the others thin and pale by group, and put every label in a column with a leader line. A refresh of the 45-muscle arm in the browser went from 25 to 43 ms to about 2.4 ms (round bars drawn as instances, labels laid out once per frame). Known and left: the elbow-strength laboratory is cramped at phone width; the label column sits over the arm when the view is turned far round.

The review of the muscle paths by eye (I22) is recorded in the issue list. Its pictures are not in the repository. The plan owner read two of them against the model file and found the review's causes at the shoulder unreliable, for a reason that is itself a defect: the laboratory drew wrapping spheres as cylinders.

Delegated and running: corrections to the paths with a numerical diagnosis first, the load-sharing solver's early stop beyond strength (I28), the three items of I29, and regeneration of every number that moves. Still running: the tissue arm (A7, A8).

A recommendation for after these: the largest known error of the one-dimensional arm is the fixed shoulder blade (I21: abduction at 0.40 of measured strength, moment arms of the wrong sign at high elevation, paths through bone with the arm overhead). Moving the shoulder blade and collar bone with the humerus by a measured rhythm, as published arm models do, would address all three without new muscles. It is not started.

## 2026-11-14 — corrections merged; the tissue arm merged with its claims not met

Corrections, merged and re-verified (722 tests; the other checks as before): the load-sharing solver returns the least shortfall beyond strength (I28 fixed; no pinned number moved); wrapping spheres are drawn as spheres; one strength calculation serves both laboratories (I29 done); the build report gives a measured cause for every path that lies deep in bone and counts depths a second way, over the poses a fixed shoulder blade can represent. No path was changed: one general surface for the forearm extensors was tried, never engaged and was reverted (I22 stays open with four named items).

The tissue arm, merged and re-verified (750 tests with `--no-fail-fast`, 14 ignored; clippy on the workspace; the stored arm model and tissue bodies against a fresh build; the book build; 73 laboratory instances in headless Chromium; 59 proofs; 374 sources): tissue on a moving skeleton with a work account that closes, nine atlas muscles as bodies attached to the skeleton, a belly law that carries the line muscle's force through any belly shape, tendons matched to the line muscle's compliance, a controller for the tissue elbow that corrects for the error of the line model it plans with, contact points at triangle centres (I27 fixed), and a recorded curl. A7 and A8 are not met; the plan's claim table has the measured numbers.

What the second round of that work established: the force gap was not the mechanism the plan owner had proposed (the bodies' fibres were already cut to the line muscle's span); with the controller's correction every flexor reaches full activation and the elbow still stops, so what is missing is the bodies' capacity; the bodies' leverage at the elbow is the largest single shortfall; the relaxed lateral head of triceps resists with six times its line muscle's force; contact between muscles has not been attempted. The plan owner's reading of the numbers: the lattice is 8 mm cubes and the levers and insertions at the elbow are 8 to 27 mm, and nobody has yet measured how the results change with the lattice's size.

Next, delegated: a third round on the tissue arm beginning with that measurement; the chapter on coupling tissue to the skeleton, whose machinery is tested and stable. Held until the tissue arm settles: the chapters on attachment, a muscle in three dimensions and the whole arm in three dimensions, and "What the model leaves out".

## 2026-11-14 — the chapter on coupling tissue to the skeleton merged

Merged and re-verified (233 laboratory tests, clippy, the stored arm model against a fresh build, the book build, 74 laboratory placements in headless Chromium, 376 sources): "Tissue and skeleton together" with the laboratory `tissue-skeleton`, a hinged forearm turned by a block of muscle. The chapter derives the step the simulator takes (velocity Verlet with one tissue solve per step), the two limits on its length and the two accounts of work, and checks a run against a spring and damper whose stiffness and damping are measured from the model itself (period 0.939 s against 0.944 s; each swing 0.811 of the last against 0.815). Every number it quotes is held by `crates/biomech_labs/tests/coupling.rs`. The plan owner read the chapter against the documentation of `crates/biomech/src/tissue/motion.rs` and `coupled.rs` and found them in agreement. 54 of 58 pages are now written.

Two sources were added, each read in part and registered so: Hairer, Lubich and Wanner 2003 (the Störmer–Verlet method) and chapter 23 of Dourmashkin's notes (the damped oscillator). Three statements of the chapter rest on the simulator's own documentation and say so: why bone and tissue are not solved as one, that a stiff tendon would set the stiffness limit, and that the accounts close to second order (the last is also measured).

Opened from the author's report: I31 (both viewers draw an upright ruler wrongly) and I32 (a name that means two things in code and book; a comment in the tissue elbow that gives the fibres' account as first order where this laboratory measures second; the fibre account written twice). The chapter defines a bound node itself, because the chapter on attachment that should define it first is still a stub; when that chapter is written the definition moves there.

Still running: the third round on the tissue arm.

## 2026-11-14 — the whole arm with stretching tendons; the controller's lag found and removed

Merged and re-verified (759 tests, 14 ignored; the other checks as before). Two open questions about the one-dimensional arm were measured and then fixed.

The tracking lag (I26). In the whole-arm task forearm rotation fell 5.8° behind its target and wrist deviation ran 4.3° ahead, and the build report offered a cause it called unproven. Changing one thing at a time showed the cause: the controller asks each activation to reach its wanted value within its activation horizon (20 ms), so the muscles deliver at each instant the joint forces wanted 20 ms earlier. Every joint's stray grew in proportion to the horizon (2.9°, 5.8° and 11.6° at 10, 20 and 40 ms), and making activation a hundred times faster with the same horizon changed nothing, which rules out the report's earlier guess. `Model::track_ahead` asks for the activations wanted at the end of the horizon. No joint now strays more than 0.33°, and the test holds all seven to 3°. A first scheme, which also predicted the error, turned the feedback positive and was rejected; its equation is in the notes of `task.rs`.

Stretching tendons (A5). The seven-joint task had only ever been run with rigid tendons. With stretching tendons it runs to the end, the muscles are never short and the account closes to 1.4e-6 J in 11.70 J, of which 0.68 J is stored in the tendons. One correction was needed: reckoning each muscle's force with its tendon at slack length left the held wrist 8.2° from its target, so the controller can now take each tendon as stretched as it is (`Tracking::with_tendons_as_stretched`). The 3.8 mm tendon of the medial head of triceps (I10) caused no trouble. A5 is now recorded as satisfied.

Added by the plan owner after the merge: the chapter's paragraph on the run with stretching tendons, and assertions that hold every number the chapter quotes for the three runs. The first figure quoted for the wrist (8.0°) had been measured with the older form of the controller; the test measured 8.2° with the present one, and the chapter and the model's note were corrected.

Opened: I33. The curl, the two laboratories that use the controller and the tissue elbow still run the uncorrected form. Delegated: moving the curl and the laboratories over, with every quoted number regenerated and the explanation moved to the chapter that introduces the controller.

## 2026-11-14 — viewer fixes merged

Merged and re-verified (348 laboratory and desktop tests; clippy; the book build; 74 laboratory placements in headless Chromium): I31 fixed in both viewers by one rule stated on the scene item, with most laboratories' private upright rulers replaced by the item; two of I30's four conditions fixed (pale reference surfaces in the dark theme; the desktop plot's legend above the plot). The other two are not fixed and are recorded in I30 with what each needs: a narrow layout for the elbow-strength chart at phone width, and labels laid out on screen for views turned far round. The plan owner looked at the before and after pictures.

## 2026-11-14 — the tissue arm's third round merged; both shortfalls located, neither closed

Merged and re-verified (765 tests, 18 ignored; clippy on the workspace; the stored arm model and tissue bodies against a fresh build; the book build; 74 laboratory placements; 59 proofs; 376 sources). A7 and A8 are still not met. What the round established, by measurement:

Force is a matter of the lattice. On cubes of 8, 6, 5, 4 and 3 mm the brachialis body at 12° gives 0.64, 0.74, 0.77, 0.83 and 0.87 of its line muscle; the plan owner notes that the shortfall divided by the cube size is the same at all five (0.043 to 0.046 per millimetre), so the error is of first order in the cube size and the body tends to its line muscle as the cubes shrink. The loss lies in the cubes the surface cuts (82 % of brachialis's volume at 8 mm, 40 % at 3 mm): their fibres sit at 0.58 of optimal length where those of whole cubes sit at 0.82. On a spindle, holding every node of the end planes gives 0.93 of the line muscle on every lattice, while binding the ends as the arm's bodies are bound gives 0.67 to 0.90 from 7.5 to 3 mm, and the lattice's outer nodes slide up to 50 mm toward the middle. Whole-cube binding, the lattice's tilt and the bulk modulus were each ruled out. The second round's finding that force "leaves the belly sideways" was wrong: tension along each belly is constant within 8 %; the earlier figure came from an estimate that is not valid where stretch varies within a station.

One fix was merged on those grounds: a cut cube's energy is taken over the tissue it holds, eighth by eighth. It lifts the spindle from 0.83 to 0.91 at 5 mm and the arm's bodies by less (brachialis 0.64 to 0.70 at 8 mm). Turning the fibres of cut cubes along the surface was tried and made things worse.

Leverage is a matter of the model, and a finer lattice does not change it. At 90° the pull of the brachialis body reaches the ulna through about 6 of 53 bound nodes at the edge of its attachment nearest the joint, 8 to 20 mm from the axis; its attachment moment arm is 8.2, 7.6 and 11.9 mm on 8, 6 and 4 mm cubes where the line muscle's is 26.8 mm. The biceps body's pull is parallel to its line muscle's and 13 mm nearer the axis, because the belly lies on the humerus with nothing beneath it. The plan owner looked at the round's pictures of both.

The curls: 2 kg peaks at 96.7° and ends 21° short (it was 93.2° and 24°); 1 kg 97.0° and 17° short. The thickness measurement stopped at a search that did not converge.

Next, in two parts. Force, delegated: hold the outer corners of cut cubes by continuing the deformation of the tissue-bearing cubes beside them, a published method for unfitted lattices, tested first on the spindle bound at its ends. Leverage: research first (R7, delegated: where and how the elbow muscles' tendons attach, measured moment arms, passive resistance, and how published three-dimensional muscle models pass force to bone), then the engineering.

## 2026-11-14 — research R7 and one controller for the one-dimensional arm merged

R7 (`reports/r7-elbow-attachments.md`, 62 sources, four tables): published footprints where brachialis, biceps and triceps attach, independent moment arms, passive elbow resistance, and how published finite-element muscle models pass force to bone. None of those models binds a body by proximity to bone; each fixes a footprint or a tendon end and lets the rest slide. The report recommends the same, with a stiffer tendon inside each body, and gives targets (`i_elbow_body_targets.csv`) to judge the bodies by instead of their line muscles. Many anatomical sources were read as abstracts only and are registered so.

I33 merged and re-verified (769 tests, 18 ignored; 74 laboratory placements; 59 proofs; 438 sources): every one-dimensional run uses the corrected controller and tracks more closely; the chapters' numbers were regenerated and are held by tests, including two that were already wrong. Remaining on the old form: the tissue elbow. The tissue arm's fourth round (force in cut cubes) was interrupted by a connection error and resumed.

## 2026-11-14 — tissue arm, fourth round: force in cut cubes

The hypothesis held: the force lost on coarse cubes came from the corners of cut cubes that belong to no whole cube. They are now tied to whole cubes at most two face steps away, by the aggregated unfitted finite element method (Badia, Verdugo and Martín 2018, `badia2018-aggregated-unfitted`), in `crates/biomech/src/tissue/extension.rs`; the arm's bodies use it by default and its searches are allowed 150 iterations. A spindle bound at its ends now pulls 0.93–0.97 of its line on cubes from 7.5 to 2.5 mm with no trend (before 0.79 to 0.94), and the spindle's belly-law gap fell from 5.0 % to 1.5 %. On 8 mm cubes, fully active, body over line: triceps long 0.86–0.91, triceps medial 0.88–0.96, brachialis 0.78–0.96, biceps long 0.90 to 2.22 (its fibres shorten less as the elbow bends). Bodies with no whole cube (pronator teres, extensor carpi radialis longus) are unchanged. The thickness measurement now runs to the end. Penetration 1.55 mm. A7 and A8 remain not met; the 2 kg curl on 8 mm ends 23.9° short (6 mm: 10.1° short) because of leverage and the relaxed lateral head of triceps, which resists with 295 N where its line muscle has 16 N. New issues I34 (recording header round trip) and I35 (brachioradialis stalls under bone contact with tied nodes). Measurements in the session scratchpad `tissue-round4/gamma2/`. Next: the fifth round, leverage built on R7.

## 2026-11-14 — labels laid out on screen (I30)

The label column of the arm laboratories is replaced by callouts that both viewers lay out on screen each frame, beside the arm's projected box on the side with more room; elbow-strength has a narrow chart layout below 400 px and phone views may be taller. This supersedes the fixed label column described in the entries above. Checked by eye in browser and desktop pictures from seven directions and by tests at three view sizes. `joint-levers` and `deformation-gradient` were then given narrow layouts of their own, closing I30.

## 2026-11-14 — tissue arm, fifth round: leverage

Three changes, each measured alone. Brachialis and the three heads of triceps are bound to the ulna only over their measured footprints (`kamineni2015-brachialis`, `wegmann2022`; the start of brachialis 11 mm below the coronoid tip is chosen from `cage1995`, read as an abstract, and the coronoid tip is constructed from the atlas): brachialis's leverage by the line of its pull rose from 8.1 to 20.1 mm at 90°. Each cube's fibres now change length by its own fibre path rather than one belly length (a model error: the lateral head of triceps has paths of 53–187 mm against a 122 mm belly): its relaxed pull fell from 350 to 55.5 N at 90°. The tissue elbow moved to the corrected controller (I33 closed). The 2 kg curl on 8 mm cubes now ends 5.4° short (was 23.9°); on 6 mm cubes and with 1 kg on 8 mm the motion is reached. Refuted: that biceps lies too close because nothing holds its belly forward — a bed of brachialis under it left its moment arm at 36.8 mm; its belly lies 82–99 mm from the axis, and its leverage is set where its tendon crosses the elbow. Not attempted: contact between muscles; a calibrated reference length for the lateral head (the line muscle itself sits at the target's edge). I34 fixed; I32 (b) fixed and (c) partly. A7 and A8 remain not met, chiefly on penetration into bone (1.41–3.53 mm). Logs in the session scratchpad `tissue-round5/`.

## 2026-11-14 — tissue arm, sixth round: contact

Penetration into bone came from cubes resting on bony ridges: an 8 mm cube cannot bend round a ridge, so its load sat on two or three points at 3.1–3.7 MPa while the mean pressure over the touching area was 0.3–0.6 MPa. A four times stiffer penalty only partly helped (brachialis 1.36 to 0.83 mm, the load gathering on fewer points). Contact with bone is now an augmented Lagrangian (`simo-laursen-1992`), updating each point's pressure until none is deeper than a twentieth of a cube: at most 0.40 mm in every curl and fixed-end state. I35 was not a stall: the search kept lowering its energy and balances after 261 iterations; the limit is now 400. Smooth contact between muscles was built and tested (no jump at cube faces, against a jump of 32 times the typical step for the old contact) and settles the triceps heads, but not biceps on brachialis, so the runs go without it (I37). Newly visible: the body of brachioradialis turns the elbow toward extension at 110° (I36). On 6 mm cubes the 2 kg curl reaches its target; on 8 mm the 1 kg curl now ends 2.5° short and the 2 kg 5.9° short. Logs in the session scratchpad `tissue-round6/`.

## 2026-11-14 — tissue arm, seventh round: brachioradialis and contact between muscles

I36's cause was binding: the atlas draws brachioradialis on the humerus right down to the lateral epicondyle, over the origin of extensor carpi radialis longus, and bound wherever it lay on bone it was held at the elbow's axis and pressed on the radius in flexion, the contact's moment cancelling the insertion's. Origins on the humerus can now be given footprints measured from the lateral epicondyle; brachioradialis is bound only from 45.2 mm above it (`bernholt2020`, `gray1918`). Its body's moment now follows its line muscle's, and every curl reaches and holds 110° (2 kg and 1 kg on 8 mm, 2 kg on 6 mm). The attribution of the mean-plane surface was checked and corrected to `adamson-alexa-2004`. Contact between muscles still does not settle the arm's bodies (I37); `MeshContact` was added, off by default. Refuted: that the 17 mm overlap is present in the atlas pose (0.58–1.70 mm there). Newly found: extensor carpi radialis longus and pronator teres turn the elbow the wrong way (I38). No cause found for the relaxed lateral head of triceps; the round-six figures by station were an unreliable measure. Logs in the session scratchpad `tissue-round7/`.

## 2026-11-14 — research R8: the elbow's ligaments, capsule and cartilage as solids

Asked for by the owner (I39). `reports/r8-elbow-ligaments-3d.md`, `reference/sources/elbow-ligaments-3d.toml` (139 sources: 48 read in full, 84 abstract only) and five tables in `reference/measurements/` (`i_elbow_ligament_geometry.csv`, `_material.csv`, `i_elbow_cartilage.csv`, `i_elbow_fe_ligament_models.csv`, `i_elbow_ligament_validation.csv`). Geometry is mostly measured; stiffness is not, and is to be calibrated per structure to the whole-bundle stiffnesses the line bundles already use, under the Weiss–Maker law with knee MCL constants. The R3 note calling the cartilage pair K 0.31 / G 0.37 MPa an error is withdrawn: it follows from Schenck's E 0.8 MPa, ν 0.07. Validation targets: roth2021, huffman2023, solitro2021, bauer2026, kwak2021, jo2021.


## 2026-11-15 — owner-supplied full texts; Z-Anatomy inspected

The owner supplied nine papers that R8 could read only as abstracts (Hoshika 2019, Ciccotti 2014, Erickson 2019, Fukai 2022, Noriego 2023, Pan 2019, Kork 2024, Wang 2023, Martin 1958). All are now read in full; the registry, the `i_elbow_*` tables and the R8 report are updated (merge `e2cdcdc`). The R8 statement that no elbow FE model segments ligaments from images or uses a hyperelastic law is reversed (Kork 2024; Pan 2019, Wang 2023). Wang 2023's capsule constant is a knee-MCL carry-over, so shoulder-capsule material stays the recommendation. Martin 1958 finds no quadrate ligament, so it is optional. Kahmann 2023 was read in full from its KU Leuven author manuscript (`4ca2adf`). Z-Anatomy was opened (`bca7d4a`): its elbow ligaments are hand-modelled, 0.5 mm display sheets of 4–30 vertices with no source, and are not a geometric reference.

## 2026-11-15 — tissue arm, round eight: contact between muscles (I37 closed)

Merged from `worktree-agent-a4426e8a7735939ec`. Contact between muscles is on by default: points are held against planes through their closest point on the neighbour's deformed triangles, the side is read by winding number, and pressures are updated from the held planes. The penalty is a tenth of the bulk modulus over the cube size (`lsdyna-theory-r14`, eq. 29.18; `nike3d-manual-1995`). Worst overlap in the 2 kg and 1 kg curls on 8 mm: 0.37 and 0.38 mm (17.9 mm before). Both curls reach and hold 110° (stray 0.60° and 0.79°); the 6 mm curl with contact was stopped (about 23 hours at up to 4 minutes a step). Steps cost 17–21 s, against 2 s. Fibre residual −0.171 J of 13.25 J and +0.185 J of 9.17 J, not explained. I38: activation, fibre direction, the hinge reaction, cube size, bone contact and origin binding ruled out; the bodies' pull runs 6–10 mm behind the axis because they bend from their broad bound origin; no fix. Biceps shortens uniformly because its fibres are parallel and equal in length (`blemker2005`). With contact on, brachialis gets thinner front to back as it activates (−6.1 % at 0.2); its thickness test fails and is left failing. Relaxed lateral triceps: no cause found. Recording `elbow-curl.kenrun` re-recorded with contact (no pair over 1 mm in 35 frames).

## 2026-11-15 — I39, ligament round 1: the elbow's ligaments as deformable solids

Merged from `worktree-agent-a1979e0cb44656eb1`. Weiss–Maker law (`crates/biomech/src/tissue/weiss_maker.rs`, knee constants) with unit tests against its analytic stress; `SolidLigaments` force element (`crates/biomech/src/joint/solid_ligament.rs`) balanced with the existing Newton solver; builder `crates/arm_builder/src/ligaments.rs` with spec `models/arm/ligament-spec.toml`, output `models/arm/ligaments.json`. Five bodies (AB, PB, RCL, LUCL, annular ring of 278.75°) at about 1.2 mm bricks, two through each thickness, 1,304 bricks. Geometry matches ikezu2020 and noriego2023 widths, thicknesses and footprints; the LUCL is 31.3 mm long against 44–48.5 mm. Fibre stiffness calibrated by finite-element pulls to the line model's bundle stiffness. Reference stretches constructed (R8 §6.7's rule left the bands holding hundreds of newtons at rest). Selected by `LigamentModel::Solids`; lines stay the default. Passive validation, lines/bodies: roth2021 5° valgus intact 9.24/5.36 N·m (6.23–7.11), released 0.89/1.91 (1.90–3.31); solitro2021 2.19/1.43 N·m/° (1.52); huffman2023 8.1/9.8 % (8.1); liu2022mcl bodies 5.34/4.37/2.86/1.52° (4.76/3.70/2.52/1.17). Fails: intact slope, AB-and-TL-cut stiffness, the lateral side (varus 15.1°/8.7° at 2 N·m). A settle costs 1–4 minutes against under a second for lines. Deferred: transverse ligament, capsule, cartilage, radio-ulnar freedom, contact between ligaments, LUCL bone contact.

## 2026-11-15 — I39, ligament round 2: the lateral side, the radius freed, the capsule

Merged from `worktree-agent-a893a80b029158d54`. A diagnostic at 30° and 2 N·m varus found four causes of round 1's lateral failure: the LUCL had to straighten through the radial head before it carried load; its bone contact could never act (the radius offset of 3.27 mm lay outside the obstacle grid's 2.5 mm band); the annular ring the RCL is tied into started inside its contact, so 38 of its 259 points took part and the RCL's tied end moved 8.9 mm; and the LUCL inserted 9.7 mm below the radiocapitellar line against 24.4 mm in bernholt2020. Fixed by one distance grid shared by builder and runtime (5 mm band), the ring laid clear of it, the LUCL inserted 24.8 mm below the line (footprint centres 46.1 mm apart, 44–48.5 measured), kept off the bones and tied to the ring where it lies over it (noriego2023). Varus at 2 N·m: 5.41° at 30°, 2.94° at 90°. The LUCL's ball-wrapped path is shorter than its real one, so it pulls 6–13 N at rest. `ElbowOptions::radius_free` (bodies only, off by default) adds two slides of the radius and a radio-ulnar cartilage contact; the ring presses 14–38 N on the head and the radius slides at most 0.65 mm. The capsule is two neo-Hookean sheets (moore2010, 2.97 MPa; 1.3 and 2.5 mm, fukai2022; 1,030 bricks) on kamineni2015's and barco2017's lines, with constructed lengths; its ties to the AB and PB are 2 nodes. With the capsule: roth2021 released 2.40 N·m (1.90–3.31), stiffness 1.61 N·m/° (1.52–1.64), AB strain 8.0 % (8.1); too stiff at 90° (roth intact 8.48 N·m, liu2022mcl 1.11° against 2.52), no rest pose at 120°, and cutting the capsule changes laxity by 18 % at 90° against nielsen1999's near zero. Cartilage was not built. The tissue Newton tolerance went from 1e-7 to 1e-6 N, because with the capsule the search stalled at a rounding floor; the direct solver's symbolic analysis is kept between balances. A full balance under load takes 4–10 minutes. The line model's LUCL insertion in `elbow-spec.toml` is still 9.7 mm below the joint line; it was left so that the lines' validated results stand.

## 2026-11-15 — I39, ligament round 3: the 90° stiffness diagnosed, the capsule as fabric, cartilage as layers

Merged from `worktree-agent-ae331e617aeddedf8`; the agent stopped early when the shared drive fell to 1.7 GB from other work, so several runs never finished. A test splitting the valgus moment at 90° by body and surface found bone contact carries most of 2 N·m (radial head 0.9–1.0, trochlea 0.5–0.7, anterior bundle 0.3–0.4 N·m), and that the bodies' joint is stiffer than the lines' because the bands press it together at rest (45 + 16 N of contact against 12 + 0 N). Cutting both capsule sheets loosened it by only 0.24°; halving the LUCL's preload changed nothing. Changes on stated grounds: the LUCL is stress-free as laid (round 2's reference stretch of 1.022–1.084 came from a ball path shorter than the band's own, against the sources' "slack in extension"), and the capsule is a tension-only fabric (moore2010's 2.97 MPa along and across the sheet, matrix C1 0.01 MPa chosen), which at rest at 90° pulls 2.7 and 0.5 N in place of 17.0 and 6.8 N. liu2022mcl 4.87/3.06/1.35° at 30/60/90° (4.76/3.70/2.52); roth2021 8.01 N·m. The posterior bundle's 13 N at rest comes from its knee-MCL matrix with slack fibres and was left. Cartilage: `ElbowOptions::cartilage = Layers` builds four neo-Hookean layers (kahmann2023's 6 MPa, ν 0.4; miyamura's zone thickness; 4,528 bricks, two through the thickness, justified by a 1.7 % convergence test against four) with a new penalty contact between deformable layers (`crates/biomech/src/tissue/layer_contact.rs`), re-paired to a 1 nm tolerance with node-interpolated normals. At 100 N axial load the radius takes 7.4 % against asik2022's 55 %, a limit of the joint's fit (0.41 mm clearance at the radial head), not of the cartilage. Two balances with the layers took 903 s. A reuse of the solver's kept factorisation for a changed sparsity pattern of the same block count was found and avoided. Not reached: the layers at 500 and 1000 N and flexed, roth2021's patch, liu at 120°, kwak2021 at 90°, the capsule cut, the freed radius.

## 2026-11-15 — I39, ligament round 4: a faster balance, round 3's runs finished, the radial share traced to the clearances

Merged from `worktree-agent-a90e89e389fed870f`; bodies and defaults unchanged. Cost: gradient-only brick evaluations, positive bricks skipping the eigensolution, and the statics search's differences answered by steps of the last balance's factorised stiffness (falling back to a full balance; `SolidLigamentSettings::linearised_probes`) make a balance about 3.5 times faster with identical results (the 90° diagnosis 3,035 → 878 s; layers at 100 N 1,123 → 280 s). A fallback fix lets the layers run under load at all. Within one SD: roth2021 AB released 2.13 N·m, solitro2021 1.48 N·m/° (layers 1.38), huffman2023 8.4 %, liu2022mcl 30/60° (layers also 120°), nielsen1999 (≤0.06°). Fails: liu at 90° (1.35°; layers 1.62°; 2.52±0.80), solitro2021 AB cut (0.19), the lateral cut states (no rest pose; bauer2026 dislocates to 76–82°). The radius's share of an axial load comes from the difference between the constructed clearances (0.26 and 0.41 mm): 0/34 % at 100/1000 N as built, 36–50 % with one clearance; left for the owner under I16. The posterior bundle's knee matrix cannot be scaled down (no rest pose at 0.3 or 0.1), and smith2019's abstract conflicts with the calibrated fibres. The agent stopped at 1.94 GB free: the layers at 500 and 1000 N and roth2021's patch were not reached. Checks on the merged tree (identical to the agent's): fmt, clippy, all 44 test targets of biomech, biomech_arm and arm_builder run one at a time, builder check, 585 sources; labs, desktop tests, labcheck and proofs were not re-run for lack of disk.

## 2026-11-15 — I40, data round 1: subject records, parameter register, gaps

Merged from `worktree-agent-ac134bff6defa2b38`; no model value and no Rust code changed. Subject and method records are a TOML sidecar (`reference/measurements/subjects/`, schema in its README): one record per study population, joined to the tables through their `source_id` column so that the CSVs the tests read are untouched. 337 records cover all 83 tables and 296 sources; about 280 open-access abstracts and methods sections were re-read to fill them. Codes: "not reported" (the source is silent), "not read" (the part that would say was not read), "not recorded" (read earlier, field not noted, not re-read), "not applicable". The register (`models/arm/register/`) covers all 298 numeric parameters of `models/arm/*spec.toml` and 13 sourced code constants, each with its candidate sources, derivation and sensitivity. Findings include: the calibrated AB and PB fibre moduli (383, 286 MPa) agree with knee MCL strips but are 28 and 146 times smith2019's elbow sections; the RCL's calibration factor is 0.051 against the LUCL's 0.88; cartilage has 0.7 MPa in the foundation and 6 MPa in the layers; every tendon uses 4.9 % strain at peak force against 1.2–3.7 % in cadaveric forearm tendons and 8.2 % in living triceps; specific tension 50.8 N/cm² against 15–148 registered; brachialis pennation 0° against 9.0 ± 2.0° in vivo; the cuff's sarcomere lengths come from one formalin study of donors aged 89. `gaps.toml` ranks 20 groups, first the ligament stiffness targets, then the joint clearances and the ligament reference stretches. `sources.py check` now fails on a table without subject records, a malformed record, a spec parameter missing from the register or differing from it. Found wrong and not yet corrected: spec notes on ikezu2020 (44 type-I bundles of 56 elbows from 31 donors) and ellis2006 (the 8 male knees are gardiner2003's); table cells for kamineni2015, lacourpaille2013, lujan2007, quapp1998, kahmann2023 (read depth), ward2006cuff, kamineni2004, traverso2026 and kimata2019; registry entries for fukai2022, holzbaur2007vol, pappas2002 and vidt2012. R8 line 175 corrected (smith2019's donor ages come from huang2023). The README's rule that model inputs be read in full is not met by several inputs (I41).
