/// Lab 14-01 — LayoutBuilder breakpoints
///
/// **WHY:** Phone chrome on a desktop window wastes space and feels wrong.
/// Breakpoints choose bottomBar / rail / drawer from width — not Platform.
///
/// **WORKED EXAMPLE:** 390→bottomBar, 800→rail, 1200→drawer (Text names).
///
/// **HARD MODE:** Blank navForWidth + LayoutBuilder; hit thresholds blind.
import 'package:flutter/material.dart';

enum NavForm { bottomBar, rail, drawer }

NavForm navForWidth(double width) {
  if (width < 600) return NavForm.bottomBar;
  if (width < 1024) return NavForm.rail;
  return NavForm.drawer;
}

class AdaptiveChrome extends StatelessWidget {
  const AdaptiveChrome({super.key});

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        return Text(navForWidth(constraints.maxWidth).name);
      },
    );
  }
}
