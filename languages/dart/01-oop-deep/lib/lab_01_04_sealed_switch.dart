/// Lab 01-04 — Sealed classes + exhaustive switch
///
/// **WHY:** Sealed hierarchies + switch give ADT exhaustiveness in Dart. Adding
/// a new subtype breaks the build instead of silently falling through a
/// default arm — that is how you keep domain logic honest across releases.
///
/// **WORKED EXAMPLE:** `area(Circle(2))` ≈ `12.566`; `area(Rect(3, 4))` → `12`;
/// `describe(Circle(1))` starts with `'circle'`; `describe(Rect(1, 2))` starts
/// with `'rect'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

sealed class Shape {}

class Circle extends Shape {
  final double r;
  Circle(this.r);
}

class Rect extends Shape {
  final double w, h;
  Rect(this.w, this.h);
}

/// Exhaustive area — no default needed if sealed.
double area(Shape s) {
  // Same-library sealed switch is exhaustive without `default`.
  switch (s) {
    case Circle(:final r):
      return 3.141592653589793 * r * r;
    case Rect(:final w, :final h):
      return w * h;
  }
}

/// Exhaustive describe.
String describe(Shape s) {
  switch (s) {
    case Circle(:final r):
      return 'circle r=$r';
    case Rect(:final w, :final h):
      return 'rect ${w}x$h';
  }
}
