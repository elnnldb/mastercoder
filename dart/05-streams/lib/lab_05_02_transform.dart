/// Lab 05-02 — transform / asyncMap
///
/// **WHY:** Pipelines (`map` / `asyncMap` / `transform`) keep I/O adapters thin.
/// `asyncMap` serializes awaits — accidental N+1 latency lives here. Custom
/// `StreamTransformer`s are how reusable codecs (JSON lines, framing) ship.
///
/// **WORKED EXAMPLE:** `doubleAsync([1,2])` → `[2,4]`;
/// `labelInts([3])` → `['n=3']`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';

/// Double each event via asyncMap.
Stream<int> doubleAsync(Stream<int> input) {
  // asyncMap awaits each Future before pulling the next event (backpressure).
  return input.asyncMap((n) async => n * 2);
}

/// Transform ints to strings `"n=<n>"` via StreamTransformer.
Stream<String> labelInts(Stream<int> input) {
  return input.transform(
    StreamTransformer<int, String>.fromHandlers(
      handleData: (n, sink) => sink.add('n=$n'),
    ),
  );
}
