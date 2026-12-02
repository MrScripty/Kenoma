#!/usr/bin/env bash
# ST9: runs one ignored measurement of crates/biomech_arm/tests/tissue_soft.rs (default
# `measure_the_skin_and_fat_on_a_passive_sweep`) with the settings given as the first argument (space-separated
# environment assignments, e.g. "TISSUE_SOFT=skin TISSUE_SWEEP=12") and appends its output, line-buffered, to the log
# given as the second, with a header and a footer line. A third argument names another measurement.
# Run from the repository root with the workspace's cargo on PATH; one run at a time (nice 10, -j 2: the machine is
# shared).
set -u
settings="$1"
log="$2"
name="${3:-measure_the_skin_and_fat_on_a_passive_sweep}"
echo "== $settings ($(date -u +%FT%TZ))" >> "$log"
# shellcheck disable=SC2086
env $settings CARGO_INCREMENTAL=0 TISSUE_SOFT_BASELINE=off nice -n 10 cargo test --profile measure \
    --features biomech/parallel -j 2 -p biomech_arm --test tissue_soft -- --ignored --nocapture "$name" 2>&1 \
    | grep --line-buffered -vE "^\s*(Compiling|Running|Finished|running 1 test)|has been running" >> "$log"
echo "== exit ${PIPESTATUS[0]} ($(date -u +%FT%TZ))" >> "$log"
