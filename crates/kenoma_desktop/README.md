# kenoma_desktop

The native desktop application for Kenoma. It builds one binary, `kenoma`, that draws the teaching laboratories from `biomech_labs` in a window, renders their 3D scenes with wgpu, and lets the arm be taken apart structure by structure.

## Purpose

The plan (`docs/plans/accurate-arm-baseline/plan.md`, decision D2) calls for two thin front ends over one physics implementation. This is the native one. Its 3D viewport is written to be reused by the later full-arm workspace, where dozens of deforming meshes are updated every frame.

## Responsibility

This crate owns:

- the application window and its layout;
- the 3D viewport: camera, GPU rendering, label overlay;
- the conversion from a lab's scene description to drawables;
- the player for recorded tissue runs (it reads the files with `biomech_arm`'s readers and owns no format);
- the dissection view: which structures it shows, how they can be taken apart, how the soft parts are carried when the joints move, and the order they peel off in (the shapes and numbers are the model's and the atlas's);
- running a lab in real time (play, step, reset) and showing its errors;
- headless rendering to PNG and the window smoke run.

It does not own any physics, any lab content, or the meaning of a lab's description. Those live in `crates/biomech` and `crates/biomech_labs`. The browser viewer (`book/src/labs/lab.js`) is the reference for how a lab should look; where this crate copies a number from it (palette, arrow proportions, camera field of view, lighting) the code says so.

## Layout of the code

| Module | What it does | Depends on |
| --- | --- | --- |
| `scene3d` | Renders solids, lines and persistent meshes into an offscreen texture; orbit camera; label placement maths | wgpu, glam, bytemuck |
| `theme` | Colours by role for light and dark | `biomech_labs::view::Role` |
| `lab_scene` | Turns `view::Item` values into `scene3d` drawables, placements of named surfaces, and labels | `scene3d`, `theme` |
| `session` | One open lab, its named surfaces and its run state | `biomech_labs` |
| `viewport` | The viewport as an egui widget: input, texture, labels; holds a lab's named surfaces on the GPU | `scene3d`, `lab_scene`, egui |
| `plots` | One `egui_plot` plot per `PlotSpec` | egui_plot |
| `replay` | The player for recorded tissue runs (`.kenrun`, with `.kenstress`): loading and checking the files (a stress file's run identity, the recorded load), bones placed from the recorded joint angles, playback, stress colour scales, the cut plane with filled cut faces, picking, the in-app and the desktop's own open dialogs, and its interface | `biomech_arm` readers, `biomech` kinematics, `biomech_labs::arm_bone_surfaces`, `viewport`, egui, earcut, rfd |
| `dissect` | The dissection view: the catalogue of every surface the project has and what the model knows of each, the peel order worked out from the shapes, the arrangement with undo and redo, how each surface moves with the joints, and the interface | `biomech_arm`, `biomech` geometry, `viewport`, `replay`'s cut and picking, egui |
| `fonts` | egui's fonts, with DejaVu Sans (`assets/fonts/`) for the stress quantities' symbols (λ̄, w̄′) | egui |
| `workbench` | The whole interface; needs a GPU device but no window | the above |
| `app` | The eframe window hosting the workbench; the smoke run | eframe |
| `gpu`, `headless` | A device with no surface; screenshots made with it | wgpu, png |
| `cli` | Command-line parsing | — |

## Invariants

- `scene3d` does not refer to `biomech_labs`, egui or eframe. Anything lab-specific belongs in `lab_scene`; anything egui-specific in `viewport`.
- The window and the headless path draw through the same `Viewport` and `Workbench` code, so a screenshot shows what the window shows.
- The colour target is `Rgba8Unorm` holding sRGB-encoded values. egui displays such a texture unchanged and a PNG stores the same bytes.
- A lab error (`LabError`) is shown in the notice line and pauses playback. Nothing in the crate calls `unwrap` or `expect`, and there is no `unsafe`.
- A resizable egui panel takes the size of its contents. Panel contents here always claim the panel's full size; `tests/headless.rs` checks that no panel changes size over 40 frames.
- A lab's named surfaces (`Lab::assets`, for example the bones of the arm) are uploaded once, by `Viewport::set_assets`, when the lab is opened. A frame only says where each one is (`Item::Asset`), which becomes one draw call with a model transform; nothing is uploaded again while the lab runs. A frame that places a surface the lab did not list is an error (`ViewportError::UnknownAsset`), not a missing picture. Surfaces that change shape still arrive whole in each frame as `Item::Mesh` and are updated in place.

- The dissection view shows no number of its own: strengths, lengths and levers are read from `models/arm/arm.json` or computed by `biomech_arm`, citations come from `reference/sources`, and the peel order from the shapes alone (`dissect::peel`). The skin, the fat and the deep fascia are drawn from the labelled voxels of `models/arm/volume/arm-voxels.json` (`arm_volume::voxels`), each layer between the surfaces of what it covers with it and without it. The four superficial veins, which the atlas draws without a skin to lie under, are moved in or out into that fat (`arm_volume::superficial`). `build.rs` packs the atlas's surfaces, the mesh of each muscle (`models/arm/spec.toml`) and the citations into the binary, so it needs no files at run time.

## Running

```sh
cargo run -p kenoma_desktop --release           # open the window
target/release/kenoma --list-labs               # print lab names
target/release/kenoma --help
```

In the 3D view: drag to rotate, scroll to zoom, right-drag or Shift-drag to move. Click the view to give it keyboard focus, then use the arrow keys to rotate, `+` and `-` to zoom and Home to reset. The theme buttons at the top right choose light, dark, or the system preference.

### Headless commands

These need a GPU adapter but no display.

```sh
# The lab's 3D view with its labels, after pressing Step 20 times:
target/release/kenoma --screenshot force --steps 20 --out /tmp/force.png

# Options: image size, dark theme, and the whole window instead of only the 3D view.
target/release/kenoma --screenshot time-stepping --steps 40 --dark \
    --size 1920x1080 --window --out /tmp/window.png
```

`--steps N` presses the Step button N times; each press advances the lab by six of its frame intervals. `--size` defaults to `1280x800`. Labels are drawn into the image by egui, running without a window; no sidecar file is written. The command prints what it wrote, the simulated time, how many labels are in view, and the adapter used.

### Window smoke run

```sh
target/release/kenoma --smoke-frames 60
```

This opens the real window, shows every lab in turn (playing) for 60 frames in total, closes, and prints a one-line report. It exits 0 only if every frame was drawn, the 3D viewport rendered in every frame, every listed lab was shown, and no lab or draw error occurred. It proves that the windowed path starts and draws on this machine; it does not check what the frames look like.

### Replaying a recorded run

A tissue run writes its recording where `TISSUE_RECORDING_OUT` says (the committed one is `models/arm/recordings/elbow-curl.kenrun`) and, with `TISSUE_STRESS_OUT`, its stress beside it (`.kenstress`). Open them from the window ("Open a recording…", drawn in the window, or "Open with the system dialog…", the desktop's own file chooser, above the lab list) or from the command line:

```sh
target/release/kenoma --replay models/arm/recordings/elbow-curl.kenrun [--stress run.kenstress]
# Rendered without a window: frame 20, coloured by pressure, cut open from the side,
# the value under pixel (490, 200) printed.
target/release/kenoma --replay run.kenrun --stress run.kenstress --frame 20 \
    --colour pressure --cut side,50 --pointer 490,200 --out /tmp/replay.png
# The window, playing the run for 120 frames, then closing (exit 0 only if every frame drew).
target/release/kenoma --replay run.kenrun --smoke-frames 120
```

Without `--stress`, a `.kenstress` of the same name beside the recording is opened. The player shows recorded frames only (no blending between frames); the muscles' triangles come from `models/arm/tissue.json` and the bones are placed from the recorded joint angles by the arm's kinematics, every unrecorded joint held at its atlas angle. Stress colours follow P6: active fibre stress first, viridis for one-signed and cool–warm for signed quantities, the range from the 1st to the 99th percentile over the whole run. A recording made with another tissue definition, or a stress file whose muscles, vertex counts or frame times differ from the recording's, is refused with the reason. A stress file of format version 2 names the recording it was written with (its format version and the SHA-256 of its bytes) and is refused beside any other; a version 1 stress file names none and opens with a warning. A recording of format version 2 states the load the arm carried (mass, landmark, gravity, any other external force), which the readouts show; a version 1 recording still opens, with the load "not recorded". A cut removes everything on one side of the plane exactly at the plane and fills each surface's cut face. A stress file of format version 3 (round P17) also holds each body's lattice, the recovered stress at its nodes and the raw stress of each brick: with a stress quantity chosen, the muscles' cut faces are then coloured by the stress inside, recovered or raw as chosen under "Cut", and pointing at a face reads both (`replay::inside`). With an older stress file, and for the contact pressures and the bones, the face is drawn in one darker shade: it shows the section's shape, not the stress inside.

### Taking the arm apart

"Dissection" at the top of the window shows 541 structures of the right arm and what it hangs from, in the pose the atlas was drawn in or with its joints moved. Structures can be chosen by a click or from the list; removed, faded, pulled out by hand or by a button, and put back; peeled off from the outside inwards; spread apart; and cut open by a plane. Every change can be undone. The panel on the right says what the chosen structure is, what the model has it do, and which source each of its numbers comes from. A muscle lists the nerves that drive it and the spinal roots they come from, and a nerve the muscles it drives; a click goes from one to the other, and a button clears everything else away but the bones. The list is `models/arm/nerves/muscle-supply.toml`, which quotes the page of Gray (1918) it was read from. A nerve also lists its branches and, for a branch to the skin, what it feels.

```sh
target/release/kenoma --dissect                 # the window, on this view
# Rendered without a window: the 24 outermost structures peeled off, one chosen, the rest faded.
target/release/kenoma --dissect --peel 24 --select "Brachialis" --fade-rest --out /tmp/arm.png
target/release/kenoma --dissect --cut top,75 --view 20,40 --zoom 300 --centre 75,1230,180 --out /tmp/cut.png
# With the joints moved: the model's names for them, whole degrees.
target/release/kenoma --dissect --peel 3 --pose elbow_flexion=90 --out /tmp/bent.png
# The radial nerve, the muscles it drives and the bones, nothing else.
target/release/kenoma --dissect --select "Radial nerve" --with-partners --out /tmp/radial.png
```

"Move the joints" gives a slider for each of the model's seven joint movements. The bones go where the model puts them, shoulder blade and collar bone included. Each muscle follows the line the model pulls it along and thickens as it shortens; the panel then shows its length, its fibres' length and its levers in that pose. The outlines are a drawing, not a simulation: skin, fat, vessels and nerves are carried by what lies under them, and muscles are not pressed aside by each other. The fascia, fat and skin are laid over what lies under them (`dissect::drape`): where a muscle or bone would come through, all three are lifted, like a taut sheet. Where they are drawn out more than twofold, as under a raised arm, they settle like a soap film held at its edges (`dissect::film`). Small slits stay where the layers fold, at the inner side of a turned forearm. `tests/dissect.rs` holds the muscles' volumes and attachments in seven poses: most keep their volume within 10 %, and palmaris longus, brachialis, pectoralis major and the muscles that wind round the radius do worse in some.

The 33 nerve branches are laid by `tools/meshes/nerve_branches.py` (about a minute). `models/arm/nerves/branch-spec.toml` names the places each passes, with the source of each; between them the tool takes the easiest way through the tissue volume, keeping to the layer the branch runs in. The result, `models/arm/nerves/branches.json`, is a drawing; no calculation reads it.

The 57 branches into the muscles are laid by `tools/meshes/muscle_nerves.py` (about three minutes; run it after `nerve_branches.py` and `shoulder_nerves.py`, whose results it reads). `models/arm/nerves/muscle-nerve-spec.toml` says where each leaves its nerve, where it enters its muscle and how long it is, with the source of each. The result is `models/arm/nerves/muscle-nerves.json`. Choosing a muscle lists the branches into it. They too are drawn, not simulated.

The ten nerves of the shoulder's own muscles, latissimus dorsi's in two branches, leave the plexus above the arm, where the tissue volume does not reach. `tools/meshes/shoulder_nerves.py` (about three and a half minutes) lays them through a 1 mm grid of the atlas's surfaces, between the places in `models/arm/nerves/shoulder-spec.toml`, and writes `models/arm/nerves/shoulder-nerves.json`. They are drawn from the line of the arm nerve that passes the place where they leave, but they are not its branches: the panel does not say that the axillary nerve drives the rhomboids. When the joints move, each keeps to the muscles it drives and to the bones, and its end to the muscle it ends in. No nerve's length is held, so with the arm raised 80° sideways the upper subscapular is drawn 26 % longer and the dorsal scapular 15 %.

The shoulder's ligaments, its capsule and its labrum are twelve more bodies the atlas lacks. `tools/meshes/shoulder_ligaments.py` (about two minutes) lays them between the atlas's bones from the attachments and sizes in `models/arm/ligaments/shoulder-spec.toml`, and writes `models/arm/ligaments/shoulder-ligaments.json`. They are drawn, not simulated: the simulation holds the shoulder with six lines. When the joints move, a ligament's point goes with its two bones by how far along the strand it is, and the capsule and what thickens it turn about the ball's middle and lie on the head and the socket's lip (`dissect::ball`).

The hand's 28 pulleys, 28 collateral ligaments, 14 palmar plates, the three cords between the knuckles, 12 tendon sheaths and the band over the back of the wrist are 86 more. `tools/meshes/hand_ligaments.py` (about five minutes; it uses the shoulder's tool) lays them on the atlas's bones and tendons from `models/arm/ligaments/hand-spec.toml` and writes `models/arm/ligaments/hand-ligaments.json`. They are drawn, not simulated. Those of the digits go with the hand, whose joints the view does not bend; the sheaths that cross the wrist go with the lines of the tendons they name in `wraps`; the band goes with the bones under it.

The extensor hoods of the four fingers are twelve more: in each the hood with its sagittal bands, the two lateral bands with the end tendon, and the triangular ligament between them. `tools/meshes/extensor_hoods.py` (about a minute; it uses the hand's tool) lays them on the bones from `models/arm/ligaments/hood-spec.toml` and writes `models/arm/ligaments/extensor-hoods.json`. The atlas draws the extensors on the fingers as round cords that stand off the bone, so the same file also gives the ends of four of its surfaces new places, by vertex, under `reshaped`; `build.rs` moves them when it packs the atlas, and the atlas's own files stay as they are. They are drawn, not simulated: the simulation has its own hood.

The two long flexors of the four fingers are laid anew, and twelve vincula hang from them: in each finger a short one to either tendon and a long one between them. `tools/meshes/finger_flexors.py` (about a minute; it uses the hand's tool) reads `models/arm/ligaments/flexor-spec.toml` and writes `models/arm/ligaments/finger-flexors.json`. The atlas keeps the superficial flexor as one cord in front of the deep one; here it splits, lets that through and closes behind it. Its `reshaped` entries gather the atlas's cords just before the knuckle and carry the new tendons as `added` points and triangles, which `build.rs` joins to them. They are drawn, not simulated: the simulation's tendons have their own lines and levers. The hand's tools read each other's results, so run them in this order: `finger_flexors.py`, `hand_ligaments.py`, `extensor_hoods.py`, `finger_retinacula.py`, `nerve_branches.py`, `finger_skin.py`.

The oblique and transverse retinacular ligaments at the fingers' middle joints are twelve more. `tools/meshes/finger_retinacula.py` (about a minute; it uses the hood's strings) reads `models/arm/ligaments/retinacula-spec.toml` and writes `models/arm/ligaments/finger-retinacula.json`. They are drawn, not simulated.

The ligaments of the wrist's bones and the disc beside the ulna are 57 more. `tools/meshes/wrist_ligaments.py` (about five minutes; it uses the hand's tool) reads `models/arm/ligaments/wrist-spec.toml` and writes `models/arm/ligaments/wrist-ligaments.json`. It lays them on the bones where the model has them, not where the atlas does, so the view adds them after the hand is seated: each file entry says so with `seated`. Run it again after the model's seat of the hand or its ulna changes. They are drawn, not simulated.

The model seats the bones of the wrist and hand a few millimetres from where the atlas has them. The atlas's muscles, tendons, vessels and coverings of the hand, and the nerve branches, are carried with those bones (`dissect::seat`): fully beside the hand, not at all beside the radius, by degrees across the wrist. How soft tissue follows a re-seated hand is not measured, so this is a judgement.

The tissue volume ends at the knuckles, so the skin, fat and fascia of the fingers are a patch laid over it for the view alone. `tools/meshes/finger_skin.py` (about nine minutes) reads the measured sizes in `models/arm/volume/finger-spec.toml` and writes `models/arm/volume/finger-voxels.json`; `VoxelFile::overlaid` joins the two, so the layers run on without a seam. The patch has 0.5 mm voxels against the arm's 1 mm: where it lies, the surfaces are averaged over 1 mm instead of 2, because a finger's layers are thinner than that. The fingers do not bend in the view, so `dissect::drape` leaves their layers as drawn. No calculation reads the patch. Run it again after the arm's voxels, the hand's ligaments, the flexors, the extensor hoods or the nerve branches change.

Latissimus dorsi is built, because the atlas has none. `tools/meshes/latissimus.py` (about a minute) reads what was measured of its origin, insertion, tendon, volume and fibres in `models/arm/muscles/latissimus-spec.toml` and writes `models/arm/muscles/latissimus.json`: a sheet of strands drawn tight over the chest and round teres major. What it lies on is `trunk-wall.json` beside it, written by `tools/meshes/trunk_wall.py` from back muscles that the repository does not store; `tools/meshes/fetch_trunk_parts.py` fetches them.

The back, the neck, the side of the chest and the armpit are a second patch. `tools/meshes/back_skin.py` (about ten minutes, 12 GB of memory) reads `models/arm/volume/back-spec.toml` and writes `models/arm/volume/back-voxels.json`. It covers arm and trunk as one body: the arm's volume alone wraps skin round every muscle that reaches the trunk, also between the shoulder blade and the ribs. Run it again after the arm's voxels or latissimus dorsi change.

The peel order is computed, not written down: along 32 directions, on lines 2 mm apart, the structures each line meets are listed in order; at each step the structure with the largest share of its outline uncovered is lifted off. `tests/dissect.rs` compares the result with the layers a dissection finds.

### When there is no GPU

Every command that renders exits with status 1 and a message naming the cause when no usable adapter exists. `WGPU_BACKEND` and `WGPU_POWER_PREF` select the backend and adapter, as for any wgpu program.

## Tests

```sh
cargo test -p kenoma_desktop
```

- Unit tests (no GPU): camera fitting and projection against hand-computed values, item-to-drawable conversion, label placement, plot series styling, session behaviour, command-line parsing.
- `tests/scene3d_gpu.rs`: the renderer on a real GPU — shading, depth, blending order, line thickness, and a 500,000-triangle mesh deformed for several frames without reallocating its buffers.
- `tests/viewport_gpu.rs`: lab meshes kept on the GPU between frames; named surfaces uploaded once, moved and scaled by their transform, and replaced when another lab is opened.
- `tests/headless.rs`: every lab rendered to a PNG, as a viewport and as a whole window, in both themes.
- `tests/dissect.rs`: every surface of the manifests in the catalogue, every muscle of the model described or named as having no surface, every source it cites registered, the peel order against sixteen known layerings, nerves on their own sides of the elbow, every muscle with a nerve and every nerve but the superficial radial with a muscle, every nerve branch starting within 4 mm of its nerve and keeping out of the bones; and with a GPU, clicking, deleting, dragging and undoing, digging down to the humerus, and the window's switch.
- `tests/arm_labs.rs`: the three whole-arm labs — every bone uploaded once and drawn in every frame over thirty steps, bone- and muscle-coloured pixels present in both themes, and the arm still drawn with every joint at either end of its range. The pictures are written to `target/tmp/arm-lab-screenshots/`.

If the machine has no GPU adapter, each GPU test prints a line beginning `SKIPPED` to the terminal and returns without asserting anything. The line is written past the test harness's output capture, so it is visible in a normal `cargo test` run.

## The mesh path, measured

`Renderer::update_mesh_vertices` is the per-frame path for deforming surfaces. Positions and normals are separate tightly packed buffers, so a solver's position array is uploaded as it is; triangles are never re-sent; colour and placement travel in a shared instance buffer, so each mesh is one draw call with no per-mesh bind group.

One measurement, so the design is not only an argument: a 500,000-triangle, 251,001-vertex mesh, release build, NVIDIA RTX 5090 Laptop GPU over Vulkan, 256×256 target. Recomputing normals on the CPU and queueing the 6 MB upload took 3.3 ms per frame; with the draw submitted, 3.5 ms. This is CPU time up to submission, for one mesh, on one machine. It is not a frame-time budget, and GPU time was not measured. To repeat it:

```sh
cargo test -p kenoma_desktop --release --test scene3d_gpu a_half_million
```

## Dependencies

Versions are those resolved in `Cargo.lock`. Licences are as declared in each crate's metadata. All are declared in the workspace `Cargo.toml` and built with default features off unless a feature is listed.

| Crate | Version | Licence | Features | Used for |
| --- | --- | --- | --- | --- |
| eframe | 0.35.0 | MIT OR Apache-2.0 | `wgpu_no_default_features`, `x11`, `wayland`, `default_fonts`, `accesskit` | The window, event loop and egui integration |
| egui | 0.35.0 | MIT OR Apache-2.0 | `default_fonts` | The interface; also run without a window for screenshots |
| egui-wgpu | 0.35.0 | MIT OR Apache-2.0 | — | Showing the viewport texture in egui; painting egui for screenshots |
| egui_plot | 0.36.0 | MIT OR Apache-2.0 | — | Plots |
| wgpu | 29.0.4 | MIT OR Apache-2.0 | `vulkan`, `gles`, `wgsl`, `std` | 3D rendering |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | `derive` | Viewing vertex and instance arrays as bytes for upload |
| glam | 0.30.10 | MIT OR Apache-2.0 | `serde` (workspace setting) | Vectors and matrices for the camera and transforms |
| png | 0.18.1 | MIT OR Apache-2.0 | — | Writing screenshots; reading them back in tests |
| pollster | 0.4.0 | Apache-2.0/MIT | — | Waiting for wgpu's adapter and device requests in headless mode |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | — | Error types |

Why these versions:

- **eframe 0.35 / egui_plot 0.36.** The project builds with Rust 1.92. eframe 0.36 and later require Rust 1.95; 0.35.0 is the newest release that builds. egui_plot 0.36.0 is the release built on egui 0.35.
- **wgpu 29.** egui-wgpu 0.35 is built against wgpu 29, and the two must be the same release for the device and textures to be shared. wgpu 30 exists and will come with a later eframe.
- **pollster 0.4.** eframe already uses 0.4, so this adds no second copy. 1.0 exists.
- **glam 0.30.** The workspace's existing version.

Feature choices:

- `wgpu_no_default_features` instead of eframe's `wgpu` feature, so that only the Vulkan and OpenGL ES backends are compiled rather than every backend wgpu has.
- `x11` and `wayland` both, because Linux desktops ship either.
- `accesskit`, so widget names and roles (and the viewport's description) reach assistive technology. This has not been tested with a screen reader.

Licence notes. The Linux build links 297 crates in total. By their declared metadata all are under permissive licences (MIT, Apache-2.0, Zlib, BSD, ISC, Unicode-3.0, CC0), with one point to act on before distributing a binary: `default_fonts` embeds four fonts through `epaint_default_fonts` (declared `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`). That crate ships the Ubuntu Font Licence text for Ubuntu-Light, the SIL Open Font License text for NotoEmoji, and separate licence files for Hack and the emoji icon font; a distributed binary needs those notices alongside it. For the other crates only the declared metadata was checked; their licence files were not read.

## Known limits

- **The dissection view:** the skin, fat and deep fascia reach from the chest and shoulder to the finger tips; and over the back, neck and side of the chest, but not over the belly; the nails are as long, broad, curved and thick as measured, but straight lengthwise and without their roots, whose size was not found, and their free edges stand 1.5 to 1.8 mm clear of the skin, whose averaging rounds off the finger tips; the little finger is drawn 5 % thicker round its middle joint than measured, because the pulley there reaches the measured outline by itself; and latissimus dorsi is built from published measurements, because the atlas has none, not taken from a body. The skin of a raised arm's armpit is drawn as a film without stiffness, not as living skin moves. A short stretch of the ulnar nerve touches the skin just below the armpit of the hanging arm. Of the bursae there are only the five that have a published size or a described extent. Its opening panel says what is missing. Muscle and tendon share a colour because the atlas does not mark where one ends. Its levers are the model's, not measurements. Eight nerves and 33 of their branches are drawn. The branches' courses are constructed from descriptions and annotated points, not traced in one body, and in the fingers their distance from the bone is not measured. The ten nerves of the shoulder's own muscles are drawn as single lines, but for latissimus dorsi's fork, and most branches into the muscles are not drawn. The ligaments between the coracoid and the collar bone are longer than measured (trapezoid 18 mm against 9.6 ± 4.4), because the atlas's collar bone stands high over the coracoid. With the arm raised the capsule sinks up to 1.7 mm into bone and slivers of the labrum show through its folded top. The flexors of the fingers stand 1.5 to 1.8 mm off the first bone under A2, where living ones stand 0.8 to 1.3, and the sizes of the vincula are choices. The cartilage of the finger joints is set 0.16 of its 0.37 mm into the bones on average, because the atlas's bones stand too close (I66), and the disc of the collar bone's inner joint lies wholly within its two bones for the same reason (I67). Some vessels stand outside the skin (I56).
- **Lab grouping.** The lab list is in book order but has no part headings, because `biomech_labs` exposes only a flat `names()`.
- **System theme on X11.** The windowing layer reports no light/dark preference on X11, so at start-up the application asks the desktop: the freedesktop settings portal, then GTK's `color-scheme`, then the GTK theme name (Xfce's setting, then GTK's), where a name containing "dark" means dark. This is a guess when only the theme name answers, and it is read once, at start-up. On Wayland the windowing layer's own report is used.
- **Label weight.** The browser viewer draws force, velocity and accent labels in bold. egui's default fonts have no bold face, so here they are coloured but not bold.
- **Arrow labels.** The browser viewer always raises an arrow's label 14 px above its tip. Here the label is also kept off the arrow head, whatever size the head is drawn at, and goes below the tip of an arrow that points down the screen.
- **Transparent surfaces.** Items that are not fully opaque are sorted by the distance from the camera to their centre and drawn without writing depth. Two translucent surfaces that pass through each other will not blend correctly where they cross.
- **Lines** are anti-aliased only by multisampling (4 samples per pixel).
- **The smoke run** checks that frames are drawn, not what they contain. What the window contains is checked by the `--window` screenshots, which run the same interface code without a window.
