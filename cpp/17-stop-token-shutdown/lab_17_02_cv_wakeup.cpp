// Lab 17-02 — CV wakeup on shutdown
//
// **WHY:** A worker blocked on `condition_variable::wait` will ignore
// `request_stop` unless something notifies. Wire a `stop_callback` (or include
// the stop flag in the predicate + notify) so shutdown is bounded.
//
// **WORKED EXAMPLE:** Worker waits for work; stop_callback notifies; wait returns.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <chrono>
#include <condition_variable>
#include <mutex>
#include <stop_token>
#include <thread>

MC_TEST(cv_wakes_on_stop) {
  std::mutex mu;
  std::condition_variable cv;
  bool ready = false;
  bool finished = false;

  std::jthread worker([&](std::stop_token st) {
    std::stop_callback wake{st, [&] { cv.notify_all(); }};
    std::unique_lock<std::mutex> lock(mu);
    cv.wait(lock, [&] { return ready || st.stop_requested(); });
    finished = true;
  });

  std::this_thread::sleep_for(std::chrono::milliseconds(10));
  MC_REQUIRE(!finished);
  worker.request_stop();
  // jthread destructor joins — must not hang
  worker = std::jthread{};
  MC_REQUIRE(finished);
}

MC_TEST(cv_normal_handoff_still_works) {
  std::mutex mu;
  std::condition_variable cv;
  bool ready = false;
  int payload = 0;

  std::jthread worker([&](std::stop_token st) {
    std::stop_callback wake{st, [&] { cv.notify_all(); }};
    std::unique_lock<std::mutex> lock(mu);
    cv.wait(lock, [&] { return ready || st.stop_requested(); });
    if (ready) {
      payload = 42;
    }
  });

  {
    std::lock_guard<std::mutex> lock(mu);
    ready = true;
  }
  cv.notify_one();
  worker = std::jthread{};
  MC_REQUIRE_EQ(payload, 42);
}

MC_RUN_ALL()
