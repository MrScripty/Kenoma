#!/usr/bin/env bash
# Lane V1 (XR1's proposal K2): the CPU's audit of the card's accepted
# balances (`KENOMA_CUDA_AUDIT=1`), on `solver_cost.rs`'s runs on the card
# (`KENOMA_SOLVER=cuda`, `TISSUE_PATH=near`, 8 mm cubes):
#
#   off  the setup and 12 steps with the audit off (state files in
#        target/v1/off/);
#   on   the same with the audit on (target/v1/on/): the 28 state files
#        must equal off's byte for byte (the audit changes nothing on the
#        path);
#   s085 the move sample to 87° with the curl's activations at 0.85 s, and
#   s110 to 108° at 1.10 s (`SOLVER_SAMPLE=move:DEGREES:SECONDS`): the
#        stretch 0.84–1.10 s where T26's curls part, sampled without a
#        whole curl (the owner's rule), audit on.
#
# Usage: audit.sh BINARY CAP_SECONDS [JOB...]   (all four by default)
# BINARY is solver_cost's test binary built with
# `--features biomech/cuda,biomech/parallel` in the measure profile. Each
# run has the wall-clock cap; logs in target/v1/run-JOB.log. Summarise with
# audit_table.py.
set -u
binary=$1
cap=$2
shift 2
jobs=("$@")
[ ${#jobs[@]} -gt 0 ] || jobs=(off on s085 s110)
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/v1"
mkdir -p "$out"
test=measure_the_curl_setup_and_its_first_steps
for job in "${jobs[@]}"; do
  case "$job" in
    off) env=(KENOMA_CUDA_AUDIT=0 SOLVER_DUMP="$out/off" SOLVER_LABEL=off) ; mkdir -p "$out/off" ;;
    on) env=(KENOMA_CUDA_AUDIT=1 SOLVER_DUMP="$out/on" SOLVER_LABEL=on) ; mkdir -p "$out/on" ;;
    s085) env=(KENOMA_CUDA_AUDIT=1 SOLVER_SAMPLE=move:87:0.85) ;;
    s110) env=(KENOMA_CUDA_AUDIT=1 SOLVER_SAMPLE=move:108:1.10) ;;
    *) echo "unknown job $job" >&2; exit 2 ;;
  esac
  echo "$job: $(date -Is), load $(cut -d' ' -f1-3 /proc/loadavg)"
  env "${env[@]}" KENOMA_SOLVER=cuda TISSUE_PATH=near \
    timeout "$cap" nice -n 10 "$binary" --ignored --nocapture --test-threads 1 --exact "$test" \
    > "$out/run-$job.log" 2>&1
  echo "$job: exit $? at $(date -Is), load $(cut -d' ' -f1-3 /proc/loadavg)"
done
