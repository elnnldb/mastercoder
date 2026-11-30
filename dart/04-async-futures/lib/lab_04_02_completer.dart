/// Lab 04-02 — Completer
///
/// **WHY:** Callback APIs (plugins, C FFI, legacy SDKs) only speak "call me
/// later". Completer is the bridge to `async`/`await`. Exposing Completer
/// itself is a leak — return the Future, keep the Completer private.
///
/// **WORKED EXAMPLE:** `fromCallback((cb) => microtask(() => cb('ok')))` →
/// `'ok'`; `failAfter(1, StateError('x'))` completes with that `StateError`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

import 'dart:async';

/// Bridge a callback API to a Future via Completer.
Future<String> fromCallback(void Function(void Function(String) cb) start) {
  final c = Completer<String>();
  start((value) {
    if (!c.isCompleted) c.complete(value);
  });
  return c.future;
}

/// Completer that completes with error after [ms].
Future<Never> failAfter(int ms, Object error) {
  final c = Completer<Never>();
  Future<void>.delayed(Duration(milliseconds: ms), () {
    if (!c.isCompleted) c.completeError(error);
  });
  return c.future;
}
