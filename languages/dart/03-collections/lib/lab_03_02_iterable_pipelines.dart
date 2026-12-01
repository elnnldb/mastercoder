/// Lab 03-02 — Iterable pipelines
///
/// **WHY:** Lazy pipelines (`where`/`map`/`expand`/`fold`) avoid intermediate
/// lists until you materialize. Grouping and flattening are the backbone of
/// report generation and message fan-in without nested loops.
///
/// **WORKED EXAMPLE:** `sumEvenSquares([1,2,3,4])` → `20` (4+16);
/// `flattenOnce([[1],[2,3]])` → `[1,2,3]`;
/// `groupBy(['aa','b','cc'], (s) => s.length)` → `{2:['aa','cc'], 1:['b']}`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// Sum of squares of even numbers.
int sumEvenSquares(Iterable<int> xs) {
  return xs.where((n) => n.isEven).map((n) => n * n).fold(0, (a, b) => a + b);
}

/// Flatten one level.
List<T> flattenOnce<T>(Iterable<Iterable<T>> nested) {
  return nested.expand((inner) => inner).toList();
}

/// Group by key function.
Map<K, List<V>> groupBy<K, V>(Iterable<V> xs, K Function(V) keyOf) {
  final out = <K, List<V>>{};
  for (final v in xs) {
    out.putIfAbsent(keyOf(v), () => <V>[]).add(v);
  }
  return out;
}
