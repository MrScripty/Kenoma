#!/usr/bin/env bash
# ST9: runs the staged 2 kg curl (`measure_the_tissue_elbow_curling_a_two_kilogram_weight`,
# crates/biomech_arm/tests/tissue_lift.rs) with the settings given as the first argument (space-separated environment
# assignments, e.g. "TISSUE_SOFT=skin,membranous:settled TISSUE_VERBOSE=1") and appends its output, line-buffered, to the
# log given as the second, with a header and a footer line. The recording goes to the scratch file
# `TISSUE_RECORDING_OUT` names in the settings, never to the committed one. Run from the repository root with the
# workspace's cargo on PATH; one run at a time (nice 10, -j 2: the machine is shared).
set -u
settings="$1"
log="$2"
echo "== $settings ($(date -u +%FT%TZ)), base $(git rev-parse --short HEAD)" >> "$log"
# shellcheck disable=SC2086
env $settings CARGO_INCREMENTAL=0 nice -n 10 cargo test --profile measure --features biomech/parallel -j 2 \
    -p biomech_arm --test tissue_lift -- --ignored --nocapture measure_the_tissue_elbow_curling_a_two_kilogram_weight \
    2>&1 | grep --line-buffered -vE "^\s*(Compiling|Running|Finished|running 1 test)|has been running" >> "$log"
echo "== exit ${PIPESTATUS[0]} ($(date -u +%FT%TZ))" >> "$log"
