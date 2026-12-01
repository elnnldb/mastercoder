// Lab 05-02 — shared_ptr / weak_ptr cycles
//
// **WHY:** `shared_ptr` cycles leak. Break cycles with `weak_ptr` (non-owning observer). `lock()` upgrades to shared if still alive.
//
// **WORKED EXAMPLE:** Parent↔child: child holds `weak_ptr` to parent.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <memory>
#include <string>

struct Node : std::enable_shared_from_this<Node> {
  std::string name;
  std::shared_ptr<Node> child;
  std::weak_ptr<Node> parent;

  explicit Node(std::string n) : name(std::move(n)) {}
};

void link(const std::shared_ptr<Node>& parent, const std::shared_ptr<Node>& child) {
  parent->child = child;
  child->parent = parent;  // weak — no cycle
}

MC_TEST(no_cycle_destroys) {
  std::weak_ptr<Node> watch;
  {
    auto p = std::make_shared<Node>("p");
    auto c = std::make_shared<Node>("c");
    link(p, c);
    watch = c;
    MC_REQUIRE(c->parent.lock()->name == "p");
  }
  MC_REQUIRE(watch.expired());
}

MC_TEST(lock_while_alive) {
  auto p = std::make_shared<Node>("p");
  auto c = std::make_shared<Node>("c");
  link(p, c);
  auto upgraded = c->parent.lock();
  MC_REQUIRE(static_cast<bool>(upgraded));
  MC_REQUIRE_EQ(upgraded->name, std::string("p"));
}

MC_RUN_ALL()
