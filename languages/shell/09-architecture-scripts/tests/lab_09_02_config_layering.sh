#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_09_02_config_layering.sh"

assert_eq "$(resolve_config def)" "def"
assert_eq "$(resolve_config def file)" "file"
assert_eq "$(resolve_config def file env)" "env"
assert_eq "$(resolve_config def file env flag)" "flag"
done_testing
