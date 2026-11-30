#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TRACK="$ROOT/progress/TRACK.md"

total=$(grep -c '^\- \[.\]' "$TRACK" || true)
done=$(grep -c '^\- \[x\]' "$TRACK" || true)
open=$((total - done))

echo "dartmaster progress"
echo "  done:  $done"
echo "  open:  $open"
echo "  total: $total"
echo
echo "See progress/TRACK.md"
