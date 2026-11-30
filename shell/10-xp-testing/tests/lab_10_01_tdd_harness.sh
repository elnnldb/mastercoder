#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
source "$ROOT/lib/assert.sh"
source "$(cd "$(dirname "$0")/.." && pwd)/lab_10_01_tdd_harness.sh"

assert_eq "$(fizzbuzz 1)" "1"
assert_eq "$(fizzbuzz 3)" "Fizz"
assert_eq "$(fizzbuzz 5)" "Buzz"
assert_eq "$(fizzbuzz 15)" "FizzBuzz"
done_testing
