/// Lab 04-03 — Zones
///
/// **WHY:** Uncaught async errors escape to the current Zone. Servers and
/// Flutter bind zones for logging/crash reporting. Zone values carry ambient
/// request IDs without threading them through every signature.
///
/// **WORKED EXAMPLE:** body that `scheduleMicrotask(() => throw StateError)`
/// yields a non-empty error list whose first entry is `StateError`;
/// `withZoneValue(#trace, 'abc', () => Zone.current[#trace])` → `'abc'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

import 'dart:async';

/// Run [body] in a zone that captures uncaught async errors into the returned list.
Future<List<Object>> captureZoneErrors(Future<void> Function() body) {
  final errors = <Object>[];
  final done = Completer<List<Object>>();
  runZonedGuarded(() {
    Future.sync(body).whenComplete(() {
      if (!done.isCompleted) done.complete(errors);
    });
  }, (error, stack) {
    errors.add(error);
  });
  return done.future;
}

/// Run with a zone value `key` → [value]; read it inside [body].
R withZoneValue<R>(Symbol key, Object value, R Function() body) {
  return runZoned(body, zoneValues: {key: value});
}
