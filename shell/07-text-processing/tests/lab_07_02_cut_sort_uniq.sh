#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_07_02_cut_sort_uniq.sh"

assert_eq "$(unique_sorted b a a | tr '\n' ' ')" "a b "
assert_eq "$(col1 a:1 b:2 | tr '\n' ' ')" "a b "
assert_contains "$(freq_lines a a b)" "2"
done_testing
