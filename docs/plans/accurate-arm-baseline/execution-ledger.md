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
