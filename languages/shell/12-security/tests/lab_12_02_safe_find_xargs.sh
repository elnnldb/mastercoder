#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_12_02_safe_find_xargs.sh"

d=$(mktemp -d)
printf x >"$d/a.txt"
printf y >"$d/b c.txt"
assert_eq "$(count_files0 "$d")" "2"
assert_contains "$(list_basenames0 "$d")" "b c.txt"
rm -rf "$d"
done_testing
