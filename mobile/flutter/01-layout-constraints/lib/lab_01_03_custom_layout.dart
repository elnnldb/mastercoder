/// Lab 01-03 — CustomMultiChildLayout
///
/// **WHY:** Stock Flex/Stack cannot express every product layout. Custom
/// delegates are how design-system shells pin chrome without nested Stack hacks.
///
/// **WORKED EXAMPLE:** Parent 200×100, childSize 20 → start at (0,0), end at
/// (180,80). Keys `ValueKey('start'|'end')` match LayoutIds.
///
/// **HARD MODE:** Blank `performLayout`; place corners from size alone blind.
import 'package:flutter/material.dart';

class CornerLayoutDelegate extends MultiChildLayoutDelegate {
  CornerLayoutDelegate({required this.childSize});
  final double childSize;

  @override
  void performLayout(Size size) {
    final childConstraints = BoxConstraints.tight(Size(childSize, childSize));
    if (hasChild('start')) {
      layoutChild('start', childConstraints);
      positionChild('start', Offset.zero);
    }
    if (hasChild('end')) {
      layoutChild('end', childConstraints);
      positionChild('end', Offset(size.width - childSize, size.height - childSize));
    }
  }

  @override
  bool shouldRelayout(covariant CornerLayoutDelegate oldDelegate) =>
      oldDelegate.childSize != childSize;
}

class CornerLayout extends StatelessWidget {
  const CornerLayout({super.key, required this.childSize});
  final double childSize;

  @override
  Widget build(BuildContext context) {
    return CustomMultiChildLayout(
      delegate: CornerLayoutDelegate(childSize: childSize),
      children: [
        LayoutId(
          id: 'start',
          child: ColoredBox(
            key: const ValueKey('start'),
            color: Colors.red,
            child: SizedBox(width: childSize, height: childSize),
          ),
        ),
        LayoutId(
          id: 'end',
          child: ColoredBox(
            key: const ValueKey('end'),
            color: Colors.blue,
            child: SizedBox(width: childSize, height: childSize),
          ),
        ),
      ],
    );
  }
}
