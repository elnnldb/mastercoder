/// Lab 19-02 — Counter registry
///
/// **WHY:** Metrics need a stable series key. Label order must not create
/// duplicate series. Counters only increase.
///
/// **WORKED EXAMPLE:** `inc('http', {'code':'200','route':'/a'})` twice then
/// `get` with swapped label map → `2`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

class CounterRegistry {
  final Map<String, int> _store = {};

  static String seriesKey(String name, Map<String, String> labels) {
    final parts = labels.entries.map((e) => '${e.key}=${e.value}').toList()
      ..sort();
    return '$name|${parts.join(',')}';
  }

  void inc(String name, [Map<String, String> labels = const {}, int delta = 1]) {
    final key = seriesKey(name, labels);
    _store[key] = (_store[key] ?? 0) + delta;
  }

  int get(String name, [Map<String, String> labels = const {}]) {
    return _store[seriesKey(name, labels)] ?? 0;
  }

  Map<String, int> snapshot() => Map.unmodifiable(_store);
}
