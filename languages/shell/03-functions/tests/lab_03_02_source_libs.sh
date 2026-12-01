#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_03_02_source_libs.sh"

assert_eq "$(lib_version)" "1.0.0"
assert_eq "$(mc_join , a b c)" "a,b,c"
done_testing
