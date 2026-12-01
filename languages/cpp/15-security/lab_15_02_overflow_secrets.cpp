// Lab 15-02 — Overflow checks + secret scrub
//
// **WHY:** Checked arithmetic beats silent wrap. Secrets must not linger in logs or reusable buffers — scrub when done.
//
// **WORKED EXAMPLE:** `checked_add` fails on overflow; `Secret` zeroes memory on destroy.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <cstdint>
#include <limits>
#include <optional>
#include <string>
#include <vector>

std::optional<std::uint32_t> checked_add(std::uint32_t a, std::uint32_t b) {
  if (a > std::numeric_limits<std::uint32_t>::max() - b) {
    return std::nullopt;
  }
  return a + b;
}

class Secret {
 public:
  explicit Secret(std::string v) : data_(std::move(v)) {}
  ~Secret() { scrub(); }

  Secret(const Secret&) = delete;
  Secret& operator=(const Secret&) = delete;

  Secret(Secret&& o) noexcept : data_(std::move(o.data_)) { o.data_.clear(); }
  Secret& operator=(Secret&& o) noexcept {
    if (this != &o) {
      scrub();
      data_ = std::move(o.data_);
      o.data_.clear();
    }
    return *this;
  }

  const std::string& view() const { return data_; }

  void scrub() {
    for (char& c : data_) {
      c = '\0';
    }
    data_.clear();
  }

 private:
  std::string data_;
};

MC_TEST(add_ok) {
  auto v = checked_add(2, 3);
  MC_REQUIRE(v.has_value());
  MC_REQUIRE_EQ(*v, 5u);
}

MC_TEST(add_overflow) {
  auto v = checked_add(std::numeric_limits<std::uint32_t>::max(), 1);
  MC_REQUIRE(!v.has_value());
}

MC_TEST(secret_scrub) {
  Secret s("password");
  MC_REQUIRE_EQ(s.view(), std::string("password"));
  s.scrub();
  MC_REQUIRE(s.view().empty());
}

MC_RUN_ALL()
