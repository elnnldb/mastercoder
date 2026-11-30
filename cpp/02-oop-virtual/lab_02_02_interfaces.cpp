// Lab 02-02 — Pure interface + override
//
// **WHY:** A pure abstract base (`= 0`) is a port. Implementations plug in without the consumer knowing concrete types — DIP in OOP form.
//
// **WORKED EXAMPLE:** `Notifier` interface; `MemoryNotifier` records messages for tests.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <memory>
#include <string>
#include <vector>

struct Notifier {
  virtual ~Notifier() = default;
  virtual void notify(const std::string& msg) = 0;
};

class MemoryNotifier : public Notifier {
 public:
  void notify(const std::string& msg) override { messages_.push_back(msg); }
  const std::vector<std::string>& messages() const { return messages_; }

 private:
  std::vector<std::string> messages_;
};

class OrderService {
 public:
  explicit OrderService(Notifier& n) : notifier_(n) {}

  void place(const std::string& id) {
    // Domain logic depends on the abstraction, not MemoryNotifier.
    notifier_.notify("placed:" + id);
  }

 private:
  Notifier& notifier_;
};

MC_TEST(interface_injection) {
  MemoryNotifier mem;
  OrderService svc(mem);
  svc.place("A1");
  svc.place("B2");
  MC_REQUIRE_EQ(mem.messages().size(), 2u);
  MC_REQUIRE_EQ(mem.messages()[0], std::string("placed:A1"));
  MC_REQUIRE_EQ(mem.messages()[1], std::string("placed:B2"));
}

MC_TEST(cannot_slice_abstract) {
  // Compiling `Notifier n;` must fail — we only hold references/pointers.
  MemoryNotifier mem;
  Notifier& port = mem;
  port.notify("x");
  MC_REQUIRE_EQ(mem.messages().back(), std::string("x"));
}

MC_RUN_ALL()
