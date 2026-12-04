#!/usr/bin/env bash
# Lane GPU6: the CPU path's state files (`SOLVER_DUMP`) from two builds of
# `solver_cost.rs`, one after the other, then compared byte for byte.
# Usage: cpu_bits.sh BASE_BINARY NEW_BINARY CAP_SECONDS
set -u
base=$1
new=$2
cap=$3
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/gpu6"
mkdir -p "$out/dump-base" "$out/dump-new"
export KENOMA_SOLVER=cpu RAYON_NUM_THREADS=8 TISSUE_PATH=near
cd "$here/crates/biomech_arm" || exit 1
for run in new base; do
  binary=$new
  [ "$run" = base ] && binary=$base
  SOLVER_DUMP="$out/dump-$run" timeout "$cap" nice -n 10 "$binary" --ignored --exact \
    measure_the_curl_setup_and_its_first_steps --nocapture > "$out/cpu-$run.log" 2>&1
  echo "exit $?" >> "$out/cpu-$run.log"
done
same=0
differ=0
for file in "$out"/dump-base/*.txt; do
  name=$(basename "$file")
  if cmp -s "$file" "$out/dump-new/$name"; then same=$((same + 1)); else differ=$((differ + 1)); echo "differs: $name"; fi
done
echo "state files byte for byte: $same; differing: $differ"
