#!/usr/bin/env bash
# Lane GPU7: once the run whose PID is given has ended, the default curl on
# the GPU and then the curl with GPU5's covering options, one after the
# other, each capped, each with the utilisation monitor beside it.
# Usage: curl_chain.sh WAIT_PID BINARY CAP_SECONDS
# Writes target/gpu7/curl-gpu.* and curl-gpu-cover.* in the worktree.
set -u
wait_pid=$1
binary=$2
cap=$3
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/gpu7"
while kill -0 "$wait_pid" 2>/dev/null; do sleep 30; done
run() {
  label=$1
  shift
  (
    cd "$here/crates/biomech_arm" || exit 1
    env KENOMA_SOLVER=cuda RAYON_NUM_THREADS=8 TISSUE_PATH=near,ledger TISSUE_VERBOSE=1 \
      TISSUE_TRACE=1 KENOMA_CUDA_KERNEL_PROFILE=1 \
      KENOMA_CUDA_LIB="${KENOMA_CUDA_LIB:-/media/jeremy/OrangeCream/Linux Software/repos/owned/graphics-3d/Kenoma/.tools/cuda-13.2/lib}" \
      TISSUE_RECORDING_OUT="$out/$label.kenrun" TISSUE_LEDGER_OUT="$out/$label.ledger" "$@" \
      timeout "$cap" nice -n 10 "$binary" --ignored --exact \
      measure_the_tissue_elbow_curling_a_two_kilogram_weight --nocapture > "$out/$label.log" 2>&1 &
    pid=$!
    sleep 2
    child=$(cat "/proc/$pid/task/$pid/children" 2>/dev/null | awk '{print $1}')
    echo "$pid ${child:-} $(date -Is)" > "$out/$label.pid"
    "$here/tools/research/gpu6/monitor.sh" "${child:-$pid}" "$out/$label.csv" "$cap"
    wait "$pid"
    echo "exit $? $(date -Is)" >> "$out/$label.log"
  )
}
run curl-gpu
run curl-gpu-cover KENOMA_CUDA_COVER=on KENOMA_CUDA_SHARE=on
echo "chain done $(date -Is)" >> "$out/curl-chain.done"
