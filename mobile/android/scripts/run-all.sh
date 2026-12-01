#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fail=0
for d in "$ROOT"/[0-9][0-9]-*; do
  [[ -d "$d" ]] || continue
  for f in "$d"/src/Lab*.kt; do
    [[ -f "$f" ]] || continue
    base="$(basename "$f" .kt)"
    # Lab00_01_Foo → 00-01
    if [[ "$base" =~ Lab([0-9]{2})_([0-9]{2})_ ]]; then
      id="${BASH_REMATCH[1]}-${BASH_REMATCH[2]}"
      echo "==> $id"
      if ! "$ROOT/scripts/run-lab.sh" "$id"; then
        fail=1
      fi
    fi
  done
done
exit $fail
