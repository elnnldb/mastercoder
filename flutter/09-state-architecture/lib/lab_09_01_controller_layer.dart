/// Lab 09-01 — controller layer
///
/// **WHY:** Widgets that call I/O directly are untestable and couple UI to
/// network. Controllers own mutation + notify; widgets bind.
///
/// **WORKED EXAMPLE:** increment → value 1 + one listener fire; dispose clears;
/// `widgetShouldCallIoDirectly()` is false.
///
/// **HARD MODE:** Blank increment/dispose; rebuild controller contract blind.
class CounterController {
  int value = 0;
  final List<void Function()> _listeners = [];
  void addListener(void Function() fn) => _listeners.add(fn);
  void increment() {
    value++;
    for (final fn in List.of(_listeners)) {
      fn();
    }
  }

  void dispose() {
    _listeners.clear();
  }
}

bool widgetShouldCallIoDirectly() => false;
