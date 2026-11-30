// Lab 06-02 — Result / expected error style
//
// **WHY:** Exceptions are for unexpected failures. Expected/Result types make recoverable errors visible in signatures — common at API boundaries.
//
// **WORKED EXAMPLE:** `parse_int` returns `Result<int>`; caller matches ok vs err.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>
#include <variant>

template <typename T, typename E>
class Result {
 public:
  static Result ok(T v) { return Result(std::move(v)); }
  static Result err(E e) { return Result(std::move(e), true); }

  bool is_ok() const { return data_.index() == 0; }
  const T& value() const { return std::get<0>(data_); }
  const E& error() const { return std::get<1>(data_); }

 private:
  explicit Result(T v) : data_(std::move(v)) {}
  Result(E e, bool) : data_(std::move(e)) {}
  std::variant<T, E> data_;
};

Result<int, std::string> parse_int(const std::string& s) {
  if (s.empty()) {
    return Result<int, std::string>::err("empty");
  }
  try {
    std::size_t idx = 0;
    int v = std::stoi(s, &idx);
    if (idx != s.size()) {
      return Result<int, std::string>::err("trailing");
    }
    return Result<int, std::string>::ok(v);
  } catch (...) {
    return Result<int, std::string>::err("bad");
  }
}

MC_TEST(parse_ok) {
  auto r = parse_int("42");
  MC_REQUIRE(r.is_ok());
  MC_REQUIRE_EQ(r.value(), 42);
}

MC_TEST(parse_empty) {
  auto r = parse_int("");
  MC_REQUIRE(!r.is_ok());
  MC_REQUIRE_EQ(r.error(), std::string("empty"));
}

MC_TEST(parse_trailing) {
  auto r = parse_int("7x");
  MC_REQUIRE(!r.is_ok());
  MC_REQUIRE_EQ(r.error(), std::string("trailing"));
}

MC_RUN_ALL()
