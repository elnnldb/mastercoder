#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_07_01_awk_sed.sh"

assert_eq "$(field_n 2 a b c)" "b"
assert_eq "$(sed_replace 's/foo/bar/' foo-baz)" "bar-baz"
assert_eq "$(count_nonempty a '' b)" "2"
done_testing
