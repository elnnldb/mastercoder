/// Lab 05-04 — Cancel & pause
///
/// **WHY:** Forgotten `onCancel` keeps timers/sockets alive after dispose.
/// Pause is temporary backpressure; cancel is teardown. Flutter widgets and
/// long-lived servers both need cancel counters and resume paths that don't drop.
///
/// **WORKED EXAMPLE:** cancel `ticks(5)` → `cancelCount == 1`;
/// `pauseResume([1,2,3], 5)` still yields `[1,2,3]`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';

/// Stream that increments a counter each listen cancel via onCancel.
class TrackedStream {
  int cancelCount = 0;

  Stream<int> ticks(int n) {
    late final StreamController<int> c;
    c = StreamController<int>(
      onCancel: () {
        // Fires when the sole subscription is cancelled — hook resource cleanup.
        cancelCount++;
      },
      onListen: () async {
        for (var i = 0; i < n; i++) {
          if (c.isClosed) return;
          c.add(i);
        }
        await c.close();
      },
    );
    return c.stream;
  }
}

/// Pause after first event; resume after [ms]; collect all.
Future<List<int>> pauseResume(Stream<int> input, int ms) async {
  final out = <int>[];
  final done = Completer<void>();
  var pausedOnce = false;
  late final StreamSubscription<int> sub;
  sub = input.listen(
    (v) {
      out.add(v);
      if (!pausedOnce) {
        pausedOnce = true;
        sub.pause();
        // Resume after [ms] — buffered/paused events still deliver later.
        Future<void>.delayed(Duration(milliseconds: ms), sub.resume);
      }
    },
    onDone: done.complete,
    onError: done.completeError,
  );
  await done.future;
  return out;
}
