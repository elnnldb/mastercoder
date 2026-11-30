/// Lab 13-03 — Pure domain pipeline
///
/// **WHY:** Pure domain functions (same inputs ⇒ same outputs, no I/O) are
/// trivial to test and safe to parallelize. Side effects stay at edges;
/// normalize/validate in the core so HTTP/DB adapters stay thin.
///
/// **WORKED EXAMPLE:** `normalizeEmail('  Ada@X.COM ')` → `'ada@x.com'`;
/// `'nope'` → `null`. `normalizeAll(['A@B.c','x',' Y@Z.w '])` →
/// `['a@b.c','y@z.w']`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Pure domain: normalize email (trim + lowercase); validate contains `@`.
String? normalizeEmail(String raw) {
  final n = raw.trim().toLowerCase();
  // Absence of `@` is validation failure → null (caller decides UI/error).
  return n.contains('@') ? n : null;
}

/// Pure pipeline: map normalize over list; drop nulls.
List<String> normalizeAll(List<String> raw) =>
    raw.map(normalizeEmail).whereType<String>().toList();
