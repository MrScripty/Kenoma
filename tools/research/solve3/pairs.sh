#!/usr/bin/env bash
# Lane SOLVE3: interleaved pairs of the curl's setup and 12 steps, the same
# binary without (B) and with (A) the internal tendons' stress cap, B A B A…
# Each run writes its state files (SOLVER_DUMP) so that every B run can be
# compared byte for byte with GPU9's.
# Usage: pairs.sh cpu|cuda BINARY PAIRS CAP_PASCALS [FIRST_PAIR]
set -u
solver=$1
binary=$2
pairs=$3
cap=$4
first=${5:-1}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/solve3"
limit=2400
[ "$solver" = cuda ] && limit=900
for pair in $(seq "$first" "$pairs"); do
  for side in B A; do
    label="pair-$solver-$pair$side"
    mkdir -p "$out/dump-$label"
    if [ "$side" = A ]; then
      TISSUE_TENDON_CAP="$cap" SOLVER_DUMP="$out/dump-$label" \
        "$here/tools/research/solve3/run_cost.sh" "$label" "$binary" "$limit" "$solver"
    else
      env -u TISSUE_TENDON_CAP SOLVER_DUMP="$out/dump-$label" \
        "$here/tools/research/solve3/run_cost.sh" "$label" "$binary" "$limit" "$solver"
    fi
    echo "$label $(tail -1 "$out/$label.log")" >> "$out/pairs-$solver.done"
  done
done
