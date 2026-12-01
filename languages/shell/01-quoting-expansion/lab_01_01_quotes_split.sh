#!/usr/bin/env bash
# Lab 01-01 — quotes & splitting
# WHY: Unquoted expansions split on IFS and expand globs.
# WORKED EXAMPLE: safe_join; word_count with spaces

safe_echo() {
  # Always quote — preserves spaces
  printf '%s\n' "$*"
}

count_args() {
  echo "$#"
}

# Join with comma without word-splitting inputs when called correctly
join_by() {
  local sep="$1"; shift
  local out="$1"; shift || true
  local a
  for a in "$@"; do
    out+="${sep}${a}"
  done
  printf '%s\n' "$out"
}
