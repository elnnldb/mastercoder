/// Lab 14-02 — Refactor under tests
///
/// **WHY:** Characterization tests lock behavior so you can clean internals
/// without changing callers. Legacy code gets safer by green bars first —
/// never "refactor" by rewriting tests to match new bugs.
///
/// **WORKED EXAMPLE:** `messyTotal([1,-2,3,0])` → `4`; `messyTotal([-1,0])`
/// throws `ArgumentError` (nothing left after filtering non-positives).
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Legacy signature must keep working: sum positive ints; ignore <=0;
/// throw ArgumentError on empty after filter.
int messyTotal(List<int> xs) {
  final positives = xs.where((n) => n > 0).toList();
  if (positives.isEmpty) {
    throw ArgumentError('no positive values');
  }
  return positives.fold<int>(0, (a, b) => a + b);
}
