#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_11_01_idempotent_ops.sh"

base=$(mktemp -d)
ensure_dir "$base/a/b"
ensure_dir "$base/a/b"
assert_true "[[ -d '$base/a/b' ]]"
ensure_link "$base/a/b" "$base/link"
ensure_link "$base/a/b" "$base/link"
assert_true "[[ -L '$base/link' ]]"
rm -rf "$base"
done_testing
