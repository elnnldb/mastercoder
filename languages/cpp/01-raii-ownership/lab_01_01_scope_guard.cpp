// Lab 01-01 — ScopeGuard RAII
//
// **WHY:** RAII ties resource lifetime to scope. A ScopeGuard runs cleanup in the destructor — even on exception unwind — unless dismissed.
//
// **WORKED EXAMPLE:** `guard` increments a counter on leave; `dismiss()` skips cleanup.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <functional>
#include <utility>

class ScopeGuard {
 public:
  explicit ScopeGuard(std::function<void()> f) : fn_(std::move(f)), active_(true) {}

  ~ScopeGuard() {
    if (active_ && fn_) {
      fn_();
    }
  }

  ScopeGuard(const ScopeGuard&) = delete;
  ScopeGuard& operator=(const ScopeGuard&) = delete;

  ScopeGuard(ScopeGuard&& o) noexcept : fn_(std::move(o.fn_)), active_(o.active_) {
    o.active_ = false;
  }

  void dismiss() noexcept { active_ = false; }

 private:
  std::function<void()> fn_;
  bool active_;
};

MC_TEST(runs_on_scope_exit) {
  int n = 0;
  {
    ScopeGuard g([&] { ++n; });
    MC_REQUIRE_EQ(n, 0);
  }
  MC_REQUIRE_EQ(n, 1);
}

MC_TEST(dismiss_skips) {
  int n = 0;
  {
    ScopeGuard g([&] { ++n; });
    g.dismiss();
  }
  MC_REQUIRE_EQ(n, 0);
}

MC_TEST(move_transfers_duty) {
  int n = 0;
  {
    ScopeGuard g1([&] { ++n; });
    ScopeGuard g2 = std::move(g1);
    (void)g2;
  }
  MC_REQUIRE_EQ(n, 1);
}

MC_RUN_ALL()
