# Accurate arm baseline

- **Plan status:** Active
- **Operation in force:** `start` given by the repository owner on 2026-11-13 ("continue with each slice … you are go to do all of it").
- **Branch:** `feature/accurate-arm-baseline`, private, from `origin/main` at `66e76ca`. Integration owner: repository owner. Target: `main`. Terminal disposition: merge when the plan is accepted.
- **Ledger:** [execution-ledger.md](execution-ledger.md) · **Issues:** [issues.md](issues.md) · **Reports:** [reports/](reports/)

## Objective

A physically accurate, research-backed simulation of the human arm in which motion comes only from muscle actuation, delivered in three forms that share one Rust implementation:

1. a native desktop application (egui) for serious work,
2. a principles-first book on GitHub Pages whose interactive 3D labs run the same code through WebAssembly,
3. a headless core that can later generate training data.

The minimum model is a complete 3D right arm: bones, muscles, tendons, ligaments and joint cartilage. Muscles redistribute their volume as they contract, tissues collide instead of passing through each other, and the arm can lift and move a weight.

Out of scope: real-time speed, the learned surrogate model, and anything beyond the right arm.

## Constraints and assumptions

- Accuracy first, teaching clarity second, speed last.
- Every parameter and reference value carries a citation. A value chosen by us is labelled as chosen.
- A chapter is finished only when its explanation, its lab (running the simulator's own code) and its accuracy test against a published measurement all exist.
- Each later stage keeps passing the earlier stages' tests.
- The existing `education/` tree, its receipts and old branches are left untouched. Nothing is deleted or archived without the owner's explicit yes.
- Workspace lints stay in force: no `unsafe`, no `unwrap`/`expect`, no unchecked indexing outside narrowly allowed numeric kernels.

## Binding decisions

| # | Decision | Owner |
|---|---|---|
| D1 | The simulator is the product, so its physics is implemented here in Rust. Established engines (OpenSim; FEBio if needed) are used only as differential test oracles. Linear algebra comes from established crates. | this plan |
| D2 | One physics crate, `crates/biomech`, with no I/O, windowing or browser dependency. Two thin front ends: `crates/biomech_wasm` (book labs) and `crates/kenoma_desktop` (egui, native). | this plan |
| D3 | Fidelity is introduced in five stages: (1) muscle straight onto bone with an ideal hinge; (2) tendon between muscle and bone; (3) several muscles with wrapping paths on a 3D skeleton; (4) real joints with bone-surface contact, ligaments and a cartilage layer; (5) deformable 3D tissue with contact, cartilage as a solid. | repository owner, 2026-11-13 |
| D4 | The skeleton uses minimal (joint) coordinates. A real joint is a six-coordinate joint held by contact and ligaments. | this plan |
| D5 | Model inputs live in `models/`; measurements used only to judge the model live in `reference/`. Both carry provenance and a source id resolved in the registry `reference/sources/`. | this plan |
| D6 | The new book is a fresh tree in `book/` built with mdBook; data, proofs and build notes are appendices. The old book stays published until the new one passes its gates. | repository owner, 2026-11-13 |
| D7 | Lean statements are about the laws the code implements, and each proved property is mirrored by a test on the Rust code. | repository owner, 2026-11-13 |

Composed-design review: **applicable**; see [reports/composed-design.md](reports/composed-design.md).

## Acceptance claims

| ID | Observable criterion | Evidence kind · environment · mode | Status |
|---|---|---|---|
| A1 | Fibre force, activation and tendon curves equal their published definitions, and muscle–tendon force matches OpenSim on the Arm26 model within 1% | contract (differential) · not-applicable · automated | satisfied — `crates/biomech/tests/muscle.rs`, `opensim_arm.rs` |
| A2 | Elbow flexor and extensor moment arms fall within the measured ranges reported by Murray et al. over 20–120° | integration · not-applicable · automated | partial — `crates/biomech_arm/tests/atlas_arm.rs`: both biceps heads, brachialis, extensor carpi radialis longus and the three triceps heads are inside the specimens' range with unadjusted atlas paths; brachioradialis and pronator teres are below it (issue I9) |
| A3 | Maximum isometric elbow torque versus angle falls within published strength data | integration · not-applicable · automated | satisfied — `crates/biomech_arm/tests/atlas_arm.rs`: with peak forces from the subject's own muscle volumes and the model scaled to the measured men's size, flexion and extension at five angles each are within two standard deviations of Frey-Law 2012's means (worst: flexion 1.90 SD low at 15°); one number, the flexors' fibre length at 10°, is calibrated against the flexion values (the criterion is met from 1.04 to 1.23; 1.13 is used); extension is 0.5 to 1.5 SD low throughout (issue I14) |
| A4 | Tendon strain at peak isometric force is within the published range | focused · not-applicable · automated | satisfied — `crates/biomech/tests/muscle.rs` |
| A5 | The 1D arm lifts and moves a held mass under muscle excitation alone, with energy accounted for | system · not-applicable · automated | satisfied — `crates/biomech_arm/tests/atlas_shoulder.rs`: all seven joints free, 45 muscle units, 1 kg in the hand, the arm moves from hanging to a target pose in 1.5 s and holds. With rigid tendons every joint ends within 0.01° of the target and none strays more than 0.33° on the way; with stretching tendons every joint ends within 0.16° and none strays more than 1.06°. In both runs the muscles are never short of the torque asked and the energy account closes to within 1e-5 J in 11 J (with stretching tendons 0.68 J of the 11.70 J is stored in the tendons). The same tests hold every number the chapter quotes. `atlas_lift.rs`: the 2 kg curl with rigid and with stretching tendons. The curl, the laboratories and the tissue elbow still use the controller without its two corrections (issue I33) |
| A6 | Real elbow: joint stays congruent under load, ligament strains stay below published failure strain, and laxity is within published measurements | integration · not-applicable · automated | partial — `crates/biomech_arm/tests/real_elbow.rs`: congruent from 10° to 140° relaxed, under axial load and under muscle force (overlap at most 9.3 % of cartilage thickness; axis within Bottlang's measured wander); medial ligament strain below failure from 10° to 130° but not at the end of flexion under varus load (I18); intact valgus laxity within two standard deviations of Liu 2022 after calibrating the joint gap (I17); laxity with a ligament cut far too large for want of a capsule (I19); the forearm's joint surfaces are constructed mates (I16) |
| A7 | 3D muscles: volume change below 2%, fixed-end force within 5% of the 1D model, and no surface interpenetration in any recorded run | system · not-applicable · automated | not met — `crates/biomech_arm/tests/tissue_muscles.rs`: nine atlas muscles are deformable bodies on 8 mm cubes, the outer corners of cut cubes tied to whole cubes at most two face steps away (the aggregated unfitted finite element method, `badia2018-aggregated-unfitted`; `crates/biomech/src/tissue/extension.rs`). Volume change at most 0.32 % (met). Fixed-end force at full activation, body over line muscle: triceps long 0.86–0.91, triceps medial 0.88–0.96, brachialis 0.78–0.96, biceps long 0.90 at 12° but 1.09 at 90° and 2.22 at 110° (its fibres shorten less than the line muscle's as the elbow bends), triceps lateral 0.50–1.66; pronator teres 0.41–0.59 and extensor carpi radialis longus 0.29–0.69, which have no whole cube on 8 mm and so are not tied; brachioradialis 1.21 at 12°, its relaxed search stalls under bone contact at 100°. The lattice error is gone on test shapes: a spindle bound at its ends pulls 0.93–0.97 of its line on cubes from 7.5 to 2.5 mm with no trend (free outer nodes: 0.79 to 0.94), and the spindle's belly-law gap fell from 5.0 % to 1.5 % (`crates/biomech/tests/tissue_belly.rs`). What remains is each body's own difference from its line muscle. Contact points go up to 1.55 mm into bone (tolerance 1 mm); muscle surfaces overlap with contact between muscles switched off. The relaxed lateral head of triceps pulls 15.9 times its line muscle at 90° and 25.5 times at 110° |
| A8 | 3D arm lifts and moves a held mass through tissue forces alone; muscle thickness follows the trend of the in-vivo recording | system · not-applicable · automated | not met — `crates/biomech_arm/tests/tissue_lift.rs`: with every flexor at full activation the tissue-driven 2 kg curl on 8 mm cubes peaks at 89.9° and ends 23.9° short of 110° (1 kg: about 91.6°, 19.4° short; 2 kg on 6 mm cubes: 103.7°, 10.1° short, with 3.41 mm penetration into bone); at the end the tissue delivers 8.1 N·m where the line muscles would deliver 52.3 N·m. The flexor bodies now pull about as hard as their line muscles (biceps long 319 N against 317 N, brachialis 311 N against 408 N); what stops the elbow is leverage (biceps long moment arm 30–37 mm against 44–48 mm, brachialis far less than its line muscle) and the relaxed lateral head of triceps, which resists with 295 N where its line muscle has 16 N. The work account closes (residual at most 0.04 J). Thickness runs to the end: relaxed from 7° to 86° the biceps belly shortens 22.7 % where `pappas2002` measures 7.3 % and 26.3 % at two places; brachialis thickens 8.0 % at an activation of 0.2 (`rudroff2008`: 12 %) and 17.5 % at 1.0. The 1 kg run ends on a recording header whose `origin` does not survive a JSON round trip by one unit in the last place (I34) |
| A9 | Every lab in the built book loads its WebAssembly and runs without errors in a real browser | user-workflow · representative (Chromium) · automated | partial — all 73 labs built so far (74 placements in the book's pages) pass `tools/labcheck/labcheck.mjs`; the labs of the tissue arm's chapters are still to come |
| A10 | The desktop app starts natively, renders the arm and steps the simulation | user-workflow · required-real (this workstation) · either | satisfied — `crates/kenoma_desktop`: the atlas arm with its bones and muscle paths is drawn and stepped in the labs `whole-arm`, `elbow-strength` and `weight-curl` (headless screenshot tests in `tests/arm_labs.rs`; smoke run of 110 frames over all 55 labs on this workstation's GPU exits 0) |
| A11 | Every parameter and reference value resolves to an entry in the registry `reference/sources/` | contract · not-applicable · automated | satisfied so far — `python3 tools/book/sources.py check` (439 sources; chapters, labs, data tables and the arm specification) |
| A12 | Registered Lean statements compile with no custom axioms | release-artifact · representative · automated | satisfied — `proofs/check.sh`: 59 theorems, no `sorry`, no added axiom, each mirrored by a test in `crates/biomech/tests/proved_properties.rs` |
| A13 | The new book is live on GitHub Pages | release-artifact · required-real (GitHub) · either | pending |

**Plan acceptance status:** partial.

## Current phase

M5 — stage 5: deformable tissue on the atlas arm. M0–M2 are complete; M3 and M4 are built with open issues (I9, I21–I24, I26, I33; I16–I19); M6's mechanism (proportional scaling) exists. The tissue arm is merged after four rounds with A7 and A8 not met. The fourth round removed the lattice error in force; what remains is leverage, the relaxed lateral head of triceps and contact (see the ledger entries of 2026-11-14).

## Next slice

M5, fifth round on the tissue arm: leverage, built on R7. Bind each body to bone only over its tendon's measured footprint (`reference/measurements/i_elbow_attachment_footprints.csv`), with a stiffer tendon inside the body and frictionless sliding elsewhere; contact between muscles that stays smooth in motion (biceps on brachialis); the relaxed lateral head of triceps against `i_elbow_body_targets.csv` (0–20 N); contact on the surface points of tied cubes, which stalls brachioradialis (I35); judge leverage by dL/dθ and by the line of the summed attachment force; move the tissue elbow to the corrected controller (I33); I32; the recording header's round trip (I34). After the tissue arm settles: the chapters on attachment, a muscle in three dimensions and the whole arm in three dimensions, then "What the model leaves out"; the four remaining items of I22; the two remaining conditions of I30. Publication (M7) waits for those pages and for the owner's decisions on I9, I15, I16 and I21.

## Milestones

| ID | Goal | Write set | Gate | State |
|---|---|---|---|---|
| M0 | Foundations: crates scaffold, data layout with sources, OpenSim oracle tooling, research acquisition | `crates/biomech*`, `reference/`, `models/`, `tools/oracles/`, `docs/plans/accurate-arm-baseline/` | workspace builds and tests; A11 check exists | Done |
| M1 | Stage 1: activation and fibre force (length, speed) on an ideal hinge; book parts 1–3 opening chapters; lab shell (WASM + viewer) | `crates/biomech`, `crates/biomech_wasm`, `book/` | A1 (fibre part), first labs pass A9 | Done |
| M2 | Stage 2: tendon and fibre–tendon equilibrium | same | A1, A4 | Done |
| M3 | Stage 3: 3D skeleton dynamics, wrapping paths, all arm muscles in 1D, task control; desktop app first version | plus `crates/kenoma_desktop`, `crates/biomech_arm`, `crates/arm_builder`, `models/arm/` | A2, A3, A5, A10 (first) | Built and merged; A2 partial (I9); open issues I21–I26, I28 |
| M4 | Stage 4: real joints — bone-surface contact, cartilage layer, ligaments | same | A6 | Built and merged; A6 partial (issues I16–I19); chapters written |
| M5 | Stage 5: deformable muscles, tendons, ligaments and cartilage with fibres, volume preservation, contact and two-way coupling; full 3D arm | same | A7, A8 | Active: machinery and the tissue arm merged after four rounds; A7 and A8 not met. The lattice error in force is removed (outer nodes tied); what remains is leverage (how the pull reaches bone), the over-stiff relaxed lateral head of triceps, and contact (between muscles, and on tied cubes) |
| M6 | Scaling the model with height and mass | same | scaled models stay within A2–A3 ranges | Built: proportional scaling (`ArmDefinition::scaled`), held by `crates/biomech_arm/tests/scaling.rs`, with the chapter "Fitting the arm to a person" and its laboratory, which set the scaled model beside ten measured people. Strength comparisons (A3) are made after scaling to the measured group. The gate inherits A2's partial state, and the chapter shows that no one stature puts both brachioradialis and biceps inside the measured range of moment arms |
| M7 | Book complete, Lean statements, Pages deployment | `book/`, `proofs/`, `.github/workflows/` | A9, A12, A13 | Active: 54 of 58 pages written (stubs: attachment, a muscle in three dimensions, the whole arm in three dimensions, what the model leaves out); A12 satisfied; the build workflow is written and publishes only when started by hand on `main`; publication waits for the remaining pages and the owner's decisions on I9, I15, I16 and I21 |

Each milestone also delivers its book chapters and labs.

## Concurrent work

Research and data acquisition run as delegated, read-mostly tasks. Each owns one staging directory and one report; nothing else is written by a delegate. The plan owner reviews and promotes staged data serially.

| Task | Primary write set | Report |
|---|---|---|
| R1 muscle, tendon and strength reference data | `reference/_staging/muscle-tendon/` | `reports/r1-muscle-tendon-data.md` |
| R2 OpenSim oracle tooling and upper-limb model sources | `.tools/` (ignored), `tools/oracles/`, `reference/_staging/opensim/` | `reports/r2-opensim-oracle.md` |
| R3 joint, ligament and cartilage data and geometry sources | `reference/_staging/joints/` | `reports/r3-joint-ligament-cartilage.md` |
| R4 full right-upper-limb atlas geometry | `models/_staging/atlas/` | `reports/r4-atlas-geometry.md` |
| R5 inputs for the arm model: subject, joint ranges and axes, fibre operating lengths | `reference/measurements/h_*.csv`, `reference/sources/arm-model.toml` | `reports/r5-arm-model-inputs.md` |
| R6 how the shoulder blade and collar bone move with the arm (for I21) | `reference/measurements/h_shoulder_rhythm_*.csv`, `reference/sources/shoulder-girdle.toml` | `reports/r6-shoulder-girdle.md` |

## Blockers

None.

## Re-plan triggers

- A required measurement or licensed geometry cannot be obtained.
- OpenSim cannot be provisioned as an oracle.
- A stage cannot meet its acceptance claim with the chosen method.
- The owner changes scope or order.
