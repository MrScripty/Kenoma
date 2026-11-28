# Research round R22c: hand stage H2, reproducible "computed here" results

Every number that `docs/plans/accurate-arm-baseline/reports/r22c-hand-h2.md` marks "CT, computed here" or
"computed here" comes from one of the two scripts below. Each prints its values beside the frozen ones
(`ok` or `MISMATCH`), ends with a count, and exits with status 1 if anything differs. Standard library only.

    python3 -I tools/research/r19a/r19a_fetch.py local/research-data/andreassen2026                 # once, ~38 MB
    python3 -I tools/research/r22c/r22c_ct_hand.py local/research-data/andreassen2026               # ~11 s, 1,303 values
    python3 -I tools/research/r22c/r22c_arithmetic.py                                                # <1 s, 126 values

`--emit` rewrites the frozen tables (`r22c_expected_ct.py`, `r22c_expected_arith.py`); it was run once.

## Data

- Andreassen et al. 2026, Zenodo 10.5281/zenodo.18166549, **CC BY 4.0** (registry `andreassen2026data`). The
  digit bones (metacarpals `Mc1`–`Mc5`, proximal `Fp1`–`Fp5`, middle `Sp2`–`Sp5` and distal `Tp1`–`Tp5`
  phalanges) are in the archive but not in the committed subset `models/ct/andreassen2026/`; `r19a_fetch.py`
  extracts them to the git-ignored `local/research-data/andreassen2026/`. Every file is sha256-checked by
  `tools/research/r19a/r19a_lib.py` against `r19a_inputs.py` before it is read. Nothing in the archive is run.
- Three right hands from static CT (participant 1 F 39 y, 2 M 38 y, 3 F 29 y), hand flat, and the 4DCT
  transforms of the first (participants 2, 3) and second (participant 2) metacarpals.

## Scripts

| Script | Report sections |
|---|---|
| `r22c_lib.py` | shared: meshes, bone frames, sphere, circle, cylinder and quadric fits |
| `r22c_ct_hand.py` | 1.1–1.4: link lengths, joint centres and axes, head radii, the MCP cam, bases' concentricity, bony floors of the moment arms, scan posture, thumb CMC saddle, 4DCT metacarpal motion, bone volumes |
| `r22c_arithmetic.py` | 2–6: why H1 gives FDP:FDS 0.98, Holzbaur's per-finger compartments, Kursa's press by planar statics, Su's tenodesis slopes, Shi's passive MCP curves, intrinsic peak forces, capstan losses in a fist, validation targets in newtons |

The method of each CT measurement is in the docstring of `r22c_ct_hand.py`.
