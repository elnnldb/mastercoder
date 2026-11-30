/// Lab 13-02 — Option / Result FP
///
/// **WHY:** `Option` makes absence explicit without null sprawl. `map` lifts
/// pure transforms; `andThen` (flatMap/bind) chains Option-returning steps
/// without nested null checks — partiality stays in the type.
///
/// **WORKED EXAMPLE:** `optionMap(Some(2), (x)=>x*3)` is `Some`; `None` stays
/// `None`. `optionAndThen(Some(2), (x)=>Some(x+1))` → value `3`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

sealed class Option<T> {
  const Option();
}
class Some<T> extends Option<T> {
  final T value;
  const Some(this.value);
}
class None<T> extends Option<T> {
  const None();
}

Option<T> optionOf<T>(T? v) => v == null ? None<T>() : Some(v);

Option<R> optionMap<T, R>(Option<T> o, R Function(T) f) => switch (o) {
      Some(:final value) => Some(f(value)),
      None() => None<R>(),
    };

Option<R> optionAndThen<T, R>(Option<T> o, Option<R> Function(T) f) =>
    switch (o) {
      // Bind: do not wrap f's Option in another Some.
      Some(:final value) => f(value),
      None() => None<R>(),
    };
