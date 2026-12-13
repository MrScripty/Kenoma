#!/usr/bin/env bash
# Tissue round T26 (task B): the curl's setup and 12 steps with the smallest
# cube weight (the finite cell method's alpha, `TISSUE_MIN_FILL`) at each
# value given, one after the other, on the chosen back end. The rest is the
# default (the internal tendons' force of the fibres that have ended).
# `T26_CONDITION=N` estimates the condition number of every N-th matrix the
# CPU factorises (`KENOMA_CONDITION`, the CPU only).
# Usage: alpha.sh cpu|cuda BINARY CAP_SECONDS VALUE...
set -u
solver=$1
binary=$2
cap=$3
shift 3
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t26"
for value in "$@"; do
  label="alpha-$solver-$value"
  if [ -n "${T26_CONDITION:-}" ]; then
    label="$label-condition"
    KENOMA_CONDITION="$T26_CONDITION" TISSUE_MIN_FILL="$value" \
      "$here/tools/research/t26/run_cost.sh" "$label" "$binary" "$cap" "$solver"
  else
    TISSUE_MIN_FILL="$value" "$here/tools/research/t26/run_cost.sh" "$label" "$binary" "$cap" "$solver"
  fi
  echo "$label $(tail -1 "$out/$label.log")" >> "$out/alpha.done"
done
