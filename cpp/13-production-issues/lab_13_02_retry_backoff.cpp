// Lab 13-02 — Retry + budget
//
// **WHY:** Flaky deps need bounded retries. Cap attempts and total budget — unbounded retry is a production incident.
//
// **WORKED EXAMPLE:** `retry` succeeds on 3rd try within budget; fails when budget exhausted.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <functional>

struct RetryBudget {
  int max_attempts;
  int attempts_used = 0;
  bool allow() {
    if (attempts_used >= max_attempts) {
      return false;
    }
    ++attempts_used;
    return true;
  }
};

template <typename F>
bool retry(RetryBudget& budget, F&& fn) {
  while (budget.allow()) {
    if (fn()) {
      return true;
    }
  }
  return false;
}

MC_TEST(succeeds_within_budget) {
  RetryBudget b{5};
  int n = 0;
  bool ok = retry(b, [&] {
    ++n;
    return n >= 3;
  });
  MC_REQUIRE(ok);
  MC_REQUIRE_EQ(n, 3);
  MC_REQUIRE_EQ(b.attempts_used, 3);
}

MC_TEST(fails_when_exhausted) {
  RetryBudget b{2};
  int n = 0;
  bool ok = retry(b, [&] {
    ++n;
    return false;
  });
  MC_REQUIRE(!ok);
  MC_REQUIRE_EQ(b.attempts_used, 2);
}

MC_RUN_ALL()
