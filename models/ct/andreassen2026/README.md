# Andreassen 2026: wrist bones and 4-D CT carpal kinematics (CC BY 4.0)

Three healthy right wrists from Mayo Clinic (participant 1, F 39 y; 2, M 38 y; 3, F 29 y), registry id `andreassen2026data`. Licence and attribution: `LICENSE-AND-ATTRIBUTION.md`. Every file and its sha256: `manifest.json`.

- `original/Data/Participant_N_R/Geometries/Smoothed/`: static-CT bone surfaces (binary STL, mm) of the eight carpal bones, the radius and the ulna, as the authors remeshed them; and, since hand stage H2, of the 19 digit bones: metacarpals `Mc1`–`Mc5`, proximal phalanges `Fp1`–`Fp5`, middle phalanges `Sp2`–`Sp5`, distal phalanges `Tp1`–`Tp5` (copied by `tools/research/hand2/copy_digit_meshes.py`).
- `original/Data/Participant_N_R/Kinematics/{Unresisted,Resisted}/`: 4×4 transforms (15 frames, 66 ms apart) that place each tracked bone's static mesh in the radius frame (+x ulnar, +y volar, +z distal). Tracked: capitate, scaphoid, lunate, trapezium, trapezoid (and the first two metacarpals in some trials). Motions: participant 1 radial–ulnar deviation, 2 grip, 3 flexion–extension.
- `sources/`: the record's README and the CC BY 4.0 legal code.

Participant 3's trapezium and trapezoid files carry each other's names; read them through `tools/research/r19a/r19a_lib.py`, which corrects it.

Used by: `tools/research/r19a/` (report `docs/plans/accurate-arm-baseline/reports/r19a-carpal-kinematics.md`), `tools/research/carpus1/` (report `reports/carpus-round1.md`), `tools/research/r22c/` (report `reports/r22c-hand-h2.md`) and `tools/research/hand2/` (report `reports/hand-h2-build.md`), which derives the digit joint table `models/ct/andreassen2026/digit_joints_h2.json`. The rest of the archive (raw meshes, videos) is fetched with `tools/research/r19a/r19a_fetch.py` into the git-ignored `local/research-data/andreassen2026/`.
