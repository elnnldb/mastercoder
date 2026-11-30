#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_11_02_tmpfiles_cleanup.sh"

dest=$(mktemp)
atomic_replace "$dest" "v2"
assert_eq "$(cat "$dest")" "v2"
assert_eq "$(bash -c "source $(cd "$(dirname "$0")/.." && pwd)/lab_11_02_tmpfiles_cleanup.sh; with_temp_file hi")" "hi"
rm -f "$dest"
done_testing
