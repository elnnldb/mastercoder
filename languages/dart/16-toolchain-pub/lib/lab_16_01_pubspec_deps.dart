/// Lab 16-01 — pubspec deps / SDK
///
/// **WHY:** Your SDK lower bound and dependency graph are a contract with CI and
/// consumers. Mis-reading `environment.sdk` or deps is how "works on my machine"
/// packages break the next pub get.
///
/// **WORKED EXAMPLE:** `{environment: {sdk: '^3.3.0'}, dependencies: {http: '^1.2.0'}}`
/// → `readSdkConstraint` = `'^3.3.0'`; `readDeps` includes `http`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Parse a minimal pubspec-like map for SDK + deps drills.

class DepSpec {
  final String name;
  final String constraint;
  DepSpec(this.name, this.constraint);
}

/// From yaml-like map: `{environment: {sdk: '>=3.3.0 <4.0.0'}, dependencies: {http: ^1.0.0}}`
String? readSdkConstraint(Map<String, Object?> doc) {
  final env = doc['environment'];
  if (env is Map) {
    final sdk = env['sdk'];
    return sdk?.toString();
  }
  return null;
}

List<DepSpec> readDeps(Map<String, Object?> doc) {
  final deps = doc['dependencies'];
  if (deps is! Map) return const [];
  return [
    for (final e in deps.entries)
      DepSpec(e.key.toString(), e.value.toString()),
  ];
}
