#!/usr/bin/env bash
# Lab 06-02 — signals & trap
# WHY: Traps ensure cleanup on EXIT/INT.
# WORKED EXAMPLE: with_tmp_cleanup
# HARD MODE: Wipe; rebuild blind.

with_tmp_cleanup() {
  local tmp marker="$1"
  tmp=$(mktemp)
  # Expand path now — locals may be gone when EXIT fires
  trap "rm -f '$tmp'" EXIT
  printf 'clean\n' >"$marker"
  [[ -f "$tmp" ]]
  printf '%s\n' "$tmp"
}
