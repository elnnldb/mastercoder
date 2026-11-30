// Lab 16-01 — Minimal public surface
//
// **WHY:** Libraries: only export what users need. Hide helpers in detail namespaces / anonymous namespaces / private headers.
//
// **WORKED EXAMPLE:** `mc::version()` public; `detail::join` not part of stable API (demonstrated).
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>
#include <vector>

namespace mc {
namespace detail {
// NOT part of public API — may change without semver major.
inline std::string join(const std::vector<std::string>& parts, char sep) {
  std::string out;
  for (std::size_t i = 0; i < parts.size(); ++i) {
    if (i) {
      out.push_back(sep);
    }
    out += parts[i];
  }
  return out;
}
}  // namespace detail

/// Public: stable.
inline std::string version() { return "1.0.0"; }

/// Public: thin wrapper — implementation may use detail::join.
inline std::string csv(const std::vector<std::string>& parts) {
  return detail::join(parts, ',');
}

}  // namespace mc

MC_TEST(public_version) {
  MC_REQUIRE_EQ(mc::version(), std::string("1.0.0"));
}

MC_TEST(csv_via_hidden_join) {
  MC_REQUIRE_EQ(mc::csv({"a", "b", "c"}), std::string("a,b,c"));
}

MC_RUN_ALL()
