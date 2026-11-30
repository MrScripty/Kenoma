# R48b: the MULTIS cohort's rest and peak ultrasound frames (the membranous layer inside the arm's fat)

Scripts behind `docs/plans/accurate-arm-baseline/reports/r48b-multis-fat-layers-cohort.md`. Run from
the worktree root. `PY` is the main checkout's `.tools/seg-env/bin/python` (numpy, Pillow); every
script runs isolated (`-I`) and takes its paths as arguments. R48a's reader (`../r48a/layers.py`)
is loaded by path and used unchanged.

**Data** (`multis-simtk`, `neumann2018`, CC BY 4.0; credit: MULTIS on SimTK, A. Erdemir and
colleagues). Owner-approved (2026-11-30): the rest and peak frames of the whole in vivo cohort, about
0.12 GB, hard cap 0.15 GB; no loading ramps, no whole videos. Fetched by HTTP byte ranges from each
cine's DICOM basic offset table into the main checkout's git-ignored
`local/research-data/r48a/frames-cohort/` (a new, empty directory; R48a's `frames/` already held
its PNGs). `manifest.tsv` lists every request: URL, byte range, bytes and sha256. **107.46 MB in
total.** The thickness XMLs are R25b's local copies (`local/research-data/multis-invivo-indent-r25b/`),
not fetched again. **No video, frame or image is committed**; band crops for the visual readers stay in
`local/research-data/r48a/bands-r48b/` and `bands-r48b-2/`.

| Step | Script | Run | Output |
|---|---|---|---|
| choose trials and frames (offline) | `fetch_frames.py select tools/research/r25b/out/r25b_indent_trials.csv tools/research/r25b/out/r25b_subjects.csv <r25b in vivo dir> selection.tsv` | `python3 -I` | `selection.tsv` (379 trials, 95 subjects; rest1, rest2, peak) |
| fetch (cap 150 MB, resumable) | `fetch_frames.py fetch selection.tsv <empty dest> manifest.tsv` | `python3 -I`, about 10 min | listings, 8 KiB headers, 1,134 JPEG frames |
| reader A on every frame | `cohort_layers.py run selection.tsv <dest> <r25b in vivo dir> out/r48b_auto.csv` | `PY -I`, about 3 min | `out/r48b_auto.csv` |
| band crops for the visual readers (local only) | `cohort_layers.py crops selection.tsv <dest> <r25b in vivo dir> <local png dir> <trial> ...` | `PY -I` | local PNGs |
| reader B (visual, judged) | by hand, blind to reader A, on the random trials in `reader_b_sample.txt` (seeds 48, 4848, 484848) | — | `out/r48b_reader_b.csv` |
| reader C (visual, judged) | an independent agent, blind to A and B, on reader B's first 40 trials | — | `out/r48b_reader_c.csv` |
| classes, tables, summary | `summary.py out/r48b_auto.csv manifest.tsv ../r48a/out/r48a_auto.csv out/r48b_reader_b.csv out/r48b_trials.csv out/r48b_site.csv out/r48b_reader_c.csv` | `python3 -I` | `out/r48b_summary.txt`, `out/r48b_trials.csv` (per trial, with sex, age, BMI), `out/r48b_site.csv` |

`fetch_frames.py` refuses a non-empty destination, checks every range response (206, exact length),
checks each fragment's DICOM item tag and JPEG start, and stops before the planned total passes the
cap. The archive refused one request (HTTP 403, 282 bytes, transient) in each of the two runs; the
second run retried and resumed from the manifest.
