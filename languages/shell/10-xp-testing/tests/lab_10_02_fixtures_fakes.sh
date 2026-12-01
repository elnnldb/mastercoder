#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_10_02_fixtures_fakes.sh"

d=$(with_fixture_dir)
assert_true "[[ -f '$d/input/a.txt' ]]"
tmp=$(mktemp)
stamp_with fake_clock "$tmp"
assert_eq "$(cat "$tmp")" "2020-01-01T00:00:00Z"
rm -rf "$d" "$tmp"
done_testing
