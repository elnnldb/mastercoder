#!/usr/bin/env bash
# Lab 06-01 — background & wait
# WHY: Background jobs need wait; otherwise lost exit codes.
# WORKED EXAMPLE: wait_ok_jobs

wait_ok_jobs() {
  local pids=() p
  (exit 0) & pids+=($!)
  (exit 0) & pids+=($!)
  for p in "${pids[@]}"; do
    wait "$p" || return 1
  done
  echo ok
}

bg_echo() {
  local msg="$1"
  local f="$2"
  (printf '%s\n' "$msg" >"$f") &
  wait $!
}
