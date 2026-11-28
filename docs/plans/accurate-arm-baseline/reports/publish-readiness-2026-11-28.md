# Publish readiness audit, 2026-11-28

Audit of `feature/accurate-arm-baseline` at `f532fc30` before any publication of its book to GitHub
Pages. It was run in an agent worktree. Only the registry's credit fields and the data appendix were
changed (section 7). Nothing was pushed or published, and no GitHub API call wrote anything.

## 0. Blockers and decisions, in order

1. **The Pages workflow cannot publish this branch as written (blocker).** In `book.yml` the Pages
   upload is the last step of the `build` job, after the test and check steps. Two of those steps
   fail on this branch:
   - `python3 tools/meshes/decimate_bones.py --check` exits 1 with `crates/biomech_labs/assets/bones/ulna.obj is out of date`.
     The script still makes the ulna (`BONES` at line 48). Joint round 14 removed the file: the
     laboratories now draw the builder's `models/arm/bones/ulna.obj` (see
     `crates/biomech_labs/assets/README.md`).
   - `cargo test --no-fail-fast` fails by design. The ledger's latest workspace runs record 30 to 34
     failing tests that compare the model with measurements, and the owner's rule is never to loosen
     them. With the job as written, no build reaches the upload step.
2. **What the Pages site shows (owner decision).** Three workflows deploy to the same `github-pages`
   environment: `book.yml` (this book), `education.yml` and `publish-preserved-book.yml` (the
   education book preserved on 2026-10-09). Whichever ran last is what the site shows.
   Publishing this book replaces the education book at `/Kenoma/`, unless both are put into one
   artifact.
3. **History that would become public on push (owner decision).** The branch has never been
   pushed. Until `e43c9acc` (2026-11-18) its history tracked `models/_staging/` and
   `reference/_staging/` (401 files). They include one PDF,
   `models/_staging/atlas/bodyparts3d/sources/archive_terms_of_use_en.pdf` (DBCLS's terms of use),
   and saved HTML pages of the DBCLS archive. They also include unmodified third-party model files
   whose licences allow redistribution: `das3.osim` (Apache 2.0), `ThoracoscapularShoulderModel.osim`
   (CC BY 4.0) and the 138 BodyParts3D 4.0 OBJs (CC BY 4.0). No share-alike or non-commercial
   data, and no release-2.0 or release-3.0 atlas file, is in the branch's history (checked over every
   blob path; the I48 rewrite holds). Only the PDF and the saved pages go against the "no PDFs"
   rule. Either accept them, or remove them with a third rewrite like I48's before the first push.

Not blockers: the book builds, all 109 laboratories pass, there are no broken internal links, no
secrets, and the attributions are now complete.

## 1. Licences of what is committed

