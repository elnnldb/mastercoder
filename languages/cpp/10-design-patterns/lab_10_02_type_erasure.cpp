// Lab 10-02 — Type erasure / any-callable
//
// **WHY:** Type erasure stores heterogeneous callables behind one type (`std::function` pattern). Useful for callbacks without templating the whole API.
//
// **WORKED EXAMPLE:** `Action` wraps lambdas; invoke stores side effects.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <functional>
#include <memory>
#include <string>
#include <utility>

class Action {
 public:
  Action() = default;

  template <typename F>
  Action(F f) : inv_(std::make_unique<Model<F>>(std::move(f))) {}

  void operator()() const {
    if (inv_) {
      inv_->call();
    }
  }
  explicit operator bool() const { return static_cast<bool>(inv_); }

 private:
  struct Concept {
    virtual ~Concept() = default;
    virtual void call() = 0;
  };
  template <typename F>
  struct Model : Concept {
    F f;
    explicit Model(F fn) : f(std::move(fn)) {}
    void call() override { f(); }
  };
  std::unique_ptr<Concept> inv_;
};

MC_TEST(erased_lambda) {
  int n = 0;
  Action a([&] { n += 2; });
  a();
  a();
  MC_REQUIRE_EQ(n, 4);
}

MC_TEST(empty_action) {
  Action a;
  MC_REQUIRE(!a);
  a();  // no-op
}

MC_RUN_ALL()
