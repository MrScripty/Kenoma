#!/usr/bin/env bash
# Lane GPU7: pause (stop) or resume (cont) the long run whose PID is
# recorded, logging the time, so that one build or test runs at a time.
# Usage: pause.sh stop|cont PID LOG
set -u
action=$1
pid=$2
log=$3
case "$action" in
  stop) kill -STOP "$pid" ;;
  cont) kill -CONT "$pid" ;;
  *) echo "stop or cont" >&2; exit 2 ;;
esac
echo "$action $(date +%s) $(date -Is)" >> "$log"
