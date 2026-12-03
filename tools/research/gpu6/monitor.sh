#!/usr/bin/env bash
# Lane GPU6: samples one process's CPU use and the GPU's utilisation once a
# second, until the process exits or the cap (seconds) passes.
# Usage: monitor.sh PID OUT.csv [CAP_SECONDS]
# Columns: wall seconds, GPU utilisation %, the process's CPU seconds
# (user + system, all threads), threads running at the sample.
set -u
pid=$1
out=$2
cap=${3:-36000}
tick=$(getconf CLK_TCK)
start=$(date +%s)
echo "wall,gpu_percent,cpu_seconds,running_threads" > "$out"
while kill -0 "$pid" 2>/dev/null; do
  now=$(date +%s)
  elapsed=$((now - start))
  if [ "$elapsed" -gt "$cap" ]; then break; fi
  gpu=$(nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits 2>/dev/null | head -1)
  # utime and stime: fields 14 and 15 of /proc/PID/stat, 12 and 13 after
  # the command's parentheses.
  ticks=$(sed 's/.*) //' "/proc/$pid/stat" 2>/dev/null | awk '{print $12 + $13}')
  [ -n "$ticks" ] || break
  running=$(cat /proc/"$pid"/task/*/stat 2>/dev/null | sed 's/.*) //' | awk '$1 == "R"' | wc -l)
  cpu=$(awk -v t="$ticks" -v h="$tick" 'BEGIN { printf "%.2f", t / h }')
  echo "$elapsed,$gpu,$cpu,$running" >> "$out"
  sleep 1
done
