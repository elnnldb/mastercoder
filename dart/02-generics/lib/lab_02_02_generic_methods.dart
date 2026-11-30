/// Lab 02-02 — Generic methods
///
/// **WHY:** Putting the type parameter on the method (not the class) keeps
/// helpers reusable across unrelated call sites and lets inference pick `T`
/// from arguments. Zip/firstOrNull show up in every ETL and UI-binding layer.
///
/// **WORKED EXAMPLE:** `firstOrNull<int>([])` → `null`; `firstOrNull([9])` → `9`;
/// `zip([1, 2], ['a', 'b', 'c'])` → `[(1, 'a'), (2, 'b')]`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// First element or null.
T? firstOrNull<T>(List<T> xs) {
  if (xs.isEmpty) return null;
  return xs.first;
}

/// Zip two lists into records; length = min.
List<(A, B)> zip<A, B>(List<A> a, List<B> b) {
  final n = a.length < b.length ? a.length : b.length;
  final out = <(A, B)>[];
  for (var i = 0; i < n; i++) {
    out.add((a[i], b[i]));
  }
  return out;
}

/// Identity that preserves type (useful for inference drills).
T id<T>(T x) => x;
