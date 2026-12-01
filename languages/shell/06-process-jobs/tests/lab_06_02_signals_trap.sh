#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
LAB="$(cd "$(dirname "$0")/.." && pwd)/lab_06_02_signals_trap.sh"

marker=$(mktemp)
# run in subshell so EXIT trap fires
tmp_path=$(bash -c "source '$LAB'; with_tmp_cleanup '$marker'")
assert_eq "$(cat "$marker")" "clean"
assert_false "[[ -f '$tmp_path' ]]"
rm -f "$marker"
done_testing
