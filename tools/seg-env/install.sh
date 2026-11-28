#!/usr/bin/env bash
# Build .tools/seg-env from the hash-locked requirements (reproducible; caches kept in .tools, not ~).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
export UV_CACHE_DIR="$root/.tools/uv-cache"
uv venv --python 3.12 "$root/.tools/seg-env"
uv pip install --python "$root/.tools/seg-env/bin/python" --require-hashes -r "$root/tools/seg-env/requirements.lock"
