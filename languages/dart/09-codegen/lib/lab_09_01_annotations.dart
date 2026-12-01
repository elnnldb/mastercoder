/// Lab 09-01 — Annotations
///
/// **WHY:** Annotations are const metadata for generators — not runtime magic.
/// Production stacks (`json_serializable`, `freezed`, `riverpod_generator`) read
/// them at build time. Manual registries drill the lookup model without mirrors.
///
/// **WORKED EXAMPLE:** `annotationFor('User.id')` → `JsonKey('user_id')`;
/// missing → null; `hasTodo('Worker.run')` → true; `hasTodo('User.id')` → false.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

class Todo {
  final String reason;
  const Todo(this.reason);
}

class JsonKey {
  final String name;
  const JsonKey(this.name);
}

/// Reflect annotation presence via a manual registry for the drill
/// (no mirrors required).
const annotated = {
  'User.id': JsonKey('user_id'),
  'Worker.run': Todo('implement isolate pool'),
};

Object? annotationFor(String symbol) {
  // Generators resolve symbols → annotation instances the same way.
  return annotated[symbol];
}

bool hasTodo(String symbol) {
  return annotated[symbol] is Todo;
}
