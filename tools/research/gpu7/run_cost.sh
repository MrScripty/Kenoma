#!/usr/bin/env bash
# Lane GPU7 (after GPU6): the curl's setup and first steps (`solver_cost.rs`) on the
# chosen back end, with the utilisation monitor beside it.
# Usage: run_cost.sh LABEL BINARY CAP_SECONDS [cpu|cuda]
# Writes target/gpu7/LABEL.log, LABEL.csv and LABEL.pid in the worktree.
set -u
label=$1
binary=$2
cap=$3
solver=${4:-cuda}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/gpu7"
mkdir -p "$out"
export KENOMA_SOLVER="$solver"
export RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-8}"
export TISSUE_PATH="${TISSUE_PATH:-near}"
export KENOMA_CUDA_TERM_PROFILE="${KENOMA_CUDA_TERM_PROFILE:-1}"
export KENOMA_CUDA_LIB="${KENOMA_CUDA_LIB:-/media/jeremy/OrangeCream/Linux Software/repos/owned/graphics-3d/Kenoma/.tools/cuda-13.2/lib}"
cd "$here/crates/biomech_arm" || exit 1
timeout "$cap" nice -n 10 "$binary" --ignored --exact measure_the_curl_setup_and_its_first_steps \
  --nocapture > "$out/$label.log" 2>&1 &
pid=$!
sleep 2
# The test binary itself: `timeout`'s child (`nice` replaces itself by it).
child=$(cat "/proc/$pid/task/$pid/children" 2>/dev/null | awk '{print $1}')
echo "$pid ${child:-}" > "$out/$label.pid"
"$here/tools/research/gpu6/monitor.sh" "${child:-$pid}" "$out/$label.csv" "$cap"
wait "$pid"
echo "exit $?" >> "$out/$label.log"
