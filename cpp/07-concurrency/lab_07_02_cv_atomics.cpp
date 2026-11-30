// Lab 07-02 — condition_variable + atomics
//
// **WHY:** CV waits for a predicate under a mutex. Atomics give lock-free flags with explicit memory ordering — start with `seq_cst`, tighten later.
//
// **WORKED EXAMPLE:** Producer signals consumer; atomic done flag.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <chrono>

#include <atomic>
#include <condition_variable>
#include <mutex>
#include <thread>

MC_TEST(cv_handoff) {
  std::mutex mu;
  std::condition_variable cv;
  bool ready = false;
  int payload = 0;

  std::thread producer([&] {
    std::this_thread::sleep_for(std::chrono::milliseconds(5));
    {
      std::lock_guard<std::mutex> lock(mu);
      payload = 99;
      ready = true;
    }
    cv.notify_one();
  });

  std::unique_lock<std::mutex> lock(mu);
  cv.wait(lock, [&] { return ready; });
  MC_REQUIRE_EQ(payload, 99);
  lock.unlock();
  producer.join();
}

MC_TEST(atomic_flag) {
  std::atomic<bool> done{false};
  std::thread t([&] {
    done.store(true, std::memory_order_release);
  });
  t.join();
  MC_REQUIRE(done.load(std::memory_order_acquire));
}

MC_RUN_ALL()
