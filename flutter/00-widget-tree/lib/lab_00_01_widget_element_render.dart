/// Lab 00-01 — Element identity across parent rebuilds
///
/// **WHY:** Confusing Widget with Element is how teams “reset” form state on every
/// parent rebuild. Production bugs look like typed text vanishing when a sibling
/// setStates — the State died because the Element was recreated (new Key / type).
///
/// **WORKED EXAMPLE:** Same `GlobalKey` + label `A`→`B` keeps count; new `ValueKey`
/// resets to `A: 0`. UI: `Text('${label}: $count')` + FAB calling [increment].
///
/// **HARD MODE:** After green, delete `increment`/`build` bodies; re-implement blind in 48h.
import 'package:flutter/material.dart';

class IdentityCounter extends StatefulWidget {
  const IdentityCounter({super.key, required this.label});

  final String label;

  @override
  State<IdentityCounter> createState() => IdentityCounterState();
}

class IdentityCounterState extends State<IdentityCounter> {
  int count = 0;

  void increment() {
    // setState marks this Element dirty — Widget config can change; State stays.
    setState(() => count++);
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Text('${widget.label}: $count'),
        FloatingActionButton(
          onPressed: increment,
          child: const Icon(Icons.add),
        ),
      ],
    );
  }
}