| Path | Source | Licence | Credits page | Data appendix |
|---|---|---|---|---|
| `models/atlas/bodyparts3d/original/` (138 OBJ), `sources/`, `audit/`, measurements | BodyParts3D 4.0, DBCLS | CC BY 4.0 (file headers still name CC BY-SA 2.1 JP; recorded in `LICENSE-AND-ATTRIBUTION.md` and `bodyparts3d-licence`) | yes, with the required line | yes |
| `models/atlas/bodyparts3d/vessels_interim/` (18 OBJ) | BodyParts3D 4.0, modified (change notes in the headers and the manifest) | CC BY 4.0 | yes (atlas) | **added** |
| `crates/biomech_labs/assets/` (bones, 29 arm bones, 4 muscles, joint points) | BodyParts3D 4.0, copied or reduced | CC BY 4.0, attribution in the headers and the README | yes (atlas) | **added** |
| `models/arm/bones/ulna.obj`, `models/arm/*.json` | built from the atlas by `arm_builder` | CC BY 4.0 (adaptation) | yes (atlas) | yes |
| `models/ct/andreassen2026/` (87 STL, kinematics CSV) | Andreassen et al. 2026, Zenodo | CC BY 4.0 | yes, with the line it asks for | **added** |
| MULTIS-derived values (`g_multi_arm_fat_thickness_open_data_r9b.csv`; `tools/research/bone2`, `jr6`, `jr7`, `jr11`, `jr12`, `r24b`, `r25b`, `refit` incl. `d005_axis.png`) | MULTIS, Cleveland Clinic Foundation (SimTK) | CC BY 4.0, © 2019 Cleveland Clinic Foundation | **was missing the copyright and the funding acknowledgement; added** | **added** |
| `reference/measurements/f_openarm2_*.csv` | OpenArm 2.0 (SimTK) | CC BY 4.0 | **was missing; added** | **added** |
| Kolz 2021 data set values (`tools/research/shoulder2`, `kolz2021/`, `h_shoulder_rhythm_measured.csv`) | Zenodo 10.5281/zenodo.4289456 | CC BY 4.0 | **was missing; added** | **added** |
| van Beesel 2025 footprints (`models/arm/footprints/`) | Zenodo record 14063538 | CC BY 4.0 | **was missing; added** | **added** |
| Hong 2021 values and S1 workbook differences (`g_multi_segment_inertia_round3.csv`, `tools/research/r24a`) | PLoS ONE article and S1 | CC BY 4.0 | **was missing; added** | **added** |
| Shimawaki 2019 grip posture (`models/arm/spec.toml [hand.grip_posture]`) | article Table 2 | CC BY | **was missing; added** | cited in the spec |
| Klein Breteler's serratus values (`kleinbreteler1996`) | the deposit `veeger2024-4tu` only | CC0 1.0 | **was missing; added** (no attribution required) | **added** |
| `reference/opensim/` | OpenSim 4.6 outputs for Arm26 | CC BY 3.0 (Arm26) | yes | yes |
| `reference/opensim/licence-evidence/` | SimTK licence texts | licence texts | – | **added** |
| `reference/measurements/` (172 tables), `reference/joints/`, `reference/muscle-models/` | the literature, row by row | per row. 599 rows cite 131 SA/NC sources, all classified as derived or as a cited fact. 2,070 rows from closed or unstated sources are unclassified (facts, not copies) | researchers by subject | yes (prefix table **completed**: `i_` to `l_`, `subjects/`) |
| `tools/research/` (193 Python scripts, outputs, manifests) | own work; data read from `local/` | Apache 2.0; outputs as their data | – | **added** |
| three.js r180 (`browser/simple-graph/vendor/`, copied into the book), KaTeX (`book/src/vendor/katex/`) | upstream | MIT, licence files shipped | – | yes |
| Rust crates in the labs' WebAssembly (nalgebra, serde, wasm-bindgen, …) | crates.io | Apache 2.0 / MIT (generic-array and zmij MIT only) | – | **added** (row); no full notice file yet (P7) |
| `crates/kenoma_desktop/assets/fonts/DejaVuSans.ttf` | DejaVu 2.37 | Bitstream Vera, licence beside it | – (desktop only) | – |
| `education/` (3,000+ files) | already on `main` and published | as recorded there | – | – |

## 2. Restricted material

| Check | Result |
|---|---|
| Files under `local/`, `_staging/`, `extra-citations` in the index | none |
| PDFs in the tree | none. In history, the DBCLS terms PDF (blocker 3). The `education/` PDFs in other branches' history are the project's own renders |
| Share-alike or non-commercial raw data | none. One table, `reference/measurements/i_elbow_ucl_native_joint_tests.csv`, takes all 13 of its rows from two CC BY-NC-ND papers (`dasilva2025`, `looney2026`); each row is a single value marked "cited fact" (allowed) |
| Uses of share-alike sources in data | `blaker2026` only (the article is CC BY; its Dataverse set is CC BY-SA). Only values printed in the article are used |
| OpenStax | no citation outside `local/`; only the policy text in `reference/sources/README.md`, `issues.md` and `sources.py`. `sources.py check` was run with the local `extra-citations` (83 entries): ok |
| MyoHand / ARMS hand model | not downloaded; no files or values (`myo-sim`, `simtk-arms-hand` are leads). MoBL-ARMS (non-commercial): 4 cited facts in `h_shoulder_rhythm_models.csv`, nothing from its file copied |
| Verbatim text | only licence texts and short quotes in the registry's notes; no long passage from a paper was found |
| History size | branch adds 6,258 blobs, 566 MB raw, 164 MB packed. Largest by path: `models/arm/recordings/elbow-curl.kenrun` (28 versions, 52 MB packed, binary), `tissue-volume.json` (18 versions, 17 MB), `arm-surfaces.json` (11, 15 MB). No file over 5.1 MB. The repository's pack is 783 MB, almost all of it `education/` on `main` (largest blob 60 MB) |

