/// Lab 02-01 — Bounds & type params
///
/// **WHY:** Bounds document the capabilities a generic body needs. Without
/// `T extends Comparable`, `compareTo` is unavailable and callers invent
/// unsafe casts. `Box.map` is the Functor pattern production code reuses for
/// Result/Option-style containers.
///
/// **WORKED EXAMPLE:** `maxOf(1, 3)` → `3`; `maxOf('a', 'b')` → `'b'`;
/// `Box(2).map((x) => x * 3).value` → `6`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// Return the larger of [a] and [b] where T is Comparable.
/// Bound is `Comparable<Object?>` so `int` (Comparable<num>) and `String` both work.
T maxOf<T extends Comparable<Object?>>(T a, T b) {
  return a.compareTo(b) >= 0 ? a : b;
}

class Box<T> {
  final T value;
  Box(this.value);

  Box<R> map<R>(R Function(T) f) {
    return Box(f(value));
  }
}
