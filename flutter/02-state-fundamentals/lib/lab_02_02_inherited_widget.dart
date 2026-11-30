/// Lab 02-02 — InheritedWidget CountScope
///
/// **WHY:** Prop-drilling theme/session through 12 widgets is how refactors
/// break. InheritedWidget registers dependents so only interested subtrees rebuild.
///
/// **WORKED EXAMPLE:** Host shows `count: 0` → tap ElevatedButton → `count: 1`.
///
/// **HARD MODE:** Blank `of`/`updateShouldNotify`/host; wire dependents blind.
import 'package:flutter/material.dart';

class CountScope extends InheritedWidget {
  const CountScope({super.key, required this.count, required super.child});

  final int count;

  static int of(BuildContext context) {
    final scope = context.dependOnInheritedWidgetOfExactType<CountScope>();
    assert(scope != null, 'CountScope.of called without ancestor');
    return scope!.count;
  }

  @override
  bool updateShouldNotify(covariant CountScope oldWidget) => count != oldWidget.count;
}

class CountLabel extends StatelessWidget {
  const CountLabel({super.key});

  @override
  Widget build(BuildContext context) {
    return Text('count: ${CountScope.of(context)}');
  }
}

class CountScopeHost extends StatefulWidget {
  const CountScopeHost({super.key});

  @override
  State<CountScopeHost> createState() => CountScopeHostState();
}

class CountScopeHostState extends State<CountScopeHost> {
  int count = 0;

  @override
  Widget build(BuildContext context) {
    return CountScope(
      count: count,
      child: Column(
        children: [
          const CountLabel(),
          ElevatedButton(
            onPressed: () => setState(() => count++),
            child: const Text('inc'),
          ),
        ],
      ),
    );
  }
}
