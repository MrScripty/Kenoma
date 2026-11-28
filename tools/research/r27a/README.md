# R27a: targets for the skin, the subcutaneous fat and the arm's outer shape

Scripts behind `docs/plans/accurate-arm-baseline/reports/r27a-skin-shape-targets.md`.

- `r27a_checks.py` (standard library): every number the report computes, against its printed
  value; exit 1 on a mismatch. Reads `out/openarm2_circumferences.csv` and
  `out/akagi2011_fig3.csv`; the other inputs are printed values typed in with their table.
  Run: `python3 -I tools/research/r27a/r27a_checks.py`.
- `openarm_circ.py` (standard library): copies the per-subject tape circumferences (elbow and
  mid upper arm, at full extension and at 90 degrees) from OpenArm 2.0's `demographics.csv`
  (`openarm_simtk`, CC BY 4.0; the git-ignored `local/openarm2/` of the main checkout) into
  `out/openarm2_circumferences.csv`. Untrusted input, parsed as text: run with `-I`.
- `akagi2011_fig3.py` (numpy): digitises Fig. 3 of `akagi2011` (elbow-flexor CSA, thickness
  and width at six levels, rest and 30 % MVC) from the page rendered by poppler, by the
  figure's own tick marks; writes `out/akagi2011_fig3.csv`. The PDF (J-STAGE free access,
  not openly licensed) stays in `local/research-data/r27a-pdfs/akagi2011/`.
  `pdftoppm -f 3 -l 3 -r 300 -gray akagi2011.pdf page`, then
  `.tools/opensim-env/bin/python3 -I tools/research/r27a/akagi2011_fig3.py page-3.pgm out/akagi2011_fig3.csv`.
  `--dump x y0 y1` prints a pixel column for checking.
