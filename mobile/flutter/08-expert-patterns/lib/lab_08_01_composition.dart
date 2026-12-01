/// Lab 08-01 — composition over inheritance
///
/// **WHY:** Subclassing Button for “loading mode” explodes hierarchies.
/// Compose AbsorbPointer + indicator around any child.
///
/// **WORKED EXAMPLE:** loading true → CircularProgressIndicator + AbsorbPointer;
/// false → child Text('Save').
///
/// **HARD MODE:** Blank compose path; rebuild loading shell blind.
import 'package:flutter/material.dart';

/// Marker subclass so finders can target *our* AbsorbPointer even when Material
/// inserts another AbsorbPointer(absorbing: false) in the tree (Flutter 3.47+).
class LoadingAbsorbPointer extends AbsorbPointer {
  const LoadingAbsorbPointer({super.key, required super.child})
      : super(absorbing: true);
}

class LoadingButton extends StatelessWidget {
  const LoadingButton({super.key, required this.loading, required this.child});
  final bool loading;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    if (loading) {
      return const LoadingAbsorbPointer(
        child: SizedBox(
          width: 24,
          height: 24,
          child: CircularProgressIndicator(strokeWidth: 2),
        ),
      );
    }
    return child;
  }
}
