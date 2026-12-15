#!/usr/bin/env bash
# Tissue round T30 (from T29) (F1's script): the single-muscle tests that compare with
# measurement, under the fills given (TISSUE_FILL=exact|sampled) and the
# origin binding given (TISSUE_ORIGIN_REACH=on|off), one after another, each
# capped, written to target/t30/tests-FILL-REACH-NAME.log.
#   beside    measure_single_muscles_beside_their_line_muscles, brachialis
#             and the long head of biceps, 8 mm, 90° and 110°, activation 0.8
#   pennation measure_pennation_and_shape_under_contraction (herbert1995)
#   ettema    the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do
#   murray    the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do
# Usage: measured_tests.sh FILL REACH BINARY [NAME ...]
set -u
law=$1
reach=$2
binary=$3
shift 3
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t30"
mkdir -p "$out"
export TISSUE_FILL="$law"
export TISSUE_ORIGIN_REACH="$reach"
export RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-8}"
cd "$here/crates/biomech_arm" || exit 1
for name in "$@"; do
  log="$out/tests-$law-$reach-$name.log"
  uptime > "$log"
  case "$name" in
    beside)
      TISSUE_MUSCLES=brachialis,biceps_long TISSUE_SPACINGS=0.008 TISSUE_ANGLES=90,110 \
        TISSUE_ACTIVATIONS=0.8 timeout 5400 nice -n 10 "$binary" --ignored --exact \
        measure_single_muscles_beside_their_line_muscles --nocapture >> "$log" 2>&1 ;;
    pennation)
      timeout 3600 nice -n 10 "$binary" --ignored --exact \
        measure_pennation_and_shape_under_contraction --nocapture >> "$log" 2>&1 ;;
    ettema)
      timeout 3600 nice -n 10 "$binary" --ignored --exact \
        the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do --nocapture >> "$log" 2>&1 ;;
    murray)
      timeout 5400 nice -n 10 "$binary" --ignored --exact \
        the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do --nocapture >> "$log" 2>&1 ;;
    *) echo "unknown test $name" >> "$log" ;;
  esac
  echo "exit $?" >> "$log"
  uptime >> "$log"
  echo "$law $reach $name $(tail -2 "$log" | head -1)" >> "$out/tests.done"
done
