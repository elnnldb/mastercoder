#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
TARGET="${1:-}"
if [[ -z "$TARGET" ]]; then
  echo "usage: ./scripts/run-lab.sh <module-or-lab>   e.g. 00  |  00-01  |  lab_00_01_..."
  exit 1
fi
if [[ "$TARGET" =~ ^[0-9]{2}$ ]]; then
  DIR=$(ls -d ${TARGET}-* 2>/dev/null | head -1)
  pytest -q "$DIR"
  exit 0
fi
if [[ "$TARGET" =~ ^([0-9]{2})-([0-9]{2})$ ]]; then
  MOD="${BASH_REMATCH[1]}"
  LAB="${BASH_REMATCH[2]}"
  DIR=$(ls -d ${MOD}-* 2>/dev/null | head -1)
  pytest -q "$DIR"/test_lab_${MOD}_${LAB}_*.py
  exit 0
fi
pytest -q -k "$TARGET"
