#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TRACK="$ROOT/progress/TRACK.md"
echo "=== Progress (from TRACK.md) ==="
if [[ -f "$TRACK" ]]; then
  total=$(grep -cE '^- \[[ x]\]' "$TRACK" || true)
  done=$(grep -cE '^- \[x\]' "$TRACK" || true)
  echo "Checked: $done / $total"
else
  echo "No TRACK.md"
fi
echo
echo "=== Lab files present ==="
"$ROOT/scripts/run-lab.sh" --list | while read -r id; do
  echo "  $id"
done
