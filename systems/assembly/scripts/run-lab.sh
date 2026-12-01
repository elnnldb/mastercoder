#!/usr/bin/env bash
# Run one lab (XX-YY) or all labs. Links companion .S next to the .c when present,
# and any other *.S in the same module directory that share the lab basename prefix.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
BIN_DIR="${ROOT}/.lab_bin"
mkdir -p "$BIN_DIR"
CC="${CC:-cc}"
CFLAGS="${CFLAGS:--std=c11 -Wall -Wextra -Wpedantic -O0 -g -I${ROOT}}"

find_lab() {
  local id="$1"
  local mod="${id%%-*}"
  local num="${id##*-}"
  local pattern="lab_${mod}_${num}_*.c"
  local matches=()
  while IFS= read -r -d '' f; do
    matches+=("$f")
  done < <(find "$ROOT" -path "$ROOT/projects" -prune -o -name "$pattern" -print0 2>/dev/null)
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
  local dir base out
  dir="$(dirname "$src")"
  base="$(basename "$src" .c)"
  out="${BIN_DIR}/${base}"
  local extras=()
  if [[ -f "${dir}/${base}.S" ]]; then
    extras+=("${dir}/${base}.S")
  fi
  # Also pick lab-specific sibling .S files that start with the same lab_XX_YY prefix
  local prefix="lab_${id%%-*}_${id##*-}_"
  while IFS= read -r -d '' s; do
    local sb
    sb="$(basename "$s")"
    if [[ "$sb" != "${base}.S" ]]; then
      extras+=("$s")
    fi
  done < <(find "$dir" -maxdepth 1 -name "${prefix}*.S" -print0 2>/dev/null)

  echo "==> $id  ($(basename "$dir")/$(basename "$src")${extras[*]:+ + asm})"
  # shellcheck disable=SC2086
  $CC $CFLAGS -o "$out" "$src" "${extras[@]}" -lm
  if ! "$out"; then
    return 1
  fi
  echo "    OK"
}

list_ids() {
  find "$ROOT" -path "$ROOT/projects" -prune -o -name 'lab_*.c' -print | \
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
