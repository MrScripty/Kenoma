#!/usr/bin/env bash
# Tissue round T26 (from SOLVE3's pairs.sh): interleaved pairs of the curl's
# setup and 12 steps, the same binary with the internal tendons scaled to the
# whole peak force (B, `TISSUE_TENDON_FORCE=whole`) and to the force of the
# fibres that have ended by each station (A, `inserted`), B A B A ...
# Each run writes its state files (SOLVER_DUMP) so that runs of one side can
# be compared byte for byte. `T26_EXTRA` (optional) is passed to both sides'
# environment, e.g. `KENOMA_CONSISTENCY=...`.
# Usage: pairs.sh cpu|cuda BINARY PAIRS [FIRST_PAIR]
set -u
solver=$1
binary=$2
pairs=$3
first=${4:-1}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t26"
limit=2700
[ "$solver" = cuda ] && limit=900
for pair in $(seq "$first" "$pairs"); do
  for side in B A; do
    label="pair-$solver-$pair$side"
    mkdir -p "$out/dump-$label"
    force=whole
    [ "$side" = A ] && force=inserted
    TISSUE_TENDON_FORCE="$force" SOLVER_DUMP="$out/dump-$label" \
      "$here/tools/research/t26/run_cost.sh" "$label" "$binary" "$limit" "$solver"
    echo "$label $(tail -1 "$out/$label.log")" >> "$out/pairs-$solver.done"
  done
done
