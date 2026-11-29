# Publish preparation, 2026-11-28

This lane carries out the owner's publishing decisions of 2026-11-28 on top of the audit
`publish-readiness-2026-11-28.md`. All of its work is in local commits on the branch
`worktree-agent-aac54fabc5cb76ea1`. It has not pushed anything, rewritten any shared history or
changed anything on GitHub. The rewrite was tested only on throwaway clones under `/tmp`.

Section 8 gives the steps for the lead, in order.

## 1. What changed

| Task | Result |
|---|---|
| Workflow P1–P9 | Done (section 2). `decimate_bones.py --check` and `arm_builder --volume --check` pass locally. The Lean job has not yet run on a hosted runner. |
| Education deploys | Removed. `education.yml` and `publish-preserved-book.yml` build and check, and deploy nothing. |
| README | Gives the book's Pages address and says that `education/` is kept unpublished. The poser's instructions are restored. |
| Third-party data in the tree | Audited (section 3). 132 files moved to `local/`. The scripts that use them read them from `local/` and stop with the fetch command if they are missing. |
| History | Audited (section 4). 147 paths are listed in `tools/publish/rewrite-paths.txt`. `tools/publish/rewrite.sh` was tested: 64 s, and every check passed. |
| Privacy | 18 files were edited to remove the owner's home paths (section 5). No tracked file outside `education/` contains the owner's user name. |

## 2. The Pages workflow (`.github/workflows/book.yml`)

- **P1.** The workflow now has three jobs.
  - `book` installs the tools, runs `./book/build.sh` (which includes `sources.py check`), then runs labcheck. It uploads the Pages artifact. The `deploy` job `needs: book` and nothing else.
  - `checks` runs the following steps. Each runs even when an earlier one failed, so a single run reports every check:
    - `sources.py check`;
    - `arm_builder --check`;
    - `arm_builder --volume --check`;
    - `decimate_bones.py --check`;
    - clippy;
    - the tests, with `arm_volume` now among them.

    The test step is `continue-on-error`, because tests that compare the model with measurements fail by design. The job summary lists every `test result` line and every failing test, and the full output is kept as an artifact. The job goes red only when a step other than the tests fails: the builder, the volume, the decimation, clippy or the registry. None of these blocks publishing.
  - `proofs` runs `proofs/install_toolchain.sh` and then `proofs/check.sh` (P3).
- **P2.** `python3 tools/meshes/decimate_bones.py --check` passes: exit 0, 29 arm surfaces and 4 muscles, all equal.
- **P3.** The `proofs` job is new. `proofs/**`, `crates/arm_volume/**` and `browser/simple-graph/vendor/**` were added to the trigger paths. **Not yet run on a runner.** The job relies on `tar --zstd` and `curl`, which the `ubuntu-24.04` image has, and on mathlib's prebuilt cache.
- **P4.** `cargo run -p arm_builder -- --volume --check` passes: exit 0, 166 s including a 2 min 40 s debug compile, `-j 4`, 45 W.
- **P5.** `book/build.sh` now remaps the home directory, the cargo home and the checkout, in that order, to `/home`, `/cargo` and `/kenoma`.
  - The flags go through `CARGO_ENCODED_RUSTFLAGS`, because the checkout path contains a space. A plain `RUSTFLAGS` would split it.
  - In the local build's `biomech_wasm_bg.wasm`, `/home/<user>`, `/media/<user>` and the checkout path no longer occur. The only remaining home-like string is `/home/.rustup/...`, which is the remapped toolchain path.
