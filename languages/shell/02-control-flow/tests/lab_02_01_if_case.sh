#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_02_01_if_case.sh"

assert_eq "$(http_class 404)" "client"
assert_eq "$(http_class 200)" "success"
assert_eq "$(role_for admin)" "wheel"
assert_eq "$(role_for bob)" "user"
done_testing
