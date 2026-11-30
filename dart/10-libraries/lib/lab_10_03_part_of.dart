/// Lab 10-03 — part / part of discipline
///
/// **WHY:** `part` / `part of` split one library across files — privacy (`_`)
/// is shared. Use it when generated code or a large library must share
/// private helpers; do **not** use `part` as a fake module system or for DI.
/// Wrong: treating parts like separate packages. Right: one library, many files.
///
/// **WORKED EXAMPLE:** `hypotenuseSquared(3, 4)` → `25` (`_sq(3)+_sq(4)`).
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

library;

part 'lab_10_03_part_of_part.dart';

/// Public entry that uses part private helper `_sq`.
int hypotenuseSquared(int a, int b) {
  // `_sq` lives in the part file but is library-private to *this* library.
  return _sq(a) + _sq(b);
}
