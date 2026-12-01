#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_08_01_set_euo.sh"

assert_true 'must_cmd bash'
assert_exit 127 bash -c 'source '"$(cd "$(dirname "$0")/.." && pwd)/lab_08_01_set_euo.sh"'; must_cmd definitely_no_such_cmd_$$'
FOO=1 assert_true 'require_env FOO'
assert_exit 1 bash -c 'source '"$(cd "$(dirname "$0")/.." && pwd)/lab_08_01_set_euo.sh"'; require_env NOPE$$'
assert_exit 1 bash -c 'source '"$(cd "$(dirname "$0")/.." && pwd)/lab_08_01_set_euo.sh"'; pipefail_demo'
done_testing
