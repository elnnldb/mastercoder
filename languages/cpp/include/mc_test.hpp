#pragma once
// MasterCoder minimal test harness — no external deps.
// Each lab is a standalone executable with MC_TEST cases and main via MC_RUN_ALL.

#include <cstdlib>
#include <functional>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace mc {

struct Failure : std::runtime_error {
  using std::runtime_error::runtime_error;
};

inline std::vector<std::pair<std::string, std::function<void()>>>& registry() {
  static std::vector<std::pair<std::string, std::function<void()>>> r;
  return r;
}

inline void register_test(std::string name, std::function<void()> fn) {
  registry().emplace_back(std::move(name), std::move(fn));
}

inline int run_all() {
  int failed = 0;
  for (auto& [name, fn] : registry()) {
    try {
      fn();
      std::cout << "  PASS  " << name << '\n';
    } catch (const std::exception& e) {
      std::cout << "  FAIL  " << name << " — " << e.what() << '\n';
      ++failed;
    }
  }
  std::cout << (failed ? "FAILED: " : "OK: ") << (registry().size() - static_cast<size_t>(failed))
            << '/' << registry().size() << " tests\n";
  return failed == 0 ? 0 : 1;
}

}  // namespace mc

#define MC_CONCAT_INNER(a, b) a##b
#define MC_CONCAT(a, b) MC_CONCAT_INNER(a, b)

#define MC_TEST(name)                                                         \
  static void MC_CONCAT(mc_test_fn_, name)();                                 \
  static const bool MC_CONCAT(mc_test_reg_, name) = [] {                      \
    mc::register_test(#name, MC_CONCAT(mc_test_fn_, name));                   \
    return true;                                                              \
  }();                                                                        \
  static void MC_CONCAT(mc_test_fn_, name)()

#define MC_REQUIRE(cond)                                                      \
  do {                                                                        \
    if (!(cond)) {                                                            \
      std::ostringstream oss;                                                 \
      oss << "requirement failed: " #cond << " @" << __FILE__ << ':'          \
          << __LINE__;                                                        \
      throw mc::Failure(oss.str());                                           \
    }                                                                         \
  } while (0)

#define MC_REQUIRE_EQ(a, b)                                                   \
  do {                                                                        \
    const auto& mc_va = (a);                                                  \
    const auto& mc_vb = (b);                                                  \
    if (!(mc_va == mc_vb)) {                                                  \
      std::ostringstream oss;                                                 \
      oss << "EQ failed: " #a " == " #b << "  left=" << mc_va                 \
          << " right=" << mc_vb << " @" << __FILE__ << ':' << __LINE__;       \
      throw mc::Failure(oss.str());                                           \
    }                                                                         \
  } while (0)

#define MC_RUN_ALL()                                                          \
  int main() {                                                                \
    std::cout << "[lab] " << __FILE__ << '\n';                                \
    return mc::run_all();                                                     \
  }
