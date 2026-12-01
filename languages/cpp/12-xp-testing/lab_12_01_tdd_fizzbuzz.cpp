// Lab 12-01 — TDD fizzbuzz
//
// **WHY:** Red-green-refactor: write the failing assertion first (mentally), implement the minimum, then tidy. Tests are the spec.
//
// **WORKED EXAMPLE:** 1→1, 3→Fizz, 5→Buzz, 15→FizzBuzz.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>

std::string fizzbuzz(int n) {
  if (n % 15 == 0) {
    return "FizzBuzz";
  }
  if (n % 3 == 0) {
    return "Fizz";
  }
  if (n % 5 == 0) {
    return "Buzz";
  }
  return std::to_string(n);
}

MC_TEST(plain_number) { MC_REQUIRE_EQ(fizzbuzz(1), std::string("1")); }
MC_TEST(fizz) { MC_REQUIRE_EQ(fizzbuzz(3), std::string("Fizz")); }
MC_TEST(buzz) { MC_REQUIRE_EQ(fizzbuzz(10), std::string("Buzz")); }
MC_TEST(fizzbuzz_case) { MC_REQUIRE_EQ(fizzbuzz(30), std::string("FizzBuzz")); }

MC_RUN_ALL()
