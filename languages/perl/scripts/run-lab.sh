#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
export PERL5LIB="${ROOT}/lib${PERL5LIB:+:$PERL5LIB}"

find_lab() {
  local id="$1"
  local mod="${id%%-*}"
  local num="${id##*-}"
  local pattern="lab_${mod}_${num}_*.pl"
  local matches=()
  while IFS= read -r -d '' f; do
    matches+=("$f")
  done < <(find "$ROOT" -path '*/scripts' -prune -o -name "$pattern" -print0 2>/dev/null)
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

find_test() {
  local lab="$1"
  local base
  base="$(basename "$lab" .pl)"
  local dir
  dir="$(dirname "$lab")"
  local t="$dir/t/${base}.t"
  if [[ -f "$t" ]]; then
    echo "$t"
    return 0
  fi
  echo "Test not found for $lab" >&2
  return 1
}

run_one() {
  local id="$1"
  local src tfile
  src="$(find_lab "$id")"
  tfile="$(find_test "$src")"
  echo "==> $id  ($(basename "$(dirname "$src")")/$(basename "$src"))"
  prove -l -v "$tfile" || return 1
  echo "    OK"
}

list_ids() {
  find "$ROOT" -name 'lab_*.pl' ! -path '*/scripts/*' | sed 's|.*/lab_||;s|\.pl$||' | \
    awk -F_ '{printf "%s-%s\n", $1, $2}' | sort -u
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
  exit 2
fi

run_one "$1"
