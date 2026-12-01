// Lab 18-01 — Circuit breaker
//
// **WHY:** When a dependency is down, hammering it with retries prolongs the
// outage. Trip open after N failures; probe again after a cooldown.
//
// **WORKED EXAMPLE:** failure_threshold=2 opens; after cooldown, half-open allows
// one probe that closes on success.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>

enum class BreakerState { Closed, Open, HalfOpen };

struct CircuitBreaker {
  int failure_threshold;
  int cooldown_ticks;  // abstract time units
  BreakerState state = BreakerState::Closed;
  int failures = 0;
  int opened_at = -1;
  int now = 0;

  void tick(int n = 1) { now += n; }

  bool allow() {
    if (state == BreakerState::Open) {
      if (now - opened_at >= cooldown_ticks) {
        state = BreakerState::HalfOpen;
        return true;  // single probe
      }
      return false;
    }
    return true;  // Closed or HalfOpen
  }

  void on_success() {
    failures = 0;
    state = BreakerState::Closed;
  }

  void on_failure() {
    ++failures;
    if (state == BreakerState::HalfOpen || failures >= failure_threshold) {
      state = BreakerState::Open;
      opened_at = now;
      failures = 0;
    }
  }
};

static const char* name(BreakerState s) {
  switch (s) {
    case BreakerState::Closed:
      return "Closed";
    case BreakerState::Open:
      return "Open";
    case BreakerState::HalfOpen:
      return "HalfOpen";
  }
  return "?";
}

MC_TEST(trips_open_after_threshold) {
  CircuitBreaker b{2, 5};
  MC_REQUIRE(b.allow());
  b.on_failure();
  MC_REQUIRE(b.state == BreakerState::Closed);
  MC_REQUIRE(b.allow());
  b.on_failure();
  MC_REQUIRE(b.state == BreakerState::Open);
  MC_REQUIRE(!b.allow());
  MC_REQUIRE_EQ(std::string(name(b.state)), std::string("Open"));
}

MC_TEST(half_open_then_close) {
  CircuitBreaker b{2, 3};
  b.on_failure();
  b.on_failure();
  MC_REQUIRE(b.state == BreakerState::Open);
  b.tick(3);
  MC_REQUIRE(b.allow());
  MC_REQUIRE(b.state == BreakerState::HalfOpen);
  b.on_success();
  MC_REQUIRE(b.state == BreakerState::Closed);
  MC_REQUIRE(b.allow());
}

MC_TEST(half_open_failure_reopens) {
  CircuitBreaker b{1, 2};
  b.on_failure();
  MC_REQUIRE(b.state == BreakerState::Open);
  b.tick(2);
  MC_REQUIRE(b.allow());
  b.on_failure();
  MC_REQUIRE(b.state == BreakerState::Open);
  MC_REQUIRE(!b.allow());
}

MC_RUN_ALL()
