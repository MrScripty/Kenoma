#!/usr/bin/env bash
# Own-mesh stage 1b: the hand bones of the nine MULTIS donors, from the CT and stage 1's labels.
#
#   tools/research/ownmesh2b/run.sh <main checkout> [donor ...]        (from the worktree root)
#
# Inputs: <main>/local/research-data/multis-ct-full/ (the CT, verified by ../r24b/fetch_full.py --verify) and
# <main>/local/research-data/ownmesh1/d<donor>/labels.nii.gz (stage 1, ../ownmesh1/run.sh). One donor at a time,
# about 5 min each at the 45 W CPU limit. Local outputs (git-ignored): <main>/local/research-data/ownmesh2b/
# (crops, registrations, labels, meshes, check images). Committed outputs: out/ and the tables.
set -euo pipefail
MAIN="$1"
shift
PY="$MAIN/.tools/seg-env/bin/python"
D="$MAIN/local/research-data"
H=tools/research/ownmesh2b
donors="${*:-004 005 006 007 008 009 010 011 012}"
# one thread for the linear algebra: the matrices are 3 x 3, and a fixed thread count keeps reruns identical
export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
for d in $donors; do
  nice -n 10 "$PY" -I "$H/crop.py" "$D" "$d"
  nice -n 10 "$PY" -I "$H/register.py" . "$D" "$d"
  nice -n 10 "$PY" -I "$H/hand_segment.py" "$D" "$d"
  nice -n 10 "$PY" -I "$H/hand_spaces.py" . "$D" "$d"
  nice -n 10 "$PY" -I "$H/hand_mesh.py" . "$D" "$d"
  nice -n 10 "$PY" -I "$H/hand_checkimg.py" "$D" "$d"
done
