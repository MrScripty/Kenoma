#!/usr/bin/env bash
# Tissue round T27: interleaved pairs of the curl's setup and 12 steps, the
# same binary with the tendon law by force (B, `TISSUE_TENDON_LAW=force`,
# the law before T27) and the tissue's measured law (A, `measured`), B A B A.
# Each run writes its state files (SOLVER_DUMP) so that runs of one side can
# be compared byte for byte. `T27_A` (optional) names another law for A.
# Usage: pairs.sh cpu|cuda BINARY PAIRS [FIRST_PAIR]
set -u
solver=$1
binary=$2
pairs=$3
first=${4:-1}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t27"
limit=2700
[ "$solver" = cuda ] && limit=900
for pair in $(seq "$first" "$pairs"); do
  for side in B A; do
    label="pair-$solver-$pair$side"
    mkdir -p "$out/dump-$label"
    law=force
    [ "$side" = A ] && law="${T27_A:-measured}"
    TISSUE_TENDON_LAW="$law" SOLVER_DUMP="$out/dump-$label" \
      "$here/tools/research/t27/run_cost.sh" "$label" "$binary" "$limit" "$solver"
    echo "$label $law $(tail -1 "$out/$label.log")" >> "$out/pairs-$solver.done"
  done
done
