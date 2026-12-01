/// Lab 17-03 — No log secrets
///
/// **WHY:** Logs are a secret store if you let them be. Password/token fields at
/// debug level still leak into aggregators and incident pastes. Redact by key name
/// at the boundary; never rely on "we won't enable debug in prod."
///
/// **WORKED EXAMPLE:** `{user:a, password:secret}` → password becomes `'***'`.
/// `safeLogLine({user:a, token:t})` contains `token=***` and `user=a`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

final _secretKeys = {'password', 'token', 'authorization', 'secret'};

bool _isSecretKey(String key) => _secretKeys.contains(key.toLowerCase());

/// Redact map values whose keys look secret (case-insensitive).
Map<String, Object?> redactSecrets(Map<String, Object?> input) {
  return {
    for (final e in input.entries)
      e.key: _isSecretKey(e.key) ? '***' : e.value,
  };
}

/// Safe log line: `"k=v"` joined; secrets → `"***"`.
String safeLogLine(Map<String, Object?> fields) {
  final redacted = redactSecrets(fields);
  return redacted.entries.map((e) => '${e.key}=${e.value}').join(' ');
}