- **P6.** `book.toml` excludes `appendix/sources.md` from the search index. The index shrank from 12.5 MB to 9.1 MB. The rest of the index is the 53 chapters.
- **P7.** `tools/book/wasm_notices.py` writes `labs/pkg/THIRD-PARTY-NOTICES.txt` at every build. It uses only the standard library and installs nothing.
  - It walks `cargo metadata --locked --filter-platform wasm32-unknown-unknown` from `biomech_wasm`, following normal dependency edges. Proc-macro crates are included.
  - For each crate it copies, word for word, the `LICENSE*`, `COPYING*`, `NOTICE*` and `COPYRIGHT*` files the crate ships, from the registry sources that cargo has already downloaded.
  - The result covers 46 crates, every one of which ships a licence file, in 150 KB. A text that repeats an earlier one word for word is printed only once.
  - The data appendix links to it, and the README mentions it.
- **P8.** CI now pins mdBook 0.5.3, the release that mdbook-katex 0.10.0 is built against (its `mdbook-preprocessor 0.5.3` dependency).
  - With 0.5.3, installed into a temporary root, the book builds without the version warning.
  - The output differs from 0.5.4's only in the hashed asset names.
  - Labcheck on that build: 112 laboratories, 0 failed.
  - The shared `.tools/` still has 0.5.4, which works with the warning. The README now recommends 0.5.3.
- **P9.** Each job has its own timeout: `book` 60 min, `checks` 180, `proofs` 45 and `deploy` 15. These are estimates, not measurements on a runner.
  - Locally, the wasm release build takes about 1 min, `arm_builder --check` about 13 min in the debug profile and the tests about 7 min on 24 cores.
  - The hosted runner has 4 cores, and the book job also builds three tools from source.
  - After the first run on the PR, the lead should set the timeouts from that run's times.
- **Other changes.**
  - Concurrency is grouped by ref and event, so a push never cancels a publishing run.
  - `CARGO_INCREMENTAL=0` is set.
  - The book job no longer installs clippy.

**Education deploys.**
- `education.yml` no longer has the `publish` input, the "Prepare Pages artifact" step or the `deploy` job. Its build and check jobs are unchanged. The education tests that read this file still pass (`tests.test_research_workspace`, `WorkflowControls`: 6 tests OK).
- `publish-preserved-book.yml` is renamed to "Check preserved Kenoma book". It no longer has the push trigger, the Pages permissions or environment, or the upload and deploy steps. It keeps its verify-and-assemble step, run by hand.

## 3. Third-party data in the tracked tree

"Code reads it" means the crates read it, not research scripts.

