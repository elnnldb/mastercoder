// Lab 04-01 — Containers + algorithms
//
// **WHY:** Prefer algorithms over raw loops. `std::sort`, `lower_bound`, and `unordered_map` cover most production data shaping.
//
// **WORKED EXAMPLE:** Sort ints, count frequencies, erase-remove idiom.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <algorithm>
#include <string>
#include <unordered_map>
#include <vector>

std::vector<int> sorted_copy(std::vector<int> v) {
  std::sort(v.begin(), v.end());
  return v;
}

std::unordered_map<std::string, int> frequencies(const std::vector<std::string>& words) {
  std::unordered_map<std::string, int> m;
  for (const auto& w : words) {
    ++m[w];
  }
  return m;
}

void erase_value(std::vector<int>& v, int x) {
  // erase-remove: remove shifts keepers forward; erase shrinks.
  v.erase(std::remove(v.begin(), v.end(), x), v.end());
}

MC_TEST(sort_works) {
  auto v = sorted_copy({3, 1, 2});
  MC_REQUIRE(v == std::vector<int>({1, 2, 3}));
}

MC_TEST(freq_map) {
  auto m = frequencies({"a", "b", "a", "a"});
  MC_REQUIRE_EQ(m["a"], 3);
  MC_REQUIRE_EQ(m["b"], 1);
}

MC_TEST(erase_remove) {
  std::vector<int> v{1, 2, 2, 3, 2};
  erase_value(v, 2);
  MC_REQUIRE(v == std::vector<int>({1, 3}));
}

MC_RUN_ALL()
