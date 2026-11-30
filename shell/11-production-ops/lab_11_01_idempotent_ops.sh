#!/usr/bin/env bash
# Lab 11-01 — idempotent ops
# WHY: Ops scripts must be re-runnable.
# WORKED EXAMPLE: ensure_dir; ensure_link

ensure_dir() {
  local d="$1"
  mkdir -p "$d"
  [[ -d "$d" ]]
}

ensure_link() {
  local target="$1" link="$2"
  mkdir -p "$(dirname "$link")"
  ln -sfn "$target" "$link"
  [[ -L "$link" ]]
}

ensure_mode() {
  local path="$1" mode="$2"
  chmod "$mode" "$path"
}
