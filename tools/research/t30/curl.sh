#!/usr/bin/env bash
# Tissue round T30 (T27's curl.sh): the whole default 2 kg curl on the CPU, to re-record
# `models/arm/recordings/elbow-curl.kenrun` with T30's defaults (fleshy
# origins at their surface, exact fills, biceps's anchored insertion),
# writing to target/t30. The
# recording and the energy ledger are copied into the model by hand once
# judged; the run's own steps are in its log.
# Usage: curl.sh BINARY CAP_SECONDS [NAME]
# Writes target/t30/NAME.{log,kenrun,ledger,pid,load} in the worktree (NAME
# curl-cpu by default). The pid file holds the PID of the run's `timeout`,
# which passes a TERM on to the run.
set -u
binary=$1
cap=$2
name=${3:-curl-cpu}
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t30"
mkdir -p "$out"
uptime > "$out/$name.load"
cd "$here/crates/biomech_arm" || exit 1
env KENOMA_SOLVER=cpu RAYON_NUM_THREADS=8 TISSUE_PATH=near,ledger TISSUE_VERBOSE=1 \
  TISSUE_RECORDING_OUT="$out/$name.kenrun" TISSUE_LEDGER_OUT="$out/$name.ledger" \
  timeout "$cap" nice -n 10 "$binary" --ignored --exact \
  measure_the_tissue_elbow_curling_a_two_kilogram_weight --nocapture > "$out/$name.log" 2>&1 &
pid=$!
echo "$pid $(date -Is) T30 defaults" > "$out/$name.pid"
wait "$pid"
status=$?
echo "exit $status $(date -Is)" >> "$out/$name.log"
uptime >> "$out/$name.load"
# The run's own status (the owner's review of T30): the recording is
# written before the test's checks, so only a run that exits 0 may be
# promoted to models/arm/recordings/.
exit "$status"
