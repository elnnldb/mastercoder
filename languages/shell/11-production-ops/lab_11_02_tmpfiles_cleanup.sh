#!/usr/bin/env bash
# Lab 11-02 — tmpfiles & cleanup
# WHY: mktemp + EXIT trap is mandatory.
# WORKED EXAMPLE: atomic_replace

atomic_replace() {
  local dest="$1" content="$2"
  local tmp
  tmp=$(mktemp "${dest}.XXXXXX")
  printf '%s' "$content" >"$tmp"
  mv -f "$tmp" "$dest"
}

with_temp_file() {
  local tmp
  tmp=$(mktemp)
  # shellcheck disable=SC2064
  trap 'rm -f "$tmp"' EXIT
  printf '%s\n' "$1" >"$tmp"
  cat "$tmp"
}
