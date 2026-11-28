# R28a: the hand's missing measurements

Scripts behind `docs/plans/accurate-arm-baseline/reports/r28a-hand-gaps.md`. Standard library only;
run from the repository root with `python3 -I`.

- `mirakhorlo_tables.py`: copies Tables 3 (joint axes), 4 (landmarks) and 7 (muscle points) of
  `mirakhorlo2016data` (figshare 10.6084/m9.figshare.4434791.v1, `Suppl2.docx`, CC BY 4.0; one
  fresh-frozen right arm, F 87 y) into `out/mirakhorlo2016_*.csv`, as printed. The docx is read as
  zipped XML text and checked by sha256. It sits, git-ignored, in the main checkout's
  `local/research-data/r28a/mirakhorlo2016/`. Two rows are flagged in the `flag` column: FPB deep's
  second origin (a misprint, left out) and FDM's origin and insertion (read swapped).
  `python3 -I tools/research/r28a/mirakhorlo_tables.py <path>/Suppl2.docx`
- `r28a_thumb_levers.py`: the thenar, FPL, APL, hypothenar and index-intrinsic moment arms about
  the measured axes (thumb CMC flexion and abduction, the first metacarpal's long axis, thumb MCP,
  little-finger MCP, index MCP), from straight lines between the printed points. It also gives the
  thenar attachments in a frame on the first metacarpal. Writes `out/r28a_levers.csv` and
  `out/r28a_thenar_attachments_mc1_frame.csv`. Every value is derived, n = 1.
- `r28a_checks.py`: every number the report computes, against its printed value; exit 1 on a
  mismatch (70 checks).
- `xlsx_text.py`: prints an .xlsx workbook's cells as text (used to read `havelkova2020data`'s
  tables; untrusted input, nothing executed).

`out/` holds only values copied or derived from the CC BY 4.0 deposit, with attribution in the
report and the registry (`mirakhorlo2016data`).
