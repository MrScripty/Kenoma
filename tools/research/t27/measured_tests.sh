#!/usr/bin/env bash
# Tissue round T27: the single-muscle tests that compare with measurement,
# under the tendon law given (TISSUE_TENDON_LAW), one after another, each
# capped, written to target/t27/tests-LAW-NAME.log.
#   beside    measure_single_muscles_beside_their_line_muscles, brachialis
#             and the long head of biceps, 8 mm, 90° and 110°, activation 0.8
#             (T26 section 8's cases)
#   pennation measure_pennation_and_shape_under_contraction (herbert1995)
#   ettema    the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do
#   murray    the_three_heads_of_triceps_turn_the_elbow_as_murrays_ten_arms_do
# Usage: measured_tests.sh LAW BINARY [NAME ...]
set -u
law=$1
binary=$2
shift 2
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/t27"
export TISSUE_TENDON_LAW="$law"
export RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-8}"
cd "$here/crates/biomech_arm" || exit 1
for name in "$@"; do
  log="$out/tests-$law-$name.log"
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
  echo "$law $name $(tail -2 "$log" | head -1)" >> "$out/tests.done"
done
