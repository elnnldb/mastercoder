/// Lab 06-03 — Worker pool sketch
///
/// **WHY:** Unbounded `Isolate.run` per task stampedes the process. A pool caps
/// concurrency and preserves result order — the sketch behind image pipelines,
/// crypto batches, and `isolate-pool` capstones.
///
/// **WORKED EXAMPLE:** `mapPool([1,2,3,4], (x) => x*10, concurrency: 2)`
/// → `[10, 20, 30, 40]` (order preserved).
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';
import 'dart:isolate';
import 'dart:math' show min;

/// Tiny pool: run [tasks] with at most [concurrency] Isolate.run calls.
Future<List<R>> mapPool<T, R>(
  List<T> tasks,
  FutureOr<R> Function(T) work, {
  int concurrency = 2,
}) async {
  if (tasks.isEmpty) return <R>[];
  final results = List<R?>.filled(tasks.length, null);
  var next = 0;

  Future<void> worker() async {
    while (true) {
      final i = next++;
      if (i >= tasks.length) return;
      final arg = tasks[i];
      // Offload each unit of work; index write keeps input order.
      results[i] = await Isolate.run(() => work(arg));
    }
  }

  final workers = min(concurrency, tasks.length);
  await Future.wait(List.generate(workers, (_) => worker()));
  return List<R>.generate(tasks.length, (i) => results[i] as R);
}
