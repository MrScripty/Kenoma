# R22a: own-mesh pipeline prototype

Scripts behind `docs/plans/accurate-arm-baseline/reports/r22a-own-mesh-pipeline.md` section 5.
numpy is needed (the round used `.tools/opensim-env/bin/python3`, already installed); run with
`python3 -I`. Nothing was installed or downloaded for this round.

- `tew_prototype.py <repo root> <ct dir> [donor ...]`: the distal humerus's transepicondylar width
  (TEW) on MULTIS in vitro CT (donors 005-007, CC BY 4.0, `multis-simtk`, `schimmoeller2020`),
  measured the same way on the BodyParts3D 4.0 humerus (FJ3368), beside `murray2000`'s seven
  cadaver arms. `<ct dir>` holds joint round 6's elbow slabs and labels
  (`../jr6/run_multis.sh` fetches them by HTTP range requests; the round read the main checkout's
  git-ignored `local/research-data/multis-ct/`). Prints each input's sha256 first. About 5 s.
- `out_tew.txt`: its printed result (byte-identical on a rerun).

Result: MULTIS 66.7, 70.5 and 53.7 mm (250 HU grown; 400 HU 66.3, 69.8, 53.0), mean 63.6 ± 8.8 mm
(n 3: M 65 y, M 55 y, F 55 y); atlas 63.7 mm (landmarks 63.8); murray2000 62.0 ± 5.3 mm (n 7).
