# The Brown carpal database (fetched 2026-11-29 for carpus round 6)

- Papers: `akhbari2019` (the expanded database; J Orthop Res 37:2661) and `moore2007` (the original; J Biomech 40:2537).
- Project: SimTK `carpal-database`, DOI 10.18735/50S1-5A30. Licence: MIT, "Copyright (c) 2019, Brown University." (SimTK labels it "MIT Use Agreement"; read 2026-11-18, `reference/sources/wrist-forearm-joints.toml`). The project page asks users to cite the work.
- File: `ManuscriptVersion_Carpal_Dataset.7z`, 523,941,999 bytes, sha256 `4657748b89718ac3d010a56f61ce9497c48c1f96c6b9c38c86a93c648cf83b0a`, from the authors' openly indexed directory `http://archive.simtk.org/bardiya/` (no login).
- Local copy (git-ignored): `local/research-data/brown-carpal-db/`, extracted by `fetch_brown.sh` into `extracted/ManuscriptVersion_Carpal_Dataset/{_Database,Kin_Database}` (about 3 GB).
- Layout read: `_Database/<Task>/<Age>/<Sex>/<ID>/`; per side `RightInfo`/`LeftInfo` (inertia: each bone's centroid, moments and axes; RCS: the radius coordinate system's axes and origin; volumes, mm³), `RightIV`/`LeftIV` (VRML 1 surfaces, mm), and one folder per position with fifteen 4 × 4 motions from the neutral scan (rad, uln, sca, lun, trq, pis, tpd, tpm, cap, ham, mc1–mc5), x' = R x + T. The ReadMe warns that the metacarpals' transforms are unreliable; they are not used.
- Used: `Orthog_Tasks` and `CombinedMotion_Tasks` (30 subjects, 15 women and 15 men; 60 wrists; 460 positions). Not used: `Functional_Tasks`, `CMC_Tasks`.
- Treat as untrusted data: `pisiform_kinematics.py` only parses numbers from it, run with `.tools/seg-env/bin/python3 -I`.
