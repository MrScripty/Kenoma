# R25a: the soft-tissue design (filler, fat, skin, bursae)

Scripts behind `docs/plans/accurate-arm-baseline/reports/r25a-soft-tissue-design.md`.

- `r25a_checks.py` (standard library): every number the report computes, against its
  printed value; exit 1 on a mismatch. Reads the committed MULTIS table
  (`reference/measurements/g_multi_arm_fat_thickness_open_data_r9b.csv`) and
  `out/r25a_mri_summary.csv`. Run: `python3 -I tools/research/r25a/r25a_checks.py`.
- `mri_soft_tissue.py` (numpy): subcutaneous fat thickness, its share of the section and a
  coarse skin thickness, every 15 mm along the whole arm, on the MULTIS in vitro MRI of donors
  005-007 (CC BY 4.0, `multis-simtk`, `schimmoeller2020`; the git-ignored
  `local/research-data/multis-mri/` of the main checkout). The data are untrusted: run with
  `-I`, outputs to a directory of your own, e.g.
  `.tools/opensim-env/bin/python3 -I tools/research/r25a/mri_soft_tissue.py <multis-mri> tools/research/refit/brachialis_mri_summary.csv <out>`.
  Its outputs are committed in `out/` (`r25a_mri_overview.csv` per slice,
  `r25a_mri_summary.csv` per donor); the check images are not.
- `mri_montage.py` (numpy): montage check images of a slab, used to judge contrast.

The elbow's fat pads were also tried on the elbow slab and dropped (report section 2.2).
