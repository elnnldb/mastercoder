#!/usr/bin/env bash
# Lab 03-02 — source libraries
# WHY: Libraries must be source-safe; side effects only in main.
# WORKED EXAMPLE: lib_version; mc_join

MC_LIB_VERSION="1.0.0"

lib_version() {
  printf '%s\n' "$MC_LIB_VERSION"
}

mc_join() {
  local IFS="$1"; shift
  printf '%s\n' "$*"
}

mastercoder_main() {
  lib_version
}
