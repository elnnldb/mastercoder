// Lab 00-02 — lvalue / rvalue / value categories
//
// **WHY:** Expressions have value categories. Overload resolution picks `&` vs `&&`. Moving from an rvalue steals resources; naming an object makes it an lvalue again.
//
// **WORKED EXAMPLE:** `sink(std::move(s))` binds to `&&`; `sink(s)` binds to `&` when both exist.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>
#include <utility>

enum class Bound { Lvalue, Rvalue };

Bound classify(std::string&) { return Bound::Lvalue; }
Bound classify(std::string&&) { return Bound::Rvalue; }

/// Consume by rvalue-ref — steals the buffer when possible.
std::string sink(std::string&& s) {
  // After move-from, `s` is valid but unspecified — we return the stolen value.
  return std::move(s);
}

/// Prefer const-ref when you only read.
std::size_t len_of(const std::string& s) { return s.size(); }

MC_TEST(named_is_lvalue) {
  std::string s = "hi";
  MC_REQUIRE(classify(s) == Bound::Lvalue);
}

MC_TEST(temporary_is_rvalue) {
  MC_REQUIRE(classify(std::string("tmp")) == Bound::Rvalue);
}

MC_TEST(move_casts_to_rvalue) {
  std::string s = "owned";
  MC_REQUIRE(classify(std::move(s)) == Bound::Rvalue);
  // `s` still named and usable as empty/unspecified string.
  (void)s;
}

MC_TEST(sink_steals) {
  std::string s = "payload";
  std::string out = sink(std::move(s));
  MC_REQUIRE_EQ(out, std::string("payload"));
}

MC_TEST(const_ref_binds_temporary) {
  MC_REQUIRE_EQ(len_of(std::string("abc")), 3u);
}

MC_RUN_ALL()
