/// Lab 15-03 — Retry + jitter + budget
///
/// **WHY:** Blind retries stampede flaky vendors and get you banned. Budget caps cost;
/// exponential backoff + jitter spreads load. Exhausted budget must rethrow — silent
/// success after N failures is a production lie.
///
/// **WORKED EXAMPLE:** work fails twice then returns `42` with `budget: 5` → `42`.
/// Always-throw with `budget: 2` → rethrows `StateError`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';
import 'dart:math';

/// Retry [work] until success or [budget] exhausted.
/// Delay = min(capMs, baseMs * 2^attempt) with optional jitter fraction.
Future<T> retryWithBudget<T>(
  Future<T> Function() work, {
  required int budget,
  int baseMs = 1,
  int capMs = 20,
  double jitter = 0.0,
  Random? random,
}) async {
  Object? lastError;
  for (var attempt = 0; attempt < budget; attempt++) {
    try {
      return await work();
    } catch (e) {
      lastError = e;
      // No sleep after the final attempt — budget is spent.
      if (attempt + 1 >= budget) break;
      // Exponential: base * 2^attempt, hard-capped.
      final exp = min(capMs, baseMs * (1 << attempt));
      var delayMs = exp;
      if (jitter > 0) {
        final r = random ?? Random();
        // ±jitter fraction around exp, still clamped to [0, capMs].
        delayMs = (exp * (1 + jitter * (2 * r.nextDouble() - 1)))
            .round()
            .clamp(0, capMs);
      }
      await Future<void>.delayed(Duration(milliseconds: delayMs));
    }
  }
  // Preserve original failure type for callers/tests.
  throw lastError!;
}
