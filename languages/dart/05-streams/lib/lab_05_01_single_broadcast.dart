/// Lab 05-01 — Single vs broadcast
///
/// **WHY:** Picking the wrong stream kind leaks in production: listening twice
/// to a single-subscription stream throws; fan-out without broadcast forces
/// awkward tee hacks. UI event buses need broadcast; file/HTTP bodies are single.
///
/// **WORKED EXAMPLE:** `countTo(3).toList()` → `[1, 2, 3]`;
/// two listeners on `asBroadcastCount(2)` each get `[1, 2]`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';

/// Single-subscription stream of 1..[n].
Stream<int> countTo(int n) async* {
  for (var i = 1; i <= n; i++) {
    yield i;
  }
}

/// Convert single to broadcast and emit same values (listen twice in tests).
Stream<int> asBroadcastCount(int n) {
  // asBroadcastStream() tees events to every current listener; late joiners
  // miss prior events unless you buffer — subscribe both before events fire.
  return countTo(n).asBroadcastStream();
}
