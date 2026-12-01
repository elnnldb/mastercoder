#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_13_02_version_checksum.sh"

d=$(mktemp -d)
write_version "$d/VERSION" "1.2.3"
assert_eq "$(read_version "$d/VERSION")" "1.2.3"
printf 'data\n' >"$d/f"
sum=$(checksum_file "$d/f")
assert_true "verify_checksum '$d/f' '$sum'"
assert_false "verify_checksum '$d/f' deadbeef"
rm -rf "$d"
done_testing
