# Joint round 7: the notch measured on MULTIS CT and MRI

Scripts behind `docs/plans/accurate-arm-baseline/reports/joint-round7.md`.
Data: MULTIS in vitro donors 005–007 (CC BY 4.0, `multis-simtk`,
`schimmoeller2020`), fetched by HTTP range requests, kept outside the
repository (the round used the main checkout's git-ignored
`local/research-data/multis-ct/` and `local/research-data/multis-mri/`) and
read with `python3 -I` as untrusted data. numpy is needed (the round used
`.tools/opensim-env/bin/python3`).

- `run_jr7.sh <python> <ct_dir> <mri_dir> <out_dir>` reproduces everything.
- `ct_notch_map.py`: jr6's axis fit and rays, saving each 1 mm section's ray
  map (`d<donor>_map.npz`, not committed).
- `notch_shape.py`: the bony notch's width (sections with arcs of at least 90
  and 140°), its profile across the joint (`multis_notch_profile.csv`) and its
  area (`multis_notch_shape.csv`).
- `model_notch.py <elbow-seated.json>`: the same measures of the model's notch.
- `mri_cartilage.py` with `mri_seeds.csv`: the cartilage band between the
  olecranon and the trochlea on the fat-suppressed MRI (`multis_cartilage_band.csv`
  per slice, `multis_cartilage_rays.csv` per ray).
- `montage.py`, `crop_views.py`: check images (locating the elbow, judging contrast).
- `summarise_runs.py`: one summary per log of `real_elbow_round3` + `real_elbow_round5`.

Results (computed here):

| Donor | Notch width, arcs ≥ 90° / ≥ 140° | Bony area (arcs ≥ 90°) | Groove radius r0 | Area / r0² | Cartilage band (median, IQR) |
|---|---|---|---|---|---|
| 005 | 21 / 17 mm | 1054 mm² (994 smoothed over 15°) | 9.2 mm | 12.5 (11.7) | 1.56 (1.25–1.84) mm |
| 006 | 23 / 17 mm | 1120 (1104) mm² | 10.0 mm | 11.2 (11.0) | 1.60 (1.11–1.88) mm |
| 007 | 19 / 16 mm | 744 (744) mm² | 7.75 mm | 12.4 | 1.58 (1.24–1.85) mm |
| Model (seated, with the tip cartilage) | 19.4 mm | 881 mm² at the bone | 9.9 mm | 8.9 | 1.87 mm combined (miyamura2019) |

The MRI's slices are 3 mm apart along the arm, so the cartilage past the
olecranon tip (about 1–2 mm along the arc) is not resolved.
