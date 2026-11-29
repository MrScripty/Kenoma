# Own-mesh stage 2: shape models of the humerus, ulna and radius

Scripts behind `docs/plans/accurate-arm-baseline/reports/ownmesh-stage2.md`. The shape models themselves are built by
the Rust crate `crates/bone_shape` (binary `bone_shape`) from stage 1's committed surfaces and frames
(`models/imaging/multis-invitro/bones/`, `../ownmesh1/out/`); no CT is read in this stage. The scripts here check the
models with stage 1's measurement rules. Python scripts run with `<main>/.tools/seg-env/bin/python -I` unless marked
"standard library".

| File | What it does |
|---|---|
| `run.sh` | Rebuilds everything below: the models (`bone_shape`), then the measurement check, then the tables. |
| `measure_shapes.py <root> <case>...` | Stage 1's rules (as it measured the atlas: surfaces sampled 0.5 mm apart) on `mean` (the three mean forms put together by the mean placement), `fit:<d>` (donor d's fitted templates) and `mesh:<d>` (donor d's stage-1 surfaces); `out/<case>_measure.json`. About 2-4 min a case. |
| `check_tables.py [--write]` | Standard library. The tables of the models (fits, Procrustes, variances, leave-one-out, specificity, scores) and of the check against stage 1's voxel readings, the sensitivity band, the atlas and the joint fit's relations; `out_tables.txt`, `ownmesh2_measures.csv`. |

Outputs of `bone_shape` (`models/imaging/multis-invitro/shape/`, derived from MULTIS, CC BY 4.0):

| File | What it holds |
|---|---|
| `<bone>_mean.ply` | The mean form (size kept) in the mean ISB frame (mm), and the kept modes as vertex columns `m<k>x m<k>y m<k>z`: the displacement at +1 SD. |
| `<bone>_donors.ply` | The same triangles; `x y z` the mean, `d<donor>x ...` each donor's fitted template in its own ISB frame: the correspondence everything else is computed from. |
| `shape_model.json` | Template, fit residuals, Procrustes, variances, leave-one-out and specificity tables, each donor's scores with sex, age, height and mass, the mean landmarks and the mean placement of the ulna and radius in the humerus frame. |

`cargo run --profile measure -p bone_shape --bin bone_shape -- . --check` rebuilds the three models in memory and
compares them byte for byte with the committed files.
