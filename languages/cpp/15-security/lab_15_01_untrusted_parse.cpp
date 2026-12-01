// Lab 15-01 — Parse untrusted input safely
//
// **WHY:** Never trust length prefixes from the wire. Cap sizes, reject oversized claims, and avoid unbounded allocation.
//
// **WORKED EXAMPLE:** `parse_frame` rejects length > cap; accepts small payloads.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <variant>

#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

struct Frame {
  std::string payload;
};

struct ParseErr {
  std::string why;
};

std::variant<Frame, ParseErr> parse_frame(std::string_view bytes, std::size_t max_payload) {
  // layout: 1 byte length + payload
  if (bytes.size() < 1) {
    return ParseErr{"short"};
  }
  const auto claimed = static_cast<std::size_t>(static_cast<unsigned char>(bytes[0]));
  if (claimed > max_payload) {
    return ParseErr{"too_large"};
  }
  if (bytes.size() < 1 + claimed) {
    return ParseErr{"truncated"};
  }
  return Frame{std::string(bytes.substr(1, claimed))};
}

MC_TEST(accepts_small) {
  std::string raw;
  raw.push_back(3);
  raw += "abc";
  auto r = parse_frame(raw, 16);
  MC_REQUIRE(std::holds_alternative<Frame>(r));
  MC_REQUIRE_EQ(std::get<Frame>(r).payload, std::string("abc"));
}

MC_TEST(rejects_over_cap) {
  std::string raw;
  raw.push_back(static_cast<char>(200));
  raw += std::string(200, 'x');
  auto r = parse_frame(raw, 32);
  MC_REQUIRE(std::holds_alternative<ParseErr>(r));
  MC_REQUIRE_EQ(std::get<ParseErr>(r).why, std::string("too_large"));
}

MC_TEST(rejects_truncated) {
  std::string raw;
  raw.push_back(5);
  raw += "ab";
  auto r = parse_frame(raw, 32);
  MC_REQUIRE(std::holds_alternative<ParseErr>(r));
}

MC_RUN_ALL()
