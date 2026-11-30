#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
LAB="$(cd "$(dirname "$0")/.." && pwd)/lab_08_02_err_trap_cleanup.sh"

m=$(mktemp)
assert_eq "$(bash -c "source '$LAB'; run_with_cleanup '$m' 0")" "ok"
assert_false "[[ -f '$m' ]]"

m=$(mktemp)
set +e
bash -c "source '$LAB'; run_with_cleanup '$m' 1"
rc=$?
set -e
assert_eq "$rc" "1"
assert_false "[[ -f '$m' ]]"
done_testing
