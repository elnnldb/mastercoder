/// Lab 00-01 — Sound null safety & promotion
///
/// **WHY:** Null crashes at the edge (JSON, forms, platform channels) are still
/// the #1 Dart production foot-gun. Sound null safety only helps if you can
/// predict promotion, refuse `!` without a proof, and throw typed errors at
/// boundaries instead of letting `null` leak inward.
///
/// **WORKED EXAMPLE:** `lengthOrZero(null)` → `0`; `lengthOrZero('hi')` → `2`;
/// `nonEmptyOrNull('')` → `null`; `parsePositive('42')` → `42`;
/// `parsePositive(null)` / `parsePositive('-1')` → `FormatException`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

/// Return the length of [s], or `0` if null.
int lengthOrZero(String? s) {
  // Local binding lets the analyzer promote after the null check.
  if (s == null) return 0;
  return s.length;
}

/// Promote [s] to non-null when non-empty; otherwise return null.
String? nonEmptyOrNull(String? s) {
  if (s == null || s.isEmpty) return null;
  return s; // promoted to String
}

/// Assert non-null with a clear message. Prefer typed throw over bare `!`.
int parsePositive(String? raw) {
  if (raw == null) {
    throw const FormatException('expected digits, got null');
  }
  final n = int.tryParse(raw);
  if (n == null || n <= 0) {
    throw FormatException('expected positive int', raw);
  }
  return n;
}
