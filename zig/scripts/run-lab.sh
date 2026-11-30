#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
ZIG="${ZIG:-zig}"
TARGET="${1:-}"
if [[ -z "$TARGET" ]]; then
  echo "usage: ./scripts/run-lab.sh 00 | 00-01 | lab_00_01_comptime_fib"
  exit 1
fi
if [[ "$TARGET" =~ ^[0-9]{2}$ ]]; then
  for f in ${TARGET}-*/lab_*.zig; do echo "== $f"; "$ZIG" test "$f"; done
  exit 0
fi
if [[ "$TARGET" =~ ^([0-9]{2})-([0-9]{2})$ ]]; then
  MOD="${BASH_REMATCH[1]}"; LAB="${BASH_REMATCH[2]}"
  f=$(ls ${MOD}-*/lab_${MOD}_${LAB}_*.zig | head -1)
  "$ZIG" test "$f"
  exit 0
fi
f=$(find . -name "${TARGET}.zig" | head -1)
"$ZIG" test "$f"
