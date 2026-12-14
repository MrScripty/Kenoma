#!/usr/bin/env bash
# Tissue round T28: the six flexors at the front of the elbow together at
# 110°, at the curl's activations at 1.70 s (`tests/tissue_muscles.rs`,
# `measure_the_flexors_together_at_the_front_of_the_elbow`, tissue round
# 18's measurement), on the CPU: every neighbouring pair kept apart; biceps
# left free of brachialis; and no pairs at all. One run at a time, each
# capped. Usage: together.sh BINARY CAP_SECONDS
set -u
binary=$1
cap=$2
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t28"
export TISSUE_ANGLES=110
export TISSUE_ACTIVATIONS=0.3687,0.2299,0.5916,0.4156,0.1242,0.1754
export RAYON_NUM_THREADS=8
run() {
  label=$1
  shift
  uptime > "$out/$label.load"
  env "$@" timeout "$cap" nice -n 10 "$binary" --ignored --nocapture --exact \
    measure_the_flexors_together_at_the_front_of_the_elbow > "$out/$label.log" 2>&1
  echo "exit $?" >> "$out/$label.log"
  uptime >> "$out/$label.load"
}
run t110 KENOMA_T28=pairs
run t110-drop TISSUE_DROP=biceps_long+brachialis,biceps_short+brachialis
run t110-none TISSUE_PAIRS=none
