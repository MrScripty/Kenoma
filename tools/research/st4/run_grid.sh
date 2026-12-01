#!/usr/bin/env bash
# Since ST5 the probe's muscle is the solver's own by default; ST4's isotropic wedges are ST5_MUSCLE=wedges with
# ST4_MU_MUSCLE=UA_A=2923,UA_P=2950,LA_A=3658,LA_P=5532 (R25b's linear fit, ST4's runs).
# ST4 step 0: every MULTIS arm trial in the solver's plane-strain section on a grid of moduli, for
# `fit_probe.py`. Writes <out dir>/grid_f<mu_fat Pa>_m<muscle scale>.csv. Extra ST4_* settings may be given in
# the environment (the section, the layers and the pre-stretch default to ST4's design).
#
#     tools/research/st4/run_grid.sh target/st4/grid
#
# Run from the repository root with the workspace's cargo on PATH; one grid point at a time.
set -eu
out="$(realpath -m "$1")"
mkdir -p "$out"
fats="${ST4_GRID_FAT:-3000 4500 6750}"
scales="${ST4_GRID_MUSCLE:-0.6 0.85 1.2}"
for f in $fats; do
    for s in $scales; do
        file="$out/grid_f${f}_m${s}.csv"
        if [ -s "$file" ]; then
            continue
        fi
        muscle=$(python3 -I -c "print(','.join(f'{k}={v * $s:.1f}' for k, v in [('UA_A', 2923), ('UA_P', 2950), ('LA_A', 3658), ('LA_P', 5532)]))")
        # The test runs in its crate's directory: the output path is absolute.
        ST4_SECTION=${ST4_SECTION:-plane} ST4_FAT_PER_MM=${ST4_FAT_PER_MM:-1} ST4_MU_FAT=$f ST4_MU_MUSCLE=$muscle \
            ST4_OUT="$file.part" ST4_THREADS=${ST4_THREADS:-10} RAYON_NUM_THREADS=1 CARGO_INCREMENTAL=0 nice -n 10 \
            cargo test --profile measure --features biomech/parallel -j 4 -p biomech_arm --test soft_tissue_probe -- \
            --ignored --nocapture measure_every_trial 2>&1 | grep -E "^wrote|panicked" || true
        mv "$file.part" "$file"
    done
done
