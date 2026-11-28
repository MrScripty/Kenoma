# R24a: the elbow end of the forearm bones and the ulna − radius length difference

Scripts behind `docs/plans/accurate-arm-baseline/reports/r24a-elbow-end-lengths.md`. Run from the worktree root with
`python3 -I`. `out_*` hold the printed results.

- `elbow_end_ct.py <root> <multis data dir> [--write]` (numpy, `.tools/opensim-env/bin/python3`; about 2.5 minutes):
  the elbow end measured with one rule on MULTIS in vitro CT donors 005–007 (CC BY 4.0, `multis-simtk`; the slabs
  earlier rounds fetched into the main checkout's git-ignored `local/research-data/multis-ct*`) and on the seated
  atlas. Writes `out_elbow_end_ct.json`; printout `out_elbow_end_ct.txt`. The MULTIS distal ends are not usable for
  lengths (the docstring says why).
- `hong2021_difference.py <S1.xlsx>` (standard library): each donor's ulna − radius from `hong2021`'s S1 workbook
  (CC BY 4.0, 987,799 bytes, sha256 `a406ecff…5ca122`, downloaded into its own git-ignored directory and read as
  zipped XML by `xlsx_read.py`). Checks its printed values; `out_hong2021_difference.txt`.
- `check_elbow_end.py` (standard library): re-derives every number the report quotes from the committed outputs
  (`out_elbow_end_ct.json`, `../jr15/out_joint_fit.txt`, `../jr13/out_forearm_lengths.txt`) and the sourced values,
  prints computed beside printed, exits 1 on a mismatch; `out_check_elbow_end.txt`.
