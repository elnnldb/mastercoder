/// Lab 06-03 — ListView.builder
///
/// **WHY:** Building 1000 ListTiles eagerly freezes first frame. builder
/// virtualizes — only visible (+ cache) children exist.
///
/// **WORKED EXAMPLE:** `#0` visible, `#999` not built, Text count < 50.
///
/// **HARD MODE:** Blank builder; prove virtualization under height 200 blind.
import 'package:flutter/material.dart';

class HugeList extends StatelessWidget {
  const HugeList({super.key, required this.itemCount});
  final int itemCount;

  @override
  Widget build(BuildContext context) {
    return ListView.builder(
      itemCount: itemCount,
      itemBuilder: (context, index) => Text('#$index'),
    );
  }
}
