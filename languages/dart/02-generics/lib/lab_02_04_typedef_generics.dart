/// Lab 02-04 — Typedef generics
///
/// **WHY:** `JsonMap` and `Converter<A,B>` name edge shapes so public APIs stay
/// readable. Decode JSON at the boundary (`readN`) with typed failures —
/// never let `Object?` wander into domain logic.
///
/// **WORKED EXAMPLE:** `convertWith(2, (x) => x * 5)` → `10`;
/// `readN({'n': 3})` → `3`; `readN({})` → `FormatException`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

typedef JsonMap = Map<String, Object?>;
typedef Converter<A, B> = B Function(A);

JsonMap emptyJson() => {};

/// Apply converter; keep typedef in signature.
B convertWith<A, B>(A input, Converter<A, B> c) {
  return c(input);
}

/// Parse `{"n": <num>}` → int; throw FormatException otherwise.
int readN(JsonMap json) {
  final raw = json['n'];
  if (raw is num) {
    return raw.toInt();
  }
  throw FormatException('expected num at key "n"', json);
}
