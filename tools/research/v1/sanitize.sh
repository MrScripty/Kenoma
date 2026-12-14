#!/usr/bin/env bash
# Lane V1 (XR1's proposal K1): NVIDIA Compute Sanitizer over the CUDA back
# end's kernels. Not run by CI; run it by hand on a machine with the card.
#
#     tools/research/v1/sanitize.sh [TOOL...]
#
# TOOL is any of memcheck, racecheck, initcheck, synccheck (all four by
# default). For each tool it runs, in order:
#
#  1. the positive control (`biomech_cuda`'s ignored test
#     `gpu::kernels::tests::sanitizer_control`): a kernel compiled by NVRTC
#     at run time exactly as the back end's are, with a read one past the
#     end of its input and a shared-memory write/read hazard. memcheck must
#     report the read and racecheck the hazard; if they do not, the
#     sanitizer is not instrumenting run-time-compiled kernels and the other
#     results mean nothing. (initcheck and synccheck have nothing to find in
#     it.)
#  2. the CUDA equality tests of every kernel family: `tissue_cuda_bricks`
#     (bricks, the shared-memory and single-precision forms, Prony, Voigt,
#     the positive part, the fibre laws, the resident operations),
#     `tissue_cuda_contact`, `tissue_cuda_outside`, `tissue_cuda_transfers`,
#     and `biomech_cuda`'s own tests (cuDSS's factorisation).
#
# The kernels are compiled with line information (`KENOMA_CUDA_LINEINFO=1`;
# the default build compiles them without it, from the same source), so
# each finding names its file and line in
# `crates/biomech_cuda/src/gpu/kernels/`. Every pattern is sent to the card
# (`KENOMA_CUDA_MIN_UNKNOWNS=0`). Logs go to `target/v1/sanitize/`.
#
# The sanitizer is the CUDA 13.2 release's, pinned by digest
# (`requirements-sanitizer-13.2.txt`); the system's
# (`/usr/bin/compute-sanitizer`, 2022.4.1 from CUDA 12.0) predates the card
# (compute capability 12.0) and cannot load its injection library. It is
# installed in `$KENOMA_SANITIZER_HOME` (default
# `~/.cache/kenoma/cuda-sanitizer-13.2`): the sanitizer injects itself with
# `LD_PRELOAD`, which splits paths at spaces, so it cannot run from this
# checkout's path ("Linux Software").
#
# Builds go under the shared build lock, `-j 2`, `nice -n 10`; each
# sanitized test binary has a wall-clock cap (`V1_CAP`, seconds, default
# 3600), since racecheck slows the kernels many times over.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
common="$(git -C "$root" rev-parse --path-format=absolute --git-common-dir)"
main="$(dirname "$common")"
home="${KENOMA_SANITIZER_HOME:-$HOME/.cache/kenoma/cuda-sanitizer-13.2}"
case "$home" in
  *" "*) echo "KENOMA_SANITIZER_HOME must have no spaces: $home" >&2; exit 2 ;;
esac
cap="${V1_CAP:-3600}"
tools=("$@")
[ ${#tools[@]} -gt 0 ] || tools=(memcheck racecheck initcheck synccheck)

sanitizer="$home/nvidia/cu13/bin/compute-sanitizer"
if [ ! -x "$sanitizer" ]; then
  uv pip install --no-deps --require-hashes --target "$home" \
    -r "$here/requirements-sanitizer-13.2.txt"
fi
"$sanitizer" --version | tail -1

export PATH="$main/.tools/cargo/bin:$PATH" CARGO_INCREMENTAL=0
cd "$root"
features=biomech/cuda,biomech_cuda/cuda
flock /tmp/kenoma-build.lock nice -n 10 cargo test --profile measure -j 2 \
  -p biomech -p biomech_cuda --features "$features" --no-run \
  --message-format=json-render-diagnostics > target/v1-sanitize-build.json
binary() {
  python3 -I -c '
import json, sys
name = sys.argv[1]
for line in open(sys.argv[2]):
    message = json.loads(line)
    if message.get("reason") == "compiler-artifact" and message.get("executable") \
            and message["target"]["name"] == name and message["profile"]["test"]:
        print(message["executable"])
' "$1" target/v1-sanitize-build.json | tail -1
}

out="$root/target/v1/sanitize"
mkdir -p "$out"
export KENOMA_CUDA_LINEINFO=1 KENOMA_CUDA_MIN_UNKNOWNS=0 KENOMA_SOLVER=cuda

run() { # TOOL LABEL BINARY ARGS...
  local tool=$1 label=$2 program=$3
  shift 3
  local log="$out/$tool-$label.log"
  local extra=()
  case "$tool" in
    racecheck) extra=(--racecheck-report all) ;;
    initcheck) extra=(--track-unused-memory) ;;
  esac
  echo "== $tool $label"
  set +e
  timeout "$cap" nice -n 10 "$sanitizer" --tool "$tool" "${extra[@]}" \
    --print-limit 200 --error-exitcode 99 "$program" "$@" --test-threads 1 > "$log" 2>&1
  local status=$?
  set -e
  echo "   exit $status; $(grep -E 'ERROR SUMMARY|RACECHECK SUMMARY|Error: ' "$log" | tr '\n' ' ')"
}

cuda_lib="$(binary biomech_cuda)"
for tool in "${tools[@]}"; do
  run "$tool" control "$cuda_lib" --ignored --exact gpu::kernels::tests::sanitizer_control --nocapture
  run "$tool" biomech_cuda "$cuda_lib"
  for test in tissue_cuda_bricks tissue_cuda_contact tissue_cuda_outside tissue_cuda_transfers; do
    run "$tool" "$test" "$(binary "$test")"
  done
done
echo "logs in $out"
