#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_01_02_param_expand.sh"

assert_eq "$(default_str '' none)" "none"
assert_eq "$(default_str hi none)" "hi"
assert_eq "$(strip_ext file.tar.gz)" "file.tar"
assert_eq "$(strip_all_ext file.tar.gz)" "file"
assert_eq "$(len_of abc)" "3"
done_testing
