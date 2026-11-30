#!/usr/bin/env bash
# Lab 10-02 — fixtures & fakes
# WHY: Fixtures and fakes make shell tests deterministic.
# WORKED EXAMPLE: with_fixture_dir; stamp_with

with_fixture_dir() {
  local dir
  dir=$(mktemp -d)
  mkdir -p "$dir/input"
  printf 'x\n' >"$dir/input/a.txt"
  printf '%s\n' "$dir"
}

stamp_with() {
  local clock_cmd="$1" file="$2"
  local ts
  ts=$($clock_cmd)
  printf '%s\n' "$ts" >"$file"
}

fake_clock() {
  echo "2020-01-01T00:00:00Z"
}
