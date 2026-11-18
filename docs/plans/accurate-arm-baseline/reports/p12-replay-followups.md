# P12: replay player follow-ups

Round P12, 2026-11-17. Branch `worktree-agent-a0d5aa8ffdc601dc0`, from `feature/accurate-arm-baseline` at `4ba8b1a4`. These are the follow-ups to P8 (`reports/p8-replay-player.md`) that the owner approved: P8 decisions 1–4, and P8 §4.4 and §4.6. They also cover P10 §6 (double-sided interface rendering).

## Summary

1. **Run identity.** A stress file is now format version 2. It names the recording it was written with: the recording's format version and the SHA-256 of the recording file's bytes (`RunIdentity`). The player refuses a stress file that names another recording, and the message gives both hashes. A version 1 stress file names no run. It still opens, after the old checks of muscles, vertex counts and frame times, with a warning in orange under the readouts.
2. **Load in the recording.** A recording is now format version 2. Its header has `load` (`RecordedLoad`): the mass, the landmark and the body it is fixed to, its place in the reference pose, the arm's gravity, and any other external force. `null` means the arm carried nothing. The readouts show, for example, "load: 2 kg at the grip (19.6 N), no other external force", with the full account on hover. The weight is drawn at the landmark the load names.
   - Version 1 recordings still read, the committed `elbow-curl.kenrun` among them. They show "load: not recorded (version 1 recording)".
   - A version 1 recording is written back as version 1, byte for byte, so it never claims to have carried nothing.
3. **Native file dialog.** "Open with the system dialog…" now sits beside the in-app "Open a recording…". It uses `rfd` 0.18. On Linux this is the XDG portal's file chooser over D-Bus, with `libdbus` loaded at run time, so it needs no GTK and links nothing. You can choose a recording alone (its stress file of the same name is taken) or a recording and a stress file together.
   - Every new dependency is MIT, Apache-2.0, Zlib or ISC (§4).
   - The WASM build is unaffected: `kenoma_desktop` is not part of it, and `rfd` is kept off wasm32 in any case. `./book/build.sh` passes.
4. **Defaults kept** (0.1× speed; range from the 1st to the 99th percentile over the whole run). A test now asserts both. No stress file is committed.
5. **Cut plane: filled cut faces, but not stress over them.** Each surface (muscles and bones) is now cut exactly at the plane rather than triangle by triangle. Each cut face is filled (ear clipping, with holes) in one colour, a shade darker than the surface.
   - **Stress over the cut face is not feasible with the files as they are.** A stress file holds values at surface vertices only. Colouring the face from its edge would invent values. §2.4 sets out what would be needed.
6. **Font.** DejaVu Sans 2.37 is bundled, unchanged, with its licence and a credit line. The symbols were never a font-fallback problem:
   - egui's default font has no prime, so ′ showed as the box.
   - egui 0.35 shapes text and keeps a combining mark with its base character's font, so the macron over λ was dropped silently. A fallback font cannot fix that.
   - So the quantities' definitions are now written in a font family led by DejaVu Sans, and λ̄ and w̄′ show with their bars and primes (§2.5). DejaVu is also the last fallback of egui's own families, which fills in the prime.
7. **Double-sided interfaces: not rendered.** No run with `interfaces=shared` records interface tractions. The P10 block prototype computes them in memory but writes no recording, and the player opens only arm recordings. §3 designs the data path.

No solver code changed, and the toggle rule does not apply (a viewer and file formats). A run's numbers do not change: the frames of both files are laid out exactly as before, and only their headers gained fields.

## 1. Files

