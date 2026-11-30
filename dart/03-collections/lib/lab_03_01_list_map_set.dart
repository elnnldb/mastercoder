/// Lab 03-01 — List/Map/Set mastery
///
/// **WHY:** Word counts, set intersections, and stable de-dupe show up in
/// analytics, ACL merges, and UI list reconciliation. Choosing Map vs Set vs
/// List for the algorithm is a production performance decision, not style.
///
/// **WORKED EXAMPLE:** `wordCount(['a','b','a'])` → `{a:2, b:1}`;
/// `sortedIntersection({1,3,5},{3,5,7})` → `[3,5]`;
/// `uniquePreserveOrder([1,2,1,3,2])` → `[1,2,3]`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// Frequency map of words.
Map<String, int> wordCount(List<String> words) {
  final counts = <String, int>{};
  for (final w in words) {
    counts[w] = (counts[w] ?? 0) + 1;
  }
  return counts;
}

/// Intersection of two sets as a sorted list.
List<int> sortedIntersection(Set<int> a, Set<int> b) {
  final common = a.intersection(b).toList()..sort();
  return common;
}

/// Stable unique preserving first occurrence order.
List<T> uniquePreserveOrder<T>(List<T> xs) {
  final seen = <T>{};
  final out = <T>[];
  for (final x in xs) {
    // LinkedHashSet add returns false if already present.
    if (seen.add(x)) out.add(x);
  }
  return out;
}
