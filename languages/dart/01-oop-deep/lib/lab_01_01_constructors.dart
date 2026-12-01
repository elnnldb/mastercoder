/// Lab 01-01 — Constructors & factories
///
/// **WHY:** Domain IDs and caches live or die by construction rules. Factories
/// normalize input; generative constructors enforce invariants; redirecting
/// constructors give readable aliases without duplicating bodies.
///
/// **WORKED EXAMPLE:** `UserId('')` → `ArgumentError`;
/// `UserId.parse('  Ada  ').value` → `'ada'`;
/// `UserId.system().value` → `'system'`; `Cache.memory()` stores put/get.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

class UserId {
  final String value;

  /// Canonical constructor — rejects empty.
  UserId(this.value) {
    if (value.isEmpty) {
      throw ArgumentError.value(value, 'value', 'must be non-empty');
    }
  }

  /// Factory that trims and lowercases [raw].
  factory UserId.parse(String raw) {
    // Factory can preprocess then hand off to the generative constructor.
    return UserId(raw.trim().toLowerCase());
  }

  /// Named constructor for system user.
  UserId.system() : value = 'system';
}

class Cache {
  final Map<String, String> _store = {};

  /// Redirecting constructor alias.
  Cache.memory() : this();

  Cache();

  void put(String k, String v) => _store[k] = v;
  String? get(String k) => _store[k];
}
