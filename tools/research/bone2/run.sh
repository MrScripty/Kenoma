#!/usr/bin/env bash
# Reproduce bone round 2's cortical wall measurements on the MULTIS in vitro CT
# (donors 004-012, the whole arm of each; CC BY 4.0, http://archive.simtk.org/multisgamma/,
# doi 10.18735/JHE9-JH38; registry ids multis-simtk and schimmoeller2020).
#
# Usage: run.sh <data dir: new and empty at the first run> [png dir]
# Standard library Python only (python3 -I). Every 8th axial slice (4.8 mm apart) of each
# whole-arm CT is fetched by HTTP range requests: about 75 MB a donor, 700 MB in all.
# Writes multis_walls_sections.csv (one row per bone section) and multis_walls_summary.csv
# beside this script. Re-running on the same data gives the same files byte for byte.
set -euo pipefail
D="$1"; PNG="${2:-}"
J="$(cd "$(dirname "$0")" && pwd)"
STEP=8
# The bones' ends, picked by eye on strip.py's images (slice positions in the fetched set;
# humerus: its distal end; ulna and radius: proximal:distal). Each is the last slice that
# still holds that bone: the olecranon's tip in the olecranon fossa, the radial head's rim,
# the trochlea, and at the wrist the radius's articular rim and the ulnar styloid. walls.py
# prints its own automatic ends beside these; they fail where bones touch at the joints.
ENDS=(
  "004 humerus=78,ulna=82:35,radius=77:35"
  "005 humerus=80,ulna=84:31,radius=79:31"
  "006 humerus=83,ulna=88:35,radius=82:35"
  "007 humerus=80,ulna=84:37,radius=79:36"
  "008 humerus=91,ulna=96:37,radius=90:37"
  "009 humerus=88,ulna=93:35,radius=87:34"
  "010 humerus=76,ulna=79:34,radius=75:34"
  "011 humerus=94,ulna=98:41,radius=94:41"
  "012 humerus=96,ulna=100:40,radius=95:40"
)
OUT="$J/multis_walls_sections.csv"
rm -f "$OUT"
for row in "${ENDS[@]}"; do
  read -r d ends <<<"$row"
  nice -n 10 python3 -I "$J/fetch_donor.py" "$d" "$D" "$STEP"
  png="-"
  [ -n "$PNG" ] && png="$PNG/check_d$d.png"
  nice -n 10 python3 -I "$J/walls.py" "$D" "$d" "$OUT" "$png" "$ends"
done
python3 -I "$J/summarise.py" "$OUT" "$J/multis_walls_summary.csv"
