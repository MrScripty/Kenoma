#!/usr/bin/env bash
# Lane GPU9: whether two state-dump directories (`SOLVER_DUMP`) hold the same
# files byte for byte. Usage: same.sh DIR_A DIR_B
set -u
a=$1
b=$2
total=0
differ=0
for file in "$a"/*; do
  name=$(basename "$file")
  total=$((total + 1))
  if ! cmp -s "$file" "$b/$name"; then
    echo "differs: $name"
    differ=$((differ + 1))
  fi
done
echo "$((total - differ)) of $total files the same ($(ls "$b" | wc -l) in $b)"
