#!/usr/bin/env bash
# Summarize progress/TRACK.md and sanity-check lab files exist.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TRACK="$ROOT/progress/TRACK.md"

done=$(grep -cE '^- \[[xX]\]' "$TRACK" || true)
todo=$(grep -cE '^- \[ \]' "$TRACK" || true)
echo "TRACK: $done done, $todo remaining"

missing=0
while read -r id mod file; do
  [[ -z "$id" ]] && continue
  if [[ ! -f "$ROOT/$mod/$file" ]]; then
    echo "MISSING $mod/$file"
    missing=$((missing + 1))
  fi
done < "$ROOT/labs.manifest"

if [[ $missing -eq 0 ]]; then
  echo "labs.manifest: all files present"
else
  echo "labs.manifest: $missing missing"
  exit 1
fi
