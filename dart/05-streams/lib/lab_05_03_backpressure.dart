/// Lab 05-03 — StreamController backpressure
///
/// **WHY:** Producers that ignore pause flood memory (log shippers, sensor
/// feeds). Controllers expose `onPause`/`isPaused`; `sync: true` delivers into
/// the current stack — useful for tests, dangerous if listeners re-enter.
///
/// **WORKED EXAMPLE:** `controlledEmit([1,2,3]).toList()` → `[1,2,3]`;
/// `syncController()..add(1)` sees `[1]` before the next line runs.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';

/// Push [values] through a controller respecting pause (buffer while paused).
/// Return the stream; pushing happens asynchronously after listen.
Stream<int> controlledEmit(List<int> values) {
  late final StreamController<int> controller;
  controller = StreamController<int>(
    onListen: () async {
      for (final v in values) {
        // Cooperative backpressure: wait out pause before adding.
        while (controller.isPaused) {
          await Future<void>.delayed(Duration.zero);
        }
        if (controller.isClosed) return;
        controller.add(v);
      }
      await controller.close();
    },
  );
  return controller.stream;
}

/// sync:true controller that immediately adds events when sink is used.
StreamController<int> syncController() {
  // sync:true invokes listeners before `add` returns — re-entrancy hazard.
  return StreamController<int>(sync: true);
}