| Path | What | Licence | Code reads it? | Action |
|---|---|---|---|---|
| `models/atlas/bodyparts3d/original/release4.0_isa_obj99/` (138 OBJ) | BodyParts3D 4.0 meshes | CC BY 4.0 | yes (`arm_builder`, `arm_volume`, `biomech_arm::bone_surfaces`) | keep |
| `models/atlas/bodyparts3d/vessels_interim/` (18 OBJ, manifest, centre lines) | BodyParts3D 4.0, repaired | CC BY 4.0 | yes (`arm_volume`, `biomech_arm::veins`) | keep |
| `crates/biomech_labs/assets/{arm,muscles,bones}/` (35 OBJ) | BodyParts3D 4.0, copied or reduced | CC BY 4.0 | yes (the laboratories) | keep |
| `models/arm/bones/ulna.obj` | built from the atlas | CC BY 4.0 (adaptation) | yes | keep |
| `models/atlas/bodyparts3d/sources/*.txt` (6 part lists), `cc-by-4.0-legalcode.txt` | the release's part lists; licence text | CC BY 4.0 | no; the atlas pipeline's `selection.py` reads the lists | keep (judged: part of the BodyParts3D data set, and `selection.json`, which the builder reads, derives from them) |
| `models/atlas/bodyparts3d/sources/README_e.html`, `release_4.0_e.html`, `coordinate_system.png` | saved DBCLS release-directory pages and figure | CC BY 4.0 | no | **moved** to `local/research-data/bodyparts3d-4.0-documents/` (sha256s match `audit/source_document_pins.json`); `fetch_indexes.py` now writes them there |
| `models/atlas/bodyparts3d/audit/*.bin` (4) | the archives' ZIP central directories | DBCLS archive metadata | no; `verify_full_archive.py` reads them | keep (judged: provenance metadata, not data) |
| `models/ct/andreassen2026/original/` (128: 87 STL, 41 CSV) | Andreassen 2026 CT meshes and 4-D CT transforms | CC BY 4.0 | no (research scripts only) | **moved**: identical to `local/research-data/andreassen2026/extracted/` (128 of 128 against `manifest.json`) |
| `models/ct/andreassen2026/{README.md, LICENSE-AND-ATTRIBUTION.md, manifest.json, sources/}` | the record's README, licence text, our manifest | CC BY 4.0 | – | keep (owner); the manifest's paths are now `extracted/...` |
| `models/ct/andreassen2026/digit_joints_h2.json` | derived table | CC BY 4.0 (adaptation) | yes (`arm_builder::hand`, `hand_h2` test) | keep |
| `tools/research/refit/d005_axis.png` | **MRI slice** (MULTIS donor 005, T1) with rays drawn | CC BY 4.0 | no | **moved** to `local/research-data/multis-mri-refit/` (sha256 in the refit README) |
| `models/imaging/multis-invitro/bones/` (27 PLY), `shape/` (7) | our own segmentations of MULTIS CT, and the shape model | CC BY 4.0 (adaptation) | yes (`bone_shape`, `biomech_arm` bone strain, the bone-bending laboratory) | keep (owner) |
| `reference/opensim/arm26*/` | our OpenSim runs on Arm26 | CC BY 3.0 (model) | yes (tests) | keep (owner) |
| `reference/opensim/licence-evidence/` (13 texts, SHA256SUMS) | licence statements from SimTK pages, as text | licence texts | no | keep (judged: licence evidence, not data) |
| `reference/measurements/`, `reference/joints/` | values from the literature, row by row | per row (audit, section 2) | yes (tests) | keep: derived values and cited facts |
| `browser/simple-graph/vendor/` (three.js, sql.js), `book/src/vendor/katex/` | libraries | MIT, licence files shipped | yes | keep |
| `crates/kenoma_desktop/assets/fonts/DejaVuSans.ttf` | font | Bitstream Vera, licence beside it | yes | keep |
| `education/` | the earlier book | already public on `main` | – | out of scope (section 7) |

How the moved files are reached:
- **`tools/research/local_root.py` (new)** finds `local/` from the main checkout or from any worktree, by reading the worktree's `.git` file. `$KENOMA_LOCAL` overrides it.
- **Andreassen data.**
  - `r19a_lib._checked` looks in the given data directory and then in `local/research-data/andreassen2026/`, in each case under `extracted/` and then `original/`. If the file is in neither place, it stops with the fetch command. Every script that reads through it keeps working unchanged: r19a, r22c, hand2, carpus1, jr11–jr19, r24a and r24b.
  - `jr18/ct_gaps.py` and `carpus1/andreassen_manifest.py` read the local copy directly, with the same error.
  - `hand2/copy_digit_meshes.py` is deleted. Its only job was copying meshes into the tree.
  - Tested from this worktree: `andreassen_manifest.py` (128 of 128 match), `hand2/digit_joints.py` ("digit_joints_h2.json matches"), and `ct_gaps.mesh()`. With `KENOMA_LOCAL` pointed at an empty path, both the library and the manifest script give the clear error.
- **The fetch script** `tools/research/r19a/r19a_fetch.py` and the sha256 manifests (`manifest.json`, `r19a_inputs.py`) stay in git.
- **`.gitignore`** now ignores scan formats (`*.nii`, `*.nii.gz`, `*.dcm`, `*.nrrd`, `*.mha`, `*.mhd`, `*.npy`) and `tools/research/refit/*.png`.
- **Edited to match:** the README and licence files of Andreassen and of the atlas, the `r19a`, `r22c` and refit READMEs, `digit_joints.py`'s docstring, the data appendix's Andreassen row, and the atlas `manifest.json`'s two document paths, together with `build_manifest.py`, which writes them.

