// Lab 00-01 — Copy vs assignment vs identity
//
// **WHY:** C++ value semantics: copy constructs a new object; assignment mutates an existing one. Identity (`this`) differs from equality of values.
//
// **WORKED EXAMPLE:** `Point a{1,2}; Point b = a;` copies; `a = b` assigns. Counters prove ctor vs assign paths.
//
// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#include "mc_test.hpp"

#include <utility>

struct Point {
  int x{};
  int y{};
  static int copies;
  static int assigns;

  Point() = default;
  Point(int x_, int y_) : x(x_), y(y_) {}

  Point(const Point& o) : x(o.x), y(o.y) { ++copies; }

  Point& operator=(const Point& o) {
    // Self-assignment must be safe (a = a).
    if (this == &o) {
      return *this;
    }
    x = o.x;
    y = o.y;
    ++assigns;
    return *this;
  }

  bool operator==(const Point& o) const { return x == o.x && y == o.y; }
};

int Point::copies = 0;
int Point::assigns = 0;

/// Translate by value — returns a new Point (copy or NRVO).
Point translate(Point p, int dx, int dy) {
  p.x += dx;
  p.y += dy;
  return p;
}

MC_TEST(copy_construct_increments) {
  Point::copies = 0;
  Point::assigns = 0;
  Point a{1, 2};
  Point b = a;  // copy ctor
  MC_REQUIRE_EQ(b.x, 1);
  MC_REQUIRE_EQ(Point::copies, 1);
  MC_REQUIRE_EQ(Point::assigns, 0);
}

MC_TEST(assignment_increments) {
  Point::copies = 0;
  Point::assigns = 0;
  Point a{1, 2};
  Point b{9, 9};
  b = a;
  MC_REQUIRE(b == a);
  MC_REQUIRE_EQ(Point::assigns, 1);
}

MC_TEST(self_assignment_safe) {
  Point::assigns = 0;
  Point a{3, 4};
  Point& ref = a;
  a = ref;  // intentional self-assign via alias (avoids -Wself-assign)
  MC_REQUIRE_EQ(a.x, 3);
  MC_REQUIRE_EQ(a.y, 4);
}

MC_TEST(translate_by_value) {
  Point a{0, 0};
  Point b = translate(a, 5, -1);
  MC_REQUIRE_EQ(a.x, 0);  // original unchanged
  MC_REQUIRE_EQ(b.x, 5);
  MC_REQUIRE_EQ(b.y, -1);
}

MC_RUN_ALL()
