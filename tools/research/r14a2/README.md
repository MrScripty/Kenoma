# R14a2: the triceps medial head's fibre length and body size

Every number that `docs/plans/accurate-arm-baseline/reports/r14a2-triceps-fibre-scaling.md` marks
"computed here" comes from one script. Conventions as in `tools/research/r14/README.md`; the script
reuses `tools/research/r14/arith.py`.

## Inputs

Committed repository files (sha256 at 2026-11-17; the script prints the current hashes and flags a change):

| File | sha256 |
|---|---|
| `reference/measurements/a_murray2000_table1_specimens.csv` | `e6153411876557fc9491990362d4ec8184665bb8547b924aee221f0ddebd44ab` |
| `reference/measurements/a_murray2000_table2_elbow_muscle_summary.csv` | `537173149d26a5e5e21dbc7432fb732d67afb26cbbf664634a4028cb95214ec9` |
| `reference/measurements/b_ruggiero2016_table2_upper_limb_architecture.csv` | `14f439a1f9320498966f21893694c1ebf7ee77a5a4c98362477dc69113c41ceb` |
| `models/arm/arm.json` | `289aca6ff930cdc01538eda66a02369845274bd79fe390c380c6507aff9b6994` |

Printed values typed into the script, with their sources:

- `friden2001deltoid`: abstract (Europe PMC, PMID 11172382).
- `li2016tong`: Table 2 (PMC5183538, CC BY).
- Akima's resting fascicle lengths, read from Fig. 2 of the KAKENHI 17H02142 final report: <https://kaken.nii.ac.jp/file/KAKENHI-PROJECT-17H02142/17H02142seika.pdf>. The report is public, but no licence is stated. The PDF read had sha256 `317a6e9d449fed08efa36ebeb62b427d8c9936a24f97a333a8568e550e96e00b`; it was read in place and not committed.
- The atlas humerus's greatest length, 309.35 mm: the printed output of `tools/research/r14/r14g_septum_width.py`.

## Command and expected output

`python3 -I tools/research/r14a2/r14a2_fibre_scaling.py` (standard library, under 1 s).

Expected: four sha256 lines, then one `ok` line per value, ending with `82 of 82 values match the report`. The exit status is 0. Key lines:

- humerus CV 4.4 %; lateral fascicle CV 30 %; r² ceiling 0.02 (lateral) and 0.07 (long);
- Murray at 2.7 µm: lateral 89.7 mm, long 122.5 mm;
- composites: medial/lateral 0.89 (between-study SD of ln 0.18), medial/long 0.89 (0.23), medial/geometric mean 0.85 (0.17);
- derived medial head: 80, 109 and 89 mm by the three routes;
- in vivo: 90 and 73 mm.
