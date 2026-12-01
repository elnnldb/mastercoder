#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILD="$ROOT/build"
LIB="$ROOT/lib"
COROUTINES_VER="1.9.0"
COROUTINES_JAR="$LIB/kotlinx-coroutines-core-jvm-$COROUTINES_VER.jar"
LAB_ID="${1:-}"
if [[ -z "$LAB_ID" || ! "$LAB_ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  echo "Usage: $0 XX-YY" >&2
  exit 2
fi
mod="${LAB_ID%%-*}"
yy="${LAB_ID#*-}"
mod_dir=""
for d in "$ROOT"/${mod}-*; do
  [[ -d "$d" ]] && mod_dir="$d" && break
done
[[ -n "$mod_dir" ]] || { echo "No module $mod" >&2; exit 1; }

src=""
for f in "$mod_dir"/src/*.kt; do
  [[ -f "$f" ]] || continue
  base="$(basename "$f" .kt)"
  case "$base" in
    Lab${mod}_${yy}_*) src="$f"; break ;;
  esac
done
[[ -n "$src" ]] || { echo "Lab not found $LAB_ID" >&2; ls "$mod_dir/src" >&2; exit 1; }

mkdir -p "$BUILD" "$LIB"
if [[ ! -f "$COROUTINES_JAR" ]]; then
  echo "Fetching kotlinx-coroutines-core $COROUTINES_VER"
  curl -fsSL -o "$COROUTINES_JAR" \
    "https://repo1.maven.org/maven2/org/jetbrains/kotlinx/kotlinx-coroutines-core-jvm/${COROUTINES_VER}/kotlinx-coroutines-core-jvm-${COROUTINES_VER}.jar"
fi

cp="$BUILD:$COROUTINES_JAR"
kotlinc -cp "$cp" -d "$BUILD" "$ROOT/common/mastercoder/Assert.kt" "$src"

pkg=$(grep -E '^package ' "$src" | head -1 | awk '{print $2}' | tr -d '\r')
obj=$(grep -E '^object Lab' "$src" | head -1 | awk '{print $2}')
if [[ -n "$obj" ]]; then
  main="${pkg}.${obj}"
else
  main="${pkg}.$(basename "$src" .kt)Kt"
fi
kotlin -cp "$cp" "$main"
