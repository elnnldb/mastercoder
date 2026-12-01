/// Lab 07-02 — Typed Result
///
/// **WHY:** Exceptions for control flow are invisible in signatures. `Result<T,E>`
/// makes failure part of the type — parsers, validators, and domain ports stay
/// explicit; callers must `when` both arms. Same idea as Rust `Result` / Kotlin
/// sealed success types.
///
/// **WORKED EXAMPLE:** `parseIntResult('3')` → `Ok(3)`; `'x'` → `Err`;
/// `mapOk(Ok(2), (x) => x*4)` → `Ok(8)`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

sealed class Result<T, E> {
  const Result();
  R when<R>({required R Function(T) ok, required R Function(E) err});
}

class Ok<T, E> extends Result<T, E> {
  final T value;
  const Ok(this.value);
  @override
  R when<R>({required R Function(T) ok, required R Function(E) err}) => ok(value);
}

class Err<T, E> extends Result<T, E> {
  final E error;
  const Err(this.error);
  @override
  R when<R>({required R Function(T) ok, required R Function(E) err}) => err(error);
}

Result<int, String> parseIntResult(String raw) {
  final v = int.tryParse(raw);
  if (v == null) return Err('invalid int: $raw');
  return Ok(v);
}

Result<int, String> mapOk(Result<int, String> r, int Function(int) f) {
  // Functor map: transform success only; errors pass through unchanged.
  return r.when(ok: (v) => Ok(f(v)), err: Err.new);
}
