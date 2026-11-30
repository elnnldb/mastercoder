// Lab 07-01 — mutex + lock_guard
//
// **WHY:** `lock_guard` is RAII for mutexes — unlocks on scope exit, including exceptions. Never lock two mutexes in inconsistent order (deadlock).
//
// **WORKED EXAMPLE:** Concurrent increments under one mutex reach exact total.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <mutex>
#include <thread>
#include <vector>

class Counter {
 public:
  void add(int n) {
    std::lock_guard<std::mutex> lock(mu_);
    value_ += n;
  }
  int get() const {
    std::lock_guard<std::mutex> lock(mu_);
    return value_;
  }

 private:
  mutable std::mutex mu_;
  int value_ = 0;
};

MC_TEST(threaded_increments) {
  Counter c;
  constexpr int threads = 8;
  constexpr int per = 1000;
  std::vector<std::thread> ts;
  for (int i = 0; i < threads; ++i) {
    ts.emplace_back([&] {
      for (int j = 0; j < per; ++j) {
        c.add(1);
      }
    });
  }
  for (auto& t : ts) {
    t.join();
  }
  MC_REQUIRE_EQ(c.get(), threads * per);
}

MC_TEST(lock_guard_unlocks) {
  std::mutex m;
  {
    std::lock_guard<std::mutex> g(m);
  }
  MC_REQUIRE(m.try_lock());
  m.unlock();
}

MC_RUN_ALL()
