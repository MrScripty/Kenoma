#!/usr/bin/env bash
# Lane F1 (T27's pairs.sh): interleaved pairs of the curl's setup and 12
# steps, the same binary with the sampled fills (B, `TISSUE_FILL=sampled`,
# the rule before F1) and the exact fills (A, `exact`, the default since),
# B A B A. Each run writes its state files (SOLVER_DUMP) so that runs of one
# side can be compared byte for byte.
# Usage: pairs.sh cpu|cuda BINARY PAIRS [FIRST_PAIR]
set -u
solver=$1
binary=$2
pairs=$3
first=${4:-1}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/f1"
mkdir -p "$out"
limit=2700
[ "$solver" = cuda ] && limit=900
for pair in $(seq "$first" "$pairs"); do
  for side in B A; do
    label="pair-$solver-$pair$side"
    mkdir -p "$out/dump-$label"
    fill=sampled
    [ "$side" = A ] && fill=exact
    TISSUE_FILL="$fill" SOLVER_DUMP="$out/dump-$label" \
      "$here/tools/research/f1/run_cost.sh" "$label" "$binary" "$limit" "$solver"
    echo "$label $fill $(tail -1 "$out/$label.log")" >> "$out/pairs-$solver.done"
  done
done
