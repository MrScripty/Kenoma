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
| D8 | One best-informed composite arm, not a model of one person or cohort. Gather as much supporting data as possible for every part of the simulation, cite each value to its original source, and derive each parameter from all of the evidence with the reason stated. The model may be accurate yet miss some nuance. Adapting the model to age, sex, height, weight and fat versus lean mass is a later goal and is not built now, but every measurement records the subject data it will need: number, age, sex, height, mass, living or cadaveric, condition, and method, with "not reported" where the source is silent. A result outside one study's spread is read against that study's subjects and method. | repository owner, 2026-11-15 |

Composed-design review: **applicable**; see [reports/composed-design.md](reports/composed-design.md).

## Acceptance claims

| ID | Observable criterion | Evidence kind · environment · mode | Status |
|---|---|---|---|
| A1 | Fibre force, activation and tendon curves equal their published definitions, and muscle–tendon force matches OpenSim on the Arm26 model within 1% | contract (differential) · not-applicable · automated | satisfied — `crates/biomech/tests/muscle.rs`, `opensim_arm.rs` |
| A2 | Elbow flexor and extensor moment arms fall within the measured ranges reported by Murray et al. over 20–120° | integration · not-applicable · automated | partial — `crates/biomech_arm/tests/atlas_arm.rs`: both biceps heads, brachialis, extensor carpi radialis longus and the three triceps heads are inside the specimens' range with unadjusted atlas paths; brachioradialis and pronator teres are below it (issue I9) |
| A3 | Maximum isometric elbow torque versus angle falls within published strength data | integration · not-applicable · automated | satisfied — `crates/biomech_arm/tests/atlas_arm.rs`: with peak forces from the subject's own muscle volumes and the model scaled to the measured men's size, flexion and extension at five angles each are within two standard deviations of Frey-Law 2012's means (worst: flexion 1.90 SD low at 15°); one number, the flexors' fibre length at 10°, is calibrated against the flexion values (the criterion is met from 1.04 to 1.23; 1.13 is used); extension is 0.5 to 1.5 SD low throughout (issue I14) |
| A4 | Tendon strain at peak isometric force is within the published range | focused · not-applicable · automated | satisfied — `crates/biomech/tests/muscle.rs` |
| A5 | The 1D arm lifts and moves a held mass under muscle excitation alone, with energy accounted for | system · not-applicable · automated | satisfied — `crates/biomech_arm/tests/atlas_shoulder.rs`: all seven joints free, 45 muscle units, 1 kg in the hand, the arm moves from hanging to a target pose in 1.5 s and holds. With rigid tendons every joint ends within 0.01° of the target and none strays more than 0.33° on the way; with stretching tendons every joint ends within 0.16° and none strays more than 1.06°. In both runs the muscles are never short of the torque asked and the energy account closes to within 1e-5 J in 11 J (with stretching tendons 0.68 J of the 11.70 J is stored in the tendons). The same tests hold every number the chapter quotes. `atlas_lift.rs`: the 2 kg curl with rigid and with stretching tendons. Every run, the tissue elbow included, uses the corrected controller |
| A6 | Real elbow: joint stays congruent under load, ligament strains stay below published failure strain, and laxity is within published measurements | integration · not-applicable · automated | partial — `crates/biomech_arm/tests/real_elbow.rs`: congruent from 10° to 140° relaxed, under axial load and under muscle force (overlap at most 9.3 % of cartilage thickness; axis within Bottlang's measured wander); medial ligament strain below failure from 10° to 130° but not at the end of flexion under varus load (I18); intact valgus laxity within two standard deviations of Liu 2022 after calibrating the joint gap (I17); laxity with a ligament cut far too large for want of a capsule (I19); the forearm's joint surfaces are constructed mates (I16) |
| A7 | 3D muscles: volume change below 2%, fixed-end force within 5% of the 1D model, and no surface interpenetration in any recorded run | system · not-applicable · automated | not met — `crates/biomech_arm/tests/tissue_muscles.rs`: nine atlas muscles are deformable bodies on 8 mm cubes, the outer corners of cut cubes tied to whole cubes (`badia2018-aggregated-unfitted`), each cube's fibres changing length by its own fibre path, and brachialis and the three heads of triceps bound to the ulna only over their measured footprints (brachialis from 11 mm below the constructed coronoid tip for 32.2 mm, `kamineni2015-brachialis`; triceps leaving the first 7.4 mm of the olecranon free, `wegmann2022`; see `models/arm/tissue-report.md` for what is measured, chosen and constructed). Volume change at most 0.33 % (met). Fixed-end force at full activation, body over line muscle at 12°/90°/110°: biceps long 0.91/1.21/3.06, brachialis 0.85/0.73/0.69, triceps long 0.85–0.89, triceps lateral 0.59/0.97/0.98, triceps medial 0.87–0.89, pronator teres 0.50–0.60, extensor carpi radialis longus 0.33–0.75 (the claim is within 5 %); brachioradialis 1.22/0.88/0.80, its body's moment about the elbow +2.54/+10.06/+10.14 N·m against its line muscle's +1.98/+11.44/+12.55 since its origin is bound only from 45.2 mm above the lateral epicondyle (above the origin of extensor carpi radialis longus, `bernholt2020`; I36 fixed); the bodies of extensor carpi radialis longus and pronator teres turn the elbow toward extension when fully active at 90° (−0.51 and −0.68 N·m against +3.60 and +1.07; I38). Leverage against `i_elbow_body_targets.csv`: brachialis fully active 18.3–20.1 mm by the line of its pull but 14.3–14.7 mm by length change over 70–110° (target peak 20–32 mm, the two measures to agree within 4 mm); biceps long 36.9 and 36.3 mm (target 39–55; its belly lies 82–99 mm from the axis, so its leverage is set where its tendon crosses the elbow, not by what holds the belly forward); the three heads of triceps within 17–29 mm except medial by length change (13.2 mm). Relaxed, the lateral head of triceps pulls 55.5 N at 90° and 78 N at 110° (target 0–20 N; line muscle 22 and 27.5 N), and the net relaxed elbow moment is −0.68 and −1.50 N·m (target ±0.9), most of the excess from the lateral head of triceps. Contact with bone is an augmented Lagrangian (`simo-laursen-1992`): pressures are updated until no point is deeper than a twentieth of a cube, a constructed allowance; contact points go at most 0.40 mm into bone (met). Contact between muscles (`MeshContact`, on by default since the eighth round) holds each surface point against a plane through its closest point on the neighbour's deformed triangles, reads inside and outside by winding number, and updates pressures as for bone. Its penalty is LS-DYNA's default, a tenth of the muscle's bulk modulus over the cube size (`lsdyna-theory-r14`; augmented Lagrangian as in `nike3d-manual-1995`). With it, muscle surfaces overlap at most 0.38 mm in the 8 mm curls (met there; 17.9 mm before). Single-body forces and leverage are unchanged by it. The cause of I38 is located but not fixed: each body's pull runs 6–10 mm behind the elbow axis, the body bending from its broad bound origin instead of acting as a cord; activation, fibre direction, the hinge reaction, cube size, bone contact and origin binding are ruled out |
| A8 | 3D arm lifts and moves a held mass through tissue forces alone; muscle thickness follows the trend of the in-vivo recording | system · not-applicable · automated | not met — `crates/biomech_arm/tests/tissue_lift.rs`: the motion is reached in every run: 2 kg and 1 kg on 8 mm cubes and 2 kg on 6 mm cubes reach 110° and hold it, the largest stray after the start 0.60° and 0.79° with contact between muscles on (2 kg and 1 kg on 8 mm). The 2 kg run on 6 mm cubes reached 110° without contact between muscles; with it, a step takes up to four minutes and the run (about 23 hours) was not completed. Penetration into bone is at most 0.40 mm (met); muscle surfaces overlap at most 0.38 mm (met on 8 mm). A curl step costs 17–21 s against 2 s without contact. What fails is the thickness trend. The work account: skeleton energy unaccounted 0.0000 J; fibre residual −0.171 J of 13.25 J (2 kg) and +0.185 J of 9.17 J (1 kg), larger than the 0.026 J without contact between muscles and not yet explained. Thickness: relaxed from 7° to 86° the biceps belly shortens about 23 % at both places where `pappas2002` measures 7.3 % and 26.3 %; brachialis thickens 6.0 % at an activation of 0.2 (`rudroff2008`: 12 %) and 12.9 % at full activation without contact between muscles; with it, brachialis gets 6.1 % and 5.6 % thinner front to back at activations 0.2 and 1.0 while its largest cross-section grows 7.1 % and 10.8 % (probably pressed by biceps; not tested). The biceps shortens uniformly because its body's fibres are parallel and nearly equal in length (166–173 mm), which `blemker2005` shows gives uniform strain; the measured pattern needs the aponeurosis architecture |
| A9 | Every lab in the built book loads its WebAssembly and runs without errors in a real browser | user-workflow · representative (Chromium) · automated | partial — all 73 labs built so far (74 placements in the book's pages) pass `tools/labcheck/labcheck.mjs`; the labs of the tissue arm's chapters are still to come |
| A10 | The desktop app starts natively, renders the arm and steps the simulation | user-workflow · required-real (this workstation) · either | satisfied — `crates/kenoma_desktop`: the atlas arm with its bones and muscle paths is drawn and stepped in the labs `whole-arm`, `elbow-strength` and `weight-curl` (headless screenshot tests in `tests/arm_labs.rs`; smoke run of 110 frames over all 55 labs on this workstation's GPU exits 0) |
| A11 | Every parameter and reference value resolves to an entry in the registry `reference/sources/` | contract · not-applicable · automated | satisfied so far — `python3 tools/book/sources.py check` (694 sources; chapters, labs, data tables and the arm specification) |
| A12 | Registered Lean statements compile with no custom axioms | release-artifact · representative · automated | satisfied — `proofs/check.sh`: 59 theorems, no `sorry`, no added axiom, each mirrored by a test in `crates/biomech/tests/proved_properties.rs` |
| A13 | The new book is live on GitHub Pages | release-artifact · required-real (GitHub) · either | pending |

**Plan acceptance status:** partial.

## Current phase

M5 — stage 5: deformable tissue on the atlas arm. M0–M2 are complete; M3 and M4 are built with open issues (I9, I21–I24, I26; I16–I19); M6's mechanism (proportional scaling) exists. The tissue arm is merged after eight rounds: the lattice error in force is removed, brachialis, triceps and brachioradialis are bound over their measured footprints, contact with bone stays within 0.4 mm, and the tissue-driven curl reaches and holds its target in every completed run, now with contact between muscles (overlap at most 0.38 mm). A7 and A8 are not met: the bodies' forces differ from the line muscles', extensor carpi radialis longus and pronator teres turn the elbow the wrong way, the relaxed lateral head of triceps is too strong, leverage is short for brachialis and biceps, and the thickness trend is not followed (see the ledger entries of 2026-11-14 and 2026-11-15).

## Next slice

M5: ligaments and cartilage as physical structures (I39, the owner's requirement), fifth round: the cartilage layers at 500 and 1000 N (kahmann2023) and roth2021's contact patch and torque with the layers, liu2022mcl at 90° (1.35° on the foundation, 1.62° with the layers, against 2.52±0.80; the posterior bundle's knee-derived matrix keeps the slack bands in shape and no elbow source decides its value), solitro2021 with the anterior bundle cut (0.19 against 1.26 N·m/°), the lateral cut states (no rest pose; bauer2026 dislocates), and the radial head's share of an axial load, which is set by the owner's choice of clearances under I16 (0–34 % as built, 36–50 % with one clearance at both pairs, 55–57 % measured); then the tissue arm on the real elbow. Three rounds have built seven deformable bodies (the anterior and posterior bundles, radial collateral, lateral ulnar collateral, annular ring, and an anterior and a posterior capsule sheet as tension-only fabric) and four cartilage layers (`ElbowOptions::cartilage`, Kahmann's 6 MPa, two bricks through Miyamura's thickness, contact between deformable layers). The radius can be freed on the ulna. Round 4 made a balance about 3.5 times faster with identical results. The bodies meet within one SD: roth2021 released (2.13 N·m), solitro2021 intact (1.48), huffman2023 (8.4 %), liu2022mcl at 30° and 60° (with the layers also at 120°), and nielsen1999 (cutting the capsule changes laxity by at most 0.06°) (`models/arm/ligament-solid-report.md`). Still open on the muscle bodies: I38 (thin bodies bending from their bound origin), the relaxed lateral head of triceps, the thickness trend (biceps architecture; brachialis under contact), the fibre account with contact, and the cost of contact (8–10 times slower; the 6 mm curl). After the tissue arm settles: the chapters on attachment, a muscle in three dimensions and the whole arm in three dimensions, then "What the model leaves out"; the four remaining items of I22; I32 (a) and the duplicated fibre account. Owner's decisions of 2026-11-16 (I15 already carried out: OpenStax citations kept only in the local `reference/sources/extra-citations`), to follow the modelling rounds M-A (muscles, tendons, segments) and M-B (elbow) that apply the register's proposals: seat the forearm bones on the humerus with measured cartilage and take the joint surfaces from the atlas bones (I16); the shoulder rhythm, with clavicle and scapula as moving bodies (I21); fat in the model after report R9 (I42). Publication (M7) waits for those pages.

## Milestones

| ID | Goal | Write set | Gate | State |
|---|---|---|---|---|
| M0 | Foundations: crates scaffold, data layout with sources, OpenSim oracle tooling, research acquisition | `crates/biomech*`, `reference/`, `models/`, `tools/oracles/`, `docs/plans/accurate-arm-baseline/` | workspace builds and tests; A11 check exists | Done |
| M1 | Stage 1: activation and fibre force (length, speed) on an ideal hinge; book parts 1–3 opening chapters; lab shell (WASM + viewer) | `crates/biomech`, `crates/biomech_wasm`, `book/` | A1 (fibre part), first labs pass A9 | Done |
| M2 | Stage 2: tendon and fibre–tendon equilibrium | same | A1, A4 | Done |
| M3 | Stage 3: 3D skeleton dynamics, wrapping paths, all arm muscles in 1D, task control; desktop app first version | plus `crates/kenoma_desktop`, `crates/biomech_arm`, `crates/arm_builder`, `models/arm/` | A2, A3, A5, A10 (first) | Built and merged; A2 partial (I9); open issues I21–I26, I28 |
| M4 | Stage 4: real joints — bone-surface contact, cartilage layer, ligaments | same | A6 | Built and merged; A6 partial (issues I16–I19); chapters written |
| M5 | Stage 5: deformable muscles, tendons, ligaments and cartilage with fibres, volume preservation, contact and two-way coupling; full 3D arm | same | A7, A8 | Active: the tissue arm merged after eight rounds; penetration into bone met; contact between muscles met on 8 mm (0.38 mm); the curl reaches and holds its target in every completed run; A7 and A8 not met (force agreement, extensor carpi radialis longus and pronator teres turning the elbow the wrong way, the relaxed lateral head of triceps, leverage, thickness trend)
| M6 | Scaling the model with height and mass | same | scaled models stay within A2–A3 ranges | Built: proportional scaling (`ArmDefinition::scaled`), held by `crates/biomech_arm/tests/scaling.rs`, with the chapter "Fitting the arm to a person" and its laboratory, which set the scaled model beside ten measured people. Strength comparisons (A3) are made after scaling to the measured group. The gate inherits A2's partial state, and the chapter shows that no one stature puts both brachioradialis and biceps inside the measured range of moment arms |
| M7 | Book complete, Lean statements, Pages deployment | `book/`, `proofs/`, `.github/workflows/` | A9, A12, A13 | Active: 54 of 58 pages written (stubs: attachment, a muscle in three dimensions, the whole arm in three dimensions, what the model leaves out); A12 satisfied; the build workflow is written and publishes only when started by hand on `main`; publication waits for the remaining pages and for the work the owner's decisions of 2026-11-16 call for (I16 seating, I21 shoulder rhythm) |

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
