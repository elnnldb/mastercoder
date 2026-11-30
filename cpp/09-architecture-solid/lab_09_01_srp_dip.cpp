// Lab 09-01 — SRP + DIP with abstract ports
//
// **WHY:** One reason to change per type. High-level policy depends on abstractions (ports), not concrete I/O — inject fakes in tests.
//
// **WORKED EXAMPLE:** `Pricing` uses `RateProvider` port; fake returns fixed rate.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <memory>
#include <string>

struct RateProvider {
  virtual ~RateProvider() = default;
  virtual double rate_for(const std::string& sku) const = 0;
};

struct FixedRates : RateProvider {
  double rate_for(const std::string&) const override { return 1.25; }
};

class Pricing {
 public:
  explicit Pricing(const RateProvider& rates) : rates_(rates) {}
  double total(const std::string& sku, int qty) const {
    return rates_.rate_for(sku) * qty;
  }

 private:
  const RateProvider& rates_;
};

MC_TEST(dip_with_fake) {
  FixedRates rates;
  Pricing pricing(rates);
  MC_REQUIRE(pricing.total("x", 4) == 5.0);
}

MC_RUN_ALL()
