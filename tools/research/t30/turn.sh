#!/usr/bin/env bash
# Tissue round T30: one body (or several, each alone) turned to the given
# angles and activations by `measure_how_a_body_turns_the_elbow`
# (tests/tissue_muscles.rs), on the CPU, capped, written to
# target/t30/turn-LABEL.log with the load before and after; the PID goes
# to target/t30/pids.txt. The environment passes through
# (TISSUE_ORIGIN_REACH, TISSUE_FILL, TISSUE_INSERTION, TISSUE_SPACING, ...).
# Usage: turn.sh LABEL BINARY CAP_SECONDS MUSCLES ANGLES ACTIVATIONS
set -u
label=$1
binary=$2
cap=$3
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t30"
mkdir -p "$out"
export TISSUE_MUSCLES="$4" TISSUE_ANGLES="$5" TISSUE_ACTIVATIONS="$6"
export RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-8}"
log="$out/turn-$label.log"
cd "$here/crates/biomech_arm" || exit 1
{ uptime; env | grep '^TISSUE_' | sort; } > "$log"
timeout "$cap" nice -n 10 "$binary" --ignored --exact measure_how_a_body_turns_the_elbow \
  --nocapture >> "$log" 2>&1 &
pid=$!
echo "$pid $(date -Is) $label" >> "$out/pids.txt"
wait "$pid"
echo "exit $?" >> "$log"
uptime >> "$log"
