/// Lab 18-01 — Semver Dart APIs
///
/// **WHY:** Semver is the trust contract with dependents. Mis-bumping (patch for a
/// breaking rename, major for a typo fix) burns goodwill and CI pins. Breaking wins
/// over feature; feature wins over fix.
///
/// **WORKED EXAMPLE:** `bumpFor(breaking:true, feature:true)` → `major`.
/// `nextVersion('1.2.3', Bump.minor)` → `'1.3.0'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

enum Bump { major, minor, patch }

/// Decide semver bump: breaking API → major; new feature → minor; fix → patch.
Bump bumpFor({required bool breaking, required bool feature}) {
  if (breaking) return Bump.major;
  if (feature) return Bump.minor;
  return Bump.patch;
}

String nextVersion(String current, Bump bump) {
  final parts = current.split('.').map(int.parse).toList();
  switch (bump) {
    case Bump.major:
      // Reset minor/patch on major — dependents must re-evaluate.
      return '${parts[0] + 1}.0.0';
    case Bump.minor:
      return '${parts[0]}.${parts[1] + 1}.0';
    case Bump.patch:
      return '${parts[0]}.${parts[1]}.${parts[2] + 1}';
  }
}