| File | Change |
|---|---|
| `crates/biomech_arm/src/tissue_recording.rs` | Version 2:<br>- `RecordingHeader::load: Option<RecordedLoad>`<br>- `RecordedLoad::held_at(definition, landmark, mass)` and `weight()`<br>- `Recording::version`, `load_recorded()`; `READ_VERSIONS = [1, 2]`<br>- `to_bytes` writes the recording's own version<br>- `RunIdentity::of_recording_file(bytes)` (SHA-256 by the `sha2` crate)<br>- tests |
| `crates/biomech_arm/src/tissue_stress.rs` | Version 2:<br>- `StressHeader::run: Option<RunIdentity>`, left out when `None`<br>- `StressRecording::for_run`; `READ_VERSIONS = [1, 2]`<br>- a version 1 header naming a run is refused<br>- tests |
| `crates/biomech_arm/tests/tissue_lift.rs` | The curl writes the load (`held_at(.., "grip", load)`) and stamps its stress file with the identity of the recording bytes it writes |
| `crates/biomech_arm/Cargo.toml` | `sha2 = "0.10"` |
| `crates/kenoma_desktop/src/replay/run.rs` | `ReplayRun` gains:<br>- `recording_version`, `identity`<br>- `load: LoadInfo` (`NotRecorded` / `None` / `Held`), `warnings`<br><br>The stress identity is checked. The weight is placed at the load's landmark. |
| `replay/section.rs` (new) | `clip` (exact cut, a shared vertex on each crossed edge, values blended, outlines chained) and `cap` (even–odd nesting, `earcut` per outer outline with its holes, faces wound towards the removed side) |
| `replay/player.rs` | Load readout and warnings; cut and filled faces for muscles and bones (`DrawnSurface`); picking reads the cut surfaces and says "cut face (the stress inside is not recorded)"; definitions in the symbols family; the font credit |
| `replay/geometry.rs` | `kept_triangles` removed (superseded by `section::clip`) |
| `replay/native_dialog.rs` (new) | `NativeDialog`: `rfd` on a thread of its own (on the main thread on macOS), with the answer sent over a channel; `outcome_of` pairs the files chosen |
| `replay/open.rs` | `default_folder()`, shared by both dialogs |
| `src/workbench.rs` | The second button; polls the desktop's dialog each frame (repaints every 100 ms while it is open) |
| `src/fonts.rs` (new), `src/app.rs`, `src/headless.rs`, `src/lib.rs` | `fonts::install` in the window and the headless painter; `fonts::symbols()` |
| `crates/kenoma_desktop/assets/fonts/` (new) | `DejaVuSans.ttf` (757,076 bytes), `LICENSE-DejaVu.txt`, `README.md` (source, hashes, terms) |
| `crates/kenoma_desktop/Cargo.toml` | `earcut = "0.4"`; `rfd = { version = "0.18", default-features = false, features = ["xdg-portal"] }` (not on wasm32) |
| `crates/kenoma_desktop/README.md` | Module table, opening runs, identity, load, cut |
| `crates/kenoma_desktop/tests/replay.rs` | New test of identity, load and versions; the committed curl is version 1; the defaults |

## 2. What was built

### 2.1 Run identity (P8 decision 1)

- **What the identity is:** `RunIdentity { recording_version, recording_sha256 }`, the SHA-256 (FIPS 180-4) of the recording file's bytes as written. A test checks the hash function against the known digest of the empty input.
- **Who writes it:** the run hashes the bytes it writes (`tissue_lift.rs`) and stamps the stress file with them.
- **Who checks it:** the player hashes the bytes it opened. A mismatch is `ReplayError::NotThisRun`, with this message:

  > it was written with the version 2 recording whose SHA-256 begins 1a2b…, and this recording (version 2) begins 3c4d…

