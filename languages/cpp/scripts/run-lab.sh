#!/usr/bin/env bash
# Run one lab by id: ./scripts/run-lab.sh 00-01
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ID="${1:-}"
if [[ -z "$ID" ]]; then
  echo "usage: $0 XX-YY" >&2
  exit 1
fi
line="$(grep -E "^${ID} " "$ROOT/labs.manifest" || true)"
if [[ -z "$line" ]]; then
  echo "unknown lab id: $ID" >&2
  exit 1
fi
read -r id mod file <<<"$line"
mkdir -p "$ROOT/build"
out="$ROOT/build/$id"
CXX="${CXX:-c++}"
echo "==> $id ($mod/$file)"
$CXX -std=c++20 -Wall -Wextra -Wpedantic -O0 -g -I"$ROOT/include" -pthread \
  -o "$out" "$ROOT/$mod/$file"
exec "$out"
