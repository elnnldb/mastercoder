/// Lab 10-02 — Export barrels
///
/// **WHY:** Your package API is the export barrel, not every file under `lib/`.
/// Accidental exports become SemVer breaks. `show`/`hide` on re-exports carve
/// the public surface; `src/` stays implementation detail until you export it.
///
/// **WORKED EXAMPLE:** `alpha()` → `'alpha'`; `betaPublic()` → `'beta'`;
/// `barrelSmoke()` → `'alphabeta'`. `betaSecret` is not re-exported.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

library;

// Export alone does not import into *this* library — need both.
import 'src/export_alpha.dart';
import 'src/export_beta.dart' show betaPublic;

export 'src/export_alpha.dart';
// Only betaPublic is part of the barrel — betaSecret stays internal.
export 'src/export_beta.dart' show betaPublic;

/// Re-export smoke: call public barrel symbols.
String barrelSmoke() => '${alpha()}${betaPublic()}';
