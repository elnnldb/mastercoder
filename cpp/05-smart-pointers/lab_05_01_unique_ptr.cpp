// Lab 05-01 — unique_ptr + custom deleter
//
// **WHY:** `unique_ptr` is exclusive ownership. Custom deleters handle non-`delete` resources (fclose, free, pool return) without changing call sites.
//
// **WORKED EXAMPLE:** Count deletes via custom deleter; factory returns `unique_ptr`.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <memory>

struct Stats {
  int deletes = 0;
};

struct CountDel {
  Stats* stats{};
  void operator()(int* p) const {
    delete p;
    if (stats) {
      ++stats->deletes;
    }
  }
};

using CountedPtr = std::unique_ptr<int, CountDel>;

CountedPtr make_counted(int v, Stats& s) {
  return CountedPtr(new int(v), CountDel{&s});
}

MC_TEST(unique_releases_once) {
  Stats s;
  {
    auto p = make_counted(42, s);
    MC_REQUIRE_EQ(*p, 42);
    MC_REQUIRE_EQ(s.deletes, 0);
  }
  MC_REQUIRE_EQ(s.deletes, 1);
}

MC_TEST(move_transfers) {
  Stats s;
  auto a = make_counted(7, s);
  auto b = std::move(a);
  MC_REQUIRE(a == nullptr);
  MC_REQUIRE_EQ(*b, 7);
  b.reset();
  MC_REQUIRE_EQ(s.deletes, 1);
}

MC_RUN_ALL()
