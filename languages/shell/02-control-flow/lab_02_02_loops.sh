#!/usr/bin/env bash
# Lab 02-02 — loops
# WHY: Loop quoting and break/continue discipline matter in batch ops.
# WORKED EXAMPLE: sum_seq; filter_even

sum_seq() {
  local a="$1" b="$2" s=0 i
  for ((i = a; i <= b; i++)); do
    s=$((s + i))
  done
  echo "$s"
}

filter_even() {
  local n
  for n in "$@"; do
    if (( n % 2 == 0 )); then
      printf '%s\n' "$n"
    fi
  done
}
