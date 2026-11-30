/// Lab 01-01 — BoxConstraints pass-down + constrained child
///
/// **WHY:** Flutter layout is constraints-down / sizes-up. Fighting that
/// (unbounded Row inside scroll, Expanded outside Flex) yields yellow/black
/// stripes and “RenderFlex overflow” in production reviews.
///
/// **WORKED EXAMPLE:** Tight 100×40 clamps want 999→(100,40). `TightBox(48)`
/// forces child `Size(48,48)`. `passDown(expandChild: true)` yields tight width.
///
/// **HARD MODE:** Delete helpers + `TightBox.build`; re-derive clamp math blind.
import 'package:flutter/material.dart';

/// Pure constraint helpers (still required).
class BoxConstraintsModel {
  const BoxConstraintsModel({
    required this.minWidth,
    required this.maxWidth,
    required this.minHeight,
    required this.maxHeight,
  });
  final double minWidth, maxWidth, minHeight, maxHeight;

  // Teaching model: "tight" means the width axis is fixed (expand → tight width).
  bool get isTight => minWidth == maxWidth && maxWidth.isFinite;

  bool get isUnboundedWidth => maxWidth == double.infinity;

  (double, double) constrain(double wantW, double wantH) {
    final w = wantW.clamp(minWidth, maxWidth);
    final h = wantH.clamp(minHeight, maxHeight);
    return (w.toDouble(), h.toDouble());
  }
}

BoxConstraintsModel passDown({required double parentMaxWidth, required bool expandChild}) {
  // Expanding child → parent max becomes both min and max (tight width).
  if (expandChild) {
    return BoxConstraintsModel(
      minWidth: parentMaxWidth,
      maxWidth: parentMaxWidth,
      minHeight: 0,
      maxHeight: double.infinity,
    );
  }
  return BoxConstraintsModel(
    minWidth: 0,
    maxWidth: parentMaxWidth,
    minHeight: 0,
    maxHeight: double.infinity,
  );
}

/// Widget: child forced into a tight [size] box.
class TightBox extends StatelessWidget {
  const TightBox({super.key, required this.size, required this.child});
  final double size;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    return SizedBox(width: size, height: size, child: child);
  }
}
