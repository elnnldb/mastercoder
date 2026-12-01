// Lab 03-01 — Function & class templates
//
// **WHY:** Templates are compiled per instantiation (monomorphization). Class templates hold typed state; function templates deduce arguments.
//
// **WORKED EXAMPLE:** `Stack<int>` pushes 1,2; `max_of` works for int and double.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <string>

#include <stdexcept>
#include <vector>

template <typename T>
class Stack {
 public:
  void push(const T& v) { data_.push_back(v); }
  T pop() {
    if (data_.empty()) {
      throw std::runtime_error("empty");
    }
    T v = data_.back();
    data_.pop_back();
    return v;
  }
  bool empty() const { return data_.empty(); }
  std::size_t size() const { return data_.size(); }

 private:
  std::vector<T> data_;
};

template <typename T>
T max_of(T a, T b) {
  return a < b ? b : a;
}

MC_TEST(stack_int) {
  Stack<int> s;
  s.push(1);
  s.push(2);
  MC_REQUIRE_EQ(s.size(), 2u);
  MC_REQUIRE_EQ(s.pop(), 2);
  MC_REQUIRE_EQ(s.pop(), 1);
  MC_REQUIRE(s.empty());
}

MC_TEST(max_deduction) {
  MC_REQUIRE_EQ(max_of(3, 7), 7);
  MC_REQUIRE(max_of(2.5, 1.0) == 2.5);
}

MC_TEST(stack_string) {
  Stack<std::string> s;
  s.push("a");
  s.push("b");
  MC_REQUIRE_EQ(s.pop(), std::string("b"));
}

MC_RUN_ALL()