- **Version 1 stress files** (P6's file is one) open with this warning:

  > The stress file does not name the run it was written with (it was written before stress files did): it was matched to this recording only by its muscles, vertex counts and frame times, so it may belong to another run of the same model.

- **Limit:** a run that writes a stress file but leaves the recording unwritten names bytes that are on no disk. That happens when `TISSUE_RECORDING_OUT` is unset and the run is not the 2 kg, 8 mm curl. Such a stress file opens beside no recording.

### 2.2 Load in the recording (P8 decision 2)

`RecordedLoad` records:

- `mass` (kg);
- `landmark` and `body`;
- `at`, the landmark's position in the reference pose (world metres, as the arm definition gives it);
- `gravity` (m/s²);
- `external_force` (N, world frame, `None` when there is none).

The tissue elbow's only load is the mass that `ArmDefinition::carrying` fixes at `grip`, so the curl records `external_force: None`. The field is there for runs that push or pull.

**Version rules:**

- A version 1 header that states a load is refused.
- A version 2 header states `load` always; `null` means it carried nothing.

The committed `models/arm/recordings/elbow-curl.kenrun` stays version 1 (owner decision 1).

### 2.3 Native file dialog (P8 decision 3)

- **The dialog thread.** The dialog blocks the thread that shows it, so it runs on a thread named `file-dialog`. That thread sends one answer and ends when the dialog closes. The workbench owns the receiving end and polls it each frame.
- **If the workbench closes first,** the send fails quietly and the thread still ends with the dialog.
- **macOS:** the open panel must run on the main thread, so there the dialog is shown at once and the window waits for it.
- **When the desktop has no portal (or no D-Bus),** `rfd` returns no file. That reads as "nothing chosen", and the in-app dialog is always beside it.
- **Choosing files:**
  - a recording alone takes its stress file of the same name, as the in-app dialog does;
  - a recording and a stress file chosen together go together;
  - files without a recording are refused with a message.

### 2.4 The cut (P8 §4.4)

**What was built.**

- `section::clip` keeps the part of each triangle on the kept side.
- A crossing triangle is split at its two crossed edges. Each edge's new vertex is placed from the edge's lower-indexed end, so both triangles beside the edge share it.
- Per-vertex stress values are blended linearly at the new vertices, the way the renderer blends colours.
- The pieces where the surface meets the plane are oriented by each triangle's winding, kept → removed. On a closed surface they chain into closed outlines.
- `section::cap` fills the outlines:
  - an outline inside an odd number of others is a hole of its smallest enclosing outline;
  - each outer outline is triangulated with its holes by `earcut` (the Mapbox algorithm);
  - the triangles are wound to face the removed side.
- Pieces of an open or non-manifold surface that do not close are counted (`open_pieces`) and left unfilled.
- Bones are cut in their own frames.
- A surface the plane misses is drawn as before, its vertices moved in place, with no new upload.

**What the face shows.** The face is drawn in the surface's own colour (muscle red, bone grey) darkened to 0.72. That keeps it apart from every colour of the viridis and cool–warm maps. Pointing at it reads "biceps long: cut face (the stress inside is not recorded)".

**Why stress over the face was not done.** The stress file holds the recovered stress at surface vertices. The recording holds only surface positions. A face coloured from its edge would be an invention. Either of these would make it feasible:

- **(a)** Record the recovered nodal stress at the lattice nodes, with the nodes' deformed positions. The recovery already computes nodal values (`stress::Recovery`). The player would then cut the bricks (trilinear) instead of the surface. That is a stress-file format version 3, plus a recording of node positions or of the deformation. The size was not measured; it is of the order of the surface data or larger, since every brick corner inside the muscle is added.
- **(b)** Have the run write, per frame, the section through a few fixed planes. That is cheaper but fixes the planes in advance.

Owner decision 2.

### 2.5 Font (P8 §4.6)

**Diagnosis, measured in `fonts.rs`'s test** (glyphs laid out by egui 0.35's own layout):

- In egui's default proportional font, "λ\u{304}" puts down one glyph's ink: the macron is dropped.
- "′" is laid out as the replacement box.

**The reason.** `epaint` 0.35 segments text into runs by the face of each grapheme's base character and shapes them with `harfrust`. A combining mark stays with its base's face. When that face lacks the mark, the mark is dropped. So adding a font as a fallback cannot add the macron over a λ drawn by egui's font.

**The fix: a named family `symbols`,** made of DejaVu Sans followed by egui's proportional fonts. The colour picker's definition line is written in it. In it, "λ\u{304}" puts down two glyphs and "w\u{304}′" three. For every channel's definition:

- each macron adds exactly one inked glyph to the same text without it;
- no glyph is a box.

DejaVu is also appended as the last fallback of the proportional and monospace families, so a prime elsewhere is drawn instead of a box.

**Visible change:** only the definition line (small text) under the colour picker is set in DejaVu Sans. Everything else looks as before.

