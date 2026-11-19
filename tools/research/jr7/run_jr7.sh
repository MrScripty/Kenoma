#!/usr/bin/env bash
# Reproduce joint round 7's MULTIS measurements (donors 005, 006, 007).
# Usage: run_jr7.sh <python-with-numpy> <ct_dir> <mri_dir (untrusted, new and empty at start)> <out_dir>
# <ct_dir> holds jr6's CT slabs and labels (jr6/run_multis.sh makes them).
# Data: MULTIS in vitro CT and MRI, CC BY 4.0, http://archive.simtk.org/multisgamma/
# (multis-simtk). Only the elbow slab of each fat-suppressed whole-arm MRI
# (45 axial slices) is downloaded, by HTTP range requests.
set -euo pipefail
PY="$1"; CT="$2"; MRI="$3"; OUT="$4"
J="$(cd "$(dirname "$0")" && pwd)"
J6="$J/../jr6"
BASE=http://archive.simtk.org/multisgamma
mkdir -p "$OUT"
# 1. The notch's ray maps on the CT (jr6's axis fit), then width, profile, area.
# donor  px_mm        slab_z0
for row in "005 0.333984375 570" "006 0.478515625 590" "007 0.322265625 560"; do
  read -r d px z0 <<<"$row"
  nice -n 10 "$PY" -I "$J/ct_notch_map.py" "$CT/d${d}_labels.npz" 0 1 1,2,3 "$px" 0.6 \
    "$CT/d${d}_overview.npy" "$z0" -1 "$d" "$OUT/multis_notch_sections.csv" "$OUT/d${d}_map.npz"
done
"$PY" -I "$J/notch_shape.py" "$OUT/multis_notch_profile.csv" "$OUT/multis_notch_shape.csv" \
  "$OUT/d005_map.npz" "$OUT/d006_map.npz" "$OUT/d007_map.npz"
# 2. The fat-suppressed MRI's elbow slabs (512 x 432 x 2 bytes per slice, header 352 bytes).
# donor  z_first z_last
for row in "005 90 135" "006 75 120" "007 80 125"; do
  read -r d a b <<<"$row"
  url="$BASE/CMULTIS$d-1/MRI/CMULTIS$d-1_WA_MRI_FS.nii"
  [ -f "$MRI/d${d}_FS_elbow.npy" ] || nice -n 10 "$PY" -I "$J6/fetch_slices.py" "$url" "$MRI/d${d}_FS_elbow.npy" "$a" "$b" 1 512 432 2 352
done
# 3. The cartilage band at the olecranon part of the notch (seeds chosen by eye on the slices).
"$PY" -I "$J/mri_cartilage.py" "$J/mri_seeds.csv" "$MRI" "$OUT/multis_cartilage_rays.csv" "$OUT/multis_cartilage_band.csv"
