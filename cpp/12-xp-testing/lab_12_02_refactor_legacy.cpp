// Lab 12-02 — Refactor legacy under tests
//
// **WHY:** Characterization tests lock behavior before you touch structure. Refactor for clarity only while green.
//
// **WORKED EXAMPLE:** Legacy `total_price` → extracted tax helper; same results.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <cmath>

// --- "legacy" style (still correct) kept as reference contract ---
double legacy_total(double price, double tax_rate, int qty) {
  return (price * qty) * (1.0 + tax_rate);
}

// --- refactored ---
double tax_amount(double subtotal, double tax_rate) { return subtotal * tax_rate; }

double total_price(double price, double tax_rate, int qty) {
  const double sub = price * qty;
  return sub + tax_amount(sub, tax_rate);
}

MC_TEST(characterization) {
  MC_REQUIRE(std::abs(legacy_total(10, 0.1, 2) - 22.0) < 1e-9);
}

MC_TEST(refactor_matches) {
  MC_REQUIRE(std::abs(total_price(10, 0.1, 2) - legacy_total(10, 0.1, 2)) < 1e-9);
  MC_REQUIRE(std::abs(total_price(5, 0.0, 3) - 15.0) < 1e-9);
}

MC_RUN_ALL()
