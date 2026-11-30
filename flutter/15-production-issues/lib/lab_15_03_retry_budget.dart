/// Lab 15-03 — retry budget
///
/// **WHY:** Infinite retries melt vendor APIs and your battery. Cap attempts
/// with exponential backoff (baseMs * 2^n).
///
/// **WORKED EXAMPLE:** max 3, base 100 → 100, 200, 400, then null.
///
/// **HARD MODE:** Blank nextDelayMs; re-derive backoff + cap blind.
class RetryBudget {
  RetryBudget({required this.maxAttempts, required this.baseMs});
  final int maxAttempts;
  final int baseMs;
  int attempts = 0;

  int? nextDelayMs({required bool jitter}) {
    if (attempts >= maxAttempts) return null;
    final delay = baseMs * (1 << attempts);
    attempts++;
    // jitter reserved for production; tests use jitter:false.
    return delay;
  }
}
