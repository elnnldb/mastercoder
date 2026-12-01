/// Lab 15-04 — leak hunters
///
/// **WHY:** FocusNodes/subscriptions forgotten in dispose are silent until
/// memory charts. A tiny track/untrack set surfaces leftovers in tests.
///
/// **WORKED EXAMPLE:** track focus+sub; untrack focus → leaks() == ['sub'].
///
/// **HARD MODE:** Blank tracker; preserve insertion order in leaks blind.
class LeakTracker {
  final Set<String> open = {};
  void track(String id) => open.add(id);
  void untrack(String id) => open.remove(id);
  List<String> leaks() => open.toList();
}
