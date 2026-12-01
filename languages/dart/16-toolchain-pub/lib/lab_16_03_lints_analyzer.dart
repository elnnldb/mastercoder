/// Lab 16-03 — Lints / analyzer
///
/// **WHY:** Analyzer rules encode team invariants as machine-checked errors. Silent
/// `// ignore` and empty lint sets are how style drift and null-unsafe casts ship.
/// Treat recommended rules as the floor, then enable/disable deliberately.
///
/// **WORKED EXAMPLE:** `recommended()` enables `strict-casts`, `avoid_print`,
/// `prefer_const_constructors`. `.disable('avoid_print').enable('public_member_api_docs')`
/// flips those two bits.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Minimal lint config model.
class LintSet {
  final Set<String> rules;
  const LintSet(this.rules);

  LintSet enable(String rule) {
    // Immutable update — callers chain enable/disable without mutating shared sets.
    return LintSet({...rules, rule});
  }

  LintSet disable(String rule) {
    return LintSet(rules.difference({rule}));
  }

  bool isEnabled(String rule) => rules.contains(rule);
}

/// Recommended starter set includes these three.
LintSet recommended() {
  return const LintSet({
    'strict-casts',
    'avoid_print',
    'prefer_const_constructors',
  });
}
