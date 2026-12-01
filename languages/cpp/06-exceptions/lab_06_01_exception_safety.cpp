// Lab 06-01 — Basic / strong exception safety
//
// **WHY:** Basic: no leaks after throw. Strong: operation succeeds or state unchanged. Use copy-and-swap / commit-at-end for strong guarantee.
//
// **WORKED EXAMPLE:** `safe_append` keeps vector unchanged if copy throws (simulated).
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <stdexcept>
#include <string>
#include <vector>

struct Boom {
  std::string s;
  static bool throw_on_copy;
  Boom(std::string v = {}) : s(std::move(v)) {}
  Boom(const Boom& o) : s(o.s) {
    if (throw_on_copy) {
      throw std::runtime_error("copy boom");
    }
  }
  Boom& operator=(const Boom& o) {
    if (throw_on_copy) {
      throw std::runtime_error("assign boom");
    }
    s = o.s;
    return *this;
  }
};

bool Boom::throw_on_copy = false;

/// Strong guarantee: either appends or leaves `v` untouched.
void safe_append(std::vector<Boom>& v, const Boom& item) {
  auto tmp = v;       // may throw — v untouched
  tmp.push_back(item);  // may throw — v untouched
  v.swap(tmp);        // noexcept move of buffers
}

MC_TEST(append_ok) {
  Boom::throw_on_copy = false;
  std::vector<Boom> v{Boom{"a"}};
  safe_append(v, Boom{"b"});
  MC_REQUIRE_EQ(v.size(), 2u);
  MC_REQUIRE_EQ(v[1].s, std::string("b"));
}

MC_TEST(strong_on_throw) {
  Boom::throw_on_copy = false;
  std::vector<Boom> v{Boom{"keep"}};
  Boom::throw_on_copy = true;
  bool threw = false;
  try {
    safe_append(v, Boom{"nope"});
  } catch (const std::runtime_error&) {
    threw = true;
  }
  Boom::throw_on_copy = false;
  MC_REQUIRE(threw);
  MC_REQUIRE_EQ(v.size(), 1u);
  MC_REQUIRE_EQ(v[0].s, std::string("keep"));
}

MC_RUN_ALL()
