#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_09_01_cli_subcommands.sh"

assert_eq "$(cli_main greet Ada)" "hello Ada"
assert_eq "$(cli_main version)" "1.0.0"
assert_exit 2 bash -c 'source '"$(cd "$(dirname "$0")/.." && pwd)/lab_09_01_cli_subcommands.sh"'; cli_main nope'
done_testing
