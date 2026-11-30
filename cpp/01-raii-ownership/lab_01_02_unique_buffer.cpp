// Lab 01-02 — Owning buffer with destructor
//
// **WHY:** Raw `new[]` without a matching `delete[]` leaks. An owning type deletes in the destructor and disables copy (unique ownership) until move is taught in 08.
//
// **WORKED EXAMPLE:** `Buffer` owns `int*`; moving later; for now copy is deleted so double-free is impossible.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <algorithm>
#include <cstddef>
#include <utility>

class Buffer {
 public:
  explicit Buffer(std::size_t n) : data_(new int[n]()), size_(n) {}

  ~Buffer() { delete[] data_; }

  Buffer(const Buffer&) = delete;
  Buffer& operator=(const Buffer&) = delete;

  // Minimal move so we can return Buffer from factories.
  Buffer(Buffer&& o) noexcept : data_(o.data_), size_(o.size_) {
    o.data_ = nullptr;
    o.size_ = 0;
  }

  Buffer& operator=(Buffer&& o) noexcept {
    if (this == &o) {
      return *this;
    }
    delete[] data_;
    data_ = o.data_;
    size_ = o.size_;
    o.data_ = nullptr;
    o.size_ = 0;
    return *this;
  }

  std::size_t size() const { return size_; }
  int& operator[](std::size_t i) { return data_[i]; }
  const int& operator[](std::size_t i) const { return data_[i]; }

  void fill(int v) { std::fill_n(data_, size_, v); }

 private:
  int* data_;
  std::size_t size_;
};

Buffer make_filled(std::size_t n, int v) {
  Buffer b(n);
  b.fill(v);
  return b;
}

MC_TEST(owns_and_sizes) {
  Buffer b(4);
  MC_REQUIRE_EQ(b.size(), 4u);
  b[0] = 7;
  MC_REQUIRE_EQ(b[0], 7);
}

MC_TEST(factory_move) {
  Buffer b = make_filled(3, 9);
  MC_REQUIRE_EQ(b.size(), 3u);
  MC_REQUIRE_EQ(b[1], 9);
}

MC_TEST(move_assign_releases_old) {
  Buffer a(2);
  a.fill(1);
  Buffer b(5);
  b.fill(2);
  a = std::move(b);
  MC_REQUIRE_EQ(a.size(), 5u);
  MC_REQUIRE_EQ(a[0], 2);
  MC_REQUIRE_EQ(b.size(), 0u);
}

MC_RUN_ALL()
