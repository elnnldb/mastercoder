#!/usr/bin/env bash
set -euo pipefail

ID="${1:-}"
if [[ -z "$ID" ]]; then
  echo "Usage: ./scripts/run-lab.sh <id>   e.g. ./scripts/run-lab.sh 00-01" >&2
  echo "   or: make lab 00-01" >&2
  exit 1
fi

if [[ ! "$ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  echo "Lab id must be XX-YY (got \"$ID\"). Example: 00-01" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

PREFIX="${ID:0:2}"
MOD_DIR=""
for d in "$ROOT"/"$PREFIX"-*; do
  if [[ -d "$d" ]]; then
    MOD_DIR="$d"
    break
  fi
done

if [[ -z "$MOD_DIR" || ! -d "$MOD_DIR" ]]; then
  echo "No module for id: $ID" >&2
  exit 1
fi

# Written kata companion (markdown) — still run the .rs tests
KATA="$MOD_DIR/labs/${ID}-"*".md"
if compgen -G "$KATA" > /dev/null 2>&1; then
  echo "Note: written kata exists — $(compgen -G "$KATA" | head -1)"
fi

CRATE="$(sed -n 's/^name = "\(.*\)"/\1/p' "$MOD_DIR/Cargo.toml" | head -1)"
SNAKE="lab_${ID//-/_}"

# Ensure the lab source file exists
if ! ls "$MOD_DIR"/src/"${SNAKE}"*.rs > /dev/null 2>&1; then
  echo "No lab source matching ${SNAKE}*.rs in $MOD_DIR/src" >&2
  exit 1
fi

echo "Running $CRATE :: $SNAKE*"
cargo test -p "$CRATE" "$SNAKE"
