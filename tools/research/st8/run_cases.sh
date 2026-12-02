#!/usr/bin/env bash
# ST8: runs `measure_the_site_medians` (crates/biomech_arm/tests/soft_tissue_probe.rs) once per case and appends
# the site lines to a log as each site finishes (line-buffered, so that an interrupted run keeps its finished
# sites). Each argument is one case: space-separated ST4_*/ST5_*/ST6_*/ST7_*/ST8_* settings, e.g.
#
#     tools/research/st8/run_cases.sh tools/research/st8/out/ua_a.txt "ST4_SECTION=plane" \
#         "ST4_SECTION=plane ST8_PROBE=free"
#
# Run from the repository root with the workspace's cargo on PATH; one case at a time (nice 10, -j 2: the
# machine is shared).
set -u
log="$1"
shift
for case in "$@"; do
    echo "== $case ($(date -u +%FT%TZ))" >> "$log"
    # shellcheck disable=SC2086
    env $case CARGO_INCREMENTAL=0 nice -n 10 cargo test --profile measure --features biomech/parallel -j 2 \
        -p biomech_arm --test soft_tissue_probe -- --ignored --nocapture measure_the_site_medians 2>&1 \
        | grep --line-buffered -E "^(UA|LA)_|^(Full|PlaneStrain),|no result|panicked" >> "$log"
done
