/// Lab 04-04 — Timeout / cancel patterns
///
/// **WHY:** Network calls hang. Timeouts must return a fallback without
/// pretending the underlying work stopped — `Future.timeout` does not cancel.
/// Real cancel is cooperative: check a token and throw before committing side
/// effects.
///
/// **WORKED EXAMPLE:** slow 50ms future with 1ms timeout → fallback `-1`;
/// `Future.value(7)` with 50ms timeout → `7`;
/// `cancellableWork(() => true, 5)` → `StateError('cancelled')`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

import 'dart:async';

/// Timeout [future] after [ms]; on timeout return [fallback].
Future<T> withTimeoutFallback<T>(
  Future<T> future, {
  required int ms,
  required T fallback,
}) async {
  try {
    // Note: timeout does not cancel [future]'s underlying work.
    return await future.timeout(Duration(milliseconds: ms));
  } on TimeoutException {
    return fallback;
  }
}

/// Start work; if [token] is cancelled before completion, throw StateError('cancelled').
/// Use a simple bool flag token for the drill.
Future<int> cancellableWork(bool Function() isCancelled, int result) async {
  if (isCancelled()) {
    throw StateError('cancelled');
  }
  return result;
}
