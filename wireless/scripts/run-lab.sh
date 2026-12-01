#!/usr/bin/env bash
# Run one lab (XX-YY) or all labs. Links sim/*.c host HAL.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
BIN_DIR="${ROOT}/.lab_bin"
mkdir -p "$BIN_DIR"
CC="${CC:-cc}"
CFLAGS="${CFLAGS:--std=c11 -Wall -Wextra -Wpedantic -O0 -g -I${ROOT}}"

SIM_SRCS=()
while IFS= read -r -d '' f; do
  SIM_SRCS+=("$f")
done < <(find "$ROOT/sim" -name '*.c' -print0 2>/dev/null | sort -z)

find_lab() {
  local id="$1"
  local mod="${id%%-*}"
  local num="${id##*-}"
  local pattern="lab_${mod}_${num}_*.c"
  local matches=()
  while IFS= read -r -d '' f; do
    matches+=("$f")
  done < <(find "$ROOT" -path "$ROOT/sim" -prune -o -path "$ROOT/projects" -prune -o -name "$pattern" -print0 2>/dev/null)
  if [[ ${#matches[@]} -eq 0 ]]; then
    echo "Lab not found: $id (pattern $pattern)" >&2
    return 1
  fi
  if [[ ${#matches[@]} -gt 1 ]]; then
    echo "Ambiguous lab $id:" >&2
    printf '  %s\n' "${matches[@]}" >&2
    return 1
  fi
  echo "${matches[0]}"
}

run_one() {
  local id="$1"
  local src
  src="$(find_lab "$id")"
  local base
  base="$(basename "$src" .c)"
  local out="${BIN_DIR}/${base}"
  echo "==> $id  ($(basename "$(dirname "$src")")/$(basename "$src"))"
  # shellcheck disable=SC2086
  $CC $CFLAGS -o "$out" "$src" "${SIM_SRCS[@]}" -lm
  if ! "$out"; then
    return 1
  fi
  echo "    OK"
}

list_ids() {
  find "$ROOT" -path "$ROOT/sim" -prune -o -path "$ROOT/projects" -prune -o -name 'lab_*.c' -print | \
    sed 's|.*/lab_||;s|\.c$||' | awk -F_ '{printf "%s-%s\n", $1, $2}' | sort -u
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
