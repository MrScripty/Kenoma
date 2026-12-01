#!/usr/bin/env bash
# Runs the workspace's tests with the tissue solver's CUDA back end selected,
# every pattern on the GPU however small (`KENOMA_CUDA_MIN_UNKNOWNS=0`), in
# the `measure` profile with the tissue's threads, as the CPU's runs are made.
#
#     tools/cuda/test.sh [CARGO TEST ARGUMENTS...]
#
# for example `tools/cuda/test.sh -p biomech --test tissue_contact`, or with
# no arguments the whole workspace. The back end announces itself on standard
# error (`KENOMA_SOLVER=cuda: the tissue's factorisations run on ...`), or says
# why it cannot run and falls back to the CPU. Needs the libraries of
# `tools/cuda/install.sh`.
set -euo pipefail
cd "$(dirname "$0")/../.."
if [ "$#" -eq 0 ]; then
  set -- --workspace
fi
KENOMA_SOLVER=cuda KENOMA_CUDA_MIN_UNKNOWNS="${KENOMA_CUDA_MIN_UNKNOWNS:-0}" CARGO_INCREMENTAL=0 \
  nice -n 10 cargo test --profile measure -j 4 --features biomech/parallel,biomech/cuda "$@" --no-fail-fast
