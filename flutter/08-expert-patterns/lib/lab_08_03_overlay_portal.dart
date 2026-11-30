/// Lab 08-03 — Overlay entry show/hide
///
/// **WHY:** Menus/tooltips that forget `OverlayEntry.remove` leak hit-test
/// layers and ghost taps. Always remove in hide + dispose.
///
/// **WORKED EXAMPLE:** Show → Text('menu'); Hide → gone.
///
/// **HARD MODE:** Blank show/hide; manage OverlayEntry lifecycle blind.
import 'package:flutter/material.dart';

class OverlayMenu extends StatefulWidget {
  const OverlayMenu({super.key});

  @override
  State<OverlayMenu> createState() => OverlayMenuState();
}

class OverlayMenuState extends State<OverlayMenu> {
  OverlayEntry? _entry;

  void showMenu() {
    if (_entry != null) return;
    _entry = OverlayEntry(
      builder: (context) => const Positioned(
        top: 80,
        left: 40,
        child: Material(child: Text('menu')),
      ),
    );
    Overlay.of(context).insert(_entry!);
  }

  void hideMenu() {
    _entry?.remove();
    _entry = null;
  }

  @override
  void dispose() {
    _entry?.remove();
    _entry = null;
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        TextButton(onPressed: showMenu, child: const Text('Show')),
        TextButton(onPressed: hideMenu, child: const Text('Hide')),
      ],
    );
  }
}
