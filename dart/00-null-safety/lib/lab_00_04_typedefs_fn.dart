/// Lab 00-04 — Typedefs & function types
///
/// **WHY:** Named function types make higher-order APIs readable in public
/// packages. Without typedefs, `B Function(A)` noise hides intent and makes
/// refactors (rename a callback shape) painful across call sites.
///
/// **WORKED EXAMPLE:** `mapList([1, 2], (x) => x * 2)` → `[2, 4]`;
/// `filterList([1, 2, 3, 4], (x) => x.isEven)` → `[2, 4]`;
/// `composeFn((n) => 'n=$n', (x) => x + 1)(1)` → `'n=2'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

typedef Mapper<A, B> = B Function(A);
typedef Predicate<T> = bool Function(T);

/// Apply [map] to each element.
List<B> mapList<A, B>(List<A> xs, Mapper<A, B> map) {
  final out = <B>[];
  for (final x in xs) {
    out.add(map(x));
  }
  return out;
}

/// Keep elements where [test] is true.
List<T> filterList<T>(List<T> xs, Predicate<T> test) {
  final out = <T>[];
  for (final x in xs) {
    if (test(x)) out.add(x);
  }
  return out;
}

/// Compose two function types: `g(f(x))`.
Mapper<A, C> composeFn<A, B, C>(Mapper<B, C> g, Mapper<A, B> f) {
  // Return a closure — composition is a value of function type.
  return (A x) => g(f(x));
}
