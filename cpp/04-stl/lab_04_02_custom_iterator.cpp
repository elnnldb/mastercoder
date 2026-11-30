// Lab 04-02 — Minimal input iterator
//
// **WHY:** Iterators make ranges algorithm-ready. A minimal input iterator needs `*`, `++`, and `==` — enough for a summing loop.
//
// **WORKED EXAMPLE:** `Iota` yields 0..n-1; `sum_iota(4) == 6`.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <iterator>

struct IotaIter {
  using iterator_category = std::input_iterator_tag;
  using value_type = int;
  using difference_type = std::ptrdiff_t;
  using pointer = const int*;
  using reference = const int&;

  int value{};

  reference operator*() const { return value; }
  IotaIter& operator++() {
    ++value;
    return *this;
  }
  IotaIter operator++(int) {
    IotaIter tmp = *this;
    ++(*this);
    return tmp;
  }
  bool operator==(const IotaIter& o) const { return value == o.value; }
  bool operator!=(const IotaIter& o) const { return !(*this == o); }
};

struct Iota {
  int n{};
  IotaIter begin() const { return IotaIter{0}; }
  IotaIter end() const { return IotaIter{n}; }
};

int sum_iota(int n) {
  int s = 0;
  for (int x : Iota{n}) {
    s += x;
  }
  return s;
}

MC_TEST(sum_zero_to_three) {
  // 0+1+2+3 = 6
  MC_REQUIRE_EQ(sum_iota(4), 6);
}

MC_TEST(empty_range) {
  MC_REQUIRE_EQ(sum_iota(0), 0);
}

MC_RUN_ALL()
