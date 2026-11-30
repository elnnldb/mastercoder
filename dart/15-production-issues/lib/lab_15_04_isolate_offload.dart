/// Lab 15-04 — Isolate offload heuristic
///
/// **WHY:** Heavy CPU on the main isolate starves the event loop (jank / hung timers).
/// `Isolate.run` has spawn cost — offload only when work size crosses a threshold you
/// measured, not everywhere by cargo-cult.
///
/// **WORKED EXAMPLE:** `sumMaybeIsolate(10, threshold: 100)` stays local;
/// `sumMaybeIsolate(1000, threshold: 100)` offloads; both equal `sumLocal(n)`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:isolate';

/// Heuristic: offload when [n] >= [threshold] via Isolate.run; else local.
Future<int> sumMaybeIsolate(int n, {int threshold = 10000}) async {
  if (n >= threshold) {
    // Top-level / static-friendly target: sumLocal is sendable as a tear-off.
    return Isolate.run(() => sumLocal(n));
  }
  return sumLocal(n);
}

int sumLocal(int n) {
  var s = 0;
  for (var i = 1; i <= n; i++) {
    s += i;
  }
  return s;
}
