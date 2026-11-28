#!/usr/bin/env bash
# Own-mesh stage 2: rebuild the shape models and their measurement check.
#
#   tools/research/ownmesh2/run.sh <main checkout>        (from the worktree root)
#
# Inputs: stage 1's committed surfaces (models/imaging/multis-invitro/bones/) and frames
# (tools/research/ownmesh1/out/). Outputs: models/imaging/multis-invitro/shape/, tools/research/ownmesh2/out/ and the
# tables. The models take about 10 min, each measured case 2-4 min (45 W CPU limit).
set -euo pipefail
MAIN="$1"
PY="$MAIN/.tools/seg-env/bin/python"
H=tools/research/ownmesh2
CARGO_INCREMENTAL=0 nice -n 10 cargo run --profile measure -j 4 -p bone_shape --bin bone_shape -- .
cases="mean"
for d in 004 005 006 007 008 009 010 011 012; do cases="$cases fit:$d mesh:$d"; done
# shellcheck disable=SC2086
nice -n 10 "$PY" -I "$H/measure_shapes.py" . $cases
python3 -I "$H/check_tables.py" --write
