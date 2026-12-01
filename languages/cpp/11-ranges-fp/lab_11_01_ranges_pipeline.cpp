// Lab 11-01 — Ranges / algorithm pipeline
//
// **WHY:** C++20 ranges compose lazily. Even without ranges, algorithm pipelines (`transform`+`copy_if`) keep intent clear and allocation explicit.
//
// **WORKED EXAMPLE:** Filter evens, square them — via ranges if available.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <algorithm>
#include <ranges>
#include <vector>

std::vector<int> even_squares(const std::vector<int>& in) {
  std::vector<int> out;
  for (int x : in | std::views::filter([](int v) { return v % 2 == 0; })
                  | std::views::transform([](int v) { return v * v; })) {
    out.push_back(x);
  }
  return out;
}

MC_TEST(pipeline) {
  auto v = even_squares({1, 2, 3, 4, 5});
  MC_REQUIRE(v == std::vector<int>({4, 16}));
}

MC_TEST(empty_in) {
  MC_REQUIRE(even_squares({}).empty());
}

MC_RUN_ALL()
