#!/usr/bin/env bash
# Lab 01-02 — parameter expansion
# WHY: Parameter expansion replaces ad-hoc sed for defaults and strips.
# WORKED EXAMPLE: default_home; strip_ext

default_str() {
  local v="${1-}"
  local d="${2-}"
  printf '%s\n' "${v:-$d}"
}

strip_ext() {
  local f="$1"
  printf '%s\n' "${f%.*}"
}

strip_all_ext() {
  local f="$1"
  printf '%s\n' "${f%%.*}"
}

len_of() {
  local s="$1"
  printf '%s\n' "${#s}"
}
