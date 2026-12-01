#!/usr/bin/env bash
# Since ST5 the probe's muscle is the solver's own by default; ST4's isotropic wedges are ST5_MUSCLE=wedges with
# ST4_MU_MUSCLE=UA_A=2923,UA_P=2950,LA_A=3658,LA_P=5532 (R25b's linear fit, ST4's runs).
# ST4: the first N arm trials (`ST4_ONLY`, 40) at one pair of moduli under the case the environment names, for
# checking how many reach a balance; prints the trials that fail and the count.
#
#     ST4_MU_FAT=4000 ST4_MUSCLE_SCALE=0.75 tools/research/st4/run_sample.sh target/st4/sample.csv
set -u
out="$(realpath -m "$1")"
s="${ST4_MUSCLE_SCALE:-1}"
muscle=$(python3 -I -c "print(','.join(f'{k}={v * $s:.1f}' for k, v in [('UA_A', 2923), ('UA_P', 2950), ('LA_A', 3658), ('LA_P', 5532)]))")
ST4_ONLY=${ST4_ONLY:-40} ST4_SECTION=${ST4_SECTION:-plane} ST4_FAT_PER_MM=${ST4_FAT_PER_MM:-1} ST4_MU_MUSCLE=$muscle \
    ST4_OUT="$out" ST4_THREADS=${ST4_THREADS:-10} RAYON_NUM_THREADS=1 CARGO_INCREMENTAL=0 nice -n 10 cargo test \
    --profile measure --features biomech/parallel -j 4 -p biomech_arm --test soft_tissue_probe -- --ignored --nocapture \
    measure_every_trial 2>&1 | grep -E "^error|panicked"
awk -F, 'NR>1 {n++; s+=$15; if ($16!="") {e++; print $1, substr($16,1,110)}} END {printf "%d trials, %d failed, %.1f s each\n", n, e, s/n}' "$out"
