/// Lab 01-02 — Flex / Expanded
///
/// **WHY:** Mis-sized flex children cause “endless” width bugs and uneven
/// split panes. Knowing the free-space formula prevents magic SizedBox hacks.
///
/// **WORKED EXAMPLE:** `flexDistribute(300, [1,2])` → `[100,200]`.
/// `FlexSplitRow` left key width 100, right 200 inside a 300-wide Row.
///
/// **HARD MODE:** Wipe flex math + Row; rebuild Expanded layout blind in 48h.
import 'package:flutter/material.dart';

List<double> flexDistribute({
  required double mainAxis,
  required List<int> flexes,
  double base = 0,
}) {
  var remaining = mainAxis;
  for (final f in flexes) {
    if (f == 0) remaining -= base;
  }
  final totalFlex = flexes.fold<int>(0, (a, f) => a + (f > 0 ? f : 0));
  return [
    for (final f in flexes)
      if (f == 0) base else remaining * f / totalFlex,
  ];
}

/// Two Expanded children in a Row of width 300: flex 1 and 2.
/// Keys: ValueKey('left'), ValueKey('right') on the ColoredBoxes.
class FlexSplitRow extends StatelessWidget {
  const FlexSplitRow({super.key});

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        Expanded(
          flex: 1,
          child: ColoredBox(key: const ValueKey('left'), color: Colors.red),
        ),
        Expanded(
          flex: 2,
          child: ColoredBox(key: const ValueKey('right'), color: Colors.blue),
        ),
      ],
    );
  }
}
