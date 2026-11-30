#!/usr/bin/env bash
# Installs the CUDA 13.2 run-time libraries the optional `cuda` feature needs
# (NVRTC, the CUDA runtime, cuBLAS, cuDSS) into `.tools/cuda-13.2/` of the
# main checkout, without sudo and without touching the driver. Every wheel is
# checked against the SHA-256 digest pinned in `requirements-13.2.txt`.
#
#     tools/cuda/install.sh [TARGET]
#
# It prints the directory of the libraries. `biomech_cuda` looks there
# (`.tools/cuda-13.2/lib` of the checkout) by itself; `KENOMA_CUDA_LIB` names
# another directory.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
common="$(git -C "$here" rev-parse --path-format=absolute --git-common-dir)"
root="$(dirname "$common")"
target="${1:-$root/.tools/cuda-13.2}"
mkdir -p "$target/lib"
uv pip install --no-deps --require-hashes --target "$target/site" -r "$here/requirements-13.2.txt"
find "$target/site/nvidia" -name 'lib*.so*' -print0 | while IFS= read -r -d '' so; do
  ln -sf "$so" "$target/lib/$(basename "$so")"
done
echo "$target/lib"
