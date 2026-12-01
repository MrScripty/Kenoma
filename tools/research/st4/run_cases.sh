#!/usr/bin/env bash
# Since ST5 the probe's muscle is the solver's own by default; ST4's isotropic wedges are ST5_MUSCLE=wedges with
# ST4_MU_MUSCLE=UA_A=2923,UA_P=2950,LA_A=3658,LA_P=5532 (R25b's linear fit, ST4's runs).
# ST4: runs `measure_the_site_medians` (crates/biomech_arm/tests/soft_tissue_probe.rs) once per case and appends the
# site lines to a log. Each argument is one case: space-separated ST4_* settings, e.g.
#
#     tools/research/st4/run_cases.sh target/st4/cases.log "ST4_SECTION=plane" "ST4_SECTION=plane ST4_CROSSED=1"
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
