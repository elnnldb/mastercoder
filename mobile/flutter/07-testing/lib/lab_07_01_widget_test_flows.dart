/// Lab 07-01 — Counter + name field for widget tests
///
/// **WHY:** Widget tests are the regression net for UX contracts. Stable keys
/// (`ValueKey('name')`) and icon finders are how CI clicks without flakiness.
///
/// **WORKED EXAMPLE:** Tap Icons.add → `1`; enter Ada → `Hello Ada`.
///
/// **HARD MODE:** Blank build; match finders exactly blind in 48h.
import 'package:flutter/material.dart';

class TestableCounter extends StatefulWidget {
  const TestableCounter({super.key});

  @override
  State<TestableCounter> createState() => TestableCounterState();
}

class TestableCounterState extends State<TestableCounter> {
  int count = 0;
  String name = '';

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Text('$count'),
        TextField(
          key: const ValueKey('name'),
          onChanged: (v) => setState(() => name = v),
        ),
        IconButton(
          onPressed: () => setState(() => count++),
          icon: const Icon(Icons.add),
        ),
        if (name.isNotEmpty) Text('Hello $name'),
      ],
    );
  }
}
