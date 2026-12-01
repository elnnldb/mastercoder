import 'package:test/test.dart';
import 'package:m12_design_patterns/lab_12_02_observer_command.dart';

void main() {
  test('observer', () {
    final bus = EventBus();
    final seen = <String>[];
    bus.subscribe(seen.add);
    bus.publish('ping');
    expect(seen, ['ping']);
  });

  test('command', () {
    final buf = StringBuffer();
    AppendCommand(buf, 'a').execute();
    AppendCommand(buf, 'b').execute();
    expect(buf.toString(), 'ab');
  });
}
