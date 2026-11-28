# Own-mesh stage 1: humerus, ulna and radius of the nine MULTIS donors

Scripts behind `docs/plans/accurate-arm-baseline/reports/ownmesh-stage1.md` (R22a's stage 1). The data are the
MULTIS in vitro whole-arm CT (CC BY 4.0, `multis-simtk`, `schimmoeller2020`), fetched and verified by
`../r24b/fetch_full.py` into the main checkout's git-ignored `local/research-data/multis-ct-full/`. They are untrusted
and only parsed as numbers (nibabel); nothing runs from inside them. Python scripts run with
`<main>/.tools/seg-env/bin/python -I` (`tools/seg-env/README.md`) unless marked "standard library".

| File | What it does |
|---|---|
| `run.sh <main checkout>` | Rebuilds every output below, one donor at a time. |
| `ctio.py` | Reads a whole-arm CT as a (z, y, x) int16 array, z rising proximally (R24b's slice numbers), and the donor's demographics. |
| `overview.py` | Maximum-intensity projections of each CT (extent check; written to local/). |
| `segment.py <research-data> <donor>` | R24b's seeded watershed on the whole arm: labels 1 humerus, 2 ulna, 3 radius, 10+ unnamed hand-bone groups; `local/research-data/ownmesh1/d<d>/labels.nii.gz` and `seg.json`. About 1-3 min and 10 GB RAM per donor. |
| `quality.py <research-data> <donor>` | Per-bone volume, pieces, cortex-ring continuity in the shaft, cortex cover of the ends, contacts; `out/d<d>_quality.json`. |
| `mesh.py <research-data> <donor> <out dir>` | Volume-keeping smoothing (Gaussian 0.5 mm, 0.5 level), resampling to 1.2 mm edges, marching cubes; closed-manifold, Euler and volume checks; binary PLY in the CT's world frame. |
| `landmarks.py` | Humerus measures (H1, head sphere, TEW, epicondyles) and the ISB frames (`wu-isb-upper-limb-2005`). |
| `measure.py <root> <research-data> <donor>\|atlas` | R24a's and R24b's rules unchanged on the whole bones, plus `landmarks.py`; `out/d<d>_measure.json`, `out/atlas_measure.json`. About 2 min per donor. |
| `checkimg.py <research-data> <donor> <png dir>` | Coronal and sagittal check images of the elbow, wrist, hand and humeral head, and a label projection (local/ only). |
| `tables.py [--write]` | Standard library. The tables: `ownmesh1_donors.csv`, `ownmesh1_summary.csv`, `ownmesh1_quality.csv`, `out_tables.txt`. |
| `manifest.py <research-data> [--write]` | Standard library. sha256 of the inputs, labels, meshes and tables (`manifest.json`); without `--write` it re-checks them. |
