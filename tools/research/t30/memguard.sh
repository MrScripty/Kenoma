#!/usr/bin/env bash
# Tissue round T30: the lead's memory rule for one recorded run. Every 30 s
# it notes the available memory; when it has stayed under LIMIT_GB for
# four checks in a row (two minutes) it sends TERM to the recorded PID, and
# to no other process. It ends when the PID is gone.
# Usage: memguard.sh PID LOG [LIMIT_GB]  (writes LOG.memguard)
set -u
pid=$1
log=$2
limit=${3:-15}
low=0
while kill -0 "$pid" 2>/dev/null; do
  available=$(awk '/MemAvailable/ {printf "%d", $2 / 1048576}' /proc/meminfo)
  if [ "$available" -lt "$limit" ]; then low=$((low + 1)); else low=0; fi
  echo "$(date -Is) available ${available} GB; low checks $low" >> "$log.memguard"
  if [ "$low" -ge 4 ]; then
    echo "$(date -Is) available memory under $limit GB for two minutes: TERM to $pid" >> "$log.memguard"
    kill -TERM "$pid"
    break
  fi
  sleep 30
done
