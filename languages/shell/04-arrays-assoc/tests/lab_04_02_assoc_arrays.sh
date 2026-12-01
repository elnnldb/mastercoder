#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_04_02_assoc_arrays.sh"

assert_eq "$(freq_count a b a | tr '\n' ' ')" "a:2 b:1 "
declare -A M=([host]=localhost)
assert_eq "$(get_or_default M host x)" "localhost"
assert_eq "$(get_or_default M missing x)" "x"
done_testing
