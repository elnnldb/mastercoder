#!/usr/bin/env bash
# Run one lab (XX-YY) or all labs — C via compile+run, Python via pytest.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
BIN_DIR="${ROOT}/.lab_bin"
mkdir -p "$BIN_DIR"
CC="${CC:-cc}"
CFLAGS="${CFLAGS:--std=c11 -Wall -Wextra -Wpedantic -O0 -g}"
if [[ -x "$ROOT/.venv/bin/python" ]]; then
  PY="$ROOT/.venv/bin/python"
else
  PY="python3"
fi

find_c_lab() {
  local id="$1"
  local mod="${id%%-*}"
  local num="${id##*-}"
  local pattern="lab_${mod}_${num}_*.c"
  local matches=()
  while IFS= read -r -d '' f; do
    matches+=("$f")
  done < <(find "$ROOT" -path "$ROOT/projects" -prune -o -name "$pattern" -print0 2>/dev/null)
  if [[ ${#matches[@]} -eq 1 ]]; then
    echo "${matches[0]}"
    return 0
  fi
  return 1
}

find_py_lab() {
  local id="$1"
  local mod="${id%%-*}"
  local num="${id##*-}"
  local pattern="test_lab_${mod}_${num}_*.py"
  local matches=()
  while IFS= read -r -d '' f; do
    matches+=("$f")
  done < <(find "$ROOT" -path "$ROOT/projects" -prune -o -name "$pattern" -print0 2>/dev/null)
  if [[ ${#matches[@]} -eq 1 ]]; then
    echo "${matches[0]}"
    return 0
  fi
  return 1
}

run_one() {
  local id="$1"
  local src
  if src="$(find_c_lab "$id")"; then
    local base out
    base="$(basename "$src" .c)"
    out="${BIN_DIR}/${base}"
    echo "==> $id  ($(basename "$(dirname "$src")")/$(basename "$src"))"
    # shellcheck disable=SC2086
    $CC $CFLAGS -o "$out" "$src"
    "$out"
    echo "    OK"
    return 0
  fi
  if src="$(find_py_lab "$id")"; then
    echo "==> $id  ($(basename "$(dirname "$src")")/$(basename "$src"))"
    local moddir
    moddir="$(dirname "$src")"
    PYTHONPATH="$moddir${PYTHONPATH:+:$PYTHONPATH}" "$PY" -m pytest -q "$src"
    echo "    OK"
    return 0
  fi
  echo "Lab not found: $id" >&2
  return 1
}

list_ids() {
  {
    find "$ROOT" -path "$ROOT/projects" -prune -o -name 'lab_*.c' -print
    find "$ROOT" -path "$ROOT/projects" -prune -o -name 'lab_*.py' -print
  } | sed 's|.*/lab_||;s|\.[cp][ay]*$||' | awk -F_ '{printf "%s-%s\n", $1, $2}' | sort -u
}

if [[ "${1:-}" == "--list" ]]; then
  list_ids
  exit 0
fi

if [[ "${1:-}" == "--all" ]]; then
  failed=0
  while IFS= read -r id; do
    if ! run_one "$id"; then
      echo "FAIL $id" >&2
      failed=1
    fi
  done < <(list_ids)
  if [[ $failed -ne 0 ]]; then
    echo "Some labs failed." >&2
    exit 1
  fi
  echo "All labs passed."
  exit 0
fi

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 XX-YY | --all | --list" >&2
  exit 1
fi

run_one "$1"