## 3. Privacy

- No tokens, keys or credentials in tracked files or the built book (pattern scan of the 4,386 tracked files and `target/book`).
- No personal e-mail address of the owner in the chapters, the registry or the built book. The owner's commit address appears 12 times in tracked `education/` review files that are already public on `main`, and as the author of commits. Third-party addresses appear in the reports and registry exactly as printed in papers or on data pages (NICT, UC Berkeley, Pretoria, UNR, IT'IS).
- Owner paths (`/media/jeremy/...`, `/home/jeremy/...`) appear in 14 tracked files: `docs/plans/accurate-arm-baseline/{data-requests.md, execution-ledger.md}` and the reports `p6-stress-display.md`, `r12-synthesis.md`, `r12b-membranes-tendons-contact.md`, `r18h-elbow-followups.md` and `r22a-own-mesh-pipeline.md`; three older plans already on `main`; and four `tools/research/jr13`, `jr15`, `jr16` output logs. None is in the book.
- **The locally built `biomech_wasm_bg.wasm` contains absolute home paths** (Rust panic locations: `/home/jeremy/.cargo/registry`, `.rustup`, and the worktree path). A CI build would contain `/home/runner/...` instead, so this matters only if a local build is ever uploaded (P5).

## 4. The Pages build

- **Versions match:** Rust 1.92.0, mdBook 0.5.4, mdbook-katex 0.10.0, wasm-bindgen 0.2.129 (read from `Cargo.lock`, the same in CI and `build.sh`), Playwright 1.62.0, Node 22.
- **`./book/build.sh`:** builds in 1 min 33 s (wasm release). `sources.py` render and check: 2,151 sources ok. Warnings:
  - mdbook-katex was built against mdBook 0.5.3 (harmless so far);
  - "search index is very large": 12.5 MB, mostly the 12,900-line sources appendix;
  - before the fix in section 7, three "unclosed HTML tag `<id>`" warnings from MULTIS notes, which also hid the text.
