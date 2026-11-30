#!/usr/bin/env bash
# Usage: ./scripts/run-lab.sh 00-01
#    or: cargo lab 00-01   (via .cargo/config.toml alias)
set -euo pipefail

id="${1:-}"
if [[ -z "$id" ]]; then
  echo "Usage: cargo lab <id>   e.g. cargo lab 00-01" >&2
  exit 1
fi

# Normalize 00-01 → 00_01 for Rust module/filter matching
norm="${id//-/_}"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

match_pkg=""
match_filter=""

for dir in [0-9][0-9]-*; do
  [[ -d "$dir/src" ]] || continue
  for f in "$dir"/src/lab_*.rs; do
    [[ -f "$f" ]] || continue
    base="$(basename "$f" .rs)" # lab_00_01_big_o
    # Match lab_<id>_... where id is 00_01
    if [[ "$base" == lab_${norm}_* ]] || [[ "$base" == lab_${norm} ]]; then
      # package name from Cargo.toml
      match_pkg="$(sed -n 's/^name = "\\(.*\\)"/\\1/p' "$dir/Cargo.toml" | head -1)"
      match_filter="$base"
      break 2
    fi
  done
done

if [[ -z "$match_pkg" ]]; then
  echo "No lab found for id: $id" >&2
  exit 1
fi

echo "Running $match_pkg :: $match_filter"
cargo test -p "$match_pkg" "$match_filter" -- --nocapture
