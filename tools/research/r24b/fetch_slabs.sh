#!/usr/bin/env bash
# R24b: fetch the MULTIS in vitro elbow and wrist CT slabs of donors 004 and 008-012 (owner-approved 2026-11-28).
# Usage: fetch_slabs.sh <python-with-numpy> <research-data dir (the main checkout's git-ignored local/research-data)>
# Data: MULTIS in vitro CT, CC BY 4.0, http://archive.simtk.org/multisgamma/ (doi 10.18735/JHE9-JH38; registry ids
# multis-simtk, schimmoeller2020). Only two slabs of each whole-arm CT are fetched, by one HTTP range request each,
# with joint round 6's fetcher (../jr6/fetch_slices.py): the elbow (200 axial slices, 120 mm) and the wrist (110
# slices, 66 mm); 162.5 MB a donor, 975 MB in all. Each donor goes into a new directory of its own,
# multis-ct-r24b-d<d>/, beside the earlier rounds' multis-ct*/. The downloads are untrusted data: nothing is run
# from inside them. manifest.py records the URLs, byte ranges and sha256.
#
# Slab placement (constructed) from bone round 2's ends picked by eye on every 8th slice (../bone2/run.sh ENDS):
#   elbow z0 = the radial head's slice - 66 (as joint round 6's 005-007 slabs: 570, 590, 560), z1 = z0 + 200;
#   wrist z0 = the distal ends' slice - 20 (12 mm into the carpus), z1 = z0 + 110.
# All six volumes are 512 x 512 int16, vox_offset 352 (their NIfTI headers, ../bone2 d<d>_meta.json).
set -euo pipefail
PY="$1"; D="$2"
J="$(cd "$(dirname "$0")" && pwd)"
BASE=http://archive.simtk.org/multisgamma
# donor elbow_z0 wrist_z0
SLABS=(
  "004 550 260"
  "008 654 276"
  "009 630 252"
  "010 534 252"
  "011 686 308"
  "012 694 300"
)
for row in "${SLABS[@]}"; do
  read -r d ez wz <<<"$row"
  free=$(df --output=avail -B1 "$D" | tail -1)
  if [ "$free" -lt 15000000000 ]; then echo "under 15 GB free: stopped"; exit 1; fi
  url="$BASE/CMULTIS$d-1/CT/CMULTIS$d-1_WA_CT.nii"
  out="$D/multis-ct-r24b-d$d"
  mkdir -p "$out"
  [ -f "$out/d${d}_elbow.npy" ] || nice -n 10 "$PY" -I "$J/../jr6/fetch_slices.py" "$url" "$out/d${d}_elbow.npy" "$ez" $((ez + 200)) 1
  [ -f "$out/d${d}_wrist.npy" ] || nice -n 10 "$PY" -I "$J/../jr6/fetch_slices.py" "$url" "$out/d${d}_wrist.npy" "$wz" $((wz + 110)) 1
done