## 4. History between `origin/main` and the branch

`origin/main` is `66e76ca0`, and no listed path is on it. The branch history was scanned with `git log -m --name-only` over every path. It contains 2,658 paths, of which 414 are no longer tracked (401 of them under `_staging/`).

What must not become public (147 paths in `tools/publish/rewrite-paths.txt`):

1. **DBCLS** (15 paths):
   - the terms-of-use PDF;
   - the archive's saved pages (description, download, licence in English and Japanese, update);
   - the original site's download and licence pages;
   - the CC BY-SA 2.1 Japan deed page;
   - the release directory's README, release note and figure, both under `models/_staging/` and under the later `models/atlas/bodyparts3d/sources/`.
2. **OpenSim model files that no code reads** (3): `das3.osim`, its `UPSTREAM_README.md`, and `ThoracoscapularShoulderModel.osim`, all under `reference/_staging/opensim/models/`.
   - Kept, as allowed: the licence texts, `SOURCE.txt` and `SHA256SUMS` beside them, and the derived `arm26*.osim` (Arm26 stays, by the owner's decision).
3. **The MRI slice** `tools/research/refit/d005_axis.png` (1). There are no other MRI, CT or X-ray images, volumes or slices in the history. Every image, volume and archive extension was checked. The remaining PNGs are app screenshots in `docs/`.
4. **The Andreassen originals** (128).

Checked and not listed:
- the other files under `_staging/`, which are earlier copies of the tracked atlas, OpenSim tables and our measurement tables;
- BodyParts3D OBJs (owner: keep);
- no `local/`, `extra-citations` or OpenStax path ever entered the history.

**`tools/publish/rewrite.sh`** uses `git filter-branch --index-filter 'git rm -q -r --cached --ignore-unmatch --pathspec-from-file=…'` with `GIT_LITERAL_PATHSPECS=1`. It is restricted to `refs/heads/<branch> ^<base>`, so it never touches a commit of `main`.

Before the rewrite it refuses to run if:
- the working tree is dirty;
- the base is not an ancestor of the branch;
- a listed path exists in the base;
- any commit after the base was made on GitHub. This means a stale base: the local `main` ref is `277b7683`, which is stale.

After the rewrite it checks:
1. the commit count, and every author, committer, date and message;
2. every new commit against its original, paired in topological order: they may differ only at listed paths;
3. that no listed path remains after the base;
4. that no blob ever stored at a listed path is reachable from the new tip under any name, unless `main` already publishes the same bytes (reported as a note);
5. that the final tree differs from the original only by deletions of listed paths.

The original tip is kept as `refs/kenoma-rewrite-original/heads/<branch>`.

**Test.** The test used `git clone --no-local --bare <main checkout> /tmp/kenoma-pp-rt` and ran on this lane's branch, which is the feature branch plus this lane, merged at `4e8b8604`.
- 1,434 commits after the base. 144 blob versions (21.8 MB) were stored at listed paths.
- The rewrite took 57 s, and the whole script 64 s wall (max RSS 66 MB, 45 W). The result was `86e41da1` on two separate runs, so it is deterministic.
- All five checks passed. The final tree is identical: `git diff` between the old and new tips is empty, because this lane already removed the files from the tip.
- An independent check of the rewritten history found 0 listed paths in `git log -m --name-only`.
- Negative controls:
  - a list containing `README.md` (a file on main) was refused;
  - `--base 277b7683` was refused (it would rewrite `66e76ca0`, the GitHub merge of PR #18).
- **Note from check 4.** Three removed blobs are already public on `main`, under `education/data/elbow-v1/sources/` as `bodyparts_README.html`, `bodyparts_coordinate_system.png` and `bodyparts_release_4.0.html`. Section 7 has the question this raises.
- Every one of the 147 removed blob versions has a byte-identical copy in `local/`. They are in `research-data/andreassen2026/`, `bodyparts3d-4.0-documents/`, `multis-mri-refit/` and `staging-2026-11-18/`, so the rewrite loses nothing.
- **Signatures.** The branch's commits carry SSH signatures, and `filter-branch` drops them: every rewritten commit is unsigned. If the repository requires signed commits, the push will be refused. Re-signing would need a rebase with `--exec 'git commit --amend --no-edit -S'` instead.

## 5. Privacy

- The owner's home paths were replaced with `<main checkout>`, `<worktree>`, `<session scratchpad>`, "the owner's downloads folder" and "the repository disk". They occurred in the following files:
  - `data-requests.md` and `execution-ledger.md` (one disk name);
  - the reports `p6-stress-display`, `publish-readiness-2026-11-28`, `r12-synthesis`, `r12b-membranes-tendons-contact`, `r18h-elbow-followups` and `r22a-own-mesh-pipeline`;
  - the plans `biomechanical-simulation-plan`, `implementation-plan` and `procedural-skin-graph-plan`, which are already on `main`;
  - eight research output logs (`jr13`, `jr15` ×2, `jr16`, `jr17`, `jr18`, `jr19` ×2).
- After merging the latest feature branch, a search for the owner's user name finds nothing outside `education/`.
- No new file contains an e-mail address.
- **Older history still contains these paths.** They are in earlier versions of the same documents, and the index-filter rewrite does not change file contents. They are paths, not secrets; changing them would need a `--tree-filter` or blob rewrite. This is noted, not done.

## 6. Checks

| Check | Result |
|---|---|
| `./book/build.sh` | Passes after the merge. 2,425 sources ok. With 0.5.4 the only warning is the mdbook-katex version, which disappears with 0.5.3. |
| `node tools/labcheck/labcheck.mjs` | 112 laboratories, 0 failed. Run on the 0.5.3 build and on the final 0.5.4 build. |
| `python3 tools/book/sources.py check` | 2,417 ok (inside the build). |
| `decimate_bones.py --check` | Passes. |
| `arm_builder --volume --check` | Passes. |
| `arm_builder --check`, workspace tests, clippy | Not run: this lane changed no model code (brief). |
| `proofs/check.sh` | Not run: proofs untouched. The new CI job is untested on a runner. |
| Workflow YAML | All four files parse. `education` tests that read `education.yml`: 6 OK. |

## 7. Questions for the owner

1. **The DBCLS pages already on `main`.**
   - `education/data/elbow-v1/sources/` has been public since October. It holds `bodyparts_README.html`, `bodyparts_license.html`, `bodyparts_release_4.0.html`, `bodyparts_coordinate_system.png` and `arm26.osim`.
   - The rewrite cannot reach them: they are in `main`'s history.
   - Should they also be removed from `main`'s tree in this pull request? The decision so far keeps `education/` as it is.
2. **Signatures.** Is pushing unsigned rewritten commits acceptable? See section 4.

## 8. Steps for the lead

Run these only after the running lanes (joint round 20, hand H2h) have finished and been merged into `feature/accurate-arm-baseline`, together with this lane.

**A. Before rewriting**, in the main checkout:

```sh
git ls-files models/ct/andreassen2026/original tools/research/refit/d005_axis.png   # must print nothing
git grep -n -i "$(id -un)" -- ':!education'                                        # the owner's user name: must print nothing
git grep -l -e '/media/' -e '/home/' -- ':!education' | head                       # review any new ones
base=$(git ls-remote origin refs/heads/main | cut -f1)                             # expect 66e76ca0d456…
```

If a lane added a new scan, third-party file or path to remove, append it to `tools/publish/rewrite-paths.txt`, remove it from the tip and commit.

**B. Rewrite in a throwaway bare clone** (about 1 min):

```sh
git clone --no-local --bare "<main checkout>" /tmp/kenoma-rewrite
tools/publish/rewrite.sh --repo /tmp/kenoma-rewrite --branch feature/accurate-arm-baseline --base "$base"
```

Expect "checks 1-5 passed" and the three notes on `education/` blobs. Any `FAILED` line stops the procedure.

**C. Push only the rewritten branch, from the clone:**

```sh
git -C /tmp/kenoma-rewrite push "$(git remote get-url origin)" \
    refs/heads/feature/accurate-arm-baseline:refs/heads/feature/accurate-arm-baseline
```

Never push from the main checkout before step D. Its `worktree-agent-*` branches and the old `feature/accurate-arm-baseline` still carry the removed files.

**D. Move the main checkout onto the rewritten history:**

```sh
git fetch origin feature/accurate-arm-baseline
old=$(git rev-parse feature/accurate-arm-baseline)
git branch -f feature/accurate-arm-baseline origin/feature/accurate-arm-baseline   # if the branch is checked out: git reset --keep origin/feature/accurate-arm-baseline
```

- Any later lane branch made from the old history is carried over with `git rebase --onto feature/accurate-arm-baseline "$old" <lane-branch>`. Never merge it: a merge would bring the removed blobs back.
- Before any later push, `git merge-base --is-ancestor "$old" feature/accurate-arm-baseline` must fail (exit 1).

**E. Open the pull request:**

```sh
gh pr create --base main --head feature/accurate-arm-baseline \
  --title "Accurate arm baseline: the simulator, the book and its laboratories"
```

- CI runs `book.yml` (book, checks, proofs) and `education.yml`, which runs because `Cargo.toml`, `Cargo.lock` and `README.md` change.
- In `checks`, measured-comparison failures show in the test step's summary and do not fail the job.
- If `proofs` or a timeout fails on the first run, fix it on the branch before merging.

**F. Merge.** The branch is 0 behind `main`, so either works:
- `gh pr merge --merge`;
- a fast-forward, with `git push origin feature/accurate-arm-baseline:main` from the main checkout after step D.

Do not use "Rebase and merge" or "Squash": they rewrite the commits again.

**G. Publish:**

```sh
gh api repos/MrScripty/Kenoma/pages --jq .build_type    # must be "workflow" (Settings → Pages → Source: GitHub Actions)
gh workflow run book.yml --ref main -f publish=true
gh run watch
```

Then check the following:
- https://mrscripty.github.io/Kenoma/ shows "Kenoma: Mechanics of the Moving Arm".
- A laboratory runs.
- `https://mrscripty.github.io/Kenoma/labs/pkg/THIRD-PARTY-NOTICES.txt` is served.
- The 19 `proofs/Kenoma/*.lean` links now resolve on `main`.

The education workflows can no longer overwrite the site.

**H. Afterwards.** Delete `/tmp/kenoma-rewrite`. The old objects stay in the local repository (in the reflog and the worktree branches), but they are never pushed as long as old-history branches are not pushed.

## 9. Files

- `.github/workflows/book.yml`, `education.yml`, `publish-preserved-book.yml`
- `book/build.sh`, `book/book.toml`, `book/src/appendix/data.md`, `tools/book/wasm_notices.py`
- `README.md`
- `tools/publish/rewrite-paths.txt`, `tools/publish/rewrite.sh`
- `tools/research/local_root.py`, `tools/research/r19a/r19a_lib.py`, `tools/research/jr18/ct_gaps.py`, `tools/research/carpus1/andreassen_manifest.py`; `tools/research/hand2/copy_digit_meshes.py` deleted
- `models/ct/andreassen2026/{README.md, LICENSE-AND-ATTRIBUTION.md, manifest.json}`; `models/atlas/bodyparts3d/{LICENSE-AND-ATTRIBUTION.md, manifest.json}`; `models/atlas/scripts/{bp3d_common,fetch_indexes,build_manifest}.py`
- `.gitignore`; the 18 files of section 5; `complete-arm-roadmap.md` (two rules)
