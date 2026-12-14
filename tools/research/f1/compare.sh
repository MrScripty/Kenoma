#!/usr/bin/env bash
# Lane F1: the re-recorded curl against T27's committed recording, step by
# step (angle, moment, pull, activation, surface) and at chosen times, by the
# earlier rounds' scripts. Writes target/f1/compare-*.txt.
# Usage: compare.sh BEFORE.kenrun AFTER.kenrun
set -u
before=$1
after=$2
here="$(cd "$(dirname "$0")/../../.." && pwd)"
out="$here/target/f1"
research="$here/tools/research"
python3 "$research/gpu1/compare_curls.py" "$before" "$after" > "$out/compare-curls.txt" 2>&1
python3 "$research/t26/parting.py" "$before" "$after" > "$out/compare-parting.txt" 2>&1
python3 "$research/t26/curl_end.py" "$before" "$after" 0.85 1.0 1.7 > "$out/compare-end.txt" 2>&1
python3 "$research/t26/surface_by_body.py" "$before" "$after" > "$out/compare-surface.txt" 2>&1
python3 "$research/p20/curl_band.py" diff "$before" "$after" > "$out/compare-band.txt" 2>&1
