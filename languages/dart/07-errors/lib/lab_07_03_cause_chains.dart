/// Lab 07-03 — Cause chains / Zone
///
/// **WHY:** Ops cannot debug "failed" without context. Wrap at each layer
/// (`AppException('save user', cause: e)`) so logs show the chain. Zones catch
/// escaped async errors — still prefer structured wrap at API boundaries.
///
/// **WORKED EXAMPLE:** `wrap('outer', FormatException('inner'))` keeps both;
/// `causeDepth(AppException(a, cause: AppException(b, cause: 'c')))` → `2`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

class AppException implements Exception {
  final String message;
  final Object? cause;
  AppException(this.message, {this.cause});
  @override
  String toString() => 'AppException($message, cause: $cause)';
}

/// Wrap [cause] in AppException with message.
AppException wrap(String message, Object cause) {
  return AppException(message, cause: cause);
}

/// Walk cause chain depth (AppException.cause recursively).
int causeDepth(Object error) {
  var depth = 0;
  Object? current = error;
  // Count each non-null cause link until the chain leaves AppException.
  while (current is AppException && current.cause != null) {
    depth++;
    current = current.cause;
  }
  return depth;
}
