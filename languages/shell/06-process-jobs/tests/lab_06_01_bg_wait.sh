#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_06_01_bg_wait.sh"

assert_eq "$(wait_ok_jobs)" "ok"
tmp=$(mktemp)
bg_echo hi "$tmp"
assert_eq "$(cat "$tmp")" "hi"
rm -f "$tmp"
done_testing
