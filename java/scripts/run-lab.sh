#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILD="$ROOT/build"
LAB_ID="${1:-}"
if [[ -z "$LAB_ID" || ! "$LAB_ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  echo "Usage: $0 XX-YY  (e.g. 00-01)" >&2
  exit 2
fi
mod="${LAB_ID%%-*}"
yy="${LAB_ID#*-}"
mod_dir=""
for d in "$ROOT"/${mod}-*; do
  if [[ -d "$d" ]]; then mod_dir="$d"; break; fi
done
if [[ -z "$mod_dir" ]]; then
  echo "No module for $mod" >&2
  exit 1
fi
src=""
for f in "$mod_dir"/src/*.java; do
  [[ -f "$f" ]] || continue
  base="$(basename "$f" .java)"
  case "$base" in
    Lab${mod}_${yy}_*) src="$f"; break ;;
  esac
done
if [[ -z "$src" ]]; then
  echo "Lab source not found for $LAB_ID in $mod_dir/src" >&2
  ls -la "$mod_dir/src" >&2 || true
  exit 1
fi
mkdir -p "$BUILD"
javac -d "$BUILD" -cp "$BUILD" "$ROOT/common/mastercoder/Assert.java" "$src"
pkg=$(grep -E '^package ' "$src" | head -1 | awk '{print $2}' | tr -d ';')
cls="$(basename "$src" .java)"
main="${pkg}.${cls}"
java -cp "$BUILD" "$main"
