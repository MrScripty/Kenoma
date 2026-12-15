#!/usr/bin/env bash
# Tissue round T30: a list of single-body turns (turn.sh), one after
# another. Each line of JOBS is:
#   LABEL CAP MUSCLES ANGLES ACTIVATIONS [VAR=VALUE ...]
# Usage: turns.sh BINARY JOBS
set -u
binary=$1
jobs=$2
here="$(cd "$(dirname "$0")/../../.." && pwd)"
while read -r label cap muscles angles activations extra; do
  [ -z "$label" ] && continue
  case "$label" in \#*) continue ;; esac
  # shellcheck disable=SC2086
  env $extra "$here/tools/research/t30/turn.sh" "$label" "$binary" "$cap" "$muscles" "$angles" \
    "$activations"
  echo "$label $(tail -2 "$here/target/t30/turn-$label.log" | head -1)" >> "$here/target/t30/turns.done"
done < "$jobs"
