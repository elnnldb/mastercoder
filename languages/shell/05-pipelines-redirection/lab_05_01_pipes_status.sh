#!/usr/bin/env bash
# Lab 05-01 — pipes & PIPESTATUS
# WHY: Pipeline status is not the left command; PIPESTATUS tells truth.
# WORKED EXAMPLE: run_pipe_status
# HARD MODE: Wipe; rebuild blind.

run_pipe_status() {
  # Do not append `|| true` — that runs another command and resets PIPESTATUS.
  set +e
  true | false | true
  printf '%s %s %s\n' "${PIPESTATUS[0]}" "${PIPESTATUS[1]}" "${PIPESTATUS[2]}"
  set -e
}

count_lines() {
  printf '%s\n' "$@" | wc -l | tr -d ' '
}
