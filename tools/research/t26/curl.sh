#!/usr/bin/env bash
# Tissue round T26: the whole default 2 kg curl on the CPU, to re-record
# `models/arm/recordings/elbow-curl.kenrun` with the internal tendons' new
# force. The recording and the energy ledger go to target/t26 and are copied
# into the model by hand once judged; the run's own steps are in its log.
# Usage: curl.sh BINARY CAP_SECONDS
# Writes target/t26/curl-cpu.{log,kenrun,ledger,pid,load} in the worktree.
set -u
binary=$1
cap=$2
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t26"
mkdir -p "$out"
uptime > "$out/curl-cpu.load"
cd "$here/crates/biomech_arm" || exit 1
env KENOMA_SOLVER=cpu RAYON_NUM_THREADS=8 TISSUE_PATH=near,ledger TISSUE_VERBOSE=1 \
  TISSUE_RECORDING_OUT="$out/curl-cpu.kenrun" TISSUE_LEDGER_OUT="$out/curl-cpu.ledger" \
  timeout "$cap" nice -n 10 "$binary" --ignored --exact \
  measure_the_tissue_elbow_curling_a_two_kilogram_weight --nocapture > "$out/curl-cpu.log" 2>&1 &
pid=$!
echo "$pid $(date -Is)" > "$out/curl-cpu.pid"
wait "$pid"
echo "exit $? $(date -Is)" >> "$out/curl-cpu.log"
uptime >> "$out/curl-cpu.load"
