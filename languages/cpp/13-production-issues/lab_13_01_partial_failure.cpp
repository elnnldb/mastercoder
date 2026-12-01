// Lab 13-01 — Batch settle / partial failure
//
// **WHY:** Batch jobs must settle per item: one failure must not silently mark the whole batch OK — or wrongly abort without recording successes.
//
// **WORKED EXAMPLE:** `settle` returns ok/fail counts and per-item outcomes.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>
#include <variant>
#include <vector>

struct Ok {
  std::string id;
};
struct Err {
  std::string id;
  std::string reason;
};
using Outcome = std::variant<Ok, Err>;

struct SettleReport {
  int ok = 0;
  int fail = 0;
  std::vector<Outcome> items;
};

using ItemFn = Outcome (*)(const std::string&);

SettleReport settle(const std::vector<std::string>& ids, ItemFn fn) {
  SettleReport r;
  for (const auto& id : ids) {
    Outcome o = fn(id);
    if (std::holds_alternative<Ok>(o)) {
      ++r.ok;
    } else {
      ++r.fail;
    }
    r.items.push_back(std::move(o));
  }
  return r;
}

Outcome process(const std::string& id) {
  if (id.empty()) {
    return Err{"", "empty"};
  }
  if (id[0] == '!') {
    return Err{id, "rejected"};
  }
  return Ok{id};
}

MC_TEST(partial_counts) {
  auto r = settle({"a", "!b", "c"}, process);
  MC_REQUIRE_EQ(r.ok, 2);
  MC_REQUIRE_EQ(r.fail, 1);
  MC_REQUIRE_EQ(r.items.size(), 3u);
}

MC_TEST(all_ok) {
  auto r = settle({"x", "y"}, process);
  MC_REQUIRE_EQ(r.fail, 0);
}

MC_RUN_ALL()
