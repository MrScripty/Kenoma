#!/usr/bin/env bash
# Reproduce joint round 8's measurements (docs/plans/accurate-arm-baseline/reports/joint-round8.md).
# Usage: run_jr8.sh <python-with-numpy> <worktree root> <ct_dir> <out_dir (new, empty)>
# <ct_dir> holds jr6's MULTIS CT slabs and labels (tools/research/jr6/run_multis.sh makes them;
# the round used the main checkout's git-ignored local/research-data/multis-ct/). The data are
# untrusted: every script runs with -I.
set -euo pipefail
PY="$1"; ROOT="$2"; CT="$3"; OUT="$4"
J="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$OUT"
# 1. jr7's ray maps of the MULTIS notch and humerus about each donor's fitted axis.
for row in "005 0.333984375 570" "006 0.478515625 590" "007 0.322265625 560"; do
  read -r d px z0 <<<"$row"
  nice -n 10 "$PY" -I "$J/../jr7/ct_notch_map.py" "$CT/d${d}_labels.npz" 0 1 1,2,3 "$px" 0.6 \
    "$CT/d${d}_overview.npy" "$z0" -1 "$d" "$OUT/sections.csv" "$OUT/d${d}_map.npz" > "$OUT/map_$d.log"
done
# 2. The humerus across the joint, atlas against MULTIS (sector profiles in groove radii).
"$PY" -I "$J/humerus_profile.py" "$ROOT" "$OUT/humerus_profile.csv" "$OUT/d005_map.npz" "$OUT/d006_map.npz" "$OUT/d007_map.npz"
# 3. The atlas surface past the lateral crest, by position and angle, and trial fits.
"$PY" -I "$J/trochlea_refit.py" "$ROOT" 6.6 8.0 9.75 11.7
# 4. How far the seated atlas ulna reaches laterally.
"$PY" -I "$J/atlas_ulna_width.py" "$ROOT"
# 5. How the MULTIS notch narrows lateral of the groove (elbow-spec.toml [seated.lateral]).
python3 -I "$J/notch_outline.py" "$J/../jr7/multis_notch_sections.csv"
# 6. The built flank and the widened outline, from models/arm/elbow-seated.json.
python3 -I "$J/model_flank.py" "$ROOT"
