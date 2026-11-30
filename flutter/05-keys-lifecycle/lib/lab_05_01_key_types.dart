/// Lab 05-01 — ValueKey preserves State on reorder
///
/// **WHY:** Reordering a list without keys swaps Element identity — typed
/// text jumps to the wrong row. ValueKey(id) pins State to identity, not index.
///
/// **WORKED EXAMPLE:** Type `'alpha'` in first field (id a); swap → text still
/// on field a via `ValueKey('a')`.
///
/// **HARD MODE:** Blank ReorderDemo keys; reproduce preservation blind.
import 'package:flutter/material.dart';

class LabeledField extends StatefulWidget {
  const LabeledField({super.key, required this.id});
  final String id;

  @override
  State<LabeledField> createState() => LabeledFieldState();
}

class LabeledFieldState extends State<LabeledField> {
  late final TextEditingController controller;

  @override
  void initState() {
    super.initState();
    controller = TextEditingController();
  }

  @override
  void dispose() {
    controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return TextField(
      key: ValueKey(widget.id),
      controller: controller,
    );
  }
}

/// When [swapped] is true, show ids ['b','a'] else ['a','b'].
/// MUST key each LabeledField with ValueKey(id) so text survives swap.
class ReorderDemo extends StatelessWidget {
  const ReorderDemo({super.key, required this.swapped});
  final bool swapped;

  @override
  Widget build(BuildContext context) {
    final ids = swapped ? ['b', 'a'] : ['a', 'b'];
    return Column(
      children: [
        for (final id in ids) LabeledField(key: ValueKey(id), id: id),
      ],
    );
  }
}
