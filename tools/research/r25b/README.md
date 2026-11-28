# R25b: the arm's fat stiffness from the MULTIS indentation trials; fat on nine donors

Scripts behind `docs/plans/accurate-arm-baseline/reports/r25b-fat-indentation.md`. Run from the
worktree root. `PY` below is a Python with numpy and scipy (the main checkout's
`.tools/seg-env/bin/python`); the standard-library scripts run with `python3 -I`.

**Data** (CC BY 4.0, `multis-simtk`, `neumann2018`, `schimmoeller2020`; credit: MULTIS on SimTK,
A. Erdemir and colleagues). Downloaded into the main checkout's git-ignored
`local/research-data/multis-invivo-indent-r25b/` (50.05 MB) and `multis-invitro-r25b/` (27.16 MB);
`manifest_invivo.tsv` and `manifest_invitro.tsv` list every file's URL, size and sha256. The files
are untrusted: nothing in them is run, and the XMLs are parsed by pattern.

| Step | Script | Run | Output |
|---|---|---|---|
| list the archive, sizes first | `list_archive.py`, `fetch_multis.py plan-invivo / plan-invitro` | `python3 -I` | a plan of URLs with listed sizes |
| fetch (refuses over 200 MB) | `fetch_multis.py fetch <plan> <dest> <manifest>` | `python3 -I`, about 30 min | the manifests |
| one row per trial | `indent_table.py <in vivo dir> <in vitro dir> out` | `python3 -I`, seconds | `out/r25b_indent_trials.csv`, `out/r25b_subjects.csv` |
| site summaries, published values | `indent_summary.py` | `python3 -I` | `out/r25b_summary.txt`, `out/r25b_site_summary.csv` |
| the plane-strain layer model, self-checks | `layer_indent_fe.py` | `PY -I` | printed |
| model compliances per trial on a grid of moduli | `grid_responses.py out/r25b_indent_trials.csv <npz> sliding / bonded` (4 processes) | `PY -I`, about 30 min each under load | `local/research-data/r25b-derived/grid_{sliding,bonded}.npz` (sha256 `1f7b7b3f…a91005`, `b6a0ef6b…f87162`; git-ignored, rebuilt by the script) |
| interpolation check | `grid_responses.py check out/r25b_indent_trials.csv <npz> <case>` | `PY -I` | `out/r25b_grid_check.txt` |
| pooled fits (default, subgroups, halves, sensitivities) | `pooled_fit.py out/r25b_indent_trials.csv out/r25b_subjects.csv <sliding npz> <bonded npz> out` | `PY -I`, 1 min | `out/r25b_pooled_fit.{csv,txt}`, `out/r25b_trial_fit.csv` |
| the prism layer against the resolved layer | `prism_layer.py out/r25b_indent_trials.csv out/r25b_pooled_fit.csv out` | `PY -I`, 2 min | `out/r25b_prism_layer.{csv,txt}` |
| every number in the report | `r25b_checks.py` | `python3 -I` | exit 1 on a mismatch |

`ct/` holds the nine-donor CT measures (M1–M3: `m1a_site_thickness.py`, `m1_site_check.py`, `m1b_elbow_profile.py`, `wholearm.py` (M1c and M2), `m3_fat_volumes.py`, with `ctio.py`, `elbow_frame.py` and `fascia.py`; usage in each docstring, run with `PY -I` on the main checkout's CT slabs). `ct/check_ct.py` (`python3 -I`) re-checks its 277 printed values.
