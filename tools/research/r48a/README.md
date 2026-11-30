# R48a: the MULTIS ultrasound cine pilot (the membranous layer inside the arm's fat)

Scripts behind `docs/plans/accurate-arm-baseline/reports/r48a-multis-fat-layers-pilot.md`. Run from
the worktree root. `PY` is the main checkout's `.tools/seg-env/bin/python` (numpy, Pillow); every
script runs isolated (`-I`) and takes its paths as arguments.

**Data** (`multis-simtk`, `neumann2018`, CC BY 4.0; credit: MULTIS on SimTK, A. Erdemir and
colleagues). Owner-approved pilot of about 200 MB (2026-11-30). The cines are untrusted data in the
main checkout's git-ignored `local/research-data/r48a/cine/` (a new, empty directory at the fetch);
`manifest.tsv` lists each file's URL, bytes read and sha256 of those bytes. Only the first 15 MB of
each cine was read (an HTTP range request): the header and its first 142–179 frames, which hold
the unloaded frames and the whole loading ramp. **No video, frame or image is committed**; the
annotated PNGs stay in `local/research-data/r48a/annotated/`.

| Step | Script | Run | Output |
|---|---|---|---|
| choose the trials | `selection.tsv` (by hand: 8 subjects, 4 per sex, 12 trials) | — | — |
| plan (listed sizes) | `fetch_pilot.py plan selection.tsv plan.tsv` | `python3 -I` | `plan.tsv` |
| fetch (cap 200 MB, 15 MB per cine) | `fetch_pilot.py fetch plan.tsv <empty dir> manifest.tsv` | `python3 -I`, a few minutes | `manifest.tsv` (180.57 MB) |
| header of a cine | `dicom_lite.py <file.IMA>` | `python3 -I` | printed |
| frames to PNG (local only) | `cine.py info / png <file.IMA> <out dir> <frames>` | `PY -I` | local PNGs |
| the readers | `layers.py selection.tsv <cine dir> <local png dir> out/r48a_auto.csv` | `PY -I`, about 1 min | `out/r48a_auto.csv`, local PNGs |
| reader B (visual, judged) | by hand from the unmarked band crops | — | `out/r48a_reader_b.csv` |
| summary and table | `summary.py out/r48a_auto.csv out/r48a_reader_b.csv <cine dir> out/r48a_layers.csv` | `python3 -I` | `out/r48a_summary.txt`, `out/r48a_layers.csv` |

The cines are JPEG-baseline multi-frame DICOM with a filled basic offset table, so any single
frame can be fetched by a byte range (see the report's section 5).
