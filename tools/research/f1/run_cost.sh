#!/usr/bin/env bash
# Lane F1 (T27's run_cost.sh): the curl's setup and first steps from
# `solver_cost.rs` on the chosen back end, with the load and the card's
# other users recorded at the start and the end.
# Usage: run_cost.sh LABEL BINARY CAP_SECONDS [cpu|cuda]
# Writes target/f1/LABEL.{log,load,gpu,pid} in the worktree; the
# environment passes through (TISSUE_FILL, TISSUE_PATH, SOLVER_DUMP, ...).
set -u
label=$1
binary=$2
cap=$3
solver=${4:-cuda}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/f1"
mkdir -p "$out"
export KENOMA_SOLVER="$solver"
export RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-8}"
export TISSUE_PATH="${TISSUE_PATH:-near}"
export KENOMA_CUDA_LIB="${KENOMA_CUDA_LIB:-/media/jeremy/OrangeCream/Linux Software/repos/owned/graphics-3d/Kenoma/.tools/cuda-13.2/lib}"
uptime > "$out/$label.load"
nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader > "$out/$label.gpu" 2>&1
cd "$here/crates/biomech_arm" || exit 1
timeout "$cap" nice -n 10 "$binary" --ignored --exact measure_the_curl_setup_and_its_first_steps \
  --nocapture > "$out/$label.log" 2>&1 &
pid=$!
echo "$pid $(date -Is) TISSUE_FILL=${TISSUE_FILL:-} (default exact)" > "$out/$label.pid"
wait "$pid"
echo "exit $?" >> "$out/$label.log"
uptime >> "$out/$label.load"
nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader >> "$out/$label.gpu" 2>&1
