// Lab 09-02 — OCP strategy + ISP
//
// **WHY:** OCP: add behavior via new types, not edits to a switch god. ISP: clients depend on narrow interfaces, not fat ones.
//
// **WORKED EXAMPLE:** `Discount` strategies; `Reader` vs `Writer` segregated.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <memory>
#include <string>
#include <vector>

struct Discount {
  virtual ~Discount() = default;
  virtual double apply(double price) const = 0;
};

struct PercentOff : Discount {
  double pct;
  explicit PercentOff(double p) : pct(p) {}
  double apply(double price) const override { return price * (1.0 - pct); }
};

struct FlatOff : Discount {
  double amount;
  explicit FlatOff(double a) : amount(a) {}
  double apply(double price) const override {
    return price > amount ? price - amount : 0.0;
  }
};

double checkout(double price, const std::vector<const Discount*>& rules) {
  double p = price;
  for (auto* r : rules) {
    p = r->apply(p);
  }
  return p;
}

struct Reader {
  virtual ~Reader() = default;
  virtual std::string read() const = 0;
};

struct Writer {
  virtual ~Writer() = default;
  virtual void write(const std::string&) = 0;
};

struct MemStore : Reader, Writer {
  mutable std::string data;
  std::string read() const override { return data; }
  void write(const std::string& s) override { data = s; }
};

MC_TEST(ocp_strategies) {
  PercentOff p(0.10);
  FlatOff f(5.0);
  std::vector<const Discount*> rules{&p, &f};
  // 100 * 0.9 = 90; 90 - 5 = 85
  MC_REQUIRE(checkout(100.0, rules) == 85.0);
}

MC_TEST(isp_segregation) {
  MemStore store;
  Writer& w = store;
  Reader& r = store;
  w.write("ok");
  MC_REQUIRE_EQ(r.read(), std::string("ok"));
}

MC_RUN_ALL()
