#!/usr/bin/env bash
# Own-mesh stage 1: rebuild every output from the MULTIS whole-arm CT (one donor at a time, about 1-2 min each to
# segment, 10 GB RAM peak; about 2 min each to measure).
#
#   tools/research/ownmesh1/run.sh <main checkout>        (from the worktree root)
#
# Inputs: <main>/local/research-data/multis-ct-full/<donor>/CMULTIS<donor>-1_WA_CT.nii, verified against
# tools/research/r24b/manifest.json by `python3 -I tools/research/r24b/fetch_full.py <research-data> --verify`.
# Outputs: labels in <main>/local/research-data/ownmesh1/d<donor>/ (git-ignored), meshes in
# models/imaging/multis-invitro/bones/, tables in tools/research/ownmesh1/, the manifest last.
set -euo pipefail
MAIN="$1"
PY="$MAIN/.tools/seg-env/bin/python"
D="$MAIN/local/research-data"
H=tools/research/ownmesh1
MESHES=models/imaging/multis-invitro/bones
mkdir -p "$H/out" "$MESHES"
: > "$H/out/meshes.jsonl"
for d in 004 005 006 007 008 009 010 011 012; do
  nice -n 10 "$PY" -I "$H/segment.py" "$D" "$d"
  nice -n 10 "$PY" -I "$H/quality.py" "$D" "$d"
  nice -n 10 "$PY" -I "$H/mesh.py" "$D" "$d" "$MESHES" >> "$H/out/meshes.jsonl"
  nice -n 10 "$PY" -I "$H/measure.py" . "$D" "$d"
  nice -n 10 "$PY" -I "$H/checkimg.py" "$D" "$d" "$D/ownmesh1/checks"
done
nice -n 10 "$PY" -I "$H/measure.py" . "$D" atlas
python3 -I "$H/tables.py" --write
python3 -I "$H/manifest.py" "$D" --write
