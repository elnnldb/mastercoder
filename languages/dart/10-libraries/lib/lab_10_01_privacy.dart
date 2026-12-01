/// Lab 10-01 — Library privacy (_)
///
/// **WHY:** In Dart, `_` is library-private — not class-private. That is the
/// real API boundary: tests/clients in another library cannot see `_helpers`.
/// Cargo-cult `private` fields on a class still leak across files in the same
/// library; putting secrets behind `_` in `lib/` keeps them out of the package
/// surface when consumers import your public library.
///
/// **WORKED EXAMPLE:** `publicGreeting('Ada')` → `'<<Ada'`; `debugSecret()` → `'<<'`.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

/// Return `'<<$name'` using the private [_secretPrefix] helper.
String publicGreeting(String name) {
  // Same-library call: `_secretPrefix` is visible here, invisible to `test/`.
  return '${_secretPrefix()}$name';
}

String _secretPrefix() => '<<';

/// Same-library access to private helper (tests import this library).
String debugSecret() => _secretPrefix();
