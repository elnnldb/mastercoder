// Lab 17-01 — jthread + stop_token
//
// **WHY:** Detached / leaked threads are production debt. `jthread` joins on
// destruction and shares a `stop_source` so workers can exit cooperatively.
//
// **WORKED EXAMPLE:** Worker increments until stop; destructor requests stop + joins.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <atomic>
#include <chrono>
#include <stop_token>
#include <thread>

MC_TEST(jthread_cooperative_stop) {
  std::atomic<int> ticks{0};
  {
    std::jthread worker([&](std::stop_token st) {
      while (!st.stop_requested()) {
        ticks.fetch_add(1, std::memory_order_relaxed);
        std::this_thread::sleep_for(std::chrono::milliseconds(1));
      }
    });
    std::this_thread::sleep_for(std::chrono::milliseconds(15));
    MC_REQUIRE(ticks.load() > 0);
    worker.request_stop();
  }  // join happens here
  const int after = ticks.load();
  std::this_thread::sleep_for(std::chrono::milliseconds(10));
  MC_REQUIRE_EQ(ticks.load(), after);  // no more ticks after join
}

MC_TEST(stop_token_shared) {
  std::stop_source source;
  std::stop_token token = source.get_token();
  MC_REQUIRE(!token.stop_requested());
  source.request_stop();
  MC_REQUIRE(token.stop_requested());
}

MC_RUN_ALL()
