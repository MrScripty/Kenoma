#!/usr/bin/env bash
# Tissue round T29: run a job list (samples.sh) once the card's done file
# has LINES lines, so that one batch follows another without two running
# at once. Waits at most CAP_WAIT seconds.
# Usage: after.sh LINES CAP_WAIT BINARY CAP_SECONDS JOBS
set -u
lines=$1
wait_cap=$2
shift 2
here="$(cd "$(dirname "$0")/../../.." && pwd)"
done_file="$here/target/t29/samples-cuda.done"
waited=0
while [ "$(wc -l < "$done_file" 2>/dev/null || echo 0)" -lt "$lines" ]; do
  sleep 20
  waited=$((waited + 20))
  if [ "$waited" -ge "$wait_cap" ]; then
    echo "after.sh: gave up waiting after $waited s" >&2
    exit 1
  fi
done
exec "$here/tools/research/t29/samples.sh" cuda "$@"
