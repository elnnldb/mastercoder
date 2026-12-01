/// Lab 06-02 — wrap expensive child in RepaintBoundary
///
/// **WHY:** Animating a sibling without a boundary can repaint a whole layer
/// (maps, charts). RepaintBoundary isolates paint dirtiness.
///
/// **WORKED EXAMPLE:** BoundedBadge shows Text(label) under a RepaintBoundary.
///
/// **HARD MODE:** Blank build; wrap label correctly blind in 48h.
import 'package:flutter/material.dart';

class BoundedBadge extends StatelessWidget {
  const BoundedBadge({super.key, required this.label});
  final String label;

  @override
  Widget build(BuildContext context) {
    return RepaintBoundary(child: Text(label));
  }
}
