#!/usr/bin/env bash
# Lab 08-02 — ERR trap & cleanup
# WHY: ERR trap + EXIT cleanup leave machines tidy on failure.
# WORKED EXAMPLE: run_with_cleanup
# HARD MODE: Wipe; rebuild blind.

run_with_cleanup() {
  local marker="$1"
  local should_fail="${2:-0}"
  # Expand marker path into trap string now
  trap "rm -f '$marker'" EXIT
  printf 'running\n' >"$marker"
  if [[ "$should_fail" == 1 ]]; then
    return 1
  fi
  printf 'ok\n'
}
