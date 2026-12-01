#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_01_01_quotes_split.sh"

assert_eq "$(safe_echo hello world)" "hello world"
assert_eq "$(count_args "a b" c)" "2"
assert_eq "$(join_by , a b c)" "a,b,c"
done_testing
