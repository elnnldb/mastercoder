#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
# shellcheck source=../../lib/assert.sh
source "$ROOT/lib/assert.sh"
# shellcheck source=../lab_00_01_vars_exit.sh
source "$(cd "$(dirname "$0")/.." && pwd)/lab_00_01_vars_exit.sh"

assert_eq "$(greet Ada)" "hello, Ada"
assert_eq "$(greet)" "hello, world"
assert_exit 7 bash -c 'source '"$(cd "$(dirname "$0")/.." && pwd)/lab_00_01_vars_exit.sh"'; die_with 7'
assert_eq "$(NAME=x require_var NAME)" "x"
assert_exit 1 bash -c 'source '"$(cd "$(dirname "$0")/.." && pwd)/lab_00_01_vars_exit.sh"'; require_var NOPE'
done_testing
