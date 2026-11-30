#!/usr/bin/env bash
# Lab 10-01 — TDD with harness
# WHY: TDD in shell: assert first, then implement.
# WORKED EXAMPLE: fizzbuzz

fizzbuzz() {
  local n="$1"
  if (( n % 15 == 0 )); then echo FizzBuzz
  elif (( n % 3 == 0 )); then echo Fizz
  elif (( n % 5 == 0 )); then echo Buzz
  else echo "$n"
  fi
}
