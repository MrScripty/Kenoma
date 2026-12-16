#!/usr/bin/env bash
# Tissue round T30 (T27's): a progress watchdog for one recorded run. Every
# INTERVAL seconds it notes the load and the log's size; it sends TERM to
# the recorded PID, and to no other process, when the run's log has not
# grown for STALL seconds or when CAP seconds have passed since the start.
# It ends when the PID is gone.
# Usage: watchdog.sh PID LOG CAP STALL [INTERVAL]  (writes LOG.watchdog)
set -u
pid=$1
log=$2
cap=$3
stall=$4
interval=${5:-300}
start=$(date +%s)
last_size=-1
last_change=$start
while kill -0 "$pid" 2>/dev/null; do
  now=$(date +%s)
  size=$(stat -c %s "$log" 2>/dev/null || echo 0)
  if [ "$size" != "$last_size" ]; then
    last_size=$size
    last_change=$now
  fi
  echo "$(date -Is) size $size; $(uptime | sed 's/.*load/load/')" >> "$log.watchdog"
  if [ $((now - start)) -ge "$cap" ]; then
    echo "$(date -Is) cap of $cap s reached: TERM to $pid" >> "$log.watchdog"
    kill -TERM "$pid"
    break
  fi
  if [ $((now - last_change)) -ge "$stall" ]; then
    echo "$(date -Is) no progress for $stall s: TERM to $pid" >> "$log.watchdog"
    kill -TERM "$pid"
    break
  fi
  sleep "$interval"
done
echo "$(date -Is) watchdog ends" >> "$log.watchdog"
