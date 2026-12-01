import 'package:test/test.dart';
import 'package:m09_state_architecture/lab_09_01_controller_layer.dart';
void main() {
  test('09-01', () {
    final c = CounterController();
    var n = 0;
    c.addListener(() => n++);
    c.increment();
    expect(c.value, 1);
    expect(n, 1);
    c.dispose();
    expect(widgetShouldCallIoDirectly(), isFalse);
  });
}
