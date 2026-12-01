/// Lab 06-01 — Isolate.run
///
/// **WHY:** CPU loops on the main isolate stall the event loop (Flutter jank,
/// server latency spikes). `Isolate.run` is the one-shot offload: spawn, compute,
/// return a sendable result, tear down. Measure first — spawn cost is real.
///
/// **WORKED EXAMPLE:** `sumInIsolate(100)` equals `sumLocal(100)` → `5050`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:isolate';

/// CPU-ish work in Isolate.run — sum of 1..[n].
Future<int> sumInIsolate(int n) async {
  // Closure captures only the sendable `n`; computation runs off the main isolate.
  return Isolate.run(() => sumLocal(n));
}

int sumLocal(int n) {
  var s = 0;
  for (var i = 1; i <= n; i++) {
    s += i;
  }
  return s;
}
