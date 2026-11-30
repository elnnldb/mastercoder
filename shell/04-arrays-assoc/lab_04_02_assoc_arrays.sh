#!/usr/bin/env bash
# Lab 04-02 — associative arrays
# WHY: declare -A maps need quoted keys and careful iteration.
# WORKED EXAMPLE: freq; get_or_default

freq_count() {
  declare -A F=()
  local w
  for w in "$@"; do
    F["$w"]=$(( ${F["$w"]:-0} + 1 ))
  done
  local k
  for k in "${!F[@]}"; do
    printf '%s:%s\n' "$k" "${F[$k]}"
  done | sort
}

get_or_default() {
  declare -n _map="$1"
  local key="$2" def="$3"
  printf '%s\n' "${_map[$key]:-$def}"
}
