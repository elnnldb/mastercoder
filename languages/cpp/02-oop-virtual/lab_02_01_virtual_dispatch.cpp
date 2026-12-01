// Lab 02-01 — Virtual dispatch vs slicing
//
// **WHY:** Virtual calls need a pointer/reference to the base. Passing by value *slices* the derived object — virtual dispatch is lost and state is truncated.
//
// **WORKED EXAMPLE:** `speak(Dog{})` by value → Animal; `speak_ref(dog)` → Dog override.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <memory>
#include <string>

struct Animal {
  virtual ~Animal() = default;
  virtual std::string speak() const { return "???"; }
};

struct Dog : Animal {
  std::string speak() const override { return "woof"; }
};

struct Cat : Animal {
  std::string speak() const override { return "meow"; }
};

std::string speak_by_value(Animal a) {
  // SLICING: `a` is a pure Animal copy — Dog bits gone.
  return a.speak();
}

std::string speak_ref(const Animal& a) { return a.speak(); }

std::string speak_ptr(const Animal* a) { return a ? a->speak() : ""; }

MC_TEST(slicing_loses_override) {
  Dog d;
  MC_REQUIRE_EQ(speak_by_value(d), std::string("???"));
}

MC_TEST(ref_keeps_override) {
  Dog d;
  Cat c;
  MC_REQUIRE_EQ(speak_ref(d), std::string("woof"));
  MC_REQUIRE_EQ(speak_ref(c), std::string("meow"));
}

MC_TEST(ptr_polymorphism) {
  std::unique_ptr<Animal> a = std::make_unique<Dog>();
  MC_REQUIRE_EQ(speak_ptr(a.get()), std::string("woof"));
}

MC_RUN_ALL()
