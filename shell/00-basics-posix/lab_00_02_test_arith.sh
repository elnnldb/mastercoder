#!/usr/bin/env bash
# Lab 00-02 — test & arithmetic
# WHY: test/[ ] and arithmetic are the branch primitives.
# WORKED EXAMPLE: max 3 5 = 5; is_int 42
# HARD MODE: Wipe; rebuild blind.

is_int() {
  [[ "${1:-}" =~ ^-?[0-9]+$ ]]
}

max() {
  local a="$1" b="$2"
  if (( a > b )); then
    echo "$a"
  else
    echo "$b"
  fi
}

clamp() {
  local v="$1" lo="$2" hi="$3"
  if (( v < lo )); then echo "$lo"
  elif (( v > hi )); then echo "$hi"
  else echo "$v"
  fi
}
