#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
# Don't source with set -e for the pipe demo lab file directly into this shell
# for run_pipe_status — call in subshell
LAB="$(cd "$(dirname "$0")/.." && pwd)/lab_05_01_pipes_status.sh"
source "$LAB"

assert_eq "$(run_pipe_status)" "0 1 0"
assert_eq "$(count_lines a b c)" "3"
done_testing
