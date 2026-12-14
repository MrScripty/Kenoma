#!/usr/bin/env bash
# Tissue round T27: the accuracy samples, one after another, each a move
# sample of `solver_cost.rs` (`SOLVER_SAMPLE=move:DEGREES:SECONDS`) under a
# tendon law, written by run_cost.sh to target/t27/LABEL.*.
# Each line of JOBS is: LABEL LAW FORCE SAMPLE RECORDING SCALES
#   LAW        TISSUE_TENDON_LAW (force, measured, measured-internal)
#   FORCE      TISSUE_TENDON_FORCE (inserted, the default; whole, the rule
#              before T26)
#   SAMPLE     DEGREES:SECONDS
#   RECORDING  a .kenrun for the activations, or - for the committed curl
#   SCALES     SOLVER_SAMPLE_SCALES, or - for none
# Usage: samples.sh cpu|cuda BINARY CAP_SECONDS JOBS
set -u
solver=$1
binary=$2
cap=$3
jobs=$4
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t27"
while read -r label law force sample recording scales; do
  [ -z "$label" ] && continue
  case "$label" in \#*) continue ;; esac
  if [ "$recording" = - ]; then unset SOLVER_SAMPLE_RECORDING; else export SOLVER_SAMPLE_RECORDING="$recording"; fi
  if [ "$scales" = - ]; then unset SOLVER_SAMPLE_SCALES; else export SOLVER_SAMPLE_SCALES="$scales"; fi
  TISSUE_TENDON_LAW="$law" TISSUE_TENDON_FORCE="$force" SOLVER_SAMPLE="move:$sample" \
    "$here/tools/research/t27/run_cost.sh" "$label" "$binary" "$cap" "$solver"
  echo "$label $law $force $sample $(tail -1 "$out/$label.log")" >> "$out/samples-$solver.done"
done < "$jobs"
