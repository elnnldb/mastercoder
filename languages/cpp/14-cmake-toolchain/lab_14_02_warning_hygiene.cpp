// Lab 14-02 — Warning / assert hygiene
//
// **WHY:** Treat warnings as errors in CI. Use `static_assert` for invariants; prefer explicit casts over silencing. `[[nodiscard]]` catches ignored results.
//
// **WORKED EXAMPLE:** nodiscard parse; static_assert size; narrowing checked.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <cstdint>
#include <limits>
#include <optional>
#include <string>

[[nodiscard]] std::optional<int> parse_nonneg(const std::string& s) {
  if (s.empty() || s[0] == '-') {
    return std::nullopt;
  }
  try {
    return std::stoi(s);
  } catch (...) {
    return std::nullopt;
  }
}

bool fits_in_int16(int v) {
  return v >= std::numeric_limits<std::int16_t>::min() &&
         v <= std::numeric_limits<std::int16_t>::max();
}

static_assert(sizeof(std::int32_t) == 4, "int32 must be 4 bytes");

MC_TEST(nodiscard_parse) {
  auto a = parse_nonneg("12");
  MC_REQUIRE(a.has_value());
  MC_REQUIRE_EQ(*a, 12);
  MC_REQUIRE(!parse_nonneg("-1").has_value());
}

MC_TEST(narrow_check) {
  MC_REQUIRE(fits_in_int16(1000));
  MC_REQUIRE(!fits_in_int16(100000));
}

MC_RUN_ALL()
