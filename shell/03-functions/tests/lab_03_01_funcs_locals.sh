#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_03_01_funcs_locals.sh"

assert_eq "$(add 2 3)" "5"
assert_eq "$(factorial 5)" "120"
assert_eq "$(try_div 8 2)" "4"
assert_exit 1 bash -c 'source '"$(cd "$(dirname "$0")/.." && pwd)/lab_03_01_funcs_locals.sh"'; try_div 1 0'
done_testing
