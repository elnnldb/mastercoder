#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

find_module() {
  local prefix="$1"
  local d
  for d in "$ROOT"/"$prefix"-*; do
    if [[ -d "$d" ]]; then
      echo "$d"
      return 0
    fi
  done
  return 1
}

is_flutter_pkg() {
  grep -qE 'sdk:[[:space:]]*flutter' "$1/pubspec.yaml" 2>/dev/null
}

run_one() {
  local ID="$1"
  if [[ ! "$ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
    echo "Lab id must be XX-YY (got \"$ID\"). Example: 00-01" >&2
    return 1
  fi

  local PREFIX="${ID:0:2}"
  local MOD_DIR
  MOD_DIR="$(find_module "$PREFIX")" || {
    echo "No module for id: $ID" >&2
    return 1
  }

  local snake="lab_${ID//-/_}"
  local dart_test=""
  local md=""

  if [[ -d "$MOD_DIR/test" ]]; then
    dart_test="$(find "$MOD_DIR/test" -maxdepth 1 -type f -name "${snake}_*_test.dart" 2>/dev/null | head -1 || true)"
  fi

  md="$(find "$MOD_DIR" -maxdepth 2 -type f \( -name "${ID}-*.md" -o -name "${snake}_*.md" \) 2>/dev/null | head -1 || true)"

  if [[ -z "${dart_test}" && -n "${md}" ]]; then
    echo "Lab ${ID} is a written kata: ${md}"
    echo "Create your answers file as directed in that markdown (no test runner)."
    return 0
  fi

  if [[ -z "${dart_test}" ]]; then
    echo "No lab found for id: $ID" >&2
    return 1
  fi

  echo "Running ${dart_test#"$ROOT"/}"
  if ! command -v dart >/dev/null 2>&1 && ! command -v flutter >/dev/null 2>&1; then
    echo "Dart/Flutter SDK not found — files are scaffolded; install SDK to execute tests." >&2
    return 0
  fi

  (
    cd "$MOD_DIR"
    if [[ ! -d .dart_tool ]]; then
      if is_flutter_pkg "$MOD_DIR" && command -v flutter >/dev/null 2>&1; then
        flutter pub get >/dev/null
      elif command -v dart >/dev/null 2>&1; then
        dart pub get >/dev/null
      fi
    fi
    if is_flutter_pkg "$MOD_DIR" && command -v flutter >/dev/null 2>&1; then
      flutter test "$dart_test"
    else
      dart test "$dart_test"
    fi
  )
}

if [[ "${1:-}" == "--all" ]]; then
  ids=$(
    {
      find "$ROOT" -path '*/test/lab_*_test.dart' 2>/dev/null \
        | sed -nE 's|.*/lab_([0-9]{2})_([0-9]{2})_.*_test\.dart|\1-\2|p'
      find "$ROOT" -type f \( -name 'lab_*_*.md' -o -name '[0-9][0-9]-[0-9][0-9]-*.md' \) 2>/dev/null \
        | sed -nE 's|.*/lab_([0-9]{2})_([0-9]{2})_.*\.md|\1-\2|p; s|.*/([0-9]{2}-[0-9]{2})-.*\.md|\1|p'
    } | sort -u
  )
  fails=0
  for id in $ids; do
    echo "---- $id ----"
    run_one "$id" || fails=$((fails + 1))
  done
  exit 0
fi

ID="${1:-}"
if [[ -z "$ID" ]]; then
  echo "Usage: ./scripts/run-lab.sh <id>   e.g. ./scripts/run-lab.sh 00-01" >&2
  echo "   or: make lab 00-01" >&2
  exit 1
fi
run_one "$ID"
