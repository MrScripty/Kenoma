#!/usr/bin/env bash
# Tissue round T26: the whole default 2 kg curl on the CPU, to re-record
# `models/arm/recordings/elbow-curl.kenrun` with the internal tendons' new
# force. The recording and the energy ledger go to target/t26 and are copied
# into the model by hand once judged; the run's own steps are in its log.
# Usage: curl.sh BINARY CAP_SECONDS [NAME]
# Writes target/t26/NAME.{log,kenrun,ledger,pid,load} in the worktree (NAME
# curl-cpu by default). Switches in the caller's environment, such as
# TISSUE_TENDON_FORCE=whole for the old rule's control curl, pass through.
set -u
binary=$1
cap=$2
name=${3:-curl-cpu}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t26"
mkdir -p "$out"
uptime > "$out/$name.load"
cd "$here/crates/biomech_arm" || exit 1
env KENOMA_SOLVER=cpu RAYON_NUM_THREADS=8 TISSUE_PATH=near,ledger TISSUE_VERBOSE=1 \
  TISSUE_RECORDING_OUT="$out/$name.kenrun" TISSUE_LEDGER_OUT="$out/$name.ledger" \
  timeout "$cap" nice -n 10 "$binary" --ignored --exact \
  measure_the_tissue_elbow_curling_a_two_kilogram_weight --nocapture > "$out/$name.log" 2>&1 &
pid=$!
echo "$pid $(date -Is)" > "$out/$name.pid"
wait "$pid"
echo "exit $? $(date -Is)" >> "$out/$name.log"
uptime >> "$out/$name.load"
