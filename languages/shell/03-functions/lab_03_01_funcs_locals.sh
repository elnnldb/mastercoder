#!/usr/bin/env bash
# Lab 03-01 — functions & locals
# WHY: Missing local clobbers globals and breaks callers.
# WORKED EXAMPLE: add; factorial

add() {
  local a="$1" b="$2"
  echo $((a + b))
}

factorial() {
  local n="$1"
  local i f=1
  for ((i = 2; i <= n; i++)); do
    f=$((f * i))
  done
  echo "$f"
}

# Return via echo; status via return
try_div() {
  local a="$1" b="$2"
  if (( b == 0 )); then
    return 1
  fi
  echo $((a / b))
}
