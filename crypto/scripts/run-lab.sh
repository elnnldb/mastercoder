#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
if [[ -x "$ROOT/.venv/bin/python" ]]; then
  PY="$ROOT/.venv/bin/python"
else
  PY="python3"
fi

if [[ "${1:-}" == "--list" ]]; then
  find "$ROOT" -name 'lab_*.py' | sed 's|.*/lab_||;s|\.py$||' | \
    awk -F_ '{printf "%s-%s\n", $1, $2}' | sort -u
  exit 0
fi

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 XX-YY | --list | module-prefix (e.g. 00)" >&2
  exit 1
fi

ID="$1"
if [[ "$ID" =~ ^[0-9]{2}$ ]]; then
  "$PY" -m pytest -q "$ROOT"/${ID}-*/test_lab_${ID}_*.py
elif [[ "$ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  mod="${ID%%-*}"
  num="${ID##*-}"
  "$PY" -m pytest -q "$ROOT"/${mod}-*/test_lab_${mod}_${num}_*.py
else
  "$PY" -m pytest -q "$@"
fi
