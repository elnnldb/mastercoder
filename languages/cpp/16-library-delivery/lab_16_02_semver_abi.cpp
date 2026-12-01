// Lab 16-02 — Semver / ABI notes in code
//
// **WHY:** Semver: breaking API → major; additive → minor; fixes → patch. ABI breaks are subtler (layout, calling convention) — document and version shared libs.
//
// **WORKED EXAMPLE:** `ApiVersion` encodes major.minor; `is_compatible` checks major match.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

struct ApiVersion {
  int major;
  int minor;
  int patch;

  /// Same major, caller minor <= provider minor.
  bool is_compatible_with(ApiVersion provider) const {
    if (major != provider.major) {
      return false;
    }
    if (minor > provider.minor) {
      return false;
    }
    return true;
  }
};

enum class Bump { Major, Minor, Patch };

ApiVersion bump(ApiVersion v, Bump b) {
  switch (b) {
    case Bump::Major:
      return {v.major + 1, 0, 0};
    case Bump::Minor:
      return {v.major, v.minor + 1, 0};
    case Bump::Patch:
      return {v.major, v.minor, v.patch + 1};
  }
  return v;
}

MC_TEST(compatible_same_major) {
  ApiVersion client{1, 2, 0};
  ApiVersion lib{1, 4, 3};
  MC_REQUIRE(client.is_compatible_with(lib));
}

MC_TEST(incompatible_major) {
  ApiVersion client{2, 0, 0};
  ApiVersion lib{1, 9, 0};
  MC_REQUIRE(!client.is_compatible_with(lib));
}

MC_TEST(bump_rules) {
  ApiVersion v{1, 2, 3};
  auto major = bump(v, Bump::Major);
  MC_REQUIRE_EQ(major.major, 2);
  MC_REQUIRE_EQ(major.minor, 0);
  auto minor = bump(v, Bump::Minor);
  MC_REQUIRE_EQ(minor.minor, 3);
  MC_REQUIRE_EQ(minor.patch, 0);
}

MC_RUN_ALL()
