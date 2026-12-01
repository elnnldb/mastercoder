#!/usr/bin/env bash
# Lab 00-01 — vars & exit
# WHY: Unset vars and wrong exit codes break CI and composition.
# WORKED EXAMPLE: greet Ada; die_with 7
# HARD MODE: Wipe; rebuild blind.

greet() {
  local name="${1:-world}"
  printf 'hello, %s\n' "$name"
}

die_with() {
  local code="${1:-1}"
  return "$code"
}

require_var() {
  local name="$1"
  # ${!name} indirect — fail if empty
  if [[ -z "${!name:-}" ]]; then
    echo "missing $name" >&2
    return 1
  fi
  printf '%s\n' "${!name}"
}
