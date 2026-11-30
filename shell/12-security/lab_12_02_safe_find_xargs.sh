#!/usr/bin/env bash
# Lab 12-02 — safe find/xargs
# WHY: find -print0 | xargs -0 handles weird filenames.
# WORKED EXAMPLE: count_files0

count_files0() {
  local dir="$1"
  find "$dir" -type f -print0 | xargs -0 -n1 echo | wc -l | tr -d ' '
}

list_basenames0() {
  local dir="$1"
  find "$dir" -type f -print0 | xargs -0 -n1 basename | sort
}
