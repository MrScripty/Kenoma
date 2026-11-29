#!/usr/bin/env bash
# Reproduce the jr6 MULTIS notch measurements (donors 005, 006, 007).
# Usage: run_multis.sh <python-with-numpy> <data_dir (untrusted, new and empty at start)> <out_csv> [png_dir]
# Data: MULTIS in vitro CT, CC BY 4.0, http://archive.simtk.org/multisgamma/ (doi 10.18735/JHE9-JH38).
# Only the elbow slab (200 axial slices) and every 24th slice of each whole-arm CT are downloaded.
set -euo pipefail
PY="$1"; D="$2"; OUT="$3"; PNG="${4:-}"
J="$(cd "$(dirname "$0")" && pwd)"
BASE=http://archive.simtk.org/multisgamma
# donor  nz    px_mm        slab_z0 crop(x0 x1 y0 y1) hu erode  ant_y_sign
DONORS=(
  "005 1192 0.333984375 570 200 430 150 360 400 1 -1"
  "006 1236 0.478515625 590 190 430 170 390 400 1 -1"
  "007 1189 0.322265625 560 260 490 190 410 450 2 -1"
)
for row in "${DONORS[@]}"; do
  read -r d nz px z0 x0 x1 y0 y1 hu er ant <<<"$row"
  url="$BASE/CMULTIS$d-1/CT/CMULTIS$d-1_WA_CT.nii"
  [ -f "$D/d${d}_overview.npy" ] || nice -n 10 "$PY" -I "$J/fetch_slices.py" "$url" "$D/d${d}_overview.npy" 0 "$nz" 24
  [ -f "$D/d${d}_elbow.npy" ] || nice -n 10 "$PY" -I "$J/fetch_slices.py" "$url" "$D/d${d}_elbow.npy" "$z0" $((z0 + 200)) 1
  nice -n 10 "$PY" -I "$J/segment_elbow.py" "$D/d${d}_elbow.npy" "$D/d${d}_labels.npz" "$x0" "$x1" "$y0" "$y1" "$hu" "$er"
  # labels: 0 humerus, 1 ulna, 2+ radius pieces (checked by eye on the previews)
  extra=()
  [ -n "$PNG" ] && extra=("$PNG/d$d" "$D/d${d}_elbow.npy")
  nice -n 10 "$PY" -I "$J/measure_notch.py" "$D/d${d}_labels.npz" 0 1 1,2,3 "$px" 0.6 "$D/d${d}_overview.npy" "$z0" "$ant" "$d" "$OUT" "${extra[@]}"
done
