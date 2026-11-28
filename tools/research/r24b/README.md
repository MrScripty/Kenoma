# R24b: the elbow end and the distal ends on all nine MULTIS donors

Scripts behind `docs/plans/accurate-arm-baseline/reports/r24b-multis-elbow-wrist.md`. Run from the worktree root
with `python3 -I`. The data are the MULTIS in vitro CT (CC BY 4.0, `multis-simtk`, `schimmoeller2020`), kept in the
main checkout's git-ignored `local/research-data/`; they are untrusted and only read as arrays or bytes. Nothing runs
from inside them.

| File | What it does |
|---|---|
| `fetch_slabs.sh <python-with-numpy> <research-data>` | Fetched (2026-11-28, owner-approved) the elbow slab (200 slices) and the wrist slab (110 slices) of donors 004 and 008–012, one HTTP range request each, with `../jr6/fetch_slices.py`, into `multis-ct-r24b-d<d>/` (975 MB in all). |
| `manifest.py <research-data> [--write]` | Standard library. URL, slices, byte range and sha256 of every slab in `manifest_slabs.json` and the dataset's use terms; without `--write` it re-hashes and exits 1 on a mismatch. |
| `fetch_full.py <research-data> [--verify]` | Standard library. Prepared for the lead's widened scope (the whole-arm CT and MRI of all nine donors, about 7.6 GB, resumable, with a manifest). **Not run**: the session's permission check refused the download (section 1 of the report). |
| `boneseg.py` | The seeded watershed on intensity that segments the bones at the elbow and the wrist, and why R24a's wrist segmentation failed (docstring). numpy. |
| `donors.py` | Where each donor's slabs lie, its demographics (bone round 2's copy of its Configuration XML), the arm's footprint (the calibration phantom, fixture rods and table kept out), the elbow's and the wrist's bones. Caches the watershed regions in `local/research-data/r24b-derived/`. |
| `views.py <research-data> <donor> <png dir>` | Check images (coronal and sagittal planes, labels tinted; written outside the repository) and, per anchor group, the weakest link taken and the strongest link refused (`out_passes.txt`). Judged by eye for all nine donors. |
| `elbow_wrist_ct.py <root> <research-data> [--write]` | The measurement: R24a's `elbow_end_ct.measure` unchanged, plus Doornberg's relation and the capitellum, plus joint round 13's distal rules along the radius's distal-shaft axis, with a STOP/MERGE sensitivity; the atlas row the same way. Writes `out_elbow_wrist_ct.json`; printout `out_elbow_wrist_ct.txt`. About 45 minutes (numpy, `.tools/opensim-env/bin/python3`). |
| `check_r24b.py` | Standard library. Re-derives every number the report quotes from `out_elbow_wrist_ct.json` and the sourced values; prints computed beside printed; exits 1 on a mismatch (196 of 196 match). `out_check_r24b.txt`. |
