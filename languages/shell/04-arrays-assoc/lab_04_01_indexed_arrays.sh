#!/usr/bin/env bash
# Lab 04-01 — indexed arrays
# WHY: Arrays need careful "${arr[@]}" expansion.
# WORKED EXAMPLE: array_len; array_join

array_len() {
  local -a xs=("$@")
  echo "${#xs[@]}"
}

array_join() {
  local sep="$1"; shift
  local -a xs=("$@")
  local i out=""
  for ((i = 0; i < ${#xs[@]}; i++)); do
    if ((i > 0)); then out+="$sep"; fi
    out+="${xs[i]}"
  done
  printf '%s\n' "$out"
}

array_contains() {
  local needle="$1"; shift
  local x
  for x in "$@"; do
    [[ "$x" == "$needle" ]] && return 0
  done
  return 1
}
