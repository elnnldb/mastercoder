#!/usr/bin/env bash
# Lab 08-01 — set -euo pipefail
# WHY: Production baseline; know what it catches and misses.
# WORKED EXAMPLE: must_cmd; require_env

must_cmd() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "missing command: $1" >&2
    return 127
  }
}

require_env() {
  local name="$1"
  if [[ -z "${!name:-}" ]]; then
    echo "missing env $name" >&2
    return 1
  fi
}

# Demonstrates pipefail: false in pipe fails
pipefail_demo() {
  set -o pipefail
  false | true
}
