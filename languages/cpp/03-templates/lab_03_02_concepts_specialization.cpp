// Lab 03-02 — Specialization / concepts
//
// **WHY:** Full specialization customizes behavior for a type. Concepts (C++20) constrain templates with readable errors instead of deep SFINAE.
//
// **WORKED EXAMPLE:** `SizeOf<T>` default vs `SizeOf<void>`; `addable` concept gates `sum`.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <concepts>
#include <cstddef>
#include <string>
#include <type_traits>

template <typename T>
struct SizeOf {
  static constexpr std::size_t value = sizeof(T);
};

template <>
struct SizeOf<void> {
  static constexpr std::size_t value = 0;
};

template <typename T>
concept Addable = requires(T a, T b) {
  { a + b } -> std::convertible_to<T>;
};

template <Addable T>
T sum(T a, T b) {
  return a + b;
}

MC_TEST(primary_sizeof) {
  MC_REQUIRE(SizeOf<int>::value == sizeof(int));
}

MC_TEST(specialized_void) {
  MC_REQUIRE_EQ(SizeOf<void>::value, 0u);
}

MC_TEST(concept_sum) {
  MC_REQUIRE_EQ(sum(2, 3), 5);
  MC_REQUIRE_EQ(sum(std::string("a"), std::string("b")), std::string("ab"));
}

MC_RUN_ALL()
