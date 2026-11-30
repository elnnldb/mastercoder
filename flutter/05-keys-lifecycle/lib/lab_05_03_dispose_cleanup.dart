/// Lab 05-03 — dispose FocusNode + Controller you own
///
/// **WHY:** TextEditingController / FocusNode listeners leak across route pops.
/// Framework asserts in debug; release silently grows memory.
///
/// **WORKED EXAMPLE:** After unmount, [disposedCleanly] is true.
///
/// **HARD MODE:** Blank init/dispose; set flag before super.dispose blind.
import 'package:flutter/material.dart';

class DisposableField extends StatefulWidget {
  const DisposableField({super.key});

  @override
  State<DisposableField> createState() => DisposableFieldState();
}

class DisposableFieldState extends State<DisposableField> {
  late final TextEditingController controller;
  late final FocusNode focusNode;
  bool disposedCleanly = false;

  @override
  void initState() {
    super.initState();
    controller = TextEditingController();
    focusNode = FocusNode();
  }

  @override
  void dispose() {
    controller.dispose();
    focusNode.dispose();
    disposedCleanly = true;
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return TextField(controller: controller, focusNode: focusNode);
  }
}
