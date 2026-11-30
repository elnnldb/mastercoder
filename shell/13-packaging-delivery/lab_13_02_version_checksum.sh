#!/usr/bin/env bash
# Lab 13-02 — version & checksum
# WHY: Version files and checksums gate releases.
# WORKED EXAMPLE: write_version; checksum_file

write_version() {
  local path="$1" ver="$2"
  printf '%s\n' "$ver" >"$path"
}

read_version() {
  cat "$1"
}

checksum_file() {
  local path="$1"
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$path" | awk '{print $1}'
  else
    sha256sum "$path" | awk '{print $1}'
  fi
}

verify_checksum() {
  local path="$1" want="$2"
  local got
  got=$(checksum_file "$path")
  [[ "$got" == "$want" ]]
}
