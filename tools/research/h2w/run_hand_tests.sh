#!/usr/bin/env bash
# Hand round H2w: run every hand test binary, ignored tests included, one
# thread, output kept, into OUT_DIR/<label>_<binary>.log. Used for the
# before/after diff of every printed line.
#
#   tools/research/h2w/run_hand_tests.sh OUT_DIR LABEL
set -u
out=${1:?output directory}
label=${2:?label}
mkdir -p "$out"
for binary in hand_h2 hand_h2_grip hand_h2k hand_lp grasp; do
    CARGO_INCREMENTAL=0 nice -n 10 cargo test --profile measure -j 2 -p biomech_arm \
        --test "$binary" -- --include-ignored --nocapture --test-threads=1 \
        > "$out/${label}_${binary}.log" 2>&1
    echo "$binary: $(grep -E '^test result' "$out/${label}_${binary}.log")"
done
