// Lab 18-02 — Token bucket rate limit
//
// **WHY:** Hard QPS caps and burst control protect you and your dependencies.
// Refill tokens proportional to elapsed time, capped at burst capacity.
//
// **WORKED EXAMPLE:** capacity=2, rate=1/s — two instant allows, third denies;
// after 1s one token refills.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <algorithm>

struct TokenBucket {
  double capacity;
  double refill_per_sec;
  double tokens;
  double last_ts;

  TokenBucket(double cap, double rate)
      : capacity(cap), refill_per_sec(rate), tokens(cap), last_ts(0.0) {}

  void refill(double t) {
    if (t > last_ts) {
      tokens = std::min(capacity, tokens + (t - last_ts) * refill_per_sec);
      last_ts = t;
    }
  }

  bool allow(double t, double cost = 1.0) {
    refill(t);
    if (tokens >= cost) {
      tokens -= cost;
      return true;
    }
    return false;
  }
};

MC_TEST(burst_then_deny) {
  TokenBucket b{2.0, 1.0};
  MC_REQUIRE(b.allow(0.0));
  MC_REQUIRE(b.allow(0.0));
  MC_REQUIRE(!b.allow(0.0));
}

MC_TEST(refill_over_time) {
  TokenBucket b{2.0, 1.0};
  MC_REQUIRE(b.allow(0.0));
  MC_REQUIRE(b.allow(0.0));
  MC_REQUIRE(!b.allow(0.0));
  MC_REQUIRE(b.allow(1.0));   // +1 token
  MC_REQUIRE(!b.allow(1.0));
  MC_REQUIRE(b.allow(3.0));   // +2 capped at 2, take 1
}

MC_TEST(custom_cost) {
  TokenBucket b{5.0, 0.0};  // no refill
  MC_REQUIRE(b.allow(0.0, 3.0));
  MC_REQUIRE(!b.allow(0.0, 3.0));
  MC_REQUIRE(b.allow(0.0, 2.0));
}

MC_RUN_ALL()
