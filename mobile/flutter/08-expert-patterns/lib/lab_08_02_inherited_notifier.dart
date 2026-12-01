/// Lab 08-02 — InheritedNotifier
///
/// **WHY:** InheritedWidget + manual notify is boilerplate. InheritedNotifier
/// rebuilds dependents when ChangeNotifier ticks — light “scoped model”.
///
/// **WORKED EXAMPLE:** Host shows `0` → ElevatedButton → `1`. Dispose notifier.
///
/// **HARD MODE:** Blank of/increment/host; wire notifier scope blind.
import 'package:flutter/material.dart';

class CounterNotifier extends ChangeNotifier {
  int value = 0;
  void increment() {
    value++;
    notifyListeners();
  }
}

class CounterScope extends InheritedNotifier<CounterNotifier> {
  const CounterScope({super.key, required CounterNotifier super.notifier, required super.child});

  static CounterNotifier of(BuildContext context) {
    final scope = context.dependOnInheritedWidgetOfExactType<CounterScope>();
    assert(scope != null && scope.notifier != null);
    return scope!.notifier!;
  }
}

class CounterScopeLabel extends StatelessWidget {
  const CounterScopeLabel({super.key});

  @override
  Widget build(BuildContext context) {
    return Text('${CounterScope.of(context).value}');
  }
}

class CounterScopeHost extends StatefulWidget {
  const CounterScopeHost({super.key});

  @override
  State<CounterScopeHost> createState() => CounterScopeHostState();
}

class CounterScopeHostState extends State<CounterScopeHost> {
  final notifier = CounterNotifier();

  @override
  void dispose() {
    notifier.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return CounterScope(
      notifier: notifier,
      child: Column(
        children: [
          const CounterScopeLabel(),
          ElevatedButton(
            onPressed: notifier.increment,
            child: const Text('inc'),
          ),
        ],
      ),
    );
  }
}
