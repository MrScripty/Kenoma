# Anatomy atlas

Surface meshes of the right upper limb and shoulder girdle from the
BodyParts3D atlas, release 4.0 (Database Center for Life Science), licensed
CC BY 4.0. The exact terms and the required attribution are in
`bodyparts3d/LICENSE-AND-ATTRIBUTION.md`.

- `bodyparts3d/original/release4.0_isa_obj99/` — 138 OBJ files, byte for byte
  as distributed (bones, muscles, the forearm interosseous membrane and the
  wrist flexor retinaculum). Units are millimetres; x is the subject's left,
  y posterior, z up.
- `bodyparts3d/manifest.json` — every file's atlas id, anatomical name,
  size, hash, triangle count and bounds. It also lists the denser release 3.0
  files, which are **not** stored here because that release's licence is
  unresolved.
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
