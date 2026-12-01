#!/usr/bin/env bash
# Lab 07-01 — awk/sed helpers
# WHY: Wrap awk/sed with clear functions and quoting.
# WORKED EXAMPLE: field_n; sed_replace

field_n() {
  local n="$1"; shift
  printf '%s\n' "$*" | awk -v n="$n" '{print $n}'
}

sed_replace() {
  local expr="$1"; shift
  printf '%s\n' "$*" | sed -e "$expr"
}

count_nonempty() {
  printf '%s\n' "$@" | awk 'NF' | wc -l | tr -d ' '
}
