#!/usr/bin/env bash
# Tissue round T30 (from T29) (T28's): sampled runs of `solver_cost.rs`, one after another,
# each written by run_cost.sh to target/t30/LABEL.*.
# Each line of JOBS is: LABEL SAMPLE SETTLE SCALES LAW [EXTRA]
#   SAMPLE   SOLVER_SAMPLE (move:DEGREES:SECONDS or replay:FROM:TO)
#   SETTLE   SOLVER_SAMPLE_SETTLE (N:DT), or - for none
#   SCALES   SOLVER_SAMPLE_SCALES, or - for none
#   LAW      TISSUE_TENDON_LAW (measured, the default; force)
#   EXTRA    further VAR=VALUE settings, separated by spaces (optional)
# Usage: samples.sh cpu|cuda BINARY CAP_SECONDS JOBS
set -u
solver=$1
binary=$2
cap=$3
jobs=$4
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t30"
mkdir -p "$out"
while read -r label sample settle scales law extra; do
  [ -z "$label" ] && continue
  case "$label" in \#*) continue ;; esac
  if [ "$settle" = - ]; then unset SOLVER_SAMPLE_SETTLE; else export SOLVER_SAMPLE_SETTLE="$settle"; fi
  if [ "$scales" = - ]; then unset SOLVER_SAMPLE_SCALES; else export SOLVER_SAMPLE_SCALES="$scales"; fi
  # shellcheck disable=SC2086
  env TISSUE_TENDON_LAW="$law" SOLVER_SAMPLE="$sample" $extra \
    "$here/tools/research/t30/run_cost.sh" "$label" "$binary" "$cap" "$solver"
  echo "$label $sample $settle $scales $law $extra | $(tail -1 "$out/$label.log")" >> "$out/samples-$solver.done"
done < "$jobs"
