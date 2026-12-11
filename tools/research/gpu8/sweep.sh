#!/usr/bin/env bash
# Lane GPU8: the setup and 12 steps once for each setting of one
# environment variable, one run after the other, each capped, each with its
# load recorded and its states dumped for a byte-for-byte comparison.
# Usage: sweep.sh BINARY CAP_SECONDS VARIABLE LABEL=VALUE...
# Writes target/gpu8/LABEL.{log,csv,pid,load} and target/gpu8/dump-LABEL/.
set -u
binary=$1
cap=$2
variable=$3
shift 3
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/gpu8"
for pair in "$@"; do
  label=${pair%%=*}
  value=${pair#*=}
  uptime > "$out/$label.load"
  env "$variable=$value" SOLVER_DUMP="$out/dump-$label" \
    "$here/tools/research/gpu8/run_cost.sh" "$label" "$binary" "$cap" cuda
  uptime >> "$out/$label.load"
done
echo "sweep done $(date -Is)" >> "$out/sweep.done"
