#!/usr/bin/env bash
# Lab 09-01 — CLI subcommands
# WHY: Subcommand dispatch keeps scripts navigable.
# WORKED EXAMPLE: cli_main greet|version

cli_main() {
  local cmd="${1:-}"
  shift || true
  case "$cmd" in
    greet) printf 'hello %s\n' "${1:-world}" ;;
    version) printf '1.0.0\n' ;;
    ""|-h|--help) printf 'usage: greet|version\n'; return 0 ;;
    *) printf 'unknown: %s\n' "$cmd" >&2; return 2 ;;
  esac
}
