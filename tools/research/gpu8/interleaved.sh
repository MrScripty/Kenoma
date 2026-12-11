#!/usr/bin/env bash
# Lane GPU8: before and after interleaved (B A B A ...), PAIRS pairs of the
# setup and 12 steps, each with its load and the card's other users recorded.
# Usage: interleaved.sh BEFORE_BINARY AFTER_BINARY PAIRS PREFIX
# Writes target/gpu8/PREFIX-{b,a}N.{log,load,gpu,csv,pid} and PREFIX.done.
set -u
before=$1
after=$2
pairs=$3
prefix=$4
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/gpu8"
echo "interleaved.sh $$ $(date -Is)" > "$out/$prefix.pid"
export KENOMA_CUDA_KERNEL_PROFILE=1 KENOMA_CUDA_COPY_PROFILE=1
for n in $(seq 1 "$pairs"); do
  for side in b a; do
    if [ "$side" = b ]; then binary=$before; else binary=$after; fi
    label="$prefix-$side$n"
    uptime > "$out/$label.load"
    nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader > "$out/$label.gpu" 2>&1
    SOLVER_DUMP="$out/dump-$label" "$here/tools/research/gpu8/run_cost.sh" "$label" "$binary" 1200 cuda
    uptime >> "$out/$label.load"
    nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader >> "$out/$label.gpu" 2>&1
  done
done
date -Is > "$out/$prefix.done"