## 3. Double-sided interface surfaces (P10 §6): the data path, not rendered

**What exists.** `CoupledTissue::interface_tractions()` returns, for each pair `(a, b)` and each point of A:

- `on_a` and `on_b`;
- B's normal and triangle;
- the area;
- the traction on A, the pressure, the shear on A (B gets minus it), the slip and the gap.

**Why it is not rendered now:**

- The only run with interfaces that is cheap to make, P10's two-block prototype (`crates/biomech/tests/tissue_interface.rs`), keeps them in memory and writes no recording.
- The player opens arm recordings only: the triangles from `tissue.json` and the atlas bones.
- The curl with `interfaces=shared` (P10 §3.4) printed its maxima but recorded no tractions. It costs 1.5 h at the present load, and P10 recommends against adopting the method on the atlas surfaces.

**The design, for when the owner wants it:**

1. **In `biomech`:** `InterfaceTraction` gains each point's place on A and on B.
   - On A: `a_vertex: Option<u32>` for a sample at a vertex, or `a_triangle: Option<u32>` for a chord centre. `interface_samples` already makes the vertices first and then one centre per triangle, in triangle order, so the index is known when the interface is made.
   - On B: `b_weights: [f64; 3]`, the barycentric place in `triangle`, from the `HeldPairing` that `pairings()` already returns.
