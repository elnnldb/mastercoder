#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_05_02_redirects_heredoc.sh"

tmp=$(mktemp)
write_heredoc "$tmp"
assert_eq "$(wc -l <"$tmp" | tr -d ' ')" "2"
append_line "$tmp" line3
assert_eq "$(tail -1 "$tmp")" "line3"
rm -f "$tmp"
assert_contains "$(capture_stderr bash -c 'echo err >&2')" "err"
done_testing
