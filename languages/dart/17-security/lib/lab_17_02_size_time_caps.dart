/// Lab 17-02 — Size / time caps
///
/// **WHY:** Unbounded reads and waits are DoS vectors. Cap bytes before buffering
/// entire streams; time-bound futures so a hung peer cannot pin your isolate forever.
/// Caps are security controls, not polish.
///
/// **WORKED EXAMPLE:** `['ab','c']` with `maxBytes: 10` → `'abc'`. `'abcdef'` with
/// `maxBytes: 3` → `StateError`. Slow future vs 1ms limit → `TimeoutException`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

import 'dart:async';

/// Read at most [maxBytes] from [input]; throw StateError if exceeded.
Future<String> readCapped(Stream<String> input, {required int maxBytes}) async {
  final buf = StringBuffer();
  await for (final chunk in input) {
    // Reject as soon as the next chunk would cross the ceiling.
    if (buf.length + chunk.length > maxBytes) {
      throw StateError('maxBytes exceeded');
    }
    buf.write(chunk);
  }
  return buf.toString();
}

/// Time-bound a future; throw TimeoutException.
Future<T> timeCapped<T>(Future<T> future, Duration limit) async {
  // Dart's timeout throws TimeoutException — matches the security contract.
  return future.timeout(limit);
}
