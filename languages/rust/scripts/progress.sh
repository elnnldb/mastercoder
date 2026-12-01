#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TRACK="$ROOT/progress/TRACK.md"

if [[ ! -f "$TRACK" ]]; then
  echo "Missing $TRACK" >&2
  exit 1
fi

lab_done=0
lab_total=0
cap_done=0
cap_total=0
missing=()
remaining=()

while IFS= read -r line; do
  if [[ "$line" =~ ^-\ \[([xX\ ])\]\ ([0-9]{2}-[0-9]{2})(.*)$ ]]; then
    mark="${BASH_REMATCH[1]}"
    id="${BASH_REMATCH[2]}"
    title="${BASH_REMATCH[3]}"
    lab_total=$((lab_total + 1))
    if [[ "$mark" == "x" || "$mark" == "X" ]]; then
      lab_done=$((lab_done + 1))
    else
      remaining+=("$id$title")
    fi
    # Sanity: lab file exists
    found=0
    for d in "$ROOT"/[0-9][0-9]-*; do
      snake="lab_${id//-/_}"
      if ls "$d"/src/"${snake}"*.rs > /dev/null 2>&1; then
        found=1
        break
      fi
    done
    if [[ $found -eq 0 ]]; then
      missing+=("$id")
    fi
  elif [[ "$line" =~ ^-\ \[([xX\ ])\]\ ([a-z0-9-]+)$ ]]; then
    mark="${BASH_REMATCH[1]}"
    id="${BASH_REMATCH[2]}"
    if [[ "$id" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
      continue
    fi
    cap_total=$((cap_total + 1))
    if [[ "$mark" == "x" || "$mark" == "X" ]]; then
      cap_done=$((cap_done + 1))
    fi
  fi
done < "$TRACK"

echo "Rust Master progress"
echo "  Labs:      ${lab_done}/${lab_total}"
echo "  Capstones: ${cap_done}/${cap_total}"
echo "  Remaining:"
n=0
for r in "${remaining[@]+"${remaining[@]}"}"; do
  if [[ $n -ge 12 ]]; then
    echo "    … +$(( ${#remaining[@]} - 12 )) more"
    break
  fi
  echo "    - $r"
  n=$((n + 1))
done

if [[ ${#missing[@]} -gt 0 ]]; then
  echo "" >&2
  echo "Missing lab files for: ${missing[*]}" >&2
  exit 1
fi
