#!/usr/bin/env bash
# Solves brachialis alone, relaxed, at five elbow angles on 8 and 6 mm cubes,
# and writes each state where share.py reads it. Issue I60.
#   bash tools/research/i60/bend.sh TEST_BINARY    # tissue_muscles, --features parallel
#   (cd tools/research/i60 && python3 share.py)    # needs numpy
set -euo pipefail
binary=$(realpath "$1")
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/../../../crates/biomech_arm"
export TISSUE_MUSCLES=brachialis TISSUE_ANGLES=20,40,60,80,90 TISSUE_ACTIVATIONS=0.01
export TISSUE_INSERTION=anchor TISSUE_ORIGIN_REACH=fleshy TISSUE_FILL=exact
for h in 8 6; do
  mkdir -p "$here/bend-$h"
  TISSUE_SPACING=0.00$h TISSUE_DUMP="$here/bend-$h" "$binary" --ignored --exact \
    measure_how_a_body_turns_the_elbow --nocapture > "$here/bend-$h.log"
done
