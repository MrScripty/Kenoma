# ST2/ST3: the skin, the subcutaneous fat and the fat pads

Scripts behind `docs/plans/accurate-arm-baseline/reports/soft-tissue-st2-st3.md`. Run from the worktree root. `PY` is a
Python with numpy and scipy (the main checkout's `.tools/seg-env/bin/python`); the standard-library scripts run with
`python3 -I`.

| Step | Script | Run | Output |
|---|---|---|---|
| every derived number of the report (fibre direction pooled with the sexes equal, the skin's resting tension, the donors' pad and fossa volumes) | `st3_checks.py` | `python3 -I` | printed; exit 1 on a mismatch |
| the elbow's fat profile from R25b M1, sexes equal, as the ratios `biomech_arm::tissue_soft` holds | `elbow_profile.py` | `python3 -I` | printed |
| (superseded by ST4) the solver's compliance of every MULTIS arm trial | ST4's `crates/biomech/tests/soft_tissue_probe.rs` (`measure_every_trial`, `ST4_*`; `tools/research/st4/`) replaced ST3's strip test `soft_tissue_indentation.rs`, removed in ST4 | — | — |
| two such runs compared trial by trial | `compare_runs.py <base> <other>` | `python3 -I` | printed |
| the pooled fit, sexes weighted equally: on R25b's linear grid (`linear:E`, E the skin's modulus in MPa: the default is `linear:0.16`) or corrected by a solver run's factors | `fit_fat.py <trials> <subjects> <grid_sliding.npz> <solver CSV or linear:E> <out>` | `PY -I`, a minute | `<out>/st3_fat_fit.{txt,csv}` |
| the solver's section against R25b's where both are linear | `linear_check.py <trials> <solver CSV>` (a run with `ST3_SKIN=none ST3_PEAK_SCALE=0.02`) | `PY -I` | printed (not run in this round) |

R25b's grid is `local/research-data/r25b-derived/grid_sliding.npz` (git-ignored; `tools/research/r25b/grid_responses.py`
rebuilds it). The trial and subject tables are R25b's committed `tools/research/r25b/out/r25b_indent_trials.csv` and
`r25b_subjects.csv` (derived from the CC BY MULTIS archive, `multis-simtk`).
