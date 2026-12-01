/// Lab 01-03 — Extensions
///
/// **WHY:** Extensions give fluent APIs on types you do not own (String,
/// Iterable) without polluting core packages. They are static dispatch — not
/// virtual — so they never replace proper methods on types you control.
///
/// **WORKED EXAMPLE:** `'  '.isBlank` → `true`; `'ada'.capitalize()` → `'Ada'`;
/// `[1, 2, 3].sum()` → `6`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

extension StringX on String {
  /// True when empty or whitespace-only after trim.
  bool get isBlank => trim().isEmpty;

  /// Capitalize first code unit; empty → empty.
  String capitalize() {
    if (isEmpty) return this;
    return '${this[0].toUpperCase()}${substring(1)}';
  }
}

extension IterableSum on Iterable<int> {
  int sum() {
    var total = 0;
    for (final n in this) {
      total += n;
    }
    return total;
  }
}
