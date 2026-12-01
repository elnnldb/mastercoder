/// Lab 19-01 — Zone correlation id
///
/// **WHY:** Threading request ids through every signature is noise. Zones
/// carry ambient context for logs and async work without changing APIs.
///
/// **WORKED EXAMPLE:** `withCorrelation('r1', () => currentCorrelationId())`
/// → `'r1'`; nested bindings restore the outer id on exit.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

import 'dart:async';

const Symbol correlationKey = #correlationId;

/// Run [body] with [id] bound as the current correlation id.
R withCorrelation<R>(String id, R Function() body) {
  return runZoned(body, zoneValues: {correlationKey: id});
}

/// Current correlation id, or null outside a binding.
String? currentCorrelationId() {
  final v = Zone.current[correlationKey];
  return v is String ? v : null;
}

/// Async: keep [id] bound across the awaited future.
Future<R> withCorrelationAsync<R>(String id, Future<R> Function() body) {
  return runZoned(() => body(), zoneValues: {correlationKey: id});
}
