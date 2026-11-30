/// Lab 02-01 — setState Counter
///
/// **WHY:** Storing derived UI state (`doubleValue`) next to source (`value`)
/// drifts under concurrent updates. Production discipline: one source of truth,
/// derive in getters / build.
///
/// **WORKED EXAMPLE:** Tap `Icons.add` → `'1'` and `'x2=2'`.
///
/// **HARD MODE:** Wipe increment/build; recreate texts + icon finder blind.
import 'package:flutter/material.dart';

class CounterPage extends StatefulWidget {
  const CounterPage({super.key});

  @override
  State<CounterPage> createState() => CounterPageState();
}

class CounterPageState extends State<CounterPage> {
  int value = 0;

  void increment() {
    setState(() => value++);
  }

  /// Derived — do not store separately.
  int get doubleValue => value * 2;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Column(
        children: [
          Text('$value'),
          Text('x2=$doubleValue'),
        ],
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: increment,
        child: const Icon(Icons.add),
      ),
    );
  }
}
