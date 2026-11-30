// Lab 11-02 — Pure transform + impure edge
//
// **WHY:** Keep domain transforms pure (no I/O). Impure edges load/store. Tests hit the pure core without mocks for disks.
//
// **WORKED EXAMPLE:** `normalize` pure; `load_and_normalize` is the impure edge stub.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <cctype>
#include <string>
#include <vector>

/// Pure: deterministic, no I/O.
std::string normalize(std::string s) {
  std::string out;
  out.reserve(s.size());
  for (unsigned char c : s) {
    if (std::isalnum(c)) {
      out.push_back(static_cast<char>(std::tolower(c)));
    }
  }
  return out;
}

std::vector<std::string> normalize_all(std::vector<std::string> rows) {
  for (auto& r : rows) {
    r = normalize(std::move(r));
  }
  return rows;
}

/// Impure edge (stub): would read file / network in production.
std::vector<std::string> load_and_normalize(const std::vector<std::string>& raw) {
  return normalize_all(raw);
}

MC_TEST(pure_normalize) {
  MC_REQUIRE_EQ(normalize("Ab-C!"), std::string("abc"));
}

MC_TEST(batch_edge) {
  auto out = load_and_normalize({"Hi!", "X Y"});
  MC_REQUIRE(out == std::vector<std::string>({"hi", "xy"}));
}

MC_RUN_ALL()
