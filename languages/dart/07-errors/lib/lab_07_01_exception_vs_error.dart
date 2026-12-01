/// Lab 07-01 — Exception vs Error
///
/// **WHY:** Catching `Error` hides programmer bugs; throwing `Error` for
/// "user not found" breaks recovery. Production boundaries catch `Exception`,
/// let `Error` crash loudly (or hit a zone logger), and classify for metrics.
///
/// **WORKED EXAMPLE:** `parseNotFound('x')` is an `Exception`;
/// `unreachableState('nope')` is an `Error`;
/// `classify(Exception('e'))` → `'exception'`, `StateError` → `'error'`, `42` → `'other'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Expected failure → Exception. Bug → Error.
Exception parseNotFound(String id) {
  // Return (not throw) — callers decide whether to throw at the boundary.
  return Exception('not found: $id');
}

Error unreachableState(String why) {
  // StateError <: Error — invariant violation, not a recoverable domain miss.
  return StateError(why);
}

/// Classify: return `'exception'`, `'error'`, or `'other'`.
String classify(Object o) {
  if (o is Exception) return 'exception';
  if (o is Error) return 'error';
  return 'other';
}
