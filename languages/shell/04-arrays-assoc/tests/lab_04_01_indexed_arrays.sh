#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_04_01_indexed_arrays.sh"

assert_eq "$(array_len a b c)" "3"
assert_eq "$(array_join - a b c)" "a-b-c"
assert_true 'array_contains b a b c'
assert_false 'array_contains z a b c'
done_testing
