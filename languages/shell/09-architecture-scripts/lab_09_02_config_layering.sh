#!/usr/bin/env bash
# Lab 09-02 — config layering
# WHY: defaults < file < env < flags — predictable overrides.
# WORKED EXAMPLE: resolve_config

resolve_config() {
  local default_val="$1"
  local file_val="${2:-}"
  local env_val="${3:-}"
  local flag_val="${4:-}"
  local v="$default_val"
  [[ -n "$file_val" ]] && v="$file_val"
  [[ -n "$env_val" ]] && v="$env_val"
  [[ -n "$flag_val" ]] && v="$flag_val"
  printf '%s\n' "$v"
}
