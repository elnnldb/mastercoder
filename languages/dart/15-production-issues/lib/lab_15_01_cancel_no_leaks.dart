/// Lab 15-01 — Cancel without leaks
///
/// **WHY:** Dropped futures and ignored cancel flags leave work running (CPU, sockets,
/// file handles). Production cancel is cooperative: check a flag, clean in `finally`,
/// then surface `StateError('cancelled')` so callers know it was not success.
///
/// **WORKED EXAMPLE:** `isCancelled` flips true mid-run → `cleaned == true` and throw
/// `StateError('cancelled')`. Success path also sets `cleaned` after `started`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

class Job {
  bool started = false;
  bool cleaned = false;

  /// Set [started], do brief async work, honor [isCancelled], always set [cleaned].
  /// On cancel throw StateError('cancelled') after cleanup.
  Future<void> run({required bool Function() isCancelled}) async {
    started = true;
    try {
      // Yield so callers can flip the cancel flag before we finish.
      await Future<void>.delayed(Duration.zero);
      if (isCancelled()) {
        throw StateError('cancelled');
      }
    } finally {
      // Cleanup must run whether we succeed or cancel — no leak path.
      cleaned = true;
    }
  }
}
