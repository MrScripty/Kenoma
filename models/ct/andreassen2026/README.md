# Andreassen 2026: wrist bones and 4-D CT carpal kinematics (CC BY 4.0)

Three healthy right wrists from Mayo Clinic (participant 1, F 39 y; 2, M 38 y; 3, F 29 y), registry id `andreassen2026data`. Licence and attribution: `LICENSE-AND-ATTRIBUTION.md`. Every file used and its sha256: `manifest.json`.

**The data files are not in the repository.** Since 2026-11-28 the project commits third-party meshes and data only when the model's code reads them directly (owner's rule). The simulator reads only the tables derived here, `digit_joints_h2.json` and `thumb_cmc_on_atlas_trapezium.json`; the meshes and transforms are read only by research scripts, so they are kept in the git-ignored `local/research-data/andreassen2026/`. Fetch and check them once with

    python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026
    python3 -I tools/research/carpus1/andreassen_manifest.py      # every file against manifest.json

The fetch script downloads the Zenodo archive, checks its md5 and sha256, and extracts into `extracted/`:

- `extracted/Data/Participant_N_R/Geometries/Smoothed/`: static-CT bone surfaces (binary STL, mm) of the eight carpal bones, the radius and the ulna, as the authors remeshed them; and, since hand stage H2, of the 19 digit bones: metacarpals `Mc1`–`Mc5`, proximal phalanges `Fp1`–`Fp5`, middle phalanges `Sp2`–`Sp5`, distal phalanges `Tp1`–`Tp5`.
- `extracted/Data/Participant_N_R/Kinematics/{Unresisted,Resisted}/`: 4×4 transforms (15 frames, 66 ms apart) that place each tracked bone's static mesh in the radius frame (+x ulnar, +y volar, +z distal). Tracked: capitate, scaphoid, lunate, trapezium, trapezoid (and the first two metacarpals in some trials). Motions: participant 1 radial–ulnar deviation, 2 grip, 3 flexion–extension.

In this folder:

- `digit_joints_h2.json`: the digit joint table derived from the meshes by `tools/research/hand2/digit_joints.py` (read by `arm_builder` and the tests);
- `thumb_cmc_on_atlas_trapezium.json` (hand H2i): crisco2015's trapezial frame and thumb CMC axes laid on each CT trapezium and carried onto the atlas trapezium by registering the CT bone onto it, written by `tools/research/h2i/h2i_cmc_axes.py --write` (read by `arm_builder`);
- `manifest.json`: the 128 files the scripts read, with bytes and sha256 (also in `tools/research/r19a/r19a_inputs.py`);
- `sources/`: the record's README (the licence evidence) and the CC BY 4.0 legal code.

Participant 3's trapezium and trapezoid files carry each other's names; read them through `tools/research/r19a/r19a_lib.py`, which corrects it. The readers look in the data directory they are given, then in `local/research-data/andreassen2026/` (found from a worktree too, or set `KENOMA_LOCAL`), and stop with the fetch command if the files are missing.

Used by: `tools/research/r19a/` (report `docs/plans/accurate-arm-baseline/reports/r19a-carpal-kinematics.md`), `tools/research/carpus1/` (report `reports/carpus-round1.md`), `tools/research/r22c/` (report `reports/r22c-hand-h2.md`), `tools/research/hand2/` (report `reports/hand-h2-build.md`), `tools/research/h2i/` (report `reports/hand-h2i.md`) and the joint rounds' scripts (`jr11`–`jr19`). The rest of the archive (raw meshes, videos) is fetched by the same script.
