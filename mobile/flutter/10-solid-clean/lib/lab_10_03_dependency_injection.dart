/// Lab 10-03 — DI
///
/// **WHY:** `new HttpClient()` inside widgets blocks substitution. A tiny
/// Locator at the composition root (`main`) wires graphs once.
///
/// **WORKED EXAMPLE:** register/get String `'api'`; compositionRootName → `main`.
///
/// **HARD MODE:** Blank Locator; implement type map + root name blind.
class Locator {
  final Map<Type, Object> _map = {};
  void register<T extends Object>(T instance) {
    _map[T] = instance;
  }

  T get<T extends Object>() {
    final v = _map[T];
    if (v is! T) throw StateError('missing $T');
    return v;
  }
}

String compositionRootName() => 'main';
