// Lab 08-02 — Perfect forwarding wrapper
//
// **WHY:** `std::forward` preserves value category into the callee. Wrappers that take `T&&` (forwarding ref) must forward — else you force copies or can't bind rvalues correctly.
//
// **WORKED EXAMPLE:** `emplace_like` constructs in place from forwarded args.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>
#include <utility>
#include <vector>

struct Tracker {
  static int copies;
  static int moves;
  std::string s;
  Tracker(std::string v) : s(std::move(v)) {}
  Tracker(const Tracker& o) : s(o.s) { ++copies; }
  Tracker(Tracker&& o) noexcept : s(std::move(o.s)) { ++moves; }
};

int Tracker::copies = 0;
int Tracker::moves = 0;

template <typename T, typename... Args>
T make_forwarded(Args&&... args) {
  return T(std::forward<Args>(args)...);
}

template <typename C, typename... Args>
void emplace_back_fwd(C& c, Args&&... args) {
  c.emplace_back(std::forward<Args>(args)...);
}

MC_TEST(forward_string_literal) {
  auto t = make_forwarded<Tracker>("hi");
  MC_REQUIRE_EQ(t.s, std::string("hi"));
}

MC_TEST(emplace_avoids_extra_copy) {
  Tracker::copies = 0;
  Tracker::moves = 0;
  std::vector<Tracker> v;
  v.reserve(2);
  emplace_back_fwd(v, std::string("a"));
  MC_REQUIRE_EQ(Tracker::copies, 0);
  MC_REQUIRE_EQ(v[0].s, std::string("a"));
}

MC_RUN_ALL()
