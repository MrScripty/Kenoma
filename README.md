# Kenoma

Kenoma is a simulation of the human arm in which nothing is posed by hand. Muscles are switched on, they pull on tendons, the tendons pull on bones, and the bones turn at joints. If the arm lifts a weight, the simulated muscles produced enough force to lift it.

It comes in three forms that run the same Rust code:

- **A book** that builds the simulator from first principles, starting with what a vector is. Each chapter ends in a live laboratory that runs in the browser.
- **A desktop application** that shows the same laboratories in a native window, and a dissection view in which the arm can be taken apart: 541 structures, from the skin to the bones, to remove, fade, pull out, peel, spread and cut open, with its joints moved as the model moves them, and each with what the model knows of it and the studies that is from.
- **A library** (`crates/biomech`) that reads no files and opens no windows, for use in other programs.

Every parameter comes from a published source or from the anatomy atlas the model is built on, and every result that can be compared with a measurement is compared with it, in a test.

**Read the book online: [mrscripty.github.io/Kenoma](https://mrscripty.github.io/Kenoma/).**

![The desktop application showing the whole-arm laboratory: the bones of the right arm, 45 muscle paths with the long head of biceps picked out, its wrapping surfaces labelled, and its moment arm at the elbow plotted against measurements](docs/images/kenoma-desktop-whole-arm.png)

## What works today

The model is built in stages. Each stage is a working arm, and each is checked before the next is added.

| Stage | What it adds | State |
|---|---|---|
| 1 | A muscle fibre's force from its length, its speed and how far it is switched on, acting on a hinge | Working. Curves equal their published definitions |
| 2 | A tendon in series with the fibre | Working. Forces match OpenSim on a published arm model within 1 % |
| 3 | A skeleton in three dimensions with 45 muscle units of the shoulder, elbow, forearm, wrist and hand, each measured from the atlas; muscles share a load and follow a target motion | Working. The arm lifts and moves 1 kg with all seven joints free. Elbow strength and most elbow moment arms fall inside measured ranges. The shoulder is the weakest part: the shoulder blade does not move yet |
| 4 | An elbow made of bone surfaces in contact, held by ligaments and separated by cartilage, in place of an ideal hinge | Working, with stated limits: the atlas has no ligaments or cartilage, so both are constructed from published descriptions |
| 5 | Muscles as deformable solids that bulge and keep their volume, attached to the moving skeleton | In progress. The machinery works on test shapes and ten muscles of the atlas arm are deformable bodies (the elbow's nine and the first of the forearm), fastened to bone over their measured attachments. Driven by them alone, the elbow lifts 1 kg and 2 kg to its target and holds them there. They stay within 0.4 mm of the bone surfaces and within 0.7 mm of one another, but two small forearm muscles turn the elbow the wrong way, the relaxed triceps resists more than measured, and their forces differ from the one-dimensional muscles' by more than the 5 % aimed for |

The full list of claims, the evidence for each, and every known shortcoming is kept in [the plan](docs/plans/accurate-arm-baseline/plan.md) and [the issue list](docs/plans/accurate-arm-baseline/issues.md). The arm model's own report, with each comparison against measurement, is [models/arm/build-report.md](models/arm/build-report.md).

## Read the book

The book is published at [mrscripty.github.io/Kenoma](https://mrscripty.github.io/Kenoma/), with every laboratory running in the browser. To build it yourself and open it through any web server:

```sh
./book/build.sh
python3 -m http.server 8000 --directory target/book
```

Then open [localhost:8000](http://localhost:8000/). The book has 53 chapters in eight parts: a mathematics toolkit, rigid mechanics, the skeleton, muscle and tendon in one dimension, real joints, deformable tissue, solving, and the whole arm. It assumes school algebra and nothing else.

## Run the desktop application

```sh
cargo run --release -p kenoma_desktop
```

It needs a graphics adapter that wgpu supports (Vulkan, Metal or DirectX 12). `cargo run -p kenoma_desktop -- --list-labs` lists the laboratories.

### Optional: the tissue solver on an NVIDIA GPU

The tissue solver can run on an NVIDIA GPU, in double precision like the CPU: the sparse factorisations through NVIDIA's cuDSS, and the bricks, their Prony laws, the assembly of the stiffness and its reduction to the unknowns through the back end's own kernels (`crates/biomech_cuda`; reports `docs/plans/accurate-arm-baseline/reports/gpu1-cuda-solver.md`, `gpu2-cuda-assembly.md` and `gpu3-device-resident.md`). The assembled stiffness stays on the GPU between its assembly and its factorisations. It is off by default and nothing else needs it: without it the workspace, the book and CI build and behave exactly as before. To use it:

```sh
tools/cuda/install.sh                     # CUDA 13.2 run-time libraries and cuDSS into .tools/cuda-13.2/ (about 0.8 GB, checksums pinned)
cargo run --release -p kenoma_desktop --features cuda          # the header's "Solver" choice offers the GPU
KENOMA_SOLVER=cuda cargo test --release --features biomech/cuda,biomech/parallel -p biomech_arm   # any run without a window
tools/cuda/test.sh                        # the workspace's tests with every system on the GPU
```

The build needs no CUDA toolkit: the driver and cuDSS are loaded when the program starts, from `KENOMA_CUDA_LIB` if set, else `.tools/cuda-13.2/lib`. If the GPU cannot be used, the program says why and solves on the CPU. Systems under 4,000 unknowns stay on the CPU (`KENOMA_CUDA_MIN_UNKNOWNS` changes this); `KENOMA_CUDA_ASSEMBLY=off` keeps the bricks and the assembly on the CPU and only the factorisations on the GPU; `KENOMA_CUDA_RESIDENT=off` copies the stiffness back to the host after each assembly (lane GPU2's path, for comparisons); `KENOMA_CUDA_PRECISION=mixed` factorises in single precision and refines each solve in double (measured slower on the curl; off by default); `KENOMA_CONDITION=n` prints a condition-number estimate of every `n`-th matrix the CPU factorises. The GPU's results agree with the CPU's to rounding, not bit for bit, so a run on it is compared with the CPU's reproducibility band rather than frame by frame.

## What you need installed

- Rust 1.92 with the WebAssembly target: `rustup target add wasm32-unknown-unknown`.
- mdBook 0.5.3 (the release mdbook-katex 0.10.0 is built against; 0.5.4 also works, with a version warning), mdbook-katex 0.10.0 and the wasm-bindgen command-line tool at the version of the `wasm-bindgen` crate in `Cargo.lock`. The build script looks for them in `.tools/cargo/bin` first:

  ```sh
  cargo install --root .tools/cargo --locked mdbook --version 0.5.3
  cargo install --root .tools/cargo --locked mdbook-katex --version 0.10.0
  cargo install --root .tools/cargo --locked wasm-bindgen-cli --version <version in Cargo.lock>
  ```

- Python 3.11 or later, standard library only.
- Node 22 and a Chromium binary, only to check the laboratories in a real browser.

## Check it

| Task | Command |
|---|---|
| The simulator's and the arm's tests (a few minutes) | `cargo test -p biomech -p biomech_arm --no-fail-fast` |
| Every laboratory's tests | `cargo test -p biomech_labs` |
| Every laboratory, loaded and exercised in headless Chromium | `node tools/labcheck/labcheck.mjs` |
| Every cited source is registered | `python3 tools/book/sources.py check` |
| The stored arm model equals a fresh build from the atlas | `cargo run -p arm_builder -- --check` |
| The stored tissue volume equals a fresh build | `cargo run -p arm_builder -- --volume --check` |
| The laboratories' bone surfaces equal a fresh reduction of the atlas | `python3 tools/meshes/decimate_bones.py --check` |
| The machine-checked proofs | `proofs/check.sh` |

## What is where

| Path | Contents |
|---|---|
| `crates/biomech` | The simulator: skeleton dynamics, muscle, tendon and ligament laws, muscle paths and wrapping, load sharing and task control, surface geometry, deformable tissue, time stepping |
| `crates/biomech_cuda` | The optional GPU back end of the tissue solver: factorisations, bricks, assembly and reduction (feature `cuda`, off by default) |
| `crates/biomech_arm` | The arm model's file format and the code that assembles an arm from it |
| `crates/arm_builder` | The tool that measures the arm model from the atlas and writes `models/arm/` |
| `crates/biomech_labs`, `crates/biomech_wasm` | The laboratories and their WebAssembly bindings |
| `crates/kenoma_desktop` | The desktop application |
| `book/` | The book's chapters, browser viewer and build script |
| `models/` | The anatomy atlas, body-segment proportions and the arm model |
| `reference/` | Published measurements, tables generated by OpenSim for comparison, and the registry of sources |
| `proofs/` | Lean proofs of properties the algorithms rely on |
| `tools/` | Scripts for the source registry, the laboratory checks, mesh preparation and the comparison tables |

OpenSim is used only to generate comparison tables for the tests. Nothing in the simulator depends on it.

Tests that compare the model with a measurement are never loosened to pass, so some of them fail until the model meets the measurement. Many of the simulator's tests run the solver, so they run locally (`cargo test --release --no-fail-fast`), not in continuous integration. Continuous integration builds the book, exercises every laboratory in a browser, checks the source registry, the builder's reproducibility and the lints, and builds the proofs.

Third-party data that the simulator does not read directly, and every MRI, CT or X-ray image, are kept out of the repository: the research scripts that use them fetch them into the git-ignored `local/research-data/` and check them against the sha256 manifests committed beside the scripts.

## Earlier work kept in the repository

- `education/` holds an earlier research book and its laboratories, which GitHub Pages showed until the book in `book/` replaced it. It is kept in the repository, unpublished, and its workflow still builds and checks it ([its README](education/README.md) has the preview instructions).

## Run the posing editor

A separate schematic poser lets you arrange several mannequins with hand and foot handles (inverse kinematics), bend-plane handles, head orientation, colours and undo and redo. It is an artistic rig with no anatomical or collision simulation, built from the crates `human_core`, `human_surface`, `human_rig`, `human_persistence` and `human_wasm`.

![Two coloured mannequins with scene controls in Kenoma's posing editor](docs/images/kenoma-two-character-scene.png)

It needs Rust with the WebAssembly target, Python 3.11 or later and the wasm-bindgen command-line tool at the version pinned in `Cargo.lock` (currently 0.2.129). From the repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
browser/simple-graph/build.sh
python3 -m http.server 8000 --directory browser
```

Open [localhost:8000/simple-graph/](http://localhost:8000/simple-graph/). Drag handles to pose, drag empty space to orbit, right-drag to pan and scroll to zoom. **Save** downloads a scene; **Open** restores it. Save before reloading. See the [editor and embedding guide](browser/simple-graph/README.md) and the components: [graph editing](crates/human_core/README.md), [connected surfaces](crates/human_surface/README.md), [pose deformation](crates/human_rig/README.md), [SQLite scenes](crates/human_persistence/README.md), [architecture](docs/adr/001-simple-graph-boundary.md).

## Licences and attribution

The software is licensed under Apache-2.0. The anatomy surfaces in `models/atlas/` are release 4.0 of the atlas credited as "BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International"; the full terms are in [models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md](models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md). Published measurements and model definitions in `reference/` are listed with their sources and licences in the book's data appendix, the licence notices of the Rust libraries compiled into the laboratories are served beside them (`labs/pkg/THIRD-PARTY-NOTICES.txt`), and the organisations and researchers whose work the book uses are thanked in its appendix "Credits and acknowledgements". Material under `education/` keeps its own [component licences](education/data/elbow-v1/LICENSES_AND_ATTRIBUTION.txt).
