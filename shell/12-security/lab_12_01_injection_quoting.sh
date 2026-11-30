#!/usr/bin/env bash
# Lab 12-01 — injection & quoting
# WHY: Unquoted interpolation into eval/sh -c is RCE.
# WORKED EXAMPLE: safe_printf; reject_metachar

reject_metachar() {
  local s="$1"
  [[ "$s" =~ ^[A-Za-z0-9._-]+$ ]]
}

# Pass args array — never build a shell string
safe_run() {
  local -a cmd=("$@")
  "${cmd[@]}"
}

safe_printf() {
  printf '%s\n' "$1"
}
