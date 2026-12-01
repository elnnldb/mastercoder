#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
TARGET="${1:-}"
if [[ -z "$TARGET" ]]; then
  echo "usage: ./scripts/run-lab.sh 00 | 00-01 | Lab0001"
  exit 1
fi
if [[ "$TARGET" =~ ^[0-9]{2}$ ]]; then
  swift test --filter "Lab${TARGET}"
  exit 0
fi
if [[ "$TARGET" =~ ^([0-9]{2})-([0-9]{2})$ ]]; then
  swift test --filter "Lab${BASH_REMATCH[1]}${BASH_REMATCH[2]}"
  exit 0
fi
swift test --filter "$TARGET"
