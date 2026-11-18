# Anatomy atlas

Surface meshes of the right upper limb and shoulder girdle from the
BodyParts3D atlas, release 4.0 (Database Center for Life Science), licensed
CC BY 4.0. The exact terms and the required attribution are in
`bodyparts3d/LICENSE-AND-ATTRIBUTION.md`.

- `bodyparts3d/original/release4.0_isa_obj99/` — 138 OBJ files, byte for byte
  as distributed (bones, muscles, the forearm interosseous membrane and the
  wrist flexor retinaculum). Units are millimetres; x is the subject's left,
  y posterior, z up.
- `bodyparts3d/vessels_interim/` — 15 arm arteries and veins of release 4.0,
  repaired into closed surfaces (and the cephalic vein resized to its measured
  calibre) by `tools/meshes/repair_bp3d_vessels.py`, with their own manifest
  and centrelines. Interim geometry, CC BY 4.0; see
  `docs/plans/accurate-arm-baseline/reports/vessels-geometry-interim.md`.
- `bodyparts3d/manifest.json` — every file's atlas id, anatomical name,
  size, hash, triangle count and bounds. It also lists the denser release 3.0
  files by id, hash and size; the files themselves are not stored here (see
  below).
- `bodyparts3d/quality.csv`, `interpenetration_release4.0_isa_obj99.csv`,
  `joint_gaps.json`, `landmarks.json` — mesh quality, overlaps between
  neighbouring structures in the atlas pose, joint spaces, and bony landmarks.
- `bodyparts3d/sources/`, `bodyparts3d/audit/` — the atlas's own
  documentation and the download records.
- `scripts/` — the scripts that fetched and analysed the files.

The atlas contains no ligaments, articular cartilage, joint capsules or
separate tendons; tendons are fused into the muscle surfaces. The full
account is in
`docs/plans/accurate-arm-baseline/reports/r4-atlas-geometry.md`.

## Release 4.0 only

The model is built from release 4.0, under CC BY 4.0, and from nothing else.
Release 3.0 is not used by the model and is never distributed. Its README
states CC BY-SA 2.1 Japan, a share-alike licence, so it is treated as such,
and Kenoma, licensed Apache-2.0, cannot carry a verbatim copy of it. The
repository owner decided (2026-11-16, issue I48): "We should move from
bodyparts3d 3.0 to 4.0 since it has a better license and drop the 3.0 data
from the repo, including rewriting the commit history. We can store it local
as gitignored for comparison until we decide the data from 3.0 has no value."

So the release-3.0 meshes, its index and documentation files, its archive
directories, and the comparison outputs made from its meshes (the
registration against release 4.0 and its interpenetration table) are kept
only on the owner's machine, in the git-ignored folder
`local/bodyparts3d-release3/`, at the paths they had in the repository
(`local/bodyparts3d-release3/models/_staging/atlas/bodyparts3d/...` and
`local/bodyparts3d-release3/models/atlas/bodyparts3d/audit/*release3*`).
The scripts read and write release 3.0 only there (`scripts/bp3d_common.py`,
`RELEASE3_*`); the environment variable `KENOMA_LOCAL` names another folder
to use in place of `local/`, for example the main checkout's from a git
worktree. Without that folder the scripts skip the release-3.0 steps and say
so.

What stays committed about release 3.0 is what was derived from it, not the
data itself: its file ids in `selection.json` and `manifest.json` (with
hashes and sizes), its rows in `quality.csv`, the release-3.0 landmarks in
`landmarks.json` (each compared with release 4.0), and the download receipts
(URLs, sizes, hashes) in `audit/older_release_*.json`
(the policy is in `reference/sources/README.md`, "Sources kept only locally").
