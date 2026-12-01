#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_00_02_test_arith.sh"

assert_true 'is_int 42'
assert_false 'is_int abc'
assert_eq "$(max 3 5)" "5"
assert_eq "$(clamp 11 0 10)" "10"
assert_eq "$(clamp -1 0 10)" "0"
done_testing
