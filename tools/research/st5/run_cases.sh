#!/usr/bin/env bash
# ST5: runs `measure_the_site_medians` (crates/biomech_arm/tests/soft_tissue_probe.rs) once per case and appends
# the site lines to a log. Each argument is one case: space-separated ST4_*/ST5_* settings, e.g.
#
#     tools/research/st5/run_cases.sh tools/research/st5/out/brackets_plane.txt "ST4_SECTION=plane" \
#         "ST4_SECTION=plane ST5_MUSCLE=standin"
#
# Run from the repository root with the workspace's cargo on PATH; one case at a time (nice 10, -j 4).
set -u
log="$1"
shift
for case in "$@"; do
    echo "== $case" >> "$log"
    # shellcheck disable=SC2086
    env $case CARGO_INCREMENTAL=0 nice -n 10 cargo test --profile measure --features biomech/parallel -j 4 \
        -p biomech_arm --test soft_tissue_probe -- --ignored --nocapture measure_the_site_medians 2>&1 \
        | grep -E "^(UA|LA)_|^(Full|PlaneStrain),|no result|panicked" >> "$log"
done
