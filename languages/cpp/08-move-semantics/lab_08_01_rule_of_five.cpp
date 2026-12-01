// Lab 08-01 — Move ctor / assign / Rule of Five
//
// **WHY:** If you define any of destructor/copy/move, audit all five. Moved-from objects must be destructible and assignable.
//
// **WORKED EXAMPLE:** `Handle` owns int*; move steals pointer; copy deep-copies.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <utility>

class Handle {
 public:
  explicit Handle(int v) : p_(new int(v)) {}
  ~Handle() { delete p_; }

  Handle(const Handle& o) : p_(o.p_ ? new int(*o.p_) : nullptr) {}

  Handle& operator=(const Handle& o) {
    if (this == &o) {
      return *this;
    }
    Handle tmp(o);
    swap(tmp);
    return *this;
  }

  Handle(Handle&& o) noexcept : p_(o.p_) { o.p_ = nullptr; }

  Handle& operator=(Handle&& o) noexcept {
    if (this == &o) {
      return *this;
    }
    delete p_;
    p_ = o.p_;
    o.p_ = nullptr;
    return *this;
  }

  void swap(Handle& o) noexcept { std::swap(p_, o.p_); }

  int get() const { return p_ ? *p_ : -1; }
  bool empty() const { return p_ == nullptr; }

 private:
  int* p_;
};

MC_TEST(move_ctor_steals) {
  Handle a(5);
  Handle b = std::move(a);
  MC_REQUIRE_EQ(b.get(), 5);
  MC_REQUIRE(a.empty());
}

MC_TEST(move_assign) {
  Handle a(1);
  Handle b(2);
  a = std::move(b);
  MC_REQUIRE_EQ(a.get(), 2);
  MC_REQUIRE(b.empty());
}

MC_TEST(copy_independent) {
  Handle a(3);
  Handle b = a;
  MC_REQUIRE_EQ(a.get(), 3);
  MC_REQUIRE_EQ(b.get(), 3);
}

MC_RUN_ALL()
