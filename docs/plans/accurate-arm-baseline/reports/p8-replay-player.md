# P8: a replay player for recorded tissue runs in the desktop application

Round P8, 2026-11-17. Branch `worktree-agent-a8885a5750f61a60d`, from `feature/accurate-arm-baseline` at `25f5b505`. Follows P6 decision 7 (`reports/p6-stress-display.md` §5: "a recording player in the desktop workbench is the next step").

## Summary

- **Built:** a player in `kenoma_desktop` (`src/replay/`) for the runs the tissue arm records (`.kenrun`, `TISSUE_RECORDING_OUT`) with their optional stress files (`.kenstress`, `TISSUE_STRESS_OUT`). It opens from an in-app file dialog ("Open a recording…" above the lab list) or from the command line (`kenoma --replay <run> [--stress <file>]`), and renders headless to PNG with the same code (`--out`).
- **What it shows:** play/pause, speed (0.05× to 2×), loop, scrub, frame-by-frame and first/last; time, each recorded joint angle with its target and the tissue's joint moment; each muscle's activation and pull (table) and plots of angle, moment and pulls with a cursor at the frame shown; bones and deformed muscle surfaces in the orbit view; per-muscle visibility; muscle and bone opacity; a cut plane (three directions, position, side); the held weight at the grip; stress colouring with P6's defaults and a colour bar in kPa; the value under the pointer; a one-line credit for BodyParts3D that opens to the full notice.
- **No solver change.** Nothing here touches a run; the toggle rule does not apply (a viewer). One small public function was added to `biomech_labs` (the arm labs' bone surfaces, `arm_bone_surfaces`) and `Viewport` gained a way to draw a scene its caller built (`show_with`, `draw_scene`, `renderer_mut`, `release_texture`); the lab path through `Viewport::show` is unchanged.
- **Verified:** loaders on fixtures made in the tests (a one-muscle tetrahedron recording and its stress file), refusals of mismatched and damaged files, the committed 2 kg curl opening with the forearm bones turning by exactly the recorded change of elbow angle, a GPU render of that curl coloured by a known stress field reading the right value under the pointer, the player's panels holding their size over 40 frames while playing, a 120-frame smoke run of the real window, and screenshots (§3).
- **Not done / limits:** see §4. The main ones: a recording and a stress file are matched by muscles, vertex counts and frame times only (the files carry no run identity), the cut shows the inside of surfaces, not filled sections, and "raw" stress is not in the stress file, so only recovered values can be shown.

## 1. What was built

### 1.1 Files

| File | What it does |
|---|---|
| `crates/kenoma_desktop/src/replay/run.rs` | `ReplayRun`: reads a `.kenrun` with `biomech_arm::tissue_recording::Recording`, takes each muscle's triangles from the tissue definition (`models/arm/tissue.json`) after checking names and vertex counts, places the bones frame by frame, finds the grip, reads the stress file (`ReplayError` for every refusal) |
| `replay/stress.rs` | `StressTrack` (values per frame, muscle, channel, vertex; checked against the recording), percentile and extreme ranges (whole-run robust range cached per channel), `ColourScale` and `RangeMode` |
| `replay/playback.rs` | `Playback`: frame shown, play/pause, speed, loop, step, seek |
| `replay/geometry.rs` | `CutPlane` and `kept_triangles`; the pointer's ray and the nearest surface hit (Möller–Trumbore), with the value blended between the triangle's corners as the renderer blends their colours |
| `replay/player.rs` | `ReplayPlayer`: GPU meshes (uploaded once, then only what a frame changes), the interface (transport, readouts, inspector, plots, view, readout under the pointer, credits) |
| `replay/open.rs` | `OpenDialog`: an egui dialog listing one folder's sub-folders, `.kenrun` and `.kenstress` files, filling in the stress file of the same name |
| `src/workbench.rs`, `app.rs`, `cli.rs`, `main.rs`, `headless.rs` | the player in place of the lab when a run is open; `--replay`, `--stress`, `--frame`, `--colour`, `--cut`, `--hide-bones`, `--pointer`, and `--smoke-frames` with `--replay`; `capture_replay` / `replay_screenshot` |
| `src/viewport.rs` | `show_with` (the lab's `show` now calls it), `draw_scene`, `renderer_mut`, `release_texture` |
| `crates/biomech_labs/src/lib.rs` (+ `labs/mod.rs`, `labs/arm/{mod,bones}.rs`) | `arm_bone_surfaces(&Arm)`: the bone surfaces the arm labs draw, with the body carrying each |
| `crates/kenoma_desktop/tests/replay.rs` | the tests of §2 |

### 1.2 How a frame is placed

- **Muscles:** the recorded vertex positions (the recording's 16-bit encoding, about 8 µm a step for the curl) with the tissue definition's triangles. The recording names its muscles and their vertex counts; a definition whose muscle differs is refused (`NotThisModel`).
- **Bones:** the atlas arm with every joint held at its atlas angle except the recorded coordinates, as the tissue runs are made (`biomech_arm::tissue_elbow::HELD_JOINTS` for the elbow runs), so the player works for any set of recorded coordinates the arm has. Each bone is fixed in its body's frame and placed by the skeleton's kinematics at the recorded angles, as `curl_export.rs` does. The humerus, ulna and radius are the surfaces the run kept the muscles out of (`tissue.json`); the clavicle, scapula and the 27 bones of the hand are the drawings of the arm labs.
- **Held weight:** a 3 cm sphere at the landmark `grip`. Its mass is not in the recording (§4).
- **Frames:** only recorded frames are shown, never a blend of two. Playing moves on one frame each time the run's frame interval (50 ms in the curl) has passed, scaled by the speed (default 0.1×, so the 1.7 s curl takes 17 s).

### 1.3 Stress colouring (P6 defaults)

- Quantities in the file's order (`biomech_arm::tissue_stress::channels`): active fibre stress (the default), passive fibre stress, pressure, shear and normal stress along the fibres, the largest and smallest principal stresses, von Mises "(secondary)", the recovery error, contact pressure on bone and between muscles; then "Activation (as recorded)" and the plain muscle colour.
- Maps: viridis for one-signed quantities, Moreland's cool–warm centred on zero for signed ones (`biomech_labs::view::ColourMap`, shared with the labs and the book's viewer).
- Range: by default the 1st to the 99th percentile of the quantity over every muscle and every frame (nearest rank, as the web viewer takes it); also "this frame, 1st–99th percentile", "whole run, smallest to largest", and fixed (kPa). A signed range is made symmetric (at least ±1 Pa); a one-signed one runs from zero (or a negative low) to at least 1 Pa, as in the web viewer. Values beyond the range take the end colours.
- The colour bar (the viewport's legend) is titled with the quantity and numbered in kPa; the quantity's definition and unit and the file's recovery sentence are shown under the picker. Stress is shown in kPa, stored in Pa.
- Pointing at a surface reads the quantity there, blended between the triangle's corners exactly as its colour is; pointing at a bone names it.

### 1.4 Credits

A collapsed line at the foot of the player, "Shapes: BodyParts3D (CC BY 4.0) · credits", opens to: "Bone and muscle shapes: BodyParts3D (link to `https://dbarchive.biosciencedbc.jp/en/bodyparts3d/download.html`), © The Database Center for Life Science licensed under CC Attribution 4.0 International (link to `https://creativecommons.org/licenses/by/4.0/`). Modified: the muscle surfaces were made free of overlap and are deformed by the simulation; some bone surfaces were reduced to fewer triangles. Provided without warranty; no endorsement by the licensor is implied." The attribution sentence is the one the licence page asks for (`models/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md`). The "reduced" clause covers the humerus (2,000 triangles in the labs' copy) and the scapula (`crates/biomech_labs/assets/README.md`).

### 1.5 Design choices (judgement, open to the owner)

- **The file dialog is drawn by egui inside the window**, not the desktop's native dialog: no new dependency (a native dialog would add `rfd` and, on Linux, a GTK or xdg-portal stack), and it works the same in the headless path. A native dialog can be added later.
- **The cut is done on the processor**: triangles whose centre lies on the removed side are dropped (bones in their own frames). No shader change was needed. Edges are jagged at the scale of a triangle.
- **Transparency** uses the renderer's existing blended pass (items sorted by distance, triangles within one surface not sorted), so a see-through muscle can show sorting artefacts where it folds over itself.

## 2. Verification

| Claim | Evidence | Result |
|---|---|---|
| A recording and its stress file open; positions within the encoding step; triangles from the definition; values to 1/255 of each frame's range; the run's range; active fibre stress first | `tests/replay.rs` `a_small_recording_and_its_stress_file_open_with_bones_placed_from_the_joint_angle` (a tetrahedral muscle, 3 frames, made in the test) | pass |
| Bones follow the recorded angle: humerus fixed, ulna turned by the change of elbow angle (20° in the fixture) | same test | pass (within 1e-4 rad) |
| Refused, with a reason: stress frames at other times, fewer stress frames, another vertex count, another arm, a cut-short recording, a cut-short stress file, a stress header claiming 10⁶ frames (refused before any memory is reserved), a bare magic, a recording passed as stress | `files_that_do_not_belong_together_or_are_damaged_are_refused` | pass |
| The committed curl opens: 9 muscles, 35 frames; ulna turns by exactly the recorded change of elbow angle over the run | `the_committed_curl_opens_with_its_nine_muscles_and_the_forearm_following_the_elbow` | pass (within 1e-4 rad) |
| GPU render of the curl coloured by a known stress field ((m + 1) × 100 kPa on muscle m); the pointer at a muscle reads its value; the whole player renders cut open; colouring by stress without a stress file is refused | `a_replay_renders_coloured_by_stress_and_reads_the_value_under_the_pointer` | pass: "brachioradialis: 400.0 kPa" (muscle 3) |
| The player's panels keep their size over 40 frames; playing at 1× with 50 ms ticks runs through the 35 frames and stops at the end; the run closes | `the_players_panels_keep_their_size_and_play_runs_through_the_frames` | pass |
| Playback, ranges and scales, cut and picking geometry, the open dialog, the command line | unit tests in `replay/{playback,stress,geometry,open}.rs` and `cli.rs` | pass |
| The real window plays a run | `kenoma --replay models/arm/recordings/elbow-curl.kenrun --smoke-frames 120` (§3) | pass: 120 of 120 frames drawn with the view rendered |

## 3. Running it

**Environment.** Linux, X11 session (`DISPLAY=:0.0`, the owner's desktop), NVIDIA GeForce RTX 5090 Laptop GPU through Vulkan. The headless renders need a GPU adapter and no display; the smoke run opens a real window on the desktop for its frames and closes it.

**Headless screenshots** (P6's curl run and its stress file, `<scratchpad>/stress-run/elbow-curl.kenrun` + `.kenstress`, not committed), in `<scratchpad>/p8/`:

- `window-fibre-active.png` — the whole player at frame 20 (t = 1.000 s, elbow 104.6°), active fibre stress, whole-run 1st–99th percentile range 0–329 kPa.
- `view-fibre-active.png` — the view alone, the pointer on the long head of biceps: "biceps long: 75.4 kPa".
- `view-pressure-cut.png` — pressure (cool–warm, ±1068 kPa), cut square to the side at the middle of the muscles' box; the pointer reads "biceps long: −20.7 kPa" on the inside of the cut surface.
- `window-dark-cut.png` — dark theme, frame 30 (t = 1.5 s, 109.9°), passive fibre stress, cut front to back.

Opening the run and drawing one frame takes 0.9 s and 280 MB (debug build of the crate, dependencies optimised; the stress file decoded to `f32`, 15 MB for the curl).

**Window smoke run:** `kenoma --replay models/arm/recordings/elbow-curl.kenrun --smoke-frames 120` opened the real window, played the curl round and round, and closed: "120 frames drawn, 120 with the 3D viewport rendered; shown: elbow-curl.kenrun", exit 0. The labs' own smoke run (`--smoke-frames 120`) still passes after the change (every lab shown, exit 0). This proves the windowed path starts, plays and draws on this machine; it does not check the pictures (the headless screenshots above do that by eye) and it was run in the owner's X11 session, not an isolated display.

**Checks:** `cargo fmt`; `cargo clippy -p kenoma_desktop -p biomech_labs --all-targets` clean; `kenoma_desktop` 103 unit tests and every integration test file (`replay.rs` 5, `headless.rs` 6, `scene3d_gpu.rs` 10, `viewport_gpu.rs` 7, `arm_labs.rs` 3) pass; `biomech_labs` passes except the two known chapter-table tests; `./book/build.sh` (the WASM build) and `node tools/labcheck/labcheck.mjs` (74 laboratories, 0 failed) pass. Workspace (`cargo test --workspace --no-fail-fast`): 87 test binaries pass; the known seven tests fail and nothing else (elbow strength against Frey-Law, wrist strength, the atlas arm's 2 kg curl, shoulder fibre lengths, `a_muscle_held_at_both_ends_pulls…`, and the two chapter-table tests).

## 4. What does not work, or is not there

1. **A run and a stress file are matched only by muscles, vertex counts and frame times.** Neither file names the run it belongs to, so P6's stress file opens with the committed recording as well as with its own (the shapes differ by micrometres, P6 §3), and the player cannot tell. A run identity (for example a hash of the recording written into the stress header) would let it refuse a stray pair; that is a format change in `biomech_arm::tissue_stress` (owner decision 1).
2. **Load is not a recorded number.** The recording has the joint angles, targets and forces, the activations, pulls and surfaces; the mass held is only in the description sentence, which the player shows. The sphere marks where the grip is, not how heavy the load is. Recording it would be a version 2 of `.kenrun` (owner decision 2).
3. **Raw stress is not in the stress file**, only the recovered surface values (to 1/255 of each muscle's range in each frame), so the player cannot offer P6's lab's raw / recovered comparison. It says so under the picker.
4. **The cut shows surfaces, not sections.** The recording holds outer surfaces only; a filled section coloured by stress would need the bricks' stress (not recorded) or a section of the stress field computed in the player.
5. **No blending between frames**; at 0.05× each frame stays a full second. Intended (only what the run computed is shown), but playback is step-like.
6. **The combining marks in some quantity definitions** (λ̄, w̄′ in `Quantity::definition`) show as a box in egui's default font. Cosmetic; the text comes from `biomech::tissue::stress`.
7. **The file dialog is minimal**: one folder at a time, typed paths, no bookmarks; no native dialog (§1.5).
8. **Stress values shown under the pointer are the recovered surface values**; in thin tendon parts and at contact spikes P6 §2–3 warns they are not converged at 8 mm.

## 5. Sources

Registry ids: `bodyparts3d-2009` (the surfaces; attribution above). The colour maps and their sources are P6's (`moreland2009`, `vanderwalt-smith-2015`, not in the registry; P6 §4). Möller T., Trumbore B. (1997), "Fast, minimum storage ray-triangle intersection", *Journal of Graphics Tools* 2(1):21–28, doi:10.1080/10867651.1997.10487468 — the picking test (not in the registry; to be registered by its owner).

## 6. Owner decisions

1. **Give a stress file the identity of its run** (§4.1)? Proposed: the recording's SHA-256 in `StressHeader`, checked by the player; the P6 file would then need regenerating (or be accepted with a warning).
2. **Record the load** (mass and landmark) in the `.kenrun` header (format version 2)?
3. **Native file dialog** (`rfd`) in place of, or beside, the in-app dialog?
4. **Default speed** 0.1× and **default range** (whole-run 1st–99th percentile, as the web viewer). Keep?
5. **Commit P6's stress file** with the curl recording, so the player shows stress out of the box? (P6 decision 5; 3.99 MB.)
