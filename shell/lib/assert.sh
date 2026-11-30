#!/usr/bin/env bash
# Minimal assert harness for shell labs.
ASSERT_COUNT=0
ASSERT_FAIL=0

assert_eq() {
  local got="$1" want="$2" name="${3:-eq}"
  ASSERT_COUNT=$((ASSERT_COUNT + 1))
  if [[ "$got" == "$want" ]]; then
    return 0
  fi
  echo "FAIL $name: got='$got' want='$want'" >&2
  ASSERT_FAIL=$((ASSERT_FAIL + 1))
  return 0
}

assert_true() {
  local name="${2:-true}"
  ASSERT_COUNT=$((ASSERT_COUNT + 1))
  if eval "$1"; then
    return 0
  fi
  echo "FAIL $name: expected true: $1" >&2
  ASSERT_FAIL=$((ASSERT_FAIL + 1))
  return 0
}

assert_false() {
  local name="${2:-false}"
  ASSERT_COUNT=$((ASSERT_COUNT + 1))
  if eval "$1"; then
    echo "FAIL $name: expected false: $1" >&2
    ASSERT_FAIL=$((ASSERT_FAIL + 1))
    return 0
  fi
  return 0
}

assert_contains() {
  local hay="$1" needle="$2" name="${3:-contains}"
  ASSERT_COUNT=$((ASSERT_COUNT + 1))
  if [[ "$hay" == *"$needle"* ]]; then
    return 0
  fi
  echo "FAIL $name: '$hay' missing '$needle'" >&2
  ASSERT_FAIL=$((ASSERT_FAIL + 1))
  return 0
}

assert_exit() {
  local want="$1"
  shift
  local name="exit:$want"
  ASSERT_COUNT=$((ASSERT_COUNT + 1))
  set +e
  "$@" >/dev/null 2>&1
  local got=$?
  set -e
  if [[ "$got" -eq "$want" ]]; then
    return 0
  fi
  echo "FAIL $name: got=$got" >&2
  ASSERT_FAIL=$((ASSERT_FAIL + 1))
  return 0
}

done_testing() {
  if [[ "$ASSERT_FAIL" -ne 0 ]]; then
    echo "FAILED: $ASSERT_FAIL/$ASSERT_COUNT assertions" >&2
    exit 1
  fi
  echo "ok $ASSERT_COUNT assertions"
}
