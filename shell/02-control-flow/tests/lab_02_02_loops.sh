#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_02_02_loops.sh"

assert_eq "$(sum_seq 1 3)" "6"
assert_eq "$(filter_even 1 2 3 4 | tr '\n' ' ')" "2 4 "
done_testing
