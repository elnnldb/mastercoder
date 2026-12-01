/// Lab 17-01 — Untrusted parse
///
/// **WHY:** Untrusted text is hostile. Parsers without format checks and entry caps
/// become amplification gadgets (memory blowups, weird key injection). Reject bad
/// lines loudly; bound cardinality before you allocate forever.
///
/// **WORKED EXAMPLE:** `'a=1\nb=2'` → `{a:1,b:2}`. `'nope'` → `FormatException`.
/// Two entries with `maxEntries: 1` → `StateError`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Parse `key=value` lines; reject lines without `=`; max [maxEntries].
Map<String, String> parseUntrusted(String raw, {int maxEntries = 64}) {
  final out = <String, String>{};
  if (raw.isEmpty) return out;
  for (final line in raw.split('\n')) {
    final eq = line.indexOf('=');
    if (eq < 0) {
      throw const FormatException('line missing =');
    }
    // Cap before insert — maxEntries is a hard ceiling on map size.
    if (out.length >= maxEntries) {
      throw StateError('maxEntries exceeded');
    }
    out[line.substring(0, eq)] = line.substring(eq + 1);
  }
  return out;
}
