#!/usr/bin/env bash
# Lab 07-02 — cut/sort/uniq
# WHY: cut/sort/uniq pipelines dedupe and report.
# WORKED EXAMPLE: unique_sorted; col1

unique_sorted() {
  printf '%s\n' "$@" | sort -u
}

col1() {
  printf '%s\n' "$@" | cut -d: -f1
}

freq_lines() {
  printf '%s\n' "$@" | sort | uniq -c | sort -nr
}
