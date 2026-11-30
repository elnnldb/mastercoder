#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_13_01_install_layout.sh"

p=$(mktemp -d)
install_layout "$p"
assert_true "layout_ok '$p'"
rm -rf "$p"
done_testing
