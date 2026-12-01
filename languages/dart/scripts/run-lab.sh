#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

usage() {
  echo "Usage: ./scripts/run-lab.sh <id>   e.g. ./scripts/run-lab.sh 00-01" >&2
  echo "       ./scripts/run-lab.sh --all" >&2
  echo "       ./scripts/run-lab.sh --analyze" >&2
  exit 1
}

need_dart() {
  if ! command -v dart >/dev/null 2>&1; then
    echo "dart SDK not found on PATH. Install Dart 3.3+ then retry." >&2
    exit 127
  fi
}

run_module_tests() {
  local mod_dir="$1"
  local filter="${2:-}"
  need_dart
  (
    cd "$mod_dir"
    if [[ ! -d .dart_tool ]]; then
      dart pub get
    fi
    if [[ -n "$filter" ]]; then
      dart test --name "$filter" 2>/dev/null || dart test "test/${filter}"*_test.dart
    else
      dart test
    fi
  )
}

if [[ "${1:-}" == "--all" ]]; then
  need_dart
  fail=0
  for d in "$ROOT"/[0-9][0-9]-*; do
    [[ -d "$d" ]] || continue
    echo "==> $(basename "$d")"
    if ! (cd "$d" && dart pub get >/dev/null && dart test); then
      fail=1
    fi
  done
  exit "$fail"
fi

if [[ "${1:-}" == "--analyze" ]]; then
  need_dart
  fail=0
  for d in "$ROOT"/[0-9][0-9]-*; do
    [[ -d "$d" ]] || continue
    echo "==> analyze $(basename "$d")"
    if ! (cd "$d" && dart pub get >/dev/null && dart analyze --fatal-infos); then
      fail=1
    fi
  done
  exit "$fail"
fi

ID="${1:-}"
if [[ -z "$ID" ]]; then
  usage
fi

if [[ ! "$ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  echo "Exact lab id required (XX-YY), got: $ID" >&2
  usage
fi

PREFIX="${ID:0:2}"
MOD_DIR=""
for d in "$ROOT"/"$PREFIX"-*; do
  if [[ -d "$d" ]]; then MOD_DIR="$d"; break; fi
done
if [[ -z "$MOD_DIR" ]]; then
  echo "No module for id: $ID" >&2
  exit 1
fi

SNAKE="lab_${ID//-/_}"
# Prefer file path filter (exact lab test file)
TEST_FILE=""
for f in "$MOD_DIR"/test/"${SNAKE}"*_test.dart; do
  if [[ -f "$f" ]]; then TEST_FILE="$f"; break; fi
done

# Written kata (markdown) — still may have a smoke test; print path first
MD_FILE=""
for f in "$MOD_DIR"/lib/"${SNAKE}"*.md "$MOD_DIR"/labs/"${ID}"-*.md; do
  if [[ -f "$f" ]]; then MD_FILE="$f"; break; fi
done
if [[ -n "$MD_FILE" ]]; then
  echo "Written kata: $MD_FILE"
  echo "Fill ## Answers (or equivalent) as directed, then run the smoke test if present."
fi

if [[ -z "$TEST_FILE" ]]; then
  if [[ -n "$MD_FILE" ]]; then
    exit 0
  fi
  echo "No test file matching ${SNAKE}*_test.dart in $(basename "$MOD_DIR")" >&2
  exit 1
fi

echo "Running $(basename "$MOD_DIR") :: $(basename "$TEST_FILE")"
need_dart
(
  cd "$MOD_DIR"
  dart pub get
  dart test "$(basename "$TEST_FILE" | sed 's|^|test/|')"
)
