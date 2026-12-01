#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_12_01_injection_quoting.sh"

assert_true 'reject_metachar abc_1'
assert_false 'reject_metachar "a;b"'
assert_eq "$(safe_printf 'a b')" "a b"
assert_eq "$(safe_run printf '%s' hello)" "hello"
done_testing
