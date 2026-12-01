// Lab 14-01 — Feature detection helpers
//
// **WHY:** Toolchain labs: encode compile-time feature checks your CMake/options would gate. Know what `__cplusplus` and feature-test macros mean.
//
// **WORKED EXAMPLE:** Detect C++20 and `std::span` availability-style helpers.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>

constexpr bool is_cpp20_or_later() {
#if defined(__cplusplus) && __cplusplus >= 202002L
  return true;
#else
  return false;
#endif
}

constexpr bool has_span_header() {
#if defined(__cpp_lib_span) && __cpp_lib_span >= 201902L
  return true;
#elif __has_include(<span>)
  return true;
#else
  return false;
#endif
}

std::string standard_label() {
  if (is_cpp20_or_later()) {
    return "c++20+";
  }
  return "pre-c++20";
}

MC_TEST(curriculum_targets_cpp20) {
  // This track builds with -std=c++20.
  MC_REQUIRE(is_cpp20_or_later());
  MC_REQUIRE_EQ(standard_label(), std::string("c++20+"));
}

MC_TEST(span_detectable) {
  MC_REQUIRE(has_span_header());
}

MC_RUN_ALL()
