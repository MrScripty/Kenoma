#!/usr/bin/env bash
# Tissue round T30 (from T29's pairs.sh): interleaved pairs of the curl's
# setup and 12 steps, the same binary, B = the defaults before T30 (origins
# through whole cubes, sampled fills, biceps's insertion by bound nodes:
# TISSUE_ORIGIN_REACH=off TISSUE_FILL=sampled TISSUE_INSERTION=nodes) and
# A = T30's defaults (fleshy origins at their surface, exact fills, the
# anchored insertion), B A B A. Each run writes its state files
# (SOLVER_DUMP) so that runs of one side can be compared byte for byte.
# Usage: pairs.sh cpu|cuda BINARY PAIRS [FIRST_PAIR]
set -u
solver=$1
binary=$2
pairs=$3
first=${4:-1}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t30"
mkdir -p "$out"
limit=2700
[ "$solver" = cuda ] && limit=900
for pair in $(seq "$first" "$pairs"); do
  for side in B A; do
    label="pair-$solver-$pair$side"
    mkdir -p "$out/dump-$label"
    unset SOLVER_SAMPLE SOLVER_SAMPLE_SETTLE SOLVER_SAMPLE_SCALES TISSUE_ORIGIN_REACH TISSUE_FILL \
      TISSUE_INSERTION
    if [ "$side" = B ]; then
      export TISSUE_ORIGIN_REACH=off TISSUE_FILL=sampled TISSUE_INSERTION=nodes
    fi
    SOLVER_DUMP="$out/dump-$label" \
      "$here/tools/research/t30/run_cost.sh" "$label" "$binary" "$limit" "$solver"
    echo "$label $side $(tail -1 "$out/$label.log")" >> "$out/pairs-$solver.done"
  done
done
