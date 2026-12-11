#!/usr/bin/env bash
# Lane GPU8 (after GPU7's curl_chain.sh): the default curl on the GPU, capped,
# with the utilisation monitor beside it and the copies profiled.
# Usage: curl.sh LABEL BINARY CAP_SECONDS
# Writes target/gpu8/LABEL.{log,pid,csv,kenrun,ledger} in the worktree.
set -u
label=$1
binary=$2
cap=$3
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/gpu8"
mkdir -p "$out"
cd "$here/crates/biomech_arm" || exit 1
env KENOMA_SOLVER=cuda RAYON_NUM_THREADS=8 TISSUE_PATH=near,ledger TISSUE_VERBOSE=1 \
  TISSUE_TRACE=1 KENOMA_CUDA_KERNEL_PROFILE=1 KENOMA_CUDA_COPY_PROFILE=1 \
  KENOMA_CUDA_LIB="${KENOMA_CUDA_LIB:-/media/jeremy/OrangeCream/Linux Software/repos/owned/graphics-3d/Kenoma/.tools/cuda-13.2/lib}" \
  TISSUE_RECORDING_OUT="$out/$label.kenrun" TISSUE_LEDGER_OUT="$out/$label.ledger" \
  timeout "$cap" nice -n 10 "$binary" --ignored --exact \
  measure_the_tissue_elbow_curling_a_two_kilogram_weight --nocapture > "$out/$label.log" 2>&1 &
pid=$!
sleep 2
child=$(cat "/proc/$pid/task/$pid/children" 2>/dev/null | awk '{print $1}')
echo "$pid ${child:-} $(date -Is)" > "$out/$label.pid"
"$here/tools/research/gpu6/monitor.sh" "${child:-$pid}" "$out/$label.csv" "$cap"
wait "$pid"
echo "exit $? $(date -Is)" >> "$out/$label.log"