2. **A companion file `.kenface`**, separate so that the stress reader stays as it is:
   - **header:** magic `KENFACE\0`, a version, the `RunIdentity` of the recording (§2.1), the frame times, and the interfaces (body names of A and B, the law, the point count, each point's A-place);
   - **frames:** per interface and per point:
     - B's triangle (u32) and two barycentric weights (u16 each; the third is one minus their sum);
     - pressure, the shear vector on A and the slip vector (f32 or the stress file's 1/255 per-frame range);
     - the gap.
   - B's triangle is per frame because renewals re-pair points (P10: 63–127 of them per renewal).
3. **In the player:** a colouring "Interface: pressure / shear / slip / gap" whose values are made per frame for every vertex of every muscle, from two sides:
   - **A's side:** a point at a vertex gives its value to that vertex; a chord centre spreads its value over its triangle's corners by area.
   - **B's side:** each point spreads its value to its B-triangle's corners by its barycentric weights, normalised by the weights gathered at each corner. The shear and slip have their sign reversed.
   - **A muscle on both sides** (A of one interface, B of another) takes, at each vertex, the side whose interface contributes more weight there. Both remain readable under the pointer.
4. **Drawing both sides.** On the gap-free shared surfaces of R13c 6.4, the two sides coincide. Each muscle's mesh carries its own colours, so each side shows its own stress. To keep them from fighting in depth, offset each side by a tenth of a millimetre along its own outward normal in the vertex upload. Then the side facing the viewer is the one seen, and the cut (§2.4) shows both, one on either side of the interface line. On today's atlas surfaces, which keep gaps up to 2 mm (P10 §5), no offset is needed.
5. **Fields:** pressure; shear magnitude, with its direction as short line segments when wanted (the renderer draws lines); slip magnitude (comparable with ultrasound sliding, R13c 6.2); gap.

Owner decision 3.

## 4. Licences of what was added

| Material | Version | Licence (authority) | Use |
|---|---|---|---|
| `rfd` | 0.18.0 | MIT (crate `LICENSE`, Cargo metadata) | Linked |
| Its Linux dependencies: `libc`, `log`, `percent-encoding`, `pollster` 1.0.2, `raw-window-handle` | as locked | MIT OR Apache-2.0 (`raw-window-handle` also Zlib) | Linked |
| Its other-platform dependencies: `objc2*`, `block2`, `dispatch2`, `windows-sys`, `js-sys`, `web-sys`, `wasm-bindgen*` | as locked | MIT, or MIT OR Apache-2.0 OR Zlib | Not built on Linux |
| `libdbus-1` | system library | AFL-2.1 or GPL-2+ | Not linked or distributed: `rfd` opens it with `dlopen` when the dialog is opened |
| `earcut` | 0.4.12 | MIT OR Apache-2.0 (georust); the Mapbox algorithm it ports is ISC (its `LICENSE-ISC`) | Linked; deps `num-traits` (MIT OR Apache-2.0), `libm` (MIT) |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 (RustCrypto) | Linked, also into the wasm32 build of `biomech_arm`; deps `digest`, `block-buffer`, `crypto-common`, `cpufeatures`, `cfg-if`, `typenum` (MIT OR Apache-2.0), `generic-array` (MIT) |
| DejaVu Sans | 2.37, unmodified (font SHA-256 `7da195a7…8954`) | Bitstream Vera licence with the DejaVu (public domain) and Arev notices (the release's `LICENSE`) | Bundled in the binary (`include_bytes!`). The licence ships beside it and is shown on hover over the credit. No renaming is needed while it is unmodified. It may not be sold by itself. |

All of these may be distributed with an Apache-2.0 work. None is GPL or AGPL in what is linked; no GPL/AGPL code was read.

## 5. Verification

| Claim | Evidence | Result |
|---|---|---|
| Version 2 recording: the load round-trips; `null` means none; a version 1 file reads with the load not recorded and writes back byte for byte; a version 1 header with a load is refused; version 3 is refused | `tissue_recording` unit tests (`the_load_is_recorded_in_version_2_and_version_1_files_still_read`, `damaged_or_foreign_files_are_refused`) | pass |
| The identity is the SHA-256 of the bytes; one byte changed changes it; the hash matches FIPS 180-4 on the empty input | `a_run_identity_names_the_recording_files_bytes` | pass |
| The load is described from the atlas arm's `grip` | `a_load_is_described_from_the_arm_definition` | pass |
| Stress version 2 names its run; version 1 still reads; a version 1 header naming a run is refused | `tissue_stress` unit tests | pass |
| The player: a matching stress file opens without a warning; one stamped with another recording (same muscles, frames and times, one vertex moved 1 mm) is refused, naming the hash; the same file beside its own recording opens; a version 1 stress file opens with one warning; the recording's load is read and shown ("load: 2 kg at the grip (19.6 N), no other external force"); a version 1 recording reads `NotRecorded` and still draws the weight at the grip; "carried nothing" draws no weight | `tests/replay.rs` `a_stress_file_names_its_run_and_the_recordings_load_is_shown` | pass |
| The committed curl (version 1) still opens: 9 muscles, 35 frames, the ulna turning by the recorded angle | `the_committed_curl_opens…` | pass |
| Defaults 0.1× and whole-run 1st–99th percentile | `the_players_panels_keep_their_size…` (assertions added) | pass |
| Cut: kept vertices on the kept side; one closed outline; values blended (0.5 at x = 0.5); the face fills the 1 × 1 section (area within 1e-5) and faces the removed side; the other side gives the same area; a missing plane keeps the surface or removes it; a hollow section (4 × 4 with a 2 × 2 hole) has area 12; an open surface is cut but not filled | `replay::section` unit tests (3) | pass |
| The cut renders on the GPU: the curl cut from the side at 50 %, faces filled | headless window and view (below); `a_replay_renders…` (cut, whole player) | pass, by eye |
| Desktop dialog: the files chosen are paired correctly; the answer arrives from the dialog's thread | `replay::native_dialog` unit test (with the dialog replaced by a closure) | pass |
| The real portal dialog opens and returns a file | — | **not run.** It would put a modal window on the owner's desktop and wait for a person. Procedure for the owner: `cargo run -p kenoma_desktop`, "Open with the system dialog…", choose `models/arm/recordings/elbow-curl.kenrun`. |
| λ̄, w̄′ drawn with their marks; no box in any definition | `fonts::tests` (§2.5); crops of the headless window (below) | pass |

**Screenshots** (headless; the committed curl at frame 20 with a stress file of constant values made by the tests; not committed), in `<scratchpad>/p12/`:

- `window-cut.png`: the whole player at 1600 × 1000, cut side to side at 50 %, active fibre stress. The muscles' and bones' cut faces are filled. The orange warning shows (the test stress file is version 2 without an identity), and the readout reads "load: not recorded (version 1 recording)".
- `view-cut.png`: the view alone.
- `font-crop2.png`: the passive-stress definition enlarged four times, "λ̄ w′(λ̄, 0) / J" with its bars and prime. `font-crop.png` is the same line before the family was used: no bars.

**Checks:**

- `cargo fmt --all`.
- `cargo clippy --workspace --all-targets`: clean.
- `kenoma_desktop`: 110 unit tests; `replay.rs` 7 tests.
- Workspace tests, `./book/build.sh` and `node tools/labcheck/labcheck.mjs`: see §7.

**Not run:**

- **No curl was run** (load average 50 on 24 threads; a curl would take about 1.5 h). The writer's new lines in `tissue_lift.rs` are compiled and checked by clippy. The path they take, `Recording::to_bytes`, then `RunIdentity::of_recording_file`, then `StressRecording::for_run`, is exercised by the player test on a fixture, but no real version 2 pair has been written by a run yet.

## 6. Sources

Registry ids: `bodyparts3d-2009` (the surfaces, unchanged from P8). Not in the registry (for its owner to add):

| Id proposed | Source | Used for |
|---|---|---|
| `fips-180-4` | National Institute of Standards and Technology (2015), *Secure Hash Standard (SHS)*, FIPS PUB 180-4, doi:10.6028/NIST.FIPS.180-4 | SHA-256, the run identity |
| `mapbox-earcut` | Mapbox, *earcut: the fastest and smallest JavaScript polygon triangulation library*, <https://github.com/mapbox/earcut> (ISC), ported as the `earcut` crate 0.4.12 (georust) | Filling cut faces |
| `dejavu-fonts-2.37` | DejaVu fonts 2.37 (2016), <https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37>; Bitstream Vera © 2003 Bitstream, Inc.; Arev © 2006 Tavmjong Bah | The symbols font |
| `rfd-0.18` | `rfd` (Rusty File Dialog) 0.18.0, <https://github.com/PolyMeilex/rfd> (MIT) | The desktop's file dialog |
| `xdg-desktop-portal-filechooser` | freedesktop.org, *XDG Desktop Portal: org.freedesktop.portal.FileChooser*, <https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html> | What `rfd` calls on Linux |

## 7. Checks

- **Workspace:** `cargo test --workspace --no-fail-fast`, see the result line below.
- **Clippy:** clean.
- **WASM:** `./book/build.sh`.
- **Labs:** `node tools/labcheck/labcheck.mjs`.

Results:

- **Workspace** (dev profile, at load 170–220): 96 test binaries, 960 passed, 7 failed. The 7 are the known seven: elbow strength against Frey-Law, wrist strength, the atlas arm's 2 kg curl, shoulder fibre lengths, `a_muscle_held_at_both_ends_pulls…`, and the two chapter-table tests.
- **Clippy** (`--workspace --all-targets`): clean.
- **`./book/build.sh`**: built. `biomech_arm`, with `sha2`, compiled for wasm32.
- **`node tools/labcheck/labcheck.mjs`**: 74 laboratories, 0 failed.

## 8. For the owner

1. **Regenerate the committed curl as version 2?** It would then state its load, and a stress file made with it could be matched by identity. That takes a 16-minute run on a quiet machine. The run would also be the first real version 2 pair, which this round could not afford at the present load (§5).
2. **Stress over the cut face** needs data the files do not hold (§2.4): (a) recovered nodal stress at the lattice nodes with their positions (stress format version 3; bigger files), or (b) sections at fixed planes written by the run. Which, if either?
3. **Interface rendering** (§3): build the `.kenface` path when shared interfaces are adopted on gap-free surfaces (R13c 6.4), or not at all while P10's recommendation against them stands?
4. **The desktop dialog** was tested only with its answer simulated. Please try it once on the desktop (§5). On macOS and Windows it is untested; on macOS the window waits while the dialog is open.
5. **The definitions' font:** only that line is set in DejaVu Sans, so it looks a little different from the rest of the interface. Setting all symbol-bearing text in the `symbols` family is a one-line change per label, if wanted.
