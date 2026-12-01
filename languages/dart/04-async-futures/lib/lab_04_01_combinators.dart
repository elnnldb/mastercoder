/// Lab 04-01 — Future combinators
///
/// **WHY:** Fan-out IO needs `wait` / `any` / partial success. Blind
/// `Future.wait` fails the whole batch on one error — production batch jobs
/// usually need `successfulOnly`-style collection instead.
///
/// **WORKED EXAMPLE:** `sumAll([delayedValue(1), delayedValue(2)])` → `3`;
/// first-of two delays prefers the faster `1`;
/// `successfulOnly([ok, error, ok])` → `[1, 3]`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

import 'dart:async';

Future<int> delayedValue(int v, {int ms = 1}) =>
    Future.delayed(Duration(milliseconds: ms), () => v);

/// Wait for all; return sum.
Future<int> sumAll(List<Future<int>> futures) async {
  final values = await Future.wait(futures);
  var sum = 0;
  for (final v in values) {
    sum += v;
  }
  return sum;
}

/// First completed value (Future.any).
Future<int> firstOf(List<Future<int>> futures) async {
  return Future.any(futures);
}

/// Collect successes; ignore failures (swallow).
Future<List<T>> successfulOnly<T>(List<Future<T>> futures) async {
  final out = <T>[];
  for (final f in futures) {
    try {
      out.add(await f);
    } catch (_) {
      // Swallow — partial success is intentional for this API.
    }
  }
  return out;
}
