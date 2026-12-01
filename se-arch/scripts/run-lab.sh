#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

ID="${1:-}"
if [[ -z "$ID" ]]; then
  echo "Usage: $0 XX-YY | XX | --list" >&2
  echo "  e.g. $0 00-01   or: make lab 00-01" >&2
  exit 1
fi

if [[ "$ID" == "--list" ]]; then
  find "$ROOT" -path '*/src/lab_*.rs' | sed 's|.*/lab_||;s|\.rs$||' | \
    awk -F_ '{printf "%s-%s\n", $1, $2}' | sort -u
  exit 0
fi

if [[ "$ID" =~ ^[0-9]{2}$ ]]; then
  PREFIX="$ID"
  MOD_DIR=""
  for d in "$ROOT"/"$PREFIX"-*; do
    if [[ -d "$d" && -f "$d/Cargo.toml" ]]; then
      MOD_DIR="$d"
      break
    fi
  done
  if [[ -z "$MOD_DIR" ]]; then
    echo "No module for prefix: $ID" >&2
    exit 1
  fi
  CRATE="$(sed -n 's/^name = "\(.*\)"/\1/p' "$MOD_DIR/Cargo.toml" | head -1)"
  echo "Running module $CRATE"
  cargo test -p "$CRATE" --lib
  exit 0
fi

if [[ ! "$ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  echo "Lab id must be XX-YY or XX (got \"$ID\")." >&2
  exit 1
fi

PREFIX="${ID:0:2}"
MOD_DIR=""
for d in "$ROOT"/"$PREFIX"-*; do
  if [[ -d "$d" && -f "$d/Cargo.toml" ]]; then
    MOD_DIR="$d"
    break
  fi
done

if [[ -z "$MOD_DIR" ]]; then
  echo "No module for id: $ID" >&2
  exit 1
fi

CRATE="$(sed -n 's/^name = "\(.*\)"/\1/p' "$MOD_DIR/Cargo.toml" | head -1)"
SNAKE="lab_${ID//-/_}"

if ! ls "$MOD_DIR"/src/"${SNAKE}"*.rs > /dev/null 2>&1; then
  echo "No lab source matching ${SNAKE}*.rs in $MOD_DIR/src" >&2
  exit 1
fi

echo "Running $CRATE :: $SNAKE*"
cargo test -p "$CRATE" --lib "$SNAKE"