- **Built size:** 44 MB. Of that, `searchindex` is 12 MB, `labs/` 12 MB and `print.html` 8.3 MB.
- **Links:** 95 pages. 0 broken internal links, anchors or image and script sources. 76 external hosts (doi.org 1,949). The 19 links to `proofs/Kenoma/*.lean` at `github.com/MrScripty/Kenoma/blob/main/` are 404 until the branch is on `main`; all 19 files exist on the branch.
- **Labcheck:** 109 laboratories, 0 failed (run twice, before and after section 7's changes).
- **Other CI steps run here:**
  - `sources.py check` ok;
  - `decimate_bones.py --check` **fails** (blocker 1);
  - `arm_builder --check` passes (section 8);
  - tests, see blocker 1;
  - clippy is recorded clean in the latest ledger entries.
- **No Lean step** in `book.yml`, although the proofs appendix lists the claims, and the Lean files' mirrored tests are among those run.

**Proposed workflow changes (not made):**
- P1. Publish from a job that needs only the book build and labcheck. Run tests and measurement comparisons in a separate job whose failures are reported but do not stop publishing.
- P2. Drop the ulna from `tools/meshes/decimate_bones.py` (`BONES`), or have the check skip outputs that no longer exist (a code change for the model lane).
- P3. Add a Lean job: `proofs/install_toolchain.sh`, then `proofs/check.sh`. Add `proofs/**` and `crates/arm_volume/**` to the trigger paths (`arm_builder` depends on `arm_volume`).
- P4. Consider `arm_builder -- --volume --check` for `tissue-volume.json`.
- P5. In `build.sh`, build the wasm with `--remap-path-prefix` (for `$HOME` and the repository root), so that local builds carry no home paths.
- P6. Shrink the search index: `[output.html.search.chapter] "appendix/sources.md" = { enable = false }`.
- P7. Ship a notice file for the Rust crates compiled into the wasm (`cargo about`, or a list with the licence texts), since MIT asks for its notice with every copy.
- P8. Either pin mdBook 0.5.3 to match mdbook-katex 0.10.0, or accept the warning.
- P9. Measure the job's time on a 4-core runner against `timeout-minutes: 120`.

## 5. Merge path to main

- `origin/main` is `66e76ca0` (2026-10-21). The local `main` ref is stale at `277b7683`.
- The branch is **1,176 commits ahead and 0 behind** `origin/main`, so the merge is a fast-forward and cannot conflict.
- The diff is 1,960 files and +1,936,715 / −233 lines. Shared files that change: `Cargo.toml` (new workspace members), `README.md`, and the new `.github/workflows/book.yml`.

Steps for the owner (none taken here):
1. Decide blockers 2 and 3. For a rewrite, do it before the first push.
2. Have P1 and P2 made on the branch, and P3 if wanted, then re-run `./book/build.sh` and `node tools/labcheck/labcheck.mjs`.
3. Push `feature/accurate-arm-baseline` and open a pull request to `main`. CI runs `book.yml`, and `education.yml` too, because `Cargo.toml` and `Cargo.lock` change.
4. Merge (fast-forward or merge commit).
5. Check that the repository's Pages source is "GitHub Actions". Then start "Book and simulator" by hand on `main` with `publish` ticked.
6. Retire or keep `publish-preserved-book.yml`: a later run of it would put the education book back.

## 6. Wikipedia citations

None. No registry entry, chapter, data file or test cites Wikipedia; `wikipedia-contact-mechanics-sphere` was replaced by `bower-solids-contact` on 2026-11-16 (I20). The only Wikipedia links in tracked files are in third-party files: three.js's code comments and the DBCLS archive's own README page (`models/atlas/bodyparts3d/sources/README_e.html`).

## 7. Changes made

- Registry credit fields:
  - `multis-simtk`: `credit_for` now covers all its uses and the funding acknowledgement that `acknowledgements.txt` asks for. A new `credit` field gives the copyright line, which also shows in the closed credits block of the bone-bending laboratory.
  - New `credit_to` and `credit_for` on `openarm_simtk`, `hong2021`, `kolz2021data`, `vanbeesel2025`, `veeger2024-4tu` and `shimawaki2019`.
  - All of these are rendered into `book/src/appendix/credits.md`.
- Registry notes: `<id>` placeholders became `{id}` in `multis-simtk` and one `arm-muscle-geometry.toml` entry. This removes the HTML warnings and the hidden text.
- `book/src/appendix/data.md`:
  - the vessel and laboratory surfaces;
  - a new section "Open imaging, kinematics and dissection data";
  - the arm model's other files;
  - the measurement prefixes `i_` to `l_` and `subjects/`;
  - the OpenSim licence evidence;
  - a row for the Rust libraries in the WebAssembly.

## 8. Checks

- `./book/build.sh`: built, with the warnings in section 4.
- `node tools/labcheck/labcheck.mjs`: 109 passed, 0 failed.
- `python3 tools/book/sources.py check`: 2,151 ok, with and without the local `extra-citations`.
- `python3 tools/meshes/decimate_bones.py --check`: **failed** (blocker 1).
- `cargo run -p arm_builder -- --check`: passed (exit 0; 12 min 40 s in the debug profile as CI runs it, 3 min 10 s of that compiling, `-j 4`, CPU limit 45 W).
- The workspace tests were not run. This audit changed no code, and the ledger's latest runs record 30 to 34 known failures (blocker 1).
