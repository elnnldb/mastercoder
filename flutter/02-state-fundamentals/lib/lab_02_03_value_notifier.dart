/// Lab 02-03 — ValueNotifier + ValueListenableBuilder
///
/// **WHY:** setState on a fat State rebuilds the whole page. ValueNotifier +
/// ValueListenableBuilder scopes rebuilds. Leaking notifiers without dispose
/// is a classic memory-growth bug in long-lived routes.
///
/// **WORKED EXAMPLE:** `n=0` → IconButton → `n=1`. Unmount must not throw.
///
/// **HARD MODE:** Blank init/dispose/build; own the notifier lifecycle blind.
import 'package:flutter/material.dart';

class NotifierCounter extends StatefulWidget {
  const NotifierCounter({super.key});

  @override
  State<NotifierCounter> createState() => NotifierCounterState();
}

class NotifierCounterState extends State<NotifierCounter> {
  late final ValueNotifier<int> notifier;

  @override
  void initState() {
    super.initState();
    notifier = ValueNotifier(0);
  }

  @override
  void dispose() {
    // You own what you create — dispose before super.
    notifier.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Row(
      children: [
        ValueListenableBuilder<int>(
          valueListenable: notifier,
          builder: (context, value, _) => Text('n=$value'),
        ),
        IconButton(
          onPressed: () => notifier.value++,
          icon: const Icon(Icons.add),
        ),
      ],
    );
  }
}
