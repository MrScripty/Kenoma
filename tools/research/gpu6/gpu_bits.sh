#!/usr/bin/env bash
# Lane GPU6: the GPU path's state files (`SOLVER_DUMP`) from two builds of
# `solver_cost.rs`, the new one with the utilisation monitor (its timings
# are this lane's figures), then compared byte for byte.
# Usage: gpu_bits.sh OLD_BINARY NEW_BINARY LABEL CAP_SECONDS
set -u
old=$1
new=$2
label=$3
cap=$4
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/gpu6"
mkdir -p "$out/gdump-old" "$out/gdump-new"
SOLVER_DUMP="$out/gdump-new" "$here/tools/research/gpu6/run_cost.sh" "$label" "$new" "$cap" cuda
export KENOMA_SOLVER=cuda RAYON_NUM_THREADS=8 TISSUE_PATH=near
cd "$here/crates/biomech_arm" || exit 1
SOLVER_DUMP="$out/gdump-old" timeout "$cap" nice -n 10 "$old" --ignored --exact \
  measure_the_curl_setup_and_its_first_steps --nocapture > "$out/$label-old.log" 2>&1
echo "exit $?" >> "$out/$label-old.log"
same=0
differ=0
for file in "$out"/gdump-old/*.txt; do
  name=$(basename "$file")
  if cmp -s "$file" "$out/gdump-new/$name"; then same=$((same + 1)); else differ=$((differ + 1)); echo "differs: $name"; fi
done
echo "state files byte for byte: $same; differing: $differ"
