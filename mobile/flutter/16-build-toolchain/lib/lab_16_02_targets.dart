/// Lab 16-02 — web/desktop/mobile targets
///
/// **WHY:** CI that only builds Android lies about desktop/web breakage.
/// Matrix always includes mobile; optional desktop+web expand it.
///
/// **WORKED EXAMPLE:** mobile-only → {android,ios}; full → + macos/windows/linux/web.
///
/// **HARD MODE:** Blank ciMatrix; rebuild set composition blind.
Set<String> ciMatrix({required bool desktop, required bool web}) {
  final targets = <String>{'android', 'ios'};
  if (desktop) {
    targets.addAll({'macos', 'windows', 'linux'});
  }
  if (web) targets.add('web');
  return targets;
}
