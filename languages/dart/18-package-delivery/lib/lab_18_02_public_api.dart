/// Lab 18-02 — Public API surface
///
/// **WHY:** Everything you export is a forever rename tax. Accidental `_` leaks and
/// `*.impl.*` barrels become breaking changes the day a consumer imports them.
/// Minimize the public surface before first publish.
///
/// **WORKED EXAMPLE:** `{'Foo','_Bar','pkg.impl.X','Baz'}.minimized()` keeps
/// `Foo`/`Baz`, drops `_Bar` and `pkg.impl.X`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Public API surface inventory for a package.
class ApiSurface {
  final Set<String> publicNames;
  const ApiSurface(this.publicNames);

  /// Hide internals: drop names starting with `_` or containing `.impl.`.
  ApiSurface minimized() {
    return ApiSurface({
      for (final name in publicNames)
        if (!name.startsWith('_') && !name.contains('.impl.')) name,
    });
  }

  bool contains(String name) => publicNames.contains(name);
}
