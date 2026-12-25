#!/usr/bin/env bash
# Brachialis alone, 0.59 active, at 90 and 110 degrees on 8 and 4 mm cubes, with
# its aponeurosis as cubes or as a membrane and the tendon's shear modulus at
# 50 kPa, 0.5 MPa and 1.72 MPa. Issue I50.
#   bash tools/research/i50/sheet_and_shear.sh TEST_BINARY OUT_DIRECTORY
# TEST_BINARY: tissue_muscles built with --features parallel,biomech/cuda.
# Needs `arm_builder -- --variants` (aponeurosis-membrane); the other variants
# are copies of its tissue.json, or of the committed one, with
# constants.tendon_shear_modulus.value changed: zz-d-500, zz-d-1720 (committed),
# zz-m-500, zz-m-1720 (membrane). Delete them afterwards.
# The states it writes are read by shape_change.py and sheet_joined.py, whose
# first loop names the directories.
set -euo pipefail
binary=$(realpath "$1"); mkdir -p "$2"; out=$(realpath "$2")
cd "$(dirname "$0")/../../.."
export KENOMA_CUDA_LIB="$PWD/.tools/cuda-13.2/lib" CUDA_HOME="$PWD/.tools/cuda-13.2" CUDA_PATH="$PWD/.tools/cuda-13.2"
cd crates/biomech_arm
export KENOMA_SOLVER=cuda TISSUE_MUSCLES=brachialis TISSUE_ANGLES=90,110 TISSUE_ACTIVATIONS=0.5916
export TISSUE_INSERTION=anchor TISSUE_ORIGIN_REACH=fleshy TISSUE_FILL=exact
for h in 0.008 0.004; do
  for v in base zz-d-500 zz-d-1720 aponeurosis-membrane zz-m-500 zz-m-1720; do
    mkdir -p "$out/$v-$h"
    if [ "$v" = base ]; then unset KENOMA_VARIANT; else export KENOMA_VARIANT=$v; fi
    TISSUE_SPACING=$h TISSUE_DUMP="$out/$v-$h" "$binary" --ignored --exact \
      measure_how_a_body_turns_the_elbow --nocapture > "$out/$v-$h.log" 2>&1
  done
done
