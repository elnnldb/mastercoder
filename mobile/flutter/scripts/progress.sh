#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TRACK="$ROOT/progress/TRACK.md"

check_files=false
if [[ "${1:-}" == "--check-files" ]]; then
  check_files=true
fi

lab_total=0
lab_done=0
missing=()

while IFS= read -r line || [[ -n "$line" ]]; do
  if [[ "$line" =~ ^-\ \[([xX\ ])\]\ ([0-9]{2}-[0-9]{2})(.*)$ ]]; then
    mark="${BASH_REMATCH[1]}"
    id="${BASH_REMATCH[2]}"
    lab_total=$((lab_total + 1))
    if [[ "${mark}" == "x" || "${mark}" == "X" ]]; then
      lab_done=$((lab_done + 1))
    fi
    if $check_files; then
      prefix="${id:0:2}"
      found=false
      for d in "$ROOT"/"$prefix"-*; do
        [[ -d "$d" ]] || continue
        snake="lab_${id//-/_}"
        if find "$d" -type f \( -name "${snake}_*" -o -name "${id}-*" \) 2>/dev/null | grep -q .; then
          found=true
          break
        fi
      done
      if ! $found; then
        missing+=("$id")
      fi
    fi
  fi
done < "$TRACK"

cap_total=0
cap_done=0
in_capstones=false
while IFS= read -r line || [[ -n "$line" ]]; do
  if [[ "$line" =~ ^##\ Capstones ]]; then
    in_capstones=true
    continue
  fi
  if $in_capstones && [[ "$line" =~ ^##\  ]]; then
    in_capstones=false
  fi
  if $in_capstones && [[ "$line" =~ ^-\ \[([xX\ ])\]\ ([a-z0-9-]+)$ ]]; then
    mark="${BASH_REMATCH[1]}"
    cap_total=$((cap_total + 1))
    if [[ "${mark}" == "x" || "${mark}" == "X" ]]; then
      cap_done=$((cap_done + 1))
    fi
  fi
done < "$TRACK"

echo "Flutter Master progress"
echo "  Labs:      ${lab_done}/${lab_total}"
echo "  Capstones: ${cap_done}/${cap_total}"
echo "  Remaining:"
count=0
shown=0
while IFS= read -r line || [[ -n "$line" ]]; do
  if [[ "$line" =~ ^-\ \[\ \]\ ([0-9]{2}-[0-9]{2})\ (.*)$ ]]; then
    if (( shown < 12 )); then
      echo "    - ${BASH_REMATCH[1]} ${BASH_REMATCH[2]}"
      shown=$((shown + 1))
    fi
    count=$((count + 1))
  fi
done < "$TRACK"
if (( count > 12 )); then
  extra=$((count - 12))
  echo "    ... +${extra} more"
fi

if $check_files && ((${#missing[@]} > 0)); then
  echo "" >&2
  echo "Missing lab files for: ${missing[*]}" >&2
  exit 1
fi
